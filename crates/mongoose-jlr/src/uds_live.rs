//! Live execution of a prepared UDS read on the MongoosePro JLR (ADR-0015),
//! and - since ADR-0036 - of a prepared UDS service operation.
//!
//! Mirrors the F8 calibration path: only a `PreparedUdsTransaction` from
//! `uds-execution` can reach the read, the route is validated against the
//! adapter's own descriptor before anything is sent, one single-frame request
//! goes out padded to eight bytes, a First Frame is answered with one Flow
//! Control, ResponsePending is waited through, and the route is closed
//! whatever happens. The raw response is returned undecoded; decoding is the
//! `uds_execution::decode_response` the offline paths use.
//!
//! A service operation reaches this code only as a `PreparedUdsService`, a
//! class that is not read-only, and only through its own function: it tries
//! the operation where the data allows it, opens `0x10 03` when the module asks
//! for it, and always returns the module to the default session before the
//! route is closed. The read function opens no session - the guard reads its
//! body to make sure. Besides the service function two others open the extended
//! session, each in a file of its own and for a prepared type of its own: the
//! reading behind a gateway and the reading of a module's memory (`ADR-0067`).

use crate::busy::{is_busy, Busy};
use crate::device::{ExchangeTrace, MongooseDiagnosticError, MongooseJlrDevice, ReceiveFilter};
use crate::passive::CanIdFormat;
use crate::passive::{self, VehicleRouteId};
use std::time::{Duration, Instant};
use transport_api::ByteTransport;
use uds::{
    NegativeResponseCode, UdsRequest, UdsResponse, DEFAULT_SESSION, EXTENDED_DIAGNOSTIC_SESSION,
};
use uds_execution::{
    PreparedUdsService, PreparedUdsTransaction, RoutineSession, SessionUse, TransactionSafetyClass,
    CLEAR_DIAGNOSTIC_INFORMATION_CAPABILITY, GATEWAY_MODE_CAPABILITY,
    READ_DATA_BY_IDENTIFIER_CAPABILITY, READ_DTC_INFORMATION_CAPABILITY,
    ROUTINE_CONTROL_CAPABILITY, UDS_PROTOCOL_FAMILY,
};

/// How long a conversation opened on a bus that wants one opened is taken to
/// last without a word: SDD speaks to a module it has opened one with at
/// least this often (`ADR-0039`, amendment of 2026-12-19).
pub const CONVERSATION_LASTS: Duration = Duration::from_secs(3);
/// How long to keep waiting once a module has answered ResponsePending.
pub const UDS_PENDING_TIMEOUT: Duration = Duration::from_secs(5);
/// The longest one exchange may last, however often the module answers
/// ResponsePending (2026-12-22): each answer restarted the wait, and a module
/// that answered it for ever held the cable for ever. An operation given more
/// time than this has its own time and one wait more.
pub const UDS_PENDING_LIMIT: Duration = Duration::from_secs(30);
/// ISO 15765-4 frames are eight bytes; JLR modules are strict about it.
pub(crate) const PADDING: u8 = 0x00;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MongooseUdsReadResult {
    pub route: VehicleRouteId,
    pub responder: u32,
    pub request_payload: Vec<u8>,
    pub raw_diagnostic_response: Vec<u8>,
    /// ResponsePending answers received before the final one.
    pub pending_responses: u32,
    /// What the adapter did around the read (ADR-0042): the transmit's
    /// acknowledgement, the frames delivered, its own records, the close.
    pub trace: ExchangeTrace,
}

/// What a service operation brought back (ADR-0036): the module's final
/// answer to the operation itself, and which session it was given in. The
/// session exchanges around it are recorded too, so a report can show that
/// the extended session was opened and left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MongooseUdsServiceResult {
    pub route: VehicleRouteId,
    pub responder: u32,
    pub request_payload: Vec<u8>,
    pub raw_diagnostic_response: Vec<u8>,
    pub pending_responses: u32,
    /// The diagnostic session the operation was answered in: 0x01 or 0x03.
    pub session: u8,
    /// Every exchange of the sequence, request then answer, in order: the
    /// operation in the default session, then - where the module asked for
    /// it - the session opening, the operation again, and the return to the
    /// default session.
    pub exchanges: Vec<(Vec<u8>, Vec<u8>)>,
    /// What the adapter did around the whole sequence (ADR-0042).
    pub trace: ExchangeTrace,
}

impl<T: ByteTransport> MongooseJlrDevice<T> {
    /// Executes one prepared read-only UDS request. The wire-level primitives
    /// are private; callers must provide a transaction `uds-execution`
    /// prepared from a RESOLVED plan.
    pub fn execute_prepared_uds_read(
        &mut self,
        transaction: &PreparedUdsTransaction,
        timeout: Duration,
    ) -> Result<MongooseUdsReadResult, MongooseDiagnosticError> {
        let route_id = validate_uds_transaction(transaction, TransactionSafetyClass::ReadOnly)?;
        let narrow = ReceiveFilter::Narrow(transaction.expected_response_id());
        let filter = self
            .open_narrow_or_everything(route_id, narrow)
            .map_err(MongooseDiagnosticError::CanConnection)?;
        self.open_the_conversation(transaction, route_id, filter, timeout)?;
        let waiting = Instant::now();
        let mut result = self.exchange_uds_read(transaction, route_id, timeout);
        self.note_wait(waiting);
        // The answer began and broke off: the module is there and the entry
        // lets it through, so the same read is asked once more on the same
        // entry, on a channel opened anew so that a late frame of the first
        // answer is not taken for the second (ADR-0043, amendment of
        // 2026-12-15, decision 16). Reads only: a service operation is never
        // sent twice.
        if matches!(result, Err(MongooseDiagnosticError::Timeout)) && self.answer_broke_off() {
            self.note_answer_behind(filter);
            let _ = self.close_route();
            let first = self.take_trace();
            match self.open_route_internal(route_id, false, filter) {
                Ok(_) => {
                    let waiting = Instant::now();
                    result = self.exchange_uds_read(transaction, route_id, timeout);
                    self.note_wait(waiting);
                    let outcome = match &result {
                        Ok(_) => "answered in full".to_string(),
                        Err(_) if self.answer_broke_off() => "it broke off again".to_string(),
                        Err(error) => error.to_string(),
                    };
                    self.merge_repeated_trace(first, &outcome);
                }
                Err(error) => {
                    self.merge_repeated_trace(first, &format!("the channel did not open: {error}"))
                }
            }
            let _ = self.close_route();
            return result.map(|mut result| {
                result.trace = self.exchange_trace().clone();
                result
            });
        }
        if result.is_ok() {
            self.note_answer_behind(filter);
        }
        // No answer behind the narrow entry: once more behind the pass-all
        // pair, so that an entry the firmware reads in another byte order
        // costs a second wait, not the read (ADR-0043, amendment of
        // 2026-11-30, decision 11) - until a narrow entry has answered on
        // this adapter, after which a silent module is silent (decision 15).
        let silent_behind_narrow =
            matches!(result, Err(MongooseDiagnosticError::Timeout)) && filter == narrow;
        if silent_behind_narrow && self.narrow_has_answered() {
            self.note_narrow_not_resent();
        } else if silent_behind_narrow {
            let _ = self.close_route();
            let first = self.take_trace();
            match self.open_route_internal(route_id, false, ReceiveFilter::Everything) {
                Ok(_) => {
                    self.merge_fallback_trace(
                        first,
                        "no answer behind the narrow entry: sent once more behind the pass-all pair"
                            .to_string(),
                    );
                    let waiting = Instant::now();
                    result = self.exchange_uds_read(transaction, route_id, timeout);
                    self.note_wait(waiting);
                }
                Err(error) => self.merge_fallback_trace(
                    first,
                    format!("no answer behind the narrow entry; the pass-all open failed: {error}"),
                ),
            }
        }
        // An answer that was received stands; a failed close is in the trace
        // and the channel is remembered (ADR-0042, decision 5).
        let _ = self.close_route();
        result.map(|mut result| {
            result.trace = self.exchange_trace().clone();
            result
        })
    }

    /// A read's question and its answer. A module that says it is busy has the
    /// question put to it again; if it is silent then, its last word stands.
    fn exchange_uds_read(
        &mut self,
        transaction: &PreparedUdsTransaction,
        route_id: VehicleRouteId,
        timeout: Duration,
    ) -> Result<MongooseUdsReadResult, MongooseDiagnosticError> {
        let question = transaction.encoded_payload();
        let mut busy = Busy::for_up_to(self.busy_limit);
        let mut answer = self.exchange_uds(transaction, question, route_id, timeout)?;
        while is_busy(&answer.raw_diagnostic_response, question[0]) && busy.once_more(self) {
            match self.exchange_uds(transaction, question, route_id, timeout) {
                Err(MongooseDiagnosticError::Timeout) if !self.answer_broke_off() => break,
                again => answer = again?,
            }
        }
        Ok(answer)
    }

    /// Executes one prepared service operation (ADR-0036): the clear of the
    /// codes today. Only a `PreparedUdsService` reaches it, prepared by
    /// `uds-execution` from a resolved plan and carrying a class that is not
    /// read-only. The operation is sent where its data allows: in the
    /// default session first when it may be, and in the extended session
    /// when the module answers that the service is not supported in the
    /// active one; a module that answers anything else is not asked again.
    /// Whenever the extended session was opened, the module is returned to
    /// the default session before the route is closed, whatever the
    /// operation's outcome.
    pub fn execute_prepared_uds_service(
        &mut self,
        service: &PreparedUdsService,
        timeout: Duration,
    ) -> Result<MongooseUdsServiceResult, MongooseDiagnosticError> {
        let transaction = service.transaction();
        let route_id =
            validate_uds_transaction(transaction, TransactionSafetyClass::ServiceRoutine)?;
        // A write is never sent twice: the narrow entry's fallback here is
        // the refusal alone (ADR-0043, amendment of 2026-11-30, decision 11).
        let filter = self
            .open_narrow_or_everything(
                route_id,
                ReceiveFilter::Narrow(transaction.expected_response_id()),
            )
            .map_err(MongooseDiagnosticError::CanConnection)?;
        self.open_the_conversation(transaction, route_id, filter, timeout)?;
        let waiting = Instant::now();
        let result = self.service_sequence(service, route_id, timeout);
        self.note_wait(waiting);
        if result.is_ok() {
            self.note_answer_behind(filter);
        }
        // What the module did, it did: a failed close after it is in the
        // trace, not a failure of the operation (ADR-0042, decision 5).
        let _ = self.close_route();
        result.map(|mut result| {
            result.trace = self.exchange_trace().clone();
            result
        })
    }

