//! The vehicle on the bench (ADR-0020), built from the loaded library: one
//! responder per module the survey names, on its bus and identifiers,
//! answering the read-only services the application sends — fault codes,
//! identifiers, the calibration identification — with values shaped by the
//! catalogue and made from a seed. Everything it says is synthetic; it
//! proves the software above it and never a car, which is why every value
//! it produces reaches the screen labelled so.
//!
//! A reading it makes up is a number a car could show - a supply near 13 V,
//! a sensor channel inside its 0...5 V, a temperature between 20 and 95 C -
//! in the parameter's own unit, written through the parameter's own converter
//! into the parameter's own bytes, and wandering with the request count so a
//! chart has a line to draw (ADR-0020, amendment of 2026-09-17). Only an
//! identifier the catalogue places nothing in draws plain bytes from the seed.
//!
//! What it answers comes from the same base that tells the application what
//! to ask: a module the library does not mount does not exist here, a bus the
//! library binds to no pins is silent here, and an identifier the catalogue
//! does not list draws the negative response a real module would give.
//!
//! The fault codes follow a **scenario number** the session connects with.
//! `0` is the healthy vehicle: every module answers and none reports a code,
//! which is the case a car in good order presents and which the application
//! must show as plainly as a broken one. Any other number seeds the draw:
//! each module gets none, one or two codes taken from those the library
//! describes for that very family, so one number always paints one picture,
//! a different number paints a different one, and a tester who quotes the
//! number can be shown the same screen again. An ordinary car has them among
//! the codes the rules of its diagnosis go by (`ADR-0053`), where the library
//! holds any: those its model is known for.

mod adblue;
mod alarm_memory;
mod crash_record;
mod engine;
mod equipment;
mod fuel_trim;
mod gearbox;
mod gears;
mod kept;
mod misfire;
mod past;
mod stop_start;
mod terrain_modes;
mod timing_chain;

use app_contracts::{ModuleSurveyEntry, RoutineRunPlan, VehicleContextInput};
use diagnostic_environment::{
    DiagnosticEnvironmentResolver, ReadableIdentifier, ReadableParameter,
};
use diagnostic_session::ccf::{
    block_bytes, decode, lists_shifted, CcfOption, CcfParameter, LIST_ENTRY, LIST_HEADER,
    LIST_ROOM_UNIT, ROW_LENGTH,
};
use diagnostic_session::decode::{
    full_width, is_text, parameters_span, parse_encoding, placed_span, Encoding,
};
use diagnostic_session::fault_records::CLOCK;
use diagnostic_session::misfire::ENGINE_FAMILIES;
use diagnostic_session::presence::{evaluate, PresenceRules, Verdict};
use diagnostic_session::stop_start::POWER_MODE;
use diagnostic_session::{vehicle_context, CatalogueAssembly, KnowledgeLibrary, VehicleContext};
use obd_j1979::bench::{
    current_data_response, cvn_response, dtc_list_response, ecu_name_response,
    freeze_frame_response, in_use_performance_response, negative_response, support_response,
    vin_response,
};
use obd_j1979::dtc::{dtc_text, DtcKind};
use obd_j1979::support::is_support_item;
pub use past::BenchPast;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};
use transport_api::{BenchBus, BenchRoute, CanFrame, CanId};

pub use engine::BenchEngine;
use equipment::Battery;

/// ISO-TP padding, as the application pads its own requests.
const PADDING: u8 = 0x00;
/// The default and the extended diagnostic session, as ISO 14229 numbers them.
const DEFAULT_SESSION: u8 = 0x01;
const EXTENDED_SESSION: u8 = 0x03;
/// The on-demand self test.
const SELF_TEST_ROUTINE: u16 = 0x0202;
/// The VIN identifier every module answers, with the described vehicle's VIN.
const VIN_IDENTIFIER: u16 = 0xF190;
/// "Running", and told for certain.
const ENGINE_RUNS: u8 = 0x67;
/// Data bytes for an identifier whose catalogue entry records no byte range.
const UNKNOWN_IDENTIFIER_LENGTH: usize = 4;
/// A VIN of the bench's own, when the session names none.
const BENCH_VIN: &str = "SAJBENCH000000001";
/// The calibration identification the bench's powertrain module reports.
const BENCH_CALIBRATION_ID: &[u8; 16] = b"BENCH-SYNTH-CAL1";
/// ISO 15765-4: the request every legislated responder hears, and the eight
/// addresses those responders sit at. A module at one of them speaks the
/// legislated services on the bench; any other module refuses them, as a
/// module outside the standard does.
const OBD_FUNCTIONAL_REQUEST_ID: u32 = 0x7DF;
const OBD_RESPONDER_REQUEST_IDS: std::ops::RangeInclusive<u32> = 0x7E0..=0x7E7;
/// The engine's under the standard's 29-bit identifiers.
const LONG_ENGINE_REQUEST_ID: u32 = 0x18DA_10F1;
/// The PIDs the bench's engine controller reports, with their standing-engine
/// values: idle, warm, at rest. Real enough to draw, synthetic all the same.
const OBD_CURRENT_DATA: &[(u8, &[u8])] = &[
    (0x03, &[0x02, 0x00]),
    (0x04, &[0x40]),
    (0x05, &[0x7B]),
    (0x06, &[0x82]),
    (0x07, &[0x7E]),
    (0x0B, &[0x21]),
    (0x0C, &[0x0B, 0xB8]),
    (0x0D, &[0x00]),
    (0x0E, &[0x90]),
    (0x0F, &[0x3C]),
    (0x10, &[0x01, 0x90]),
    (0x11, &[0x2A]),
    (0x1C, &[0x06]),
    (0x1F, &[0x00, 0x78]),
    (0x21, &[0x00, 0x00]),
    (0x2F, &[0x80]),
    (0x30, &[0x1E]),
    (0x31, &[0x03, 0xE8]),
    (0x33, &[0x65]),
    (0x42, &[0x36, 0xB0]),
    (0x46, &[0x3F]),
    (0x5C, &[0x5A]),
    (0x5E, &[0x00, 0x64]),
];
/// PID `0x42`, the control module's voltage: the one legislated value that
/// follows the battery.
const OBD_CONTROL_MODULE_VOLTAGE: u8 = 0x42;
/// What the rail reads on a scenario ending in nine, everywhere the bench
/// answers it: the battery read's `0x402A`, PID `0x42`, and a live read of
/// a module's supply. One rail, one number, as on a car (`ADR-0030`,
/// amendment of 2026-09-19, later).
const LOW_BATTERY_VOLTS: f64 = 11.2;
/// The rail at the connector as the stand-in adapter measures it: the
/// 14.0 V PID `0x42` reads by default, 11.2 V on a low-battery scenario.
const CONNECTOR_MILLIVOLTS: u32 = 14_000;
const CONNECTOR_LOW_BATTERY_MILLIVOLTS: u32 = 11_200;
/// The same 11.2 V as PID `0x42` writes it: 11 200 mV.
const OBD_LOW_BATTERY_VOLTAGE: &[u8] = &[0x2B, 0xC0];
/// The scenario on which every module is healthy and reports nothing.
pub const SCENARIO_HEALTHY: u32 = 0;
/// The scenario a session starts on, when nobody chose another.
pub const SCENARIO_DEFAULT: u32 = 1;
/// Draws attempted per module before the fixed list is fallen back on; a
/// draw that lands on a code no wire format can carry is spent.
const DRAW_ATTEMPTS: usize = 24;
/// Fault codes tried on a module the library describes nothing for, as text
/// and failure type. Generic enough to exist in most catalogues, so even a
/// thin library shows that the read path works.
const CANDIDATE_FAULTS: &[(&str, u8)] = &[
    ("P0300", 0x00),
    ("P0171", 0x00),
    ("P0700", 0x00),
    ("U0100", 0x87),
    ("U0155", 0x87),
    ("U0140", 0x87),
    ("B1A08", 0x11),
    ("C0035", 0x11),
];
/// The fault reported when the library describes none of the candidates.
const FALLBACK_FAULT: (&str, u8) = ("U0100", 0x87);
/// Faults reported per module, at most.
const FAULTS_PER_MODULE: usize = 2;
/// The gateway mode of ADR-0036's amendment of 2026-12-17 as it goes on the
/// wire, and how the data writes that a gateway is opened by it. Written here
/// and not taken from the code the bench is there to check.
const GATEWAY_MODE: [u8; 2] = [0x03, 0x00];
const OPENED_BY_ROUTINE: &str = "ROUTINE_CONTROL";

/// The kilometres an ordinary car has behind it, and in how many of its
/// modules it reports faults at the most.
const ORDINARY_KILOMETRES: f64 = 118_000.0;
const ORDINARY_FAULTS: usize = 3;
/// How often a slow module says that it is still working.
const STILL_WORKING: Duration = Duration::from_secs(1);
/// "Request correctly received, response pending" (ISO 14229-1).
const RESPONSE_PENDING: u8 = 0x78;

/// How the car on the bench is, beside the faults its scenario paints. The
/// scenario's number says it by itself (`of`); ProwlOne DX's digital model
/// has a hand on each (ADR-0049).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BenchMood {
    /// The rail stands in SDD's low band (`ADR-0030`).
    pub low_battery: bool,
    /// Nobody answers on the medium-speed bus.
    pub silent_ms_can: bool,
    /// An ordinary car and not a test piece: what its own configuration
    /// leaves out is not there, three modules at the most report faults, and
    /// every module has counted the same kilometres.
    pub ordinary: bool,
    /// The engine's module takes so long over its fault codes: one on a
    /// tester's car kept the application waiting for two minutes.
    pub slow_engine: Option<Duration>,
    /// One of the engine's cylinders misfires, where SDD has its check for
    /// that engine.
    pub misfire: bool,
    /// What its automatic gearbox has learned, where SDD has its check for it.
    pub gearbox: BenchGearbox,
    /// What its engine burns, where SDD has its check for that.
    pub mixture: BenchMixture,
    /// Its timing chain, where SDD has its check for it.
    pub chain: BenchChain,
    /// Its tank of exhaust fluid and the catalyst, where SDD has its checks of
    /// them.
    pub adblue: BenchAdBlue,
    /// What its airbags' module remembers, where SDD reads that.
    pub crashes: BenchCrashes,
    /// What the module of its body remembers of the alarm, where SDD reads
    /// that.
    pub alarm: BenchAlarm,
    /// What it was driven on, where SDD reads that.
    pub terrain: BenchTerrain,
    /// How it was treated before it was shown to a buyer.
    pub past: BenchPast,
    /// Its engine by JLR's code, where the catalogue it was chosen from has one:
    /// what its configuration names. The kind in its description cannot tell a
    /// 2.7 from a 3.0.
    pub engine: Option<BenchEngine>,
}

/// How far the bench's gearbox has got (`ADR-0057`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BenchGearbox {
    #[default]
    Sound,
    /// A clutch of it takes longer to fill than it may.
    Worn,
    /// Two of its clutches have learned too few times, and it is driven until
    /// they have.
    Learning,
    /// One of its clutches does not take hold: the fourth gear and the fifth do
    /// not engage.
    Slipping,
}

/// What mixture the bench's engine burns (`ADR-0058`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BenchMixture {
    #[default]
    Sound,
    /// Air gets in past the meter: too lean at idle.
    Air,
    /// The last row of cylinders is short of fuel under load.
    Starved,
}

/// How the timing chain of the bench's engine is (`ADR-0067`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BenchChain {
    #[default]
    Sound,
    /// It has stretched farther than it may, and the engine has noticed.
    Stretched,
}

/// How the fluid that cleans the bench's exhaust is (`ADR-0059`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BenchAdBlue {
    #[default]
    Sound,
    /// There is enough of it, and the engine warns all the same: it is driven
    /// until the engine has tried the catalyst.
    Warns,
    /// The tank is filled farther than its sensor sees.
    Overfull,
}

/// What the airbags' module of the bench's car remembers (`ADR-0060`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BenchCrashes {
    /// Nothing: it has never been hit.
    #[default]
    None,
    /// It hit something, and the airbags went off.
    Fired,
    /// It was hit from behind, too lightly for them.
    Struck,
    /// The one after the other, years apart: there is room for no more.
    Both,
    /// The module is out of another car.
    AnotherCars,
}

/// What the module of the bench's body remembers of the alarm (`ADR-0065`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BenchAlarm {
    /// Nothing: it has never gone off.
    #[default]
    None,
    /// Eight times in one night, by something that moved inside.
    Night,
    /// Time after time by a switch that takes a closed bonnet for an open one.
    Switch,
}

/// What the bench's car was driven on, by the module that counts it
/// (`ADR-0068`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BenchTerrain {
    /// Roads alone: no mode for rough ground was ever set.
    #[default]
    Roads,
    /// Snow, mud, sand and stones, all its life.
    Rough,
    /// Its counters have been erased, and have begun again.
    Erased,
}

impl BenchMood {
    /// What a scenario's number has always said of the car.
    pub fn of(scenario: u32) -> Self {
        Self {
            low_battery: low_battery_scenario(scenario),
            ..Self::default()
        }
    }
}

/// An answer a slow module has not given yet.
struct Held {
    route: BenchRoute,
    request_id: u32,
    service: u8,
    payload: Vec<u8>,
    due: Instant,
    said: Instant,
}

/// How SDD names the record in which a gateway lists the modules on its
/// network, and the address the bench's gateways have there themselves.
const NETWORK_SNAPSHOT: &str = "Snapshot of the sub-network";
const GATEWAYS_OWN_NODE: u8 = 0x6E;

struct ModuleResponder {
    family: String,
    /// The scenario put the battery in SDD's low band (`ADR-0030`,
    /// amendment of 2026-09-19), so the interface's precondition line can be
    /// run in without a car.
    low_battery: bool,
    /// The kilometres the whole car has, where it is an ordinary one.
    kilometres: Option<f64>,
    /// What an ordinary car's battery monitor counts of its battery.
    battery: Option<OrdinaryBattery>,
    route: BenchRoute,
    request_id: u32,
    response_id: u32,
    extended: bool,
    /// Identifier to the number of data bytes it answers with.
    identifiers: BTreeMap<u16, usize>,
    /// Identifier to the parameters the catalogue places in it, so a
    /// reading can be written the way the decoder reads it: a believable
    /// number in the parameter's own unit, through its own converter.
    readings: BTreeMap<u16, Vec<ReadableParameter>>,
    /// Identifiers whose payload is a text (ADR-0027): answered with a
    /// part-number-shaped string rather than walking bytes.
    texts: BTreeSet<u16>,
    /// The numbers an ordinary car's module carries, from JLR's own
    /// catalogue (ADR-0033): answered in place of the made-up ones.
    part_numbers: BTreeMap<u16, String>,
    /// Identifiers that answer a block of the car configuration (ADR-0028):
    /// a deterministic block in which every option is one SDD lists and the
    /// VIN field holds the bench's VIN, built from the same layout the
    /// decoder uses.
    configuration: BTreeMap<u16, Vec<u8>>,
    /// SDD's own name for the module's diagnostic protocol. On a CAN bus it
    /// is `ISO14229` and nothing reads it; on a serial line it decides which
    /// framing the module answers in (`ADR-0029`).
    protocol: String,
    /// Faults as they go on the wire: code high, code low, failure type.
    /// A clear (ADR-0036) empties the list for the rest of the session; the
    /// scenario's faults return with the next connection.
    faults: Vec<[u8; 3]>,
    /// The module behind it that a gateway is passing requests on to, by
    /// its address; none until a tester starts the mode, and none again when
    /// it is stopped or the default session comes back.
    passing_on: Option<u16>,
    /// The record in which a gateway lists the modules on its network, and
    /// their addresses, itself first.
    network: Option<(u16, Vec<u8>)>,
    /// The routines this module runs, each in the way the library says SDD
    /// runs it there (`ADR-0036`, amendment of 2026-12-19).
    routines: BTreeMap<u16, RoutineStart>,
    /// The self test is running and has been asked for its results this many
    /// times: none while it is not running.
    self_test: Option<u8>,
    /// The diagnostic session the module is in: the default one until a
    /// tester opens another (ADR-0036). Half the bench's modules clear
    /// their codes in the default session and half ask for the extended
    /// one, so both paths of a service operation run on the bench.
    session: u8,
    /// Consecutive frames waiting for the tester's flow control.
    pending: Vec<Vec<u8>>,
    /// Requests this module has answered with a value; the values walk
    /// with it.
    answered: u32,
    /// What it wrote down when its faults came, and its clock (ADR-0052).
    kept: kept::Kept,
    /// What the airbags' module says for itself, by the identifier; nothing
    /// where it refuses, having nothing to give (`ADR-0060`).
    remembers: BTreeMap<u16, Option<Vec<u8>>>,
    /// The numbers its kin know and its own list does not say (`ADR-0064`),
    /// of those it has.
    beyond: BTreeSet<u16>,
    /// What it has counted of an ordinary car's past.
    past: Option<past::Past>,
}

/// How a routine is started on a bench module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RoutineStart {
    /// The session it is started in. One of the default session is accepted
    /// in the extended one as well; one of the extended session is not
    /// accepted in the default one, as a module of a car says.
    session: u8,
    /// The byte that follows its number, where one does.
    option: Option<u8>,
    /// Whether the module keeps results of it.
    results: bool,
}

/// The routines a module runs, from what its own survey entry says of them.
/// Every module answers the self test, in the extended session where the
/// library says no other.
fn routines_of(entry: &ModuleSurveyEntry) -> BTreeMap<u16, RoutineStart> {
    let start = |run: &RoutineRunPlan| RoutineStart {
        session: if run.session == "01" {
            DEFAULT_SESSION
        } else {
            EXTENDED_SESSION
        },
        option: run
            .start_option
            .as_deref()
            .and_then(|byte| u8::from_str_radix(byte, 16).ok()),
        results: run.results.is_some(),
    };
    let mut routines = BTreeMap::from([(
        SELF_TEST_ROUTINE,
        RoutineStart {
            session: EXTENDED_SESSION,
            option: None,
            results: true,
        },
    )]);
    for operation in &entry.accepted_operations {
        if let (Some(number), Some(run)) = (
            parse_id(&operation.identifier).and_then(|id| u16::try_from(id).ok()),
            operation.run.as_ref(),
        ) {
            routines.insert(number, start(run));
        }
    }
    if let Some(run) = entry.self_tests.iter().find_map(|test| test.run.as_ref()) {
        routines.insert(SELF_TEST_ROUTINE, start(run));
    }
    routines
}

/// How a module behind a gateway meets the bench's scenario: an optional one
/// may be missing from the ring, or sit on it and say nothing, as on a car.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BehindGateway {
    Answers,
    Silent,
    Missing,
}

/// One module of a sub-network the data opens with a routine command
/// (`ADR-0036`, amendment of 2026-12-17). It has no identifiers of its own:
/// its answers go out as the gateway's.
struct SubNetworkResponder {
    gateway: String,
    address: u16,
    presence: BehindGateway,
    module: ModuleResponder,
}

/// The vehicle described in the session, as far as the library describes it.
pub struct BenchVehicle {
    label: String,
    vin: String,
    modules: Vec<ModuleResponder>,
    /// The modules behind a gateway that passes requests on when told to.
    behind: Vec<SubNetworkResponder>,
    mood: BenchMood,
    /// The answer a slow module is working on.
    held: Option<Held>,
    /// Its cylinders, where SDD's list says how they stand.
    engine: Option<misfire::Engine>,
    trips: Trips,
    /// What it is equipped with, as its own configuration says.
    equipped: Option<BTreeMap<String, String>>,
}

/// What the car does while a check of it goes on, each by a clock of its own;
/// none where SDD has no such check for this car.
struct Trips {
    /// The engine, warming up for the check of its chain.
    chain: Option<timing_chain::Chain>,
    /// Round the block, to stop and to start by itself.
    drive: Option<stop_start::Drive>,
    /// What teaches the gearbox.
    gearbox: Option<gearbox::Gearbox>,
    /// Its gears, one after another.
    gears: Option<gears::Gears>,
    /// The engine at idle and at speed.
    mixture: Option<fuel_trim::Mixture>,
    /// The exhaust, until the engine has tried its catalyst.
    exhaust: Option<adblue::Exhaust>,
}

impl Trips {
    /// What a module gives for an identifier at this moment of a check;
    /// nothing where it is none of one that is under way.
    fn answer(&mut self, family: &str, identifier: u16, now: Instant) -> Option<Vec<u8>> {
        // The chain first, and the gears next: the engine's speed and its warmth
        // are the chain's while it is checked, and the gear and the oil theirs
        // while they are gone through; the other checks ask for them too.
        let chain = self.chain.as_mut();
        chain
            .and_then(|chain| chain.answer(family, identifier, now))
            .or_else(|| self.gears.as_mut()?.answer(family, identifier, now))
            .or_else(|| self.mixture.as_mut()?.answer(family, identifier, now))
            .or_else(|| self.drive.as_mut()?.answer(family, identifier, now))
            .or_else(|| self.gearbox.as_mut()?.answer(family, identifier, now))
            .or_else(|| self.exhaust.as_mut()?.answer(family, identifier, now))
    }

    /// The chain, where this is the module that knows of it.
    fn chain_of(&self, family: &str) -> Option<&timing_chain::Chain> {
        self.chain.as_ref().filter(|one| one.is_of(family))
    }

