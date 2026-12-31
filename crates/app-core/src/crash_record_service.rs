//! What the airbags' module remembers of a crash, asked of it (`ADR-0060`).
//!
//! A few reads of one module, one after another. Its fault codes and its car's
//! number come first: they are wanted beside the record, and a module that is
//! silent to both of them is not waited for, while each of the records may
//! take it a quarter of a minute to hand over. SDD hands the record on to the
//! maker as it came; what it says is told here, by the rules of
//! `diagnostic_session::crash_record`.
//!
//! The shape is that of the other runs: this owns the plan and what was
//! brought, the core's loop asks for one step at a time.

use crate::gearbox_service::{compared, number_in};
use crate::module_read_service::ModuleReadService;
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use crate::stop_start_service::prepare;
use app_contracts::{
    AdapterInfo, Crash, CrashRecordRead, CrashRecordRequest, CrashRecordSnapshot, CrashRecordState,
    CrashRecords, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage,
    ModuleCarNumber, ModuleReadKind, ModuleReadReport, ModuleReadRequest, VehicleContextInput,
};
use diagnostic_session::car_number::CAR_NUMBER_IDENTIFIER;
use diagnostic_session::crash_record::{told, CarCrashRecord, CrashTold};
use diagnostic_session::KnowledgeLibrary;
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, NegativeResponseCode, PreparedUdsTransaction, UdsReadOutcome,
};

pub const CRASH_RECORD_SCHEMA: &str = "prowlone.crash-record";
pub const CRASH_RECORD_OPERATION: &str = "CRASH_RECORD";
pub const CRASH_RECORD_SAFETY_CLASS: &str = "READ_ONLY";

/// What comes before the records is waited for as any other read is.
const FIRST_READS_TIMEOUT: Duration = Duration::from_secs(2);
/// An answer that came broken is asked for once more: a record is some six
/// hundred frames long.
const TRIES: u32 = 2;

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

/// One request the run owes.
pub struct CrashRecordDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
    pub timeout: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asks {
    Codes,
    CarNumber,
    /// One of the records, by its place among them.
    Record(usize),
}

struct Entry {
    asks: Asks,
    route_validation: String,
    transaction: PreparedUdsTransaction,
    tries: u32,
    is_done: bool,
}

struct Run {
    id: u64,
    state: CrashRecordState,
    started: Instant,
    started_unix_ms: u64,
    lasted: Duration,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    its: CarCrashRecord,
    /// The car's own number.
    own_number: Option<String>,
    entries: Vec<Entry>,
    /// The module has answered something.
    is_heard: bool,
    records: Vec<CrashRecordRead>,
    crashes: Vec<Crash>,
    car_number: ModuleCarNumber,
    faults: Option<u32>,
    reads: Vec<ModuleReadReport>,
    synthetic: bool,
}

#[derive(Default)]
pub struct CrashRecordService {
    run: Option<Run>,
    last_report: Option<Value>,
    refusal: Option<DiagnosticError>,
}

