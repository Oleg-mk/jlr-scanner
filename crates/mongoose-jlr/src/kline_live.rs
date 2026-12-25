//! Execution of a prepared K-line read on the MongoosePro JLR (`ADR-0029`,
//! slice B).
//!
//! The sibling of `uds_live` for the serial lines, and the same one-way
//! boundary: only a `PreparedKlineTransaction` from `kline-execution` can
//! reach the read, the line is opened for that transaction's own protocol,
//! pin, baud and framing, the request bytes go out once, whatever the line
//! carries back is returned undecoded, and the line is closed whatever
//! happens. Since `ADR-0036` a service operation - the clear of the fault
//! memory - reaches this code too, only as a `PreparedKlineService` and only
//! through its own function; the exchange on the line is the same.
//!
//! What the adapter has said about the words below, and what it has not, is
//! in `crate::kline` and in `docs/evidence/mongoose-probe-2026-09-12/`. The
//! resource, the pin and the fast init are confirmed on the bench; the
//! parity command and the inbound record are not, and the first module that
//! answers is what confirms them. The pins themselves are SDD's own
//! (`ADR-0029`, amendment of 2026-12-19).

use crate::busy::Busy;
use crate::device::{ExchangeTrace, MongooseDiagnosticError, MongooseJlrDevice};
use crate::kline::{self, LineParity};
use crate::passive::VehicleRouteId;
use crate::uds_live::UDS_PENDING_LIMIT;
use kline_execution::{
    Heard, KlineExchange, KlineRequest, Parity, PreparedKlineService, PreparedKlineTransaction,
    TransactionSafetyClass, DTC_CLEAR_SERVICE_CAPABILITY,
};
use std::time::{Duration, Instant};
use transport_api::ByteTransport;

/// How long a line is listened to after the last byte before it is called
/// quiet. Between the bytes of one answer there are milliseconds; a gap longer
/// than this, once the module has had its say, is the end of it.
pub const KLINE_QUIET_GAP: Duration = Duration::from_millis(120);
/// How long the answer may take after a module said "received, the answer
/// follows": ISO 14230-2's longest, anew after every such word, and thirty
/// seconds in all as on the CAN buses.
pub const KLINE_LATER_TIMEOUT: Duration = Duration::from_secs(5);

/// What a K-line read brought back: the bytes the line carried, echo and
/// all. A K-line echoes what the tester sends; stripping that echo is the
/// protocol's business, not the adapter's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MongooseKlineReadResult {
    pub route: VehicleRouteId,
    pub node_address: u8,
    pub request_payload: Vec<u8>,
    /// Everything the line carried, in order.
    pub raw_line_bytes: Vec<u8>,
    /// The same, request by request: one for a read that is one question,
    /// and as many as it took for a fault memory read block by block.
    pub exchanges: Vec<KlineExchange>,
    /// What the adapter did around the read (ADR-0042).
    pub trace: ExchangeTrace,
}

impl<T: ByteTransport> MongooseJlrDevice<T> {
    /// Executes one prepared read-only K-line request: open the line for its
    /// protocol, select the pin, set the framing, wake the bus as the bus
    /// says, send once, listen until the line is quiet, close.
    pub fn execute_prepared_kline_read(
        &mut self,
        transaction: &PreparedKlineTransaction,
        timeout: Duration,
    ) -> Result<MongooseKlineReadResult, MongooseDiagnosticError> {
        let route_id = validate_kline_transaction(transaction, TransactionSafetyClass::ReadOnly)?;
        self.kline_open_exchange_close(transaction, route_id, timeout)
    }

    /// Executes one prepared service operation on a serial line
    /// (`ADR-0036`): the clear of a module's fault memory. Only a
    /// `PreparedKlineService` reaches it. A serial protocol has no session
    /// to open: the exchange is the read's, with the request the protocol
    /// names for the clear.
    pub fn execute_prepared_kline_service(
        &mut self,
        service: &PreparedKlineService,
        timeout: Duration,
    ) -> Result<MongooseKlineReadResult, MongooseDiagnosticError> {
        let transaction = service.transaction();
        let route_id =
            validate_kline_transaction(transaction, TransactionSafetyClass::ServiceRoutine)?;
        self.kline_open_exchange_close(transaction, route_id, timeout)
    }

