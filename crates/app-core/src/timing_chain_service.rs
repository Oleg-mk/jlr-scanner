//! SDD's check of an engine's timing chain (`ADR-0067`): how far it has
//! stretched, and how far the camshaft stands from where it was set.
//!
//! The engine's module names its software, for the two angles lie in another
//! place of its memory in every version of it; the engine is to run and to be
//! warm; then both are read, once. SDD asks for the name last. Here it is asked
//! first: where the software is not among those SDD knows the person is told so
//! at once, and warms no engine up for nothing.
//!
//! A place means what it does in that software alone. Where the cable was
//! taken up again there may be another car at its end, so whatever was told
//! over the link before is asked anew, the name first.
//!
//! One read at a time, no closer together than the live read allows itself
//! (`ADR-0022`). This owns the plan and the order; what the angles say is in
//! `diagnostic_session::timing_chain`, and the core's loop asks for one step at
//! a time.

use crate::live_read_service::{LIVE_READ_FLOOR, LIVE_READ_TIMEOUT};
use crate::module_read_service::{preparation_error, resolve_route};
use crate::read_record::{
    adapter_trace, exchange_record, read_record, text_of, ReadIdentity, ReadOutcome,
};
use crate::stop_start_service::prepare;
use crate::unix_ms;
use app_contracts::{
    AdapterInfo, CheckReading, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage,
    ModuleReadReport, TimingChainFinding, TimingChainHint, TimingChainMoment, TimingChainSnapshot,
    TimingChainState, TimingChainVerdict, VehicleContextInput,
};
use diagnostic_session::timing_chain::{
    against, angle, CarTimingChain, Measured, TimingChainPlaces, TimingChainReading,
};
use diagnostic_session::{vehicle_context, KnowledgeLibrary};
use mongoose_jlr::{ExchangeTrace, MongooseMemoryResult, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use uds_execution::{
    decode_memory_answer, decode_response, prepare_memory_read, DiagnosticTargetIdentity,
    MemoryAnswer, MemoryPlace, MemoryReadStep, NegativeResponseCode, PreparedMemoryRead,
    PreparedUdsTransaction, UdsReadOutcome, READ_DATA_BY_IDENTIFIER_CAPABILITY,
};

pub const TIMING_CHAIN_TIMEOUT: Duration = LIVE_READ_TIMEOUT;
pub const TIMING_CHAIN_SCHEMA: &str = "prowlone.timing-chain-check";
pub const TIMING_CHAIN_OPERATION: &str = "TIMING_CHAIN_CHECK";
pub const TIMING_CHAIN_SAFETY_CLASS: &str = "READ_ONLY";

/// Below this the engine is not running.
const ENGINE_RUNS_FROM: f64 = 300.0;
/// So long it is to have run before the angles are read: one that has only
/// just started has had no time to work them out.
const RUNS_FOR: Duration = Duration::from_secs(10);
/// What has failed so many times in a row is not asked again.
const FAILURES_BEFORE_DROP: u32 = 3;
/// A module that says nothing at all for so long is not there.
const SILENT_AFTER: Duration = Duration::from_secs(10);
/// The check is not left on by itself for longer than this: an engine takes
/// its time to warm up.
const LASTS_AT_MOST: Duration = Duration::from_secs(3600);

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

/// One ordinary read the run owes.
pub struct TimingChainDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
}

/// The reading of the two places, over the link their software was named on.
pub struct TimingChainMeasuring {
    pub link: u64,
    pub read: PreparedMemoryRead,
}

/// The run's next step.
pub enum TimingChainStep {
    Ask(Box<TimingChainDue>),
    Measure(Box<TimingChainMeasuring>),
    /// Too soon for another request.
    Rest,
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asks {
    /// What the software is called, by the place among the identifiers it is
    /// asked by.
    Name(usize),
    Speed,
    Coolant,
}

struct Entry {
    asks: Asks,
    route_validation: String,
    transaction: PreparedUdsTransaction,
    answer: Option<Vec<u8>>,
    failures: u32,
    is_dropped: bool,
    record: Option<ModuleReadReport>,
}

/// The software SDD knows the places of: by which entry it was named, and its
/// line.
#[derive(Clone, Copy)]
struct Known {
    entry: usize,
    line: usize,
}

struct Run {
    id: u64,
    state: TimingChainState,
    verdict: Option<TimingChainVerdict>,
    finding: Option<TimingChainFinding>,
    started: Instant,
    started_unix_ms: u64,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    car: CarTimingChain,
    entries: Vec<Entry>,
    /// The reading of every line of places there is.
    places: Vec<PreparedMemoryRead>,
    /// The link to the car everything known so far was told over.
    link: Option<u64>,
    known: Option<Known>,
    /// Since when the engine has been seen running.
    runs_since: Option<Instant>,
    /// The shaft's angle and the average, as they were read.
    angles: Option<(f64, f64)>,
    measured: Option<Measured>,
    failures: u32,
    readings_of_places: Vec<Value>,
    turn: usize,
    asked: u64,
    last_request: Option<Instant>,
    /// When the module last answered anything at all.
    heard: Instant,
    synthetic: bool,
}

#[derive(Default)]
pub struct TimingChainService {
    run: Option<Run>,
    last_report: Option<Value>,
    refusal: Option<DiagnosticError>,
}

impl TimingChainService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> TimingChainSnapshot {
        match &self.run {
            Some(run) => run.snapshot(self.last_report.is_some()),
            None => TimingChainSnapshot {
                error: self.refusal.clone(),
                ..idle()
            },
        }
    }