    /// The exhaust, where this is the module that sees to it.
    fn exhaust_of(&mut self, family: &str) -> Option<&mut adblue::Exhaust> {
        self.exhaust.as_mut().filter(|one| one.is_of(family))
    }
}

impl BenchVehicle {
    /// Build the vehicle the library describes for this session's context.
    /// Modules without a request identifier, a response identifier and a
    /// bound route are left out and stay silent, exactly as the survey says
    /// they are unreachable.
    pub fn from_library(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        vin: Option<&str>,
        scenario: u32,
    ) -> Self {
        Self::in_a_mood(library, input, vin, scenario, BenchMood::of(scenario))
    }

    /// The same vehicle, its battery, its lines and its engine as `mood` says
    /// and not as the scenario's number would.
    pub fn in_a_mood(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        vin: Option<&str>,
        scenario: u32,
        mood: BenchMood,
    ) -> Self {
        let context = vehicle_context(input);
        let store = library.store();
        let layout = library.ccf_layout(&context);
        let bench_vin = vin
            .map(str::trim)
            .filter(|vin| vin.len() == 17)
            .unwrap_or(BENCH_VIN);
        // An ordinary car's configuration says what its VIN and its build say:
        // its brand, model year, fuel and gearbox.
        let mut own_battery = None;
        let fixed = if mood.ordinary {
            let decoded = library.decode_vin(bench_vin);
            let words = decoded
                .attributes
                .iter()
                .map(|attribute| attribute.value.as_str())
                .chain(input.powertrain.as_deref())
                .collect::<Vec<_>>()
                .join(" ");
            let mut fixed = fixed_by_the_car(
                &layout,
                &words,
                &input.vehicle_program,
                input.model_year,
                input.powertrain.as_deref(),
                mood.engine,
            );
            fixed_by_the_modules(&layout, &library.presence_rules(&context), &mut fixed);
            let lists = WATCH_THE_BATTERY.map(|family| {
                DiagnosticEnvironmentResolver::readable_identifiers(store, &context, family)
                    .into_iter()
                    .filter(|one| one.identifier == BATTERY_TYPE)
                    .flat_map(|one| battery_types(&one.parameters))
                    .map(|(_, name)| name)
                    .collect()
            });
            if let Some((setting, value, battery)) = Battery::of_the_car(&layout, &lists) {
                fixed.insert(setting, value);
                own_battery = Some(battery);
            }
            fixed
        } else {
            BTreeMap::new()
        };
        // The bench's car is equipped as its own configuration says, and its
        // modules run the routines of a car so equipped: a reset that waits
        // for the configuration finds the module ready for it once read.
        let equipped = own_configuration(library, &context, &layout, bench_vin, &fixed);
        let left_out: BTreeSet<String> = match &equipped {
            Some(options) if mood.ordinary => {
                evaluate(&library.presence_rules(&context), &layout, options)
                    .into_iter()
                    .filter(|module| module.verdict == Verdict::NotFitted)
                    .map(|module| module.ecu_family)
                    .collect()
            }
            _ => BTreeSet::new(),
        };
        let survey = library.survey_configured(input, equipped.as_ref());
        let by_the_rules = if mood.ordinary && scenario != SCENARIO_HEALTHY {
            library.codes_of_the_rules(input, equipped.as_ref())
        } else {
            BTreeMap::new()
        };
        let known_faults = |family: &str| {
            if mood.ordinary && scenario != SCENARIO_HEALTHY {
                KnownFaults::of(library, &context, family, &by_the_rules)
            } else {
                KnownFaults::default()
            }
        };
        let is_automatic = survey.modules.iter().any(|one| one.ecu_family == "TCM");
        let responder = |entry: &ModuleSurveyEntry,
                         request: u32,
                         response: u32,
                         route: BenchRoute|
         -> ModuleResponder {
            let generic = library.generic_identifiers();
            let shown = mood.ordinary.then_some(ORDINARY_KILOMETRES);
            let kilometres = shown.map(|shown| mood.past.counted_by(&entry.ecu_family, shown));
            let described = DiagnosticEnvironmentResolver::readable_identifiers(
                store,
                &context,
                &entry.ecu_family,
            );
            let erased = mood.past.erased_kilometres_ago();
            let kept = kept::Kept::of(&described, generic, scenario, kilometres, erased);
            // It answers all it may be read by on this car, and a seeded few
            // of SDD's generic identifiers (ADR-0044) - the lowest, and one in
            // forty of the rest - so asking a bench module finds something, as
            // asking a car's does; the same few every time for the same
            // module. The engine block holds the standard engine parameters
            // among them as well (`holds_engine_standard`).
            let read_by = library.read_by(&context, &entry.ecu_family);
            let mut readable = read_by.identifiers.clone();
            // And most of what its kin know beyond its own list (ADR-0064).
            let family = &entry.ecu_family;
            let has = |item: &&ReadableIdentifier| {
                bench_has(family, item.identifier) && !is_of_another_car(item, is_automatic)
            };
            let not_now = |item: &&ReadableIdentifier| bench_keeps_back(family, item.identifier);
            let beyond = || read_by.beyond.iter();
            readable.extend(beyond().filter(has).cloned());
            let own: BTreeSet<u16> = read_by
                .identifiers
                .iter()
                .chain(beyond())
                .map(|item| item.identifier)
                .collect();
            let first = generic.iter().map(|item| item.identifier).min();
            readable.extend(
                generic
                    .iter()
                    .filter(|item| {
                        !own.contains(&item.identifier)
                            && (Some(item.identifier) == first
                                || holds_engine_standard(&entry.ecu_family, item.identifier)
                                || bench_holds_generic(&entry.ecu_family, item.identifier))
                    })
                    .cloned(),
            );
            let texts: BTreeSet<u16> = readable
                .iter()
                .filter(|identifier| is_text(&identifier.parameters))
                .map(|identifier| identifier.identifier)
                .collect();
            let readings: BTreeMap<u16, Vec<ReadableParameter>> = readable
                .iter()
                .map(|identifier| (identifier.identifier, identifier.parameters.clone()))
                .collect();
            let mut identifiers: BTreeMap<u16, usize> = readable
                .into_iter()
                .map(|identifier| {
                    (
                        identifier.identifier,
                        parameters_span(&identifier.parameters)
                            .unwrap_or(UNKNOWN_IDENTIFIER_LENGTH),
                    )
                })
                .collect();
            identifiers.insert(VIN_IDENTIFIER, 17);
            let configuration: BTreeMap<u16, Vec<u8>> = library
                .ccf_blocks(&context, &entry.ecu_family)
                .into_iter()
                .map(|(identifier, blocks)| {
                    (
                        identifier,
                        configuration_as_fixed(
                            &entry.ecu_family,
                            &blocks,
                            &layout,
                            bench_vin,
                            &fixed,
                        ),
                    )
                })
                .collect();
            ModuleResponder {
                family: entry.ecu_family.clone(),
                passing_on: None,
                network: None,
                routines: routines_of(entry),
                self_test: None,
                low_battery: mood.low_battery,
                kilometres,
                battery: mood
                    .ordinary
                    .then(|| ordinary_battery(input, scenario, mood.low_battery))
                    .map(|battery| OrdinaryBattery {
                        kind: own_battery,
                        ..battery
                    }),
                protocol: entry.protocol.clone().unwrap_or_default(),
                route,
                request_id: request,
                response_id: response,
                extended: request > 0x7FF,
                identifiers,
                readings,
                texts,
                part_numbers: if mood.ordinary {
                    carried_parts(
                        &library.catalogue_assemblies(&context, &entry.ecu_family),
                        input.model_year,
                        &format!(
                            "{}|{}|{}",
                            entry.ecu_family,
                            input.vehicle_program,
                            input.model_year.unwrap_or_default()
                        ),
                        scenario != SCENARIO_HEALTHY
                            && mixed(&format!("{}|{scenario}|software", entry.ecu_family)) % 9 == 0,
                    )
                } else {
                    BTreeMap::new()
                },
                configuration,
                faults: choose_faults(
                    library,
                    &entry.ecu_family,
                    known_faults(&entry.ecu_family).codes,
                    scenario,
                ),
                session: DEFAULT_SESSION,
                pending: Vec::new(),
                answered: 0,
                kept,
                remembers: beyond()
                    .filter(not_now)
                    .map(|item| (item.identifier, None))
                    .collect(),
                beyond: beyond().filter(has).map(|item| item.identifier).collect(),
                past: past::Past::of(&mood),
            }
        };
        let mut modules = Vec::new();
        for entry in &survey.modules {
            let (Some(request), Some(response), Some(route)) = (
                entry.request_id.as_deref().and_then(parse_id),
                entry.response_id.as_deref().and_then(parse_id),
                entry.backend_route.as_deref().and_then(parse_route),
            ) else {
                continue;
            };
            if !left_out.contains(&entry.ecu_family) {
                modules.push(responder(entry, request, response, route));
            }
        }
        if mood.ordinary {
            keep_few_faults(&mut modules, scenario, known_faults);
        }
        let engine = misfire::Engine::of(library, input, mood.misfire);
        let mixture = fuel_trim::Mixture::of(library, input, mood.mixture);
        let gearbox =
            gearbox::Gearbox::of(library, input, bench_vin, equipped.as_ref(), mood.gearbox);
        let gears = gears::Gears::of(library, input, bench_vin, equipped.as_ref(), mood.gearbox);
        let own_number = |family: &str, identifier: u16| {
            let its = modules.iter().find(|module| module.family == family)?;
            its.part_numbers.get(&identifier).cloned()
        };
        let chain = timing_chain::Chain::of(
            library,
            input,
            bench_vin,
            equipped.as_ref(),
            mood.chain,
            own_number,
        );
        let mut exhaust =
            adblue::Exhaust::of(library, input, bench_vin, equipped.as_ref(), mood.adblue);
        let airbags = crash_record::Airbags::of(
            library,
            input,
            bench_vin,
            equipped.as_ref(),
            mood.crashes,
            mood.past.gone(ORDINARY_KILOMETRES),
        );
        if let Some(airbags) = airbags {
            let its = |module: &&mut ModuleResponder| module.family == airbags.family;
            if let Some(module) = modules.iter_mut().find(its) {
                module.faults.extend(airbags.codes);
                module.remembers.extend(airbags.answers);
            }
        }
        let equipped_as = equipped.as_ref();
        if let Some(body) =
            alarm_memory::Body::of(library, input, bench_vin, equipped_as, mood.alarm)
        {
            let its = |module: &&mut ModuleResponder| module.family == body.family;
            if let Some(module) = modules.iter_mut().find(its) {
                module.remembers.extend(body.answers);
            }
        }
        let gone = mood.past.gone(ORDINARY_KILOMETRES);
        if let Some(ground) =
            terrain_modes::Ground::of(library, input, bench_vin, equipped_as, mood.terrain, gone)
        {
            let its = |module: &&mut ModuleResponder| module.family == ground.family;
            if let Some(module) = modules.iter_mut().find(its) {
                module.remembers.extend(ground.answers);
            }
        }
        let of_a_cylinder = engine.as_ref().and_then(misfire::Engine::code);
        let of_the_mixture = mixture.as_ref().map(fuel_trim::Mixture::codes);
        for module in &mut modules {
            let is_asked = |one: &fuel_trim::Mixture| one.is_of(&module.family);
            let of_a_cylinder = of_a_cylinder.filter(|_| is_the_engine(module));
            let of_the_mixture = of_the_mixture
                .as_ref()
                .filter(|_| mixture.as_ref().is_some_and(is_asked));
            let of_the_gearbox = gearbox.as_ref().map(|one| one.codes_of(&module.family));
            let codes = of_the_mixture.into_iter().flatten().copied();
            let codes = codes.chain(of_the_gearbox.into_iter().flatten().copied());
            let of_the_gears = gears.as_ref().map(|one| one.codes_of(&module.family));
            let codes = codes.chain(of_the_gears.into_iter().flatten().copied());
            let of_the_chain = chain.as_ref().map(|one| one.codes_of(&module.family));
            let codes = codes.chain(of_the_chain.into_iter().flatten().copied());
            let of_the_exhaust = exhaust.as_mut().filter(|one| one.is_of(&module.family));
            let of_the_exhaust = of_the_exhaust.map(|one| {
                module.faults.retain(|fault| !one.clashes_with(*fault));
                one.settle(&mut module.kept, Instant::now());
                one.codes()
            });
            let codes = codes.chain(of_the_exhaust.into_iter().flatten());
            for code in of_a_cylinder.into_iter().chain(codes) {
                if !module.faults.contains(&code) {
                    module.faults.push(code);
                }
            }
        }
        // What sits behind a gateway the data opens with a routine command
        // answers through that gateway, where the gateway is on the bench.
        let mut behind = Vec::new();
        for entry in &survey.modules {
            let Some(gateway) = entry.gateway.as_ref() else {
                continue;
            };
            if gateway.access_method != OPENED_BY_ROUTINE {
                continue;
            }
            let (Some(family), Some(address)) = (
                gateway.gateway_family.as_deref(),
                gateway
                    .node_address
                    .as_deref()
                    .and_then(parse_id)
                    .and_then(|address| u16::try_from(address).ok()),
            ) else {
                continue;
            };
            let Some(front) = modules
                .iter()
                .find(|module: &&ModuleResponder| module.family == family)
            else {
                continue;
            };
            let module = responder(entry, front.request_id, front.response_id, front.route);
            behind.push(SubNetworkResponder {
                gateway: family.to_string(),
                address,
                presence: presence_behind_gateway(entry, scenario),
                module,
            });
        }
        // Asked for the snapshot of its network, a gateway names itself and
        // the modules on it, as the one of an X152 did (2026-12-20).
        for gateway in &mut modules {
            let listed = gateway.readings.iter().find(|(_, parameters)| {
                parameters
                    .iter()
                    .any(|parameter| parameter.name.starts_with(NETWORK_SNAPSHOT))
            });
            let Some((&identifier, _)) = listed else {
                continue;
            };
            let nodes = behind
                .iter()
                .filter(|node| {
                    node.gateway == gateway.family && node.presence != BehindGateway::Missing
                })
                .filter_map(|node| u8::try_from(node.address).ok());
            gateway.network = Some((
                identifier,
                std::iter::once(GATEWAYS_OWN_NODE).chain(nodes).collect(),
            ));
        }
        let label = match (&input.year_breakpoint, input.model_year) {
            (Some(marker), _) => format!("{} {marker}", input.vehicle_program),
            (None, Some(year)) => format!("{} {year}", input.vehicle_program),
            (None, None) => input.vehicle_program.clone(),
        };
        Self {
            label,
            vin: vin
                .map(str::trim)
                .filter(|vin| vin.len() == 17)
                .unwrap_or(BENCH_VIN)
                .to_string(),
            modules,
            behind,
            mood,
            held: None,
            engine,
            trips: Trips {
                chain,
                drive: stop_start::Drive::of(
                    library,
                    input,
                    bench_vin,
                    equipped.as_ref(),
                    mood.low_battery,
                ),
                gearbox,
                gears,
                mixture,
                exhaust,
            },
            equipped,
        }
    }

    /// What its configuration says when it is read: the option each parameter
    /// holds. `None` for a car the data describes none for.
    pub fn equipped(&self) -> Option<&BTreeMap<String, String>> {
        self.equipped.as_ref()
    }

    /// What a module gives for an identifier at this moment of a check; nothing
    /// where it is none of one that is under way.
    pub fn on_the_trip(
        &mut self,
        ecu_family: &str,
        identifier: u16,
        now: Instant,
    ) -> Option<Vec<u8>> {
        self.trips.answer(ecu_family, identifier, now)
    }

    /// What a module answers to a request at this moment; nothing where it is
    /// not on the bench, or keeps silent.
    pub fn answer_at(&mut self, ecu_family: &str, request: &[u8], now: Instant) -> Option<Vec<u8>> {
        let mut modules = self.modules.iter_mut();
        let module = modules.find(|module| module.family == ecu_family)?;
        let (trips, engine) = (&mut self.trips, &mut self.engine);
        Self::answer_now(&self.vin, trips, engine, module, request, now)
    }

    /// The same, of the module in hand: what it does while a check of the car
    /// goes on, and otherwise what it always answers.
    fn answer_now(
        vin: &str,
        trips: &mut Trips,
        engine: &mut Option<misfire::Engine>,
        module: &mut ModuleResponder,
        request: &[u8],
        now: Instant,
    ) -> Option<Vec<u8>> {
        if let Some(exhaust) = trips.exhaust_of(&module.family) {
            exhaust.settle(&mut module.kept, now);
        }
        let driven = match request {
            [0x22, high, low] => {
                let identifier = u16::from_be_bytes([*high, *low]);
                trips
                    .answer(&module.family, identifier, now)
                    .map(|data| [&[0x62, *high, *low], data.as_slice()].concat())
            }
            // By its address: four bytes of it, and how many are asked for.
            [0x23, 0x14, address @ .., size] => {
                let chain = trips.chain_of(&module.family);
                chain.map(|chain| chain.at_the_place(address, *size, module.session))
            }
            [0x06, monitors @ ..] if is_the_engine(module) => {
                let engine = engine.as_mut();
                engine.map(|engine| engine.answer(monitors, now))
            }
            [0x01, asked @ ..] if is_the_engine(module) => {
                let [lamp, ..] = Self::obd_monitor_status(module);
                trips.exhaust_of(&module.family).map(|exhaust| {
                    Self::current_data(module, asked, |pid| exhaust.by_the_standard(pid, lamp, now))
                })
            }
            _ => None,
        };
        let answer = driven.or_else(|| Self::answer(vin, module, request))?;
        // The codes are gone, and with them what the engine has tried.
        if let ([0x14, ..], Some(0x54)) = (request, answer.first()) {
            if let Some(exhaust) = trips.exhaust_of(&module.family) {
                exhaust.forget();
            }
        }
        Some(answer)
    }

    /// Mode 01: what is asked for, as `instead` has it or as the bench's
    /// engine always says.
    fn current_data(
        module: &ModuleResponder,
        asked: &[u8],
        instead: impl Fn(u8) -> Option<Vec<u8>>,
    ) -> Vec<u8> {
        let told = |pid: &u8| {
            let bytes = instead(*pid).or_else(|| Self::obd_pid_bytes(module, *pid))?;
            Some((*pid, bytes))
        };
        let answered: Vec<(u8, Vec<u8>)> = asked.iter().filter_map(told).collect();
        if answered.is_empty() {
            return negative_response(0x01, 0x31);
        }
        let pairs: Vec<(u8, &[u8])> = answered
            .iter()
            .map(|(pid, bytes)| (*pid, bytes.as_slice()))
            .collect();
        current_data_response(&pairs)
    }

    /// How many modules answer on the bench.
    pub fn module_count(&self) -> usize {
        self.modules.len()
    }

    /// The families that answer, in survey order.
    pub fn families(&self) -> Vec<&str> {
        self.modules
            .iter()
            .map(|module| module.family.as_str())
            .collect()
    }

