//! F10 composition layer: the diagnostic data library and the vehicle survey.
//!
//! This is the data-only orchestration the application shell calls. It loads
//! F5 knowledge manifests, asks F6 and F10 what a vehicle carries and how far
//! each module can be reached, and turns the answers into `app-contracts`
//! snapshots the UI can show. It opens no transport and transmits nothing.
//!
//! The knowledge base, not SDD, is the runtime dependency: SDD-derived
//! manifests are produced by the owner's own tooling and loaded from a
//! directory of their choosing. Only the two documented manifests in this
//! repository are built in.

pub mod adblue;
pub mod alarm_memory;
pub mod archive;
pub mod car_number;
mod causes;
pub mod ccf;
mod check_records;
pub mod conditions;
pub mod crash_record;
pub mod decode;
pub mod dtc_text;
pub mod engine_suggestion;
mod fault_causes;
pub mod fault_records;
pub mod fuel_trim;
pub mod gearbox;
pub mod gears;
pub mod issue;
pub mod live_list;
pub mod manifest_stream;
pub mod mileage;
pub mod misfire;
pub mod pack;
pub mod parameter_text;
pub mod past;
pub mod presence;
pub mod routine_runs;
mod routine_steps;
pub mod server_copy;
mod service_procedures;
pub mod stop_start;
pub mod terrain_modes;
pub mod timing_chain;
pub mod vin;

pub use issue::ISSUE_STAMP_FILE;

/// The context every question to the library is asked in. Re-exported so a
/// caller needs the library's crate and not the store's.
pub use knowledge::VehicleContext;

/// What is said before a library is opened; the window has it in its three
/// languages, by the sentence itself.
pub const NO_LIBRARY_YET: &str = "No library is open yet. Without one, ProwlOne can connect the cable and listen to a bus, but knows nothing of your car.";

/// The upper edge of SDD's own low voltage band, from its battery monitor's
/// configuration (`ADR-0030`): the one number the interface may say a
/// battery is low by, and it is SDD's, reached through the library the way
/// the shell reaches everything the knowledge crate holds.
pub use knowledge::battery::{
    has_battery_sensor, is_of_the_battery_sensor, SDD_VOLTAGE_LOW_MAX_MV,
};

use app_contracts::{
    AcceptedOperationSummary, AlarmSwitch, CatalogueComparison, CauseList, CauseRequest,
    CauseSelfTest, CheckPage, ComplaintChoice, FaultCausesList, FaultCausesRequest, GatewaySummary,
    LibraryEdition, LibraryIssue, LibraryIssueIntegrity, LibraryPart, LibrarySnapshot,
    LibraryState, LiveLists, LiveListsRequest, ManifestFailure, MarkerEntry, ModuleApplicability,
    ModuleSurveyEntry, PassportReading, PowertrainVariants, ProgrammeEntry,
    ReadableIdentifierSummary, RouteStatus, RouteSummary, RoutineRunPlan, RoutineWithheld,
    SelfTestSummary, ServiceProcedureList, StopStartRequest, VehicleCatalogueSnapshot,
    VehicleContextInput, VehicleSurveySnapshot, VinDecodeSnapshot, WakeSummary,
};
use diagnostic_environment::{
    DiagnosticEnvironmentPlan, DiagnosticEnvironmentResolution, DiagnosticEnvironmentResolver,
    EnvironmentField, PartialDiagnosticEnvironment, QueryError, ReadableIdentifier,
    ReadableParameter,
};
use knowledge::{
    manifest_file, names_a_text, ApplicabilityResolution, ClaimKey, DimensionConstraint,
    EntityKind, EvidenceClass, IngestionAdapter, IngestionBatch, JsonManifestAdapter,
    KnowledgeEntity, KnowledgeError, KnowledgeQuery, KnowledgeRecord, KnowledgeStore,
    KnowledgeValue, YearConstraint,
};
use routine_runs::{routine_number, routine_ways, RoutineWays};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use uds_execution::{
    READ_DATA_BY_IDENTIFIER_CAPABILITY, READ_DTC_INFORMATION_CAPABILITY, UDS_PROTOCOL_FAMILY,
};
use vin::{VinRule, VinTables};

/// Custom applicability dimension carrying SDD's model-year breakpoint marker.
/// The SDD ingestion adapters write it under this name; a test asserts the two
/// literals agree.
pub const SDD_YEAR_BREAKPOINT_DIMENSION: &str = "sdd_year_breakpoint";

/// The dimension SDD's `year` attribute is recorded on by the ODST and DTC
/// ingests (`sdd_model_year`). It holds the same markers as the DID
/// catalogue's `sdd_year_breakpoint` — one vocabulary written down twice —
/// and a test asserts the literal agrees with the ingest.
pub const SDD_MODEL_YEAR_DIMENSION: &str = "sdd_model_year";

/// Claim the IVS ingest writes for one assembly's part lineage
/// (ADR-0033). The literal is the adapter's; a test asserts they agree.
const IVS_ASSEMBLY_CLAIM: &str = "sdd_ivs_assembly";

/// The four things this product can say about a number a module reported,
/// set against JLR's catalogue (ADR-0033). None of them is a verdict.
pub const CATALOGUE_AGREES: &str = "AGREES";
pub const CATALOGUE_DIFFERS: &str = "DIFFERS";
pub const CATALOGUE_NOT_NAMED: &str = "NOT_NAMED";
pub const CATALOGUE_NO_ASSEMBLY: &str = "NO_ASSEMBLY";

/// Claims the ODST ingest writes for the self tests a module declares
/// (ADR-0032). The literals are the adapter's; a test asserts they agree.
const ODST_TEST_CLAIM: &str = "sdd_odst_test";
/// The three namespaces that say what a module will accept (`ADR-0035`).
/// Reading them is all this product does with them.
const MODULE_WRITE_NAMESPACE: &str = "sdd_module_write";
const MODULE_CONTROL_NAMESPACE: &str = "sdd_module_control";
const MODULE_ROUTINE_NAMESPACE: &str = "sdd_module_routine";
const ODST_HELP_CLAIM_PREFIX: &str = "sdd_odst_help.";
const ODST_SCREEN_CLAIM_PREFIX: &str = "sdd_odst_screen.";
const ODST_SCREEN_ITEMS_CLAIM_PREFIX: &str = "sdd_odst_screen_items.";
/// The gateway in front of a module's sub-network, as `sdd-ingest` records
/// it per module (ADR-0039).
const GATEWAY_CLAIM: &str = "sdd_gateway";
/// The platform document's `<fitment>` per module, verbatim (`sdd-ingest`'s
/// `FITMENT_CLAIM`): `mandatory`, `optional` or `dealer`.
const FITMENT_CLAIM: &str = "sdd_fitment";
/// The platform document's own condition on a module (`sdd-ingest`'s
/// `FITMENT_CONDITION_CLAIM`): the car's configuration SDD fits it on.
const FITMENT_CONDITION_CLAIM: &str = "sdd_fitment_condition";
/// The module SDD connects another through before reading it (`sdd-ingest`'s
/// `CONNECT_METHOD_CLAIM`): `module=BCM_SYSTEM_A;method=VIM_CONNECT_01`.
const CONNECT_METHOD_CLAIM: &str = "sdd_connect_method";
/// The platform document's `<module_code_name>` per module (`sdd-ingest`'s
/// `MODULE_CODE_CLAIM`), and SDD's two statements of which optional module
/// a car carries (`sdd-ingest`'s `presence.rs`, ADR-0046).
const MODULE_CODE_CLAIM: &str = "sdd_module_code";
/// The platform document's one-byte address of a module that has no CAN
/// identifiers of its own (`sdd-ingest`'s `PHYSICAL_ADDRESS_CLAIM`).
const PHYSICAL_ADDRESS_CLAIM: &str = diagnostic_environment::SDD_PHYSICAL_ADDRESS_CLAIM;
const DEFINITION_CONDITION_CLAIM: &str = "sdd_definition_condition";
/// By which of SDD's methods a DS2 module gives its fault memory (ADR-0029,
/// amendment of 2026-12-19): the method's name, as the `ds2` crate knows it.
const DS2_FAULT_MEMORY_METHOD_CLAIM: &str = "ds2_fault_memory_method";
const MENU_CONDITION_CLAIM: &str = "sdd_menu_condition";
/// What SDD's own list of cars states of one variant, in the words its menus
/// ask a car by (`sdd-ingest`'s `VARIANT_QUALIFIERS_CLAIM`; ADR-0036,
/// amendment of 2026-12-19, the second).
const VARIANT_QUALIFIERS_CLAIM: &str = "sdd_variant_qualifiers";

/// How a car's configuration is read (`sdd-ingest`'s `CCF_SCHEME_CLAIM`,
/// `ADR-0028`), and the value for one that comes in a single answer, behind
/// a list of its blocks.
const CCF_SCHEME_CLAIM: &str = "sdd_ccf_scheme";
pub const CCF_SCHEME_PAGED: &str = "vdf";

/// Manifests that ship with the application: the documented adapter route
/// bindings (ADR-0013), the X250 CCP connector route, the routes of the
/// buses of 2014 and later (ADR-0015), the K-line routes of the legacy buses
/// and the way each of their DS2 modules gives its fault memory (ADR-0029),
/// the route of the network-addressed MOST sub-network of the L319, L320 and
/// L322 of MY10 (ADR-0039), the two facts a normal-fixed identifier is
/// composed by (ADR-0017), and whom a car not named yet is asked for its
/// number (ADR-0049). They describe the adapter, public wiring
/// documentation and what SDD does on these buses, never SDD's content. Four
/// of them were this project's assumptions until 2026-12-19, when SDD's own
/// way settled them.
const BUILT_IN_MANIFESTS: [(&str, &str); 10] = [
    (
        "built-in:mongoose_jlr_route_bindings.json",
        include_str!("../../../fixtures/knowledge/documented/mongoose_jlr_route_bindings.json"),
    ),
    (
        "built-in:x250_ccp_route.json",
        include_str!("../../../fixtures/knowledge/documented/x250_ccp_route.json"),
    ),
    (
        "built-in:iso15765_normal_fixed_addressing.json",
        include_str!(
            "../../../fixtures/knowledge/documented/iso15765_normal_fixed_addressing.json"
        ),
    ),
    (
        "built-in:mongoose_jlr_relayed_routes.json",
        include_str!("../../../fixtures/knowledge/documented/mongoose_jlr_relayed_routes.json"),
    ),
    (
        "built-in:mongoose_jlr_network_addressed_routes.json",
        include_str!(
            "../../../fixtures/knowledge/documented/mongoose_jlr_network_addressed_routes.json"
        ),
    ),
    (
        "built-in:mongoose_jlr_kline_routes.json",
        include_str!("../../../fixtures/knowledge/documented/mongoose_jlr_kline_routes.json"),
    ),
    (
        "built-in:kline_fault_memory_methods.json",
        include_str!("../../../fixtures/knowledge/documented/kline_fault_memory_methods.json"),
    ),
    (
        "built-in:normal_fixed_tester_address.json",
        include_str!("../../../fixtures/knowledge/documented/normal_fixed_tester_address.json"),
    ),
    (
        "built-in:module_second_names.json",
        include_str!("../../../fixtures/knowledge/documented/module_second_names.json"),
    ),
    (
        "built-in:car_number_addresses.json",
        include_str!("../../../fixtures/knowledge/documented/car_number_addresses.json"),
    ),
];

/// At most this many per-manifest failures travel in a snapshot; the counts
/// are always complete.
const REPORTED_FAILURES: usize = 25;

/// Turn what the user stated into an F5 vehicle context. Empty strings mean
/// "not stated", never "any".
pub fn vehicle_context(input: &VehicleContextInput) -> VehicleContext {
    let text = |value: &str| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_string())
    };
    let optional = |value: &Option<String>| value.as_deref().and_then(text);
    let mut other = BTreeMap::new();
    if let Some(marker) = optional(&input.year_breakpoint) {
        other.insert(SDD_YEAR_BREAKPOINT_DIMENSION.to_string(), marker);
    }
    VehicleContext {
        vehicle_program: text(&input.vehicle_program),
        model_year: input.model_year,
        powertrain: optional(&input.powertrain),
        variant: optional(&input.variant),
        market: optional(&input.market),
        other,
        ..VehicleContext::default()
    }
}

/// One assembly JLR's IVS catalogue names for a module on this car, and
/// the parts it says belong inside it (ADR-0033). Knowledge about numbers:
/// nothing here is an instruction to change one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogueAssembly {
    /// The assembly part number, as the catalogue writes it.
    pub assembly: String,
    /// The identifier the catalogue says that assembly answers on, such as
    /// `F112` or `F113`.
    pub as_delivered: Option<String>,
    /// The date the catalogue itself carries.
    pub dated: Option<String>,
    /// `(identifier, part number, part type)`, in the catalogue's order.
    pub parts: Vec<(String, String, String)>,
}

/// One battery parameter a module can be asked for (ADR-0030).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatteryParameter {
    pub identifier: u16,
    /// SDD's own name for it.
    pub parameter: String,
    /// The same name in SDD's other languages, by SDD's code (ADR-0034,
    /// amended 2026-10-03); empty where the loaded data has none.
    pub name_texts: BTreeMap<String, String>,
    /// What it is for; the card groups by this.
    pub role: knowledge::BatteryRole,
    /// Whether it belongs on the card's face.
    pub headline: bool,
    /// The unit the data states, never one inferred from a name.
    pub unit: Option<String>,
}

/// One identification identifier a module can be asked for (ADR-0027).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentificationIdentifier {
    pub identifier: u16,
    /// SDD's own name for it, in English: the row's identity.
    pub parameter: String,
    /// The same name in SDD's other languages (ADR-0034, amended
    /// 2026-10-03), where the loaded data carries one for this identifier
    /// under this very name; empty otherwise.
    pub name_texts: BTreeMap<String, String>,
}

/// One mileage a module can be asked for (ADR-0024).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MileageIdentifier {
    pub identifier: u16,
    /// SDD's own name for the parameter.
    pub parameter: String,
    pub kind: mileage::MileageKind,
    /// The same name in SDD's other languages (ADR-0034, amended
    /// 2026-10-03); empty where the loaded data has none.
    pub name_texts: BTreeMap<String, String>,
}

/// SDD's wording for a fault code and its failure type byte, as far as the
/// library holds it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DtcDescription {
    pub description: Option<String>,
    pub description_scope: Option<String>,
    pub failure_type_text: Option<String>,
    /// The failure type wording by SDD language code, from the text
    /// database (`eng`, `rus`, …).
    pub failure_type_texts: BTreeMap<String, String>,
    /// Our own wording for the codes the standard defines, by interface
    /// language code (`dtc_text`, `ADR-0025`); `eng` is never here, because
    /// English stays `description`. Empty for a manufacturer's code.
    pub description_texts: BTreeMap<String, String>,
    /// SDD's own description in its other languages, by SDD's language code
    /// (`rus`), chosen with the same scope as `description` — the module's
    /// entry when that is what the English is, the generic one otherwise —
    /// and absent when that language has no entry of that scope
    /// (`ADR-0034`, amended). Empty for a library issued without the pack.
    pub description_data_texts: BTreeMap<String, String>,
    /// The help for this code on this car, line by line as the screen shows
    /// it: possible causes, actions required, monitoring conditions — SDD's
    /// own English, unchanged (`ADR-0034`). Empty when the loaded data holds
    /// none, or when it holds several and the vehicle is not described
    /// closely enough to choose between them.
    pub help: Vec<String>,
    /// The same screen in SDD's other languages, by SDD's language code
    /// (`rus`), each list the same length and order as `help`: a line is
    /// joined to its English by the mnemonic's name, and a name the other
    /// language's screen lacks keeps the English on that line. Empty for a
    /// library issued without the Russian pack.
    pub help_texts: BTreeMap<String, Vec<String>>,
    /// Why there is no help, when the reason is worth saying.
    pub help_note: Option<String>,
    /// The library file may hold help for this code, and it was not read:
    /// `describe_dtc_at_once` leaves it for whoever asks to see it.
    pub help_pending: bool,
}

/// One help screen SDD gives a car for a code: what a car must be to be given
/// it, which fault type it answers, and the screen's name.
#[derive(Debug)]
struct HelpSelection {
    applicability: knowledge::Applicability,
    fault_type: Option<String>,
    screen: String,
}

/// A help screen's items: each the mnemonic's name and its text.
type ScreenItems = Vec<(String, String)>;
/// A code's descriptions: each the module it is scoped to, when it is, and
/// its text.
type ScopedTexts = Vec<(Option<String>, String)>;
/// Screen name → SDD language code → that screen's items in that language.
type ScreenItemsByLanguage = BTreeMap<String, BTreeMap<String, ScreenItems>>;

/// Fault-code wording indexed at load: descriptions by `DTC-<code>` entity,
/// each with the module it is scoped to when it is, and failure-type wording
/// by `FTB-<number>`.
#[derive(Debug, Default)]
struct DtcIndex {
    descriptions: BTreeMap<String, ScopedTexts>,
    /// `DTC-<code>` → SDD language code → the same descriptions from the
    /// pack in that language (`ADR-0034`, amended).
    descriptions_in: BTreeMap<String, BTreeMap<String, ScopedTexts>>,
    failure_types: BTreeMap<String, String>,
    /// `FTB-<n>` → language code → wording, from the text database.
    failure_type_texts: BTreeMap<String, BTreeMap<String, String>>,
    /// `DTC-<code>` → the help screens the data offers for it.
    help: BTreeMap<String, Vec<HelpSelection>>,
    /// `DTC-<code>` → screen name → what that screen says, line by line.
    help_screens: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    /// `DTC-<code>` → screen name → the screen's items, each the mnemonic's
    /// name and its text on one line. Present in libraries exported since
    /// 2026-09-12; absent before, when `help_screens` alone is used.
    help_screen_items: BTreeMap<String, BTreeMap<String, ScreenItems>>,
    /// `DTC-<code>` → screen name → SDD language code → the same screen's
    /// items in that language, from the pack SDD ships in it (`ADR-0034`;
    /// libraries exported since 2026-09-13). Joined to the English by name.
    help_screen_items_in: BTreeMap<String, ScreenItemsByLanguage>,
}

/// The codes whose wording is words: the names of texts taken out, and a code
/// left with none of its own. Copies packed before 2026-12-17 carry them.
fn words_only(descriptions: &mut BTreeMap<String, ScopedTexts>) {
    descriptions.retain(|_, wordings| {
        wordings.retain(|(_, wording)| !names_a_text(wording));
        !wordings.is_empty()
    });
}

/// Split a screen claim's remainder into the screen's name and the language
/// the text is in: `FLT_TYPE_17_X_001` is English, `FLT_TYPE_17_X_001.rus`
/// is Russian. A screen name carries no dot, so the last dot is the split.
fn screen_and_language(remainder: &str) -> (&str, Option<&str>) {
    match remainder.rsplit_once('.') {
        Some((screen, language)) if !language.is_empty() => (screen, Some(language)),
        _ => (remainder, None),
    }
}

/// Everything indexed in one pass over the store after a load.
#[derive(Default)]
struct Indexes {
    catalogue: VehicleCatalogueSnapshot,
    dtc_index: DtcIndex,
    /// Module family → language code → SDD's name; ISO 14229 wording first,
    /// the earlier text family only where the former has none.
    module_names: BTreeMap<String, BTreeMap<String, String>>,
    vin_tables: VinTables,
    /// The catalogue's identifiers qualified to nothing (ADR-0044): what a
    /// module may be asked for beyond its own list. They depend on no car.
    generic_identifiers: Vec<ReadableIdentifier>,
}

/// The routes worked out for the car in front of us. Working one out reads
/// everything the library holds of the module, and every read of a check asked
/// for three of them anew: up to 40 MB walked through for the engine
/// controller, the module the first tester's laptop stood still on for seven
/// seconds and more in every session (2026-12-17). A route turns on the car,
/// the module, the service and what is loaded, so it is worked out once and
/// kept until one of those is another.
#[derive(Default)]
struct KnownRoutes {
    car: VehicleContext,
    /// By module, then by capability.
    routes: BTreeMap<String, BTreeMap<String, Route>>,
    /// What is known of the car in the words SDD's lists ask by, and what
    /// each of its modules may be read by.
    qualifiers: Option<conditions::CarQualifiers>,
    read_by: BTreeMap<String, Arc<live_list::ReadBy>>,
}

/// A module's route for one capability: what the resolver made of it.
pub type Route = Result<Arc<DiagnosticEnvironmentResolution>, QueryError>;

/// A resolution as it is kept: the route and the proofs of the route. The two
/// lists that place the module on this car name every record of the module,
/// thousands for the engine controller, and no read asks for them; one proof
/// of each stays.
fn for_keeping(mut resolution: DiagnosticEnvironmentResolution) -> DiagnosticEnvironmentResolution {
    let long_lists = match &mut resolution {
        DiagnosticEnvironmentResolution::Resolved(plan) => [
            Some(&mut plan.vehicle_applicability.evidence),
            Some(&mut plan.ecu_family.evidence),
        ],
        DiagnosticEnvironmentResolution::Indeterminate { partial, .. }
        | DiagnosticEnvironmentResolution::Conflict { partial, .. } => [
            partial
                .vehicle_applicability
                .as_mut()
                .map(|field| &mut field.evidence),
            partial.ecu_family.as_mut().map(|field| &mut field.evidence),
        ],
    };
    for proofs in long_lists.into_iter().flatten() {
        proofs.truncate(1);
        proofs.shrink_to_fit();
    }
    resolution
}

/// The loaded knowledge and an honest account of how it was loaded.
pub struct KnowledgeLibrary {
    store: KnowledgeStore,
    snapshot: LibrarySnapshot,
    indexes: Indexes,
    routes: Mutex<KnownRoutes>,
    /// A library read from one file (`ADR-0048`): what of it is in.
    pack: Option<PackState>,
}

/// A library file being read by the car (`ADR-0048`, decision 5): the global
/// and common pieces at load, a programme's piece when that car is described,
/// and the help of a code when the code is shown.
struct PackState {
    file: pack::PackFile,
    /// Names of the pieces already read into the store.
    loaded: BTreeSet<String>,
    /// The model choice, the module names and the codes' wording, from the
    /// whole library.
    overview: Option<pack::Overview>,
    /// The codes' help, read off the file a code at a time. Shared, so that
    /// whoever reads one does not hold the library meanwhile.
    help: Arc<HelpShelf>,
    /// Whether the codes' wording has moved from the overview into the
    /// indexes, where it lives from then on.
    wording_taken: bool,
}

