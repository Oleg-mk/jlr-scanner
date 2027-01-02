//! F10 session state for the shell: the loaded data library and the survey.
//!
//! Thin by design. Everything it does lives in `diagnostic-session`, which is
//! tested without Tauri; this file only holds the state between commands.

use crate::misfire_service::responder_of;
use app_contracts::{
    AdBlueRequest, AlarmMemoryRequest, CauseList, CauseRequest, ComplaintChoice,
    ConfiguredModuleRoutines, ConfiguredRoutines, CrashRecordRequest, FaultCausesList,
    FaultCausesRequest, GearboxRequest, LibrarySnapshot, LiveLists, LiveListsRequest,
    ServiceProcedureList, StopStartRequest, TerrainModesRequest, TimingChainRequest,
    VehicleCatalogueSnapshot, VehicleContextInput, VehicleSurveySnapshot, VinDecodeSnapshot,
};
use diagnostic_session::adblue::AdBlueOffer;
use diagnostic_session::alarm_memory::AlarmMemoryOffer;
use diagnostic_session::crash_record::CrashRecordOffer;
use diagnostic_session::fuel_trim::FuelTrimOffer;
use diagnostic_session::gearbox::GearboxOffer;
use diagnostic_session::gears::CarGears;
use diagnostic_session::misfire::CylinderOffer;
use diagnostic_session::stop_start::CheckOffer;
use diagnostic_session::terrain_modes::TerrainModesOffer;
use diagnostic_session::timing_chain::TimingChainOffer;
use diagnostic_session::{has_battery_sensor, KnowledgeLibrary};
use std::collections::BTreeMap;
use std::ops::Deref;
use std::path::Path;
use std::sync::{Arc, OnceLock};

/// A survey and, once the session's file has asked for it, its JSON: the file
/// is written again and again while a check runs, and the survey in it, a
/// third of it, stays what it was.
pub struct KeptSurvey {
    survey: VehicleSurveySnapshot,
    json: OnceLock<Arc<str>>,
    /// The configuration it was settled with.
    configuration: Option<BTreeMap<String, String>>,
}

impl KeptSurvey {
    pub fn json(&self) -> Result<Arc<str>, String> {
        if let Some(json) = self.json.get() {
            return Ok(Arc::clone(json));
        }
        let json = serde_json::to_string(&self.survey).map_err(|error| error.to_string())?;
        Ok(Arc::clone(self.json.get_or_init(|| json.into())))
    }
}

impl Deref for KeptSurvey {
    type Target = VehicleSurveySnapshot;

    fn deref(&self) -> &VehicleSurveySnapshot {
        &self.survey
    }
}

/// The configuration read out of the car of this session: the option each
/// parameter holds, by SDD's names (ADR-0036, amendment of 2026-12-19, the
/// second). It is the car's and not a description's: stating another engine
/// leaves it as it is, another programme is another car.
struct ReadConfiguration {
    programme: String,
    options: BTreeMap<String, String>,
    /// The link to the car it was read on (ADR-0036, amended 2026-12-22):
    /// another car of the same programme is not taken for this one.
    link: u64,
}

pub struct SessionService {
    library: KnowledgeLibrary,
    last_survey: Option<Arc<KeptSurvey>>,
    last_context: Option<VehicleContextInput>,
    configuration: Option<ReadConfiguration>,
    /// What the digital model on the link is equipped with. Nobody has read
    /// it: it is what a read of it will say.
    model: Option<ReadConfiguration>,
}

impl SessionService {
    pub fn new() -> Self {
        Self::with_library(KnowledgeLibrary::built_in())
    }

    /// A session over a given library; the application starts with the
    /// built-in one, tests with whatever they build.
    pub fn with_library(library: KnowledgeLibrary) -> Self {
        Self {
            library,
            last_survey: None,
            last_context: None,
            configuration: None,
            model: None,
        }
    }

    /// The vehicle the last survey described, for whoever must follow it —
    /// the bench, which answers for that vehicle (ADR-0020).
    pub fn last_context(&self) -> Option<VehicleContextInput> {
        self.last_context.clone()
    }

    pub fn library(&self) -> &KnowledgeLibrary {
        &self.library
    }

    /// The library, with the described car's programme read in first: a
    /// library file is read by the car (`ADR-0048`), so whatever is asked
    /// about a car goes through here. A folder's library has it all already.
    pub fn library_for(&mut self, context: &VehicleContextInput) -> &KnowledgeLibrary {
        self.library.ensure_programme(&context.vehicle_program);
        &self.library
    }