impl CrashRecordService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> CrashRecordSnapshot {
        let Some(run) = &self.run else {
            return idle_with(self.refusal.clone());
        };
        CrashRecordSnapshot {
            state: run.state,
            told: run.told(),
            route_validation: run.route_validation(&run.entries[0]).into(),
            error: None,
            report_available: self.last_report.is_some(),
        }
    }

    /// Nothing is asked, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> CrashRecordSnapshot {
        self.run = None;
        self.last_report = None;
        self.refusal = Some(error);
        self.snapshot()
    }

    /// This car's module has said that it gives none of its records.
    pub fn has_said_none(&self, context: &VehicleContextInput) -> bool {
        self.run.as_ref().is_some_and(|run| {
            let mut records = run.records.iter();
            run.context == *context && records.all(|one| *one == CrashRecordRead::Refused)
        })
    }

    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        request: &CrashRecordRequest,
        its: CarCrashRecord,
    ) -> CrashRecordSnapshot {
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

    /// The next request, and the end of the run where it owes none.
    pub fn next_due(&mut self) -> Option<Box<CrashRecordDue>> {
        let run = self
            .run
            .as_mut()
            .filter(|run| run.state == CrashRecordState::Running)?;
        let next = run.entries.iter().position(|entry| !entry.is_done);
        let is_silent = !run.is_heard
            && next.is_some_and(|next| matches!(run.entries[next].asks, Asks::Record(_)));
        let Some(index) = next.filter(|_| !is_silent) else {
            self.finish();
            return None;
        };
        let entry = &mut run.entries[index];
        entry.tries += 1;
        Some(Box::new(CrashRecordDue {
            index,
            ecu_family: run.its.ecu_family.clone(),
            transaction: entry.transaction.clone(),
            timeout: match entry.asks {
                Asks::Record(_) => Duration::from_secs(run.its.waits_s.into()),
                _ => FIRST_READS_TIMEOUT,
            },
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
        if let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == CrashRecordState::Running)
        {
            run.synthetic |= synthetic;
            run.record(index, result, trace.as_ref());
        }
    }

    /// The run is over; what was not read by now was not answered.
    pub fn finish(&mut self) {
        if let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == CrashRecordState::Running)
        {
            run.state = CrashRecordState::Finished;
            run.lasted = run.started.elapsed();
            for record in &mut run.records {
                if *record == CrashRecordRead::Waiting {
                    *record = CrashRecordRead::NoAnswer;
                }
            }
            if run.car_number == ModuleCarNumber::Waiting {
                run.car_number = ModuleCarNumber::Untold;
            }
            self.last_report = (!run.reads.is_empty()).then(|| run.report());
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
        request: &CrashRecordRequest,
        its: CarCrashRecord,
    ) -> Result<Self, DiagnosticError> {
        let context = &request.context;
        let codes = ModuleReadRequest {
            context: context.clone(),
            ecu_family: its.ecu_family.clone(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
        };
        let codes = ModuleReadService::prepare(library, &codes)?;
        let entry = |asks, transaction, route_validation| Entry {
            asks,
            route_validation,
            transaction,
            tries: 0,
            is_done: false,
        };
        let mut entries = vec![entry(
            Asks::Codes,
            codes.transaction,
            codes.route_validation,
        )];
        let records = its.records.iter().enumerate();
        let records = records.map(|(place, record)| (Asks::Record(place), *record));
        for (asks, identifier) in [(Asks::CarNumber, CAR_NUMBER_IDENTIFIER)]
            .into_iter()
            .chain(records)
        {
            let (transaction, route) = prepare(library, context, &its.ecu_family, identifier)?;
            entries.push(entry(asks, transaction, route));
        }
        Ok(Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: CrashRecordState::Running,
            started: Instant::now(),
            started_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64),
            lasted: Duration::ZERO,
            context: context.clone(),
            adapter: adapter.cloned(),
            own_number: request
                .vin
                .as_deref()
                .and_then(|vin| number_in(vin.as_bytes())),
            entries,
            is_heard: false,
            records: vec![CrashRecordRead::Waiting; its.records.len()],
            crashes: Vec::new(),
            car_number: ModuleCarNumber::Waiting,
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
            operation: CRASH_RECORD_OPERATION,
            route_validation: self.route_validation(entry),
            adapter: self.adapter.as_ref(),
        };
        let outcome = match &result {
            Ok(raw) => ReadOutcome::Answered(raw),
            Err(error) => ReadOutcome::Failed(error),
        };
        let read = read_record(identity, &entry.transaction, outcome, None, trace);
        self.reads.push(read);
        let is_silence = matches!(
            &result,
            Err(error) if error.category == DiagnosticErrorCategory::NoResponseFromEcu
        );
        let brought = result
            .ok()
            .and_then(|raw| decode_response(&entry.transaction, &raw.raw_diagnostic_response).ok())
            .flatten();
        self.is_heard |= brought.is_some();
        // Silence is not asked twice: a record is waited for long enough.
        let is_over = brought.is_some() || is_silence || entry.tries >= TRIES;
        let asks = entry.asks;
        self.entries[index].is_done = is_over;
        if !is_over {
            return;
        }
        match asks {
            Asks::Codes => {
                if let Some(UdsReadOutcome::DtcReport(report)) = brought {
                    self.faults = Some(report.records.len() as u32);
                }
            }
            Asks::CarNumber => {
                let its = match &brought {
                    Some(UdsReadOutcome::DataByIdentifier { data, .. }) => number_in(data),
                    _ => None,
                };
                self.car_number = compared(its.as_ref(), self.own_number.as_ref());
            }
            Asks::Record(place) => self.records[place] = self.take(brought),
        }
    }

    fn take(&mut self, brought: Option<UdsReadOutcome>) -> CrashRecordRead {
        match brought {
            Some(UdsReadOutcome::DataByIdentifier { data, .. }) => {
                match told(&self.its.layout, &data) {
                    CrashTold::Nothing => CrashRecordRead::Nothing,
                    CrashTold::NotUnderstood => CrashRecordRead::NotUnderstood,
                    CrashTold::Crash(crash) => {
                        self.crashes.push(*crash);
                        CrashRecordRead::Read
                    }
                }
            }
            // SDD goes by this refusal: there is nothing to give.
            Some(UdsReadOutcome::Negative(refusal))
                if refusal.code == NegativeResponseCode::ConditionsNotCorrect =>
            {
                CrashRecordRead::Nothing
            }
            Some(_) => CrashRecordRead::Refused,
            None => CrashRecordRead::NoAnswer,
        }
    }

    fn told(&self) -> CrashRecords {
        let mut crashes = self.crashes.clone();
        crashes.sort_by_key(|crash| crash.ignitions.unwrap_or(u32::MAX));
        let is_of_one_trip =
            |two: &[Crash]| two[0].ignitions.is_some() && two[0].ignitions == two[1].ignitions;
        CrashRecords {
            records: self.records.clone(),
            one_trip: crashes.len() > 1 && crashes.windows(2).all(is_of_one_trip),
            crashes,
            car_number: self.car_number,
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
            "schema": CRASH_RECORD_SCHEMA,
            "schema_version": 1,
            "run_id": format!("crash-record-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": CRASH_RECORD_OPERATION,
            "safety_class": CRASH_RECORD_SAFETY_CLASS,
            "route_validation": self.route_validation(&self.entries[0]),
            "validation": "the module's own record as it gave it; where in it each thing stands is SDD's, what is said of it is told only where the record bears it out",
            "started_unix_ms": self.started_unix_ms,
            "lasted_ms": self.lasted.as_millis() as u64,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "ecu_family": self.its.ecu_family,
            "told": self.told(),
            "reads": self.reads,
        })
    }
}

/// SDD reads no such record of this car, or it cannot be begun.
pub fn not_offered(reason: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The record of a crash cannot be read".into(),
        technical_details: Some(reason.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle_with(error: Option<DiagnosticError>) -> CrashRecordSnapshot {
    CrashRecordSnapshot {
        state: CrashRecordState::Idle,
        told: CrashRecords {
            records: Vec::new(),
            crashes: Vec::new(),
            one_trip: false,
            car_number: ModuleCarNumber::Waiting,
            faults: None,
            driver: None,
        },
        route_validation: String::new(),
        error,
        report_available: false,
    }
}
