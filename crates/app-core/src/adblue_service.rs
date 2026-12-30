//! SDD's two checks of the fluid a diesel's exhaust is cleaned with
//! (`ADR-0059`): how much of it is in the tank, and the drive on which the
//! engine tries whether the catalyst cleans.
//!
//! What is asked for is SDD's, and so are the limits and what is to be done
//! about each. Four things differ from its two programs. Both are one check
//! here: standing, it says how much may be added, and offers the drive where
//! the engine keeps the warning the drive is for. The end of the drive SDD has
//! the person watch for on the instruments: here the engine is asked by the
//! standard's own request whether it has tried the catalyst, and its codes
//! whether they are still in force. A level the sensor does not see is said to
//! be that, and not taken for an empty tank. And what the module does not tell
//! is said to be untold.
//!
//! One read at a time, no closer together than the live read allows itself
//! (`ADR-0022`). This owns the plan, the judgement and the drive; the core's
//! loop asks for one step at a time.

use crate::live_read_service::{LIVE_READ_FLOOR, LIVE_READ_TIMEOUT};
use crate::misfire_service::exchange;
use crate::module_read_service::{hex, ModuleReadService};
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use crate::stop_start_service::prepare;
use app_contracts::{
    AdBlueCatalyst, AdBlueFault, AdBlueFinding, AdBlueHint, AdBlueLevel, AdBlueMoment, AdBluePoint,
    AdBlueRequest, AdBlueRoad, AdBlueSays, AdBlueSnapshot, AdBlueState, AdBlueVerdict, AdBlueZone,
    AdapterInfo, CheckReading, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage,
    ModuleReadKind, ModuleReadRequest, VehicleContextInput,
};
use diagnostic_execution::{
    prepare_standard_obd_transaction, PreparedDiagnosticTransaction, StandardObdResponder,
};
use diagnostic_session::adblue::{
    self as data, is_so, read, stored_at, AdBlueFlag, AdBlueRange, AdBlueReading, CarAdBlue,
};
use diagnostic_session::KnowledgeLibrary;
use mongoose_jlr::{ExchangeTrace, MongooseJ1979ReadResult, MongooseUdsReadResult};
use obd_j1979::{decode_response as decode_standard, J1979Request, J1979Response, ParameterValue};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, DtcStatusReport, NegativeResponseCode, PreparedUdsTransaction, UdsReadOutcome,
};

pub const ADBLUE_TIMEOUT: Duration = LIVE_READ_TIMEOUT;
pub const ADBLUE_SCHEMA: &str = "prowlone.adblue-check";
pub const ADBLUE_OPERATION: &str = "ADBLUE_CHECK";
pub const ADBLUE_SAFETY_CLASS: &str = "READ_ONLY";

/// The standard's own parameters: whether each of the engine's trials is
/// complete, since its codes were cleared and in this drive, and its speed.
const TRIED_SINCE_CLEARED: u8 = 0x01;
const TRIED_IN_THIS_DRIVE: u8 = 0x41;
const ENGINE_SPEED: u8 = 0x0C;
/// What the standard calls the trial of this catalyst, on a diesel.
const ITS_TRIAL: &str = "NOx / SCR aftertreatment monitor";

/// Below this the engine is not running.
const ENGINE_RUNS_FROM: f64 = 300.0;
/// So long after the engine's trial its warning is looked for once more: the
/// code is let go a moment later.
const WARNING_GOES_IN: Duration = Duration::from_secs(30);
/// A point of the trail is kept no oftener, and no more of them than this.
const POINT_EVERY: Duration = Duration::from_secs(4);
const POINTS: usize = 120;
/// Standing, once all is read, the level is asked for no oftener than this.
const LEVEL_EVERY: Duration = Duration::from_millis(500);
/// Between two reads of one moment farther apart than this the time is not
/// counted: something else had the cable, or the car was not heard.
const ONE_MOMENT: Duration = Duration::from_secs(5);
/// After so many failures in a row what was never answered is not asked again.
const FAILURES_BEFORE_DROP: u32 = 3;
/// A module that says nothing at all for so long is not there.
const SILENT_AFTER: Duration = Duration::from_secs(10);
/// The drive is not left on by itself for longer than this.
const LASTS_AT_MOST: Duration = Duration::from_secs(2 * 3600);

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

/// A request to the engine's module, by its own protocol or by the standard's.
#[derive(Clone)]
pub enum AdBlueTransaction {
    Module(PreparedUdsTransaction),
    Standard(PreparedDiagnosticTransaction),
}

