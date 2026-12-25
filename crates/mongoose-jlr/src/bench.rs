//! The bench adapter (ADR-0020): a `ByteTransport` that answers the
//! application with the MongoosePro JLR firmware's own frames — board-info
//! from the bootloader until the jump, resources 5 and 21 with their pins,
//! the outbound record answered and passed to a vehicle on a [`BenchBus`],
//! whose frames come back as inbound data. Everything above this transport,
//! in this crate and in the shell, runs unchanged and real; what is
//! synthetic is the vehicle, and only the vehicle.
//!
//! The frames are the ones the bench work of 2026-09-06 and 2026-09-08
//! recorded (`docs/evidence/F2_MONGOOSE_FIRMWARE_STATE_2026-09-06.md`),
//! refusals included, so the application cannot tell the bench from the
//! adapter by the bytes — only by what it says about itself.
//!
//! A channel hands the application its frames only once a pass entry is on
//! it (ADR-0043, decision 7): the reading of the third real-car session — the
//! firmware forwards nothing without one — made executable and labelled as
//! such, as ADR-0042 did with the indication. The entry is answered as the
//! bare adapter answered it on 2026-11-14.

use crate::codec::{encode_board_info_response, Frame, FrameDecoder, MongoosePacket};
use crate::passive::{
    self, VehicleRouteId, CAN1_RESOURCE_ROUTE, CAN2_RESOURCE_ROUTE, CAN_29BIT_ID, DEVICE_ROUTE,
};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use transport_api::{BenchBus, BenchRoute, ByteTransport, CanFrame, CanId, TransportError};

/// The vehicle on the bench, shared with whoever describes it (the shell's
/// session, which rebuilds it when the vehicle changes).
pub type SharedBenchBus = Arc<Mutex<Box<dyn BenchBus>>>;

/// Wrap a vehicle for sharing.
pub fn share_bus(bus: Box<dyn BenchBus>) -> SharedBenchBus {
    Arc::new(Mutex::new(bus))
}

/// What the real adapter's board-info body carries at bytes 8..28 in the
/// bootloader and in the firmware, as recorded; the tick at 4..8 is zero in
/// the bootloader and running in the firmware, which is how the application
/// tells them apart (ADR-0018).
const BOARD_INFO_BOOTLOADER_TAIL: [u8; 20] = [
    0x05, 0x02, 0x01, 0x01, 0xB4, 0xB0, 0x00, 0x00, 0xD8, 0x55, 0x00, 0x00, 0x00, 0x08, 0x01, 0x01,
    0x00, 0x10, 0x01, 0x01,
];
const BOARD_INFO_FIRMWARE_TAIL: [u8; 20] = [
    0x05, 0x01, 0x01, 0x01, 0xB4, 0xB0, 0x00, 0x00, 0xD8, 0x55, 0x00, 0x00, 0x00, 0x08, 0x01, 0x01,
    0x00, 0x10, 0x01, 0x01,
];
const BOARD_INFO_LENGTH: usize = 168;
/// Logical microseconds between two frames the bench emits.
const FRAME_STEP_US: u64 = 250;

struct Channel {
    route: BenchRoute,
    listen_only: bool,
    pins_selected: bool,
    /// The pass entries on the channel: (29-bit, mask, pattern).
    pass_entries: Vec<(bool, u32, u32)>,
    /// The fault of `BenchFaults::narrow_entries_pass_nothing`, copied at
    /// the open: a narrow entry on this channel passes no frame.
    narrow_dead: bool,
}

impl Channel {
    /// Whether a pass entry lets this frame through to the host: the
    /// entry's format, and the identifier under its mask matching the
    /// pattern under the same mask (a zero mask passes every identifier).
    fn passes(&self, frame: &CanFrame) -> bool {
        let extended = frame.id.is_extended();
        let id = frame.id.value();
        self.pass_entries
            .iter()
            .any(|&(entry_extended, mask, pattern)| {
                if self.narrow_dead && mask != 0 {
                    return false;
                }
                entry_extended == extended && id & mask == pattern & mask
            })
    }
}

/// `iMsgTxDone` in the firmware's own status table: the indication that
/// follows a transmit the bus has taken.
const TRANSMIT_DONE_STATUS: u32 = 0x106;

/// Faults the bench can be told to show, for the fallback and the recovery
/// of ADR-0043's amendment of 2026-11-30 to be run end to end: a firmware
/// that reads a narrow entry in another byte order and so passes nothing
/// behind it; closes it does not answer; opens it refuses as already open.
/// Each count is spent as the fault is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BenchFaults {
    pub narrow_entries_pass_nothing: bool,
    pub unanswered_closes: u32,
    pub opens_refused_in_use: u32,
    /// The link dies once this many channels were closed on it, as it does
    /// when the cable is moved to another car: from then on the system
    /// refuses every call on it. None for 0.
    pub link_dies_after_closes: u32,
}

/// The stand-in adapter. One per connection; the vehicle behind it is shared.
pub struct BenchTransport {
    bus: SharedBenchBus,
    decoder: FrameDecoder,
    outbox: VecDeque<u8>,
    in_bootloader: bool,
    channels: BTreeMap<u16, Channel>,
    read_timeout: Duration,
    clock_us: u64,
    /// The word an accepted entry's answer carries; the bench's means nothing,
    /// as the adapter's is not known to.
    entry_words: u32,
    closed: bool,
    link_dead: bool,
    faults: BenchFaults,
}

impl BenchTransport {
    /// A bench that powers up in the bootloader, like the adapter.
    pub fn new(bus: SharedBenchBus) -> Self {
        Self {
            bus,
            decoder: FrameDecoder::default(),
            outbox: VecDeque::new(),
            in_bootloader: true,
            channels: BTreeMap::new(),
            read_timeout: Duration::from_millis(100),
            clock_us: 0,
            entry_words: 0x0290,
            closed: false,
            link_dead: false,
            faults: BenchFaults::default(),
        }
    }

