//! Compilation of evidence-backed UDS intent, and its offline execution.
//!
//! The sibling of `diagnostic-execution` decided in ADR-0012: the same one-way
//! boundary from an F6 resolved plan into a prepared transaction, for ISO
//! 14229. The reads - ReadDataByIdentifier and ReadDTCInformation - compile to
//! a [`PreparedUdsTransaction`] and run offline here or live on the adapter.
//! Since ADR-0036 the first service operation, ClearDiagnosticInformation,
//! compiles to a [`PreparedUdsService`]: the same route, a class that is not
//! read-only, and the session it may need. It runs live only, after the
//! person's confirmation, and the read path refuses it by its class. Since
//! ADR-0067 a module's memory is read at the places the data declares, by a
//! type of its own ([`memory`]). There is still no arbitrary payload and no CAN
//! transmission API.

mod memory;

pub use memory::{
    decode_memory_answer, prepare_memory_read, MemoryAnswer, MemoryPlace, MemoryReadStep,
    PreparedMemoryRead, READ_MEMORY_CAPABILITY,
};

use diagnostic_environment::{
    CanIdFormat, DiagnosticEnvironmentResolution, PlanEvidenceTrace, ReadableIdentifier,
    ResolutionConflict, UnresolvedFact,
};
use diagnostic_simulator::SimulatorSource;
use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;
use transport_api::{CanFrameSource, CanId, CanSourceError, CanSourceKind};
use transport_replay::{FixtureClass, ReplaySource};
use uds::{
    NegativeResponse, TypedDiagnosticResult, UdsError, UdsRequest, UdsResponse, ALL_DTC_RECORDS,
    SUB_FUNCTION_REPORT_DTC_BY_STATUS_MASK, SUB_FUNCTION_REPORT_DTC_EXTENDED_DATA,
    SUB_FUNCTION_REPORT_DTC_SNAPSHOT,
};

/// Capability identifiers the knowledge base records for ISO 14229 modules.
/// The SDD platform adapter writes the same literals; its tests assert that.
pub const READ_DATA_BY_IDENTIFIER_CAPABILITY: &str =
    "uds.service22.read_data_by_identifier.read_only";
pub const READ_DTC_INFORMATION_CAPABILITY: &str = "uds.service19.read_dtc_information.read_only";
/// The capability a prepared clear carries (`ADR-0036`): this product's own
/// name for the service operation. Nothing in the knowledge base claims a
/// module accepts a clear; ISO 14229 does.
pub const CLEAR_DIAGNOSTIC_INFORMATION_CAPABILITY: &str =
    "uds.service14.clear_diagnostic_information.service_routine";
/// The operation name `SAFETY_BOUNDARIES.md` and the report use for a clear.
pub const DTC_CLEAR_OPERATION: &str = "DTC_CLEAR";
/// The routine control a prepared service carries (`ADR-0036`, step 2).
pub const ROUTINE_CONTROL_CAPABILITY: &str = "uds.service31.routine_control.service_routine";
/// The operation's name in the safety table and the report.
pub const ROUTINE_RUN_OPERATION: &str = "ROUTINE_RUN";
/// The on-demand self test: the first routine of stage 2's second step.
pub const SELF_TEST_ROUTINE: u16 = 0x0202;
/// The gateway mode (`ADR-0036`, amendment of 2026-12-17): the routine by
/// which a gateway passes the requests that follow on to one module of the
/// sub-network behind it, until it is stopped. The number, the start and the
/// stop, and the address of two bytes are SDD's own, and one number serves
/// every gateway its platform documents open with a routine command.
pub const GATEWAY_MODE_ROUTINE: u16 = 0x0300;
/// How a platform document writes that a gateway is opened this way.
pub const GATEWAY_OPENED_BY_ROUTINE: &str = "ROUTINE_CONTROL";
/// The capability a prepared reading behind a gateway carries: this
/// product's own name, as the clear's is.
pub const GATEWAY_MODE_CAPABILITY: &str = "uds.service31.gateway_mode.service_routine";
/// The operation's name in the safety table and the report.
pub const SUB_NETWORK_READ_OPERATION: &str = "SUB_NETWORK_READ";

/// What a reviewed routine does, as its name says (`ADR-0036`, amendment
/// of 2026-11-28): the confirmation's plain sentence is chosen by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoutineKind {
    /// The module runs its monitors now and logs what it finds.
    SelfTest,
    /// The module forgets what it has learned and learns it again.
    LearnedValues,
    /// A counter starts again.
    Counter,
    /// A record is erased.
    Record,
}

impl RoutineKind {
    /// The kind's name in the snapshot, the record and the interface.
    pub fn name(self) -> &'static str {
        match self {
            Self::SelfTest => "SELF_TEST",
            Self::LearnedValues => "LEARNED_VALUES",
            Self::Counter => "COUNTER",
            Self::Record => "RECORD",
        }
    }
}

/// One line of the reviewed table of `ADR-0036` (amendment of 2026-11-28):
/// a routine identifier, the names the data writes it under that the
/// review covered, and what it does. A declaration is run only where its
/// identifier and its name are both here; an empty list of names stands
/// for the self test alone, which decision 10 identifies by its number and
/// its ODST screen.
///
/// Since 2026-12-19 the line also says what may follow the number in the
/// start: nothing (`None`), or the one byte by which SDD tells this reset
/// from the other functions of the same number. What SDD's data gives for a
/// car is run only where it is one of these.
#[derive(Debug)]
pub struct ReviewedRoutine {
    pub identifier: u16,
    pub names: &'static [&'static str],
    pub kind: RoutineKind,
    pub options: &'static [Option<u8>],
}

/// The session SDD runs a routine in (`ADR-0036`, amendment of 2026-12-19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoutineSession {
    /// The module put in its default session, and the routine run there.
    Default,
    /// The extended session opened for the routine and held while it runs.
    Extended,
}

/// How SDD runs a routine on a module, as the loaded data says it: the
/// session, and the byte that follows the number in the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoutineRun {
    pub session: RoutineSession,
    pub option: Option<u8>,
}

/// The line of the reviewed table a declaration of a module's index matches,
/// by its identifier and its name together; the self test's line covers
/// every name, as decision 10 identifies it by its number and its screen.
pub fn reviewed_routine(identifier: u16, declared_name: &str) -> Option<&'static ReviewedRoutine> {
    let declared = fold_name(declared_name);
    STAGE_2_ROUTINES.iter().find(|line| {
        line.identifier == identifier
            && (line.names.is_empty() || line.names.iter().any(|name| fold_name(name) == declared))
    })
}