    /// The library with another car's programme beside that of the car in
    /// hand: a session kept of it is being looked at. Of a third car nothing
    /// stays, however many are looked at, and the next car described leaves
    /// its own part alone (the owner, 2026-12-21, «Так, лише поточне»).
    pub fn library_beside(&mut self, other: &VehicleContextInput) -> &KnowledgeLibrary {
        let mut programmes = vec![other.vehicle_program.as_str()];
        programmes.extend(
            self.last_context
                .iter()
                .map(|one| one.vehicle_program.as_str()),
        );
        self.library.keep_only_programmes(&programmes);
        &self.library
    }

    pub fn library_snapshot(&self) -> LibrarySnapshot {
        self.library.snapshot().clone()
    }

    pub fn catalogue(&self) -> VehicleCatalogueSnapshot {
        self.library.catalogue().clone()
    }

    /// The VIN decoded; when the tables name the programme and its part of a
    /// library file was not read yet, it is read and the VIN decoded again, so
    /// that what is said of the engine comes from the car's own data.
    pub fn decode_vin(&mut self, vin: &str) -> VinDecodeSnapshot {
        let decoded = self.library.decode_vin(vin);
        match decoded.program.as_deref() {
            Some(programme) if self.library.ensure_programme(programme) => {
                self.library.decode_vin(vin)
            }
            _ => decoded,
        }
    }

    /// The car a number belongs to, with its own data read in for it: what
    /// the tables say of the number, and the car as the survey takes it.
    pub fn car_of(&mut self, vin: &str) -> (VinDecodeSnapshot, Option<VehicleContextInput>) {
        let decoded = self.decode_vin(vin);
        let car = self.library.car_of(&decoded);
        (decoded, car)
    }

    /// Replace the library with the built-in manifests plus those of what was
    /// chosen: the archive a library is sent in, its own file, or its folder.
    /// One that cannot be read yields a `Failed` snapshot that says so; the
    /// previous library is not kept, because a stale library shown as current
    /// would be a lie.
    pub fn load_directory(&mut self, directory: &str) -> LibrarySnapshot {
        // The previous library goes before the next is read, not after: held
        // through the load, it doubled the peak on a reload (ADR-0040), which
        // a 32-bit machine cannot afford. Nothing of it is wanted anyway.
        self.library = KnowledgeLibrary::built_in();
        self.last_survey = None;
        self.last_context = None;
        self.configuration = None;
        self.model = None;
        // The application's loader: nothing loads but under a valid, signed,
        // unexpired issue stamp (ADR-0019).
        // Quotation marks come with a path copied in the file manager.
        let chosen = directory.trim().trim_matches('"');
        self.library = KnowledgeLibrary::load_issued_directory(Path::new(chosen));
        // A survey answered by the previous library must not outlive it.
        self.last_survey = None;
        self.last_context = None;
        self.library_snapshot()
    }

    /// The survey of the car described, its routines settled with the
    /// configuration read out of it in this session, if one was. The one that
    /// is kept is the answer where the car, its configuration and the data are
    /// those it was made of: a check asks for it at every one of its parts.
    pub fn survey(&mut self, context: &VehicleContextInput) -> VehicleSurveySnapshot {
        // The car described is the car in hand: only its part of a library
        // file stays in (the owner, 2026-12-21).
        let is_read_anew = self.library.keep_only_programme(&context.vehicle_program);
        let configuration = self.configuration_of(context);
        let kept = self.last_survey.as_ref().filter(|kept| {
            !is_read_anew
                && self.last_context.as_ref() == Some(context)
                && kept.configuration.as_ref() == configuration
        });
        if let Some(kept) = kept {
            return kept.survey.clone();
        }
        let configuration = configuration.cloned();
        let survey = self
            .library
            .survey_configured(context, configuration.as_ref());
        self.last_survey = Some(Arc::new(KeptSurvey {
            survey: survey.clone(),
            json: OnceLock::new(),
            configuration,
        }));
        self.last_context = Some(context.clone());
        survey
    }

    /// The configuration read in this session out of the car described.
    fn configuration_of(&self, context: &VehicleContextInput) -> Option<&BTreeMap<String, String>> {
        self.configuration
            .as_ref()
            .filter(|read| read.programme == context.vehicle_program.trim())
            .map(|read| &read.options)
    }

