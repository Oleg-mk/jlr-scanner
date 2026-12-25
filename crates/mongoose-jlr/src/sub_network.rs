//! Reading one module behind a gateway (`ADR-0036`, amendment of 2026-12-17).
//!
//! Takes only a `PreparedSubNetworkRead`. On one open route the gateway is
//! asked to pass the requests on to one module, the module's two reads go to
//! the gateway's own identifiers, and the gateway is brought back, whatever
//! was answered in between.
//!
//! An ordinary read opens the channel anew for every question. Here one route
//! stays open over several, and a module of a slow ring may answer a question
//! after its time, among the frames of the next. So an answer is a question's
//! own only when it repeats what the question named; a whole answer that came
//! too late is kept as that, and the rest of one that broke off is let go by.

use crate::busy::{is_busy, Busy};
use crate::device::{ExchangeTrace, MongooseDiagnosticError, MongooseJlrDevice, ReceiveFilter};
use crate::passive::{CanIdFormat, VehicleRouteId};
use crate::uds_live::{
    is_positive, is_response_pending, validate_uds_transaction, PADDING, UDS_PENDING_TIMEOUT,
};
use crate::ProtocolError;
use std::time::{Duration, Instant};
use transport_api::ByteTransport;
use uds::{UdsRequest, DEFAULT_SESSION, EXTENDED_DIAGNOSTIC_SESSION};
use uds_execution::{
    PreparedSubNetworkRead, PreparedUdsTransaction, SubNetworkStep, TransactionSafetyClass,
};

/// How long one question may take in all. A gateway that answers for a module
/// that is not there may say over and over that it is working on it, and the
/// adapter is held the while.
const QUESTION_LIMIT: Duration = Duration::from_secs(10);

/// One exchange of a reading behind a gateway.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubNetworkExchange {
    pub step: SubNetworkStep,
    pub request: Vec<u8>,
    /// The answer to this request; nothing, where none came whole in time.
    pub answer: Option<Vec<u8>>,
    /// Whole answers to the questions before this one, too late for them.
    pub late: Vec<Vec<u8>>,
    /// Why there is no answer, where it was not silence: an answer that broke
    /// off, or the adapter.
    pub failure: Option<String>,
}

/// What a reading behind a gateway brought back: every exchange in order,
/// undecoded, and how the gateway stands after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MongooseSubNetworkResult {
    pub route: VehicleRouteId,
    pub responder: u32,
    pub exchanges: Vec<SubNetworkExchange>,
    /// The gateway answers for itself again by its own word: it confirmed the
    /// stop or the default session, or the mode was never started on it.
    pub gateway_left: bool,
    /// Another module answered in the gateway's place before anything was
    /// started: it was still passing requests on, and nothing was asked here.
    pub still_passing_on: bool,
    /// The link to the adapter failed on the way. What is at its other end
    /// since is not known.
    pub link_lost: bool,
    /// What the adapter did around the whole sequence (ADR-0042).
    pub trace: ExchangeTrace,
}

impl<T: ByteTransport> MongooseJlrDevice<T> {
    /// Reads one module behind a gateway, on one open route to the gateway:
    /// the gateway's own part number, the extended session, the mode that
    /// passes requests on to that one module, the module's part number and
    /// its fault codes, the mode stopped and the default session asked for.
    /// Nothing that changes how the gateway stands is sent twice; a read that
    /// was answered "busy" is. An error means that the route did not open and
    /// nothing was sent; whatever happened after it is in the exchanges.
    pub fn execute_prepared_sub_network_read(
        &mut self,
        read: &PreparedSubNetworkRead,
        timeout: Duration,
    ) -> Result<MongooseSubNetworkResult, MongooseDiagnosticError> {
        let transaction = read.transaction();
        let route = validate_uds_transaction(transaction, TransactionSafetyClass::ServiceRoutine)?;
        let filter = self
            .open_narrow_or_everything(
                route,
                ReceiveFilter::Narrow(transaction.expected_response_id()),
            )
            .map_err(MongooseDiagnosticError::CanConnection)?;
        let waiting = Instant::now();
        let mut result = MongooseSubNetworkResult {
            route,
            responder: transaction.expected_response_id().value(),
            exchanges: Vec::new(),
            gateway_left: true,
            still_passing_on: false,
            link_lost: false,
            trace: ExchangeTrace::default(),
        };
        self.ask_behind_gateway(read, timeout, &mut result);
        self.note_wait(waiting);
        if result
            .exchanges
            .iter()
            .any(|exchange| exchange.answer.is_some())
        {
            self.note_answer_behind(filter);
        }
        // A failed close is in the trace, not a failure of what was read
        // (ADR-0042, decision 5).
        let _ = self.close_route();
        result.trace = self.exchange_trace().clone();
        Ok(result)
    }