/// The codes' wording a library file carries from the whole library.
struct DtcWording {
    descriptions: BTreeMap<String, ScopedTexts>,
    descriptions_in: BTreeMap<String, BTreeMap<String, ScopedTexts>>,
    failure_types: BTreeMap<String, String>,
    failure_type_texts: BTreeMap<String, BTreeMap<String, String>>,
}

/// The name a library file gives a programme's piece (`ADR-0048`).
const PROGRAMME_PIECE: &str = "programme/";

fn programme_piece(programme: &str) -> String {
    format!("{PROGRAMME_PIECE}{}", programme.trim().to_ascii_uppercase())
}

/// The help of a library file, taken off it a code at a time (`ADR-0048`,
/// amended 2026-12-16). It is most of the library, and until then the first
/// code of a check had all of it read and held: on the first tester's laptop
/// the check stood still for 81 seconds over it.
pub struct HelpShelf {
    file: pack::PackFile,
    /// The modules whose words stand under another name as well
    /// (`ADR-0037`, amended 2026-12-19).
    names: BTreeMap<String, Vec<String>>,
    /// What was read, by code, indexed as the store's help is. Not held while
    /// the file is being read: a check under way looks in here at every code,
    /// and must not wait for the help somebody opened beside it.
    read: Mutex<BTreeMap<String, Arc<DtcIndex>>>,
}

impl HelpShelf {
    fn of(file: pack::PackFile, names: BTreeMap<String, Vec<String>>) -> Self {
        Self {
            file,
            names,
            read: Mutex::default(),
        }
    }

    /// The pieces this code's help is in, every language: those of its own
    /// bucket, or the one piece a file packed before 2026-12-16 keeps nearly
    /// everything in.
    fn pieces_for(&self, entity: &str) -> Vec<&pack::Piece> {
        let in_bucket = |bucket: &str| {
            self.file
                .pieces_of(pack::PieceKind::Help)
                .filter(|piece| piece.bucket.as_deref() == Some(bucket))
                .collect::<Vec<_>>()
        };
        let own = in_bucket(&pack::help_bucket(entity));
        if own.is_empty() {
            in_bucket(pack::OTHER_BUCKET)
        } else {
            own
        }
    }

    /// This code's help as it was read; `None` when nobody has asked for it
    /// and the file may hold some.
    fn at_hand(&self, entity: &str) -> Option<Arc<DtcIndex>> {
        let read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(index) = read.get(entity) {
            return Some(Arc::clone(index));
        }
        drop(read);
        self.pieces_for(entity).is_empty().then(Arc::default)
    }

    /// This code's help off the file, kept for the next time. Only the
    /// manifests that name the code are taken in; a piece that cannot be read
    /// is left out, and the code has no help in that language. When none can
    /// be, that is an error and is not kept: a library that was not read is not
    /// one that says nothing.
    fn read_off(&self, entity: &str) -> Result<Arc<DtcIndex>, String> {
        let named = format!("\"{entity}\"");
        let mut index = DtcIndex::default();
        let pieces = self.pieces_for(entity);
        let mut failures = Vec::new();
        for piece in &pieces {
            let read = self.file.for_each_manifest(piece, |_, text| {
                if !text.contains(&named) {
                    return;
                }
                let Ok(batch) = serde_json::from_str::<IngestionBatch>(text) else {
                    return;
                };
                for record in batch.records.iter().filter(|one| one.entity.id == entity) {
                    index_help_record(&mut index, record);
                }
            });
            failures.extend(read.err());
        }
        if !pieces.is_empty() && failures.len() == pieces.len() {
            return Err(failures.join("; "));
        }
        let index = Arc::new(index);
        self.read
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(entity.to_string(), Arc::clone(&index));
        Ok(index)
    }

    /// SDD's help for a code on this car, read off the file the first time, or
    /// why the file could not be read.
    pub fn help_for(
        &self,
        code: &str,
        failure_type: u8,
        module: &str,
        context: &VehicleContext,
    ) -> Result<DtcHelpText, String> {
        let entity = format!("DTC-{code}");
        let index = match self.at_hand(&entity) {
            Some(index) => index,
            None => self.read_off(&entity)?,
        };
        let own = [module.to_string()];
        let names = self.names.get(module).map_or(&own[..], Vec::as_slice);
        Ok(help_in(&index, &entity, failure_type, names, context))
    }
}

impl DtcDescription {
    /// The same description with this help.
    fn with(self, help: DtcHelpText) -> Self {
        Self {
            help: help.lines,
            help_texts: help.texts,
            help_note: help.note,
            help_pending: false,
            ..self
        }
    }
}

/// SDD's help for one code on one car.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DtcHelpText {
    /// `DtcDescription::help`.
    pub lines: Vec<String>,
    /// `DtcDescription::help_texts`.
    pub texts: BTreeMap<String, Vec<String>>,
    /// `DtcDescription::help_note`.
    pub note: Option<String>,
}

impl Default for KnowledgeLibrary {
    fn default() -> Self {
        Self::built_in()
    }
}

impl KnowledgeLibrary {
    /// Only the manifests built into the application.
    pub fn built_in() -> Self {
        let mut library = Self {
            store: KnowledgeStore::new(),
            indexes: Indexes::default(),
            routes: Mutex::default(),
            pack: None,
            snapshot: LibrarySnapshot {
                issue: None,
                state: LibraryState::NotLoaded,
                directory: None,
                manifests_loaded: 0,
                manifests_failed: 0,
                sources: 0,
                records: 0,
                failures: Vec::new(),
                message: String::new(),
            },
        };
        for (name, text) in BUILT_IN_MANIFESTS {
            library.ingest_text(name, text);
        }
        library.refresh_counts();
        library.snapshot.message = NO_LIBRARY_YET.to_string();
        library
    }

    /// Built-in manifests plus every manifest or manifest bundle found
    /// directly in `directory`, packed (`.json.gz`) or not (`.json`). A file that fails is reported and skipped; the
    /// rest still load, because a library with one bad file is not an empty
    /// library. The issue stamp is reported, not enforced: this is the loader
    /// for tools, examples and tests.
    pub fn load_directory(directory: &Path) -> Self {
        Self::load_directory_with(
            directory,
            &issue::today_utc(),
            issue::TRUSTED_ISSUER_KEYS,
            false,
        )
    }

    /// The application's loader (ADR-0019): the directory is ingested only
    /// if its stamp is present, signed by a trusted key, matches every
    /// bundle and is not past its date. Otherwise the built-in data stays,
    /// the state is `Failed`, and the issue says why.
    pub fn load_issued_directory(directory: &Path) -> Self {
        Self::load_directory_with(
            directory,
            &issue::today_utc(),
            issue::TRUSTED_ISSUER_KEYS,
            true,
        )
    }

    /// The loader with its date and trusted keys supplied, for tests.
    pub fn load_directory_with(
        directory: &Path,
        today: &str,
        trusted_keys: &[&str],
        enforce_issue: bool,
    ) -> Self {
        Self::load_directory_from(
            directory,
            today,
            trusted_keys,
            enforce_issue,
            &manifest_file::open,
        )
    }