    /// The operation, the session around it where needed, and the way back.
    fn service_sequence(
        &mut self,
        service: &PreparedUdsService,
        route_id: VehicleRouteId,
        timeout: Duration,
    ) -> Result<MongooseUdsServiceResult, MongooseDiagnosticError> {
        let transaction = service.transaction();
        let operation = transaction.encoded_payload().to_vec();
        let mut exchanges = Vec::new();

        match service.session_use() {
            // A routine's start (ADR-0036, step 2): the extended session
            // opened and left open, held from here on by the keep-alives
            // the run sends until its last step brings the module back.
            SessionUse::OpenAndHold => {
                let open = UdsRequest::diagnostic_session_control(EXTENDED_DIAGNOSTIC_SESSION);
                let opened = self.exchange_uds(transaction, open.as_bytes(), route_id, timeout)?;
                exchanges.push((
                    open.as_bytes().to_vec(),
                    opened.raw_diagnostic_response.clone(),
                ));
                if !opened_session(&opened.raw_diagnostic_response, EXTENDED_DIAGNOSTIC_SESSION) {
                    return Err(MongooseDiagnosticError::UnsupportedTransaction(
                        "the module did not open the extended diagnostic session",
                    ));
                }
                let answer = self.exchange_uds(transaction, &operation, route_id, timeout)?;
                exchanges.push((operation.clone(), answer.raw_diagnostic_response.clone()));
                return Ok(MongooseUdsServiceResult {
                    route: route_id,
                    responder: answer.responder,
                    request_payload: operation,
                    raw_diagnostic_response: answer.raw_diagnostic_response,
                    pending_responses: answer.pending_responses,
                    session: EXTENDED_DIAGNOSTIC_SESSION,
                    exchanges,
                    trace: ExchangeTrace::default(),
                });
            }
            // A routine SDD runs in the default session: the module is put in
            // it by the request for it, as SDD puts it, and the start follows.
            SessionUse::DefaultFirst => {
                let default = UdsRequest::diagnostic_session_control(DEFAULT_SESSION);
                let entered =
                    self.exchange_uds(transaction, default.as_bytes(), route_id, timeout)?;
                exchanges.push((
                    default.as_bytes().to_vec(),
                    entered.raw_diagnostic_response.clone(),
                ));
                if !opened_session(&entered.raw_diagnostic_response, DEFAULT_SESSION) {
                    return Err(MongooseDiagnosticError::UnsupportedTransaction(
                        "the module did not answer the request for its default session",
                    ));
                }
                let answer = self.exchange_uds(transaction, &operation, route_id, timeout)?;
                exchanges.push((operation.clone(), answer.raw_diagnostic_response.clone()));
                return Ok(MongooseUdsServiceResult {
                    route: route_id,
                    responder: answer.responder,
                    request_payload: operation,
                    raw_diagnostic_response: answer.raw_diagnostic_response,
                    pending_responses: answer.pending_responses,
                    session: DEFAULT_SESSION,
                    exchanges,
                    trace: ExchangeTrace::default(),
                });
            }
            // A step of a routine that is running: the operation alone, the
            // session as the start left it. The run may go on behind it.
            SessionUse::AsItStands(session) => {
                let answer = self.exchange_uds(transaction, &operation, route_id, timeout)?;
                exchanges.push((operation.clone(), answer.raw_diagnostic_response.clone()));
                return Ok(MongooseUdsServiceResult {
                    route: route_id,
                    responder: answer.responder,
                    request_payload: operation,
                    raw_diagnostic_response: answer.raw_diagnostic_response,
                    pending_responses: answer.pending_responses,
                    session: match session {
                        RoutineSession::Default => DEFAULT_SESSION,
                        RoutineSession::Extended => EXTENDED_DIAGNOSTIC_SESSION,
                    },
                    exchanges,
                    trace: ExchangeTrace::default(),
                });
            }
            SessionUse::DefaultThenExtended | SessionUse::Extended => {}
        }

        if service.session_use() == SessionUse::DefaultThenExtended {
            let answer = self.exchange_uds(transaction, &operation, route_id, timeout)?;
            exchanges.push((operation.clone(), answer.raw_diagnostic_response.clone()));
            if !refused_in_this_session(&answer.raw_diagnostic_response) {
                return Ok(MongooseUdsServiceResult {
                    route: route_id,
                    responder: answer.responder,
                    request_payload: operation,
                    raw_diagnostic_response: answer.raw_diagnostic_response,
                    pending_responses: answer.pending_responses,
                    session: DEFAULT_SESSION,
                    exchanges,
                    trace: ExchangeTrace::default(),
                });
            }
        }

        // The extended session: opened for this operation, and left after it
        // whether the operation was accepted or not.
        let open = UdsRequest::diagnostic_session_control(EXTENDED_DIAGNOSTIC_SESSION);
        let opened = self.exchange_uds(transaction, open.as_bytes(), route_id, timeout)?;
        exchanges.push((
            open.as_bytes().to_vec(),
            opened.raw_diagnostic_response.clone(),
        ));
        if !opened_session(&opened.raw_diagnostic_response, EXTENDED_DIAGNOSTIC_SESSION) {
            return Err(MongooseDiagnosticError::UnsupportedTransaction(
                "the module did not open the extended diagnostic session",
            ));
        }
        let answer = self.exchange_uds(transaction, &operation, route_id, timeout);
        let back = UdsRequest::diagnostic_session_control(DEFAULT_SESSION);
        let returned = self.exchange_uds(transaction, back.as_bytes(), route_id, timeout);
        let answer = answer?;
        exchanges.push((operation.clone(), answer.raw_diagnostic_response.clone()));
        // A module that fell silent on the way back has left the session on
        // its own timer; the operation's answer still stands.
        if let Ok(returned) = returned {
            exchanges.push((back.as_bytes().to_vec(), returned.raw_diagnostic_response));
        }
        Ok(MongooseUdsServiceResult {
            route: route_id,
            responder: answer.responder,
            request_payload: operation,
            raw_diagnostic_response: answer.raw_diagnostic_response,
            pending_responses: answer.pending_responses,
            session: EXTENDED_DIAGNOSTIC_SESSION,
            exchanges,
            trace: ExchangeTrace::default(),
        })
    }

    /// One keep-alive on a routine's route (ADR-0036, step 2): `0x3E` and
    /// its answer, holding the extended session a start left open. Takes
    /// the route for the one exchange and releases it, like every step.
    pub fn execute_prepared_uds_keep_alive(
        &mut self,
        service: &PreparedUdsService,
        timeout: Duration,
    ) -> Result<MongooseUdsServiceResult, MongooseDiagnosticError> {
        self.session_step(
            service,
            &UdsRequest::tester_present(false),
            EXTENDED_DIAGNOSTIC_SESSION,
            timeout,
        )
    }

    /// The way back on a routine's route (ADR-0036, decision 4): the default
    /// session asked for once the run has ended, whatever ended it. A step
    /// of its own since the results are asked for more than once, so no
    /// answer along the way leaves the session a routine still runs in.
    pub fn execute_prepared_uds_leave(
        &mut self,
        service: &PreparedUdsService,
        timeout: Duration,
    ) -> Result<MongooseUdsServiceResult, MongooseDiagnosticError> {
        self.session_step(
            service,
            &UdsRequest::diagnostic_session_control(DEFAULT_SESSION),
            DEFAULT_SESSION,
            timeout,
        )
    }

    /// One exchange about the session on a service's route, and nothing of
    /// the service itself.
    fn session_step(
        &mut self,
        service: &PreparedUdsService,
        request: &UdsRequest,
        session: u8,
        timeout: Duration,
    ) -> Result<MongooseUdsServiceResult, MongooseDiagnosticError> {
        let transaction = service.transaction();
        let route_id =
            validate_uds_transaction(transaction, TransactionSafetyClass::ServiceRoutine)?;
        let filter = self
            .open_narrow_or_everything(
                route_id,
                ReceiveFilter::Narrow(transaction.expected_response_id()),
            )
            .map_err(MongooseDiagnosticError::CanConnection)?;
        let result = self.exchange_uds(transaction, request.as_bytes(), route_id, timeout);
        if result.is_ok() {
            self.note_answer_behind(filter);
        }
        let _ = self.close_route();
        result.map(|answer| MongooseUdsServiceResult {
            route: route_id,
            responder: answer.responder,
            request_payload: request.as_bytes().to_vec(),
            raw_diagnostic_response: answer.raw_diagnostic_response.clone(),
            pending_responses: answer.pending_responses,
            session,
            exchanges: vec![(request.as_bytes().to_vec(), answer.raw_diagnostic_response)],
            trace: self.exchange_trace().clone(),
        })
    }

    /// What a module of some buses is asked once before the first request,
    /// and the time it is given after it: NGI, and no other today. The answer
    /// is not waited for longer than a read's and decides nothing, as SDD's
    /// does not; what matters is that the module was spoken to. Nothing is
    /// asked while a conversation with the same module is still going on.
    pub(crate) fn open_the_conversation(
        &mut self,
        transaction: &PreparedUdsTransaction,
        route_id: VehicleRouteId,
        filter: ReceiveFilter,
        timeout: Duration,
    ) -> Result<(), MongooseDiagnosticError> {
        let Some(opening) = transaction.opening() else {
            return Ok(());
        };
        let module = transaction.physical_request_id().value();
        if self
            .conversation
            .is_some_and(|(with, at)| with == module && at.elapsed() < CONVERSATION_LASTS)
        {
            return Ok(());
        }
        let asked = opening.request().as_bytes();
        let answer = self.exchange_uds(transaction, asked, route_id, timeout);
        self.note_network_opening(format!(
            "{asked:02X?}: {}; then {} ms",
            match &answer {
                Ok(answer) => format!("answered {:02X?}", answer.raw_diagnostic_response),
                Err(error) => error.to_string(),
            },
            opening.wait().as_millis()
        ));
        std::thread::sleep(opening.wait());
        self.conversation = Some((module, Instant::now()));
        // An answer that did not come in time may still come, and would be
        // taken for the answer to the request that follows: the channel is
        // opened anew, as it is after an answer that broke off.
        if answer.is_err() {
            let _ = self.close_route();
            let first = self.take_trace();
            self.open_route_internal(route_id, false, filter)
                .map_err(MongooseDiagnosticError::CanConnection)?;
            self.merge_attempts(first);
        }
        Ok(())
    }

    /// One request and its one final answer on an open route: the frames,
    /// the flow control, the waiting through ResponsePending. Shared by the
    /// read and by every exchange of a service sequence.
    fn exchange_uds(
        &mut self,
        transaction: &PreparedUdsTransaction,
        payload: &[u8],
        route_id: VehicleRouteId,
        timeout: Duration,
    ) -> Result<MongooseUdsReadResult, MongooseDiagnosticError> {
        let request_payload = payload.to_vec();
        let request_frames = isotp::segment(&request_payload, Some(PADDING))?;
        let [request_frame] = request_frames.as_slice() else {
            return Err(MongooseDiagnosticError::UnsupportedTransaction(
                "UDS request must be one ISO-TP single frame",
            ));
        };
        let request_id = transaction.physical_request_id();
        let expected_response = transaction.expected_response_id();
        let expected_format = CanIdFormat::of(expected_response);
        let service_id = request_payload[0];
        self.transmit_diagnostic_frame(request_id, request_frame)
            .map_err(MongooseDiagnosticError::RequestTransmission)?;
        if let Some((_, at)) = self
            .conversation
            .as_mut()
            .filter(|(with, _)| *with == request_id.value())
        {
            *at = Instant::now();
        }

        let mut started = Instant::now();
        let mut budget = timeout;
        let mut pending_responses = 0u32;
        let mut reassembler = isotp::Reassembler::new();
        // An answer of several frames under way: bytes received, bytes due.
        let mut under_way: Option<(usize, usize)> = None;
        // However often the module says it is still working, the exchange ends
        // at its limit (2026-12-22).
        let first = Instant::now();
        let limit = self.exchange_limit(timeout);
        loop {
            let left = budget
                .checked_sub(started.elapsed())
                .zip(limit.checked_sub(first.elapsed()))
                .map(|(wait, total)| wait.min(total));
            let frame = match left {
                Some(remaining) => self
                    .receive_frame(remaining)
                    .map_err(MongooseDiagnosticError::ResponseReception)?,
                None => None,
            };
            let Some(frame) = frame else {
                if let Some((received, expected)) = under_way {
                    self.note_broken_answer(received, expected);
                }
                return Err(MongooseDiagnosticError::Timeout);
            };
            // Other identifiers are other conversations on a shared bus; an
            // 11-bit and a 29-bit identifier with the same value are different
            // identifiers.
            if frame.arbitration_id != expected_response.value()
                || frame.id_format != expected_format
            {
                continue;
            }

            let decoded_frame = isotp::decode_frame(frame.payload())?;
            let first_frame = matches!(decoded_frame, isotp::IsoTpFrame::First { .. });
            match &decoded_frame {
                isotp::IsoTpFrame::First { total_len, initial } => {
                    under_way = Some((initial.len(), *total_len));
                }
                isotp::IsoTpFrame::Consecutive { payload, .. } => {
                    if let Some((received, expected)) = under_way.as_mut() {
                        *received = (*received + payload.len()).min(*expected);
                    }
                }
                _ => {}
            }
            let completed = reassembler.accept(
                frame.payload(),
                u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
            )?;
            if first_frame {
                self.transmit_diagnostic_frame(
                    request_id,
                    &[
                        0x30, 0x00, 0x00, PADDING, PADDING, PADDING, PADDING, PADDING,
                    ],
                )
                .map_err(MongooseDiagnosticError::RequestTransmission)?;
            }
            let Some(raw_response) = completed else {
                continue;
            };
            if is_response_pending(&raw_response, service_id) {
                // NRC 0x78: the module is working on it. ISO 14229 restarts the
                // response timer, at its enhanced value.
                pending_responses += 1;
                started = Instant::now();
                budget = UDS_PENDING_TIMEOUT.max(timeout);
                reassembler = isotp::Reassembler::new();
                under_way = None;
                continue;
            }
            return Ok(MongooseUdsReadResult {
                route: route_id,
                responder: expected_response.value(),
                request_payload,
                raw_diagnostic_response: raw_response,
                pending_responses,
                trace: self.exchange_trace().clone(),
            });
        }
    }
}

pub(crate) fn is_response_pending(payload: &[u8], service_id: u8) -> bool {
    matches!(payload, [0x7F, sid, 0x78, ..] if *sid == service_id)
}

/// The module's word that it is in the session asked for: `50` and that
/// session's number (ISO 14229-1). A positive answer that says anything else is
/// not that word, and nothing is sent on the strength of it (2026-12-22).
pub(crate) fn opened_session(payload: &[u8], session: u8) -> bool {
    matches!(payload, [0x50, opened, ..] if *opened == session)
}

/// A positive response: anything that is not a negative response frame.
pub(crate) fn is_positive(payload: &[u8]) -> bool {
    matches!(uds::parse_message(payload), Ok(UdsResponse::Positive(_)))
}

/// The module said the service or its sub-function is not supported in the
/// active session (NRC 0x7F, 0x7E): the one refusal the extended session
/// answers. Any other answer, positive or negative, is final.
fn refused_in_this_session(payload: &[u8]) -> bool {
    matches!(
        uds::parse_message(payload),
        Ok(UdsResponse::Negative(negative))
            if matches!(
                negative.code,
                NegativeResponseCode::ServiceNotSupportedInActiveSession
                    | NegativeResponseCode::SubFunctionNotSupportedInActiveSession
            )
    )
}

