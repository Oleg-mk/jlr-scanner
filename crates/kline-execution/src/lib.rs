//! Offline-only compilation of read-only K-line intent (`ADR-0029`, slice B).
//!
//! The sibling of `uds-execution` for the serial lines: the same one-way
//! boundary from an F6 resolved plan into a prepared transaction, for the two
//! protocols this product speaks on a K-line — BMW's **DS2** and ISO 14230
//! **KWP2000**. Only the four read-only intents of `ADR-0029` can be built.
//! There is no clear-fault service, no security access, no session control
//! beyond the link handshake KWP2000 requires, no routine, no write, and no
//! way to hand this crate arbitrary bytes.
//!
//! What it decides and what it leaves alone: this crate turns a plan into
//! bytes and reads bytes back. Which firmware resource opens the line, how a
//! pin is selected and how the line is woken are the adapter's business and
//! live in `mongoose-jlr`, each with what the adapter has said of it.

use diagnostic_environment::{
    DiagnosticEnvironmentResolution, PlanEvidenceTrace, ResolutionConflict, UnresolvedFact,
};
use std::collections::BTreeMap;
use std::fmt;

pub use kwp2000::Heard;

/// The addressing mode a K-line module carries (`ADR-0029`): the one-byte
/// node address is the whole of the addressing. The word is the knowledge
/// model's; a test asserts this literal agrees with it.
pub const SERIAL_NODE_ADDRESSING_MODE: &str = "iso9141_node";

/// SDD's own names for the two protocols this crate speaks.
pub const DS2_PROTOCOL_FAMILY: &str = ds2::PROTOCOL_FAMILY;
pub const KWP2000_PROTOCOL_FAMILY: &str = kwp2000::PROTOCOL_FAMILY;

/// Which module a transaction is for. A K-line target is a module family:
/// the corpus names no software build on these buses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KlineTarget {
    ecu_family: String,
}

impl KlineTarget {
    pub fn family(ecu_family: impl Into<String>) -> Result<Self, PreparationError> {
        let ecu_family = ecu_family.into();
        if ecu_family.trim().is_empty() {
            return Err(PreparationError::InvalidTarget("ecu_family"));
        }
        Ok(Self { ecu_family })
    }

    pub fn ecu_family(&self) -> &str {
        &self.ecu_family
    }
}

/// The four reads `ADR-0029` allows on a K-line. There is no fifth, and no
/// constructor takes a service number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadOnlyKlineIntent {
    /// DS2 `0x00`: what the module says it is.
    Ds2Identification { target: KlineTarget },
    /// DS2 `0x04`: the fault memory, by the method SDD reads this module's
    /// with - a conversation of one request or several, and no write in any.
    Ds2FaultMemory {
        target: KlineTarget,
        method: ds2::FaultMemoryMethod,
    },
    /// KWP2000 `0x1A`: one identification record, by SDD's own local
    /// identifier for it.
    KwpEcuIdentification { target: KlineTarget, option: u8 },
    /// KWP2000 `0x21`: the two blocks of data a module keeps its faults in,
    /// one bit to a fault - the way SDD reads the modules of this line.
    KwpFaultBlocks { target: KlineTarget },
}

impl ReadOnlyKlineIntent {
    pub fn target(&self) -> &KlineTarget {
        match self {
            Self::Ds2Identification { target }
            | Self::Ds2FaultMemory { target, .. }
            | Self::KwpEcuIdentification { target, .. }
            | Self::KwpFaultBlocks { target } => target,
        }
    }

    /// The protocol family this intent belongs to, as SDD names it.
    pub fn protocol_family(&self) -> &'static str {
        match self {
            Self::Ds2Identification { .. } | Self::Ds2FaultMemory { .. } => DS2_PROTOCOL_FAMILY,
            Self::KwpEcuIdentification { .. } | Self::KwpFaultBlocks { .. } => {
                KWP2000_PROTOCOL_FAMILY
            }
        }
    }

    /// The read-only capability the plan must carry for this intent.
    pub fn required_capability(&self) -> &'static str {
        match self {
            Self::Ds2Identification { .. } => ds2::ECU_IDENTIFICATION_CAPABILITY,
            Self::Ds2FaultMemory { .. } => ds2::FAULT_MEMORY_CAPABILITY,
            Self::KwpEcuIdentification { .. } => kwp2000::READ_ECU_IDENTIFICATION_CAPABILITY,
            Self::KwpFaultBlocks { .. } => kwp2000::READ_FAULT_BLOCKS_CAPABILITY,
        }
    }
}