    fn kline_open_exchange_close(
        &mut self,
        transaction: &PreparedKlineTransaction,
        route_id: VehicleRouteId,
        timeout: Duration,
    ) -> Result<MongooseKlineReadResult, MongooseDiagnosticError> {
        let pin = kline::pin_for_route(route_id).ok_or(
            MongooseDiagnosticError::UnsupportedTransaction("a K-line read needs a K-line route"),
        )?;
        let resource = kline::resource_for_protocol(transaction.protocol_family()).ok_or(
            MongooseDiagnosticError::UnsupportedTransaction(
                "this protocol has no K-line resource on this adapter",
            ),
        )?;
        let parity = match transaction.framing().parity {
            Parity::None => LineParity::None,
            Parity::Odd => LineParity::Odd,
            Parity::Even => LineParity::Even,
        };

        self.open_kline_line(
            resource,
            transaction.bitrate_bps(),
            pin,
            parity,
            transaction.wakeup(),
            transaction.node_address(),
        )
        .map_err(MongooseDiagnosticError::CanConnection)?;
        let result = self.kline_exchange(transaction, route_id, timeout);
        // An answer that was received stands; a failed close is in the trace
        // and the channel is remembered (ADR-0042, decision 5).
        let _ = self.close_route();
        result.map(|mut result| {
            result.trace = self.exchange_trace().clone();
            result
        })
    }

    /// What the transaction asks, on the open line: its one request, or the
    /// conversation the module's faults are read by, each request decided by
    /// the answers before it. A question nobody answered is part of a
    /// conversation; the whole of it unanswered is silence.
    fn kline_exchange(
        &mut self,
        transaction: &PreparedKlineTransaction,
        route_id: VehicleRouteId,
        timeout: Duration,
    ) -> Result<MongooseKlineReadResult, MongooseDiagnosticError> {
        let mut exchanges = Vec::new();
        match transaction.fault_reading() {
            Some(mut reading) => {
                while let Some(request) = reading.next_request() {
                    let exchange = self.ask_the_module(transaction, &request, timeout)?;
                    reading.heard(&exchange.heard);
                    exchanges.push(exchange);
                }
            }
            None => {
                exchanges.push(self.ask_the_module(transaction, transaction.request(), timeout)?);
            }
        }
        let raw_line_bytes: Vec<u8> = exchanges
            .iter()
            .flat_map(|exchange| exchange.heard.iter().copied())
            .collect();
        if raw_line_bytes.is_empty() {
            return Err(MongooseDiagnosticError::Timeout);
        }
        Ok(MongooseKlineReadResult {
            route: route_id,
            node_address: transaction.node_address(),
            request_payload: transaction.encoded_payload().to_vec(),
            raw_line_bytes,
            exchanges,
            trace: self.exchange_trace().clone(),
        })
    }

    /// One question of the transaction. A read the module is too busy for is put
    /// again, and if it is silent then, its last word stands; a service
    /// operation goes out once.
    fn ask_the_module(
        &mut self,
        transaction: &PreparedKlineTransaction,
        request: &KlineRequest,
        timeout: Duration,
    ) -> Result<KlineExchange, MongooseDiagnosticError> {
        let reads = transaction.safety_class() == TransactionSafetyClass::ReadOnly;
        let mut busy = Busy::for_up_to(self.busy_limit);
        let mut exchange = self.ask_the_line(request, timeout)?;
        while reads && request.said_busy(&exchange.heard) && busy.once_more(self) {
            let again = self.ask_the_line(request, timeout)?;
            if request.heard_so_far(&again.heard) == Heard::NotYet {
                break;
            }
            exchange = again;
        }
        Ok(exchange)
    }