/// Every routine this product will send, in every step of stage 2 so far -
/// the closed set the architecture guard reads, one line per entry of the
/// ADR's table. Twenty-four lines: the self test and twenty-three resets.
/// `0x4063` left it on 2026-12-19: what SDD sends under that number sets the
/// market the oil service is counted for, which is a choice and not a reset.
pub const STAGE_2_ROUTINES: &[ReviewedRoutine] = &[
    ReviewedRoutine {
        identifier: SELF_TEST_ROUTINE,
        names: &[],
        kind: RoutineKind::SelfTest,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x0402,
        names: &[
            "Adaption data clear",
            "Clear Self-learning Data",
            "Clear Pre-Adaptations",
        ],
        kind: RoutineKind::LearnedValues,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x0403,
        names: &[
            "Clear flight recorder data",
            "Erase flight recorder data",
            "Erase Data Record",
        ],
        kind: RoutineKind::Record,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x0406,
        names: &[
            "Reset All Adaptions",
            "Clear adaption values",
            "Adaption Clear",
        ],
        kind: RoutineKind::LearnedValues,
        options: &[None, Some(0x00)],
    },
    ReviewedRoutine {
        identifier: 0x0413,
        names: &["Clear Adaptations", "Clear adaptation"],
        kind: RoutineKind::LearnedValues,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x201A,
        names: &["Reset of battery monitoring data"],
        kind: RoutineKind::Counter,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x205E,
        names: &["Ignition counter reset"],
        kind: RoutineKind::Counter,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x304C,
        names: &["Reset Disc wear protection"],
        kind: RoutineKind::Counter,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x400D,
        names: &[
            "Air conditioning system adaption clear",
            "Reset AC compressor protection counter",
        ],
        kind: RoutineKind::LearnedValues,
        options: &[None, Some(0x00)],
    },
    ReviewedRoutine {
        identifier: 0x400E,
        names: &["Clear flight recorder data"],
        kind: RoutineKind::Record,
        options: &[Some(0x00)],
    },
    ReviewedRoutine {
        identifier: 0x400F,
        names: &["High pressure fuel system adaption clear"],
        kind: RoutineKind::LearnedValues,
        options: &[Some(0x00)],
    },
    ReviewedRoutine {
        identifier: 0x4013,
        names: &[
            "Clear adaption values",
            "Clear Adaptations",
            "Oil change reset",
        ],
        kind: RoutineKind::LearnedValues,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x4024,
        names: &["Oil Change Reset", "Service interval reset"],
        kind: RoutineKind::Counter,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x4026,
        names: &["Reset DPF pressure sensor adaptation value"],
        kind: RoutineKind::LearnedValues,
        options: &[Some(0x0B)],
    },
    ReviewedRoutine {
        identifier: 0x402C,
        names: &["Reset Fuel Mass Observer"],
        kind: RoutineKind::LearnedValues,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x4060,
        names: &["Reset injector pilot correction learning"],
        kind: RoutineKind::LearnedValues,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x4064,
        names: &["Reset water in fuel level"],
        kind: RoutineKind::Counter,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x40BA,
        names: &["Clear Particulate values"],
        kind: RoutineKind::Record,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0x900F,
        names: &["Reset AC compressor protection counter"],
        kind: RoutineKind::Counter,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0xDC02,
        names: &["Oil change reset"],
        kind: RoutineKind::Counter,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0xF002,
        names: &["Clear Adaptations"],
        kind: RoutineKind::LearnedValues,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0xF003,
        names: &["Clear Oil Degradation"],
        kind: RoutineKind::Counter,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0xF011,
        names: &["Clear Pre-Adaptations"],
        kind: RoutineKind::LearnedValues,
        options: &[None],
    },
    ReviewedRoutine {
        identifier: 0xF026,
        names: &["Reset of battery monitoring data"],
        kind: RoutineKind::Counter,
        options: &[None],
    },
];

/// A name as the review compares it: case and surrounding whitespace
/// ignored, runs of whitespace folded.
fn fold_name(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}
/// The group that means every code, re-exported so the shell needs no protocol crate.
pub use uds::{
    decode_dtc_by_status_mask, snapshot_records, DtcRecord, DtcRecords, DtcStatusReport,
    NegativeResponseCode, Snapshot, SnapshotRecord, ALL_DTC_GROUPS,
};
/// Diagnostic protocol name the SDD platform corpus declares for UDS buses.
pub const UDS_PROTOCOL_FAMILY: &str = "ISO14229";
/// ISO 15765-2 addressing modes this crate can frame: the request and response
/// identifiers are complete CAN identifiers and the first data byte is the
/// N_PCI. SDD's `enhanced` mode prefixes a network address and is refused.
const SUPPORTED_ADDRESSING_MODES: [&str; 2] = ["normal", "normal_fixed"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticTargetIdentity {
    ecu_family: String,
    diagnostic_implementation: Option<String>,
}

impl DiagnosticTargetIdentity {
    /// A module family, as SDD describes it (ADR-0013).
    pub fn family(ecu_family: impl Into<String>) -> Result<Self, PreparationError> {
        Self::build(ecu_family.into(), None)
    }

    /// A specific software build of a family, when the caller knows one.
    pub fn implementation(
        ecu_family: impl Into<String>,
        diagnostic_implementation: impl Into<String>,
    ) -> Result<Self, PreparationError> {
        Self::build(ecu_family.into(), Some(diagnostic_implementation.into()))
    }

    fn build(
        ecu_family: String,
        diagnostic_implementation: Option<String>,
    ) -> Result<Self, PreparationError> {
        if ecu_family.trim().is_empty()
            || diagnostic_implementation
                .as_deref()
                .is_some_and(|value| value.trim().is_empty())
        {
            return Err(PreparationError::EmptyTargetIdentity);
        }
        Ok(Self {
            ecu_family,
            diagnostic_implementation,
        })
    }

    pub fn ecu_family(&self) -> &str {
        &self.ecu_family
    }

    pub fn diagnostic_implementation(&self) -> Option<&str> {
        self.diagnostic_implementation.as_deref()
    }
}

/// Which status bits a ReadDTCInformation request asks for. Typed so that no
/// caller composes a raw mask byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DtcStatusMask {
    /// `testFailed`: failing right now.
    TestFailed,
    /// `pendingDTC`: failed during the current or previous operation cycle.
    Pending,
    /// `confirmedDTC`: stored as confirmed.
    Confirmed,
    /// `0xAF`: every code that has failed or is stored — `testFailed`,
    /// `testFailedThisOperationCycle`, `pendingDTC`, `confirmedDTC`,
    /// `testFailedSinceLastClear`, `warningIndicatorRequested` — and not
    /// the two "test not completed" bits. The mask SDD's own read sends
    /// (2026-12-01); `Confirmed` alone left a historic code unread.
    FailedOrStored,
    /// Every DTC with any status bit set.
    AnyStatus,
}

impl DtcStatusMask {
    pub fn byte(self) -> u8 {
        match self {
            Self::TestFailed => 0x01,
            Self::Pending => 0x04,
            Self::Confirmed => 0x08,
            Self::FailedOrStored => 0xAF,
            Self::AnyStatus => 0xFF,
        }
    }
}

/// What a module keeps of one code it holds (`ADR-0052`): the readings it
/// wrote down when it set it, or its counters. Every record of them is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KeptOfDtc {
    Snapshot,
    Counters,
}