pub enum AdBlueResult {
    Module(Result<MongooseUdsReadResult, DiagnosticError>),
    Standard(Result<MongooseJ1979ReadResult, DiagnosticError>),
}

pub struct AdBlueDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: AdBlueTransaction,
}

/// The run's next step.
pub enum AdBlueStep {
    Ask(Box<AdBlueDue>),
    /// Too soon for another request.
    Rest,
    Ended,
}

/// What a request is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asks {
    Identifier(u16),
    Codes,
    /// What the standard has every engine tell.
    Standard(J1979Request),
}

struct Entry {
    asks: Asks,
    route_validation: String,
    transaction: AdBlueTransaction,
    is_answered: bool,
    is_dropped: bool,
    failures: u32,
    record: Option<Value>,
}

/// Whether the engine has tried the catalyst, by its own word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Tried {
    since_cleared: Option<bool>,
    in_this_drive: Option<bool>,
}

/// What was still open in the course of the drive. Its end is told by one of
/// these that closes: what was closed before it says nothing of this drive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Open {
    since_cleared: bool,
    in_this_drive: bool,
    warning: bool,
}

#[derive(Default)]
struct Drive {
    /// When everything was last measured, and whether it was right then.
    last: Option<(Instant, bool)>,
    right: Duration,
    storing_since: Option<Instant>,
    had_pressure: bool,
    open: Open,
    /// When the engine was first found to have tried the catalyst.
    tried_at: Option<Instant>,
    trail: Vec<AdBluePoint>,
    last_point: Option<Instant>,
}

struct Run {
    id: u64,
    state: AdBlueState,
    verdict: Option<AdBlueVerdict>,
    finding: Option<AdBlueFinding>,
    started: Instant,
    ended: Option<Instant>,
    started_unix_ms: u64,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    its: CarAdBlue,
    entries: Vec<Entry>,
    answers: BTreeMap<u16, Vec<u8>>,
    /// What has to be read before anything is said.
    due: BTreeSet<usize>,
    faults: Option<Vec<AdBlueFault>>,
    tried: Tried,
    engine_speed: Option<f64>,
    /// The engine refuses to know of the level.
    is_not_fitted: bool,
    /// The level as it was before the drive.
    before: Option<AdBlueLevel>,
    drive: Option<Drive>,
    turn: usize,
    asked: u64,
    last_request: Option<Instant>,
    /// When the module last answered anything at all.
    heard: Instant,
    synthetic: bool,
}

#[derive(Default)]
pub struct AdBlueService {
    run: Option<Run>,
    last_report: Option<Value>,
    refusal: Option<DiagnosticError>,
}

