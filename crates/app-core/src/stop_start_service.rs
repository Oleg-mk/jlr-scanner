//! SDD's check of the stop-start system (`ADR-0055`): what keeps the engine
//! running, and a short drive that shows whether it stops by itself.
//!
//! The order is SDD's own. The car stands with its engine running until
//! nothing is in the way; it passes 16 km/h and is brought to a stop; the
//! engine is given ten seconds to stop, and with a manual gearbox five more
//! for the lever and the pedal; stopped, it is asked whether the ignition is
//! still on; and it is to start again by itself. Two things differ from SDD's
//! program: the steps follow the car and nobody presses anything on the way,
//! and an engine that ran on is told by what stood in the way at that moment.
//!
//! One read at a time, no closer together than the live read allows itself
//! (`ADR-0022`); once the car moves, the engine's speed and the road speed
//! every other time. This owns the plan and the trial; the core's loop asks
//! for one step at a time.

use crate::live_read_service::{LIVE_READ_FLOOR, LIVE_READ_TIMEOUT};
use crate::module_read_service::{hex, preparation_error, resolve_route};
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use app_contracts::{
    AdapterInfo, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage,
    ModuleReadReport, ProcedureWording, StopStartHindrance, StopStartLine, StopStartMark,
    StopStartNeed, StopStartPage, StopStartReading, StopStartSnapshot, StopStartStage,
    StopStartState, StopStartVerdict, VehicleContextInput,
};
use diagnostic_session::stop_start::{
    is_ignition_off, readable, said, CarCheck, StopStartAdvice, StopStartReason, StopStartRole,
    StopStartRow, POWER_MODE,
};
use diagnostic_session::{vehicle_context, KnowledgeLibrary};
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, prepare_read_only_transaction, DiagnosticTargetIdentity, NegativeResponseCode,
    PreparedUdsTransaction, ReadOnlyUdsIntent, UdsReadOutcome, READ_DATA_BY_IDENTIFIER_CAPABILITY,
};

pub const STOP_START_TIMEOUT: Duration = LIVE_READ_TIMEOUT;
pub const STOP_START_SCHEMA: &str = "prowlone.stop-start";
pub const STOP_START_OPERATION: &str = "STOP_START_CHECK";
pub const STOP_START_SAFETY_CLASS: &str = "READ_ONLY";

/// How long SDD gives the engine to stop once the car stands, and how much
/// longer where the driver has a lever and a pedal to see to.
const STOPS_WITHIN: Duration = Duration::from_secs(10);
const LEVER_AND_PEDAL: Duration = Duration::from_secs(5);
/// The car starts the engine by itself after 270 s at rest; with a little
/// over that it did not.
const RESTS_AT_MOST: Duration = Duration::from_secs(285);
/// A module that says nothing of the engine's speed for so long is not there.
const ENGINE_SILENT: Duration = Duration::from_secs(10);
/// The check is not left on by itself for longer than this.
const LASTS_AT_MOST: Duration = Duration::from_secs(1800);
/// After so many failures in a row an identifier is not asked for again.
const FAILURES_BEFORE_DROP: u32 = 3;

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

pub struct StopStartDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
}

/// The run's next step.
pub enum StopStartStep {
    Ask(Box<StopStartDue>),
    /// Too soon for another request.
    Rest,
    Ended,
}

/// One identifier of one module, whatever is told from it.
struct Entry {
    ecu_family: String,
    identifier: u16,
    route_validation: String,
    transaction: PreparedUdsTransaction,
    /// The last answer, and when it came.
    answer: Option<Vec<u8>>,
    heard: Option<Instant>,
    failures: u32,
    silent: bool,
    /// The record of the last request, as the live read keeps it.
    record: Option<ModuleReadReport>,
}

/// An answer that differs from the one before it, for the record.
struct Change {
    at_ms: u64,
    entry: usize,
    answer: String,
}

struct Run {
    id: u64,
    state: StopStartState,
    stage: StopStartStage,
    verdict: Option<StopStartVerdict>,
    started: Instant,
    started_unix_ms: u64,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    check: CarCheck,
    entries: Vec<Entry>,
    /// What each condition and each reason is read from, by their places;
    /// none where the request could not be planned.
    of_condition: Vec<Option<usize>>,
    of_reason: Vec<Option<usize>>,
    engine: usize,
    road: usize,
    power_mode: Option<usize>,
    /// Whose turn it is of the rest, and how many requests there were.
    cursor: usize,
    asked: u64,
    last_request: Option<Instant>,
    /// When the engine's module last said how fast the engine turns.
    engine_heard: Instant,
    top_speed: Option<f64>,
    in_the_way: Option<u32>,
    /// Since when the car stands; none while it moves.
    stands_since: Option<Instant>,
    stopped_after: Option<Duration>,
    rests_since: Option<Instant>,
    rested: Option<Duration>,
    /// What was in the way at any reading while the car stood after the drive.
    stood_in_the_way: BTreeSet<Place>,
    /// Once the check is over: what was in the way.
    kept: Vec<Place>,
    refused: Vec<(String, String)>,
    changes: Vec<Change>,
    steps: Vec<(u64, StopStartStage)>,
    synthetic: bool,
}

