//! What set the alarm off, asked of the module of the car's body (`ADR-0065`).
//!
//! Two reads of one module: its fault codes, which are wanted beside the
//! memory, and the memory itself. Where nothing says in which of two ways this
//! car is asked for it, the second is tried once the module has refused the
//! first. What the answer says is told by the rules of
//! `diagnostic_session::alarm_memory`.
//!
//! The shape is that of the other runs: this owns the plan and what was
//! brought, the core's loop asks for one step at a time.

use crate::module_read_service::ModuleReadService;
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use crate::stop_start_service::prepare;
use app_contracts::{
    AdapterInfo, AlarmEvent, AlarmMemory, AlarmMemoryRead, AlarmMemoryRequest, AlarmMemorySnapshot,
    AlarmMemoryState, AlarmSwitch, DiagnosticError, DiagnosticErrorCategory,
    DiagnosticExecutionStage, ModuleReadKind, ModuleReadReport, ModuleReadRequest,
    VehicleContextInput,
};
use diagnostic_session::alarm_memory::{told, CarAlarmMemory};
use diagnostic_session::KnowledgeLibrary;
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, NegativeResponseCode, PreparedUdsTransaction, UdsReadOutcome,
};

pub const ALARM_MEMORY_SCHEMA: &str = "prowlone.alarm-memory";
pub const ALARM_MEMORY_OPERATION: &str = "ALARM_MEMORY";
pub const ALARM_MEMORY_SAFETY_CLASS: &str = "READ_ONLY";
pub const ALARM_MEMORY_TIMEOUT: Duration = Duration::from_secs(2);

/// What brought no answer is asked for once more.
const TRIES: u32 = 2;

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

/// One request the run owes.
pub struct AlarmMemoryDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
}

struct Entry {
    /// The place of the way it asks for the memory in; none for the fault
    /// codes.
    way: Option<usize>,
    route_validation: String,
    transaction: PreparedUdsTransaction,
    tries: u32,
    is_done: bool,
}

struct Run {
    id: u64,
    state: AlarmMemoryState,
    started_unix_ms: u64,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    its: CarAlarmMemory,
    switches: Vec<AlarmSwitch>,
    entries: Vec<Entry>,
    /// The way the module was last asked in.
    way: usize,
    read: AlarmMemoryRead,
    events: Vec<AlarmEvent>,
    faults: Option<u32>,
    reads: Vec<ModuleReadReport>,
    synthetic: bool,
}

#[derive(Default)]
pub struct AlarmMemoryService {
    run: Option<Run>,
    last_report: Option<Value>,
    refusal: Option<DiagnosticError>,
}

