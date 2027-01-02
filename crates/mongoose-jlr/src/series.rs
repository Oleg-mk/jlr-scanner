//! One question after another on a route that stays open.
//!
//! An ordinary read opens the channel anew for every question. Where a route
//! stays open over several, a slow module may answer a question after its time,
//! among the frames of the next. So an answer is a question's own only when it
//! repeats what the question named; a whole answer that came too late is kept
//! as that, and the rest of one that broke off is let go by.

use crate::busy::{is_busy, Busy};
use crate::device::{MongooseDiagnosticError, MongooseJlrDevice};
use crate::passive::CanIdFormat;
use crate::uds_live::{is_response_pending, PADDING, UDS_PENDING_TIMEOUT};
use crate::ProtocolError;
use std::time::{Duration, Instant};
use transport_api::ByteTransport;
use uds_execution::PreparedUdsTransaction;

/// How long one question may take in all. A module may say over and over that
/// it is working on it, and the adapter is held the while.
const QUESTION_LIMIT: Duration = Duration::from_secs(10);

/// One question of a series and what came of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Asked {
    /// The answer to this request; nothing, where none came whole in time.
    pub answer: Option<Vec<u8>>,
    /// Whole answers to the questions before this one, too late for them.
    pub late: Vec<Vec<u8>>,
    /// Why there is no answer, where it was not silence: an answer that broke
    /// off, or the adapter.
    pub failure: Option<String>,
    /// The link to the adapter failed: what is at its other end since is not
    /// known, and nothing more is to be asked.
    pub link_lost: bool,
}

impl<T: ByteTransport> MongooseJlrDevice<T> {
    /// Puts one question on the open route. One that only reads (`reads`) is
    /// put again to a module that says it is busy; any other goes out once.
    pub(crate) fn ask_in_a_series(
        &mut self,
        transaction: &PreparedUdsTransaction,
        timeout: Duration,
        payload: &[u8],
        reads: bool,
    ) -> Asked {
        let mut asked = Asked::default();
        let mut busy = Busy::for_up_to(self.busy_limit);
        loop {
            let said = asked.answer.take();
            if let Err(error) = self.question_and_answer(transaction, timeout, payload, &mut asked)
            {
                asked.link_lost = is_link_failure(&error);
                asked.failure = Some(error.to_string());
            }
            let Some(answer) = &asked.answer else {
                // Silent when asked again: its last word stands.
                asked.answer = said;
                break;
            };
            if !(reads && is_busy(answer, payload[0]) && busy.once_more(self)) {
                break;
            }
        }
        asked
    }

    /// Sends the request and waits for the answer that is its own.
    fn question_and_answer(
        &mut self,
        transaction: &PreparedUdsTransaction,
        timeout: Duration,
        payload: &[u8],
        asked: &mut Asked,
    ) -> Result<(), MongooseDiagnosticError> {
        let frames = isotp::segment(payload, Some(PADDING))?;
        let [request] = frames.as_slice() else {
            return Err(MongooseDiagnosticError::UnsupportedTransaction(
                "UDS request must be one ISO-TP single frame",
            ));
        };
        let module = transaction.physical_request_id();
        self.transmit_diagnostic_frame(module, request)
            .map_err(MongooseDiagnosticError::RequestTransmission)?;

        let responder = transaction.expected_response_id();
        let format = if responder.is_extended() {
            CanIdFormat::Extended
        } else {
            CanIdFormat::Standard
        };
        let sent = Instant::now();
        let mut waiting = sent;
        let mut budget = timeout;
        let mut reassembler = isotp::Reassembler::new();
        loop {
            let left = budget
                .saturating_sub(waiting.elapsed())
                .min(QUESTION_LIMIT.saturating_sub(sent.elapsed()));
            let frame = if left.is_zero() {
                None
            } else {
                self.receive_frame(left)
                    .map_err(MongooseDiagnosticError::ResponseReception)?
            };
            let Some(frame) = frame else {
                if reassembler.is_pending() {
                    asked.failure = Some("the answer broke off before its last frame".into());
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
                u64::try_from(sent.elapsed().as_micros()).unwrap_or(u64::MAX),
            ) {
                Ok(completed) => completed,
                Err(error) => {
                    asked.failure = Some(format!("the answer broke off: {error}"));
                    reassembler = isotp::Reassembler::new();
                    continue;
                }
            };
            if begins && completed.is_none() {
                self.transmit_diagnostic_frame(
                    module,
                    &[
                        0x30, 0x00, 0x00, PADDING, PADDING, PADDING, PADDING, PADDING,
                    ],
                )
                .map_err(MongooseDiagnosticError::RequestTransmission)?;
            }
            let Some(answer) = completed else {
                continue;
            };
            if !answers(&answer, payload) {
                asked.late.push(answer);
                continue;
            }
            if is_response_pending(&answer, payload[0]) {
                waiting = Instant::now();
                budget = UDS_PENDING_TIMEOUT.max(timeout);
                continue;
            }
            asked.failure = None;
            asked.answer = Some(answer);
            return Ok(());
        }
    }
}

/// Whether an answer is this request's: the positive response of its service
/// that repeats what the request named - the identifier, the routine, the
/// sub-function - or a refusal of its service. A read by address repeats
/// nothing: its own is as long as what was asked for.
fn answers(answer: &[u8], request: &[u8]) -> bool {
    let [service, named @ ..] = request else {
        return false;
    };
    match answer {
        [0x7F, refused, ..] => refused == service,
        [0x63, bytes @ ..] if *service == 0x23 => {
            request.last().copied().map(usize::from) == Some(bytes.len())
        }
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

    #[test]
    fn an_answer_to_a_read_by_address_is_as_long_as_what_was_asked_for() {
        let two: &[u8] = &[0x23, 0x14, 0xA0, 0x00, 0x00, 0x10, 0x02];
        assert!(answers(&[0x63, 0x01, 0x02], two));
        assert!(!answers(&[0x63, 0x01], two));
        assert!(!answers(&[0x63, 0x01, 0x02, 0x03], two));
        assert!(answers(&[0x7F, 0x23, 0x7F], two));
        assert!(!answers(&[0x62, 0x01, 0x02], two));
    }
}
