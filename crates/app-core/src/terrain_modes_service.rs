//! How far the car was driven in each of its modes for rough ground, asked of
//! the module that counts it (`ADR-0068`).
//!
//! Its fault codes, which are wanted beside the numbers; then the distance of
//! every mode, the road's first; then the times. Without one of the distances
//! the sum of the rest says nothing, and there the run ends: a car that has no
//! such module is not waited for a dozen times. A time nobody brings ends the
//! times. What an answer says is told by the rules of
//! `diagnostic_session::terrain_modes`.
//!
//! The shape is that of the other runs: this owns the plan and what was
//! brought, the core's loop asks for one step at a time.

use crate::module_read_service::ModuleReadService;
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use crate::stop_start_service::prepare;
use app_contracts::{
    AdapterInfo, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage,
    ModuleReadKind, ModuleReadReport, ModuleReadRequest, TerrainMode, TerrainModeDriven,
    TerrainModes, TerrainModesRead, TerrainModesRequest, TerrainModesSnapshot, TerrainModesState,
    VehicleContextInput,
};
use diagnostic_session::terrain_modes::{
    distance, mode, seconds_in_one, time, CarTerrainModes, Counted,
};
use diagnostic_session::KnowledgeLibrary;
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, NegativeResponseCode, PreparedUdsTransaction, UdsReadOutcome,
};

pub const TERRAIN_MODES_SCHEMA: &str = "prowlone.terrain-modes";
pub const TERRAIN_MODES_OPERATION: &str = "TERRAIN_MODES";
pub const TERRAIN_MODES_SAFETY_CLASS: &str = "READ_ONLY";
pub const TERRAIN_MODES_TIMEOUT: Duration = Duration::from_secs(2);

/// What brought no answer is asked for once more.
const TRIES: u32 = 2;

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

/// One request the run owes.
pub struct TerrainModesDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
}

/// What a request is for; a mode by its place.
#[derive(Clone, Copy)]
enum Owed {
    Codes,
    Distance(usize),
    Time(usize),
}

struct Entry {
    owed: Owed,
    route_validation: String,
    transaction: PreparedUdsTransaction,
    tries: u32,
    is_done: bool,
}

struct Mode {
    mode: TerrainMode,
    /// What came of asking for its distance: a mode this car has not is
    /// refused.
    came: TerrainModesRead,
    km: Option<u32>,
    /// In what the module counts it in.
    time: Option<u32>,
}

struct Run {
    id: u64,
    state: TerrainModesState,
    started_unix_ms: u64,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    its: CarTerrainModes,
    entries: Vec<Entry>,
    /// The road first.
    modes: Vec<Mode>,
    faults: Option<u32>,
    reads: Vec<ModuleReadReport>,
    synthetic: bool,
}

#[derive(Default)]
pub struct TerrainModesService {
    run: Option<Run>,
    last_report: Option<Value>,
    refusal: Option<DiagnosticError>,
}

impl TerrainModesService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> TerrainModesSnapshot {
        let Some(run) = &self.run else {
            return idle_with(self.refusal.clone());
        };
        TerrainModesSnapshot {
            state: run.state,
            told: run.told(),
            route_validation: run.route_validation(&run.entries[0]).into(),
            error: None,
            report_available: self.last_report.is_some(),
        }
    }

    /// Nothing is asked, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> TerrainModesSnapshot {
        self.run = None;
        self.last_report = None;
        self.refusal = Some(error);
        self.snapshot()
    }

    /// This car's module has said that it gives no such numbers.
    pub fn has_said_none(&self, context: &VehicleContextInput) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.context == *context && run.read() == TerrainModesRead::Refused)
    }

    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        request: &TerrainModesRequest,
        its: CarTerrainModes,
    ) -> TerrainModesSnapshot {
        match Run::plan(library, adapter, request, its) {
            Ok(run) => {
                self.refusal = None;
                self.last_report = None;
                self.run = Some(run);
                self.snapshot()
            }
            Err(error) => self.refuse(error),
        }
    }

    fn running(&mut self) -> Option<&mut Run> {
        self.run
            .as_mut()
            .filter(|run| run.state == TerrainModesState::Running)
    }

    /// The next request, and the end of the run where it owes none.
    pub fn next_due(&mut self) -> Option<Box<TerrainModesDue>> {
        let run = self.running()?;
        let Some(index) = run.entries.iter().position(|entry| !entry.is_done) else {
            self.finish();
            return None;
        };
        let entry = &mut run.entries[index];
        entry.tries += 1;
        Some(Box::new(TerrainModesDue {
            index,
            ecu_family: run.its.ecu_family.clone(),
            transaction: entry.transaction.clone(),
        }))
    }

    /// What one request brought, or that it brought nothing.
    pub fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
        synthetic: bool,
    ) {
        if let Some(run) = self.running() {
            run.synthetic |= synthetic;
            run.record(index, result, trace.as_ref());
        }
    }

    /// The run is over; what was not read by now was not answered.
    pub fn finish(&mut self) {
        if let Some(run) = self.running() {
            run.state = TerrainModesState::Finished;
            for mode in &mut run.modes {
                if mode.came == TerrainModesRead::Waiting {
                    mode.came = TerrainModesRead::NoAnswer;
                }
            }
            let report = (!run.reads.is_empty()).then(|| run.report());
            self.last_report = report;
        }
    }

    /// Handed to the session bundle once.
    pub fn take_report_json(&mut self) -> Option<(String, bool)> {
        let report = self.last_report.take()?;
        let synthetic = self.run.as_ref().is_some_and(|run| run.synthetic);
        serde_json::to_string_pretty(&report)
            .ok()
            .map(|json| (json, synthetic))
    }
}

