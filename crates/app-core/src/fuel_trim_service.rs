//! SDD's check of the mixture an engine burns (`ADR-0058`): how much fuel the
//! engine's module has to add or to take away.
//!
//! What is asked for is SDD's, and so are the limits. An older engine keeps a
//! number for every load, or for every load and speed, and gives them all at
//! once, at rest too. A newer one tells the number for the load it is under,
//! and SDD asks for it at idle. Here it is asked at 2,000 revolutions as well:
//! a leak in the intake weighs the most at idle, and too little fuel is felt
//! where much of it is burnt. And one glance is not gone by, for the number of
//! the moment swings about: what is told while everything is as it should be
//! is averaged.
//!
//! One read at a time, no closer together than the live read allows itself
//! (`ADR-0022`). This owns the plan and the measuring; what the numbers say is
//! in `fuel_trim_finding`, and the core's loop asks for one step at a time.

use crate::fuel_trim_finding::{apart, mark_of, Limits, Numbers, Said};
use crate::live_read_service::{LIVE_READ_FLOOR, LIVE_READ_TIMEOUT};
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use crate::stop_start_service::prepare;
use app_contracts::{
    AdapterInfo, CheckReading, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage,
    FuelTrimFigure, FuelTrimHint, FuelTrimLead, FuelTrimLimits, FuelTrimMark, FuelTrimMoment,
    FuelTrimPlace, FuelTrimRow as ShownRow, FuelTrimSnapshot, FuelTrimSpeeds, FuelTrimState,
    FuelTrimValue, FuelTrimVerdict, ModuleReadReport, ProcedureWording, VehicleContextInput,
};
use diagnostic_session::fuel_trim::{
    read_map, read_speeds, tenths, CarFuelTrim, FuelTrimKept, FuelTrimMap, FuelTrimRange,
    FuelTrimRevs, FuelTrimRole, FuelTrimRow, FuelTrimRunning, FuelTrimTold, FuelTrimWhere, Kept,
};
use diagnostic_session::misfire::Cylinders;
use diagnostic_session::KnowledgeLibrary;
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, NegativeResponseCode, PreparedUdsTransaction, UdsReadOutcome,
};

pub const FUEL_TRIM_TIMEOUT: Duration = LIVE_READ_TIMEOUT;
pub const FUEL_TRIM_SCHEMA: &str = "prowlone.fuel-trim-check";
pub const FUEL_TRIM_OPERATION: &str = "FUEL_TRIM_CHECK";
pub const FUEL_TRIM_SAFETY_CLASS: &str = "READ_ONLY";

/// The revs the engine is measured at, and for how long: at idle, and at
/// speed. The foot does not hold them to the letter.
const MEASURED_AT: [(FuelTrimRange, Duration); 2] = [
    (
        FuelTrimRange {
            min: ENGINE_RUNS_FROM,
            max: 1100.0,
        },
        Duration::from_secs(20),
    ),
    (
        FuelTrimRange {
            min: 1750.0,
            max: 2250.0,
        },
        Duration::from_secs(30),
    ),
];
/// Below this the engine is not running.
const ENGINE_RUNS_FROM: f64 = 300.0;
/// So long after the revs have come right the mixture still follows the pedal.
const SETTLES_IN: Duration = Duration::from_secs(3);
/// After so many failures in a row what was never answered is not asked again.
const FAILURES_BEFORE_DROP: u32 = 3;
/// A module that says nothing at all for so long is not there.
const SILENT_AFTER: Duration = Duration::from_secs(10);
/// The check is not left on by itself for longer than this: an engine takes
/// its time to warm up.
const LASTS_AT_MOST: Duration = Duration::from_secs(3600);

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

pub struct FuelTrimDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
}

/// The run's next step.
pub enum FuelTrimStep {
    Ask(Box<FuelTrimDue>),
    /// Too soon for another request.
    Rest,
    Ended,
}

/// What a request is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asks {
    /// A number of this moment.
    Reading(FuelTrimRole),
    /// What is done to the fuel of one row of cylinders, by its place: at this
    /// moment, and as learned.
    Now(usize),
    Learned(usize),
    /// A part of the engine's memory.
    Memory,
}