impl KeptOfDtc {
    fn sub_function(self) -> u8 {
        match self {
            Self::Snapshot => SUB_FUNCTION_REPORT_DTC_SNAPSHOT,
            Self::Counters => SUB_FUNCTION_REPORT_DTC_EXTENDED_DATA,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadOnlyUdsIntent {
    ReadDataByIdentifier {
        target: DiagnosticTargetIdentity,
        identifier: u16,
    },
    ReadDtcInformation {
        target: DiagnosticTargetIdentity,
        status_mask: DtcStatusMask,
    },
    ReadDtcRecords {
        target: DiagnosticTargetIdentity,
        code: [u8; 3],
        kept: KeptOfDtc,
    },
}

impl ReadOnlyUdsIntent {
    pub fn read_data_by_identifier(target: DiagnosticTargetIdentity, identifier: u16) -> Self {
        Self::ReadDataByIdentifier { target, identifier }
    }

    pub fn read_dtc_information(
        target: DiagnosticTargetIdentity,
        status_mask: DtcStatusMask,
    ) -> Self {
        Self::ReadDtcInformation {
            target,
            status_mask,
        }
    }

    /// `code` is one the module itself reported: the three bytes as it wrote them.
    pub fn read_dtc_records(
        target: DiagnosticTargetIdentity,
        code: [u8; 3],
        kept: KeptOfDtc,
    ) -> Self {
        Self::ReadDtcRecords { target, code, kept }
    }

    fn target(&self) -> &DiagnosticTargetIdentity {
        match self {
            Self::ReadDataByIdentifier { target, .. }
            | Self::ReadDtcInformation { target, .. }
            | Self::ReadDtcRecords { target, .. } => target,
        }
    }

    fn required_capability(&self) -> &'static str {
        match self {
            Self::ReadDataByIdentifier { .. } => READ_DATA_BY_IDENTIFIER_CAPABILITY,
            Self::ReadDtcInformation { .. } | Self::ReadDtcRecords { .. } => {
                READ_DTC_INFORMATION_CAPABILITY
            }
        }
    }
}

/// A routine of stage 2 as a closed type: built from one line of the
/// reviewed table, a declaration of the module's index that matches it and
/// the way SDD's data runs it, and from nothing else, so that neither a
/// routine identifier nor the byte after it is ever a number the interface
/// chose (`ADR-0036`, step 2; amendments of 2026-11-28 and 2026-12-19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StageTwoRoutine {
    identifier: u16,
    name: &'static str,
    kind: RoutineKind,
    run: RoutineRun,
}

impl StageTwoRoutine {
    /// The only way to build one: the identifier and the name as the
    /// module's own record writes them, found together in the reviewed
    /// table, and a run whose byte that line covers.
    pub fn reviewed(identifier: u16, declared_name: &str, run: RoutineRun) -> Option<Self> {
        let line = reviewed_routine(identifier, declared_name)?;
        if !line.options.contains(&run.option) {
            return None;
        }
        let declared = fold_name(declared_name);
        let name = line
            .names
            .iter()
            .find(|name| fold_name(name) == declared)
            .copied()
            .unwrap_or("Self Test");
        Some(Self {
            identifier,
            name,
            kind: line.kind,
            run,
        })
    }

    pub fn identifier(self) -> u16 {
        self.identifier
    }

    /// The name of the table's line this routine matched.
    pub fn name(self) -> &'static str {
        self.name
    }

    pub fn kind(self) -> RoutineKind {
        self.kind
    }

    /// How SDD's data runs it on this module.
    pub fn run(self) -> RoutineRun {
        self.run
    }
}

/// What a routine control asks: the three sub-functions of `0x31`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoutineStep {
    Start,
    Stop,
    RequestResults,
}

impl RoutineStep {
    pub fn sub_function(self) -> u8 {
        match self {
            Self::Start => uds::ROUTINE_CONTROL_START,
            Self::Stop => uds::ROUTINE_CONTROL_STOP,
            Self::RequestResults => uds::ROUTINE_CONTROL_REQUEST_RESULTS,
        }
    }
}

/// The service operations of stage 2 (`ADR-0036`), one per step. Each names
/// its target and what it asks; the class and the session come with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceUdsIntent {
    /// `0x14`: clear the diagnostic information of a group of codes -
    /// [`uds::ALL_DTC_GROUPS`] for every code the module holds.
    ClearDiagnosticInformation {
        target: DiagnosticTargetIdentity,
        group: u32,
    },
    /// `0x31`: one step of a routine the module declares - start it, ask
    /// its results, or stop it (`ADR-0036`, step 2).
    RoutineControl {
        target: DiagnosticTargetIdentity,
        routine: StageTwoRoutine,
        step: RoutineStep,
    },
}

impl ServiceUdsIntent {
    pub fn clear_diagnostic_information(target: DiagnosticTargetIdentity, group: u32) -> Self {
        Self::ClearDiagnosticInformation { target, group }
    }

    pub fn routine_control(
        target: DiagnosticTargetIdentity,
        routine: StageTwoRoutine,
        step: RoutineStep,
    ) -> Self {
        Self::RoutineControl {
            target,
            routine,
            step,
        }
    }

    fn target(&self) -> &DiagnosticTargetIdentity {
        match self {
            Self::ClearDiagnosticInformation { target, .. } => target,
            Self::RoutineControl { target, .. } => target,
        }
    }

    /// The operation's name in the safety table and the report.
    pub fn operation(&self) -> &'static str {
        match self {
            Self::ClearDiagnosticInformation { .. } => DTC_CLEAR_OPERATION,
            Self::RoutineControl { .. } => ROUTINE_RUN_OPERATION,
        }
    }

    pub fn safety_class(&self) -> TransactionSafetyClass {
        match self {
            Self::ClearDiagnosticInformation { .. } | Self::RoutineControl { .. } => {
                TransactionSafetyClass::ServiceRoutine
            }
        }
    }

    /// How the operation uses the extended diagnostic session.
    pub fn session_use(&self) -> SessionUse {
        match self {
            // ISO 14229 allows a clear in the default session; a module that
            // refuses it there is asked again in the extended one.
            Self::ClearDiagnosticInformation { .. } => SessionUse::DefaultThenExtended,
            // The session SDD runs the routine in, put in place by its
            // start. Every step after it stays in that session, because the
            // run may go on behind it: the results are asked for until the
            // module has them. An extended session is left by a step of its
            // own once the run has ended, whatever ended it.
            Self::RoutineControl {
                routine,
                step: RoutineStep::Start,
                ..
            } => match routine.run().session {
                RoutineSession::Default => SessionUse::DefaultFirst,
                RoutineSession::Extended => SessionUse::OpenAndHold,
            },
            Self::RoutineControl { routine, .. } => SessionUse::AsItStands(routine.run().session),
        }
    }
}

/// How an operation uses the extended diagnostic session (`ADR-0036`,
/// decision 4). Whatever it uses, the session is left when it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionUse {
    /// Try in the default session; on `serviceNotSupportedInActiveSession`
    /// open the extended one and try once more.
    DefaultThenExtended,
    /// Open the extended session first: the data requires it.
    Extended,
    /// Open the extended session first and leave it open: the operation
    /// starts a routine the module keeps running, and the executor's
    /// keep-alive holds the session until the run ends (`ADR-0036`, step 2).
    OpenAndHold,
    /// The default session asked for first, then the operation in it: how
    /// SDD runs a routine it does not open the extended session for.
    /// Nothing is opened, so nothing has to be held or left.
    DefaultFirst,
    /// The operation alone, in the session the routine's start put the
    /// module in.
    AsItStands(RoutineSession),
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
    DiagnosticImplementation,
    LogicalNetwork,
    PhysicalRoute,
    BackendRoute,
    Bitrate,
    ProtocolFamily,
    AddressingMode,
    CanIdFormat,
    PhysicalRequest,
    ExpectedResponse,
    FunctionalRequest,
    Capability,
    /// Why the requested identifier was allowed: the catalogue entries that
    /// list it for this module (ADR-0012 gate).
    Identifier,
    /// Why a module of this bus is asked something before the first request.
    NetworkOpening,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionProvenance {
    traces: BTreeMap<ProvenanceField, Vec<PlanEvidenceTrace>>,
}

