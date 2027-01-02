//! Generic UDS message correlation and a deliberately narrow request API:
//! the reads of stage 1, the session control and tester present that keep a
//! session, and - since ADR-0036 - the service operations its steps name:
//! clearing the diagnostic information (0x14) and controlling a routine
//! (0x31). Since ADR-0067 a read by address (0x23) is among the reads: a few
//! bytes of a module's memory, in the one form SDD asks for them in. Nothing
//! here writes an identifier or the memory, drives an output or touches
//! security; those constructors do not exist until their own step adds them.

use std::fmt;

mod dtc;
pub use dtc::{
    decode_dtc_by_status_mask, decode_dtc_records, snapshot_records, DtcRecord, DtcRecords,
    DtcStatusReport, Snapshot, SnapshotReading, SnapshotRecord, ALL_DTC_RECORDS,
    SUB_FUNCTION_REPORT_DTC_BY_STATUS_MASK, SUB_FUNCTION_REPORT_DTC_EXTENDED_DATA,
    SUB_FUNCTION_REPORT_DTC_SNAPSHOT,
};

pub const SID_DIAGNOSTIC_SESSION_CONTROL: u8 = 0x10;
/// ClearDiagnosticInformation: the first operation of stage 2 (ADR-0036).
pub const SID_CLEAR_DIAGNOSTIC_INFORMATION: u8 = 0x14;
pub const SID_READ_DTC_INFORMATION: u8 = 0x19;
pub const SID_READ_DATA_BY_IDENTIFIER: u8 = 0x22;
/// ReadMemoryByAddress (`ADR-0067`).
pub const SID_READ_MEMORY_BY_ADDRESS: u8 = 0x23;
/// How long the two numbers of such a read are, as ISO 14229-1 writes it: one
/// byte for the size and four for the address.
const ONE_BYTE_OF_SIZE_FOUR_OF_ADDRESS: u8 = 0x14;
pub const SID_TESTER_PRESENT: u8 = 0x3e;
/// `RoutineControl`: a routine a module runs on request (`ADR-0036`, step 2).
pub const SID_ROUTINE_CONTROL: u8 = 0x31;
/// The three sub-functions of `RoutineControl`, as ISO 14229-1 numbers them.
pub const ROUTINE_CONTROL_START: u8 = 0x01;
pub const ROUTINE_CONTROL_STOP: u8 = 0x02;
pub const ROUTINE_CONTROL_REQUEST_RESULTS: u8 = 0x03;
/// The default diagnostic session and the extended one, as ISO 14229 numbers them.
pub const DEFAULT_SESSION: u8 = 0x01;
pub const EXTENDED_DIAGNOSTIC_SESSION: u8 = 0x03;
/// The groupOfDTC that means every code the module holds.
pub const ALL_DTC_GROUPS: u32 = 0x00FF_FFFF;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UdsRequest {
    bytes: Vec<u8>,
}

impl UdsRequest {
    pub fn diagnostic_session_control(session: u8) -> Self {
        Self {
            bytes: vec![SID_DIAGNOSTIC_SESSION_CONTROL, session],
        }
    }

    pub fn read_dtc_information(sub_function: u8, parameters: &[u8]) -> Self {
        let mut bytes = vec![SID_READ_DTC_INFORMATION, sub_function];
        bytes.extend_from_slice(parameters);
        Self { bytes }
    }

    pub fn read_data_by_identifier(identifier: u16) -> Self {
        Self {
            bytes: vec![
                SID_READ_DATA_BY_IDENTIFIER,
                (identifier >> 8) as u8,
                identifier as u8,
            ],
        }
    }

    /// Read so many bytes of a module's memory from this address on
    /// (`ADR-0067`): `0x23 0x14`, the address with its high byte first, the
    /// size. It reads and nothing more. Which address and how many bytes is
    /// the data's to say: only a place the library declares is ever asked for.
    pub fn read_memory_by_address(address: u32, size: u8) -> Self {
        let mut bytes = vec![SID_READ_MEMORY_BY_ADDRESS, ONE_BYTE_OF_SIZE_FOUR_OF_ADDRESS];
        bytes.extend(address.to_be_bytes());
        bytes.push(size);
        Self { bytes }
    }

    /// Clear the diagnostic information of one group of codes -
    /// [`ALL_DTC_GROUPS`] for every code. A service operation, class
    /// SERVICE_ROUTINE, sent only as a prepared service (ADR-0036).
    pub fn clear_diagnostic_information(group: u32) -> Self {
        let [_, high, middle, low] = group.to_be_bytes();
        Self {
            bytes: vec![SID_CLEAR_DIAGNOSTIC_INFORMATION, high, middle, low],
        }
    }