    fn ask_behind_gateway(
        &mut self,
        read: &PreparedSubNetworkRead,
        timeout: Duration,
        result: &mut MongooseSubNetworkResult,
    ) {
        let transaction = read.transaction();
        let ask = |device: &mut Self,
                   result: &mut MongooseSubNetworkResult,
                   step: SubNetworkStep,
                   payload: &[u8]| {
            device.ask_one(transaction, timeout, step, payload, result)
        };
        let open = UdsRequest::diagnostic_session_control(EXTENDED_DIAGNOSTIC_SESSION);
        let back = UdsRequest::diagnostic_session_control(DEFAULT_SESSION);
        let confirmed = |answer: Option<Vec<u8>>| answer.is_some_and(|answer| is_positive(&answer));

        // The gateway first answers for itself: what it calls itself is what
        // an answer from behind it is told apart by.
        if let Some(payload) = read.payload(SubNetworkStep::GatewayPartNumber) {
            let Some(said) = ask(self, result, SubNetworkStep::GatewayPartNumber, payload) else {
                // Silent to an ordinary read: nothing is started on it.
                return;
            };
            result.still_passing_on = !read.is_the_gateways_own(&said);
        }
        if !result.still_passing_on {
            match ask(self, result, SubNetworkStep::OpenSession, open.as_bytes()) {
                Some(answer) if !is_positive(&answer) => return,
                // It may have opened the session unheard.
                None => {
                    ask(self, result, SubNetworkStep::CloseSession, back.as_bytes());
                    return;
                }
                Some(_) => {}
            }
            result.gateway_left = false;
            let enter = read.payload(SubNetworkStep::Enter).unwrap_or_default();
            if confirmed(ask(self, result, SubNetworkStep::Enter, enter)) {
                // Each is asked whatever became of the other.
                for step in [SubNetworkStep::PartNumber, SubNetworkStep::FaultCodes] {
                    if let Some(payload) = read.payload(step) {
                        ask(self, result, step, payload);
                    }
                }
            }
        }
        // The way back, whatever was answered. Either of the two ends the
        // mode: a routine started in a session does not outlive it.
        let leave = read.payload(SubNetworkStep::Leave).unwrap_or_default();
        let stopped = confirmed(ask(self, result, SubNetworkStep::Leave, leave));
        let returned = confirmed(ask(
            self,
            result,
            SubNetworkStep::CloseSession,
            back.as_bytes(),
        ));
        result.gateway_left = stopped || returned;
    }

    /// One question and what came of it. Nothing is asked once the link to
    /// the adapter is gone.
    fn ask_one(
        &mut self,
        transaction: &PreparedUdsTransaction,
        timeout: Duration,
        step: SubNetworkStep,
        payload: &[u8],
        result: &mut MongooseSubNetworkResult,
    ) -> Option<Vec<u8>> {
        if result.link_lost {
            return None;
        }
        let mut exchange = SubNetworkExchange {
            step,
            request: payload.to_vec(),
            answer: None,
            late: Vec::new(),
            failure: None,
        };
        let reads = matches!(
            step,
            SubNetworkStep::GatewayPartNumber
                | SubNetworkStep::PartNumber
                | SubNetworkStep::FaultCodes
        );
        let mut busy = Busy::for_up_to(self.busy_limit);
        loop {
            let said = exchange.answer.take();
            if let Err(error) = self.question_and_answer(transaction, timeout, &mut exchange) {
                result.link_lost = is_link_failure(&error);
                exchange.failure = Some(error.to_string());
            }
            let Some(answer) = &exchange.answer else {
                // Silent when asked again: its last word stands.
                exchange.answer = said;
                break;
            };
            if !(reads && is_busy(answer, payload[0]) && busy.once_more(self)) {
                break;
            }
        }
        let answer = exchange.answer.clone();
        result.exchanges.push(exchange);
        answer
    }