    /// The same bench, told to show these faults.
    pub fn with_faults(mut self, faults: BenchFaults) -> Self {
        self.faults = faults;
        self
    }

    /// The vehicle's one-line description, for the panel.
    pub fn describe_vehicle(&self) -> String {
        self.bus
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .describe()
    }

    fn tick(&mut self) -> u32 {
        self.clock_us += FRAME_STEP_US;
        u32::try_from(self.clock_us).unwrap_or(u32::MAX)
    }

    fn emit(&mut self, bytes: Vec<u8>) {
        self.outbox.extend(bytes);
    }

    fn board_info(&mut self, sequence: u16) {
        let mut body = vec![0_u8; BOARD_INFO_LENGTH];
        if self.in_bootloader {
            body[8..28].copy_from_slice(&BOARD_INFO_BOOTLOADER_TAIL);
        } else {
            let tick = self.tick();
            body[4..8].copy_from_slice(&tick.to_le_bytes());
            body[8..28].copy_from_slice(&BOARD_INFO_FIRMWARE_TAIL);
        }
        self.emit(encode_board_info_response(sequence, &body));
    }

    fn refuse(&mut self, route: u16, response: u16, sequence: u16, status: u32, text: &str) {
        let tick = self.tick();
        self.emit(passive::command_response_with_text(
            route, response, sequence, status, tick, text,
        ));
    }

    fn accept(&mut self, route: u16, response: u16, sequence: u16) {
        self.emit(passive::command_response(route, response, sequence, 0));
    }

    /// The acknowledgement of a transmit as the adapter has given it every
    /// time (ADR-0042, decision 7): status `0x100`, the recorded twelve-byte
    /// body, no words.
    fn acknowledge_transmit(&mut self, route: u16, sequence: u16) {
        let tick = self.tick();
        self.emit(passive::outbound_acknowledgement(route, sequence, tick));
    }

    /// The frame every transmit on a car has been followed by: `cIndication`
    /// carrying the transmit's sequence and the status `0x106`, iMsgTxDone -
    /// the transmit completed on the bus. Until 2026-12-05 the bench sent
    /// status zero, the hypothesis of ADR-0042 written before a car had
    /// answered; the replay of a captured session
    /// (`tests/captured_session_replay.rs`) showed the difference, and the
    /// bench now says what the adapter said, one indication per transmit.
    fn indicate_transmit(&mut self, route: u16, sequence: u16) {
        let tick = self.tick();
        self.emit(passive::indication(
            route,
            sequence,
            TRANSMIT_DONE_STATUS,
            tick,
        ));
    }

    fn handle(&mut self, frame: &Frame) {
        let Ok(packet) = MongoosePacket::from_frame(frame) else {
            return;
        };
        let command = packet.command();
        let sequence = packet.sequence();
        let route = packet.route_a();
        let body = packet.body().to_vec();
        let response = command | 0x8000;

        match command {
            crate::codec::GET_BOARD_INFO_COMMAND => self.board_info(sequence),
            passive::JUMP_TO_FIRMWARE => {
                self.in_bootloader = false;
                self.accept(DEVICE_ROUTE, passive::JUMP_TO_FIRMWARE_RESPONSE, sequence);
            }
            _ if self.in_bootloader => {
                self.refuse(
                    route,
                    response,
                    sequence,
                    1,
                    "Invalid or Unhandled command type",
                );
            }
            passive::OPEN_CHANNEL => self.open_channel(route, sequence, &body),
            passive::SET_PIN => self.set_pin(route, sequence, &body),
            // The two line commands (ADR-0029 slice B). The real firmware
            // takes the config word without validating it, and answers the
            // fast init when a module replies; the bench does the same.
            crate::kline::SET_CONFIG => {
                self.accept(route, crate::kline::SET_CONFIG_RESPONSE, sequence)
            }
            crate::kline::FAST_INIT => self.fast_init(route, sequence),
            passive::CLOSE_CHANNEL => {
                if self.faults.unanswered_closes > 0 {
                    // The choked adapter: the close goes unanswered and the
                    // channel stays open on the bench.
                    self.faults.unanswered_closes -= 1;
                    return;
                }
                self.channels.remove(&route);
                self.accept(route, passive::CLOSE_CHANNEL_RESPONSE, sequence);
                if self.faults.link_dies_after_closes > 0 {
                    self.faults.link_dies_after_closes -= 1;
                    self.link_dead = self.faults.link_dies_after_closes == 0;
                }
            }
            passive::OUTBOUND_DATA => self.outbound(route, sequence, &body),
            passive::TABLE_ADD_ENTRY => self.table_entry(route, sequence, &body),
            passive::GET_VALUE => self.get_value(route, sequence, &body),
            _ => self.refuse(
                route,
                response,
                sequence,
                1,
                "Invalid or Unhandled command type",
            ),
        }
    }

