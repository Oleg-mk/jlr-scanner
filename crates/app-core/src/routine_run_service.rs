//! Running a routine a module declares (`ADR-0036`, step 2): the on-demand
//! self test, `0x0202`, and - since the amendment of 2026-11-28 - the
//! resets of the reviewed table, each offered only where the module's own
//! index declares its identifier under a name the table covers.
//!
//! The shell's side of it, beside `dtc_clear_service`: the run is planned
//! from the same survey and the same resolved plan a read uses, and sent only
//! as prepared services. Since the amendment of 2026-12-19 it goes as SDD's
//! own data runs the routine on this module: in the default session or in
//! the extended one, with the byte SDD sends after the number where there is
//! one, for as long as SDD gives it. Where SDD asks for the routine's
//! results they are asked for until the module has them, and their first
//! byte is read as SDD reads it; where it asks for none, the module's answer
//! to the start is all there is, and the run is over when its time is. An
//! extended session is held by a keep-alive between steps and left once,
//! after the run, whatever ended it. Each step is one request over the
//! adapter, taken and released, so a stop gets through between two.
//! Nothing here decides whether the run was a good idea; the person did, in
//! the confirmation, and the record says so.

use crate::adapter_service::may_have_reached_the_car;
use crate::module_read_service::{hex, map_live_error, preparation_error};
use app_contracts::{
    AdapterInfo, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage, DtcSummary,
    ModuleReadReport, ModuleReadSnapshot, ModuleSurveyEntry, RoutineRunPlan, RoutineRunRequest,
    RoutineRunSnapshot, RoutineRunState, RoutineVerdict, RoutineWithheld,
};
use diagnostic_environment::DiagnosticEnvironmentResolution;
use diagnostic_session::{
    routine_runs::routine_run, validation_label, vehicle_context, KnowledgeLibrary,
};
use mongoose_jlr::{MongooseDiagnosticError, MongooseUdsServiceResult};
use serde_json::{json, Value};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_service_response, prepare_service_transaction, DiagnosticTargetIdentity,
    NegativeResponseCode, PreparedUdsService, RoutineKind, RoutineSession, RoutineStep,
    ServiceUdsIntent, StageTwoRoutine, UdsServiceOutcome, READ_DTC_INFORMATION_CAPABILITY,
    SELF_TEST_ROUTINE,
};

/// How long one step is given: the start, a keep-alive, one request for the
/// results, the stop, the way back to the default session.
pub const ROUTINE_STEP_TIMEOUT: Duration = Duration::from_secs(2);
/// The results are first asked for this long after the start, or once the
/// routine's whole time has run where it is shorter, as SDD asks for them.
pub const ROUTINE_RESULTS_AFTER: Duration = Duration::from_secs(2);
/// A keep-alive at most this long after the last exchange: ISO 14229's
/// server keeps the extended session five seconds without one.
pub const ROUTINE_KEEP_ALIVE_EVERY: Duration = Duration::from_millis(1500);
/// The record's schema in the session bundle (`ADR-0036`, decision 5).
pub const ROUTINE_RUN_SCHEMA: &str = "prowlone.routine-run";
pub const ROUTINE_RUN_SCHEMA_VERSION: u16 = 2;
/// The operation's name in `SAFETY_BOUNDARIES.md` and in every record.
pub const ROUTINE_RUN_OPERATION: &str = "ROUTINE_RUN";
pub const ROUTINE_RUN_SAFETY_CLASS: &str = "SERVICE_ROUTINE";
/// The identifiers the ODST pack gives the self test: the digits of `0x0202`.
const SELF_TEST_IDS: &[&str] = &["202", "0202"];

/// The three prepared steps of one run, from one plan, and what the data
/// says of the routine they run.
pub struct PreparedRoutineRun {
    pub start: PreparedUdsService,
    pub results: PreparedUdsService,
    pub stop: PreparedUdsService,
    pub route_validation: String,
    /// The routine as the reviewed table names it: identifier, name, kind,
    /// and the way SDD's data runs it on this module.
    pub routine: StageTwoRoutine,
    /// SDD's own name for it in this car's data.
    pub test_name: String,
    /// Whether the data gives it a screen (the self test) or not (a reset).
    pub screen: bool,
    /// How long SDD gives the routine: where it asks for no results the run
    /// is over after this long.
    pub time_ms: u32,
    /// The longest its results are waited for.
    pub timeout_ms: u32,
    /// How the first byte of the results is judged, where SDD asks for them.
    pub judged: Option<ResultsJudged>,
}