    /// Start, stop or ask the results of a routine the module declares
    /// (`ADR-0036`, step 2): `0x31`, the sub-function, the routine's
    /// identifier, and no option record - the data names none. A service
    /// operation, class SERVICE_ROUTINE, sent only as a prepared service.
    pub fn routine_control(sub_function: u8, routine: u16) -> Self {
        let [high, low] = routine.to_be_bytes();
        Self {
            bytes: vec![SID_ROUTINE_CONTROL, sub_function, high, low],
        }
    }

    /// Start a routine that takes the address of one node and nothing else
    /// (`ADR-0036`, amendment of 2026-12-17): `0x31 0x01`, the routine's
    /// identifier, the address with its high byte first. Class
    /// SERVICE_ROUTINE, sent only as a prepared operation.
    pub fn routine_start_for_node(routine: u16, node: u16) -> Self {
        let [high, low] = routine.to_be_bytes();
        let [node_high, node_low] = node.to_be_bytes();
        Self {
            bytes: vec![
                SID_ROUTINE_CONTROL,
                ROUTINE_CONTROL_START,
                high,
                low,
                node_high,
                node_low,
            ],
        }
    }

    /// Start a routine that takes one byte after its number (`ADR-0036`,
    /// amendment of 2026-12-19): `0x31 0x01`, the routine's identifier, the
    /// byte. SDD tells one function of a number from another by it - which
    /// part was changed, which counter starts again. The third routine
    /// constructor and the last: an option record of any other shape cannot
    /// be built. Class SERVICE_ROUTINE, sent only as a prepared operation.
    pub fn routine_start_with_option(routine: u16, option: u8) -> Self {
        let [high, low] = routine.to_be_bytes();
        Self {
            bytes: vec![
                SID_ROUTINE_CONTROL,
                ROUTINE_CONTROL_START,
                high,
                low,
                option,
            ],
        }
    }

    pub fn tester_present(suppress_positive_response: bool) -> Self {
        Self {
            bytes: vec![
                SID_TESTER_PRESENT,
                if suppress_positive_response {
                    0x80
                } else {
                    0x00
                },
            ],
        }
    }