impl ExecutionProvenance {
    pub fn traces_for(&self, field: ProvenanceField) -> &[PlanEvidenceTrace] {
        self.traces.get(&field).map(Vec::as_slice).unwrap_or(&[])
    }
}

/// What a module of some buses is asked once before the first request, and how
/// long it is then given (`ADR-0039`, amendment of 2026-12-19): an ordinary
/// read whose answer nobody waits for, by which SDD starts a conversation on
/// NGI. It is the bus's fact, not the module's, and comes from the plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkOpening {
    request: UdsRequest,
    wait: Duration,
}

impl NetworkOpening {
    /// Reads the record's own text, `read=0xD100;wait_ms=1000`. Anything it
    /// does not state is refused rather than assumed.
    fn parse(text: &str) -> Result<Self, PreparationError> {
        let field = |name: &str| {
            text.split(';')
                .filter_map(|part| part.split_once('='))
                .find(|(key, _)| key.trim() == name)
                .map(|(_, value)| value.trim())
        };
        let unreadable = || PreparationError::UnreadableOpening(text.to_string());
        let identifier = field("read")
            .and_then(|value| u16::from_str_radix(value.trim_start_matches("0x"), 16).ok())
            .ok_or_else(unreadable)?;
        let wait = field("wait_ms")
            .and_then(|value| value.parse().ok())
            .map(Duration::from_millis)
            .ok_or_else(unreadable)?;
        Ok(Self {
            request: UdsRequest::read_data_by_identifier(identifier),
            wait,
        })
    }

    pub fn request(&self) -> &UdsRequest {
        &self.request
    }

    pub fn wait(&self) -> Duration {
        self.wait
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedUdsTransaction {
    safety_class: TransactionSafetyClass,
    target: DiagnosticTargetIdentity,
    logical_network: String,
    physical_connector: String,
    physical_pins: Vec<u8>,
    backend_route: String,
    bitrate_bps: u32,
    protocol_family: String,
    addressing_mode: String,
    physical_request_id: CanId,
    expected_response_id: CanId,
    functional_request_id: Option<CanId>,
    capability_id: String,
    request: UdsRequest,
    identifier: Option<ReadableIdentifier>,
    opening: Option<NetworkOpening>,
    provenance: ExecutionProvenance,
}

impl PreparedUdsTransaction {
    /// What this module's bus wants before the first request, where it wants
    /// anything.
    pub fn opening(&self) -> Option<&NetworkOpening> {
        self.opening.as_ref()
    }

    pub fn safety_class(&self) -> TransactionSafetyClass {
        self.safety_class
    }

    pub fn target(&self) -> &DiagnosticTargetIdentity {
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

    pub fn addressing_mode(&self) -> &str {
        &self.addressing_mode
    }

    pub fn physical_request_id(&self) -> CanId {
        self.physical_request_id
    }

    pub fn expected_response_id(&self) -> CanId {
        self.expected_response_id
    }

    pub fn functional_request_id(&self) -> Option<CanId> {
        self.functional_request_id
    }

    pub fn capability_id(&self) -> &str {
        &self.capability_id
    }

    pub fn protocol_request(&self) -> &UdsRequest {
        &self.request
    }

    pub fn encoded_payload(&self) -> &[u8] {
        self.request.as_bytes()
    }

    /// The catalogue entry that admitted a ReadDataByIdentifier request.
    pub fn readable_identifier(&self) -> Option<&ReadableIdentifier> {
        self.identifier.as_ref()
    }

    pub fn provenance(&self) -> &ExecutionProvenance {
        &self.provenance
    }
}

/// One service operation, compiled from a resolved plan (`ADR-0036`). It
/// carries the same route a read does and a class that is not read-only;
/// the live path takes it through its own function and the read function
/// refuses it by its class.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedUdsService {
    transaction: PreparedUdsTransaction,
    operation: &'static str,
    session_use: SessionUse,
}

impl PreparedUdsService {
    pub fn transaction(&self) -> &PreparedUdsTransaction {
        &self.transaction
    }

    /// A read dressed as a service, for the tests that prove the live path
    /// refuses it by its class. Never built by the product.
    #[doc(hidden)]
    pub fn from_read_for_test(transaction: PreparedUdsTransaction) -> Self {
        Self {
            transaction,
            operation: DTC_CLEAR_OPERATION,
            session_use: SessionUse::DefaultThenExtended,
        }
    }

    pub fn operation(&self) -> &'static str {
        self.operation
    }

    pub fn session_use(&self) -> SessionUse {
        self.session_use
    }
}

/// One module behind a gateway, as the loaded data declares it: built from
/// the module's own records and from nothing else, so that neither the
/// gateway nor the address is ever something the interface chose
/// (`ADR-0036`, amendment of 2026-12-17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubNetworkNode {
    ecu_family: String,
    gateway_family: String,
    address: u16,
}

impl SubNetworkNode {
    /// The only way to build one: the module, the gateway in front of it, the
    /// way through that gateway as the platform document writes it, and the
    /// module's own address behind it. A gateway opened in any other way is
    /// refused: this operation knows the one.
    pub fn declared(
        ecu_family: &str,
        gateway_family: &str,
        access_method: &str,
        address: &str,
    ) -> Result<Self, PreparationError> {
        if ecu_family.trim().is_empty() || gateway_family.trim().is_empty() {
            return Err(PreparationError::EmptyTargetIdentity);
        }
        if access_method != GATEWAY_OPENED_BY_ROUTINE {
            return Err(PreparationError::GatewayNotOpenedByRoutine(
                access_method.to_string(),
            ));
        }
        let number = address
            .trim()
            .strip_prefix("0x")
            .and_then(|digits| u16::from_str_radix(digits, 16).ok())
            .filter(|number| *number != 0);
        let Some(number) = number else {
            return Err(PreparationError::InvalidNodeAddress(address.to_string()));
        };
        Ok(Self {
            ecu_family: ecu_family.to_string(),
            gateway_family: gateway_family.to_string(),
            address: number,
        })
    }

    pub fn ecu_family(&self) -> &str {
        &self.ecu_family
    }

    pub fn gateway_family(&self) -> &str {
        &self.gateway_family
    }

    pub fn address(&self) -> u16 {
        self.address
    }
}

/// The steps of one reading behind a gateway, in the order they are asked.
/// The two sessions are the live path's own requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubNetworkStep {
    /// The gateway's own part number, while it still answers for itself.
    GatewayPartNumber,
    /// The extended session on the gateway.
    OpenSession,
    /// The gateway mode started, with the module's address.
    Enter,
    /// The part number asked of the module behind the gateway.
    PartNumber,
    /// The fault codes asked of it.
    FaultCodes,
    /// The gateway mode stopped.
    Leave,
    /// The default session back.
    CloseSession,
}

impl SubNetworkStep {
    /// The step's name in the record of the session.
    pub fn name(self) -> &'static str {
        match self {
            Self::GatewayPartNumber => "GATEWAY_PART_NUMBER",
            Self::OpenSession => "OPEN_SESSION",
            Self::Enter => "ENTER",
            Self::PartNumber => "PART_NUMBER",
            Self::FaultCodes => "FAULT_CODES",
            Self::Leave => "LEAVE",
            Self::CloseSession => "CLOSE_SESSION",
        }
    }
}