    /// Sends the exchange's request and waits for the answer that is its own.
    fn question_and_answer(
        &mut self,
        transaction: &PreparedUdsTransaction,
        timeout: Duration,
        exchange: &mut SubNetworkExchange,
    ) -> Result<(), MongooseDiagnosticError> {
        let frames = isotp::segment(&exchange.request, Some(PADDING))?;
        let [request] = frames.as_slice() else {
            return Err(MongooseDiagnosticError::UnsupportedTransaction(
                "UDS request must be one ISO-TP single frame",
            ));
        };
        let gateway = transaction.physical_request_id();
        self.transmit_diagnostic_frame(gateway, request)
            .map_err(MongooseDiagnosticError::RequestTransmission)?;

        let responder = transaction.expected_response_id();
        let format = if responder.is_extended() {
            CanIdFormat::Extended
        } else {
            CanIdFormat::Standard
        };
        let asked = Instant::now();
        let mut waiting = asked;
        let mut budget = timeout;
        let mut reassembler = isotp::Reassembler::new();
        loop {
            let left = budget
                .saturating_sub(waiting.elapsed())
                .min(QUESTION_LIMIT.saturating_sub(asked.elapsed()));
            let frame = if left.is_zero() {
                None
            } else {
                self.receive_frame(left)
                    .map_err(MongooseDiagnosticError::ResponseReception)?
            };
            let Some(frame) = frame else {
                if reassembler.is_pending() {
                    exchange.failure = Some("the answer broke off before its last frame".into());
                }
                return Ok(());
            };
            if frame.arbitration_id != responder.value() || frame.id_format != format {
                continue;
            }
            let begins = match isotp::decode_frame(frame.payload()) {
                Ok(isotp::IsoTpFrame::Single(_) | isotp::IsoTpFrame::First { .. }) => true,
                // The rest of an answer that began before this question.
                Ok(isotp::IsoTpFrame::Consecutive { .. }) if !reassembler.is_pending() => continue,
                Ok(isotp::IsoTpFrame::Consecutive { .. }) => false,
                Ok(isotp::IsoTpFrame::FlowControl(_)) | Err(_) => continue,
            };
            if begins {
                // A message that begins ends the one under way.
                reassembler = isotp::Reassembler::new();
            }
            let completed = match reassembler.accept(
                frame.payload(),
                u64::try_from(asked.elapsed().as_micros()).unwrap_or(u64::MAX),
            ) {
                Ok(completed) => completed,
                Err(error) => {
                    exchange.failure = Some(format!("the answer broke off: {error}"));
                    reassembler = isotp::Reassembler::new();
                    continue;
                }
            };
            if begins && completed.is_none() {
                self.transmit_diagnostic_frame(
                    gateway,
                    &[
                        0x30, 0x00, 0x00, PADDING, PADDING, PADDING, PADDING, PADDING,
                    ],
                )
                .map_err(MongooseDiagnosticError::RequestTransmission)?;
            }
            let Some(answer) = completed else {
                continue;
            };
            if !answers(&answer, &exchange.request) {
                exchange.late.push(answer);
                continue;
            }
            if is_response_pending(&answer, exchange.request[0]) {
                waiting = Instant::now();
                budget = UDS_PENDING_TIMEOUT.max(timeout);
                continue;
            }
            exchange.failure = None;
            exchange.answer = Some(answer);
            return Ok(());
        }
    }
}

/// Whether an answer is this request's: the positive response of its service
/// that repeats what the request named - the identifier, the routine, the
/// sub-function - or a refusal of its service.
fn answers(answer: &[u8], request: &[u8]) -> bool {
    let [service, named @ ..] = request else {
        return false;
    };
    match answer {
        [0x7F, refused, ..] => refused == service,
        [answered, repeated @ ..] if *answered == service.wrapping_add(0x40) => {
            let names = match service {
                0x22 => 2,
                0x31 => 3,
                _ => 1,
            };
            repeated.len() >= names && named.get(..names) == repeated.get(..names)
        }
        _ => false,
    }
}

/// The link itself failed, not the adapter's answer.
fn is_link_failure(error: &MongooseDiagnosticError) -> bool {
    matches!(
        error,
        MongooseDiagnosticError::RequestTransmission(ProtocolError::Transport(_))
            | MongooseDiagnosticError::ResponseReception(ProtocolError::Transport(_))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_the_questions_own_only_when_it_repeats_it() {
        let start: &[u8] = &[0x31, 0x01, 0x03, 0x00, 0x00, 0x86];
        let stop: &[u8] = &[0x31, 0x02, 0x03, 0x00];
        assert!(answers(&[0x71, 0x01, 0x03, 0x00], start));
        assert!(
            !answers(&[0x71, 0x01, 0x03, 0x00], stop),
            "the start's late answer is not the stop's"
        );
        assert!(answers(&[0x71, 0x02, 0x03, 0x00, 0x00], stop));
        assert!(answers(&[0x7F, 0x31, 0x24], stop));
        assert!(!answers(&[0x7F, 0x22, 0x31], stop));
        assert!(answers(&[0x62, 0xF1, 0x13, 0x41], &[0x22, 0xF1, 0x13]));
        assert!(!answers(&[0x62, 0xF1, 0x11, 0x41], &[0x22, 0xF1, 0x13]));
        assert!(answers(&[0x59, 0x02, 0xFF], &[0x19, 0x02, 0xAF]));
        assert!(answers(&[0x50, 0x01, 0x00, 0x32], &[0x10, 0x01]));
        assert!(!answers(&[0x50, 0x03, 0x00, 0x32], &[0x10, 0x01]));
        assert!(!answers(&[], stop));
    }
}