/// The transaction must describe exactly what this backend can do: an
/// allowlisted UDS service of the expected class - the two reads, or the one
/// service operation of ADR-0036 - ISO 14229 over normal 11-bit or normal
/// fixed 29-bit addressing, on one of the adapter's own routes with that
/// route's pins and rate.
pub(crate) fn validate_uds_transaction(
    transaction: &PreparedUdsTransaction,
    expected_class: TransactionSafetyClass,
) -> Result<VehicleRouteId, MongooseDiagnosticError> {
    if transaction.safety_class() != expected_class {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "safety class is not the one this function executes",
        ));
    }
    let capability = transaction.capability_id();
    let allowed = match expected_class {
        TransactionSafetyClass::ReadOnly => {
            capability == READ_DATA_BY_IDENTIFIER_CAPABILITY
                || capability == READ_DTC_INFORMATION_CAPABILITY
        }
        TransactionSafetyClass::ServiceRoutine => {
            capability == CLEAR_DIAGNOSTIC_INFORMATION_CAPABILITY
                || capability == ROUTINE_CONTROL_CAPABILITY
                || capability == GATEWAY_MODE_CAPABILITY
        }
    };
    if !allowed {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "capability is not an allowlisted UDS service for this class",
        ));
    }
    validate_route(transaction)
}