    /// No check begins, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> TimingChainSnapshot {
        self.run = None;
        self.last_report = None;
        self.refusal = Some(error);
        self.snapshot()
    }

    pub fn is_running(&self) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.state == TimingChainState::Running)
    }

    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        context: &VehicleContextInput,
        car: CarTimingChain,
        now: Instant,
    ) -> TimingChainSnapshot {
        match Run::plan(library, adapter, context, car, now) {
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
            .filter(|run| run.state == TimingChainState::Running)
    }

    pub fn next_step(&mut self, now: Instant) -> TimingChainStep {
        let Some(run) = self.running() else {
            return TimingChainStep::Ended;
        };
        if now.duration_since(run.started) >= LASTS_AT_MOST {
            self.finish(TimingChainVerdict::Ended);
            return TimingChainStep::Ended;
        }
        if run
            .last_request
            .is_some_and(|last| now.duration_since(last) < LIVE_READ_FLOOR)
        {
            return TimingChainStep::Rest;
        }
        run.last_request = Some(now);
        run.asked += 1;
        run.next(now)
    }

    /// What one read brought, and over which link to the car.
    pub fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
        synthetic: bool,
        link: u64,
        now: Instant,
    ) {
        let Some(run) = self.running() else {
            return;
        };
        run.synthetic |= synthetic;
        run.take_up(link);
        run.record(index, result, trace.as_ref(), now);
        self.end_where_it_ends(now);
    }

    /// What the reading of the two places brought.
    pub fn measure(
        &mut self,
        result: Result<MongooseMemoryResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
        synthetic: bool,
        now: Instant,
    ) {
        let Some(run) = self.running() else {
            return;
        };
        run.synthetic |= synthetic;
        run.measure(&result, trace.as_ref(), now);
        self.end_where_it_ends(now);
    }

    /// The places were not asked for: the link to the car is another one than
    /// the software was named on.
    pub fn ask_anew(&mut self) {
        if let Some(run) = self.running() {
            run.ask_anew();
        }
    }

    fn end_where_it_ends(&mut self, now: Instant) {
        let Some(run) = self.running() else {
            return;
        };
        if now.duration_since(run.heard) >= SILENT_AFTER {
            self.finish(TimingChainVerdict::NoAnswer);
        } else if let Some(finding) = run.says() {
            let has_answered = run.heard > run.started;
            run.finding = has_answered.then_some(finding);
            self.finish(match has_answered {
                true => TimingChainVerdict::Done,
                false => TimingChainVerdict::NoAnswer,
            });
        }
    }

    /// The check is over. Ending it twice changes nothing: the first word on
    /// how it ended stands.
    pub fn finish(&mut self, verdict: TimingChainVerdict) {
        if let Some(run) = self.running() {
            run.state = TimingChainState::Finished;
            run.verdict = Some(verdict);
            let report = (run.asked > 0).then(|| run.report());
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
        context: &VehicleContextInput,
        car: CarTimingChain,
        now: Instant,
    ) -> Result<Self, DiagnosticError> {
        let parts = &car.parts;
        let names = parts.software.iter().enumerate();
        let mut wanted: Vec<(Asks, u16)> = names
            .map(|(place, one)| (Asks::Name(place), one.identifier))
            .collect();
        wanted.push((Asks::Speed, parts.speed.identifier));
        wanted.push((Asks::Coolant, parts.coolant.identifier));
        let mut entries = Vec::new();
        for (asks, identifier) in wanted {
            let (transaction, route_validation) =
                prepare(library, context, &car.ecu_family, identifier)?;
            entries.push(Entry {
                asks,
                route_validation,
                transaction,
                answer: None,
                failures: 0,
                is_dropped: false,
                record: None,
            });
        }
        Ok(Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: TimingChainState::Running,
            verdict: None,
            finding: None,
            started: now,
            started_unix_ms: unix_ms(),
            context: context.clone(),
            adapter: adapter.cloned(),
            places: readings_of(library, context, &car)?,
            car,
            entries,
            link: None,
            known: None,
            runs_since: None,
            angles: None,
            measured: None,
            failures: 0,
            readings_of_places: Vec::new(),
            turn: 0,
            asked: 0,
            last_request: None,
            heard: now,
            synthetic: false,
        })
    }

    /// The name of the software first; then how the engine is, until it is as
    /// it should be; and then the two places.
    fn next(&mut self, now: Instant) -> TimingChainStep {
        let index = match self.known {
            None => self.next_name().unwrap_or_default(),
            Some(known) if self.is_ready(now) => {
                return TimingChainStep::Measure(Box::new(TimingChainMeasuring {
                    link: self.link.unwrap_or_default(),
                    read: self.places[known.line].clone(),
                }));
            }
            Some(_) => {
                self.turn += 1;
                let asks = match self.turn % 2 {
                    1 => Asks::Speed,
                    _ => Asks::Coolant,
                };
                let its = self.entries.iter().position(|one| one.asks == asks);
                its.unwrap_or_default()
            }
        };
        TimingChainStep::Ask(Box::new(TimingChainDue {
            index,
            ecu_family: self.car.ecu_family.clone(),
            transaction: self.entries[index].transaction.clone(),
        }))
    }

    /// The first thing the module is still to be asked its software by.
    fn next_name(&self) -> Option<usize> {
        self.entries.iter().position(|one| {
            matches!(one.asks, Asks::Name(_)) && one.answer.is_none() && !one.is_dropped
        })
    }

    /// Everything known is of the link it was told over.
    fn take_up(&mut self, link: u64) {
        if self.link.replace(link).is_some_and(|before| before != link) {
            self.ask_anew();
        }
    }

    fn ask_anew(&mut self) {
        self.known = None;
        self.runs_since = None;
        for entry in &mut self.entries {
            entry.answer = None;
            entry.failures = 0;
            entry.is_dropped = false;
        }
    }

    fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
        now: Instant,
    ) {
        let entry = &mut self.entries[index];
        let identity = ReadIdentity {
            context: &self.context,
            ecu_family: &self.car.ecu_family,
            operation: TIMING_CHAIN_OPERATION,
            route_validation: match self.synthetic {
                true => "SYNTHETIC",
                false => entry.route_validation.as_str(),
            },
            adapter: self.adapter.as_ref(),
        };
        let outcome = match &result {
            Ok(raw) => ReadOutcome::Answered(raw),
            Err(error) => ReadOutcome::Failed(error),
        };
        let record = read_record(identity, &entry.transaction, outcome, None, trace);
        entry.record = Some(record);
        let brought = result.ok().and_then(|raw| {
            self.heard = now;
            decode_response(&entry.transaction, &raw.raw_diagnostic_response).ok()
        });
        let is_refused = matches!(
            &brought,
            Some(Some(UdsReadOutcome::Negative(refusal)))
                if refusal.code == NegativeResponseCode::RequestOutOfRange
        );
        match brought.flatten() {
            Some(UdsReadOutcome::DataByIdentifier { data, .. }) if !data.is_empty() => {
                entry.failures = 0;
                entry.answer = Some(data);
            }
            _ => {
                entry.failures += 1;
                entry.is_dropped = is_refused || entry.failures >= FAILURES_BEFORE_DROP;
            }
        }
        match entry.asks {
            Asks::Name(place) => self.known = self.known_by(index, place),
            Asks::Speed => {
                let runs = self.reading(Asks::Speed).is_some_and(is_running);
                self.runs_since = self.runs_since.or(Some(now)).filter(|_| runs);
            }
            Asks::Coolant => {}
        }
    }

    /// Whether SDD knows the places of the software this entry has named.
    fn known_by(&self, entry: usize, place: usize) -> Option<Known> {
        let name = self.name_by(entry)?;
        let line = self.car.parts.software[place].line_of(&name)?;
        let line = usize::from(line);
        (line < self.places.len()).then_some(Known { entry, line })
    }

    fn name_by(&self, entry: usize) -> Option<String> {
        let name = text_of(self.entries[entry].answer.as_deref()?);
        (!name.is_empty()).then_some(name)
    }

    /// What the module calls its software: as SDD knows it, or as it was first
    /// told.
    fn software(&self) -> Option<String> {
        if let Some(known) = self.known {
            return self.name_by(known.entry);
        }
        (0..self.entries.len())
            .filter(|at| matches!(self.entries[*at].asks, Asks::Name(_)))
            .find_map(|at| self.name_by(at))
    }

    fn reading(&self, asks: Asks) -> Option<f64> {
        let reading: &TimingChainReading = match asks {
            Asks::Speed => &self.car.parts.speed,
            Asks::Coolant => &self.car.parts.coolant,
            Asks::Name(_) => return None,
        };
        let entry = self.entries.iter().find(|one| one.asks == asks)?;
        let bytes = entry.answer.as_deref()?;
        let bytes = bytes.get(..usize::from(reading.length))?;
        let whole = bytes
            .iter()
            .fold(0u64, |number, byte| number << 8 | u64::from(*byte));
        Some(whole as f64 * reading.scale + reading.offset)
    }

    fn is_warm(&self) -> Option<bool> {
        let coolant = self.reading(Asks::Coolant)?;
        Some(coolant >= self.car.parts.warm_from)
    }

    fn is_ready(&self, now: Instant) -> bool {
        let has_run = |since: Instant| now.duration_since(since) >= RUNS_FOR;
        self.runs_since.is_some_and(has_run)
            && self.reading(Asks::Speed).is_some_and(is_running)
            && self.is_warm() == Some(true)
    }

    fn measure(
        &mut self,
        result: &Result<MongooseMemoryResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
        now: Instant,
    ) {
        let Some(known) = self.known else {
            return;
        };
        let read = &self.places[known.line];
        let brought = result.as_ref().ok();
        let mut angles = Vec::new();
        for exchange in brought.iter().flat_map(|its| &its.exchanges) {
            let Some(answer) = &exchange.answer else {
                continue;
            };
            self.heard = now;
            let told = decode_memory_answer(read, exchange.step, answer);
            if let (MemoryReadStep::Place(_), Ok(MemoryAnswer::Bytes(bytes))) =
                (exchange.step, told)
            {
                angles.extend(angle(&self.car.parts, &bytes));
            }
        }
        let exchanges = brought.iter().flat_map(|its| &its.exchanges);
        let reading = json!({
            "software": self.software(),
            "exchanges": exchanges.map(|one| exchange_record(
                one.step.name(),
                &one.request,
                one.answer.as_deref(),
                &one.late,
                one.failure.as_deref(),
            )).collect::<Vec<_>>(),
            "session_left": brought.map(|its| its.session_left),
            "link_lost": brought.map(|its| its.link_lost),
            "error": result.as_ref().err(),
            "adapter_trace": trace.map(adapter_trace),
            "recorded_unix_ms": unix_ms(),
        });
        self.readings_of_places.push(reading);
        let [shift, average] = angles[..] else {
            // Before the next try the engine is asked anew how it is: it may
            // have been stopped.
            self.failures += 1;
            for entry in &mut self.entries {
                if !matches!(entry.asks, Asks::Name(_)) {
                    entry.answer = None;
                }
            }
            return;
        };
        self.angles = Some((shift, average));
        self.measured = Measured::of(&self.car.parts, shift, average);
    }

    /// What the check has found, as soon as it has.
    fn says(&self) -> Option<TimingChainFinding> {
        if self.angles.is_some() {
            let found = self
                .measured
                .map(|measured| measured.finding(&self.car.parts));
            return Some(found.unwrap_or(TimingChainFinding::NotBelievable));
        }
        if self.failures >= FAILURES_BEFORE_DROP {
            return Some(TimingChainFinding::NotTold);
        }
        if self.known.is_none() && self.next_name().is_none() {
            return Some(match self.software() {
                Some(_) => TimingChainFinding::UnknownSoftware,
                None => TimingChainFinding::NotTold,
            });
        }
        // Without these it is not known whether the numbers would be right.
        let mut its = self
            .entries
            .iter()
            .filter(|one| !matches!(one.asks, Asks::Name(_)));
        its.any(|one| one.is_dropped)
            .then_some(TimingChainFinding::NotTold)
    }

    fn hint(&self) -> Option<TimingChainHint> {
        if self.state != TimingChainState::Running {
            return None;
        }
        let speed = self.reading(Asks::Speed);
        Some(if speed.is_some_and(|speed| !is_running(speed)) {
            TimingChainHint::StartTheEngine
        } else if self.is_warm() == Some(false) {
            TimingChainHint::WarmUp
        } else {
            TimingChainHint::Hold
        })
    }

    fn route_validation(&self) -> String {
        match self.synthetic {
            true => "SYNTHETIC".into(),
            false => self.entries[0].route_validation.clone(),
        }
    }

    fn snapshot(&self, report_available: bool) -> TimingChainSnapshot {
        let parts = &self.car.parts;
        let nothing = [&parts.stretch.good, &parts.shift.good].map(|good| against(None, good));
        let [stretch, shift] = match &self.measured {
            Some(measured) => [measured.stretch(parts), measured.shift(parts)],
            None => nothing,
        };
        TimingChainSnapshot {
            state: self.state,
            verdict: self.verdict,
            finding: self.finding,
            stretch,
            shift,
            software: self.software(),
            is_known: match (self.known, self.finding) {
                (Some(_), _) => Some(true),
                (None, Some(TimingChainFinding::UnknownSoftware)) => Some(false),
                _ => None,
            },
            moment: TimingChainMoment {
                revs: at_least(self.reading(Asks::Speed), ENGINE_RUNS_FROM),
                coolant: at_least(self.reading(Asks::Coolant), parts.warm_from),
            },
            hint: self.hint(),
            route_validation: self.route_validation(),
            error: None,
            report_available,
        }
    }

    fn report(&self) -> Value {
        let said = self.snapshot(true);
        let lasted = self.last_request.map(|last| last - self.started);
        let limits = |reading: &CheckReading| json!({ "min": reading.min, "max": reading.max });
        json!({
            "schema": TIMING_CHAIN_SCHEMA,
            "schema_version": 1,
            "run_id": format!("timing-chain-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": TIMING_CHAIN_OPERATION,
            "safety_class": TIMING_CHAIN_SAFETY_CLASS,
            "route_validation": said.route_validation,
            "validation": "the module's own two angles, out of the places SDD gives for its software; the limits are SDD's",
            "started_unix_ms": self.started_unix_ms,
            "lasted_ms": lasted.unwrap_or_default().as_millis() as u64,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "ecu_family": self.car.ecu_family,
            "verdict": said.verdict,
            "finding": said.finding,
            "software": said.software,
            "is_known": said.is_known,
            "stretch": said.stretch.value,
            "shift": said.shift.value,
            "stretch_limits": limits(&said.stretch),
            "shift_limits": limits(&said.shift),
            "read_angles": self.angles.map(|(shift, average)| json!({ "shift": shift, "average": average })),
            "moment_at_the_end": said.moment,
            "reads": self.entries.iter().filter_map(|entry| entry.record.as_ref()).collect::<Vec<_>>(),
            "readings_of_places": self.readings_of_places,
        })
    }
}

