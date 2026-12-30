//! SDD's check of whether every gear of the automatic gearbox engages and
//! holds (`ADR-0057`, amended on 2026-12-30): the lever moved through its
//! places on the spot, and the lower gears driven through on the road.
//!
//! What is asked for is SDD's, and so is what counts: the gear the module asks
//! its clutches for is the one that is in, for so many seconds without a
//! break, the oil warm all the while, and on the road the mode and the revs
//! right. Four things differ from SDD's program. It is said of a gear that it
//! was asked for and did not engage, for how long and what stayed in, where
//! SDD says at the end that not everything was met. At every moment it is said
//! what the person is to do next. The engine's being off is told, for P, N and
//! R as well. And what a module does not tell is gone without and said to be
//! untold, where SDD's program breaks off.
//!
//! One read at a time, no closer together than the live read allows itself
//! (`ADR-0022`). This owns the plan, the judgement and the words' order; the
//! core's loop asks for one step at a time.

use crate::live_read_service::{LIVE_READ_FLOOR, LIVE_READ_TIMEOUT};
use crate::module_read_service::ModuleReadService;
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use crate::stop_start_service::prepare;
use app_contracts::{
    AdapterInfo, CheckReading, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage,
    GearsFinding, GearsHint, GearsMark, GearsMoment, GearsNow, GearsPlace, GearsSnapshot,
    GearsState, GearsVerdict, ModuleReadKind, ModuleReadReport, ModuleReadRequest,
    VehicleContextInput,
};
use diagnostic_session::gearbox::{GearboxRange, GearboxRole};
use diagnostic_session::gears::{self as data, clutches_of, CarGears};
use diagnostic_session::KnowledgeLibrary;
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, NegativeResponseCode, PreparedUdsTransaction, UdsReadOutcome,
};

pub const GEARS_TIMEOUT: Duration = LIVE_READ_TIMEOUT;
pub const GEARS_SCHEMA: &str = "prowlone.gears-check";
pub const GEARS_OPERATION: &str = "GEARS_CHECK";
pub const GEARS_SAFETY_CLASS: &str = "READ_ONLY";

/// Below this the engine is not running.
const ENGINE_RUNS_FROM: f64 = 300.0;
/// Asked for so long with another in, a gear is said not to engage: a shift
/// takes no such time.
const FAILS_AFTER: Duration = Duration::from_secs(5);
/// What was told longer ago than this is not of this moment, and a gear that
/// was not seen for so long has not stayed in.
const ONE_MOMENT: Duration = Duration::from_secs(3);
/// The oil's warmth goes slowly, and is asked for less often.
const OIL_HOLDS_FOR: Duration = Duration::from_secs(30);
/// After so many failures in a row what was never answered is not asked again.
const FAILURES_BEFORE_DROP: u32 = 3;
/// A module that says nothing at all for so long is not there.
const SILENT_AFTER: Duration = Duration::from_secs(10);
/// The check is not left on by itself for longer than this.
const LASTS_AT_MOST: Duration = Duration::from_secs(2 * 3600);
/// So many changes of the gear are kept for the report.
const CHANGES: usize = 500;
/// No gearbox has a higher gear.
const HIGHEST_GEAR: u8 = 9;

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

pub struct GearsDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
}

/// The run's next step.
pub enum GearsStep {
    Ask(Box<GearsDue>),
    /// Too soon for another request.
    Rest,
    Ended,
}

/// What a request is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asks {
    /// The gear the module asks its clutches for, and the one that is in.
    Asked,
    Engaged,
    Revs,
    Mode,
    Oil,
    CodesOfTheGearbox,
    CodesOfTheEngine,
}

/// The oil and the codes have the last place of each round, by turns.
const BY_TURNS: [Asks; 8] = [
    Asks::Oil,
    Asks::Oil,
    Asks::Oil,
    Asks::CodesOfTheGearbox,
    Asks::Oil,
    Asks::Oil,
    Asks::Oil,
    Asks::CodesOfTheEngine,
];

struct Entry {
    asks: Asks,
    ecu_family: String,
    route_validation: String,
    transaction: PreparedUdsTransaction,
    answer: Option<(Vec<u8>, Instant)>,
    failures: u32,
    is_dropped: bool,
    record: Option<ModuleReadReport>,
}