    /// One request, and whatever the line carries until the module has had its
    /// say and the line is quiet, or its time is up. The echo of the request is
    /// no answer: until 2026-12-25 a quiet gap behind it ended the listening,
    /// and an answer that came later was heard by nobody.
    fn ask_the_line(
        &mut self,
        request: &KlineRequest,
        timeout: Duration,
    ) -> Result<KlineExchange, MongooseDiagnosticError> {
        self.transmit_line_bytes(request.as_bytes())
            .map_err(MongooseDiagnosticError::RequestTransmission)?;

        // A serial line has no frame boundary the adapter reports. Where a
        // frame ends is the protocol's business, and it is asked.
        let started = Instant::now();
        let mut until = timeout;
        let mut heard = Vec::new();
        while let Some(remaining) = until.checked_sub(started.elapsed()) {
            let gap = KLINE_QUIET_GAP.min(remaining);
            let bytes = self
                .receive_line_bytes(gap)
                .map_err(MongooseDiagnosticError::ResponseReception)?;
            let quiet = bytes.is_none();
            heard.extend(bytes.unwrap_or_default());
            match request.heard_so_far(&heard) {
                Heard::Later if !quiet => {
                    let longest = timeout.max(UDS_PENDING_LIMIT);
                    until = (started.elapsed() + KLINE_LATER_TIMEOUT).min(longest);
                }
                Heard::Enough if quiet => break,
                _ => {}
            }
        }
        Ok(KlineExchange {
            request: request.as_bytes().to_vec(),
            heard,
        })
    }
}

