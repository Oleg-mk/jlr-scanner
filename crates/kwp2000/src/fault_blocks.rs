//! How a module on a KWP2000 line hands over its faults (`ADR-0029`,
//! amendment of 2026-12-19).
//!
//! SDD does not ask such a module for a list of codes. It reads two blocks of
//! data, `0x47` and then `0x11`, twelve bytes each, and every bit of them is
//! one fault: bit 2 of the first byte is the fault its index calls `DTC_12`
//! and its text writes `01,2`. A fault stands in either block or in both.
//! What sets the two blocks apart SDD does not say, and it keeps no state for
//! a fault read this way; so nothing is said of it here but the blocks it
//! stands in.
//!
//! Like the fault memory of a DS2 module this is a conversation with no line
//! in it: the adapter's code asks it for the next request and hands back what
//! it heard, and the same conversation over the recorded bytes gives the same
//! faults.

use crate::{
    interpret, parse_leading_message, strip_echo, KwpError, KwpReply, KwpRequest, RESPONSE_PENDING,
    SID_READ_DATA_BY_LOCAL_IDENTIFIER,
};

/// How many bytes of a block hold faults.
pub const FAULT_BLOCK_BYTES: usize = 12;

/// One of the two blocks, in the order SDD asks for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaultBlock {
    First,
    Second,
}

impl FaultBlock {
    const BOTH: [Self; 2] = [Self::First, Self::Second];

    /// The local identifier the block is read by.
    pub fn local_identifier(self) -> u8 {
        match self {
            Self::First => 0x47,
            Self::Second => 0x11,
        }
    }
}

/// One fault: the bit it is, and the blocks it is set in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockFault {
    /// The byte of the block, counted from one as SDD counts it.
    pub byte: u8,
    pub bit: u8,
    pub in_first: bool,
    pub in_second: bool,
}

impl BlockFault {
    /// The number SDD files the fault by: ten times the byte, and the bit.
    pub fn number(&self) -> u8 {
        self.byte * 10 + self.bit
    }

    /// The fault's name in SDD's index: `DTC_12`.
    pub fn code(&self) -> String {
        format!("DTC_{}", self.number())
    }

    /// The local identifiers of the blocks it stands in.
    pub fn blocks(&self) -> impl Iterator<Item = u8> {
        [
            (self.in_first, FaultBlock::First),
            (self.in_second, FaultBlock::Second),
        ]
        .into_iter()
        .filter(|(set, _)| *set)
        .map(|(_, block)| block.local_identifier())
    }
}

/// The reading of both blocks.
#[derive(Clone, Debug)]
pub struct FaultBlocksReading {
    target: u8,
    given: Vec<Vec<u8>>,
    failed: Option<KwpError>,
}

impl FaultBlocksReading {
    pub fn new(target: u8) -> Self {
        Self {
            target,
            given: Vec::new(),
            failed: None,
        }
    }

    /// What to put on the line next; `None` once the reading is over. A block
    /// that was not given ends it: SDD takes both or nothing.
    pub fn next_request(&self) -> Option<KwpRequest> {
        if self.failed.is_some() {
            return None;
        }
        FaultBlock::BOTH
            .get(self.given.len())
            .map(|block| KwpRequest::read_fault_block(self.target, *block))
    }

    /// What the line carried after [`Self::next_request`]: the echo of the
    /// request, where the line gives one, and the module's answer - or
    /// nothing at all.
    pub fn heard(&mut self, line: &[u8]) {
        let (Some(request), Some(block)) =
            (self.next_request(), FaultBlock::BOTH.get(self.given.len()))
        else {
            return;
        };
        match answer(strip_echo(line, &request)).and_then(|reply| block_of(&reply, *block)) {
            Ok(bytes) => self.given.push(bytes),
            Err(error) => self.failed = Some(error),
        }
    }

    /// The reading once it is over: the faults in the order of their numbers,
    /// or why there are none to speak of.
    pub fn finish(self) -> Result<Vec<BlockFault>, KwpError> {
        if let Some(error) = self.failed {
            return Err(error);
        }
        let [first, second] = self.given.as_slice() else {
            return Err(KwpError::NoAnswer);
        };
        let set = |block: &[u8], at: usize, bit: u8| {
            block.get(at).is_some_and(|byte| byte >> bit & 1 == 1)
        };
        let mut faults = Vec::new();
        for at in 0..FAULT_BLOCK_BYTES {
            for bit in 0..8 {
                let (in_first, in_second) = (set(first, at, bit), set(second, at, bit));
                if in_first || in_second {
                    faults.push(BlockFault {
                        byte: at as u8 + 1,
                        bit,
                        in_first,
                        in_second,
                    });
                }
            }
        }
        Ok(faults)
    }
}

/// The module's answer on the line: the first message that is one, past every
/// "received, the answer follows" it was preceded by.
fn answer(mut line: &[u8]) -> Result<KwpReply, KwpError> {
    if line.is_empty() {
        return Err(KwpError::NoAnswer);
    }
    loop {
        let (message, taken) = parse_leading_message(line)?;
        let reply = interpret(&message, SID_READ_DATA_BY_LOCAL_IDENTIFIER)?;
        line = &line[taken..];
        let later = matches!(reply, KwpReply::Negative { code, .. } if code == RESPONSE_PENDING);
        if !later || line.is_empty() {
            return Ok(reply);
        }
    }
}

/// The bytes of a block, after the identifier the module echoes.
fn block_of(reply: &KwpReply, block: FaultBlock) -> Result<Vec<u8>, KwpError> {
    match reply {
        KwpReply::Negative { service, code } => Err(KwpError::Refused {
            service: *service,
            code: *code,
        }),
        KwpReply::Positive { data, .. } => match data.split_first() {
            Some((echoed, bytes)) if *echoed == block.local_identifier() && !bytes.is_empty() => {
                Ok(bytes.to_vec())
            }
            _ => Err(KwpError::Malformed(
                "a block of faults answers with its own identifier and its bytes",
            )),
        },
    }
}