/// The service operations of stage 2 over K-line (`ADR-0036`), each in its
/// protocol's own words: the clear of a module's fault memory. Prepared from
/// the same plan as a read, sent only as a [`PreparedKlineService`] after the
/// person's confirmation, and never mistaken for a read: the class says so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceKlineIntent {
    /// DS2 `0x05`: clear the fault memory.
    Ds2ClearFaultMemory { target: KlineTarget },
    /// KWP2000 `0x14`: clear the diagnostic information of every group.
    KwpClearDiagnosticInformation { target: KlineTarget },
}

impl ServiceKlineIntent {
    pub fn target(&self) -> &KlineTarget {
        match self {
            Self::Ds2ClearFaultMemory { target }
            | Self::KwpClearDiagnosticInformation { target } => target,
        }
    }

    /// The protocol family this intent belongs to, as SDD names it.
    pub fn protocol_family(&self) -> &'static str {
        match self {
            Self::Ds2ClearFaultMemory { .. } => DS2_PROTOCOL_FAMILY,
            Self::KwpClearDiagnosticInformation { .. } => KWP2000_PROTOCOL_FAMILY,
        }
    }

    /// The operation's name in the safety table and the report.
    pub fn operation(&self) -> &'static str {
        DTC_CLEAR_OPERATION
    }
}

/// The operation name `SAFETY_BOUNDARIES.md` and the report use for a clear.
pub const DTC_CLEAR_OPERATION: &str = "DTC_CLEAR";
/// The capability a prepared clear carries: this product's own name for the
/// service operation, not a claim the knowledge base makes about a module.
pub const DTC_CLEAR_SERVICE_CAPABILITY: &str = "kline.dtc_clear.service_routine";

/// How a serial line carries a byte, as the platform document states it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SerialFraming {
    pub data_bits: u8,
    pub parity: Parity,
    pub stop_bits: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parity {
    None,
    Even,
    Odd,
}

impl SerialFraming {
    /// Reads back the ingest's own text, `data_bits=8;parity=even;stop_bits=1`.
    /// Anything it does not state is refused rather than assumed.
    pub fn parse(text: &str) -> Result<Self, PreparationError> {
        let mut fields: BTreeMap<&str, &str> = BTreeMap::new();
        for part in text.split(';') {
            if let Some((key, value)) = part.split_once('=') {
                fields.insert(key.trim(), value.trim());
            }
        }
        let number = |key: &'static str| -> Result<u8, PreparationError> {
            fields
                .get(key)
                .and_then(|value| value.parse().ok())
                .ok_or(PreparationError::UnreadableFraming(key))
        };
        let parity = match fields.get("parity").copied() {
            Some("none") => Parity::None,
            Some("even") => Parity::Even,
            Some("odd") => Parity::Odd,
            _ => return Err(PreparationError::UnreadableFraming("parity")),
        };
        Ok(Self {
            data_bits: number("data_bits")?,
            parity,
            stop_bits: number("stop_bits")?,
        })
    }
}

/// The request bytes, and which protocol built them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KlineRequest {
    Ds2(ds2::Ds2Request),
    Kwp(kwp2000::KwpRequest),
}

impl KlineRequest {
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Ds2(request) => request.as_bytes(),
            Self::Kwp(request) => request.as_bytes(),
        }
    }

    /// How what the line has carried since this request stands to it. Where a
    /// frame ends, whose it is and whether it says "wait" is the protocol's
    /// business; how long the line is listened to hangs on it.
    pub fn heard_so_far(&self, line: &[u8]) -> Heard {
        match self {
            Self::Ds2(request) => match ds2::answer_to(line, request) {
                Err(
                    ds2::Ds2Error::EmptyReply
                    | ds2::Ds2Error::TooShort(_)
                    | ds2::Ds2Error::Incomplete { .. },
                ) => Heard::NotYet,
                _ => Heard::Enough,
            },
            Self::Kwp(request) => kwp2000::heard_so_far(line, request),
        }
    }

    /// Whether the module's say is that it is busy and wants the request again.
    /// KWP2000 has the word; SDD gives a DS2 module no time of that kind.
    pub fn said_busy(&self, line: &[u8]) -> bool {
        match self {
            Self::Ds2(_) => false,
            Self::Kwp(request) => kwp2000::said_busy(line, request),
        }
    }
}