/// The transaction must describe exactly what this backend can do: a K-line
/// request of the expected class - a read, or the one service operation of
/// `ADR-0036` - on one of the adapter's own K-line routes, with that route's
/// pin, a baud rate the line states and a wake-up the adapter can perform.
fn validate_kline_transaction(
    transaction: &PreparedKlineTransaction,
    expected_class: TransactionSafetyClass,
) -> Result<VehicleRouteId, MongooseDiagnosticError> {
    if transaction.safety_class() != expected_class {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "safety class is not the one this function executes",
        ));
    }
    if expected_class == TransactionSafetyClass::ServiceRoutine
        && transaction.capability_id() != DTC_CLEAR_SERVICE_CAPABILITY
    {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "capability is not the one K-line service operation",
        ));
    }
    let route_id: VehicleRouteId = transaction.backend_route().parse().map_err(|_| {
        MongooseDiagnosticError::UnsupportedTransaction("unknown adapter route for a K-line read")
    })?;
    let Some(pin) = kline::pin_for_route(route_id) else {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "a K-line read must be on a K-line route",
        ));
    };
    if transaction.physical_pins() != [pin] {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "the plan's connector pin is not the route's own",
        ));
    }
    if kline::resource_for_protocol(transaction.protocol_family()).is_none() {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "this protocol is not one this product speaks on a K-line",
        ));
    }
    if transaction.bitrate_bps() == 0 {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "a K-line read needs the line's own baud rate",
        ));
    }
    if !kline::wakeup_is_supported(transaction.wakeup()) {
        return Err(MongooseDiagnosticError::UnsupportedTransaction(
            "the bus asks for a wake-up this adapter has not been shown to do",
        ));
    }
    Ok(route_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench::{share_bus, BenchTransport};
    use diagnostic_environment::{
        BackendRoute, DiagnosticEnvironmentResolution, PlanField, ValidationState,
    };
    use jlr_profiles::x250_2010_supercharged_ecm_environment;
    use kline_execution::{
        decode_response, decode_service_response, prepare_kline_service,
        prepare_read_only_kline_read, DecodeError, KlineReadOutcome, KlineServiceOutcome,
        KlineTarget, ReadOnlyKlineIntent, ServiceKlineIntent, SERIAL_NODE_ADDRESSING_MODE,
    };
    use std::collections::VecDeque;
    use transport_api::{BenchBus, BenchRoute, CanFrame};

    const NODE: u8 = 0x5B;
    const SECOND: Duration = Duration::from_secs(1);

    /// A serial line with one module on it. What it carries after a request is
    /// told in pieces: the first at once, each of the rest when the line is
    /// found quiet, and an empty one is a quiet gap.
    struct Line<F> {
        says: F,
        coming: VecDeque<Vec<u8>>,
    }

    impl<F: FnMut(&[u8]) -> Vec<Vec<u8>> + Send> BenchBus for Line<F> {
        fn on_frame(&mut self, _route: BenchRoute, _frame: &CanFrame) -> Vec<CanFrame> {
            Vec::new()
        }

        fn on_line_bytes(&mut self, _route: BenchRoute, bytes: &[u8]) -> Vec<u8> {
            self.coming = (self.says)(bytes).into();
            self.on_quiet_line(BenchRoute::KLine7)
        }

        fn on_quiet_line(&mut self, _route: BenchRoute) -> Vec<u8> {
            self.coming.pop_front().unwrap_or_default()
        }

        fn has_serial_modules(&self, _route: BenchRoute) -> bool {
            true
        }

        fn describe(&self) -> String {
            "one module on a serial line".into()
        }
    }

    fn line(
        says: impl FnMut(&[u8]) -> Vec<Vec<u8>> + Send + 'static,
    ) -> MongooseJlrDevice<BenchTransport> {
        let coming = VecDeque::new();
        MongooseJlrDevice::open(BenchTransport::new(share_bus(Box::new(Line {
            says,
            coming,
        }))))
    }

    /// The echo at once, so many quiet gaps, and then the rest.
    fn after(asked: &[u8], gaps: usize, rest: Vec<u8>) -> Vec<Vec<u8>> {
        [vec![asked.to_vec()], vec![Vec::new(); gaps], vec![rest]].concat()
    }

    /// The profile's plan put on pin 7: the fields a serial read needs.
    fn plan(protocol: &str, capability: &str, wakeup: &str) -> DiagnosticEnvironmentResolution {
        let DiagnosticEnvironmentResolution::Resolved(mut plan) =
            x250_2010_supercharged_ecm_environment()
        else {
            unreachable!("the profile is resolved");
        };
        let said = |value: &str| {
            Some(PlanField {
                value: value.to_string(),
                evidence: Vec::new(),
                validation_state: ValidationState::SourceBacked,
            })
        };
        plan.protocol_family.value = protocol.into();
        plan.addressing_mode.value = SERIAL_NODE_ADDRESSING_MODE.into();
        plan.can_id_format = None;
        plan.physical_route.value.pins = vec![7];
        plan.backend_route.value = BackendRoute {
            route_id: "k-line-7".into(),
            ..plan.backend_route.value.clone()
        };
        plan.bitrate_bps.value = 9_600;
        plan.physical_request_id.value = NODE.into();
        plan.physical_response_id.value = NODE.into();
        plan.serial_framing = said("data_bits=8;parity=even;stop_bits=1");
        plan.serial_wakeup = said(wakeup);
        plan.read_only_capability.value.id = capability.into();
        DiagnosticEnvironmentResolution::Resolved(plan)
    }

    fn kwp_plan() -> DiagnosticEnvironmentResolution {
        plan(
            kwp2000::PROTOCOL_FAMILY,
            kwp2000::READ_FAULT_BLOCKS_CAPABILITY,
            "kw2000_fast",
        )
    }

    fn target() -> KlineTarget {
        KlineTarget::family(jlr_profiles::ECU_FAMILY).unwrap()
    }

    /// The faults of the rain sensor: one question and one byte.
    fn ds2_faults() -> PreparedKlineTransaction {
        let plan = plan(
            ds2::PROTOCOL_FAMILY,
            ds2::FAULT_MEMORY_CAPABILITY,
            "bmw_ds2",
        );
        let intent = ReadOnlyKlineIntent::Ds2FaultMemory {
            target: target(),
            method: ds2::FaultMemoryMethod::Rain,
        };
        prepare_read_only_kline_read(&plan, intent).unwrap()
    }

    /// The faults of a KWP2000 module: two questions, a block each.
    fn kwp_faults() -> PreparedKlineTransaction {
        let intent = ReadOnlyKlineIntent::KwpFaultBlocks { target: target() };
        prepare_read_only_kline_read(&kwp_plan(), intent).unwrap()
    }

    fn ds2_says(data: &[u8]) -> Vec<u8> {
        let mut frame = vec![NODE, data.len() as u8 + 3];
        frame.extend_from_slice(data);
        frame.push(ds2::xor_checksum(&frame));
        frame
    }

    fn kwp_says(data: &[u8]) -> Vec<u8> {
        let mut message = vec![0x80 | data.len() as u8, kwp2000::TESTER_ADDRESS, NODE];
        message.extend_from_slice(data);
        message.push(kwp2000::sum_checksum(&message));
        message
    }

    /// The block that was asked for: the first bit of its first byte is set.
    fn kwp_block(asked: &[u8]) -> Vec<u8> {
        kwp_says(&[&[0x61, asked[4], 1][..], &[0; 11]].concat())
    }

    fn faults_read(
        device: &mut MongooseJlrDevice<BenchTransport>,
        transaction: &PreparedKlineTransaction,
    ) -> Result<usize, DecodeError> {
        let read = device
            .execute_prepared_kline_read(transaction, SECOND)
            .unwrap();
        match decode_response(transaction, &read.exchanges)? {
            KlineReadOutcome::Ds2FaultMemory { faults, .. } => Ok(faults.len()),
            KlineReadOutcome::KwpFaults(faults) => Ok(faults.len()),
            other => panic!("no faults: {other:?}"),
        }
    }

    /// The echo of the request comes at once and the answer when the module
    /// has it: a quiet line behind the echo, or in the middle of an answer, is
    /// not the end of it. A module that says nothing is given its time and no
    /// more.
    #[test]
    fn an_answer_that_comes_after_a_pause_is_heard() {
        let rain = ds2_faults();
        let mut later = line(|asked| after(asked, 3, ds2_says(&[0xA0, 7])));
        assert_eq!(faults_read(&mut later, &rain), Ok(1));
        let mut halves = line(|asked| {
            let answer = ds2_says(&[0xA0, 7]);
            after(&[asked, &answer[..2]].concat(), 2, answer[2..].to_vec())
        });
        assert_eq!(faults_read(&mut halves, &rain), Ok(1));
        let mut kwp = line(|asked| after(asked, 3, kwp_block(asked)));
        assert_eq!(faults_read(&mut kwp, &kwp_faults()), Ok(1));

        let mut silent = line(|asked| vec![asked.to_vec()]);
        let began = Instant::now();
        assert_eq!(faults_read(&mut silent, &rain), Err(DecodeError::NoAnswer));
        let took = began.elapsed();
        assert!(took >= SECOND && took < 2 * SECOND, "{took:?}");
    }

    /// "Busy, repeat the request" is no refusal of a read: the question is put
    /// again, as SDD puts it on this line too. A clear goes out once.
    #[test]
    fn a_module_that_says_it_is_busy_is_asked_again() {
        let busy = |asked: &[u8]| after(asked, 0, kwp_says(&[0x7F, asked[3], 0x21]));
        let mut left = 2;
        let mut soon_free = line(move |asked| {
            if left > 0 {
                left -= 1;
                return busy(asked);
            }
            after(asked, 0, kwp_block(asked))
        });
        assert_eq!(faults_read(&mut soon_free, &kwp_faults()), Ok(1));

        let times = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let count = times.clone();
        let mut never_free = line(move |asked| {
            count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            busy(asked)
        });
        let intent = ServiceKlineIntent::KwpClearDiagnosticInformation { target: target() };
        let clear = prepare_kline_service(&kwp_plan(), intent).unwrap();
        never_free
            .execute_prepared_kline_service(&clear, SECOND)
            .unwrap();
        assert_eq!(times.load(std::sync::atomic::Ordering::Relaxed), 1);
    }

    /// ISO 14230-2: a module that is not ready says that its answer follows,
    /// and it is waited for past the time an answer has. Its word is no
    /// refusal, of a clear least of all: the module goes on and does it.
    #[test]
    fn a_module_that_says_wait_is_waited_for() {
        let wait = |asked: &[u8]| {
            let later = kwp_says(&[0x7F, asked[3], kwp2000::RESPONSE_PENDING]);
            [asked, &later].concat()
        };
        let mut slow = line(move |asked| after(&wait(asked), 10, kwp_block(asked)));
        assert_eq!(faults_read(&mut slow, &kwp_faults()), Ok(1));

        let intent = ServiceKlineIntent::KwpClearDiagnosticInformation { target: target() };
        let clear = prepare_kline_service(&kwp_plan(), intent).unwrap();
        let mut slow = line(move |asked| {
            let done = kwp_says(&[asked[3] | 0x40, asked[4], asked[5]]);
            after(&wait(asked), 10, done)
        });
        let read = slow.execute_prepared_kline_service(&clear, SECOND).unwrap();
        assert_eq!(
            decode_service_response(&clear, &read.raw_line_bytes),
            Ok(KlineServiceOutcome::KwpCleared)
        );
    }
}
