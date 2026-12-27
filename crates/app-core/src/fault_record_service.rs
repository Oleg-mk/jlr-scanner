//! What each module keeps with its fault codes, asked of it (`ADR-0052`).
//!
//! After a reading of the codes SDD asks every module, code by code, for the
//! readings it wrote down when it set the code and for the code's counters.
//! So does this, of the codes the check has read on this connection: two
//! requests a code, one after another, each ordinary traffic that changes
//! nothing. The module's own distance and clock are asked beside them, so
//! that what it wrote down is set against what it counts now; the clock twice,
//! because SDD's data gives clocks more than one pace and only the car can say
//! which is its own.
//!
//! The rules by which the bytes are told are `diagnostic_session::fault_records`;
//! the shape is the mileage survey's: this owns the plan and what was brought,
//! the core's loop asks for one step at a time.

use crate::module_read_service::{hex, preparation_error, readable_for, resolve_route};
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use app_contracts::{
    AdapterInfo, DecodedParameterSummary, DiagnosticError, DiagnosticErrorCategory, FaultCounters,
    FaultMoment, FaultRecords, FaultRecordsSnapshot, FaultRecordsState, ModuleReadReport,
    VehicleContextInput,
};
use diagnostic_environment::ReadableIdentifier;
use diagnostic_session::fault_records::{
    clock_pace, counted_now, distance_scale, events, first_seen, kept_counters, kept_records,
    last_seen, moment_of, ClockReading, KeptRecord, ModuleDistance, CLOCK, DISTANCE,
};
use diagnostic_session::{vehicle_context, KnowledgeLibrary};
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, prepare_read_only_transaction, DiagnosticTargetIdentity, DtcRecord, KeptOfDtc,
    NegativeResponseCode, PreparedUdsTransaction, ReadOnlyUdsIntent, UdsReadOutcome,
    READ_DATA_BY_IDENTIFIER_CAPABILITY, READ_DTC_INFORMATION_CAPABILITY,
};

/// How long one module is given to answer.
pub const FAULT_RECORDS_TIMEOUT: Duration = Duration::from_secs(2);
pub const FAULT_RECORDS_SCHEMA: &str = "prowlone.fault-records";
pub const FAULT_RECORDS_OPERATION: &str = "FAULT_RECORDS";
pub const FAULT_RECORDS_SAFETY_CLASS: &str = "READ_ONLY";

/// How far apart a module's clock is read: a clock of whole seconds has moved
/// enough by then to be told from the others.
const CLOCK_APART: Duration = Duration::from_secs(4);
/// A module silent so many times in a row to one kind of request is not asked
/// for the rest of that kind: it answers its codes and not this.
const SILENT_IN_A_ROW: u32 = 2;

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

/// One request the run owes.
pub struct FaultRecordDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
}

/// The run's next step.
pub enum FaultRecordStep {
    Ask(Box<FaultRecordDue>),
    /// Only clocks are left to read again, and it is too soon for them.
    Rest,
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asking {
    Clock,
    Distance,
    /// One of the module's codes, by its place in the run's list.
    Kept {
        code: usize,
        kept: KeptOfDtc,
    },
    ClockAgain,
}

struct Entry {
    module: usize,
    asking: Asking,
    transaction: PreparedUdsTransaction,
    done: bool,
}

struct Module {
    ecu_family: String,
    route_validation: String,
    /// What the catalogue says of the readings it may have written down.
    definitions: Vec<ReadableIdentifier>,
    distance_now: Option<u64>,
    /// Its codes were cleared since: what it had kept with them is gone too.
    forgotten: bool,
    /// Its clock, as first read and as read again, and when it was first.
    clock: Option<ClockReading>,
    clock_at: Option<Instant>,
    clock_again: Option<ClockReading>,
    silent: BTreeMap<KeptOfDtc, u32>,
}

struct Code {
    module: usize,
    dtc: DtcRecord,
    snapshot: Option<Vec<u8>>,
    counters: Option<Vec<u8>>,
}

struct Run {
    id: u64,
    state: FaultRecordsState,
    started: Instant,
    started_unix_ms: u64,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    /// The car's own distance, as its mileage was last read.
    car_kilometres: Option<f64>,
    modules: Vec<Module>,
    codes: Vec<Code>,
    /// What the runs before this one brought of the modules it does not ask.
    carried: Vec<FaultRecords>,
    entries: Vec<Entry>,
    /// The entries not asked for, by their place.
    passed_over: BTreeSet<usize>,
    records: Vec<ModuleReadReport>,
    /// Modules whose requests could not be planned, with the reason.
    refused: Vec<(String, String)>,
    asked: u32,
    answered: u32,
    synthetic: bool,
}

#[derive(Default)]
pub struct FaultRecordService {
    run: Option<Run>,
    last_report: Option<Value>,
}

impl FaultRecordService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> FaultRecordsSnapshot {
        match &self.run {
            Some(run) => run.snapshot(self.last_report.is_some()),
            None => idle(),
        }
    }