impl Entry {
    /// Its number is waited for: it was not refused, and does not fail.
    fn is_told(&self) -> bool {
        !self.is_dropped && self.failures < FAILURES_BEFORE_DROP
    }
}

/// Something that lasts for as long as every look finds it so.
#[derive(Clone, Copy, Debug, Default)]
struct Lasting(Option<(Instant, Instant)>);

impl Lasting {
    /// A look that finds it otherwise ends it, and so does one too long after
    /// the last. For how long it has lasted by now.
    fn look(&mut self, is_so: bool, now: Instant) -> Duration {
        let goes_on = self
            .0
            .filter(|(_, last)| now.duration_since(*last) <= ONE_MOMENT);
        let since = goes_on.map_or(now, |(since, _)| since);
        self.0 = is_so.then_some((since, now));
        self.lasted()
    }

    fn lasted(&self) -> Duration {
        self.0
            .map_or(Duration::ZERO, |(since, last)| last.duration_since(since))
    }
}

/// How one of the places has done.
#[derive(Clone, Debug, Default)]
struct Gear {
    stays: Lasting,
    is_held: bool,
    fails: Lasting,
    /// The longest it was asked for in vain, and what was in then.
    in_vain: Duration,
    stayed: Option<u8>,
}

impl Gear {
    fn has_failed(&self) -> bool {
        !self.is_held && self.in_vain >= FAILS_AFTER
    }
}

struct Run {
    id: u64,
    state: GearsState,
    verdict: Option<GearsVerdict>,
    started: Instant,
    started_unix_ms: u64,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    its: CarGears,
    entries: Vec<Entry>,
    /// What has to be read before anything is said.
    due: BTreeSet<usize>,
    gears: Vec<Gear>,
    is_on_the_road: bool,
    /// The fault codes of the gearbox's module and of the engine's.
    codes: [Option<Vec<String>>; 2],
    turn: usize,
    asked: u64,
    last_request: Option<Instant>,
    /// When the gearbox's module last answered anything at all, and whether it
    /// ever has.
    heard: Instant,
    has_answered: bool,
    changes: Vec<Value>,
    last_change: Option<[Option<u8>; 3]>,
    synthetic: bool,
}

#[derive(Default)]
pub struct GearsService {
    run: Option<Run>,
    last_report: Option<Value>,
    refusal: Option<DiagnosticError>,
}