/// Every line of places there is, as a reading of this car's module. One that
/// is no place refuses them all: the data are not as they were made.
fn readings_of(
    library: &KnowledgeLibrary,
    context: &VehicleContextInput,
    car: &CarTimingChain,
) -> Result<Vec<PreparedMemoryRead>, DiagnosticError> {
    let (resolution, _) = resolve_route(
        library,
        &vehicle_context(context),
        &car.ecu_family,
        READ_DATA_BY_IDENTIFIER_CAPABILITY,
    )?;
    let refused = |error: String| preparation_error(error);
    let length = car.parts.length;
    let reading = |places: &TimingChainPlaces| {
        let target = DiagnosticTargetIdentity::family(&car.ecu_family)
            .map_err(|error| refused(error.to_string()))?;
        let places = [&places.shift, &places.average]
            .map(|address| MemoryPlace::declared(address, length))
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| refused(error.to_string()))?;
        prepare_memory_read(&resolution, target, &places)
            .map_err(|error| refused(error.to_string()))
    };
    car.parts.places.iter().map(reading).collect()
}

fn is_running(speed: f64) -> bool {
    speed >= ENGINE_RUNS_FROM
}

/// A number of this moment and the least it is to be.
fn at_least(value: Option<f64>, min: f64) -> CheckReading {
    CheckReading {
        value,
        min: Some(min),
        max: None,
        fits: value.map(|value| value >= min),
    }
}

/// SDD has no check for this car, or it cannot be begun.
pub fn not_offered(reason: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The check of the timing chain cannot begin".into(),
        technical_details: Some(reason.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle() -> TimingChainSnapshot {
    TimingChainSnapshot {
        state: TimingChainState::Idle,
        verdict: None,
        finding: None,
        stretch: CheckReading::default(),
        shift: CheckReading::default(),
        software: None,
        is_known: None,
        moment: TimingChainMoment::default(),
        hint: None,
        route_validation: String::new(),
        error: None,
        report_available: false,
    }
}