    fn answer(vin: &str, module: &mut ModuleResponder, request: &[u8]) -> Option<Vec<u8>> {
        let service = *request.first()?;
        if (0x01..=0x0A).contains(&service) && service != 0x09 {
            return Some(Self::answer_legislated(module, request));
        }
        Some(match service {
            0x22 => {
                let identifier = u16::from_be_bytes([*request.get(1)?, *request.get(2)?]);
                if let Some(record) = module.remembers.get(&identifier) {
                    let [_, asked @ ..] = request else {
                        return None;
                    };
                    return Some(match record {
                        Some(bytes) => [&[0x62], asked, bytes].concat(),
                        // SDD takes conditions not correct for "nothing is
                        // recorded".
                        None => vec![0x7F, 0x22, 0x22],
                    });
                }
                // Its ignition is on and its engine runs, by whichever module
                // has a word for it.
                if identifier == POWER_MODE && module.identifiers.contains_key(&identifier) {
                    return Some([&[0x62], &request[1..3], &[ENGINE_RUNS]].concat());
                }
                // A clock is asked to tell the time.
                if let Some(ticks) = (identifier == CLOCK)
                    .then(|| module.kept.clock(0.0))
                    .flatten()
                {
                    let mut payload = vec![0x62, (identifier >> 8) as u8, identifier as u8];
                    payload.extend(ticks);
                    return Some(payload);
                }
                match module.identifiers.get(&identifier) {
                    Some(length) => {
                        let mut payload = vec![0x62, (identifier >> 8) as u8, identifier as u8];
                        if identifier == VIN_IDENTIFIER {
                            payload.extend_from_slice(vin.as_bytes());
                        } else if let Some((_, nodes)) =
                            module.network.as_ref().filter(|(at, _)| *at == identifier)
                        {
                            payload.extend_from_slice(nodes);
                            payload.resize(3 + (*length).max(nodes.len()), 0);
                        } else if let Some(block) = module.configuration.get(&identifier) {
                            payload.extend_from_slice(block);
                        } else if module.texts.contains(&identifier) {
                            let text = module
                                .part_numbers
                                .get(&identifier)
                                .cloned()
                                .unwrap_or_else(|| synthetic_text(&module.family, identifier));
                            payload.extend_from_slice(text.as_bytes());
                        } else if let Some(bytes) = synthetic_battery(
                            identifier,
                            module
                                .readings
                                .get(&identifier)
                                .map(Vec::as_slice)
                                .unwrap_or_default(),
                            *length,
                            module.low_battery,
                            module.battery.as_ref(),
                        ) {
                            // A battery the card can draw, and every row of
                            // it marked SYNTHETIC (ADR-0030, ADR-0020).
                            payload.extend_from_slice(&bytes);
                        } else {
                            // The value walks with the number of requests
                            // this module has answered, so a live read has
                            // something to draw; the walk is deterministic.
                            // A reading the catalogue places is a number a
                            // car could show; only an identifier it places
                            // nothing in draws plain bytes.
                            module.answered = module.answered.wrapping_add(1);
                            let reading = module.readings.get(&identifier).and_then(|parameters| {
                                let read = match module.beyond.contains(&identifier) {
                                    true => reading_beyond,
                                    false => synthetic_reading,
                                };
                                read(
                                    &module.family,
                                    parameters,
                                    *length,
                                    module.answered,
                                    module.low_battery,
                                    module.kilometres,
                                )
                            });
                            match reading {
                                Some(mut bytes) => {
                                    let its = module.readings.get(&identifier);
                                    if let (Some(past), Some(its)) = (&module.past, its) {
                                        past.write(its, &mut bytes);
                                    }
                                    payload.extend_from_slice(&bytes);
                                }
                                None => payload.extend(synthetic_bytes(
                                    &module.family,
                                    identifier,
                                    *length,
                                    module.answered,
                                )),
                            }
                        }
                        payload
                    }
                    None => vec![0x7F, 0x22, 0x31],
                }
            }
            0x19 => match request.get(1) {
                Some(0x02) => {
                    let mut payload = vec![0x59, 0x02, 0xFF];
                    for fault in &module.faults {
                        payload.extend_from_slice(fault);
                        payload.push(module.kept.status(&module.family, *fault));
                    }
                    payload
                }
                // What it keeps of one of its codes, every record of it: none
                // of a code it does not hold.
                Some(&sub @ (0x04 | 0x06)) if kept::keeps_records(&module.family) => {
                    match request.get(2..) {
                        Some(&[high, middle, low, 0xFF]) => {
                            let fault = [high, middle, low];
                            if !module.faults.contains(&fault) {
                                vec![0x7F, 0x19, 0x31]
                            } else if sub == 0x04 {
                                module.kept.snapshot(&module.family, fault)
                            } else {
                                module.kept.counters(&module.family, fault)
                            }
                        }
                        _ => vec![0x7F, 0x19, 0x13],
                    }
                }
                _ => vec![0x7F, 0x19, 0x12],
            },
            0x09 => match request.get(1) {
                Some(0x04) => {
                    let mut payload = vec![0x49, 0x04, 0x01];
                    payload.extend_from_slice(BENCH_CALIBRATION_ID);
                    payload
                }
                Some(&info_type) if Self::speaks_legislated(module) => {
                    Self::answer_vehicle_information(vin, module, info_type)
                }
                _ => vec![0x7F, 0x09, 0x12],
            },
            // The diagnostic session (ADR-0036): the default one and the
            // extended one open, and the module says which it is in, with
            // the standard's timing parameters after it.
            0x10 => match request.get(1) {
                Some(&session) if session == DEFAULT_SESSION || session == EXTENDED_SESSION => {
                    module.session = session;
                    // A routine that runs in the extended session stops with it.
                    if session == DEFAULT_SESSION {
                        module.self_test = None;
                    }
                    vec![0x50, session, 0x00, 0x32, 0x01, 0xF4]
                }
                _ => vec![0x7F, 0x10, 0x12],
            },
            // The clear (ADR-0036): every code, or nothing. A module of the
            // asking half refuses it in the default session with the one
            // refusal the extended session answers.
            0x14 => match request.get(1..4) {
                Some([0xFF, 0xFF, 0xFF]) => {
                    if module.session != EXTENDED_SESSION
                        && asks_for_extended_session(&module.family)
                    {
                        vec![0x7F, 0x14, 0x7F]
                    } else {
                        module.faults.clear();
                        if let Some(past) = &mut module.past {
                            past.erase();
                        }
                        vec![0x54]
                    }
                }
                Some(_) => vec![0x7F, 0x14, 0x31],
                None => vec![0x7F, 0x14, 0x13],
            },
            // A routine (ADR-0036, step 2), started in the session and with
            // the byte the library says SDD starts it with on this module
            // (amendment of 2026-12-19); any other is out of range, as a
            // real module says.
            0x31 => match (request.get(1), request.get(2..4)) {
                (Some(&sub), Some(&[high, low])) if (0x01..=0x03).contains(&sub) => {
                    let number = u16::from_be_bytes([high, low]);
                    match module.routines.get(&number).copied() {
                        None => vec![0x7F, 0x31, 0x31],
                        Some(start)
                            if start.session == EXTENDED_SESSION
                                && module.session != EXTENDED_SESSION =>
                        {
                            vec![0x7F, 0x31, 0x7F]
                        }
                        // The self test: started, it runs; asked for its
                        // results once it says it is still busy, and the
                        // second time it answers a fixed status record -
                        // passed, then two bytes of its own; stopped, it
                        // stops.
                        Some(_) if number == SELF_TEST_ROUTINE => match (sub, module.self_test) {
                            (0x01, _) => {
                                module.self_test = Some(0);
                                vec![0x71, 0x01, high, low]
                            }
                            (0x02, Some(_)) => {
                                module.self_test = None;
                                vec![0x71, 0x02, high, low]
                            }
                            (0x03, Some(0)) => {
                                module.self_test = Some(1);
                                vec![0x7F, 0x31, 0x21]
                            }
                            (0x03, Some(_)) => {
                                vec![0x71, 0x03, high, low, 0x00, 0xA5, 0x5A]
                            }
                            // Nothing was started, so nothing can be asked
                            // of it or stopped.
                            _ => vec![0x7F, 0x31, 0x24],
                        },
                        // A reset: the start's answer carries its one status
                        // byte. A stop, or a request for results of one that
                        // keeps none, is out of sequence.
                        Some(start) => match (sub, request.get(4..)) {
                            (0x01, given) => match (start.option, given.unwrap_or_default()) {
                                (None, []) => vec![0x71, 0x01, high, low, 0x00],
                                (Some(byte), [one]) if *one == byte => {
                                    vec![0x71, 0x01, high, low, 0x00]
                                }
                                (Some(_), [_]) => vec![0x7F, 0x31, 0x31],
                                _ => vec![0x7F, 0x31, 0x13],
                            },
                            (0x03, _) if start.results => vec![0x71, 0x03, high, low, 0x00],
                            _ => vec![0x7F, 0x31, 0x24],
                        },
                    }
                }
                (Some(_), Some(_)) => vec![0x7F, 0x31, 0x31],
                _ => vec![0x7F, 0x31, 0x13],
            },
            0x3E => match request.get(1) {
                Some(sub) if sub & 0x80 != 0 => return None,
                _ => vec![0x7E, 0x00],
            },
            other => vec![0x7F, other, 0x11],
        })
    }

    /// What a gateway answers to the mode that passes requests on
    /// (`ADR-0036`, amendment of 2026-12-17), and `None` when it was asked
    /// something else: in the extended session only, and only for an address
    /// that is on the ring; anything else is refused as a module refuses it.
    fn answer_gateway_mode(
        module: &mut ModuleResponder,
        on_the_ring: &[u16],
        request: &[u8],
    ) -> Option<Vec<u8>> {
        let [0x31, sub, high, low, address @ ..] = request else {
            return None;
        };
        if [*high, *low] != GATEWAY_MODE || on_the_ring.is_empty() {
            return None;
        }
        if module.session != EXTENDED_SESSION {
            return Some(vec![0x7F, 0x31, 0x7F]);
        }
        Some(match (*sub, address) {
            (0x01, [node_high, node_low]) => {
                let node = u16::from_be_bytes([*node_high, *node_low]);
                // What an X152's gateway answered, 2026-12-20: a status
                // byte after the routine, and conditions not correct for a
                // module that is not on its network.
                if on_the_ring.contains(&node) {
                    module.passing_on = Some(node);
                    vec![0x71, 0x01, *high, *low, 0x32]
                } else {
                    vec![0x7F, 0x31, 0x22]
                }
            }
            (0x02, []) => {
                module.passing_on = None;
                vec![0x71, 0x02, *high, *low, 0x30]
            }
            (0x01 | 0x02, _) => vec![0x7F, 0x31, 0x13],
            _ => vec![0x7F, 0x31, 0x12],
        })
    }

    /// Whether a module sits at one of the standard's eight addresses, or is
    /// the engine's at its long one.
    fn speaks_legislated(module: &ModuleResponder) -> bool {
        is_the_engine(module) || OBD_RESPONDER_REQUEST_IDS.contains(&module.request_id)
    }

    /// Mode 01's support map for the values the bench reports.
    fn obd_supported(base: u8) -> Vec<u8> {
        let mut supported: Vec<u8> = OBD_CURRENT_DATA
            .iter()
            .map(|(pid, _)| *pid)
            .filter(|pid| *pid > base && *pid <= base.saturating_add(32))
            .collect();
        // PID 01 is computed, and each map says whether the next one exists.
        if base == 0x00 {
            supported.insert(0, 0x01);
        }
        if base < 0x40 {
            supported.push(base + 0x20);
        }
        supported
    }

    /// Monitor status: the lamp and the count follow the scenario's codes;
    /// the monitors of a spark engine are all complete.
    fn obd_monitor_status(module: &ModuleResponder) -> [u8; 4] {
        let count = module.faults.len().min(0x7F) as u8;
        let mil = if count > 0 { 0x80 } else { 0x00 };
        [mil | count, 0x07, 0xEF, 0x00]
    }

    fn obd_pid_bytes(module: &ModuleResponder, pid: u8) -> Option<Vec<u8>> {
        if is_support_item(pid) {
            return Some(
                obd_j1979::support::encode_support_bitmap(pid, &Self::obd_supported(pid)).to_vec(),
            );
        }
        if pid == 0x01 {
            return Some(Self::obd_monitor_status(module).to_vec());
        }
        if pid == 0x02 {
            return Some(
                module
                    .faults
                    .first()
                    .map(|fault| fault[..2].to_vec())
                    .unwrap_or_else(|| vec![0, 0]),
            );
        }
        let past = module.past.as_ref();
        past.and_then(|past| past.by_the_standard(pid))
            .or_else(|| obd_current_data(pid, module.low_battery))
    }

    /// The legislated services at a standard address; a refusal with the
    /// standard's own reason everywhere else.
    fn answer_legislated(module: &ModuleResponder, request: &[u8]) -> Vec<u8> {
        let service = request[0];
        if !Self::speaks_legislated(module) {
            return negative_response(service, 0x11);
        }
        match service {
            0x01 => Self::current_data(module, &request[1..], |_| None),
            // Frame 0 only. Its maps and the code that froze it answer whether
            // a frame is stored or not, as a real controller's do; the frame's
            // own values exist only once a code has frozen one. Monitor status
            // is no part of a frame, the freezing code is.
            0x02 => match (request.get(1), request.get(2)) {
                (Some(pid), Some(&0)) if is_support_item(*pid) => {
                    let mut supported = Self::obd_supported(*pid);
                    supported.retain(|item| *item != 0x01);
                    if *pid == 0x00 {
                        supported.insert(0, 0x02);
                    }
                    freeze_frame_response(
                        *pid,
                        0,
                        &obd_j1979::support::encode_support_bitmap(*pid, &supported),
                    )
                }
                (Some(&0x02), Some(&0)) => freeze_frame_response(
                    0x02,
                    0,
                    &Self::obd_pid_bytes(module, 0x02).unwrap_or_else(|| vec![0, 0]),
                ),
                (Some(pid), Some(&0)) if !module.faults.is_empty() => {
                    match Self::obd_pid_bytes(module, *pid) {
                        Some(bytes) => freeze_frame_response(*pid, 0, &bytes),
                        None => negative_response(0x02, 0x31),
                    }
                }
                _ => negative_response(0x02, 0x31),
            },
            0x03 => {
                let codes: Vec<String> = module
                    .faults
                    .iter()
                    .map(|fault| dtc_text(fault[0], fault[1]))
                    .collect();
                let codes: Vec<&str> = codes.iter().map(String::as_str).collect();
                dtc_list_response(DtcKind::Stored, &codes)
            }
            0x07 => dtc_list_response(DtcKind::Pending, &[]),
            0x0A => dtc_list_response(DtcKind::Permanent, &[]),
            0x06 => misfire::results(&request[1..], &[]),
            other => negative_response(other, 0x11),
        }
    }

    fn answer_vehicle_information(vin: &str, module: &ModuleResponder, info_type: u8) -> Vec<u8> {
        let _ = module;
        match info_type {
            0x00 => support_response(0x09, 0x00, &[0x02, 0x04, 0x06, 0x08, 0x0A]),
            0x02 => vin_response(vin),
            0x06 => cvn_response(&[[0x17, 0x91, 0xBC, 0x82]]),
            0x08 => in_use_performance_response(
                0x08,
                &[
                    42, 48, 5, 7, 5, 7, 9, 12, 9, 12, 3, 4, 0, 0, 2, 6, 5, 7, 5, 7,
                ],
            ),
            0x0A => ecu_name_response("ECM", "EngineControl"),
            _ => negative_response(0x09, 0x12),
        }
    }

    /// The first frame of an answer; the rest waits for the flow control.
    fn send(module: &mut ModuleResponder, route: BenchRoute, payload: &[u8]) -> Vec<CanFrame> {
        let Ok(mut frames) = isotp::segment(payload, Some(PADDING)) else {
            return Vec::new();
        };
        if frames.is_empty() {
            return Vec::new();
        }
        let first = frames.remove(0);
        module.pending = frames;
        Self::reply(module, route, first).into_iter().collect()
    }

    fn reply(module: &ModuleResponder, route: BenchRoute, data: Vec<u8>) -> Option<CanFrame> {
        let id = if module.extended {
            CanId::extended(module.response_id).ok()?
        } else {
            CanId::standard(u16::try_from(module.response_id).ok()?).ok()?
        };
        CanFrame::new(0, route.as_str(), id, data).ok()
    }
}

impl BenchVehicle {
    /// What a module on a serial line answers (`ADR-0029` slice B): the
    /// request echoed, as a K-line echoes, then the module's own frame.
    /// Synthetic like everything else here — the identification is a string
    /// with a `BN` prefix no real part carries, and the fault memory is the
    /// same codes the CAN modules draw, given one by one as the fuel-burning
    /// heater of the twelve methods gives them: the count first, then the two
    /// bytes of each and how often it was seen.
    fn answer_line(module: &mut ModuleResponder, request: &[u8]) -> Option<Vec<u8>> {
        let node = u8::try_from(module.request_id).ok()?;
        let mut answer = request.to_vec();
        match module.protocol.as_str() {
            ds2::PROTOCOL_FAMILY => {
                let frame = ds2::parse_frame(request).ok()?;
                if frame.node_address != node {
                    return None;
                }
                let payload = match frame.payload().first().copied() {
                    Some(ds2::COMMAND_IDENTIFICATION) => {
                        module.answered += 1;
                        synthetic_identification(&module.family, module.answered)
                    }
                    Some(ds2::COMMAND_FAULT_MEMORY) => {
                        module.answered += 1;
                        let held = u8::try_from(module.faults.len()).unwrap_or(u8::MAX);
                        match frame.payload().get(1).copied() {
                            Some(0) => vec![held],
                            // The first is there now, the rest are stored.
                            Some(number) if number <= held => {
                                let fault = module.faults[usize::from(number) - 1];
                                vec![held, fault[0], fault[1], u8::from(number == 1)]
                            }
                            _ => return Some(ds2_reply(node, 0xB0, &[])),
                        }
                    }
                    // The clear (ADR-0036): accepted, and the memory is empty
                    // for the rest of the session.
                    Some(ds2::COMMAND_CLEAR_FAULT_MEMORY) => {
                        module.faults.clear();
                        Vec::new()
                    }
                    // A command this bench does not answer draws the
                    // module's own refusal, as a real one would.
                    _ => return Some(ds2_reply(node, 0x00, &[])),
                };
                answer.extend_from_slice(&ds2_reply(node, ds2::REPLY_ACCEPTED, &payload));
            }
            kwp2000::PROTOCOL_FAMILY => {
                let message = kwp2000::parse_message(request).ok()?;
                if message.target != node {
                    return None;
                }
                let service = *message.payload.first()?;
                let data = match service {
                    kwp2000::SID_START_COMMUNICATION => vec![0xEF, 0x8F],
                    kwp2000::SID_READ_ECU_IDENTIFICATION => {
                        module.answered += 1;
                        let option = *message.payload.get(1)?;
                        let mut bytes = vec![option];
                        bytes.extend_from_slice(&synthetic_identification(
                            &module.family,
                            module.answered,
                        ));
                        bytes
                    }
                    // The two blocks of faults, a bit to each: the first in
                    // both, the rest in the second alone.
                    kwp2000::SID_READ_DATA_BY_LOCAL_IDENTIFIER => {
                        module.answered += 1;
                        let block = *message.payload.get(1)?;
                        let mut bits = [0u8; kwp2000::FAULT_BLOCK_BYTES];
                        let held = match block {
                            0x47 => module.faults.len().min(1),
                            0x11 => module.faults.len(),
                            _ => return Some(answer),
                        };
                        for (at, byte) in bits.iter_mut().enumerate().take(held) {
                            *byte = 1 << (at % 4 + 2);
                        }
                        let mut bytes = vec![block];
                        bytes.extend_from_slice(&bits);
                        bytes
                    }
                    // The clear (ADR-0036): the group echoed back, the codes gone
                    // for the rest of the session.
                    kwp2000::SID_CLEAR_DIAGNOSTIC_INFORMATION => {
                        module.faults.clear();
                        message
                            .payload
                            .get(1..3)
                            .map(<[u8]>::to_vec)
                            .unwrap_or_default()
                    }
                    _ => return Some(answer),
                };
                answer.extend_from_slice(&kwp_reply(node, service, &data));
            }
            _ => return None,
        }
        Some(answer)
    }
}

impl BenchBus for BenchVehicle {
    fn on_line_bytes(&mut self, route: BenchRoute, bytes: &[u8]) -> Vec<u8> {
        if bytes.is_empty() {
            return Vec::new();
        }
        let Some(module) = self.modules.iter_mut().find(|module| {
            // DS2 begins with the module's address; KWP2000 with a format
            // byte, whose top bit says that the address follows it.
            let asked = match module.protocol.as_str() {
                kwp2000::PROTOCOL_FAMILY if bytes[0] & 0x80 != 0 => bytes.get(1),
                kwp2000::PROTOCOL_FAMILY => None,
                _ => bytes.first(),
            };
            module.route == route
                && asked.is_some()
                && asked == u8::try_from(module.request_id).ok().as_ref()
        }) else {
            return Vec::new();
        };
        Self::answer_line(module, bytes).unwrap_or_default()
    }

    fn has_serial_modules(&self, route: BenchRoute) -> bool {
        self.modules.iter().any(|module| module.route == route)
    }

    fn on_frame(&mut self, route: BenchRoute, frame: &CanFrame) -> Vec<CanFrame> {
        if self.mood.silent_ms_can && route == BenchRoute::MsCan {
            return Vec::new();
        }
        let vin = self.vin.clone();
        // A frame at the functional request reaches whoever sits at one of
        // the standard's addresses; on the bench that is the first of them.
        let asked = frame.id.value();
        let Some(gateway) = self.modules.iter_mut().find(|module| {
            module.route == route
                && (module.request_id == asked
                    || (asked == OBD_FUNCTIONAL_REQUEST_ID
                        && OBD_RESPONDER_REQUEST_IDS.contains(&module.request_id)))
        }) else {
            return Vec::new();
        };
        let Some(pci) = frame.data.first() else {
            return Vec::new();
        };
        // The gateway mode, and what is passed on while it runs: every
        // request but the gateway's own session, routine and keep-alive.
        let mut module = gateway;
        if let Some(request) = frame
            .data
            .get(1..1 + usize::from(pci & 0x0F))
            .filter(|_| pci >> 4 == 0)
        {
            let on_the_ring: Vec<u16> = self
                .behind
                .iter()
                .filter(|node| {
                    node.gateway == module.family && node.presence != BehindGateway::Missing
                })
                .map(|node| node.address)
                .collect();
            if let Some(payload) = Self::answer_gateway_mode(module, &on_the_ring, request) {
                return Self::send(module, route, &payload);
            }
            if request.first() == Some(&0x10) {
                module.passing_on = None;
            }
        }
        if let Some(address) = module.passing_on {
            let own = matches!(frame.data.get(1), Some(0x10 | 0x31 | 0x3E)) && pci >> 4 == 0;
            if !own {
                let family = module.family.clone();
                let Some(node) = self
                    .behind
                    .iter_mut()
                    .find(|node| node.gateway == family && node.address == address)
                else {
                    return Vec::new();
                };
                if node.presence == BehindGateway::Silent {
                    return Vec::new();
                }
                module = &mut node.module;
            }
        }
        match pci >> 4 {
            // Single frame: the whole request is here.
            0x0 => {
                let length = usize::from(pci & 0x0F);
                let Some(request) = frame.data.get(1..1 + length) else {
                    return Vec::new();
                };
                let (trips, engine) = (&mut self.trips, &mut self.engine);
                let now = Instant::now();
                let answer = Self::answer_now(&vin, trips, engine, module, request, now);
                let Some(payload) = answer else {
                    return Vec::new();
                };
                let slow = self.mood.slow_engine.filter(|_| {
                    request.first() == Some(&0x19)
                        && ENGINE_FAMILIES.contains(&module.family.as_str())
                });
                if let Some(takes) = slow {
                    let now = Instant::now();
                    self.held = Some(Held {
                        route,
                        request_id: module.request_id,
                        service: 0x19,
                        payload,
                        due: now + takes,
                        said: now,
                    });
                    return Self::send(module, route, &negative_response(0x19, RESPONSE_PENDING));
                }
                Self::send(module, route, &payload)
            }
            // Flow control from the tester: the consecutive frames follow.
            0x3 => {
                let pending = std::mem::take(&mut module.pending);
                let module = &*module;
                pending
                    .into_iter()
                    .filter_map(|data| Self::reply(module, route, data))
                    .collect()
            }
            // A multi-frame request: nothing the application sends is one.
            _ => Vec::new(),
        }
    }