/// The part of it that is the same for everything sent this way: the protocol,
/// the addressing and the route.
pub(crate) fn validate_route(
    transaction: &PreparedUdsTransaction,
) -> Result<VehicleRouteId, MongooseDiagnosticError> {
    if transaction.protocol_family() != UDS_PROTOCOL_FAMILY {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "protocol is not ISO 14229",
        ));
    }
    // Normal addressing on 11-bit identifiers, and normal fixed addressing on
    // 29-bit ones (ADR-0017). SDD's `enhanced` scheme is not executed.
    match (
        transaction.addressing_mode(),
        transaction.physical_request_id().is_extended(),
        transaction.expected_response_id().is_extended(),
    ) {
        ("normal", false, false) | ("normal_fixed", true, true) => {}
        _ => {
            return Err(MongooseDiagnosticError::UnsupportedTransaction(
                "only normal 11-bit and normal_fixed 29-bit addressing are executed live",
            ))
        }
    }
    let route_id: VehicleRouteId = transaction.backend_route().parse().map_err(|_| {
        MongooseDiagnosticError::UnsupportedTransaction("backend route is not a Mongoose route")
    })?;
    let route = passive::route_by_id(route_id);
    if transaction.physical_pins() != route.obd_pins
        || Some(transaction.bitrate_bps()) != route.bitrate
    {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "prepared route does not match the Mongoose route descriptor",
        ));
    }

    Ok(route_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::ReceiveFilterEntry;
    use crate::memory::MongooseMemoryResult;
    use crate::passive::{
        command_response, command_response_with_text, inbound_can_frame, indication,
        outbound_acknowledgement, table_entry_accepted, CAN_29BIT_ID, CLOSE_CHANNEL_RESPONSE,
        OPEN_CHANNEL_RESPONSE, OUTBOUND_DATA_RESPONSE, PASS_ENTRY_FORMATS, SET_PIN_RESPONSE,
        TRANSMIT_ACKNOWLEDGED_STATUS,
    };
    use crate::passive::{
        pass_everything_entry_request, CAN1_RESOURCE_ROUTE, CAN2_RESOURCE_ROUTE,
        TABLE_ADD_ENTRY_RESPONSE,
    };
    use crate::sub_network::MongooseSubNetworkResult;
    use crate::ProtocolError;
    use diagnostic_environment::{
        CanIdFormat as IdFormat, DiagnosticEnvironmentResolution, PlanField, ReadableIdentifier,
        ValidationState,
    };
    use jlr_profiles::{x250_2010_supercharged_ecm_environment, ECU_FAMILY};
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};
    use transport_api::CanId;
    use transport_api::TransportError;
    use uds_execution::{
        prepare_memory_read, prepare_read_only_transaction, prepare_service_transaction,
        prepare_sub_network_read, DiagnosticTargetIdentity, DtcStatusMask, GatewaysWord,
        MemoryPlace, MemoryReadStep, PreparedMemoryRead, PreparedSubNetworkRead,
        PreparedUdsService, ReadOnlyUdsIntent, ServiceUdsIntent, SubNetworkNode, SubNetworkStep,
        GATEWAY_OPENED_BY_ROUTINE,
    };

    enum Step {
        Bytes(Vec<u8>),
        Silent,
        /// The link is dead from here on.
        Gone,
        /// The next bytes come this much later, as a module's do.
        Pause(Duration),
    }

    struct ScriptedTransport {
        steps: VecDeque<Step>,
        writes: Arc<Mutex<Vec<Vec<u8>>>>,
    }

    impl ScriptedTransport {
        fn new(steps: Vec<Step>) -> (Self, Arc<Mutex<Vec<Vec<u8>>>>) {
            let writes = Arc::new(Mutex::new(Vec::new()));
            (
                Self {
                    steps: steps.into(),
                    writes: Arc::clone(&writes),
                },
                writes,
            )
        }
    }

    impl ByteTransport for ScriptedTransport {
        fn write_all(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
            self.writes.lock().unwrap().push(bytes.to_vec());
            if matches!(self.steps.front(), Some(Step::Silent)) {
                self.steps.pop_front();
            }
            Ok(())
        }

        fn read(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError> {
            match self.steps.front() {
                Some(Step::Silent) | None => Err(TransportError::Timeout),
                Some(Step::Gone) => Err(TransportError::Closed),
                Some(Step::Pause(_)) => {
                    let Some(Step::Pause(pause)) = self.steps.pop_front() else {
                        unreachable!()
                    };
                    std::thread::sleep(pause);
                    self.read(buffer)
                }
                Some(Step::Bytes(_)) => {
                    let Some(Step::Bytes(bytes)) = self.steps.pop_front() else {
                        unreachable!()
                    };
                    let count = bytes.len().min(buffer.len());
                    buffer[..count].copy_from_slice(&bytes[..count]);
                    Ok(count)
                }
            }
        }

        fn set_read_timeout(&mut self, _timeout: Duration) -> Result<(), TransportError> {
            Ok(())
        }

        fn close(&mut self) -> Result<(), TransportError> {
            Ok(())
        }
    }

    const CHANNEL: u16 = crate::passive::CAN1_RESOURCE_ROUTE;

    /// Board-info as the running firmware answers it: the first exchange
    /// of every route open (ADR-0018).
    fn firmware_board_info(sequence: u16) -> Vec<u8> {
        crate::codec::encode_board_info_response(
            sequence,
            &[0, 0, 0, 0, 0x10, 0x20, 0x30, 0x40, 5, 1, 1, 1],
        )
    }

    /// A UDS plan for the F8 profile's module and route: the profile's evidence
    /// for HS-CAN, pins 6/14 and 0x7E0/0x7E8, with the protocol, addressing
    /// mode and capability a UDS read needs.
    fn plan(capability: &str, addressing: &str, backend: &str) -> DiagnosticEnvironmentResolution {
        let DiagnosticEnvironmentResolution::Resolved(mut plan) =
            x250_2010_supercharged_ecm_environment()
        else {
            unreachable!("profile environment is RESOLVED");
        };
        plan.protocol_family.value = UDS_PROTOCOL_FAMILY.into();
        plan.addressing_mode.value = addressing.into();
        plan.read_only_capability.value.id = capability.into();
        plan.backend_route.value.route_id = backend.into();
        DiagnosticEnvironmentResolution::Resolved(plan)
    }

    fn did_transaction(addressing: &str, backend: &str) -> PreparedUdsTransaction {
        let readable = ReadableIdentifier {
            identifier: 0x1945,
            parameters: Vec::new(),
            evidence: Vec::new(),
            validation_state: ValidationState::SourceBacked,
            qualification: diagnostic_environment::ReadableQualification::Module,
        };
        prepare_read_only_transaction(
            &plan(READ_DATA_BY_IDENTIFIER_CAPABILITY, addressing, backend),
            ReadOnlyUdsIntent::read_data_by_identifier(
                DiagnosticTargetIdentity::family(ECU_FAMILY).unwrap(),
                0x1945,
            ),
            &[readable],
        )
        .unwrap()
    }

    /// The same read on a bus whose modules are spoken to once before
    /// anything is asked of them (ADR-0039, amendment of 2026-12-19). The
    /// pause is the record's, and none here, so that the test does not wait.
    fn ngi_transaction() -> PreparedUdsTransaction {
        let DiagnosticEnvironmentResolution::Resolved(mut plan) =
            plan(READ_DATA_BY_IDENTIFIER_CAPABILITY, "normal", "hs-can")
        else {
            unreachable!()
        };
        plan.network_opening = Some(PlanField {
            value: "read=0xD100;wait_ms=0".into(),
            evidence: Vec::new(),
            validation_state: ValidationState::SourceBacked,
        });
        let readable = ReadableIdentifier {
            identifier: 0x1945,
            parameters: Vec::new(),
            evidence: Vec::new(),
            validation_state: ValidationState::SourceBacked,
            qualification: diagnostic_environment::ReadableQualification::Module,
        };
        prepare_read_only_transaction(
            &DiagnosticEnvironmentResolution::Resolved(plan),
            ReadOnlyUdsIntent::read_data_by_identifier(
                DiagnosticTargetIdentity::family(ECU_FAMILY).unwrap(),
                0x1945,
            ),
            &[readable],
        )
        .unwrap()
    }

    fn dtc_transaction() -> PreparedUdsTransaction {
        prepare_read_only_transaction(
            &plan(READ_DTC_INFORMATION_CAPABILITY, "normal", "hs-can"),
            ReadOnlyUdsIntent::read_dtc_information(
                DiagnosticTargetIdentity::family(ECU_FAMILY).unwrap(),
                DtcStatusMask::Confirmed,
            ),
            &[],
        )
        .unwrap()
    }

    /// The pass entries every CAN open adds after its pins (ADR-0043). The
    /// scripts count with it, so they hold whichever formats the gate keeps.
    /// A diagnostic open gets the one narrow entry (ADR-0043, amendment of
    /// 2026-11-30); the pass-all pair is the capture's and the fallback's.
    const ENTRIES: u16 = passive::NARROW_ENTRY_COUNT as u16;
    const E: usize = passive::NARROW_ENTRY_COUNT;
    const PASS_ALL: u16 = PASS_ENTRY_FORMATS.len() as u16;
    /// The first sequence after the first open's board-info, open, pins and
    /// entries.
    const NEXT: u16 = 4 + ENTRIES;

    /// The firmware's answers to one open's pass entries, from `first`.
    fn entry_steps(first: u16) -> Vec<Step> {
        (0..ENTRIES)
            .map(|index| {
                Step::Bytes(table_entry_accepted(
                    CHANNEL,
                    first + index,
                    0x50 + u32::from(index),
                    0x04CC + u32::from(index),
                ))
            })
            .collect()
    }

    fn opened() -> Vec<Step> {
        let mut steps = vec![
            Step::Bytes(firmware_board_info(1)),
            Step::Bytes(command_response(CHANNEL, OPEN_CHANNEL_RESPONSE, 2, 0)),
            Step::Bytes(command_response(CHANNEL, SET_PIN_RESPONSE, 3, 0)),
        ];
        steps.extend(entry_steps(4));
        steps
    }

    /// The firmware's answers to the pass-all pair, from `first`.
    fn pass_all_steps(first: u16) -> Vec<Step> {
        (0..PASS_ALL)
            .map(|index| {
                Step::Bytes(table_entry_accepted(
                    CHANNEL,
                    first + index,
                    0x60 + u32::from(index),
                    0x04D0 + u32::from(index),
                ))
            })
            .collect()
    }

    /// What a read that timed out behind the narrow entry does next
    /// (ADR-0043, amendment of 2026-11-30, decision 11), as the adapter
    /// answers it when the module stays silent: the close, the open, the
    /// pins, the pass-all pair, the request acknowledged, silence, the
    /// close. Seven sequences from `close`; six writes beyond the first
    /// attempt's own close.
    const FALLBACK: u16 = 7;
    const FALLBACK_WRITES: usize = 6;
    fn silent_fallback_steps(close: u16) -> Vec<Step> {
        let mut steps = vec![
            answered(close),
            Step::Bytes(command_response(
                CHANNEL,
                OPEN_CHANNEL_RESPONSE,
                close + 1,
                0,
            )),
            Step::Bytes(command_response(CHANNEL, SET_PIN_RESPONSE, close + 2, 0)),
        ];
        steps.extend(pass_all_steps(close + 3));
        steps.push(acknowledged(close + 3 + PASS_ALL, 30));
        steps.push(Step::Silent);
        steps.push(answered(close + 4 + PASS_ALL));
        steps
    }

    /// The clear (ADR-0036), prepared from the plan the fault-code read uses.
    fn clear_service() -> PreparedUdsService {
        prepare_service_transaction(
            &plan(READ_DTC_INFORMATION_CAPABILITY, "normal", "hs-can"),
            ServiceUdsIntent::clear_diagnostic_information(
                DiagnosticTargetIdentity::family(ECU_FAMILY).unwrap(),
                uds::ALL_DTC_GROUPS,
            ),
        )
        .unwrap()
    }

    /// One request answered by one single frame, as the scripted adapter
    /// reports it: the outbound acknowledgement, then the module's frame.
    fn exchange(sequence: u16, timestamp: u32, answer: &[u8; 8]) -> [Step; 2] {
        [
            Step::Bytes(command_response(
                CHANNEL,
                OUTBOUND_DATA_RESPONSE,
                sequence,
                0,
            )),
            Step::Bytes(inbound_can_frame(CHANNEL, 0, timestamp, 0x7E8, answer)),
        ]
    }

    /// The acknowledgement as the adapter has given it every time: `0x100`,
    /// no words (bench 2026-09-06/08, the first car 2026-11-12).
    fn acknowledged(sequence: u16, tick: u32) -> Step {
        Step::Bytes(outbound_acknowledgement(CHANNEL, sequence, tick))
    }

    fn answered(sequence: u16) -> Step {
        Step::Bytes(command_response(
            CHANNEL,
            CLOSE_CHANNEL_RESPONSE,
            sequence,
            0,
        ))
    }

    /// The second real-car session (build 1.2.6, 2026-11-12, ignition on),
    /// replayed as the sequence numbers reconstruct it: the request
    /// acknowledged with `0x100` at once, nothing from the module, and one
    /// extra frame — read as the adapter's indication — met by the close's
    /// wait. In 1.2.6 the acknowledgement was taken for a refusal and the
    /// extra frame for the close's answer, and every later command of the
    /// session read the answer before its own. Now: the read times out with
    /// the acknowledgement in its trace, the close skips the indication and
    /// reads its own answer, and the next read runs clean.
    #[test]
    fn the_second_real_car_session_replayed_the_indication_is_skipped_and_the_next_read_is_clean() {
        let mut steps = opened();
        steps.push(acknowledged(NEXT, 10));
        steps.push(Step::Silent);
        steps.push(Step::Bytes(indication(CHANNEL, NEXT, 0, 11)));
        // Silence behind the narrow entry: the read is sent once more behind
        // the pass-all pair (ADR-0043, amendment of 2026-11-30), and the
        // module stays silent there too.
        steps.extend(silent_fallback_steps(NEXT + 1));
        // The next read: the firmware is known, so open, pins, the narrow
        // entry, the request.
        let next = NEXT + 1 + FALLBACK;
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OPEN_CHANNEL_RESPONSE,
            next,
            0,
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            SET_PIN_RESPONSE,
            next + 1,
            0,
        )));
        steps.extend(entry_steps(next + 2));
        steps.push(acknowledged(next + 2 + ENTRIES, 20));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            21,
            0x7E8,
            &[0x05, 0x62, 0x19, 0x45, 0x12, 0x34, 0x00, 0x00],
        )));
        steps.push(answered(next + 3 + ENTRIES));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let first = device.execute_prepared_uds_read(
            &did_transaction("normal", "hs-can"),
            Duration::from_millis(40),
        );
        assert!(
            matches!(first, Err(MongooseDiagnosticError::Timeout)),
            "{first:?}"
        );
        let trace = device.exchange_trace().clone();
        // Both attempts on one record: the narrow entry, then the pass-all
        // pair; two transmits, the indication of the first.
        assert_eq!(trace.transmits, 2);
        assert_eq!(trace.receive_filters.len(), E + PASS_ALL as usize);
        assert_eq!(trace.receive_filter_mode, Some("everything"));
        assert!(
            trace
                .narrow_fallback
                .as_deref()
                .is_some_and(|why| why.starts_with("no answer behind the narrow entry")),
            "{trace:?}"
        );
        let acknowledgement = trace.last_acknowledgement.as_ref().unwrap();
        assert_eq!(acknowledgement.status, TRANSMIT_ACKNOWLEDGED_STATUS);
        assert!(acknowledgement.message.is_empty());
        assert_eq!(trace.inbound_frames, 0);
        assert_eq!(trace.indications, 1);
        assert_eq!(
            trace.last_indication.map(|frame| frame.sequence),
            Some(NEXT)
        );
        assert_eq!(trace.stale_frames, 0);
        assert!(trace.close_error.is_none(), "the close read its own answer");

        let second = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(40),
            )
            .unwrap();
        assert_eq!(
            second.raw_diagnostic_response,
            [0x62, 0x19, 0x45, 0x12, 0x34]
        );
        assert_eq!(second.trace.transmits, 1);
        assert_eq!(second.trace.indications, 0);
        assert_eq!(second.trace.inbound_frames, 1);
        assert_eq!(second.trace.receive_filter_mode, Some("narrow"));
        assert_eq!(second.trace.narrow_fallback, None);
        // Board-info, open, pins, the narrow entry, request, close; the
        // fallback's seven; open, pins, the narrow entry, request, close.
        assert_eq!(writes.lock().unwrap().len(), 9 + 2 * E + FALLBACK_WRITES);
    }

    /// On NGI a module is read once before the first request, and what it
    /// says to that decides nothing (ADR-0039, amendment of 2026-12-19). A
    /// read that follows at once finds the conversation going on and asks
    /// nothing more than its own question.
    #[test]
    fn an_ngi_module_is_spoken_to_once_before_its_first_request() {
        let value = [0x05, 0x62, 0x19, 0x45, 0x12, 0x34, 0x00, 0x00];
        let mut steps = opened();
        // The opening is refused, and the read goes out all the same.
        steps.extend(exchange(NEXT, 10, &[0x03, 0x7F, 0x22, 0x31, 0, 0, 0, 0]));
        steps.extend(exchange(NEXT + 1, 20, &value));
        steps.push(answered(NEXT + 2));
        let next = NEXT + 3;
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OPEN_CHANNEL_RESPONSE,
            next,
            0,
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            SET_PIN_RESPONSE,
            next + 1,
            0,
        )));
        steps.extend(entry_steps(next + 2));
        steps.extend(exchange(next + 2 + ENTRIES, 30, &value));
        steps.push(answered(next + 3 + ENTRIES));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let first = device
            .execute_prepared_uds_read(&ngi_transaction(), Duration::from_millis(250))
            .unwrap();
        assert_eq!(
            first.raw_diagnostic_response,
            [0x62, 0x19, 0x45, 0x12, 0x34]
        );
        assert_eq!(
            first.trace.network_opening.as_deref(),
            Some("[22, D1, 00]: answered [7F, 22, 31]; then 0 ms")
        );
        assert_eq!(first.trace.transmits, 2);

        let second = device
            .execute_prepared_uds_read(&ngi_transaction(), Duration::from_millis(250))
            .unwrap();
        assert_eq!(
            second.raw_diagnostic_response,
            [0x62, 0x19, 0x45, 0x12, 0x34]
        );
        assert_eq!(second.trace.network_opening, None);
        assert_eq!(second.trace.transmits, 1);

        let writes = writes.lock().unwrap();
        // Board-info, open, pins, the entry, the opening, the read, close;
        // then open, pins, the entry, the read, close.
        assert_eq!(writes.len(), 10 + 2 * E);
        assert!(
            writes[3 + E].ends_with(&[0x00, 0x00, 0x07, 0xE0, 0x03, 0x22, 0xD1, 0x00, 0, 0, 0, 0])
        );
        assert!(
            writes[4 + E].ends_with(&[0x00, 0x00, 0x07, 0xE0, 0x03, 0x22, 0x19, 0x45, 0, 0, 0, 0])
        );
    }

    /// A module that says nothing to the opening is asked its question all
    /// the same, on a channel opened anew: a late answer to the first must
    /// not be taken for the answer to the second.
    #[test]
    fn an_ngi_module_silent_at_the_opening_is_asked_on_a_channel_opened_anew() {
        let mut steps = opened();
        steps.push(acknowledged(NEXT, 10));
        steps.push(Step::Silent);
        steps.push(answered(NEXT + 1));
        let next = NEXT + 2;
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OPEN_CHANNEL_RESPONSE,
            next,
            0,
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            SET_PIN_RESPONSE,
            next + 1,
            0,
        )));
        steps.extend(entry_steps(next + 2));
        steps.extend(exchange(
            next + 2 + ENTRIES,
            30,
            &[0x05, 0x62, 0x19, 0x45, 0x12, 0x34, 0x00, 0x00],
        ));
        steps.push(answered(next + 3 + ENTRIES));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let read = device
            .execute_prepared_uds_read(&ngi_transaction(), Duration::from_millis(40))
            .unwrap();
        assert_eq!(read.raw_diagnostic_response, [0x62, 0x19, 0x45, 0x12, 0x34]);
        // Both channels on one record, and no word of a fallback.
        assert!(
            read.trace
                .network_opening
                .as_deref()
                .is_some_and(|said| said.starts_with("[22, D1, 00]: ") && said.ends_with("0 ms")),
            "{:?}",
            read.trace
        );
        assert_eq!(read.trace.transmits, 2);
        assert_eq!(read.trace.receive_filters.len(), 2 * E);
        assert_eq!(read.trace.narrow_fallback, None);
        assert_eq!(read.trace.broken_answer, None);
        assert_eq!(writes.lock().unwrap().len(), 9 + 2 * E);
    }

    /// Decision 15 (ADR-0043, 2026-12-01): once a narrow entry has answered
    /// on this adapter, a read that gets no answer behind its narrow entry
    /// is not sent again behind the pass-all pair - one wait, the record
    /// saying why, the next read clean.
    #[test]
    fn after_an_answer_behind_a_narrow_entry_a_silent_module_is_not_sent_again() {
        let mut steps = opened();
        steps.push(acknowledged(NEXT, 10));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            11,
            0x7E8,
            &[0x05, 0x62, 0x19, 0x45, 0x12, 0x34, 0x00, 0x00],
        )));
        steps.push(answered(NEXT + 1));
        // The second read: open, pins, the narrow entry, the request
        // acknowledged, silence - and the close, nothing more.
        let next = NEXT + 2;
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OPEN_CHANNEL_RESPONSE,
            next,
            0,
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            SET_PIN_RESPONSE,
            next + 1,
            0,
        )));
        steps.extend(entry_steps(next + 2));
        steps.push(acknowledged(next + 2 + ENTRIES, 20));
        steps.push(Step::Silent);
        steps.push(answered(next + 3 + ENTRIES));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let first = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(40),
            )
            .unwrap();
        assert_eq!(first.trace.receive_filter_mode, Some("narrow"));
        assert_eq!(first.trace.narrow_fallback, None);

        let second = device.execute_prepared_uds_read(
            &did_transaction("normal", "hs-can"),
            Duration::from_millis(40),
        );
        assert!(
            matches!(second, Err(MongooseDiagnosticError::Timeout)),
            "{second:?}"
        );
        let trace = device.exchange_trace();
        assert_eq!(trace.transmits, 1, "sent once");
        assert_eq!(trace.receive_filter_mode, Some("narrow"));
        assert_eq!(trace.receive_filters.len(), E, "the narrow entry alone");
        assert_eq!(
            trace.narrow_fallback.as_deref(),
            Some(crate::device::NARROW_NOT_RESENT)
        );
        assert!(trace.close_error.is_none());
        // Board-info, open, pins, the narrow entry, request, close; then
        // open, pins, the narrow entry, request, close: no pass-all pair.
        assert_eq!(writes.lock().unwrap().len(), 9 + 2 * E);
    }

    /// The first real-car session (build 1.2.5, the same morning): two live
    /// samples, both acknowledged with `0x100`, the extra frame after the
    /// second — during its close. Both reads time out; neither close fails;
    /// nothing is left marked open.
    #[test]
    fn the_first_real_car_session_replayed_both_reads_time_out_and_both_closes_succeed() {
        let mut steps = opened();
        steps.push(acknowledged(NEXT, 10));
        steps.push(Step::Silent);
        // Each silent read is sent once more behind the pass-all pair
        // (ADR-0043, amendment of 2026-11-30, decision 11).
        steps.extend(silent_fallback_steps(NEXT + 1));
        let next = NEXT + 1 + FALLBACK;
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OPEN_CHANNEL_RESPONSE,
            next,
            0,
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            SET_PIN_RESPONSE,
            next + 1,
            0,
        )));
        steps.extend(entry_steps(next + 2));
        steps.push(acknowledged(next + 2 + ENTRIES, 20));
        steps.push(Step::Silent);
        steps.push(Step::Bytes(indication(CHANNEL, next + 2 + ENTRIES, 0, 21)));
        steps.extend(silent_fallback_steps(next + 3 + ENTRIES));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        for _ in 0..2 {
            let result = device.execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(40),
            );
            assert!(
                matches!(result, Err(MongooseDiagnosticError::Timeout)),
                "{result:?}"
            );
            assert!(device.exchange_trace().close_error.is_none());
        }
        let trace = device.exchange_trace();
        assert_eq!(trace.indications, 1);
        // The second read's two attempts on its record.
        assert_eq!(trace.transmits, 2);
        assert_eq!(
            writes.lock().unwrap().len(),
            9 + 2 * E + 2 * FALLBACK_WRITES
        );
    }

    /// ADR-0042, decision 5: the module answered, then the adapter did not
    /// answer the close. The answer stands, the close's failure is in the
    /// trace, and the next read closes the stale channel before its own open.
    #[test]
    fn an_answer_received_stands_when_the_close_after_it_fails() {
        let mut steps = opened();
        steps.push(acknowledged(NEXT, 10));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            11,
            0x7E8,
            &[0x05, 0x62, 0x19, 0x45, 0x12, 0x34, 0x00, 0x00],
        )));
        // The close goes unanswered: a silence ends at the close's own
        // write, so a second one lasts until the next command is written.
        steps.push(Step::Silent);
        steps.push(Step::Silent);
        // The next read: the stale channel closed, then open, pins, entries,
        // the request, the answer, the close.
        steps.push(answered(NEXT + 2));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OPEN_CHANNEL_RESPONSE,
            NEXT + 3,
            0,
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            SET_PIN_RESPONSE,
            NEXT + 4,
            0,
        )));
        steps.extend(entry_steps(NEXT + 5));
        steps.push(acknowledged(NEXT + 5 + ENTRIES, 20));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            21,
            0x7E8,
            &[0x05, 0x62, 0x19, 0x45, 0x56, 0x78, 0x00, 0x00],
        )));
        steps.push(answered(NEXT + 6 + ENTRIES));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let first = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(40),
            )
            .unwrap();
        assert_eq!(
            first.raw_diagnostic_response,
            [0x62, 0x19, 0x45, 0x12, 0x34]
        );
        assert_eq!(
            first.trace.close_error.as_deref(),
            Some("transport read timed out")
        );

        let second = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(40),
            )
            .unwrap();
        assert_eq!(
            second.raw_diagnostic_response,
            [0x62, 0x19, 0x45, 0x56, 0x78]
        );
        assert!(second.trace.close_error.is_none());
        let writes = writes.lock().unwrap();
        assert_eq!(writes.len(), 10 + 2 * E);
        assert_eq!(
            writes[5 + E],
            crate::passive::close_channel_request(NEXT + 2, CHANNEL),
            "the stale channel is closed before the next open"
        );
    }

    /// The one judgment kept on an acknowledgement: the firmware's words make
    /// it a refusal, reported as the transmission's failure, with the route
    /// still closed.
    #[test]
    fn an_acknowledgement_with_the_firmware_words_fails_the_transmission() {
        let mut steps = opened();
        steps.push(Step::Bytes(command_response_with_text(
            CHANNEL,
            OUTBOUND_DATA_RESPONSE,
            NEXT,
            2,
            77,
            "cOutboundData: channel is not open",
        )));
        steps.push(answered(NEXT + 1));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let error = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(40),
            )
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "diagnostic request transmission failed: cOutboundData failed with device status 0x00000002 eInvalidChannelId: cOutboundData: channel is not open"
        );
        assert_eq!(writes.lock().unwrap().len(), 5 + E);
    }

    /// ADR-0036: a module that accepts the clear in the default session is
    /// asked once, no session is opened, and the answer comes back raw.
    #[test]
    fn a_clear_accepted_in_the_default_session_opens_no_session() {
        let mut steps = opened();
        steps.extend(exchange(NEXT, 10, &[0x01, 0x54, 0, 0, 0, 0, 0, 0]));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            CLOSE_CHANNEL_RESPONSE,
            NEXT + 1,
            0,
        )));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device
            .execute_prepared_uds_service(&clear_service(), Duration::from_millis(250))
            .unwrap();
        assert_eq!(result.session, DEFAULT_SESSION);
        assert_eq!(result.request_payload, [0x14, 0xFF, 0xFF, 0xFF]);
        assert_eq!(result.raw_diagnostic_response, [0x54]);
        assert_eq!(result.exchanges.len(), 1);

        let writes = writes.lock().unwrap();
        // Board-info, open, pins, entries, the clear, close: nothing else
        // went out.
        assert_eq!(writes.len(), 5 + E);
        assert!(writes[3 + E]
            .ends_with(&[0x00, 0x00, 0x07, 0xE0, 0x04, 0x14, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00]));
    }

    /// ADR-0036 decision 4: a module that answers "not in this session"
    /// gets the extended session opened, the clear again, and the default
    /// session back - whatever the clear's outcome - before the route closes.
    #[test]
    fn a_module_that_wants_the_extended_session_gets_it_and_is_returned() {
        let mut steps = opened();
        steps.extend(exchange(NEXT, 10, &[0x03, 0x7F, 0x14, 0x7F, 0, 0, 0, 0]));
        steps.extend(exchange(
            NEXT + 1,
            20,
            &[0x06, 0x50, 0x03, 0x00, 0x32, 0x01, 0xF4, 0],
        ));
        steps.extend(exchange(NEXT + 2, 30, &[0x01, 0x54, 0, 0, 0, 0, 0, 0]));
        steps.extend(exchange(
            NEXT + 3,
            40,
            &[0x06, 0x50, 0x01, 0x00, 0x32, 0x01, 0xF4, 0],
        ));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            CLOSE_CHANNEL_RESPONSE,
            NEXT + 4,
            0,
        )));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device
            .execute_prepared_uds_service(&clear_service(), Duration::from_millis(250))
            .unwrap();
        assert_eq!(result.session, EXTENDED_DIAGNOSTIC_SESSION);
        assert_eq!(result.raw_diagnostic_response, [0x54]);
        let requests: Vec<Vec<u8>> = result
            .exchanges
            .iter()
            .map(|(request, _)| request.clone())
            .collect();
        assert_eq!(
            requests,
            vec![
                vec![0x14, 0xFF, 0xFF, 0xFF],
                vec![0x10, 0x03],
                vec![0x14, 0xFF, 0xFF, 0xFF],
                vec![0x10, 0x01],
            ],
            "the clear, the session opened, the clear again, the way back"
        );
        assert_eq!(writes.lock().unwrap().len(), 8 + E);
    }

    /// Any refusal other than "not in this session" is final: the module is
    /// not asked again and no session is opened for it.
    #[test]
    fn a_refusal_other_than_the_session_is_final() {
        let mut steps = opened();
        steps.extend(exchange(NEXT, 10, &[0x03, 0x7F, 0x14, 0x22, 0, 0, 0, 0]));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            CLOSE_CHANNEL_RESPONSE,
            NEXT + 1,
            0,
        )));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device
            .execute_prepared_uds_service(&clear_service(), Duration::from_millis(250))
            .unwrap();
        assert_eq!(result.session, DEFAULT_SESSION);
        assert_eq!(result.raw_diagnostic_response, [0x7F, 0x14, 0x22]);
        assert_eq!(result.exchanges.len(), 1);
        assert_eq!(writes.lock().unwrap().len(), 5 + E);
    }

    /// A module behind the profile's module, as if it were a gateway: the
    /// reading of ADR-0036's amendment of 2026-12-17, with 0x1945 standing
    /// for the part number.
    fn sub_network_read() -> PreparedSubNetworkRead {
        let part_number = ReadableIdentifier {
            identifier: 0x1945,
            parameters: Vec::new(),
            evidence: Vec::new(),
            validation_state: ValidationState::SourceBacked,
            qualification: diagnostic_environment::ReadableQualification::Module,
        };
        prepare_sub_network_read(
            &plan(READ_DTC_INFORMATION_CAPABILITY, "normal", "hs-can"),
            SubNetworkNode::declared("BEHIND", ECU_FAMILY, GATEWAY_OPENED_BY_ROUTINE, "0x86")
                .unwrap(),
            Some(&part_number),
        )
        .unwrap()
    }

    const THE_GATEWAYS: &[u8; 8] = &[0x05, 0x62, 0x19, 0x45, 0x41, 0x42, 0, 0];
    const THE_MODULES: &[u8; 8] = &[0x05, 0x62, 0x19, 0x45, 0x43, 0x44, 0, 0];
    const SESSION_OPENED: &[u8; 8] = &[0x06, 0x50, 0x03, 0x00, 0x32, 0x01, 0xF4, 0];
    const SESSION_LEFT: &[u8; 8] = &[0x06, 0x50, 0x01, 0x00, 0x32, 0x01, 0xF4, 0];
    const PASSING_ON: &[u8; 8] = &[0x04, 0x71, 0x01, 0x03, 0x00, 0, 0, 0];
    const STOPPED: &[u8; 8] = &[0x04, 0x71, 0x02, 0x03, 0x00, 0, 0, 0];
    const ONE_CODE: &[u8; 8] = &[0x07, 0x59, 0x02, 0xFF, 0xC1, 0x40, 0x00, 0x08];

    /// The adapter's side of questions put one after another on an open route:
    /// every request acknowledged, then the frames that come with the module's
    /// identifier. After `silence` nothing comes until the next request.
    struct Script {
        steps: Vec<Step>,
        sequence: u16,
        tick: u32,
    }

    impl Script {
        fn new() -> Self {
            Self {
                steps: opened(),
                sequence: NEXT,
                tick: 0,
            }
        }

        fn acknowledge(&mut self) {
            self.tick += 10;
            self.steps.push(acknowledged(self.sequence, self.tick));
            self.sequence += 1;
        }

        fn question(mut self, frames: &[&[u8; 8]]) -> Self {
            self.acknowledge();
            for frame in frames {
                self.tick += 1;
                self.steps.push(Step::Bytes(inbound_can_frame(
                    CHANNEL, 0, self.tick, 0x7E8, *frame,
                )));
                if frame[0] >> 4 == 1 {
                    // A first frame draws the flow control, acknowledged too.
                    self.acknowledge();
                }
            }
            self
        }

        fn silence(mut self) -> Self {
            self.steps.push(Step::Silent);
            self
        }

        fn then_the_link_dies(mut self) -> Self {
            self.steps.push(Step::Gone);
            self
        }

        fn device(mut self) -> MongooseJlrDevice<ScriptedTransport> {
            self.steps.push(answered(self.sequence));
            let (transport, _) = ScriptedTransport::new(self.steps);
            MongooseJlrDevice::open(transport)
        }

        fn plays(self, read: &PreparedSubNetworkRead) -> MongooseSubNetworkResult {
            self.device()
                .execute_prepared_sub_network_read(read, Duration::from_millis(60))
                .unwrap()
        }

        /// The same of a reading of two places of the module's memory.
        fn reads_memory(self) -> MongooseMemoryResult {
            self.device()
                .execute_prepared_memory_read(&memory_read(), Duration::from_millis(60))
                .unwrap()
        }
    }

    /// The steps that were asked, and whether each was answered.
    fn told(result: &MongooseSubNetworkResult) -> Vec<(SubNetworkStep, bool)> {
        result
            .exchanges
            .iter()
            .map(|exchange| (exchange.step, exchange.answer.is_some()))
            .collect()
    }

    /// ADR-0036, amendment of 2026-12-17: the whole sequence on one open
    /// route - the gateway's own part number first, then the session, the
    /// mode, the module's two reads, and the way back.
    #[test]
    fn a_module_behind_a_gateway_is_read_and_the_gateway_is_brought_back() {
        let result = Script::new()
            .question(&[THE_GATEWAYS])
            .question(&[SESSION_OPENED])
            .question(&[PASSING_ON])
            .question(&[THE_MODULES])
            .question(&[ONE_CODE])
            .question(&[STOPPED])
            .question(&[SESSION_LEFT])
            .plays(&sub_network_read());
        let requests: Vec<(SubNetworkStep, &[u8])> = result
            .exchanges
            .iter()
            .map(|exchange| (exchange.step, exchange.request.as_slice()))
            .collect();
        assert_eq!(
            requests,
            [
                (SubNetworkStep::GatewayPartNumber, &[0x22, 0x19, 0x45][..]),
                (SubNetworkStep::OpenSession, &[0x10, 0x03]),
                (SubNetworkStep::Enter, &[0x31, 0x01, 0x03, 0x00, 0x00, 0x86]),
                (SubNetworkStep::PartNumber, &[0x22, 0x19, 0x45]),
                (SubNetworkStep::FaultCodes, &[0x19, 0x02, 0xAF]),
                (SubNetworkStep::Leave, &[0x31, 0x02, 0x03, 0x00]),
                (SubNetworkStep::CloseSession, &[0x10, 0x01]),
            ]
        );
        assert!(result
            .exchanges
            .iter()
            .all(|exchange| exchange.answer.is_some()
                && exchange.late.is_empty()
                && exchange.failure.is_none()));
        assert_eq!(
            result.exchanges[4].answer.as_deref(),
            Some(&[0x59, 0x02, 0xFF, 0xC1, 0x40, 0x00, 0x08][..])
        );
        assert!(result.gateway_left && !result.still_passing_on && !result.link_lost);
        assert_eq!(result.trace.transmits, 7);
    }

    /// The stop follows every start, also one that was refused or not
    /// answered; the module is asked only after a start that was accepted.
    #[test]
    fn a_gateway_that_does_not_start_the_mode_is_told_to_stop_and_the_module_is_not_asked() {
        let refused: &[u8; 8] = &[0x03, 0x7F, 0x31, 0x31, 0, 0, 0, 0];
        let out_of_order: &[u8; 8] = &[0x03, 0x7F, 0x31, 0x24, 0, 0, 0, 0];
        let script = || {
            Script::new()
                .question(&[THE_GATEWAYS])
                .question(&[SESSION_OPENED])
        };
        for (started, result) in [
            (
                true,
                script()
                    .question(&[refused])
                    .question(&[out_of_order])
                    .question(&[SESSION_LEFT])
                    .plays(&sub_network_read()),
            ),
            (
                false,
                script()
                    .question(&[])
                    .silence()
                    .question(&[STOPPED])
                    .question(&[SESSION_LEFT])
                    .plays(&sub_network_read()),
            ),
        ] {
            assert_eq!(
                told(&result)[2..],
                [
                    (SubNetworkStep::Enter, started),
                    (SubNetworkStep::Leave, true),
                    (SubNetworkStep::CloseSession, true),
                ]
            );
            assert!(result.gateway_left);
        }
    }

    /// A gateway silent to an ordinary read is not commanded at all; one that
    /// may have opened the session unheard is asked to leave it.
    #[test]
    fn a_gateway_that_is_silent_is_not_commanded() {
        let result = Script::new()
            .question(&[])
            .silence()
            .plays(&sub_network_read());
        assert_eq!(told(&result), [(SubNetworkStep::GatewayPartNumber, false)]);
        assert!(result.gateway_left);

        let result = Script::new()
            .question(&[THE_GATEWAYS])
            .question(&[])
            .silence()
            .question(&[SESSION_LEFT])
            .plays(&sub_network_read());
        assert_eq!(
            told(&result)[1..],
            [
                (SubNetworkStep::OpenSession, false),
                (SubNetworkStep::CloseSession, true),
            ]
        );
        assert!(result.gateway_left);
    }

    /// A module that is silent behind its gateway is recorded as silent, and
    /// the gateway is still stopped and its session left. An answer that
    /// comes after its time is kept as late, not taken for the next
    /// question's.
    #[test]
    fn a_silent_module_behind_a_gateway_never_leaves_the_gateway_open() {
        let result = Script::new()
            .question(&[THE_GATEWAYS])
            .question(&[SESSION_OPENED])
            .question(&[PASSING_ON])
            .question(&[])
            .silence()
            .question(&[THE_MODULES])
            .silence()
            .question(&[STOPPED])
            .question(&[SESSION_LEFT])
            .plays(&sub_network_read());
        assert_eq!(
            told(&result)[3..],
            [
                (SubNetworkStep::PartNumber, false),
                (SubNetworkStep::FaultCodes, false),
                (SubNetworkStep::Leave, true),
                (SubNetworkStep::CloseSession, true),
            ]
        );
        assert_eq!(
            result.exchanges[4].late,
            [vec![0x62, 0x19, 0x45, 0x43, 0x44]]
        );
        assert!(result
            .exchanges
            .iter()
            .all(|exchange| exchange.failure.is_none()));
        assert!(result.gateway_left);
    }

    /// An answer of several frames that broke off is told from silence, and
    /// the rest of it, arriving later, costs the next questions nothing.
    #[test]
    fn an_answer_that_broke_off_costs_the_next_questions_nothing() {
        let first: &[u8; 8] = &[0x10, 0x0D, 0x62, 0x19, 0x45, 0x43, 0x44, 0x45];
        let second: &[u8; 8] = &[0x21, 0x46, 0x47, 0x48, 0x49, 0x4A, 0x4B, 0x4C];
        let result = Script::new()
            .question(&[THE_GATEWAYS])
            .question(&[SESSION_OPENED])
            .question(&[PASSING_ON])
            .question(&[first])
            .silence()
            .question(&[second, ONE_CODE])
            .question(&[second, STOPPED])
            .question(&[second, SESSION_LEFT])
            .plays(&sub_network_read());
        assert_eq!(
            told(&result)[3..],
            [
                (SubNetworkStep::PartNumber, false),
                (SubNetworkStep::FaultCodes, true),
                (SubNetworkStep::Leave, true),
                (SubNetworkStep::CloseSession, true),
            ]
        );
        assert!(result.exchanges[3]
            .failure
            .as_deref()
            .is_some_and(|failure| failure.contains("broke off")));
        assert!(result.gateway_left);
    }

    /// The start's answer, coming late, is not the stop's word; and a gateway
    /// that confirms neither the stop nor the session is not told as left.
    #[test]
    fn a_gateway_is_left_only_by_its_own_word() {
        let script = || {
            Script::new()
                .question(&[THE_GATEWAYS])
                .question(&[SESSION_OPENED])
                .question(&[])
                .silence()
        };
        let result = script()
            .question(&[PASSING_ON])
            .silence()
            .question(&[])
            .silence()
            .plays(&sub_network_read());
        assert_eq!(
            told(&result)[2..],
            [
                (SubNetworkStep::Enter, false),
                (SubNetworkStep::Leave, false),
                (SubNetworkStep::CloseSession, false),
            ]
        );
        assert_eq!(result.exchanges[3].late, [vec![0x71, 0x01, 0x03, 0x00]]);
        assert!(!result.gateway_left);

        // Either of the two is enough.
        let result = script()
            .question(&[])
            .silence()
            .question(&[SESSION_LEFT])
            .plays(&sub_network_read());
        assert!(result.gateway_left);
    }

    /// What the gateway calls itself is known from the module before: another
    /// number in its place is another module's, and nothing is started over
    /// it - the gateway is told to stop.
    #[test]
    fn a_gateway_still_passing_on_is_told_to_stop_and_not_started_again() {
        let read = sub_network_read().knowing_the_gateway(&[GatewaysWord {
            question: vec![0x22, 0x19, 0x45],
            answer: vec![0x62, 0x19, 0x45, 0x41, 0x42],
        }]);
        let result = Script::new()
            .question(&[THE_MODULES])
            .question(&[STOPPED])
            .question(&[SESSION_LEFT])
            .plays(&read);
        assert_eq!(
            told(&result),
            [
                (SubNetworkStep::GatewayPartNumber, true),
                (SubNetworkStep::Leave, true),
                (SubNetworkStep::CloseSession, true),
            ]
        );
        assert!(result.still_passing_on && result.gateway_left);

        // Its own number, and the reading goes on.
        let result = Script::new()
            .question(&[THE_GATEWAYS])
            .question(&[SESSION_OPENED])
            .question(&[PASSING_ON])
            .question(&[THE_MODULES])
            .question(&[ONE_CODE])
            .question(&[STOPPED])
            .question(&[SESSION_LEFT])
            .plays(&read);
        assert!(!result.still_passing_on);
        assert_eq!(result.exchanges.len(), 7);
    }

    /// With the link gone nothing more is asked, what was read stands, and
    /// the gateway is not told as left.
    #[test]
    fn a_link_that_dies_on_the_way_ends_the_reading_and_says_so() {
        let result = Script::new()
            .question(&[THE_GATEWAYS])
            .question(&[SESSION_OPENED])
            .question(&[PASSING_ON])
            .question(&[THE_MODULES])
            .then_the_link_dies()
            .plays(&sub_network_read());
        assert_eq!(
            told(&result)[3..],
            [
                (SubNetworkStep::PartNumber, true),
                (SubNetworkStep::FaultCodes, false),
            ]
        );
        assert!(result.link_lost && !result.gateway_left);
        assert!(result.exchanges[4].failure.is_some());
    }

    /// A reading behind a gateway is handed out to no other path: its class
    /// keeps it from the read function, which would take the module's answer
    /// for the gateway's.
    #[test]
    fn a_reading_behind_a_gateway_never_runs_as_a_read() {
        let (transport, writes) = ScriptedTransport::new(Vec::new());
        let mut device = MongooseJlrDevice::open(transport);
        assert!(matches!(
            device.execute_prepared_uds_read(
                sub_network_read().transaction(),
                Duration::from_millis(50)
            ),
            Err(MongooseDiagnosticError::UnsupportedTransaction(_))
        ));
        assert!(writes.lock().unwrap().is_empty(), "nothing was written");
    }

    /// ADR-0067: two places made up for the test.
    fn memory_read() -> PreparedMemoryRead {
        let places = ["0xA0000010", "0xA0000020"];
        prepare_memory_read(
            &plan(READ_DATA_BY_IDENTIFIER_CAPABILITY, "normal", "hs-can"),
            DiagnosticTargetIdentity::family(ECU_FAMILY).unwrap(),
            &places.map(|one| MemoryPlace::declared(one, 2).unwrap()),
        )
        .unwrap()
    }

    const TWO_BYTES: &[u8; 8] = &[0x03, 0x63, 0x9B, 0x00, 0, 0, 0, 0];
    const TWO_OTHERS: &[u8; 8] = &[0x03, 0x63, 0xF0, 0xFF, 0, 0, 0, 0];
    const NO_SUCH_PLACE: &[u8; 8] = &[0x03, 0x7F, 0x23, 0x31, 0, 0, 0, 0];

    /// The steps that were asked, each with what was answered.
    fn read_of(result: &MongooseMemoryResult) -> Vec<(MemoryReadStep, Option<&[u8]>)> {
        let exchanges = result.exchanges.iter();
        exchanges
            .map(|one| (one.step, one.answer.as_deref()))
            .collect()
    }

    /// ADR-0067: the session, each place, and the way back, on one route; what
    /// goes out is that and nothing else.
    #[test]
    fn places_of_a_memory_are_read_in_a_session_that_is_left_after_it() {
        let result = Script::new()
            .question(&[SESSION_OPENED])
            .question(&[TWO_BYTES])
            .question(&[TWO_OTHERS])
            .question(&[SESSION_LEFT])
            .reads_memory();
        let requests: Vec<&[u8]> = result
            .exchanges
            .iter()
            .map(|one| one.request.as_slice())
            .collect();
        assert_eq!(
            requests,
            [
                &[0x10, 0x03][..],
                &[0x23, 0x14, 0xA0, 0x00, 0x00, 0x10, 0x02],
                &[0x23, 0x14, 0xA0, 0x00, 0x00, 0x20, 0x02],
                &[0x10, 0x01],
            ]
        );
        assert_eq!(
            read_of(&result)[1..3],
            [
                (MemoryReadStep::Place(0), Some(&[0x63, 0x9B, 0x00][..])),
                (MemoryReadStep::Place(1), Some(&[0x63, 0xF0, 0xFF])),
            ]
        );
        assert!(result.session_left && !result.link_lost);
        assert_eq!(result.trace.transmits, 4);
    }

    /// A module that does not take the session is asked nothing in it. One that
    /// says nothing may have taken it, and is brought back.
    #[test]
    fn a_memory_is_not_read_outside_the_session() {
        let refused: &[u8; 8] = &[0x03, 0x7F, 0x10, 0x22, 0, 0, 0, 0];
        let result = Script::new().question(&[refused]).reads_memory();
        assert_eq!(
            read_of(&result),
            [(MemoryReadStep::OpenSession, Some(&[0x7F, 0x10, 0x22][..]))]
        );
        assert!(result.session_left);

        let result = Script::new()
            .question(&[])
            .silence()
            .question(&[SESSION_LEFT])
            .reads_memory();
        let asked: Vec<_> = read_of(&result).into_iter().map(|(step, _)| step).collect();
        assert_eq!(
            asked,
            [MemoryReadStep::OpenSession, MemoryReadStep::CloseSession]
        );
        assert!(result.session_left);
    }

    /// The answer does not say whose place it is. So after a silence nothing
    /// more is read: the late answer would be taken for the next place's. And
    /// the module is brought back all the same.
    #[test]
    fn after_a_silent_place_no_other_is_read_and_the_session_is_left() {
        let result = Script::new()
            .question(&[SESSION_OPENED])
            .question(&[])
            .silence()
            .question(&[TWO_BYTES, SESSION_LEFT])
            .reads_memory();
        let asked: Vec<_> = read_of(&result)
            .into_iter()
            .map(|(step, answer)| (step, answer.is_some()))
            .collect();
        assert_eq!(
            asked,
            [
                (MemoryReadStep::OpenSession, true),
                (MemoryReadStep::Place(0), false),
                (MemoryReadStep::CloseSession, true),
            ]
        );
        assert_eq!(result.exchanges[2].late, [vec![0x63, 0x9B, 0x00]]);
        assert!(result.session_left);
    }

    /// A refusal is an answer, and the next place is asked; a busy module is
    /// asked again; one that does not confirm the way back is not told as
    /// being in its default session.
    #[test]
    fn a_refused_place_and_a_busy_module_do_not_end_the_reading() {
        let busy: &[u8; 8] = &[0x03, 0x7F, 0x23, 0x21, 0, 0, 0, 0];
        let result = Script::new()
            .question(&[SESSION_OPENED])
            .question(&[NO_SUCH_PLACE])
            .question(&[busy])
            .question(&[TWO_OTHERS])
            .question(&[])
            .silence()
            .reads_memory();
        assert_eq!(
            read_of(&result)[1..],
            [
                (MemoryReadStep::Place(0), Some(&[0x7F, 0x23, 0x31][..])),
                (MemoryReadStep::Place(1), Some(&[0x63, 0xF0, 0xFF])),
                (MemoryReadStep::CloseSession, None),
            ]
        );
        assert!(!result.session_left && !result.link_lost);
    }

    #[test]
    fn a_link_that_dies_ends_the_reading_of_a_memory() {
        let result = Script::new()
            .question(&[SESSION_OPENED])
            .question(&[TWO_BYTES])
            .then_the_link_dies()
            .reads_memory();
        assert_eq!(result.exchanges.len(), 3);
        assert!(result.link_lost && !result.session_left);
        assert!(result.exchanges[2].failure.is_some());
    }

    /// A reading of a memory has one way to the cable, and an ordinary read
    /// none to it, though both only read.
    #[test]
    fn a_reading_of_a_memory_never_runs_as_an_ordinary_read() {
        let (transport, writes) = ScriptedTransport::new(Vec::new());
        let mut device = MongooseJlrDevice::open(transport);
        let refused = device
            .execute_prepared_uds_read(memory_read().transaction(), Duration::from_millis(50));
        assert!(matches!(
            refused,
            Err(MongooseDiagnosticError::UnsupportedTransaction(_))
        ));
        assert!(writes.lock().unwrap().is_empty(), "nothing was written");
    }

    /// The read function refuses a service and the service function refuses
    /// a read, each by the class, before anything is written to the adapter.
    #[test]
    fn the_read_path_and_the_service_path_refuse_each_others_transactions() {
        let (transport, writes) = ScriptedTransport::new(Vec::new());
        let mut device = MongooseJlrDevice::open(transport);
        let refused = device
            .execute_prepared_uds_read(clear_service().transaction(), Duration::from_millis(50))
            .expect_err("a service is not a read");
        assert!(matches!(
            refused,
            MongooseDiagnosticError::UnsupportedTransaction(_)
        ));
        let refused = device.execute_prepared_uds_service(
            &PreparedUdsService::from_read_for_test(dtc_transaction()),
            Duration::from_millis(50),
        );
        assert!(matches!(
            refused,
            Err(MongooseDiagnosticError::UnsupportedTransaction(_))
        ));
        assert!(writes.lock().unwrap().is_empty(), "nothing was written");
    }

    #[test]
    fn a_single_frame_read_is_sent_padded_and_the_answer_returned_raw() {
        let mut steps = opened();
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OUTBOUND_DATA_RESPONSE,
            NEXT,
            0,
        )));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            10,
            0x7E8,
            &[0x05, 0x62, 0x19, 0x45, 0x12, 0x34, 0x00, 0x00],
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            CLOSE_CHANNEL_RESPONSE,
            NEXT + 1,
            0,
        )));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(250),
            )
            .unwrap();

        assert_eq!(result.route, VehicleRouteId::HsCan);
        assert_eq!(result.responder, 0x7E8);
        assert_eq!(result.request_payload, [0x22, 0x19, 0x45]);
        assert_eq!(
            result.raw_diagnostic_response,
            [0x62, 0x19, 0x45, 0x12, 0x34]
        );
        assert_eq!(result.pending_responses, 0);

        let writes = writes.lock().unwrap();
        // Board-info, open for transmission (no listen-only flag), pins,
        // entries, request, close.
        assert_eq!(writes.len(), 5 + E);
        assert_eq!(&writes[1][16..20], &0_u32.to_le_bytes());
        assert_eq!(&writes[2][20..24], &6_u32.to_le_bytes());
        assert_eq!(&writes[2][24..28], &14_u32.to_le_bytes());
        assert!(writes[3 + E]
            .ends_with(&[0x00, 0x00, 0x07, 0xE0, 0x03, 0x22, 0x19, 0x45, 0x00, 0x00, 0x00, 0x00]));
    }

    #[test]
    fn a_multi_frame_answer_is_flow_controlled_and_reassembled() {
        let response: Vec<u8> = [0x62, 0x19, 0x45]
            .into_iter()
            .chain(b"SYNTH-DATA".iter().copied())
            .collect();
        let frames = isotp::segment(&response, None).unwrap();
        assert_eq!(frames.len(), 2);

        let mut steps = opened();
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OUTBOUND_DATA_RESPONSE,
            NEXT,
            0,
        )));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL, 0, 10, 0x7E8, &frames[0],
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OUTBOUND_DATA_RESPONSE,
            NEXT + 1,
            0,
        )));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL, 0, 20, 0x7E8, &frames[1],
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            CLOSE_CHANNEL_RESPONSE,
            NEXT + 2,
            0,
        )));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(250),
            )
            .unwrap();
        assert_eq!(result.raw_diagnostic_response, response);

        let writes = writes.lock().unwrap();
        assert_eq!(writes.len(), 6 + E);
        // One padded Flow Control to the request identifier after the First Frame.
        assert!(writes[4 + E]
            .ends_with(&[0x00, 0x00, 0x07, 0xE0, 0x30, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]));
    }

    /// The PCM's configuration block of 2026-12-10: the first frame came,
    /// the flow control went out, and nothing followed, though the same car
    /// had given the same block whole a month before. The read is asked once
    /// more on a channel opened anew, and the record says both (ADR-0043,
    /// amendment of 2026-12-15, decision 16).
    #[test]
    fn an_answer_that_breaks_off_after_its_first_frame_is_asked_for_once_more() {
        let response: Vec<u8> = [0x62, 0x19, 0x45]
            .into_iter()
            .chain(b"SYNTH-DATA".iter().copied())
            .collect();
        let frames = isotp::segment(&response, None).unwrap();

        let mut steps = opened();
        steps.push(acknowledged(NEXT, 10));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL, 0, 11, 0x7E8, &frames[0],
        )));
        steps.push(acknowledged(NEXT + 1, 12));
        steps.push(Step::Silent);
        steps.push(answered(NEXT + 2));
        let next = NEXT + 3;
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OPEN_CHANNEL_RESPONSE,
            next,
            0,
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            SET_PIN_RESPONSE,
            next + 1,
            0,
        )));
        steps.extend(entry_steps(next + 2));
        steps.push(acknowledged(next + 2 + ENTRIES, 20));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL, 0, 21, 0x7E8, &frames[0],
        )));
        steps.push(acknowledged(next + 3 + ENTRIES, 22));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL, 0, 23, 0x7E8, &frames[1],
        )));
        steps.push(answered(next + 4 + ENTRIES));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(40),
            )
            .unwrap();
        assert_eq!(result.raw_diagnostic_response, response);
        let trace = &result.trace;
        assert_eq!(
            trace.broken_answer.as_deref(),
            Some("the answer broke off after 6 of 13 bytes; asked once more: answered in full")
        );
        assert_eq!(trace.receive_filter_mode, Some("narrow"));
        assert_eq!(trace.narrow_fallback, None, "not the pass-all fallback");
        // Both attempts on one record: two requests and two flow controls.
        assert_eq!(trace.transmits, 4);
        assert_eq!(trace.inbound_frames, 3);
        // Board-info, open, pins, the entry, request, flow control, close;
        // then the same without the board-info.
        assert_eq!(writes.lock().unwrap().len(), 11 + 2 * E);
    }

    const BUSY: &[u8; 8] = &[0x03, 0x7F, 0x19, 0x21, 0, 0, 0, 0];

    /// A module that answers "busy, repeat the request" has refused nothing: it
    /// is asked again, as SDD asks it. The parking brake module of an X152 said
    /// so to the question for its codes, and was not asked again (2026-12-23).
    #[test]
    fn a_module_that_says_it_is_busy_is_asked_again() {
        let mut steps = opened();
        steps.extend(exchange(NEXT, 10, BUSY));
        steps.extend(exchange(NEXT + 1, 20, BUSY));
        steps.extend(exchange(NEXT + 2, 30, ONE_CODE));
        steps.push(answered(NEXT + 3));
        let (transport, _) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);
        let read = device
            .execute_prepared_uds_read(&dtc_transaction(), Duration::from_millis(250))
            .unwrap();
        assert_eq!(read.raw_diagnostic_response, ONE_CODE[1..]);
        assert_eq!(read.trace.transmits, 3);
        assert_eq!(read.trace.busy_answers, 2, "and the record says so");
    }

    /// One that is busy on and on is given up when its time is up, and one that
    /// falls silent has said its last word: it is there, and busy.
    #[test]
    fn a_module_that_stays_busy_is_left_at_its_word() {
        let mut busy_on = opened();
        for at in 0..10 {
            busy_on.extend(exchange(NEXT + at, 10 * u32::from(at + 1), BUSY));
        }
        let mut then_silent = opened();
        then_silent.extend(exchange(NEXT, 10, BUSY));
        then_silent.push(acknowledged(NEXT + 1, 20));
        then_silent.push(Step::Silent);
        for (steps, times) in [(busy_on, 1..=4), (then_silent, 1..=1)] {
            let (transport, _) = ScriptedTransport::new(steps);
            let mut device = MongooseJlrDevice::open(transport);
            device.set_busy_limit(Duration::from_millis(250));
            let read = device
                .execute_prepared_uds_read(&dtc_transaction(), Duration::from_millis(60))
                .unwrap();
            assert_eq!(read.raw_diagnostic_response, BUSY[1..4]);
            assert!(times.contains(&read.trace.busy_answers), "{:?}", read.trace);
        }
    }

    /// The same behind a gateway, where the module's codes are asked for on a
    /// route that stays open.
    #[test]
    fn a_busy_module_behind_a_gateway_is_asked_again() {
        let result = Script::new()
            .question(&[THE_GATEWAYS])
            .question(&[SESSION_OPENED])
            .question(&[PASSING_ON])
            .question(&[THE_MODULES])
            .question(&[BUSY])
            .question(&[ONE_CODE])
            .question(&[STOPPED])
            .question(&[SESSION_LEFT])
            .plays(&sub_network_read());
        assert_eq!(result.exchanges[4].answer.as_deref(), Some(&ONE_CODE[1..]));
        assert!(result.gateway_left && !result.link_lost);
        assert_eq!(result.trace.transmits, 8);
    }

    /// A clear is sent once whatever the module says to it, "busy" too: the
    /// person sees the word and decides.
    #[test]
    fn a_clear_the_module_is_too_busy_for_is_not_sent_again() {
        let mut steps = opened();
        steps.extend(exchange(NEXT, 10, &[0x03, 0x7F, 0x14, 0x21, 0, 0, 0, 0]));
        steps.push(answered(NEXT + 1));
        let (transport, _) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);
        let result = device
            .execute_prepared_uds_service(&clear_service(), Duration::from_millis(250))
            .unwrap();
        assert_eq!(result.raw_diagnostic_response, [0x7F, 0x14, 0x21]);
        assert_eq!(result.trace.transmits, 1);
    }

    /// 2026-12-22: a module that answers ResponsePending again and again is
    /// given up at the exchange's limit, not waited for as long as it keeps on.
    #[test]
    fn a_module_that_says_wait_on_and_on_is_given_up_at_the_limit() {
        let mut steps = opened();
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OUTBOUND_DATA_RESPONSE,
            NEXT,
            0,
        )));
        // A "wait" every tenth of a second, six times, and then the answer:
        // past the limit, which is three tenths here.
        for at in 0..6u32 {
            steps.push(Step::Pause(Duration::from_millis(100)));
            steps.push(Step::Bytes(inbound_can_frame(
                CHANNEL,
                0,
                10 + at,
                0x7E8,
                &[0x03, 0x7F, 0x14, 0x78],
            )));
        }
        steps.push(Step::Pause(Duration::from_millis(100)));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            20,
            0x7E8,
            &[0x01, 0x54],
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            CLOSE_CHANNEL_RESPONSE,
            NEXT + 1,
            0,
        )));
        let (transport, _writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);
        device.set_pending_limit(Duration::from_millis(300));
        // A clear, which is never sent twice: what the exchange took is its own.

        let began = Instant::now();
        let result =
            device.execute_prepared_uds_service(&clear_service(), Duration::from_millis(250));
        assert!(
            matches!(result, Err(MongooseDiagnosticError::Timeout)),
            "{result:?}"
        );
        // Given up at the limit: the answer that came after it is not taken, as it
        // would have been when every "wait" restarted the waiting.
        assert!(
            began.elapsed() < Duration::from_secs(2),
            "{:?}",
            began.elapsed()
        );
    }

    /// 2026-12-22: a positive answer to the session's request that names
    /// another session is not the session opened: nothing is sent after it.
    #[test]
    fn a_session_answer_that_names_another_session_is_not_the_session() {
        let mut steps = opened();
        steps.extend(exchange(NEXT, 10, &[0x03, 0x7F, 0x14, 0x7F, 0, 0, 0, 0]));
        steps.extend(exchange(
            NEXT + 1,
            20,
            &[0x06, 0x50, 0x01, 0x00, 0x32, 0x01, 0xF4, 0],
        ));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            CLOSE_CHANNEL_RESPONSE,
            NEXT + 2,
            0,
        )));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result =
            device.execute_prepared_uds_service(&clear_service(), Duration::from_millis(250));
        assert!(
            matches!(result, Err(MongooseDiagnosticError::UnsupportedTransaction(why)) if why.contains("extended diagnostic session")),
            "{result:?}"
        );
        // The opening, the clear, the request for the session, and the close: no
        // second clear (the module that is returned writes 8 + E).
        assert_eq!(writes.lock().unwrap().len(), 6 + E);
    }

    #[test]
    fn response_pending_is_waited_through_and_counted() {
        let mut steps = opened();
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OUTBOUND_DATA_RESPONSE,
            NEXT,
            0,
        )));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            10,
            0x7E8,
            &[0x03, 0x7F, 0x19, 0x78],
        )));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            20,
            0x7E8,
            &[0x03, 0x59, 0x02, 0xFF],
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            CLOSE_CHANNEL_RESPONSE,
            NEXT + 1,
            0,
        )));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device
            .execute_prepared_uds_read(&dtc_transaction(), Duration::from_millis(250))
            .unwrap();
        assert_eq!(result.request_payload, [0x19, 0x02, 0x08]);
        assert_eq!(result.raw_diagnostic_response, [0x59, 0x02, 0xFF]);
        assert_eq!(result.pending_responses, 1);
        assert_eq!(writes.lock().unwrap().len(), 5 + E);
    }

    /// ADR-0043, amendment of 2026-11-30, decision 10: the narrow entry is
    /// the pass-all record with the full mask and the module's response
    /// identifier as the pattern, both big-endian, in the identifier's
    /// format.
    #[test]
    fn the_narrow_entry_names_the_module_identifier_big_endian() {
        let standard = passive::narrow_entry_request(4, CHANNEL, CanId::Standard(0x7E8));
        assert_eq!(
            &standard[standard.len() - 16..],
            &[
                0x00, 0x00, 0x00, 0x00, // subtype PASS
                0x00, 0x00, // flags: 11-bit
                0x01, 0x04, // rule PASS, pattern length
                0x00, 0x00, 0x07, 0xFF, // mask, big-endian
                0x00, 0x00, 0x07, 0xE8, // pattern, big-endian
            ]
        );
        let extended = passive::narrow_entry_request(4, CHANNEL, CanId::Extended(0x18DA_F110));
        assert_eq!(
            &extended[extended.len() - 16..],
            &[
                0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x04, 0x1F, 0xFF, 0xFF, 0xFF, 0x18, 0xDA,
                0xF1, 0x10,
            ]
        );
        // The pass-all entry is unchanged, byte for byte.
        let everything = pass_everything_entry_request(4, CHANNEL, CanIdFormat::Standard);
        assert_eq!(&everything[everything.len() - 8..], &[0; 8]);
    }

    /// Decision 11: a narrow entry the firmware refuses closes the channel,
    /// and the read goes on behind the pass-all pair, once, with the
    /// refusal and the reason on the record.
    #[test]
    fn a_refused_narrow_entry_is_followed_by_the_pass_all_pair() {
        let mut steps = vec![
            Step::Bytes(firmware_board_info(1)),
            Step::Bytes(command_response(CHANNEL, OPEN_CHANNEL_RESPONSE, 2, 0)),
            Step::Bytes(command_response(CHANNEL, SET_PIN_RESPONSE, 3, 0)),
            // The narrow entry refused in the firmware's words; the channel
            // closed; opened again with the pass-all pair.
            Step::Bytes(command_response(
                CHANNEL,
                TABLE_ADD_ENTRY_RESPONSE,
                4,
                0x202,
            )),
            Step::Bytes(command_response(CHANNEL, CLOSE_CHANNEL_RESPONSE, 5, 0)),
            Step::Bytes(command_response(CHANNEL, OPEN_CHANNEL_RESPONSE, 6, 0)),
            Step::Bytes(command_response(CHANNEL, SET_PIN_RESPONSE, 7, 0)),
        ];
        steps.extend(pass_all_steps(8));
        steps.push(acknowledged(8 + PASS_ALL, 10));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            11,
            0x7E8,
            &[0x05, 0x62, 0x19, 0x45, 0x12, 0x34, 0x00, 0x00],
        )));
        steps.push(answered(9 + PASS_ALL));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(40),
            )
            .unwrap();
        assert_eq!(
            result.raw_diagnostic_response,
            [0x62, 0x19, 0x45, 0x12, 0x34]
        );
        let trace = &result.trace;
        assert_eq!(trace.receive_filter_mode, Some("everything"));
        assert!(
            trace
                .narrow_fallback
                .as_deref()
                .is_some_and(|why| why.starts_with("the narrow entry was refused")),
            "{trace:?}"
        );
        // The refused narrow entry stands in front of the accepted pair.
        assert_eq!(trace.receive_filters.len(), 1 + PASS_ALL as usize);
        assert!(trace.receive_filters[0].narrow.is_some());
        assert!(!trace.receive_filters[0].accepted());
        assert!(trace.receive_filters[1..]
            .iter()
            .all(ReceiveFilterEntry::accepted));
        // Board-info, open, pins, the narrow entry, close, open, pins, the
        // pair, request, close.
        assert_eq!(writes.lock().unwrap().len(), 9 + PASS_ALL as usize);
    }

    /// Decision 12b: the firmware refuses the open as already open; both
    /// CAN channels are closed, whatever the product believed, and the open
    /// tried once more; every step is on the record.
    #[test]
    fn an_open_refused_as_in_use_frees_both_channels_and_opens_once_more() {
        let mut steps = vec![
            Step::Bytes(firmware_board_info(1)),
            Step::Bytes(command_response(CHANNEL, OPEN_CHANNEL_RESPONSE, 2, 0x0E)),
            Step::Bytes(command_response(
                CAN1_RESOURCE_ROUTE,
                CLOSE_CHANNEL_RESPONSE,
                3,
                0,
            )),
            Step::Bytes(command_response(
                CAN2_RESOURCE_ROUTE,
                CLOSE_CHANNEL_RESPONSE,
                4,
                0,
            )),
            Step::Bytes(command_response(CHANNEL, OPEN_CHANNEL_RESPONSE, 5, 0)),
            Step::Bytes(command_response(CHANNEL, SET_PIN_RESPONSE, 6, 0)),
        ];
        steps.extend(entry_steps(7));
        steps.push(acknowledged(7 + ENTRIES, 10));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            11,
            0x7E8,
            &[0x05, 0x62, 0x19, 0x45, 0x12, 0x34, 0x00, 0x00],
        )));
        steps.push(answered(8 + ENTRIES));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(40),
            )
            .unwrap();
        assert_eq!(
            result.raw_diagnostic_response,
            [0x62, 0x19, 0x45, 0x12, 0x34]
        );
        let recovery = &result.trace.recovery;
        assert_eq!(recovery.len(), 3, "{recovery:?}");
        assert!(recovery[0].contains("eDeviceInUse"), "{recovery:?}");
        assert!(recovery[1].ends_with("closed") && recovery[2].ends_with("closed"));
        assert_eq!(result.trace.receive_filter_mode, Some("narrow"));
        // Board-info, the refused open, two closes, open, pins, the narrow
        // entry, request, close.
        assert_eq!(writes.lock().unwrap().len(), 8 + E);

        // Refused twice: the adapter is stuck, in its own words, and nothing
        // is tried a third time.
        let steps = vec![
            Step::Bytes(firmware_board_info(1)),
            Step::Bytes(command_response(CHANNEL, OPEN_CHANNEL_RESPONSE, 2, 0x0E)),
            Step::Bytes(command_response(
                CAN1_RESOURCE_ROUTE,
                CLOSE_CHANNEL_RESPONSE,
                3,
                0,
            )),
            Step::Bytes(command_response(
                CAN2_RESOURCE_ROUTE,
                CLOSE_CHANNEL_RESPONSE,
                4,
                0,
            )),
            Step::Bytes(command_response(CHANNEL, OPEN_CHANNEL_RESPONSE, 5, 0x0E)),
        ];
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);
        let result = device.execute_prepared_uds_read(
            &did_transaction("normal", "hs-can"),
            Duration::from_millis(40),
        );
        assert!(
            matches!(
                result,
                Err(MongooseDiagnosticError::CanConnection(
                    ProtocolError::AdapterStuck { status: 0x0E, .. }
                ))
            ),
            "{result:?}"
        );
        assert_eq!(writes.lock().unwrap().len(), 5);
    }

    /// Decision 12a: a close that times out marks the channel stale; the
    /// stale close before the next open timing out too is the adapter not
    /// answering, said as such, so that the service reconnects.
    #[test]
    fn a_stale_close_that_times_out_again_says_the_adapter_is_unresponsive() {
        let mut steps = opened();
        steps.push(acknowledged(NEXT, 10));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            11,
            0x7E8,
            &[0x05, 0x62, 0x19, 0x45, 0x12, 0x34, 0x00, 0x00],
        )));
        // The close unanswered, twice.
        steps.push(Step::Silent);
        steps.push(Step::Silent);
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let first = device
            .execute_prepared_uds_read(
                &did_transaction("normal", "hs-can"),
                Duration::from_millis(40),
            )
            .unwrap();
        assert!(first.trace.close_error.is_some());
        let second = device.execute_prepared_uds_read(
            &did_transaction("normal", "hs-can"),
            Duration::from_millis(40),
        );
        assert!(
            matches!(
                second,
                Err(MongooseDiagnosticError::CanConnection(
                    ProtocolError::AdapterUnresponsive { .. }
                ))
            ),
            "{second:?}"
        );
        let trace = device.exchange_trace();
        assert!(
            trace.recovery[0].contains("not closed"),
            "{:?}",
            trace.recovery
        );
        // Board-info, open, pins, entry, request, close; the stale close.
        assert_eq!(writes.lock().unwrap().len(), 6 + E);
    }

    #[test]
    fn silence_is_a_timeout_and_the_route_is_still_closed() {
        let mut steps = opened();
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OUTBOUND_DATA_RESPONSE,
            NEXT,
            0,
        )));
        steps.push(Step::Silent);
        // Silence behind the narrow entry costs one more wait behind the
        // pass-all pair (ADR-0043, amendment of 2026-11-30, decision 11),
        // and the route is closed after each.
        steps.extend(silent_fallback_steps(NEXT + 1));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device.execute_prepared_uds_read(
            &did_transaction("normal", "hs-can"),
            Duration::from_millis(40),
        );
        assert!(matches!(result, Err(MongooseDiagnosticError::Timeout)));
        assert_eq!(writes.lock().unwrap().len(), 5 + E + FALLBACK_WRITES);
        let trace = device.exchange_trace();
        assert!(trace.narrow_fallback.is_some(), "{trace:?}");
        assert!(trace.close_error.is_none());
        assert!(trace.stage_ms.wait_ms.is_some() && trace.stage_ms.close_ms.is_some());
    }

    #[test]
    fn transactions_outside_the_backend_are_refused_before_anything_is_written() {
        for (addressing, backend, reason) in [
            (
                "normal_fixed",
                "hs-can",
                "only normal 11-bit and normal_fixed 29-bit addressing are executed live",
            ),
            (
                "normal",
                "ms-can",
                "prepared route does not match the Mongoose route descriptor",
            ),
        ] {
            let (transport, writes) = ScriptedTransport::new(Vec::new());
            let mut device = MongooseJlrDevice::open(transport);
            let result = device.execute_prepared_uds_read(
                &did_transaction(addressing, backend),
                Duration::from_millis(10),
            );
            match result {
                Err(MongooseDiagnosticError::UnsupportedTransaction(actual)) => {
                    assert_eq!(actual, reason)
                }
                other => panic!("expected refusal, got {other:?}"),
            }
            assert!(writes.lock().unwrap().is_empty());
        }
    }

    /// ADR-0017: a normal_fixed read goes out as a 29-bit frame with the
    /// device's 29-bit flag, and only a 29-bit answer on the expected
    /// identifier is taken as the module's.
    #[test]
    fn a_normal_fixed_read_uses_29_bit_identifiers_end_to_end() {
        let DiagnosticEnvironmentResolution::Resolved(mut fixed) =
            plan(READ_DATA_BY_IDENTIFIER_CAPABILITY, "normal_fixed", "hs-can")
        else {
            unreachable!("profile environment is RESOLVED");
        };
        fixed
            .can_id_format
            .as_mut()
            .expect("a CAN plan carries its identifier format")
            .value = IdFormat::Extended29Bit;
        fixed.physical_request_id.value = 0x18DA_60F1;
        fixed.physical_response_id.value = 0x18DA_F160;
        let readable = ReadableIdentifier {
            identifier: 0x1945,
            parameters: Vec::new(),
            evidence: Vec::new(),
            validation_state: ValidationState::Unverified,
            qualification: diagnostic_environment::ReadableQualification::Module,
        };
        let transaction = prepare_read_only_transaction(
            &DiagnosticEnvironmentResolution::Resolved(fixed),
            ReadOnlyUdsIntent::read_data_by_identifier(
                DiagnosticTargetIdentity::family(ECU_FAMILY).unwrap(),
                0x1945,
            ),
            &[readable],
        )
        .unwrap();

        let mut steps = opened();
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            OUTBOUND_DATA_RESPONSE,
            NEXT,
            0,
        )));
        // An 11-bit frame whose value happens to match is another conversation.
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            0,
            9,
            0x160,
            &[0x03, 0x7F, 0x22, 0x11, 0x00, 0x00, 0x00, 0x00],
        )));
        steps.push(Step::Bytes(inbound_can_frame(
            CHANNEL,
            CAN_29BIT_ID,
            10,
            0x18DA_F160,
            &[0x05, 0x62, 0x19, 0x45, 0x1A, 0xF8, 0x00, 0x00],
        )));
        steps.push(Step::Bytes(command_response(
            CHANNEL,
            CLOSE_CHANNEL_RESPONSE,
            NEXT + 1,
            0,
        )));
        let (transport, writes) = ScriptedTransport::new(steps);
        let mut device = MongooseJlrDevice::open(transport);

        let result = device
            .execute_prepared_uds_read(&transaction, Duration::from_millis(250))
            .unwrap();
        assert_eq!(result.responder, 0x18DA_F160);
        assert_eq!(
            result.raw_diagnostic_response,
            [0x62, 0x19, 0x45, 0x1A, 0xF8]
        );

        let writes = writes.lock().unwrap();
        let request = &writes[3 + E];
        // Outer header, then channel, 0, command, sequence, 1, 0, two status
        // words, size, 0, identifier, eight data bytes.
        let base = request.len() - (28 + 8);
        assert_eq!(&request[base + 12..base + 16], &CAN_29BIT_ID.to_le_bytes());
        assert_eq!(&request[base + 16..base + 20], &CAN_29BIT_ID.to_le_bytes());
        assert_eq!(
            &request[base + 24..base + 28],
            &0x18DA_60F1_u32.to_be_bytes()
        );
        assert_eq!(&request[base + 28..base + 31], &[0x03, 0x22, 0x19]);
    }
}