    /// What the car described is equipped with, for the checks it is offered:
    /// its configuration where that was read, and of the digital model what a
    /// read of it will say. Any other may have whatever its year may: what is
    /// not known closes nothing.
    fn equipment_of(&self, context: &VehicleContextInput) -> Option<&BTreeMap<String, String>> {
        let its = |model: &&ReadConfiguration| model.programme == context.vehicle_program.trim();
        self.configuration_of(context)
            .or_else(|| self.model.as_ref().filter(its).map(|model| &model.options))
    }

    /// The digital model of the car described last stands on this link,
    /// equipped so.
    pub fn model_is_equipped(&mut self, options: Option<BTreeMap<String, String>>, link: u64) {
        let programme = self.last_context.as_ref();
        let programme = programme.map(|context| context.vehicle_program.trim().to_string());
        self.model = options
            .zip(programme)
            .map(|(options, programme)| ReadConfiguration {
                programme,
                options,
                link,
            });
    }

    /// SDD's service procedures for the car described, to be read
    /// (ADR-0051), told apart by its configuration where that was read.
    pub fn service_procedures(&mut self, context: &VehicleContextInput) -> ServiceProcedureList {
        self.library.ensure_programme(&context.vehicle_program);
        self.library
            .service_procedures(context, self.configuration_of(context))
    }

    /// What the driver may complain of on this car, and what SDD has a word
    /// on (ADR-0053).
    pub fn complaints(&mut self, request: &CauseRequest) -> ComplaintChoice {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        self.library
            .complaints(request, self.configuration_of(&request.context))
    }

    /// What to look at first because of the complaints chosen and the codes
    /// the car has (ADR-0053).
    pub fn causes(&mut self, request: &CauseRequest) -> CauseList {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        self.library
            .causes(request, self.configuration_of(&request.context))
    }

    /// What may be wrong where the car keeps these codes (ADR-0054).
    pub fn fault_causes(&mut self, request: &FaultCausesRequest) -> FaultCausesList {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        self.library.fault_causes(request)
    }

    /// What is drawn live of the car's modules, and what of it goes with each
    /// of their fault codes (ADR-0061).
    pub fn live_lists(&mut self, request: &LiveListsRequest) -> LiveLists {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        self.library.live_lists(request)
    }

    /// How the cylinders of the car described stand (ADR-0056). An engine is
    /// asked for them only where it hears the standard's request.
    pub fn cylinders(&mut self, context: &VehicleContextInput) -> CylinderOffer {
        self.library.ensure_programme(&context.vehicle_program);
        match self.library.cylinders(context) {
            CylinderOffer::AskTheEngine(its) if responder_of(&its).is_none() => {
                CylinderOffer::NoCheck
            }
            offer => offer,
        }
    }

    /// SDD's check of the stop-start system for the car described (ADR-0055).
    pub fn stop_start(&mut self, request: &StopStartRequest) -> CheckOffer {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        self.library
            .stop_start(request, self.equipment_of(&request.context))
    }

    /// SDD's check of the mixture the engine described burns (ADR-0058).
    pub fn fuel_trim(&mut self, context: &VehicleContextInput) -> FuelTrimOffer {
        self.library.ensure_programme(&context.vehicle_program);
        self.library.fuel_trim(context)
    }

    /// SDD's check of the timing chain of the engine described (ADR-0067).
    pub fn timing_chain(&mut self, request: &TimingChainRequest) -> TimingChainOffer {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        let configuration = self.equipment_of(&request.context);
        self.library
            .timing_chain(&request.context, request.vin.as_deref(), configuration)
    }

    /// SDD's two checks of the fluid the exhaust of the car described is
    /// cleaned with (ADR-0059).
    pub fn adblue(&mut self, request: &AdBlueRequest) -> AdBlueOffer {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        let configuration = self.equipment_of(&request.context);
        self.library
            .adblue(&request.context, request.vin.as_deref(), configuration)
    }

    /// What the airbags' module of the car described remembers of a crash
    /// (ADR-0060).
    pub fn crash_record(&mut self, request: &CrashRecordRequest) -> CrashRecordOffer {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        let configuration = self.equipment_of(&request.context);
        self.library
            .crash_record(&request.context, request.vin.as_deref(), configuration)
    }

    /// What the body's module of the car described remembers of the alarm
    /// (ADR-0065).
    pub fn alarm_memory(&mut self, request: &AlarmMemoryRequest) -> AlarmMemoryOffer {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        let configuration = self.equipment_of(&request.context);
        self.library
            .alarm_memory(&request.context, request.vin.as_deref(), configuration)
    }