    fn open_channel(&mut self, route: u16, sequence: u16, body: &[u8]) {
        let bench_route = match route {
            CAN1_RESOURCE_ROUTE => BenchRoute::HsCan,
            CAN2_RESOURCE_ROUTE => BenchRoute::MsCan,
            crate::kline::ISO9141_RESOURCE_ROUTE | crate::kline::ISO14230_RESOURCE_ROUTE => {
                BenchRoute::KLine7
            }
            other => {
                let text = format!(
                    "cOpenChannel: Unsupported or Invalid Resource ID {}",
                    other >> 8
                );
                self.refuse(route, passive::OPEN_CHANNEL_RESPONSE, sequence, 3, &text);
                return;
            }
        };
        if self.faults.opens_refused_in_use > 0 {
            // The adapter that still holds the channel: the firmware's own
            // words from the tester's car, 2026-11-30.
            self.faults.opens_refused_in_use -= 1;
            self.refuse(
                route,
                passive::OPEN_CHANNEL_RESPONSE,
                sequence,
                0x0E,
                "Can2Open: SW_ISO15765 protocol already open",
            );
            return;
        }
        let flags = read_u32(body, 0).unwrap_or(0);
        self.channels.insert(
            route,
            Channel {
                route: bench_route,
                listen_only: flags & passive::DT_LISTEN_ONLY != 0,
                pins_selected: false,
                pass_entries: Vec::new(),
                narrow_dead: self.faults.narrow_entries_pass_nothing,
            },
        );
        self.accept(route, passive::OPEN_CHANNEL_RESPONSE, sequence);
    }

    fn set_pin(&mut self, route: u16, sequence: u16, body: &[u8]) {
        let pins = (read_u32(body, 4), read_u32(body, 8));
        let Some(channel) = self.channels.get_mut(&route) else {
            self.refuse(
                route,
                passive::SET_PIN_RESPONSE,
                sequence,
                2,
                "SetPins: channel is not open",
            );
            return;
        };
        // The resource names the protocol of a serial line and the pin names
        // the line: the adapter takes pin 7 or 8 on either resource, and so
        // does this (it has a third, pin 3, which no bus of SDD's uses).
        if channel.route.is_serial() {
            channel.route = match pins {
                (Some(8), Some(0)) => BenchRoute::KLine8,
                _ => BenchRoute::KLine7,
            };
        }
        let (expected, text) = match channel.route {
            BenchRoute::HsCan => (
                (Some(6), Some(14)),
                "SetPins: MongoosePro JLR board only supports CAN on pins 6 and 14",
            ),
            BenchRoute::MsCan => (
                (Some(3), Some(11)),
                "SetPins: MongoosePro JLR board only supports CAN2 on pin 3 and 11",
            ),
            // One wire, and the firmware's own words for a wrong one, read
            // off the adapter on 2026-09-12.
            BenchRoute::KLine7 => (
                (Some(7), Some(0)),
                "MongoosePro JLR board supports ISO9141 K line on pin 3, 7 or 8",
            ),
            BenchRoute::KLine8 => (
                (Some(8), Some(0)),
                "MongoosePro JLR board supports ISO9141 K line on pin 3, 7 or 8",
            ),
        };
        if pins != expected {
            self.refuse(route, passive::SET_PIN_RESPONSE, sequence, 0x206, text);
            return;
        }
        channel.pins_selected = true;
        self.accept(route, passive::SET_PIN_RESPONSE, sequence);
    }

    /// The wake-up ISO 14230 asks for. With a module on the line the real
    /// adapter answers it; with none it times out, in the firmware's own
    /// words.
    fn fast_init(&mut self, route: u16, sequence: u16) {
        let route_on_the_bench = self
            .channels
            .get(&route)
            .map(|channel| channel.route)
            .unwrap_or(BenchRoute::KLine7);
        let has_modules = self
            .bus
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .has_serial_modules(route_on_the_bench);
        if has_modules {
            self.accept(route, crate::kline::FAST_INIT_RESPONSE, sequence);
        } else {
            self.refuse(
                route,
                crate::kline::FAST_INIT_RESPONSE,
                sequence,
                0x208,
                "Fast Init: Timeout on response",
            );
        }
    }

    /// The filter table, as the firmware answered the bare adapter on
    /// 2026-11-14: a PASS entry — subtype 0, rule 1, a four-byte mask and
    /// pattern — accepted with status 0 and a word; the filter subtypes with
    /// another rule refused with the firmware's "FilterAdd: Invalid Filter
    /// type"; any other subtype with "CanTableAdd: Unsupported or Invalid
    /// table type". The bench takes the PASS entry alone, the only one this
    /// crate sends.
    /// The value read of ADR-0030 (amended 2026-11-15): the rail the vehicle
    /// on the bench reads, in millivolts, for value id 3; a refusal in the
    /// library's words for the value the vehicle does not give, and for any
    /// other value id.
    fn get_value(&mut self, route: u16, sequence: u16, body: &[u8]) {
        let value_id = passive::requested_value_id(body);
        let millivolts = self
            .bus
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .connector_millivolts();
        match (value_id, millivolts) {
            (Some(3), Some(millivolts)) if route == DEVICE_ROUTE => {
                let tick = self.tick();
                self.emit(passive::value_answer(sequence, tick, 3, millivolts));
            }
            _ => self.refuse(
                route,
                passive::GET_VALUE_RESPONSE,
                sequence,
                1,
                "Parameter not supported by this device",
            ),
        }
    }

