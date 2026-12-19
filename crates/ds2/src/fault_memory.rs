//! How a module on a DS2 line hands over its fault memory (`ADR-0029`,
//! amendment of 2026-12-19).
//!
//! DS2 says how a frame is built and how a module accepts a request; it does
//! not say how a fault memory is laid out, and the modules on these lines
//! each lay it out in their own way. SDD reads twelve kinds of them in
//! twelve ways, and those are the methods here: which blocks are asked for
//! and in which order, where the count stands, how long a record is, which
//! of its bits are the number the fault index files it under, and which say
//! that the fault is present now. Which module reads by which method is
//! knowledge about a car and comes from the loaded data; this crate knows
//! the methods by name and no car.
//!
//! A reading is a conversation: what is asked next depends on what was
//! answered. [`FaultMemoryReading`] is that conversation with no line in it.
//! The adapter's code asks it for the next request, puts it on the line, and
//! hands back what it heard; the same reading over the recorded bytes gives
//! the same faults, which is how a saved session is read again.

use crate::{parse_leading_frame, strip_echo, Ds2Error, Ds2Frame, Ds2Request, REPLY_ACCEPTED};
use std::collections::VecDeque;

/// One of the twelve ways, by the name SDD gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FaultMemoryMethod {
    Bpm,
    Dsm,
    Fbh,
    Flm,
    Gm5,
    Hvac,
    Pam,
    Rain,
    Rcm,
    Sasm,
    Sclm,
    Vdm,
}

/// Every method, for a caller that looks one up and for the tests.
pub const FAULT_MEMORY_METHODS: [FaultMemoryMethod; 12] = [
    FaultMemoryMethod::Bpm,
    FaultMemoryMethod::Dsm,
    FaultMemoryMethod::Fbh,
    FaultMemoryMethod::Flm,
    FaultMemoryMethod::Gm5,
    FaultMemoryMethod::Hvac,
    FaultMemoryMethod::Pam,
    FaultMemoryMethod::Rain,
    FaultMemoryMethod::Rcm,
    FaultMemoryMethod::Sasm,
    FaultMemoryMethod::Sclm,
    FaultMemoryMethod::Vdm,
];