    /// No run begins, and the reason is the real one: no adapter.
    pub fn refuse(&mut self, error: DiagnosticError) -> FaultRecordsSnapshot {
        self.run = None;
        self.last_report = None;
        FaultRecordsSnapshot {
            state: FaultRecordsState::Finished,
            error: Some(error),
            ..idle()
        }
    }

    /// Plan a run over `codes`: each module asked about, in the order it is to
    /// be asked, with the codes it gave where they are known. What earlier
    /// runs brought of this car's other modules stays; of these it does not.
    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        context: &VehicleContextInput,
        codes: Vec<(String, Option<Vec<DtcRecord>>)>,
    ) -> FaultRecordsSnapshot {
        let carried = self
            .run
            .take()
            .filter(|before| before.context == *context)
            .map(|before| before.told())
            .unwrap_or_default()
            .into_iter()
            .filter(|kept| codes.iter().all(|(family, _)| *family != kept.ecu_family))
            .collect();
        let mut run = Run {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: FaultRecordsState::Running,
            started: Instant::now(),
            started_unix_ms: unix_ms(),
            context: context.clone(),
            adapter: adapter.cloned(),
            car_kilometres: None,
            modules: Vec::new(),
            codes: Vec::new(),
            carried,
            entries: Vec::new(),
            passed_over: BTreeSet::new(),
            records: Vec::new(),
            refused: Vec::new(),
            asked: 0,
            answered: 0,
            synthetic: false,
        };
        for (ecu_family, given) in codes {
            let given = given.unwrap_or_default();
            if given.is_empty() {
                continue;
            }
            if let Err(error) = run.plan(library, &ecu_family, given) {
                run.refused
                    .push((ecu_family, error.technical_details.unwrap_or(error.message)));
            }
        }
        // Every clock first and every clock last: as far apart as the run is
        // long, so that the least of it is spent waiting.
        run.entries.sort_by_key(|entry| match entry.asking {
            Asking::Clock => 0,
            Asking::Distance | Asking::Kept { .. } => 1,
            Asking::ClockAgain => 2,
        });
        if run.entries.is_empty() {
            run.state = FaultRecordsState::Finished;
        }
        self.run = Some(run);
        self.last_report = None;
        self.snapshot()
    }

    /// How far the car has gone, once its mileage is read: the run and the
    /// reading of the mileage go side by side.
    pub fn car_has_gone(&mut self, kilometres: Option<f64>) {
        if let Some(run) = self.run.as_mut() {
            run.car_kilometres = kilometres.or(run.car_kilometres);
        }
    }

    /// A module's codes were cleared, and what it had kept with them: a code
    /// that has come back since is another one.
    pub fn forget(&mut self, ecu_family: &str) {
        if let Some(run) = self.run.as_mut() {
            run.carried.retain(|kept| kept.ecu_family != ecu_family);
            for module in &mut run.modules {
                module.forgotten |= module.ecu_family == ecu_family;
            }
        }
    }

    /// The modules that kept silent are not asked for what is left of them.
    pub fn pass_over(&mut self, silent: &BTreeSet<String>) {
        let Some(run) = self.run.as_mut() else { return };
        let Run {
            modules, entries, ..
        } = run;
        let left: Vec<usize> = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| !entry.done && silent.contains(&modules[entry.module].ecu_family))
            .map(|(index, _)| index)
            .collect();
        run.leave(left);
    }

    /// The next step, and the end of the run when it owes nothing more.
    pub fn next_step(&mut self, now: Instant) -> FaultRecordStep {
        let Some(run) = self.run.as_mut() else {
            return FaultRecordStep::Ended;
        };
        if run.state != FaultRecordsState::Running {
            return FaultRecordStep::Ended;
        }
        // A clock that gave nothing the first time is not read a second.
        let unread: Vec<usize> = run
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                !entry.done
                    && entry.asking == Asking::ClockAgain
                    && run.asked_already(entry.module, Asking::Clock)
                    && run.modules[entry.module].clock.is_none()
            })
            .map(|(index, _)| index)
            .collect();
        run.leave(unread);
        let ready = |entry: &Entry| {
            entry.asking != Asking::ClockAgain
                || run.modules[entry.module]
                    .clock_at
                    .is_some_and(|at| now.duration_since(at) >= CLOCK_APART)
        };
        if let Some(index) = run
            .entries
            .iter()
            .position(|entry| !entry.done && ready(entry))
        {
            run.entries[index].done = true;
            run.asked += 1;
            return FaultRecordStep::Ask(Box::new(FaultRecordDue {
                index,
                ecu_family: run.modules[run.entries[index].module].ecu_family.clone(),
                transaction: run.entries[index].transaction.clone(),
            }));
        }
        if run.entries.iter().any(|entry| !entry.done) {
            return FaultRecordStep::Rest;
        }
        self.finish();
        FaultRecordStep::Ended
    }

    /// What one request brought, or that it brought nothing. `trace` is what
    /// the adapter did around the read (`ADR-0042`), for the record.
    pub fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
        synthetic: bool,
        now: Instant,
    ) {
        if let Some(run) = self.run.as_mut() {
            run.synthetic |= synthetic;
            run.record(index, result, trace.as_ref(), now);
        }
    }

    /// Stop before the end; what was read stays.
    pub fn finish(&mut self) {
        if let Some(run) = self.run.as_mut() {
            if run.state == FaultRecordsState::Running {
                run.state = FaultRecordsState::Finished;
                self.last_report = (run.asked > 0).then(|| run.report());
            }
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
    /// The requests of one module.
    fn plan(
        &mut self,
        library: &KnowledgeLibrary,
        ecu_family: &str,
        given: Vec<DtcRecord>,
    ) -> Result<(), DiagnosticError> {
        let context = vehicle_context(&self.context);
        let target = || {
            DiagnosticTargetIdentity::family(ecu_family)
                .map_err(|error| preparation_error(error.to_string()))
        };
        let (codes_route, route_validation) = resolve_route(
            library,
            &context,
            ecu_family,
            READ_DTC_INFORMATION_CAPABILITY,
        )?;
        let definitions = readable_for(library, &context, ecu_family);
        let module = self.modules.len();
        let entry = |asking, transaction| Entry {
            module,
            asking,
            transaction,
            done: false,
        };
        // Its clock and its distance now, where it can be asked for them.
        let own = resolve_route(
            library,
            &context,
            ecu_family,
            READ_DATA_BY_IDENTIFIER_CAPABILITY,
        )
        .ok();
        let mut asked = Vec::new();
        for (asking, identifier) in [
            (Asking::Clock, CLOCK),
            (Asking::Distance, DISTANCE),
            (Asking::ClockAgain, CLOCK),
        ] {
            let Some((route, _)) = &own else { break };
            let intent = ReadOnlyUdsIntent::read_data_by_identifier(target()?, identifier);
            if let Ok(transaction) = prepare_read_only_transaction(route, intent, &definitions) {
                asked.push(entry(asking, transaction));
            }
        }
        let mut codes = Vec::new();
        for dtc in given {
            let code = self.codes.len() + codes.len();
            for kept in [KeptOfDtc::Snapshot, KeptOfDtc::Counters] {
                let intent = ReadOnlyUdsIntent::read_dtc_records(target()?, dtc.code, kept);
                let transaction = prepare_read_only_transaction(&codes_route, intent, &[])
                    .map_err(|error| preparation_error(error.to_string()))?;
                asked.push(entry(Asking::Kept { code, kept }, transaction));
            }
            codes.push(Code {
                module,
                dtc,
                snapshot: None,
                counters: None,
            });
        }
        self.modules.push(Module {
            ecu_family: ecu_family.to_string(),
            route_validation,
            definitions,
            distance_now: None,
            forgotten: false,
            clock: None,
            clock_at: None,
            clock_again: None,
            silent: BTreeMap::new(),
        });
        self.codes.extend(codes);
        self.entries.extend(asked);
        Ok(())
    }

    fn asked_already(&self, module: usize, asking: Asking) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.module == module && entry.asking == asking && entry.done)
    }

    /// These are not asked.
    fn leave(&mut self, entries: Vec<usize>) {
        for index in entries {
            self.entries[index].done = true;
            self.passed_over.insert(index);
        }
    }

    /// What is left of one kind of request to a module that has not got it.
    fn leave_the_rest(&mut self, module: usize, kept: KeptOfDtc) {
        let rest = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                !entry.done
                    && entry.module == module
                    && matches!(entry.asking, Asking::Kept { kept: one, .. } if one == kept)
            })
            .map(|(index, _)| index)
            .collect();
        self.leave(rest);
    }

    fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
        now: Instant,
    ) {
        let Some(entry) = self.entries.get(index) else {
            return;
        };
        let (module, asking) = (entry.module, entry.asking);
        let identity = ReadIdentity {
            context: &self.context,
            ecu_family: &self.modules[module].ecu_family,
            operation: FAULT_RECORDS_OPERATION,
            route_validation: if self.synthetic {
                "SYNTHETIC"
            } else {
                self.modules[module].route_validation.as_str()
            },
            adapter: self.adapter.as_ref(),
        };
        let outcome = match &result {
            Ok(raw) => ReadOutcome::Answered(raw),
            Err(error) => ReadOutcome::Failed(error),
        };
        let decoded = result
            .as_ref()
            .ok()
            .and_then(|raw| decode_response(&entry.transaction, &raw.raw_diagnostic_response).ok())
            .flatten();
        self.records.push(read_record(
            identity,
            &entry.transaction,
            outcome,
            None,
            trace,
        ));
        let silent = result
            .as_ref()
            .is_err_and(|error| error.category == DiagnosticErrorCategory::NoResponseFromEcu);

        self.answered += u32::from(decoded.is_some());
        let its = &mut self.modules[module];
        match (asking, decoded) {
            (Asking::Distance, Some(UdsReadOutcome::DataByIdentifier { data, .. })) => {
                its.distance_now = counted_now(DISTANCE, &data, &its.definitions);
            }
            (
                Asking::Clock | Asking::ClockAgain,
                Some(UdsReadOutcome::DataByIdentifier { data, .. }),
            ) => {
                let ticks = counted_now(CLOCK, &data, &its.definitions);
                let reading = ticks.map(|ticks| ClockReading {
                    ticks,
                    unix_ms: self.started_unix_ms
                        + now.duration_since(self.started).as_millis() as u64,
                });
                if asking == Asking::Clock {
                    its.clock = reading;
                    its.clock_at = Some(now);
                } else {
                    its.clock_again = reading;
                }
            }
            (Asking::Kept { code, kept }, Some(UdsReadOutcome::DtcRecords(records))) => {
                its.silent.remove(&kept);
                let place = match kept {
                    KeptOfDtc::Snapshot => &mut self.codes[code].snapshot,
                    KeptOfDtc::Counters => &mut self.codes[code].counters,
                };
                *place = Some(records.data);
            }
            // A refusal of the request itself is a refusal of all like it;
            // one that says this code has nothing is of this code alone.
            (Asking::Kept { kept, .. }, Some(UdsReadOutcome::Negative(refusal))) => {
                its.silent.remove(&kept);
                if matches!(
                    refusal.code,
                    NegativeResponseCode::ServiceNotSupported
                        | NegativeResponseCode::SubFunctionNotSupported
                        | NegativeResponseCode::ServiceNotSupportedInActiveSession
                        | NegativeResponseCode::SubFunctionNotSupportedInActiveSession
                ) {
                    self.leave_the_rest(module, kept);
                }
            }
            (Asking::Kept { kept, .. }, None) if silent => {
                let times = its.silent.entry(kept).or_default();
                *times += 1;
                if *times >= SILENT_IN_A_ROW {
                    self.leave_the_rest(module, kept);
                }
            }
            _ => {}
        }
    }

    /// Everything brought so far, with what the runs before this one brought.
    fn told(&self) -> Vec<FaultRecords> {
        let mut told = self.carried.clone();
        told.extend(self.brought());
        number_the_events(&mut told);
        told
    }

    /// What this run brought, told by SDD's rules.
    fn brought(&self) -> Vec<FaultRecords> {
        let mut brought: Vec<FaultRecords> =
            self.codes
                .iter()
                .filter(|code| !self.modules[code.module].forgotten)
                .map(|code| {
                    let module = &self.modules[code.module];
                    let distance = ModuleDistance::of(
                        module.distance_now,
                        distance_scale(&module.definitions),
                        self.car_kilometres,
                    );
                    let (records, _) = kept_records(
                        code.snapshot.as_deref().unwrap_or_default(),
                        &module.definitions,
                    );
                    let moment = |record: Option<&KeptRecord>| {
                        record.map(|record| module.moment(record, &distance))
                    };
                    FaultRecords {
                        ecu_family: module.ecu_family.clone(),
                        code: code.dtc.j2012_code(),
                        failure_type: format!("{:02X}", code.dtc.failure_type_byte()),
                        first: moment(first_seen(&records)),
                        last: moment(last_seen(&records)),
                        counters: code.counters.as_deref().and_then(kept_counters).map(
                            |counters| FaultCounters {
                                cycles_since_last: counters.cycles_since_last,
                                passed_since_last: counters.passed_since_last,
                                cycles_since_first: counters.cycles_since_first,
                                occurrences: counters.occurrences,
                                test_now: counters.test_now,
                            },
                        ),
                        event: None,
                    }
                })
                .collect();
        number_the_events(&mut brought);
        brought
    }

    fn route_validation(&self) -> String {
        if self.synthetic {
            return "SYNTHETIC".into();
        }
        self.modules
            .first()
            .map(|module| module.route_validation.clone())
            .unwrap_or_default()
    }

    fn snapshot(&self, report_available: bool) -> FaultRecordsSnapshot {
        FaultRecordsSnapshot {
            state: self.state,
            codes: self.told(),
            planned: (self.entries.len() - self.passed_over.len()) as u32,
            asked: self.asked,
            answered: self.answered,
            route_validation: self.route_validation(),
            error: None,
            report_available,
        }
    }

    fn report(&self) -> Value {
        json!({
            "schema": FAULT_RECORDS_SCHEMA,
            "schema_version": 1,
            "run_id": format!("fault-records-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": FAULT_RECORDS_OPERATION,
            "safety_class": FAULT_RECORDS_SAFETY_CLASS,
            "route_validation": self.route_validation(),
            "validation": "what each module wrote down with its codes, told by SDD's rules; the bytes as they came are with every code",
            "started_unix_ms": self.started_unix_ms,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "car_kilometres": self.car_kilometres,
            "planned": self.entries.len() - self.passed_over.len(),
            "asked": self.asked,
            "answered": self.answered,
            "modules": self.modules.iter().map(|module| json!({
                "ecu_family": module.ecu_family,
                "distance_count_now": module.distance_now,
                "clock_ticks": module.clock.map(|clock| clock.ticks),
                "clock_unix_ms": module.clock.map(|clock| clock.unix_ms),
                "clock_ticks_again": module.clock_again.map(|clock| clock.ticks),
                "clock_unix_ms_again": module.clock_again.map(|clock| clock.unix_ms),
                "clock_ticks_a_second": module.pace(),
            })).collect::<Vec<_>>(),
            "codes": self.brought(),
            "kept": self.codes.iter().map(|code| json!({
                "ecu_family": self.modules[code.module].ecu_family,
                "code": code.dtc.code_with_failure_type(),
                "snapshot": code.snapshot.as_deref().map(hex),
                "counters": code.counters.as_deref().map(hex),
            })).collect::<Vec<_>>(),
            "reads": self.records,
            "not_planned": self.refused.iter().map(|(family, reason)| json!({
                "ecu_family": family,
                "reason": reason,
            })).collect::<Vec<_>>(),
        })
    }
}