/// The way a module on a serial line hands over its faults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FaultsWay {
    Ds2(ds2::FaultMemoryMethod),
    KwpBlocks,
}

/// The conversation a module's faults are read by, whichever the protocol:
/// what to ask next, and what was heard.
#[derive(Clone, Debug)]
pub enum FaultReading {
    Ds2(ds2::FaultMemoryReading),
    Kwp(kwp2000::FaultBlocksReading),
}

impl FaultReading {
    /// What to put on the line next; `None` once the reading is over.
    pub fn next_request(&self) -> Option<KlineRequest> {
        match self {
            Self::Ds2(reading) => reading.next_request().map(KlineRequest::Ds2),
            Self::Kwp(reading) => reading.next_request().map(KlineRequest::Kwp),
        }
    }

    /// What the line carried after [`Self::next_request`].
    pub fn heard(&mut self, line: &[u8]) {
        match self {
            Self::Ds2(reading) => reading.heard(line),
            Self::Kwp(reading) => reading.heard(line),
        }
    }

    fn finish(self, node_address: u8) -> Result<KlineReadOutcome, DecodeError> {
        match self {
            Self::Ds2(reading) => match reading.finish() {
                Ok(memory) => Ok(KlineReadOutcome::Ds2FaultMemory {
                    node_address,
                    faults: memory.faults,
                    missed: memory.missed,
                }),
                Err(ds2::Ds2Error::NotAccepted { status }) => {
                    Ok(KlineReadOutcome::Ds2NotAccepted {
                        node_address,
                        status,
                    })
                }
                Err(error) => Err(ds2_error(error)),
            },
            Self::Kwp(reading) => match reading.finish() {
                Ok(faults) => Ok(KlineReadOutcome::KwpFaults(faults)),
                Err(kwp2000::KwpError::Refused { code, .. }) => Ok(KlineReadOutcome::KwpNegative {
                    code,
                    text: kwp2000::response_code_text(code).to_string(),
                }),
                Err(error) => Err(kwp_error(error)),
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransactionSafetyClass {
    ReadOnly,
    /// A validated service procedure (`ADR-0036`): the clear of the codes.
    ServiceRoutine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProvenanceField {
    VehicleApplicability,
    EcuFamily,
    LogicalNetwork,
    PhysicalRoute,
    BackendRoute,
    Bitrate,
    ProtocolFamily,
    AddressingMode,
    SerialFraming,
    SerialWakeup,
    NodeAddress,
    Capability,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExecutionProvenance {
    traces: BTreeMap<ProvenanceField, Vec<PlanEvidenceTrace>>,
}

impl ExecutionProvenance {
    pub fn traces_for(&self, field: ProvenanceField) -> &[PlanEvidenceTrace] {
        self.traces.get(&field).map(Vec::as_slice).unwrap_or(&[])
    }
}

/// One read-only K-line request, compiled from a resolved plan. Every field
/// comes from the plan; nothing here can be built by hand from outside.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedKlineTransaction {
    safety_class: TransactionSafetyClass,
    target: KlineTarget,
    logical_network: String,
    physical_connector: String,
    physical_pins: Vec<u8>,
    backend_route: String,
    bitrate_bps: u32,
    protocol_family: String,
    framing: SerialFraming,
    wakeup: String,
    node_address: u8,
    capability_id: String,
    request: KlineRequest,
    /// The way this module hands over its fault memory, where that is what is
    /// read: the request above is then the first of the conversation.
    faults: Option<FaultsWay>,
    provenance: ExecutionProvenance,
}

impl PreparedKlineTransaction {
    pub fn safety_class(&self) -> TransactionSafetyClass {
        self.safety_class
    }

    pub fn target(&self) -> &KlineTarget {
        &self.target
    }

    pub fn logical_network(&self) -> &str {
        &self.logical_network
    }

    pub fn physical_connector(&self) -> &str {
        &self.physical_connector
    }

    pub fn physical_pins(&self) -> &[u8] {
        &self.physical_pins
    }

    pub fn backend_route(&self) -> &str {
        &self.backend_route
    }

    pub fn bitrate_bps(&self) -> u32 {
        self.bitrate_bps
    }

    pub fn protocol_family(&self) -> &str {
        &self.protocol_family
    }

    /// How the line carries a byte, as the document states it.
    pub fn framing(&self) -> SerialFraming {
        self.framing
    }

    /// SDD's own name for the wake-up this bus needs: `none`, `bmw_ds2`,
    /// `kw2000_fast`. What to do about it is the adapter's business.
    pub fn wakeup(&self) -> &str {
        &self.wakeup
    }

    /// The module's one-byte node address, which is the whole of the
    /// addressing on a serial line.
    pub fn node_address(&self) -> u8 {
        self.node_address
    }

    pub fn capability_id(&self) -> &str {
        &self.capability_id
    }

    pub fn request(&self) -> &KlineRequest {
        &self.request
    }

    /// The bytes to put on the line, framing and checksum included: the
    /// first of them, where the read is a conversation.
    pub fn encoded_payload(&self) -> &[u8] {
        self.request.as_bytes()
    }

    /// The conversation the module's faults are read by, from its beginning;
    /// `None` where the read is one request and its answer. The adapter asks
    /// it what to send next, and the decoder replays it over what was heard.
    pub fn fault_reading(&self) -> Option<FaultReading> {
        self.faults.map(|way| match way {
            FaultsWay::Ds2(method) => {
                FaultReading::Ds2(ds2::FaultMemoryReading::new(self.node_address, method))
            }
            FaultsWay::KwpBlocks => {
                FaultReading::Kwp(kwp2000::FaultBlocksReading::new(self.node_address))
            }
        })
    }

    pub fn provenance(&self) -> &ExecutionProvenance {
        &self.provenance
    }
}

/// One service operation over K-line, compiled from a resolved plan
/// (`ADR-0036`). It carries the same route a read does and a class that is
/// not read-only; the live path takes it through its own function, and the
/// read function refuses it by its class.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedKlineService {
    transaction: PreparedKlineTransaction,
    operation: &'static str,
}

impl PreparedKlineService {
    pub fn transaction(&self) -> &PreparedKlineTransaction {
        &self.transaction
    }

    pub fn operation(&self) -> &'static str {
        self.operation
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreparationError {
    EnvironmentIndeterminate(Vec<UnresolvedFact>),
    EnvironmentConflict(Vec<ResolutionConflict>),
    InvalidTarget(&'static str),
    TargetEcuMismatch {
        expected: String,
        actual: String,
    },
    UnsupportedProtocol(String),
    UnsupportedCapability(String),
    UnsupportedAddressingMode(String),
    InvalidRoute(&'static str),
    InvalidBitrate(u32),
    /// The plan carries a CAN identifier format: it is not a serial plan,
    /// and this crate will not guess which half of it to believe.
    UnexpectedCanIdFormat,
    /// A node address is one byte, and the request and the response side of
    /// a serial plan carry the same one.
    InvalidNodeAddress {
        value: u32,
    },
    NodeAddressMismatch {
        request: u32,
        response: u32,
    },
    /// The bus states no framing, or none this crate can read; a line is not
    /// opened on a guess.
    MissingFraming,
    UnreadableFraming(&'static str),
    MissingWakeup,
}

impl fmt::Display for PreparationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentIndeterminate(facts) => {
                write!(formatter, "environment indeterminate: {} fact(s) unresolved", facts.len())
            }
            Self::EnvironmentConflict(conflicts) => {
                write!(formatter, "environment conflict in {} field(s)", conflicts.len())
            }
            Self::InvalidTarget(field) => write!(formatter, "invalid target: {field}"),
            Self::TargetEcuMismatch { expected, actual } => write!(
                formatter,
                "the plan is for module family {actual}, the intent for {expected}"
            ),
            Self::UnsupportedProtocol(protocol) => write!(
                formatter,
                "protocol {protocol} is not a K-line protocol this product speaks"
            ),
            Self::UnsupportedCapability(capability) => {
                write!(formatter, "the plan carries capability {capability}, which is not the one this read needs")
            }
            Self::UnsupportedAddressingMode(mode) => write!(
                formatter,
                "addressing mode {mode} is not the serial node addressing a K-line read needs"
            ),
            Self::InvalidRoute(field) => write!(formatter, "the plan's route is incomplete: {field}"),
            Self::InvalidBitrate(value) => write!(formatter, "bit rate {value} is not a baud rate"),
            Self::UnexpectedCanIdFormat => write!(
                formatter,
                "the plan carries a CAN identifier format, so it is not a serial line plan"
            ),
            Self::InvalidNodeAddress { value } => {
                write!(formatter, "node address 0x{value:X} is not one byte")
            }
            Self::NodeAddressMismatch { request, response } => write!(
                formatter,
                "the plan's node address differs between request (0x{request:X}) and response (0x{response:X})"
            ),
            Self::MissingFraming => write!(
                formatter,
                "the bus states no byte framing, and a line is not opened on a guess"
            ),
            Self::UnreadableFraming(field) => {
                write!(formatter, "the bus's framing does not state {field}")
            }
            Self::MissingWakeup => write!(
                formatter,
                "the bus states no wake-up, and a line is not woken on a guess"
            ),
        }
    }
}

impl std::error::Error for PreparationError {}

/// Compile one read-only K-line intent against a RESOLVED plan.
pub fn prepare_read_only_kline_read(
    resolution: &DiagnosticEnvironmentResolution,
    intent: ReadOnlyKlineIntent,
) -> Result<PreparedKlineTransaction, PreparationError> {
    let route = compile_route(
        resolution,
        intent.target().clone(),
        intent.protocol_family(),
        Some(intent.required_capability()),
    )?;
    let node_address = route.node_address;
    let request = match &intent {
        ReadOnlyKlineIntent::Ds2Identification { .. } => {
            KlineRequest::Ds2(ds2::Ds2Request::ecu_identification(node_address))
        }
        ReadOnlyKlineIntent::Ds2FaultMemory { method, .. } => KlineRequest::Ds2(
            ds2::FaultMemoryReading::new(node_address, *method)
                .next_request()
                .unwrap_or_else(|| ds2::Ds2Request::fault_memory(node_address)),
        ),
        ReadOnlyKlineIntent::KwpEcuIdentification { option, .. } => KlineRequest::Kwp(
            kwp2000::KwpRequest::read_ecu_identification(node_address, *option),
        ),
        // The first of the two.
        ReadOnlyKlineIntent::KwpFaultBlocks { .. } => KlineRequest::Kwp(
            kwp2000::KwpRequest::read_fault_block(node_address, kwp2000::FaultBlock::First),
        ),
    };
    let capability_id = route.capability_id.clone();
    let mut transaction =
        route.into_transaction(TransactionSafetyClass::ReadOnly, capability_id, request);
    transaction.faults = match &intent {
        ReadOnlyKlineIntent::Ds2FaultMemory { method, .. } => Some(FaultsWay::Ds2(*method)),
        ReadOnlyKlineIntent::KwpFaultBlocks { .. } => Some(FaultsWay::KwpBlocks),
        _ => None,
    };
    Ok(transaction)
}

/// Compile one service operation against a RESOLVED plan (`ADR-0036`): the
/// same route a read takes, the request the protocol names for the clear,
/// and the class that keeps it out of the read path. The plan's read
/// capability is not what admits it - a clear is a standard service of each
/// protocol - but the plan must still be resolved, on a serial line, for
/// this module.
pub fn prepare_kline_service(
    resolution: &DiagnosticEnvironmentResolution,
    intent: ServiceKlineIntent,
) -> Result<PreparedKlineService, PreparationError> {
    let route = compile_route(
        resolution,
        intent.target().clone(),
        intent.protocol_family(),
        None,
    )?;
    let node_address = route.node_address;
    let request = match &intent {
        ServiceKlineIntent::Ds2ClearFaultMemory { .. } => {
            KlineRequest::Ds2(ds2::Ds2Request::clear_fault_memory(node_address))
        }
        ServiceKlineIntent::KwpClearDiagnosticInformation { .. } => {
            KlineRequest::Kwp(kwp2000::KwpRequest::clear_diagnostic_information(
                node_address,
                kwp2000::CLEAR_EVERY_GROUP,
            ))
        }
    };
    Ok(PreparedKlineService {
        transaction: route.into_transaction(
            TransactionSafetyClass::ServiceRoutine,
            DTC_CLEAR_SERVICE_CAPABILITY.to_string(),
            request,
        ),
        operation: intent.operation(),
    })
}

/// Everything a prepared K-line transaction takes from the plan, before the
/// request itself is chosen.
struct CompiledRoute {
    target: KlineTarget,
    logical_network: String,
    physical_connector: String,
    physical_pins: Vec<u8>,
    backend_route: String,
    bitrate_bps: u32,
    protocol_family: String,
    framing: SerialFraming,
    wakeup: String,
    node_address: u8,
    capability_id: String,
    provenance: ExecutionProvenance,
}

impl CompiledRoute {
    fn into_transaction(
        self,
        safety_class: TransactionSafetyClass,
        capability_id: String,
        request: KlineRequest,
    ) -> PreparedKlineTransaction {
        PreparedKlineTransaction {
            safety_class,
            target: self.target,
            logical_network: self.logical_network,
            physical_connector: self.physical_connector,
            physical_pins: self.physical_pins,
            backend_route: self.backend_route,
            bitrate_bps: self.bitrate_bps,
            protocol_family: self.protocol_family,
            framing: self.framing,
            wakeup: self.wakeup,
            node_address: self.node_address,
            capability_id,
            request,
            faults: None,
            provenance: self.provenance,
        }
    }
}

/// The plan checked and its route taken: resolved, for this module, on a
/// serial line in the named protocol, every mandatory field present, the
/// node address the same in both identifier fields. `required_capability`
/// is the read-only capability a read must find in the plan; a service
/// passes `None`, because the plan's read capability does not admit it and
/// nothing in the knowledge base claims a module accepts a clear.
fn compile_route(
    resolution: &DiagnosticEnvironmentResolution,
    target: KlineTarget,
    protocol_family: &str,
    required_capability: Option<&str>,
) -> Result<CompiledRoute, PreparationError> {
    let plan = match resolution {
        DiagnosticEnvironmentResolution::Resolved(plan) => plan,
        DiagnosticEnvironmentResolution::Indeterminate {
            unresolved_facts, ..
        } => {
            return Err(PreparationError::EnvironmentIndeterminate(
                unresolved_facts.clone(),
            ))
        }
        DiagnosticEnvironmentResolution::Conflict { conflicts, .. } => {
            return Err(PreparationError::EnvironmentConflict(conflicts.clone()))
        }
    };

    if target.ecu_family != plan.ecu_family.value {
        return Err(PreparationError::TargetEcuMismatch {
            expected: target.ecu_family,
            actual: plan.ecu_family.value.clone(),
        });
    }
    if plan.protocol_family.value != protocol_family {
        return Err(PreparationError::UnsupportedProtocol(
            plan.protocol_family.value.clone(),
        ));
    }
    if let Some(required) = required_capability {
        if plan.read_only_capability.value.id != required {
            return Err(PreparationError::UnsupportedCapability(
                plan.read_only_capability.value.id.clone(),
            ));
        }
    }
    if plan.addressing_mode.value != SERIAL_NODE_ADDRESSING_MODE {
        return Err(PreparationError::UnsupportedAddressingMode(
            plan.addressing_mode.value.clone(),
        ));
    }
    if plan.can_id_format.is_some() {
        return Err(PreparationError::UnexpectedCanIdFormat);
    }
    if plan.logical_network.value.trim().is_empty() {
        return Err(PreparationError::InvalidRoute("logical_network"));
    }
    if plan.physical_route.value.connector.trim().is_empty() {
        return Err(PreparationError::InvalidRoute("physical_connector"));
    }
    if plan.physical_route.value.pins.is_empty() {
        return Err(PreparationError::InvalidRoute("physical_pins"));
    }
    if plan.backend_route.value.route_id.trim().is_empty() {
        return Err(PreparationError::InvalidRoute("backend_route"));
    }
    if plan.bitrate_bps.value == 0 {
        return Err(PreparationError::InvalidBitrate(0));
    }

    // On a serial line SDD writes the node address into both identifier
    // fields; if they disagree the plan is not describing one module.
    let request_id = plan.physical_request_id.value;
    let response_id = plan.physical_response_id.value;
    if request_id != response_id {
        return Err(PreparationError::NodeAddressMismatch {
            request: request_id,
            response: response_id,
        });
    }
    let node_address = u8::try_from(request_id)
        .map_err(|_| PreparationError::InvalidNodeAddress { value: request_id })?;

    let framing_field = plan
        .serial_framing
        .as_ref()
        .ok_or(PreparationError::MissingFraming)?;
    let framing = SerialFraming::parse(&framing_field.value)?;
    let wakeup_field = plan
        .serial_wakeup
        .as_ref()
        .ok_or(PreparationError::MissingWakeup)?;

    let mut traces = BTreeMap::new();
    traces.insert(
        ProvenanceField::VehicleApplicability,
        plan.vehicle_applicability.evidence.clone(),
    );
    traces.insert(ProvenanceField::EcuFamily, plan.ecu_family.evidence.clone());
    traces.insert(
        ProvenanceField::LogicalNetwork,
        plan.logical_network.evidence.clone(),
    );
    traces.insert(
        ProvenanceField::PhysicalRoute,
        plan.physical_route.evidence.clone(),
    );
    traces.insert(
        ProvenanceField::BackendRoute,
        plan.backend_route.evidence.clone(),
    );
    traces.insert(ProvenanceField::Bitrate, plan.bitrate_bps.evidence.clone());
    traces.insert(
        ProvenanceField::ProtocolFamily,
        plan.protocol_family.evidence.clone(),
    );
    traces.insert(
        ProvenanceField::AddressingMode,
        plan.addressing_mode.evidence.clone(),
    );
    traces.insert(
        ProvenanceField::SerialFraming,
        framing_field.evidence.clone(),
    );
    traces.insert(ProvenanceField::SerialWakeup, wakeup_field.evidence.clone());
    traces.insert(
        ProvenanceField::NodeAddress,
        plan.physical_request_id.evidence.clone(),
    );
    traces.insert(
        ProvenanceField::Capability,
        plan.read_only_capability.evidence.clone(),
    );

    Ok(CompiledRoute {
        target,
        logical_network: plan.logical_network.value.clone(),
        physical_connector: plan.physical_route.value.connector.clone(),
        physical_pins: plan.physical_route.value.pins.clone(),
        backend_route: plan.backend_route.value.route_id.clone(),
        bitrate_bps: plan.bitrate_bps.value,
        protocol_family: plan.protocol_family.value.clone(),
        framing,
        wakeup: wakeup_field.value.clone(),
        node_address,
        capability_id: plan.read_only_capability.value.id.clone(),
        provenance: ExecutionProvenance { traces },
    })
}

/// One request as it went out, and everything the line carried after it: the
/// echo of the request, where the line gives one, and the module's answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KlineExchange {
    pub request: Vec<u8>,
    pub heard: Vec<u8>,
}

/// What came back from a module, read as the protocol reads it and no
/// further.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KlineReadOutcome {
    /// DS2 `0x00`: the bytes and their printable text.
    Ds2Identification {
        node_address: u8,
        bytes: Vec<u8>,
        text: String,
    },
    /// DS2 `0x04`: the faults, read the way SDD reads this module's, and how
    /// many it counted and did not give.
    Ds2FaultMemory {
        node_address: u8,
        faults: Vec<ds2::Ds2Fault>,
        missed: usize,
    },
    /// DS2: the module answered, and its first data byte is not acceptance.
    /// Its own status byte, shown as its own.
    Ds2NotAccepted { node_address: u8, status: u8 },
    /// KWP2000 `0x1A`: the record the module holds.
    KwpIdentification {
        option: u8,
        bytes: Vec<u8>,
        text: String,
    },
    /// KWP2000 `0x21`: the faults set in the module's two blocks.
    KwpFaults(Vec<kwp2000::BlockFault>),
    /// KWP2000: a refusal, with the standard's own word for the code.
    KwpNegative { code: u8, text: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    Ds2(ds2::Ds2Error),
    Kwp(kwp2000::KwpError),
    /// Nothing came back that was a frame for this module.
    NoAnswer,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ds2(error) => write!(formatter, "{error}"),
            Self::Kwp(error) => write!(formatter, "{error}"),
            Self::NoAnswer => write!(formatter, "no frame for this module came back"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// What a module answered to a service operation (`ADR-0036`), read as
/// the protocol reads it: the clear was accepted, or it was refused with
/// the module's own word for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KlineServiceOutcome {
    /// DS2: the module accepted the clear.
    Ds2Cleared { node_address: u8 },
    /// DS2: the module answered, and its first data byte is not acceptance.
    Ds2NotAccepted { node_address: u8, status: u8 },
    /// KWP2000: the module cleared the group it was asked to.
    KwpCleared,
    /// KWP2000: a refusal, with the standard's own word for the code.
    KwpNegative { code: u8, text: String },
}

/// Reads back what the line carried after a service operation: the echo of
/// our own request first, then the module's acceptance or refusal.
pub fn decode_service_response(
    service: &PreparedKlineService,
    bytes: &[u8],
) -> Result<KlineServiceOutcome, DecodeError> {
    match (&service.transaction.request, bytes) {
        (KlineRequest::Ds2(request), stream) => {
            let frame = ds2::answer_to(stream, request).map_err(ds2_error)?;
            if frame.accepted() {
                Ok(KlineServiceOutcome::Ds2Cleared {
                    node_address: frame.node_address,
                })
            } else {
                Ok(KlineServiceOutcome::Ds2NotAccepted {
                    node_address: frame.node_address,
                    status: frame.status().unwrap_or_default(),
                })
            }
        }
        (KlineRequest::Kwp(request), stream) => {
            let reply = kwp2000::answer_to(stream, request).map_err(kwp_error)?;
            match reply {
                kwp2000::KwpReply::Negative { code, .. } => Ok(KlineServiceOutcome::KwpNegative {
                    code,
                    text: kwp2000::response_code_text(code).to_string(),
                }),
                kwp2000::KwpReply::Positive { .. } => Ok(KlineServiceOutcome::KwpCleared),
            }
        }
    }
}

/// Reads back what the line carried: the echo of our own request first, as
/// a K-line always carries it, then the module's answer. A fault memory read
/// by a conversation is read back by the same conversation, exchange after
/// exchange, so a saved session gives the faults the read gave.
pub fn decode_response(
    transaction: &PreparedKlineTransaction,
    exchanges: &[KlineExchange],
) -> Result<KlineReadOutcome, DecodeError> {
    if let Some(mut reading) = transaction.fault_reading() {
        if exchanges
            .iter()
            .all(|exchange| answer_of(exchange).is_empty())
        {
            return Err(DecodeError::NoAnswer);
        }
        for exchange in exchanges {
            reading.heard(&exchange.heard);
        }
        return reading.finish(transaction.node_address);
    }
    let bytes = exchanges
        .first()
        .map(|exchange| exchange.heard.as_slice())
        .unwrap_or_default();
    match (&transaction.request, bytes) {
        (KlineRequest::Ds2(request), stream) => {
            let frame = ds2::answer_to(stream, request).map_err(ds2_error)?;
            if !frame.accepted() {
                return Ok(KlineReadOutcome::Ds2NotAccepted {
                    node_address: frame.node_address,
                    status: frame.status().unwrap_or_default(),
                });
            }
            let identification = ds2::identification(&frame).map_err(DecodeError::Ds2)?;
            Ok(KlineReadOutcome::Ds2Identification {
                node_address: identification.node_address,
                bytes: identification.bytes,
                text: identification.text,
            })
        }
        (KlineRequest::Kwp(request), stream) => {
            let reply = kwp2000::answer_to(stream, request).map_err(kwp_error)?;
            match &reply {
                kwp2000::KwpReply::Negative { code, .. } => Ok(KlineReadOutcome::KwpNegative {
                    code: *code,
                    text: kwp2000::response_code_text(*code).to_string(),
                }),
                kwp2000::KwpReply::Positive { .. } => {
                    let record = kwp2000::ecu_identification(&reply).map_err(DecodeError::Kwp)?;
                    Ok(KlineReadOutcome::KwpIdentification {
                        option: record.option,
                        bytes: record.bytes,
                        text: record.text,
                    })
                }
            }
        }
    }
}

/// A silence is a silence in either protocol; everything else is in its own
/// words.
fn ds2_error(error: ds2::Ds2Error) -> DecodeError {
    match error {
        ds2::Ds2Error::EmptyReply => DecodeError::NoAnswer,
        error => DecodeError::Ds2(error),
    }
}

fn kwp_error(error: kwp2000::KwpError) -> DecodeError {
    match error {
        kwp2000::KwpError::NoAnswer => DecodeError::NoAnswer,
        error => DecodeError::Kwp(error),
    }
}

/// What the line carried beside the echo of the request it followed.
fn answer_of(exchange: &KlineExchange) -> &[u8] {
    exchange
        .heard
        .strip_prefix(exchange.request.as_slice())
        .unwrap_or(&exchange.heard)
}
