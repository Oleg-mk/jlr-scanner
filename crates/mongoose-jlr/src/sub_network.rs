//! Reading one module behind a gateway (`ADR-0036`, amendment of 2026-12-17).
//!
//! Takes only a `PreparedSubNetworkRead`. On one open route the gateway is
//! asked to pass the requests on to one module, the module's two reads go to
//! the gateway's own identifiers, and the gateway is brought back, whatever
//! was answered in between.

use crate::device::{ExchangeTrace, MongooseDiagnosticError, MongooseJlrDevice, ReceiveFilter};
use crate::passive::VehicleRouteId;
use crate::series::Asked;
use crate::uds_live::{is_positive, validate_uds_transaction};
use std::time::{Duration, Instant};
use transport_api::ByteTransport;
use uds::{UdsRequest, DEFAULT_SESSION, EXTENDED_DIAGNOSTIC_SESSION};
use uds_execution::{
    PreparedSubNetworkRead, PreparedUdsTransaction, SubNetworkStep, TransactionSafetyClass,
};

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
        let reads = matches!(
            step,
            SubNetworkStep::GatewayPartNumber
                | SubNetworkStep::PartNumber
                | SubNetworkStep::FaultCodes
        );
        let Asked {
            answer,
            late,
            failure,
            link_lost,
        } = self.ask_in_a_series(transaction, timeout, payload, reads);
        result.link_lost = link_lost;
        result.exchanges.push(SubNetworkExchange {
            step,
            request: payload.to_vec(),
            answer: answer.clone(),
            late,
            failure,
        });
        answer
    }
}