    /// Which module of the car described counts how far it was driven in each of
    /// its modes for rough ground (ADR-0068).
    pub fn terrain_modes(&mut self, request: &TerrainModesRequest) -> TerrainModesOffer {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        let configuration = self.equipment_of(&request.context);
        self.library
            .terrain_modes(&request.context, request.vin.as_deref(), configuration)
    }

    /// What SDD checks of the automatic gearbox of the car described
    /// (ADR-0057).
    pub fn gearbox(&mut self, request: &GearboxRequest) -> GearboxOffer {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        self.library.gearbox(
            &request.context,
            request.vin.as_deref(),
            self.equipment_of(&request.context),
        )
    }

    /// And whether it checks that every gear of it engages and holds.
    pub fn gears(&mut self, request: &GearboxRequest) -> Option<CarGears> {
        self.library
            .ensure_programme(&request.context.vehicle_program);
        self.library.gears(
            &request.context,
            request.vin.as_deref(),
            self.equipment_of(&request.context),
        )
    }

    /// The configuration was read out of the car `context` describes. It is
    /// kept for every survey of that car from here on, and the survey this
    /// session holds is made again with it: what the configuration changed
    /// in the routines of each module is returned, for the screen that
    /// shows the survey it already has. `None` where no survey of that car
    /// was made yet; the next one will have the configuration in it.
    pub fn settle_by_configuration(
        &mut self,
        context: &VehicleContextInput,
        options: BTreeMap<String, String>,
        link: u64,
    ) -> Option<ConfiguredRoutines> {
        let programme = context.vehicle_program.trim().to_string();
        self.configuration = Some(ReadConfiguration {
            programme: programme.clone(),
            options,
            link,
        });
        let surveyed = self
            .last_context
            .clone()
            .filter(|last| last.vehicle_program.trim() == programme)?;
        let before = self.last_survey.clone()?;
        let after = self.survey(&surveyed);
        let modules = after
            .modules
            .into_iter()
            .filter(|module| {
                !before.modules.iter().any(|old| {
                    old.ecu_family == module.ecu_family
                        && old.self_tests == module.self_tests
                        && old.accepted_operations == module.accepted_operations
                })
            })
            .map(|module| ConfiguredModuleRoutines {
                ecu_family: module.ecu_family,
                self_tests: module.self_tests,
                accepted_operations: module.accepted_operations,
            })
            .collect();
        Some(ConfiguredRoutines {
            context: surveyed,
            modules,
        })
    }

    /// The configuration read of a car stands while the cable is on that car
    /// (ADR-0036, amended 2026-12-22): read on another link, it is forgotten,
    /// and the next check reads the car in hand. Describing the same car again
    /// on the same link keeps it, as the rule of 2026-12-19 wants.
    pub fn forget_configuration_unless_on(&mut self, link: u64) {
        for held in [&mut self.configuration, &mut self.model] {
            if held.as_ref().is_some_and(|one| one.link != link) {
                *held = None;
            }
        }
    }

    /// Whether the car described has the sensor its battery monitor measures
    /// with, as the configuration read out of it says (ADR-0030, amended
    /// 2026-12-26).
    pub fn battery_sensor(&self, context: &VehicleContextInput) -> Option<bool> {
        let read = self.configuration.as_ref()?;
        if read.programme != context.vehicle_program.trim() {
            return None;
        }
        has_battery_sensor(&read.options)
    }

    /// Whether a configuration read of the car is held.
    #[cfg(test)]
    pub fn holds_configuration(&self) -> bool {
        self.configuration.is_some()
    }

    /// Forget the survey of a session that ended; the library stays.
    pub fn clear_session(&mut self) {
        self.last_survey = None;
        self.last_context = None;
        self.configuration = None;
    }

    /// The survey the session report bundles: the last one answered by the
    /// current library.
    pub fn last_survey(&self) -> Option<Arc<KeptSurvey>> {
        self.last_survey.clone()
    }
}