impl AdBlueService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self, now: Instant) -> AdBlueSnapshot {
        match &self.run {
            Some(run) => run.snapshot(self.last_report.is_some(), now),
            None => AdBlueSnapshot {
                error: self.refusal.clone(),
                ..idle()
            },
        }
    }

    /// No check begins, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> AdBlueSnapshot {
        self.run = None;
        self.last_report = None;
        self.refusal = Some(error);
        idle_with(self.refusal.clone())
    }

    pub fn is_running(&self) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.state == AdBlueState::Running)
    }

    /// The engine of this car has said that there is no such tank.
    pub fn has_said_none(&self, context: &VehicleContextInput) -> bool {
        self.run.as_ref().is_some_and(|run| {
            run.context == *context && run.finding == Some(AdBlueFinding::NotFitted)
        })
    }

    /// Standing, or the drive: a level measured just before goes with it.
    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        request: &AdBlueRequest,
        its: CarAdBlue,
        drives: bool,
        now: Instant,
    ) -> AdBlueSnapshot {
        let last = self.run.take().filter(|run| run.context == request.context);
        let before = last.and_then(|run| run.level(now));
        match Run::plan(library, adapter, request, its, now) {
            Ok(mut run) => {
                if drives {
                    run.before = before.map(|level| AdBlueLevel {
                        settles_in: 0,
                        is_from_before: true,
                        ..level
                    });
                    run.drive = Some(Drive::default());
                }
                self.refusal = None;
                self.last_report = None;
                self.run = Some(run);
                self.snapshot(now)
            }
            Err(error) => self.refuse(error),
        }
    }

    pub fn next_step(&mut self, now: Instant) -> AdBlueStep {
        let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == AdBlueState::Running)
        else {
            return AdBlueStep::Ended;
        };
        if now.duration_since(run.started) >= LASTS_AT_MOST {
            self.finish(AdBlueVerdict::Ended, now);
            return AdBlueStep::Ended;
        }
        let floor = match run.drive.is_none() && run.due.is_empty() {
            true => LEVEL_EVERY,
            false => LIVE_READ_FLOOR,
        };
        if run
            .last_request
            .is_some_and(|last| now.duration_since(last) < floor)
        {
            return AdBlueStep::Rest;
        }
        run.last_request = Some(now);
        let index = run.next_index();
        AdBlueStep::Ask(Box::new(AdBlueDue {
            index,
            ecu_family: run.its.ecu_family.clone(),
            transaction: run.entries[index].transaction.clone(),
        }))
    }

    /// What one read brought.
    pub fn record(
        &mut self,
        index: usize,
        result: AdBlueResult,
        trace: Option<ExchangeTrace>,
        synthetic: bool,
        now: Instant,
    ) {
        let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == AdBlueState::Running)
        else {
            return;
        };
        run.synthetic |= synthetic;
        run.record(index, result, trace.as_ref(), now);
        if now.duration_since(run.heard) >= SILENT_AFTER {
            self.finish(AdBlueVerdict::NoAnswer, now);
        } else if run.go_on(now) {
            self.finish(AdBlueVerdict::Done, now);
        }
    }

    /// The check is over. Ending it twice changes nothing: the first word on
    /// how it ended stands.
    pub fn finish(&mut self, verdict: AdBlueVerdict, now: Instant) {
        if let Some(run) = self
            .run
            .as_mut()
            .filter(|run| run.state == AdBlueState::Running)
        {
            run.state = AdBlueState::Finished;
            run.verdict = Some(verdict);
            run.ended = Some(now);
            if run.drive.is_some() && run.finding.is_none() {
                run.finding = Some(run.end_of_the_drive());
            }
            self.last_report = (run.asked > 0).then(|| run.report(now));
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
        request: &AdBlueRequest,
        its: CarAdBlue,
        now: Instant,
    ) -> Result<Self, DiagnosticError> {
        let context = &request.context;
        let drive = &its.parts.drive;
        // The level first: an engine that knows of none is asked no more.
        let mut identifiers = vec![its.parts.level.identifier, its.parts.fluid.identifier];
        identifiers.extend(its.except.as_ref().map(|one| one.identifier));
        identifiers.extend([drive.catalyst.identifier, drive.ammonia.identifier]);
        let flags = [
            &drive.pressure,
            &drive.sensors,
            &drive.storing,
            &drive.ordinary,
        ];
        identifiers.extend(flags.map(|flag| flag.identifier));
        let mut entries: Vec<Entry> = Vec::new();
        for identifier in identifiers {
            let asks = Asks::Identifier(identifier);
            if entries.iter().all(|one| one.asks != asks) {
                let (transaction, route) = prepare(library, context, &its.ecu_family, identifier)?;
                entries.push(entry(asks, AdBlueTransaction::Module(transaction), route));
            }
        }
        let codes = ModuleReadRequest {
            context: context.clone(),
            ecu_family: its.ecu_family.clone(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
        };
        let codes = ModuleReadService::prepare(library, &codes)?;
        let transaction = AdBlueTransaction::Module(codes.transaction);
        entries.push(entry(Asks::Codes, transaction, codes.route_validation));
        // Where the module is not at the standard's address for the engine it
        // is not asked by the standard, and the instruments say the end.
        let responder = its
            .identifiers
            .and_then(|(request, response)| StandardObdResponder::at(request, response));
        let standard =
            J1979Request::current_data(&[TRIED_SINCE_CLEARED, ENGINE_SPEED, TRIED_IN_THIS_DRIVE]);
        if let (Some(responder), Ok(request)) = (responder, standard) {
            if let Ok(transaction) = prepare_standard_obd_transaction(request, responder) {
                let route = entries[0].route_validation.clone();
                let transaction = AdBlueTransaction::Standard(transaction);
                entries.push(entry(Asks::Standard(request), transaction, route));
            }
        }
        Ok(Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: AdBlueState::Running,
            verdict: None,
            finding: None,
            started: now,
            ended: None,
            started_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64),
            context: context.clone(),
            adapter: adapter.cloned(),
            its,
            answers: BTreeMap::new(),
            due: (0..entries.len()).collect(),
            entries,
            faults: None,
            tried: Tried::default(),
            engine_speed: None,
            is_not_fitted: false,
            before: None,
            drive: None,
            turn: 0,
            asked: 0,
            last_request: None,
            heard: now,
            synthetic: false,
        })
    }

    /// All of it once. Then, standing, the level until the sensor has come to
    /// rest; and on the drive what the catalyst does every other time, and in
    /// turn between: whether the engine has tried it, what it does out of the
    /// ordinary, and its codes.
    fn next_index(&mut self) -> usize {
        self.asked += 1;
        if let Some(first) = self.due.first() {
            return *first;
        }
        let turn = self.turn;
        self.turn += 1;
        let parts = &self.its.parts;
        let of = |asks: &dyn Fn(&Asks) -> bool| {
            let is_it = |one: &Entry| asks(&one.asks) && !one.is_dropped;
            self.entries.iter().position(is_it)
        };
        let told = |identifier: u16| of(&|asks| *asks == Asks::Identifier(identifier));
        let wanted = match (&self.drive, turn % 8) {
            (None, 7) => told(parts.fluid.identifier),
            (None, _) => told(parts.level.identifier),
            (Some(_), 1 | 5) => of(&|asks| matches!(asks, Asks::Standard(_))),
            (Some(_), 3) => told(parts.drive.ordinary.identifier),
            (Some(_), 7) => of(&|asks| *asks == Asks::Codes),
            (Some(_), _) => None,
        };
        wanted
            .or_else(|| match self.drive {
                Some(_) => told(parts.drive.catalyst.identifier),
                None => told(parts.level.identifier),
            })
            .unwrap_or_default()
    }

    fn record(
        &mut self,
        index: usize,
        result: AdBlueResult,
        trace: Option<&ExchangeTrace>,
        now: Instant,
    ) {
        let asks = self.entries[index].asks;
        let (record, is_told, is_refused) = match (&self.entries[index].transaction, result) {
            (AdBlueTransaction::Module(transaction), AdBlueResult::Module(result)) => {
                let transaction = transaction.clone();
                let record = self.record_of(index, &transaction, &result, trace);
                let brought = result.ok().and_then(|raw| {
                    self.heard = now;
                    decode_response(&transaction, &raw.raw_diagnostic_response).ok()
                });
                let is_refused = matches!(
                    &brought,
                    Some(Some(UdsReadOutcome::Negative(refusal)))
                        if refusal.code == NegativeResponseCode::RequestOutOfRange
                );
                (record, self.take(brought.flatten()), is_refused)
            }
            (AdBlueTransaction::Standard(transaction), AdBlueResult::Standard(result)) => {
                let record = exchange(transaction, &result, trace);
                let Asks::Standard(request) = asks else {
                    return;
                };
                let brought = result.ok().map(|raw| {
                    self.heard = now;
                    decode_standard(request, &raw.raw_diagnostic_response)
                });
                let is_refused = matches!(brought, Some(Err(_)));
                (record, self.take_the_standards(brought), is_refused)
            }
            _ => return,
        };
        let entry = &mut self.entries[index];
        entry.record = Some(record);
        if is_told {
            entry.is_answered = true;
            entry.failures = 0;
            self.due.remove(&index);
            self.follow(asks, now);
            return;
        }
        entry.failures += 1;
        // The drive goes by the catalyst: what is not told of it standing may
        // be on the road.
        let parts = &self.its.parts;
        let is_led_by =
            self.drive.is_some() && asks == Asks::Identifier(parts.drive.catalyst.identifier);
        if is_refused || entry.failures >= FAILURES_BEFORE_DROP {
            entry.is_dropped = !entry.is_answered && !is_led_by;
            self.due.remove(&index);
        }
        self.is_not_fitted |=
            is_refused && asks == Asks::Identifier(parts.level.identifier) && !entry.is_answered;
    }

    fn record_of(
        &self,
        index: usize,
        transaction: &PreparedUdsTransaction,
        result: &Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
    ) -> Value {
        let identity = ReadIdentity {
            context: &self.context,
            ecu_family: &self.its.ecu_family,
            operation: ADBLUE_OPERATION,
            route_validation: match self.synthetic {
                true => "SYNTHETIC",
                false => self.entries[index].route_validation.as_str(),
            },
            adapter: self.adapter.as_ref(),
        };
        let outcome = match result {
            Ok(raw) => ReadOutcome::Answered(raw),
            Err(error) => ReadOutcome::Failed(error),
        };
        json!(read_record(identity, transaction, outcome, None, trace))
    }

    /// Whether the module said what was asked for.
    fn take(&mut self, brought: Option<UdsReadOutcome>) -> bool {
        match brought {
            Some(UdsReadOutcome::DataByIdentifier { identifier, data }) => {
                self.answers.insert(identifier, data);
                true
            }
            Some(UdsReadOutcome::DtcReport(report)) => {
                self.faults = Some(self.its_faults(&report));
                true
            }
            _ => false,
        }
    }

    fn take_the_standards(
        &mut self,
        brought: Option<Result<J1979Response, obd_j1979::J1979Error>>,
    ) -> bool {
        let Some(Ok(J1979Response::CurrentData(values))) = brought else {
            return false;
        };
        let tried = |pid: u8| {
            let mut its = values.iter();
            let its = its.find(|one| one.pid == pid && one.name == ITS_TRIAL)?;
            match &its.value {
                ParameterValue::Text(said) if said == "complete" => Some(true),
                ParameterValue::Text(said) if said == "incomplete" => Some(false),
                _ => None,
            }
        };
        self.tried = Tried {
            since_cleared: tried(TRIED_SINCE_CLEARED),
            in_this_drive: tried(TRIED_IN_THIS_DRIVE),
        };
        let speed = values.iter().find(|one| one.pid == ENGINE_SPEED);
        self.engine_speed = speed.and_then(|one| match one.value {
            ParameterValue::Number(speed) => Some(speed),
            _ => None,
        });
        true
    }

    fn its_faults(&self, report: &DtcStatusReport) -> Vec<AdBlueFault> {
        let mut faults: Vec<AdBlueFault> = Vec::new();
        for held in &report.records {
            let code = held.j2012_code();
            let mut known = self.its.parts.codes.iter();
            let Some(known) = known.find(|one| one.code == code) else {
                continue;
            };
            let in_force = is_in_force(held.status, report.status_availability_mask);
            // The same code of two kinds of fault is one code here.
            match faults.iter_mut().find(|one| one.code == code) {
                Some(one) => one.in_force |= in_force,
                None => faults.push(AdBlueFault {
                    code,
                    says: match known.says {
                        data::AdBlueSays::Warning => AdBlueSays::Warning,
                        data::AdBlueSays::Low => AdBlueSays::Low,
                        data::AdBlueSays::Fault => AdBlueSays::Fault,
                    },
                    in_force,
                }),
            }
        }
        faults
    }

    fn has_in_force(&self, says: AdBlueSays) -> bool {
        let mut faults = self.faults.iter().flatten();
        faults.any(|one| one.says == says && one.in_force)
    }

    fn number(&self, reading: &AdBlueReading) -> Option<(f64, bool)> {
        read(reading, self.answers.get(&reading.identifier)?)
    }

    fn flag(&self, flag: &AdBlueFlag) -> Option<bool> {
        is_so(flag, self.answers.get(&flag.identifier)?)
    }

    /// Nought is no temperature: nothing has been measured yet.
    fn catalyst(&self) -> Option<f64> {
        self.number(&self.its.parts.drive.catalyst)
            .filter(|(_, told)| *told)
            .map(|(number, _)| tenths(number))
    }

    /// What the catalyst holds, and what it is to hold as warm as it is now.
    fn ammonia(&self) -> (Option<f64>, Option<AdBlueRange>) {
        let drive = &self.its.parts.drive;
        let Some(warm) = self.catalyst() else {
            return (None, None);
        };
        let held = self.number(&drive.ammonia).map(|(number, _)| number);
        (held, stored_at(drive, warm))
    }

    /// The car has the menu's item and an engine without the tank.
    fn is_excepted(&self) -> bool {
        self.its.except.as_ref().is_some_and(|except| {
            let told = self.answers.get(&except.identifier);
            told.is_some_and(|told| told.starts_with(except.begins.as_bytes()))
        })
    }

    // ------------------------------------------------------------- the drive

    /// Something new was read on the drive: the time that all was right for,
    /// the pressure, the ammonia being taken in, and where the catalyst is.
    fn follow(&mut self, asks: Asks, now: Instant) {
        let parts = &self.its.parts.drive;
        if self.drive.is_none() || asks != Asks::Identifier(parts.catalyst.identifier) {
            return;
        }
        let pressure = self.flag(&parts.pressure) == Some(true);
        let storing = self.flag(&parts.storing) == Some(true);
        let is_right = self.is_right();
        let is_off = self.engine_runs() == Some(false);
        let (catalyst, (ammonia, _)) = (self.catalyst(), self.ammonia());
        let Some(drive) = &mut self.drive else { return };
        if let Some((last, was_right)) = drive.last {
            let since = now.duration_since(last);
            if was_right && is_right && since <= ONE_MOMENT {
                drive.right += since;
            }
        }
        drive.last = Some((now, is_right));
        // With the engine off there is none, and that is no loss.
        drive.had_pressure = pressure || drive.had_pressure && !is_off;
        match (storing, drive.storing_since) {
            (true, None) => drive.storing_since = Some(now),
            // It is not taken in any more: the minutes begin anew.
            (false, Some(_)) => {
                drive.storing_since = None;
                drive.right = Duration::ZERO;
            }
            _ => {}
        }
        let is_due = drive
            .last_point
            .map_or(true, |last| now.duration_since(last) >= POINT_EVERY);
        if let (true, Some(catalyst), Some(ammonia)) = (is_due, catalyst, ammonia) {
            drive.last_point = Some(now);
            drive.trail.push(AdBluePoint { catalyst, ammonia });
            if drive.trail.len() > POINTS {
                let mut at = 0;
                drive.trail.retain(|_| {
                    at += 1;
                    at % 2 == 1
                });
            }
        }
    }

    /// The catalyst is as warm as it is to be, and holds what it is to hold.
    fn is_right(&self) -> bool {
        let wanted = self.its.parts.drive.wanted;
        let is_warm = self.catalyst().is_some_and(|warm| wanted.has(warm));
        let (held, right) = self.ammonia();
        is_warm && held.zip(right).is_some_and(|(held, right)| right.has(held))
    }

    /// Says what the answers say once all that is due is read. True where the
    /// check is over.
    fn go_on(&mut self, now: Instant) -> bool {
        if self.is_not_fitted || self.is_excepted() {
            self.finding = Some(AdBlueFinding::NotFitted);
            return true;
        }
        if !self.due.is_empty() {
            return false;
        }
        let warns = self.has_in_force(AdBlueSays::Warning);
        let tried = self.tried;
        let Some(drive) = &mut self.drive else {
            let is_at_rest = self.settles_in(now) == 0;
            self.finding = is_at_rest.then(|| self.judge());
            return is_at_rest;
        };
        let open = &mut drive.open;
        open.since_cleared |= tried.since_cleared == Some(false);
        open.in_this_drive |= tried.in_this_drive == Some(false);
        open.warning |= warns;
        let has_tried = open.since_cleared && tried.since_cleared == Some(true)
            || open.in_this_drive && tried.in_this_drive == Some(true)
            || open.warning && !warns;
        if has_tried && drive.tried_at.is_none() {
            drive.tried_at = Some(now);
            // Its codes are asked for at once.
            let codes = self.entries.iter().position(|one| one.asks == Asks::Codes);
            self.due
                .extend(codes.filter(|at| !self.entries[*at].is_dropped));
            return false;
        }
        let Some(tried_at) = drive.tried_at else {
            return false;
        };
        if warns && now.duration_since(tried_at) < WARNING_GOES_IN {
            return false;
        }
        self.finding = Some(self.end_of_the_drive());
        true
    }

    fn end_of_the_drive(&self) -> AdBlueFinding {
        let has_tried = self
            .drive
            .as_ref()
            .is_some_and(|one| one.tried_at.is_some());
        match (has_tried, self.has_in_force(AdBlueSays::Warning)) {
            (true, false) => AdBlueFinding::CatalystGood,
            (true, true) => AdBlueFinding::CauseRemains,
            (false, _) => AdBlueFinding::NotFinished,
        }
    }

    /// Standing: how much is in the tank, and whether the drive is wanted.
    fn judge(&self) -> AdBlueFinding {
        let parts = &self.its.parts;
        let Some(level) = self.level_now() else {
            return AdBlueFinding::NotTold;
        };
        let (Some(litres), Some(room)) = (level.litres, level.room) else {
            // Noughts for the temperature too: nothing is connected there.
            let is_open = self.number(&parts.fluid).is_some_and(|(_, told)| !told);
            return match is_open {
                true => AdBlueFinding::SensorOpen,
                false => AdBlueFinding::Unseen,
            };
        };
        let warns = self.has_in_force(AdBlueSays::Warning);
        if litres > level.full + parts.over_by {
            AdBlueFinding::TooFull
        } else if room > parts.short_by && self.has_in_force(AdBlueSays::Low) {
            AdBlueFinding::AddFirst
        } else if self.has_in_force(AdBlueSays::Fault) || warns && !self.its.has_drive {
            AdBlueFinding::Faults
        } else if warns {
            AdBlueFinding::DriveNeeded
        } else if room > parts.short_by {
            AdBlueFinding::MayAdd
        } else {
            AdBlueFinding::Enough
        }
    }

    // ------------------------------------------------------------- the level

    /// Seconds until the sensor has come to rest after the ignition was
    /// switched on. When that was nobody says: the check's own beginning is
    /// gone by.
    fn settles_in(&self, now: Instant) -> u32 {
        let settles = u32::from(self.its.parts.settles_s);
        let since = self.ended.unwrap_or(now).duration_since(self.started);
        settles.saturating_sub(since.as_secs() as u32)
    }

    /// The level just measured: nothing until it is told.
    fn level_now(&self) -> Option<AdBlueLevel> {
        let (height, told) = self.number(&self.its.parts.level)?;
        let tank = &self.its.tank;
        let litres = told.then(|| tank.litres(height));
        // With more in it than the smaller of the two holds it is the larger.
        let most = tank.full + self.its.parts.over_by;
        let larger = self.its.or_full;
        let (full, or_full) = match larger.filter(|_| litres.is_some_and(|one| one > most)) {
            Some(larger) => (larger, None),
            None => (tank.full, larger),
        };
        Some(AdBlueLevel {
            litres: litres.map(tenths),
            full,
            or_full,
            room: litres.map(|litres| ((full - litres) * 10.0 + 1e-6).floor() / 10.0 + 0.0),
            settles_in: 0,
            is_from_before: false,
        })
    }

    fn level(&self, now: Instant) -> Option<AdBlueLevel> {
        if self.before.is_some() {
            return self.before.clone();
        }
        let settles_in = match (&self.drive, self.verdict) {
            // One that was broken off is what it was then.
            (None, None | Some(AdBlueVerdict::Done)) => self.settles_in(now),
            _ => 0,
        };
        self.level_now().map(|level| AdBlueLevel {
            settles_in,
            is_from_before: self.drive.is_some(),
            ..level
        })
    }

    // ------------------------------------------------------- what is shown

    /// The first thing that is wrong, in the order it can be put right in.
    fn hint(&self, drive: &Drive) -> AdBlueHint {
        let parts = &self.its.parts.drive;
        if drive.tried_at.is_some() {
            return AdBlueHint::SeeTheWarning;
        }
        if !self.due.is_empty() {
            return AdBlueHint::Reading;
        }
        if self.engine_runs() == Some(false) {
            return AdBlueHint::StartTheEngine;
        }
        if self.flag(&parts.ordinary) == Some(false) {
            return AdBlueHint::LetItFinish;
        }
        let Some(warm) = self.catalyst() else {
            return AdBlueHint::Untold;
        };
        if warm < parts.warm_from {
            return AdBlueHint::WarmUp;
        }
        let has_pressure = self.flag(&parts.pressure);
        if drive.had_pressure && has_pressure == Some(false) {
            return AdBlueHint::PressureLost;
        }
        // Too hot, or too little ammonia: it is burned faster than it comes.
        let (held, right) = self.ammonia();
        match held.zip(right) {
            _ if warm > parts.wanted.max => return AdBlueHint::LessGas,
            _ if warm < parts.wanted.min => return AdBlueHint::MoreGas,
            Some((held, right)) if held < right.min => return AdBlueHint::LessGas,
            Some((held, right)) if held > right.max => return AdBlueHint::MoreGas,
            _ => {}
        }
        match (has_pressure, self.flag(&parts.sensors)) {
            (Some(false), _) => AdBlueHint::WaitForThePressure,
            (_, Some(false)) => AdBlueHint::WaitForTheSensors,
            _ if drive.storing_since.is_some() => AdBlueHint::HoldOn,
            _ => AdBlueHint::Hold,
        }
    }

    fn engine_runs(&self) -> Option<bool> {
        self.engine_speed.map(|speed| speed >= ENGINE_RUNS_FROM)
    }

    fn moment(&self) -> AdBlueMoment {
        let parts = &self.its.parts;
        let drives = self.drive.is_some();
        let against = |value: Option<f64>, right: Option<AdBlueRange>| CheckReading {
            value,
            min: right.map(|one| one.min),
            max: right.map(|one| one.max),
            fits: value
                .filter(|_| drives)
                .map(|value| right.is_some_and(|right| right.has(value))),
        };
        let (held, right) = self.ammonia();
        let fluid = self.number(&parts.fluid).filter(|(_, told)| *told);
        AdBlueMoment {
            fluid: CheckReading {
                value: fluid.map(|(number, _)| number),
                ..CheckReading::default()
            },
            catalyst: against(self.catalyst(), Some(parts.drive.wanted)),
            ammonia: against(held, right),
            engine_runs: self.engine_runs(),
            pressure: self.flag(&parts.drive.pressure),
            sensors: self.flag(&parts.drive.sensors),
            ordinary: self.flag(&parts.drive.ordinary),
            storing: self.flag(&parts.drive.storing),
        }
    }

    fn road(&self, now: Instant) -> Option<AdBlueRoad> {
        let drive = self.drive.as_ref()?;
        let now = self.ended.unwrap_or(now);
        let since = |then: Instant| now.duration_since(then).as_secs() as u32;
        let open = drive.open;
        Some(AdBlueRoad {
            seconds: since(self.started),
            right_seconds: drive.right.as_secs() as u32,
            minutes: self.its.parts.drive.minutes,
            storing_seconds: drive.storing_since.map(since),
            hint: self.hint(drive),
            tells_the_end: open.since_cleared || open.in_this_drive || open.warning,
            trail: drive.trail.clone(),
        })
    }

    fn route_validation(&self) -> String {
        match self.synthetic {
            true => "SYNTHETIC".into(),
            false => self.entries[0].route_validation.clone(),
        }
    }

    fn snapshot(&self, report_available: bool, now: Instant) -> AdBlueSnapshot {
        let zone = data::zone(&self.its.parts.drive).into_iter();
        AdBlueSnapshot {
            state: self.state,
            verdict: self.verdict,
            finding: self.finding,
            level: self.level(now),
            faults: self.faults.clone(),
            catalyst: match self.tried.since_cleared {
                Some(true) => AdBlueCatalyst::Tried,
                Some(false) => AdBlueCatalyst::NotTried,
                None => AdBlueCatalyst::Untold,
            },
            moment: self.moment(),
            zone: zone
                .map(|([from, to], AdBlueRange { min, max })| AdBlueZone { from, to, min, max })
                .collect(),
            has_drive: self.its.has_drive,
            road: self.road(now),
            route_validation: self.route_validation(),
            error: None,
            report_available,
        }
    }

    fn report(&self, now: Instant) -> Value {
        let road = self.road(now);
        let answers = self.answers.iter();
        let answers: BTreeMap<_, _> = answers
            .map(|(identifier, told)| (format!("0x{identifier:04X}"), hex(told)))
            .collect();
        json!({
            "schema": ADBLUE_SCHEMA,
            "schema_version": 1,
            "run_id": format!("adblue-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": ADBLUE_OPERATION,
            "safety_class": ADBLUE_SAFETY_CLASS,
            "route_validation": self.route_validation(),
            "validation": "the module's own numbers as it gave them; the tank's table, the limits and the drive are SDD's, the end of the drive is the engine's own word by the standard's request",
            "started_unix_ms": self.started_unix_ms,
            "lasted_ms": self.ended.unwrap_or(now).duration_since(self.started).as_millis() as u64,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "ecu_family": self.its.ecu_family,
            "verdict": self.verdict,
            "finding": self.finding,
            "level": self.level(now),
            "faults": self.faults,
            "drove": road.as_ref().map(|one| one.seconds),
            "road": road,
            "tried_since_cleared": self.tried.since_cleared,
            "tried_in_this_drive": self.tried.in_this_drive,
            "moment_at_the_end": self.moment(),
            "last_answers_hex": answers,
            "reads": self.entries.iter().filter_map(|entry| entry.record.as_ref()).collect::<Vec<_>>(),
        })
    }
}