/// What a gateway answered for itself, beside the question it was asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GatewaysWord {
    pub question: Vec<u8>,
    pub answer: Vec<u8>,
}

/// One reading of a module behind a gateway, compiled from the gateway's
/// resolved plan (`ADR-0036`, amendment of 2026-12-17): the gateway's route,
/// the mode started for one node and stopped, and the two reads asked in
/// between - ordinary reads, answered by the node through the gateway's own
/// identifiers. It carries a class that is not read-only, and the read path
/// refuses it by that class: a read that would reach another module than the
/// one its identifiers name is never handed out as a read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedSubNetworkRead {
    transaction: PreparedUdsTransaction,
    node: SubNetworkNode,
    leave: UdsRequest,
    part_number: Option<UdsRequest>,
    fault_codes: UdsRequest,
    /// What the gateway answered for itself earlier in the same run.
    gateway_said: Vec<GatewaysWord>,
}

impl PreparedSubNetworkRead {
    /// The gateway's route, with the start of the mode as its request.
    pub fn transaction(&self) -> &PreparedUdsTransaction {
        &self.transaction
    }

    pub fn node(&self) -> &SubNetworkNode {
        &self.node
    }

    pub fn operation(&self) -> &'static str {
        SUB_NETWORK_READ_OPERATION
    }

    /// The same reading, told what the gateway calls itself.
    pub fn knowing_the_gateway(mut self, said: &[GatewaysWord]) -> Self {
        self.gateway_said = said.to_vec();
        self
    }

    /// Whether an answer to the first question can be the gateway's own: it
    /// gave the same one to the same question before. One that differs is
    /// another module's, and the gateway is still passing requests on.
    pub fn is_the_gateways_own(&self, answer: &[u8]) -> bool {
        let asked = self.payload(SubNetworkStep::GatewayPartNumber);
        !self
            .gateway_said
            .iter()
            .any(|said| Some(said.question.as_slice()) == asked && said.answer != answer)
    }

    /// The request of a step, where this crate makes it: the part number is
    /// asked only of a module the data lists one for, and the sessions are
    /// not this crate's.
    pub fn payload(&self, step: SubNetworkStep) -> Option<&[u8]> {
        self.request(step).map(UdsRequest::as_bytes)
    }

    fn request(&self, step: SubNetworkStep) -> Option<&UdsRequest> {
        match step {
            SubNetworkStep::GatewayPartNumber | SubNetworkStep::PartNumber => {
                self.part_number.as_ref()
            }
            SubNetworkStep::Enter => Some(&self.transaction.request),
            SubNetworkStep::FaultCodes => Some(&self.fault_codes),
            SubNetworkStep::Leave => Some(&self.leave),
            SubNetworkStep::OpenSession | SubNetworkStep::CloseSession => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreparationError {
    /// The way through this gateway is not the routine (`ADR-0036`,
    /// amendment of 2026-12-17).
    GatewayNotOpenedByRoutine(String),
    /// The data gives the module no address behind its gateway.
    InvalidNodeAddress(String),
    /// What the data has for a place in a module's memory is none (`ADR-0067`).
    InvalidMemoryPlace {
        address: String,
        size: u8,
    },
    /// No place to read, or more of them than one reading has.
    MemoryPlacesOutOfBounds(usize),
    EnvironmentIndeterminate(Vec<UnresolvedFact>),
    EnvironmentConflict(Vec<ResolutionConflict>),
    EmptyTargetIdentity,
    TargetEcuMismatch {
        expected: String,
        actual: String,
    },
    TargetImplementationMismatch {
        expected: String,
        actual: String,
    },
    MissingDiagnosticImplementation,
    UnsupportedProtocol(String),
    UnsupportedCapability(String),
    InvalidRoute(&'static str),
    InvalidBitrate(u32),
    /// The plan names no CAN identifier format; UDS over ISO-TP has one.
    MissingCanIdFormat,
    UnsupportedAddressingMode(String),
    InvalidCanId {
        field: &'static str,
        value: u32,
    },
    IdentifierNotReadable {
        identifier: u16,
    },
    /// The bus has an opening and its record cannot be read: a conversation
    /// is not begun on a guess.
    UnreadableOpening(String),
}

impl fmt::Display for PreparationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnreadableOpening(text) => write!(
                formatter,
                "what this bus wants before the first request cannot be read: {text:?}"
            ),
            Self::GatewayNotOpenedByRoutine(method) => write!(
                formatter,
                "the gateway in front of this module is not opened by a routine command: {method}"
            ),
            Self::InvalidNodeAddress(address) => write!(
                formatter,
                "the module has no usable address behind its gateway: {address:?}"
            ),
            Self::InvalidMemoryPlace { address, size } => write!(
                formatter,
                "no place in a module's memory: {address:?}, {size} bytes"
            ),
            Self::MemoryPlacesOutOfBounds(count) => write!(
                formatter,
                "a reading of a module's memory of {count} places"
            ),
            Self::EnvironmentIndeterminate(_) => {
                formatter.write_str("diagnostic environment is INDETERMINATE")
            }
            Self::EnvironmentConflict(_) => {
                formatter.write_str("diagnostic environment is CONFLICT")
            }
            Self::EmptyTargetIdentity => formatter.write_str("diagnostic target is empty"),
            Self::TargetEcuMismatch { expected, actual } => write!(
                formatter,
                "target ECU mismatch: expected {expected}, plan has {actual}"
            ),
            Self::TargetImplementationMismatch { expected, actual } => write!(
                formatter,
                "target implementation mismatch: expected {expected}, plan has {actual}"
            ),
            Self::MissingDiagnosticImplementation => formatter.write_str(
                "target names an implementation but the plan is family-level and has none",
            ),
            Self::UnsupportedProtocol(protocol) => {
                write!(formatter, "unsupported diagnostic protocol: {protocol}")
            }
            Self::UnsupportedCapability(capability) => {
                write!(formatter, "unsupported read-only capability: {capability}")
            }
            Self::InvalidRoute(field) => {
                write!(formatter, "invalid mandatory route field: {field}")
            }
            Self::InvalidBitrate(value) => write!(formatter, "invalid CAN bitrate: {value}"),
            Self::MissingCanIdFormat => {
                formatter.write_str("the plan names no CAN identifier format")
            }
            Self::UnsupportedAddressingMode(mode) => {
                write!(formatter, "unsupported addressing mode: {mode}")
            }
            Self::InvalidCanId { field, value } => {
                write!(
                    formatter,
                    "invalid {field} for declared CAN ID width: {value:#x}"
                )
            }
            Self::IdentifierNotReadable { identifier } => write!(
                formatter,
                "identifier {identifier:#06x} is not listed as readable for this module"
            ),
        }
    }
}

impl std::error::Error for PreparationError {}

