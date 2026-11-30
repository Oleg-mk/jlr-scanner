use crate::status::status_words;
use std::fmt;
use transport_api::TransportError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolError {
    ActiveRoute,
    NoOpenRoute,
    RouteAlreadyOpen,
    PassiveRouteUnavailable {
        route: &'static str,
        reason: &'static str,
    },
    UnexpectedCommand {
        expected: u16,
        actual: u16,
    },
    DeviceStatus {
        operation: &'static str,
        status: u32,
        /// The firmware's own words after the status, when it gave any.
        message: String,
    },
    InvalidChannel(u16),
    /// The firmware refused the pass entry a CAN channel gets before it
    /// listens (ADR-0043, decision 4). Without it nothing can be heard on the
    /// channel, so the open fails in the firmware's own words.
    ReceiveFilterRefused {
        /// `11-bit` or `29-bit`.
        format: &'static str,
        status: u32,
        message: String,
    },
    /// The adapter acknowledged the jump from its bootloader but its
    /// firmware never answered board-info within the start timeout.
    FirmwareNotStarted,
    /// The adapter stopped answering commands: a close timed out and so did
    /// the close of the channel it left open (ADR-0043, amendment of
    /// 2026-11-30, decision 12a). One more command is not the recovery; the
    /// transport is to be reopened and the board asked again.
    AdapterUnresponsive {
        step: &'static str,
    },
    /// The adapter refused an open as already open, or an entry for want of
    /// buffers, and closing both CAN channels did not free it (ADR-0043,
    /// amendment of 2026-11-30, decisions 12b and 12c).
    AdapterStuck {
        status: u32,
        message: String,
    },
    RouteMismatch {
        expected: u16,
        actual: u16,
    },
    InvalidCanDataSize(u16),
    InvalidCanId {
        arbitration_id: u32,
        extended: bool,
    },
    InvalidLength(u16),
    PayloadTooLarge(usize),
    PayloadTooShort(usize),
    InvalidVerifier {
        length: u16,
        expected: u16,
        actual: u16,
    },
    TruncatedFrame {
        expected: usize,
        actual: usize,
    },
    UnexpectedResponse {
        opcode: u8,
        flag: u8,
    },
    SequenceMismatch {
        expected: u16,
        actual: u16,
    },
    ZeroSequence,
    Transport(TransportError),
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ActiveRoute => {
                formatter.write_str("close the passive receive route before closing the transport")
            }
            Self::NoOpenRoute => formatter.write_str("no passive receive route is open"),
            Self::RouteAlreadyOpen => {
                formatter.write_str("a passive receive route is already open")
            }
            Self::PassiveRouteUnavailable { route, reason } => {
                write!(formatter, "route {route} is not passive-openable: {reason}")
            }
            Self::UnexpectedCommand { expected, actual } => write!(
                formatter,
                "unexpected Mongoose command {actual:#06X}; expected {expected:#06X}"
            ),
            Self::DeviceStatus {
                operation,
                status,
                message,
            } => {
                let status = status_words(*status);
                if message.is_empty() {
                    write!(formatter, "{operation} failed with device status {status}")
                } else {
                    write!(
                        formatter,
                        "{operation} failed with device status {status}: {message}"
                    )
                }
            }
            Self::AdapterUnresponsive { step } => {
                write!(
                    formatter,
                    "the adapter stopped answering while {step}; it has to be reconnected"
                )
            }
            Self::AdapterStuck { status, message } => {
                write!(
                    formatter,
                    "the adapter holds a channel it will not free (status {}{}{}); it has to be reconnected",
                    status_words(*status),
                    if message.is_empty() { "" } else { ": " },
                    message
                )
            }
            Self::ReceiveFilterRefused {
                format,
                status,
                message,
            } => {
                write!(
                    formatter,
                    "the adapter refused the receive filter ({format} pass entry, cTableAddEntry status {})",
                    status_words(*status)
                )?;
                if message.is_empty() {
                    Ok(())
                } else {
                    write!(formatter, ": {message}")
                }
            }
            Self::InvalidChannel(channel) => {
                write!(
                    formatter,
                    "invalid Mongoose channel identifier {channel:#06X}"
                )
            }
            Self::FirmwareNotStarted => formatter.write_str(
                "the adapter accepted the jump to its firmware but the firmware did not answer; unplug and replug the adapter, then try again",
            ),
            Self::RouteMismatch { expected, actual } => write!(
                formatter,
                "inbound route mismatch: expected {expected:#06X}, got {actual:#06X}"
            ),
            Self::InvalidCanDataSize(size) => {
                write!(
                    formatter,
                    "invalid inbound CAN data size {size}; expected 4..=12"
                )
            }
            Self::InvalidCanId {
                arbitration_id,
                extended,
            } => write!(
                formatter,
                "invalid {} CAN identifier {arbitration_id:#010X}",
                if *extended { "extended" } else { "standard" }
            ),
            Self::InvalidLength(length) => {
                write!(formatter, "invalid frame payload length {length}")
            }
            Self::PayloadTooLarge(length) => write!(formatter, "payload is too large: {length}"),
            Self::PayloadTooShort(length) => {
                write!(formatter, "command payload is too short: {length}")
            }
            Self::InvalidVerifier {
                length,
                expected,
                actual,
            } => write!(
                formatter,
                "invalid verifier for length {length}: expected {expected:#06X}, got {actual:#06X}"
            ),
            Self::TruncatedFrame { expected, actual } => {
                write!(
                    formatter,
                    "truncated frame: expected {expected} bytes, got {actual}"
                )
            }
            Self::UnexpectedResponse { opcode, flag } => {
                write!(
                    formatter,
                    "unexpected response command {opcode:02X} {flag:02X}"
                )
            }
            Self::SequenceMismatch { expected, actual } => {
                write!(
                    formatter,
                    "response sequence mismatch: expected {expected}, got {actual}"
                )
            }
            Self::ZeroSequence => formatter.write_str("zero sequence is invalid"),
            Self::Transport(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for ProtocolError {}

impl From<TransportError> for ProtocolError {
    fn from(error: TransportError) -> Self {
        Self::Transport(error)
    }
}
