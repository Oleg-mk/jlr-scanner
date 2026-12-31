//! SDD's check of what the automatic gearbox has learned (`ADR-0057`): how far
//! its module has corrected each clutch, whether that is within the limits,
//! and a drive that teaches a clutch that has learned too few times.
//!
//! What is asked for is SDD's, and so is the order of the words: whose module
//! it is; whether every clutch has learned often enough, and whether it is
//! within the limits - the filling time first, the pressure after it. Three
//! things differ from SDD's program. The drive belongs to the same check and
//! says at every moment what the driver is to do, where SDD has a program of
//! its own for it and a page for each clutch. A clutch that is slow to learn
//! is noticed by the clock and not by the person. And what the module does not
//! tell is said to be untold.
//!
//! An older gearbox is checked for one thing, the wear of the bush of one of
//! its clutches, by the pressure alone. SDD judges that clutch once it has
//! learned at all; here it is to have learned as many times as SDD's own drive
//! wants of it. A pressure past the limit is said at once, whatever the others
//! still have to learn: nothing they learn takes the wear away.
//!
//! One read at a time, no closer together than the live read allows itself
//! (`ADR-0022`). This owns the plan, the judgement and the drive; the core's
//! loop asks for one step at a time.

use crate::live_read_service::{LIVE_READ_FLOOR, LIVE_READ_TIMEOUT};
use crate::module_read_service::{hex, ModuleReadService};
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use crate::stop_start_service::prepare;
use app_contracts::{
    AdapterInfo, CheckReading, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage,
    GearboxClutch, GearboxEnd, GearboxFinding, GearboxHint, GearboxLesson, GearboxMark,
    GearboxMeasured, GearboxMoment, GearboxPoint, GearboxScale, GearboxShift, GearboxSnapshot,
    GearboxState, GearboxValue, GearboxVerdict, GearboxWay, GearboxWear, ModuleCarNumber,
    ModuleReadKind, ModuleReadReport, ModuleReadRequest, VehicleContextInput,
};
use diagnostic_session::car_number::CAR_NUMBER_IDENTIFIER;
use diagnostic_session::gearbox::{
    self as data, instead_of, next_lessons, CarGearbox, GearboxKind, GearboxMeasure, GearboxRange,
    GearboxRole,
};
use diagnostic_session::KnowledgeLibrary;
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, NegativeResponseCode, PreparedUdsTransaction, UdsReadOutcome,
};

pub const GEARBOX_TIMEOUT: Duration = LIVE_READ_TIMEOUT;
pub const GEARBOX_SCHEMA: &str = "prowlone.gearbox-check";
pub const GEARBOX_OPERATION: &str = "GEARBOX_CHECK";
pub const GEARBOX_SAFETY_CLASS: &str = "READ_ONLY";

/// Below this the engine is not running.
const ENGINE_RUNS_FROM: f64 = 300.0;
/// Below this, where SDD has no limit of its own, the car stands or creeps.
const DRIVES_FROM: f64 = 1_000.0;
/// So long the brake is held at the end of a drive that wants it, as SDD does.
const BRAKE_HELD: Duration = Duration::from_secs(10);
/// Everything as it should be for so long, and nothing learned: another way.
const SLOW_AFTER: Duration = Duration::from_secs(45);
/// So many times the lever goes from N to D, and so many from N to R.
const LEVER_MOVES: u8 = 5;
/// After so many failures in a row what was never answered is not asked again.
const FAILURES_BEFORE_DROP: u32 = 3;
/// A module that says nothing at all for so long is not there.
const SILENT_AFTER: Duration = Duration::from_secs(10);
/// The check is not left on by itself for longer than this: a drive takes long.
const LASTS_AT_MOST: Duration = Duration::from_secs(2 * 3600);

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

pub struct GearboxDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
}

/// The run's next step.
pub enum GearboxStep {
    Ask(Box<GearboxDue>),
    /// Too soon for another request.
    Rest,
    Ended,
}

/// What a request is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asks {
    /// How many times each clutch has been corrected, and how far.
    Learned(data::GearboxMeasured),
    Value(data::GearboxMeasured),
    CarNumber,
    Codes,
    /// A number of this moment.
    Reading(GearboxRole),
}

struct Entry {
    asks: Asks,
    ecu_family: String,
    route_validation: String,
    transaction: PreparedUdsTransaction,
    answer: Option<Vec<u8>>,
    failures: u32,
    is_dropped: bool,
    record: Option<ModuleReadReport>,
}

/// Where the gearbox stands.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Place {
    /// `P`, `R`, `N` or `D`.
    Lever(String),
    Gear(u8),
}

impl Place {
    fn is(&self, lever: &str) -> bool {
        matches!(self, Self::Lever(name) if name == lever)
    }

    fn told(&self) -> String {
        match self {
            Self::Lever(name) => name.clone(),
            Self::Gear(number) => number.to_string(),
        }
    }
}

/// Why the gear is to be left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leave {
    HasTaught,
    IsSlow,
}

/// Which way a drive by the shifts goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Leg {
    #[default]
    Up,
    /// The pedal let go, and no brake.
    Roll,
    /// Braked to rest; since when it stands, once it does.
    Brake(Option<Instant>),
    /// Stopped, for a shift from a lower gear has still to teach.
    Stop,
}