/// Compile typed read-only UDS intent against a RESOLVED plan.
///
/// `readable` is the identifier catalogue F10 derived for the target module;
/// a ReadDataByIdentifier intent naming anything outside it is refused before
/// a single byte is encoded. ReadDTCInformation needs no identifier.
pub fn prepare_read_only_transaction(
    resolution: &DiagnosticEnvironmentResolution,
    intent: ReadOnlyUdsIntent,
    readable: &[ReadableIdentifier],
) -> Result<PreparedUdsTransaction, PreparationError> {
    let mut route = compile_route(
        resolution,
        intent.target().clone(),
        Some(intent.required_capability()),
    )?;
    let (request, identifier) = match &intent {
        ReadOnlyUdsIntent::ReadDataByIdentifier { identifier, .. } => {
            let entry = readable
                .iter()
                .find(|entry| entry.identifier == *identifier)
                .cloned()
                .ok_or(PreparationError::IdentifierNotReadable {
                    identifier: *identifier,
                })?;
            (
                UdsRequest::read_data_by_identifier(*identifier),
                Some(entry),
            )
        }
        ReadOnlyUdsIntent::ReadDtcInformation { status_mask, .. } => (
            UdsRequest::read_dtc_information(
                SUB_FUNCTION_REPORT_DTC_BY_STATUS_MASK,
                &[status_mask.byte()],
            ),
            None,
        ),
        ReadOnlyUdsIntent::ReadDtcRecords {
            code: [high, middle, low],
            kept,
            ..
        } => (
            UdsRequest::read_dtc_information(
                kept.sub_function(),
                &[*high, *middle, *low, ALL_DTC_RECORDS],
            ),
            None,
        ),
    };
    if let Some(entry) = &identifier {
        route
            .provenance
            .traces
            .insert(ProvenanceField::Identifier, entry.evidence.clone());
    }
    let capability_id = route.capability_id.clone();
    Ok(route.into_transaction(
        TransactionSafetyClass::ReadOnly,
        capability_id,
        request,
        identifier,
    ))
}

/// Compile one service operation against a RESOLVED plan (`ADR-0036`): the
/// same route a read takes, the request ISO 14229 names for it, the class
/// that keeps it out of the read path, and how it uses the extended session.
/// The plan's read capability is not what admits it - a clear is a standard
/// service - but the plan must still be resolved, ISO 14229, for this module.
pub fn prepare_service_transaction(
    resolution: &DiagnosticEnvironmentResolution,
    intent: ServiceUdsIntent,
) -> Result<PreparedUdsService, PreparationError> {
    let route = compile_route(resolution, intent.target().clone(), None)?;
    let (request, capability_id) = match &intent {
        ServiceUdsIntent::ClearDiagnosticInformation { group, .. } => (
            UdsRequest::clear_diagnostic_information(*group),
            CLEAR_DIAGNOSTIC_INFORMATION_CAPABILITY.to_string(),
        ),
        ServiceUdsIntent::RoutineControl { routine, step, .. } => (
            match (step, routine.run().option) {
                (RoutineStep::Start, Some(option)) => {
                    UdsRequest::routine_start_with_option(routine.identifier(), option)
                }
                _ => UdsRequest::routine_control(step.sub_function(), routine.identifier()),
            },
            ROUTINE_CONTROL_CAPABILITY.to_string(),
        ),
    };
    Ok(PreparedUdsService {
        transaction: route.into_transaction(intent.safety_class(), capability_id, request, None),
        operation: intent.operation(),
        session_use: intent.session_use(),
    })
}

/// Compile the reading of one module behind a gateway (`ADR-0036`, amendment
/// of 2026-12-17). `resolution` is the gateway's own plan - the same one its
/// reads use - and `part_number` an identifier the data lists for the module
/// behind it, asked of the gateway first and of the module after, so that an
/// answer the gateway gave for itself is not taken for the module's.
pub fn prepare_sub_network_read(
    resolution: &DiagnosticEnvironmentResolution,
    node: SubNetworkNode,
    part_number: Option<&ReadableIdentifier>,
) -> Result<PreparedSubNetworkRead, PreparationError> {
    let gateway = DiagnosticTargetIdentity::family(node.gateway_family())?;
    let route = compile_route(resolution, gateway, None)?;
    let enter = UdsRequest::routine_start_for_node(GATEWAY_MODE_ROUTINE, node.address());
    Ok(PreparedSubNetworkRead {
        transaction: route.into_transaction(
            TransactionSafetyClass::ServiceRoutine,
            GATEWAY_MODE_CAPABILITY.to_string(),
            enter,
            None,
        ),
        node,
        leave: UdsRequest::routine_control(uds::ROUTINE_CONTROL_STOP, GATEWAY_MODE_ROUTINE),
        part_number: part_number.map(|entry| UdsRequest::read_data_by_identifier(entry.identifier)),
        fault_codes: UdsRequest::read_dtc_information(
            SUB_FUNCTION_REPORT_DTC_BY_STATUS_MASK,
            &[DtcStatusMask::FailedOrStored.byte()],
        ),
        gateway_said: Vec::new(),
    })
}

/// Everything a prepared UDS transaction takes from the plan, before the
/// request itself is chosen.
struct CompiledRoute {
    target: DiagnosticTargetIdentity,
    logical_network: String,
    physical_connector: String,
    physical_pins: Vec<u8>,
    backend_route: String,
    bitrate_bps: u32,
    protocol_family: String,
    addressing_mode: String,
    physical_request_id: CanId,
    expected_response_id: CanId,
    functional_request_id: Option<CanId>,
    capability_id: String,
    opening: Option<NetworkOpening>,
    provenance: ExecutionProvenance,
}

impl CompiledRoute {
    fn into_transaction(
        self,
        safety_class: TransactionSafetyClass,
        capability_id: String,
        request: UdsRequest,
        identifier: Option<ReadableIdentifier>,
    ) -> PreparedUdsTransaction {
        PreparedUdsTransaction {
            safety_class,
            target: self.target,
            logical_network: self.logical_network,
            physical_connector: self.physical_connector,
            physical_pins: self.physical_pins,
            backend_route: self.backend_route,
            bitrate_bps: self.bitrate_bps,
            protocol_family: self.protocol_family,
            addressing_mode: self.addressing_mode,
            physical_request_id: self.physical_request_id,
            expected_response_id: self.expected_response_id,
            functional_request_id: self.functional_request_id,
            capability_id,
            request,
            identifier,
            opening: self.opening,
            provenance: self.provenance,
        }
    }
}

