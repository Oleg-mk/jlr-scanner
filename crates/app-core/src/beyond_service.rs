//! What a module knows beyond its list, asked of it once (`ADR-0064`).
//!
//! The library says what SDD reads of the same module in other cars like this
//! one, and not in this one. Whether this module has it only the module can
//! say: each of those numbers is asked for once, when the person asks. An
//! answer is taken where it is as long as SDD says, for only then is it read
//! as SDD reads it; a refusal is an answer as well, for good or for now.
//!
//! The shape is the passport's: this owns the plan and what was brought, the
//! core's loop asks for one step at a time, and a live reading that goes on
//! meanwhile takes turns with it.

use crate::module_read_service::{hex, preparation_error, resolve_route, values_of};
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use app_contracts::{
    AdapterInfo, BeyondAnswer, BeyondEnd, BeyondRequest, BeyondSnapshot, BeyondState,
    DiagnosticError, DiagnosticErrorCategory, ModuleReadReport,
};
use diagnostic_environment::ReadableParameter;
use diagnostic_session::decode::parse_encoding;
use diagnostic_session::{identifier_summary, vehicle_context, KnowledgeLibrary};
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, prepare_read_only_transaction, DiagnosticTargetIdentity, NegativeResponseCode,
    PreparedUdsTransaction, ReadOnlyUdsIntent, UdsReadOutcome, READ_DATA_BY_IDENTIFIER_CAPABILITY,
};

pub const BEYOND_TIMEOUT: Duration = Duration::from_secs(2);
pub const BEYOND_SCHEMA: &str = "prowlone.beyond-read";
pub const BEYOND_OPERATION: &str = "BEYOND_READ";
pub const BEYOND_SAFETY_CLASS: &str = "READ_ONLY";

/// A module silent to so many in a row is not asked for the rest.
const SILENT_IN_A_ROW: u32 = 3;

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

/// One request the run owes.
pub struct BeyondDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
}

struct Run {
    id: u64,
    state: BeyondState,
    started_unix_ms: u64,
    request: BeyondRequest,
    adapter: AdapterInfo,
    route_validation: String,
    asks: Vec<PreparedUdsTransaction>,
    /// How many were sent, and of how many something came.
    sent: usize,
    heard: usize,
    answers: Vec<BeyondAnswer>,
    refused: u32,
    not_now: u32,
    otherwise: u32,
    unanswered: u32,
    silent_in_a_row: u32,
    ended: Option<BeyondEnd>,
    synthetic: bool,
    reads: Vec<ModuleReadReport>,
}

#[derive(Default)]
pub struct BeyondService {
    run: Option<Run>,
    refusal: Option<DiagnosticError>,
    last_report: Option<Value>,
}

impl BeyondService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> BeyondSnapshot {
        match &self.run {
            Some(run) => run.snapshot(),
            None => BeyondSnapshot {
                error: self.refusal.clone(),
                ..BeyondSnapshot::default()
            },
        }
    }

    /// Nothing is asked, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> BeyondSnapshot {
        self.run = None;
        self.refusal = Some(error);
        self.snapshot()
    }

    pub fn is_running(&self) -> bool {
        let run = self.run.as_ref();
        run.is_some_and(|run| run.state == BeyondState::Running)
    }

    /// Everything the library has of the module beyond its list, one read each.
    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: &AdapterInfo,
        request: &BeyondRequest,
    ) -> BeyondSnapshot {
        let (asks, route_validation) = match planned(library, request) {
            Ok(planned) => planned,
            Err(error) => return self.refuse(error),
        };
        self.refusal = None;
        self.last_report = None;
        self.run = Some(Run {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: match asks.is_empty() {
                true => BeyondState::Finished,
                false => BeyondState::Running,
            },
            started_unix_ms: unix_ms(),
            request: request.clone(),
            adapter: adapter.clone(),
            route_validation,
            asks,
            sent: 0,
            heard: 0,
            answers: Vec::new(),
            refused: 0,
            not_now: 0,
            otherwise: 0,
            unanswered: 0,
            silent_in_a_row: 0,
            ended: None,
            synthetic: false,
            reads: Vec::new(),
        });
        self.snapshot()
    }

    /// The next of them, or nothing while the last is waited for.
    pub fn next_due(&mut self) -> Option<BeyondDue> {
        let run = self.run.as_mut()?;
        if run.state != BeyondState::Running {
            return None;
        }
        let transaction = run.asks.get(run.sent)?.clone();
        run.sent += 1;
        Some(BeyondDue {
            index: run.sent - 1,
            ecu_family: run.request.ecu_family.clone(),
            transaction,
        })
    }

    /// What the module said to one of them, with what the adapter did around
    /// it for the record, and whether the bench said it.
    pub fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
        bench: bool,
    ) {
        let Some(run) = self.run.as_mut() else { return };
        if run.state != BeyondState::Running {
            return;
        }
        run.synthetic |= bench;
        run.record(index, result, trace.as_ref());
        if run.heard == run.asks.len() {
            self.end(None);
        } else if run.silent_in_a_row == SILENT_IN_A_ROW {
            self.end(Some(BeyondEnd::Silent));
        }
    }

    /// Ended before the last of them: what was answered stays.
    pub fn finish(&mut self, why: BeyondEnd) {
        if self.is_running() {
            self.end(Some(why));
        }
    }

    fn end(&mut self, why: Option<BeyondEnd>) {
        if let Some(run) = self.run.as_mut() {
            run.state = BeyondState::Finished;
            run.ended = why;
            self.last_report = (!run.reads.is_empty()).then(|| run.report());
        }
    }

    /// Handed to the session's file once, with whether the bench answered it.
    pub fn take_report_json(&mut self) -> Option<(String, bool)> {
        let report = serde_json::to_string_pretty(&self.last_report.take()?).ok()?;
        Some((report, self.run.as_ref().is_some_and(|run| run.synthetic)))
    }
}