/// How far the drive has got.
#[derive(Default)]
struct Drive {
    /// The last place told: a shift under way is none.
    place: Option<Place>,
    is_on_the_road: bool,
    to_drive: u8,
    to_reverse: u8,
    leave: Option<Leave>,
    /// The lesson that was slow and has another in its stead, by its place in
    /// the kind's list.
    slow: Option<usize>,
    leg: Leg,
    /// Since when everything has been as it should, and nothing learned.
    fits_since: Option<Instant>,
}

struct Run {
    id: u64,
    state: GearboxState,
    verdict: Option<GearboxVerdict>,
    finding: Option<GearboxFinding>,
    hint: GearboxHint,
    started: Instant,
    started_unix_ms: u64,
    context: VehicleContextInput,
    /// The car's own number, where it is known.
    car_number: Option<String>,
    adapter: Option<AdapterInfo>,
    ecu_family: String,
    kind: GearboxKind,
    entries: Vec<Entry>,
    /// What has to be read before anything is said.
    due: BTreeSet<usize>,
    /// All of it was read just now, one after another.
    is_fresh: bool,
    /// A clutch has just learned.
    has_news: bool,
    codes: Option<u32>,
    wear_codes: BTreeSet<String>,
    drive: Drive,
    has_taught: bool,
    turn: usize,
    asked: u64,
    last_request: Option<Instant>,
    /// When the module last answered anything at all.
    heard: Instant,
    changes: Vec<Value>,
    synthetic: bool,
}

#[derive(Default)]
pub struct GearboxService {
    run: Option<Run>,
    last_report: Option<Value>,
    refusal: Option<DiagnosticError>,
}