impl AlarmMemoryService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> AlarmMemorySnapshot {
        let Some(run) = &self.run else {
            return idle_with(self.refusal.clone());
        };
        AlarmMemorySnapshot {
            state: run.state,
            told: run.told(),
            switches: run.switches.clone(),
            route_validation: run.route_validation(&run.entries[0]).into(),
            error: None,
            report_available: self.last_report.is_some(),
        }
    }

    /// Nothing is asked, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> AlarmMemorySnapshot {
        self.run = None;
        self.last_report = None;
        self.refusal = Some(error);
        self.snapshot()
    }

    /// This car's module has said that it gives no such memory.
    pub fn has_said_none(&self, context: &VehicleContextInput) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.context == *context && run.read == AlarmMemoryRead::Refused)
    }

    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        request: &AlarmMemoryRequest,
        its: CarAlarmMemory,
    ) -> AlarmMemorySnapshot {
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
            .filter(|run| run.state == AlarmMemoryState::Running)
    }

    /// The next request, and the end of the run where it owes none.
    pub fn next_due(&mut self) -> Option<Box<AlarmMemoryDue>> {
        let run = self.running()?;
        let Some(index) = run.entries.iter().position(|entry| !entry.is_done) else {
            self.finish();
            return None;
        };
        let entry = &mut run.entries[index];
        entry.tries += 1;
        Some(Box::new(AlarmMemoryDue {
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
            run.state = AlarmMemoryState::Finished;
            if run.read == AlarmMemoryRead::Waiting {
                run.read = AlarmMemoryRead::NoAnswer;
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
        request: &AlarmMemoryRequest,
        its: CarAlarmMemory,
    ) -> Result<Self, DiagnosticError> {
        let context = &request.context;
        let codes = ModuleReadRequest {
            context: context.clone(),
            ecu_family: its.ecu_family.clone(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
        };
        let codes = ModuleReadService::prepare(library, &codes)?;
        let entry = |way, transaction, route_validation| Entry {
            way,
            route_validation,
            transaction,
            tries: 0,
            is_done: false,
        };
        let mut entries = vec![entry(None, codes.transaction, codes.route_validation)];
        for (place, way) in its.ways.iter().enumerate() {
            let (transaction, route) = prepare(library, context, &its.ecu_family, way.identifier)?;
            entries.push(entry(Some(place), transaction, route));
        }
        Ok(Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: AlarmMemoryState::Running,
            started_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64),
            context: context.clone(),
            adapter: adapter.cloned(),
            switches: library.alarm_switches(context, &its.ecu_family),
            entries,
            way: 0,
            read: AlarmMemoryRead::Waiting,
            events: Vec::new(),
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
            operation: ALARM_MEMORY_OPERATION,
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
        match (entry.is_done, entry.way) {
            (false, _) => {}
            (true, None) => {
                if let Some(UdsReadOutcome::DtcReport(report)) = brought {
                    self.faults = Some(report.records.len() as u32);
                }
            }
            (true, Some(way)) => {
                self.way = way;
                self.take(brought);
                // The other way is for a module that does not know this one.
                if self.read != AlarmMemoryRead::Refused {
                    self.entries
                        .iter_mut()
                        .for_each(|entry| entry.is_done = true);
                }
            }
        }
    }

    fn take(&mut self, brought: Option<UdsReadOutcome>) {
        self.read = match brought {
            Some(UdsReadOutcome::DataByIdentifier { data, .. }) => {
                match told(&self.its.ways[self.way], &data) {
                    Some(events) => {
                        self.events = events;
                        AlarmMemoryRead::Read
                    }
                    None => AlarmMemoryRead::NotUnderstood,
                }
            }
            Some(UdsReadOutcome::Negative(refusal)) => match refusal.code {
                NegativeResponseCode::ConditionsNotCorrect
                | NegativeResponseCode::BusyRepeatRequest => AlarmMemoryRead::NotNow,
                _ => AlarmMemoryRead::Refused,
            },
            _ => AlarmMemoryRead::NoAnswer,
        };
    }

    fn told(&self) -> AlarmMemory {
        let way = &self.its.ways[self.way];
        AlarmMemory {
            read: self.read,
            events: self.events.clone(),
            remembers: way.count.into(),
            has_days: way.day.is_some(),
            faults: self.faults,
            driver: self.its.driver,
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
            "schema": ALARM_MEMORY_SCHEMA,
            "schema_version": 1,
            "run_id": format!("alarm-memory-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": ALARM_MEMORY_OPERATION,
            "safety_class": ALARM_MEMORY_SAFETY_CLASS,
            "route_validation": self.route_validation(&self.entries[0]),
            "validation": "the module's own memory as it gave it, by the car's own clock; where in it each thing stands and what its numbers mean is SDD's",
            "started_unix_ms": self.started_unix_ms,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "ecu_family": self.its.ecu_family,
            "told": self.told(),
            "reads": self.reads,
        })
    }
}

/// SDD reads no such memory of this car, or it cannot be begun.
pub fn not_offered(reason: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The memory of the alarm cannot be read".into(),
        technical_details: Some(reason.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle_with(error: Option<DiagnosticError>) -> AlarmMemorySnapshot {
    AlarmMemorySnapshot {
        state: AlarmMemoryState::Idle,
        told: AlarmMemory {
            read: AlarmMemoryRead::Waiting,
            events: Vec::new(),
            remembers: 0,
            has_days: false,
            faults: None,
            driver: None,
        },
        switches: Vec::new(),
        route_validation: String::new(),
        error,
        report_available: false,
    }
}