    fn table_entry(&mut self, route: u16, sequence: u16, body: &[u8]) {
        if !self.channels.contains_key(&route) {
            // The bench's own words: the firmware's for this case are unknown.
            self.refuse(
                route,
                passive::TABLE_ADD_ENTRY_RESPONSE,
                sequence,
                2,
                "CanTableAdd: channel is not open",
            );
            return;
        }
        let subtype = read_u32(body, 0);
        if !matches!(subtype, Some(0 | 1)) {
            self.refuse(
                route,
                passive::TABLE_ADD_ENTRY_RESPONSE,
                sequence,
                0x200,
                "CanTableAdd: Unsupported or Invalid table type",
            );
            return;
        }
        let flags = body
            .get(4..6)
            .map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]));
        let (rule, length) = (body.get(6).copied(), body.get(7).copied());
        let pass = subtype == Some(0) && rule == Some(1) && length == Some(4) && body.len() == 16;
        let (Some(flags), true) = (flags, pass) else {
            self.refuse(
                route,
                passive::TABLE_ADD_ENTRY_RESPONSE,
                sequence,
                0x202,
                "FilterAdd: Invalid Filter type",
            );
            return;
        };
        let mask = u32::from_be_bytes([body[8], body[9], body[10], body[11]]);
        let pattern = u32::from_be_bytes([body[12], body[13], body[14], body[15]]);
        if let Some(channel) = self.channels.get_mut(&route) {
            channel
                .pass_entries
                .push((flags & 0x0100 != 0, mask, pattern));
        }
        self.entry_words += 1;
        let (tick, word) = (self.tick(), self.entry_words);
        self.emit(passive::table_entry_accepted(route, sequence, tick, word));
    }

    fn outbound(&mut self, route: u16, sequence: u16, body: &[u8]) {
        let Some(channel) = self.channels.get(&route) else {
            self.refuse(
                route,
                passive::OUTBOUND_DATA_RESPONSE,
                sequence,
                2,
                "cOutboundData: channel is not open",
            );
            return;
        };
        let bench_route = channel.route;
        let forward = !channel.listen_only && channel.pins_selected;
        // The acknowledgement first, as the adapter sends it; the application
        // keeps any frame that overtakes it for the read (ADR-0042).
        self.acknowledge_transmit(route, sequence);
        if !forward {
            return;
        }
        // Then the adapter's own word about the transmit, before whatever the
        // vehicle answers.
        self.indicate_transmit(route, sequence);
        // A serial line carries bytes, not frames: the record's data is the
        // whole of it and the vehicle answers in bytes (ADR-0029 slice B).
        if bench_route.is_serial() {
            let Some(bytes) = parse_outbound_line(body) else {
                return;
            };
            let answer = self
                .bus
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .on_line_bytes(bench_route, &bytes);
            if !answer.is_empty() {
                let tick = self.tick();
                self.emit(passive::inbound_line_bytes(route, 0, tick, &answer));
            }
            return;
        }
        let Some(frame) = parse_outbound(body, bench_route) else {
            return;
        };
        let answers = self
            .bus
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .on_frame(bench_route, &frame);
        for answer in answers {
            self.emit_inbound(route, &answer);
        }
    }

    /// A frame of the vehicle's, handed to the application only through a
    /// pass entry on the channel (ADR-0043, decision 7).
    fn emit_inbound(&mut self, route: u16, frame: &CanFrame) {
        let passes = self
            .channels
            .get(&route)
            .is_some_and(|channel| channel.passes(frame));
        if !passes {
            return;
        }
        let flags = if frame.id.is_extended() {
            CAN_29BIT_ID
        } else {
            0
        };
        let tick = self.tick();
        self.emit(passive::inbound_can_frame(
            route,
            flags,
            tick,
            frame.id.value(),
            &frame.data,
        ));
    }

    /// Broadcast frames the vehicle emits on its own on every open route, and
    /// what a serial line carries by itself.
    fn poll_broadcast(&mut self) {
        let open: Vec<(u16, BenchRoute)> = self
            .channels
            .iter()
            .map(|(word, channel)| (*word, channel.route))
            .collect();
        for (word, route) in open {
            if route.is_serial() {
                let bytes = self
                    .bus
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .on_quiet_line(route);
                if !bytes.is_empty() {
                    let tick = self.tick();
                    self.emit(passive::inbound_line_bytes(word, 0, tick, &bytes));
                }
                continue;
            }
            let frames = self
                .bus
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .tick(route);
            for frame in frames {
                self.emit_inbound(word, &frame);
            }
        }
    }
}

/// What Windows said of every call on the first tester's cable after it was
/// moved from one car to another, 2026-12-15.
fn dead_link() -> TransportError {
    TransportError::Io("The device does not recognize the command. (0x80070016)".to_owned())
}

impl ByteTransport for BenchTransport {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
        if self.closed {
            return Err(TransportError::Closed);
        }
        if self.link_dead {
            return Err(dead_link());
        }
        self.decoder.push(bytes);
        loop {
            match self.decoder.next_frame() {
                Ok(Some(frame)) => self.handle(&frame),
                Ok(None) => break,
                Err(_) => {
                    // A frame the codec cannot read is dropped, as a serial
                    // port would deliver garbage the firmware ignores.
                    self.decoder = FrameDecoder::default();
                    break;
                }
            }
        }
        Ok(())
    }

    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError> {
        if self.closed {
            return Err(TransportError::Closed);
        }
        // What the adapter said before the link went is still delivered.
        if self.link_dead && self.outbox.is_empty() {
            return Err(dead_link());
        }
        if self.outbox.is_empty() {
            self.poll_broadcast();
        }
        // A module that has said it is working on its answer is waited for, as
        // a car's is, for as long as the reader waits.
        let until = std::time::Instant::now() + self.read_timeout;
        while self.outbox.is_empty()
            && std::time::Instant::now() < until
            && self
                .bus
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .answer_is_coming()
        {
            std::thread::sleep(Duration::from_millis(20));
            self.poll_broadcast();
        }
        if self.outbox.is_empty() {
            // Nothing to say: wait as a silent port would, then time out.
            std::thread::sleep(self.read_timeout.min(Duration::from_millis(200)));
            return Err(TransportError::Timeout);
        }
        let count = buffer.len().min(self.outbox.len());
        for slot in buffer.iter_mut().take(count) {
            *slot = self.outbox.pop_front().unwrap_or(0);
        }
        Ok(count)
    }

    fn set_read_timeout(&mut self, timeout: Duration) -> Result<(), TransportError> {
        self.read_timeout = timeout;
        Ok(())
    }

    fn close(&mut self) -> Result<(), TransportError> {
        self.closed = true;
        self.channels.clear();
        Ok(())
    }
}