impl GearboxService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> GearboxSnapshot {
        match &self.run {
            Some(run) => run.snapshot(self.last_report.is_some()),
            None => GearboxSnapshot {
                error: self.refusal.clone(),
                ..idle()
            },
        }
    }

    /// No check begins, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> GearboxSnapshot {
        self.run = None;
        self.last_report = None;
        self.refusal = Some(error);
        self.snapshot()
    }

    pub fn is_running(&self) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.state == GearboxState::Running)
    }

    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        request: &app_contracts::GearboxRequest,
        gearbox: CarGearbox,
        now: Instant,
    ) -> GearboxSnapshot {
        match Run::plan(library, adapter, request, gearbox, now) {
            Ok(run) => {
                self.refusal = None;
                self.last_report = None;
                self.run = Some(run);
                self.snapshot()
            }
            Err(error) => self.refuse(error),
        }
    }

    pub fn next_step(&mut self, now: Instant) -> GearboxStep {
        let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == GearboxState::Running)
        else {
            return GearboxStep::Ended;
        };
        if now.duration_since(run.started) >= LASTS_AT_MOST {
            self.finish(GearboxVerdict::Ended);
            return GearboxStep::Ended;
        }
        if run
            .last_request
            .is_some_and(|last| now.duration_since(last) < LIVE_READ_FLOOR)
        {
            return GearboxStep::Rest;
        }
        run.last_request = Some(now);
        let index = run.next_index();
        let entry = &run.entries[index];
        GearboxStep::Ask(Box::new(GearboxDue {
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
            .filter(|run| run.state == GearboxState::Running)
        else {
            return;
        };
        run.synthetic |= synthetic;
        run.record(index, result, trace.as_ref(), now);
        if now.duration_since(run.heard) >= SILENT_AFTER {
            self.finish(GearboxVerdict::NoAnswer);
        } else if run.go_on(now) {
            let has_answered = run.has_answered();
            self.finish(match has_answered {
                true => GearboxVerdict::Done,
                false => GearboxVerdict::NoAnswer,
            });
        }
    }

    /// The check is over. Ending it twice changes nothing: the first word on
    /// how it ended stands.
    pub fn finish(&mut self, verdict: GearboxVerdict) {
        if let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == GearboxState::Running)
        {
            run.state = GearboxState::Finished;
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

/// The drive that teaches now: one gear held, or all the shifts of one way up
/// and down.
struct Lesson<'a> {
    taught: Vec<&'a data::GearboxLesson>,
    slow_in: Option<u8>,
    /// No drive of this gearbox goes higher.
    top: Option<u8>,
}

impl Lesson<'_> {
    fn way(&self) -> GearboxWay {
        match self.taught[0].way {
            data::GearboxWay::Hold => GearboxWay::Hold,
            data::GearboxWay::HoldAndLeave => GearboxWay::HoldAndLeave,
            data::GearboxWay::ShiftUp | data::GearboxWay::RollDown | data::GearboxWay::Brake => {
                GearboxWay::UpAndDown
            }
        }
    }

    /// The gear that is held, or the highest the drive goes up to: a shift
    /// ends in the next one, and rolling begins above the shift it is for,
    /// where the gearbox's own drive goes so high.
    fn gear(&self) -> u8 {
        let highest = self.taught.iter().map(|one| one.gear).max();
        let highest = highest.unwrap_or_default();
        let highest = highest + u8::from(self.way() == GearboxWay::UpAndDown);
        self.top.map_or(highest, |top| highest.min(top))
    }

    fn down_to(&self) -> Option<u8> {
        let rolled = self.taught.iter();
        let rolled = rolled.filter(|one| one.way == data::GearboxWay::RollDown);
        rolled.map(|one| one.gear.saturating_sub(1)).min()
    }

    /// The lowest gear a shift up from teaches.
    fn first_shift(&self) -> Option<u8> {
        let shifts = self.taught.iter();
        let shifts = shifts.filter(|one| one.way == data::GearboxWay::ShiftUp);
        shifts.map(|one| one.gear).min()
    }

    fn ends(&self) -> GearboxEnd {
        let lowest = self.down_to().unwrap_or_else(|| self.gear());
        let is_braked = |one: &&data::GearboxLesson| one.way == data::GearboxWay::Brake;
        match self.first_shift() {
            _ if self.taught.iter().any(is_braked) => GearboxEnd::BrakeHeld,
            Some(first) if first < lowest => GearboxEnd::AtRest,
            _ => GearboxEnd::GoesOn,
        }
    }

    /// What the revs and the torque are to be in the gear the car is in.
    fn needs(&self, place: Option<&Place>, leg: Leg) -> [Option<GearboxRange>; 2] {
        let is_in = |gear: u8| place == Some(&Place::Gear(gear));
        let of_now = self.taught.iter().filter(|one| match one.way {
            data::GearboxWay::Hold | data::GearboxWay::HoldAndLeave => true,
            data::GearboxWay::ShiftUp => leg == Leg::Up && is_in(one.gear),
            data::GearboxWay::RollDown => leg == Leg::Roll && is_in(one.gear),
            data::GearboxWay::Brake => false,
        });
        [
            narrowest(of_now.clone().filter_map(|one| one.revs)),
            narrowest(of_now.filter_map(|one| one.torque)),
        ]
    }
}

impl Run {
    fn plan(
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        request: &app_contracts::GearboxRequest,
        gearbox: CarGearbox,
        now: Instant,
    ) -> Result<Self, DiagnosticError> {
        let CarGearbox {
            ecu_family,
            other_family,
            kind,
        } = gearbox;
        let context = &request.context;
        let mut wanted = Vec::new();
        for (measure, part) in measures(&kind) {
            wanted.push((Asks::Learned(measure), Some(part.learned)));
            wanted.push((Asks::Value(measure), Some(part.identifier)));
        }
        wanted.push((Asks::CarNumber, Some(CAR_NUMBER_IDENTIFIER)));
        wanted.push((Asks::Codes, None));
        let readings = kind.readings.iter();
        let (own, others): (Vec<_>, Vec<_>) = readings.partition(|one| one.module.is_none());
        let reading = |one: &data::GearboxReading| (Asks::Reading(one.role), Some(one.identifier));
        wanted.extend(own.into_iter().map(reading));
        let mut entries = Vec::new();
        for (asks, identifier) in wanted {
            let (transaction, route_validation) = match identifier {
                Some(identifier) => prepare(library, context, &ecu_family, identifier)?,
                None => {
                    let codes = ModuleReadRequest {
                        context: context.clone(),
                        ecu_family: ecu_family.clone(),
                        kind: ModuleReadKind::FaultCodes,
                        identifier: None,
                    };
                    let planned = ModuleReadService::prepare(library, &codes)?;
                    (planned.transaction, planned.route_validation)
                }
            };
            entries.push(entry(asks, &ecu_family, transaction, route_validation));
        }
        // Another module is asked for what the gearbox's does not tell, and is
        // left alone where the library does not know how to ask it.
        for (asks, identifier) in others.into_iter().map(reading) {
            let family = other_family.as_deref().unwrap_or_default();
            let its = prepare(library, context, family, identifier.unwrap_or_default());
            entries.extend(
                its.ok()
                    .map(|(transaction, route)| entry(asks, family, transaction, route)),
            );
        }
        Ok(Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: GearboxState::Running,
            verdict: None,
            finding: None,
            hint: GearboxHint::GoesWell,
            started: now,
            started_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64),
            context: context.clone(),
            car_number: request
                .vin
                .as_deref()
                .and_then(|vin| number_in(vin.as_bytes())),
            adapter: adapter.cloned(),
            ecu_family,
            due: (0..entries.len()).collect(),
            is_fresh: true,
            has_news: false,
            kind,
            entries,
            codes: None,
            wear_codes: BTreeSet::new(),
            drive: Drive::default(),
            has_taught: false,
            turn: 0,
            asked: 0,
            last_request: None,
            heard: now,
            changes: Vec::new(),
            synthetic: false,
        })
    }

    /// What has to be fresh first. Then, while a clutch is taught: the gear,
    /// the revs and the torque in turn, and after them how many times it has
    /// learned, the oil, or the corrections themselves.
    fn next_index(&mut self) -> usize {
        self.asked += 1;
        if let Some(first) = self.due.first() {
            return *first;
        }
        let measure = self.lesson().map(|lesson| lesson.taught[0].measure);
        let measure = measure.unwrap_or(measures(&self.kind)[0].0);
        let turn = self.turn;
        self.turn += 1;
        let asks = match (turn % 4, turn / 4 % 4) {
            (0, _) => Asks::Reading(GearboxRole::Gear),
            (1, _) => Asks::Reading(GearboxRole::EngineSpeed),
            (2, _) => Asks::Reading(GearboxRole::Torque),
            (_, 1) => Asks::Reading(GearboxRole::Oil),
            (_, 3) => Asks::Value(measure),
            _ => Asks::Learned(measure),
        };
        let of = |asks: Asks| {
            let is_it = |one: &Entry| one.asks == asks && !one.is_dropped;
            self.entries.iter().position(is_it)
        };
        of(asks)
            .or_else(|| of(Asks::Learned(measure)))
            .unwrap_or_default()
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
        let is_its_own = entry.ecu_family == self.ecu_family;
        let identity = ReadIdentity {
            context: &self.context,
            ecu_family: &entry.ecu_family,
            operation: GEARBOX_OPERATION,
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
                self.codes = Some(report.records.len() as u32);
                let is_checked = self.kind.wear.is_some();
                let of_the_wear = report.records.iter();
                self.wear_codes = of_the_wear
                    .filter(|one| is_checked && data::is_of_the_wear(one.code))
                    .map(|one| one.j2012_code())
                    .collect();
                Some(Vec::new())
            }
            _ => None,
        };
        let Some(data) = told.filter(|data| data.len() >= self.length_of(asks)) else {
            let entry = &mut self.entries[index];
            entry.failures += 1;
            if is_refused || entry.failures >= FAILURES_BEFORE_DROP {
                entry.is_dropped = entry.answer.is_none();
                self.due.remove(&index);
            }
            return;
        };
        self.due.remove(&index);
        let entry = &mut self.entries[index];
        entry.failures = 0;
        let before = entry.answer.replace(data.clone());
        match asks {
            Asks::Learned(_) | Asks::Value(_) if before.as_ref() != Some(&data) => {
                self.changes.push(json!({
                    "at_ms": now.duration_since(self.started).as_millis() as u64,
                    "identifier": format!("0x{:04X}", self.identifier_of(asks)),
                    "answer_hex": hex(&data),
                }));
            }
            Asks::Reading(GearboxRole::Gear) => self.follow(&data),
            _ => {}
        }
        if let (Asks::Learned(measure), Some(before)) = (asks, before) {
            let grew = |clutch: &data::GearboxClutch| {
                corrections(&before, clutch) < corrections(&data, clutch)
            };
            if self.kind.clutches.iter().any(grew) {
                self.has_taught = true;
                self.has_news = true;
                self.drive.fits_since = None;
                let way = self.lesson().map(|one| one.way());
                let is_left = way == Some(GearboxWay::HoldAndLeave);
                self.drive.leave = is_left.then_some(Leave::HasTaught);
                self.due.extend(self.index_of(Asks::Value(measure)));
            }
        }
    }

    /// How long an answer is at the least.
    fn length_of(&self, asks: Asks) -> usize {
        match asks {
            Asks::Learned(_) | Asks::Value(_) => {
                let last = self.kind.clutches.iter().map(|one| one.at).max();
                usize::from(last.unwrap_or_default()) + 2
            }
            Asks::Reading(role) => {
                let reading = self.kind.readings.iter().find(|one| one.role == role);
                reading.map_or(1, |one| usize::from(one.length))
            }
            Asks::CarNumber | Asks::Codes => 0,
        }
    }

    fn identifier_of(&self, asks: Asks) -> u16 {
        let its = measures(&self.kind).into_iter();
        its.filter_map(|(measure, part)| match asks {
            Asks::Learned(of) if of == measure => Some(part.learned),
            Asks::Value(of) if of == measure => Some(part.identifier),
            _ => None,
        })
        .next()
        .unwrap_or_default()
    }

    fn index_of(&self, asks: Asks) -> Option<usize> {
        let is_it = |one: &Entry| one.asks == asks && !one.is_dropped;
        self.entries.iter().position(is_it)
    }

    fn answer(&self, asks: Asks) -> Option<&[u8]> {
        let its = self.entries.iter().find(|one| one.asks == asks)?;
        its.answer.as_deref()
    }

    /// The gear was told: where the lever is, and how often it was moved.
    fn follow(&mut self, answer: &[u8]) {
        let code = answer[0];
        let place = match self.kind.places.iter().find(|one| one.code == code) {
            Some(place) => place.name.clone().map(Place::Lever),
            None => Some(Place::Gear(code)),
        };
        let Some(place) = place else { return };
        let drive = &mut self.drive;
        if drive.place.as_ref().is_some_and(|before| before.is("N")) {
            drive.to_drive += u8::from(place.is("D") || place == Place::Gear(1));
            drive.to_reverse += u8::from(place.is("R"));
        }
        match place {
            Place::Gear(number) => drive.is_on_the_road |= number > 1,
            Place::Lever(_) if place.is("P") || place.is("N") => drive.is_on_the_road = false,
            Place::Lever(_) => {}
        }
        if drive.place.as_ref() != Some(&place) {
            drive.leave = None;
        }
        drive.place = Some(place);
    }

    /// Says what the numbers say once all that is due is read. True where the
    /// check is over.
    fn go_on(&mut self, now: Instant) -> bool {
        let mut has_news = std::mem::take(&mut self.has_news);
        if self.due.is_empty() {
            let finding = self.judge();
            if finding != GearboxFinding::Learning || self.lesson().is_none() {
                return self.conclude(finding);
            }
            has_news |= std::mem::take(&mut self.is_fresh);
            self.finding = Some(finding);
        }
        // A word on the driving goes by a gear, revs and a torque of the same
        // moment: once they have all been read again.
        let is_whole = has_news || self.turn % 4 == 3;
        if is_whole && self.finding == Some(GearboxFinding::Learning) {
            self.lead(now);
        }
        false
    }

    /// Nothing is left to teach: what is said of the gearbox then goes by
    /// numbers read one after another.
    fn conclude(&mut self, finding: GearboxFinding) -> bool {
        if self.is_fresh {
            self.finding = self.has_answered().then_some(finding);
            return true;
        }
        self.finding = None;
        self.is_fresh = true;
        self.due = (0..self.entries.len())
            .filter(|at| {
                let entry = &self.entries[*at];
                !entry.is_dropped && entry.asks != Asks::CarNumber
            })
            .collect();
        false
    }

    fn has_answered(&self) -> bool {
        self.heard > self.started
    }

    /// What the driver is to do now, and whether the clutch is slow to learn.
    fn lead(&mut self, now: Instant) {
        self.drive.leg = self.next_leg(now);
        self.hint = self.next_hint();
        if self.hint != GearboxHint::GoesWell {
            self.drive.fits_since = None;
            return;
        }
        let since = *self.drive.fits_since.get_or_insert(now);
        if now.duration_since(since) < SLOW_AFTER {
            return;
        }
        let slow = self.lesson().map(|one| one.taught[0].clone());
        let slow = self
            .kind
            .lessons
            .iter()
            .position(|one| Some(one) == slow.as_ref());
        let other = slow.and_then(|at| instead_of(&self.kind, &self.kind.lessons[at]));
        match other {
            Some(_) => self.drive.slow = slow,
            None => self.drive.leave = Some(Leave::IsSlow),
        }
        self.drive.fits_since = None;
        self.hint = self.next_hint();
    }

    /// From the top of the drive the car rolls until it is in the gear below
    /// the shift that teaches; from there, or from the top at once, it is
    /// braked to rest where that teaches, and stands so for a while. Where it
    /// does not, the car is stopped too as long as a shift from a lower gear
    /// has still to teach: going up again from here it would not come by it.
    fn next_leg(&self, now: Instant) -> Leg {
        let Some(lesson) = self.lesson() else {
            return Leg::Up;
        };
        let gear = match self.drive.place {
            Some(Place::Gear(gear)) => Some(gear),
            _ => None,
        };
        let is_at_the_top = gear.is_some_and(|gear| gear >= lesson.gear());
        let is_rolled = gear.zip(lesson.down_to()).is_some_and(|(at, to)| at > to);
        let is_braked = lesson.ends() == GearboxEnd::BrakeHeld;
        let is_past_it = gear
            .zip(lesson.first_shift())
            .is_some_and(|(at, first)| at > first);
        match self.drive.leg {
            Leg::Up if !is_at_the_top => Leg::Up,
            Leg::Up | Leg::Roll if is_rolled => Leg::Roll,
            Leg::Up | Leg::Roll if is_braked => Leg::Brake(None),
            Leg::Up | Leg::Roll | Leg::Stop if is_past_it => Leg::Stop,
            Leg::Brake(since) if is_braked => {
                // At rest it is in first, or in no gear at all.
                let stands = gear.map_or(true, |gear| gear <= 1).then_some(now);
                match since.or(stands) {
                    Some(since) if now.duration_since(since) >= BRAKE_HELD => Leg::Up,
                    since => Leg::Brake(since),
                }
            }
            _ => Leg::Up,
        }
    }

    fn lesson(&self) -> Option<Lesson<'_>> {
        let kind = &self.kind;
        let taught = next_lessons(kind, |clutch, measure| {
            let clutch = kind.clutches.iter().find(|one| one.name == clutch)?;
            corrections(self.answer(Asks::Learned(measure))?, clutch)
        });
        let first = *taught.first()?;
        let slow = self.drive.slow.map(|at| &kind.lessons[at]);
        let slow = slow.filter(|slow| slow.measure == first.measure && slow.clutch == first.clutch);
        let other = slow.and_then(|slow| Some((slow.gear, instead_of(kind, slow)?)));
        let top = kind.top;
        Some(match other {
            Some((slow_in, other)) => Lesson {
                taught: vec![other],
                slow_in: Some(slow_in),
                top,
            },
            None => Lesson {
                taught,
                slow_in: None,
                top,
            },
        })
    }

    fn next_hint(&self) -> GearboxHint {
        let Some(lesson) = self.lesson() else {
            return GearboxHint::GoesWell;
        };
        let drive = &self.drive;
        let revs = self.reading(GearboxRole::EngineSpeed);
        if revs.is_some_and(|revs| revs < ENGINE_RUNS_FROM) {
            return GearboxHint::StartTheEngine;
        }
        match self.reading(GearboxRole::Oil) {
            Some(oil) if oil < self.kind.oil.min => return GearboxHint::WarmTheOil,
            Some(oil) if oil > self.kind.oil.max => return GearboxHint::LetItCool,
            _ => {}
        }
        let is_moved = drive.to_drive >= LEVER_MOVES && drive.to_reverse >= LEVER_MOVES;
        if self.kind.on_the_spot && !drive.is_on_the_road && !is_moved {
            return GearboxHint::MoveTheLever;
        }
        let goes_up = lesson.way() == GearboxWay::UpAndDown;
        if goes_up {
            match drive.leg {
                Leg::Roll => return GearboxHint::LetItRoll,
                Leg::Brake(_) => return GearboxHint::Brake,
                Leg::Stop => return GearboxHint::StartAgain,
                Leg::Up => {}
            }
        } else if drive.place.is_some() && drive.place != Some(Place::Gear(lesson.gear())) {
            return match lesson.slow_in {
                Some(_) => GearboxHint::TryAnother,
                None => GearboxHint::TakeTheGear,
            };
        } else if let Some(why) = drive.leave {
            return match why {
                Leave::HasTaught => GearboxHint::LeaveTheGear,
                Leave::IsSlow => GearboxHint::TryAnother,
            };
        }
        let [of_revs, of_torque] = lesson.needs(drive.place.as_ref(), drive.leg);
        let torque = self.reading(GearboxRole::Torque);
        // From rest there is only one way.
        let drives_from = of_revs.map_or(DRIVES_FROM, |needed| needed.min);
        if goes_up && revs.is_some_and(|revs| revs < drives_from) {
            return GearboxHint::GoUp;
        }
        match (revs.zip(of_revs), torque.zip(of_torque)) {
            (Some((revs, needed)), _) if revs < needed.min => GearboxHint::MoreRevs,
            (Some((revs, needed)), _) if revs > needed.max => GearboxHint::FewerRevs,
            (_, Some((torque, needed))) if torque < needed.min => GearboxHint::MoreGas,
            (_, Some((torque, needed))) if torque > needed.max => GearboxHint::LessGas,
            _ if goes_up => GearboxHint::GoUp,
            _ => GearboxHint::GoesWell,
        }
    }

    /// SDD's order: whose module it is; then, of the time and after it of the
    /// pressure, whether every clutch has learned and is within the limits.
    fn judge(&self) -> GearboxFinding {
        if self.its_number() == ModuleCarNumber::Another {
            return GearboxFinding::AnotherCar;
        }
        if let Some(wear) = &self.kind.wear {
            return self.judge_the_wear(wear);
        }
        let mut is_told = true;
        for (measure, part) in measures(&self.kind) {
            let clutches = self.kind.clutches.iter();
            let marks: Vec<_> = clutches.map(|one| self.value(one, measure).mark).collect();
            if marks.contains(&GearboxMark::Learning) {
                return GearboxFinding::Learning;
            }
            if marks.contains(&GearboxMark::Bad) {
                return GearboxFinding::Outside;
            }
            let is_judged = part.limits.is_some();
            is_told &= !is_judged || marks.iter().all(|mark| *mark == GearboxMark::Good);
        }
        match is_told {
            true => GearboxFinding::Good,
            false => GearboxFinding::NotTold,
        }
    }

    /// One clutch is judged. The rest are to have learned too before the
    /// gearbox is called good; past its limit it is said so whatever they have.
    fn judge_the_wear(&self, wear: &data::GearboxWear) -> GearboxFinding {
        let mark =
            |one: &data::GearboxClutch| self.value(one, data::GearboxMeasured::Pressure).mark;
        let its = self
            .kind
            .clutches
            .iter()
            .find(|one| one.name == wear.clutch);
        let mut all = self.kind.clutches.iter();
        match its.map(mark) {
            Some(GearboxMark::Bad) => GearboxFinding::Outside,
            _ if all.any(|one| mark(one) == GearboxMark::Learning) => GearboxFinding::Learning,
            Some(GearboxMark::Good) => GearboxFinding::Good,
            _ => GearboxFinding::NotTold,
        }
    }

    fn its_number(&self) -> ModuleCarNumber {
        let is_asked = !self.due.iter().any(|at| {
            let entry = &self.entries[*at];
            entry.asks == Asks::CarNumber && entry.answer.is_none()
        });
        let its = self.answer(Asks::CarNumber).and_then(number_in);
        match its.is_none() && !is_asked {
            true => ModuleCarNumber::Waiting,
            false => compared(its.as_ref(), self.car_number.as_ref()),
        }
    }

    fn value(&self, clutch: &data::GearboxClutch, measure: data::GearboxMeasured) -> GearboxValue {
        let of = |asks| corrections(self.answer(asks)?, clutch);
        let (counts, told) = (Asks::Learned(measure), Asks::Value(measure));
        let (learned, value) = (of(counts), of(told));
        let limits = part_of(&self.kind, measure).and_then(|part| part.limits);
        let wear = self.kind.wear.as_ref();
        let judged = |value: i32| match (limits, wear) {
            (Some(limits), _) => Some(limits.has(f64::from(value))),
            (None, Some(wear)) if wear.clutch == clutch.name => Some(value < wear.from),
            _ => None,
        };
        let is_untold = |one: &Entry| (one.asks == counts || one.asks == told) && one.is_dropped;
        let mark = match (value, learned) {
            (Some(_), _) if limits.is_none() && wear.is_none() => GearboxMark::NotJudged,
            (Some(_), Some(times)) if times < i32::from(self.kind.learned_from) => {
                GearboxMark::Learning
            }
            (Some(value), Some(_)) => match judged(value) {
                Some(true) => GearboxMark::Good,
                Some(false) => GearboxMark::Bad,
                None => GearboxMark::NotJudged,
            },
            _ if self.entries.iter().any(is_untold) => GearboxMark::Silent,
            _ => GearboxMark::Waiting,
        };
        GearboxValue {
            mark,
            value,
            learned,
        }
    }

    fn clutches(&self) -> Vec<GearboxClutch> {
        // The word on a clutch is the first of these that either has.
        const WORDS: [GearboxMark; 6] = [
            GearboxMark::Bad,
            GearboxMark::Learning,
            GearboxMark::Waiting,
            GearboxMark::Good,
            GearboxMark::Silent,
            GearboxMark::NotJudged,
        ];
        let clutches = self.kind.clutches.iter();
        clutches
            .map(|clutch| {
                let has_time = self.kind.time.is_some();
                let time = has_time.then(|| self.value(clutch, data::GearboxMeasured::Time));
                let pressure = self.value(clutch, data::GearboxMeasured::Pressure);
                let of_time = time.as_ref().map(|one| one.mark);
                let has = |mark: &GearboxMark| of_time == Some(*mark) || pressure.mark == *mark;
                GearboxClutch {
                    name: clutch.name.clone(),
                    mark: WORDS.into_iter().find(has).unwrap_or(GearboxMark::Waiting),
                    time,
                    pressure,
                    engages: clutch.engages.map(|one| GearboxShift {
                        from: one.from,
                        to: one.to,
                    }),
                }
            })
            .collect()
    }

    /// Every judged correction with the limit on its side of nought, and what
    /// part of the way to it it has gone; the time of every clutch first.
    fn points(&self) -> Vec<(GearboxPoint, GearboxMark, f64)> {
        let mut points = Vec::new();
        let wear = self.kind.wear.as_ref();
        for (measure, part) in measures(&self.kind) {
            for clutch in &self.kind.clutches {
                let GearboxValue { mark, value, .. } = self.value(clutch, measure);
                let limit = match (part.limits, value) {
                    (Some(limits), Some(value)) if value < 0 => Some(limits.min),
                    (Some(limits), _) => Some(limits.max),
                    _ => wear
                        .filter(|wear| wear.clutch == clutch.name)
                        .map(|wear| f64::from(wear.from)),
                };
                let (Some(value), Some(limit)) = (value, limit) else {
                    continue;
                };
                let point = GearboxPoint {
                    clutch: clutch.name.clone(),
                    measure: told_measure(measure),
                    value,
                    limit: limit as i32,
                };
                points.push((point, mark, f64::from(value) / limit));
            }
        }
        points
    }

    fn outside(&self) -> Vec<GearboxPoint> {
        let points = self.points().into_iter();
        points
            .filter(|(_, mark, _)| *mark == GearboxMark::Bad)
            .map(|(point, ..)| point)
            .collect()
    }

    fn nearest(&self) -> Option<GearboxPoint> {
        let is_good = self.finding == Some(GearboxFinding::Good);
        let points = self.points().into_iter().filter(|_| is_good);
        points
            .reduce(|near, one| if one.2 > near.2 { one } else { near })
            .map(|(point, ..)| point)
    }

    fn reading(&self, role: GearboxRole) -> Option<f64> {
        let reading = self.kind.readings.iter().find(|one| one.role == role)?;
        let bytes = self.answer(Asks::Reading(role))?;
        let bytes = bytes.get(..usize::from(reading.length))?;
        let whole = bytes
            .iter()
            .fold(0i64, |number, byte| number << 8 | i64::from(*byte));
        let range = 1i64 << (8 * bytes.len());
        let number = match reading.signed && whole >= range / 2 {
            true => whole - range,
            false => whole,
        };
        Some(number as f64 * reading.scale + reading.offset)
    }

    /// The numbers of this moment, against what the lesson under way asks for.
    fn moment(&self, lesson: Option<&Lesson<'_>>) -> GearboxMoment {
        let place = self.drive.place.as_ref();
        let needs = lesson.map(|one| one.needs(place, self.drive.leg));
        let [revs, torque] = needs.unwrap_or_default();
        let held = lesson.filter(|one| {
            one.way() != GearboxWay::UpAndDown && self.drive.leave.is_none() && place.is_some()
        });
        GearboxMoment {
            gear: place.map(Place::told),
            gear_fits: held.map(|one| place == Some(&Place::Gear(one.gear()))),
            revs: against(self.reading(GearboxRole::EngineSpeed), revs),
            oil: against(
                self.reading(GearboxRole::Oil),
                lesson.map(|_| self.kind.oil),
            ),
            torque: against(self.reading(GearboxRole::Torque), torque),
        }
    }

    fn route_validation(&self) -> String {
        match self.synthetic {
            true => "SYNTHETIC".into(),
            false => self.entries[0].route_validation.clone(),
        }
    }

    fn snapshot(&self, report_available: bool) -> GearboxSnapshot {
        let is_taught =
            self.state == GearboxState::Running && self.finding == Some(GearboxFinding::Learning);
        let lesson = is_taught.then(|| self.lesson()).flatten();
        let has_learned = self
            .finding
            .is_some_and(|one| one != GearboxFinding::Learning);
        GearboxSnapshot {
            state: self.state,
            verdict: self.verdict,
            finding: self.finding,
            clutches: self.clutches(),
            learned_from: self.kind.learned_from,
            time: self.kind.time.as_ref().map(scale),
            pressure: Some(scale(&self.kind.pressure)),
            wear: self.wear(),
            moment: self.moment(lesson.as_ref()),
            lesson: lesson.map(|lesson| self.told_lesson(&lesson)),
            nearest: self.nearest(),
            outside: self.outside(),
            car_number: self.its_number(),
            codes: self.codes,
            wear_codes: self.wear_codes.iter().cloned().collect(),
            lever_after: self.kind.on_the_spot && self.has_taught && has_learned,
            route_validation: self.route_validation(),
            error: None,
            report_available,
        }
    }

    fn wear(&self) -> Option<GearboxWear> {
        self.kind.wear.as_ref().map(|wear| GearboxWear {
            clutch: wear.clutch.clone(),
            from: wear.from,
        })
    }

    fn told_lesson(&self, lesson: &Lesson<'_>) -> GearboxLesson {
        let speed = narrowest(lesson.taught.iter().filter_map(|one| one.speed));
        GearboxLesson {
            measure: told_measure(lesson.taught[0].measure),
            clutches: lesson.taught.iter().map(|one| one.clutch.clone()).collect(),
            way: lesson.way(),
            gear: lesson.gear(),
            down_to: lesson.down_to(),
            ends: lesson.ends(),
            slow_in: lesson.slow_in,
            speed_from: speed.map(|one| one.min),
            speed_to: speed.map(|one| one.max),
            hint: self.hint,
        }
    }

    fn report(&self) -> Value {
        let lasted = self.last_request.map(|last| last - self.started);
        json!({
            "schema": GEARBOX_SCHEMA,
            "schema_version": 1,
            "run_id": format!("gearbox-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": GEARBOX_OPERATION,
            "safety_class": GEARBOX_SAFETY_CLASS,
            "route_validation": self.route_validation(),
            "validation": "the module's own corrections as it gave them; the limits, the order they are judged in and the drive are SDD's",
            "started_unix_ms": self.started_unix_ms,
            "lasted_ms": lasted.unwrap_or_default().as_millis() as u64,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "ecu_family": self.ecu_family,
            "kind": self.kind.id,
            "verdict": self.verdict,
            "finding": self.finding,
            "outside": self.outside(),
            "clutches": self.clutches(),
            "learned_from": self.kind.learned_from,
            "limits": { "time": self.kind.time.as_ref().map(scale), "pressure": scale(&self.kind.pressure) },
            "wear": self.wear(),
            "car_number": self.its_number(),
            "fault_codes_held": self.codes,
            "fault_codes_of_the_wear": self.wear_codes,
            "taught_while_it_went_on": self.has_taught,
            "moment_at_the_end": self.moment(None),
            "changes": self.changes,
            "reads": self.entries.iter().filter_map(|entry| entry.record.as_ref()).collect::<Vec<_>>(),
        })
    }
}