/// How SDD reads the first byte of a routine's results (`ADR-0036`,
/// amendment of 2026-12-19), by the specification its procedure names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultsJudged {
    /// The whole byte: 0 passed, 1 failed, 2 aborted.
    Completion,
    /// Its low half: 0 passed, 1 failed, 2 still running.
    State,
    /// Not judged: any positive answer ends the run.
    Any,
}

impl ResultsJudged {
    fn named(word: &str) -> Self {
        match word {
            "completion" => Self::Completion,
            "state" => Self::State,
            _ => Self::Any,
        }
    }

    /// What one results answer says: the routine is still running, or it is
    /// over with this verdict, or with none.
    fn read(self, status: &[u8]) -> Results {
        let Some(&first) = status.first() else {
            return Results::Over(None);
        };
        Results::Over(match (self, first, first & 0x0F) {
            (Self::State, _, 2) => return Results::StillRunning,
            (Self::Completion, 0, _) | (Self::State, _, 0) => Some(RoutineVerdict::Passed),
            (Self::Completion, 1, _) | (Self::State, _, 1) => Some(RoutineVerdict::Failed),
            (Self::Completion, 2, _) => Some(RoutineVerdict::Aborted),
            _ => None,
        })
    }
}

enum Results {
    StillRunning,
    Over(Option<RoutineVerdict>),
}

/// What the next step should do, by the clock and the data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoutineDue {
    /// Hold the extended session: a keep-alive.
    KeepAlive,
    /// Ask for the routine's results.
    RequestResults,
    /// The routine has had its time, and SDD asks it for nothing.
    Finish,
}

pub struct RoutineRunService {
    snapshot: RoutineRunSnapshot,
    prepared: Option<PreparedRoutineRun>,
    request: Option<RoutineRunRequest>,
    adapter: Option<AdapterInfo>,
    started: Option<Instant>,
    last_exchange: Option<Instant>,
    exchanges: Vec<(Vec<u8>, Vec<u8>)>,
    /// The fault-code read made before the run in this session, if any:
    /// what the test's codes are set against.
    before: Option<(ModuleReadSnapshot, ModuleReadReport)>,
    /// The run has ended and the extended session its start opened is still
    /// to be left; the record waits for that exchange.
    leaving: bool,
    /// The record of a run that ended, until the session report takes it.
    finished: Option<Value>,
    /// The link to the car the run goes over (the re-audit of 2026-12-22):
    /// every step of it is sent over this one, or not at all.
    link: u64,
    /// A test's hold on the start (2026-12-22); never set outside a test.
    #[cfg(test)]
    pub(crate) pause: Option<crate::Pause>,
}

impl Default for RoutineRunService {
    fn default() -> Self {
        Self::new()
    }
}

impl RoutineRunService {
    pub fn new() -> Self {
        Self {
            snapshot: idle(),
            prepared: None,
            request: None,
            adapter: None,
            started: None,
            last_exchange: None,
            exchanges: Vec::new(),
            before: None,
            leaving: false,
            finished: None,
            link: 0,
            #[cfg(test)]
            pause: None,
        }
    }

    pub fn snapshot(&self) -> RoutineRunSnapshot {
        let mut snapshot = self.snapshot.clone();
        if snapshot.state == RoutineRunState::Running {
            if let Some(started) = self.started {
                snapshot.elapsed_ms = started.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
            }
        }
        snapshot
    }

    pub fn is_running(&self) -> bool {
        self.snapshot.state == RoutineRunState::Running
    }

    /// The run ran and ended: completed, stopped, or timed out; or it may
    /// have run, and the module is read again to see what it holds. A
    /// refusal at the start ran nothing, and a failure may have run anything.
    pub fn has_ended(&self) -> bool {
        matches!(
            self.snapshot.state,
            RoutineRunState::Completed
                | RoutineRunState::Stopped
                | RoutineRunState::TimedOut
                | RoutineRunState::Unknown
        )
    }

    /// The link to the car the run goes over.
    pub fn link(&self) -> u64 {
        self.link
    }

    /// The link to the car moved under the run (the re-audit of 2026-12-22,
    /// finding 01): nothing more is sent over the new one - no keep-alive,
    /// no request for results, no stop, no way back - and what the module
    /// did is not known.
    pub fn record_link_moved(&mut self) -> RoutineRunSnapshot {
        self.snapshot.state = RoutineRunState::Unknown;
        self.snapshot.error = Some(link_moved());
        self.end(true);
        self.snapshot()
    }