struct Entry {
    asks: Asks,
    identifier: u16,
    route_validation: String,
    transaction: PreparedUdsTransaction,
    answer: Option<Vec<u8>>,
    failures: u32,
    is_dropped: bool,
    record: Option<ModuleReadReport>,
}

#[derive(Clone, Copy, Default)]
struct Mean {
    sum: f64,
    count: u32,
}

impl Mean {
    fn add(&mut self, value: f64) {
        self.sum += value;
        self.count += 1;
    }

    fn told(&self) -> Option<f64> {
        (self.count > 0).then(|| tenths(self.sum / f64::from(self.count)))
    }
}

/// What was told of each row of cylinders at one speed, and for how long the
/// engine has kept it.
#[derive(Clone, Default)]
struct Measured {
    now: Vec<Mean>,
    learned: Vec<Mean>,
    lasted: Duration,
}

struct Run {
    id: u64,
    state: FuelTrimState,
    verdict: Option<FuelTrimVerdict>,
    started: Instant,
    started_unix_ms: u64,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    car: CarFuelTrim,
    /// The numbers of the cylinders in each row, where the data say them.
    cylinders: Vec<Vec<u8>>,
    entries: Vec<Entry>,
    /// Of an engine's memory, what is still to be read.
    due: BTreeSet<usize>,
    measured: [Measured; 2],
    /// Which of the two it is now; past them when both are done.
    stage: usize,
    hint: FuelTrimHint,
    /// Since when everything is as it should be, and when that was last seen.
    fits_since: Option<Instant>,
    seen: Instant,
    turn: usize,
    asked: u64,
    last_request: Option<Instant>,
    /// When the module last answered anything at all.
    heard: Instant,
    synthetic: bool,
}

#[derive(Default)]
pub struct FuelTrimService {
    run: Option<Run>,
    last_report: Option<Value>,
    refusal: Option<DiagnosticError>,
}