impl Run {
    fn plan(
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        request: &TerrainModesRequest,
        its: CarTerrainModes,
    ) -> Result<Self, DiagnosticError> {
        let context = &request.context;
        let codes = ModuleReadRequest {
            context: context.clone(),
            ecu_family: its.ecu_family.clone(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
        };
        let codes = ModuleReadService::prepare(library, &codes)?;
        let entry = |owed, transaction, route_validation| Entry {
            owed,
            route_validation,
            transaction,
            tries: 0,
            is_done: false,
        };
        let mut entries = vec![entry(
            Owed::Codes,
            codes.transaction,
            codes.route_validation,
        )];
        let asked = its.parts.modes.iter().enumerate();
        let distances = asked.clone();
        let distances = distances.map(|(at, one)| (Owed::Distance(at), one.distance));
        let times = asked.map(|(at, one)| (Owed::Time(at), one.time));
        for (owed, identifier) in distances.chain(times) {
            let (transaction, route) = prepare(library, context, &its.ecu_family, identifier)?;
            entries.push(entry(owed, transaction, route));
        }
        Ok(Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: TerrainModesState::Running,
            started_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64),
            context: context.clone(),
            adapter: adapter.cloned(),
            entries,
            modes: its
                .parts
                .modes
                .iter()
                .map(|one| Mode {
                    mode: mode(one.mode),
                    came: TerrainModesRead::Waiting,
                    km: None,
                    time: None,
                })
                .collect(),
            faults: None,
            reads: Vec::new(),
            synthetic: false,
            its,
        })
    }

    fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
    ) {
        let entry = &self.entries[index];
        let identity = ReadIdentity {
            context: &self.context,
            ecu_family: &self.its.ecu_family,
            operation: TERRAIN_MODES_OPERATION,
            route_validation: self.route_validation(entry),
            adapter: self.adapter.as_ref(),
        };
        let outcome = match &result {
            Ok(raw) => ReadOutcome::Answered(raw),
            Err(error) => ReadOutcome::Failed(error),
        };
        let read = read_record(identity, &entry.transaction, outcome, None, trace);
        self.reads.push(read);
        let brought = result
            .ok()
            .and_then(|raw| decode_response(&entry.transaction, &raw.raw_diagnostic_response).ok())
            .flatten();
        let entry = &mut self.entries[index];
        entry.is_done = brought.is_some() || entry.tries >= TRIES;
        if !entry.is_done {
            return;
        }
        let goes_on = match entry.owed {
            Owed::Codes => {
                if let Some(UdsReadOutcome::DtcReport(report)) = brought {
                    self.faults = Some(report.records.len() as u32);
                }
                true
            }
            Owed::Distance(at) => self.take_distance(at, brought),
            Owed::Time(at) => {
                let goes_on = brought.is_some();
                self.take_time(at, brought);
                goes_on
            }
        };
        if !goes_on {
            self.entries
                .iter_mut()
                .for_each(|entry| entry.is_done = true);
        }
    }

    /// Whether anything more is worth asking for.
    fn take_distance(&mut self, at: usize, brought: Option<UdsReadOutcome>) -> bool {
        let (came, km) = match brought {
            Some(UdsReadOutcome::DataByIdentifier { data, .. }) => {
                match distance(&self.its.parts, &data) {
                    Counted::So(km) => (TerrainModesRead::Read, Some(km)),
                    Counted::Nothing => (TerrainModesRead::Refused, None),
                    Counted::Unclear => (TerrainModesRead::NotUnderstood, None),
                }
            }
            Some(UdsReadOutcome::Negative(refusal)) => match refusal.code {
                NegativeResponseCode::ConditionsNotCorrect
                | NegativeResponseCode::BusyRepeatRequest => (TerrainModesRead::NotNow, None),
                _ => (TerrainModesRead::Refused, None),
            },
            _ => (TerrainModesRead::NoAnswer, None),
        };
        let mode = &mut self.modes[at];
        (mode.came, mode.km) = (came, km);
        if came != TerrainModesRead::Refused {
            return came == TerrainModesRead::Read;
        }
        // The time of a mode this car has not is not asked for.
        for entry in &mut self.entries {
            entry.is_done |= matches!(entry.owed, Owed::Time(of) if of == at);
        }
        at > 0
    }

    fn take_time(&mut self, at: usize, brought: Option<UdsReadOutcome>) {
        let Some(UdsReadOutcome::DataByIdentifier { data, .. }) = brought else {
            return;
        };
        if let Counted::So(time) = time(&self.its.parts, &data) {
            self.modes[at].time = Some(time);
        }
    }

    /// The first of the distances that was not told, and is not that of a mode
    /// this car has not.
    fn read(&self) -> TerrainModesRead {
        let mut came = self.modes.iter().map(|one| one.came);
        let has_told = |came: &TerrainModesRead| *came == TerrainModesRead::Read;
        let road = came.next().unwrap_or(TerrainModesRead::Refused);
        if !has_told(&road) {
            return road;
        }
        came.find(|came| !has_told(came) && *came != TerrainModesRead::Refused)
            .unwrap_or(TerrainModesRead::Read)
    }

    /// What one of the module's times is in, by how it was driven on the road.
    fn seconds_in_one(&self) -> Option<f64> {
        let road = self.modes.first()?;
        seconds_in_one(&self.its.parts, road.km?, road.time?)
    }

    fn told(&self) -> TerrainModes {
        let in_one = self.seconds_in_one();
        // Nought is nought in whatever it is counted.
        let seconds = |time: u32| match time {
            0 => Some(0),
            _ => in_one.map(|seconds| (f64::from(time) * seconds).round() as u32),
        };
        let driven = self.modes.iter().filter_map(|one| {
            Some(TerrainModeDriven {
                mode: one.mode,
                km: one.km?,
                seconds: one.time.and_then(seconds),
            })
        });
        TerrainModes {
            read: self.read(),
            modes: driven.collect(),
            faults: self.faults,
        }
    }

    fn route_validation<'a>(&self, entry: &'a Entry) -> &'a str {
        match self.synthetic {
            true => "SYNTHETIC",
            false => &entry.route_validation,
        }
    }

    fn report(&self) -> Value {
        json!({
            "schema": TERRAIN_MODES_SCHEMA,
            "schema_version": 1,
            "run_id": format!("terrain-modes-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": TERRAIN_MODES_OPERATION,
            "safety_class": TERRAIN_MODES_SAFETY_CLASS,
            "route_validation": self.route_validation(&self.entries[0]),
            "validation": "the module's own counters as it gave them; which of them is which mode's is SDD's. SDD has two words for what a time is counted in: the one taken is that by which the car was driven on the road as cars are",
            "started_unix_ms": self.started_unix_ms,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "ecu_family": self.its.ecu_family,
            "seconds_in_one_of_a_time": { "may_be": self.its.parts.seconds, "taken": self.seconds_in_one() },
            "told": self.told(),
            "reads": self.reads,
        })
    }
}

/// SDD asks no module of this car for it, or it cannot be begun.
pub fn not_offered(reason: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The modes for rough ground cannot be read".into(),
        technical_details: Some(reason.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle_with(error: Option<DiagnosticError>) -> TerrainModesSnapshot {
    TerrainModesSnapshot {
        state: TerrainModesState::Idle,
        told: TerrainModes {
            read: TerrainModesRead::Waiting,
            modes: Vec::new(),
            faults: None,
        },
        route_validation: String::new(),
        error,
        report_available: false,
    }
}