    /// A start refused before its plan because another operation is under
    /// way on the car (the re-audit of 2026-12-22, finding 03): said to the
    /// one who asked, kept nowhere.
    pub fn refusal(request: &RoutineRunRequest, error: DiagnosticError) -> RoutineRunSnapshot {
        let mut snapshot = idle();
        snapshot.ecu_family = request.ecu_family.clone();
        snapshot.test_id = request.test_id.clone();
        if let Some(routine) = &request.routine {
            snapshot.routine = routine.clone();
        }
        snapshot.state = RoutineRunState::Failed;
        snapshot.error = Some(error);
        snapshot
    }

    /// A run has ended and its record has not been taken yet: the moment
    /// the module is read again, once.
    pub fn record_pending(&self) -> bool {
        self.finished.is_some()
    }

    pub fn request(&self) -> Option<&RoutineRunRequest> {
        self.request.as_ref()
    }

    pub fn prepared_start(&self) -> Option<&PreparedUdsService> {
        self.prepared.as_ref().map(|prepared| &prepared.start)
    }

    pub fn prepared_results(&self) -> Option<&PreparedUdsService> {
        self.prepared.as_ref().map(|prepared| &prepared.results)
    }

    pub fn prepared_stop(&self) -> Option<&PreparedUdsService> {
        self.prepared.as_ref().map(|prepared| &prepared.stop)
    }

    /// The run has ended and the module is still in the extended session its
    /// start opened: the way back is due (`ADR-0036`, decision 4).
    pub fn session_to_leave(&self) -> bool {
        self.leaving
    }

    /// The three steps, from the plan the read uses, where the records
    /// agree that this module runs this routine and how. For the self test
    /// (`ADR-0036`, step 2, decision 1): the module's index declares
    /// `0x0202` without a security level, and the ODST pack gives this car
    /// the test. For a reset (amendment of 2026-11-28): the module's index
    /// declares the identifier without a security level, under a name the
    /// reviewed table covers. For both (amendment of 2026-12-19): the way
    /// SDD runs it is known, and is one this product can take.
    pub fn prepare(
        library: &KnowledgeLibrary,
        module: &ModuleSurveyEntry,
        request: &RoutineRunRequest,
    ) -> Result<PreparedRoutineRun, DiagnosticError> {
        if module.ecu_family != request.ecu_family {
            return Err(not_offered("the survey entry is another module's"));
        }
        let declared = |identifier: u16| {
            module
                .accepted_operations
                .iter()
                .find(|operation| {
                    operation.kind == "ROUTINE"
                        && parse_hex_identifier(&operation.identifier) == Some(identifier)
                        && operation.security.is_none()
                })
                .ok_or_else(|| {
                    not_offered(&format!(
                        "the module's index does not declare routine 0x{identifier:04X} for this car, or names a security level for it"
                    ))
                })
        };
        let (identifier, declared_name, test_name, screen, plan, timeout_ms) = match &request
            .routine
        {
            Some(asked) => {
                let Some(identifier) = parse_hex_identifier(asked) else {
                    return Err(not_offered("the routine identifier is not a number"));
                };
                if identifier == SELF_TEST_ROUTINE {
                    return Err(not_offered(
                        "the self test is run through its screen, not as a reset",
                    ));
                }
                let declared = declared(identifier)?;
                let name = declared.name.clone().unwrap_or_default();
                if uds_execution::reviewed_routine(identifier, &name).is_none() {
                    return Err(not_offered(
                        "this routine, under the name the module's index gives it, is not in the reviewed table of ADR-0036",
                    ));
                }
                // Reviewed, and still not offered: SDD's documents for this
                // car give the number another name as well (ADR-0036, amended
                // 2026-12-15).
                if !declared.other_names.is_empty() {
                    return Err(not_offered(&format!(
                        "SDD's documents for this car give this number another name as well: {}",
                        declared.other_names.join("; ")
                    )));
                }
                let plan = runnable(declared.run.as_ref(), declared.withheld)?;
                (identifier, name.clone(), name, false, plan, plan.time_ms)
            }
            None => {
                if !SELF_TEST_IDS.contains(&request.test_id.as_str()) {
                    return Err(not_offered(
                        "only the on-demand self test, routine 0x0202, is run through a screen",
                    ));
                }
                let declared = declared(SELF_TEST_ROUTINE)?;
                let test = module
                    .self_tests
                    .iter()
                    .find(|test| test.test_id == request.test_id)
                    .ok_or_else(|| {
                        not_offered(
                            "the ODST pack gives this car no screen for the self test of this module",
                        )
                    })?;
                let plan = runnable(test.run.as_ref(), test.withheld)?;
                (
                    SELF_TEST_ROUTINE,
                    declared.name.clone().unwrap_or_default(),
                    test.name.clone(),
                    true,
                    plan,
                    // The screen says how long to wait for the test.
                    plan.time_ms.max(test.timeout_ms.unwrap_or_default()),
                )
            }
        };
        let routine = routine_run(plan)
            .and_then(|run| StageTwoRoutine::reviewed(identifier, &declared_name, run))
            .ok_or_else(|| {
                not_offered("the way SDD runs this routine is not one the reviewed table covers")
            })?;

        let context = vehicle_context(&request.context);
        let resolution = library
            .route(
                &context,
                &request.ecu_family,
                READ_DTC_INFORMATION_CAPABILITY,
            )
            .map_err(|error| preparation_error(error.to_string()))?;
        let route_validation = match resolution.as_ref() {
            DiagnosticEnvironmentResolution::Resolved(plan) => {
                validation_label(plan.validation_state).to_string()
            }
            _ => String::new(),
        };
        let target = DiagnosticTargetIdentity::family(&request.ecu_family)
            .map_err(|error| preparation_error(error.to_string()))?;
        let step = |step: RoutineStep| {
            prepare_service_transaction(
                &resolution,
                ServiceUdsIntent::routine_control(target.clone(), routine, step),
            )
            .map_err(|error| preparation_error(error.to_string()))
        };
        Ok(PreparedRoutineRun {
            start: step(RoutineStep::Start)?,
            results: step(RoutineStep::RequestResults)?,
            stop: step(RoutineStep::Stop)?,
            route_validation,
            routine,
            test_name,
            screen,
            time_ms: plan.time_ms,
            timeout_ms,
            judged: plan.results.as_deref().map(ResultsJudged::named),
        })
    }