impl GearsService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> GearsSnapshot {
        match &self.run {
            Some(run) => run.snapshot(self.last_report.is_some()),
            None => GearsSnapshot {
                error: self.refusal.clone(),
                ..idle()
            },
        }
    }

    /// No check begins, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> GearsSnapshot {
        self.run = None;
        self.last_report = None;
        self.refusal = Some(error);
        self.snapshot()
    }

    pub fn is_running(&self) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.state == GearsState::Running)
    }

    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        context: &VehicleContextInput,
        its: CarGears,
        now: Instant,
    ) -> GearsSnapshot {
        match Run::plan(library, adapter, context, its, now) {
            Ok(run) => {
                self.refusal = None;
                self.last_report = None;
                self.run = Some(run);
                self.snapshot()
            }
            Err(error) => self.refuse(error),
        }
    }

    pub fn next_step(&mut self, now: Instant) -> GearsStep {
        let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == GearsState::Running)
        else {
            return GearsStep::Ended;
        };
        if now.duration_since(run.started) >= LASTS_AT_MOST {
            self.finish(GearsVerdict::Ended);
            return GearsStep::Ended;
        }
        if run
            .last_request
            .is_some_and(|last| now.duration_since(last) < LIVE_READ_FLOOR)
        {
            return GearsStep::Rest;
        }
        run.last_request = Some(now);
        let index = run.next_index();
        let entry = &run.entries[index];
        GearsStep::Ask(Box::new(GearsDue {
            index,
            ecu_family: entry.ecu_family.clone(),
            transaction: entry.transaction.clone(),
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
            .filter(|run| run.state == GearsState::Running)
        else {
            return;
        };
        run.synthetic |= synthetic;
        run.record(index, result, trace.as_ref(), now);
        if now.duration_since(run.heard) >= SILENT_AFTER {
            self.finish(GearsVerdict::NoAnswer);
        } else if run.is_over() {
            let has_answered = run.has_answered;
            self.finish(match has_answered {
                true => GearsVerdict::Done,
                false => GearsVerdict::NoAnswer,
            });
        }
    }

    /// The check is over. Ending it twice changes nothing: the first word on
    /// how it ended stands. Ended by the person after a gear has failed it was
    /// not broken off: that gear is what it says.
    pub fn finish(&mut self, verdict: GearsVerdict) {
        if let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == GearsState::Running)
        {
            let has_failed = run.gears.iter().any(Gear::has_failed);
            run.state = GearsState::Finished;
            run.verdict = Some(match verdict {
                GearsVerdict::Ended if has_failed => GearsVerdict::Done,
                verdict => verdict,
            });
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
        its: CarGears,
        now: Instant,
    ) -> Result<Self, DiagnosticError> {
        let own = its.ecu_family.as_str();
        let mut entries = Vec::new();
        for (asks, identifier) in [
            (Asks::Asked, its.parts.asked),
            (Asks::Engaged, its.parts.engaged),
        ] {
            let (transaction, route) = prepare(library, context, own, identifier)?;
            entries.push(entry(asks, own, transaction, route));
        }
        // The rest is gone without where the library does not know how to ask
        // for it.
        let engine = its.engine_family.as_deref();
        let reading = |role| {
            let mut readings = its.parts.readings.iter();
            readings
                .find(|one| one.role == role)
                .map(|one| one.identifier)
        };
        let numbers = [
            (Asks::Revs, engine, reading(GearboxRole::EngineSpeed)),
            (
                Asks::Mode,
                its.lever_family.as_deref(),
                Some(its.parts.mode.identifier),
            ),
            (Asks::Oil, Some(own), reading(GearboxRole::Oil)),
        ];
        for (asks, family, identifier) in numbers {
            let (Some(family), Some(identifier)) = (family, identifier) else {
                continue;
            };
            let its = prepare(library, context, family, identifier);
            entries.extend(its.map(|(ask, route)| entry(asks, family, ask, route)));
        }
        for (asks, family) in [
            (Asks::CodesOfTheGearbox, Some(own)),
            (Asks::CodesOfTheEngine, engine),
        ] {
            let Some(family) = family else { continue };
            let codes = ModuleReadRequest {
                context: context.clone(),
                ecu_family: family.into(),
                kind: ModuleReadKind::FaultCodes,
                identifier: None,
            };
            let its = ModuleReadService::prepare(library, &codes);
            entries
                .extend(its.map(|its| entry(asks, family, its.transaction, its.route_validation)));
        }
        Ok(Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: GearsState::Running,
            verdict: None,
            started: now,
            started_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64),
            context: context.clone(),
            adapter: adapter.cloned(),
            gears: vec![Gear::default(); its.parts.places.len()],
            its,
            due: (0..entries.len()).collect(),
            entries,
            is_on_the_road: false,
            codes: [None, None],
            turn: 0,
            asked: 0,
            last_request: None,
            heard: now,
            has_answered: false,
            changes: Vec::new(),
            last_change: None,
            synthetic: false,
        })
    }

    /// All of it once. Then in every round the gear asked for and the one that
    /// is in, one right after the other, the revs, the mode, and by turns the
    /// oil and the codes.
    fn next_index(&mut self) -> usize {
        self.asked += 1;
        if let Some(first) = self.due.first() {
            return *first;
        }
        let turn = self.turn;
        self.turn += 1;
        let asks = match turn % 5 {
            0 => Asks::Asked,
            1 => Asks::Engaged,
            2 => Asks::Revs,
            3 => Asks::Mode,
            _ => BY_TURNS[turn / 5 % BY_TURNS.len()],
        };
        let of = |asks: Asks| {
            let is_it = |one: &Entry| one.asks == asks && !one.is_dropped;
            self.entries.iter().position(is_it)
        };
        of(asks).or_else(|| of(Asks::Engaged)).unwrap_or_default()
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
        let is_its_own = entry.ecu_family == self.its.ecu_family;
        let identity = ReadIdentity {
            context: &self.context,
            ecu_family: &entry.ecu_family,
            operation: GEARS_OPERATION,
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
            if is_its_own {
                self.heard = now;
                self.has_answered = true;
            }
            decode_response(&entry.transaction, &raw.raw_diagnostic_response).ok()
        });
        let is_refused = matches!(
            &brought,
            Some(Some(UdsReadOutcome::Negative(refusal)))
                if refusal.code == NegativeResponseCode::RequestOutOfRange
        );
        let told = match brought.flatten() {
            Some(UdsReadOutcome::DataByIdentifier { data, .. }) => Some(data),
            Some(UdsReadOutcome::DtcReport(report)) => {
                let codes = report.records.iter().map(|one| one.j2012_code());
                self.codes[usize::from(asks == Asks::CodesOfTheEngine)] = Some(codes.collect());
                Some(Vec::new())
            }
            _ => None,
        };
        let is_long_enough = |data: &Vec<u8>| data.len() >= length_of(&self.its, asks);
        let entry = &mut self.entries[index];
        let Some(data) = told.filter(is_long_enough) else {
            entry.failures += 1;
            if is_refused || entry.failures >= FAILURES_BEFORE_DROP {
                entry.is_dropped = entry.answer.is_none();
                self.due.remove(&index);
            }
            return;
        };
        self.due.remove(&index);
        entry.failures = 0;
        entry.answer = Some((data, now));
        if asks == Asks::Engaged {
            self.look(now);
        }
    }

    /// The gears themselves are not told: there is nothing to go by.
    fn is_untold(&self) -> bool {
        let of_the_gear = |one: &&Entry| matches!(one.asks, Asks::Asked | Asks::Engaged);
        self.entries
            .iter()
            .filter(of_the_gear)
            .any(|one| one.is_dropped)
    }

    /// Every place has stayed in for its time, or was asked for in vain for as
    /// long; or the module does not tell its gears.
    fn is_over(&self) -> bool {
        let held = self.held();
        let is_settled = |one: &Gear| one.is_held || one.in_vain >= held;
        self.is_untold() || self.gears.iter().all(is_settled)
    }

    fn held(&self) -> Duration {
        Duration::from_secs(self.its.parts.held.into())
    }

    fn byte(&self, asks: Asks) -> Option<u8> {
        self.told(asks)?.first().copied()
    }

    /// What it was last told as; nothing where it is gone without.
    fn told(&self, asks: Asks) -> Option<&[u8]> {
        let its = self.entries.iter().find(|one| one.asks == asks)?;
        let (data, _) = its.answer.as_ref().filter(|_| its.is_told())?;
        Some(data)
    }

    fn number(&self, asks: Asks) -> Option<f64> {
        let role = match asks {
            Asks::Revs => GearboxRole::EngineSpeed,
            _ => GearboxRole::Oil,
        };
        let mut readings = self.its.parts.readings.iter();
        let reading = readings.find(|one| one.role == role)?;
        let bytes = self.told(asks)?.get(..usize::from(reading.length))?;
        let whole = bytes
            .iter()
            .fold(0u32, |number, byte| number << 8 | u32::from(*byte));
        Some(f64::from(whole) * reading.scale + reading.offset)
    }

    fn is_in_the_mode(&self) -> Option<bool> {
        self.byte(Asks::Mode)
            .map(|mode| mode == self.its.parts.mode.is)
    }

    /// The place the module asks for, among those that are gone through.
    fn asked_at(&self) -> Option<usize> {
        let asked = self.byte(Asks::Asked)?;
        let mut places = self.its.parts.places.iter();
        places.position(|one| one.asked == asked)
    }

    /// What is in, by its name: a shift under way is nothing.
    fn name_of(&self, engaged: u8) -> Option<String> {
        let mut places = self.its.parts.places.iter();
        match places.find(|one| one.engaged == engaged) {
            Some(place) => Some(place.name.clone()),
            None => (1..=HIGHEST_GEAR)
                .contains(&engaged)
                .then(|| engaged.to_string()),
        }
    }

    /// Everything that is told is of this moment: a gear, revs and a mode of
    /// different moments say nothing together.
    fn is_whole(&self, now: Instant) -> bool {
        let is_of_now = |one: &Entry| {
            let holds_for = match one.asks {
                Asks::CodesOfTheGearbox | Asks::CodesOfTheEngine => return true,
                Asks::Oil => OIL_HOLDS_FOR,
                _ => ONE_MOMENT,
            };
            let told = one.answer.as_ref().map(|(_, at)| *at);
            !one.is_told() || told.is_some_and(|at| now.duration_since(at) <= holds_for)
        };
        self.entries.iter().all(is_of_now)
    }

    /// The gear that is in was told, right after the one that is asked for.
    fn look(&mut self, now: Instant) {
        let (Some(asked), Some(engaged)) = (self.byte(Asks::Asked), self.byte(Asks::Engaged))
        else {
            return;
        };
        self.keep_the_change([Some(asked), Some(engaged), self.byte(Asks::Mode)], now);
        if !self.is_whole(now) {
            return;
        }
        let at = self.asked_at();
        if let Some(at) = at {
            self.is_on_the_road = self.its.parts.places[at].on_the_road;
        }
        let in_the_way = at.and_then(|at| self.in_the_way_of(&self.its.parts.places[at]));
        let held = self.held();
        for (index, gear) in self.gears.iter_mut().enumerate() {
            let is_asked = at == Some(index);
            let is_in = self.its.parts.places[index].engaged == engaged;
            let is_right = in_the_way.is_none();
            // A gear that does not take hold lets the engine race.
            let is_driven = is_right || in_the_way == Some(GearsHint::FewerRevs);
            if gear.stays.look(is_asked && is_in && is_right, now) >= held {
                gear.is_held = true;
            }
            let in_vain = gear.fails.look(is_asked && !is_in && is_driven, now);
            if in_vain > gear.in_vain {
                gear.in_vain = in_vain;
                gear.stayed = Some(engaged);
            }
        }
    }

    fn keep_the_change(&mut self, told: [Option<u8>; 3], now: Instant) {
        if self.last_change == Some(told) || self.changes.len() >= CHANGES {
            return;
        }
        self.last_change = Some(told);
        let [asked, engaged, mode] = told;
        self.changes.push(json!({
            "at_ms": now.duration_since(self.started).as_millis() as u64,
            "asked": asked,
            "engaged": engaged,
            "mode": mode,
            "revs": self.number(Asks::Revs),
            "oil": self.number(Asks::Oil),
        }));
    }

    /// Why the seconds of this place cannot count: what is wrong with any of
    /// them first. What is not told is in nobody's way.
    fn in_the_way_of(&self, place: &data::GearsPlace) -> Option<GearsHint> {
        let revs = self.number(Asks::Revs);
        if revs.is_some_and(|revs| revs < ENGINE_RUNS_FROM) {
            return Some(GearsHint::StartTheEngine);
        }
        let GearboxRange { min, max } = self.its.parts.oil;
        match self.number(Asks::Oil) {
            Some(oil) if oil < min => return Some(GearsHint::WarmTheOil),
            Some(oil) if oil > max => return Some(GearsHint::LetItCool),
            _ => {}
        }
        if !place.on_the_road {
            return None;
        }
        if self.is_in_the_mode() == Some(false) {
            return Some(GearsHint::ChooseSport);
        }
        let GearboxRange { min, max } = self.its.parts.revs;
        match revs {
            Some(revs) if revs < min => Some(GearsHint::MoreRevs),
            Some(revs) if revs > max => Some(GearsHint::FewerRevs),
            _ => None,
        }
    }

    /// Which place comes next: one of those where the car is, and then of the
    /// rest. One that has failed is not asked for again while others wait.
    fn next_place(&self) -> Option<usize> {
        let waits = |on_the_road: bool, may_have_failed: bool| {
            let places = self.its.parts.places.iter();
            places.zip(&self.gears).position(|(place, gear)| {
                let is_open = !gear.is_held && (may_have_failed || !gear.has_failed());
                is_open && place.on_the_road == on_the_road
            })
        };
        let here = self.is_on_the_road;
        waits(here, false)
            .or_else(|| waits(!here, false))
            .or_else(|| waits(here, true))
            .or_else(|| waits(!here, true))
    }

    /// What the person is to do at this moment.
    fn now(&self) -> Option<GearsNow> {
        if self.state != GearsState::Running || !self.due.is_empty() {
            return None;
        }
        let is_open = |at: &usize| !self.gears[*at].is_held;
        let asked = self.asked_at().filter(is_open);
        let at = asked.or_else(|| self.next_place())?;
        let (place, gear) = (&self.its.parts.places[at], &self.gears[at]);
        let in_vain = gear.fails.lasted();
        let left = self.held().saturating_sub(gear.stays.lasted());
        let (hint, seconds) = match self.in_the_way_of(place) {
            _ if asked.is_some() && in_vain >= FAILS_AFTER => {
                (GearsHint::DoesNotEngage, Some(in_vain.as_secs()))
            }
            // Of one that is still to be selected, only what is wrong anyway.
            Some(GearsHint::ChooseSport | GearsHint::MoreRevs | GearsHint::FewerRevs)
                if asked.is_none() =>
            {
                (GearsHint::Select, None)
            }
            Some(hint) => (hint, None),
            None if asked.is_none() => (GearsHint::Select, None),
            // A second that has begun is still to go.
            None => (
                GearsHint::Hold,
                Some(left.as_millis().div_ceil(1_000) as u64),
            ),
        };
        Some(GearsNow {
            hint,
            gear: place.name.clone(),
            on_the_road: place.on_the_road,
            seconds: seconds.map(|one| one as u32),
        })
    }

    fn finding(&self) -> Option<GearsFinding> {
        if self.state != GearsState::Finished {
            return None;
        }
        let has_told = self.byte(Asks::Asked).is_some() && self.byte(Asks::Engaged).is_some();
        Some(if self.gears.iter().all(|one| one.is_held) {
            GearsFinding::Good
        } else if self.gears.iter().any(Gear::has_failed) {
            GearsFinding::Fails
        } else if has_told {
            GearsFinding::Unfinished
        } else {
            GearsFinding::NotTold
        })
    }

    fn places(&self) -> Vec<GearsPlace> {
        let places = self.its.parts.places.iter().zip(&self.gears);
        places
            .map(|(place, gear)| {
                let stays = gear.stays.lasted();
                let is_running = self.state == GearsState::Running;
                let mark = if gear.is_held {
                    GearsMark::Held
                } else if is_running && gear.stays.0.is_some() {
                    GearsMark::Holding
                } else if gear.has_failed() {
                    GearsMark::Fails
                } else {
                    GearsMark::Waiting
                };
                let seconds = match mark {
                    GearsMark::Held => self.held(),
                    GearsMark::Holding => stays,
                    GearsMark::Fails | GearsMark::Waiting => Duration::ZERO,
                };
                let has_failed = gear.in_vain >= FAILS_AFTER;
                GearsPlace {
                    name: place.name.clone(),
                    on_the_road: place.on_the_road,
                    mark,
                    seconds: seconds.as_secs() as u32,
                    in_vain: has_failed.then_some(gear.in_vain.as_secs() as u32),
                    stayed: gear
                        .stayed
                        .filter(|_| has_failed)
                        .and_then(|code| self.name_of(code)),
                    clutches: clutches_of(&place.name)
                        .iter()
                        .map(|one| one.to_string())
                        .collect(),
                }
            })
            .collect()
    }

    fn moment(&self) -> GearsMoment {
        let asked = self.asked_at().map(|at| &self.its.parts.places[at]);
        let on_the_road = asked.is_some_and(|place| place.on_the_road);
        let against = |value: Option<f64>, range: GearboxRange, is_asked: bool| CheckReading {
            value,
            min: Some(range.min),
            max: Some(range.max),
            fits: value.filter(|_| is_asked).map(|value| range.has(value)),
        };
        GearsMoment {
            engaged: self.byte(Asks::Engaged).and_then(|code| self.name_of(code)),
            asked: match (asked, self.byte(Asks::Asked)) {
                (Some(place), _) => Some(place.name.clone()),
                (None, Some(code)) => self.name_of(code),
                (None, None) => None,
            },
            revs: against(self.number(Asks::Revs), self.its.parts.revs, on_the_road),
            oil: against(self.number(Asks::Oil), self.its.parts.oil, true),
            sport: self.is_in_the_mode(),
        }
    }

    fn route_validation(&self) -> String {
        match self.synthetic {
            true => "SYNTHETIC".into(),
            false => self.entries[0].route_validation.clone(),
        }
    }

    fn snapshot(&self, report_available: bool) -> GearsSnapshot {
        let [gearbox_codes, engine_codes] = self.codes.clone();
        GearsSnapshot {
            state: self.state,
            verdict: self.verdict,
            finding: self.finding(),
            gears: self.places(),
            held_for: self.its.parts.held.into(),
            moment: self.moment(),
            now: self.now(),
            gearbox_codes,
            engine_codes,
            route_validation: self.route_validation(),
            error: None,
            report_available,
        }
    }

    fn report(&self) -> Value {
        let lasted = self.last_request.map(|last| last - self.started);
        let [gearbox_codes, engine_codes] = &self.codes;
        let is_gone_without = |one: &&Entry| !one.is_told();
        let gone_without = self.entries.iter().filter(is_gone_without);
        json!({
            "schema": GEARS_SCHEMA,
            "schema_version": 1,
            "run_id": format!("gears-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": GEARS_OPERATION,
            "safety_class": GEARS_SAFETY_CLASS,
            "route_validation": self.route_validation(),
            "validation": "the gears as the gearbox's module told them; which are gone through, for how long and what has to be right meanwhile are SDD's; the clutches of each gear are from the public description of this gearbox",
            "started_unix_ms": self.started_unix_ms,
            "lasted_ms": lasted.unwrap_or_default().as_millis() as u64,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "ecu_family": self.its.ecu_family,
            "engine_family": self.its.engine_family,
            "lever_family": self.its.lever_family,
            "verdict": self.verdict,
            "finding": self.finding(),
            "held_for_seconds": self.its.parts.held,
            "gears": self.places(),
            "fault_codes_of_the_gearbox": gearbox_codes,
            "fault_codes_of_the_engine": engine_codes,
            "gone_without": gone_without.map(|one| format!("{:?}", one.asks)).collect::<Vec<_>>(),
            "moment_at_the_end": self.moment(),
            "changes": self.changes,
            "reads": self.entries.iter().filter_map(|entry| entry.record.as_ref()).collect::<Vec<_>>(),
        })
    }
}

