//! SDD's check for misfires by cylinder (`ADR-0056`): how often each cylinder
//! of the engine has not fired, as the engine's own module counts it.
//!
//! The asking is SDD's, and all of it is the standard's (SAE J1979): the
//! engine's speed, its temperature, the road speed and the load in one
//! request, and for each cylinder its monitor, whose two results are the
//! misfires since the engine was started and those of the last ten drives on
//! average. Two things differ from SDD's program. It marks every number above
//! nought, and a sound engine drops a spark now and then: here a cylinder is
//! marked from the fifth on, or where it misfires drive after drive. And it
//! does not begin until the module has finished its own watch for misfires:
//! here the check begins, shows what there is, and says that the count is not
//! whole yet.
//!
//! One read at a time, no closer together than the live read allows itself
//! (`ADR-0022`). This owns the plan and the counts; the core's loop asks for
//! one step at a time.

use crate::live_read_service::{LIVE_READ_FLOOR, LIVE_READ_TIMEOUT};
use crate::module_read_service::hex;
use crate::read_record::adapter_trace;
use crate::standard_obd_service::preparation_error;
use app_contracts::{
    AdapterInfo, CylinderMark, CylinderReading, DiagnosticError, DiagnosticErrorCategory,
    DiagnosticExecutionStage, MisfireSnapshot, MisfireState, MisfireVerdict, VehicleContextInput,
};
use diagnostic_execution::{
    prepare_standard_obd_transaction, PreparedDiagnosticTransaction, StandardObdResponder,
};
use diagnostic_session::misfire::Cylinders;
use mongoose_jlr::{ExchangeTrace, MongooseJ1979ReadResult};
use obd_j1979::monitor::{MISFIRES_NOW, MISFIRES_ON_AVERAGE};
use obd_j1979::{
    decode_response, J1979Error, J1979Request, J1979Response, MonitorResult, ParameterValue,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const MISFIRE_TIMEOUT: Duration = LIVE_READ_TIMEOUT;
pub const MISFIRE_SCHEMA: &str = "prowlone.misfire-check";
pub const MISFIRE_OPERATION: &str = "MISFIRE_CHECK";
pub const MISFIRE_SAFETY_CLASS: &str = "READ_ONLY";

/// The engine's module is the first of the standard's eight addresses.
const ENGINE_RESPONDER: u8 = 0;
const WATCH_STATUS: u8 = 0x01;
const LOAD: u8 = 0x04;
const COOLANT: u8 = 0x05;
const ENGINE_SPEED: u8 = 0x0C;
const ROAD_SPEED: u8 = 0x0D;

/// From so many on since the engine's start a cylinder misfires.
const MISFIRES_FROM: u32 = 5;
/// The engine's own numbers go every third time, the cylinders between them.
const ENGINE_EVERY: u64 = 3;
/// After so many failures in a row what was never answered is not asked again.
const FAILURES_BEFORE_DROP: u32 = 2;
/// A module that says nothing at all for so long is not there.
const SILENT_AFTER: Duration = Duration::from_secs(10);
/// The check is not left on by itself for longer than this.
const LASTS_AT_MOST: Duration = Duration::from_secs(1800);
/// A count that goes on growing is kept for the record no more often.
const KEPT_EVERY: Duration = Duration::from_secs(5);

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

pub struct MisfireDue {
    pub index: usize,
    pub transaction: PreparedDiagnosticTransaction,
}

/// The run's next step.
pub enum MisfireStep {
    Ask(Box<MisfireDue>),
    /// Too soon for another request.
    Rest,
    Ended,
}

/// What a request is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asks {
    /// Whether the module's own watch for misfires is complete.
    Watch,
    Engine,
    /// A cylinder, by its place.
    Cylinder(usize),
}

struct Entry {
    asks: Asks,
    request: J1979Request,
    transaction: PreparedDiagnosticTransaction,
    is_answered: bool,
    failures: u32,
    is_dropped: bool,
    /// The last exchange as it was, for the record.
    record: Option<Value>,
}

#[derive(Clone, Default)]
struct Count {
    now: Option<u32>,
    average: Option<u32>,
    grown: u32,
    /// When a change of it was last kept for the record.
    kept: Option<Instant>,
}