impl Module {
    fn pace(&self) -> Option<f64> {
        clock_pace(self.clock?, self.clock_again?)
    }

    /// One moment in the car's own kilometres and this computer's time.
    fn moment(&self, record: &KeptRecord, distance: &ModuleDistance) -> FaultMoment {
        let kept = record.distance.and_then(|count| distance.at(count));
        let when = match (record.clock, self.clock, self.pace()) {
            (Some(ticks), Some(now), Some(pace)) => moment_of(ticks, now, pace),
            _ => None,
        };
        FaultMoment {
            kilometres: kept.map(|kept| kept.kilometres),
            kilometres_ago: kept.and_then(|kept| kept.ago),
            at_unix_ms: when,
            readings: record
                .readings
                .iter()
                .cloned()
                .map(|reading| DecodedParameterSummary {
                    name: reading.name,
                    name_texts: reading.name_texts,
                    raw: reading.raw,
                    value: reading.value,
                    unit: reading.unit,
                    state: reading.state,
                    state_texts: reading.state_texts,
                    note: reading.note,
                })
                .collect(),
        }
    }
}

/// The codes that came together, by the distance of their first time.
pub(crate) fn number_the_events<'a>(codes: impl IntoIterator<Item = &'a mut FaultRecords>) {
    let mut codes: Vec<&mut FaultRecords> = codes.into_iter().collect();
    let first: Vec<Option<f64>> = codes
        .iter()
        .map(|code| code.first.as_ref().and_then(|moment| moment.kilometres))
        .collect();
    for (code, event) in codes.iter_mut().zip(events(&first)) {
        code.event = event;
    }
}

fn idle() -> FaultRecordsSnapshot {
    FaultRecordsSnapshot {
        state: FaultRecordsState::Idle,
        codes: Vec::new(),
        planned: 0,
        asked: 0,
        answered: 0,
        route_validation: String::new(),
        error: None,
        report_available: false,
    }
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}