    fn answer_is_coming(&self) -> bool {
        self.held.is_some()
    }

    /// The answer a slow module has been working on, once it is ready; until
    /// then its word, every second, that it is.
    fn tick(&mut self, route: BenchRoute) -> Vec<CanFrame> {
        let now = Instant::now();
        let Some(held) = self.held.as_mut().filter(|held| held.route == route) else {
            return Vec::new();
        };
        let ready = now >= held.due;
        if !ready && now < held.said + STILL_WORKING {
            return Vec::new();
        }
        held.said = now;
        let payload = if ready {
            std::mem::take(&mut held.payload)
        } else {
            negative_response(held.service, RESPONSE_PENDING)
        };
        let asked = held.request_id;
        if ready {
            self.held = None;
        }
        self.modules
            .iter_mut()
            .find(|module| module.route == route && module.request_id == asked)
            .map(|module| Self::send(module, route, &payload))
            .unwrap_or_default()
    }

    /// The rail at the connector is the rail PID `0x42` reads on the same
    /// bench, 14.0 V, or 11.2 V on a low-battery scenario: one rail, one
    /// number (`ADR-0030`, amended 2026-11-15).
    fn connector_millivolts(&self) -> Option<u32> {
        Some(if self.mood.low_battery {
            CONNECTOR_LOW_BATTERY_MILLIVOLTS
        } else {
            CONNECTOR_MILLIVOLTS
        })
    }

    fn describe(&self) -> String {
        format!(
            "{}: {} module(s) answer on the bench; every value is synthetic",
            self.label,
            self.modules.len()
        )
    }
}

fn parse_id(text: &str) -> Option<u32> {
    let text = text.trim();
    let hex = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    u32::from_str_radix(hex, 16).ok()
}

/// A DS2 reply frame: node, length, status, payload, XOR checksum.
fn ds2_reply(node: u8, status: u8, payload: &[u8]) -> Vec<u8> {
    let mut frame = vec![node, 0, status];
    frame.extend_from_slice(payload);
    frame[1] = u8::try_from(frame.len() + 1).unwrap_or(u8::MAX);
    let checksum = ds2::xor_checksum(&frame);
    frame.push(checksum);
    frame
}

/// A KWP2000 positive response, physically addressed back to the tester.
fn kwp_reply(node: u8, service: u8, data: &[u8]) -> Vec<u8> {
    let mut message = vec![0x80, kwp2000::TESTER_ADDRESS, node];
    let mut payload = vec![service.wrapping_add(kwp2000::POSITIVE_RESPONSE_OFFSET)];
    payload.extend_from_slice(data);
    message[0] = 0x80 | u8::try_from(payload.len().min(0x3F)).unwrap_or(0x3F);
    message.extend_from_slice(&payload);
    let checksum = kwp2000::sum_checksum(&message);
    message.push(checksum);
    message
}

/// A part-number-shaped string no real part carries, the same for the same
/// module (`ADR-0020`: every bench value is synthetic and says so).
fn synthetic_identification(family: &str, answered: u32) -> Vec<u8> {
    let mut seed = scenario_seed(answered, family);
    let letter = |seed: &mut u32| -> u8 { b'A' + (next_draw(seed) % 26) as u8 };
    let digit = |seed: &mut u32| -> u8 { b'0' + (next_draw(seed) % 10) as u8 };
    let mut text = vec![b'B', b'N'];
    for _ in 0..2 {
        text.push(digit(&mut seed));
    }
    text.push(b'-');
    for _ in 0..2 {
        text.push(letter(&mut seed));
    }
    for _ in 0..3 {
        text.push(digit(&mut seed));
    }
    text
}

fn parse_route(text: &str) -> Option<BenchRoute> {
    match text.trim() {
        "hs-can" => Some(BenchRoute::HsCan),
        "ms-can" => Some(BenchRoute::MsCan),
        // ADR-0029 slice B: a serial line, where the module answers bytes.
        "k-line-7" => Some(BenchRoute::KLine7),
        "k-line-8" => Some(BenchRoute::KLine8),
        _ => None,
    }
}

/// A mandatory module behind a gateway answers on every scenario; an optional
/// one answers, says nothing, or is not on the ring, by the scenario's draw.
/// On the healthy vehicle every one answers.
fn presence_behind_gateway(entry: &ModuleSurveyEntry, scenario: u32) -> BehindGateway {
    if scenario == SCENARIO_HEALTHY || entry.fitment.as_deref() != Some("optional") {
        return BehindGateway::Answers;
    }
    match scenario_seed(scenario, &entry.ecu_family) % 4 {
        0 => BehindGateway::Missing,
        1 => BehindGateway::Silent,
        _ => BehindGateway::Answers,
    }
}

