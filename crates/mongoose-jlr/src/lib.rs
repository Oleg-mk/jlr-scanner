//! Safe MongoosePro JLR identity and passive raw-CAN receive subset.

pub mod bench;
mod busy;
mod capture;
mod codec;
mod device;
mod error;
mod j1979_live;
/// The adapter's K-line words, and what the adapter has said of each
/// (ADR-0029).
pub mod kline;
mod kline_live;
mod memory;
mod passive;
mod series;
mod status;
mod sub_network;
mod uds_live;

pub use capture::{CapturedFrame, RouteCapture, CAPTURE_IDLE_TIMEOUT, CAPTURE_MAX_FRAMES};
pub use codec::{
    BoardInfoResponse, Frame, FrameDecoder, MongoosePacket, SequenceCounter,
    BOARD_INFO_RESPONSE_COMMAND, GET_BOARD_INFO_COMMAND, MAX_PAYLOAD_LENGTH,
};
pub use device::{
    ConnectorVoltage, ExchangeTrace, MongooseCalibrationIdentificationResult,
    MongooseDiagnosticError, MongooseJlrDevice, ReceiveFilterEntry, TransmitAcknowledgement,
    UnsolicitedFrame, TRANSMIT_ACK_TIMEOUT,
};
pub use error::ProtocolError;
pub use j1979_live::{MongooseJ1979ReadResult, J1979_PENDING_TIMEOUT};
pub use kline_live::{MongooseKlineReadResult, KLINE_QUIET_GAP};
pub use memory::{MemoryExchange, MongooseMemoryResult};
pub use passive::{
    list_vehicle_routes, CanIdFormat, NetworkType, OpenReceiveRoute, PassiveCapability,
    RawCanFrame, VehicleRoute, VehicleRouteId,
};
pub use status::{status_name, status_words};
pub use sub_network::{MongooseSubNetworkResult, SubNetworkExchange};
pub use uds_live::{MongooseUdsReadResult, MongooseUdsServiceResult, UDS_PENDING_TIMEOUT};