/// The plan checked and its route taken: resolved, for this module, ISO
/// 14229 in an addressing mode this crate frames, every mandatory field
/// present, the identifiers valid for the declared width.
/// `required_capability` is the read-only capability a read must find in the
/// plan; a service passes `None`, because the plan's read capability does not
/// admit it and nothing in the knowledge base claims a module accepts a clear.
fn compile_route(
    resolution: &DiagnosticEnvironmentResolution,
    target: DiagnosticTargetIdentity,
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
    match (
        &target.diagnostic_implementation,
        &plan.diagnostic_implementation,
    ) {
        (Some(expected), Some(actual)) if expected != &actual.value => {
            return Err(PreparationError::TargetImplementationMismatch {
                expected: expected.clone(),
                actual: actual.value.clone(),
            })
        }
        (Some(_), None) => return Err(PreparationError::MissingDiagnosticImplementation),
        // A family target accepts any plan for the family; a family-level
        // plan is exactly what a family target asked for.
        _ => {}
    }
    if plan.protocol_family.value != UDS_PROTOCOL_FAMILY {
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
    if !SUPPORTED_ADDRESSING_MODES.contains(&plan.addressing_mode.value.as_str()) {
        return Err(PreparationError::UnsupportedAddressingMode(
            plan.addressing_mode.value.clone(),
        ));
    }

    let Some(can_id_format) = plan.can_id_format.as_ref() else {
        return Err(PreparationError::MissingCanIdFormat);
    };
    let can_id = |field, value| match can_id_format.value {
        CanIdFormat::Standard11Bit => u16::try_from(value)
            .ok()
            .and_then(|value| CanId::standard(value).ok())
            .ok_or(PreparationError::InvalidCanId { field, value }),
        CanIdFormat::Extended29Bit => {
            CanId::extended(value).map_err(|_| PreparationError::InvalidCanId { field, value })
        }
    };
    let physical_request_id = can_id("physical_request_id", plan.physical_request_id.value)?;
    let expected_response_id = can_id("physical_response_id", plan.physical_response_id.value)?;
    let functional_request_id = plan
        .functional_request_id
        .as_ref()
        .map(|field| can_id("functional_request_id", field.value))
        .transpose()?;

    let mut traces = BTreeMap::new();
    traces.insert(
        ProvenanceField::VehicleApplicability,
        plan.vehicle_applicability.evidence.clone(),
    );
    traces.insert(ProvenanceField::EcuFamily, plan.ecu_family.evidence.clone());
    if let Some(implementation) = &plan.diagnostic_implementation {
        traces.insert(
            ProvenanceField::DiagnosticImplementation,
            implementation.evidence.clone(),
        );
    }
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
    traces.insert(ProvenanceField::CanIdFormat, can_id_format.evidence.clone());
    traces.insert(
        ProvenanceField::PhysicalRequest,
        plan.physical_request_id.evidence.clone(),
    );
    traces.insert(
        ProvenanceField::ExpectedResponse,
        plan.physical_response_id.evidence.clone(),
    );
    if let Some(functional) = &plan.functional_request_id {
        traces.insert(
            ProvenanceField::FunctionalRequest,
            functional.evidence.clone(),
        );
    }
    traces.insert(
        ProvenanceField::Capability,
        plan.read_only_capability.evidence.clone(),
    );

    let opening = plan
        .network_opening
        .as_ref()
        .map(|field| {
            traces.insert(ProvenanceField::NetworkOpening, field.evidence.clone());
            NetworkOpening::parse(&field.value)
        })
        .transpose()?;

    Ok(CompiledRoute {
        target,
        logical_network: plan.logical_network.value.clone(),
        physical_connector: plan.physical_route.value.connector.clone(),
        physical_pins: plan.physical_route.value.pins.clone(),
        backend_route: plan.backend_route.value.route_id.clone(),
        bitrate_bps: plan.bitrate_bps.value,
        protocol_family: plan.protocol_family.value.clone(),
        addressing_mode: plan.addressing_mode.value.clone(),
        physical_request_id,
        expected_response_id,
        functional_request_id,
        capability_id: plan.read_only_capability.value.id.clone(),
        opening,
        provenance: ExecutionProvenance { traces },
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfflineExecutionSource {
    Simulator,
    Replay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionFixtureClass {
    Synthetic,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionFixtureProvenance {
    pub name: String,
    pub fixture_class: ExecutionFixtureClass,
}

/// What the module answered. A negative response is an answer, not a failure
/// of this crate, so it is a result carrying its code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UdsReadOutcome {
    DataByIdentifier {
        identifier: u16,
        data: Vec<u8>,
    },
    DtcReport(DtcStatusReport),
    /// What the module keeps of the one code it was asked about (`ADR-0052`).
    DtcRecords(DtcRecords),
    Negative(NegativeResponse),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UdsExecutionResult {
    pub source: OfflineExecutionSource,
    pub target: DiagnosticTargetIdentity,
    pub physical_request_id: CanId,
    pub responder: CanId,
    pub functional_request_id: Option<CanId>,
    pub request_payload: Vec<u8>,
    pub raw_diagnostic_response: Vec<u8>,
    pub outcome: UdsReadOutcome,
    pub environment_provenance: ExecutionProvenance,
    pub execution_fixture: ExecutionFixtureProvenance,
    pub completed_timestamp_us: u64,
}

#[derive(Debug)]
pub enum ExecutionError {
    Source(CanSourceError),
    IsoTp(isotp::IsoTpError),
    Uds(UdsError),
    UnexpectedResponder { expected: CanId, actual: CanId },
    Timeout,
    TruncatedIsoTp,
    InvalidFixtureName,
    NonSyntheticReplayFixture,
}

impl fmt::Display for ExecutionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(error) => write!(formatter, "{error}"),
            Self::IsoTp(error) => write!(formatter, "{error}"),
            Self::Uds(error) => write!(formatter, "{error}"),
            Self::UnexpectedResponder { expected, actual } => write!(
                formatter,
                "unexpected responder: expected {:#x}, got {:#x}",
                expected.value(),
                actual.value()
            ),
            Self::Timeout => formatter.write_str("offline diagnostic response timed out"),
            Self::TruncatedIsoTp => {
                formatter.write_str("offline CAN source ended during ISO-TP message")
            }
            Self::InvalidFixtureName => formatter.write_str("execution fixture name is empty"),
            Self::NonSyntheticReplayFixture => {
                formatter.write_str("replay fixture must be explicitly synthetic")
            }
        }
    }
}

impl std::error::Error for ExecutionError {}

impl From<CanSourceError> for ExecutionError {
    fn from(value: CanSourceError) -> Self {
        Self::Source(value)
    }
}

impl From<isotp::IsoTpError> for ExecutionError {
    fn from(value: isotp::IsoTpError) -> Self {
        Self::IsoTp(value)
    }
}

impl From<UdsError> for ExecutionError {
    fn from(value: UdsError) -> Self {
        Self::Uds(value)
    }
}

pub fn execute_simulator(
    transaction: &PreparedUdsTransaction,
    source: &mut SimulatorSource,
    fixture_name: impl Into<String>,
    timeout_us: u64,
) -> Result<UdsExecutionResult, ExecutionError> {
    let name = fixture_name.into();
    if name.trim().is_empty() {
        return Err(ExecutionError::InvalidFixtureName);
    }
    source.validate_expected_request_payload(transaction.encoded_payload())?;
    execute_source(
        transaction,
        source,
        OfflineExecutionSource::Simulator,
        ExecutionFixtureProvenance {
            name,
            fixture_class: ExecutionFixtureClass::Synthetic,
        },
        timeout_us,
    )
}

pub fn execute_replay(
    transaction: &PreparedUdsTransaction,
    source: &mut ReplaySource,
    timeout_us: u64,
) -> Result<UdsExecutionResult, ExecutionError> {
    if source.fixture().fixture_class != FixtureClass::Synthetic {
        return Err(ExecutionError::NonSyntheticReplayFixture);
    }
    let fixture = ExecutionFixtureProvenance {
        name: source.fixture().name.clone(),
        fixture_class: ExecutionFixtureClass::Synthetic,
    };
    execute_source(
        transaction,
        source,
        OfflineExecutionSource::Replay,
        fixture,
        timeout_us,
    )
}

/// Decode one complete response to a prepared read, for the offline sources
/// here and for the live backend alike. `Ok(None)` is ResponsePending: the
/// module is still working and the caller should keep waiting.
pub fn decode_response(
    transaction: &PreparedUdsTransaction,
    payload: &[u8],
) -> Result<Option<UdsReadOutcome>, ExecutionError> {
    let response = uds::parse_response(&transaction.request, payload)?;
    if let UdsResponse::Negative(negative) = &response {
        if negative.code == NegativeResponseCode::ResponsePending {
            return Ok(None);
        }
    }
    let outcome = match uds::typed_result(&transaction.request, response)? {
        TypedDiagnosticResult::ReadDataByIdentifier { identifier, data } => {
            UdsReadOutcome::DataByIdentifier { identifier, data }
        }
        TypedDiagnosticResult::ReadDtcInformation { sub_function, data } => match sub_function {
            SUB_FUNCTION_REPORT_DTC_BY_STATUS_MASK => {
                UdsReadOutcome::DtcReport(uds::decode_dtc_by_status_mask(&data)?)
            }
            SUB_FUNCTION_REPORT_DTC_SNAPSHOT | SUB_FUNCTION_REPORT_DTC_EXTENDED_DATA => {
                let records = uds::decode_dtc_records(&data)?;
                // The answer names the code it is about: it is the one asked.
                if transaction.request.as_bytes().get(2..5) != Some(&records.dtc.code[..]) {
                    return Err(ExecutionError::Uds(UdsError::CorrelationMismatch));
                }
                UdsReadOutcome::DtcRecords(records)
            }
            _ => return Err(ExecutionError::Uds(UdsError::CorrelationMismatch)),
        },
        TypedDiagnosticResult::Negative(negative) => UdsReadOutcome::Negative(negative),
        // The two request constructors cannot yield any other service;
        // anything else is an uncorrelated answer.
        _ => return Err(ExecutionError::Uds(UdsError::CorrelationMismatch)),
    };
    Ok(Some(outcome))
}

/// What the module answered to a service operation (`ADR-0036`). A
/// negative response is an answer, not a failure of this crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UdsServiceOutcome {
    /// The module cleared the group it was asked to clear.
    Cleared {
        group: u32,
    },
    /// The module answered a routine control: the step and the routine
    /// echoed, and the status record as the module wrote it.
    RoutineControlled {
        sub_function: u8,
        routine: u16,
        status: Vec<u8>,
    },
    Negative(NegativeResponse),
}

/// Decode one complete response to a prepared service, for the live backend.
/// `Ok(None)` is ResponsePending: the module is still working.
pub fn decode_service_response(
    service: &PreparedUdsService,
    payload: &[u8],
) -> Result<Option<UdsServiceOutcome>, ExecutionError> {
    let request = &service.transaction.request;
    let response = uds::parse_response(request, payload)?;
    if let UdsResponse::Negative(negative) = &response {
        if negative.code == NegativeResponseCode::ResponsePending {
            return Ok(None);
        }
    }
    let outcome = match uds::typed_result(request, response)? {
        TypedDiagnosticResult::ClearDiagnosticInformation { group } => {
            UdsServiceOutcome::Cleared { group }
        }
        TypedDiagnosticResult::RoutineControl {
            sub_function,
            routine,
            status,
        } => UdsServiceOutcome::RoutineControlled {
            sub_function,
            routine,
            status,
        },
        TypedDiagnosticResult::Negative(negative) => UdsServiceOutcome::Negative(negative),
        _ => return Err(ExecutionError::Uds(UdsError::CorrelationMismatch)),
    };
    Ok(Some(outcome))
}

/// What one step of a reading behind a gateway answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubNetworkAnswer {
    /// The gateway did what it was told: it started or stopped passing
    /// requests on, or took the session asked for.
    Done,
    /// The bytes of the part number, from the gateway or from the module.
    PartNumber(Vec<u8>),
    FaultCodes(DtcStatusReport),
    Negative(NegativeResponse),
}

/// Decode one complete answer of a reading behind a gateway, by the step it
/// answers. Of the sessions, whose requests are the live path's, it says
/// whether they were taken.
pub fn decode_sub_network_answer(
    read: &PreparedSubNetworkRead,
    step: SubNetworkStep,
    payload: &[u8],
) -> Result<SubNetworkAnswer, ExecutionError> {
    let Some(request) = read.request(step) else {
        return match step {
            SubNetworkStep::OpenSession | SubNetworkStep::CloseSession => {
                match uds::parse_message(payload)? {
                    UdsResponse::Positive(_) => Ok(SubNetworkAnswer::Done),
                    UdsResponse::Negative(negative) => Ok(SubNetworkAnswer::Negative(negative)),
                }
            }
            _ => Err(ExecutionError::Uds(UdsError::CorrelationMismatch)),
        };
    };
    let response = uds::parse_response(request, payload)?;
    match uds::typed_result(request, response)? {
        TypedDiagnosticResult::RoutineControl { .. } => Ok(SubNetworkAnswer::Done),
        TypedDiagnosticResult::ReadDataByIdentifier { data, .. } => {
            Ok(SubNetworkAnswer::PartNumber(data))
        }
        TypedDiagnosticResult::ReadDtcInformation { data, .. } => Ok(SubNetworkAnswer::FaultCodes(
            uds::decode_dtc_by_status_mask(&data)?,
        )),
        TypedDiagnosticResult::Negative(negative) => Ok(SubNetworkAnswer::Negative(negative)),
        _ => Err(ExecutionError::Uds(UdsError::CorrelationMismatch)),
    }
}

fn execute_source(
    transaction: &PreparedUdsTransaction,
    source: &mut impl CanFrameSource,
    execution_source: OfflineExecutionSource,
    execution_fixture: ExecutionFixtureProvenance,
    timeout_us: u64,
) -> Result<UdsExecutionResult, ExecutionError> {
    let required_kind = match execution_source {
        OfflineExecutionSource::Simulator => CanSourceKind::Simulator,
        OfflineExecutionSource::Replay => CanSourceKind::Replay,
    };
    debug_assert_eq!(source.source_kind(), required_kind);
    let mut reassembler = isotp::Reassembler::new();
    let mut window_start = None;
    let mut last_timestamp = None;

    while let Some(frame) = source.next_frame()? {
        if frame.route != transaction.backend_route {
            continue;
        }
        if frame.id != transaction.expected_response_id {
            return Err(ExecutionError::UnexpectedResponder {
                expected: transaction.expected_response_id,
                actual: frame.id,
            });
        }
        let start = *window_start.get_or_insert(frame.timestamp_us);
        if frame.timestamp_us.saturating_sub(start) > timeout_us {
            return Err(ExecutionError::Timeout);
        }
        if last_timestamp.is_some() {
            reassembler.expire(frame.timestamp_us, timeout_us)?;
        }
        last_timestamp = Some(frame.timestamp_us);
        let Some(payload) = reassembler.accept(&frame.data, frame.timestamp_us)? else {
            continue;
        };

        let Some(outcome) = decode_response(transaction, &payload)? else {
            // NRC 0x78: the module is still working. ISO 14229 restarts the
            // response timer on it, so the window restarts here.
            window_start = Some(frame.timestamp_us);
            reassembler = isotp::Reassembler::new();
            continue;
        };
        return Ok(UdsExecutionResult {
            source: execution_source,
            target: transaction.target.clone(),
            physical_request_id: transaction.physical_request_id,
            responder: transaction.expected_response_id,
            functional_request_id: transaction.functional_request_id,
            request_payload: transaction.encoded_payload().to_vec(),
            raw_diagnostic_response: payload,
            outcome,
            environment_provenance: transaction.provenance.clone(),
            execution_fixture,
            completed_timestamp_us: frame.timestamp_us,
        });
    }

    if reassembler.is_pending() {
        Err(ExecutionError::TruncatedIsoTp)
    } else {
        Err(ExecutionError::Timeout)
    }
}