/// The code is still in force: its test fails now, or failed when it last ran
/// to its end and has not passed since. A module that does not say whether a
/// test fails is taken at its word that the code is there.
fn is_in_force(status: u8, told: u8) -> bool {
    const FAILS: u8 = 0x01;
    const FAILED_IN_THIS_CYCLE_OR_THE_LAST: u8 = 0x04;
    const NOT_RUN_IN_THIS_CYCLE: u8 = 0x40;
    if told & FAILS == 0 {
        return true;
    }
    let has_passed = status & (FAILS | NOT_RUN_IN_THIS_CYCLE) == 0;
    status & FAILS != 0 || status & FAILED_IN_THIS_CYCLE_OR_THE_LAST != 0 && !has_passed
}

fn entry(asks: Asks, transaction: AdBlueTransaction, route_validation: String) -> Entry {
    Entry {
        asks,
        route_validation,
        transaction,
        is_answered: false,
        is_dropped: false,
        failures: 0,
        record: None,
    }
}

fn tenths(number: f64) -> f64 {
    (number * 10.0).round() / 10.0 + 0.0
}

/// SDD has no check for this car, or it cannot be begun.
pub fn not_offered(reason: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The check of the exhaust fluid cannot begin".into(),
        technical_details: Some(reason.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle() -> AdBlueSnapshot {
    idle_with(None)
}

fn idle_with(error: Option<DiagnosticError>) -> AdBlueSnapshot {
    AdBlueSnapshot {
        state: AdBlueState::Idle,
        verdict: None,
        finding: None,
        level: None,
        faults: None,
        catalyst: AdBlueCatalyst::Untold,
        moment: AdBlueMoment::default(),
        zone: Vec::new(),
        has_drive: false,
        road: None,
        route_validation: String::new(),
        error,
        report_available: false,
    }
}