/// The application's outbound record: flags, a zero word, the data size
/// (4 + data), the identifier big-endian, the data.
fn parse_outbound(body: &[u8], route: BenchRoute) -> Option<CanFrame> {
    let flags = read_u32(body, 0)?;
    let size = read_u32(body, 8)? as usize;
    let id = u32::from_be_bytes([
        *body.get(12)?,
        *body.get(13)?,
        *body.get(14)?,
        *body.get(15)?,
    ]);
    let data_len = size.checked_sub(4)?;
    let data = body.get(16..16 + data_len)?.to_vec();
    let id = if flags & CAN_29BIT_ID != 0 {
        CanId::extended(id).ok()?
    } else {
        CanId::standard(u16::try_from(id).ok()?).ok()?
    };
    CanFrame::new(0, route.as_str(), id, data).ok()
}

/// The bytes of a serial outbound record: the same header as a CAN one,
/// and the data where the identifier would be (`ADR-0029` slice B).
fn parse_outbound_line(body: &[u8]) -> Option<Vec<u8>> {
    let size = read_u32(body, 8)? as usize;
    Some(body.get(12..12 + size)?.to_vec())
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes([
        *bytes.get(offset)?,
        *bytes.get(offset + 1)?,
        *bytes.get(offset + 2)?,
        *bytes.get(offset + 3)?,
    ]))
}