/// What is asked of the module, and in which order.
#[derive(Clone, Copy, Debug)]
enum Asks {
    /// The fault memory with no block named: one answer, one fault at most.
    Whole,
    /// The count first, then every fault by its number.
    Each,
    /// The count first, then one block, and a second one where the count is
    /// more than a block holds.
    Paged { records: usize },
    /// The count first, and these blocks only where there is something to
    /// ask for; each block says how many records it holds.
    Counted { blocks: &'static [u8] },
    /// The count asked for and not waited on: the block follows whatever it
    /// says, and its own count is the one that holds.
    Anyway { block: u8 },
    /// These blocks and no count before them; each says its own.
    Blocks { blocks: &'static [u8] },
    /// These blocks, each of this many records, with no count anywhere.
    Fixed {
        blocks: &'static [u8],
        records: usize,
    },
}

/// Which bytes of a record are the number SDD files the fault under.
#[derive(Clone, Copy, Debug)]
enum Number {
    /// The first byte.
    Byte,
    /// The first byte, and the top two bits of the second above it.
    TenBits,
    /// The first byte above the second, through a mask.
    Word { mask: u8 },
    /// Nothing the module sends: the record's place among all of them.
    Place,
}

/// Which bits of a record say that the fault is present now.
#[derive(Clone, Copy, Debug)]
enum Present {
    /// The module does not say.
    NotSaid,
    /// These bits of the second byte set, and those clear.
    Bits { set: u8, clear: u8 },
    /// The third byte is not zero.
    Counted,
}

/// The whole of one method.
#[derive(Clone, Copy, Debug)]
struct Shape {
    /// Sent before anything else, and what it is undone by at the end.
    opening: Option<Opening>,
    asks: Asks,
    /// How long one record is.
    stride: usize,
    number: Number,
    present: Present,
    /// Where the module counts how often the fault was seen: the byte of the
    /// record and the bits of it.
    seen: Option<(usize, u8)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Opening {
    /// The diagnostic mode entered before the reading and left after it,
    /// whatever the module answered to entering it.
    Mode,
    /// The identification read first; where the module gave it, the mode is
    /// left after the reading.
    Identification,
}

impl FaultMemoryMethod {
    /// The method of this name, as the loaded data writes it: `BPM`.
    pub fn named(name: &str) -> Option<Self> {
        FAULT_MEMORY_METHODS
            .into_iter()
            .find(|method| method.name().eq_ignore_ascii_case(name.trim()))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Bpm => "BPM",
            Self::Dsm => "DSM",
            Self::Fbh => "FBH",
            Self::Flm => "FLM",
            Self::Gm5 => "GM5",
            Self::Hvac => "HVAC",
            Self::Pam => "PAM",
            Self::Rain => "RAIN",
            Self::Rcm => "RCM",
            Self::Sasm => "SASM",
            Self::Sclm => "SCLM",
            Self::Vdm => "VDM",
        }
    }

    fn shape(self) -> Shape {
        let plain = Shape {
            opening: None,
            asks: Asks::Each,
            stride: 2,
            number: Number::Byte,
            present: Present::NotSaid,
            seen: None,
        };
        match self {
            Self::Bpm => Shape {
                asks: Asks::Paged { records: 16 },
                number: Number::TenBits,
                present: Present::Bits {
                    set: 0x20,
                    clear: 0,
                },
                seen: Some((1, 0x1F)),
                ..plain
            },
            Self::Dsm => Shape {
                opening: Some(Opening::Mode),
                asks: Asks::Counted { blocks: &[1] },
                number: Number::TenBits,
                ..plain
            },
            Self::Fbh => Shape {
                number: Number::Word { mask: 0xFF },
                present: Present::Counted,
                ..plain
            },
            Self::Flm => Shape {
                asks: Asks::Counted {
                    blocks: &[1, 2, 3, 4, 5, 7, 8, 9, 11, 12],
                },
                present: Present::Bits {
                    set: 0x20,
                    clear: 0,
                },
                ..plain
            },
            Self::Gm5 => Shape {
                present: Present::Bits {
                    set: 0x80,
                    clear: 0x20,
                },
                seen: Some((2, 0xFF)),
                ..plain
            },
            Self::Hvac => Shape {
                number: Number::Word { mask: 0x0F },
                present: Present::Bits {
                    set: 0x40,
                    clear: 0x80,
                },
                ..plain
            },
            Self::Pam => Shape {
                asks: Asks::Fixed {
                    blocks: &[1, 2],
                    records: 9,
                },
                stride: 3,
                number: Number::Place,
                present: Present::Bits {
                    set: 0x40,
                    clear: 0,
                },
                ..plain
            },
            Self::Rain => Shape {
                asks: Asks::Whole,
                ..plain
            },
            Self::Rcm => Shape {
                opening: Some(Opening::Identification),
                number: Number::Word { mask: 0x7D },
                present: Present::Bits {
                    set: 0x02,
                    clear: 0,
                },
                seen: Some((2, 0xFF)),
                ..plain
            },
            Self::Sasm => Shape {
                asks: Asks::Anyway { block: 1 },
                stride: 3,
                present: Present::Bits {
                    set: 0x40,
                    clear: 0x80,
                },
                ..plain
            },
            Self::Sclm => Shape {
                asks: Asks::Paged { records: 10 },
                present: Present::Bits {
                    set: 0x20,
                    clear: 0,
                },
                seen: Some((1, 0x1F)),
                ..plain
            },
            Self::Vdm => Shape {
                asks: Asks::Blocks { blocks: &[1] },
                stride: 5,
                present: Present::Bits {
                    set: 0x40,
                    clear: 0x80,
                },
                ..plain
            },
        }
    }

    /// Whether one fault a module fails to give is passed over: SDD goes on
    /// to the next one on these, and gives the whole reading up on the rest.
    fn goes_on(self) -> bool {
        matches!(self, Self::Fbh | Self::Gm5 | Self::Hvac)
    }
}

/// One fault, as the module reported it and as SDD numbers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ds2Fault {
    /// The number SDD files the fault under for this module.
    pub code: u16,
    /// The same fault with its kind beside its component, on the one module
    /// whose index writes both and whose method keeps the component alone:
    /// a number to look a description up by, and not one SDD gives.
    pub with_kind: Option<u16>,
    /// Present now, or stored from before; `None` where the module does not
    /// say.
    pub present: Option<bool>,
    /// How many times the module has seen it, where it counts.
    pub seen: Option<u8>,
}

/// What a whole reading came to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ds2FaultMemory {
    pub faults: Vec<Ds2Fault>,
    /// Faults the module counted and did not give when asked for.
    pub missed: usize,
}