    /// Nothing was sent: the shell refused before the plan, or the plan
    /// could not be made. Said in the snapshot, recorded nowhere - an
    /// action that never started is not a record.
    pub fn refuse(
        &mut self,
        request: &RoutineRunRequest,
        error: DiagnosticError,
    ) -> RoutineRunSnapshot {
        let mut snapshot = idle();
        snapshot.ecu_family = request.ecu_family.clone();
        snapshot.test_id = request.test_id.clone();
        if let Some(routine) = &request.routine {
            snapshot.routine = routine.clone();
        }
        snapshot.state = RoutineRunState::Failed;
        snapshot.error = Some(error);
        // A start refused because another routine is running is the answer to
        // that start alone. The run goes on: its keep-alives, its stop, its
        // results and its record are not the refusal's to drop, and dropping
        // them would leave a module running with nobody to stop it (found at
        // the bench, 2026-12-15).
        if self.is_running() {
            return snapshot;
        }
        self.snapshot = snapshot;
        self.prepared = None;
        self.request = None;
        self.started = None;
        self.before = None;
        self.exchanges.clear();
        self.snapshot()
    }

    /// The start was sent: what the module answered, and the run from here.
    #[allow(clippy::too_many_arguments)]
    pub fn start(
        &mut self,
        request: &RoutineRunRequest,
        prepared: PreparedRoutineRun,
        adapter: Option<&AdapterInfo>,
        link: u64,
        before: Option<&(ModuleReadSnapshot, ModuleReadReport)>,
        synthetic: bool,
        result: Result<MongooseUdsServiceResult, MongooseDiagnosticError>,
    ) -> RoutineRunSnapshot {
        let mut snapshot = idle();
        snapshot.ecu_family = request.ecu_family.clone();
        snapshot.test_id = request.test_id.clone();
        snapshot.test_name = prepared.test_name.clone();
        snapshot.routine = format!("0x{:04X}", prepared.routine.identifier());
        snapshot.kind = prepared.routine.kind().name().to_string();
        snapshot.screen = prepared.screen;
        snapshot.route_id = prepared.start.transaction().backend_route().to_string();
        snapshot.route_validation = if synthetic {
            "SYNTHETIC".into()
        } else {
            prepared.route_validation.clone()
        };
        snapshot.time_ms = prepared.time_ms;
        snapshot.timeout_ms = prepared.timeout_ms;
        snapshot.started_unix_ms = Some(unix_ms());
        snapshot.codes_before = before.map(|(read, _)| read.dtcs.clone());
        self.before = before.cloned();
        self.link = link;
        self.exchanges.clear();
        self.request = Some(request.clone());
        self.adapter = adapter.cloned();
        self.started = Some(Instant::now());
        self.last_exchange = self.started;
        // Whatever answered the start, an extended session was asked for
        // before it, and the module may be in it.
        self.leaving = false;
        let extended = prepared.routine.run().session == RoutineSession::Extended;

        match result {
            Ok(raw) => {
                snapshot.session = Some(format!("0x{:02X}", raw.session));
                self.exchanges.extend(raw.exchanges.iter().cloned());
                match decode_service_response(&prepared.start, &raw.raw_diagnostic_response) {
                    Ok(Some(UdsServiceOutcome::RoutineControlled { status, .. })) => {
                        snapshot.state = RoutineRunState::Running;
                        // The bytes beside the answer to the start are all a
                        // routine says where SDD asks it for no results.
                        if prepared.judged.is_none() {
                            snapshot.result_hex = Some(hex(&status));
                        }
                    }
                    Ok(Some(UdsServiceOutcome::Negative(negative))) => {
                        snapshot.state = RoutineRunState::Refused;
                        snapshot.refusal = Some(format!("{:?}", negative.code));
                    }
                    Ok(Some(UdsServiceOutcome::Cleared { .. })) => {
                        unknown(
                            &mut snapshot,
                            "a clear answered a routine start".to_string(),
                        );
                    }
                    Ok(None) => unknown(
                        &mut snapshot,
                        "the final answer was still ResponsePending".to_string(),
                    ),
                    Err(error) => unknown(&mut snapshot, error.to_string()),
                }
            }
            // A start that may have reached the module may have started the
            // routine: not a failure, and the module is read again after it
            // (the re-audit of 2026-12-22, finding 01).
            Err(error) => {
                snapshot.state = if may_have_reached_the_car(&error) {
                    RoutineRunState::Unknown
                } else {
                    RoutineRunState::Failed
                };
                snapshot.error = Some(map_live_error(error));
            }
        }
        snapshot.exchanges = self.exchanges_hex();
        self.prepared = Some(prepared);
        self.snapshot = snapshot;
        if !self.is_running() {
            self.end(extended);
        }
        self.snapshot()
    }