struct Run {
    id: u64,
    state: MisfireState,
    verdict: Option<MisfireVerdict>,
    started: Instant,
    started_unix_ms: u64,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    cylinders: Cylinders,
    entries: Vec<Entry>,
    counts: Vec<Count>,
    engine: BTreeMap<u8, f64>,
    watch_complete: Option<bool>,
    /// Whose turn it is of all but the engine, and how many requests there were.
    cursor: usize,
    asked: u64,
    last_request: Option<Instant>,
    /// When the module last answered anything at all.
    heard: Instant,
    changes: Vec<Value>,
    synthetic: bool,
}

#[derive(Default)]
pub struct MisfireService {
    run: Option<Run>,
    last_report: Option<Value>,
    refusal: Option<DiagnosticError>,
}

impl MisfireService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> MisfireSnapshot {
        match &self.run {
            Some(run) => run.snapshot(self.last_report.is_some()),
            None => MisfireSnapshot {
                error: self.refusal.clone(),
                ..idle()
            },
        }
    }

    /// No check begins, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> MisfireSnapshot {
        self.run = None;
        self.last_report = None;
        self.refusal = Some(error);
        self.snapshot()
    }

    pub fn is_running(&self) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.state == MisfireState::Running)
    }

    pub fn start(
        &mut self,
        adapter: Option<&AdapterInfo>,
        context: &VehicleContextInput,
        cylinders: Cylinders,
        now: Instant,
    ) -> MisfireSnapshot {
        match Run::plan(adapter, context, cylinders, now) {
            Ok(run) => {
                self.refusal = None;
                self.last_report = None;
                self.run = Some(run);
                self.snapshot()
            }
            Err(error) => self.refuse(error),
        }
    }

    pub fn next_step(&mut self, now: Instant) -> MisfireStep {
        let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == MisfireState::Running)
        else {
            return MisfireStep::Ended;
        };
        if now.duration_since(run.started) >= LASTS_AT_MOST {
            self.finish(MisfireVerdict::Ended);
            return MisfireStep::Ended;
        }
        if run
            .last_request
            .is_some_and(|last| now.duration_since(last) < LIVE_READ_FLOOR)
        {
            return MisfireStep::Rest;
        }
        run.last_request = Some(now);
        let index = run.next_index();
        MisfireStep::Ask(Box::new(MisfireDue {
            index,
            transaction: run.entries[index].transaction.clone(),
        }))
    }

    /// What one read brought.
    pub fn record(
        &mut self,
        index: usize,
        result: Result<MongooseJ1979ReadResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
        synthetic: bool,
        now: Instant,
    ) {
        let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == MisfireState::Running)
        else {
            return;
        };
        run.synthetic |= synthetic;
        run.record(index, &result, trace.as_ref(), now);
        if now.duration_since(run.heard) >= SILENT_AFTER {
            self.finish(MisfireVerdict::NoAnswer);
        } else if (0..run.counts.len()).all(|at| run.mark(at) == CylinderMark::Silent) {
            self.finish(MisfireVerdict::NotCounted);
        }
    }

    /// The check is over. Ending it twice changes nothing: the first word on
    /// how it ended stands.
    pub fn finish(&mut self, verdict: MisfireVerdict) {
        if let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == MisfireState::Running)
        {
            run.state = MisfireState::Finished;
            run.verdict = Some(verdict);
            self.last_report = (run.asked > 0).then(|| run.report());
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
        adapter: Option<&AdapterInfo>,
        context: &VehicleContextInput,
        cylinders: Cylinders,
        now: Instant,
    ) -> Result<Self, DiagnosticError> {
        let responder = StandardObdResponder::new(ENGINE_RESPONDER)
            .map_err(|error| preparation_error(error.to_string()))?;
        let entry = |asks: Asks, request: Result<J1979Request, J1979Error>| {
            let request = request.map_err(|error| preparation_error(error.to_string()))?;
            let transaction = prepare_standard_obd_transaction(request, responder)
                .map_err(|error| preparation_error(error.to_string()))?;
            Ok(Entry {
                asks,
                request,
                transaction,
                is_answered: false,
                failures: 0,
                is_dropped: false,
                record: None,
            })
        };
        let of_the_engine = [ENGINE_SPEED, COOLANT, ROAD_SPEED, LOAD];
        let mut entries = vec![
            entry(Asks::Watch, J1979Request::current_data(&[WATCH_STATUS]))?,
            entry(Asks::Engine, J1979Request::current_data(&of_the_engine))?,
        ];
        for (place, monitor) in cylinders.monitors.iter().enumerate() {
            let request = J1979Request::monitor_results(&[*monitor]);
            entries.push(entry(Asks::Cylinder(place), request)?);
        }
        Ok(Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: MisfireState::Running,
            verdict: None,
            started: now,
            started_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64),
            context: context.clone(),
            adapter: adapter.cloned(),
            counts: vec![Count::default(); cylinders.monitors.len()],
            cylinders,
            entries,
            engine: BTreeMap::new(),
            watch_complete: None,
            cursor: 0,
            asked: 0,
            last_request: None,
            heard: now,
            changes: Vec::new(),
            synthetic: false,
        })
    }

    /// The module's own watch at first, and once more after every round until
    /// it is complete; the cylinders in turn, the engine's numbers between
    /// them.
    fn next_index(&mut self) -> usize {
        let turn = self.asked;
        self.asked += 1;
        let engine = self.entries.iter().position(|one| one.asks == Asks::Engine);
        let engine = engine.unwrap_or_default();
        if turn % ENGINE_EVERY == 1 {
            return engine;
        }
        for _ in 0..self.entries.len() {
            let index = self.cursor;
            self.cursor = (self.cursor + 1) % self.entries.len();
            let entry = &self.entries[index];
            let has_a_turn = match entry.asks {
                Asks::Watch => self.watch_complete != Some(true),
                Asks::Engine => false,
                Asks::Cylinder(_) => true,
            };
            if has_a_turn && !entry.is_dropped {
                return index;
            }
        }
        engine
    }

    fn record(
        &mut self,
        index: usize,
        result: &Result<MongooseJ1979ReadResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
        now: Instant,
    ) {
        let Entry { asks, request, .. } = self.entries[index];
        self.entries[index].record =
            Some(exchange(&self.entries[index].transaction, result, trace));
        let brought = result.as_ref().ok().map(|raw| {
            self.heard = now;
            decode_response(request, &raw.raw_diagnostic_response)
        });
        let is_told = match &brought {
            Some(Ok(response)) => self.take(asks, response, now),
            _ => false,
        };
        let entry = &mut self.entries[index];
        if is_told {
            entry.is_answered = true;
            entry.failures = 0;
            return;
        }
        entry.failures += 1;
        let is_refused = matches!(brought, Some(Err(J1979Error::NegativeResponse { .. })));
        entry.is_dropped = asks != Asks::Engine
            && !entry.is_answered
            && (is_refused || entry.failures >= FAILURES_BEFORE_DROP);
    }

    /// Whether the answer says what was asked for.
    fn take(&mut self, asks: Asks, response: &J1979Response, now: Instant) -> bool {
        match (asks, response) {
            (Asks::Watch, J1979Response::CurrentData(values)) => {
                let told = values.iter().find(|one| one.name == "misfire monitor");
                let Some(told) = told else { return false };
                self.watch_complete = Some(told.value != ParameterValue::Text("incomplete".into()));
                true
            }
            (Asks::Engine, J1979Response::CurrentData(values)) => {
                for one in values {
                    if let ParameterValue::Number(number) = one.value {
                        self.engine.insert(one.pid, number);
                    }
                }
                true
            }
            (Asks::Cylinder(place), J1979Response::MonitorResults(results)) => {
                self.count(place, results, now)
            }
            _ => false,
        }
    }

    fn count(&mut self, place: usize, results: &[MonitorResult], now: Instant) -> bool {
        let monitor = self.cylinders.monitors[place];
        let told = |test: u8| {
            results.iter().find_map(|one| match one {
                MonitorResult::Result {
                    mid,
                    tid,
                    unit,
                    value,
                    raw_value,
                    ..
                } if *mid == monitor && *tid == test => Some(match value {
                    Some(value) if *unit == "count" => value.round() as u32,
                    _ => u32::from(*raw_value),
                }),
                _ => None,
            })
        };
        let (count, average) = (told(MISFIRES_NOW), told(MISFIRES_ON_AVERAGE));
        if count.is_none() && average.is_none() {
            return false;
        }
        let kept = &mut self.counts[place];
        let is_new = (count, average) != (kept.now, kept.average);
        if let (Some(before), Some(count)) = (kept.now, count) {
            // Fewer than before: the engine was started again, and its count
            // began with it.
            kept.grown += count.checked_sub(before).unwrap_or(count);
        }
        kept.now = count.or(kept.now);
        kept.average = average.or(kept.average);
        let is_due = kept
            .kept
            .map_or(true, |last| now.duration_since(last) >= KEPT_EVERY);
        if is_new && is_due {
            kept.kept = Some(now);
            self.changes.push(json!({
                "at_ms": now.duration_since(self.started).as_millis() as u64,
                "cylinder": place + 1,
                "count": kept.now,
                "average": kept.average,
            }));
        }
        true
    }

    fn mark(&self, place: usize) -> CylinderMark {
        let Count { now, average, .. } = self.counts[place];
        if now.is_none() && average.is_none() {
            let its = |one: &&Entry| one.asks == Asks::Cylinder(place);
            return match self.entries.iter().find(its) {
                Some(entry) if entry.is_dropped => CylinderMark::Silent,
                _ => CylinderMark::Waiting,
            };
        }
        match now >= Some(MISFIRES_FROM) || average > Some(0) {
            true => CylinderMark::Bad,
            false => CylinderMark::Good,
        }
    }

    fn readings(&self) -> Vec<CylinderReading> {
        let counts = self.counts.iter().enumerate();
        counts
            .map(|(place, count)| CylinderReading {
                number: place as u8 + 1,
                mark: self.mark(place),
                count: count.now,
                average: count.average,
                grown: count.grown,
            })
            .collect()
    }

    fn route_validation(&self) -> String {
        match self.synthetic {
            true => "SYNTHETIC".into(),
            false => "SOURCE_BACKED".into(),
        }
    }

    fn snapshot(&self, report_available: bool) -> MisfireSnapshot {
        let engine = |pid: u8| self.engine.get(&pid).copied();
        MisfireSnapshot {
            state: self.state,
            verdict: self.verdict,
            cylinders: self.readings(),
            rows: self.cylinders.rows.clone(),
            engine_speed: engine(ENGINE_SPEED),
            coolant: engine(COOLANT),
            road_speed: engine(ROAD_SPEED),
            load: engine(LOAD),
            watch_complete: self.watch_complete,
            route_validation: self.route_validation(),
            error: None,
            report_available,
        }
    }

    fn report(&self) -> Value {
        let monitors = &self.cylinders.monitors;
        json!({
            "schema": MISFIRE_SCHEMA,
            "schema_version": 1,
            "run_id": format!("misfire-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": MISFIRE_OPERATION,
            "safety_class": MISFIRE_SAFETY_CLASS,
            "standard": "SAE J1979 / ISO 15765-4, services 01 and 06, read-only",
            "route_validation": self.route_validation(),
            "validation": "the module's own counts as it gave them; which monitor is whose is SDD's own list; from how many on a cylinder is marked is this product's",
            "started_unix_ms": self.started_unix_ms,
            "lasted_ms": self.last_request.map_or(0, |last| last.duration_since(self.started).as_millis() as u64),
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "verdict": self.verdict,
            "watch_complete": self.watch_complete,
            "cylinders": self.readings(),
            "monitors": monitors.iter().map(|one| format!("0x{one:02X}")).collect::<Vec<_>>(),
            "engine_at_the_end": {
                "speed_rpm": self.engine.get(&ENGINE_SPEED),
                "coolant_c": self.engine.get(&COOLANT),
                "road_speed_kph": self.engine.get(&ROAD_SPEED),
                "load_percent": self.engine.get(&LOAD),
            },
            "changes": self.changes,
            "reads": self.entries.iter().filter_map(|entry| entry.record.as_ref()).collect::<Vec<_>>(),
        })
    }
}

/// One exchange as it was.
fn exchange(
    transaction: &PreparedDiagnosticTransaction,
    result: &Result<MongooseJ1979ReadResult, DiagnosticError>,
    trace: Option<&ExchangeTrace>,
) -> Value {
    let raw = result.as_ref().ok();
    json!({
        "request_hex": hex(transaction.encoded_payload()),
        "raw_response_hex": raw.map(|raw| hex(&raw.raw_diagnostic_response)),
        "pending_responses": raw.map_or(0, |raw| raw.pending_responses),
        "error": result.as_ref().err(),
        "adapter_trace": trace.or(raw.map(|raw| &raw.trace)).map(adapter_trace),
    })
}

/// SDD has no check for this engine, or it is not known which it is.
pub fn not_offered(reason: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The check for misfires cannot begin".into(),
        technical_details: Some(reason.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle() -> MisfireSnapshot {
    MisfireSnapshot {
        state: MisfireState::Idle,
        verdict: None,
        cylinders: Vec::new(),
        rows: Vec::new(),
        engine_speed: None,
        coolant: None,
        road_speed: None,
        load: None,
        watch_complete: None,
        route_validation: String::new(),
        error: None,
        report_available: false,
    }
}
