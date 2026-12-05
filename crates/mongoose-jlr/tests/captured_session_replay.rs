//! A session a car answered, replayed.
//!
//! `fixtures/captured/` holds what a tester's vehicle answered on
//! 2026-12-03 to build 1.2.14 - one fault-code read, the clear of that
//! module's codes, the read after it, then the read of every module the
//! survey named - with what the adapter's trace counted around each
//! exchange. Here the same requests are prepared and sent again through the
//! whole adapter stack, over the bench transport, to a vehicle that answers
//! with the recorded bytes and stays silent where the car's module was
//! silent. Every exchange must come out as it did on the car: the request
//! sent, the answer received, the pending answers counted, the codes
//! decoded, and the trace's own counts - the receive entry, the
//! acknowledgement, the transmits, the indications, the frames delivered.
//!
//! What this is not: the adapter's bytes. A session report keeps the
//! modules' answers and a summary of the adapter, not the stream between
//! the two, so the adapter here is the bench's model of it. Where that model
//! and the car's trace disagree, this test is where it shows.

use diagnostic_environment::DiagnosticEnvironmentResolution;
use jlr_profiles::x250_2010_supercharged_ecm_environment;
use mongoose_jlr::bench::{share_bus, BenchTransport};
use mongoose_jlr::{MongooseDiagnosticError, MongooseJlrDevice};
use serde_json::Value;
use std::time::Duration;
use transport_api::{BenchBus, BenchRoute, CanFrame, CanId};
use uds_execution::{
    decode_response, prepare_read_only_transaction, prepare_service_transaction,
    DiagnosticTargetIdentity, DtcStatusMask, ReadOnlyUdsIntent, ServiceUdsIntent, UdsReadOutcome,
    READ_DTC_INFORMATION_CAPABILITY, UDS_PROTOCOL_FAMILY,
};

const SESSION: &str =
    include_str!("../../../fixtures/captured/l319_my10_fault_code_pass_and_clear_2026-12-03.json");

/// Long enough for the bench to answer, short enough that eleven silent
/// modules do not make the test slow.
const TIMEOUT: Duration = Duration::from_millis(150);

/// The transmit's acknowledgement on the car, every time: `eMsgQueued`.
const MSG_QUEUED: u32 = 0x100;
/// The indication that followed every transmit on the car: `iMsgTxDone`.
const MSG_TX_DONE: u32 = 0x106;

fn hex(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|byte| u8::from_str_radix(byte, 16).expect("a hex byte"))
        .collect()
}

fn id(text: &str) -> u32 {
    u32::from_str_radix(text.trim_start_matches("0x"), 16).expect("a hex identifier")
}

/// One exchange of the session, as the fixture holds it.
struct Recorded {
    order: u64,
    clear: bool,
    family: String,
    route: String,
    request_id: u32,
    response_id: u32,
    request: Vec<u8>,
    pending: u32,
    /// `None` where the car's module did not answer.
    response: Option<Vec<u8>>,
    /// The codes of the answer as `B1A85-96 0x28`, from the fixture.
    codes: Vec<String>,
    trace: Option<Value>,
}