impl FuelTrimService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> FuelTrimSnapshot {
        match &self.run {
            Some(run) => run.snapshot(self.last_report.is_some()),
            None => FuelTrimSnapshot {
                error: self.refusal.clone(),
                ..idle()
            },
        }
    }

    /// No check begins, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> FuelTrimSnapshot {
        self.run = None;
        self.last_report = None;
        self.refusal = Some(error);
        self.snapshot()
    }

    pub fn is_running(&self) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.state == FuelTrimState::Running)
    }

    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        context: &VehicleContextInput,
        car: CarFuelTrim,
        cylinders: Option<Cylinders>,
        now: Instant,
    ) -> FuelTrimSnapshot {
        match Run::plan(library, adapter, context, car, cylinders, now) {
            Ok(run) => {
                self.refusal = None;
                self.last_report = None;
                self.run = Some(run);
                self.snapshot()
            }
            Err(error) => self.refuse(error),
        }
    }

    pub fn next_step(&mut self, now: Instant) -> FuelTrimStep {
        let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == FuelTrimState::Running)
        else {
            return FuelTrimStep::Ended;
        };
        if now.duration_since(run.started) >= LASTS_AT_MOST {
            self.finish(FuelTrimVerdict::Ended);
            return FuelTrimStep::Ended;
        }
        if run
            .last_request
            .is_some_and(|last| now.duration_since(last) < LIVE_READ_FLOOR)
        {
            return FuelTrimStep::Rest;
        }
        run.last_request = Some(now);
        let index = run.next_index();
        FuelTrimStep::Ask(Box::new(FuelTrimDue {
            index,
            ecu_family: run.car.ecu_family.clone(),
            transaction: run.entries[index].transaction.clone(),
        }))
    }

    /// What one read brought.
    pub fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
        synthetic: bool,
        now: Instant,
    ) {
        let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == FuelTrimState::Running)
        else {
            return;
        };
        run.synthetic |= synthetic;
        run.record(index, result, trace.as_ref(), now);
        if now.duration_since(run.heard) >= SILENT_AFTER {
            self.finish(FuelTrimVerdict::NoAnswer);
        } else if run.is_done() {
            let has_answered = run.heard > run.started;
            self.finish(match has_answered {
                true => FuelTrimVerdict::Done,
                false => FuelTrimVerdict::NoAnswer,
            });
        }
    }

    /// The check is over. Ending it twice changes nothing: the first word on
    /// how it ended stands.
    pub fn finish(&mut self, verdict: FuelTrimVerdict) {
        if let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == FuelTrimState::Running)
        {
            run.state = FuelTrimState::Finished;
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
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        context: &VehicleContextInput,
        car: CarFuelTrim,
        cylinders: Option<Cylinders>,
        now: Instant,
    ) -> Result<Self, DiagnosticError> {
        let readings = car.kind.readings.iter();
        let readings = readings.map(|one| (Asks::Reading(one.role), one.identifier));
        let (wanted, rows): (Vec<(Asks, u16)>, usize) = match &car.kind.told {
            FuelTrimTold::Running(told) => {
                let of_a_row = |(row, its): (usize, &FuelTrimRow)| {
                    [(Asks::Now(row), its.now), (Asks::Learned(row), its.learned)]
                };
                let rows = told.rows.iter().enumerate().flat_map(of_a_row);
                (readings.chain(rows).collect(), told.rows.len())
            }
            FuelTrimTold::Kept(kept) => {
                let its = identifiers_of(kept).into_iter();
                let its = its.map(|one| (Asks::Memory, one));
                (its.chain(readings).collect(), kept.before.rows.len())
            }
        };
        let mut entries = Vec::new();
        for (asks, identifier) in wanted {
            let (transaction, route_validation) =
                prepare(library, context, &car.ecu_family, identifier)?;
            entries.push(Entry {
                asks,
                identifier,
                route_validation,
                transaction,
                answer: None,
                failures: 0,
                is_dropped: false,
                record: None,
            });
        }
        let nothing = Measured {
            now: vec![Mean::default(); rows],
            learned: vec![Mean::default(); rows],
            lasted: Duration::ZERO,
        };
        Ok(Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: FuelTrimState::Running,
            verdict: None,
            started: now,
            started_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64),
            context: context.clone(),
            adapter: adapter.cloned(),
            cylinders: cylinders.map_or(Vec::new(), |one| in_rows(&one)),
            car,
            due: (0..entries.len()).collect(),
            entries,
            measured: [nothing.clone(), nothing],
            stage: 0,
            hint: FuelTrimHint::StartTheEngine,
            fits_since: None,
            seen: now,
            turn: 0,
            asked: 0,
            last_request: None,
            heard: now,
            synthetic: false,
        })
    }

    fn running(&self) -> Option<&FuelTrimRunning> {
        match &self.car.kind.told {
            FuelTrimTold::Running(told) => Some(told),
            FuelTrimTold::Kept(_) => None,
        }
    }

    fn kept(&self) -> Option<&FuelTrimKept> {
        match &self.car.kind.told {
            FuelTrimTold::Kept(kept) => Some(kept),
            FuelTrimTold::Running(_) => None,
        }
    }

    /// A memory is read through once. While the engine runs every other
    /// request is for its speed, and the rest goes in turn.
    fn next_index(&mut self) -> usize {
        self.asked += 1;
        let first = self.due.first().copied().unwrap_or_default();
        if self.kept().is_some() {
            return first;
        }
        let of_speed = Asks::Reading(FuelTrimRole::EngineSpeed);
        let (speed, others): (Vec<usize>, Vec<usize>) = (0..self.entries.len())
            .filter(|at| !self.entries[*at].is_dropped)
            .partition(|at| self.entries[*at].asks == of_speed);
        let turn = self.turn;
        self.turn += 1;
        match (speed.first(), others.len()) {
            (Some(speed), 0) => *speed,
            (Some(speed), _) if turn % 2 == 0 => *speed,
            (_, 0) => first,
            (_, count) => others[turn / 2 % count],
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
        let asks = entry.asks;
        let identity = ReadIdentity {
            context: &self.context,
            ecu_family: &self.car.ecu_family,
            operation: FUEL_TRIM_OPERATION,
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
        let told = match brought.flatten() {
            Some(UdsReadOutcome::DataByIdentifier { data, .. }) if !data.is_empty() => Some(data),
            _ => None,
        };
        let Some(data) = told else {
            entry.failures += 1;
            if is_refused || entry.failures >= FAILURES_BEFORE_DROP {
                entry.is_dropped = entry.answer.is_none();
                self.due.remove(&index);
            }
            return;
        };
        entry.failures = 0;
        entry.answer = Some(data);
        self.due.remove(&index);
        if self.running().is_some() {
            self.measure(asks, now);
        }
    }

    /// A number was told while the engine runs: whether everything is as it
    /// should be, and, once it has been for a while, what it adds to the
    /// average.
    fn measure(&mut self, asks: Asks, now: Instant) {
        if self.stage >= MEASURED_AT.len() {
            return;
        }
        if let Asks::Reading(role) = asks {
            self.hint = self.next_hint();
            // The time goes by what the speed was, one read after another.
            let before = match role {
                FuelTrimRole::EngineSpeed => std::mem::replace(&mut self.seen, now),
                _ => now,
            };
            if self.hint != FuelTrimHint::Hold {
                self.fits_since = None;
                return;
            }
            let settled = *self.fits_since.get_or_insert(now) + SETTLES_IN;
            let from = before.max(settled);
            self.measured[self.stage].lasted += now.saturating_duration_since(from);
        }
        let is_settled = self
            .fits_since
            .is_some_and(|since| now.duration_since(since) >= SETTLES_IN);
        let (Asks::Now(row) | Asks::Learned(row), true) = (asks, is_settled) else {
            return self.go_on();
        };
        if let Some(value) = self.per_cent(asks) {
            let measured = &mut self.measured[self.stage];
            match asks {
                Asks::Now(_) => measured.now[row].add(value),
                _ => measured.learned[row].add(value),
            }
        }
        self.go_on();
    }

    /// To the next speed, once this one was kept long enough and everything
    /// that is told at all was told at it.
    fn go_on(&mut self) {
        let measured = &self.measured[self.stage];
        let is_told = |entry: &Entry| match entry.asks {
            Asks::Now(row) => measured.now[row].count > 0,
            Asks::Learned(row) => measured.learned[row].count > 0,
            _ => true,
        };
        if measured.lasted >= MEASURED_AT[self.stage].1
            && self
                .entries
                .iter()
                .all(|one| one.is_dropped || is_told(one))
        {
            self.stage += 1;
            self.fits_since = None;
            if self.stage < MEASURED_AT.len() {
                self.hint = self.next_hint();
            }
        }
    }

    fn per_cent(&self, asks: Asks) -> Option<f64> {
        let told = self.running()?;
        let raw = f64::from(*self.answer(asks)?.first()?);
        Some(raw * told.scale + told.offset)
    }

    /// The first thing that is not as it should be.
    fn next_hint(&self) -> FuelTrimHint {
        let Some(told) = self.running() else {
            return FuelTrimHint::Hold;
        };
        let reading = |role| self.reading(role);
        let revs = reading(FuelTrimRole::EngineSpeed).unwrap_or_default();
        let (wanted, _) = MEASURED_AT[self.stage];
        let sensors = self.answer(Asks::Reading(FuelTrimRole::Loop));
        let sensors = sensors.and_then(|bytes| bytes.first()).copied();
        if revs < ENGINE_RUNS_FROM {
            FuelTrimHint::StartTheEngine
        } else if reading(FuelTrimRole::FuelLevel).is_some_and(|its| its <= told.fuel_above) {
            FuelTrimHint::AddFuel
        } else if reading(FuelTrimRole::Coolant).is_some_and(|its| its < told.coolant_from) {
            FuelTrimHint::WarmUp
        } else if revs > wanted.max {
            match self.stage {
                0 => FuelTrimHint::LetItIdle,
                _ => FuelTrimHint::FewerRevs,
            }
        } else if revs < wanted.min {
            FuelTrimHint::MoreRevs
        } else {
            match sensors {
                Some(sensors) if sensors & told.in_hand != 0 => FuelTrimHint::Hold,
                Some(sensors) if sensors & told.fault != 0 => FuelTrimHint::MendTheSensors,
                Some(_) => FuelTrimHint::WaitForTheSensors,
                None if self.is_dropped(Asks::Reading(FuelTrimRole::Loop)) => FuelTrimHint::Hold,
                None => FuelTrimHint::WaitForTheSensors,
            }
        }
    }

    /// All there is was read; or nothing of it will be.
    fn is_done(&self) -> bool {
        match self.running() {
            None => self.due.is_empty(),
            Some(_) => {
                let of_the_fuel =
                    |one: &&Entry| matches!(one.asks, Asks::Now(_) | Asks::Learned(_));
                let mut its = self.entries.iter().filter(of_the_fuel);
                self.stage == MEASURED_AT.len()
                    || self.is_dropped(Asks::Reading(FuelTrimRole::EngineSpeed))
                    || its.all(|one| one.is_dropped)
            }
        }
    }

    fn is_dropped(&self, asks: Asks) -> bool {
        let mut its = self.entries.iter().filter(|one| one.asks == asks);
        its.any(|one| one.is_dropped)
    }

    fn answer(&self, asks: Asks) -> Option<&[u8]> {
        let its = self.entries.iter().find(|one| one.asks == asks)?;
        its.answer.as_deref()
    }

    fn remembered(&self, identifier: u16) -> Option<&[u8]> {
        let mut its = self.entries.iter().filter(|one| one.asks == Asks::Memory);
        its.find(|one| one.identifier == identifier)?
            .answer
            .as_deref()
    }

    fn reading(&self, role: FuelTrimRole) -> Option<f64> {
        let reading = self.car.kind.readings.iter().find(|one| one.role == role)?;
        let bytes = self.answer(Asks::Reading(role))?;
        let bytes = bytes.get(..usize::from(reading.length))?;
        let whole = bytes
            .iter()
            .fold(0u64, |number, byte| number << 8 | u64::from(*byte));
        Some(whole as f64 * reading.scale + reading.offset)
    }

    fn limits(&self) -> Limits {
        match &self.car.kind.told {
            FuelTrimTold::Running(told) => Limits {
                learned: told.learned,
                now: Some(told.now),
                repair: None,
            },
            FuelTrimTold::Kept(kept) => Limits {
                learned: FuelTrimRange {
                    min: -kept.before.limit.usual,
                    max: kept.before.limit.usual,
                },
                now: None,
                repair: Some(kept.before.limit.repair),
            },
        }
    }

    fn rows(&self) -> Vec<ShownRow> {
        let limits = self.limits();
        let values: Vec<Vec<FuelTrimValue>> = match &self.car.kind.told {
            FuelTrimTold::Running(told) => {
                let row = |row| [0, 1].map(|stage| self.at_a_speed(&limits, row, stage));
                (0..told.rows.len()).map(|at| row(at).to_vec()).collect()
            }
            FuelTrimTold::Kept(kept) => self.in_memory(&limits, &kept.before),
        };
        let cylinders = |at: usize| self.cylinders.get(at).cloned().unwrap_or_default();
        let row = |(at, values)| ShownRow {
            cylinders: cylinders(at),
            values,
        };
        values.into_iter().enumerate().map(row).collect()
    }

    /// What was measured of a row at one speed. Until it is whole only the
    /// number of the moment is told.
    fn at_a_speed(&self, limits: &Limits, row: usize, stage: usize) -> FuelTrimValue {
        let measured = &self.measured[stage];
        let (learned, now) = (measured.learned[row].told(), measured.now[row].told());
        let is_silent = self.is_dropped(Asks::Now(row)) && self.is_dropped(Asks::Learned(row));
        let is_whole = self.stage > stage;
        FuelTrimValue {
            mark: match (is_silent, is_whole) {
                (true, _) => FuelTrimMark::Silent,
                (_, false) => FuelTrimMark::Waiting,
                (_, true) => limits.mark(learned, now),
            },
            learned: learned.filter(|_| is_whole),
            now,
        }
    }

    fn in_memory(&self, limits: &Limits, map: &FuelTrimMap) -> Vec<Vec<FuelTrimValue>> {
        let Some(rows) = read_map(map, |one| self.remembered(one)) else {
            let is_read = self.due.is_empty();
            let nothing = FuelTrimValue {
                mark: match is_read {
                    true => FuelTrimMark::Silent,
                    false => FuelTrimMark::Waiting,
                },
                learned: None,
                now: None,
            };
            let numbers = usize::from(map.loads) * usize::from(map.speeds);
            return vec![vec![nothing; numbers]; map.rows.len()];
        };
        let value = |Kept { per_cent, times }: Kept| {
            let is_fewer = |than: f64| times.is_some_and(|times| times < than);
            let counts = map.learned.as_ref();
            let mark = match (per_cent, counts) {
                (None, _) => FuelTrimMark::NotLearned,
                (_, Some(its)) if is_fewer(its.shown_from) => FuelTrimMark::NotLearned,
                (_, Some(its)) if is_fewer(its.sure_from) => FuelTrimMark::Learning,
                _ => limits.mark(per_cent, None),
            };
            FuelTrimValue {
                mark,
                learned: per_cent.filter(|_| mark != FuelTrimMark::NotLearned),
                now: None,
            }
        };
        rows.into_iter()
            .map(|row| row.into_iter().map(value).collect())
            .collect()
    }

    /// The fine correction after the catalyst, the farthest from nought.
    fn after(&self) -> Option<FuelTrimFigure> {
        let maps = &self.kept()?.after;
        let answer = |one| self.remembered(one);
        let read = maps
            .iter()
            .find_map(|map| Some((map, read_map(map, answer)?)));
        let Some((map, rows)) = read else {
            return maps.first().map(|map| FuelTrimFigure {
                mark: match self.due.is_empty() {
                    true => FuelTrimMark::Silent,
                    false => FuelTrimMark::Waiting,
                },
                value: None,
                usual: map.limit.usual,
                row: None,
            });
        };
        let numbers = rows.iter().enumerate().flat_map(|(row, its)| {
            let told = its.iter().filter_map(|one| one.per_cent);
            told.map(move |value| (row, value))
        });
        let farthest = numbers.max_by(|one, other| one.1.abs().total_cmp(&other.1.abs()));
        Some(FuelTrimFigure {
            mark: farthest.map_or(FuelTrimMark::Silent, |(_, value)| {
                mark_of(&map.limit, value)
            }),
            value: farthest.map(|(_, value)| value),
            usual: map.limit.usual,
            row: farthest.map(|(row, _)| row as u8 + 1),
        })
    }

    /// The speeds of each load: where one begins the one before it ends.
    fn speeds(&self) -> Vec<FuelTrimSpeeds> {
        let Some(kept) = self.kept() else {
            let speed = |wanted: &FuelTrimRange| FuelTrimSpeeds {
                from: Some(wanted.min),
                to: Some(wanted.max),
            };
            return MEASURED_AT
                .iter()
                .map(|(wanted, _)| speed(wanted))
                .collect();
        };
        let begin = read_speeds(&kept.before, |one| self.remembered(one));
        let ends = begin.iter().skip(1).copied().chain([None]);
        begin
            .iter()
            .zip(ends)
            .map(|(from, to)| FuelTrimSpeeds { from: *from, to })
            .collect()
    }

    fn say(
        &self,
        rows: &[ShownRow],
        apart: Option<&FuelTrimFigure>,
        after: Option<&FuelTrimFigure>,
    ) -> Option<Said> {
        if self.state != FuelTrimState::Finished {
            return None;
        }
        let (loads, speeds) = self.parted_by();
        let numbers = Numbers {
            rows,
            loads,
            speeds,
            limits: self.limits(),
            apart,
            after,
        };
        Some(numbers.say())
    }

    /// By how many loads the numbers are parted, and by how many speeds.
    fn parted_by(&self) -> (usize, usize) {
        match self.kept() {
            Some(kept) => (kept.before.loads.into(), kept.before.speeds.into()),
            None => (1, MEASURED_AT.len()),
        }
    }

    fn causes(&self, said: &Said) -> Vec<ProcedureWording> {
        let place = match said.place {
            FuelTrimPlace::Idle => FuelTrimWhere::Idle,
            FuelTrimPlace::Load => FuelTrimWhere::Load,
            FuelTrimPlace::Everywhere | FuelTrimPlace::Part => FuelTrimWhere::Everywhere,
        };
        self.car.causes(&said.sides, &said.rows, place)
    }

    fn moment(&self) -> FuelTrimMoment {
        let running = self.running();
        let from = |min: f64| FuelTrimRange {
            min,
            max: f64::INFINITY,
        };
        let is_measured = self.state == FuelTrimState::Running;
        let revs = MEASURED_AT.get(self.stage).filter(|_| is_measured);
        let revs = running.and(revs).map(|(wanted, _)| *wanted);
        let of = |role, wanted| against(self.reading(role), wanted);
        let sensors = self.answer(Asks::Reading(FuelTrimRole::Loop));
        FuelTrimMoment {
            revs: of(FuelTrimRole::EngineSpeed, revs),
            coolant: of(
                FuelTrimRole::Coolant,
                running.map(|its| from(its.coolant_from)),
            ),
            fuel: of(
                FuelTrimRole::FuelLevel,
                running.map(|its| from(its.fuel_above)),
            ),
            in_hand: running
                .zip(sensors.and_then(|bytes| bytes.first()))
                .map(|(its, sensors)| sensors & its.in_hand != 0),
        }
    }

    fn lead(&self) -> Option<FuelTrimLead> {
        // Before the first of each has come there is nothing to go by.
        let is_waited_for = |one: &Entry| {
            matches!(one.asks, Asks::Reading(_)) && one.answer.is_none() && !one.is_dropped
        };
        let is_known = !self.entries.iter().any(is_waited_for);
        let is_measured = self.running().is_some() && self.state == FuelTrimState::Running;
        let (_, lasts) = MEASURED_AT
            .get(self.stage)
            .filter(|_| is_known && is_measured)?;
        let since = self.fits_since;
        let settled = since.map_or(Duration::ZERO, |since| self.seen.duration_since(since));
        let left = lasts.saturating_sub(self.measured[self.stage].lasted)
            + SETTLES_IN.saturating_sub(settled);
        Some(FuelTrimLead {
            hint: self.hint,
            at_speed: self.stage > 0,
            seconds_left: left.as_secs_f64().ceil() as u32,
        })
    }

    fn route_validation(&self) -> String {
        match self.synthetic {
            true => "SYNTHETIC".into(),
            false => self.entries[0].route_validation.clone(),
        }
    }

    fn snapshot(&self, report_available: bool) -> FuelTrimSnapshot {
        let rows = self.rows();
        let apart = apart(&rows, &self.car.kind.apart);
        let after = self.after();
        let said = self.say(&rows, apart.as_ref(), after.as_ref());
        let limits = self.limits();
        FuelTrimSnapshot {
            state: self.state,
            verdict: self.verdict,
            finding: said.as_ref().and_then(|said| said.finding),
            is_kept: self.kept().is_some(),
            loads: self.parted_by().0 as u8,
            speeds: self.speeds(),
            in_line: self.car.kind.in_line,
            limits: Some(FuelTrimLimits {
                min: limits.learned.min,
                max: limits.learned.max,
                repair: limits.repair,
            }),
            counts: self.kept().is_some_and(|its| its.before.learned.is_some()),
            causes: said.as_ref().map_or(Vec::new(), |said| self.causes(said)),
            off: said.and_then(|said| said.off),
            rows,
            apart,
            after,
            moment: self.moment(),
            lead: self.lead(),
            route_validation: self.route_validation(),
            error: None,
            report_available,
        }
    }

    fn report(&self) -> Value {
        let said = self.snapshot(true);
        let lasted = self.last_request.map(|last| last - self.started);
        let measured = |stage: &Measured| stage.lasted.as_millis() as u64;
        json!({
            "schema": FUEL_TRIM_SCHEMA,
            "schema_version": 1,
            "run_id": format!("fuel-trim-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": FUEL_TRIM_OPERATION,
            "safety_class": FUEL_TRIM_SAFETY_CLASS,
            "route_validation": said.route_validation,
            "validation": "the module's own corrections as it gave them; the limits are SDD's, the measurement at speed and the place are this product's",
            "started_unix_ms": self.started_unix_ms,
            "lasted_ms": lasted.unwrap_or_default().as_millis() as u64,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "ecu_family": self.car.ecu_family,
            "kind": self.car.kind.id,
            "verdict": said.verdict,
            "finding": said.finding,
            "off": said.off,
            "apart": said.apart,
            "after": said.after,
            "loads": said.loads,
            "speeds": said.speeds,
            "rows": said.rows,
            "limits": said.limits,
            "causes": said.causes.iter().map(|one| &one.eng).collect::<Vec<_>>(),
            "measured_for_ms": self.running().map(|_| self.measured.each_ref().map(measured)),
            "moment_at_the_end": said.moment,
            "reads": self.entries.iter().filter_map(|entry| entry.record.as_ref()).collect::<Vec<_>>(),
        })
    }
}

/// What has to be read of an engine's memory, each once.
fn identifiers_of(kept: &FuelTrimKept) -> Vec<u16> {
    let of_a_map = |map: &FuelTrimMap| {
        let told = map.rows.iter();
        let told = told.chain(map.learned.iter().flat_map(|its| &its.rows));
        let mut its: Vec<u16> = told
            .flat_map(|grid| grid.identifiers.iter().copied())
            .collect();
        if let Some(FuelTrimRevs::Told { identifier, .. }) = &map.revs {
            its.push(*identifier);
        }
        its
    };
    let maps = std::iter::once(&kept.before).chain(&kept.after);
    let mut seen = BTreeSet::new();
    maps.flat_map(of_a_map)
        .filter(|one| seen.insert(*one))
        .collect()
}

/// The numbers of the cylinders in each row of them: the first row is the one
/// with the first cylinder, as the standard has it.
fn in_rows(cylinders: &Cylinders) -> Vec<Vec<u8>> {
    let banks = cylinders
        .rows
        .iter()
        .map(Vec::len)
        .max()
        .unwrap_or_default();
    if banks != 2 || cylinders.rows.len() < 2 {
        return Vec::new();
    }
    let bank = |at: usize| {
        let its = cylinders.rows.iter().filter_map(|pair| pair.get(at));
        let mut its: Vec<u8> = its.copied().collect();
        its.sort_unstable();
        its
    };
    let mut rows = vec![bank(0), bank(1)];
    rows.sort();
    rows
}

fn against(value: Option<f64>, wanted: Option<FuelTrimRange>) -> CheckReading {
    let end = |end: f64| Some(end).filter(|end| end.is_finite());
    CheckReading {
        value,
        min: wanted.and_then(|one| end(one.min)),
        max: wanted.and_then(|one| end(one.max)),
        fits: value.zip(wanted).map(|(value, wanted)| wanted.has(value)),
    }
}

/// SDD has no check for this car, or it cannot be begun.
pub fn not_offered(reason: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The check of the mixture cannot begin".into(),
        technical_details: Some(reason.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle() -> FuelTrimSnapshot {
    FuelTrimSnapshot {
        state: FuelTrimState::Idle,
        verdict: None,
        finding: None,
        is_kept: false,
        loads: 0,
        speeds: Vec::new(),
        rows: Vec::new(),
        in_line: None,
        limits: None,
        counts: false,
        off: None,
        apart: None,
        after: None,
        causes: Vec::new(),
        moment: FuelTrimMoment::default(),
        lead: None,
        route_validation: String::new(),
        error: None,
        report_available: false,
    }
}