/// One step of the conversation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    EnterMode,
    Identify,
    /// The fault memory with no block named.
    Whole,
    /// Block 0: how many faults there are.
    Count,
    Block(u8),
    /// One fault by its number.
    Fault(u8),
    LeaveMode,
}

/// A module that gives nothing three times in a row is not going to.
const SILENCES_IN_A_ROW: usize = 3;

/// The reading of one module's fault memory, one request at a time.
#[derive(Clone, Debug)]
pub struct FaultMemoryReading {
    node_address: u8,
    method: FaultMemoryMethod,
    shape: Shape,
    steps: VecDeque<Step>,
    /// How many faults the module said it has.
    counted: usize,
    memory: Ds2FaultMemory,
    silences: usize,
    /// Blocks with no count of their own that came back, out of those asked.
    blocks_given: usize,
    failed: Option<Ds2Error>,
}

impl FaultMemoryReading {
    pub fn new(node_address: u8, method: FaultMemoryMethod) -> Self {
        let shape = method.shape();
        let mut steps = VecDeque::new();
        match shape.opening {
            Some(Opening::Mode) => steps.push_back(Step::EnterMode),
            Some(Opening::Identification) => steps.push_back(Step::Identify),
            None => {}
        }
        match shape.asks {
            Asks::Whole => steps.push_back(Step::Whole),
            Asks::Each | Asks::Paged { .. } | Asks::Counted { .. } => steps.push_back(Step::Count),
            Asks::Anyway { block } => steps.extend([Step::Count, Step::Block(block)]),
            Asks::Blocks { blocks } | Asks::Fixed { blocks, .. } => {
                steps.extend(blocks.iter().map(|block| Step::Block(*block)));
            }
        }
        if shape.opening == Some(Opening::Mode) {
            steps.push_back(Step::LeaveMode);
        }
        Self {
            node_address,
            method,
            shape,
            steps,
            counted: 0,
            memory: Ds2FaultMemory::default(),
            silences: 0,
            blocks_given: 0,
            failed: None,
        }
    }

    pub fn method(&self) -> FaultMemoryMethod {
        self.method
    }

    /// What to put on the line next; `None` once the reading is over.
    pub fn next_request(&self) -> Option<Ds2Request> {
        Some(match self.steps.front()? {
            Step::EnterMode => Ds2Request::enter_diagnostic_mode(self.node_address),
            Step::Identify => Ds2Request::ecu_identification(self.node_address),
            Step::Whole => Ds2Request::fault_memory(self.node_address),
            Step::Count => Ds2Request::fault_memory_block(self.node_address, 0),
            Step::Block(number) | Step::Fault(number) => {
                Ds2Request::fault_memory_block(self.node_address, *number)
            }
            Step::LeaveMode => Ds2Request::leave_diagnostic_mode(self.node_address),
        })
    }

