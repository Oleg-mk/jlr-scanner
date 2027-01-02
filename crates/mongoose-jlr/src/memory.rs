//! Reading a few places of a module's memory (`ADR-0067`).
//!
//! Takes only a `PreparedMemoryRead`, whose places the loaded data declares. A
//! module answers a read by address in the extended session alone, so on one
//! open route that session is opened, each place is read, and the module is
//! brought back to the default session, whatever was answered in between.
//! Nothing else is ever sent in it: no write, no routine, no key.
//!
//! The answer to such a read does not say which place it is from. So the next
//! place is asked only after the one before it has answered: after a silence,
//! an answer that is late could be taken for another place's.

use crate::device::{ExchangeTrace, MongooseDiagnosticError, MongooseJlrDevice, ReceiveFilter};
use crate::passive::VehicleRouteId;
use crate::series::Asked;
use crate::uds_live::{is_positive, opened_session, validate_route};
use std::time::{Duration, Instant};
use transport_api::ByteTransport;
use uds::{UdsRequest, DEFAULT_SESSION, EXTENDED_DIAGNOSTIC_SESSION};
use uds_execution::{
    MemoryReadStep, PreparedMemoryRead, TransactionSafetyClass, READ_MEMORY_CAPABILITY,
};

/// One exchange of a reading of a module's memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryExchange {
    pub step: MemoryReadStep,
    pub request: Vec<u8>,
    /// The answer to this request; nothing, where none came whole in time.
    pub answer: Option<Vec<u8>>,
    /// Whole answers to the questions before this one, too late for them.
    pub late: Vec<Vec<u8>>,
    /// Why there is no answer, where it was not silence.
    pub failure: Option<String>,
}

/// What such a reading brought back: every exchange in order, undecoded, and
/// how the module stands after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MongooseMemoryResult {
    pub route: VehicleRouteId,
    pub responder: u32,
    pub exchanges: Vec<MemoryExchange>,
    /// The module is in its default session by its own word: it confirmed the
    /// way back, or it never took the other one. Where it did not, its own
    /// timer brings it back within seconds.
    pub session_left: bool,
    /// The link to the adapter failed on the way.
    pub link_lost: bool,
    /// What the adapter did around the whole sequence (ADR-0042).
    pub trace: ExchangeTrace,
}

impl<T: ByteTransport> MongooseJlrDevice<T> {
    /// Reads the declared places of one module's memory on one open route. An
    /// error means that the route did not open and nothing was read; whatever
    /// happened after it is in the exchanges.
    pub fn execute_prepared_memory_read(
        &mut self,
        read: &PreparedMemoryRead,
        timeout: Duration,
    ) -> Result<MongooseMemoryResult, MongooseDiagnosticError> {
        let transaction = read.transaction();
        if transaction.safety_class() != TransactionSafetyClass::ReadOnly
            || transaction.capability_id() != READ_MEMORY_CAPABILITY
        {
            return Err(MongooseDiagnosticError::UnsupportedTransaction(
                "not a reading of a module's memory",
            ));
        }
        let route = validate_route(transaction)?;
        let filter = self
            .open_narrow_or_everything(
                route,
                ReceiveFilter::Narrow(transaction.expected_response_id()),
            )
            .map_err(MongooseDiagnosticError::CanConnection)?;
        self.open_the_conversation(transaction, route, filter, timeout)?;
        let waiting = Instant::now();
        let mut result = MongooseMemoryResult {
            route,
            responder: transaction.expected_response_id().value(),
            exchanges: Vec::new(),
            session_left: true,
            link_lost: false,
            trace: ExchangeTrace::default(),
        };
        self.read_the_places(read, timeout, &mut result);
        self.note_wait(waiting);
        let mut exchanges = result.exchanges.iter();
        if exchanges.any(|exchange| exchange.answer.is_some()) {
            self.note_answer_behind(filter);
        }
        // A failed close is in the trace, not a failure of what was read
        // (ADR-0042, decision 5).
        let _ = self.close_route();
        result.trace = self.exchange_trace().clone();
        Ok(result)
    }

    fn read_the_places(
        &mut self,
        read: &PreparedMemoryRead,
        timeout: Duration,
        result: &mut MongooseMemoryResult,
    ) {
        let mut in_it = false;
        for step in read.steps() {
            match step {
                MemoryReadStep::OpenSession => {
                    let open = UdsRequest::diagnostic_session_control(EXTENDED_DIAGNOSTIC_SESSION);
                    let answer = self.ask_of_memory(read, timeout, step, open.as_bytes(), result);
                    if answer.as_ref().is_some_and(|one| !is_positive(one)) {
                        // Refused: it stands as it stood.
                        return;
                    }
                    // Where nothing was heard it may have opened all the same.
                    result.session_left = false;
                    in_it =
                        answer.is_some_and(|one| opened_session(&one, EXTENDED_DIAGNOSTIC_SESSION));
                }
                MemoryReadStep::Place(_) if !in_it => {}
                MemoryReadStep::Place(_) => {
                    let payload = read.payload(step).unwrap_or_default();
                    let answer = self.ask_of_memory(read, timeout, step, payload, result);
                    in_it = answer.is_some();
                }
                MemoryReadStep::CloseSession => {
                    let back = UdsRequest::diagnostic_session_control(DEFAULT_SESSION);
                    let answer = self.ask_of_memory(read, timeout, step, back.as_bytes(), result);
                    result.session_left =
                        answer.is_some_and(|one| opened_session(&one, DEFAULT_SESSION));
                }
            }
        }
    }

    /// One question and what came of it. Nothing is asked once the link to the
    /// adapter is gone.
    fn ask_of_memory(
        &mut self,
        read: &PreparedMemoryRead,
        timeout: Duration,
        step: MemoryReadStep,
        payload: &[u8],
        result: &mut MongooseMemoryResult,
    ) -> Option<Vec<u8>> {
        if result.link_lost {
            return None;
        }
        let reads = matches!(step, MemoryReadStep::Place(_));
        let Asked {
            answer,
            late,
            failure,
            link_lost,
        } = self.ask_in_a_series(read.transaction(), timeout, payload, reads);
        result.link_lost = link_lost;
        result.exchanges.push(MemoryExchange {
            step,
            request: payload.to_vec(),
            answer: answer.clone(),
            late,
            failure,
        });
        answer
    }
}