    /// What the next step is, by the clock: nothing while the run is not on
    /// or the last exchange is recent enough; the request for results from
    /// [`ROUTINE_RESULTS_AFTER`] on, where SDD asks for them, and the end of
    /// the run once its time is over, where it does not; a keep-alive while
    /// an extended session is held.
    pub fn next_due(&self) -> Option<RoutineDue> {
        if !self.is_running() {
            return None;
        }
        let elapsed = self.started?.elapsed();
        let prepared = self.prepared.as_ref()?;
        let time = Duration::from_millis(u64::from(prepared.time_ms));
        if prepared.judged.is_some() {
            if elapsed >= time.min(ROUTINE_RESULTS_AFTER) {
                return Some(RoutineDue::RequestResults);
            }
        } else if elapsed >= time {
            return Some(RoutineDue::Finish);
        }
        if prepared.routine.run().session == RoutineSession::Default {
            return None;
        }
        let since = self
            .last_exchange
            .map(|at| at.elapsed())
            .unwrap_or(Duration::MAX);
        (since >= ROUTINE_KEEP_ALIVE_EVERY).then_some(RoutineDue::KeepAlive)
    }

    /// A keep-alive answered, or not. A module busy with its own test can be
    /// silent: that is counted, and the run goes on to its end, as SDD's
    /// does. An adapter that failed is a run that cannot go on.
    pub fn record_keep_alive(
        &mut self,
        result: Result<MongooseUdsServiceResult, MongooseDiagnosticError>,
    ) -> RoutineRunSnapshot {
        self.last_exchange = Some(Instant::now());
        match result {
            Ok(raw) => {
                self.exchanges.extend(raw.exchanges.iter().cloned());
                self.snapshot.exchanges = self.exchanges_hex();
            }
            Err(MongooseDiagnosticError::Timeout) => self.snapshot.unanswered += 1,
            Err(error) => {
                self.snapshot.state = RoutineRunState::Failed;
                self.snapshot.error = Some(map_live_error(error));
                self.end(true);
            }
        }
        self.snapshot()
    }

    /// The routine has had its time and SDD asks it for nothing: the run is
    /// over, and what the test found is in the codes read after it.
    pub fn record_time_over(&mut self) -> RoutineRunSnapshot {
        self.snapshot.state = RoutineRunState::Completed;
        self.end(true);
        self.snapshot()
    }