/// A condition or a reason, by its place in the check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    Condition(usize),
    Reason(usize),
}

#[derive(Default)]
pub struct StopStartService {
    run: Option<Run>,
    last_report: Option<Value>,
    refusal: Option<DiagnosticError>,
}

impl StopStartService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self, now: Instant) -> StopStartSnapshot {
        match &self.run {
            Some(run) => run.snapshot(now, self.last_report.is_some()),
            None => StopStartSnapshot {
                error: self.refusal.clone(),
                ..idle()
            },
        }
    }

    /// No check begins, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> StopStartSnapshot {
        self.run = None;
        self.last_report = None;
        self.refusal = Some(error);
        self.snapshot(Instant::now())
    }

    pub fn is_running(&self) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.state == StopStartState::Running)
    }

    /// Plan every read of the check. An identifier whose request cannot be
    /// planned is shown as one the car does not answer; without the engine's
    /// speed and the road speed there is nothing to begin.
    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        context: &VehicleContextInput,
        check: CarCheck,
        now: Instant,
    ) -> StopStartSnapshot {
        self.refusal = None;
        self.last_report = None;
        match Run::plan(library, adapter, context, check, now) {
            Ok(run) => self.run = Some(run),
            Err(error) => return self.refuse(error),
        }
        self.snapshot(now)
    }

    /// The modules that kept silent before the check are not asked.
    pub fn pass_over(&mut self, silent: &BTreeSet<String>) {
        let Some(run) = self.run.as_mut() else { return };
        let engine = run.entries[run.engine].ecu_family.clone();
        for entry in &mut run.entries {
            entry.silent |= entry.ecu_family != engine && silent.contains(&entry.ecu_family);
        }
    }

    pub fn next_step(&mut self, now: Instant) -> StopStartStep {
        let Some(run) = self.run.as_mut() else {
            return StopStartStep::Ended;
        };
        if run.state != StopStartState::Running {
            return StopStartStep::Ended;
        }
        if now.duration_since(run.started) >= LASTS_AT_MOST {
            self.finish(StopStartVerdict::Ended, now);
            return StopStartStep::Ended;
        }
        if run
            .last_request
            .is_some_and(|last| now.duration_since(last) < LIVE_READ_FLOOR)
        {
            return StopStartStep::Rest;
        }
        run.last_request = Some(now);
        let index = run.next_index();
        let entry = &run.entries[index];
        StopStartStep::Ask(Box::new(StopStartDue {
            index,
            ecu_family: entry.ecu_family.clone(),
            transaction: entry.transaction.clone(),
        }))
    }

    /// What one read brought, and what it changes in the trial.
    pub fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
        synthetic: bool,
        now: Instant,
    ) {
        let Some(run) = self.run.as_mut() else { return };
        if run.state != StopStartState::Running {
            return;
        }
        run.synthetic |= synthetic;
        run.record(index, result, trace.as_ref(), now);
        if let Some(verdict) = run.go_on(index, now) {
            self.finish(verdict, now);
        }
    }

    /// The check is over. Ending it twice changes nothing: the first word on
    /// how it ended stands.
    pub fn finish(&mut self, verdict: StopStartVerdict, now: Instant) {
        if let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == StopStartState::Running)
        {
            run.end(verdict, now);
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
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        context: &VehicleContextInput,
        check: CarCheck,
        now: Instant,
    ) -> Result<Self, DiagnosticError> {
        let mut entries: Vec<Entry> = Vec::new();
        let mut refused = Vec::new();
        let mut plan = |ecu_family: &str, identifier: u16| -> Result<usize, DiagnosticError> {
            let same = |entry: &Entry| {
                entry.identifier == identifier && entry.ecu_family.as_str() == ecu_family
            };
            if let Some(index) = entries.iter().position(same) {
                return Ok(index);
            }
            let (transaction, route_validation) = prepare(library, context, ecu_family, identifier)
                .inspect_err(|error| {
                    let reason = error.technical_details.clone();
                    refused.push((
                        format!("{ecu_family} 0x{identifier:04X}"),
                        reason.unwrap_or_else(|| error.message.clone()),
                    ));
                })?;
            entries.push(Entry {
                ecu_family: ecu_family.to_string(),
                identifier,
                route_validation,
                transaction,
                answer: None,
                heard: None,
                failures: 0,
                silent: false,
                record: None,
            });
            Ok(entries.len() - 1)
        };
        let of_role = |role: StopStartRole| {
            let found = check
                .conditions
                .iter()
                .find(|(_, one)| one.role == Some(role));
            found
                .map(|(family, one)| (family.clone(), one.identifier))
                .ok_or_else(|| preparation_error("the check names no such reading".into()))
        };
        let (engine_module, revs) = of_role(StopStartRole::EngineSpeed)?;
        let (road_module, speed) = of_role(StopStartRole::RoadSpeed)?;
        let engine = plan(&engine_module, revs)?;
        let road = plan(&road_module, speed)?;
        let of_condition = check
            .conditions
            .iter()
            .map(|(family, one)| plan(family, one.identifier).ok())
            .collect();
        let of_reason: Vec<Option<usize>> = check
            .reasons
            .iter()
            .map(|(family, one)| plan(family, one.identifier).ok())
            .collect();
        // The flags first: they say what the driver has to see to.
        let cursor = of_reason.iter().flatten().next().copied().unwrap_or(0);
        let power_mode = plan(&engine_module, POWER_MODE).ok();
        Ok(Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: StopStartState::Running,
            stage: StopStartStage::Standing,
            verdict: None,
            started: now,
            started_unix_ms: unix_ms(),
            context: context.clone(),
            adapter: adapter.cloned(),
            check,
            entries,
            of_condition,
            of_reason,
            engine,
            road,
            power_mode,
            cursor,
            asked: 0,
            last_request: None,
            engine_heard: now,
            top_speed: None,
            in_the_way: None,
            stands_since: Some(now),
            stopped_after: None,
            rests_since: None,
            rested: None,
            stood_in_the_way: BTreeSet::new(),
            kept: Vec::new(),
            refused,
            changes: Vec::new(),
            steps: vec![(0, StopStartStage::Standing)],
            synthetic: false,
        })
    }

    // -------------------------------------------------------- whose turn it is

    /// Everything in turn while the car stands before the drive. After that
    /// the engine's speed and the road speed every other time, the rest between
    /// them. The ignition is asked for while the engine rests, and not before.
    fn next_index(&mut self) -> usize {
        let turn = self.asked;
        self.asked += 1;
        let of_their_own = match self.stage {
            StopStartStage::Standing => [None, None],
            _ => [Some(self.engine), Some(self.road)],
        };
        if turn % 2 == 0 {
            if let Some(index) = of_their_own[(turn / 2 % 2) as usize] {
                return index;
            }
        }
        for _ in 0..self.entries.len() {
            let index = self.cursor;
            self.cursor = (self.cursor + 1) % self.entries.len();
            let has_a_turn = !of_their_own.contains(&Some(index))
                && (Some(index) != self.power_mode || self.stage == StopStartStage::Restarting);
            if has_a_turn && !self.entries[index].silent {
                return index;
            }
        }
        self.engine
    }

    // ----------------------------------------------------- what a read brought

    fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
        now: Instant,
    ) {
        let at_ms = millis(now.duration_since(self.started));
        let entry = &mut self.entries[index];
        let identity = ReadIdentity {
            context: &self.context,
            ecu_family: &entry.ecu_family,
            operation: STOP_START_OPERATION,
            route_validation: if self.synthetic {
                "SYNTHETIC"
            } else {
                entry.route_validation.as_str()
            },
            adapter: self.adapter.as_ref(),
        };
        let outcome = match &result {
            Ok(raw) => ReadOutcome::Answered(raw),
            Err(error) => ReadOutcome::Failed(error),
        };
        entry.record = Some(read_record(
            identity,
            &entry.transaction,
            outcome,
            None,
            trace,
        ));
        let brought = result
            .ok()
            .and_then(|raw| decode_response(&entry.transaction, &raw.raw_diagnostic_response).ok())
            .flatten();
        let data = match brought {
            Some(UdsReadOutcome::DataByIdentifier { data, .. }) => data,
            other => {
                entry.failures += 1;
                let has_none = matches!(
                    other,
                    Some(UdsReadOutcome::Negative(refusal))
                        if refusal.code == NegativeResponseCode::RequestOutOfRange
                );
                // The two the trial goes by are asked for as long as it lasts.
                if (has_none || entry.failures >= FAILURES_BEFORE_DROP)
                    && index != self.engine
                    && index != self.road
                {
                    entry.silent = true;
                    entry.answer = None;
                }
                return;
            }
        };
        entry.failures = 0;
        entry.heard = Some(now);
        if entry.answer.as_deref() != Some(data.as_slice()) {
            self.changes.push(Change {
                at_ms,
                entry: index,
                answer: hex(&data),
            });
        }
        entry.answer = Some(data);
        if index == self.engine {
            self.engine_heard = now;
        }
    }

    fn number(&self, place: usize) -> Option<f64> {
        let (_, condition) = &self.check.conditions[place];
        let answer = self.entries[self.of_condition[place]?].answer.as_deref()?;
        let counts = whole(answer.get(..usize::from(condition.length))?);
        Some(counts as f64 * condition.scale + condition.offset)
    }

    fn by_role(&self, role: StopStartRole) -> Option<f64> {
        let place = self
            .check
            .conditions
            .iter()
            .position(|(_, one)| one.role == Some(role))?;
        self.number(place)
    }

    /// Whether this flag is in the way of the engine's stop; none where its
    /// module has not said.
    fn flag(&self, place: usize) -> Option<bool> {
        let (_, reason) = &self.check.reasons[place];
        let answer = self.entries[self.of_reason[place]?].answer.as_deref()?;
        let is_set = whole(answer) & u64::from(reason.mask) != 0;
        Some(is_set != reason.set_for_stop)
    }

    /// The pedal that starts the engine again: once the engine rests, neither
    /// of its two places is in the way.
    fn starts_it(&self, place: usize) -> bool {
        let (_, reason) = &self.check.reasons[place];
        self.stage == StopStartStage::Restarting && reason.set_for_start != reason.set_for_stop
    }

    // ----------------------------------------------------------- what is judged

    fn need(&self, place: usize) -> StopStartNeed {
        let (_, condition) = &self.check.conditions[place];
        if condition.stopped.is_none() {
            return StopStartNeed::Within;
        }
        let engine = condition.role == Some(StopStartRole::EngineSpeed);
        // Once it has started again, it turns as it did.
        if engine && self.verdict == Some(StopStartVerdict::Works) {
            return StopStartNeed::Within;
        }
        match (self.stage, engine) {
            (StopStartStage::Standing | StopStartStage::Driving, true) => StopStartNeed::Within,
            (StopStartStage::Standing | StopStartStage::Driving, false) => StopStartNeed::Above,
            _ => StopStartNeed::Nought,
        }
    }

    fn mark_of_condition(&self, place: usize) -> StopStartMark {
        let (_, condition) = &self.check.conditions[place];
        if self.of_condition[place].map_or(true, |entry| self.entries[entry].silent) {
            return StopStartMark::Silent;
        }
        let Some(value) = self.number(place) else {
            return StopStartMark::Waiting;
        };
        let judged = |good: bool| match good {
            true => StopStartMark::Good,
            false => StopStartMark::Bad,
        };
        let engine = condition.role == Some(StopStartRole::EngineSpeed);
        match self.need(place) {
            StopStartNeed::Above => match value >= condition.min {
                true => StopStartMark::Good,
                false => StopStartMark::Waiting,
            },
            // In motion the engine turns as fast as it is asked to.
            StopStartNeed::Within if engine && self.stage == StopStartStage::Driving => {
                StopStartMark::Waiting
            }
            StopStartNeed::Within => judged((condition.min..=condition.max).contains(&value)),
            // It has not stopped yet, and that is a cross only once its time
            // is over.
            StopStartNeed::Nought => match self.verdict {
                Some(StopStartVerdict::NotStopped) => judged(value <= 0.0),
                _ if value <= 0.0 => StopStartMark::Good,
                _ => StopStartMark::Waiting,
            },
        }
    }

    /// Whether a flag in the way is a cross. While the car moves the modules
    /// ask for the engine as a matter of course, so what was said then is no
    /// word on a car that stands; and one SDD shows and does not count is
    /// counted once the car has been driven.
    fn counts(&self, place: usize) -> bool {
        let heard = self.of_reason[place].and_then(|entry| self.entries[entry].heard);
        let said_of_a_car_that_stands = match (self.stands_since, heard) {
            (Some(since), Some(heard)) => heard >= since,
            _ => false,
        };
        let (_, reason) = &self.check.reasons[place];
        said_of_a_car_that_stands
            && !(reason.not_counted && self.stage == StopStartStage::Standing)
            && !self.starts_it(place)
    }

    /// Of all the check asks for, what `these` says of: the driver's own
    /// first, then the conditions, then the car's.
    fn in_order(&self, these: impl Fn(Place) -> bool) -> Vec<Place> {
        let turn = |place: &usize| {
            let (_, reason) = &self.check.reasons[*place];
            self.check.rows.iter().position(|row| row.id == reason.row)
        };
        let mut reasons: Vec<usize> = (0..self.check.reasons.len()).collect();
        reasons.sort_by_key(turn);
        let by_driver =
            |place: &usize| turn(place).is_some_and(|row| self.check.rows[row].by_driver);
        let (drivers, cars): (Vec<usize>, Vec<usize>) = reasons.into_iter().partition(by_driver);
        drivers
            .into_iter()
            .map(Place::Reason)
            .chain((0..self.check.conditions.len()).map(Place::Condition))
            .chain(cars.into_iter().map(Place::Reason))
            .filter(|place| these(*place))
            .collect()
    }

    fn in_the_way(&self) -> Vec<Place> {
        self.in_order(|place| match place {
            Place::Condition(place) => self.mark_of_condition(place) == StopStartMark::Bad,
            Place::Reason(place) => self.flag(place) == Some(true) && self.counts(place),
        })
    }

    /// How many crosses those are: the conditions, and the lines.
    fn crosses(&self, places: &[Place]) -> u32 {
        let lines: BTreeSet<&str> = places
            .iter()
            .filter_map(|place| match place {
                Place::Reason(place) => Some(self.check.reasons[*place].1.row.as_str()),
                Place::Condition(_) => None,
            })
            .collect();
        let conditions = places
            .iter()
            .filter(|place| matches!(place, Place::Condition(_)))
            .count();
        (conditions + lines.len()) as u32
    }

    /// Everything was asked for once, whether or not it answered.
    fn is_looked_over(&self) -> bool {
        self.entries.iter().enumerate().all(|(index, entry)| {
            Some(index) == self.power_mode || entry.silent || entry.answer.is_some()
        })
    }

    // --------------------------------------------------------------- the trial

    /// What the read just recorded changes: the next step, or how it ended.
    fn go_on(&mut self, index: usize, now: Instant) -> Option<StopStartVerdict> {
        if now.duration_since(self.engine_heard) >= ENGINE_SILENT {
            return Some(StopStartVerdict::NoAnswer);
        }
        let revs = self.by_role(StopStartRole::EngineSpeed);
        let speed = self.by_role(StopStartRole::RoadSpeed);
        if index == self.road {
            let reached = self
                .top_speed
                .unwrap_or_default()
                .max(speed.unwrap_or_default());
            self.top_speed = Some(reached);
        }
        if index == self.road {
            match speed {
                Some(speed) if speed <= 0.0 => {
                    self.stands_since.get_or_insert(now);
                }
                // It moves, or moved off before the engine's time was over:
                // that is given again at the next stop.
                Some(_) => {
                    self.stands_since = None;
                    self.stood_in_the_way.clear();
                }
                None => {}
            }
        }
        match self.stage {
            StopStartStage::Standing | StopStartStage::Driving => {
                self.follow(speed, now);
                None
            }
            StopStartStage::Stopping => self.wait_for_the_stop(revs, now),
            StopStartStage::Restarting => self.go_on_resting(index, revs, now),
        }
    }

    /// Before the engine's turn comes the step is where the car is: it
    /// stands, it moves, or it has passed the speed asked for.
    fn follow(&mut self, speed: Option<f64>, now: Instant) {
        let is_at = if speed.is_some_and(|speed| speed >= self.speed_needed()) {
            StopStartStage::Stopping
        } else if self.stands_since.is_none() {
            StopStartStage::Driving
        } else {
            StopStartStage::Standing
        };
        if is_at != self.stage {
            self.goes_to(is_at, now);
        }
        if is_at == StopStartStage::Standing && self.is_looked_over() {
            self.in_the_way = Some(self.crosses(&self.in_the_way()));
        }
    }

    fn wait_for_the_stop(&mut self, revs: Option<f64>, now: Instant) -> Option<StopStartVerdict> {
        let stood = now.duration_since(self.stands_since?);
        if revs.is_some_and(|revs| revs <= 0.0) {
            self.stopped_after = Some(stood);
            self.rests_since = Some(now);
            self.goes_to(StopStartStage::Restarting, now);
            // Whose doing it is, the ignition says: it is asked for next.
            self.cursor = self.power_mode.unwrap_or(self.cursor);
            return None;
        }
        self.stood_in_the_way.extend(self.in_the_way());
        (stood >= self.stands_at_most()).then_some(StopStartVerdict::NotStopped)
    }

    fn go_on_resting(
        &mut self,
        index: usize,
        revs: Option<f64>,
        now: Instant,
    ) -> Option<StopStartVerdict> {
        let rests = now.duration_since(self.rests_since?);
        self.rested = Some(rests);
        if Some(index) == self.power_mode {
            let answer = self.entries[index].answer.as_deref();
            if answer.is_some_and(is_ignition_off) {
                return Some(StopStartVerdict::IgnitionOff);
            }
        }
        if revs.is_some_and(|revs| revs >= self.idles_from()) {
            return Some(StopStartVerdict::Works);
        }
        (rests >= RESTS_AT_MOST).then_some(StopStartVerdict::NotStarted)
    }

    fn goes_to(&mut self, stage: StopStartStage, now: Instant) {
        self.stage = stage;
        self.steps
            .push((millis(now.duration_since(self.started)), stage));
    }

    fn end(&mut self, verdict: StopStartVerdict, now: Instant) {
        let now_in_the_way = self.in_the_way();
        self.kept = match verdict {
            StopStartVerdict::Works | StopStartVerdict::IgnitionOff => Vec::new(),
            // What let go just before the end stood in the way all the same.
            StopStartVerdict::NotStopped if now_in_the_way.is_empty() => {
                self.in_order(|place| self.stood_in_the_way.contains(&place))
            }
            _ => now_in_the_way,
        };
        if let Some(since) = self.rests_since {
            self.rested = Some(now.duration_since(since));
        }
        self.verdict = Some(verdict);
        self.state = StopStartState::Finished;
    }

    fn stands_at_most(&self) -> Duration {
        match self.check.automatic {
            true => STOPS_WITHIN,
            false => STOPS_WITHIN + LEVER_AND_PEDAL,
        }
    }

    fn limit(&self, role: StopStartRole) -> f64 {
        self.check
            .conditions
            .iter()
            .find(|(_, one)| one.role == Some(role))
            .map_or(0.0, |(_, one)| one.min)
    }

    fn speed_needed(&self) -> f64 {
        self.limit(StopStartRole::RoadSpeed)
    }

    fn idles_from(&self) -> f64 {
        self.limit(StopStartRole::EngineSpeed)
    }

    // --------------------------------------------------------------- what is said

    fn readings(&self) -> Vec<StopStartReading> {
        let conditions = self.check.conditions.iter().enumerate();
        conditions
            .map(|(place, (_, condition))| StopStartReading {
                id: condition.id.clone(),
                name: said(&condition.name),
                value: self.number(place),
                unit: condition.unit.clone(),
                min: condition.min,
                max: condition.max,
                need: self.need(place),
                mark: self.mark_of_condition(place),
            })
            .collect()
    }

    fn lines(&self) -> Vec<StopStartLine> {
        let line = |row: &StopStartRow| {
            let its: Vec<usize> = (0..self.check.reasons.len())
                .filter(|place| self.check.reasons[*place].1.row == row.id)
                .collect();
            let asks: Vec<usize> = its
                .iter()
                .copied()
                .filter(|place| self.flag(*place) == Some(true))
                .collect();
            let mark = if asks.iter().any(|place| self.counts(*place)) {
                StopStartMark::Bad
            } else if asks.iter().any(|place| !self.starts_it(*place)) {
                StopStartMark::Waiting
            } else if its.iter().any(|place| self.flag(*place).is_some()) {
                StopStartMark::Good
            } else if its.iter().all(|place| {
                self.of_reason[*place].map_or(true, |entry| self.entries[entry].silent)
            }) {
                StopStartMark::Silent
            } else {
                StopStartMark::Waiting
            };
            // The reasons with names of their own say it; where there is none,
            // the line's own words do.
            let mut says: Vec<ProcedureWording> = Vec::new();
            for place in &asks {
                if let Some(name) = &self.check.reasons[*place].1.name {
                    let name = said(name);
                    if !says.contains(&name) {
                        says.push(name);
                    }
                }
            }
            if says.is_empty() {
                match mark {
                    _ if !asks.is_empty() => says.push(said(&row.bad)),
                    StopStartMark::Good => says.push(said(&row.good)),
                    _ => {}
                }
            }
            StopStartLine {
                id: row.id.clone(),
                by_driver: row.by_driver,
                name: said(&row.name),
                says,
                mark,
            }
        };
        self.check.rows.iter().map(line).collect()
    }

    /// What is in the way, each advice once with all it is about. The engine's
    /// module tells of a whole line that something in it asks for the engine,
    /// another module or another answer tells what: once that is known, the
    /// general advice on the line is not told beside it.
    fn hindrances(&self, places: &[Place]) -> Vec<StopStartHindrance> {
        let reason_at = |place: &Place| match place {
            Place::Reason(place) => Some(&self.check.reasons[*place].1),
            Place::Condition(_) => None,
        };
        let is_told_by_another = |at: usize, reason: &StopStartReason| {
            reason.name.is_none()
                && places.iter().enumerate().any(|(other, place)| {
                    reason_at(place).is_some_and(|one| {
                        one.row == reason.row && (one.name.is_some() || other < at)
                    })
                })
        };
        let mut told: Vec<(&StopStartAdvice, StopStartHindrance)> = Vec::new();
        for (at, place) in places.iter().enumerate() {
            let (name, own_name, advice) = match place {
                Place::Condition(place) => {
                    let condition = &self.check.conditions[*place].1;
                    (&condition.name, None, &condition.advice)
                }
                Place::Reason(place) => {
                    let reason = &self.check.reasons[*place].1;
                    let row = self.check.rows.iter().find(|row| row.id == reason.row);
                    match row {
                        Some(row) if !is_told_by_another(at, reason) => {
                            (&row.name, reason.name.as_ref(), &reason.advice)
                        }
                        _ => continue,
                    }
                }
            };
            // Nothing is to be done about a number the trial itself brings.
            if advice.says.is_none() && advice.steps.is_empty() {
                continue;
            }
            let known = told.iter().position(|(one, _)| *one == advice);
            let known = known.unwrap_or_else(|| {
                let hindrance = StopStartHindrance {
                    names: Vec::new(),
                    reasons: Vec::new(),
                    says: advice.says.as_ref().map(said),
                    steps: advice.steps.iter().map(said).collect(),
                    page: advice.page.as_deref().and_then(page),
                };
                told.push((advice, hindrance));
                told.len() - 1
            });
            let hindrance = &mut told[known].1;
            let once = |words: &mut Vec<ProcedureWording>, one: ProcedureWording| {
                if !words.contains(&one) {
                    words.push(one);
                }
            };
            once(&mut hindrance.names, said(name));
            if let Some(own_name) = own_name {
                once(&mut hindrance.reasons, said(own_name));
            }
        }
        told.into_iter().map(|(_, one)| one).collect()
    }

    fn told_hindrances(&self) -> Vec<StopStartHindrance> {
        match self.state {
            StopStartState::Finished => self.hindrances(&self.kept),
            // In motion nobody is to read what to do about the climate.
            _ if self.stands_since.is_some() => self.hindrances(&self.in_the_way()),
            _ => Vec::new(),
        }
    }

    fn route_validation(&self) -> String {
        if self.synthetic {
            return "SYNTHETIC".into();
        }
        self.entries[self.engine].route_validation.clone()
    }

    fn snapshot(&self, now: Instant, report_available: bool) -> StopStartSnapshot {
        let is_running = self.state == StopStartState::Running;
        let stood = match (self.stopped_after, self.stands_since, self.verdict) {
            (Some(after), _, _) => Some(after),
            (None, Some(since), None) => Some(now.duration_since(since)),
            (None, Some(_), Some(StopStartVerdict::NotStopped)) => Some(self.stands_at_most()),
            _ => None,
        };
        let rested = match self.rests_since {
            Some(since) if is_running => Some(now.duration_since(since)),
            _ => self.rested,
        };
        StopStartSnapshot {
            state: self.state,
            stage: self.stage,
            verdict: self.verdict,
            automatic: self.check.automatic,
            readings: self.readings(),
            lines: self.lines(),
            hindrances: self.told_hindrances(),
            in_the_way: self.in_the_way,
            speed_needed: self.speed_needed(),
            top_speed: self.top_speed,
            stand_limit_ms: millis(self.stands_at_most()) as u32,
            stood_ms: stood.map(|stood| millis(stood) as u32),
            stopped_after_ms: self.stopped_after.map(|after| millis(after) as u32),
            rested_ms: rested.map(|rested| millis(rested) as u32),
            route_validation: self.route_validation(),
            error: None,
            report_available,
        }
    }

    fn report(&self) -> Value {
        let of = |entry: Option<usize>| {
            entry.map(|entry| {
                let entry = &self.entries[entry];
                format!("{} 0x{:04X}", entry.ecu_family, entry.identifier)
            })
        };
        let kept: BTreeSet<Place> = self.kept.iter().copied().collect();
        let conditions = self.check.conditions.iter().enumerate();
        let reasons = self.check.reasons.iter().enumerate();
        json!({
            "schema": STOP_START_SCHEMA,
            "schema_version": 1,
            "run_id": format!("stop-start-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": STOP_START_OPERATION,
            "safety_class": STOP_START_SAFETY_CLASS,
            "route_validation": self.route_validation(),
            "validation": "SDD's own conditions, limits and flags; every answer as it came is with the time it changed",
            "started_unix_ms": self.started_unix_ms,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "automatic": self.check.automatic,
            "verdict": self.verdict,
            "hindrances": self.told_hindrances(),
            "steps": self.steps.iter().map(|(at, stage)| json!({ "at_ms": at, "stage": stage })).collect::<Vec<_>>(),
            "top_speed_kph": self.top_speed,
            "in_the_way_before_the_drive": self.in_the_way,
            "stopped_after_ms": self.stopped_after.map(millis),
            "rested_ms": self.rested.map(millis),
            "conditions": conditions.map(|(place, (_, one))| json!({
                "id": one.id,
                "name": one.name.eng,
                "read_from": of(self.of_condition[place]),
                "value": self.number(place),
                "unit": one.unit,
                "min": one.min,
                "max": one.max,
                "was_in_the_way": kept.contains(&Place::Condition(place)),
            })).collect::<Vec<_>>(),
            "reasons": reasons.map(|(place, (_, one))| json!({
                "id": one.id,
                "read_from": of(self.of_reason[place]),
                "asks_for_the_engine": self.flag(place),
                "was_in_the_way": kept.contains(&Place::Reason(place)),
            })).collect::<Vec<_>>(),
            "changes": self.changes.iter().map(|change| json!({
                "at_ms": change.at_ms,
                "read_from": of(Some(change.entry)),
                "answer": change.answer,
            })).collect::<Vec<_>>(),
            "reads": self.entries.iter().filter_map(|entry| entry.record.as_ref()).collect::<Vec<_>>(),
            "not_planned": self.refused.iter().map(|(what, reason)| json!({
                "read_from": what,
                "reason": reason,
            })).collect::<Vec<_>>(),
        })
    }
}