/// The reads there are to make, and what the data say of the way to the
/// module.
fn planned(
    library: &KnowledgeLibrary,
    request: &BeyondRequest,
) -> Result<(Vec<PreparedUdsTransaction>, String), DiagnosticError> {
    let context = vehicle_context(&request.context);
    let family = &request.ecu_family;
    let (route, route_validation) = resolve_route(
        library,
        &context,
        family,
        READ_DATA_BY_IDENTIFIER_CAPABILITY,
    )?;
    let target = DiagnosticTargetIdentity::family(family)
        .map_err(|error| preparation_error(error.to_string()))?;
    let read_by = library.read_by(&context, family);
    let ask = |identifier: u16| {
        let intent = ReadOnlyUdsIntent::read_data_by_identifier(target.clone(), identifier);
        prepare_read_only_transaction(&route, intent, &read_by.beyond)
            .map_err(|error| preparation_error(error.to_string()))
    };
    let numbers = read_by.beyond.iter().map(|one| one.identifier);
    Ok((
        numbers.map(ask).collect::<Result<_, _>>()?,
        route_validation,
    ))
}

impl Run {
    fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
    ) {
        let Some(asked) = self.asks.get(index).cloned() else {
            return;
        };
        self.heard += 1;
        let identity = ReadIdentity {
            context: &self.request.context,
            ecu_family: &self.request.ecu_family,
            operation: BEYOND_OPERATION,
            route_validation: self.route_validation(),
            adapter: Some(&self.adapter),
        };
        let outcome = match &result {
            Ok(raw) => ReadOutcome::Answered(raw),
            Err(error) => ReadOutcome::Failed(error),
        };
        let read = read_record(identity, &asked, outcome, None, trace);
        self.reads.push(read);

        let is_silent = matches!(
            &result,
            Err(error) if error.category == DiagnosticErrorCategory::NoResponseFromEcu
        );
        self.silent_in_a_row = if is_silent {
            self.silent_in_a_row + 1
        } else {
            0
        };
        let said = result.ok().and_then(|raw| {
            let said = decode_response(&asked, &raw.raw_diagnostic_response);
            said.ok().flatten()
        });
        match said {
            Some(UdsReadOutcome::DataByIdentifier { data, .. }) => match answer(&asked, &data) {
                Some(answer) => self.answers.push(answer),
                None => self.otherwise += 1,
            },
            Some(UdsReadOutcome::Negative(refusal)) => match refusal.code {
                NegativeResponseCode::ConditionsNotCorrect
                | NegativeResponseCode::BusyRepeatRequest => self.not_now += 1,
                _ => self.refused += 1,
            },
            _ => self.unanswered += 1,
        }
    }

    fn route_validation(&self) -> &str {
        match self.synthetic {
            true => "SYNTHETIC",
            false => &self.route_validation,
        }
    }

    fn snapshot(&self) -> BeyondSnapshot {
        BeyondSnapshot {
            state: self.state,
            ecu_family: self.request.ecu_family.clone(),
            started_unix_ms: self.started_unix_ms,
            planned: self.asks.len() as u32,
            asked: self.heard as u32,
            answers: self.answers.clone(),
            refused: self.refused,
            not_now: self.not_now,
            otherwise: self.otherwise,
            unanswered: self.unanswered,
            ended: self.ended,
            route_validation: self.route_validation().into(),
            error: None,
        }
    }

    fn report(&self) -> Value {
        json!({
            "schema": BEYOND_SCHEMA,
            "schema_version": 1,
            "run_id": format!("beyond-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": BEYOND_OPERATION,
            "safety_class": BEYOND_SAFETY_CLASS,
            "route_validation": self.route_validation(),
            "validation": "what SDD reads of the same module in other cars like this one and does not list for this one, asked once; an answer is told where it is as long as SDD says, and what each of its bytes means is SDD's word for those other cars",
            "started_unix_ms": self.started_unix_ms,
            "vehicle_context": self.request.context,
            "adapter": self.adapter,
            "ecu_family": self.request.ecu_family,
            "planned": self.asks.len(),
            "asked": self.heard,
            "answers": self.answers,
            "refused": self.refused,
            "not_now": self.not_now,
            "answered_otherwise": self.otherwise,
            "unanswered": self.unanswered,
            "ended": self.ended,
            "reads": self.reads,
        })
    }
}

/// What the answer says, where it is as long as every one of its values is
/// described in.
fn answer(asked: &PreparedUdsTransaction, data: &[u8]) -> Option<BeyondAnswer> {
    let identifier = asked.readable_identifier()?;
    let is_of_this_length = |value: &ReadableParameter| {
        let described = value.encoding.as_deref().map(parse_encoding);
        described.and_then(|described| described.size) == Some(data.len())
    };
    let parameters = &identifier.parameters;
    parameters
        .iter()
        .all(is_of_this_length)
        .then(|| BeyondAnswer {
            identifier: identifier_summary(identifier.clone()),
            data_hex: hex(data),
            values: values_of(parameters, data),
        })
}

fn unix_ms() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0, |elapsed| elapsed.as_millis() as u64)
}