    /// A request for results answered, or not: the run's result as the
    /// module wrote it and as SDD reads it, or a routine that is not ready,
    /// asked again until the longest it is waited for has passed.
    pub fn record_results(
        &mut self,
        result: Result<MongooseUdsServiceResult, MongooseDiagnosticError>,
    ) -> RoutineRunSnapshot {
        self.last_exchange = Some(Instant::now());
        let judged = self
            .prepared
            .as_ref()
            .and_then(|prepared| prepared.judged)
            .unwrap_or(ResultsJudged::Any);
        // Nothing yet: whether to ask again is the clock's to say.
        let mut not_ready = false;
        match result {
            Ok(raw) => {
                self.exchanges.extend(raw.exchanges.iter().cloned());
                let decoded = self
                    .prepared_results()
                    .map(|results| decode_service_response(results, &raw.raw_diagnostic_response));
                match decoded {
                    Some(Ok(Some(UdsServiceOutcome::RoutineControlled { status, .. }))) => {
                        self.snapshot.result_hex = Some(hex(&status));
                        match judged.read(&status) {
                            Results::StillRunning => not_ready = true,
                            Results::Over(verdict) => {
                                self.snapshot.verdict = verdict;
                                self.snapshot.state = RoutineRunState::Completed;
                            }
                        }
                    }
                    Some(Ok(Some(UdsServiceOutcome::Negative(negative))))
                        if negative.code == NegativeResponseCode::BusyRepeatRequest =>
                    {
                        not_ready = true;
                    }
                    Some(Ok(Some(UdsServiceOutcome::Negative(negative)))) => {
                        // The start was accepted and the routine ran: a
                        // module that gives no results of it has refused a
                        // question, not the routine, and the record says
                        // both (ADR-0036, 2026-12-19).
                        self.snapshot.state = RoutineRunState::Completed;
                        self.snapshot.refusal = Some(format!("{:?}", negative.code));
                    }
                    Some(Ok(Some(UdsServiceOutcome::Cleared { .. }))) => fail(
                        &mut self.snapshot,
                        "a clear answered a request for results".to_string(),
                    ),
                    Some(Ok(None)) => not_ready = true,
                    Some(Err(error)) => fail(&mut self.snapshot, error.to_string()),
                    None => fail(
                        &mut self.snapshot,
                        "no prepared request for results".to_string(),
                    ),
                }
            }
            Err(MongooseDiagnosticError::Timeout) => {
                self.snapshot.unanswered += 1;
                not_ready = true;
            }
            Err(error) => {
                self.snapshot.state = RoutineRunState::Failed;
                self.snapshot.error = Some(map_live_error(error));
            }
        }
        if not_ready {
            self.snapshot.exchanges = self.exchanges_hex();
            let longest = Duration::from_millis(u64::from(self.snapshot.timeout_ms));
            if self
                .started
                .is_some_and(|started| started.elapsed() < longest)
            {
                return self.snapshot();
            }
            self.snapshot.state = RoutineRunState::TimedOut;
            self.snapshot.error = Some(map_live_error(MongooseDiagnosticError::Timeout));
        }
        self.end(true);
        self.snapshot()
    }

    /// The person stopped the run: the stop's answer is recorded, and the
    /// run is stopped whatever the module said to it.
    pub fn record_stop(
        &mut self,
        result: Result<MongooseUdsServiceResult, DiagnosticError>,
    ) -> RoutineRunSnapshot {
        self.last_exchange = Some(Instant::now());
        match result {
            Ok(raw) => {
                self.exchanges.extend(raw.exchanges.iter().cloned());
                if let Some(Ok(Some(UdsServiceOutcome::Negative(negative)))) = self
                    .prepared_stop()
                    .map(|stop| decode_service_response(stop, &raw.raw_diagnostic_response))
                {
                    self.snapshot.refusal = Some(format!("{:?}", negative.code));
                }
            }
            Err(error) => {
                self.snapshot.error = Some(error);
            }
        }
        self.snapshot.state = RoutineRunState::Stopped;
        self.end(true);
        self.snapshot()
    }

    /// The way back to the default session, answered or not. A module that
    /// fell silent leaves the extended session on its own timer, so this
    /// changes nothing of how the run ended; the exchange is on the record.
    pub fn record_leave(
        &mut self,
        result: Result<MongooseUdsServiceResult, MongooseDiagnosticError>,
    ) -> RoutineRunSnapshot {
        if let Ok(raw) = result {
            self.exchanges.extend(raw.exchanges.iter().cloned());
        }
        self.leaving = false;
        self.close();
        self.snapshot()
    }

    /// The run has ended. Where its start opened the extended session the
    /// way back comes first, and the record is written after it.
    fn end(&mut self, started: bool) {
        if let Some(started) = self.started {
            self.snapshot.elapsed_ms = started.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
        }
        self.snapshot.exchanges = self.exchanges_hex();
        self.leaving = started
            && self
                .prepared
                .as_ref()
                .is_some_and(|prepared| prepared.routine.run().session == RoutineSession::Extended);
        if !self.leaving {
            self.close();
        }
    }