/// The route word the bench answers a vehicle route on; none for a route
/// the adapter has no word for yet (ADR-0029), which the bench then does not
/// answer either.
pub fn route_word(route: VehicleRouteId) -> Option<u16> {
    passive::resource_route(route)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::MongooseJlrDevice;
    use crate::passive::VehicleRouteId;
    use diagnostic_environment::{
        DiagnosticEnvironmentResolution, ReadableIdentifier, ValidationState,
    };
    use jlr_profiles::x250_2010_supercharged_ecm_environment;
    use uds_execution::{
        prepare_read_only_transaction, DiagnosticTargetIdentity, PreparedUdsTransaction,
        ReadOnlyUdsIntent, READ_DATA_BY_IDENTIFIER_CAPABILITY, UDS_PROTOCOL_FAMILY,
    };

    /// A vehicle of one module that answers ReadDataByIdentifier 0x1945 with
    /// a 12-byte value, through a first frame, and echoes nothing else.
    struct OneModule {
        seen: Vec<CanFrame>,
        pending: Vec<Vec<u8>>,
    }

    impl BenchBus for OneModule {
        fn on_frame(&mut self, route: BenchRoute, frame: &CanFrame) -> Vec<CanFrame> {
            self.seen.push(frame.clone());
            let id = CanId::standard(0x7E8).unwrap();
            let reply = |data: &[u8]| CanFrame::new(0, route.as_str(), id, data.to_vec()).unwrap();
            match frame.data.first() {
                Some(0x03) if frame.data[1..4] == [0x22, 0x19, 0x45] => {
                    let payload = [0x62, 0x19, 0x45, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
                    let mut frames = isotp::segment(&payload, Some(0)).unwrap();
                    let first = frames.remove(0);
                    self.pending = frames;
                    vec![reply(&first)]
                }
                Some(0x30) => self.pending.drain(..).map(|f| reply(&f)).collect(),
                _ => Vec::new(),
            }
        }

        fn describe(&self) -> String {
            "one module".into()
        }
    }

    fn did_transaction() -> PreparedUdsTransaction {
        let DiagnosticEnvironmentResolution::Resolved(mut plan) =
            x250_2010_supercharged_ecm_environment()
        else {
            unreachable!()
        };
        plan.protocol_family.value = UDS_PROTOCOL_FAMILY.into();
        plan.addressing_mode.value = "normal".into();
        plan.read_only_capability.value.id = READ_DATA_BY_IDENTIFIER_CAPABILITY.into();
        plan.backend_route.value.route_id = "hs-can".into();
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
                DiagnosticTargetIdentity::family("jlr.x250.ecm").unwrap(),
                0x1945,
            ),
            &[readable],
        )
        .unwrap()
    }

    fn bench() -> (SharedBenchBus, MongooseJlrDevice<BenchTransport>) {
        let bus = share_bus(Box::new(OneModule {
            seen: Vec::new(),
            pending: Vec::new(),
        }));
        let device = MongooseJlrDevice::open(BenchTransport::new(bus.clone()));
        (bus, device)
    }

    /// A vehicle whose rail is the one the test names, or whose firmware
    /// refuses the value.
    struct Rail(Option<u32>);

    impl BenchBus for Rail {
        fn on_frame(&mut self, _route: BenchRoute, _frame: &CanFrame) -> Vec<CanFrame> {
            Vec::new()
        }

        fn connector_millivolts(&self) -> Option<u32> {
            self.0
        }

        fn describe(&self) -> String {
            "a rail".into()
        }
    }

    /// A line that remembers on which of its two wires it was spoken to.
    struct TwoWires(std::sync::Arc<std::sync::Mutex<Vec<BenchRoute>>>);

    impl BenchBus for TwoWires {
        fn on_frame(&mut self, _route: BenchRoute, _frame: &CanFrame) -> Vec<CanFrame> {
            Vec::new()
        }

        fn on_line_bytes(&mut self, route: BenchRoute, bytes: &[u8]) -> Vec<u8> {
            self.0.lock().unwrap().push(route);
            bytes.to_vec()
        }

        fn describe(&self) -> String {
            "two wires".into()
        }
    }

    /// The adapter takes pin 7 or pin 8 for a serial line, whichever
    /// protocol's resource it was opened with, and refuses any other in its
    /// own words. The stand-in took pin 7 alone until 2026-12-19, so that a
    /// DS2 module on pin 8, where SDD asks it, could not be read on the bench.
    #[test]
    fn a_serial_line_is_the_one_its_pin_names() {
        let heard = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        for resource in [
            crate::kline::ISO9141_RESOURCE_ROUTE,
            crate::kline::ISO14230_RESOURCE_ROUTE,
        ] {
            for (pin, wire) in [(7, BenchRoute::KLine7), (8, BenchRoute::KLine8)] {
                let bus = share_bus(Box::new(TwoWires(heard.clone())));
                let mut device = MongooseJlrDevice::open(BenchTransport::new(bus));
                device
                    .open_kline_line(
                        resource,
                        9_600,
                        pin,
                        crate::kline::LineParity::Even,
                        crate::kline::WAKEUP_NONE,
                        0x5B,
                    )
                    .unwrap();
                device
                    .transmit_line_bytes(&[0x5B, 0x04, 0x04, 0x5B])
                    .unwrap();
                assert_eq!(heard.lock().unwrap().pop(), Some(wire), "pin {pin}");
            }
        }
        let bus = share_bus(Box::new(TwoWires(heard)));
        let mut device = MongooseJlrDevice::open(BenchTransport::new(bus));
        let refused = device
            .open_kline_line(
                crate::kline::ISO9141_RESOURCE_ROUTE,
                9_600,
                12,
                crate::kline::LineParity::Even,
                crate::kline::WAKEUP_NONE,
                0x5B,
            )
            .unwrap_err();
        assert!(
            refused.to_string().contains("on pin 3, 7 or 8"),
            "{refused}"
        );
    }

    /// ADR-0030, amended 2026-11-15: the voltage at the connector through the
    /// whole stack — the jump from the bootloader, the value read, the answer
    /// in millivolts — and the operation's trace left as it was.
    #[test]
    fn the_connector_voltage_is_read_between_operations_and_leaves_the_trace_alone() {
        let (_, mut device) = bench();
        // An empty bench is an adapter with nothing on its OBD side: zero.
        let reading = device.read_connector_voltage().unwrap();
        assert!(reading.measured());
        assert_eq!(reading.millivolts, Some(0));
        assert_eq!(reading.status_name, Some("eSuccess"));

        device
            .execute_prepared_uds_read(&did_transaction(), Duration::from_millis(500))
            .unwrap();
        let before = device.exchange_trace().clone();
        assert!(before.transmits > 0);
        device.read_connector_voltage().unwrap();
        assert_eq!(device.exchange_trace(), &before);

        let mut rail =
            MongooseJlrDevice::open(BenchTransport::new(share_bus(Box::new(Rail(Some(12_640))))));
        assert_eq!(
            rail.read_connector_voltage().unwrap().millivolts,
            Some(12_640)
        );
    }

    /// ADR-0030, amended 2026-12-19: an adapter that answers the last step of
    /// its scale has measured nothing; what it answered stays on the record,
    /// and the step before it is a voltage like any other.
    #[test]
    fn the_end_of_the_scale_is_an_answer_and_not_a_measurement() {
        let read = |millivolts: u32| {
            MongooseJlrDevice::open(BenchTransport::new(share_bus(Box::new(Rail(Some(
                millivolts,
            ))))))
            .read_connector_voltage()
            .unwrap()
        };
        let end = read(36_264);
        assert!(end.off_scale());
        assert!(!end.measured());
        assert_eq!(end.millivolts, Some(36_264));
        assert_eq!(end.status_name, Some("eSuccess"));

        let before_it = read(36_228);
        assert!(before_it.measured());
        assert!(!before_it.off_scale());
    }

    /// A refusal is said in the firmware's words, and no reading is made of
    /// it; a channel held open refuses the read before anything is sent.
    #[test]
    fn a_refused_value_and_an_open_channel_are_said_not_guessed() {
        let mut device =
            MongooseJlrDevice::open(BenchTransport::new(share_bus(Box::new(Rail(None)))));
        let refused = device.read_connector_voltage().unwrap();
        assert!(!refused.measured());
        assert_eq!(refused.status, 1);
        assert_eq!(refused.message, "Parameter not supported by this device");
        assert_eq!(refused.millivolts, None);

        let (_, mut device) = bench();
        device.open_receive_route(VehicleRouteId::HsCan).unwrap();
        assert!(matches!(
            device.read_connector_voltage(),
            Err(crate::ProtocolError::ActiveRoute)
        ));
        device.close_route().unwrap();
        assert!(device.read_connector_voltage().unwrap().measured());
    }

    #[test]
    fn the_bench_powers_up_in_the_bootloader_and_the_device_jumps_it_to_the_firmware() {
        let (_, mut device) = bench();
        assert!(device.get_board_info().unwrap().in_bootloader());
        // The route open does the jump, the resource open and the pins.
        let opened = device.open_receive_route(VehicleRouteId::MsCan).unwrap();
        assert_eq!(opened.device_channel_id, CAN2_RESOURCE_ROUTE);
        device.close_route().unwrap();
        assert!(!device.get_board_info().unwrap().in_bootloader());
    }

    /// ADR-0043, amendment of 2026-11-30, decision 11, end to end: a
    /// firmware that reads the narrow entry in another byte order passes
    /// nothing behind it, and the read is answered through the pass-all
    /// pair, with the reason on the record.
    #[test]
    fn a_firmware_that_passes_nothing_behind_a_narrow_entry_is_answered_through_the_fallback() {
        let bus = share_bus(Box::new(OneModule {
            seen: Vec::new(),
            pending: Vec::new(),
        }));
        let mut device =
            MongooseJlrDevice::open(BenchTransport::new(bus).with_faults(BenchFaults {
                narrow_entries_pass_nothing: true,
                ..BenchFaults::default()
            }));
        let result = device
            .execute_prepared_uds_read(&did_transaction(), Duration::from_millis(300))
            .unwrap();
        assert_eq!(result.raw_diagnostic_response[..3], [0x62, 0x19, 0x45]);
        assert_eq!(result.trace.receive_filter_mode, Some("everything"));
        assert!(
            result
                .trace
                .narrow_fallback
                .as_deref()
                .is_some_and(|why| why.starts_with("no answer behind the narrow entry")),
            "{:?}",
            result.trace
        );
        assert_eq!(
            result.trace.receive_filters.len(),
            passive::NARROW_ENTRY_COUNT + passive::PASS_ENTRY_FORMATS.len()
        );
    }

    /// Decision 12, end to end: a close the adapter does not answer, then
    /// the stale close unanswered too, is the unresponsive verdict for the
    /// service to reconnect on; an open refused as already open is freed
    /// and tried once more, and the read answers.
    #[test]
    fn the_choked_adapter_is_said_unresponsive_and_the_held_channel_is_freed() {
        let bus = share_bus(Box::new(OneModule {
            seen: Vec::new(),
            pending: Vec::new(),
        }));
        let mut device =
            MongooseJlrDevice::open(BenchTransport::new(bus).with_faults(BenchFaults {
                unanswered_closes: 2,
                ..BenchFaults::default()
            }));
        let first = device
            .execute_prepared_uds_read(&did_transaction(), Duration::from_millis(300))
            .unwrap();
        assert!(first.trace.close_error.is_some(), "{:?}", first.trace);
        let second =
            device.execute_prepared_uds_read(&did_transaction(), Duration::from_millis(300));
        assert!(
            matches!(
                second,
                Err(crate::MongooseDiagnosticError::CanConnection(
                    crate::ProtocolError::AdapterUnresponsive { .. }
                ))
            ),
            "{second:?}"
        );

        let bus = share_bus(Box::new(OneModule {
            seen: Vec::new(),
            pending: Vec::new(),
        }));
        let mut device =
            MongooseJlrDevice::open(BenchTransport::new(bus).with_faults(BenchFaults {
                opens_refused_in_use: 1,
                ..BenchFaults::default()
            }));
        let result = device
            .execute_prepared_uds_read(&did_transaction(), Duration::from_millis(300))
            .unwrap();
        assert_eq!(result.raw_diagnostic_response[..3], [0x62, 0x19, 0x45]);
        assert_eq!(
            result.trace.recovery.len(),
            3,
            "{:?}",
            result.trace.recovery
        );
        assert!(result.trace.recovery[0].contains("already open"));
    }

    #[test]
    fn a_listen_only_capture_hears_nothing_because_the_bench_invents_no_traffic() {
        let (_, mut device) = bench();
        let capture = device
            .capture_route(
                VehicleRouteId::HsCan,
                Duration::from_millis(60),
                Duration::from_millis(20),
                8,
            )
            .unwrap();
        assert!(capture.frames.is_empty());
        assert_eq!(capture.route.id, VehicleRouteId::HsCan);
    }

    #[test]
    fn a_prepared_read_goes_through_the_real_stack_and_the_vehicle_answers_in_frames() {
        let (bus, mut device) = bench();
        let result = device
            .execute_prepared_uds_read(&did_transaction(), Duration::from_millis(500))
            .unwrap();
        assert_eq!(
            result.raw_diagnostic_response,
            vec![0x62, 0x19, 0x45, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
        );
        assert_eq!(result.route, VehicleRouteId::HsCan);
        // The adapter's shape, end to end: two transmits (the request and the
        // flow control), each acknowledged with 0x100 and followed by an
        // indication, and the vehicle's three frames.
        assert_eq!(result.trace.transmits, 2);
        assert_eq!(
            result
                .trace
                .last_acknowledgement
                .as_ref()
                .map(|acknowledgement| acknowledgement.status),
            Some(passive::TRANSMIT_ACKNOWLEDGED_STATUS)
        );
        assert_eq!(result.trace.indications, 2);
        assert_eq!(result.trace.inbound_frames, 3);
        assert_eq!(result.trace.stale_frames, 0);
        // The narrow entry before it, accepted (ADR-0043, amendment of
        // 2026-11-30): the module's own identifier, and nothing else heard.
        assert_eq!(
            result.trace.receive_filters.len(),
            passive::NARROW_ENTRY_COUNT
        );
        assert_eq!(result.trace.receive_filter_mode, Some("narrow"));
        assert_eq!(result.trace.narrow_fallback, None);
        assert!(
            result.trace.receive_filters[0]
                .to_string()
                .contains("narrow 0x7E8"),
            "{}",
            result.trace.receive_filters[0]
        );
        assert!(result
            .trace
            .receive_filters
            .iter()
            .all(|entry| entry.accepted()));
        // The vehicle saw the padded request and the tester's flow control.
        let guard = bus.lock().unwrap();
        let _ = guard.describe();
        drop(guard);
    }

    /// A transmit the bench refuses — on a channel that is not open — carries
    /// the firmware's words, and the device turns those into a refusal.
    #[test]
    fn a_transmit_on_a_closed_channel_is_refused_in_words() {
        let bus = share_bus(Box::new(transport_api::EmptyBench));
        let mut transport = BenchTransport::new(bus);
        transport.in_bootloader = false;
        transport
            .write_all(&passive::outbound_data_request(
                1,
                CAN1_RESOURCE_ROUTE,
                0x7E0,
                false,
                &[0x02, 0x10, 0x01],
            ))
            .unwrap();
        let mut buffer = [0_u8; 256];
        let read = transport.read(&mut buffer).unwrap();
        let text = String::from_utf8_lossy(&buffer[..read]).to_string();
        assert!(text.contains("channel is not open"), "{text}");
    }

    /// Everything the bench has to say, as command words with their status
    /// words, once it has gone quiet.
    fn drain(transport: &mut BenchTransport) -> Vec<(u16, u32)> {
        transport
            .set_read_timeout(Duration::from_millis(1))
            .unwrap();
        let mut decoder = FrameDecoder::default();
        let mut buffer = [0_u8; 512];
        while let Ok(read) = transport.read(&mut buffer) {
            decoder.push(&buffer[..read]);
        }
        let mut words = Vec::new();
        while let Ok(Some(frame)) = decoder.next_frame() {
            let payload = frame.payload();
            words.push((
                passive::read_u16(payload, 4).unwrap(),
                passive::read_u32(payload, passive::COMMAND_HEADER_LENGTH).unwrap_or(0),
            ));
        }
        words
    }

    /// ADR-0043, decision 7: a channel without a pass entry hands the host
    /// nothing — the request acknowledged and completed, no frame of the
    /// vehicle's, as on the tester's car — and with the entry the same
    /// request draws the vehicle's answer.
    #[test]
    fn a_channel_hands_up_the_vehicles_frames_only_through_a_pass_entry() {
        let bus = share_bus(Box::new(OneModule {
            seen: Vec::new(),
            pending: Vec::new(),
        }));
        let mut transport = BenchTransport::new(bus);
        transport.in_bootloader = false;
        let route = passive::route_by_id(VehicleRouteId::HsCan);
        let request = [0x03, 0x22, 0x19, 0x45, 0, 0, 0, 0];
        for bytes in [
            passive::diagnostic_open_channel_request(1, CAN1_RESOURCE_ROUTE, 500_000),
            passive::set_pin_request(2, CAN1_RESOURCE_ROUTE, *route),
            passive::outbound_data_request(3, CAN1_RESOURCE_ROUTE, 0x7E0, false, &request),
        ] {
            transport.write_all(&bytes).unwrap();
        }
        let words = drain(&mut transport);
        assert!(
            words.contains(&(passive::INDICATION, TRANSMIT_DONE_STATUS)),
            "{words:?}"
        );
        assert!(
            !words
                .iter()
                .any(|(command, _)| *command == passive::INBOUND_DATA),
            "no frame without an entry: {words:?}"
        );

        transport
            .write_all(&passive::pass_everything_entry_request(
                4,
                CAN1_RESOURCE_ROUTE,
                passive::CanIdFormat::Standard,
            ))
            .unwrap();
        transport
            .write_all(&passive::outbound_data_request(
                5,
                CAN1_RESOURCE_ROUTE,
                0x7E0,
                false,
                &request,
            ))
            .unwrap();
        let words = drain(&mut transport);
        assert!(
            words.contains(&(passive::TABLE_ADD_ENTRY_RESPONSE, 0)),
            "{words:?}"
        );
        assert!(
            words
                .iter()
                .any(|(command, _)| *command == passive::INBOUND_DATA),
            "the vehicle's frame through the entry: {words:?}"
        );
    }

    /// The firmware's own refusals of a table entry, as the type sweep of
    /// 2026-11-14 recorded them: a filter subtype with a rule it does not
    /// take, and a table type it does not have.
    #[test]
    fn a_malformed_table_entry_draws_the_firmware_words() {
        let bus = share_bus(Box::new(transport_api::EmptyBench));
        let mut transport = BenchTransport::new(bus);
        transport.in_bootloader = false;
        transport
            .write_all(&passive::open_channel_request(
                1,
                CAN1_RESOURCE_ROUTE,
                500_000,
            ))
            .unwrap();
        let _ = drain(&mut transport);
        let mut buffer = [0_u8; 256];
        for (sequence, subtype, text) in [
            (2_u16, 0_u32, "FilterAdd: Invalid Filter type"),
            (3, 7, "CanTableAdd: Unsupported or Invalid table type"),
        ] {
            let mut body = subtype.to_le_bytes().to_vec();
            body.extend_from_slice(&[0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0]);
            transport
                .write_all(&passive::command(
                    CAN1_RESOURCE_ROUTE,
                    passive::TABLE_ADD_ENTRY,
                    sequence,
                    &body,
                ))
                .unwrap();
            let read = transport.read(&mut buffer).unwrap();
            let answer = String::from_utf8_lossy(&buffer[..read]).to_string();
            assert!(answer.contains(text), "{answer}");
        }
    }

    #[test]
    fn the_wrong_pins_draw_the_firmware_words_and_an_unknown_resource_its_number() {
        let bus = share_bus(Box::new(transport_api::EmptyBench));
        let mut transport = BenchTransport::new(bus);
        transport.in_bootloader = false;
        // Resource 9 does not exist.
        transport
            .write_all(&passive::open_channel_request(1, 0x0901, 125_000))
            .unwrap();
        let mut buffer = [0_u8; 256];
        let read = transport.read(&mut buffer).unwrap();
        let text = String::from_utf8_lossy(&buffer[..read]).to_string();
        assert!(text.contains("Invalid Resource ID 9"), "{text}");
        // Resource 5 with CAN2's pins.
        transport
            .write_all(&passive::open_channel_request(
                2,
                CAN1_RESOURCE_ROUTE,
                500_000,
            ))
            .unwrap();
        let read = transport.read(&mut buffer).unwrap();
        assert!(read > 0);
        let route = passive::route_by_id(VehicleRouteId::MsCan);
        transport
            .write_all(&passive::set_pin_request(3, CAN1_RESOURCE_ROUTE, *route))
            .unwrap();
        let read = transport.read(&mut buffer).unwrap();
        let text = String::from_utf8_lossy(&buffer[..read]).to_string();
        assert!(
            text.contains("only supports CAN on pins 6 and 14"),
            "{text}"
        );
    }
}
