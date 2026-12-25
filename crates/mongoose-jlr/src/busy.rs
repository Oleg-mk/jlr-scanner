//! A module that says it is busy (`ADR-0043`, amendment of 2026-12-25).
//!
//! "Busy, repeat the request" - `0x21` in ISO 14229, in ISO 14230 and in the
//! standard OBD services alike - refuses nothing: the module has not taken the
//! question and asks for it again. SDD puts it again a tenth of a second later,
//! and goes on for five seconds from the first such answer. So does every read
//! here. A service operation goes out once, whatever is said to it.

use crate::device::MongooseJlrDevice;
use std::time::{Duration, Instant};
use transport_api::ByteTransport;

/// How long after the word the question is put again.
pub const BUSY_PAUSE: Duration = Duration::from_millis(100);
/// How long it is put again and again, counted from the first such answer.
pub const BUSY_LIMIT: Duration = Duration::from_secs(5);

/// The putting again of one question.
pub(crate) struct Busy {
    limit: Duration,
    since: Option<Instant>,
}

impl Busy {
    pub(crate) fn for_up_to(limit: Duration) -> Self {
        Self { limit, since: None }
    }

    /// The module has just said that it is busy: whether the question is put
    /// once more, and the pause before it.
    pub(crate) fn once_more<T: ByteTransport>(
        &mut self,
        device: &mut MongooseJlrDevice<T>,
    ) -> bool {
        if self.since.get_or_insert_with(Instant::now).elapsed() >= self.limit {
            return false;
        }
        std::thread::sleep(BUSY_PAUSE);
        device.note_busy();
        true
    }
}

pub(crate) fn is_busy(payload: &[u8], service_id: u8) -> bool {
    matches!(payload, [0x7F, sid, 0x21, ..] if *sid == service_id)
}