    /// The module was read again once the run had ended: what it holds
    /// now, kept beside what it held before, and the difference - what the
    /// test logged - said on its own. The record takes both reads.
    pub fn attach_after(
        &mut self,
        after: &(ModuleReadSnapshot, ModuleReadReport),
    ) -> RoutineRunSnapshot {
        // Nothing read of the car before the run: nothing after it is new
        // to the run, as far as anyone knows (the re-audit of 2026-12-22).
        let found: Vec<DtcSummary> = match &self.snapshot.codes_before {
            Some(before) => after
                .0
                .dtcs
                .iter()
                .filter(|dtc| {
                    !before
                        .iter()
                        .any(|held| held.code == dtc.code && held.failure_type == dtc.failure_type)
                })
                .cloned()
                .collect(),
            None => Vec::new(),
        };
        self.snapshot.codes_after = Some(after.0.dtcs.clone());
        self.snapshot.codes_found = found;
        if let Some(record) = self.finished.as_mut() {
            record["codes_after"] = json!(after.0.dtcs);
            record["after"] = json!(after.1);
            record["codes_found"] = json!(self.snapshot.codes_found);
        }
        self.snapshot()
    }

    /// The record of a run that ended, once; nothing while one is on.
    pub fn take_report_json(&mut self) -> Option<String> {
        let record = self.finished.take()?;
        serde_json::to_string_pretty(&record).ok()
    }

    fn exchanges_hex(&self) -> Vec<(String, String)> {
        self.exchanges
            .iter()
            .map(|(request, response)| (hex(request), hex(response)))
            .collect()
    }

    /// The run ended: the snapshot is frozen and the record written, with
    /// every exchange and what each answered (`ADR-0036`, step 2, decision 5).
    fn close(&mut self) {
        self.snapshot.exchanges = self.exchanges_hex();
        self.snapshot.report_available = true;
        let Some(request) = &self.request else {
            return;
        };
        let answers: Vec<String> = self
            .exchanges
            .iter()
            .map(|(_, response)| answer_name(response))
            .collect();
        self.finished = Some(json!({
            "schema": ROUTINE_RUN_SCHEMA,
            "schema_version": ROUTINE_RUN_SCHEMA_VERSION,
            "operation": ROUTINE_RUN_OPERATION,
            "safety_class": ROUTINE_RUN_SAFETY_CLASS,
            "application_version": env!("CARGO_PKG_VERSION"),
            "timestamp_unix_ms": unix_ms(),
            "vehicle": request.context,
            "ecu_family": request.ecu_family,
            "routine": self.snapshot.routine,
            "test_id": self.snapshot.test_id,
            "test_name": self.snapshot.test_name,
            "kind": self.snapshot.kind,
            "screen": self.snapshot.screen,
            "adapter_model": self.adapter.as_ref().map(|adapter| adapter.name.clone()),
            "route_id": self.snapshot.route_id,
            "route_validation": self.snapshot.route_validation,
            "session": self.snapshot.session,
            "time_ms": self.snapshot.time_ms,
            "timeout_ms": self.snapshot.timeout_ms,
            "started_unix_ms": self.snapshot.started_unix_ms,
            "elapsed_ms": self.snapshot.elapsed_ms,
            "state": self.snapshot.state,
            "asks_for_results": self.prepared.as_ref().is_some_and(|prepared| prepared.judged.is_some()),
            "result_hex": self.snapshot.result_hex,
            "verdict": self.snapshot.verdict,
            "unanswered": self.snapshot.unanswered,
            "refusal": self.snapshot.refusal,
            "error": self.snapshot.error,
            "codes_before": self.snapshot.codes_before,
            "before": self.before.as_ref().map(|(_, report)| report),
            "codes_after": Value::Null,
            "after": Value::Null,
            "codes_found": Vec::<DtcSummary>::new(),
            "exchanges": self.snapshot.exchanges,
            "answers": answers,
            "validation": "a service operation of stage 2, run as the loaded data says SDD runs it; the person confirmed it, the module answered, the result is the bytes it answered with, and the verdict is how SDD reads the first of them; nothing here is vehicle-confirmed by being here",
        }));
        self.started = None;
    }
}