    /// What the line carried after [`Self::next_request`]: the echo of the
    /// request, where the line gives one, and the module's frame - or
    /// nothing at all.
    pub fn heard(&mut self, line: &[u8]) {
        let Some(request) = self.next_request() else {
            return;
        };
        let answer = strip_echo(line, &request);
        let frame = if answer.is_empty() {
            Err(Ds2Error::EmptyReply)
        } else {
            parse_leading_frame(answer).map(|(frame, _)| frame)
        };
        let Some(step) = self.steps.pop_front() else {
            return;
        };
        let given = frame.and_then(|frame| accepted(&frame).map(<[u8]>::to_vec));
        self.silences = if given.is_err() { self.silences + 1 } else { 0 };
        match (step, given) {
            (Step::EnterMode | Step::LeaveMode, _) => {}
            // The module that is identified first leaves its mode at the end
            // only where it gave the identification.
            (Step::Identify, Ok(_)) => self.steps.push_back(Step::LeaveMode),
            (Step::Identify, Err(_)) => {}
            (Step::Whole, Ok(data)) => {
                // One byte, and nothing stored where it is zero.
                if let Some(code) = data.first().copied().filter(|code| *code != 0) {
                    self.memory.faults.push(Ds2Fault {
                        code: code.into(),
                        with_kind: None,
                        present: None,
                        seen: None,
                    });
                }
            }
            (Step::Count, Ok(data)) => self.count(data.first().copied().unwrap_or_default()),
            (Step::Count, Err(_)) if matches!(self.shape.asks, Asks::Anyway { .. }) => {}
            (Step::Block(number), Ok(data)) => self.block(number, &data),
            (Step::Block(_), Err(error)) if matches!(self.shape.asks, Asks::Fixed { .. }) => {
                // Each block stands for itself; only both gone is a failure.
                let last = !self.steps.iter().any(|step| matches!(step, Step::Block(_)));
                if last && self.blocks_given == 0 {
                    self.give_up(error);
                }
            }
            (Step::Fault(_), Ok(data)) => {
                let record = data.get(1..).unwrap_or_default();
                match self.fault(record, 0) {
                    Some(fault) => self.memory.faults.push(fault),
                    None => self.memory.missed += 1,
                }
            }
            (Step::Fault(_), Err(error)) if self.method.goes_on() => {
                self.memory.missed += 1;
                if self.silences >= SILENCES_IN_A_ROW {
                    let left = self.steps.len();
                    if self.memory.faults.is_empty() {
                        self.give_up(error);
                    } else {
                        self.memory.missed += left;
                        self.steps.clear();
                    }
                }
            }
            (Step::Count | Step::Block(_) | Step::Fault(_) | Step::Whole, Err(error)) => {
                self.give_up(error);
            }
        }
    }

    /// The reading once it is over: the faults, or why there are none to
    /// speak of.
    pub fn finish(self) -> Result<Ds2FaultMemory, Ds2Error> {
        match self.failed {
            Some(error) => Err(error),
            None => Ok(self.memory),
        }
    }

    /// Nothing more is asked, except to leave a mode that was entered.
    fn give_up(&mut self, error: Ds2Error) {
        self.steps.retain(|step| *step == Step::LeaveMode);
        self.failed = Some(error);
    }

    fn count(&mut self, counted: u8) {
        self.counted = counted.into();
        if counted == 0 {
            return;
        }
        let next: Vec<Step> = match self.shape.asks {
            Asks::Each => (1..=counted).map(Step::Fault).collect(),
            Asks::Paged { records } => {
                if self.counted > records {
                    vec![Step::Block(1), Step::Block(2)]
                } else {
                    vec![Step::Block(1)]
                }
            }
            Asks::Counted { blocks } => blocks.iter().map(|block| Step::Block(*block)).collect(),
            _ => Vec::new(),
        };
        // Before the mode is left, where one was entered.
        for step in next.into_iter().rev() {
            self.steps.push_front(step);
        }
    }

    fn block(&mut self, number: u8, data: &[u8]) {
        self.blocks_given += 1;
        let own = data.first().copied().unwrap_or_default() as usize;
        let records = data.get(1..).unwrap_or_default();
        // How many of the records are faults, and where the first of them
        // stands among all the records of the module.
        let (count, before) = match self.shape.asks {
            Asks::Paged { records } => {
                let before = records * usize::from(number - 1);
                (self.counted.saturating_sub(before).min(records), before)
            }
            Asks::Fixed { records, .. } => (records, records * usize::from(number - 1)),
            _ => (own, 0),
        };
        for at in 0..count {
            let Some(record) = records.get(at * self.shape.stride..(at + 1) * self.shape.stride)
            else {
                // The module counts more than it sent.
                self.memory.missed += count - at;
                break;
            };
            if let Some(fault) = self.fault(record, before + at) {
                self.memory.faults.push(fault);
            }
        }
    }

    /// One record as a fault; `None` for a place that holds none.
    fn fault(&self, record: &[u8], place: usize) -> Option<Ds2Fault> {
        let (Some(&first), Some(&second)) = (record.first(), record.get(1)) else {
            return None;
        };
        let code = match self.shape.number {
            Number::Byte => first.into(),
            Number::TenBits => u16::from(first) + (u16::from(second & 0xC0) << 2),
            Number::Word { mask } => u16::from_be_bytes([first, second & mask]),
            Number::Place => {
                // A place is empty unless one of these two bits is set.
                if second & 0xC0 == 0 {
                    return None;
                }
                u16::try_from(place + 1).ok()?
            }
        };
        Some(Ds2Fault {
            code,
            with_kind: (self.method == FaultMemoryMethod::Gm5)
                .then(|| u16::from_be_bytes([first, second & 0x0F])),
            present: match self.shape.present {
                Present::NotSaid => None,
                Present::Bits { set, clear } => Some(second & set == set && second & clear == 0),
                Present::Counted => record.get(2).map(|count| *count > 0),
            },
            seen: self
                .shape
                .seen
                .and_then(|(at, mask)| record.get(at).map(|byte| byte & mask)),
        })
    }
}