/// How long an answer is at the least.
fn length_of(its: &CarGears, asks: Asks) -> usize {
    let of = |role: GearboxRole| {
        let mut readings = its.parts.readings.iter();
        let reading = readings.find(|one| one.role == role);
        reading.map_or(1, |one| usize::from(one.length))
    };
    match asks {
        Asks::Asked | Asks::Engaged | Asks::Mode => 1,
        Asks::Revs => of(GearboxRole::EngineSpeed),
        Asks::Oil => of(GearboxRole::Oil),
        Asks::CodesOfTheGearbox | Asks::CodesOfTheEngine => 0,
    }
}

fn entry(
    asks: Asks,
    ecu_family: &str,
    transaction: PreparedUdsTransaction,
    route_validation: String,
) -> Entry {
    Entry {
        asks,
        ecu_family: ecu_family.into(),
        route_validation,
        transaction,
        answer: None,
        failures: 0,
        is_dropped: false,
        record: None,
    }
}

/// SDD has no such check for this car, or it cannot be begun.
pub fn not_offered(reason: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The check of the gears cannot begin".into(),
        technical_details: Some(reason.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle() -> GearsSnapshot {
    GearsSnapshot {
        state: GearsState::Idle,
        verdict: None,
        finding: None,
        gears: Vec::new(),
        held_for: 0,
        moment: GearsMoment::default(),
        now: None,
        gearbox_codes: None,
        engine_codes: None,
        route_validation: String::new(),
        error: None,
        report_available: false,
    }
}