/// The way a routine is run, or the refusal in words: what the survey said
/// of this module stands here too, whatever was asked for.
fn runnable(
    plan: Option<&RoutineRunPlan>,
    withheld: Option<RoutineWithheld>,
) -> Result<&RoutineRunPlan, DiagnosticError> {
    plan.ok_or_else(|| {
        not_offered(match withheld {
            Some(RoutineWithheld::ProtectedAccess) => {
                "SDD opens the module's security before it runs this routine, and this product does not"
            }
            Some(RoutineWithheld::SeveralWays) => {
                "SDD runs this routine in several ways on this car, and nothing known of the car tells them apart"
            }
            Some(RoutineWithheld::EngineNotStated) => {
                "this routine is run one way on one engine and another on another, and this car's engine is not stated"
            }
            Some(RoutineWithheld::LibraryOlder) => {
                "this copy of the library is older than what this routine needs of it: it does not hold how SDD runs the routine, or whether SDD's menu offers it"
            }
            Some(RoutineWithheld::NotOffered) => {
                "SDD has this routine and does not offer it on this car: no item of the car's menu runs it, or those that do ask for another engine or configuration"
            }
            Some(RoutineWithheld::PartOfProcedure) => {
                "SDD runs this routine on this car only as one step of a larger procedure, and this version does not run that procedure"
            }
            Some(RoutineWithheld::ConfigurationNotRead) => {
                "whether SDD offers this routine on this car is said by the car's configuration, and the configuration has not been read in this session"
            }
            Some(RoutineWithheld::NoProcedure) | None => {
                "the loaded data does not say how SDD runs this routine on this module"
            }
        })
    })
}

/// `0x0202` as the survey writes an identifier, or any other text, as a number.
fn parse_hex_identifier(text: &str) -> Option<u16> {
    let digits = text
        .trim()
        .trim_start_matches("0x")
        .trim_start_matches("0X");
    u16::from_str_radix(digits, 16).ok()
}

/// What an answer was, for the record: positive, or the refusal by its code.
fn answer_name(response: &[u8]) -> String {
    match response {
        [0x7F, service, code, ..] => format!("refused: service 0x{service:02X}, NRC 0x{code:02X}"),
        [] => "no answer".to_string(),
        _ => "positive".to_string(),
    }
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(u64::MAX)
}

/// An answer to the start that is not one a start is answered with: the
/// request reached the module, and what it did with it is not known.
fn unknown(snapshot: &mut RoutineRunSnapshot, details: String) {
    snapshot.state = RoutineRunState::Unknown;
    snapshot.error = Some(DiagnosticError {
        category: DiagnosticErrorCategory::MalformedDiagnosticResponse,
        message: "Malformed diagnostic response".into(),
        technical_details: Some(details),
        stage: DiagnosticExecutionStage::DiagnosticDecode,
    });
}

/// Why a run sent nothing more: the link to the car moved under it.
pub fn link_moved() -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::AdapterCommunicationFailed,
        message: "The link to the car moved under the run".into(),
        technical_details: Some(
            "the cable was taken off or taken up again, or no battery stood behind it: nothing more was sent over the new link, and what the module did is not known".into(),
        ),
        stage: DiagnosticExecutionStage::ResponseReception,
    }
}

fn fail(snapshot: &mut RoutineRunSnapshot, details: String) {
    snapshot.state = RoutineRunState::Failed;
    snapshot.error = Some(DiagnosticError {
        category: DiagnosticErrorCategory::MalformedDiagnosticResponse,
        message: "Malformed diagnostic response".into(),
        technical_details: Some(details),
        stage: DiagnosticExecutionStage::DiagnosticDecode,
    });
}

/// The refusal the shell gives before anything is sent.
pub fn not_offered(details: &str) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The routine is not offered".into(),
        technical_details: Some(details.into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle() -> RoutineRunSnapshot {
    RoutineRunSnapshot {
        state: RoutineRunState::Idle,
        ecu_family: String::new(),
        routine: format!("0x{SELF_TEST_ROUTINE:04X}"),
        test_id: String::new(),
        test_name: String::new(),
        kind: RoutineKind::SelfTest.name().into(),
        screen: true,
        operation: ROUTINE_RUN_OPERATION.into(),
        safety_class: ROUTINE_RUN_SAFETY_CLASS.into(),
        route_id: String::new(),
        route_validation: String::new(),
        session: None,
        time_ms: 0,
        timeout_ms: 0,
        started_unix_ms: None,
        elapsed_ms: 0,
        result_hex: None,
        verdict: None,
        unanswered: 0,
        refusal: None,
        codes_before: None,
        codes_after: None,
        codes_found: Vec::new(),
        exchanges: Vec::new(),
        error: None,
        report_available: false,
    }
}