/// The data after the acceptance byte, or the module's own word where it did
/// not accept.
fn accepted(frame: &Ds2Frame) -> Result<&[u8], Ds2Error> {
    match frame.status() {
        Some(REPLY_ACCEPTED) => Ok(frame.payload()),
        Some(status) => Err(Ds2Error::NotAccepted { status }),
        None => Err(Ds2Error::EmptyReply),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{encode, xor_checksum};
    use FaultMemoryMethod::*;

    const NODE: u8 = 0x5A;

    /// A module that answers what it is told to, by the data of the request:
    /// every request asked is kept, in order.
    fn read(
        method: FaultMemoryMethod,
        answers: &[(&[u8], Option<&[u8]>)],
    ) -> (Vec<Vec<u8>>, Result<Ds2FaultMemory, Ds2Error>) {
        let mut reading = FaultMemoryReading::new(NODE, method);
        let mut asked = Vec::new();
        while let Some(request) = reading.next_request() {
            assert!(asked.len() < 64, "{method:?} does not end");
            let bytes = request.as_bytes().to_vec();
            let data = bytes[2..bytes.len() - 1].to_vec();
            let answer = answers
                .iter()
                .find(|(question, _)| *question == data.as_slice())
                .unwrap_or_else(|| panic!("{method:?} asked {data:02X?}"))
                .1;
            // A line carries the echo of the request before the answer.
            let mut line = bytes;
            if let Some(answer) = answer {
                line.extend_from_slice(&encode(NODE, answer));
            }
            reading.heard(&line);
            asked.push(data);
        }
        (asked, reading.finish())
    }

    /// A question by its data, and the module's answer to it or its silence.
    type Answer = (&'static [u8], Option<&'static [u8]>);
    /// A method, what the module answers, what is asked and what is read.
    type Case = (
        FaultMemoryMethod,
        &'static [Answer],
        &'static [&'static [u8]],
        Vec<Ds2Fault>,
    );

    fn fault(code: u16, present: Option<bool>, seen: Option<u8>) -> Ds2Fault {
        Ds2Fault {
            code,
            with_kind: None,
            present,
            seen,
        }
    }

    /// One answer per method, the bytes invented, the places of every byte
    /// SDD's own.
    #[test]
    fn every_method_asks_and_reads_as_sdd_does() {
        let cases: [Case; 12] = [
            (
                Bpm,
                &[
                    (&[0x04, 0x00], Some(&[0xA0, 0x02])),
                    (&[0x04, 0x01], Some(&[0xA0, 0x02, 0x17, 0x63, 0x30, 0x01])),
                ],
                &[&[0x04, 0x00], &[0x04, 0x01]],
                vec![
                    fault(0x117, Some(true), Some(3)),
                    fault(0x030, Some(false), Some(1)),
                ],
            ),
            (
                Dsm,
                &[
                    (&[0x9E], Some(&[0xB1])),
                    (&[0x04, 0x00], Some(&[0xA0, 0x07])),
                    (&[0x04, 0x01], Some(&[0xA0, 0x01, 0x0B, 0x00])),
                    (&[0x9F], Some(&[0xA0])),
                ],
                &[&[0x9E], &[0x04, 0x00], &[0x04, 0x01], &[0x9F]],
                // Its own block says one, whatever the first answer said.
                vec![fault(0x0B, None, None)],
            ),
            (
                Fbh,
                &[
                    (&[0x04, 0x00], Some(&[0xA0, 0x02])),
                    (&[0x04, 0x01], Some(&[0xA0, 0x02, 0x80, 0x04, 0x01])),
                    (&[0x04, 0x02], Some(&[0xA0, 0x02, 0x81, 0x08, 0x00])),
                ],
                &[&[0x04, 0x00], &[0x04, 0x01], &[0x04, 0x02]],
                vec![
                    fault(0x8004, Some(true), None),
                    fault(0x8108, Some(false), None),
                ],
            ),
            (
                Flm,
                &[
                    (&[0x04, 0x00], Some(&[0xA0, 0x01])),
                    (&[0x04, 0x01], Some(&[0xA0, 0x00])),
                    (&[0x04, 0x02], Some(&[0xA0, 0x01, 0x99, 0x20])),
                    (&[0x04, 0x03], Some(&[0xA0, 0x00])),
                    (&[0x04, 0x04], Some(&[0xA0, 0x00])),
                    (&[0x04, 0x05], Some(&[0xA0, 0x00])),
                    (&[0x04, 0x07], Some(&[0xA0, 0x00])),
                    (&[0x04, 0x08], Some(&[0xA0, 0x00])),
                    (&[0x04, 0x09], Some(&[0xA0, 0x00])),
                    (&[0x04, 0x0B], Some(&[0xA0, 0x00])),
                    (&[0x04, 0x0C], Some(&[0xA0, 0x01, 0x0A, 0x00])),
                ],
                &[
                    &[0x04, 0x00],
                    &[0x04, 0x01],
                    &[0x04, 0x02],
                    &[0x04, 0x03],
                    &[0x04, 0x04],
                    &[0x04, 0x05],
                    &[0x04, 0x07],
                    &[0x04, 0x08],
                    &[0x04, 0x09],
                    &[0x04, 0x0B],
                    &[0x04, 0x0C],
                ],
                vec![
                    fault(0x99, Some(true), None),
                    fault(0x0A, Some(false), None),
                ],
            ),
            (
                Gm5,
                &[
                    (&[0x04, 0x00], Some(&[0xA0, 0x01])),
                    (&[0x04, 0x01], Some(&[0xA0, 0x01, 0x21, 0x84, 0x05])),
                ],
                &[&[0x04, 0x00], &[0x04, 0x01]],
                vec![Ds2Fault {
                    code: 0x21,
                    with_kind: Some(0x2104),
                    present: Some(true),
                    seen: Some(5),
                }],
            ),
            (
                Hvac,
                &[
                    (&[0x04, 0x00], Some(&[0xA0, 0x01])),
                    (&[0x04, 0x01], Some(&[0xA0, 0x01, 0x12, 0x44, 0x02])),
                ],
                &[&[0x04, 0x00], &[0x04, 0x01]],
                vec![fault(0x1204, Some(true), None)],
            ),
            (
                Pam,
                &[
                    (
                        &[0x04, 0x01],
                        Some(&[
                            0xA0, 0x00, 0xFF, 0x00, 0xFF, 0xFF, 0x40, 0xFF, 0xFF, 0x00, 0xFF, 0xFF,
                            0x00, 0xFF, 0xFF, 0x00, 0xFF, 0xFF, 0x00, 0xFF, 0xFF, 0x00, 0xFF, 0xFF,
                            0x00, 0xFF, 0xFF, 0x00, 0xFF,
                        ]),
                    ),
                    (
                        &[0x04, 0x02],
                        Some(&[
                            0xA0, 0x00, 0xFF, 0x80, 0xFF, 0xFF, 0x00, 0xFF, 0xFF, 0x00, 0xFF, 0xFF,
                            0x00, 0xFF, 0xFF, 0x00, 0xFF, 0xFF, 0x00, 0xFF, 0xFF, 0x00, 0xFF, 0xFF,
                            0x00, 0xFF, 0xFF, 0x00, 0xFF,
                        ]),
                    ),
                ],
                &[&[0x04, 0x01], &[0x04, 0x02]],
                // The second place of the first block, the first of the
                // second: 2 and 10.
                vec![fault(2, Some(true), None), fault(10, Some(false), None)],
            ),
            (
                Rain,
                &[(&[0x04], Some(&[0xA0, 0x03]))],
                &[&[0x04]],
                vec![fault(3, None, None)],
            ),
            (
                Rcm,
                &[
                    (&[0x00], Some(&[0xA0, 0x42, 0x4E])),
                    (&[0x04, 0x00], Some(&[0xA0, 0x01])),
                    (&[0x04, 0x01], Some(&[0xA0, 0x01, 0x06, 0x83, 0x09])),
                    (&[0x9F], Some(&[0xA0])),
                ],
                &[&[0x00], &[0x04, 0x00], &[0x04, 0x01], &[0x9F]],
                vec![fault(0x0601, Some(true), Some(9))],
            ),
            (
                Sasm,
                &[
                    (&[0x04, 0x00], Some(&[0xA0, 0x00])),
                    (&[0x04, 0x01], Some(&[0xA0, 0x01, 0x10, 0xC0, 0x55])),
                ],
                // Asked for although the first answer counted none.
                &[&[0x04, 0x00], &[0x04, 0x01]],
                vec![fault(0x10, Some(false), None)],
            ),
            (
                Sclm,
                &[
                    (&[0x04, 0x00], Some(&[0xA0, 0x01])),
                    (&[0x04, 0x01], Some(&[0xA0, 0x01, 0x00, 0x22])),
                ],
                &[&[0x04, 0x00], &[0x04, 0x01]],
                // Zero is a code of this module.
                vec![fault(0x00, Some(true), Some(2))],
            ),
            (
                Vdm,
                &[(
                    &[0x04, 0x01],
                    Some(&[
                        0xA0, 0x02, 0x8B, 0x40, 0x01, 0x02, 0x03, 0x02, 0x00, 0x04, 0x05, 0x06,
                    ]),
                )],
                &[&[0x04, 0x01]],
                vec![
                    fault(0x8B, Some(true), None),
                    fault(0x02, Some(false), None),
                ],
            ),
        ];
        for (method, answers, expected_asks, expected) in cases {
            let (asked, read) = read(method, answers);
            assert_eq!(asked, expected_asks, "{method:?}: the requests");
            let read = read.unwrap_or_else(|error| panic!("{method:?}: {error}"));
            assert_eq!(read.faults, expected, "{method:?}: the faults");
            assert_eq!(read.missed, 0, "{method:?}");
        }
    }

    #[test]
    fn a_module_with_nothing_stored_is_asked_for_nothing_more() {
        for (method, asks) in [(Bpm, 1), (Dsm, 3), (Fbh, 1), (Flm, 1), (Sclm, 1)] {
            let (asked, read) = read(
                method,
                &[
                    (&[0x9E], Some(&[0xA0])),
                    (&[0x04, 0x00], Some(&[0xA0, 0x00])),
                    (&[0x9F], Some(&[0xA0])),
                ],
            );
            assert_eq!(asked.len(), asks, "{method:?}: {asked:02X?}");
            assert_eq!(read, Ok(Ds2FaultMemory::default()), "{method:?}");
        }
        let (_, rain) = read(Rain, &[(&[0x04], Some(&[0xA0, 0x00]))]);
        assert_eq!(rain, Ok(Ds2FaultMemory::default()));
    }

    /// The second block of a module that has more faults than one block
    /// holds, read from where the first ended.
    #[test]
    fn a_second_block_is_asked_for_only_where_the_count_needs_it() {
        let block = |from: u8, count: u8| {
            let mut data = vec![0xA0, count];
            for code in from..from + count {
                data.extend_from_slice(&[code, 0x20]);
            }
            data
        };
        for (method, held) in [(Bpm, 16u8), (Sclm, 10)] {
            let first = block(1, held);
            let second = block(1 + held, 2);
            let (asked, full) = read(
                method,
                &[
                    (&[0x04, 0x00], Some(&[0xA0, held])),
                    (&[0x04, 0x01], Some(&first)),
                ],
            );
            assert_eq!(asked.len(), 2, "{method:?}: a full block and no second");
            assert_eq!(full.unwrap().faults.len(), usize::from(held));
            let (asked, more) = read(
                method,
                &[
                    (&[0x04, 0x00], Some(&[0xA0, held + 2])),
                    (&[0x04, 0x01], Some(&first)),
                    (&[0x04, 0x02], Some(&second)),
                ],
            );
            assert_eq!(asked.len(), 3, "{method:?}");
            let codes: Vec<u16> = more.unwrap().faults.iter().map(|one| one.code).collect();
            assert_eq!(codes, (1..=u16::from(held) + 2).collect::<Vec<_>>());
        }
    }

    /// A refusal or silence in the middle ends the reading on most modules,
    /// and the mode a reading entered is left all the same.
    #[test]
    fn a_failure_ends_the_reading_and_the_mode_is_left() {
        let (asked, read) = read(
            Dsm,
            &[
                (&[0x9E], None),
                (&[0x04, 0x00], Some(&[0xA0, 0x02])),
                (&[0x04, 0x01], Some(&[0xB0])),
                (&[0x9F], None),
            ],
        );
        assert_eq!(asked.last().map(Vec::as_slice), Some([0x9F].as_slice()));
        assert_eq!(read, Err(Ds2Error::NotAccepted { status: 0xB0 }));
    }

    #[test]
    fn an_identification_not_given_leaves_no_mode_to_leave() {
        let (asked, read) = read(
            Rcm,
            &[(&[0x00], None), (&[0x04, 0x00], Some(&[0xA0, 0x00]))],
        );
        assert_eq!(asked, vec![vec![0x00], vec![0x04, 0x00]]);
        assert_eq!(read, Ok(Ds2FaultMemory::default()));
    }

    /// Three modules are asked for every fault by its number, and one the
    /// module does not give costs that fault alone.
    #[test]
    fn a_fault_not_given_is_counted_and_the_next_is_asked_for() {
        let (asked, read) = read(
            Hvac,
            &[
                (&[0x04, 0x00], Some(&[0xA0, 0x03])),
                (&[0x04, 0x01], Some(&[0xA0, 0x01, 0x12, 0x41, 0x02])),
                (&[0x04, 0x02], Some(&[0xFF])),
                (&[0x04, 0x03], Some(&[0xA0, 0x01, 0x13, 0x82, 0x02])),
            ],
        );
        assert_eq!(asked.len(), 4);
        let read = read.unwrap();
        assert_eq!(read.missed, 1);
        assert_eq!(
            read.faults,
            vec![
                fault(0x1201, Some(true), None),
                fault(0x1302, Some(false), None)
            ]
        );
        // A line that went dead is not asked a hundred times.
        let mut dead = FaultMemoryReading::new(NODE, Hvac);
        let mut count = vec![NODE, 5, 0xA0, 200];
        count.push(xor_checksum(&count));
        dead.heard(&count);
        let mut asked = 0;
        while dead.next_request().is_some() {
            dead.heard(&[]);
            asked += 1;
        }
        assert_eq!(asked, SILENCES_IN_A_ROW);
        assert_eq!(dead.finish(), Err(Ds2Error::EmptyReply));
    }

    /// Two blocks, each for itself: one lost leaves the other's places where
    /// they are.
    #[test]
    fn the_parking_aid_loses_a_block_and_keeps_the_other() {
        let mut second = vec![0xA0, 0x00];
        for place in 0..9 {
            second.extend_from_slice(&[0xFF, if place == 4 { 0x40 } else { 0x00 }, 0xFF]);
        }
        let (_, read) = read(
            Pam,
            &[(&[0x04, 0x01], None), (&[0x04, 0x02], Some(&second))],
        );
        assert_eq!(read.unwrap().faults, vec![fault(14, Some(true), None)]);
        let (_, neither) = super::tests::read(
            Pam,
            &[(&[0x04, 0x01], None), (&[0x04, 0x02], Some(&[0xB1]))],
        );
        assert_eq!(neither, Err(Ds2Error::NotAccepted { status: 0xB1 }));
    }

    /// A module that counts more records than it sends is read as far as it
    /// goes, and the rest is said to be missing.
    #[test]
    fn a_block_shorter_than_its_count_is_read_as_far_as_it_goes() {
        let (_, read) = read(
            Vdm,
            &[(
                &[0x04, 0x01],
                Some(&[0xA0, 0x03, 0x8B, 0x40, 0x01, 0x02, 0x03, 0x02, 0x00]),
            )],
        );
        let read = read.unwrap();
        assert_eq!(read.faults.len(), 1);
        assert_eq!(read.missed, 2);
    }

    #[test]
    fn a_method_is_found_by_its_name_and_by_no_other() {
        for method in FAULT_MEMORY_METHODS {
            assert_eq!(FaultMemoryMethod::named(method.name()), Some(method));
        }
        assert_eq!(FaultMemoryMethod::named(" hvac "), Some(Hvac));
        assert_eq!(FaultMemoryMethod::named("MFSW"), None);
    }
}