/// What a clutch of this kind is corrected in, in the order it is judged.
fn measures(kind: &GearboxKind) -> Vec<(data::GearboxMeasured, &GearboxMeasure)> {
    let time = kind.time.as_ref();
    let time = time.map(|part| (data::GearboxMeasured::Time, part));
    let pressure = (data::GearboxMeasured::Pressure, &kind.pressure);
    time.into_iter().chain([pressure]).collect()
}

fn part_of(kind: &GearboxKind, measure: data::GearboxMeasured) -> Option<&GearboxMeasure> {
    let its = measures(kind).into_iter();
    its.filter(|(one, _)| *one == measure)
        .map(|one| one.1)
        .next()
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

/// What an answer with a number for each clutch has for this one.
fn corrections(answer: &[u8], clutch: &data::GearboxClutch) -> Option<i32> {
    let at = usize::from(clutch.at);
    let bytes = answer.get(at..at + 2)?;
    Some(i32::from(i16::from_be_bytes([bytes[0], bytes[1]])))
}

/// Whether the number a module holds is the car's own.
pub(crate) fn compared(its: Option<&String>, own: Option<&String>) -> ModuleCarNumber {
    match (its, own) {
        (Some(its), Some(own)) if its == own => ModuleCarNumber::Same,
        (Some(_), Some(_)) => ModuleCarNumber::Another,
        (Some(_), None) => ModuleCarNumber::NotCompared,
        (None, _) => ModuleCarNumber::Untold,
    }
}

/// A car's number, where these bytes are one.
pub(crate) fn number_in(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let text = text.trim_matches(|one: char| one.is_whitespace() || one == '\0');
    let is_one = text.len() == 17 && text.bytes().all(|one| one.is_ascii_alphanumeric());
    // A module nobody has written it to is filled with one sign over and over.
    let is_blank = text.bytes().all(|one| Some(one) == text.bytes().next());
    (is_one && !is_blank).then(|| text.to_ascii_uppercase())
}

fn narrowest(ranges: impl Iterator<Item = GearboxRange>) -> Option<GearboxRange> {
    ranges.reduce(|one, other| GearboxRange {
        min: one.min.max(other.min),
        max: one.max.min(other.max),
    })
}

fn against(value: Option<f64>, range: Option<GearboxRange>) -> CheckReading {
    CheckReading {
        value,
        min: range.map(|one| one.min),
        max: range.map(|one| one.max),
        fits: value.zip(range).map(|(value, range)| range.has(value)),
    }
}

fn scale(part: &GearboxMeasure) -> GearboxScale {
    GearboxScale {
        unit: part.unit.clone(),
        from: part.scale.min,
        to: part.scale.max,
        min: part.limits.map(|one| one.min),
        max: part.limits.map(|one| one.max),
    }
}

fn told_measure(measure: data::GearboxMeasured) -> GearboxMeasured {
    match measure {
        data::GearboxMeasured::Time => GearboxMeasured::Time,
        data::GearboxMeasured::Pressure => GearboxMeasured::Pressure,
    }
}

/// SDD has no check for this car, or it cannot be begun.
pub fn not_offered(reason: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The check of the gearbox cannot begin".into(),
        technical_details: Some(reason.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle() -> GearboxSnapshot {
    GearboxSnapshot {
        state: GearboxState::Idle,
        verdict: None,
        finding: None,
        clutches: Vec::new(),
        learned_from: 0,
        time: None,
        pressure: None,
        wear: None,
        moment: GearboxMoment::default(),
        lesson: None,
        nearest: None,
        outside: Vec::new(),
        car_number: ModuleCarNumber::Waiting,
        codes: None,
        wear_codes: Vec::new(),
        lever_after: false,
        route_validation: String::new(),
        error: None,
        report_available: false,
    }
}