fn recorded() -> Vec<Recorded> {
    let session: Value = serde_json::from_str(SESSION).expect("the fixture is JSON");
    assert_eq!(session["fixture_class"], "captured");
    session["exchanges"]
        .as_array()
        .expect("the exchanges")
        .iter()
        .map(|exchange| {
            let text = |key: &str| exchange[key].as_str().expect(key).to_string();
            Recorded {
                order: exchange["order"].as_u64().expect("order"),
                clear: exchange["kind"] == "clear_fault_codes",
                family: text("ecu_family"),
                route: text("route"),
                request_id: id(&text("request_id")),
                response_id: id(&text("response_id")),
                request: hex(&text("request")),
                pending: exchange["pending_responses"].as_u64().expect("pending") as u32,
                response: exchange["response"].as_str().map(hex),
                codes: exchange["fault_codes"]
                    .as_array()
                    .map(|codes| {
                        codes
                            .iter()
                            .map(|code| {
                                format!(
                                    "{}-{} {}",
                                    code["code"].as_str().unwrap(),
                                    code["failure_type"].as_str().unwrap(),
                                    code["status"].as_str().unwrap()
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                trace: exchange.get("adapter_trace").cloned(),
            }
        })
        .collect()
}

/// What the vehicle side keeps of one exchange.
struct Answer {
    route: String,
    request_id: u32,
    response_id: u32,
    request: Vec<u8>,
    pending: u32,
    response: Option<Vec<u8>>,
    given: bool,
}

/// The car, as recorded: a request it was sent is answered with the bytes
/// it answered then, in the order it answered them, and nothing else is
/// answered at all. The framing is written out here, not taken from the
/// crate under test.
struct RecordedVehicle {
    answers: Vec<Answer>,
    /// Consecutive frames waiting on the tester's flow control.
    held: Vec<(u32, Vec<u8>)>,
}

impl RecordedVehicle {
    fn frame(route: BenchRoute, response_id: u32, data: Vec<u8>) -> CanFrame {
        let mut data = data;
        data.resize(8, 0);
        CanFrame::new(
            0,
            route.as_str(),
            CanId::standard(response_id as u16).expect("an 11-bit identifier"),
            data,
        )
        .expect("a classic CAN frame")
    }
}

impl BenchBus for RecordedVehicle {
    fn on_frame(&mut self, route: BenchRoute, frame: &CanFrame) -> Vec<CanFrame> {
        let Some(&first) = frame.data.first() else {
            return Vec::new();
        };
        // The tester's flow control lets the held frames go.
        if first & 0xF0 == 0x30 {
            return self
                .held
                .drain(..)
                .map(|(response_id, data)| Self::frame(route, response_id, data))
                .collect();
        }
        // Every request of the session fits a single frame.
        let length = usize::from(first);
        if length == 0 || length > 7 || frame.data.len() <= length {
            return Vec::new();
        }
        let payload = &frame.data[1..=length];
        let Some(answer) = self.answers.iter_mut().find(|answer| {
            !answer.given
                && answer.route == route.as_str()
                && CanId::standard(answer.request_id as u16).ok() == Some(frame.id)
                && answer.request == payload
        }) else {
            return Vec::new();
        };
        let Some(response) = answer.response.clone() else {
            // A module that was silent on the car is silent however often
            // it is asked.
            return Vec::new();
        };
        answer.given = true;
        let response_id = answer.response_id;
        let service = answer.request[0];
        let mut frames: Vec<CanFrame> = (0..answer.pending)
            .map(|_| Self::frame(route, response_id, vec![0x03, 0x7F, service, 0x78]))
            .collect();
        if response.len() <= 7 {
            let mut data = vec![response.len() as u8];
            data.extend_from_slice(&response);
            frames.push(Self::frame(route, response_id, data));
        } else {
            let mut data = vec![0x10 | (response.len() >> 8) as u8, response.len() as u8];
            data.extend_from_slice(&response[..6]);
            frames.push(Self::frame(route, response_id, data));
            for (index, chunk) in response[6..].chunks(7).enumerate() {
                let mut data = vec![0x20 | ((index + 1) & 0x0F) as u8];
                data.extend_from_slice(chunk);
                self.held.push((response_id, data));
            }
        }
        frames
    }

    fn describe(&self) -> String {
        "a recorded session".into()
    }
}

/// A resolved plan for one module of the recording. The profile's plan is
/// only the carrier: the addresses and the route are the recording's own.
fn plan(exchange: &Recorded) -> DiagnosticEnvironmentResolution {
    let DiagnosticEnvironmentResolution::Resolved(mut plan) =
        x250_2010_supercharged_ecm_environment()
    else {
        unreachable!("the profile environment is RESOLVED");
    };
    plan.protocol_family.value = UDS_PROTOCOL_FAMILY.into();
    plan.addressing_mode.value = "normal".into();
    plan.read_only_capability.value.id = READ_DTC_INFORMATION_CAPABILITY.into();
    plan.backend_route.value.route_id = exchange.route.clone();
    // The medium-speed pair of the connector, as the recording names it.
    if exchange.route == "ms-can" {
        plan.physical_route.value.pins = vec![3, 11];
        plan.bitrate_bps.value = 125_000;
    }
    plan.physical_request_id.value = exchange.request_id;
    plan.physical_response_id.value = exchange.response_id;
    DiagnosticEnvironmentResolution::Resolved(plan)
}

fn target() -> DiagnosticTargetIdentity {
    DiagnosticTargetIdentity::family("jlr.x250.ecm").expect("the carrier's family")
}

/// The adapter's trace of the exchange just made, against the car's.
fn assert_trace_as_recorded(
    exchange: &Recorded,
    trace: &mongoose_jlr::ExchangeTrace,
    differences: &mut Vec<String>,
) {
    let Some(recorded) = &exchange.trace else {
        return;
    };
    let mut check = |what: &str, got: String, want: String| {
        if got != want {
            differences.push(format!(
                "exchange {} ({}): {what}: the car {want}, the replay {got}",
                exchange.order, exchange.family
            ));
        }
    };
    let count = |key: &str| recorded[key].as_u64().expect(key).to_string();
    check(
        "receive entry",
        trace.receive_filter_mode.unwrap_or("none").to_string(),
        recorded["receive_filter_mode"]
            .as_str()
            .unwrap()
            .to_string(),
    );
    check(
        "acknowledgement",
        trace
            .last_acknowledgement
            .as_ref()
            .map(|acknowledgement| format!("0x{:08X}", acknowledgement.status))
            .unwrap_or_default(),
        recorded["acknowledgement_status"]
            .as_str()
            .unwrap()
            .to_string(),
    );
    assert_eq!(
        id(recorded["acknowledgement_status"].as_str().unwrap()),
        MSG_QUEUED
    );
    check("transmits", trace.transmits.to_string(), count("transmits"));
    check(
        "indications",
        trace.indications.to_string(),
        count("indications"),
    );
    check(
        "indications that the transmit was done",
        trace
            .indications_by_status
            .get(&Some(MSG_TX_DONE))
            .copied()
            .unwrap_or(0)
            .to_string(),
        count("indications"),
    );
    check(
        "frames delivered",
        trace.inbound_frames.to_string(),
        count("inbound_frames"),
    );
    check(
        "stale frames",
        trace.stale_frames.to_string(),
        count("stale_frames"),
    );
    check(
        "dropped frames",
        trace.dropped_frames.to_string(),
        count("dropped_frames"),
    );
    check(
        "not sent again behind the pass-all pair",
        trace.narrow_fallback.is_some().to_string(),
        (!recorded["narrow_fallback"].is_null()).to_string(),
    );
    check(
        "recovery",
        trace.recovery.len().to_string(),
        recorded["recovery"].as_array().unwrap().len().to_string(),
    );
    check(
        "close",
        trace.close_error.is_some().to_string(),
        (!recorded["close_error"].is_null()).to_string(),
    );
}

#[test]
fn the_session_a_car_answered_comes_out_of_the_stack_as_it_did_on_the_car() {
    let session = recorded();
    assert_eq!(session.len(), 42, "one read, the clear, the read after, 39");
    let vehicle = RecordedVehicle {
        answers: session
            .iter()
            .map(|exchange| Answer {
                route: exchange.route.clone(),
                request_id: exchange.request_id,
                response_id: exchange.response_id,
                request: exchange.request.clone(),
                pending: exchange.pending,
                response: exchange.response.clone(),
                given: false,
            })
            .collect(),
        held: Vec::new(),
    };
    let mut device = MongooseJlrDevice::open(BenchTransport::new(share_bus(Box::new(vehicle))));
    let mut differences = Vec::new();
    let (mut answered, mut silent, mut codes_in_the_pass) = (0, 0, 0);

    for exchange in &session {
        let at = format!("exchange {} ({})", exchange.order, exchange.family);
        if exchange.clear {
            let service = prepare_service_transaction(
                &plan(exchange),
                ServiceUdsIntent::clear_diagnostic_information(target(), uds::ALL_DTC_GROUPS),
            )
            .expect("the clear is prepared from the read's plan");
            let result = device
                .execute_prepared_uds_service(&service, TIMEOUT)
                .unwrap_or_else(|error| panic!("{at}: the clear failed: {error:?}"));
            assert_eq!(result.request_payload, exchange.request, "{at}: request");
            assert_eq!(
                Some(&result.raw_diagnostic_response),
                exchange.response.as_ref(),
                "{at}: answer"
            );
            assert_eq!(result.responder, exchange.response_id, "{at}: responder");
            // The car's module cleared in the default session: one exchange.
            assert_eq!(result.session, 0x01, "{at}: session");
            assert_eq!(
                result.exchanges,
                vec![(exchange.request.clone(), exchange.response.clone().unwrap())],
                "{at}: exchanges"
            );
            continue;
        }

        let transaction = prepare_read_only_transaction(
            &plan(exchange),
            ReadOnlyUdsIntent::read_dtc_information(target(), DtcStatusMask::FailedOrStored),
            &[],
        )
        .expect("the read is prepared");
        // What the application sends today is what it sent to the car.
        assert_eq!(
            transaction.encoded_payload(),
            exchange.request.as_slice(),
            "{at}: request"
        );
        let result = device.execute_prepared_uds_read(&transaction, TIMEOUT);
        match (&result, &exchange.response) {
            (Ok(result), Some(response)) => {
                answered += 1;
                assert_eq!(&result.raw_diagnostic_response, response, "{at}: answer");
                assert_eq!(result.responder, exchange.response_id, "{at}: responder");
                assert_eq!(result.pending_responses, exchange.pending, "{at}: pending");
                let Some(UdsReadOutcome::DtcReport(report)) =
                    decode_response(&transaction, response).expect("the answer decodes")
                else {
                    panic!("{at}: the answer is not a fault-code report");
                };
                let codes: Vec<String> = report
                    .records
                    .iter()
                    .map(|record| {
                        format!(
                            "{} 0x{:02X}",
                            record.code_with_failure_type(),
                            record.status
                        )
                    })
                    .collect();
                assert_eq!(codes, exchange.codes, "{at}: codes");
                if exchange.order > 3 {
                    codes_in_the_pass += codes.len();
                }
            }
            (Err(MongooseDiagnosticError::Timeout), None) => silent += 1,
            (got, want) => panic!("{at}: the car answered {want:?}, the replay {got:?}"),
        }
        assert_trace_as_recorded(exchange, device.exchange_trace(), &mut differences);
    }

    // The day as the record of 2026-12-03 has it.
    assert_eq!((answered, silent), (30, 11));
    assert_eq!(codes_in_the_pass, 8);
    assert!(
        differences.is_empty(),
        "the bench's adapter and the car's differ:\n{}",
        differences.join("\n")
    );
}