/// The seed a module's faults are drawn from: the scenario number mixed with
/// the family name, so two modules of one scenario draw differently and one
/// module draws the same on every run.
fn scenario_seed(scenario: u32, family: &str) -> u32 {
    let mut seed = 0x9E37_79B9u32 ^ scenario.wrapping_mul(2_654_435_761);
    for byte in family.bytes() {
        seed = seed.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    seed
}

/// The next draw. The low bits of a linear congruential sequence are the
/// weakest, so the value handed out is the sequence shifted past them.
fn next_draw(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    *seed >> 8
}

/// The failure type a drawn code is reported with, read from the code's own
/// letter: the pairing the fixed list used, so the failure-type wording joins
/// as it did.
fn failure_type_for(code: &str) -> u8 {
    match code.as_bytes().first() {
        Some(b'U') => 0x87,
        Some(b'B' | b'C') => 0x11,
        _ => 0x00,
    }
}

/// The faults a module of an ordinary car may have, and what a person can do
/// with them: come to them from a complaint, by the rules of the car's
/// diagnosis (ADR-0053), and look at the live values SDD has for them
/// (ADR-0061). Who has no car goes the whole way with those that lead to both.
#[derive(Default)]
struct KnownFaults {
    codes: Vec<(String, u8)>,
    by_the_rules: bool,
    looked_at: bool,
}

impl KnownFaults {
    /// The codes that lead to both, or else those of the rules, or else those
    /// with live values. A code nothing is written of is not among them.
    fn of(
        library: &KnowledgeLibrary,
        context: &VehicleContext,
        family: &str,
        by_the_rules: &BTreeMap<String, BTreeSet<String>>,
    ) -> Self {
        let told = |written: &str| -> Option<(String, u8)> {
            let (code, of) = match written.split_once('-') {
                Some((code, of)) => (code, u8::from_str_radix(of, 16).ok()?),
                None => (written, failure_type_for(written)),
            };
            let said = library.describe_dtc(code, of, family);
            said.description.map(|_| (code.to_string(), of))
        };
        let live = &library.read_by(context, family).codes;
        let names = library.store().names_of_module(family);
        let ruled: Vec<(String, u8)> = names
            .iter()
            .filter_map(|name| by_the_rules.get(name))
            .flatten()
            .filter_map(|code| told(code))
            .collect();
        let both: Vec<(String, u8)> = ruled
            .iter()
            .filter(|(code, _)| live.contains_key(code))
            .cloned()
            .collect();
        if ruled.is_empty() {
            let codes: Vec<(String, u8)> = live.keys().filter_map(|code| told(code)).collect();
            return Self {
                looked_at: !codes.is_empty(),
                codes,
                by_the_rules: false,
            };
        }
        Self {
            by_the_rules: true,
            looked_at: !both.is_empty(),
            codes: if both.is_empty() { ruled } else { both },
        }
    }
}

/// An ordinary car's faults: one to three of the modules the scenario gave
/// any keep them, the same ones for the same number. One the car's rules have
/// a word on is among them and one with live values to look at, where there is
/// any: the same one, if it can be.
fn keep_few_faults(
    modules: &mut [ModuleResponder],
    scenario: u32,
    known: impl Fn(&str) -> KnownFaults,
) {
    let mut seed = scenario_seed(scenario, "an ordinary car");
    let kept = 1 + next_draw(&mut seed) as usize % ORDINARY_FAULTS;
    let mut drawn: Vec<(u64, usize)> = modules
        .iter()
        .enumerate()
        .filter(|(_, module)| !module.faults.is_empty())
        .map(|(at, module)| {
            let mut seed = scenario_seed(scenario, &module.family);
            (u64::from(next_draw(&mut seed)), at)
        })
        .collect();
    drawn.sort_unstable();
    let leads: Vec<(bool, bool)> = drawn
        .iter()
        .map(|(_, at)| known(&modules[*at].family))
        .map(|known| (known.by_the_rules, known.looked_at))
        .collect();
    let first: Vec<usize> = match leads.iter().position(|lead| *lead == (true, true)) {
        Some(both) => vec![both],
        None => [
            leads.iter().position(|(_, looked_at)| *looked_at),
            leads.iter().position(|(by_the_rules, _)| *by_the_rules),
        ]
        .into_iter()
        .flatten()
        .collect(),
    };
    let kept = kept.max(first.len());
    let others = (0..drawn.len()).filter(|place| !first.contains(place));
    let left: Vec<usize> = first.iter().copied().chain(others).skip(kept).collect();
    for place in left {
        modules[drawn[place].1].faults.clear();
    }
}

/// The faults a module reports on this scenario. `SCENARIO_HEALTHY` leaves
/// every module quiet. Any other number gives the module none, one or two
/// codes drawn from those the library describes for its family — so every
/// code reported has wording, that being what it was drawn from — and the
/// same number always draws the same ones. Where the car is known for some of
/// them, they are drawn from those, by the failure type they are known with,
/// and there is one at least.
fn choose_faults(
    library: &KnowledgeLibrary,
    family: &str,
    known: Vec<(String, u8)>,
    scenario: u32,
) -> Vec<[u8; 3]> {
    if scenario == SCENARIO_HEALTHY {
        return Vec::new();
    }
    let mut seed = scenario_seed(scenario, family);
    let wanted = next_draw(&mut seed) as usize % (FAULTS_PER_MODULE + 1);
    let wanted = wanted.max(usize::from(!known.is_empty()));
    if wanted == 0 {
        return Vec::new();
    }
    let mut codes = known;
    if codes.is_empty() {
        let described = library.dtc_codes_for(family).into_iter();
        codes = described
            .map(|code| (code.to_string(), failure_type_for(code)))
            .collect();
    }
    let mut drawn: BTreeSet<usize> = BTreeSet::new();
    let mut faults: Vec<[u8; 3]> = Vec::new();
    for _ in 0..DRAW_ATTEMPTS {
        if codes.is_empty() || faults.len() == wanted {
            break;
        }
        let index = next_draw(&mut seed) as usize % codes.len();
        if !drawn.insert(index) {
            continue;
        }
        let (code, failure_type) = &codes[index];
        faults.extend(fault_bytes(code, *failure_type));
    }
    // A library that describes nothing for this family still has to show that
    // the read path works, so the fixed list answers for it.
    if faults.is_empty() {
        faults = CANDIDATE_FAULTS
            .iter()
            .filter(|(code, failure_type)| {
                library
                    .describe_dtc(code, *failure_type, family)
                    .description
                    .is_some()
            })
            .take(wanted)
            .filter_map(|(code, failure_type)| fault_bytes(code, *failure_type))
            .collect();
    }
    if faults.is_empty() {
        faults.extend(fault_bytes(FALLBACK_FAULT.0, FALLBACK_FAULT.1));
    }
    faults
}

/// `P0300` with failure type `0x00` as the three bytes ISO 14229 carries:
/// the letter in the top two bits, the digits in the fourteen below.
fn fault_bytes(code: &str, failure_type: u8) -> Option<[u8; 3]> {
    let mut chars = code.chars();
    let letter = match chars.next()? {
        'P' => 0u16,
        'C' => 1,
        'B' => 2,
        'U' => 3,
        _ => return None,
    };
    let digits = u16::from_str_radix(chars.as_str(), 16).ok()?;
    if digits > 0x3FFF {
        return None;
    }
    let value = (letter << 14) | digits;
    Some([(value >> 8) as u8, value as u8, failure_type])
}

/// Deterministic bytes for an identifier's value, in the middle of the
/// range so the catalogue's scaling shows a plausible figure. The same
/// module and identifier give the same bytes for the same `tick`; the last
/// byte walks up and back a little as the tick grows, one step every four
/// requests, so a value read repeatedly moves the way a living one does
/// without ever leaving the range.
/// The payload a module answers a configuration identifier with (ADR-0028):
/// every block the identifier carries at its offset, every parameter of the
/// layout given a value that is one SDD lists — an option for an enumeration
/// or a boolean, a small number for a binary field, the bench's VIN for a
/// seventeen-character text, a bench-marked string for any other, digits for
/// BCD, zero for the undefined — the same for the same module, so a copy
/// read twice agrees with itself and a copy on another module differs. The
/// answer of a newer car opens with the list of its blocks, and a block in
/// rows stands there in its numbered rows.
#[cfg(test)]
fn synthetic_configuration(
    family: &str,
    blocks: &[diagnostic_session::ccf::CcfBlockRef],
    layout: &[diagnostic_session::ccf::CcfParameter],
    vin: &str,
) -> Vec<u8> {
    configuration_as_fixed(family, blocks, layout, vin, &BTreeMap::new())
}

/// The bench's configuration with the options `fixed` names in place of the
/// drawn ones.
fn configuration_as_fixed(
    family: &str,
    blocks: &[diagnostic_session::ccf::CcfBlockRef],
    layout: &[diagnostic_session::ccf::CcfParameter],
    vin: &str,
    fixed: &BTreeMap<String, u64>,
) -> Vec<u8> {
    let length = blocks
        .iter()
        .map(|block| block.offset + block.length)
        .max()
        .unwrap_or(0);
    let mut payload = vec![0u8; length];
    write_list_of_blocks(&mut payload, blocks);
    for block in blocks {
        // The block as the layout describes it, put into the answer as the
        // module writes it.
        let plain = match block.rows {
            Some((first, last)) => usize::from(last - first + 1) * (ROW_LENGTH - 1),
            None => block.length,
        };
        let mut slice = vec![0u8; plain];
        // SDD keeps two settings in the same bits here and there: what was
        // chosen for the car is written after what is only drawn.
        let (chosen, drawn): (Vec<&CcfParameter>, Vec<&CcfParameter>) = layout
            .iter()
            .filter(|parameter| parameter.block == block.block)
            .partition(|parameter| fixed.contains_key(&parameter.name));
        for parameter in drawn.into_iter().chain(chosen) {
            if parameter.stop_byte >= slice.len() || parameter.stop_byte < parameter.start_byte {
                continue;
            }
            let span = &mut slice[parameter.start_byte..=parameter.stop_byte];
            let seed = fnv(&format!("{family}/{}/{}", parameter.block, parameter.name));
            match parameter.kind.as_str() {
                "ENUM" | "BOOL" if !parameter.options.is_empty() => {
                    // An ordinary car holds no undefined value and no error.
                    let choices: Vec<&diagnostic_session::ccf::CcfOption> = if fixed.is_empty() {
                        parameter.options.iter().collect()
                    } else {
                        parameter
                            .options
                            .iter()
                            .filter(|option| is_a_choice(option))
                            .collect()
                    };
                    let drawn = if choices.is_empty() {
                        &parameter.options[(seed as usize) % parameter.options.len()]
                    } else {
                        choices[(seed as usize) % choices.len()]
                    };
                    let option = parameter
                        .options
                        .iter()
                        .find(|option| {
                            is_automatic_gearbox(option) || has_battery_sensor(parameter, option)
                        })
                        .unwrap_or(drawn);
                    let value = fixed.get(&parameter.name).copied().unwrap_or(option.value);
                    write_option(span, parameter, value);
                }
                "BIN" => write_number(span, parameter.mask, u64::from(seed % 200)),
                "ASCII" => {
                    let text: Vec<u8> = if span.len() == 17 {
                        vin.as_bytes().to_vec()
                    } else {
                        format!(
                            "BN{:0width$}",
                            seed % 1_000_000,
                            width = span.len().saturating_sub(2)
                        )
                        .into_bytes()
                    };
                    for (byte, value) in span
                        .iter_mut()
                        .zip(text.iter().chain(std::iter::repeat(&b' ')))
                    {
                        *byte = *value;
                    }
                }
                "BCD" => span.iter_mut().for_each(|byte| *byte = 0x27),
                _ => {}
            }
        }
        let place = &mut payload[block.offset..block.offset + block.length];
        match block.rows {
            None => place.copy_from_slice(&slice),
            Some((first, last)) => {
                for ((number, row), data) in (first..=last)
                    .zip(place.chunks_exact_mut(ROW_LENGTH))
                    .zip(slice.chunks_exact(ROW_LENGTH - 1))
                {
                    row[0] = number;
                    row[1..].copy_from_slice(data);
                }
            }
        }
    }
    payload
}

/// What the configuration of the bench's car says: the option each parameter
/// of the master copy holds. `None` for a car the data describes none for.
fn own_configuration(
    library: &KnowledgeLibrary,
    context: &VehicleContext,
    layout: &[CcfParameter],
    vin: &str,
    fixed: &BTreeMap<String, u64>,
) -> Option<BTreeMap<String, String>> {
    let (master, _) = library
        .ccf_sources(context)
        .into_iter()
        .find(|(_, role)| role == "sync")?;
    let mut options = BTreeMap::new();
    for (_, blocks) in library.ccf_blocks(context, &master) {
        let payload = configuration_as_fixed(&master, &blocks, layout, vin, fixed);
        for block in &blocks {
            let Ok(bytes) = block_bytes(&payload, block) else {
                continue;
            };
            options.extend(
                layout
                    .iter()
                    .filter(|parameter| parameter.block == block.block)
                    .filter_map(|parameter| {
                        Some((
                            parameter.name.clone(),
                            decode(parameter, &bytes).option_name?,
                        ))
                    }),
            );
        }
    }
    (!options.is_empty()).then_some(options)
}

/// What ProwlOne DX's prototype took from a car's VIN for its configuration
/// (2026-12-08): the brand, the model year, the fuel, the gearbox, the engine
/// and the side the wheel is on, where the car's own words name exactly one
/// of the options SDD lists for a parameter of that kind. Nothing is fixed
/// where they name none or two. An engine known by its code says the engine,
/// the fuel and the breath by itself: the number speaks of one engine
/// whichever was chosen. And what goes with these (`equipment`): a car of one
/// country, with the driven wheels and the equipment of its kind.
fn fixed_by_the_car(
    layout: &[CcfParameter],
    words: &str,
    programme: &str,
    model_year: Option<u16>,
    powertrain: Option<&str>,
    by_code: Option<BenchEngine>,
) -> BTreeMap<String, u64> {
    let words = words.to_uppercase();
    // The catalogue's Jaguars are the X programmes, its Land Rovers the L
    // ones; SDD names the brand JAG and LR, and says it in words.
    let make = if programme.starts_with('X') {
        "JAGUAR"
    } else {
        "LAND ROVER"
    };
    let engine = powertrain.map(str::to_uppercase);
    let kinds = [
        "MODEL_YEAR",
        "BRAND",
        "FUEL",
        "GEARBOX",
        "TRANSMISSION",
        "ENGINE",
        "STEERING_WHEEL_POS",
        "HAND_DRIVE",
        "HAND_OF_DRIVE",
        "DRIVE_SIDE",
    ];
    let titles = [
        "model year",
        "brand",
        "fuel",
        "gearbox",
        "transmission",
        "engine",
        "steering wheel",
        "drive type",
    ];
    let mut fixed = BTreeMap::new();
    for parameter in layout {
        let name = parameter.name.to_uppercase();
        let title = parameter.title_en.to_lowercase();
        if !kinds.iter().any(|kind| name.contains(kind))
            && !titles.iter().any(|kind| title.contains(kind))
        {
            continue;
        }
        let of_the_year = model_year.and_then(|year| year_in(parameter, year));
        let of_the_engine = by_code.and_then(|engine| engine.value_in(parameter));
        if let Some(value) = of_the_year.or(of_the_engine) {
            fixed.insert(parameter.name.clone(), value);
            continue;
        }
        let fits: Vec<&diagnostic_session::ccf::CcfOption> = parameter
            .options
            .iter()
            .filter(|option| {
                let n = option.name.to_uppercase();
                if !is_a_choice(option) {
                    return false;
                }
                ((n == "PETROL" || n == "DIESEL")
                    && words.contains(&n)
                    && !(n == "PETROL" && words.contains("DIESEL")))
                    || ((n == "AUTO" || n == "AUTOMATIC") && words.contains("AUTO"))
                    || (n == "MANUAL" && words.contains("MANUAL"))
                    || (n == "LHD" && (words.contains("LHD") || words.contains("LEFT HAND")))
                    || (n == "RHD" && (words.contains("RHD") || words.contains("RIGHT HAND")))
                    || option.text_en.to_uppercase() == make
                    || engine.as_deref() == Some(n.as_str())
            })
            .collect();
        if let [one] = fits.as_slice() {
            fixed.insert(parameter.name.clone(), one.value);
        }
    }
    let burns_diesel = by_code.map_or_else(
        || engine.as_ref().unwrap_or(&words).contains("DIESEL"),
        BenchEngine::is_diesel,
    );
    equipment::Kind::of(&words, programme, model_year, burns_diesel).settle(layout, &mut fixed);
    fixed
}

/// The option of a list that is the car's model year. By its name first,
/// "2013", "MY2013", "MY201300" with the half year behind it, or the letter the
/// year has in a VIN; then by its words, which SDD leaves out on half of the
/// cars and misprints on one. Of two that say the same the later.
fn year_in(parameter: &CcfParameter, year: u16) -> Option<u64> {
    let letter = year
        .checked_sub(2010)
        .and_then(|at| b"ABCDEFGHJKLMNPRSTVWXY".get(usize::from(at)))
        .map(|letter| format!("VIN_{}_MODEL_YEAR", char::from(*letter)));
    let named = |option: &&CcfOption| {
        let name = option.name.to_uppercase();
        name == format!("{year}")
            || name == format!("MY{year}")
            || name == format!("MY{year}00")
            || letter.as_ref() == Some(&name)
    };
    let worded = |option: &&CcfOption| option.text_en.starts_with(&format!("{year} model year"));
    let options = || parameter.options.iter().rev();
    let found = options().find(named).or_else(|| options().find(worded))?;
    Some(found.value)
}

/// The modules the bench's car is never without: its gearbox's, for the bench
/// answers for it, and the screen its multimedia network is read through.
const NEVER_WITHOUT: [&str; 2] = ["TCM", "FCDIM"];

/// A setting that decides whether the car has one of those holds an option the
/// module is fitted or defined for (`presence`). Left as drawn where the
/// module is there with every option.
fn fixed_by_the_modules(
    layout: &[CcfParameter],
    rules: &PresenceRules,
    fixed: &mut BTreeMap<String, u64>,
) {
    for family in NEVER_WITHOUT {
        let Some(said) = rules.families.get(family) else {
            continue;
        };
        let asked: Vec<&(String, String)> = said
            .fitments
            .iter()
            .chain(&said.definitions)
            .flat_map(|one| &one.conditions)
            .collect();
        for parameter in layout {
            let speaks = |option: &CcfOption| {
                let mut said = option.qualifiers.iter();
                said.any(|(qualifier, _)| asked.iter().any(|(name, _)| name == qualifier))
            };
            let suits =
                |option: &CcfOption| option.qualifiers.iter().any(|said| asked.contains(&said));
            let options = &parameter.options;
            if !options
                .iter()
                .any(|option| speaks(option) && !suits(option))
            {
                continue;
            }
            if let Some(option) = options.iter().find(|option| suits(option)) {
                fixed.entry(parameter.name.clone()).or_insert(option.value);
            }
        }
    }
}

/// Whether an option is one a person could have chosen: not undefined,
/// reserved, not used or an error.
fn is_a_choice(option: &diagnostic_session::ccf::CcfOption) -> bool {
    let name = option.name.to_uppercase();
    !name.is_empty()
        && ![
            "UNDEF",
            "ERR",
            "RESERVED",
            "INVALID",
            "NOT_USED",
            "UNUSED",
            "NOT_DEF",
            "NA_RESERVED",
        ]
        .iter()
        .any(|word| name.starts_with(word))
}

/// The option that says the car has an automatic gearbox. The bench's car
/// always has it: the bench answers for the gearbox's module, and a car with
/// a manual one has no such module. SDD's list has both on every car, and
/// picked from it like any other setting a Discovery 4 with the V8 came out
/// with a manual gearbox, which nobody built (the owner, 2026-12-19).
fn is_automatic_gearbox(option: &diagnostic_session::ccf::CcfOption) -> bool {
    option
        .qualifiers
        .iter()
        .any(|(qualifier, value)| qualifier == "CM_QUAL_TRANS_TYPE" && value == "VAL_AUTO")
}

/// The option that says the car has the sensor its battery monitor measures
/// with. The bench's car always has it, for the bench answers what the sensor
/// measures (ADR-0030, amended 2026-12-26).
fn has_battery_sensor(
    parameter: &diagnostic_session::ccf::CcfParameter,
    option: &diagnostic_session::ccf::CcfOption,
) -> bool {
    let holds = BTreeMap::from([(parameter.name.clone(), option.name.clone())]);
    diagnostic_session::has_battery_sensor(&holds) == Some(true)
}

/// The list of its blocks a newer car's answer opens with: the length of the
/// whole, the room for it, and every block's kind and place. Nothing for an
/// answer whose blocks have no kind.
fn write_list_of_blocks(payload: &mut [u8], blocks: &[diagnostic_session::ccf::CcfBlockRef]) {
    let kinds: Vec<(u16, usize)> = blocks
        .iter()
        .filter_map(|block| Some((block.kind?, block.offset)))
        .collect();
    let length = payload.len();
    let mut write = |at: usize, word: usize| {
        if let Some(place) = payload.get_mut(at..at + 2) {
            place.copy_from_slice(&(word as u16).to_be_bytes());
        }
    };
    if kinds.is_empty() {
        return;
    }
    write(2, length);
    write(6, length.div_ceil(LIST_ROOM_UNIT));
    for (entry, (kind, offset)) in kinds.into_iter().enumerate() {
        let at = LIST_HEADER + entry * LIST_ENTRY;
        write(at, usize::from(kind));
        write(at + 2, offset);
    }
}

/// Write an option where the product reads it: as it stands in the byte or,
/// where the parameter lists its options so, shifted up to the field's place.
fn write_option(span: &mut [u8], parameter: &CcfParameter, value: u64) {
    let mask = (parameter.mask & 0xFF) as u8;
    match span {
        [byte] if mask != 0 && !lists_shifted(parameter) => {
            *byte = *byte & !mask | value as u8 & mask;
        }
        _ => write_number(span, parameter.mask, value),
    }
}

/// Write a number into a span the way the decoder reads it: one byte masked
/// and shifted up to its first set bit, several bytes big-endian whole.
fn write_number(span: &mut [u8], mask: u64, value: u64) {
    if span.len() == 1 {
        let mask = (mask & 0xFF) as u8;
        if mask == 0 {
            span[0] = value as u8;
        } else {
            let shifted = ((value as u8) << mask.trailing_zeros()) & mask;
            span[0] = (span[0] & !mask) | shifted;
        }
        return;
    }
    let width = span.len().min(8);
    for (index, byte) in span.iter_mut().rev().take(width).enumerate() {
        *byte = (value >> (8 * index)) as u8;
    }
}

/// Write a count where the decoder reads it: into the parameter's own bits,
/// the others of its bytes as they are, another value's.
fn write_count(span: &mut [u8], encoding: &Encoding, count: u64) {
    let full = full_width(span.len());
    let up = |number: u64| number.checked_shl(encoding.shift.unwrap_or(0)).unwrap_or(0) & full;
    let own = up(encoding.mask.unwrap_or(full));
    let held = span
        .iter()
        .fold(0u64, |number, byte| number << 8 | u64::from(*byte));
    let number = held & !own | up(count) & own;
    for (index, byte) in span.iter_mut().rev().take(8).enumerate() {
        *byte = (number >> (8 * index)) as u8;
    }
}

/// Whether a bench module clears its codes only in the extended session:
/// half of them do, by the parity of their family's hash, so that a service
/// operation's two paths - accepted at once, and accepted after the session
/// is opened - both run on the bench (ADR-0036).
fn asks_for_extended_session(family: &str) -> bool {
    fnv(family) & 1 == 1
}

fn fnv(text: &str) -> u32 {
    text.bytes().fold(0x811C_9DC5u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

/// A hash mixed to the last bit: one car to the next differs in a few
/// letters, and a draw of one in eight came out one in four (2026-12-21).
fn mixed(text: &str) -> u32 {
    let mut hash = fnv(text);
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x85EB_CA6B);
    hash ^= hash >> 13;
    hash = hash.wrapping_mul(0xC2B2_AE35);
    hash ^ (hash >> 16)
}

/// The first character of a Ford or JLR part number is the year it was
/// released: 8 for 2008, A for 2010, B for 2011, and so on.
const PART_YEARS: &str = "0123456789ABCDEFGHJKLMNPRSTV";

/// The numbers an ordinary car's module carries (ADR-0033, ADR-0049): one of
/// the assemblies JLR's catalogue carries for it - one of the car's model year
/// where its number says one - on the identifier the catalogue says it answers
/// on, and each part the catalogue names on its own. One `reprogrammed` carries
/// a strategy the catalogue does not name for it, as a module reprogrammed
/// since would. None where the catalogue carries the module not at all.
fn carried_parts(
    known: &[CatalogueAssembly],
    model_year: Option<u16>,
    key: &str,
    reprogrammed: bool,
) -> BTreeMap<u16, String> {
    let identifier = |name: &str| u16::from_str_radix(name.trim_start_matches("0x"), 16).ok();
    let year = model_year
        .and_then(|year| year.checked_sub(2000))
        .and_then(|index| PART_YEARS.chars().nth(usize::from(index)));
    let of_the_year: Vec<&CatalogueAssembly> = known
        .iter()
        .filter(|entry| year.is_some_and(|year| entry.assembly.starts_with(year)))
        .collect();
    let pool: Vec<&CatalogueAssembly> = if of_the_year.is_empty() {
        known.iter().collect()
    } else {
        of_the_year
    };
    let Some(carried) = (!pool.is_empty()).then(|| pool[mixed(key) as usize % pool.len()]) else {
        return BTreeMap::new();
    };
    let mut parts = BTreeMap::new();
    if let Some(at) = carried.as_delivered.as_deref().and_then(identifier) {
        parts.insert(at, carried.assembly.clone());
    }
    for (at, number, kind) in &carried.parts {
        let Some(at) = identifier(at) else { continue };
        let number = match number.rsplit_once('-') {
            Some((base, _)) if reprogrammed && kind == "Strategy" => format!("{base}-ZZ"),
            _ => number.clone(),
        };
        parts.entry(at).or_insert(number);
    }
    parts
}

/// A part-number-shaped text for an identification identifier (ADR-0027),
/// the same for the same module and identifier: a bench prefix that no
/// real part carries, a base and a revision drawn from the pair.
fn synthetic_text(family: &str, identifier: u16) -> String {
    let mut seed: u32 = 0x811C_9DC5 ^ u32::from(identifier);
    for byte in family.bytes() {
        seed = (seed ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    let letter = |value: u32| char::from(b'A' + (value % 26) as u8);
    format!(
        "BN{:02}-{:02}{}{:03}-{}{}",
        seed % 100,
        (seed >> 8) % 100,
        letter(seed >> 12),
        (seed >> 16) % 1000,
        letter(seed >> 20),
        letter(seed >> 24),
    )
}

/// The engine's module, at the first of the standard's addresses or at its
/// long one.
fn is_the_engine(module: &ModuleResponder) -> bool {
    [*OBD_RESPONDER_REQUEST_IDS.start(), LONG_ENGINE_REQUEST_ID].contains(&module.request_id)
}

/// Whether a scenario puts the bench's battery in SDD's low band: every
/// scenario ending in nine, so that both states are a number away and the
/// precondition line of `ADR-0030` (2026-09-19) is run in on every commit.
/// Scenario 0 stays the vehicle in good order, in every respect.
pub fn low_battery_scenario(scenario: u32) -> bool {
    scenario != SCENARIO_HEALTHY && scenario % 10 == 9
}

/// A PID's standing-engine value from the table - except the control
/// module's voltage on a low-battery scenario, which reads the rail the
/// battery read reads, so the two agree as they would on a car.
fn obd_current_data(pid: u8, low_battery: bool) -> Option<Vec<u8>> {
    if low_battery && pid == OBD_CONTROL_MODULE_VOLTAGE {
        return Some(OBD_LOW_BATTERY_VOLTAGE.to_vec());
    }
    OBD_CURRENT_DATA
        .iter()
        .find(|(known, _)| *known == pid)
        .map(|(_, bytes)| bytes.to_vec())
}

/// A believable battery for the bench (ADR-0030), so the card has something
/// to draw before any car has been met: what each identifier reads, in the
/// value's own unit, written back through the converter the loaded data gives
/// it. Until 2026-12-15 this table held counts, which were right for one
/// layout: once the modules' own documents described the bytes, the same 23
/// counts read -238.5 mA on one car and -988.5 mA on another. Every value is
/// a bench value and every row that carries it says `SYNTHETIC`; nothing here
/// is a measurement and nothing is a claim about a real battery.
fn synthetic_battery(
    identifier: u16,
    parameters: &[ReadableParameter],
    length: usize,
    low_battery: bool,
    ordinary: Option<&OrdinaryBattery>,
) -> Option<Vec<u8>> {
    let value: f64 = match (identifier, ordinary) {
        // An ordinary car's charge, its drain asleep and its days in
        // service, as its scenario has them.
        (0x4028, Some(battery)) => battery.charge,
        (0x4025, Some(battery)) => battery.drain_ma,
        (0x4027, Some(battery)) => battery.days,
        // Its relay box and its second battery have found nothing.
        (0x41F6 | 0x41DA, Some(_)) => return Some(vec![0u8; length.max(1)]),
        // Its battery is the one its configuration names, or else one of the
        // types JLR's own list for the block has, of 70 A·h or more.
        (BATTERY_TYPE, Some(battery)) => {
            return listed_battery_type(parameters, battery)
                .map(|raw| placed_raw(raw, parameters, length))
        }
        _ => {
            return synthetic_battery_value(identifier, low_battery)
                .map(|value| battery_bytes(value, parameters, length))
        }
    };
    Some(battery_bytes(value, parameters, length))
}

/// What the bench's battery reads where nothing of the car's own says otherwise.
fn synthetic_battery_value(identifier: u16, low_battery: bool) -> Option<f64> {
    Some(match identifier {
        // 78 % full, and 61 % the lowest it has been.
        0x4028 => 78.0,
        0x4035 | 0x41C3 => 61.0,
        // 21 degrees.
        0x4029 => 21.0,
        // 1.5 A out of the battery.
        0x4090 | 0x402B => -1.5,
        // 12.6 V; on a low-battery scenario 11.2 V, inside SDD's own low
        // band, so the precondition line has something to say.
        0x402A if low_battery => LOW_BATTERY_VOLTS,
        0x402A => 12.6,
        // The generator's set point, and the estimated cold cranking.
        0x0304 => 14.4,
        0x41EA => 10.9,
        // 1287 days in service, and two monitor resets.
        0x4027 => 1_287.0,
        0x4020 => 2.0,
        // 23 mA parked over a day, 40 mA in the last fifteen minutes.
        0x4025 => 23.0,
        0x401D => 0.04,
        // The counters, in multiples of 90 A·h: what came in with the
        // ignition on, and what went out with it on, with it off and the
        // loads still running, and shut down - the last of them 23 mA over
        // those 1287 days.
        0x401E => 41.3,
        0x4021 => 27.5,
        0x4026 => 5.2,
        0x401C => 7.9,
        // The ampere-hours taken before delivery, and the lowest counted.
        0x402E => 3.2,
        0x4047 => 1.4,
        _ => return None,
    })
}

/// A battery value written back through the converter the loaded data gives it.
fn battery_bytes(value: f64, parameters: &[ReadableParameter], length: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; length.max(1)];
    let described = parameters.iter().find_map(|parameter| {
        let encoding = parse_encoding(parameter.encoding.as_deref()?);
        let scale = encoding.scale.filter(|scale| *scale > 0.0)?;
        let (from, to) = placed_span(&encoding, bytes.len())?;
        (from <= to && to < bytes.len()).then_some((from, to, scale, encoding))
    });
    match described {
        Some((from, to, scale, encoding)) => {
            let raw = counts(value, scale, &encoding)
                .round()
                .clamp(0.0, capacity_of(&encoding, to - from + 1) as f64);
            write_count(&mut bytes[from..=to], &encoding, raw as u64);
        }
        // Bytes nothing describes are shown as bytes: the number itself.
        None => write_number(&mut bytes, 0, value.round().max(0.0) as u64),
    }
    bytes
}

/// What an ordinary car's battery monitor counts of its battery (ADR-0049),
/// as ProwlOne DX's prototype showed it to the owner on 2026-12-15: a
/// battery in good order in scenario 0; in any other, by the car and the
/// number, one car in eight draws too much while it sleeps, one in eight is
/// half charged and one in eight has served more than five years, so that
/// the same number shows the same battery again. A low battery is a flat
/// one. Bench values, every one of them `SYNTHETIC`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct OrdinaryBattery {
    /// How full it is, per cent.
    charge: f64,
    /// What the sleeping car draws, milliamperes.
    drain_ma: f64,
    /// Days in service.
    days: f64,
    /// Which of the types the block's list names it is.
    pick: u32,
    /// The one its configuration names.
    kind: Option<Battery>,
}

/// The identifier that says which battery the car has, and the blocks that
/// answer it.
const BATTERY_TYPE: u16 = 0x4058;
const WATCH_THE_BATTERY: [&str; 3] = ["BCM", "GWM", "RSJB"];

/// The battery types the data name for a block - "AGM 70Ah 760CCA" - each with
/// its raw count.
fn battery_types(parameters: &[ReadableParameter]) -> Vec<(u64, String)> {
    parameters
        .iter()
        .filter_map(|parameter| parameter.encoding.as_deref())
        .flat_map(|encoding| parse_encoding(encoding).states)
        .filter(|(_, _, name)| name.contains("CCA"))
        .map(|(low, _, name)| (low, name))
        .collect()
}

/// The raw count of the car's battery in the block's own list; where the list
/// has not got it, or the configuration names none, of the `pick`th type of
/// 70 A·h or more; none where the data name none.
fn listed_battery_type(parameters: &[ReadableParameter], battery: &OrdinaryBattery) -> Option<u64> {
    let types = battery_types(parameters);
    let its = |(_, name): &&(u64, String)| {
        battery
            .kind
            .is_some_and(|kind| Battery::named(name) == Some(kind))
    };
    if let Some((raw, _)) = types.iter().find(its) {
        return Some(*raw);
    }
    let big =
        |(_, name): &&(u64, String)| Battery::named(name).is_some_and(|one| one.ampere_hours >= 70);
    let listed: Vec<&(u64, String)> = types.iter().filter(big).collect();
    let (raw, _) = listed.get(battery.pick as usize % listed.len().max(1))?;
    Some(*raw)
}

/// A raw count written where the data place the parameter.
fn placed_raw(raw: u64, parameters: &[ReadableParameter], length: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; length.max(1)];
    let placed = parameters.iter().find_map(|parameter| {
        let encoding = parse_encoding(parameter.encoding.as_deref()?);
        let (from, to) = placed_span(&encoding, bytes.len())?;
        (from <= to && to < bytes.len()).then_some((from, to, encoding))
    });
    match placed {
        Some((from, to, encoding)) => write_count(&mut bytes[from..=to], &encoding, raw),
        None => write_number(&mut bytes, 0, raw),
    }
    bytes
}

fn ordinary_battery(
    input: &VehicleContextInput,
    scenario: u32,
    low_battery: bool,
) -> OrdinaryBattery {
    let car = format!(
        "{}|{}|{}",
        input.vehicle_program,
        input.year_breakpoint.as_deref().unwrap_or_default(),
        input.model_year.unwrap_or_default()
    );
    let draw = |what: &str, span: u32| {
        f64::from(mixed(&format!("{car}|{scenario}|battery|{what}")) % span)
    };
    let case = if low_battery {
        "flat"
    } else if scenario == SCENARIO_HEALTHY {
        ""
    } else {
        match draw("case", 8) as u32 {
            0 => "drain",
            1 => "charge",
            2 => "age",
            _ => "",
        }
    };
    OrdinaryBattery {
        charge: match case {
            "flat" => 26.0 + draw("charge", 14),
            "charge" => 56.0 + draw("charge", 11),
            _ => 74.0 + draw("charge", 19),
        },
        drain_ma: if case == "drain" {
            46.0 + draw("drain", 95)
        } else {
            9.0 + draw("drain", 18)
        },
        days: if case == "age" {
            1_870.0 + draw("days", 800)
        } else {
            90.0 + draw("days", 1_500)
        },
        pick: draw("type", 1_000) as u32,
        kind: None,
    }
}

/// Whether the model's engine block holds an identifier of SDD's general
/// list in `0xF400`-`0xF4FF`, the range ISO 14229 gives the parameters
/// SAE J1979 numbers - engine speed, road speed, coolant, load. A choice of
/// the model, so that its engine can be watched; how a car's engine block
/// answers them is the car's to show.
fn holds_engine_standard(family: &str, identifier: u16) -> bool {
    matches!(family, "PCM" | "ECM") && identifier >> 8 == 0xF4
}

/// One generic identifier in this many a bench module holds (ADR-0044).
const BENCH_GENERIC_ONE_IN: u64 = 40;

/// Whether a bench module holds one of SDD's generic identifiers: a fixed
/// hash of the module and the identifier, so the answer never changes.
fn bench_holds_generic(family: &str, identifier: u16) -> bool {
    drawn(family, identifier) % BENCH_GENERIC_ONE_IN == 0
}

/// Of the numbers a module's kin know and its own list does not say
/// (ADR-0064) the model's module has fifteen in twenty-four, keeps one back as
/// the car stands, and refuses the rest. A choice of the model, for the way to
/// be seen; what a car's module has is the car's to show.
fn bench_has(family: &str, identifier: u16) -> bool {
    holds_engine_standard(family, identifier) || drawn(family, identifier) % 24 > 8
}

/// What the model's car has not, whatever its kin have: a clutch's pedal where
/// the gearbox is an automatic, and the parts of a hybrid.
fn is_of_another_car(item: &ReadableIdentifier, is_automatic: bool) -> bool {
    item.parameters.iter().any(|value| {
        let name = value.name.to_ascii_lowercase();
        name.contains("hybrid") || (is_automatic && name.contains("clutch pedal"))
    })
}

fn bench_keeps_back(family: &str, identifier: u16) -> bool {
    !holds_engine_standard(family, identifier) && drawn(family, identifier) % 24 == 0
}

fn drawn(family: &str, identifier: u16) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in family.bytes().chain(identifier.to_be_bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn synthetic_bytes(family: &str, identifier: u16, length: usize, tick: u32) -> Vec<u8> {
    let mut seed: u32 = 0x9E37_79B9 ^ u32::from(identifier);
    for byte in family.bytes() {
        seed = seed.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    let mut bytes: Vec<u8> = (0..length)
        .map(|index| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            0x40 + ((seed >> 16) as u8 % 0x40) + (index as u8 & 0x0F)
        })
        .collect();
    if let Some(last) = bytes.last_mut() {
        // A triangle wave of amplitude 8 over 64 requests.
        let phase = (tick / 4) % 16;
        let walk = if phase < 8 { phase } else { 16 - phase } as u8;
        *last = last.wrapping_add(walk);
    }
    bytes
}

/// A believable reading for every parameter the catalogue places in an
/// identifier (ADR-0020, amendment of 2026-09-17): a number a standing car
/// with the engine running could show, in the parameter's own unit, written
/// back through the parameter's own converter into its own bytes and
/// wandering across its band with the request count, so a chart has a line
/// to draw. A named state is one of the first two the catalogue names. None
/// where the catalogue places nothing; the caller then draws plain bytes.
/// On a low-battery scenario a supply sits at 11.2 V, the rail the battery
/// read answers with; a sensor channel, fed from a regulated 5 V, keeps its
/// band.
fn synthetic_reading(
    family: &str,
    parameters: &[ReadableParameter],
    length: usize,
    tick: u32,
    low_battery: bool,
    kilometres: Option<f64>,
) -> Option<Vec<u8>> {
    reading_counted(
        false,
        family,
        parameters,
        length,
        tick,
        low_battery,
        kilometres,
    )
}

/// The same of a number the module's own list does not say (`ADR-0064`): what
/// stands there is for the most part what it has counted and kept.
fn reading_beyond(
    family: &str,
    parameters: &[ReadableParameter],
    length: usize,
    tick: u32,
    low_battery: bool,
    kilometres: Option<f64>,
) -> Option<Vec<u8>> {
    reading_counted(
        true,
        family,
        parameters,
        length,
        tick,
        low_battery,
        kilometres,
    )
}

/// Words of a state that says nothing of the car.
const SAYS_NOTHING: [&str; 6] = [
    "invalid",
    "unknown",
    "reserved",
    "not used",
    "not defined",
    "spare",
];

fn reading_counted(
    is_kept: bool,
    family: &str,
    parameters: &[ReadableParameter],
    length: usize,
    tick: u32,
    low_battery: bool,
    kilometres: Option<f64>,
) -> Option<Vec<u8>> {
    let count = |name: &str, capacity: u64| match is_kept {
        true => kept_count(name, family).min(capacity),
        false => counts_band(name, family, tick, capacity),
    };
    let says = |state: &&(u64, u64, String)| {
        let words = state.2.to_ascii_lowercase();
        !is_kept || !SAYS_NOTHING.iter().any(|word| words.contains(word))
    };
    let mut placed: Vec<(usize, usize, Encoding, &ReadableParameter)> = parameters
        .iter()
        .filter_map(|parameter| {
            let encoding = parse_encoding(parameter.encoding.as_deref()?);
            if encoding.text || encoding.ccf.is_some() {
                return None;
            }
            let (from, to) = placed_span(&encoding, length)?;
            (from <= to && to < length && to - from < 8).then_some((from, to, encoding, parameter))
        })
        .collect();
    if placed.is_empty() {
        return None;
    }
    // Narrow spans first, wide ones last: where two layouts of one
    // identifier overlap, the wide one keeps its reading and the narrow one
    // reads its high bytes - zero, rather than a number no car shows.
    placed.sort_by_key(|(from, to, _, _)| to - from);
    let mut bytes = vec![0u8; length];
    for (from, to, encoding, parameter) in placed {
        let capacity = capacity_of(&encoding, to - from + 1);
        let saying: Vec<_> = encoding.states.iter().filter(says).collect();
        let raw = if let Some(first) = saying.first() {
            // What is kept is told alike of the left and of the right.
            let pick = match is_kept {
                true => 0,
                false => (fnv(&parameter.name) as usize) % saying.len().min(2),
            };
            saying.get(pick).unwrap_or(first).0.min(capacity)
        } else if let Some(scale) = encoding.scale.filter(|scale| *scale > 0.0) {
            let offset = encoding.offset.unwrap_or(0.0);
            let top = converted(capacity as f64, scale, offset, encoding.offset_first);
            match band_for(parameter.unit.as_deref(), scale, top, low_battery) {
                Some((low, high)) => {
                    let driven = kilometres.filter(|_| parameter.unit.as_deref() == Some("km"));
                    let value = driven
                        .unwrap_or_else(|| low + wander(&parameter.name, family, tick, high - low));
                    // At least one count: a band under one step of a coarse
                    // converter still reads as something, not as nothing.
                    counts(value, scale, &encoding)
                        .round()
                        .clamp(1.0, capacity as f64) as u64
                }
                None => count(&parameter.name, capacity),
            }
        } else {
            count(&parameter.name, capacity)
        };
        write_count(&mut bytes[from..=to], &encoding, raw);
    }
    Some(bytes)
}

/// The largest number the parameter's own bits can hold, as the decoder
/// reads them: with a sign, the half of them above nought.
fn capacity_of(encoding: &Encoding, width: usize) -> u64 {
    let room = full_width(width)
        .checked_shr(encoding.shift.unwrap_or(0))
        .unwrap_or(0);
    let room = encoding.mask.map_or(room, |mask| mask & room);
    match encoding.signed {
        Some(bits) => room.min((1u64 << (bits.clamp(1, 63) - 1)) - 1),
        None => room,
    }
}

/// The converter applied as the decoder applies it.
fn converted(raw: f64, scale: f64, offset: f64, offset_first: bool) -> f64 {
    if offset_first {
        (raw + offset) * scale
    } else {
        raw * scale + offset
    }
}

/// The counts a value is written as: the converter the other way round.
fn counts(value: f64, scale: f64, encoding: &Encoding) -> f64 {
    let offset = encoding.offset.unwrap_or(0.0);
    if encoding.offset_first {
        value / scale - offset
    } else {
        (value - offset) / scale
    }
}

/// The step of an analogue-to-digital converter: 5 V over 8, 10 or 12 bits.
/// It marks a sensor channel whatever the width of the field that carries
/// it - a 10-bit count in a 16-bit field is still 0...5 V.
fn is_adc_step(scale: f64) -> bool {
    [256.0, 1023.0, 1024.0, 4095.0, 4096.0]
        .iter()
        .any(|counts| (scale * counts - 5.0).abs() < 1e-6)
}

/// The band a car could show for a unit the catalogue names, in that unit,
/// fitted under what the bytes can hold. Bench numbers, not knowledge: a
/// standing car with the engine running. None for a count or a unit the
/// bench does not know.
fn band_for(unit: Option<&str>, scale: f64, top: f64, low_battery: bool) -> Option<(f64, f64)> {
    let (low, high): (f64, f64) = match unit? {
        // A sensor channel inside 0...5 V; a field that cannot hold 6.5 V is
        // a channel too. Anything else is a supply, and a supply reads the
        // battery: flat at 11.2 V on a scenario ending in nine.
        "V" if is_adc_step(scale) || top <= 6.5 => (0.5, 4.5),
        "V" if low_battery => (LOW_BATTERY_VOLTS, LOW_BATTERY_VOLTS),
        "V" => (12.0, 14.5),
        "degC" => (20.0, 95.0),
        "pct" => (15.0, 85.0),
        "rpm" => (750.0, 2600.0),
        "kph" => (30.0, 90.0),
        "A" => (1.0, 12.0),
        "mA" => (2.0, 30.0),
        "Nm" => (40.0, 160.0),
        "deg" => (3.0, 25.0),
        "deg/s" => (0.5, 6.0),
        "kg/h" => (15.0, 90.0),
        "g/s" => (4.0, 25.0),
        "kPa" => (35.0, 100.0),
        // A rail's field reaches into the thousands.
        "bar" if top > 1_000.0 => (280.0, 420.0),
        "bar" => (0.8, 2.5),
        "Hz" => (10.0, 60.0),
        "m" => (5.0, 50.0),
        "mm" => (5.0, 60.0),
        "R" => (2.0, 12.0),
        "m/s^2" => (0.2, 1.5),
        "W" => (5.0, 80.0),
        "g" => (5.0, 60.0),
        "dB" => (20.0, 60.0),
        "l/h" => (1.0, 9.0),
        "mm/s" => (2.0, 20.0),
        "cm^3" => (5.0, 60.0),
        "L" => (10.0, 60.0),
        "kg/m^3" => (720.0, 850.0),
        "km" => (95_000.0, 140_000.0),
        "s" => (120.0, 900.0),
        "ms" => (0.6, 4.0),
        _ => return None,
    };
    if top <= 0.0 {
        return None;
    }
    // Fitted under the top of the field: the upper nine tenths of it at
    // most, and the band's own floor or the lower three tenths.
    Some(if high > top {
        (low.min(top * 0.3), top * 0.9)
    } else {
        (low, high)
    })
}

/// A count a person can read as a count: a few, wandering.
fn counts_band(name: &str, family: &str, tick: u32, capacity: u64) -> u64 {
    (3.0 + wander(name, family, tick, 37.0))
        .round()
        .clamp(0.0, capacity as f64) as u64
}

/// What a module has counted of something that seldom happens: nought, and
/// once in six a few. Of misfires it has none: the model's own engine has a
/// word on those (`misfire`).
fn kept_count(name: &str, family: &str) -> u64 {
    let drawn = mixed(&format!("{family}|{name}"));
    let is_any = drawn % 6 == 0 && !name.to_ascii_lowercase().contains("misfire");
    u64::from(if is_any { 1 + drawn / 6 % 9 } else { 0 })
}

/// Where in its band a reading stands at this request: a triangle across
/// the middle of the band over 64 requests, each parameter starting at its
/// own phase so the lines on one chart do not move in step.
fn wander(name: &str, family: &str, tick: u32, span: f64) -> f64 {
    let step = tick.wrapping_add(fnv(name)).wrapping_add(fnv(family)) % 64;
    let triangle = if step < 32 {
        f64::from(step) / 32.0
    } else {
        f64::from(64 - step) / 32.0
    };
    span * (0.3 + 0.4 * triangle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use diagnostic_session::decode::decode_parameters;

    #[test]
    fn fault_codes_go_on_the_wire_as_iso_14229_writes_them() {
        assert_eq!(fault_bytes("P0300", 0x00), Some([0x03, 0x00, 0x00]));
        assert_eq!(fault_bytes("C0035", 0x11), Some([0x40, 0x35, 0x11]));
        assert_eq!(fault_bytes("B1A08", 0x11), Some([0x9A, 0x08, 0x11]));
        assert_eq!(fault_bytes("U0100", 0x87), Some([0xC1, 0x00, 0x87]));
        assert_eq!(fault_bytes("X0000", 0), None);
    }

    /// SDD's list has a manual and an automatic gearbox on every car. The
    /// bench's car has the automatic, whose module it answers for, whichever
    /// module the configuration is read from.
    #[test]
    fn the_benchs_car_has_the_gearbox_whose_module_it_answers_for() {
        use diagnostic_session::ccf::{decode, parse_parameter, CcfBlockRef};
        let layout = [parse_parameter(
            "CCF-CCF-GEARBOX",
            "block=CCF;bytes=0..0;bits=0..7;mask=0xFF;type=ENUM;options=0x01=MANUAL===|0x02=AUTO===;\
             qualifiers=0x01:CM_QUAL_TRANS_TYPE=VAL_MANUAL|0x02:CM_QUAL_TRANS_TYPE=VAL_AUTO",
        )
        .expect("the layout of one parameter")];
        let blocks = [CcfBlockRef {
            block: "CCF".into(),
            length: 1,
            ..CcfBlockRef::default()
        }];
        for family in ["BCM", "GWM", "IPC", "PCM", "RSJB", "TCM"] {
            let payload = synthetic_configuration(family, &blocks, &layout, BENCH_VIN);
            let gearbox = decode(&layout[0], &payload);
            assert_eq!(gearbox.option_name.as_deref(), Some("AUTO"), "{family}");
        }
        // And the battery sensor, for the bench answers what it measures.
        let layout = [parse_parameter(
            "CCF-CCF-PARAM_EUCD_CCF_BATTERY_MONITOR_SENSOR",
            "block=CCF;bytes=0..0;bits=0..7;mask=0xFF;type=ENUM;\
             options=0x01=N_BATTERY_MONITOR_SENSOR===|0x02=BATTERY_MONITOR_SENSOR===",
        )
        .expect("the layout of one parameter")];
        for family in ["BCM", "GWM", "IPC", "PCM", "RSJB", "TCM"] {
            let payload = synthetic_configuration(family, &blocks, &layout, BENCH_VIN);
            let sensor = decode(&layout[0], &payload);
            assert_eq!(
                sensor.option_name.as_deref(),
                Some("BATTERY_MONITOR_SENSOR"),
                "{family}"
            );
        }
    }

    /// What the model writes is what the product reads. SDD lists most of a
    /// field's options as they stand in the byte and a few shifted down to
    /// bit 0; every one was shifted here, and most of what the bench's car had
    /// came out as its list's nought (2027-01-02).
    #[test]
    fn an_option_is_written_where_the_product_reads_it() {
        use diagnostic_session::ccf::{decode, parse_parameter, CcfBlockRef};
        let layout: Vec<CcfParameter> = [
            ("IN_PLACE", "bytes=0..0;bits=3..7;mask=0xF8;type=ENUM;options=0x00=UNDEF===|0x40=A===|0x60=B===|0xF8=ERR==="),
            ("BESIDE_IT", "bytes=0..0;bits=0..2;mask=0x07;type=ENUM;options=0x00=UNDEF===|0x01=A===|0x03=B==="),
            ("SHIFTED", "bytes=1..1;bits=4..7;mask=0xF0;type=ENUM;options=0x00=UNDEF===|0x01=A===|0x02=B==="),
            ("ONE_BIT", "bytes=1..1;bits=3..3;mask=0x08;type=BOOL;options=0x00=FALSE===|0x08=TRUE==="),
            ("WHOLE", "bytes=2..3;bits=0..15;mask=0xFF;type=ENUM;options=0x0000=UNDEF===|0x0102=A==="),
        ]
        .iter()
        .map(|(name, text)| parse_parameter(&format!("CCF-B-{name}"), &format!("block=B;{text}")).expect("a parameter"))
        .collect();
        let blocks = [CcfBlockRef {
            block: "B".into(),
            length: 4,
            ..CcfBlockRef::default()
        }];
        for parameter in &layout {
            for option in &parameter.options {
                let fixed = BTreeMap::from([(parameter.name.clone(), option.value)]);
                let payload = configuration_as_fixed("PCM", &blocks, &layout, BENCH_VIN, &fixed);
                assert_eq!(
                    decode(parameter, &payload).option_name.as_deref(),
                    Some(option.name.as_str()),
                    "{}",
                    parameter.name
                );
            }
        }
    }

    /// The model's car has the modules it cannot do without. SDD lists six
    /// gears and eight on a Discovery of 2012 and defines the gearbox's module
    /// of its 5.0 V8 for six alone: with eight drawn the model went without
    /// it. So did an F-Type of 2016 without the screen its multimedia network
    /// is read through, which the platform fits by the sort of its audio.
    #[test]
    fn the_model_has_the_modules_it_cannot_do_without() {
        use diagnostic_session::ccf::parse_parameter;
        use diagnostic_session::presence::{Alternative, FamilyStatements};
        let layout = [parse_parameter(
            "CCF-B-SORT",
            "block=B;bytes=0..0;bits=5..7;mask=0xE0;type=ENUM;options=0x00=UNDEF===|0x20=ONE===|0x40=OTHER===;\
             qualifiers=0x20:CM_QUAL_SORT=VAL_ONE|0x40:CM_QUAL_SORT=VAL_OTHER",
        )
        .expect("a parameter")];
        let asks = |values: &[&str]| -> Vec<Alternative> {
            let one = |value: &&str| Alternative {
                label: String::new(),
                conditions: vec![("CM_QUAL_SORT".into(), (*value).into())],
            };
            values.iter().map(one).collect()
        };
        let chosen = |family: &str, said: FamilyStatements| {
            let rules = PresenceRules {
                families: BTreeMap::from([(family.to_string(), said)]),
            };
            let mut fixed = BTreeMap::new();
            fixed_by_the_modules(&layout, &rules, &mut fixed);
            fixed.get("SORT").copied()
        };
        for (values, option) in [
            (vec!["VAL_ONE"], Some(0x20)),
            (vec!["VAL_OTHER"], Some(0x40)),
            // Asked of both, or of none: as drawn.
            (vec!["VAL_ONE", "VAL_OTHER"], None),
            (vec![], None),
        ] {
            let defined = || FamilyStatements {
                definitions: asks(&values),
                ..FamilyStatements::default()
            };
            let fitted = || FamilyStatements {
                fitments: asks(&values),
                ..FamilyStatements::default()
            };
            for family in ["TCM", "FCDIM"] {
                assert_eq!(chosen(family, defined()), option, "{family} {values:?}");
                assert_eq!(chosen(family, fitted()), option, "{family} {values:?}");
            }
            // Any other module is there or not as the car is equipped.
            assert_eq!(chosen("NAV", defined()), None, "{values:?}");
        }
    }

    #[test]
    fn a_configuration_block_lands_every_parameter_on_a_listed_value() {
        use diagnostic_session::ccf::{block_bytes, decode, CcfBlockRef, CcfOption, CcfParameter};
        let option = |value: u64, name: &str| CcfOption {
            value,
            name: name.into(),
            code: String::new(),
            text_en: String::new(),
            text_ru: String::new(),
            qualifiers: Vec::new(),
        };
        let parameter = |block: &str,
                         name: &str,
                         bytes: (usize, usize),
                         mask: u64,
                         kind: &str,
                         options: Vec<CcfOption>| CcfParameter {
            block: block.into(),
            name: name.into(),
            start_byte: bytes.0,
            stop_byte: bytes.1,
            start_bit: 0,
            stop_bit: 7,
            mask,
            kind: kind.into(),
            display: true,
            edit: false,
            scope: "base".into(),
            group: "G".into(),
            group_title_en: String::new(),
            group_title_ru: String::new(),
            title_en: String::new(),
            title_ru: String::new(),
            options,
        };
        let layout = vec![
            parameter(
                "CCF",
                "BRAND",
                (0, 0),
                0xFF,
                "ENUM",
                vec![option(0, "UNDEF"), option(1, "ALPHA"), option(2, "BETA")],
            ),
            parameter(
                "CCF",
                "TRIM",
                (1, 1),
                0x06,
                "ENUM",
                vec![option(0, "BASE"), option(1, "MID"), option(3, "TOP")],
            ),
            parameter("CCF", "VIN", (2, 18), 0xFF, "ASCII", vec![]),
            parameter("CCF", "RADIUS", (19, 20), 0xFF, "BIN", vec![]),
            parameter("RES", "SPARE", (0, 1), 0xFF, "BIN", vec![]),
        ];
        let blocks = vec![
            CcfBlockRef {
                block: "CCF".into(),
                offset: 0,
                length: 21,
                ..CcfBlockRef::default()
            },
            CcfBlockRef {
                block: "RES".into(),
                offset: 21,
                length: 2,
                ..CcfBlockRef::default()
            },
        ];
        let payload = synthetic_configuration("PCM", &blocks, &layout, BENCH_VIN);
        assert_eq!(payload.len(), 23);
        assert_eq!(
            payload,
            synthetic_configuration("PCM", &blocks, &layout, BENCH_VIN)
        );
        let ccf = &payload[0..21];
        let brand = decode(&layout[0], ccf);
        assert!(brand.option_name.is_some(), "{brand:?}");
        assert_eq!(brand.note, None);
        let trim = decode(&layout[1], ccf);
        assert!(trim.option_name.is_some(), "{trim:?}");
        assert_eq!(decode(&layout[2], ccf).text_en.as_deref(), Some(BENCH_VIN));
        assert!(decode(&layout[3], ccf).raw.unwrap() < 200);
        assert!(decode(&layout[4], &payload[21..23]).raw.is_some());
        // Another module holds its own values, so copies can differ.
        assert_ne!(
            payload,
            synthetic_configuration("BCM", &blocks, &layout, BENCH_VIN)
        );
        // The same blocks as a newer car writes them: behind their list, the
        // first in three rows of seven bytes. What comes out is the same.
        let newer = vec![
            CcfBlockRef {
                block: "CCF".into(),
                offset: 16,
                length: 24,
                kind: Some(0x0101),
                rows: Some((1, 3)),
            },
            CcfBlockRef {
                block: "RES".into(),
                offset: 40,
                length: 2,
                kind: Some(0x1101),
                rows: None,
            },
        ];
        let paged = synthetic_configuration("PCM", &newer, &layout, BENCH_VIN);
        assert_eq!(paged.len(), 42);
        assert_eq!(paged[8..16], [0x01, 0x01, 0, 16, 0x11, 0x01, 0, 40]);
        assert_eq!(block_bytes(&paged, &newer[0]).as_deref(), Ok(ccf));
        assert_eq!(
            block_bytes(&paged, &newer[1]).as_deref(),
            Ok(&payload[21..23])
        );
    }

    /// The model's engine block holds the standard engine parameters of the
    /// general list; another block does not, and nothing outside the range.
    #[test]
    fn the_models_engine_block_holds_the_standard_engine_parameters() {
        for family in ["PCM", "ECM"] {
            assert!(holds_engine_standard(family, 0xF40C), "{family}");
            assert!(holds_engine_standard(family, 0xF40D), "{family}");
            assert!(!holds_engine_standard(family, 0xF50C), "{family}");
            assert!(!holds_engine_standard(family, 0x0301), "{family}");
        }
        assert!(!holds_engine_standard("TCM", 0xF40C));
    }

    #[test]
    fn a_text_identifier_answers_with_the_same_part_number_shaped_string() {
        let one = synthetic_text("PCM", 0xF111);
        assert_eq!(one, synthetic_text("PCM", 0xF111));
        assert_ne!(one, synthetic_text("TCM", 0xF111));
        assert_ne!(one, synthetic_text("PCM", 0xF112));
        assert!(
            one.starts_with("BN"),
            "a bench prefix no real part carries: {one}"
        );
        assert_eq!(one.len(), 14, "{one}");
        assert!(one.bytes().all(|byte| (0x20..=0x7E).contains(&byte)));
        assert_eq!(one.matches('-').count(), 2);
    }

    #[test]
    fn synthetic_bytes_are_deterministic_and_mid_range() {
        let a = synthetic_bytes("PCM", 0x1945, 8, 0);
        let b = synthetic_bytes("PCM", 0x1945, 8, 0);
        assert_eq!(a, b);
        assert_ne!(a, synthetic_bytes("TCM", 0x1945, 8, 0));
        assert!(a.iter().all(|byte| (0x40..=0x8F).contains(byte)));
    }

    /// A value read again and again moves, a little and predictably: the
    /// last byte walks with the request count, the rest stand still, and
    /// after 64 requests the walk is back where it began.
    #[test]
    fn synthetic_bytes_walk_with_the_request_count_and_come_back() {
        let start = synthetic_bytes("PCM", 0x1945, 8, 0);
        let later = synthetic_bytes("PCM", 0x1945, 8, 32);
        assert_eq!(start[..7], later[..7], "only the last byte moves");
        assert_ne!(start[7], later[7]);
        assert!(later.iter().all(|byte| (0x40..=0x97).contains(byte)));
        assert_eq!(
            start,
            synthetic_bytes("PCM", 0x1945, 8, 64),
            "a full period"
        );
    }

    fn placed(name: &str, encoding: &str, unit: &str) -> ReadableParameter {
        ReadableParameter {
            name: name.into(),
            encoding: Some(encoding.into()),
            unit: (!unit.is_empty()).then(|| unit.to_string()),
            name_texts: Default::default(),
            encoding_texts: Default::default(),
        }
    }

    fn number(parameters: &[ReadableParameter], bytes: &[u8]) -> f64 {
        decode_parameters(parameters, bytes)[0]
            .value
            .as_deref()
            .expect("a value")
            .parse()
            .expect("a number")
    }

    /// Values that share a byte are written each into its own bits and read
    /// back as they were chosen: eight flags of one byte, a word split three
    /// bits and thirteen, and a byte nobody names, which is the first.
    #[test]
    fn values_that_share_a_byte_come_back_as_they_were_written() {
        let states = "states=0..0=Off|1..1=On";
        let flags: Vec<ReadableParameter> = (0..8)
            .map(|bit| {
                placed(
                    &format!("Switch {bit}"),
                    &format!("bytes=1..1;size=4;mask=0x1;shift={bit};scale=1;offset=0;{states}"),
                    "int",
                )
            })
            .collect();
        let chosen: Vec<&str> = flags
            .iter()
            .map(|flag| ["Off", "On"][fnv(&flag.name) as usize % 2])
            .collect();
        assert!(
            chosen.contains(&"On") && chosen.contains(&"Off"),
            "{chosen:?}"
        );
        let mut parameters = flags;
        parameters.push(placed(
            "First",
            "size=4;mask=0xff;shift=0;scale=1;offset=0",
            "pct",
        ));
        parameters.push(placed(
            "Reaction",
            "bytes=2..3;size=4;mask=0x1fff;shift=0;scale=1;offset=0",
            "pct",
        ));
        parameters.push(placed(
            "Application",
            &format!("bytes=2..2;size=4;mask=0x7;shift=5;scale=1;offset=0;{states}"),
            "int",
        ));
        assert_eq!(parameters_span(&parameters), Some(4));
        for tick in [1, 9, 40] {
            let bytes = synthetic_reading("PCM", &parameters, 4, tick, false, None).unwrap();
            let read = decode_parameters(&parameters, &bytes);
            for (value, chosen) in read.iter().zip(&chosen) {
                assert_eq!(
                    value.state.as_deref(),
                    Some(*chosen),
                    "{} of {bytes:02X?}",
                    value.name
                );
            }
            for value in &read[8..10] {
                let percent: f64 = value.value.as_deref().unwrap().parse().unwrap();
                assert!(
                    (15.0..=85.0).contains(&percent),
                    "{}: {percent} of {bytes:02X?}",
                    value.name
                );
            }
            let application = ["Off", "On"][fnv("Application") as usize % 2];
            assert_eq!(read[10].state.as_deref(), Some(application), "{bytes:02X?}");
        }
    }

    /// ADR-0020, amendment of 2026-09-17: a reading the bench makes up is a
    /// number a car could show, in the parameter's own unit, through its
    /// own converter - what the owner saw instead was 136.8 V on a 0...5 V
    /// channel and 12 352 C of oil.
    #[test]
    fn synthetic_readings_stay_inside_what_a_car_shows() {
        // A 10-bit channel in a 16-bit field, 5/1024 V a count: PCM 0x1265.
        let channel = [placed(
            "Air conditioning high pressure sensor voltage",
            "bytes=0..1;size=2;mask=0xffff;converter=X;scale=0.0048828125;offset=0;offset_first=true",
            "V",
        )];
        for tick in [1, 17, 40, 63] {
            let bytes = synthetic_reading("PCM", &channel, 2, tick, false, None).unwrap();
            let volts = number(&channel, &bytes);
            assert!((0.5..=4.5).contains(&volts), "tick {tick}: {volts} V");
            assert!(decode_parameters(&channel, &bytes)[0].raw.unwrap() <= 1023);
        }
        // A supply over four bytes, a millivolt a count.
        let supply = [placed(
            "Control module voltage",
            "bytes=0..3;size=4;mask=all;scale=0.001;offset=0;offset_first=true",
            "V",
        )];
        let volts = number(
            &supply,
            &synthetic_reading("PCM", &supply, 4, 5, false, None).unwrap(),
        );
        assert!((12.0..=14.5).contains(&volts), "{volts} V");
        // A lambda-sensor channel that cannot hold 6 V: 0.005 V a count.
        let lambda = [placed(
            "Oxygen sensor output voltage",
            "bytes=0..0;size=1;mask=0xff;scale=0.005;offset=0;offset_first=true",
            "V",
        )];
        let volts = number(
            &lambda,
            &synthetic_reading("PCM", &lambda, 1, 5, false, None).unwrap(),
        );
        assert!((0.0..=1.275).contains(&volts), "{volts} V");
        // A temperature with the offset first: (raw - 40) x 1.
        let heat = [placed(
            "Engine coolant temperature",
            "size=1;mask=0xff;scale=1;offset=-40;offset_first=true",
            "degC",
        )];
        let degrees = number(
            &heat,
            &synthetic_reading("PCM", &heat, 1, 9, false, None).unwrap(),
        );
        assert!((20.0..=95.0).contains(&degrees), "{degrees} degC");
        // An estimated oil temperature, 0.625 a count over two bytes.
        let oil = [placed(
            "Engine oil temperature  -  Estimated",
            "bytes=0..1;size=2;mask=0xffff;scale=0.625;offset=-64;offset_first=true",
            "degC",
        )];
        let degrees = number(
            &oil,
            &synthetic_reading("PCM", &oil, 2, 30, false, None).unwrap(),
        );
        assert!((20.0..=95.0).contains(&degrees), "{degrees} degC");
        // A percentage in one byte, and a percentage with a signed offset.
        let duty = [placed(
            "Pump output",
            "size=1;mask=0xff;scale=1;offset=0;offset_first=true",
            "pct",
        )];
        let percent = number(
            &duty,
            &synthetic_reading("TCCM", &duty, 1, 2, false, None).unwrap(),
        );
        assert!((15.0..=85.0).contains(&percent), "{percent} pct");
        let trim = [placed(
            "Fuel trim",
            "bytes=0..0;size=1;mask=0xff;scale=0.78125;offset=-128;offset_first=true",
            "pct",
        )];
        let percent = number(
            &trim,
            &synthetic_reading("PCM", &trim, 1, 2, false, None).unwrap(),
        );
        assert!((15.0..=85.0).contains(&percent), "{percent} pct");
        // A state is one the catalogue names, never a count outside them.
        let state = [placed(
            "Market",
            "bytes=0..0;size=1;mask=all;scale=1;offset=0;offset_first=true;states=0..0=Off|1..1=On|2..255=Not used",
            "int",
        )];
        let decoded = decode_parameters(
            &state,
            &synthetic_reading("BCM", &state, 1, 1, false, None).unwrap(),
        );
        assert!(
            matches!(decoded[0].state.as_deref(), Some("Off") | Some("On")),
            "{decoded:?}"
        );
        // A count: a few.
        let count = [placed(
            "Resets",
            "bytes=0..1;size=2;mask=0xffff;scale=1;offset=0;offset_first=true",
            "int",
        )];
        let counts = number(
            &count,
            &synthetic_reading("GWM", &count, 2, 1, false, None).unwrap(),
        );
        assert!((3.0..=40.0).contains(&counts), "{counts}");
    }

    /// A reading moves with the request count and is back after 64; two
    /// layouts of one identifier that overlap leave the wide one its reading
    /// and the narrow one zero; where the catalogue places nothing there is
    /// no reading and the caller draws plain bytes.
    #[test]
    fn synthetic_readings_wander_overlap_and_give_way() {
        let heat = [placed(
            "Catalyst temperature",
            "bytes=0..1;size=2;mask=0xffff;scale=0.1;offset=-400;offset_first=true",
            "degC",
        )];
        let at = |tick| {
            number(
                &heat,
                &synthetic_reading("PCM", &heat, 2, tick, false, None).unwrap(),
            )
        };
        assert_ne!(at(0), at(16));
        assert_eq!(at(0), at(64), "a full period");

        let both = [
            placed(
                "Wide",
                "bytes=0..3;size=4;mask=all;scale=0.001;offset=0;offset_first=true",
                "V",
            ),
            placed(
                "Narrow",
                "bytes=0..1;size=2;mask=0xffff;scale=0.0048828125;offset=0;offset_first=true",
                "V",
            ),
        ];
        let decoded = decode_parameters(
            &both,
            &synthetic_reading("PCM", &both, 4, 3, false, None).unwrap(),
        );
        let wide: f64 = decoded[0].value.as_deref().unwrap().parse().unwrap();
        assert!((12.0..=14.5).contains(&wide), "{wide} V");
        assert_eq!(
            decoded[1].raw,
            Some(0),
            "the narrow layout reads the high bytes"
        );

        assert_eq!(
            synthetic_reading(
                "PCM",
                &[placed("Part", "text=ascii", "")],
                4,
                0,
                false,
                None
            ),
            None
        );
        assert_eq!(synthetic_reading("PCM", &[], 4, 0, false, None), None);
    }

    /// The battery reads as the library converts it: 0x402A is
    /// (raw + 120) x 0.05 V, so 12.6 V is 132 counts (2026-09-17).
    #[test]
    fn the_bench_battery_voltage_is_twelve_point_six() {
        let voltage = [placed(
            "Vehicle battery voltage",
            "size=1;mask=0xff;converter=CVT_N_VOLT_OFF_6_RES_0PT05;scale=0.05;offset=120;offset_first=true",
            "V",
        )];
        let bytes = synthetic_battery(0x402A, &voltage, 1, false, None).unwrap();
        assert_eq!(bytes, [132]);
        let volts = number(&voltage, &bytes);
        assert!((volts - 12.6).abs() < 1e-9, "{volts} V");
    }

    /// An ordinary car's configuration says the brand, the model year and the
    /// fuel its VIN says, where one option fits; nothing else is fixed.
    #[test]
    fn an_ordinary_cars_configuration_says_what_its_vin_says() {
        use diagnostic_session::ccf::CcfOption;
        let option = |value: u64, name: &str, text: &str| CcfOption {
            value,
            name: name.into(),
            code: String::new(),
            text_en: text.into(),
            text_ru: String::new(),
            qualifiers: Vec::new(),
        };
        let parameter = |name: &str, title: &str, options: Vec<CcfOption>| CcfParameter {
            block: "B".into(),
            name: name.into(),
            start_byte: 0,
            stop_byte: 0,
            start_bit: 0,
            stop_bit: 7,
            mask: 0xFF,
            kind: "ENUM".into(),
            display: true,
            edit: true,
            scope: String::new(),
            group: String::new(),
            group_title_en: String::new(),
            group_title_ru: String::new(),
            title_en: title.into(),
            title_ru: String::new(),
            options,
        };
        let layout = [
            parameter(
                "PARAM_CCF_BRAND",
                "Brand",
                vec![
                    option(0, "UNDEF", "Undefined"),
                    option(1, "LR", "Land Rover"),
                    option(2, "JAG", "Jaguar"),
                ],
            ),
            parameter(
                "PARAM_CCF_MODEL_YEAR",
                "Model year",
                vec![
                    option(0, "MY2007_5", "2007.5 model year"),
                    option(1, "MY2013", "2013 model year"),
                ],
            ),
            parameter(
                "PARAM_CCF_FUEL_TYPE",
                "Fuel type",
                vec![option(0, "PETROL", "Petrol"), option(1, "DIESEL", "Diesel")],
            ),
            parameter(
                "PARAM_CCF_HEATED_SEATS",
                "Heated seats",
                vec![
                    option(0, "FALSE", "Not fitted"),
                    option(1, "TRUE", "Fitted"),
                ],
            ),
            parameter(
                "PARAM_CCF_ENGINE_TYPE_FAMILY",
                "Engine type",
                vec![
                    option(0, "UNDEF", "Undefined"),
                    option(1, "V8SC", "Supercharged V8"),
                    option(2, "V6DIESEL", "Diesel V6."),
                ],
            ),
        ];
        let fixed = fixed_by_the_car(
            &layout,
            "3.0L V6 DIESEL TURBO",
            "X250",
            Some(2013),
            Some("V6DIESEL"),
            None,
        );
        assert_eq!(fixed.get("PARAM_CCF_BRAND"), Some(&2));
        assert_eq!(fixed.get("PARAM_CCF_MODEL_YEAR"), Some(&1));
        assert_eq!(fixed.get("PARAM_CCF_FUEL_TYPE"), Some(&1));
        assert_eq!(fixed.get("PARAM_CCF_HEATED_SEATS"), None);
        assert_eq!(fixed.get("PARAM_CCF_ENGINE_TYPE_FAMILY"), Some(&2));
        // Words that name no fuel fix none; the brand is the programme's.
        let none = fixed_by_the_car(&layout, "", "L405", None, None, None);
        assert_eq!(
            (none.get("PARAM_CCF_FUEL_TYPE"), none.get("PARAM_CCF_BRAND")),
            (None, Some(&1))
        );
    }

    /// The year a car's configuration names is the car's own. SDD calls it by a
    /// number with the half year behind it and gives half of the cars no words
    /// for it; once it puts 2012 in words beside the option of 2010, and once
    /// it has one year twice; and a second setting has the letter the year
    /// has in a VIN. The model of an F-Type of 2014 said 2009.5 (2027-01-02).
    #[test]
    fn an_ordinary_cars_configuration_says_its_own_year() {
        use diagnostic_session::ccf::parse_parameter;
        let layout: Vec<CcfParameter> = [
            (
                "WORDLESS",
                "0x14=MY201250===|0x15=MY201300===|0x16=MY201350===",
            ),
            (
                "MISPRINT",
                "0x15=MY201000==2013 model year=|0x1B=MY201300==2013 model year=",
            ),
            (
                "TWICE",
                "0x06=MY13==2013 model year=|0x07=MY13==2013 model year=",
            ),
            (
                "LETTER",
                "0x43=VIN_C_MODEL_YEAR===|0x44=VIN_D_MODEL_YEAR===",
            ),
        ]
        .iter()
        .map(|(name, options)| {
            let text =
                format!("block=B;bytes=0..0;bits=0..7;mask=0xFF;type=ENUM;options={options}");
            parse_parameter(&format!("CCF-B-MODEL_YEAR_{name}"), &text).expect("a parameter")
        })
        .collect();
        let said = |year| {
            let fixed = fixed_by_the_car(&layout, "", "X152", year, None, None);
            ["WORDLESS", "MISPRINT", "TWICE", "LETTER"]
                .map(|name| fixed.get(&format!("MODEL_YEAR_{name}")).copied())
        };
        assert_eq!(
            said(Some(2013)),
            [Some(0x15), Some(0x1B), Some(0x07), Some(0x44)]
        );
        // A year the list has not got, and a car whose year is not known.
        assert_eq!(said(Some(2031)), [None; 4]);
        assert_eq!(said(None), [None; 4]);
    }

    /// What a car's settings say goes together. Drawn one by one they made a
    /// Discovery with two driven wheels, maps of South America, a radio for
    /// Australia and French on its screen (the owner, 2027-01-02: «Так,
    /// впорядкуй»).
    #[test]
    fn an_ordinary_car_is_one_car_of_one_country() {
        use diagnostic_session::ccf::parse_parameter;
        let layout: Vec<CcfParameter> = [
            ("HAND_OF_DRIVE", "ENUM", "0x01=LHD===|0x02=RHD==="),
            ("LANGUAGE", "ENUM", "0x04=ENG===|0x05=GER===|0x07=FRE==="),
            ("MMM_2_NAV_REGION", "ENUM", "0x05=JAP===|0x04=EU==="),
            (
                "EUCD_FREQUENCY_BAND_AND_STEP_RADIO",
                "ENUM",
                "0x01=FREQ_EU===|0x03=FREQ_AUS===",
            ),
            ("UNITS_DISTANCE", "ENUM", "0x01=KM===|0x02=MI==="),
            (
                "UNITS_CONSUMPTION",
                "ENUM",
                "0x10=L_100KM===|0x20=MPG_UK===|0x40=KM_L===",
            ),
            (
                "EXT_LIGHT_DRL_OPTION_3",
                "BOOL",
                "0x00=FALSE===|0x10=TRUE===",
            ),
            ("POWERTRAIN_WHEEL_DRIVE", "ENUM", "0x01=2WD===|0x02=4WD==="),
            ("ALARM_VOLUMETRIC", "BOOL", "0x00=FALSE===|0x04=TRUE==="),
            (
                "DELIVERY_MODE_BATTERY",
                "BOOL",
                "0x00=FALSE===|0x01=TRUE===",
            ),
            // SDD says of the second that it is there, of the first that it is not.
            (
                "EUCD_AIR_CONDITION_REAR",
                "ENUM",
                "0x01=N_REAR_AIRCON===|0x09=REAR_AIRCON===|0x0A=REAR_AIRCON===;\
                 qualifiers=0x09:CM_REAR=NONE|0x0A:CM_REAR=ONE",
            ),
            // The two bytes of 26 000, or those of 16 000.
            ("SERV_INT_KM_MSB", "ENUM", "0x3E=16K===|0x65=26K==="),
            ("SERV_INT_KM_LSB", "ENUM", "0x80=16K===|0x90=26K==="),
            ("WIPER_DRIP_WIPE", "BOOL", "0x00=FALSE===|0x08=TRUE==="),
        ]
        .iter()
        .map(|(name, kind, options)| {
            let text =
                format!("block=B;bytes=0..0;bits=0..7;mask=0xFF;type={kind};options={options}");
            parse_parameter(&format!("CCF-B-PARAM_CCF_{name}"), &text).expect("a parameter")
        })
        .collect();
        let held = |programme: &str, number: &str| -> Vec<Option<String>> {
            let fixed = fixed_by_the_car(&layout, number, programme, Some(2014), None, None);
            let named = |one: &CcfParameter| {
                let value = fixed.get(&one.name)?;
                let option = one.options.iter().find(|option| option.value == *value)?;
                Some(format!("{}={value:#x}", option.name))
            };
            layout.iter().map(named).collect()
        };
        let said = |expected: [&str; 13]| -> Vec<Option<String>> {
            let fixed = expected.iter().map(|one| Some((*one).to_string()));
            // What a buyer may have either way is drawn.
            fixed.chain([None]).collect()
        };
        assert_eq!(
            held("L319", "RHD 4dr"),
            said([
                "RHD=0x2",
                "ENG=0x4",
                "EU=0x4",
                "FREQ_EU=0x1",
                "MI=0x2",
                "MPG_UK=0x20",
                "FALSE=0x0",
                "4WD=0x2",
                "TRUE=0x4",
                "FALSE=0x0",
                "REAR_AIRCON=0xa",
                "26K=0x65",
                "26K=0x90",
            ])
        );
        // Two doors, two driven wheels; and all four where the number says so.
        let of_two = |drive| {
            [
                "LHD=0x1",
                "GER=0x5",
                "EU=0x4",
                "FREQ_EU=0x1",
                "KM=0x1",
                "L_100KM=0x10",
                "FALSE=0x0",
                drive,
                "TRUE=0x4",
                "FALSE=0x0",
                "N_REAR_AIRCON=0x1",
                "26K=0x65",
                "26K=0x90",
            ]
        };
        assert_eq!(held("X152", "LHD 2 door"), said(of_two("2WD=0x1")));
        assert_eq!(held("X152", "LHD 2 door AWD"), said(of_two("4WD=0x2")));
    }

    /// SDD counts the modes of Terrain Response in a Discovery that stands on
    /// air, and the model of one was drawn on coils: its counters were filled
    /// and nobody could open them (2027-01-02).
    #[test]
    fn a_large_land_rover_stands_on_air() {
        use diagnostic_session::ccf::parse_parameter;
        let plain = "BOOL;options=0x00=FALSE===|0x04=TRUE===";
        let of_all = "ENUM;options=0x01=STD===|0x05=COIL===|0x07=ASUS_4_CORNER===";
        let layout: Vec<CcfParameter> = [
            ("CCF_CHASSIS_4CAS", plain),
            ("CCF_CHASSIS_2CAS", plain),
            ("CCF_CHASSIS_COIL_COIL", plain),
            ("CCF_CHASSIS_TO", plain),
            ("CCF_EUCD_SUSPENSION", of_all),
            ("EUCD_CCF_SUSPENSION", of_all),
        ]
        .iter()
        .map(|(name, kind)| {
            let text = format!("block=B;bytes=0..0;bits=0..7;mask=0xFF;type={kind}");
            parse_parameter(&format!("CCF-B-PARAM_{name}"), &text).expect("a parameter")
        })
        .collect();
        let held = |programme: &str| -> Vec<Option<u64>> {
            let fixed = fixed_by_the_car(&layout, "RHD 4dr", programme, Some(2014), None, None);
            layout
                .iter()
                .map(|one| fixed.get(&one.name).copied())
                .collect()
        };
        let [yes, no] = [Some(4), Some(0)];
        assert_eq!(held("L319"), [yes, no, no, yes, Some(7), Some(7)]);
        assert_eq!(held("L538"), [no, no, yes, yes, Some(1), Some(1)]);
        // What a Jaguar stands on is drawn as before.
        assert_eq!(held("X152"), [None; 6]);
    }

    /// SDD has the telephone and the weight of a passenger in one byte: the
    /// second was drawn over the first, and a car whose telephone was chosen
    /// said that it had none (2027-01-02).
    #[test]
    fn what_was_chosen_is_not_written_over() {
        use diagnostic_session::ccf::{parse_block_encoding, parse_parameter};
        let setting = |name: &str, options: &str| {
            let text =
                format!("block=B;bytes=0..0;bits=0..7;mask=0xFF;type=ENUM;options={options}");
            parse_parameter(&format!("CCF-B-{name}"), &text).expect("a parameter")
        };
        let layout = [
            setting("TELEPHONE", "0x01=NONE===|0x04=FITTED==="),
            setting("WEIGHT", "0x01=NONE===|0x02=FITTED==="),
        ];
        let blocks = [parse_block_encoding("ccf=B;offset=0;length=1").expect("a block")];
        let fixed = BTreeMap::from([("TELEPHONE".to_string(), 4)]);
        assert_eq!(
            configuration_as_fixed("BCM", &blocks, &layout, "", &fixed),
            [4]
        );
    }

    /// The battery is asked of the car's configuration and of the block that
    /// watches it, and was 90 A·h in the one and 70 in the other on the model
    /// of a Discovery (2027-01-02).
    #[test]
    fn the_battery_is_one_that_every_block_knows() {
        use diagnostic_session::ccf::parse_parameter;
        let layout = [parse_parameter(
            "CCF-B-PARAM_EUCD_CCF_BATTERY",
            "block=B;bytes=0..0;bits=0..7;mask=0xFF;type=ENUM;options=0x00=UNDEF==Undefined=|\
             0x01=H6==H6 70Ah 600 cold cranking ampere=|0x03=T7==T7 80Ah 700 cold cranking ampere=|\
             0x07=H7==H7 80Ah 700 cold cranking ampere=|0x08=H8==H8 90Ah 800 cold cranking ampere=|\
             0x13=AGM==80Ah 800 cold cranking ampere=",
        )
        .expect("a parameter")];
        let body =
            "0..0=AGM 80Ah 700CCA T7 Case|1..1=AGM 70Ah 600CCA H6 Case|21..21=Varta 90Ah 800CCA H8 Case";
        let gateway = "3..3=AGM 80Ah 800CCA H7 Case|10..10=Flooded 80Ah 700CCA T7 Case|15..15=Flooded 90Ah 800CCA H8 Case";
        let parameter = |types: &str| {
            let encoding = format!("bytes=0..0;size=1;states={types}");
            [placed("Battery Type", &encoding, "")]
        };
        let chosen = |lists: &[&str]| {
            let names = |types: &&str| {
                battery_types(&parameter(types))
                    .into_iter()
                    .map(|(_, name)| name)
                    .collect()
            };
            let lists: Vec<Vec<String>> = lists.iter().map(names).collect();
            let (_, value, battery) = Battery::of_the_car(&layout, &lists)?;
            let car = VehicleContextInput::default();
            let held = OrdinaryBattery {
                kind: Some(battery),
                ..ordinary_battery(&car, 1, false)
            };
            let raw = |types: &str| listed_battery_type(&parameter(types), &held);
            Some((value, raw(body), raw(gateway)))
        };
        // The first of two alike; what both know; and the glass mat where it can be.
        assert_eq!(chosen(&[body, ""]), Some((0x03, Some(0), Some(10))));
        assert_eq!(chosen(&[body, gateway]), Some((0x03, Some(0), Some(10))));
        let (value, _, of_the_gateway) = chosen(&[gateway]).expect("a battery");
        assert_eq!((value, of_the_gateway), (0x13, Some(3)));
        // No block speaks of it: it stays as drawn.
        assert_eq!(chosen(&["", ""]), None);
    }

    /// A parameter of a configuration with the options SDD lists for it, each
    /// with the engine its `Type` names, where it names one.
    fn parameter_of(name: &str, options: &[(u64, &str, &str)]) -> CcfParameter {
        CcfParameter {
            block: "B".into(),
            name: name.into(),
            start_byte: 0,
            stop_byte: 0,
            start_bit: 0,
            stop_bit: 7,
            mask: 0xFF,
            kind: "ENUM".into(),
            display: true,
            edit: true,
            scope: String::new(),
            group: String::new(),
            group_title_en: String::new(),
            group_title_ru: String::new(),
            title_en: String::new(),
            title_ru: String::new(),
            options: options
                .iter()
                .map(|(value, name, engine)| diagnostic_session::ccf::CcfOption {
                    value: *value,
                    name: (*name).into(),
                    code: String::new(),
                    text_en: String::new(),
                    text_ru: String::new(),
                    qualifiers: (!engine.is_empty())
                        .then(|| ("Type".to_string(), (*engine).to_string()))
                        .into_iter()
                        .collect(),
                })
                .collect(),
        }
    }

    /// The engine a car's configuration names is the engine the car has: the
    /// model of a Discovery with the 3.0 V6 said 4.2 litres (2027-01-02). Its
    /// fuel and its breath are that engine's too, whatever its number says.
    #[test]
    fn an_ordinary_cars_configuration_names_the_engine_the_car_has() {
        let fuel = [(0, "UNDEF", ""), (1, "PETROL", ""), (2, "DIESEL", "")];
        let breath = [
            (0, "UNDEF", ""),
            (1, "NA", ""),
            (2, "TURBO", ""),
            (3, "SC", ""),
        ];
        let with_litres = parameter_of(
            "PARAM_CCF_ENGINE_TYPE_FAMILY",
            &[
                (0, "UNDEF", ""),
                (8, "AJV8", ""),
                (16, "LIONV6", "V6DIESEL"),
                (24, "COLOGNEV6", "V6NA"),
                (64, "AJ33_42", ""),
                (80, "CLEVELANDV6_30", ""),
                (88, "LIONV6_30", ""),
                (96, "AJ133_50", ""),
                (128, "AJ126_30", ""),
                (248, "ERR", ""),
            ],
        );
        let by_kind = parameter_of(
            "PARAM_CCF_ENGINE_TYPE_FAMILY",
            &[
                (0, "UNDEF", ""),
                (88, "V6DIESEL", ""),
                (120, "GTDI", "GTDI"),
                (128, "V6SC", "V6SC"),
                (136, "200D", ""),
                (144, "200P", ""),
            ],
        );
        let said = |list: &CcfParameter, code: &str, kind: Option<&str>| {
            let layout = [
                list.clone(),
                parameter_of("PARAM_CCF_FUEL_TYPE", &fuel),
                parameter_of("PARAM_CCF_ENGINE_TYPE_ASPIRATION", &breath),
            ];
            let engine = BenchEngine::named(code);
            assert!(engine.is_some(), "{code}");
            // The number keeps its engine, whichever of the car's was chosen.
            let number = "368DT - V8 3.6 Diesel";
            let fixed = fixed_by_the_car(&layout, number, "L319", Some(2014), kind, engine);
            layout.map(|parameter| fixed.get(&parameter.name).copied())
        };
        for (code, kind, engine, fuel, breath) in [
            ("AJ126", "V6SC", 128, 1, 3),
            ("AJ133", "V8NA", 96, 1, 1),
            ("448PN", "V8NA", 8, 1, 1),
            ("428PS", "V8SC", 64, 1, 3),
            ("406PN", "V6NA", 24, 1, 1),
            ("AJ30-XF", "V6NA", 80, 1, 1),
            ("276DT", "V6DIESEL", 16, 2, 2),
            ("306DT", "V6DIESEL", 88, 2, 2),
        ] {
            assert_eq!(
                said(&with_litres, code, Some(kind)),
                [Some(engine), Some(fuel), Some(breath)],
                "{code}"
            );
        }
        for (code, kind, engine, fuel, breath) in [
            ("AJ126", Some("V6SC"), 128, 1, 3),
            ("306DT-HEV", Some("Hybrid"), 88, 2, 2),
            ("204PT", Some("GTDI"), 120, 1, 2),
            ("AJ200P", Some("GTDI"), 144, 1, 2),
            ("AJ200D-MHEV", None, 136, 2, 2),
            // SDD has no name for it, and another engine's is not said.
            ("AJ300D", None, 0, 2, 2),
        ] {
            assert_eq!(
                said(&by_kind, code, kind),
                [Some(engine), Some(fuel), Some(breath)],
                "{code}"
            );
        }
        assert_eq!(BenchEngine::named("SYNTH"), None);
    }

    /// An ordinary car's module carries an assembly of JLR's catalogue, one of
    /// its model year where there is one, with its parts on their identifiers;
    /// one reprogrammed carries a strategy the catalogue does not name.
    #[test]
    fn an_ordinary_cars_module_carries_what_the_catalogue_names() {
        let assembly = |number: &str, strategy: &str| CatalogueAssembly {
            assembly: number.into(),
            as_delivered: Some("F113".into()),
            dated: None,
            parts: vec![
                ("F188".into(), strategy.into(), "Strategy".into()),
                ("F17C".into(), "AB12-34-CA".into(), "Calibration".into()),
            ],
        };
        let known = [
            assembly("9X23-14C184-AA", "9X23-14C184-SA"),
            assembly("CX23-14C184-AB", "CX23-14C184-SB"),
        ];
        let parts = carried_parts(&known, Some(2012), "BCM|X250|2012", false);
        assert_eq!(
            parts.get(&0xF113).map(String::as_str),
            Some("CX23-14C184-AB")
        );
        assert_eq!(
            parts.get(&0xF188).map(String::as_str),
            Some("CX23-14C184-SB")
        );
        assert_eq!(parts.get(&0xF17C).map(String::as_str), Some("AB12-34-CA"));
        let again = carried_parts(&known, Some(2012), "BCM|X250|2012", true);
        assert_eq!(
            again.get(&0xF188).map(String::as_str),
            Some("CX23-14C184-ZZ")
        );
        assert_eq!(again.get(&0xF113), parts.get(&0xF113));
        assert!(carried_parts(&[], Some(2012), "BCM", false).is_empty());
    }

    /// An ordinary car's battery is in good order in scenario 0, flat with a
    /// low battery, and otherwise as its number has it: five cars in eight
    /// well, the others drawing too much, half charged or old.
    #[test]
    fn an_ordinary_car_has_a_battery_of_its_own() {
        let car = VehicleContextInput {
            vehicle_program: "X250".into(),
            model_year: Some(2013),
            powertrain: None,
            variant: None,
            market: None,
            year_breakpoint: Some("MY13".into()),
        };
        let good = ordinary_battery(&car, SCENARIO_HEALTHY, false);
        assert!(
            good.charge >= 74.0 && good.drain_ma <= 26.0 && good.days < 1_590.0,
            "{good:?}"
        );
        assert_eq!(
            ordinary_battery(&car, 7, false),
            ordinary_battery(&car, 7, false)
        );
        assert!(ordinary_battery(&car, 7, true).charge < 40.0);
        let years = 5.0 * 365.25;
        let all: Vec<OrdinaryBattery> = (1..=400)
            .map(|number| ordinary_battery(&car, number, false))
            .collect();
        assert!(all.iter().any(|battery| battery.drain_ma > 30.0));
        assert!(all
            .iter()
            .any(|battery| battery.charge < 70.0 && battery.charge >= 50.0));
        assert!(all.iter().any(|battery| battery.days > years));
        let well = all
            .iter()
            .filter(|battery| {
                battery.charge >= 70.0 && battery.drain_ma <= 30.0 && battery.days < years
            })
            .count();
        assert!((200..=300).contains(&well), "{well} of 400 well");
        // The same of many cars on one number.
        let cars: Vec<OrdinaryBattery> = [
            "X150", "X152", "X250", "X260", "X351", "X760", "L319", "L320", "L322", "L359", "L405",
            "L494", "L538", "L550",
        ]
        .iter()
        .flat_map(|programme| {
            (2010..=2015).map(move |year| VehicleContextInput {
                vehicle_program: (*programme).into(),
                model_year: Some(year),
                powertrain: None,
                variant: None,
                market: None,
                year_breakpoint: Some(format!("MY{}", year % 100)),
            })
        })
        .map(|car| ordinary_battery(&car, 1, false))
        .collect();
        let well = cars
            .iter()
            .filter(|battery| {
                battery.charge >= 70.0 && battery.drain_ma <= 30.0 && battery.days < years
            })
            .count();
        assert!(
            (40..=65).contains(&well),
            "{well} of {} cars well",
            cars.len()
        );
        // What the monitor answers is that battery.
        let charge = [placed("State of charge", "size=1;mask=0xff;scale=1", "pct")];
        let bytes = synthetic_battery(0x4028, &charge, 1, false, Some(&good)).unwrap();
        assert!((number(&charge, &bytes) - good.charge).abs() < 1e-9);
        // A type JLR's list names, of 70 A·h or more, and a relay box with nothing found.
        let kind = [placed(
            "Battery Type",
            "bytes=0..0;mask=all;scale=1;offset=0;offset_first=true;states=0..0=Flooded 43Ah 390CCA|1..1=AGM 70Ah 760CCA|2..2=AGM 80Ah 800CCA",
            "",
        )];
        let bytes = synthetic_battery(0x4058, &kind, 1, false, Some(&good)).unwrap();
        let named = decode_parameters(&kind, &bytes)[0].state.clone().unwrap();
        assert!(named.starts_with("AGM "), "{named}");
        assert_eq!(
            synthetic_battery(0x41F6, &[], 2, false, Some(&good)),
            Some(vec![0, 0])
        );
    }

    /// The same battery whatever the layout: the quiescent current starts at
    /// -250 mA in one car's document and at -1000 mA in another's, and both
    /// benches read 23 mA; bytes nothing describes carry the number itself
    /// (2026-12-15).
    #[test]
    fn the_bench_battery_reads_the_same_through_any_layout() {
        let read = |identifier: u16, size: usize, encoding: &str| {
            let parameter = [placed("Battery value", encoding, "")];
            let bytes = synthetic_battery(identifier, &parameter, size, false, None).unwrap();
            assert_eq!(bytes.len(), size);
            number(&parameter, &bytes)
        };
        for offset in ["-250", "-1000"] {
            let encoding =
                format!("size=2;mask=0xffff;scale=0.5;offset={offset};offset_first=false");
            assert_eq!(read(0x4025, 2, &encoding), 23.0, "{offset}");
        }
        // The offset before the step, as the formatting documents write it.
        let amperes = read(
            0x4090,
            2,
            "bytes=0..1;size=2;mask=0xffff;scale=0.0625;offset=-8192;offset_first=true",
        );
        assert_eq!(amperes, -1.5);
        // A step of one ampere cannot say a half.
        let amperes = read(
            0x402B,
            1,
            "size=1;mask=0xff;scale=1;offset=-127;offset_first=false",
        );
        assert!((-2.0..=-1.0).contains(&amperes), "{amperes} A");
        assert_eq!(
            synthetic_battery(0x4027, &[], 2, false, None),
            Some(vec![0x05, 0x07]),
            "1287 in two bytes"
        );
        assert_eq!(synthetic_battery(0x1945, &[], 2, false, None), None);
    }

    /// A scenario ending in nine puts the battery in SDD's low band: 104
    /// counts is 11.2 V, under the 11.6 V edge (`ADR-0030`, 2026-09-19).
    #[test]
    fn a_scenario_ending_in_nine_has_a_low_battery() {
        let voltage = [placed(
            "Vehicle battery voltage",
            "size=1;mask=0xff;converter=CVT_N_VOLT_OFF_6_RES_0PT05;scale=0.05;offset=120;offset_first=true",
            "V",
        )];
        let volts = number(
            &voltage,
            &synthetic_battery(0x402A, &voltage, 1, true, None).unwrap(),
        );
        assert!((volts - 11.2).abs() < 1e-9, "{volts} V");
        assert!(low_battery_scenario(9));
        assert!(low_battery_scenario(19));
        assert!(!low_battery_scenario(0));
        assert!(!low_battery_scenario(1));
        assert!(!low_battery_scenario(10));
    }

    /// The same scenario puts the whole rail in the low band, not the
    /// battery monitor alone (`ADR-0030`, 2026-09-19, later): the control
    /// module's voltage over the legislated read and a module's supply on a
    /// live read both say 11.2 V, so the interface's freshest-of-three has
    /// the same answer whichever read it stands on; a sensor channel, fed
    /// from a regulated 5 V, keeps its band, and every other PID its value.
    #[test]
    fn a_low_battery_is_on_every_rail_the_bench_answers() {
        assert_eq!(
            obd_current_data(0x42, false),
            Some(vec![0x36, 0xB0]),
            "14.0 V"
        );
        assert_eq!(
            obd_current_data(0x42, true),
            Some(vec![0x2B, 0xC0]),
            "11.2 V"
        );
        assert_eq!(obd_current_data(0x0C, true), obd_current_data(0x0C, false));
        let supply = [placed(
            "Control module voltage",
            "bytes=0..3;size=4;mask=all;scale=0.001;offset=0;offset_first=true",
            "V",
        )];
        for tick in [1, 17, 40, 63] {
            let volts = number(
                &supply,
                &synthetic_reading("PCM", &supply, 4, tick, true, None).unwrap(),
            );
            assert!((volts - 11.2).abs() < 1e-6, "tick {tick}: {volts} V");
        }
        let channel = [placed(
            "Air conditioning high pressure sensor voltage",
            "bytes=0..1;size=2;mask=0xffff;converter=X;scale=0.0048828125;offset=0;offset_first=true",
            "V",
        )];
        let volts = number(
            &channel,
            &synthetic_reading("PCM", &channel, 2, 5, true, None).unwrap(),
        );
        assert!((0.5..=4.5).contains(&volts), "{volts} V");
    }

    #[test]
    fn identifiers_and_routes_parse_as_the_survey_writes_them() {
        assert_eq!(parse_id("0x7E0"), Some(0x7E0));
        assert_eq!(parse_id("0x18DAF110"), Some(0x18DA_F110));
        assert_eq!(parse_route("ms-can"), Some(BenchRoute::MsCan));
        assert_eq!(parse_route("sub-most"), None);
    }
}