/// One read of a check: an identifier of one module.
pub(crate) fn prepare(
    library: &KnowledgeLibrary,
    context: &VehicleContextInput,
    ecu_family: &str,
    identifier: u16,
) -> Result<(PreparedUdsTransaction, String), DiagnosticError> {
    let (resolution, route_validation) = resolve_route(
        library,
        &vehicle_context(context),
        ecu_family,
        READ_DATA_BY_IDENTIFIER_CAPABILITY,
    )?;
    let target = DiagnosticTargetIdentity::family(ecu_family)
        .map_err(|error| preparation_error(error.to_string()))?;
    let intent = ReadOnlyUdsIntent::read_data_by_identifier(target, identifier);
    prepare_read_only_transaction(&resolution, intent, &[readable(identifier)])
        .map(|transaction| (transaction, route_validation))
        .map_err(|error| preparation_error(error.to_string()))
}

/// The bytes as one number, the first the highest.
fn whole(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0, |number, byte| number << 8 | u64::from(*byte))
}

fn page(name: &str) -> Option<StopStartPage> {
    match name {
        "BATTERY" => Some(StopStartPage::Battery),
        "FAULTS" => Some(StopStartPage::Faults),
        "CONFIGURATION" => Some(StopStartPage::Configuration),
        _ => None,
    }
}

/// SDD has no check for this car, or it is not known which.
pub fn not_offered(reason: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The stop-start check cannot begin".into(),
        technical_details: Some(reason.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle() -> StopStartSnapshot {
    StopStartSnapshot {
        state: StopStartState::Idle,
        stage: StopStartStage::Standing,
        verdict: None,
        automatic: false,
        readings: Vec::new(),
        lines: Vec::new(),
        hindrances: Vec::new(),
        in_the_way: None,
        speed_needed: 0.0,
        top_speed: None,
        stand_limit_ms: 0,
        stood_ms: None,
        stopped_after_ms: None,
        rested_ms: None,
        route_validation: String::new(),
        error: None,
        report_available: false,
    }
}

fn millis(time: Duration) -> u64 {
    time.as_millis() as u64
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}