impl Default for SessionService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_contracts::LibraryState;

    fn documented_directory() -> String {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/knowledge/documented"
        )
        .to_string()
    }

    #[test]
    fn starts_with_built_in_data_and_refuses_an_unstamped_directory() {
        let mut service = SessionService::new();
        let initial = service.library_snapshot();
        assert_eq!(initial.state, LibraryState::NotLoaded);
        assert_eq!(initial.sources, 10);

        // The documented fixture directory carries no issue stamp, so the
        // application refuses it (ADR-0019) and keeps its built-in data.
        let loaded = service.load_directory(&documented_directory());
        assert_eq!(loaded.state, LibraryState::Failed);
        assert_eq!(
            loaded.issue.as_ref().map(|issue| issue.integrity),
            Some(app_contracts::LibraryIssueIntegrity::NoStamp)
        );
        assert!(loaded.message.contains("no issue stamp"));
        assert_eq!(loaded.sources, 10);
        assert!(loaded.directory.is_some());
    }

    #[test]
    fn a_missing_directory_is_a_failed_library_not_a_silent_empty_one() {
        let mut service = SessionService::new();
        let snapshot = service.load_directory("/definitely/not/a/directory");
        assert_eq!(snapshot.state, LibraryState::Failed);
        assert_eq!(snapshot.message, diagnostic_session::archive::NOTHING_THERE);
        // Built-in data survives so the adapter bindings are still known.
        assert_eq!(snapshot.sources, 10);
    }

    /// What is wrong with a file chosen as the library is said by the window
    /// in its own language, by the sentence itself: one changed here and not
    /// there would go back to English without a word.
    #[test]
    fn the_window_says_in_its_languages_why_no_library_was_read() {
        use diagnostic_session::archive;
        let words = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../apps/scanner/frontend/src/i18n.ts"
        ))
        .expect("the window's words");
        for sentence in [
            diagnostic_session::NO_LIBRARY_YET,
            archive::NOTHING_THERE,
            archive::NO_LIBRARY_IN_FOLDER,
            archive::NO_LIBRARY_IN_ARCHIVE,
            archive::OLDER_LIBRARY,
            archive::TWO_LIBRARIES,
            archive::UNDER_A_PASSWORD,
            archive::DAMAGED_ARCHIVE,
            archive::NOT_A_LIBRARY,
        ] {
            let key = format!("\"{sentence}\":");
            assert_eq!(words.matches(&key).count(), 2, "{sentence}");
        }
    }

    /// A check surveyed its car five times over, with nothing changed in
    /// between, and each time the car waited for it (2027-01-01).
    #[test]
    fn a_car_is_surveyed_again_only_where_something_of_it_has_changed() {
        let mut service = SessionService::new();
        let car = VehicleContextInput {
            vehicle_program: "X250".into(),
            model_year: Some(2009),
            powertrain: None,
            variant: None,
            market: None,
            year_breakpoint: None,
        };
        let surveyed = |service: &mut SessionService, car: &VehicleContextInput| {
            let told = service.survey(car);
            let kept = service.last_survey().expect("the survey is kept");
            assert_eq!(told.context, *car);
            assert_eq!(told.modules.len(), kept.modules.len());
            kept
        };
        let first = surveyed(&mut service, &car);
        assert!(Arc::ptr_eq(&first, &surveyed(&mut service, &car)));

        // Its configuration is read, and then is no more this car's.
        let options = BTreeMap::from([("ENGINE".to_string(), "V8".to_string())]);
        service.settle_by_configuration(&car, options, 1);
        let settled = surveyed(&mut service, &car);
        assert!(!Arc::ptr_eq(&first, &settled));
        assert!(Arc::ptr_eq(&settled, &surveyed(&mut service, &car)));
        service.forget_configuration_unless_on(2);
        let unsettled = surveyed(&mut service, &car);
        assert!(!Arc::ptr_eq(&settled, &unsettled));

        // Another engine is stated, and another library is in.
        let other = VehicleContextInput {
            powertrain: Some("V8SC".into()),
            ..car.clone()
        };
        surveyed(&mut service, &other);
        let back = surveyed(&mut service, &car);
        assert!(!Arc::ptr_eq(&unsettled, &back));
        service.load_directory("/definitely/not/a/directory");
        assert!(!Arc::ptr_eq(&back, &surveyed(&mut service, &car)));
    }

    #[test]
    fn a_survey_without_vehicle_data_names_the_gap() {
        let mut service = SessionService::new();
        let survey = service.survey(&VehicleContextInput {
            vehicle_program: "X250".into(),
            model_year: Some(2010),
            ..VehicleContextInput::default()
        });
        assert!(survey.modules.is_empty());
        assert!(survey.message.contains("No modules are known"));
    }
}