    pub fn service_id(&self) -> u8 {
        self.bytes[0]
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NegativeResponseCode {
    GeneralReject,
    ServiceNotSupported,
    SubFunctionNotSupported,
    IncorrectMessageLengthOrInvalidFormat,
    /// `0x21`: busy, ask again.
    BusyRepeatRequest,
    ConditionsNotCorrect,
    /// `0x24`: a step out of order - a request for the results of a
    /// routine that keeps none, for one.
    RequestSequenceError,
    /// `0x25`: a gateway's word that the module behind it did not answer.
    NoResponseFromSubnetComponent,
    RequestOutOfRange,
    SecurityAccessDenied,
    InvalidKey,
    ExceededNumberOfAttempts,
    RequiredTimeDelayNotExpired,
    ResponsePending,
    SubFunctionNotSupportedInActiveSession,
    ServiceNotSupportedInActiveSession,
    Other(u8),
}

impl NegativeResponseCode {
    pub fn from_byte(value: u8) -> Self {
        match value {
            0x10 => Self::GeneralReject,
            0x11 => Self::ServiceNotSupported,
            0x12 => Self::SubFunctionNotSupported,
            0x13 => Self::IncorrectMessageLengthOrInvalidFormat,
            0x21 => Self::BusyRepeatRequest,
            0x22 => Self::ConditionsNotCorrect,
            0x24 => Self::RequestSequenceError,
            0x25 => Self::NoResponseFromSubnetComponent,
            0x31 => Self::RequestOutOfRange,
            0x33 => Self::SecurityAccessDenied,
            0x35 => Self::InvalidKey,
            0x36 => Self::ExceededNumberOfAttempts,
            0x37 => Self::RequiredTimeDelayNotExpired,
            0x78 => Self::ResponsePending,
            0x7E => Self::SubFunctionNotSupportedInActiveSession,
            0x7F => Self::ServiceNotSupportedInActiveSession,
            other => Self::Other(other),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PositiveResponse {
    pub service_id: u8,
    pub payload: Vec<u8>,
    pub raw: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NegativeResponse {
    pub request_service_id: u8,
    pub code: NegativeResponseCode,
    pub raw: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UdsResponse {
    Positive(PositiveResponse),
    Negative(NegativeResponse),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypedDiagnosticResult {
    DiagnosticSessionControl {
        session: u8,
        parameters: Vec<u8>,
    },
    ReadDtcInformation {
        sub_function: u8,
        data: Vec<u8>,
    },
    ReadDataByIdentifier {
        identifier: u16,
        data: Vec<u8>,
    },
    /// So many bytes as were asked for. The answer does not say from where.
    ReadMemoryByAddress {
        data: Vec<u8>,
    },
    TesterPresent {
        sub_function: u8,
        data: Vec<u8>,
    },
    /// The module cleared the group it was asked to clear.
    ClearDiagnosticInformation {
        group: u32,
    },
    /// The module answered a routine control: the sub-function and the
    /// routine echoed, then the routine status record as the module wrote
    /// it - bytes whose meaning the data does not give (`ADR-0036`, step 2).
    RoutineControl {
        sub_function: u8,
        routine: u16,
        status: Vec<u8>,
    },
    Negative(NegativeResponse),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UdsError {
    EmptyResponse,
    MalformedNegativeResponse,
    UnexpectedService { expected: u8, actual: u8 },
    MalformedPositiveResponse,
    CorrelationMismatch,
}

impl fmt::Display for UdsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyResponse => formatter.write_str("empty UDS response"),
            Self::MalformedNegativeResponse => {
                formatter.write_str("malformed UDS negative response")
            }
            Self::UnexpectedService { expected, actual } => write!(
                formatter,
                "unexpected UDS response service: expected {expected:#x}, got {actual:#x}"
            ),
            Self::MalformedPositiveResponse => {
                formatter.write_str("malformed UDS positive response")
            }
            Self::CorrelationMismatch => {
                formatter.write_str("UDS response does not correlate with request")
            }
        }
    }
}
impl std::error::Error for UdsError {}

pub fn parse_response(request: &UdsRequest, bytes: &[u8]) -> Result<UdsResponse, UdsError> {
    let response = parse_message(bytes)?;
    let expected = request.service_id().wrapping_add(0x40);
    match &response {
        UdsResponse::Negative(negative) if negative.request_service_id != request.service_id() => {
            Err(UdsError::CorrelationMismatch)
        }
        UdsResponse::Positive(positive) if positive.service_id != expected => {
            Err(UdsError::UnexpectedService {
                expected,
                actual: positive.service_id,
            })
        }
        _ => Ok(response),
    }
}

/// Parse any UDS response without creating an outbound request surface.
pub fn parse_message(bytes: &[u8]) -> Result<UdsResponse, UdsError> {
    let response_sid = *bytes.first().ok_or(UdsError::EmptyResponse)?;
    if response_sid == 0x7f {
        if bytes.len() < 3 {
            return Err(UdsError::MalformedNegativeResponse);
        }
        return Ok(UdsResponse::Negative(NegativeResponse {
            request_service_id: bytes[1],
            code: NegativeResponseCode::from_byte(bytes[2]),
            raw: bytes.to_vec(),
        }));
    }
    Ok(UdsResponse::Positive(PositiveResponse {
        service_id: response_sid,
        payload: bytes[1..].to_vec(),
        raw: bytes.to_vec(),
    }))
}

pub fn typed_result(
    request: &UdsRequest,
    response: UdsResponse,
) -> Result<TypedDiagnosticResult, UdsError> {
    let UdsResponse::Positive(positive) = response else {
        let UdsResponse::Negative(negative) = response else {
            unreachable!()
        };
        return Ok(TypedDiagnosticResult::Negative(negative));
    };
    match request.service_id() {
        SID_DIAGNOSTIC_SESSION_CONTROL => {
            let (&session, parameters) = positive
                .payload
                .split_first()
                .ok_or(UdsError::MalformedPositiveResponse)?;
            if session != request.as_bytes()[1] {
                return Err(UdsError::CorrelationMismatch);
            }
            Ok(TypedDiagnosticResult::DiagnosticSessionControl {
                session,
                parameters: parameters.to_vec(),
            })
        }
        SID_READ_DTC_INFORMATION => {
            let (&sub_function, data) = positive
                .payload
                .split_first()
                .ok_or(UdsError::MalformedPositiveResponse)?;
            if sub_function != request.as_bytes()[1] {
                return Err(UdsError::CorrelationMismatch);
            }
            Ok(TypedDiagnosticResult::ReadDtcInformation {
                sub_function,
                data: data.to_vec(),
            })
        }
        SID_READ_DATA_BY_IDENTIFIER => {
            if positive.payload.len() < 2 {
                return Err(UdsError::MalformedPositiveResponse);
            }
            let identifier = u16::from_be_bytes([positive.payload[0], positive.payload[1]]);
            let requested = u16::from_be_bytes([request.as_bytes()[1], request.as_bytes()[2]]);
            if identifier != requested {
                return Err(UdsError::CorrelationMismatch);
            }
            Ok(TypedDiagnosticResult::ReadDataByIdentifier {
                identifier,
                data: positive.payload[2..].to_vec(),
            })
        }
        SID_READ_MEMORY_BY_ADDRESS => {
            // ISO 14229-1: nothing but the bytes comes back. One more or less
            // than was asked for is an answer to something else.
            let size = request.as_bytes().last().copied().map(usize::from);
            if Some(positive.payload.len()) != size {
                return Err(UdsError::MalformedPositiveResponse);
            }
            Ok(TypedDiagnosticResult::ReadMemoryByAddress {
                data: positive.payload,
            })
        }
        SID_CLEAR_DIAGNOSTIC_INFORMATION => {
            // ISO 14229-1: the positive response to a clear carries nothing
            // but its own service identifier.
            if !positive.payload.is_empty() {
                return Err(UdsError::MalformedPositiveResponse);
            }
            let bytes = request.as_bytes();
            let group = u32::from_be_bytes([0, bytes[1], bytes[2], bytes[3]]);
            Ok(TypedDiagnosticResult::ClearDiagnosticInformation { group })
        }
        SID_ROUTINE_CONTROL => {
            // ISO 14229-1: the sub-function and the routine identifier come
            // back first, then whatever status record the module keeps.
            if positive.payload.len() < 3 {
                return Err(UdsError::MalformedPositiveResponse);
            }
            let sub_function = positive.payload[0];
            let routine = u16::from_be_bytes([positive.payload[1], positive.payload[2]]);
            let bytes = request.as_bytes();
            if sub_function != bytes[1] || routine != u16::from_be_bytes([bytes[2], bytes[3]]) {
                return Err(UdsError::CorrelationMismatch);
            }
            Ok(TypedDiagnosticResult::RoutineControl {
                sub_function,
                routine,
                status: positive.payload[3..].to_vec(),
            })
        }
        SID_TESTER_PRESENT => {
            let (&sub_function, data) = positive
                .payload
                .split_first()
                .ok_or(UdsError::MalformedPositiveResponse)?;
            if sub_function & 0x7f != request.as_bytes()[1] & 0x7f {
                return Err(UdsError::CorrelationMismatch);
            }
            Ok(TypedDiagnosticResult::TesterPresent {
                sub_function,
                data: data.to_vec(),
            })
        }
        _ => Err(UdsError::CorrelationMismatch),
    }
}

pub fn decode(request: &UdsRequest, bytes: &[u8]) -> Result<TypedDiagnosticResult, UdsError> {
    typed_result(request, parse_response(request, bytes)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_only_declared_safe_requests() {
        assert_eq!(
            UdsRequest::diagnostic_session_control(1).as_bytes(),
            &[0x10, 1]
        );
        assert_eq!(
            UdsRequest::read_dtc_information(2, &[0xff]).as_bytes(),
            &[0x19, 2, 0xff]
        );
        assert_eq!(
            UdsRequest::read_data_by_identifier(0x1234).as_bytes(),
            &[0x22, 0x12, 0x34]
        );
        assert_eq!(UdsRequest::tester_present(false).as_bytes(), &[0x3e, 0]);
        assert_eq!(
            UdsRequest::clear_diagnostic_information(ALL_DTC_GROUPS).as_bytes(),
            &[0x14, 0xff, 0xff, 0xff]
        );
    }

    /// ADR-0067: the form, the address with its high byte first, the size; and
    /// an answer of so many bytes and of no other number.
    #[test]
    fn a_read_by_address_asks_for_so_many_bytes_and_takes_no_other_number_of_them() {
        let request = UdsRequest::read_memory_by_address(0xA012_3456, 2);
        assert_eq!(
            request.as_bytes(),
            &[0x23, 0x14, 0xA0, 0x12, 0x34, 0x56, 0x02]
        );
        assert_eq!(
            decode(&request, &[0x63, 0xBE, 0xEF]).unwrap(),
            TypedDiagnosticResult::ReadMemoryByAddress {
                data: vec![0xBE, 0xEF]
            }
        );
        for other in [&[0x63, 0xBE][..], &[0x63, 0xBE, 0xEF, 0x00], &[0x63]] {
            assert_eq!(
                decode(&request, other),
                Err(UdsError::MalformedPositiveResponse)
            );
        }
        assert!(matches!(
            decode(&request, &[0x7F, 0x23, 0x31]).unwrap(),
            TypedDiagnosticResult::Negative(_)
        ));
        // The bytes of an ordinary read are not taken for it.
        assert!(decode(&request, &[0x62, 0xBE, 0xEF]).is_err());
    }

    /// ADR-0036, amendment of 2026-12-17: the address goes out high byte
    /// first, and the answer is matched by the routine, not by the address.
    #[test]
    fn a_routine_started_for_a_node_carries_its_address_and_nothing_else() {
        let request = UdsRequest::routine_start_for_node(0x1234, 0x0086);
        assert_eq!(request.as_bytes(), &[0x31, 0x01, 0x12, 0x34, 0x00, 0x86]);
        assert_eq!(
            decode(&request, &[0x71, 0x01, 0x12, 0x34, 0x00]).unwrap(),
            TypedDiagnosticResult::RoutineControl {
                sub_function: ROUTINE_CONTROL_START,
                routine: 0x1234,
                status: vec![0x00],
            }
        );
        assert_eq!(
            decode(&request, &[0x71, 0x01, 0x12, 0x35]),
            Err(UdsError::CorrelationMismatch)
        );
    }

    /// ADR-0036, amendment of 2026-12-19: one byte after the number, and the
    /// answer is matched by the routine, which is all the module repeats.
    #[test]
    fn a_routine_started_with_one_byte_carries_it_after_its_number() {
        let request = UdsRequest::routine_start_with_option(0x4026, 0x0B);
        assert_eq!(request.as_bytes(), &[0x31, 0x01, 0x40, 0x26, 0x0B]);
        assert_eq!(
            decode(&request, &[0x71, 0x01, 0x40, 0x26]).unwrap(),
            TypedDiagnosticResult::RoutineControl {
                sub_function: ROUTINE_CONTROL_START,
                routine: 0x4026,
                status: vec![],
            }
        );
    }

    /// ADR-0036: the clear answers with its bare service identifier, and a
    /// module that will not clear in this session says so by name.
    #[test]
    fn decodes_a_clear_and_its_refusals() {
        let request = UdsRequest::clear_diagnostic_information(ALL_DTC_GROUPS);
        assert_eq!(
            decode(&request, &[0x54]).unwrap(),
            TypedDiagnosticResult::ClearDiagnosticInformation {
                group: ALL_DTC_GROUPS
            }
        );
        assert_eq!(
            decode(&request, &[0x54, 0x00]),
            Err(UdsError::MalformedPositiveResponse)
        );
        let TypedDiagnosticResult::Negative(negative) =
            decode(&request, &[0x7f, 0x14, 0x7f]).unwrap()
        else {
            panic!("a negative response");
        };
        assert_eq!(
            negative.code,
            NegativeResponseCode::ServiceNotSupportedInActiveSession
        );
        assert_eq!(
            decode(&request, &[0x7f, 0x14, 0x22])
                .map(|result| matches!(result, TypedDiagnosticResult::Negative(n) if n.code == NegativeResponseCode::ConditionsNotCorrect)),
            Ok(true)
        );
    }

    #[test]
    fn decodes_positive_did_with_arbitrary_payload() {
        assert_eq!(
            decode(
                &UdsRequest::read_data_by_identifier(0x1234),
                &[0x62, 0x12, 0x34, 0xde, 0xad]
            )
            .unwrap(),
            TypedDiagnosticResult::ReadDataByIdentifier {
                identifier: 0x1234,
                data: vec![0xde, 0xad],
            }
        );
    }

    #[test]
    fn decodes_negative_response_and_nrc() {
        let result = decode(
            &UdsRequest::read_data_by_identifier(0x1234),
            &[0x7f, 0x22, 0x31],
        )
        .unwrap();
        assert!(matches!(
            result,
            TypedDiagnosticResult::Negative(NegativeResponse {
                code: NegativeResponseCode::RequestOutOfRange,
                ..
            })
        ));
    }

    #[test]
    fn rejects_uncorrelated_service_and_identifier() {
        let request = UdsRequest::read_data_by_identifier(0x1234);
        assert!(matches!(
            decode(&request, &[0x50, 1]),
            Err(UdsError::UnexpectedService { .. })
        ));
        assert_eq!(
            decode(&request, &[0x62, 0x99, 0x99]),
            Err(UdsError::CorrelationMismatch)
        );
        assert_eq!(
            decode(&request, &[0x7f, 0x19, 0x31]),
            Err(UdsError::CorrelationMismatch)
        );
    }

    #[test]
    fn generic_parser_preserves_unknown_positive_payload() {
        assert_eq!(
            parse_message(&[0x6a, 1, 2, 3]).unwrap(),
            UdsResponse::Positive(PositiveResponse {
                service_id: 0x6a,
                payload: vec![1, 2, 3],
                raw: vec![0x6a, 1, 2, 3],
            })
        );
    }
}