    /// The loader with the way a file is opened supplied: a test opens a
    /// file differently the second time, to show that a library changed
    /// while it is read is discarded (ADR-0040).
    pub(crate) fn load_directory_from(
        directory: &Path,
        today: &str,
        trusted_keys: &[&str],
        enforce_issue: bool,
        open: &dyn Fn(&Path) -> std::io::Result<Box<dyn std::io::Read>>,
    ) -> Self {
        let mut library = Self::built_in();
        library.snapshot.directory = Some(directory.display().to_string());
        // A file was chosen, not a folder: the library's own, or the archive
        // it was sent in, which is opened without unpacking it.
        if directory.is_file() {
            let load = match directory.extension().and_then(|value| value.to_str()) {
                Some(extension) if extension.eq_ignore_ascii_case(pack::PACK_EXTENSION) => {
                    Self::load_pack_into
                }
                _ => Self::load_archive_into,
            };
            return load(library, directory, today, trusted_keys, enforce_issue);
        }

        let entries = match std::fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) => {
                library.snapshot.state = LibraryState::Failed;
                library.snapshot.message = match error.kind() {
                    std::io::ErrorKind::NotFound => archive::NOTHING_THERE.to_string(),
                    _ => format!("Cannot read {}: {error}", directory.display()),
                };
                return library;
            }
        };
        let paths: Vec<std::path::PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .collect();
        // A folder holding a library file is loaded from it (ROADMAP item 6),
        // whatever else lies beside it.
        if let Some(pack) = paths.iter().find(|path| {
            path.extension().and_then(|value| value.to_str()) == Some(pack::PACK_EXTENSION)
        }) {
            return Self::load_pack_into(library, pack, today, trusted_keys, enforce_issue);
        }
        // A manifest is JSON, packed or not (ADR-0023); the rule that keeps
        // a Mac's AppleDouble sidecars out of the count lives with it.
        let mut files: Vec<_> = paths
            .into_iter()
            .filter(|path| {
                path.file_name()
                    .and_then(|value| value.to_str())
                    .is_some_and(|name| {
                        manifest_file::is_manifest(name) && name != ISSUE_STAMP_FILE
                    })
            })
            .collect();
        files.sort();
        let stamp = std::fs::read_to_string(directory.join(ISSUE_STAMP_FILE))
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
        // Nothing of a library here, nor a card: another folder was chosen.
        if files.is_empty() && stamp.is_none() {
            library.snapshot.state = LibraryState::Failed;
            library.snapshot.message = archive::NO_LIBRARY_IN_FOLDER.to_string();
            return library;
        }

        // First pass (ADR-0040): every file hashed as it streams past and
        // checked to be JSON, and its text not kept. The stamp covers what a
        // manifest says, not how it is packed, so a packed one is hashed as
        // it is decompressed.
        let mut scanned = Vec::new();
        for path in &files {
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("manifest")
                .to_string();
            match open(path).and_then(manifest_stream::scan) {
                Ok(scan) => scanned.push((name, path.as_path(), scan)),
                Err(error) => library.record_failure(&name, &error.to_string()),
            }
        }
        let digests: Vec<issue::BundleDigest> = scanned
            .iter()
            .map(|(name, _, scan)| issue::BundleDigest {
                name: name.clone(),
                sha256: scan.sha256.clone(),
                embedded_code: issue::embedded_issue_code(&scan.head),
            })
            .collect();
        let mut verdict = issue::verify_digests(stamp.as_ref(), &digests, trusted_keys, today);
        if enforce_issue {
            let accepted = verdict
                .as_ref()
                .is_some_and(|issue| issue.integrity == LibraryIssueIntegrity::Matches);
            if !accepted {
                let issue = verdict.take().unwrap_or(LibraryIssue {
                    issued_to: String::new(),
                    issued_on: String::new(),
                    issue_code: String::new(),
                    valid_until: String::new(),
                    days_left: -1,
                    issuer: String::new(),
                    edition: LibraryEdition::Free,
                    integrity: LibraryIssueIntegrity::NoStamp,
                });
                library.snapshot.message = refusal_message(&issue);
                library.snapshot.issue = Some(issue);
                library.snapshot.state = LibraryState::Failed;
                return library;
            }
        }
        // Second pass: one manifest at a time, each handed to the ingest as
        // it is read and dropped before the next; the bytes are hashed again,
        // and a file that no longer matches its first reading discards the
        // whole load rather than leave part of a changed copy in.
        for (name, path, scan) in &scanned {
            if let Some(error) = &scan.json_error {
                library.record_failure(name, &format!("not valid JSON: {error}"));
                continue;
            }
            let mut failures = Vec::new();
            let read =
                match open(path) {
                    Ok(reader) => manifest_stream::for_each_manifest(reader, |index, text| {
                        match library.store.ingest(&LibraryManifestAdapter, text) {
                            Ok(_) => library.snapshot.manifests_loaded += 1,
                            Err(error) => failures.push((index, error.to_string())),
                        }
                    }),
                    Err(error) => Err(error.to_string()),
                };
            match read {
                Ok((count, sha256)) if sha256 == scan.sha256 => {
                    library.record_manifest_failures(name, count, failures)
                }
                _ => return library.changed_while_reading(verdict),
            }
        }
        library.snapshot.issue = verdict;
        library.finish_directory_load(files.len());
        library
    }

    /// A library file (ROADMAP item 6): the card names the file by the
    /// SHA-256 of its contents, and the contents name every piece by the
    /// SHA-256 of its packed bytes, so each piece is checked before anything
    /// of it is ingested; a piece that is not the contents' own leaves
    /// nothing of the file loaded, as a changed bundle does.
    fn load_pack_into(
        library: Self,
        path: &Path,
        today: &str,
        trusted_keys: &[&str],
        enforce_issue: bool,
    ) -> Self {
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or(pack::PACK_FILE_NAME)
            .to_string();
        let card = std::fs::read_to_string(path.with_file_name(ISSUE_STAMP_FILE)).ok();
        Self::load_opened_pack_into(
            library,
            &name,
            pack::PackFile::open(path),
            card.as_deref(),
            today,
            trusted_keys,
            enforce_issue,
        )
    }

    /// The archive a library is sent in (`ADR-0048`, amended 2026-12-20). Its
    /// card is asked the same of it as of a folder's; what is wrong with the
    /// archive itself is said in a sentence of its own.
    fn load_archive_into(
        mut library: Self,
        path: &Path,
        today: &str,
        trusted_keys: &[&str],
        enforce_issue: bool,
    ) -> Self {
        match archive::read(path) {
            Ok(sent) => Self::load_opened_pack_into(
                library,
                &sent.name,
                pack::PackFile::from_bytes(sent.library),
                sent.card.as_deref(),
                today,
                trusted_keys,
                enforce_issue,
            ),
            Err(message) => {
                library.snapshot.state = LibraryState::Failed;
                library.snapshot.message = message;
                library
            }
        }
    }

    /// A library file that was opened, under the card that came with it.
    fn load_opened_pack_into(
        mut library: Self,
        name: &str,
        pack: std::io::Result<pack::PackFile>,
        card: Option<&str>,
        today: &str,
        trusted_keys: &[&str],
        enforce_issue: bool,
    ) -> Self {
        let pack = match pack {
            Ok(pack) => pack,
            Err(error) => {
                library.record_failure(name, &error.to_string());
                library.finish_directory_load(1);
                return library;
            }
        };
        let stamp = card.and_then(|text| serde_json::from_str::<serde_json::Value>(text).ok());
        let digests = [issue::BundleDigest {
            name: name.to_string(),
            sha256: pack.contents_sha256.clone(),
            embedded_code: None,
        }];
        let mut verdict = issue::verify_digests(stamp.as_ref(), &digests, trusted_keys, today);
        if enforce_issue {
            let accepted = verdict
                .as_ref()
                .is_some_and(|issue| issue.integrity == LibraryIssueIntegrity::Matches);
            if !accepted {
                let issue = verdict.take().unwrap_or(LibraryIssue {
                    issued_to: String::new(),
                    issued_on: String::new(),
                    issue_code: String::new(),
                    valid_until: String::new(),
                    days_left: -1,
                    issuer: String::new(),
                    edition: LibraryEdition::Free,
                    integrity: LibraryIssueIntegrity::NoStamp,
                });
                library.snapshot.message = refusal_message(&issue);
                library.snapshot.issue = Some(issue);
                library.snapshot.state = LibraryState::Failed;
                return library;
            }
        }
        // Read by the car (ADR-0048, decision 5): what is needed before a car
        // is known now - the overview, the VIN tables, what no programme is
        // tied to - and the rest when a car is described or a code is shown.
        let mut overview = match pack.overview() {
            Ok(overview) => overview,
            Err(_) => return library.changed_while_reading(verdict),
        };
        if let Some(overview) = overview.as_mut() {
            let programmes = std::mem::take(&mut overview.catalogue.programmes);
            overview.catalogue.programmes = one_entry_per_programme(programmes);
            for entry in &mut overview.catalogue.programmes {
                entry.markers = without_gaps(std::mem::take(&mut entry.markers));
            }
            words_only(&mut overview.descriptions);
            overview.descriptions_in.retain(|_, languages| {
                words_only(languages);
                !languages.is_empty()
            });
        }
        let mut loaded = BTreeSet::new();
        let first: Vec<pack::Piece> = pack
            .contents
            .pieces
            .iter()
            .filter(|piece| {
                matches!(
                    piece.kind,
                    pack::PieceKind::Global | pack::PieceKind::Common
                )
            })
            .cloned()
            .collect();
        for piece in &first {
            if !library.read_piece(&pack, piece) {
                return library.changed_while_reading(verdict);
            }
            loaded.insert(piece.name.clone());
        }
        let pieces = pack.contents.pieces.len();
        library.pack = Some(PackState {
            help: Arc::new(HelpShelf::of(pack.clone(), library.store.second_names())),
            file: pack,
            loaded,
            overview,
            wording_taken: false,
        });
        library.snapshot.issue = verdict;
        library.finish_directory_load(pieces);
        library
    }

    /// One piece of a library file into the store; `false` when the piece is
    /// not the one the contents name, and nothing of it is read.
    fn read_piece(&mut self, pack: &pack::PackFile, piece: &pack::Piece) -> bool {
        let mut failures = Vec::new();
        let store = &mut self.store;
        let snapshot = &mut self.snapshot;
        let read = pack.for_each_manifest(piece, |index, text| {
            match store.ingest(&LibraryManifestAdapter, text) {
                Ok(_) => snapshot.manifests_loaded += 1,
                Err(error) => failures.push((index, error.to_string())),
            }
        });
        match read {
            Ok(count) => {
                self.record_manifest_failures(&piece.name, count, failures);
                true
            }
            Err(_) => false,
        }
    }

    /// For a library read from one file, read the described car's programme
    /// in (`ADR-0048`, decision 5); for a folder, and for a programme already
    /// in or not in the file, nothing happens. `true` when something was read.
    /// A piece that is not the one the contents name is recorded as a
    /// failure, and the car is described from what is in.
    pub fn ensure_programme(&mut self, programme: &str) -> bool {
        let name = programme_piece(programme);
        let Some(state) = self.pack.as_mut() else {
            return false;
        };
        if !state.loaded.insert(name.clone()) {
            return false;
        }
        let Some(piece) = state.file.piece(&name).cloned() else {
            return false;
        };
        let file = state.file.clone();
        if !self.read_piece(&file, &piece) {
            // Of a copy that comes in parts it has not come yet, and is read
            // in once it has (`ADR-0050`).
            if file.comes_in_parts() {
                if let Some(state) = self.pack.as_mut() {
                    state.loaded.remove(&name);
                }
                return false;
            }
            self.record_failure(
                &piece.name,
                "this part of the library file is not the one its contents name; the car is described without it",
            );
        }
        self.refresh_counts();
        true
    }

    /// The part of this library a car of `programme` waits for (`ADR-0050`):
    /// the contents name it and it has not come yet, or what came is not it.
    /// Nothing where the whole library is here, or holds no such programme.
    pub fn awaited_part(&self, programme: &str) -> Option<LibraryPart> {
        let state = self.pack.as_ref()?;
        let piece = state.file.piece(&programme_piece(programme))?;
        (state.file.comes_in_parts() && state.file.piece_bytes(piece).is_err())
            .then(|| server_copy::part_of(piece))
    }

    /// Only the described car's part of a library file stays in (the owner,
    /// 2026-12-21, «Так, лише поточне»): what other programmes brought is let
    /// go and this one read in, so that a session of many cars holds one
    /// car's part and not all of theirs - 417 MB for the first car and up to
    /// 175 MB more for each further one until then. For a folder, and for a
    /// file holding nothing but this car's part, it is `ensure_programme`.
    /// `true` when the store changed.
    pub fn keep_only_programme(&mut self, programme: &str) -> bool {
        self.keep_only_programmes(&[programme])
    }

    /// The same for the car in hand and another beside it, whose kept session
    /// is being looked at (`ADR-0049`, amended 2026-12-31): two cars' parts at
    /// the most, however many are looked at one after another.
    pub fn keep_only_programmes(&mut self, programmes: &[&str]) -> bool {
        let names: Vec<String> = programmes.iter().map(|one| programme_piece(one)).collect();
        let others = self.pack.as_ref().is_some_and(|state| {
            state.loaded.iter().any(|loaded| {
                loaded.starts_with(PROGRAMME_PIECE)
                    && !names.contains(loaded)
                    && state.file.piece(loaded).is_some()
            })
        });
        if others {
            self.release_programmes();
        }
        let mut read = false;
        for programme in programmes {
            read |= self.ensure_programme(programme);
        }
        if others && !read {
            // Nothing of theirs in the file: the counts and the routes are the
            // store's as it stands now.
            self.refresh_counts();
        }
        read || others
    }

    /// The store as the file's opening left it: the built-in data, then the
    /// pieces no programme is tied to, read again. Every programme's part
    /// goes with the store it was read into.
    fn release_programmes(&mut self) {
        let Some(state) = self.pack.as_mut() else {
            return;
        };
        state
            .loaded
            .retain(|name| !name.starts_with(PROGRAMME_PIECE));
        let file = state.file.clone();
        let fresh = Self::built_in();
        self.store = fresh.store;
        self.snapshot.manifests_loaded = fresh.snapshot.manifests_loaded;
        self.snapshot.manifests_failed = fresh.snapshot.manifests_failed;
        self.snapshot.failures = fresh.snapshot.failures;
        let base: Vec<pack::Piece> = file
            .contents
            .pieces
            .iter()
            .filter(|piece| {
                matches!(
                    piece.kind,
                    pack::PieceKind::Global | pack::PieceKind::Common
                )
            })
            .cloned()
            .collect();
        for piece in &base {
            if !self.read_piece(&file, piece) {
                self.record_failure(
                    &piece.name,
                    "this part of the library file is not the one its contents name; the car is described without it",
                );
            }
        }
    }

    /// The overview the packer writes into a library file (`ADR-0048`): the
    /// model choice and the module names this library offers.
    pub fn overview(&self) -> pack::Overview {
        let dtc = &self.indexes.dtc_index;
        pack::Overview {
            catalogue: self.indexes.catalogue.clone(),
            module_names: self.indexes.module_names.clone(),
            descriptions: dtc.descriptions.clone(),
            descriptions_in: dtc.descriptions_in.clone(),
            failure_types: dtc.failure_types.clone(),
            failure_type_texts: dtc.failure_type_texts.clone(),
        }
    }

    /// What a load becomes when a file changed between its two readings
    /// (ADR-0040): nothing from the folder, as for a copy that no longer
    /// matches its stamp.
    fn changed_while_reading(self, verdict: Option<LibraryIssue>) -> Self {
        let mut library = Self::built_in();
        library.snapshot.directory = self.snapshot.directory;
        library.snapshot.state = LibraryState::Failed;
        match verdict {
            Some(mut issue) => {
                issue.integrity = LibraryIssueIntegrity::Mismatch;
                library.snapshot.message = refusal_message(&issue);
                library.snapshot.issue = Some(issue);
            }
            None => {
                library.snapshot.message = "A file changed while the library was being read; nothing of it was loaded. Load it again.".to_string();
            }
        }
        library
    }

    /// Built-in manifests plus the given `(name, text)` manifests, for callers
    /// that hold the JSON already. Used by tests and by tooling.
    pub fn from_manifests<'a>(manifests: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let mut library = Self::built_in();
        let mut count = 0usize;
        for (name, text) in manifests {
            count += 1;
            library.ingest_text(name, text);
        }
        library.finish_directory_load(count);
        library
    }

    pub fn snapshot(&self) -> &LibrarySnapshot {
        &self.snapshot
    }

    pub fn store(&self) -> &KnowledgeStore {
        &self.store
    }

    /// The programmes, markers and engines a vehicle can be described with.
    pub fn catalogue(&self) -> &VehicleCatalogueSnapshot {
        &self.indexes.catalogue
    }

    /// SDD's name for a module family in a language (`eng`, `rus`, `deu`,
    /// …), exactly as the text database has it. A programme-decorated
    /// mnemonic such as `LR_ABS_L316` is looked up as `ABS` when it has no
    /// entry of its own; nothing else is inferred.
    pub fn module_name(&self, mnemonic: &str, language: &str) -> Option<String> {
        let lookup = |key: &str| {
            self.indexes
                .module_names
                .get(key)
                .and_then(|names| names.get(language))
                .cloned()
        };
        lookup(mnemonic).or_else(|| {
            let base = base_mnemonic(mnemonic);
            (base != mnemonic).then(|| lookup(base)).flatten()
        })
    }

    /// Every language's name for a module family, by SDD language code.
    pub fn module_names(&self, mnemonic: &str) -> BTreeMap<String, String> {
        let lookup = |key: &str| self.indexes.module_names.get(key).cloned();
        lookup(mnemonic)
            .or_else(|| {
                let base = base_mnemonic(mnemonic);
                (base != mnemonic).then(|| lookup(base)).flatten()
            })
            .unwrap_or_default()
    }

    /// Whether the loaded data holds SDD's VIN tables at all.
    pub fn has_vin_tables(&self) -> bool {
        !self.indexes.vin_tables.is_empty()
    }

    /// Decode a VIN with SDD's tables; the snapshot says what was and was
    /// not established. Where the tables name the programme and its engine
    /// in words, and those words fit exactly one engine code the loaded data
    /// qualifies that programme by, the code is suggested for the person to
    /// confirm — and its variant, where the data splits that engine by the
    /// displacement the words carry.
    ///
    /// The programme is the list's name for it, where the tables have
    /// another (`car_number::listed_programme`): the S-Type.
    pub fn decode_vin(&self, vin: &str) -> VinDecodeSnapshot {
        let mut decoded = self.indexes.vin_tables.decode(vin);
        if let Some(entry) = decoded
            .program
            .as_deref()
            .and_then(|program| car_number::listed_programme(&self.indexes.catalogue, program))
        {
            decoded.program = Some(entry.program.clone());
        }
        // A row SDD wrote for two programmes that has no part for this one
        // (`vin::programme_parts`) speaks of other cars: nothing is
        // suggested from it.
        let engine = decoded
            .attributes
            .iter()
            .find(|attribute| attribute.name == "Engine")
            .map(|attribute| attribute.value.clone())
            .filter(|value| vin::programme_parts(value).is_none());
        if let (Some(program), Some(engine)) = (decoded.program.as_deref(), engine) {
            if let Some(entry) = self
                .indexes
                .catalogue
                .programmes
                .iter()
                .find(|entry| entry.program == program)
            {
                decoded.suggested_powertrain =
                    engine_suggestion::suggest_powertrain(&entry.powertrains, &engine);
                if let Some(code) = &decoded.suggested_powertrain {
                    let variants = entry
                        .variants_by_powertrain
                        .iter()
                        .find(|pair| &pair.powertrain == code)
                        .map(|pair| pair.variants.as_slice())
                        .unwrap_or(&[]);
                    decoded.suggested_variant =
                        engine_suggestion::suggest_variant(variants, &engine);
                }
            }
        }
        decoded
    }

    /// Whom to ask for the number of a car nobody has named, in SDD's order
    /// (ADR-0049). The list ships with the application: it is there before
    /// any library is.
    pub fn car_number_steps(&self) -> Vec<car_number::CarNumberStep> {
        car_number::steps(&self.store)
    }

    /// The car a decoded number belongs to, as the survey takes it.
    pub fn car_of(&self, decoded: &VinDecodeSnapshot) -> Option<VehicleContextInput> {
        car_number::car_on_the_list(&self.indexes.catalogue, decoded)
    }

    /// The number the bench's car answers with: one the loaded tables read
    /// as the car described, or `None` where they hold none for it.
    pub fn example_number(&self, car: &VehicleContextInput) -> Option<String> {
        let entry =
            car_number::listed_programme(&self.indexes.catalogue, car.vehicle_program.trim())?;
        let marker = entry
            .markers
            .iter()
            .find(|marker| Some(&marker.marker) == car.year_breakpoint.as_ref())?;
        let from = marker.model_year_from?;
        // The tables may begin a programme a year after its platform does.
        let to = marker.model_year_to.unwrap_or(from.saturating_add(2));
        self.indexes.vin_tables.example_of_year(
            car_number::name_in_the_tables(&entry.program),
            car.model_year,
            from..=to,
            &self.engines_of(car),
        )
    }

    /// The engines the data qualify anything by on this car in these years: an
    /// XF of 2008 has none of those the programme was given later.
    fn engines_of(&self, car: &VehicleContextInput) -> Vec<String> {
        let mut context = vehicle_context(car);
        context.powertrain = None;
        let engines_named = |record: &KnowledgeRecord| {
            record.entity.kind == EntityKind::EcuFamily
                && matches!(
                    record.applicability.powertrain,
                    DimensionConstraint::OneOf { .. }
                )
        };
        let engines: BTreeSet<&String> = self
            .store
            .of_vehicle(&context, engines_named)
            .filter_map(|(record, _)| match &record.applicability.powertrain {
                DimensionConstraint::OneOf { values } => Some(values),
                _ => None,
            })
            .flatten()
            .collect();
        engines.into_iter().cloned().collect()
    }

    /// SDD's wording for a fault code as read from `module`: the module-scoped
    /// entry when one exists, otherwise the programme-independent one, plus
    /// the failure type byte's wording. Absent wording stays absent, and the
    /// name of a text nobody has is no wording (`names_a_text`).
    ///
    /// The module's entry stands under its own name or under the second one
    /// SDD gives it (`ADR-0037`, amended 2026-12-19).
    pub fn describe_dtc(&self, code: &str, failure_type: u8, module: &str) -> DtcDescription {
        let names = self.store.names_in_words(module);
        let of_the_module = |entries: &[(Option<String>, String)]| {
            names.iter().find_map(|name| {
                entries
                    .iter()
                    .find(|(scope, _)| scope.as_deref() == Some(name.as_str()))
                    .map(|(_, text)| text.clone())
            })
        };
        // A code that is a bare number is one module's own: the same number
        // is the driver's air bag in one module of a car and a seat motor in
        // another, and a wording SDD ties to no module is some other's
        // (ADR-0029, amended 2026-12-19). A lettered code is the standard's,
        // and a wording for any module is a wording for this one.
        let lettered = code.starts_with(['P', 'C', 'B', 'U']);
        let of_any_module = |entries: &[(Option<String>, String)]| {
            entries
                .iter()
                .find(|(scope, _)| scope.is_none() && lettered)
                .map(|(_, text)| text.clone())
        };
        let mut description = DtcDescription::default();
        if let Some(entries) = self
            .indexes
            .dtc_index
            .descriptions
            .get(&format!("DTC-{code}"))
        {
            if let Some(text) = of_the_module(entries) {
                description.description = Some(text);
                description.description_scope = Some("module".into());
            } else if let Some(text) = of_any_module(entries) {
                description.description = Some(text);
                description.description_scope = Some("generic".into());
            }
        }
        // The same description in each other language the library carries,
        // with the same scope as the English: a language whose pack has no
        // entry of that scope for this code says nothing, rather than a
        // sentence about something else.
        if let Some(scope) = description.description_scope.as_deref() {
            if let Some(in_languages) = self
                .indexes
                .dtc_index
                .descriptions_in
                .get(&format!("DTC-{code}"))
            {
                for (language, entries) in in_languages {
                    let text = if scope == "module" {
                        of_the_module(entries)
                    } else {
                        of_any_module(entries)
                    };
                    if let Some(text) = text {
                        description
                            .description_data_texts
                            .insert(language.clone(), text);
                    }
                }
            }
        }
        let ftb = format!("FTB-{failure_type}");
        description.failure_type_text = self.indexes.dtc_index.failure_types.get(&ftb).cloned();
        if let Some(texts) = self.indexes.dtc_index.failure_type_texts.get(&ftb) {
            description.failure_type_texts = texts.clone();
            if description.failure_type_text.is_none() {
                description.failure_type_text = texts.get("eng").cloned();
            }
        }
        // Our own wording for the codes the standard defines. It never
        // replaces `description`, which stays the loaded data's English and
        // is what every report carries.
        description.description_texts = dtc_text::standard_texts(code);
        description
    }

    /// The same, with SDD's own help for the car in front of us.
    ///
    /// The help a code carries depends on the module, the vehicle programme,
    /// the model year and the fault type, because SDD writes a different
    /// screen for each. The fault type's own screen is preferred; a screen
    /// that names no fault type stands in. When the loaded data offers
    /// several and the vehicle is not described closely enough to choose,
    /// none is shown and the reason is said — a screen from the neighbouring
    /// model year is worse than no screen.
    pub fn describe_dtc_with_help(
        &self,
        code: &str,
        failure_type: u8,
        module: &str,
        context: &VehicleContext,
    ) -> DtcDescription {
        let help = match &self.pack {
            // A library file keeps its help out of the store and has a code's
            // read off it the first time it is asked for (ADR-0048).
            Some(state) => state
                .help
                .help_for(code, failure_type, module, context)
                .unwrap_or_default(),
            None => self.help_in_memory(code, failure_type, module, context),
        };
        self.describe_dtc(code, failure_type, module).with(help)
    }

    /// What can be said of a code without reading anything: its description
    /// and, when it is at hand, its help. A library file's help is most of the
    /// file, so a check of forty modules does not stop to read it: the code
    /// says that it is pending, and it is read when a person opens it
    /// (`ADR-0048`, amended 2026-12-16).
    pub fn describe_dtc_at_once(
        &self,
        code: &str,
        failure_type: u8,
        module: &str,
        context: &VehicleContext,
    ) -> DtcDescription {
        let said = self.describe_dtc(code, failure_type, module);
        let entity = format!("DTC-{code}");
        let at_hand = match &self.pack {
            Some(state) => state.help.at_hand(&entity),
            None => return said.with(self.help_in_memory(code, failure_type, module, context)),
        };
        match at_hand {
            Some(index) => said.with(help_in(
                &index,
                &entity,
                failure_type,
                &self.store.names_in_words(module),
                context,
            )),
            None => DtcDescription {
                help_pending: true,
                ..said
            },
        }
    }

    /// The help of a library read from one file, to be read without holding
    /// the library; `None` for a folder's, whose help is in memory.
    pub fn help_shelf(&self) -> Option<Arc<HelpShelf>> {
        self.pack.as_ref().map(|state| Arc::clone(&state.help))
    }

    /// A folder's help for a code on this car.
    pub fn help_in_memory(
        &self,
        code: &str,
        failure_type: u8,
        module: &str,
        context: &VehicleContext,
    ) -> DtcHelpText {
        help_in(
            &self.indexes.dtc_index,
            &format!("DTC-{code}"),
            failure_type,
            &self.store.names_in_words(module),
            context,
        )
    }

    /// The mileage a module can be asked for (ADR-0024): every identifier
    /// the loaded data lists for this family whose parameter is a distance
    /// the car has actually travelled, with the parameter's own name and
    /// what kind of reading it is. The legislated counters that reset with
    /// the codes are not here — see `mileage::mileage_kind`.
    pub fn mileage_identifiers(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
    ) -> Vec<MileageIdentifier> {
        let mut found = Vec::new();
        for identifier in
            DiagnosticEnvironmentResolver::readable_identifiers(self.store(), context, ecu_family)
        {
            for parameter in &identifier.parameters {
                if let Some(kind) = mileage::mileage_kind(&parameter.name) {
                    found.push(MileageIdentifier {
                        identifier: identifier.identifier,
                        parameter: parameter.name.clone(),
                        kind,
                        name_texts: parameter.name_texts.clone(),
                    });
                }
            }
        }
        found
    }

    /// What a module can be asked of the car's past (`ADR-0062`): of all it
    /// may be read by, the numbers whose names say that they are of it.
    pub fn past_numbers(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
    ) -> Vec<past::PastNumber> {
        past::of_module(&self.read_by(context, ecu_family))
    }

    /// The self tests the loaded data declares for this module on this car
    /// (ADR-0032): SDD's own identifier and name, its timings, and what SDD
    /// tells whoever runs it. This product lists them and runs none: every
    /// one carries `SERVICE_ROUTINE`, which is what keeps it out of stage 1.
    pub fn self_tests(&self, context: &VehicleContext, ecu_family: &str) -> Vec<SelfTestSummary> {
        self.self_tests_of_car(context, ecu_family, &self.car_qualifiers(context, None))
    }

    /// The same, with what is known of the car beyond its description: its
    /// configuration, once read ([`Self::car_qualifiers`]).
    pub fn self_tests_of_car(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
        car: &conditions::CarQualifiers,
    ) -> Vec<SelfTestSummary> {
        let screens = self_test_screens(&self.store, context);
        self.self_tests_shown(context, ecu_family, car, &screens)
    }

    /// The same, for one who asks of several modules: the screens are
    /// gathered once for all of them.
    fn self_tests_shown(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
        car: &conditions::CarQualifiers,
        screens: &SelfTestScreens,
    ) -> Vec<SelfTestSummary> {
        let tests = self_tests_of(&self.store, context, ecu_family, screens);
        let (accepted, ways) = accepted_operations_for(&self.store, context, ecu_family, car);
        let mut tests = settle_the_self_test(tests, &accepted, &ways, car, self.is_older());
        self.say_what_the_copy_is_too_old_for(tests.iter_mut().map(|test| &mut test.withheld));
        tests
    }

    /// By which of SDD's methods a DS2 module of this car gives its fault
    /// memory (ADR-0029, amendment of 2026-12-19); `None` for a module SDD
    /// reads none of.
    pub fn ds2_fault_memory_method(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
    ) -> Option<ds2::FaultMemoryMethod> {
        self.store
            .names_in_words(ecu_family)
            .iter()
            .find_map(|name| {
                let result = self.store.query(
                    &KnowledgeQuery::for_vehicle(context.clone())
                        .with_ecu_family(name)
                        .include_indeterminate(true),
                );
                result
                    .records
                    .iter()
                    .filter(|entry| {
                        entry.applicability_resolution != ApplicabilityResolution::NotApplicable
                            && entry.record.entity.id == *name
                    })
                    .find_map(|entry| match (&entry.record.key, &entry.record.value) {
                        (ClaimKey::Custom { name }, KnowledgeValue::Text { value })
                            if name == DS2_FAULT_MEMORY_METHOD_CLAIM =>
                        {
                            ds2::FaultMemoryMethod::named(value)
                        }
                        _ => None,
                    })
            })
    }

    /// What one module declares it will accept on this car (`ADR-0035`).
    /// Listed, never sent.
    pub fn accepted_operations(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
    ) -> Vec<AcceptedOperationSummary> {
        self.accepted_operations_of_car(context, ecu_family, &self.car_qualifiers(context, None))
    }

    /// The same, with what is known of the car beyond its description: its
    /// configuration, once read ([`Self::car_qualifiers`]).
    pub fn accepted_operations_of_car(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
        car: &conditions::CarQualifiers,
    ) -> Vec<AcceptedOperationSummary> {
        let mut accepted = accepted_operations_for(&self.store, context, ecu_family, car).0;
        self.say_what_the_copy_is_too_old_for(accepted.iter_mut().map(|row| &mut row.withheld));
        accepted
    }

    /// SDD's service procedures for this car, whole and to be read
    /// (`ADR-0051`). `configuration` is as [`Self::survey_configured`]
    /// takes it.
    pub fn service_procedures(
        &self,
        input: &VehicleContextInput,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> ServiceProcedureList {
        let context = vehicle_context(input);
        let car = self.car_qualifiers(&context, configuration);
        service_procedures::of_car(&self.store, &context, &car).list
    }

    /// The complaints SDD has something to say to on this car (`ADR-0053`).
    /// `configuration` is as [`Self::survey_configured`] takes it.
    pub fn complaints(
        &self,
        request: &CauseRequest,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> ComplaintChoice {
        let context = vehicle_context(&request.context);
        let car = self.car_qualifiers(&context, configuration);
        causes::complaints(&self.case(request, &context, car))
    }

    /// The fault codes the rules of this car's diagnosis go by (`ADR-0053`),
    /// by the module's name in the rules; a failure type stands after the code
    /// where the rule names one. An ordinary car on the bench has its faults
    /// among them. `configuration` is as [`Self::survey_configured`] takes it.
    pub fn codes_of_the_rules(
        &self,
        input: &VehicleContextInput,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> BTreeMap<String, BTreeSet<String>> {
        let context = vehicle_context(input);
        let car = self.car_qualifiers(&context, configuration);
        causes::codes_of_the_rules(&causes::Case::new(&self.store, &context, car, None, &[]))
    }

    /// What SDD would look at because of the complaints chosen and the codes
    /// the car has, the likeliest first (`ADR-0053`): to be read, and nothing
    /// is asked of the car.
    pub fn causes(
        &self,
        request: &CauseRequest,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> CauseList {
        let context = vehicle_context(&request.context);
        let car = self.car_qualifiers(&context, configuration);
        // The same list the page of the procedures shows, by the same facts:
        // an advice opens nothing that is not there.
        let own = service_procedures::of_car(&self.store, &context, &car);
        let families = DiagnosticEnvironmentResolver::enumerate_ecu_families(&self.store, &context);
        let screens = self_test_screens(&self.store, &context);
        let case = self.case(request, &context, car.clone());
        // Of the self tests this product shows those it runs, and those that
        // wait for the engine to be stated.
        let is_shown = |test: &SelfTestSummary| {
            test.run.is_some() || test.withheld == Some(RoutineWithheld::EngineNotStated)
        };
        let self_test = |module: &str, routine: &str| {
            let number = routine.trim_start_matches('0');
            families
                .iter()
                .filter(|family| family.resolution != ApplicabilityResolution::NotApplicable)
                .map(|family| &family.ecu_family)
                .filter(|family| {
                    self.store
                        .names_of_module(family)
                        .iter()
                        .any(|name| name == module)
                })
                .find_map(|family| {
                    self.self_tests_shown(&context, family, &car, &screens)
                        .into_iter()
                        .find(|test| {
                            is_shown(test) && test.test_id.trim_start_matches('0') == number
                        })
                        .map(|test| CauseSelfTest {
                            ecu_family: family.clone(),
                            test_id: test.test_id,
                        })
                })
        };
        let has = |page: CheckPage| match page {
            CheckPage::Misfire => !matches!(
                self.cylinders_of(&context, &car),
                misfire::CylinderOffer::NoCheck | misfire::CylinderOffer::NotInData
            ),
            CheckPage::Gearbox => !matches!(
                self.gearbox(&request.context, request.vin.as_deref(), configuration),
                gearbox::GearboxOffer::NoCheck | gearbox::GearboxOffer::NotInData
            ),
            CheckPage::FuelTrim => !matches!(
                fuel_trim::of_car(&self.store, &context, &car),
                fuel_trim::FuelTrimOffer::NoCheck | fuel_trim::FuelTrimOffer::NotInData
            ),
            CheckPage::AdBlue => !matches!(
                self.adblue(&request.context, request.vin.as_deref(), configuration),
                adblue::AdBlueOffer::NoCheck | adblue::AdBlueOffer::NotInData
            ),
            CheckPage::StopStart => {
                let request = StopStartRequest {
                    context: request.context.clone(),
                    vin: request.vin.clone(),
                    automatic: None,
                };
                !matches!(
                    self.stop_start(&request, configuration),
                    stop_start::CheckOffer::NoCheck | stop_start::CheckOffer::NotInData
                )
            }
            // No rule of SDD's names it: it answers by the complaint itself.
            CheckPage::AlarmMemory => false,
        };
        let own = causes::Own {
            procedures: &own,
            self_test: &self_test,
            has: &has,
        };
        causes::causes(&case, &request.complaints, &own)
    }

    /// What may be wrong where this car keeps these codes (`ADR-0054`), a
    /// list for each: to be read, and nothing is asked of the car.
    pub fn fault_causes(&self, request: &FaultCausesRequest) -> FaultCausesList {
        let context = vehicle_context(&request.context);
        FaultCausesList {
            codes: fault_causes::of_codes(&self.store, &context, &request.codes),
        }
    }

    /// What is drawn live of these modules of the car and what of it goes with
    /// each of their fault codes (`ADR-0061`): those of them that are read by
    /// identifier. Nothing is asked of the car.
    pub fn live_lists(&self, request: &LiveListsRequest) -> LiveLists {
        let context = vehicle_context(&request.context);
        let is_read_so = |family: &&String| {
            let route = self.route(&context, family, READ_DATA_BY_IDENTIFIER_CAPABILITY);
            let route = route.as_deref();
            matches!(route, Ok(DiagnosticEnvironmentResolution::Resolved(_)))
        };
        let modules = request.ecu_families.iter().filter(is_read_so);
        LiveLists {
            modules: modules
                .map(|family| live_list::told(family, &self.read_by(&context, family)))
                .collect(),
        }
    }

    /// SDD's check of the stop-start system for this car (`ADR-0055`), or why
    /// there is none to begin. `configuration` is as
    /// [`Self::survey_configured`] takes it.
    pub fn stop_start(
        &self,
        request: &StopStartRequest,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> stop_start::CheckOffer {
        let context = vehicle_context(&request.context);
        let car = self.car_qualifiers(&context, configuration);
        let number = request.vin.as_deref().map(|vin| self.decode_vin(vin));
        stop_start::of_car(
            &self.store,
            &context,
            &self.years_of(&request.context),
            car,
            number.as_ref(),
            request.automatic,
        )
    }

    /// SDD's check of what this car's automatic gearbox has learned
    /// (`ADR-0057`), or why there is none to begin. `configuration` is as
    /// [`Self::survey_configured`] takes it.
    pub fn gearbox(
        &self,
        input: &VehicleContextInput,
        vin: Option<&str>,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> gearbox::GearboxOffer {
        let context = vehicle_context(input);
        let car = self.car_qualifiers(&context, configuration);
        let number = vin.map(|vin| self.decode_vin(vin));
        gearbox::of_car(&self.store, &context, car, number.as_ref())
    }

    /// SDD's check of whether every gear of this car's gearbox engages and
    /// holds (`ADR-0057`); none where it has none for it. `configuration` is as
    /// [`Self::survey_configured`] takes it.
    pub fn gears(
        &self,
        input: &VehicleContextInput,
        vin: Option<&str>,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> Option<gears::CarGears> {
        let context = vehicle_context(input);
        let car = self.car_qualifiers(&context, configuration);
        let number = vin.map(|vin| self.decode_vin(vin));
        gears::of_car(&self.store, &context, car, number.as_ref())
    }

    /// SDD's check of the mixture this car's engine burns (`ADR-0058`), or why
    /// there is none to begin.
    pub fn fuel_trim(&self, input: &VehicleContextInput) -> fuel_trim::FuelTrimOffer {
        let context = vehicle_context(input);
        fuel_trim::of_car(&self.store, &context, &self.car_qualifiers(&context, None))
    }

    /// SDD's check of this engine's timing chain (`ADR-0067`), or why there is
    /// none to begin. `configuration` is as [`Self::survey_configured`] takes
    /// it.
    pub fn timing_chain(
        &self,
        input: &VehicleContextInput,
        vin: Option<&str>,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> timing_chain::TimingChainOffer {
        let context = vehicle_context(input);
        let car = self.car_qualifiers(&context, configuration);
        let number = vin.map(|vin| self.decode_vin(vin));
        timing_chain::of_car(&self.store, &context, car, number.as_ref())
    }

    /// What this car's airbags' module remembers of a crash (`ADR-0060`), or
    /// why it cannot be asked. `configuration` is as
    /// [`Self::survey_configured`] takes it.
    pub fn crash_record(
        &self,
        input: &VehicleContextInput,
        vin: Option<&str>,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> crash_record::CrashRecordOffer {
        let context = vehicle_context(input);
        let car = self.car_qualifiers(&context, configuration);
        let number = vin.map(|vin| self.decode_vin(vin));
        crash_record::of_car(&self.store, &context, car, number.as_ref())
    }

    /// What the module of this car's body remembers of the alarm, and how it is
    /// asked (`ADR-0065`), or why there is none to read. `configuration` is as
    /// [`Self::survey_configured`] takes it.
    pub fn alarm_memory(
        &self,
        input: &VehicleContextInput,
        vin: Option<&str>,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> alarm_memory::AlarmMemoryOffer {
        let context = vehicle_context(input);
        let car = self.car_qualifiers(&context, configuration);
        let number = vin.map(|vin| self.decode_vin(vin));
        alarm_memory::of_car(&self.store, &context, car, number.as_ref())
    }

    /// How far this car was driven in each of its modes for rough ground: which
    /// of its modules counts it, and what that is asked for (`ADR-0068`), or why
    /// there is nothing to read. `configuration` is as
    /// [`Self::survey_configured`] takes it.
    pub fn terrain_modes(
        &self,
        input: &VehicleContextInput,
        vin: Option<&str>,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> terrain_modes::TerrainModesOffer {
        let context = vehicle_context(input);
        let car = self.car_qualifiers(&context, configuration);
        let number = vin.map(|vin| self.decode_vin(vin));
        terrain_modes::of_car(&self.store, &context, car, number.as_ref())
    }

    /// The switches of the doors, the bonnet and the tailgate that this module
    /// shows live, by what each of them sets the alarm off with.
    pub fn alarm_switches(
        &self,
        input: &VehicleContextInput,
        ecu_family: &str,
    ) -> Vec<AlarmSwitch> {
        let context = vehicle_context(input);
        let car = self.car_qualifiers(&context, None);
        alarm_memory::switches(&self.store, &context, &car, ecu_family)
    }

    /// SDD's two checks of the fluid this car's exhaust is cleaned with
    /// (`ADR-0059`), or why there is none to begin. `configuration` is as
    /// [`Self::survey_configured`] takes it.
    pub fn adblue(
        &self,
        input: &VehicleContextInput,
        vin: Option<&str>,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> adblue::AdBlueOffer {
        let context = vehicle_context(input);
        let car = self.car_qualifiers(&context, configuration);
        let number = vin.map(|vin| self.decode_vin(vin));
        let identifiers = self.engine_identifiers(&context);
        adblue::of_car(&self.store, &context, car, number.as_ref(), identifiers)
    }

    /// How the cylinders of this car stand, and what counts the misfires of
    /// each (`ADR-0056`), or why that is not known.
    pub fn cylinders(&self, context: &VehicleContextInput) -> misfire::CylinderOffer {
        let context = vehicle_context(context);
        self.cylinders_of(&context, &self.car_qualifiers(&context, None))
    }

    fn cylinders_of(
        &self,
        context: &VehicleContext,
        car: &conditions::CarQualifiers,
    ) -> misfire::CylinderOffer {
        use misfire::CylinderOffer::{AskTheEngine, EngineNotStated, NoCheck, NotInData};
        match misfire::of_car(car) {
            // Another year of the same model is in SDD's list: the list is
            // here, and leaves this one out. A menu that asks for the
            // cylinders does not offer the check for it, and newer data would
            // not either.
            NotInData if !self.listed_variants(context).is_empty() => NoCheck,
            NoCheck => match misfire::is_petrol(car) {
                Ok(true) => self
                    .engine_identifiers(context)
                    .map_or(NoCheck, |identifiers| {
                        let elsewhere = misfire::elsewhere(car, &self.listed_variants(context));
                        AskTheEngine(misfire::EngineToAsk {
                            identifiers,
                            elsewhere,
                        })
                    }),
                Ok(false) => NoCheck,
                Err(conditions::NotSettled) => EngineNotStated,
            },
            offer => offer,
        }
    }

    /// The request and the response the engine's module of this car is
    /// diagnosed by, where it is on the pair the standard has for itself.
    fn engine_identifiers(&self, context: &VehicleContext) -> Option<(u32, u32)> {
        self.engine_by_the_standard(context)
            .map(|(_, identifiers)| identifiers)
    }

    /// The same, with the name of the module.
    pub fn engine_by_the_standard(
        &self,
        context: &VehicleContext,
    ) -> Option<(&'static str, (u32, u32))> {
        misfire::ENGINE_FAMILIES.iter().find_map(|family| {
            let route = self.route(context, family, READ_DATA_BY_IDENTIFIER_CAPABILITY);
            match route.as_deref() {
                Ok(DiagnosticEnvironmentResolution::Resolved(plan))
                    if plan.physical_route.value.pins == [6, 14] =>
                {
                    let (request, response) =
                        (&plan.physical_request_id, &plan.physical_response_id);
                    Some((*family, (request.value, response.value)))
                }
                _ => None,
            }
        })
    }

    /// What SDD's list of cars states of every variant of this model, of
    /// whatever year.
    fn listed_variants(&self, context: &VehicleContext) -> Vec<Vec<(String, String)>> {
        let Some(programme) = &context.vehicle_program else {
            return Vec::new();
        };
        let model = KnowledgeEntity {
            kind: EntityKind::VehicleProgram,
            id: programme.clone(),
        };
        let records = self.store.records_about(&model);
        records
            .filter_map(|record| match (&record.key, &record.value) {
                (ClaimKey::Custom { name }, KnowledgeValue::Text { value })
                    if name == VARIANT_QUALIFIERS_CLAIM =>
                {
                    Some(presence::parse_condition(value))
                }
                _ => None,
            })
            .collect()
    }

    /// The years the description of a car covers in the list of models: from
    /// its marker to the next.
    fn years_of(&self, car: &VehicleContextInput) -> Vec<u16> {
        let mut programmes = self.catalogue().programmes.iter();
        let marker = programmes
            .find(|one| one.program == car.vehicle_program)
            .zip(car.year_breakpoint.as_ref())
            .and_then(|(one, marker)| one.markers.iter().find(|its| its.marker == *marker));
        let span = marker.and_then(|its| its.model_year_from.zip(its.model_year_to));
        match span {
            Some((from, to)) => (from..=to).collect(),
            None => car.model_year.into_iter().collect(),
        }
    }

    fn case<'a>(
        &'a self,
        request: &CauseRequest,
        context: &'a VehicleContext,
        car: conditions::CarQualifiers,
    ) -> causes::Case<'a> {
        let number = request.vin.as_deref().map(|vin| self.decode_vin(vin));
        let alarm = alarm_memory::of_car(&self.store, context, car.clone(), number.as_ref());
        let of_the_alarm = match alarm {
            alarm_memory::AlarmMemoryOffer::Ready(_) => alarm_memory::answers(&self.store),
            _ => Vec::new(),
        };
        causes::Case::new(&self.store, context, car, number.as_ref(), &request.codes)
            .answered(of_the_alarm, CheckPage::AlarmMemory)
    }

    /// What is known of this car in the words SDD's menus ask by
    /// (`conditions`): what its description says, what SDD's own list of
    /// cars states of the variants the description may be, what its
    /// configuration can say and, once it was read, says. `configuration`
    /// is the option each parameter holds, by SDD's names, as a read of the
    /// car's configuration found them.
    pub fn car_qualifiers(
        &self,
        context: &VehicleContext,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> conditions::CarQualifiers {
        car_qualifiers(&self.store, context, configuration)
    }

    /// This copy was issued before a copy held how SDD runs a routine.
    fn is_older(&self) -> bool {
        self.snapshot.issue.as_ref().is_some_and(|issue| {
            !issue.issued_on.is_empty() && issue.issued_on.as_str() < RUN_PROFILES_ISSUED_SINCE
        })
    }

    /// A copy issued before the library held how SDD runs a routine gives no
    /// procedure for any. That is the copy's age and not SDD's silence, and it
    /// is said so: the next copy has them.
    fn say_what_the_copy_is_too_old_for<'a>(
        &self,
        reasons: impl Iterator<Item = &'a mut Option<RoutineWithheld>>,
    ) {
        if !self.is_older() {
            return;
        }
        for reason in reasons {
            if *reason == Some(RoutineWithheld::NoProcedure) {
                *reason = Some(RoutineWithheld::LibraryOlder);
            }
        }
    }

    /// The battery parameters the loaded data declares for this module
    /// (ADR-0030): every identifier the platform document names for it that
    /// the battery rule recognises, with SDD's own name, the role it plays
    /// and the unit where the data states one. One entry per parameter: a
    /// record of bits carries several, and each is its own row.
    pub fn battery_parameters(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
    ) -> Vec<BatteryParameter> {
        let mut found = Vec::new();
        for identifier in
            DiagnosticEnvironmentResolver::readable_identifiers(self.store(), context, ecu_family)
        {
            for parameter in &identifier.parameters {
                let Some(role) = knowledge::battery_role(identifier.identifier, &parameter.name)
                else {
                    continue;
                };
                found.push(BatteryParameter {
                    identifier: identifier.identifier,
                    parameter: parameter.name.clone(),
                    name_texts: parameter.name_texts.clone(),
                    role,
                    headline: knowledge::is_headline_battery_parameter(identifier.identifier),
                    unit: parameter.unit.clone(),
                });
            }
        }
        found.sort_by(|left, right| {
            left.role
                .order()
                .cmp(&right.role.order())
                .then_with(|| right.headline.cmp(&left.headline))
                .then_with(|| left.identifier.cmp(&right.identifier))
                .then_with(|| left.parameter.cmp(&right.parameter))
        });
        found.dedup_by(|later, kept| {
            if later.identifier != kept.identifier || later.parameter != kept.parameter {
                return false;
            }
            // One parameter from two records: whichever of them carries a
            // name in another language, the one kept does too.
            for (language, name) in std::mem::take(&mut later.name_texts) {
                kept.name_texts.entry(language).or_insert(name);
            }
            true
        });
        found
    }

    /// The identification identifiers the loaded data declares for this
    /// module (ADR-0027) — the ones whose payload is a text: a part number,
    /// a serial, a software level — each with SDD's own name for it, in
    /// identifier order.
    pub fn identification_identifiers(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
    ) -> Vec<IdentificationIdentifier> {
        let mut found = Vec::new();
        for identifier in
            DiagnosticEnvironmentResolver::readable_identifiers(self.store(), context, ecu_family)
        {
            if !decode::is_text(&identifier.parameters) {
                continue;
            }
            let name = identifier
                .parameters
                .first()
                .map(|parameter| parameter.name.clone())
                .unwrap_or_else(|| format!("0x{:04X}", identifier.identifier));
            // The name in SDD's other languages, from any record of this
            // identifier under this very name (ADR-0034, amended
            // 2026-10-03): the same parameter from another document, never
            // another parameter's name borrowed for it.
            let mut name_texts = BTreeMap::new();
            for parameter in identifier
                .parameters
                .iter()
                .filter(|parameter| parameter.name == name)
            {
                for (language, text) in &parameter.name_texts {
                    name_texts
                        .entry(language.clone())
                        .or_insert_with(|| text.clone());
                }
            }
            found.push(IdentificationIdentifier {
                identifier: identifier.identifier,
                parameter: name,
                name_texts,
            });
        }
        found
    }

    /// What JLR's own catalogue names for this module on this car
    /// (ADR-0033): every assembly it carries, with the parts inside it.
    /// Read once when a passport run is planned, because the comparison is
    /// made as the answers arrive.
    pub fn catalogue_assemblies(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
    ) -> Vec<CatalogueAssembly> {
        let mut found: Vec<CatalogueAssembly> = Vec::new();
        // The module is part of what chooses a lineage, so it is part of the
        // context the record is resolved against — as the fault-code help
        // does with a screen, and under each name SDD gives the module.
        for name in self.store.names_of_module(ecu_family) {
            let mut context = context.clone();
            context.ecu_family = Some(name);
            let assemblies = |record: &KnowledgeRecord| {
                record.entity.kind == EntityKind::ModuleAssembly
                    && claim_of(record) == Some(IVS_ASSEMBLY_CLAIM)
            };
            for (record, _) in self.store.of_vehicle(&context, assemblies) {
                let KnowledgeValue::Text { value } = &record.value else {
                    continue;
                };
                if let Some(assembly) = parse_assembly(value) {
                    if !found
                        .iter()
                        .any(|known| known.assembly == assembly.assembly)
                    {
                        found.push(assembly);
                    }
                }
            }
        }
        found.sort_by(|left, right| left.assembly.cmp(&right.assembly));
        found
    }

    /// The programme-level texts the loaded data states for this car under
    /// custom claim names (the configuration's scheme and sources, ADR-0028).
    fn programme_texts(&self, context: &VehicleContext) -> Vec<(String, String)> {
        self.store
            .of_vehicle(context, |record| {
                record.entity.kind == EntityKind::VehicleProgram
            })
            .filter(|(_, resolution)| *resolution == ApplicabilityResolution::Applicable)
            .filter_map(|(record, _)| match (&record.key, &record.value) {
                (ClaimKey::Custom { name }, KnowledgeValue::Text { value }) => {
                    Some((name.clone(), value.clone()))
                }
                _ => None,
            })
            .collect()
    }

    /// How this car's configuration is read, per the loaded data (ADR-0028):
    /// `did` block by block, `vdf` in one answer that lists its blocks;
    /// `None` when the data describes no configuration for it.
    pub fn ccf_scheme(&self, context: &VehicleContext) -> Option<String> {
        self.programme_texts(context)
            .into_iter()
            .find(|(name, _)| name == CCF_SCHEME_CLAIM)
            .map(|(_, value)| value)
    }

    /// The modules holding this car's configuration, the keeper of the
    /// master copy (`sync`) first and then the copies, each with its role.
    pub fn ccf_sources(&self, context: &VehicleContext) -> Vec<(String, String)> {
        // SDD names the holders by their diagnostic system, RSJB_SYSTEM_A
        // for the RSJB; the read plans its route by the module, so the
        // holder is read as the family it belongs to (ADR-0037).
        let mut sources: Vec<(String, String)> = self
            .programme_texts(context)
            .into_iter()
            .filter_map(|(name, role)| {
                name.strip_prefix("sdd_ccf_source.")
                    .map(|module| (knowledge::system_family(module).to_string(), role))
            })
            .collect();
        sources.sort_by(|a, b| {
            (a.1 != "sync")
                .cmp(&(b.1 != "sync"))
                .then_with(|| a.0.cmp(&b.0))
        });
        sources.dedup();
        sources
    }

    /// The catalogue's identifiers qualified to nothing (ADR-0044): SDD's
    /// generic formatting, built once when the library loaded. What a module
    /// may be asked for beyond its own list; never offered until it answers.
    pub fn generic_identifiers(&self) -> &[ReadableIdentifier] {
        &self.indexes.generic_identifiers
    }

    /// The layout of this car's configuration: every parameter of every
    /// block the loaded data describes, in block and byte order.
    pub fn ccf_layout(&self, context: &VehicleContext) -> Vec<ccf::CcfParameter> {
        let mut layout: Vec<ccf::CcfParameter> = self
            .store
            .of_vehicle(context, |record| {
                record.entity.kind == EntityKind::ConfigurationParameter
            })
            .filter(|(_, resolution)| *resolution == ApplicabilityResolution::Applicable)
            .filter_map(|(record, _)| match &record.value {
                KnowledgeValue::Text { value } => ccf::parse_parameter(&record.entity.id, value),
                _ => None,
            })
            .collect();
        layout.sort_by(|a, b| {
            a.block
                .cmp(&b.block)
                .then(a.start_byte.cmp(&b.start_byte))
                .then(a.start_bit.cmp(&b.start_bit))
                .then(a.name.cmp(&b.name))
        });
        layout
    }

    /// What SDD's data states about each optional module of this car in
    /// the configuration's words (ADR-0046): the platform document's own
    /// condition on it, the qualifier each of its definitions is selected
    /// by, and each configure-module procedure is offered under. Only modules the platform marks `optional`, and only
    /// definitions of the module code the platform names for them; a
    /// library from before these statements yields none.
    pub fn presence_rules(&self, context: &VehicleContext) -> presence::PresenceRules {
        let optional: BTreeSet<String> = module_facts_for(&self.store, context)
            .fitments
            .into_iter()
            .filter(|(_, fitment)| fitment == "optional")
            .map(|(family, _)| family)
            .collect();
        let mut codes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut definitions: Vec<(String, String, presence::Alternative)> = Vec::new();
        let mut rules = presence::PresenceRules::default();
        let of_an_optional = |record: &KnowledgeRecord| {
            record.entity.kind == EntityKind::EcuFamily && optional.contains(&record.entity.id)
        };
        for (record, _) in self.store.of_vehicle(context, of_an_optional) {
            let (ClaimKey::Custom { name }, KnowledgeValue::Text { value }) =
                (&record.key, &record.value)
            else {
                continue;
            };
            let family = record.entity.id.clone();
            let fields: BTreeMap<&str, &str> = value
                .split(';')
                .filter_map(|part| part.split_once('='))
                .map(|(key, value)| (key.trim(), value.trim()))
                .collect();
            let conditions = fields
                .get("when")
                .map(|text| presence::parse_condition(text))
                .unwrap_or_default();
            let text = |key: &str| {
                fields
                    .get(key)
                    .map(|value| {
                        value
                            .replace("%3D", "=")
                            .replace("%26", "&")
                            .replace("%3B", ";")
                            .replace("%25", "%")
                    })
                    .unwrap_or_default()
            };
            match name.as_str() {
                MODULE_CODE_CLAIM => {
                    codes
                        .entry(family)
                        .or_default()
                        .insert(value.trim().to_string());
                }
                FITMENT_CONDITION_CLAIM => {
                    let statements = rules.families.entry(family).or_default();
                    statements.fitments.push(presence::Alternative {
                        label: String::new(),
                        conditions,
                    });
                }
                DEFINITION_CONDITION_CLAIM => definitions.push((
                    family,
                    text("code"),
                    presence::Alternative {
                        label: text("ecu"),
                        conditions,
                    },
                )),
                MENU_CONDITION_CLAIM => {
                    let statements = rules.families.entry(family).or_default();
                    let alternative = presence::Alternative {
                        label: text("item"),
                        conditions,
                    };
                    if !statements.procedures.contains(&alternative) {
                        statements.procedures.push(alternative);
                    }
                }
                _ => {}
            }
        }
        for (family, code, alternative) in definitions {
            // A definition of another code under the same acronym is another
            // module's; where the platform names no code, all are taken.
            if codes
                .get(&family)
                .is_some_and(|known| !known.contains(&code))
            {
                continue;
            }
            let statements = rules.families.entry(family).or_default();
            if !statements.definitions.contains(&alternative) {
                statements.definitions.push(alternative);
            }
        }
        rules
    }

    /// The configuration blocks a module answers, per identifier: from its
    /// readable identifiers whose parameters are `ccf=` block references
    /// (ADR-0028), each identifier's blocks in offset order.
    pub fn ccf_blocks(
        &self,
        context: &VehicleContext,
        ecu_family: &str,
    ) -> Vec<(u16, Vec<ccf::CcfBlockRef>)> {
        let mut found: Vec<(u16, Vec<ccf::CcfBlockRef>)> = Vec::new();
        for identifier in
            DiagnosticEnvironmentResolver::readable_identifiers(self.store(), context, ecu_family)
        {
            let mut blocks: Vec<ccf::CcfBlockRef> = identifier
                .parameters
                .iter()
                .filter_map(|parameter| parameter.encoding.as_deref())
                .filter_map(ccf::parse_block_encoding)
                .collect();
            if blocks.is_empty() {
                continue;
            }
            blocks.sort_by_key(|block| block.offset);
            blocks.dedup();
            found.push((identifier.identifier, blocks));
        }
        found
    }

    /// Every fault code the loaded data describes for this module family:
    /// those SDD scopes to the family itself first, then the ones it states
    /// without a module, each code once and in a fixed order. `describe_dtc`
    /// answers for all of them, which is what makes the list worth drawing
    /// from — the bench picks its codes here so that whatever it reports has
    /// wording to show.
    pub fn dtc_codes_for(&self, module: &str) -> Vec<&str> {
        let names = self.store.names_in_words(module);
        let mut scoped = Vec::new();
        let mut generic = Vec::new();
        for (id, entries) in &self.indexes.dtc_index.descriptions {
            let Some(code) = id.strip_prefix("DTC-") else {
                continue;
            };
            if entries
                .iter()
                .any(|(scope, _)| scope.as_ref().is_some_and(|scope| names.contains(scope)))
            {
                scoped.push(code);
            } else if entries.iter().any(|(scope, _)| scope.is_none()) {
                generic.push(code);
            }
        }
        scoped.append(&mut generic);
        scoped
    }

    /// What the loaded knowledge says a vehicle carries and how far each
    /// module can be reached over the adapter.
    pub fn survey(&self, input: &VehicleContextInput) -> VehicleSurveySnapshot {
        self.survey_configured(input, None)
    }

    /// The survey of a car whose configuration was read in this session
    /// (`ADR-0036`, amendment of 2026-12-19, the second): the same modules
    /// and routes, and each routine settled with what the configuration
    /// says of the car. `configuration` is the option each parameter holds,
    /// by SDD's names; `None` is a car whose configuration was not read.
    pub fn survey_configured(
        &self,
        input: &VehicleContextInput,
        configuration: Option<&BTreeMap<String, String>>,
    ) -> VehicleSurveySnapshot {
        let car = self.car_qualifiers(&vehicle_context(input), configuration);
        let mut survey = survey_by(
            &self.store,
            input,
            &|mnemonic| self.module_names(mnemonic),
            &|context, family, capability| self.route(context, family, capability),
            &car,
            self.is_older(),
        );
        self.say_what_the_copy_is_too_old_for(survey.modules.iter_mut().flat_map(|module| {
            let tests = module.self_tests.iter_mut().map(|test| &mut test.withheld);
            tests.chain(
                module
                    .accepted_operations
                    .iter_mut()
                    .map(|row| &mut row.withheld),
            )
        }));
        // A read asks first whether the module is on a K-line. It is asked
        // here of every module a read may be made of, so that a check finds
        // each route worked out already.
        let context = vehicle_context(input);
        for module in survey.modules.iter().filter(|module| {
            matches!(
                module.dtc_read.status,
                RouteStatus::Reachable | RouteStatus::Hypothesis
            )
        }) {
            for capability in [
                ds2::FAULT_MEMORY_CAPABILITY,
                kwp2000::READ_FAULT_BLOCKS_CAPABILITY,
            ] {
                let _ = self.route(&context, &module.ecu_family, capability);
            }
        }
        survey
    }

    /// What is kept of this car, which is another where the car is.
    fn known_of(&self, car: VehicleContext) -> MutexGuard<'_, KnownRoutes> {
        let mut known = self.routes.lock().unwrap_or_else(PoisonError::into_inner);
        if known.car != car {
            *known = KnownRoutes {
                car,
                ..KnownRoutes::default()
            };
        }
        known
    }

    /// What a module may be read by on this car, by the catalogue and by
    /// SDD's live list, and what of it is looked at with each of its fault
    /// codes (`ADR-0061`): worked out once, then kept with the routes.
    pub fn read_by(&self, context: &VehicleContext, ecu_family: &str) -> Arc<live_list::ReadBy> {
        let car = VehicleContext {
            ecu_family: None,
            ..context.clone()
        };
        let mut known = self.known_of(car);
        if let Some(read_by) = known.read_by.get(ecu_family) {
            return Arc::clone(read_by);
        }
        // Without the car's configuration: a number whose module has it not
        // is declined by the module.
        let car = known.car.clone();
        let qualifiers = known
            .qualifiers
            .get_or_insert_with(|| self.car_qualifiers(&car, None));
        let read_by = live_list::of_module(&self.store, &car, qualifiers, ecu_family);
        let read_by = Arc::new(read_by);
        known
            .read_by
            .insert(ecu_family.to_string(), Arc::clone(&read_by));
        read_by
    }

    /// The route to a module for one capability on this car: worked out the
    /// first time it is asked for, then kept (`KnownRoutes`).
    pub fn route(&self, context: &VehicleContext, ecu_family: &str, capability: &str) -> Route {
        // The module is the question, not the car.
        let car = VehicleContext {
            ecu_family: None,
            ..context.clone()
        };
        let mut known = self.known_of(car);
        if let Some(route) = known
            .routes
            .get(ecu_family)
            .and_then(|services| services.get(capability))
        {
            return route.clone();
        }
        let route = DiagnosticEnvironmentResolver::resolve_ecu_family(
            &self.store,
            context,
            ecu_family,
            capability,
        )
        .map(|resolution| Arc::new(for_keeping(resolution)));
        known
            .routes
            .entry(ecu_family.to_string())
            .or_default()
            .insert(capability.to_string(), route.clone());
        route
    }

    /// Ingest one manifest file's text. A bundle — a JSON array of manifests —
    /// is taken apart and each element ingested on its own, so one bad element
    /// costs only itself.
    /// Ingest manifests held as text — the built-in ones, and tests' and
    /// tools' — by the same path a directory takes: checked to be JSON
    /// first, then one manifest at a time (ADR-0040).
    fn ingest_text(&mut self, name: &str, text: &str) {
        if let Err(error) = serde_json::from_str::<serde::de::IgnoredAny>(text) {
            self.record_failure(name, &format!("not valid JSON: {error}"));
            return;
        }
        let mut failures = Vec::new();
        let read =
            manifest_stream::for_each_manifest(text.as_bytes(), |index, manifest| {
                match self.store.ingest(&LibraryManifestAdapter, manifest) {
                    Ok(_) => self.snapshot.manifests_loaded += 1,
                    Err(error) => failures.push((index, error.to_string())),
                }
            });
        match read {
            Ok((count, _)) => self.record_manifest_failures(name, count, failures),
            Err(error) => self.record_failure(name, &format!("not valid JSON: {error}")),
        }
    }

    /// The failures of one file's manifests, named as before: `file#index`
    /// in a bundle of several, the file alone otherwise.
    fn record_manifest_failures(
        &mut self,
        name: &str,
        count: usize,
        failures: Vec<(usize, String)>,
    ) {
        for (index, message) in failures {
            let label = if count > 1 {
                format!("{name}#{index}")
            } else {
                name.to_string()
            };
            self.record_failure(&label, &message);
        }
    }

    fn record_failure(&mut self, file: &str, message: &str) {
        self.snapshot.manifests_failed += 1;
        if self.snapshot.failures.len() < REPORTED_FAILURES {
            self.snapshot.failures.push(ManifestFailure {
                file: file.to_string(),
                message: message.to_string(),
            });
        }
    }

    fn refresh_counts(&mut self) {
        // More is loaded than the routes were worked out from.
        *self
            .routes
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner) = KnownRoutes::default();
        self.snapshot.sources = self.store.sources().iter().count() as u32;
        self.snapshot.records = self.store.record_count() as u32;
        // A library file read by the car: what the packer worked out from the
        // whole library stands in for what the programmes read in so far would
        // give. The codes' wording moves from the old indexes to the new ones
        // - from the overview the first time - rather than being copied, so it
        // is held once.
        let old = &mut self.indexes.dtc_index;
        let carried = self
            .pack
            .as_mut()
            .map(|state| match state.overview.as_mut() {
                Some(overview) if !state.wording_taken => {
                    state.wording_taken = true;
                    DtcWording {
                        descriptions: std::mem::take(&mut overview.descriptions),
                        descriptions_in: std::mem::take(&mut overview.descriptions_in),
                        failure_types: std::mem::take(&mut overview.failure_types),
                        failure_type_texts: std::mem::take(&mut overview.failure_type_texts),
                    }
                }
                _ => DtcWording {
                    descriptions: std::mem::take(&mut old.descriptions),
                    descriptions_in: std::mem::take(&mut old.descriptions_in),
                    failure_types: std::mem::take(&mut old.failure_types),
                    failure_type_texts: std::mem::take(&mut old.failure_type_texts),
                },
            });
        self.indexes = build_indexes(&self.store);
        if let Some(overview) = self.pack.as_ref().and_then(|state| state.overview.as_ref()) {
            self.indexes.catalogue = overview.catalogue.clone();
            self.indexes.module_names = overview.module_names.clone();
        }
        if let Some(wording) = carried {
            let dtc = &mut self.indexes.dtc_index;
            dtc.descriptions = wording.descriptions;
            dtc.descriptions_in = wording.descriptions_in;
            dtc.failure_types = wording.failure_types;
            dtc.failure_type_texts = wording.failure_type_texts;
        }
    }

    fn finish_directory_load(&mut self, files: usize) {
        self.refresh_counts();
        let built_in = BUILT_IN_MANIFESTS.len() as u32;
        let loaded = self.snapshot.manifests_loaded.saturating_sub(built_in);
        let failed = self.snapshot.manifests_failed;
        let (state, message) = if files == 0 {
            (
                LibraryState::NotLoaded,
                "No .json manifests were found in that directory; built-in data only.".to_string(),
            )
        } else if loaded == 0 {
            (
                LibraryState::Failed,
                format!("None of the {files} files could be loaded; see the details below."),
            )
        } else if failed > 0 {
            (
                LibraryState::PartiallyLoaded,
                format!(
                    "Loaded {loaded} manifests ({} sources, {} records); {failed} could not be loaded — see the details below.",
                    self.snapshot.sources, self.snapshot.records
                ),
            )
        } else {
            (
                LibraryState::Loaded,
                format!(
                    "Loaded {loaded} manifests: {} sources, {} records.",
                    self.snapshot.sources, self.snapshot.records
                ),
            )
        };
        self.snapshot.state = state;
        self.snapshot.message = message;
    }
}

/// `LR_ABS_L316` → `ABS`: the programme decoration some platform documents
/// put around a mnemonic, and nothing else.
fn base_mnemonic(mnemonic: &str) -> &str {
    let base = mnemonic.strip_prefix("LR_").unwrap_or(mnemonic);
    match base.rfind("_L") {
        Some(index)
            if base[index + 2..].len() == 3
                && base[index + 2..].bytes().all(|b| b.is_ascii_digit()) =>
        {
            &base[..index]
        }
        _ => base,
    }
}

/// The screen SDD gives this code on this car, out of what was read of the
/// help. What chooses it is said at `describe_dtc_with_help`.
fn help_in(
    help_index: &DtcIndex,
    entity: &str,
    failure_type: u8,
    names: &[String],
    context: &VehicleContext,
) -> DtcHelpText {
    let mut said = DtcHelpText::default();
    let Some(selections) = help_index.help.get(entity) else {
        return said;
    };
    // The module is part of what chooses a screen, so it is part of the
    // context the record is resolved against - under each name SDD gives it
    // (ADR-0037, amended 2026-12-19).
    let contexts: Vec<VehicleContext> = names
        .iter()
        .map(|name| VehicleContext {
            ecu_family: Some(name.clone()),
            ..context.clone()
        })
        .collect();

    let wanted = failure_type.to_string();
    let mut screens: Vec<&str> = Vec::new();
    for exact in [true, false] {
        for selection in selections {
            let names_it = selection.fault_type.as_deref() == Some(wanted.as_str());
            let names_none = selection.fault_type.is_none();
            if exact && !names_it {
                continue;
            }
            if !exact && !names_none {
                continue;
            }
            if contexts.iter().all(|context| {
                selection.applicability.resolve(context) == ApplicabilityResolution::NotApplicable
            }) {
                continue;
            }
            if !screens.contains(&selection.screen.as_str()) {
                screens.push(&selection.screen);
            }
        }
        if !screens.is_empty() {
            break;
        }
    }

    let Some(screen) = screens.first() else {
        return said;
    };
    if screens.len() > 1 {
        said.note = Some(
            "the loaded data holds several help screens for this code; describe the vehicle's model year and engine to choose between them".into(),
        );
        return said;
    }
    // The library says which lines this car is given, and the words are
    // SDD's own (`ADR-0034`): English from the screen, and the same
    // screen in each other language the library carries, joined line to
    // line by the mnemonic's name. A library that names the screen's
    // items is read by name; an older one is read by the text of each
    // line and has no other language.
    if let Some(items) = help_index
        .help_screen_items
        .get(entity)
        .and_then(|screens| screens.get(*screen))
    {
        said.lines = items.iter().map(|(_, text)| text.clone()).collect();
        if let Some(in_languages) = help_index
            .help_screen_items_in
            .get(entity)
            .and_then(|screens| screens.get(*screen))
        {
            for (language, theirs) in in_languages {
                let by_name: BTreeMap<&str, &str> = theirs
                    .iter()
                    .map(|(name, text)| (name.as_str(), text.as_str()))
                    .collect();
                // A name the other language's screen lacks keeps the
                // English on that line: the lists stay the same length.
                let lines = items
                    .iter()
                    .map(|(name, english)| {
                        by_name
                            .get(name.as_str())
                            .map(|text| text.to_string())
                            .unwrap_or_else(|| english.clone())
                    })
                    .collect();
                said.texts.insert(language.clone(), lines);
            }
        }
    } else if let Some(lines) = help_index
        .help_screens
        .get(entity)
        .and_then(|screens| screens.get(*screen))
    {
        said.lines = lines.clone();
    }
    said
}

/// One record of the help layer into an index (ADR-0022 is the live read;
/// this is the DTC help SDD carries). A car is given a screen by name; what
/// the screen says is a claim of its own, so a screen dozens of cars select is
/// carried once. Used over the store after a load and, for a library file,
/// over the help pieces as codes are shown (`ADR-0048`).
fn index_help_record(dtc_index: &mut DtcIndex, record: &KnowledgeRecord) {
    let KnowledgeValue::Text { value } = &record.value else {
        return;
    };
    let id = record.entity.id.as_str();
    if !id.starts_with("DTC-") {
        return;
    }
    let ClaimKey::Custom { name } = &record.key else {
        return;
    };
    if name == "sdd_help" {
        let fault_type = match record.applicability.other.get("sdd_fault_type") {
            Some(DimensionConstraint::OneOf { values }) if values.len() == 1 => {
                Some(values[0].clone())
            }
            _ => None,
        };
        dtc_index
            .help
            .entry(id.to_string())
            .or_default()
            .push(HelpSelection {
                applicability: record.applicability.clone(),
                fault_type,
                screen: value.clone(),
            });
    } else if let Some(remainder) = name.strip_prefix("sdd_help_screen_items.") {
        // One line per item: the name, U+001F, the text.
        let items = || {
            value
                .lines()
                .filter_map(|line| {
                    let (name, text) = line.split_once('\u{1F}')?;
                    Some((name.to_string(), text.to_string()))
                })
                .collect::<Vec<_>>()
        };
        match screen_and_language(remainder) {
            (screen, None) => {
                dtc_index
                    .help_screen_items
                    .entry(id.to_string())
                    .or_default()
                    .entry(screen.to_string())
                    .or_insert_with(items);
            }
            (screen, Some(language)) => {
                dtc_index
                    .help_screen_items_in
                    .entry(id.to_string())
                    .or_default()
                    .entry(screen.to_string())
                    .or_default()
                    .entry(language.to_string())
                    .or_insert_with(items);
            }
        }
    } else if let Some(remainder) = name.strip_prefix("sdd_help_screen.") {
        // The other languages' text is read from their items, which carry
        // the names the lines are joined by; the plain text claim is
        // English's.
        if let (screen, None) = screen_and_language(remainder) {
            dtc_index
                .help_screens
                .entry(id.to_string())
                .or_default()
                .entry(screen.to_string())
                .or_insert_with(|| value.lines().map(str::to_string).collect());
        }
    }
}

/// A library's manifest as it is read in: the one JSON shape, with the
/// programmes' codes in capitals. Every table of SDD's writes them so but two
/// files of one car's, `x152`, and the list of models offered that car twice
/// (the first tester, 2026-12-15).
struct LibraryManifestAdapter;

impl IngestionAdapter for LibraryManifestAdapter {
    fn parser_id(&self) -> &'static str {
        JsonManifestAdapter.parser_id()
    }

    fn parser_version(&self) -> &'static str {
        JsonManifestAdapter.parser_version()
    }

    fn parse(&self, input: &str) -> Result<IngestionBatch, KnowledgeError> {
        let mut batch = JsonManifestAdapter.parse(input)?;
        for record in &mut batch.records {
            let DimensionConstraint::OneOf { values } = &mut record.applicability.vehicle_program
            else {
                continue;
            };
            if values
                .iter()
                .any(|value| *value != value.to_ascii_uppercase())
            {
                values
                    .iter_mut()
                    .for_each(|value| value.make_ascii_uppercase());
                values.sort();
                values.dedup();
            }
        }
        Ok(batch)
    }
}

/// The list of models with one entry for each, whatever letters its code was
/// written in: the overview of a file packed before 2026-12-16 was made from
/// records that carried `x152` beside `X152`.
fn one_entry_per_programme(programmes: Vec<ProgrammeEntry>) -> Vec<ProgrammeEntry> {
    fn join(known: &mut Vec<String>, more: Vec<String>) {
        known.extend(more);
        known.sort();
        known.dedup();
    }
    let mut found: BTreeMap<String, ProgrammeEntry> = BTreeMap::new();
    for mut entry in programmes {
        entry.program.make_ascii_uppercase();
        let Some(known) = found.get_mut(&entry.program) else {
            found.insert(entry.program.clone(), entry);
            continue;
        };
        for marker in entry.markers {
            match known
                .markers
                .iter_mut()
                .find(|one| one.marker == marker.marker)
            {
                Some(one) if one.model_year_from.is_none() && one.model_year_to.is_none() => {
                    *one = marker;
                }
                Some(_) => {}
                None => known.markers.push(marker),
            }
        }
        known.markers.sort_by(|a, b| a.marker.cmp(&b.marker));
        join(&mut known.powertrains, entry.powertrains);
        join(&mut known.variants, entry.variants);
        for pair in entry.variants_by_powertrain {
            match known
                .variants_by_powertrain
                .iter_mut()
                .find(|one| one.powertrain == pair.powertrain)
            {
                Some(one) => join(&mut one.variants, pair.variants),
                None => known.variants_by_powertrain.push(pair),
            }
        }
        known
            .variants_by_powertrain
            .sort_by(|a, b| a.powertrain.cmp(&b.powertrain));
    }
    found.into_values().collect()
}

/// A marker stands until the next one of its programme begins. SDD counts a
/// marker it has no platform document for among them - the Discovery 4 of
/// MY10 ended with 2010, the next it describes begins with 2012, and a car of
/// 2011 was in none of the two - so the years between go to the one before.
fn without_gaps(mut markers: Vec<MarkerEntry>) -> Vec<MarkerEntry> {
    let begins: BTreeSet<u16> = markers
        .iter()
        .filter_map(|marker| marker.model_year_from)
        .collect();
    for marker in &mut markers {
        let (Some(from), Some(to)) = (marker.model_year_from, marker.model_year_to) else {
            continue;
        };
        if let Some(next) = begins.range(from.saturating_add(1)..).next() {
            marker.model_year_to = Some(to.max(next - 1));
        }
    }
    markers
}

/// One pass over the store for what the UI needs to offer before any vehicle
/// is described: the programmes, their markers with derived model years and
/// their engines; and the fault-code wording a read will be joined to.
fn build_indexes(store: &KnowledgeStore) -> Indexes {
    type Markers = BTreeMap<String, (Option<u16>, Option<u16>)>;
    // Per programme: its markers, its engines, its variants, and which
    // variants the records pair with which engine.
    type Pairs = BTreeMap<String, BTreeSet<String>>;
    let mut programmes: BTreeMap<String, (Markers, BTreeSet<String>, BTreeSet<String>, Pairs)> =
        BTreeMap::new();
    let mut dtc_index = DtcIndex::default();
    let mut module_names: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut legacy_names: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut vin_rules: BTreeMap<String, VinRule> = BTreeMap::new();
    let mut vin_tables = VinTables::default();

    let result = store.query(&KnowledgeQuery::default().include_indeterminate(true));
    for entry in &result.records {
        let record = &entry.record;
        match record.entity.kind {
            EntityKind::VinDecodeModel => {
                let (KnowledgeValue::Text { value }, ClaimKey::Custom { name }) =
                    (&record.value, &record.key)
                else {
                    continue;
                };
                let Some(model) = record
                    .entity
                    .id
                    .strip_prefix("VIN-MODEL-")
                    .and_then(|id| id.parse::<u32>().ok())
                else {
                    continue;
                };
                if name == "sdd_vin_rule" {
                    if let Some(tests) = vin::parse_rule(value) {
                        vin_rules.insert(record.id.clone(), VinRule { model, tests });
                    }
                } else if let Some(attribute) = name.strip_prefix("sdd_vin_attribute.") {
                    if let Some(parsed) = vin::parse_attribute(value) {
                        vin_tables
                            .attributes
                            .entry(model)
                            .or_default()
                            .insert(attribute.to_string(), parsed);
                        if let Some(note) = record
                            .evidence_ids
                            .iter()
                            .filter_map(|id| store.get_evidence(id))
                            .find_map(|evidence| evidence.notes.clone())
                        {
                            vin_tables.versions.entry(model).or_insert(note);
                        }
                    }
                }
            }
            EntityKind::EcuFamily | EntityKind::IdentifierParameter => {
                if record.entity.kind == EntityKind::EcuFamily {
                    if let (ClaimKey::Custom { name }, KnowledgeValue::Text { value }) =
                        (&record.key, &record.value)
                    {
                        if let Some(language) = name.strip_prefix("sdd_module_name.") {
                            module_names
                                .entry(record.entity.id.clone())
                                .or_default()
                                .entry(language.to_string())
                                .or_insert_with(|| value.clone());
                            continue;
                        }
                        if let Some(language) = name.strip_prefix("sdd_module_name_legacy.") {
                            legacy_names
                                .entry(record.entity.id.clone())
                                .or_default()
                                .entry(language.to_string())
                                .or_insert_with(|| value.clone());
                            continue;
                        }
                    }
                }
                let DimensionConstraint::OneOf { values } = &record.applicability.vehicle_program
                else {
                    continue;
                };
                let [program] = values.as_slice() else {
                    continue;
                };
                let slot = programmes.entry(program.clone()).or_default();
                if record.entity.kind == EntityKind::EcuFamily {
                    if let Some(DimensionConstraint::OneOf { values }) = record
                        .applicability
                        .other
                        .get(SDD_YEAR_BREAKPOINT_DIMENSION)
                    {
                        let years = match record.applicability.model_year {
                            YearConstraint::Range {
                                model_year_from,
                                model_year_to,
                            } => (model_year_from, model_year_to),
                            _ => (None, None),
                        };
                        for marker in values {
                            let known = slot.0.entry(marker.clone()).or_insert(years);
                            if *known == (None, None) {
                                *known = years;
                            }
                        }
                    }
                }
                if let DimensionConstraint::OneOf { values } = &record.applicability.powertrain {
                    slot.1.extend(values.iter().cloned());
                }
                if let DimensionConstraint::OneOf { values } = &record.applicability.variant {
                    slot.2.extend(values.iter().cloned());
                }
                if let (
                    DimensionConstraint::OneOf {
                        values: powertrains,
                    },
                    DimensionConstraint::OneOf { values: variants },
                ) = (
                    &record.applicability.powertrain,
                    &record.applicability.variant,
                ) {
                    for powertrain in powertrains {
                        slot.3
                            .entry(powertrain.clone())
                            .or_default()
                            .extend(variants.iter().cloned());
                    }
                }
            }
            EntityKind::DiagnosticTroubleCode => {
                let KnowledgeValue::Text { value } = &record.value else {
                    continue;
                };
                let id = record.entity.id.as_str();
                let description_language = match &record.key {
                    ClaimKey::Custom { name } => name.strip_prefix("sdd_dtc_description."),
                    _ => None,
                };
                if id.starts_with("DTC-")
                    && (record.key == ClaimKey::Alias || description_language.is_some())
                {
                    if names_a_text(value) {
                        continue;
                    }
                    let module = match &record.applicability.ecu_family {
                        DimensionConstraint::OneOf { values } if values.len() == 1 => {
                            Some(values[0].clone())
                        }
                        _ => None,
                    };
                    match description_language {
                        None => dtc_index
                            .descriptions
                            .entry(id.to_string())
                            .or_default()
                            .push((module, value.clone())),
                        Some(language) => dtc_index
                            .descriptions_in
                            .entry(id.to_string())
                            .or_default()
                            .entry(language.to_string())
                            .or_default()
                            .push((module, value.clone())),
                    }
                } else if id.starts_with("DTC-") {
                    index_help_record(&mut dtc_index, record);
                } else if id.starts_with("FTB-") {
                    if let ClaimKey::Custom { name } = &record.key {
                        if name == "sdd_failure_type" {
                            dtc_index
                                .failure_types
                                .entry(id.to_string())
                                .or_insert_with(|| value.clone());
                        } else if let Some(language) = name.strip_prefix("sdd_failure_type.") {
                            dtc_index
                                .failure_type_texts
                                .entry(id.to_string())
                                .or_default()
                                .entry(language.to_string())
                                .or_insert_with(|| value.clone());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    for (mnemonic, names) in legacy_names {
        let slot = module_names.entry(mnemonic).or_default();
        for (language, name) in names {
            slot.entry(language).or_insert(name);
        }
    }
    // Record ids carry the document order (`vin.rule.001`, …), which is
    // SDD's matching order.
    vin_tables.rules = vin_rules.into_values().collect();

    let catalogue = VehicleCatalogueSnapshot {
        programmes: programmes
            .into_iter()
            .filter(|(_, (markers, _, _, _))| !markers.is_empty())
            .map(
                |(program, (markers, powertrains, variants, pairs))| ProgrammeEntry {
                    program,
                    markers: without_gaps(
                        markers
                            .into_iter()
                            .map(|(marker, (from, to))| MarkerEntry {
                                marker,
                                model_year_from: from,
                                model_year_to: to,
                            })
                            .collect(),
                    ),
                    variants_by_powertrain: powertrains
                        .iter()
                        .map(|powertrain| PowertrainVariants {
                            powertrain: powertrain.clone(),
                            variants: pairs
                                .get(powertrain)
                                .map(|variants| variants.iter().cloned().collect())
                                .unwrap_or_default(),
                        })
                        .collect(),
                    powertrains: powertrains.into_iter().collect(),
                    variants: variants.into_iter().collect(),
                },
            )
            .collect(),
    };
    // SDD's generic identifiers (ADR-0044), after the pass above has let
    // its copy of the store go.
    drop(result);
    let generic_identifiers = DiagnosticEnvironmentResolver::generic_identifiers(store);
    Indexes {
        catalogue,
        dtc_index,
        module_names,
        vin_tables,
        generic_identifiers,
    }
}

/// Survey a vehicle against a store: every ECU family the knowledge associates
/// with it, each resolved for identifier reads and for fault-code reads, with
/// the resolver's own reasons wherever a route is not usable. Nothing is
/// hidden: an unreachable module is a row with its reasons, never an omission.
pub fn survey_vehicle(
    store: &KnowledgeStore,
    input: &VehicleContextInput,
    module_names: &dyn Fn(&str) -> BTreeMap<String, String>,
) -> VehicleSurveySnapshot {
    survey_by(
        store,
        input,
        module_names,
        &|context, family, capability| {
            DiagnosticEnvironmentResolver::resolve_ecu_family(store, context, family, capability)
                .map(Arc::new)
        },
        &car_qualifiers(store, &vehicle_context(input), None),
        false,
    )
}

/// The name of a claim SDD's data make in words of their own.
fn claim_of(record: &KnowledgeRecord) -> Option<&str> {
    match &record.key {
        ClaimKey::Custom { name } => Some(name),
        _ => None,
    }
}

/// What is known of a car in the words SDD's menus ask by; see
/// [`KnowledgeLibrary::car_qualifiers`].
pub fn car_qualifiers(
    store: &KnowledgeStore,
    context: &VehicleContext,
    configuration: Option<&BTreeMap<String, String>>,
) -> conditions::CarQualifiers {
    let mut car = conditions::CarQualifiers::default();
    if let Some(programme) = &context.vehicle_program {
        car.hold(conditions::MODEL_QUALIFIER, programme);
    }
    if let Some(marker) = context.other.get(SDD_YEAR_BREAKPOINT_DIMENSION) {
        car.hold(conditions::YEAR_QUALIFIER, marker);
    }
    if let Some(engine) = &context.powertrain {
        car.hold(conditions::ENGINE_QUALIFIER, engine);
    }
    if let Some(capacity) = &context.variant {
        car.hold(conditions::ENGINE_SUB_TYPE_QUALIFIER, capacity);
    }
    if context.vehicle_program.is_none() {
        return car;
    }
    // One walk over the car's records for both: what SDD's list of cars
    // states of every variant this description may be - one where the
    // engine and its capacity are stated, several where they are not - and
    // the layout of the configuration, whose options say which qualifier
    // each sets.
    let of_both = |record: &KnowledgeRecord| {
        record.entity.kind == EntityKind::ConfigurationParameter
            || claim_of(record) == Some(VARIANT_QUALIFIERS_CLAIM)
    };
    let mut variants = Vec::new();
    for (record, resolution) in store.of_vehicle(context, of_both) {
        let KnowledgeValue::Text { value } = &record.value else {
            continue;
        };
        match (&record.key, record.entity.kind) {
            (ClaimKey::Custom { name }, _) if name == VARIANT_QUALIFIERS_CLAIM => {
                variants.push(presence::parse_condition(value));
            }
            (_, EntityKind::ConfigurationParameter)
                if resolution == ApplicabilityResolution::Applicable =>
            {
                let Some(parameter) = ccf::parse_parameter(&record.entity.id, value) else {
                    continue;
                };
                let held = configuration.and_then(|options| options.get(&parameter.name));
                for option in &parameter.options {
                    for (qualifier, value) in &option.qualifiers {
                        car.configuration_can_set(qualifier);
                        if held == Some(&option.name) {
                            car.hold(qualifier, value);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    hold_variants(&mut car, context, &variants);
    if configuration.is_some() {
        car.configuration_was_read();
    }
    car
}

/// What the variants this description may be state, a variant that states
/// nothing of a qualifier another one does included: with the engine not
/// known, the 5 litres of the one engine that has a capacity in the list are
/// not the car's. The list gives a capacity where one engine comes in two, so
/// one engine without it is asked for none (2026-12-26).
fn hold_variants(
    car: &mut conditions::CarQualifiers,
    context: &VehicleContext,
    variants: &[Vec<(String, String)>],
) {
    let mut stated: BTreeSet<&str> = variants
        .iter()
        .flatten()
        .map(|(qualifier, _)| qualifier.as_str())
        .collect();
    stated.insert(conditions::ENGINE_SUB_TYPE_QUALIFIER);
    for variant in variants {
        for qualifier in &stated {
            match variant.iter().find(|(of, _)| of == qualifier) {
                Some((_, value)) => car.hold_of_a_variant(qualifier, value),
                // The description itself says it.
                None if *qualifier == conditions::ENGINE_QUALIFIER
                    && context.powertrain.is_some() => {}
                None if *qualifier == conditions::ENGINE_SUB_TYPE_QUALIFIER
                    && context.variant.is_some() => {}
                None => car.hold_none_of_a_variant(qualifier),
            }
        }
    }
}

/// The survey, its routes worked out by whoever asks for it: a library keeps
/// them for the reads that follow.
fn survey_by(
    store: &KnowledgeStore,
    input: &VehicleContextInput,
    module_names: &dyn Fn(&str) -> BTreeMap<String, String>,
    route: &dyn Fn(&VehicleContext, &str, &str) -> Route,
    car: &conditions::CarQualifiers,
    older: bool,
) -> VehicleSurveySnapshot {
    let context = vehicle_context(input);
    if context.vehicle_program.is_none() {
        return VehicleSurveySnapshot {
            context: input.clone(),
            modules: Vec::new(),
            reachable: 0,
            hypothesis: 0,
            unreachable: 0,
            message: "State the vehicle programme as SDD names it, for example X250.".into(),
        };
    }

    let mut families = DiagnosticEnvironmentResolver::enumerate_ecu_families(store, &context);
    families.sort_by(|left, right| left.ecu_family.cmp(&right.ecu_family));

    // The words the self tests are shown with belong to their screens, not
    // to a module, so they are read once here rather than once per module.
    let screens = self_test_screens(store, &context);
    // The gateway in front of each sub-network (ADR-0039) and each
    // module's fitment, once per survey.
    let facts = module_facts_for(store, &context);

    let mut modules = Vec::new();
    for presence in families {
        let applicability = match presence.resolution {
            ApplicabilityResolution::Applicable => ModuleApplicability::Applicable,
            ApplicabilityResolution::InsufficientContext => {
                ModuleApplicability::InsufficientContext
            }
            ApplicabilityResolution::InsufficientEvidence => {
                ModuleApplicability::InsufficientEvidence
            }
            ApplicabilityResolution::NotApplicable => continue,
        };
        let names = module_names(&presence.ecu_family);
        let mut entry = ModuleSurveyEntry {
            ecu_family: presence.ecu_family.clone(),
            name: names.get("eng").cloned(),
            names,
            applicability,
            logical_network: presence.logical_network.clone(),
            request_id: None,
            response_id: None,
            backend_route: None,
            pins: None,
            bitrate_bps: None,
            protocol: None,
            route_validation: String::new(),
            identifier_read: not_applicable(),
            dtc_read: not_applicable(),
            readable_identifiers: Vec::new(),
            self_tests: Vec::new(),
            accepted_operations: Vec::new(),
            gateway: facts.gateways.get(&presence.ecu_family).cloned(),
            fitment: facts.fitments.get(&presence.ecu_family).cloned(),
            wake: facts.wakes.get(&presence.ecu_family).cloned(),
        };

        if applicability != ModuleApplicability::Applicable {
            let reason = match applicability {
                ModuleApplicability::InsufficientContext => {
                    "the vehicle description lacks a detail this module's data is qualified by"
                }
                _ => "the data for this module does not state which vehicles it applies to",
            };
            entry.identifier_read.reasons.push(reason.to_string());
            entry.dtc_read.reasons.push(reason.to_string());
            modules.push(entry);
            continue;
        }

        let family = presence.ecu_family.as_str();
        let resolve = |capability: &str| route(&context, family, capability);
        entry.identifier_read =
            route_summary(&mut entry, resolve(READ_DATA_BY_IDENTIFIER_CAPABILITY));
        // ADR-0029: a module on a K-line speaks DS2 or KWP2000, whose
        // read-only services carry their own names. The first resolution
        // has told us the protocol; a K-line module is resolved again
        // against the services its protocol crate speaks. A DS2 module
        // gives its fault memory in a way of its own, and one whose way is
        // not known is not asked for it.
        match k_line_read_capabilities(entry.protocol.as_deref()) {
            Some((identification, faults)) => {
                entry.identifier_read = route_summary(&mut entry, resolve(identification));
                entry.dtc_read = route_summary(&mut entry, resolve(faults));
                if entry.protocol.as_deref() == Some(ds2::PROTOCOL_FAMILY)
                    && !store
                        .names_in_words(family)
                        .iter()
                        .any(|name| facts.ds2_methods.contains_key(name))
                {
                    entry.dtc_read = RouteSummary {
                        status: RouteStatus::NotApplicable,
                        reasons: vec![NO_DS2_FAULT_MEMORY_REASON.to_string()],
                    };
                }
            }
            None => {
                entry.dtc_read =
                    route_summary(&mut entry, resolve(READ_DTC_INFORMATION_CAPABILITY));
                // A protocol the data names and this product does not speak
                // — KWP2000*, ROSCO — is the reason, said in those words.
                if let Some(protocol) = entry.protocol.clone() {
                    if protocol != UDS_PROTOCOL_FAMILY {
                        let reason = format!(
                            "protocol {protocol}: named in the data and not spoken by this product"
                        );
                        entry.identifier_read.reasons.push(reason.clone());
                        entry.dtc_read.reasons.push(reason);
                    }
                }
            }
        }
        let (accepted, ways) = accepted_operations_for(store, &context, family, car);
        entry.self_tests = settle_the_self_test(
            self_tests_of(store, &context, family, &screens),
            &accepted,
            &ways,
            car,
            older,
        );
        entry.accepted_operations = accepted;
        entry.readable_identifiers =
            DiagnosticEnvironmentResolver::readable_identifiers(store, &context, family)
                .into_iter()
                .map(identifier_summary)
                .collect();
        modules.push(entry);
    }

    let reachable = modules
        .iter()
        .filter(|module| {
            module.identifier_read.status == RouteStatus::Reachable
                || module.dtc_read.status == RouteStatus::Reachable
        })
        .count() as u32;
    let hypothesis = modules
        .iter()
        .filter(|module| {
            module.identifier_read.status == RouteStatus::Hypothesis
                || module.dtc_read.status == RouteStatus::Hypothesis
        })
        .count() as u32;
    let unreachable = modules.len() as u32 - reachable - hypothesis;
    let message = if modules.is_empty() {
        "No modules are known for this vehicle in the loaded data. Check the programme name and the SDD breakpoint marker, and that a library is loaded.".to_string()
    } else {
        format!(
            "{} modules known: {reachable} reachable over the adapter, {hypothesis} on a hypothesised route, {unreachable} not — each with the reason.",
            modules.len()
        )
    };
    VehicleSurveySnapshot {
        context: input.clone(),
        modules,
        reachable,
        hypothesis,
        unreachable,
        message,
    }
}

fn not_applicable() -> RouteSummary {
    RouteSummary {
        status: RouteStatus::NotApplicable,
        reasons: Vec::new(),
    }
}

/// The self tests a module declares on this car (ADR-0032). A free
/// function over a store, because the survey is one too.
/// What one module declares it will accept on this car (`ADR-0035`).
///
/// The module is part of what chooses these records, so it is part of the
/// context they are resolved against. Nothing here is an offer: the rows
/// carry the service, the session and the security level so that the cost of
/// an operation can be read long before anyone decides whether to allow one,
/// and every row carries the class that decision would have to grant.
///
/// Beside the rows come the ways SDD runs the module's routines, from the
/// same records: what makes a routine of the reviewed table runnable, and
/// what the self test is settled by.
fn accepted_operations_for(
    store: &KnowledgeStore,
    context: &VehicleContext,
    ecu_family: &str,
    car: &conditions::CarQualifiers,
) -> (Vec<AcceptedOperationSummary>, RoutineWays) {
    let mut context = context.clone();
    context.ecu_family = Some(ecu_family.to_string());
    let engine_stated = context.powertrain.is_some();
    // Named, so the store drops every record that belongs to another module
    // before it copies one or traces its evidence. Each of these records
    // names its module, so nothing is lost by asking for one; without it a
    // survey of seven hundred modules walked half a million records seven
    // hundred times over, which is what the owner watched it do (2026-09-16).
    let result = store.query(
        &KnowledgeQuery::for_vehicle(context)
            .with_ecu_family(ecu_family)
            .include_indeterminate(true),
    );
    let ways = routine_ways(&result, engine_stated, car);
    let mut found: Vec<AcceptedOperationSummary> = Vec::new();
    for entry in &result.records {
        if entry.applicability_resolution == ApplicabilityResolution::NotApplicable {
            continue;
        }
        let ClaimKey::IdentifierDefinition { namespace } = &entry.record.key else {
            continue;
        };
        let (kind, safety_class) = match namespace.as_str() {
            MODULE_WRITE_NAMESPACE => ("WRITE", "PERSISTENT_CHANGE"),
            MODULE_CONTROL_NAMESPACE => ("CONTROL", "VOLATILE_CONTROL"),
            MODULE_ROUTINE_NAMESPACE => ("ROUTINE", "SERVICE_ROUTINE"),
            _ => continue,
        };
        let KnowledgeValue::IdentifierDefinition {
            identifier,
            encoding,
            ..
        } = &entry.record.value
        else {
            continue;
        };
        let fields = parse_encoding(encoding.as_deref().unwrap_or_default());
        let field = |name: &str| fields.get(name).cloned().filter(|text| !text.is_empty());
        // A routine the reviewed table of ADR-0036 (2026-11-28) covers by
        // identifier and name, with no security level in front of it, is
        // the one kind of declaration the product runs, and since 2026-12-19
        // only in the way SDD's own data runs it; the self test has its own
        // list and its own rule.
        // A declaration of one engine's document (the diesel or the petrol
        // engine controller's, ADR-0035 amended 2026-12-09) whose engine
        // this car's description does not settle stays a declaration: it
        // is listed, and nothing runs it until the engine is stated.
        let engine_unsettled = !engine_stated
            && matches!(
                entry.record.applicability.powertrain,
                DimensionConstraint::OneOf { .. }
            );
        let line = (kind == "ROUTINE" && field("security").is_none())
            .then(|| reviewed_reset(identifier, field("name").as_deref()))
            .flatten();
        let settled = line.map(|line| {
            if engine_unsettled {
                return Err(RoutineWithheld::EngineNotStated);
            }
            let ways = ways.get(&line.identifier).map(Vec::as_slice);
            routine_runs::plan(
                ways.unwrap_or_default(),
                line.options,
                routine_runs::Gate::Menu,
                car,
            )
        });
        let run = settled.clone().and_then(Result::ok);
        found.push(AcceptedOperationSummary {
            kind: kind.to_string(),
            identifier: identifier.clone(),
            name: field("name"),
            service: field("service"),
            sessions: field("session")
                .map(|value| value.split_whitespace().map(str::to_string).collect())
                .unwrap_or_default(),
            security: field("security"),
            max_run_time: field("max_run_time"),
            restart_while_running: field("restart_while_running"),
            safety_class: safety_class.to_string(),
            runnable: line
                .filter(|_| run.is_some())
                .map(|line| line.kind.name().to_string()),
            line_kind: line.map(|line| line.kind.name().to_string()),
            run,
            withheld: settled.and_then(Result::err),
            other_names: Vec::new(),
        });
    }
    // One order a person can follow: by what it would cost, then by number.
    found.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| left.identifier.cmp(&right.identifier))
    });
    for one_number in found
        .chunk_by_mut(|left, right| left.kind == right.kind && left.identifier == right.identifier)
    {
        withhold_a_number_of_two_meanings(one_number);
    }
    found.dedup_by(|left, right| left.kind == right.kind && left.identifier == right.identifier);
    (found, ways)
}

/// The reset of the reviewed table a declaration names, by its number and its
/// name together. The self test has its own list and its own rule.
fn reviewed_reset(
    identifier: &str,
    name: Option<&str>,
) -> Option<&'static uds_execution::ReviewedRoutine> {
    uds_execution::reviewed_routine(routine_number(identifier)?, name.unwrap_or_default())
        .filter(|line| line.kind != uds_execution::RoutineKind::SelfTest)
}

/// The identifiers the ODST pack gives the self test: the digits of `0x0202`.
const SELF_TEST_IDS: [&str; 2] = ["202", "0202"];

/// How the self test is run on this module, or why it is not (`ADR-0036`,
/// amendment of 2026-12-19). SDD's run profile says it where it has the
/// module; where it has not, the module's own index and the screen still do:
/// the index declares the routine and the extended session it asks for, the
/// screen how long it runs, and no results are asked for, because nothing
/// says the module keeps any. A module whose index does not declare the
/// routine is given neither.
///
/// The time is the longer of the two the data gives: the screen says how
/// long the test takes, and the profile's own can be a few milliseconds,
/// which is SDD's way of not waiting for it.
fn settle_the_self_test(
    tests: Vec<SelfTest>,
    accepted: &[AcceptedOperationSummary],
    ways: &RoutineWays,
    car: &conditions::CarQualifiers,
    older: bool,
) -> Vec<SelfTestSummary> {
    let number = uds_execution::SELF_TEST_ROUTINE;
    let declared = accepted.iter().any(|row| {
        row.kind == "ROUTINE"
            && routine_number(&row.identifier) == Some(number)
            && row.security.is_none()
    });
    let line = uds_execution::reviewed_routine(number, "").filter(|_| declared);
    tests
        .into_iter()
        .map(|test| {
            let mut summary = test.summary;
            let Some(line) = line.filter(|_| SELF_TEST_IDS.contains(&summary.test_id.as_str()))
            else {
                return summary;
            };
            let settled = match (ways.get(&number), summary.time_ms, summary.timeout_ms) {
                _ if test.engine_open => Err(RoutineWithheld::EngineNotStated),
                (Some(ways), time_ms, _) => {
                    routine_runs::plan(ways, line.options, routine_runs::Gate::Module, car).map(
                        |plan| RoutineRunPlan {
                            time_ms: plan.time_ms.max(time_ms.unwrap_or_default()),
                            ..plan
                        },
                    )
                }
                // A copy from before the run profiles has a procedure for
                // no module: that is the copy's age, and the way of the
                // index and the screen is not taken for SDD's own.
                (None, ..) if older => Err(RoutineWithheld::LibraryOlder),
                (None, Some(time_ms), Some(_)) => Ok(RoutineRunPlan {
                    session: "03".into(),
                    time_ms,
                    start_option: None,
                    results: None,
                    before: Vec::new(),
                    after: Vec::new(),
                    occasions: Vec::new(),
                }),
                (None, ..) => Err(RoutineWithheld::NoProcedure),
            };
            summary.withheld = settled.as_ref().err().copied();
            summary.run = settled.ok();
            summary
        })
        .collect()
}

/// Every declaration of one number that may apply to the car, the one that
/// will be listed first. The number is one command whatever the documents
/// call it, and SDD's two diesel documents of one car call `0x4026` a reset
/// and "Component Replacement": so where any of them gives a number of the
/// reviewed table a name outside it, the number is listed with its other
/// names and nothing runs it (`ADR-0036`, amended 2026-12-15). Two names the
/// table covers are one meaning, and a declaration of an engine the car's
/// description does not settle counts, because it may be this car's.
///
/// Where SDD's run of the reset carries a byte after the number (amended
/// 2026-12-19) the number has several functions and the byte says which is
/// meant: the other names are other functions of it, not other meanings of
/// this command, and the reset is listed by its own name. So it is where
/// SDD's own data already closes the reset: that is the reason it is not
/// run, and a second name of the number adds nothing to it.
fn withhold_a_number_of_two_meanings(declarations: &mut [AcceptedOperationSummary]) {
    let reviewed = |row: &AcceptedOperationSummary| {
        row.kind == "ROUTINE" && reviewed_reset(&row.identifier, row.name.as_deref()).is_some()
    };
    if !declarations.iter().any(reviewed) || declarations.iter().all(reviewed) {
        return;
    }
    let settled = |row: &AcceptedOperationSummary| {
        let told_apart = row
            .run
            .as_ref()
            .is_some_and(|run| run.start_option.is_some());
        reviewed(row) && (told_apart || row.withheld.is_some())
    };
    let by_its_own_name = declarations
        .iter()
        .position(|row| row.run.is_some() && settled(row))
        .or_else(|| {
            declarations
                .iter()
                .all(|row| row.run.is_none())
                .then(|| declarations.iter().position(settled))
                .flatten()
        });
    if let Some(at) = by_its_own_name {
        declarations.swap(0, at);
        return;
    }
    let Some((listed, others)) = declarations.split_first_mut() else {
        return;
    };
    listed.runnable = None;
    listed.line_kind = None;
    listed.run = None;
    listed.withheld = None;
    for name in others.iter().filter_map(|row| row.name.as_ref()) {
        let said = |known: &String| known.eq_ignore_ascii_case(name);
        if !listed.name.as_ref().is_some_and(said) && !listed.other_names.iter().any(said) {
            listed.other_names.push(name.clone());
        }
    }
}

/// `key=value;…` back into its fields, the shape the ingest writes.
fn parse_encoding(encoding: &str) -> BTreeMap<String, String> {
    encoding
        .split(';')
        .filter_map(|field| field.split_once('='))
        .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
        .collect()
}

/// The unit separator the exported screen items put between a line's name
/// and the line itself.
const SCREEN_ITEM_SEPARATOR: char = '\u{1F}';

/// The words a self test's screens carry. They belong to the screen and not
/// to a module — SDD writes them once and every module's test points at them
/// — so they are gathered once for a survey rather than once for each of a
/// car's hundreds of modules. The query behind them is the expensive kind:
/// it walks the whole store, because a screen names no module to filter by.
#[derive(Debug, Default)]
pub struct SelfTestScreens {
    /// What each screen says, in English, as one text.
    screens: BTreeMap<String, String>,
    /// The same screens by line, each line under the mnemonic's name.
    items: BTreeMap<String, ScreenItems>,
    /// And the same lines in each other language the library carries.
    items_in: ScreenItemsByLanguage,
}

fn parse_screen_items(value: &str) -> ScreenItems {
    value
        .lines()
        .filter_map(|line| {
            let (name, text) = line.split_once(SCREEN_ITEM_SEPARATOR)?;
            Some((name.to_string(), text.to_string()))
        })
        .collect()
}

fn self_test_screens(store: &KnowledgeStore, context: &VehicleContext) -> SelfTestScreens {
    let of_a_screen = |record: &KnowledgeRecord| {
        claim_of(record).is_some_and(|name| {
            name.starts_with(ODST_SCREEN_ITEMS_CLAIM_PREFIX)
                || name.starts_with(ODST_SCREEN_CLAIM_PREFIX)
        })
    };
    let mut gathered = SelfTestScreens::default();
    for (record, _) in store.of_vehicle(context, of_a_screen) {
        let ClaimKey::Custom { name } = &record.key else {
            continue;
        };
        let KnowledgeValue::Text { value } = &record.value else {
            continue;
        };
        if let Some(remainder) = name.strip_prefix(ODST_SCREEN_ITEMS_CLAIM_PREFIX) {
            match screen_and_language(remainder) {
                (screen, None) => {
                    gathered
                        .items
                        .insert(screen.to_string(), parse_screen_items(value));
                }
                (screen, Some(language)) => {
                    gathered
                        .items_in
                        .entry(screen.to_string())
                        .or_default()
                        .insert(language.to_string(), parse_screen_items(value));
                }
            }
        } else if let Some(remainder) = name.strip_prefix(ODST_SCREEN_CLAIM_PREFIX) {
            // The other languages are read from their items, which carry
            // the names the lines are joined by; the text claim is English's.
            if let (screen, None) = screen_and_language(remainder) {
                gathered.screens.insert(screen.to_string(), value.clone());
            }
        }
    }
    gathered
}

/// The self tests of a module, under its own name first and then under the
/// second one SDD gives it (`ADR-0037`, amended 2026-12-19). A test both
/// name is one test.
fn self_tests_of(
    store: &KnowledgeStore,
    context: &VehicleContext,
    ecu_family: &str,
    gathered: &SelfTestScreens,
) -> Vec<SelfTest> {
    let mut found: Vec<SelfTest> = Vec::new();
    for name in store.names_of_module(ecu_family) {
        for test in self_tests_for(store, context, &name, gathered) {
            if !found
                .iter()
                .any(|known| known.summary.test_id == test.summary.test_id)
            {
                found.push(test);
            }
        }
    }
    found.sort_by(|left, right| test_order(&left.summary, &right.summary));
    found
}

/// SDD's order of a module's tests: by number, and by text where two numbers
/// are no numbers.
fn test_order(left: &SelfTestSummary, right: &SelfTestSummary) -> std::cmp::Ordering {
    let number = |test: &SelfTestSummary| test.test_id.parse::<u32>().unwrap_or(u32::MAX);
    number(left)
        .cmp(&number(right))
        .then_with(|| left.test_id.cmp(&right.test_id))
}

fn self_tests_for(
    store: &KnowledgeStore,
    context: &VehicleContext,
    ecu_family: &str,
    gathered: &SelfTestScreens,
) -> Vec<SelfTest> {
    // This module's own records only. A test and the screen it is given both
    // name their module, so the store can drop the rest before it copies a
    // record or traces its evidence.
    let result = store.query(
        &KnowledgeQuery::for_vehicle(context.clone())
            .with_ecu_family(ecu_family)
            .include_indeterminate(true),
    );
    // What the data does not rule out for this car. The year marker SDD
    // qualifies a test by stands on a dimension of its own, which the car's
    // description does not state: it is weighed below, against the marker
    // the car is described with.
    let applicable: Vec<_> = result
        .records
        .iter()
        .filter(|entry| entry.applicability_resolution != ApplicabilityResolution::NotApplicable)
        .collect();

    // Which screens this module's tests are given; the words themselves were
    // gathered once, for every module.
    let screens = &gathered.screens;
    let items = &gathered.items;
    let items_in = &gathered.items_in;
    let mut given: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for entry in &applicable {
        let ClaimKey::Custom { name } = &entry.record.key else {
            continue;
        };
        if !matches!(entry.record.value, KnowledgeValue::Text { .. }) {
            continue;
        }
        if let Some(screen) = name.strip_prefix(ODST_HELP_CLAIM_PREFIX) {
            given
                .entry(entry.record.entity.id.clone())
                .or_default()
                .push(screen.to_string());
        }
    }

    let prefix = format!("ODST-{ecu_family}-");
    let marker = context.other.get(SDD_YEAR_BREAKPOINT_DIMENSION);
    let mut found: Vec<SelfTest> = Vec::new();
    for entry in &applicable {
        if entry.record.entity.kind != EntityKind::DiagnosticCapability
            || !entry.record.entity.id.starts_with(&prefix)
            || is_another_years(&entry.record.applicability, marker)
        {
            continue;
        }
        let ClaimKey::Custom { name } = &entry.record.key else {
            continue;
        };
        if name != ODST_TEST_CLAIM {
            continue;
        }
        let KnowledgeValue::Text { value } = &entry.record.value else {
            continue;
        };
        let fields = parse_fields(value);
        let screen = given
            .get(&entry.record.entity.id)
            .and_then(|names| names.first());
        // The words a person reads are SDD's own (`ADR-0034`): its English
        // from the screen, and the same screen in each other language the
        // library carries, line for line by name — a name the other pack
        // lacks keeps its English, so the lists stay the screen's length.
        let mut description_texts: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let description: Vec<String> = match screen.and_then(|screen| items.get(screen)) {
            Some(english) => {
                if let Some(in_languages) = screen.and_then(|screen| items_in.get(screen)) {
                    for (language, theirs) in in_languages {
                        let by_name: BTreeMap<&str, &str> = theirs
                            .iter()
                            .map(|(name, text)| (name.as_str(), text.as_str()))
                            .collect();
                        let lines = english
                            .iter()
                            .map(|(name, line)| {
                                by_name
                                    .get(name.as_str())
                                    .map(|text| text.to_string())
                                    .unwrap_or_else(|| line.clone())
                            })
                            .collect();
                        description_texts.insert(language.clone(), lines);
                    }
                }
                english.iter().map(|(_, line)| line.clone()).collect()
            }
            // A library issued before the items were written: the text alone.
            None => screen
                .and_then(|screen| screens.get(screen))
                .map(|text| text.lines().map(str::to_string).collect())
                .unwrap_or_default(),
        };
        let summary = SelfTestSummary {
            test_id: fields.get("test").cloned().unwrap_or_default(),
            name: fields.get("name").cloned().unwrap_or_default(),
            time_ms: fields.get("time_ms").and_then(|value| value.parse().ok()),
            timeout_ms: fields
                .get("timeout_ms")
                .and_then(|value| value.parse().ok()),
            description,
            description_texts,
            model_years: year_markers(&entry.record.applicability),
            run: None,
            withheld: None,
            safety_class: "SERVICE_ROUTINE".into(),
        };
        // SDD gives many of the engine controller's tests to some engines
        // only: whether this car is one of them is not known until its
        // engine is.
        let engine_open = context.powertrain.is_none()
            && matches!(
                entry.record.applicability.powertrain,
                DimensionConstraint::OneOf { .. }
            );
        match found
            .iter_mut()
            .find(|known| known.summary.test_id == summary.test_id)
        {
            // One test, one row: SDD qualifies the same test once per car it
            // applies to, so the markers are gathered rather than the row
            // repeated.
            Some(known) => {
                for marker in summary.model_years {
                    if !known.summary.model_years.contains(&marker) {
                        known.summary.model_years.push(marker);
                    }
                }
                known.summary.model_years.sort();
                known.engine_open &= engine_open;
            }
            None => found.push(SelfTest {
                summary,
                engine_open,
            }),
        }
    }
    found
}

/// A self test as the list shows it, and whether SDD gives it to some
/// engines only while this car's is not stated.
struct SelfTest {
    summary: SelfTestSummary,
    engine_open: bool,
}

/// Whether a record's year markers say it is for another year of the
/// programme (`ADR-0032`, amended 2026-12-19). SDD writes one vocabulary on
/// two attributes: the tests carry the very markers the car's own documents
/// do, so a car whose marker is known has the tests of that marker and no
/// others. `BASE` names no year and rules nothing out, and neither does a
/// car described without its marker. One marker is written two ways, `MY02_5`
/// and `MY02.5`.
fn is_another_years(applicability: &knowledge::Applicability, marker: Option<&String>) -> bool {
    let plain = |text: &str| text.trim().replace('.', "_").to_ascii_uppercase();
    let Some(ours) = marker.map(|marker| plain(marker)) else {
        return false;
    };
    let theirs = year_markers(applicability);
    !theirs.is_empty()
        && theirs
            .iter()
            .map(|marker| plain(marker))
            .all(|marker| marker != ours && marker != "BASE")
}

/// SDD's own model-year markers on one record, verbatim (ADR-0032).
/// `Any` and `Unknown` state no marker and give none.
fn year_markers(applicability: &knowledge::Applicability) -> Vec<String> {
    match applicability.other.get(SDD_MODEL_YEAR_DIMENSION) {
        Some(DimensionConstraint::OneOf { values }) => values.clone(),
        _ => Vec::new(),
    }
}

/// One lineage record read back into an assembly (ADR-0033). The lists are
/// split before they are unescaped, so a part number carrying a separator
/// survives the round trip.
fn parse_assembly(text: &str) -> Option<CatalogueAssembly> {
    let mut fields: BTreeMap<&str, &str> = BTreeMap::new();
    for part in text.split(';') {
        if let Some((key, value)) = part.split_once('=') {
            fields.insert(key.trim(), value.trim());
        }
    }
    let assembly = unescape(fields.get("assembly")?);
    if assembly.is_empty() {
        return None;
    }
    let list = |key: &str| -> Vec<String> {
        fields
            .get(key)
            .map(|value| value.split('|').map(unescape).collect())
            .unwrap_or_default()
    };
    let pids = list("pids");
    let parts = list("parts");
    let types = list("types");
    let optional = |key: &str| {
        fields
            .get(key)
            .map(|value| unescape(value))
            .filter(|value| !value.is_empty())
    };
    Some(CatalogueAssembly {
        assembly,
        as_delivered: optional("as_delivered"),
        dated: optional("dated"),
        parts: pids
            .into_iter()
            .zip(parts)
            .zip(types)
            .map(|((pid, part), kind)| (pid, part, kind))
            .collect(),
    })
}

/// What the catalogue says about each number a passport run read
/// (ADR-0033), one answer per reading and in the same order. `None` where
/// the catalogue carries nothing for that module, or the module answered
/// nothing to compare.
///
/// The state is never a verdict. A difference has ordinary causes — a
/// replaced unit, another market, a dealer update, a catalogue that stopped
/// in 2022 — and this product ranks none of them.
pub fn catalogue_comparisons(
    assemblies: &BTreeMap<String, Vec<CatalogueAssembly>>,
    readings: &[PassportReading],
) -> Vec<Option<CatalogueComparison>> {
    // Which assembly each module turned out to be carrying: the first one
    // the catalogue names that the module itself reported.
    let mut carried: BTreeMap<&str, (&CatalogueAssembly, String)> = BTreeMap::new();
    for (family, known) in assemblies {
        let values: Vec<(&str, &str)> = readings
            .iter()
            .filter(|reading| &reading.ecu_family == family)
            .filter_map(|reading| {
                reading
                    .value
                    .as_deref()
                    .map(|value| (identifier_name(&reading.identifier), value))
            })
            .collect();
        let named = |assembly: &CatalogueAssembly, only: Option<&str>| {
            values.iter().find_map(|(pid, value)| {
                let wanted = only.is_none() || only == Some(*pid);
                (wanted && knowledge::part_number::same(value, &assembly.assembly))
                    .then(|| (*pid).to_string())
            })
        };
        let found = known
            .iter()
            // The identifier the catalogue says the assembly answers on
            // first, then any identifier that carried the same number.
            .find_map(|assembly| {
                named(assembly, assembly.as_delivered.as_deref()).map(|pid| (assembly, pid))
            })
            .or_else(|| {
                known
                    .iter()
                    .find_map(|assembly| named(assembly, None).map(|pid| (assembly, pid)))
            });
        if let Some((assembly, pid)) = found {
            carried.insert(family.as_str(), (assembly, pid));
        }
    }

    readings
        .iter()
        .map(|reading| {
            let known = assemblies.get(&reading.ecu_family)?;
            if known.is_empty() {
                return None;
            }
            let value = reading.value.as_deref()?;
            let pid = identifier_name(&reading.identifier);
            let Some((assembly, carrier)) = carried.get(reading.ecu_family.as_str()) else {
                return Some(CatalogueComparison {
                    state: CATALOGUE_NO_ASSEMBLY.into(),
                    expected: None,
                    part_type: None,
                    assembly: None,
                    dated: known.first().and_then(|entry| entry.dated.clone()),
                });
            };
            let dated = assembly.dated.clone();
            if pid == *carrier {
                // The number that identified the assembly agrees with the
                // catalogue by construction; saying so is worth a row.
                return Some(CatalogueComparison {
                    state: CATALOGUE_AGREES.into(),
                    expected: Some(assembly.assembly.clone()),
                    part_type: Some("Assembly".into()),
                    assembly: Some(assembly.assembly.clone()),
                    dated,
                });
            }
            match assembly
                .parts
                .iter()
                .find(|(known_pid, _, _)| known_pid == pid)
            {
                Some((_, expected, kind)) => Some(CatalogueComparison {
                    state: if knowledge::part_number::same(value, expected) {
                        CATALOGUE_AGREES.into()
                    } else {
                        CATALOGUE_DIFFERS.into()
                    },
                    expected: Some(expected.clone()),
                    part_type: Some(kind.clone()),
                    assembly: Some(assembly.assembly.clone()),
                    dated,
                }),
                None => Some(CatalogueComparison {
                    state: CATALOGUE_NOT_NAMED.into(),
                    expected: None,
                    part_type: None,
                    assembly: Some(assembly.assembly.clone()),
                    dated,
                }),
            }
        })
        .collect()
}

/// `0xF188` as the catalogue writes it: `F188`.
fn identifier_name(identifier: &str) -> &str {
    identifier
        .trim()
        .strip_prefix("0x")
        .or_else(|| identifier.trim().strip_prefix("0X"))
        .unwrap_or(identifier.trim())
}

/// The escaping of `ADR-0028`, undone.
fn unescape(value: &str) -> String {
    value
        .replace("%3D", "=")
        .replace("%7C", "|")
        .replace("%3B", ";")
        .replace("%25", "%")
}

/// The escaped `key=value;…` text of `ADR-0028`, read back.
fn parse_fields(text: &str) -> BTreeMap<String, String> {
    let unescape = |value: &str| {
        value
            .replace("%3D", "=")
            .replace("%7C", "|")
            .replace("%3B", ";")
            .replace("%25", "%")
    };
    text.split(';')
        .filter_map(|part| part.split_once('='))
        .map(|(key, value)| (unescape(key.trim()), unescape(value.trim())))
        .collect()
}

/// The first day a copy of the library was issued with how SDD runs a
/// module's routines in it (`ADR-0036`, amendment of 2026-12-19).
const RUN_PROFILES_ISSUED_SINCE: &str = "2026-12-19";

/// Why a DS2 module's fault memory is not asked for (ADR-0029, amendment of
/// 2026-12-19): each lays it out in a way of its own, and SDD has none for
/// this one.
pub const NO_DS2_FAULT_MEMORY_REASON: &str = "SDD reads no fault memory of this module";

/// The read-only services a K-line protocol crate speaks, in the names the
/// knowledge base records — the identification first, the faults second —
/// or none for a protocol this product does not speak.
fn k_line_read_capabilities(protocol: Option<&str>) -> Option<(&'static str, &'static str)> {
    match protocol {
        Some(ds2::PROTOCOL_FAMILY) => Some((
            ds2::ECU_IDENTIFICATION_CAPABILITY,
            ds2::FAULT_MEMORY_CAPABILITY,
        )),
        Some(kwp2000::PROTOCOL_FAMILY) => Some((
            kwp2000::READ_ECU_IDENTIFICATION_CAPABILITY,
            kwp2000::READ_FAULT_BLOCKS_CAPABILITY,
        )),
        _ => None,
    }
}

/// What the interface is told about one readable identifier: SDD's names
/// in every language it has, one list per language in the parameters'
/// order, English where a name is missing (ADR-0034, amended 2026-10-03),
/// and who qualified it (ADR-0022, amended 2026-11-15; ADR-0044).
pub fn identifier_summary(identifier: ReadableIdentifier) -> ReadableIdentifierSummary {
    let languages: BTreeSet<&String> = identifier
        .parameters
        .iter()
        .flat_map(|parameter| parameter.name_texts.keys())
        .collect();
    let parameter_texts = languages
        .into_iter()
        .map(|language| {
            (
                language.clone(),
                identifier
                    .parameters
                    .iter()
                    .map(|parameter| {
                        parameter
                            .name_texts
                            .get(language)
                            .cloned()
                            .unwrap_or_else(|| parameter.name.clone())
                    })
                    .collect(),
            )
        })
        .collect();
    ReadableIdentifierSummary {
        identifier: format!("0x{:04X}", identifier.identifier),
        quantity: reads_as_quantity(&identifier.parameters),
        passport: holds_passport(&identifier.parameters),
        units: identifier
            .parameters
            .iter()
            .map(|parameter| parameter.unit.clone().unwrap_or_default())
            .collect(),
        qualification: match identifier.qualification {
            diagnostic_environment::ReadableQualification::Vehicle => {
                app_contracts::IdentifierQualification::Vehicle
            }
            diagnostic_environment::ReadableQualification::Module => {
                app_contracts::IdentifierQualification::Module
            }
            // SDD's generic formatting, offered to every module (ADR-0044).
            diagnostic_environment::ReadableQualification::Generic => {
                app_contracts::IdentifierQualification::Generic
            }
        },
        parameter_texts,
        parameters: identifier
            .parameters
            .into_iter()
            .map(|parameter| parameter.name)
            .collect(),
    }
}

/// What the platform document states per module and the survey shows
/// beside the route: the gateway in front of its sub-network (ADR-0039)
/// and its `<fitment>`, by module.
#[derive(Default)]
struct ModuleFacts {
    gateways: BTreeMap<String, GatewaySummary>,
    fitments: BTreeMap<String, String>,
    wakes: BTreeMap<String, WakeSummary>,
    /// How each DS2 module gives its fault memory (ADR-0029).
    ds2_methods: BTreeMap<String, String>,
}

/// One pass over the records per survey, as the self tests' screens are
/// read. Where the rows of one module that may apply to this car disagree
/// on its fitment (a qualifier the description does not settle), none is
/// shown rather than a guess.
fn module_facts_for(store: &KnowledgeStore, context: &VehicleContext) -> ModuleFacts {
    let stated_of_a_module = |record: &KnowledgeRecord| {
        record.entity.kind == EntityKind::EcuFamily
            && claim_of(record).is_some_and(|name| {
                [
                    FITMENT_CLAIM,
                    DS2_FAULT_MEMORY_METHOD_CLAIM,
                    MODULE_CODE_CLAIM,
                    PHYSICAL_ADDRESS_CLAIM,
                    CONNECT_METHOD_CLAIM,
                    GATEWAY_CLAIM,
                ]
                .contains(&name)
            })
    };
    let mut facts = ModuleFacts::default();
    let mut fitments: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // SDD's own names of the modules, and the addresses of those that have
    // no identifiers: what a gateway and what is behind it are told by.
    let mut families: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut addresses: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (record, _) in store.of_vehicle(context, stated_of_a_module) {
        let (ClaimKey::Custom { name }, KnowledgeValue::Text { value }) =
            (&record.key, &record.value)
        else {
            continue;
        };
        if name == FITMENT_CLAIM {
            fitments
                .entry(record.entity.id.clone())
                .or_default()
                .insert(value.trim().to_string());
            continue;
        }
        if name == DS2_FAULT_MEMORY_METHOD_CLAIM {
            facts
                .ds2_methods
                .insert(record.entity.id.clone(), value.trim().to_string());
            continue;
        }
        if name == MODULE_CODE_CLAIM {
            families
                .entry(value.trim().to_string())
                .or_default()
                .insert(record.entity.id.clone());
            continue;
        }
        if name == PHYSICAL_ADDRESS_CLAIM {
            addresses
                .entry(record.entity.id.clone())
                .or_default()
                .insert(value.trim().to_string());
            continue;
        }
        if name == CONNECT_METHOD_CLAIM {
            let fields = parse_fields(value);
            if let (Some(module), Some(method)) = (
                fields
                    .get("module")
                    .cloned()
                    .filter(|text| !text.is_empty()),
                fields
                    .get("method")
                    .cloned()
                    .filter(|text| !text.is_empty()),
            ) {
                facts
                    .wakes
                    .entry(record.entity.id.clone())
                    .or_insert(WakeSummary { module, method });
            }
            continue;
        }
        if name != GATEWAY_CLAIM {
            continue;
        }
        let found = &mut facts.gateways;
        let fields = parse_fields(value);
        let field = |name: &str| fields.get(name).cloned().filter(|text| !text.is_empty());
        let (Some(module), Some(access_method)) = (field("gateway"), field("access")) else {
            continue;
        };
        let layout: Vec<String> = [
            "prefix",
            "main_net_mask",
            "sub_net_mask",
            "main_net_address",
            "sub_net_address",
        ]
        .iter()
        .filter_map(|name| field(name).map(|value| format!("{name}={value}")))
        .collect();
        found
            .entry(record.entity.id.clone())
            .or_insert(GatewaySummary {
                main_net: field("main_net"),
                sub_net: field("sub_net"),
                module,
                access_method,
                layout: (!layout.is_empty()).then(|| layout.join(";")),
                gateway_family: None,
                node_address: None,
            });
    }
    // One answer or none: two that disagree are not chosen between.
    let only = |found: Option<&BTreeSet<String>>| match found {
        Some(values) if values.len() == 1 => values.first().cloned(),
        _ => None,
    };
    for (module, gateway) in &mut facts.gateways {
        gateway.gateway_family = only(families.get(&gateway.module));
        gateway.node_address = only(addresses.get(module));
    }
    facts.fitments = fitments
        .into_iter()
        .filter_map(|(module, values)| {
            let mut values = values.into_iter();
            match (values.next(), values.next()) {
                (Some(only), None) => Some((module, only)),
                _ => None,
            }
        })
        .collect();
    facts
}

/// Why a route is a hypothesis, in the words of the decision it rests on:
/// a network-addressed sub-network reached on its main bus through its
/// gateway (ADR-0039) - the only binding such a bus has - or a bus bound
/// to the adapter on reasoning alone (ADR-0015).
fn hypothesis_reason(gateway: Option<&GatewaySummary>) -> String {
    match gateway {
        Some(gateway) if gateway.access_method == "NETWORK_ADDRESSED" => format!(
            "reached on {} through the gateway {} by the module's own address (ADR-0039): an unverified hypothesis that a first read-only request confirms or refutes",
            gateway.main_net.as_deref().unwrap_or("its main bus"),
            gateway.module
        ),
        _ => "the adapter route for this bus is an unverified hypothesis (ADR-0015); a first read-only request confirms or refutes it".to_string(),
    }
}

/// Why a module behind a gateway is not reached, from what the data says
/// about the gateway (ADR-0039): the routine SDD would send and this
/// build does not, or a layout the data does not compose.
fn gateway_reason(gateway: &GatewaySummary) -> String {
    match gateway.access_method.as_str() {
        "NETWORK_ADDRESSED" => match &gateway.layout {
            Some(layout) => format!(
                "behind the gateway {}: SDD addresses this sub-network with a 29-bit enhanced layout ({layout}) whose composition is not in the data (ADR-0039)",
                gateway.module
            ),
            None => format!(
                "behind the gateway {} by the module's own address, where a route and identifiers are recorded (ADR-0039)",
                gateway.module
            ),
        },
        "ROUTINE_CONTROL" => format!(
            "behind the gateway {}, which passes requests on only when told to by a routine command: read in the service mode, by a button of its own (ADR-0036, amendment of 2026-12-17)",
            gateway.module
        ),
        "NGI_NETWORK_ADDRESSED" => format!(
            "behind the gateway {} on NGI, by the module's own address, where a route and identifiers are recorded (ADR-0039)",
            gateway.module
        ),
        other => format!("behind the gateway {} by {other}", gateway.module),
    }
}

fn route_summary(entry: &mut ModuleSurveyEntry, route: Route) -> RouteSummary {
    match route.as_deref() {
        Err(error) => RouteSummary {
            status: RouteStatus::Indeterminate,
            reasons: vec![format!("query rejected: {error}")],
        },
        Ok(DiagnosticEnvironmentResolution::Resolved(plan)) => {
            fill_from_plan(entry, plan);
            entry.route_validation = validation_label(plan.validation_state).to_string();
            if route_is_hypothesis(plan) {
                RouteSummary {
                    status: RouteStatus::Hypothesis,
                    reasons: vec![hypothesis_reason(entry.gateway.as_ref())],
                }
            } else {
                RouteSummary {
                    status: RouteStatus::Reachable,
                    reasons: Vec::new(),
                }
            }
        }
        Ok(DiagnosticEnvironmentResolution::Indeterminate {
            partial,
            unresolved_facts,
        }) => {
            fill_from_partial(entry, partial);
            let mut reasons: Vec<String> = unresolved_facts
                .iter()
                .map(|fact| format!("{}: {}", field_label(fact.field), fact.reason))
                .collect();
            // A module behind a gateway says which gateway and why it waits,
            // from what the data says about it (ADR-0039).
            reasons.extend(entry.gateway.as_ref().map(gateway_reason));
            RouteSummary {
                status: RouteStatus::Indeterminate,
                reasons,
            }
        }
        Ok(DiagnosticEnvironmentResolution::Conflict { partial, conflicts }) => {
            fill_from_partial(entry, partial);
            RouteSummary {
                status: RouteStatus::Conflict,
                reasons: conflicts
                    .iter()
                    .map(|conflict| {
                        format!(
                            "{}: {} evidence-backed values disagree",
                            field_label(conflict.field),
                            conflict.candidates.len()
                        )
                    })
                    .collect(),
            }
        }
    }
}

/// A route rests on a hypothesis when any fact that places the module on an
/// adapter route — the backend route or the connector pins — is backed only
/// by unverified research.
/// A route is a hypothesis only while every trace behind its physical and
/// backend route is unverified research; one direct observation or one
/// document ends the hypothesis (ADR-0016 §7).
fn route_is_hypothesis(plan: &DiagnosticEnvironmentPlan) -> bool {
    let traces: Vec<_> = plan
        .backend_route
        .evidence
        .iter()
        .chain(plan.physical_route.evidence.iter())
        .collect();
    !traces.is_empty()
        && traces
            .iter()
            .any(|trace| trace.evidence_class == Some(EvidenceClass::UnverifiedResearch))
        && !traces.iter().any(|trace| {
            matches!(
                trace.evidence_class,
                Some(EvidenceClass::DirectObservation)
                    | Some(EvidenceClass::OemDocumentation)
                    | Some(EvidenceClass::StandardDocumentation)
            )
        })
}

/// The resolver's validation state in the words the UI and reports use.
pub fn validation_label(state: diagnostic_environment::ValidationState) -> &'static str {
    use diagnostic_environment::ValidationState;
    match state {
        ValidationState::Unverified => "UNVERIFIED",
        ValidationState::SourceBacked => "SOURCE_BACKED",
        ValidationState::Corroborated => "CORROBORATED",
        ValidationState::CaptureValidated => "CAPTURE_VALIDATED",
        ValidationState::Contradicted => "CONTRADICTED",
        ValidationState::Deprecated => "DEPRECATED",
    }
}

/// Whether the catalogue reads an identifier as a quantity - a number a
/// person watches, as engine speed or a voltage is: any parameter of it
/// with a real unit, a scaling, and no enumerated states. `int` is the
/// unit SDD gives a switch and a counter, so it is no unit here; a map
/// without a scaling is not read as a number; and a parameter with states
/// reads as a state however it is scaled. On the owner's X250
/// (2026-09-19) the PCM's 81 quantities by unit and scaling alone held 42
/// switches, flags and codes among them; by this rule it has 39 numbers.
pub fn reads_as_quantity(parameters: &[ReadableParameter]) -> bool {
    parameters.iter().any(|parameter| {
        let unit = parameter.unit.as_deref().unwrap_or("");
        let encoding = parameter.encoding.as_deref().unwrap_or("");
        !unit.is_empty()
            && unit != "int"
            && encoding.contains("scale=")
            && !encoding.contains("states=")
    })
}

/// Whether an identifier holds what the module is: a text (a part number,
/// a version) or a block of the configuration, read once and not watched.
pub fn holds_passport(parameters: &[ReadableParameter]) -> bool {
    decode::is_text(parameters)
        || parameters
            .iter()
            .filter_map(|parameter| parameter.encoding.as_deref())
            .any(|text| decode::parse_encoding(text).ccf.is_some())
}

fn fill_from_plan(entry: &mut ModuleSurveyEntry, plan: &DiagnosticEnvironmentPlan) {
    entry.logical_network = Some(plan.logical_network.value.clone());
    entry.request_id = Some(format!("0x{:X}", plan.physical_request_id.value));
    entry.response_id = Some(format!("0x{:X}", plan.physical_response_id.value));
    entry.backend_route = Some(plan.backend_route.value.route_id.clone());
    entry.pins = Some(pins_text(&plan.physical_route.value.pins));
    entry.bitrate_bps = Some(plan.bitrate_bps.value);
    entry.protocol = Some(plan.protocol_family.value.clone());
}

fn fill_from_partial(entry: &mut ModuleSurveyEntry, partial: &PartialDiagnosticEnvironment) {
    if entry.logical_network.is_none() {
        entry.logical_network = partial
            .logical_network
            .as_ref()
            .map(|field| field.value.clone());
    }
    if entry.request_id.is_none() {
        entry.request_id = partial
            .physical_request_id
            .as_ref()
            .map(|field| format!("0x{:X}", field.value));
    }
    if entry.response_id.is_none() {
        entry.response_id = partial
            .physical_response_id
            .as_ref()
            .map(|field| format!("0x{:X}", field.value));
    }
    if entry.backend_route.is_none() {
        entry.backend_route = partial
            .backend_route
            .as_ref()
            .map(|field| field.value.route_id.clone());
    }
    if entry.pins.is_none() {
        entry.pins = partial
            .physical_route
            .as_ref()
            .map(|field| pins_text(&field.value.pins));
    }
    if entry.bitrate_bps.is_none() {
        entry.bitrate_bps = partial.bitrate_bps.as_ref().map(|field| field.value);
    }
    if entry.protocol.is_none() {
        entry.protocol = partial
            .protocol_family
            .as_ref()
            .map(|field| field.value.clone());
    }
}

fn pins_text(pins: &[u8]) -> String {
    pins.iter().map(u8::to_string).collect::<Vec<_>>().join("/")
}

/// The resolver's field names in the words a person reading the survey needs.
fn field_label(field: EnvironmentField) -> String {
    match field {
        EnvironmentField::VehicleApplicability => "vehicle applicability".into(),
        EnvironmentField::EcuFamily => "module family".into(),
        EnvironmentField::DiagnosticImplementation => "software build".into(),
        EnvironmentField::LogicalNetwork => "bus".into(),
        EnvironmentField::PhysicalRoute => "connector pins".into(),
        EnvironmentField::BackendRoute => "adapter route".into(),
        EnvironmentField::Bitrate => "bit rate".into(),
        EnvironmentField::ProtocolFamily => "diagnostic protocol".into(),
        EnvironmentField::AddressingMode => "addressing mode".into(),
        EnvironmentField::CanIdFormat => "CAN identifier width".into(),
        EnvironmentField::SerialFraming => "serial line framing".into(),
        EnvironmentField::SerialWakeup => "serial line wake-up".into(),
        EnvironmentField::NetworkOpening => "the opening of the bus".into(),
        EnvironmentField::PhysicalRequestId => "request identifier".into(),
        EnvironmentField::PhysicalResponseId => "response identifier".into(),
        EnvironmentField::FunctionalRequestId => "functional request identifier".into(),
        EnvironmentField::ReadOnlyCapability => "read-only capability".into(),
        EnvironmentField::EvidenceClassification => "evidence classification".into(),
        EnvironmentField::ImplementationMarker(kind) => {
            format!("implementation marker {kind:?}")
        }
    }
}

/// Why the application did not load a copy (ADR-0019), in the words the
/// status line shows; the panel says the same in the interface language.
fn refusal_message(issue: &LibraryIssue) -> String {
    match issue.integrity {
        LibraryIssueIntegrity::NoStamp => "This library carries no issue stamp. The application loads only a copy issued to a named person; ask for one.".to_string(),
        LibraryIssueIntegrity::Unsigned => "The stamp of this copy is not signed. The library was not loaded; ask for a new copy.".to_string(),
        LibraryIssueIntegrity::BadSignature => "The stamp's signature is not the owner's. The library was not loaded; ask for a new copy.".to_string(),
        LibraryIssueIntegrity::Mismatch => format!("The data does not match its stamp (copy {}). The library was not loaded; ask for a new copy.", issue.issue_code),
        LibraryIssueIntegrity::StampRemoved => format!("The stamp file is missing; the data carries copy {}. The library was not loaded; ask for a new copy.", issue.issue_code),
        LibraryIssueIntegrity::Expired => format!("This copy, issued to {} until {}, has expired. The library was not loaded; ask for a new copy.", issue.issued_to, issue.valid_until),
        LibraryIssueIntegrity::Matches => String::new(),
    }
}

#[cfg(test)]
mod passport_tests {
    use super::*;

    fn parameter(encoding: &str, unit: &str) -> ReadableParameter {
        ReadableParameter {
            name: "a parameter".into(),
            encoding: Some(encoding.into()),
            unit: Some(unit.into()),
            name_texts: BTreeMap::new(),
            encoding_texts: BTreeMap::new(),
        }
    }

    /// A part number, a version or a block of the configuration is what the
    /// module is, read once; a number or a state is a value to watch.
    #[test]
    fn a_text_or_a_configuration_block_is_the_modules_passport() {
        assert!(holds_passport(&[parameter(
            "bytes=0..23;size=24;text=ascii",
            "int"
        )]));
        assert!(holds_passport(&[parameter(
            "ccf=CCF_BLOCK;offset=0;length=8",
            "int"
        )]));
        assert!(!holds_passport(&[parameter(
            "bytes=0..1;size=2;converter=X;scale=0.25;offset=0",
            "rpm"
        )]));
        assert!(!holds_passport(&[parameter(
            "bytes=0..0;size=1;states=0-0:Off,1-1:On",
            "int"
        )]));
    }
}

#[cfg(test)]
mod programme_tests {
    use super::*;

    #[test]
    fn a_marker_stands_until_the_next_of_its_programme_begins() {
        let marker = |name: &str, from, to| MarkerEntry {
            marker: name.into(),
            model_year_from: Some(from),
            model_year_to: to,
        };
        let ends = |markers: Vec<MarkerEntry>| -> Vec<Option<u16>> {
            without_gaps(markers)
                .into_iter()
                .map(|marker| marker.model_year_to)
                .collect()
        };
        assert_eq!(
            ends(vec![
                marker("MY05", 2005, Some(2009)),
                marker("MY10", 2010, Some(2010)),
                marker("MY12", 2012, Some(2013)),
                marker("MY14", 2014, None),
            ]),
            [Some(2009), Some(2011), Some(2013), None]
        );
        // Two names for one year end together; a marker of one year stays one.
        assert_eq!(
            ends(vec![
                marker("MY02.5", 2002, Some(2002)),
                marker("MY02_5", 2002, Some(2003)),
                marker("MY04", 2004, Some(2004)),
                marker("MY05", 2005, None),
            ]),
            [Some(2003), Some(2003), Some(2004), None]
        );
    }

    fn entry(
        program: &str,
        markers: &[(&str, Option<u16>)],
        engines: &[(&str, &[&str])],
    ) -> ProgrammeEntry {
        ProgrammeEntry {
            program: program.into(),
            markers: markers
                .iter()
                .map(|(marker, from)| MarkerEntry {
                    marker: marker.to_string(),
                    model_year_from: *from,
                    model_year_to: None,
                })
                .collect(),
            powertrains: engines
                .iter()
                .map(|(engine, _)| engine.to_string())
                .collect(),
            variants: engines
                .iter()
                .flat_map(|(_, variants)| variants.iter().map(|one| one.to_string()))
                .collect(),
            variants_by_powertrain: engines
                .iter()
                .map(|(engine, variants)| PowertrainVariants {
                    powertrain: engine.to_string(),
                    variants: variants.iter().map(|one| one.to_string()).collect(),
                })
                .collect(),
        }
    }

    /// The overview of a file packed before 2026-12-16: a car whose code two
    /// of SDD's files write in small letters was listed twice, the second time
    /// with markers of no known year. It is one car, with the years known and
    /// nothing of either entry lost.
    #[test]
    fn a_programme_written_in_small_letters_is_the_same_programme() {
        let whole = entry(
            "PROGRAM-A",
            &[("MY14", Some(2014)), ("MY18", None)],
            &[("V6", &[]), ("V8", &["5L"])],
        );
        let small = entry(
            "program-a",
            &[("MY14", None), ("MY16", Some(2016)), ("MY18", Some(2018))],
            &[("I4", &["2L"]), ("V8", &["4.2L"])],
        );
        let other = entry("PROGRAM-B", &[("MY10", Some(2010))], &[]);
        let expected = vec![
            entry(
                "PROGRAM-A",
                &[
                    ("MY14", Some(2014)),
                    ("MY16", Some(2016)),
                    ("MY18", Some(2018)),
                ],
                &[("I4", &["2L"]), ("V6", &[]), ("V8", &["4.2L", "5L"])],
            ),
            other.clone(),
        ];
        assert_eq!(
            one_entry_per_programme(vec![whole, other.clone(), small]),
            expected
        );
        // A list without such a car comes out as it went in.
        assert_eq!(one_entry_per_programme(expected.clone()), expected);
    }
}

#[cfg(test)]
mod streaming_load_tests {
    use super::*;
    use std::cell::Cell;

    /// ADR-0040, decision 2: a file whose bytes change between the reading
    /// that checked it and the reading that ingests it discards the whole
    /// load, and nothing from the folder stays in.
    #[test]
    fn a_file_that_changes_between_its_two_readings_discards_the_load() {
        let dir = std::env::temp_dir().join(format!("prowlone-stream-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (_, text) = BUILT_IN_MANIFESTS[0];
        std::fs::write(dir.join("one.json"), text).unwrap();

        let readings = Cell::new(0);
        let open = |path: &Path| -> std::io::Result<Box<dyn std::io::Read>> {
            readings.set(readings.get() + 1);
            let mut bytes = std::fs::read(path)?;
            if readings.get() > 1 {
                // Still well-formed JSON, but not the bytes first read.
                bytes.extend_from_slice(b"\n");
            }
            Ok(Box::new(std::io::Cursor::new(bytes)))
        };
        let changed = KnowledgeLibrary::load_directory_from(&dir, "2026-11-08", &[], false, &open);
        assert_eq!(readings.get(), 2);
        assert_eq!(changed.snapshot().state, LibraryState::Failed);
        assert!(
            changed
                .snapshot()
                .message
                .contains("changed while the library was being read"),
            "{}",
            changed.snapshot().message
        );
        assert_eq!(
            changed.snapshot().records,
            KnowledgeLibrary::built_in().snapshot().records
        );

        // The same folder read twice alike loads.
        let steady = |path: &Path| -> std::io::Result<Box<dyn std::io::Read>> {
            Ok(Box::new(std::io::Cursor::new(std::fs::read(path)?)))
        };
        let loaded = KnowledgeLibrary::load_directory_from(&dir, "2026-11-08", &[], false, &steady);
        assert_ne!(loaded.snapshot().state, LibraryState::Failed);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
