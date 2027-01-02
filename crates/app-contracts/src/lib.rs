//! Serializable contracts at the application-to-UI boundary.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[cfg(test)]
mod typescript;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdapterState {
    #[default]
    NoAdapter,
    AdapterDetected,
    Connecting,
    Connected,
    Error,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BoardCommunicationState {
    #[default]
    Unavailable,
    Pending,
    Verified,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InterfaceImplementationState {
    Available,
    UnsupportedByAdapter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VehicleValidationState {
    NotYetValidated,
    NotApplicable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdapterErrorCode {
    AdapterNotFound,
    AdapterSelectionRequired,
    AdapterAlreadyInUse,
    UnableToOpenAdapter,
    AdapterDisconnected,
    BoardCommunicationFailed,
    DiscoveryFailed,
    DisconnectFailed,
    /// The session already holds records of the other kind (bench or real);
    /// start a new session before switching (ADR-0020).
    SessionModeMismatch,
    /// The session is busy with the work the bench would be built from - the
    /// module survey - so the bench cannot be built now. Answered at once
    /// rather than waited out: waiting held the adapter with it, and the
    /// panel stood empty for the length of the survey (2026-09-18).
    SessionBusy,
    /// The interface's own: the call to connect the bench failed before the
    /// shell answered. The shell never sends it; it is here so that every
    /// code the panel can show is declared in one place.
    BenchFailed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdapterSummary {
    pub name: String,
    pub port: String,
    pub usb_vid: u16,
    pub usb_pid: u16,
    pub serial_number: Option<String>,
    pub driver: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct BoardInfoEvidence {
    pub response_command: String,
    pub raw_response_hex: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdapterInfo {
    pub name: String,
    pub connection_status: String,
    pub port: String,
    pub usb_vid: u16,
    pub usb_pid: u16,
    pub serial_number: Option<String>,
    pub transport: String,
    pub driver: Option<String>,
    pub backend: String,
    pub board_info: BoardInfoEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct VehicleInterfaceCapability {
    pub id: String,
    pub name: String,
    pub pins: String,
    pub nominal_bitrate: Option<u32>,
    pub hardware_confirmed: bool,
    pub fixture_tested: bool,
    pub implementation: InterfaceImplementationState,
    pub vehicle_validation: VehicleValidationState,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct UserFacingError {
    pub code: AdapterErrorCode,
    pub message: String,
    pub technical_details: Option<String>,
}

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdapterSnapshot {
    pub state: AdapterState,
    pub adapters: Vec<AdapterSummary>,
    pub selected_adapter_port: Option<String>,
    pub adapter: Option<AdapterInfo>,
    pub board_communication: BoardCommunicationState,
    pub capabilities: Vec<VehicleInterfaceCapability>,
    pub selection_required: bool,
    pub error: Option<UserFacingError>,
    pub vehicle_message: String,
    /// Serial devices of the adapter's own vendor that are not the adapter
    /// this application speaks to. Reported so that a person is told what is
    /// plugged in rather than told nothing; never opened, never connected.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub other_vendor_devices: Vec<AdapterSummary>,
    /// The bench scenario the session is connected on (ADR-0020): `0` is the
    /// healthy vehicle, any other number a picture of faults that number
    /// always paints. Absent unless the bench is what is connected.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub bench_scenario: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SupportedVehicleProfile {
    pub make: String,
    pub model: String,
    pub vehicle_program: String,
    pub model_year: u16,
    pub powertrain: String,
    pub module: String,
    pub ecu_target: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiagnosticState {
    Unavailable,
    Ready,
    Running,
    Succeeded,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiagnosticErrorCategory {
    AdapterNotFound,
    AdapterCommunicationFailed,
    UnsupportedVehicleProfile,
    CanConnectionFailed,
    NoResponseFromEcu,
    UnexpectedResponder,
    MalformedDiagnosticResponse,
    InternalFailure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiagnosticExecutionStage {
    Preparation,
    AdapterValidation,
    CanConnection,
    RequestTransmission,
    ResponseReception,
    IsoTpReassembly,
    DiagnosticDecode,
    Completed,
    /// The interface's own: the command to the shell failed, so no stage of
    /// the shell's is named. The shell never sends it; it is here so that
    /// every stage an error can carry is declared in one place.
    FrontendCommand,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticError {
    pub category: DiagnosticErrorCategory,
    pub message: String,
    pub technical_details: Option<String>,
    pub stage: DiagnosticExecutionStage,
}

impl DiagnosticError {
    /// The error in one line: its message, and the technical words behind it
    /// when there are any.
    pub fn words(&self) -> String {
        match &self.technical_details {
            // The technical words often begin with the same message (the
            // adapter's errors do); it is said once.
            Some(details) if details.starts_with(self.message.as_str()) => details.clone(),
            Some(details) if !details.is_empty() => format!("{}: {}", self.message, details),
            _ => self.message.clone(),
        }
    }
}

/// What the adapter did around one read (`ADR-0042`), written into every
/// read's record so a session file says how far a request got: whether the
/// transmit was acknowledged and with which status word, how many frames the
/// adapter delivered, what it said on its own, and how the close went. The
/// first two real-car sessions (2026-11-12) could show none of this.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdapterTrace {
    /// Outbound records the adapter acknowledged.
    pub transmits: u32,
    /// The status word of the last acknowledgement, as `0x00000100`.
    pub acknowledgement_status: Option<String>,
    /// That word's name in the vendor library's table (`ADR-0043`), as
    /// `eMsgQueued`; absent for a word the table does not have.
    #[serde(default)]
    pub acknowledgement_status_name: Option<String>,
    /// The firmware's words after that status, when it gave any.
    pub acknowledgement_message: Option<String>,
    /// From the write to the acknowledgement, in milliseconds.
    #[cfg_attr(test, ts(type = "number | null"))]
    pub acknowledgement_wait_ms: Option<u64>,
    /// Inbound records the adapter delivered while the route was open.
    #[cfg_attr(test, ts(type = "number"))]
    pub inbound_frames: u64,
    /// The adapter's own indications, and the last of them in words.
    pub indications: u32,
    pub last_indication: Option<String>,
    /// Answers to earlier commands that arrived late, and the last of them.
    pub stale_frames: u32,
    pub last_stale_frame: Option<String>,
    #[cfg_attr(test, ts(type = "number"))]
    pub dropped_frames: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub dropped_bytes: u64,
    /// The close's failure in words, when the route's close failed.
    pub close_error: Option<String>,
    /// The pass entries the channel got before it listened (`ADR-0043`), in
    /// words: format, status word and name, the word the answer carried.
    #[serde(default)]
    pub receive_filters: Vec<String>,
    /// The indications counted by their status word, in words
    /// (`ADR-0043`): `45 with 0x00000106 iMsgTxDone`.
    #[serde(default)]
    pub indications_by_status: Vec<String>,
    /// Which entries the channel listened behind (`ADR-0043`, amended
    /// 2026-11-30): `narrow` - the module's own identifier - or
    /// `everything`.
    #[serde(default)]
    pub receive_filter_mode: Option<String>,
    /// Why the pass-all pair was used after the narrow entry: refused, or
    /// no answer behind it. Absent when the narrow entry stood.
    #[serde(default)]
    pub narrow_fallback: Option<String>,
    /// How far an answer of several frames got before it broke off, and
    /// what asking once more brought (`ADR-0043`, amended 2026-12-15).
    /// Absent when every answer came whole.
    #[serde(default)]
    pub broken_answer: Option<String>,
    /// How many times the module said it was busy and had its question put
    /// again (`ADR-0043`, amended 2026-12-25). Absent when it never did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub busy_answers: Option<u32>,
    /// What was done to bring the adapter back and what it answered, step
    /// by step (`ADR-0043`, amended 2026-11-30, decision 12).
    #[serde(default)]
    pub recovery: Vec<String>,
    /// What the module was asked before the first request, where its bus
    /// wants that (NGI), and what came of it.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub network_opening: Option<String>,
    /// Milliseconds per stage (decision 13): the open, the entries, the
    /// wait for the module after the transmit was acknowledged, the close.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "number | null"))]
    pub stage_open_ms: Option<u64>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "number | null"))]
    pub stage_entries_ms: Option<u64>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "number | null"))]
    pub stage_wait_ms: Option<u64>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "number | null"))]
    pub stage_close_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticSnapshot {
    pub profile: SupportedVehicleProfile,
    pub operation_name: String,
    pub state: DiagnosticState,
    pub calibration_id: Option<String>,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticReport {
    pub schema_version: u16,
    pub application_version: String,
    pub os_name: String,
    pub os_version: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub timestamp_unix_ms: u64,
    pub session_id: String,
    pub execution_source: String,
    pub adapter_model: String,
    pub usb_vid: String,
    pub usb_pid: String,
    pub adapter_board_info_result: String,
    pub selected_vehicle_profile: SupportedVehicleProfile,
    pub ecu_target: String,
    pub logical_bus: String,
    pub physical_route: String,
    pub bitrate_bps: u32,
    pub protocol: String,
    pub request_id: String,
    pub expected_response_id: String,
    pub capability: String,
    pub request_payload: String,
    pub actual_responder: Option<String>,
    pub raw_diagnostic_response: Option<String>,
    pub decoded_result: Option<String>,
    pub timeout_or_error_category: Option<DiagnosticErrorCategory>,
    /// The error in words — the adapter's own status among them — where the
    /// read brought no answer; the category alone told the first real-car
    /// report nothing (2026-11-12).
    #[serde(default)]
    pub error_message: Option<String>,
    pub execution_stage: DiagnosticExecutionStage,
}

/// How much of the diagnostic data library the application holds.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LibraryState {
    /// Only the manifests built into the application.
    #[default]
    NotLoaded,
    Loaded,
    PartiallyLoaded,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ManifestFailure {
    pub file: String,
    pub message: String,
}

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub state: LibraryState,
    pub directory: Option<String>,
    pub manifests_loaded: u32,
    pub manifests_failed: u32,
    pub sources: u32,
    pub records: u32,
    pub failures: Vec<ManifestFailure>,
    pub message: String,
    /// Whose copy of the library this is, when it carries the owner's stamp.
    #[serde(default)]
    pub issue: Option<LibraryIssue>,
}

/// The stamp the owner puts on every library copy he hands out (`G4`): who
/// it was issued to, when, until when, a short code, and whether the copy
/// is what the owner signed. Since ADR-0019 the application loads a copy
/// only when `integrity` is `Matches`; otherwise the state is `Failed` and
/// this says why. The session report carries the issue of a loaded copy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LibraryIssue {
    pub issued_to: String,
    pub issued_on: String,
    pub issue_code: String,
    /// Inclusive last day of validity, `YYYY-MM-DD` UTC; empty on old stamps.
    #[serde(default)]
    pub valid_until: String,
    /// Days from today to `valid_until`; negative once expired or unknown.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "number"))]
    pub days_left: i64,
    #[serde(default)]
    pub issuer: String,
    /// The edition of the application this copy opens.
    #[serde(default)]
    pub edition: LibraryEdition,
    pub integrity: LibraryIssueIntegrity,
}

/// An edition of ProwlOne DX (`ADR-0047`, decision 4): what a copy of the
/// library opens beside the data. Its card says it, under its signature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LibraryEdition {
    #[default]
    Free,
    /// Everything there is: also what a tester's copy opens (the owner,
    /// 2026-12-31).
    Professional,
}

/// Something a copy of the library from the owner's server waits for
/// (`ADR-0050`): it is asked for by its SHA-256.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LibraryPart {
    /// As the library's contents name it: `programme/L319`.
    pub name: String,
    pub sha256: String,
    /// Bytes; nothing where only the contents will say it.
    #[cfg_attr(test, ts(type = "number"))]
    pub length: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LibraryIssueIntegrity {
    /// Every bundle's hash is the one the stamp names.
    Matches,
    /// A bundle differs from the stamp, or one is missing or added.
    Mismatch,
    /// No stamp file, but the data carries an issue code inside.
    StampRemoved,
    /// No stamp at all; the application refuses such a folder.
    NoStamp,
    /// A stamp without a signature: an older or a hand-made one.
    Unsigned,
    /// A signature no trusted key made, or one over other fields.
    BadSignature,
    /// Signed and matching, but past its `valid_until`.
    Expired,
}

/// What the user states about the vehicle, in the terms the SDD-derived
/// knowledge is qualified by. Until VIN decoding exists this is typed in.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct VehicleContextInput {
    pub vehicle_program: String,
    pub model_year: Option<u16>,
    pub powertrain: Option<String>,
    pub variant: Option<String>,
    pub market: Option<String>,
    /// SDD's own model-year breakpoint marker, such as `MY10`.
    pub year_breakpoint: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RouteStatus {
    Reachable,
    /// A route exists on paper only: its binding is an unverified research
    /// hypothesis that a first read-only request confirms or refutes.
    Hypothesis,
    Indeterminate,
    Conflict,
    NotApplicable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModuleApplicability {
    Applicable,
    InsufficientContext,
    InsufficientEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RouteSummary {
    pub status: RouteStatus,
    /// Why the route is not usable, one line per unresolved or conflicting
    /// fact, in the resolver's words. Empty when reachable.
    pub reasons: Vec<String>,
}

/// Who SDD qualified a readable identifier to (ADR-0022, amended 2026-11-15):
/// `Vehicle` when a record behind it names a programme, a year marker, an
/// engine or a sub-type; `Module` when every record names the module type
/// alone. Older session files carry no mark and read as `Module`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "lowercase")]
pub enum IdentifierQualification {
    #[default]
    Module,
    Vehicle,
    /// SDD's generic formatting, qualified to no module and no car
    /// (`ADR-0044`): offered to every module as SDD offers it, and the
    /// module declines what it does not hold.
    Generic,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ReadableIdentifierSummary {
    pub identifier: String,
    pub parameters: Vec<String>,
    /// The same names in SDD's other languages, by SDD's code (`rus`): each
    /// list the length and order of `parameters`, English where the pack
    /// lacks a name (`ADR-0034`, amended 2026-10-03).
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<crate::typescript::StringListMap>", optional))]
    pub parameter_texts: BTreeMap<String, Vec<String>>,
    /// Whether the catalogue reads this identifier as a quantity: a parameter
    /// with a real unit (not `int`), a scaling, and no enumerated states - a
    /// number a person watches, as engine speed or a voltage is, where a
    /// switch reading Inactive/Active is a state. States, raw counts, texts
    /// and blocks are offered too, under "everything" (2026-09-19).
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub quantity: bool,
    /// Who SDD qualified it to: the car, or the module type alone
    /// (ADR-0022, amended 2026-11-15).
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub qualification: IdentifierQualification,
    /// Whether it holds what the module is rather than what it measures: a
    /// text such as a part number or a version, or a block of the car's
    /// configuration. Read once, on a page of its own; not a value to watch.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub passport: bool,
    /// Each parameter's unit, SDD's code (`kph`), in the order of
    /// `parameters`; empty where the catalogue states none.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub units: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ModuleSurveyEntry {
    pub ecu_family: String,
    /// SDD's own name for the module family in English, when the loaded
    /// data has one.
    pub name: Option<String>,
    /// The same name in every language the loaded data has, by SDD's
    /// language code (`eng`, `rus`, `deu`, …).
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, string>"))]
    pub names: BTreeMap<String, String>,
    pub applicability: ModuleApplicability,
    pub logical_network: Option<String>,
    pub request_id: Option<String>,
    pub response_id: Option<String>,
    pub backend_route: Option<String>,
    pub pins: Option<String>,
    pub bitrate_bps: Option<u32>,
    pub protocol: Option<String>,
    /// Weakest validation state of the route's facts, as the resolver reports
    /// it, such as `SOURCE_BACKED` or `UNVERIFIED`.
    pub route_validation: String,
    pub identifier_read: RouteSummary,
    pub dtc_read: RouteSummary,
    pub readable_identifiers: Vec<ReadableIdentifierSummary>,
    /// The self tests the data declares for this module on this car
    /// (`ADR-0032`); listed, never run.
    #[serde(default)]
    pub self_tests: Vec<SelfTestSummary>,
    /// What the data declares this module will accept on this car
    /// (`ADR-0035`): identifiers it takes a value for, identifiers it lets
    /// be driven, routines it can run. Listed, never sent.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub accepted_operations: Vec<AcceptedOperationSummary>,
    /// The gateway in front of the module's sub-network, as SDD states it
    /// (`ADR-0039`); none for a module on a main bus.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub gateway: Option<GatewaySummary>,
    /// The platform document's `<fitment>` for this module on this car,
    /// verbatim: `mandatory`, `optional` or `dealer`; none where the data
    /// states none or its rows disagree. SDD draws a silent `optional`
    /// module as not fitted, not as a fault.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub fitment: Option<String>,
    /// The module SDD connects this one through before it reads it, and the
    /// method it runs there (`<method type="connect">`): the VIM through the
    /// BCM, for one. This read-only stage sends no such command, so the
    /// module's silence is expected and is not drawn as a fault.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub wake: Option<WakeSummary>,
}

/// How SDD reaches a module that answers nothing until another module
/// connects it (`<method type="connect">`): knowledge about why it is
/// silent, never an instruction to wake it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WakeSummary {
    /// The module SDD runs the method through, as SDD names it: `BCM_SYSTEM_A`.
    pub module: String,
    /// The method's name, verbatim: `VIM_CONNECT_01`.
    pub method: String,
}

/// The gateway in front of a sub-network, as the platform document states
/// it (`ADR-0039`): knowledge about why a module is or is not reached,
/// never an instruction to reach it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GatewaySummary {
    /// The main bus the sub-network hangs off, such as `CAN_MS`.
    pub main_net: Option<String>,
    /// The sub-network's own name, such as `SUB_MOST`.
    pub sub_net: Option<String>,
    /// The module that fronts it, as SDD names it: `ACM_SYSTEM_A`.
    pub module: String,
    /// SDD's way through it: `NETWORK_ADDRESSED`, `ROUTINE_CONTROL` or
    /// `NGI_NETWORK_ADDRESSED`.
    pub access_method: String,
    /// The numbers of an `enhanced` 29-bit layout where the bus declares
    /// one — `prefix=0x6F;main_net_mask=3;…` — and nothing where it does
    /// not. Recorded, not composed.
    pub layout: Option<String>,
    /// The same gateway as the survey lists it: `FCDIM`. Absent where the
    /// data names no such module on this car.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub gateway_family: Option<String>,
    /// The module's own address behind its gateway, as the data writes it:
    /// `0x86`. Such a module has no identifiers on a bus the adapter reaches.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub node_address: Option<String>,
}

/// How SDD runs a routine on this module, as the loaded data says it
/// (`ADR-0036`, amendment of 2026-12-19): what this product does too, and
/// nothing beside it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RoutineRunPlan {
    /// The diagnostic session it is run in: `01`, the default one, or `03`,
    /// the extended one opened for it and left after it.
    pub session: String,
    /// How long it is given, in milliseconds.
    pub time_ms: u32,
    /// The byte that follows the routine's number in its start, in hex.
    /// Absent where SDD sends none.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub start_option: Option<String>,
    /// How the first byte of its results is judged - `completion`, `state`
    /// or `any` - where SDD asks for results. Absent where it asks for none:
    /// the module's answer to the start is all there is.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub results: Option<String>,
    /// What SDD asks for before a reset and after it, in its own order (the
    /// third amendment of 2026-12-19). The person at the car does it: the
    /// product says it, and does not claim to have seen it done. Empty for
    /// the self test, which has a screen of its own.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub before: Vec<RoutineStep>,
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub after: Vec<RoutineStep>,
    /// When SDD says this reset is needed. Empty where its data does not say.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub occasions: Vec<RoutineOccasion>,
}

/// One thing SDD has done before a reset or after it (`ADR-0036`, the third
/// amendment of 2026-12-19).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoutineStep {
    /// The ignition on, the engine not running.
    IgnitionOn,
    IgnitionOff,
    GearPark,
    /// Ten seconds for the module to start.
    WaitTenSeconds,
    /// This module's fault codes cleared.
    ClearCodes,
    /// This module's fault codes read, to see what came back.
    ReadCodes,
}

/// When SDD says a reset is needed, in the screen it shows before it
/// (`ADR-0036`, the third amendment of 2026-12-19).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoutineOccasion {
    /// The engine oil was changed.
    OilChanged,
    /// The gearbox oil was changed, or the gearbox was replaced and its
    /// module kept.
    GearboxOilChanged,
    ParticulateFilterReplaced,
    FilterPressureSensorReplaced,
    /// The hot film air mass meter or another part of the injection.
    InjectionPartsReplaced,
    /// The water was drained from the fuel system by hand.
    WaterDrained,
    /// The short circuit the module's code tells of was found and mended.
    ShortCircuitMended,
    /// The adaptive headlamps' warning lamp is lit.
    HeadlampWarningLit,
    /// All of them.
    BrakeDiscsReplaced,
    BatteryReplaced,
    RefrigerantCircuitOpened,
    /// The air conditioning unit was replaced, or the system recharged.
    AirConditioningServiced,
    HighPressurePumpReplaced,
}

/// Why a routine this product knows is not run on this module (`ADR-0036`,
/// amendment of 2026-12-19). Each is SDD's own data speaking, and the
/// interface says it in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoutineWithheld {
    /// SDD opens the module's security before it runs this one, and this
    /// product opens no module's security.
    ProtectedAccess,
    /// The module has the routine, and the loaded data does not say how SDD
    /// runs it.
    NoProcedure,
    /// SDD runs it in several ways, told apart by something the car's
    /// description does not say.
    SeveralWays,
    /// The ways differ by engine, and this car's engine is not stated.
    EngineNotStated,
    /// This copy of the library was issued before a copy held how SDD runs a
    /// routine, or whether SDD's menu offers it: it is the copy that does
    /// not say, and not SDD.
    LibraryOlder,
    /// SDD has the procedure and does not offer it on this car: no item of
    /// the car's menu runs it, or the items that do ask for another engine
    /// or another configuration than this car's (amendment of 2026-12-19,
    /// the second).
    NotOffered,
    /// SDD runs it on this car only as one step of a larger procedure - the
    /// seat's reset before its calibration - and this product does not run
    /// that procedure yet (the third amendment of 2026-12-19).
    PartOfProcedure,
    /// Whether SDD offers it on this car, or which of its ways is this
    /// car's, is said by the car's configuration, and the configuration has
    /// not been read in this session.
    ConfigurationNotRead,
}

/// One operation a module declares it will accept (`ADR-0035`). It is
/// knowledge, not an offer: this product lists these and sends none of
/// them. Every field is SDD's own, and the safety class is the one the
/// operation would carry if a later decision ever allowed it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AcceptedOperationSummary {
    /// `WRITE` for a value the module takes, `CONTROL` for an output it
    /// lets be driven, `ROUTINE` for a procedure it runs itself.
    pub kind: String,
    /// The identifier, as SDD writes it: `0x0200`.
    pub identifier: String,
    /// SDD's own name for it, where the data carries one.
    pub name: Option<String>,
    /// The diagnostic service that would carry it — `0x2E`, `0x2F`, `0x31`.
    pub service: Option<String>,
    /// The diagnostic sessions it requires, as bare numbers: `03`.
    #[serde(default)]
    pub sessions: Vec<String>,
    /// The security level standing in front of it, where SDD names one.
    /// Absent means SDD names none, not that none exists on the car.
    pub security: Option<String>,
    /// For a routine: the kind of the reviewed table's line this
    /// declaration matches by identifier and name (`ADR-0036`, amendment
    /// of 2026-11-28) - `LEARNED_VALUES`, `COUNTER` or `RECORD` - and so
    /// the product runs it inside the service mode. None where it does
    /// not; the self test is offered through its own list.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub runnable: Option<String>,
    /// For a routine of the reviewed table: what its line does -
    /// `LEARNED_VALUES`, `COUNTER` or `RECORD` - whether or not it is run
    /// here (`runnable` says that): what a person is told a reset that is not
    /// run would have been.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub line_kind: Option<String>,
    /// For a routine of the reviewed table: the other names SDD's documents
    /// for this car give the same number, where one of the names is not in
    /// the table (`ADR-0036`, amendment of 2026-12-15). One number is one
    /// command, so a number of two meanings is listed and not run.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub other_names: Vec<String>,
    /// For a runnable routine: how SDD runs it on this module.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub run: Option<RoutineRunPlan>,
    /// For a routine of the reviewed table that is not runnable here: why.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub withheld: Option<RoutineWithheld>,
    /// For a routine: how long SDD says it may run, and whether it may be
    /// restarted while it is running.
    pub max_run_time: Option<String>,
    pub restart_while_running: Option<String>,
    /// The class this operation would carry: `PERSISTENT_CHANGE` for a
    /// write, `VOLATILE_CONTROL` for a control, `SERVICE_ROUTINE` for a
    /// routine. Stage 1 sends none of the three, and the row says so.
    pub safety_class: String,
}

/// A sentence in the languages the interface speaks, by SDD's codes for them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ProcedureWording {
    pub eng: String,
    pub rus: String,
    pub ukr: String,
}

/// Who does a step of a service procedure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProcedureStepBy {
    You,
    Block,
    Program,
}

/// What a step of a service procedure is. Those the window has words of its
/// own for come first; the rest carry theirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProcedureStepKind {
    IgnitionOn,
    IgnitionOff,
    EngineRun,
    EngineOff,
    GearPark,
    /// The battery is measured: `volts` is the least it may be.
    Voltage,
    ClearCodes,
    ReadCodes,
    Wait,
    /// One of these sentences is shown, by what the module answered.
    OneOf,
    Text,
    /// The person answers, and goes one of `options`.
    Choice,
    Routine,
    Output,
    Write,
    Read,
    /// A value is shown until the person sees what was waited for.
    Watch,
    Restart,
    Message,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProcedureAnswer {
    Yes,
    No,
}

/// One way on from a choice: words of its own, or a plain yes or no. With no
/// steps it leads straight to the step after the choice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ProcedureOptionSummary {
    pub label: Option<ProcedureWording>,
    pub answer: Option<ProcedureAnswer>,
    pub steps: Vec<ProcedureStepSummary>,
}

/// One step of a service procedure (`ADR-0051`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ProcedureStepSummary {
    pub by: ProcedureStepBy,
    pub kind: ProcedureStepKind,
    /// The module that does it, or that it is done to.
    pub ecu_family: Option<String>,
    /// The longest it may take.
    pub seconds: Option<u32>,
    pub volts: Option<String>,
    /// The module is unlocked for it first, which this product does not do.
    pub protected: bool,
    /// `0x0406`: which routine of the module it is, so that the list of the
    /// module's routines can point at the procedure one of them is part of.
    pub routine: Option<String>,
    pub text: Vec<ProcedureWording>,
    pub options: Vec<ProcedureOptionSummary>,
}

/// One of SDD's service procedures, whole and in words (`ADR-0051`): to be
/// read. This product runs none of them, and nothing here is a request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ServiceProcedureSummary {
    /// The record it is kept under: the row's name in the window.
    pub id: String,
    pub title: ProcedureWording,
    /// The system of the car it is listed under.
    pub group: ProcedureWording,
    /// The modules its steps are done by, in the order of the steps.
    pub ecu_families: Vec<String>,
    /// How many steps there are on the longest way through.
    pub length: u32,
    /// What it is for, and after which work.
    pub why: Vec<ProcedureWording>,
    pub steps: Vec<ProcedureStepSummary>,
    /// What to do where it did not go well.
    pub fails: Vec<ProcedureWording>,
    /// There are more ways to fail than belong in a list: the procedure
    /// names the one it met.
    pub many_fails: bool,
}

/// The service procedures of the car described (`ADR-0051`), with what is
/// known of it: its engine and, once read, its configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ServiceProcedureList {
    pub procedures: Vec<ServiceProcedureSummary>,
    /// How many more there are that the engine decides, and which engine the
    /// car has is not stated.
    pub waiting_for_engine: u32,
    /// Some of those listed are for equipment the car may not have: its
    /// configuration would say, and has not been read.
    pub by_configuration: bool,
}

// ---------------------------------------------------------------------------
// From what the driver complains of to what to look at first (ADR-0053).
// ---------------------------------------------------------------------------

/// One fault code the check found, as SDD's rules ask of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct HeldFaultCode {
    pub ecu_family: String,
    /// `P0235-94`.
    pub code: String,
    /// The status byte the module gave with it, where it gives one.
    pub status: Option<u8>,
}

/// What the search for a cause goes by: the car, its codes and what the
/// driver complains of. Everything of it is known already; nothing is asked
/// of the car.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CauseRequest {
    pub context: VehicleContextInput,
    /// The car's own number: some of the advice is for a run of numbers, and
    /// the number says the market.
    pub vin: Option<String>,
    pub codes: Vec<HeldFaultCode>,
    /// The complaints chosen, by their numbers.
    pub complaints: Vec<String>,
}

/// What the causes of the codes are asked by: the car and its codes
/// (`ADR-0054`). Nothing is asked of the car.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FaultCausesRequest {
    pub context: VehicleContextInput,
    pub codes: Vec<HeldFaultCode>,
}

/// What may be wrong where the car keeps those codes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FaultCausesList {
    /// One list for every code of the request, in its order: empty where the
    /// data has no word of it on this car.
    pub codes: Vec<Vec<ProcedureWording>>,
}

/// What is drawn live of a car is asked by: the car, and those of its modules
/// that answered (`ADR-0061`). Nothing is asked of the car.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LiveListsRequest {
    pub context: VehicleContextInput,
    pub ecu_families: Vec<String>,
}

/// One value to look at where the car keeps a code, by the names it is offered
/// under in its module's list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CodeLiveValue {
    pub ecu_family: String,
    pub identifier: String,
    pub parameter: String,
    /// A quantity or a count, and not one of a few states.
    pub is_measured: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CodeLiveValues {
    /// Without a failure type: `P0087`.
    pub code: String,
    /// What is measured first, then the states, each in SDD's order.
    pub values: Vec<CodeLiveValue>,
}

/// What one module may be read by on this car, by the catalogue and by SDD's
/// live list, and what of it is looked at with its fault codes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ModuleLiveList {
    pub ecu_family: String,
    pub identifiers: Vec<ReadableIdentifierSummary>,
    pub codes: Vec<CodeLiveValues>,
    /// So many numbers more it may be asked for, once (`ADR-0064`).
    pub beyond: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LiveLists {
    /// Those of the request that are read by identifier.
    pub modules: Vec<ModuleLiveList>,
}

// ---------------------------------------------------------------------------
// What a module knows beyond its list (ADR-0064): SDD reads more of the same
// module in other cars like this one, and only the module can say whether it
// has it here too. Asked once, when the person asks. Read only.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct BeyondRequest {
    pub ecu_family: String,
    pub context: VehicleContextInput,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BeyondState {
    #[default]
    Idle,
    Running,
    Finished,
}

/// Why a module was not asked to the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BeyondEnd {
    /// Another module was asked, or a check took the cable.
    GaveWay,
    /// It fell silent.
    Silent,
    /// The cable is gone.
    Lost,
}

/// One number a module has beyond its list, with all that stands in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct BeyondAnswer {
    pub identifier: ReadableIdentifierSummary,
    pub data_hex: String,
    /// In the order of `identifier.parameters`.
    pub values: Vec<DecodedParameterSummary>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct BeyondSnapshot {
    pub state: BeyondState,
    pub ecu_family: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub started_unix_ms: u64,
    pub planned: u32,
    pub asked: u32,
    pub answers: Vec<BeyondAnswer>,
    /// It has none of so many.
    pub refused: u32,
    /// So many it has and does not give as the car stands.
    pub not_now: u32,
    /// So many it answered otherwise than SDD says: what stands in them is
    /// not known, and is not told.
    pub otherwise: u32,
    pub unanswered: u32,
    pub ended: Option<BeyondEnd>,
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
}

/// One complaint SDD has something to say to on this car.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ComplaintSummary {
    pub id: String,
    pub phrase: ProcedureWording,
    /// The codes of the request that concern it, by their places there.
    pub codes: Vec<u32>,
    /// A code of the car speaks of this very complaint, and not only of the
    /// system it belongs to.
    pub by_code: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ComplaintGroup {
    pub title: ProcedureWording,
    pub complaints: Vec<ComplaintSummary>,
}

/// The complaints to choose from on the car described, by the systems of the
/// car, in SDD's order. Empty where the loaded data has none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ComplaintChoice {
    pub groups: Vec<ComplaintGroup>,
}

/// What an advice is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CauseKind {
    /// A part or a circuit, or a whole check of SDD's that this product makes
    /// ([`CauseAdvice::page`]).
    Check,
    /// A bulletin or a service message of the maker's, by its number.
    Bulletin,
    /// A guide of the maker's.
    Guide,
    /// One of the service procedures ([`CauseAdvice::procedure`]).
    Service,
    /// One of the self tests ([`CauseAdvice::self_test`]).
    SelfTest,
    /// A code itself: what it means is what there is to go by.
    Code,
}

/// How soon SDD would look at it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CauseTurn {
    First,
    Next,
    General,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CauseSelfTest {
    pub ecu_family: String,
    pub test_id: String,
}

/// One of SDD's own checks this product makes on a page of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CheckPage {
    /// The engine's own stops and starts (`ADR-0055`).
    StopStart,
    /// The misfires of each cylinder (`ADR-0056`).
    Misfire,
    /// What the automatic gearbox has learned (`ADR-0057`).
    Gearbox,
    /// The mixture the engine burns (`ADR-0058`).
    FuelTrim,
    /// The fluid a diesel's exhaust is cleaned with (`ADR-0059`).
    AdBlue,
    /// What set the alarm off (`ADR-0065`): SDD's rules send nobody to it.
    AlarmMemory,
}

/// One thing to look at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CauseAdvice {
    pub kind: CauseKind,
    pub turn: CauseTurn,
    /// Nothing for a code, for a self test and for a check SDD's rules do not
    /// name: the window has the name of the code, of the module and of its own
    /// page already.
    pub title: Option<ProcedureWording>,
    /// The number of the maker's document.
    pub number: Option<String>,
    /// The codes it is here because of, by their places in the request; none
    /// where the complaint alone brings it.
    pub codes: Vec<u32>,
    /// The service procedure it is, by its record.
    pub procedure: Option<String>,
    pub self_test: Option<CauseSelfTest>,
    /// The page that makes this very check, where this car has it.
    pub page: Option<CheckPage>,
    /// A module is unlocked for it, which this product does not do.
    pub protected: bool,
}

/// Something SDD would do itself and this product does not: a self test, or a
/// service function.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CauseNotDone {
    pub kind: CauseKind,
    pub title: ProcedureWording,
}

/// What to look at because of the complaints chosen, the likeliest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CauseList {
    /// The codes of the request that concern the complaints.
    pub codes: Vec<u32>,
    pub advice: Vec<CauseAdvice>,
    pub not_done: Vec<CauseNotDone>,
    /// How many more there are that the engine decides, and which engine the
    /// car has is not stated.
    pub waiting_for_engine: u32,
    /// Some of it is for equipment the car may not have: its configuration
    /// would say, and has not been read.
    pub by_configuration: bool,
}

/// One on-demand self test a module declares for this car (`ADR-0032`).
/// It is knowledge, not an operation: this product lists these and runs
/// none of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SelfTestSummary {
    /// SDD's own identifier for the test, as it writes it.
    pub test_id: String,
    /// SDD's own name for the test.
    pub name: String,
    /// How long the test runs, and how long the tester waits, in
    /// milliseconds, where SDD states them.
    pub time_ms: Option<u32>,
    pub timeout_ms: Option<u32>,
    /// What SDD tells whoever runs it, line by line, for this car. Empty
    /// when the data carries no screen for it.
    pub description: Vec<String>,
    /// The same lines in SDD's other languages, by SDD's language code, each
    /// list the same length and order as `description` (`ADR-0034`). Empty
    /// until the ODST pack in another language is ingested; the words are
    /// SDD's own either way.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, Array<string>>"))]
    pub description_texts: BTreeMap<String, Vec<String>>,
    /// SDD's own model-year markers for this test, as the data writes them
    /// (`MY10`, `MY02_5`, `BASE`). Shown rather than matched: the marker
    /// sits on a dimension this session does not state, so the list is what
    /// the data does not rule out for this car, not what it confirms.
    #[serde(default)]
    pub model_years: Vec<String>,
    /// How SDD runs the test on this module, where it can be run.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub run: Option<RoutineRunPlan>,
    /// Why it cannot, where SDD's own way of running it is closed to this
    /// product.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub withheld: Option<RoutineWithheld>,
    /// The class every one of these carries: `SERVICE_ROUTINE`. Stage 1
    /// runs none of them, and the row says so.
    pub safety_class: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct VehicleSurveySnapshot {
    pub context: VehicleContextInput,
    pub modules: Vec<ModuleSurveyEntry>,
    pub reachable: u32,
    pub hypothesis: u32,
    pub unreachable: u32,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CaptureState {
    Idle,
    Completed,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CaptureIdCount {
    pub id: String,
    pub extended: bool,
    pub count: u32,
}

/// What a listen-only capture established: counts, never an inference about
/// which vehicle bus was heard. The verdict says so in words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CaptureSnapshot {
    pub state: CaptureState,
    pub route_id: String,
    pub pins: String,
    pub bitrate_bps: Option<u32>,
    pub requested_seconds: u32,
    #[cfg_attr(test, ts(type = "number"))]
    pub listened_ms: u64,
    pub frames: u32,
    pub frames_per_second: u32,
    pub distinct_ids: u32,
    pub standard_frames: u32,
    pub extended_frames: u32,
    #[cfg_attr(test, ts(type = "number"))]
    pub dropped_frames: u64,
    pub truncated: bool,
    pub top_ids: Vec<CaptureIdCount>,
    pub verdict: String,
    pub error: Option<String>,
    pub capture_available: bool,
    /// Heard on the bench, not on a car (ADR-0020): every count is synthetic.
    #[serde(default)]
    pub synthetic: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModuleReadState {
    Idle,
    Succeeded,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModuleReadKind {
    FaultCodes,
    Identifier,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ModuleReadRequest {
    pub ecu_family: String,
    pub kind: ModuleReadKind,
    /// Hexadecimal identifier such as `0x1945`; only for `Identifier` reads.
    pub identifier: Option<String>,
    pub context: VehicleContextInput,
}

/// The clear of one module's fault codes (`ADR-0036`, stage 2 step 1): the
/// first operation of this product that changes what a module holds. Offered
/// only in the service mode, for a module whose codes were read in this
/// session, after the person's confirmation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DtcClearRequest {
    pub ecu_family: String,
    pub context: VehicleContextInput,
    /// The link to the car the person confirmed this on: the `link` of the
    /// read the window showed them (the re-audit of 2026-12-22, finding
    /// 01). The core sends nothing once the cable is on another link.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "number"))]
    pub link: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DtcClearState {
    Idle,
    /// The module accepted the clear.
    Cleared,
    /// The module answered, and the answer was a refusal.
    Refused,
    /// Nothing was cleared: the operation could not be prepared, or its
    /// request did not leave the adapter.
    Failed,
    /// The request may have reached the module and no answer came, or none
    /// it could be read by: whether it cleared is not known until the module
    /// is read again (the re-audit of 2026-12-22, finding 01).
    Unknown,
}

/// What the clear came to, for the panel and the record (`ADR-0036`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DtcClearSnapshot {
    pub state: DtcClearState,
    pub ecu_family: String,
    /// `DTC_CLEAR`.
    pub operation: String,
    /// `SERVICE_ROUTINE`.
    pub safety_class: String,
    pub route_id: String,
    pub route_validation: String,
    pub protocol: String,
    /// The diagnostic session the module answered in - `0x01` or `0x03` -
    /// or none on a serial line, which has no sessions.
    pub session: Option<String>,
    pub request_hex: String,
    pub raw_response_hex: Option<String>,
    /// The module's refusal, in the protocol's own word for it.
    pub refusal: Option<String>,
    /// The codes the module held when they were read in this session,
    /// before the clear: what the clear erased, kept.
    pub codes_before: Vec<DtcSummary>,
    /// What the module answered when its codes were read again after the
    /// clear; `None` until that read has happened.
    pub codes_after: Option<Vec<DtcSummary>>,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

/// A run of a routine a module declares (`ADR-0036`, step 2): the
/// on-demand self test first. The request names the module, the test as
/// the ODST pack names it, and the car.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RoutineRunRequest {
    pub ecu_family: String,
    /// The test's identifier in the ODST pack: `202` for the self test;
    /// empty for a reset.
    pub test_id: String,
    /// A reset of the reviewed table (`ADR-0036`, amendment of
    /// 2026-11-28): the routine identifier as the index writes it,
    /// `0x4013`. None for the self test.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub routine: Option<String>,
    pub context: VehicleContextInput,
    /// The link to the car the person confirmed this on: the `link` of the
    /// read the window showed them (the re-audit of 2026-12-22, finding
    /// 01). The core sends nothing once the cable is on another link.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "number"))]
    pub link: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoutineRunState {
    Idle,
    /// Started and accepted; the session is held while the routine runs.
    Running,
    /// The routine was accepted and has had its time: its results are in,
    /// where SDD asks for any, and its time has run out where it asks for
    /// none.
    Completed,
    /// The module refused the start, by name.
    Refused,
    /// The person stopped it.
    Stopped,
    /// The module gave no result within the time the data allows.
    TimedOut,
    /// Not sent: the run could not be prepared, or its start did not leave
    /// the adapter; or the adapter failed under it.
    Failed,
    /// The start may have reached the module and no answer came, or the
    /// link to the car moved under the run: what the module did is not
    /// known (the re-audit of 2026-12-22, finding 01).
    Unknown,
}

/// What a routine's results say of it, read as SDD reads their first byte
/// (`ADR-0036`, amendment of 2026-12-19).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoutineVerdict {
    Passed,
    Failed,
    Aborted,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RoutineRunSnapshot {
    pub state: RoutineRunState,
    pub ecu_family: String,
    /// The routine: `0x0202` for the self test, the reset's identifier
    /// otherwise.
    pub routine: String,
    pub test_id: String,
    /// SDD's own name for the test or the reset.
    pub test_name: String,
    /// What the routine does, by the reviewed table: `SELF_TEST`,
    /// `LEARNED_VALUES`, `COUNTER` or `RECORD`.
    #[serde(default)]
    pub kind: String,
    /// Whether the data gives the routine a screen: the self test has one, a
    /// reset has none.
    #[serde(default)]
    pub screen: bool,
    /// `ROUTINE_RUN`.
    pub operation: String,
    /// `SERVICE_ROUTINE`.
    pub safety_class: String,
    pub route_id: String,
    pub route_validation: String,
    /// The diagnostic session the run was answered in.
    pub session: Option<String>,
    /// How long SDD gives the routine, and the longest it is waited for.
    pub time_ms: u32,
    pub timeout_ms: u32,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub started_unix_ms: Option<u64>,
    #[cfg_attr(test, ts(type = "number"))]
    pub elapsed_ms: u64,
    /// The routine status record the module answered with, as bytes.
    pub result_hex: Option<String>,
    /// What its results say of the routine, where SDD asks for them and
    /// judges them; none where it asks for none.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub verdict: Option<RoutineVerdict>,
    /// How many times the module gave no answer while the routine ran. A
    /// module busy with its own test can be silent, and the run goes on.
    #[serde(default)]
    pub unanswered: u32,
    /// The module's refusal, in the protocol's own word for it.
    pub refusal: Option<String>,
    /// The codes the module held before the run, as read of this car on the
    /// link the run went over; null where they were not read so, and then
    /// no code after the run is called new (the re-audit of 2026-12-22).
    #[serde(default)]
    pub codes_before: Option<Vec<DtcSummary>>,
    /// What the module answered when read again once the run had ended;
    /// null until then.
    #[serde(default)]
    pub codes_after: Option<Vec<DtcSummary>>,
    /// The codes after the run that were not there before: what the test
    /// logged.
    #[serde(default)]
    pub codes_found: Vec<DtcSummary>,
    /// Every exchange so far, request then answer, in hex.
    pub exchanges: Vec<(String, String)>,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DtcSummary {
    pub code: String,
    pub failure_type: String,
    /// The ISO 14229 status byte, in hex; empty where the module speaks a
    /// protocol that has none.
    pub status: String,
    /// Whether the fault is present now, where a protocol without that byte
    /// says so in its own way; absent where the byte says it, and where the
    /// module does not.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub present: Option<bool>,
    /// SDD's wording for the code, when the library holds it.
    pub description: Option<String>,
    /// `module` when the wording is scoped to the module read, `generic`
    /// when it is the programme-independent entry.
    pub description_scope: Option<String>,
    /// SDD's wording for the failure type byte, when the library holds it.
    pub failure_type_text: Option<String>,
    /// The same wording in every language the loaded data has, by SDD's
    /// language code.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, string>"))]
    pub failure_type_texts: BTreeMap<String, String>,
    /// Our own wording for the codes the standard defines, by interface
    /// language code; the English stays in `description`. Empty when the
    /// code has no wording of ours.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, string>"))]
    pub description_texts: BTreeMap<String, String>,
    /// SDD's own description in its other languages, by SDD's language code
    /// (`rus`), with the same scope as `description` (`ADR-0034`, amended).
    /// Empty for a library issued without the Russian pack.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, string>"))]
    pub description_data_texts: BTreeMap<String, String>,
    /// The help for this code on this car: possible causes, actions
    /// required, monitoring conditions, line by line as the screen shows it,
    /// in SDD's own English (`ADR-0034`).
    #[serde(default)]
    pub help: Vec<String>,
    /// The same screen in SDD's other languages, by SDD's language code
    /// (`rus`), each the same length and order as `help`; a line the other
    /// language's screen lacks keeps the English. Empty for a library issued
    /// without the Russian pack.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, Array<string>>"))]
    pub help_texts: BTreeMap<String, Vec<String>>,
    /// Why there is no help, when the reason is worth saying.
    #[serde(default)]
    pub help_note: Option<String>,
    /// The library may hold help for this code and it was not read: a library
    /// file's help is most of the file, and a check does not stop for it
    /// (`ADR-0048`, amended 2026-12-16). `DtcHelpRequest` brings it.
    #[serde(default)]
    pub help_pending: bool,
}

/// The help of one code, asked for when a person opens it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DtcHelpRequest {
    /// The code as its row says it, `U0241`.
    pub code: String,
    /// The failure type byte as its row says it, `87`; empty where the row has
    /// none.
    pub failure_type: String,
    pub ecu_family: String,
    pub context: VehicleContextInput,
}

/// What the library says of it: the three help fields of `DtcSummary`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DtcHelpSnapshot {
    pub help: Vec<String>,
    #[cfg_attr(test, ts(type = "Record<string, Array<string>>"))]
    pub help_texts: BTreeMap<String, Vec<String>>,
    pub help_note: Option<String>,
}

/// One decoded parameter of an identifier read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DecodedParameterSummary {
    pub name: String,
    /// The name in SDD's other languages, by SDD's code (`ADR-0034`,
    /// amended 2026-10-03).
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<crate::typescript::StringMap>", optional))]
    pub name_texts: BTreeMap<String, String>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub raw: Option<u64>,
    pub value: Option<String>,
    pub unit: Option<String>,
    /// SDD's name for the raw-count range, when the catalogue names it.
    pub state: Option<String>,
    /// The same state named in SDD's other languages (`ADR-0034`, amended
    /// 2026-10-03).
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<crate::typescript::StringMap>", optional))]
    pub state_texts: BTreeMap<String, String>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct MarkerEntry {
    pub marker: String,
    pub model_year_from: Option<u16>,
    pub model_year_to: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ProgrammeEntry {
    pub program: String,
    pub markers: Vec<MarkerEntry>,
    pub powertrains: Vec<String>,
    /// What SDD splits an engine into where it does — the naturally aspirated
    /// V8 of an X250 by displacement, for one — because those halves answer at
    /// different addresses. Empty when the programme's data splits nothing.
    #[serde(default)]
    pub variants: Vec<String>,
    /// The variants paired with each engine of the programme, so a card can
    /// offer the halves of the chosen engine and not another's: the 2.7 and
    /// 3.0 diesels of a Discovery 4 are no variants of its V8 (the first
    /// tester, 2026-11-12). One entry per engine, empty where the data
    /// splits that engine into nothing.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub variants_by_powertrain: Vec<PowertrainVariants>,
}

/// The variants SDD's data pairs with one engine of a programme.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PowertrainVariants {
    pub powertrain: String,
    pub variants: Vec<String>,
}

/// What one session has recorded so far and whether a report can be saved.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SessionReportSnapshot {
    pub captures: u32,
    pub module_reads: u32,
    pub calibration_reads: u32,
    /// Legislated OBD-II reads (ADR-0022, decision 7).
    #[serde(default)]
    pub standard_obd_reads: u32,
    /// Live read runs recorded whole, with their series (ADR-0022).
    #[serde(default)]
    pub live_read_runs: u32,
    /// Mileage surveys recorded whole (ADR-0024).
    #[serde(default)]
    pub mileage_surveys: u32,
    /// Module passports recorded whole (ADR-0027).
    #[serde(default)]
    pub module_passports: u32,
    /// Configuration reads recorded whole (ADR-0028).
    #[serde(default)]
    pub ccf_reads: u32,
    /// Battery readings recorded in this session (ADR-0030).
    pub battery_reads: u32,
    /// Clears of fault codes recorded in this session (`ADR-0036`).
    #[serde(default)]
    pub dtc_clears: u32,
    /// Routine runs recorded in this session (`ADR-0036`, step 2).
    #[serde(default)]
    pub routine_runs: u32,
    /// Readings of the modules behind a gateway recorded in this session
    /// (`ADR-0036`, amendment of 2026-12-17).
    #[serde(default)]
    pub sub_network_reads: u32,
    /// Readings of the airbags' module that hold a crash (`ADR-0060`): the
    /// file that is sent leaves them out unless the person says otherwise.
    #[serde(default)]
    pub crashes: u32,
    /// Searches for the car's number (`ADR-0049`).
    #[serde(default)]
    pub car_identifications: u32,
    /// Whether the service mode is on for this session (`ADR-0036`): the
    /// operations of stage 2 exist in the interface only while it is.
    #[serde(default)]
    pub service_mode: bool,
    pub report_available: bool,
    /// `bench` or `real`, once an adapter of either kind took part; a session
    /// is one or the other, never both (ADR-0020).
    #[serde(default)]
    pub mode: Option<String>,
}

/// One attribute SDD's VIN tables read off a VIN, by the table's own name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DecodedAttribute {
    pub name: String,
    pub value: String,
}

/// What SDD's VIN tables say about a VIN, and what they do not.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct VinDecodeSnapshot {
    /// The VIN as decoded: upper case, without spaces or hyphens.
    pub vin: String,
    /// Whether it is a VIN by format at all.
    pub valid: bool,
    pub message: String,
    pub decode_model: Option<u32>,
    /// Every decode model whose rules claim the VIN, in SDD's order.
    pub candidates: Vec<u32>,
    /// The programme, when the tables name it (`Model`).
    pub program: Option<String>,
    pub model_year: Option<u16>,
    pub attributes: Vec<DecodedAttribute>,
    pub table_version: Option<String>,
    /// The programme's engine code the decoded engine text points at, when
    /// it points at exactly one of them; the person confirms it on the card.
    /// Never a choice between two.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub suggested_powertrain: Option<String>,
    /// Likewise the variant, where the data splits that engine and the
    /// text names the displacement.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub suggested_variant: Option<String>,
}

// ---------------------------------------------------------------------------
// The car that names itself (ADR-0049): the search for the number of a car
// nobody has described yet.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CarIdentificationState {
    Idle,
    Running,
    Finished,
}

/// What one module asked for the car's number came back with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CarNumberOutcome {
    /// A VIN: the search ended here.
    Answered,
    /// The module is there and refused.
    Refused,
    /// The module is there and holds no VIN.
    NoNumber,
    /// Nobody answered at that address.
    Silent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CarNumberAsk {
    pub ecu_family: String,
    pub route_id: String,
    pub request_id: String,
    pub outcome: CarNumberOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CarIdentificationSnapshot {
    pub state: CarIdentificationState,
    /// How many modules the search may ask, and those it has asked so far.
    pub planned: u32,
    pub asks: Vec<CarNumberAsk>,
    pub vin: Option<String>,
    pub decoded: Option<VinDecodeSnapshot>,
    /// The car as the survey takes it. Absent where the number names no car
    /// of the loaded library: the person chooses then.
    pub vehicle: Option<VehicleContextInput>,
    /// The bench's car gave it.
    pub synthetic: bool,
    pub error: Option<DiagnosticError>,
}

/// What the loaded library can describe: the programmes SDD knows, their
/// breakpoint markers with derived model years, and the engines their data
/// is qualified by. Empty until a library with vehicle data is loaded.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct VehicleCatalogueSnapshot {
    pub programmes: Vec<ProgrammeEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ModuleReadSnapshot {
    pub state: ModuleReadState,
    pub ecu_family: String,
    pub operation: String,
    pub route_id: String,
    pub route_validation: String,
    pub request_hex: String,
    pub responder: Option<String>,
    pub raw_response_hex: Option<String>,
    pub data_hex: Option<String>,
    pub parameters: Vec<DecodedParameterSummary>,
    pub dtcs: Vec<DtcSummary>,
    /// The negative response code, when the module declined; a completed
    /// read, not a failure of the application.
    pub negative_response: Option<String>,
    pub pending_responses: u32,
    /// Whether the request got onto the bus: the adapter said the transmit
    /// completed, which takes another node's acknowledgement. Absent where
    /// nothing was transmitted or the read went over a K-line.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub request_reached_bus: Option<bool>,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
    /// The link to the car the read was made over (ADR-0036, amended
    /// 2026-12-22): a clear or a routine the person confirms on this read
    /// names it back, and goes out only while the cable is on that car.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "number"))]
    pub link: u64,
}

// ---------------------------------------------------------------------------
// The modules behind a gateway (ADR-0036, amendment of 2026-12-17): read one
// at a time through the gateway the data names, in the service mode, after
// one confirmation.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SubNetworkReadState {
    Idle,
    Running,
    Finished,
}

/// How far the reading of one module behind a gateway got.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SubNetworkOutcome {
    /// The module answered.
    Answered,
    /// The gateway passed the requests on and nobody answered them.
    Silent,
    /// The gateway did not pass them on, or nobody but the gateway is known
    /// to have refused them.
    NotPassedOn,
    /// The gateway itself did not answer, and was not commanded.
    GatewaySilent,
    /// The gateway's own part number came back: it answered for itself, and
    /// nothing is told of the module.
    GatewayAnswered,
    /// The gateway names the modules on its network, and this is none of
    /// them: it was not asked.
    NotListed,
    /// The reading did not get that far.
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SubNetworkReadRequest {
    /// The sub-network to read, as the data names it: `SUB_MOST`. What sits
    /// on it, behind which gateway and at which address is the data's word.
    pub sub_network: String,
    pub context: VehicleContextInput,
}

/// One module behind a gateway, as its reading left it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SubNetworkModuleRead {
    pub ecu_family: String,
    /// The gateway it was read through, as the survey lists it: `FCDIM`.
    pub gateway: String,
    /// The module's own address behind it: `0x86`.
    pub node_address: String,
    pub outcome: SubNetworkOutcome,
    /// Why the gateway did not pass the requests on, by the standard's name.
    pub refusal: Option<String>,
    pub part_number: Option<String>,
    pub gateway_part_number: Option<String>,
    /// Whether the part number tells this module from its gateway. Where one
    /// of the two is not known the fault codes may be the gateway's own.
    pub told_apart: bool,
    /// The fault codes, as every other module's are told.
    pub read: ModuleReadSnapshot,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SubNetworkReadSnapshot {
    pub state: SubNetworkReadState,
    /// The sub-network read, as the data names it.
    pub sub_network: String,
    pub operation: String,
    pub safety_class: String,
    pub route_validation: String,
    /// Modules planned, asked so far, and answered.
    pub planned: u32,
    pub asked: u32,
    pub answered: u32,
    /// The module being asked now.
    pub current: Option<String>,
    pub modules: Vec<SubNetworkModuleRead>,
    /// Why nothing was started, or why the run ended before its time.
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ModuleReadReport {
    pub schema_version: u16,
    pub application_version: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub timestamp_unix_ms: u64,
    pub session_id: String,
    pub execution_source: String,
    pub adapter_model: String,
    pub usb_vid: String,
    pub usb_pid: String,
    pub adapter_board_info_result: String,
    pub vehicle: VehicleContextInput,
    pub ecu_family: String,
    pub operation: String,
    pub logical_bus: String,
    pub backend_route: String,
    pub physical_route: String,
    pub bitrate_bps: Option<u32>,
    pub route_validation: String,
    pub protocol: String,
    pub request_id: String,
    pub expected_response_id: String,
    pub capability: String,
    pub request_payload: String,
    pub actual_responder: Option<String>,
    pub raw_diagnostic_response: Option<String>,
    pub decoded_result: Option<String>,
    pub pending_responses: u32,
    pub timeout_or_error_category: Option<DiagnosticErrorCategory>,
    /// The error in words — the adapter's own status among them — where the
    /// read brought no answer; the category alone told the first real-car
    /// report nothing (2026-11-12).
    #[serde(default)]
    pub error_message: Option<String>,
    /// What the adapter did around the read (`ADR-0042`), answered or not.
    #[serde(default)]
    pub adapter_trace: Option<AdapterTrace>,
    /// Where the time around the read went. Absent in a read that is part of
    /// a run, and in files from before 1.2.21.
    #[serde(default)]
    pub timing: Option<ReadTiming>,
    /// The codes a read of them brought, without SDD's help on each: the
    /// session's printed report names them from here (2026-12-26), and the
    /// history takes a K-line module's codes from here (2026-12-22). Absent
    /// on other reads, and in files written before.
    #[serde(default)]
    pub fault_codes: Option<Vec<DtcSummary>>,
    pub execution_stage: DiagnosticExecutionStage,
}

/// Three moments of one module read, by the computer's own clock: when the
/// command reached the application, when the request was ready to be sent,
/// when the answer was on the session's record. From one read's `recorded` to
/// the next one's `asked` is the window's time; to `ready`, the library's;
/// from there the cable's, whose stages are in the trace. The first tester's
/// files could not say which of the three a slow check was waiting for
/// (2026-12-17).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ReadTiming {
    #[cfg_attr(test, ts(type = "number"))]
    pub asked_unix_ms: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub ready_unix_ms: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub recorded_unix_ms: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The record of 1.2.6 read "CAN connection failed: CAN connection
    /// failed: …": the adapter's words begin with the message, and the
    /// message is said once.
    #[test]
    fn the_error_words_say_the_message_once() {
        let error = DiagnosticError {
            category: DiagnosticErrorCategory::CanConnectionFailed,
            message: "CAN connection failed".into(),
            technical_details: Some("CAN connection failed: transport read timed out".into()),
            stage: DiagnosticExecutionStage::CanConnection,
        };
        assert_eq!(
            error.words(),
            "CAN connection failed: transport read timed out"
        );
        let other = DiagnosticError {
            technical_details: Some("no response from ECU before timeout".into()),
            ..error
        };
        assert_eq!(
            other.words(),
            "CAN connection failed: no response from ECU before timeout"
        );
    }

    #[test]
    fn application_states_remain_small_and_explicit() {
        let states = [
            AdapterState::NoAdapter,
            AdapterState::AdapterDetected,
            AdapterState::Connecting,
            AdapterState::Connected,
            AdapterState::Error,
        ];
        assert_eq!(states.len(), 5);
    }

    #[test]
    fn vehicle_validation_is_independent_from_implementation() {
        let capability = VehicleInterfaceCapability {
            id: "hs-can".to_owned(),
            name: "HS-CAN".to_owned(),
            pins: "6/14".to_owned(),
            nominal_bitrate: Some(500_000),
            hardware_confirmed: true,
            fixture_tested: true,
            implementation: InterfaceImplementationState::Available,
            vehicle_validation: VehicleValidationState::NotYetValidated,
        };

        assert_eq!(
            capability.implementation,
            InterfaceImplementationState::Available
        );
        assert_eq!(
            capability.vehicle_validation,
            VehicleValidationState::NotYetValidated
        );
    }
}

// ---------------------------------------------------------------------------
// The legislated OBD-II services (ADR-0022, decision 7)
// ---------------------------------------------------------------------------

/// Which legislated service to ask for. Two of the standard's services are
/// absent by design: clearing codes (04) changes the vehicle, and control of
/// on-board systems (08) is not a read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StandardObdReadKind {
    /// Mode 01: the PIDs given, or the support map when none is given.
    CurrentData,
    /// Mode 02: one PID of freeze frame 0.
    FreezeFrame,
    /// Mode 03.
    StoredDtcs,
    /// Mode 07.
    PendingDtcs,
    /// Mode 0A.
    PermanentDtcs,
    /// Mode 06: the monitors given, or the support map when none is given.
    MonitorResults,
    /// Mode 09: one InfoType.
    VehicleInformation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StandardObdRequest {
    pub kind: StandardObdReadKind,
    /// Which of the standard's eight responders, 0–7; 0 is the engine
    /// controller on nearly every car.
    pub responder: u8,
    /// Hexadecimal bytes such as `0x0C`: PIDs for current data and the freeze
    /// frame, MIDs for monitors, the InfoType for vehicle information. Empty
    /// asks for the support map where the service has one.
    pub items: Vec<String>,
    /// The car the tester described, for the report; the request itself does
    /// not depend on it.
    pub context: VehicleContextInput,
}

/// One value of a legislated answer, as the standard decodes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StandardObdValue {
    pub pid: String,
    pub name: String,
    pub unit: String,
    /// The value as text; `None` for a PID whose layout the codec does not
    /// carry, whose bytes are in `raw_hex`.
    pub value: Option<String>,
    /// The same value as a number, for a gauge or a trend, when it is one.
    pub number: Option<f64>,
    pub raw_hex: String,
    /// `number`, `text`, `flag`, `supported` or `raw`.
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StandardObdMonitor {
    pub mid: String,
    pub monitor: String,
    pub tid: String,
    pub uas: String,
    pub unit: String,
    pub value: Option<f64>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub raw_value: u16,
    pub raw_minimum: u16,
    pub raw_maximum: u16,
    pub passed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LabelledValue {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StandardObdSnapshot {
    pub state: ModuleReadState,
    pub kind: Option<StandardObdReadKind>,
    /// `0x7E0 → 0x7E8`: the responder asked and the one that answers.
    pub responder: String,
    pub operation: String,
    /// `SOURCE_BACKED` for a live answer — the standard is the source — or
    /// `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub request_hex: String,
    pub raw_response_hex: Option<String>,
    /// From a support map: the PIDs, MIDs or InfoTypes the module answers.
    pub supported: Vec<String>,
    pub values: Vec<StandardObdValue>,
    /// `stored`, `pending` or `permanent` when `dtcs` is a list.
    pub dtc_kind: Option<String>,
    pub dtcs: Vec<DtcSummary>,
    pub freeze_frame: Option<u8>,
    pub monitors: Vec<StandardObdMonitor>,
    pub information: Vec<LabelledValue>,
    /// The module's refusal, code and meaning; an answer, not a failure.
    pub negative_response: Option<String>,
    pub pending_responses: u32,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

// ---------------------------------------------------------------------------
// Live reading (ADR-0022): the same read-only reads, repeated at a stated
// cadence. One entry is one module and one identifier the library lists for
// it; the interface never supplies bytes, services or addresses.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LiveReadEntryRequest {
    pub ecu_family: String,
    /// Hexadecimal identifier such as `0x1945`, chosen from the survey.
    pub identifier: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LiveReadRequest {
    pub entries: Vec<LiveReadEntryRequest>,
    pub context: VehicleContextInput,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LiveReadState {
    Idle,
    Running,
    Stopped,
}

/// One entry of the running set, and what has become of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LiveReadEntryStatus {
    pub ecu_family: String,
    pub identifier: String,
    pub route_id: String,
    pub route_validation: String,
    pub reads: u32,
    /// Failures in a row; three drops the entry (ADR-0022, decision 4).
    pub failures: u32,
    pub dropped: bool,
    /// Why it was dropped, or why it never entered the set.
    pub reason: Option<String>,
    pub last_response_hex: Option<String>,
    pub negative_response: Option<String>,
}

/// One moment of a run: how far into it, and what the parameter read.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LiveReadPoint {
    /// Milliseconds since the run began.
    #[cfg_attr(test, ts(type = "number"))]
    pub at_ms: u64,
    pub value: f64,
}

/// One parameter as the run has seen it: the latest value the catalogue
/// decodes, and the smallest and largest of the run (ADR-0022, decision 6).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LiveReadValue {
    pub ecu_family: String,
    pub identifier: String,
    pub name: String,
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<crate::typescript::StringMap>", optional))]
    pub name_texts: BTreeMap<String, String>,
    pub value: Option<String>,
    pub unit: Option<String>,
    /// SDD's name for the raw-count range, when the catalogue names it.
    pub state: Option<String>,
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<crate::typescript::StringMap>", optional))]
    pub state_texts: BTreeMap<String, String>,
    pub note: Option<String>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub raw: Option<u64>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub samples: u32,
    /// Milliseconds since the run began, at the last sample.
    #[cfg_attr(test, ts(type = "number"))]
    pub at_ms: u64,
    /// The run so far, oldest first, for a line on screen: the most recent
    /// readings that were numbers, capped in the service. The whole run
    /// stays in the report and the spreadsheet.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub series: Vec<LiveReadPoint>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LiveReadSnapshot {
    pub state: LiveReadState,
    pub entries: Vec<LiveReadEntryStatus>,
    pub values: Vec<LiveReadValue>,
    /// Complete passes over the set.
    pub rounds: u32,
    pub samples: u32,
    #[cfg_attr(test, ts(type = "number"))]
    pub elapsed_ms: u64,
    /// The round time the run actually achieves, shown beside the values so a
    /// parameter that refreshes every two seconds is shown to (decision 3).
    #[cfg_attr(test, ts(type = "number | null"))]
    pub round_ms: Option<u64>,
    #[cfg_attr(test, ts(type = "number"))]
    pub cadence_floor_ms: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub time_cap_ms: u64,
    /// `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub stopped_reason: Option<String>,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

// ---------------------------------------------------------------------------
// The odometer read from every module (ADR-0024). A car keeps its mileage in
// dozens of places; this asks each of them once and puts the answers side by
// side with the arithmetic done. Nothing is written, and no verdict is drawn.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MileageKind {
    /// The module's own running total.
    Current,
    /// The odometer as it stood when the module recorded something.
    Event,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MileageSurveyState {
    Idle,
    Running,
    Finished,
}

// ---------------------------------------------------------------------------
// The module passport (ADR-0027): what a module says it is — part numbers,
// serial, hardware and software levels — read over the identification
// identifiers SDD declares for it, one module or every module reached.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModulePassportState {
    Idle,
    Running,
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ModulePassportRequest {
    pub context: VehicleContextInput,
    /// The modules to ask; `None` asks every module the survey reaches.
    #[serde(default)]
    pub ecu_families: Option<Vec<String>>,
}

/// One identifier's answer from one module, or its silence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PassportReading {
    pub ecu_family: String,
    pub identifier: String,
    /// SDD's own name for the identifier, in English: the row's identity.
    pub parameter: String,
    /// The same name in SDD's other languages, by SDD's code (`ADR-0034`,
    /// amended 2026-10-03); empty where the loaded data has none.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<crate::typescript::StringMap>", optional))]
    pub parameter_texts: BTreeMap<String, String>,
    pub state: ModuleReadState,
    /// The text the module holds, padding trimmed; bytes when not text.
    pub value: Option<String>,
    pub route_id: String,
    pub route_validation: String,
    pub raw_response_hex: Option<String>,
    /// The module's refusal: an answer, not a failure of the application.
    pub negative_response: Option<String>,
    /// What the decoder says about a value it shows as bytes.
    pub note: Option<String>,
    /// Why the module said nothing.
    pub reason: Option<String>,
    /// What JLR's own catalogue names for this number (`ADR-0033`), where
    /// the catalogue carries the module at all. A comparison, never a
    /// verdict: nothing here says a module should be programmed, and
    /// nothing in this product could.
    #[serde(default)]
    pub catalogue: Option<CatalogueComparison>,
}

/// One number a module reported, set against JLR's IVS part lineage
/// (`ADR-0033`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CatalogueComparison {
    /// `AGREES`, `DIFFERS`, `NOT_NAMED` — the catalogue carries this
    /// assembly and names no part for this identifier — or `NO_ASSEMBLY`,
    /// the catalogue does not carry the assembly the module reports.
    pub state: String,
    /// The number the catalogue names, where it names one.
    pub expected: Option<String>,
    /// SDD's own part type: `Strategy`, `Calibration`, `Hardware`, …
    pub part_type: Option<String>,
    /// The assembly the comparison was made against, as the catalogue
    /// writes it.
    pub assembly: Option<String>,
    /// The date the catalogue itself carries, so its age is visible.
    pub dated: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ModulePassportSnapshot {
    pub state: ModulePassportState,
    pub readings: Vec<PassportReading>,
    /// Every assembly JLR's own catalogue carries for each module of the run
    /// (`ADR-0033`), as the catalogue writes it: how many there are, and
    /// which of them came after the one a module carries. Knowledge, never a
    /// verdict.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<crate::typescript::StringListMap>", optional))]
    pub assemblies: BTreeMap<String, Vec<String>>,
    /// Reads planned, attempted and answered.
    pub planned: u32,
    pub asked: u32,
    pub answered: u32,
    /// Modules asked.
    pub modules: u32,
    /// The modules that kept silent, to the check or to their first request
    /// here, and were not asked for the rest (2026-12-26).
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<Vec<String>>", optional))]
    pub silent: Vec<String>,
    /// `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

// ---------------------------------------------------------------------------
// The battery (ADR-0030): what the battery monitor holds, read from the
// modules SDD says hold it and shown as a card of its own. The card judges
// nothing; where a band appears behind a voltage it is SDD's own band, named
// as SDD's.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BatteryReadState {
    Idle,
    Running,
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct BatteryReadRequest {
    pub context: VehicleContextInput,
    /// The modules to ask; `None` asks every module the survey reaches.
    #[serde(default)]
    pub ecu_families: Option<Vec<String>>,
}

/// One battery parameter as one module answered it, or its silence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct BatteryReading {
    pub ecu_family: String,
    pub identifier: String,
    /// SDD's own name for the parameter, in English: the row's identity.
    pub parameter: String,
    /// The same name in SDD's other languages, by SDD's code (`ADR-0034`,
    /// amended 2026-10-03); empty where the loaded data has none.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<crate::typescript::StringMap>", optional))]
    pub parameter_texts: BTreeMap<String, String>,
    /// What the parameter is for: `CHARGE`, `VOLTAGE`, `CURRENT`,
    /// `TEMPERATURE`, `DRAIN`, `HEALTH`, `HISTORY`, `CONFIGURATION`,
    /// `HYBRID` (`ADR-0030`).
    pub role: String,
    /// Whether the reading belongs on the card's face.
    pub headline: bool,
    pub state: ModuleReadState,
    /// The decoded value where the loaded data describes the bytes, the
    /// bytes themselves where it does not.
    pub value: Option<String>,
    /// The name the data give the range the value falls in, where they name
    /// one: a battery type, a relay's state (ADR-0034). The value stays the
    /// number it is.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub named: Option<String>,
    /// The unit the data states, never one inferred from a name.
    pub unit: Option<String>,
    pub route_id: String,
    pub route_validation: String,
    pub raw_response_hex: Option<String>,
    /// The module's refusal: an answer, not a failure of the application.
    pub negative_response: Option<String>,
    /// What the decoder says about a value it shows as bytes.
    pub note: Option<String>,
    /// Why the module said nothing.
    pub reason: Option<String>,
}

/// What became of one ask for the voltage at the connector (ADR-0030,
/// amended 2026-11-15).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdapterVoltageState {
    /// No adapter is connected.
    #[default]
    NoAdapter,
    /// An operation holds the adapter; nothing was asked.
    Busy,
    /// The adapter gave a value.
    Measured,
    /// The adapter answered with the end of its scale, which is no
    /// measurement (ADR-0030, amended 2026-12-19): no value is carried, and
    /// the message says what the adapter answered.
    OffScale,
    /// The adapter measured less than a car's battery gives (ADR-0030,
    /// amended 2026-12-22): the cable is not in a car, or the car's battery is
    /// flat to nothing. No value is carried; the message says what was
    /// measured.
    NoBattery,
    /// The firmware refused the read with another status, in its words.
    Refused,
    /// The firmware said the value is not supported; not asked again this
    /// connection.
    Unsupported,
    /// The ask went unanswered or the answer was not a value answer.
    Failed,
}

/// How the ignition stands, by a module's own word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IgnitionPosition {
    Off,
    /// Most modules answer there, and the engine's may not tell what it has
    /// counted.
    Accessory,
    On,
    Running,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IgnitionState {
    /// No adapter, or a module's word on it.
    #[default]
    NotAsked,
    Told,
    /// No module of this car says, or none that does has answered.
    NotTold,
    /// The adapter is at work; it may be asked again.
    Busy,
}

/// What the car says of its own ignition (`ADR-0063`): one read of one
/// module, between operations.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct IgnitionSnapshot {
    pub state: IgnitionState,
    pub position: Option<IgnitionPosition>,
    /// The module that told it.
    pub ecu_family: Option<String>,
    #[cfg_attr(test, ts(type = "number"))]
    pub read_unix_ms: u64,
    /// The bench answered, not a car.
    pub synthetic: bool,
    /// The link to the car it was asked over.
    #[cfg_attr(test, ts(type = "number"))]
    pub link: u64,
}

/// The battery voltage at the connector, as the adapter measures it
/// (ADR-0030, amended 2026-11-15): the answer to one `cGetValue`, value id
/// 3, asked between operations.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdapterVoltageSnapshot {
    pub state: AdapterVoltageState,
    pub millivolts: Option<u32>,
    /// The firmware's status word, `0x00000000` for a value.
    pub status: Option<String>,
    /// Its name from the library's table, where the table has one.
    pub status_name: Option<String>,
    /// The firmware's words, or why the ask failed.
    pub message: Option<String>,
    /// The word at body +8 of the answer, recorded because its meaning is
    /// unknown.
    pub word: Option<String>,
    #[cfg_attr(test, ts(type = "number"))]
    pub read_unix_ms: u64,
    /// The bench answered, not an adapter on a car.
    pub synthetic: bool,
    /// The link to the car the core holds once this reading is taken (the
    /// re-audit of 2026-12-22, finding 12): a read made over another is no
    /// ground for a clear or a routine, and the window says so. 0 where the
    /// adapter was not asked.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "number"))]
    pub link: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct BatteryReadSnapshot {
    pub state: BatteryReadState,
    pub readings: Vec<BatteryReading>,
    /// Reads planned, attempted and answered.
    pub planned: u32,
    pub asked: u32,
    pub answered: u32,
    /// Modules the run covers.
    pub modules: u32,
    /// `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
    pub route_validation: String,
    /// When the run began, so a reading taken minutes ago is not mistaken
    /// for a fresh one. Milliseconds since the epoch.
    #[cfg_attr(test, ts(type = "number | null"))]
    pub read_unix_ms: Option<u64>,
    /// The upper edge of SDD's own *low* voltage band, in millivolts, from
    /// its battery monitor's configuration (`ADR-0030`, amendment of
    /// 2026-09-19). Carried here so that the interface can say a reading
    /// is low in SDD's terms without holding a number of its own. Zero
    /// means no band is known and nothing is said.
    #[serde(default)]
    pub sdd_low_voltage_max_mv: u32,
    /// Whether the car has the sensor its battery monitor measures with, as
    /// its own configuration says (`ADR-0030`, amended 2026-12-26). On a car
    /// without it the module may answer all the same: such a reading carries
    /// its bytes, a note and no value. Absent while the configuration has
    /// not been read, and where it does not say.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub sensor: Option<bool>,
    /// Modules asked for but not planned, each with the resolver's reason.
    pub refused: Vec<ModuleRefusal>,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

/// A module the run could not plan, with the reason as the resolver gave it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ModuleRefusal {
    pub ecu_family: String,
    pub reason: String,
}

// ---------------------------------------------------------------------------
// The car configuration file (ADR-0028): read block by block from the module
// SDD names as its keeper and from the modules holding copies, decoded with
// SDD's own layout, every value the type it is and never a judgement.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CcfReadState {
    Idle,
    Running,
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CcfReadRequest {
    pub context: VehicleContextInput,
}

/// One parameter of the configuration as one module holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CcfReading {
    /// The module the value was read from.
    pub ecu_family: String,
    /// `sync` for the keeper of the master copy, `copy` otherwise.
    pub role: String,
    pub block: String,
    /// SDD's name for the parameter: the row's identity.
    pub parameter: String,
    pub group: String,
    /// SDD's texts, English and Russian; empty when SDD has none.
    pub group_title_en: String,
    pub group_title_ru: String,
    pub title_en: String,
    pub title_ru: String,
    /// `ENUM`, `BOOL`, `BIN`, `ASCII`, `BCD`, `UNDEF`.
    pub kind: String,
    /// Whether SDD's editor shows this row.
    pub display: bool,
    pub scope: String,
    pub value_en: Option<String>,
    pub value_ru: Option<String>,
    pub option_name: Option<String>,
    pub option_code: Option<String>,
    /// Every value SDD lists for a parameter its editor shows, in its order
    /// and its words; empty for the rest.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<Vec<CcfOptionText>>", optional))]
    pub options: Vec<CcfOptionText>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub raw: Option<u64>,
    pub hex: Option<String>,
    pub note: Option<String>,
}

/// One value a parameter of the configuration can hold, as SDD names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CcfOptionText {
    pub name: String,
    pub text_en: String,
    pub text_ru: String,
}

/// A parameter a copy holds differently from the master: two readings side
/// by side, and nothing said about which is right.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CcfDifference {
    pub block: String,
    pub parameter: String,
    pub master_module: String,
    pub master_value: Option<String>,
    pub copy_module: String,
    pub copy_value: Option<String>,
}

/// One block read from one module, answered or not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CcfBlockRead {
    pub ecu_family: String,
    pub role: String,
    pub identifier: String,
    pub blocks: Vec<String>,
    pub state: ModuleReadState,
    pub bytes: Option<u32>,
    pub route_validation: String,
    pub raw_response_hex: Option<String>,
    pub negative_response: Option<String>,
    pub reason: Option<String>,
}

/// Whether the car's configuration says an optional module is fitted
/// (ADR-0046), in SDD's own words: a qualifier the configuration sets, read
/// against the qualifier SDD fits the module on, selects its definitions by
/// or offers its configure-module procedures under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConfigurationPresenceVerdict {
    /// The configuration chose what the module needs against it: SDD fits it
    /// on another choice, no definition of it is selected for this car, or no
    /// procedure for it is offered.
    NotFitted,
    /// SDD fits the module on what the configuration chose, or one of its
    /// definitions is selected by it. A procedure offered never says this.
    Fitted,
    /// Nothing the configuration holds decides it.
    Undetermined,
}

/// Which of SDD's statements decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConfigurationPresenceStatement {
    /// The qualifier SDD fits the module on, in the platform document's own
    /// entry of it.
    ModuleFitment,
    /// The qualifier SDD selects the module's definitions by.
    ModuleDefinition,
    /// The qualifier SDD offers to configure the module under.
    ConfigurationMenu,
}

/// A row of the configuration that decided, as the car holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ConfigurationPresenceCause {
    /// SDD's name for the parameter, the readings' row identity.
    pub parameter: String,
    /// SDD's name for the option the car holds.
    pub option: String,
    /// The qualifier the option sets, and its value.
    pub qualifier: String,
    pub value: String,
}

/// One optional module of the car, as its configuration speaks of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ConfigurationPresence {
    pub ecu_family: String,
    pub verdict: ConfigurationPresenceVerdict,
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub statement: Option<ConfigurationPresenceStatement>,
    pub causes: Vec<ConfigurationPresenceCause>,
}

/// The routines of one module as the configuration read out of the car
/// settles them (`ADR-0036`, amendment of 2026-12-19, the second): the rows
/// that take the place of the survey's for that module.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ConfiguredModuleRoutines {
    pub ecu_family: String,
    pub self_tests: Vec<SelfTestSummary>,
    pub accepted_operations: Vec<AcceptedOperationSummary>,
}

/// What the car's configuration changed in the survey of the car, once it
/// was read: SDD offers a procedure by the configuration, and a survey made
/// before the read could only say that it waits for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ConfiguredRoutines {
    /// The description the survey was made for. The rows are of that survey
    /// and of no other: a car described otherwise since is surveyed anew,
    /// with the configuration already in it.
    pub context: VehicleContextInput,
    /// The modules whose rows the configuration changed.
    pub modules: Vec<ConfiguredModuleRoutines>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CcfReadSnapshot {
    pub state: CcfReadState,
    /// `did` when the car's configuration is read block by block; `vdf` when
    /// one answer holds all of it behind a list of its blocks; absent when the data
    /// says nothing.
    pub scheme: Option<String>,
    /// The module keeping the master copy, when the data names one.
    pub master_module: Option<String>,
    pub reads: Vec<CcfBlockRead>,
    /// The master's configuration, every parameter of every block read.
    pub readings: Vec<CcfReading>,
    /// Where a copy differs from the master.
    pub differences: Vec<CcfDifference>,
    /// Every optional module of the car the configuration speaks of, as the
    /// master's configuration decides it (ADR-0046); empty before a read and
    /// with a library from before SDD's statements were exported.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<_>", optional))]
    pub presence: Vec<ConfigurationPresence>,
    /// The routines the configuration settled, once it was read: absent
    /// before the read, and where no survey of the car was made.
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub routines: Option<ConfiguredRoutines>,
    pub planned: u32,
    pub asked: u32,
    pub answered: u32,
    /// Rows SDD's editor hides, counted so the switch can say how many.
    pub hidden: u32,
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct MileageSurveyRequest {
    pub context: VehicleContextInput,
}

/// One module's answer, or its silence.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct MileageReading {
    pub ecu_family: String,
    pub identifier: String,
    /// SDD's own name for the parameter.
    pub parameter: String,
    /// The same name in SDD's other languages, by SDD's code (`ADR-0034`,
    /// amended 2026-10-03); empty where the loaded data has none.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<crate::typescript::StringMap>", optional))]
    pub parameter_texts: BTreeMap<String, String>,
    pub kind: MileageKind,
    pub state: ModuleReadState,
    pub value: Option<String>,
    pub unit: Option<String>,
    pub number: Option<f64>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub raw: Option<u64>,
    /// How far this reading is from the highest running total found on the
    /// car. Arithmetic over two numbers this product read itself — never a
    /// verdict about anyone.
    pub difference: Option<f64>,
    pub route_id: String,
    pub route_validation: String,
    pub raw_response_hex: Option<String>,
    /// The module's refusal: an answer, not a failure of the application.
    pub negative_response: Option<String>,
    /// What the decoder says about a value it could not scale.
    pub note: Option<String>,
    /// Why the module said nothing.
    pub reason: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FaultRecordsState {
    Idle,
    Running,
    Finished,
}

/// What each module keeps with its fault codes (`ADR-0052`): when a code was
/// set, first and last, under which conditions, and how often.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FaultRecordsRequest {
    pub context: VehicleContextInput,
    /// The modules whose codes are asked about, in the window's order. One
    /// whose codes were not read on this connection is left out: what is not
    /// known to be set has nothing to be asked about.
    pub ecu_families: Vec<String>,
}

/// One moment a module wrote down with a code.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FaultMoment {
    /// The car's distance then, and how many kilometres ago that was by the
    /// module's own count.
    pub kilometres: Option<f64>,
    pub kilometres_ago: Option<f64>,
    /// When it was, by the module's clock: only where the clock's pace was
    /// measured on this car, for SDD's data gives it more than one.
    #[cfg_attr(test, ts(type = "number | null"))]
    pub at_unix_ms: Option<u64>,
    /// The other readings of that moment: the supply voltage, temperatures,
    /// whatever the module's maker chose.
    pub readings: Vec<DecodedParameterSummary>,
}

/// The counters a module keeps of one code, in its operation cycles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FaultCounters {
    pub cycles_since_last: Option<u8>,
    /// Those of them in which the module tested for the fault and found none.
    pub passed_since_last: Option<u8>,
    pub cycles_since_first: Option<u8>,
    pub occurrences: Option<u8>,
    /// The state of the module's own test now: above nothing it is failing, at
    /// 127 it has failed; below nothing it passes; at nothing it has not run.
    pub test_now: Option<i8>,
}

/// What a module keeps with one code.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FaultRecords {
    pub ecu_family: String,
    pub code: String,
    pub failure_type: String,
    pub first: Option<FaultMoment>,
    pub last: Option<FaultMoment>,
    pub counters: Option<FaultCounters>,
    /// The codes that came together, by the distance of their first time:
    /// SDD's rule, no more than a kilometre from one to the next. The events
    /// are numbered in the order of the distance; a code without one has none.
    pub event: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FaultRecordsSnapshot {
    pub state: FaultRecordsState,
    /// Every code of this car asked about so far, those of this run last; one
    /// whose module keeps nothing of it has neither moment nor counters.
    pub codes: Vec<FaultRecords>,
    /// Requests planned, made and answered.
    pub planned: u32,
    pub asked: u32,
    pub answered: u32,
    /// `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

// ---------------------------------------------------------------------------
// SDD's check of the stop-start system (`ADR-0055`): what keeps the engine
// running, and a short drive that shows whether it stops and starts by itself.
// All of it is read; nothing is written into the car.
// ---------------------------------------------------------------------------

/// Whether SDD has the check for this car, or what has to be said first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StopStartOffer {
    Ready,
    NoCheck,
    /// The loaded data are older than the check: nothing is known of this car.
    NotInData,
    EngineNotStated,
    GearboxNotStated,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StopStartRequest {
    pub context: VehicleContextInput,
    /// The car's own number: SDD's table goes by its year, and the number may
    /// say the gearbox.
    pub vin: Option<String>,
    /// Whether the gearbox is an automatic one, as the person named it: only
    /// where nothing the car says of itself does.
    pub automatic: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StopStartState {
    Idle,
    Running,
    Finished,
}

/// The steps of the check, one after another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StopStartStage {
    /// The engine runs and the car stands: everything is looked over.
    Standing,
    /// The car is to pass the speed the system asks for.
    Driving,
    /// It is brought to a stop, and the engine is to stop after it.
    Stopping,
    /// The engine rests, and is to start by itself.
    Restarting,
}

/// How the check ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StopStartVerdict {
    /// The engine stopped and started again by itself.
    Works,
    /// The car stood long enough and the engine ran on.
    NotStopped,
    /// The engine stopped and did not start again.
    NotStarted,
    /// The engine was stopped by the key and not by the system.
    IgnitionOff,
    /// The engine's module no longer says how fast it turns.
    NoAnswer,
    /// The person ended it, or its time ran out.
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StopStartMark {
    /// Nothing to say of it yet: not read, or not judged at this step.
    Waiting,
    Good,
    /// In the way.
    Bad,
    /// The module does not answer it.
    Silent,
}

/// What a condition asks for at this step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StopStartNeed {
    /// To stand between its limits.
    Within,
    /// To pass the lower one, once the car moves.
    Above,
    /// To be nought.
    Nought,
}

/// A number the car must have, as last read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StopStartReading {
    pub id: String,
    pub name: ProcedureWording,
    pub value: Option<f64>,
    pub unit: String,
    pub min: f64,
    pub max: f64,
    pub need: StopStartNeed,
    pub mark: StopStartMark,
}

/// A switch of the driver's or a system of the car, and what it says.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StopStartLine {
    pub id: String,
    /// The driver can put it right from the seat.
    pub by_driver: bool,
    pub name: ProcedureWording,
    /// Each thing it says: one, where nothing is in the way.
    pub says: Vec<ProcedureWording>,
    pub mark: StopStartMark,
}

/// The page of the application an advice leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StopStartPage {
    Battery,
    Faults,
    Configuration,
}

/// What is in the way, and what a person can do about it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StopStartHindrance {
    /// The conditions and the lines it is about: more than one where the
    /// same is to be done for them.
    pub names: Vec<ProcedureWording>,
    /// What the car's own reasons are called, where it named them.
    pub reasons: Vec<ProcedureWording>,
    pub says: Option<ProcedureWording>,
    pub steps: Vec<ProcedureWording>,
    pub page: Option<StopStartPage>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StopStartSnapshot {
    pub state: StopStartState,
    pub stage: StopStartStage,
    pub verdict: Option<StopStartVerdict>,
    /// An automatic gearbox: the engine stops with the brake pressed, and
    /// starts when it is released. A manual one: in neutral with the clutch
    /// released, and when it is pressed.
    pub automatic: bool,
    pub readings: Vec<StopStartReading>,
    pub lines: Vec<StopStartLine>,
    /// What is in the way now; once the check is over, what was.
    pub hindrances: Vec<StopStartHindrance>,
    /// How many crosses there are while the car stands before the drive; none
    /// said until everything was asked once.
    pub in_the_way: Option<u32>,
    /// The speed to pass and the highest reached, in km/h.
    pub speed_needed: f64,
    pub top_speed: Option<f64>,
    /// How long the engine is given to stop once the car stands, and how long
    /// the car has stood.
    pub stand_limit_ms: u32,
    pub stood_ms: Option<u32>,
    /// How soon the engine stopped, and how long it has rested.
    pub stopped_after_ms: Option<u32>,
    pub rested_ms: Option<u32>,
    /// `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

/// The check of a session kept on this computer: how it ended, and what was
/// in the way.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptStopStart {
    pub verdict: StopStartVerdict,
    pub hindrances: Vec<StopStartHindrance>,
}

// ---------------------------------------------------------------------------
// SDD's check for misfires by cylinder (`ADR-0056`): how often each cylinder
// has not fired, as the engine's own module counts it. All of it is read.
// ---------------------------------------------------------------------------

/// Whether SDD has the check for the engine of this car, or the engine can be
/// asked itself which cylinders it counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MisfireOffer {
    Ready,
    NoCheck,
    /// The loaded data are too old to say how any engine of this car stands.
    NotInData,
    EngineNotStated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MisfireState {
    Idle,
    Running,
    Finished,
}

/// How the check ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MisfireVerdict {
    /// The person ended it, or its time was up: what was counted stands.
    Ended,
    /// The engine's module was silent, or the cable was gone.
    NoAnswer,
    /// It answers, and gives no such count for any cylinder, or does not say
    /// which it counts.
    NotCounted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CylinderMark {
    /// Not asked yet.
    Waiting,
    /// The module gives no count for it.
    Silent,
    Good,
    /// It misfires.
    Bad,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CylinderReading {
    pub number: u8,
    pub mark: CylinderMark,
    /// How often it has not fired since the engine was started - since the
    /// last start, where the engine is at rest - and how often on average
    /// over the last ten drives.
    pub count: Option<u32>,
    pub average: Option<u32>,
    /// How many of them came while the check went on.
    pub grown: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct MisfireSnapshot {
    pub state: MisfireState,
    pub verdict: Option<MisfireVerdict>,
    /// The cylinders in the order of their numbers. None until the engine has
    /// said which it counts, where SDD's list has none of it.
    pub cylinders: Vec<CylinderReading>,
    /// Their numbers as they stand seen from above, the front of the car at
    /// the bottom; empty where that is not known.
    pub rows: Vec<Vec<u8>>,
    /// In rpm, °C, km/h and per cent.
    pub engine_speed: Option<f64>,
    pub coolant: Option<f64>,
    pub road_speed: Option<f64>,
    pub load: Option<f64>,
    /// Whether the module has finished its own watch for misfires: before
    /// that a nought is no word yet. None where it has not said.
    pub watch_complete: Option<bool>,
    /// Its module hears the check and does not tell for now, the conditions not
    /// being right: an ignition not fully on, most likely. It is asked on.
    pub refuses_for_now: bool,
    /// `SOURCE_BACKED`: the standard's own request; `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

/// The check of a session kept on this computer: what each cylinder had.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptMisfire {
    pub cylinders: Vec<CylinderReading>,
}

// ---------------------------------------------------------------------------
// SDD's check of what the automatic gearbox has learned (`ADR-0057`): how far
// its module has corrected each clutch, and the drive that teaches those it
// has not learned yet. All of it is read.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearboxRequest {
    pub context: VehicleContextInput,
    /// The car's own number: the module is to have the same.
    #[serde(default)]
    pub vin: Option<String>,
}

/// Whether SDD has the check for this car.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxOffer {
    Ready,
    NoCheck,
    /// The loaded data are older than the check.
    NotInData,
    /// Some of its engines have it, and which it is has not been said.
    EngineNotStated,
    /// The gearbox's module kept silent when the car was read: a manual
    /// gearbox has none.
    NoAnswer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxState {
    Idle,
    Running,
    Finished,
}

/// How the check ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxVerdict {
    /// By itself: what was found stands.
    Done,
    /// The person ended it, or its time was up.
    Ended,
    /// The gearbox's module was silent, or the cable was gone.
    NoAnswer,
}

/// What the numbers say, the first of these that is so (SDD's own order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxFinding {
    /// The module holds another car's number.
    AnotherCar,
    /// A clutch has learned too few times to be judged.
    Learning,
    /// A clutch is beyond the limits.
    Outside,
    Good,
    /// The module answers, and tells none of it.
    NotTold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxMark {
    /// Not asked yet.
    Waiting,
    /// The module does not tell it.
    Silent,
    /// Learned too few times to be judged.
    Learning,
    Good,
    Bad,
    /// SDD shows it and sets no limit.
    NotJudged,
}

/// How long a clutch is filled, or how hard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxMeasured {
    Time,
    Pressure,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearboxValue {
    pub mark: GearboxMark,
    /// How far the module has corrected it, and how many times it has.
    pub value: Option<i32>,
    pub learned: Option<i32>,
}

/// One clutch, by its letter.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearboxClutch {
    pub name: String,
    pub mark: GearboxMark,
    /// None where the module keeps no time.
    #[serde(default)]
    pub time: Option<GearboxValue>,
    pub pressure: GearboxValue,
    /// The shift it takes hold on, where SDD says it.
    #[serde(default)]
    pub engages: Option<GearboxShift>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearboxShift {
    pub from: u8,
    /// None where it is as the car is braked to rest.
    pub to: Option<u8>,
}

/// An older gearbox is checked for one thing, the wear of the bush the oil
/// goes to this clutch by: from this pressure on, and not under it, it is worn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearboxWear {
    pub clutch: String,
    pub from: i32,
}

/// What a correction is shown against.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearboxScale {
    pub unit: String,
    pub from: f64,
    pub to: f64,
    /// The limits; none where SDD sets none.
    pub min: Option<f64>,
    pub max: Option<f64>,
}

/// A clutch at its limit, or nearest to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearboxPoint {
    pub clutch: String,
    pub measure: GearboxMeasured,
    pub value: i32,
    pub limit: i32,
}

/// A number of this moment, on a page of any check. Where it is to be within
/// `min` and `max` for the check to go on, `fits` says whether it is.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CheckReading {
    pub value: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub fits: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearboxMoment {
    /// `P`, `R`, `N`, `D`, or the gear's number.
    pub gear: Option<String>,
    pub gear_fits: Option<bool>,
    /// In rpm, °C and Nm.
    pub revs: CheckReading,
    pub oil: CheckReading,
    pub torque: CheckReading,
}

/// How the clutches are taught on the road.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxWay {
    /// The gear is held.
    Hold,
    /// It is held, and left for the next one after every time it taught.
    HoldAndLeave,
    /// From rest up to the gear, and down again with no brake, or braked to
    /// rest.
    UpAndDown,
}

/// What the driver is to do at this very moment, the first thing that is
/// wrong; `GOES_WELL` where nothing is.
/// What a round of the drive by the shifts ends with, before the next begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxEnd {
    /// Nothing: from the gear it has come down to it goes up again.
    GoesOn,
    /// A shift below that gear teaches: the car is stopped and set off anew.
    AtRest,
    /// The brake, held while the car stands, teaches too.
    BrakeHeld,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxHint {
    StartTheEngine,
    WarmTheOil,
    LetItCool,
    /// The lever to and fro on the spot, before the drive.
    MoveTheLever,
    TakeTheGear,
    /// It has just taught: the next gear, and back.
    LeaveTheGear,
    /// Up through the gears.
    GoUp,
    /// The pedal let go, and no brake.
    LetItRoll,
    /// Braked to rest, and the brake held.
    Brake,
    /// Stopped, and begun anew from there.
    StartAgain,
    MoreRevs,
    FewerRevs,
    MoreGas,
    LessGas,
    /// All was as it should be, and nothing was learned for a while.
    TryAnother,
    GoesWell,
}

/// The drive that teaches: which clutches, and how.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearboxLesson {
    pub measure: GearboxMeasured,
    pub clutches: Vec<String>,
    pub way: GearboxWay,
    /// The gear that is held, or the highest the drive goes up to.
    pub gear: u8,
    /// The gear it comes down to with no brake.
    pub down_to: Option<u8>,
    pub ends: GearboxEnd,
    /// The gear it was slow to learn in, where another teaches it instead.
    pub slow_in: Option<u8>,
    /// About how fast the car goes, in km/h.
    pub speed_from: Option<f64>,
    pub speed_to: Option<f64>,
    pub hint: GearboxHint,
}

/// Whether the module holds this car's number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModuleCarNumber {
    /// Not asked yet.
    Waiting,
    Same,
    Another,
    /// The module does not tell it.
    Untold,
    /// The car's own is not known.
    NotCompared,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearboxSnapshot {
    pub state: GearboxState,
    pub verdict: Option<GearboxVerdict>,
    pub finding: Option<GearboxFinding>,
    pub clutches: Vec<GearboxClutch>,
    /// So many times a clutch must have learned.
    pub learned_from: u16,
    pub time: Option<GearboxScale>,
    pub pressure: Option<GearboxScale>,
    /// Of an older gearbox, which is checked for wear and for nothing else.
    pub wear: Option<GearboxWear>,
    pub moment: GearboxMoment,
    /// None where nothing has to be taught.
    pub lesson: Option<GearboxLesson>,
    /// Of clutches that are all within the limits, the one nearest to them.
    pub nearest: Option<GearboxPoint>,
    pub outside: Vec<GearboxPoint>,
    pub car_number: ModuleCarNumber,
    /// How many fault codes the module holds; none where it has not said.
    pub codes: Option<u32>,
    /// Those of them this wear brings, of a gearbox that is checked for it.
    pub wear_codes: Vec<String>,
    /// A clutch was taught while the check went on, and this gearbox wants the
    /// lever moved to and fro once more after it.
    pub lever_after: bool,
    /// `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

/// The check of a session kept on this computer: what it found, and the
/// numbers it goes by, for one who is to judge of the gearbox.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptGearbox {
    pub finding: GearboxFinding,
    pub clutches: Vec<GearboxClutch>,
    pub outside: Vec<GearboxPoint>,
    /// Of an older gearbox, which is checked for wear and for nothing else.
    #[serde(default)]
    pub wear: Option<GearboxWear>,
}

// ---------------------------------------------------------------------------
// SDD's check of whether every gear of the automatic gearbox engages and holds
// (`ADR-0057`, amended on 2026-12-30): the lever's places on the spot, and the
// lower gears on the road. The person drives, and all of it is read. What it
// is asked for with is a [`GearboxRequest`].
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearsState {
    Idle,
    Running,
    Finished,
}

/// How the check ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearsVerdict {
    /// By itself, or by the person once a gear had failed: what was found
    /// stands.
    Done,
    /// The person ended it before every gear was come to, or its time was up.
    Ended,
    /// The gearbox's module fell silent.
    NoAnswer,
}

/// What it says of the gearbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearsFinding {
    /// Every gear engaged and stayed in.
    Good,
    /// A gear was asked for and did not engage.
    Fails,
    /// Not every gear was come to, and none of those that were failed.
    Unfinished,
    /// The module does not tell its gears.
    NotTold,
}

/// How a gear has done so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearsMark {
    /// It was not come to, or did not stay in for its time.
    Waiting,
    /// It is in, and its seconds count.
    Holding,
    Held,
    Fails,
}

/// A place of the lever, or a gear.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearsPlace {
    /// `P`, `N`, `R`, or the gear's number.
    pub name: String,
    pub on_the_road: bool,
    pub mark: GearsMark,
    /// The whole seconds it has stayed in without a break.
    pub seconds: u32,
    /// For so many seconds at the longest the module asked for it and another
    /// stayed in; none where it engaged as a gear does.
    pub in_vain: Option<u32>,
    /// What stayed in then, where that is a gear or a place.
    pub stayed: Option<String>,
    /// The clutches that hold it closed, where that is known.
    pub clutches: Vec<String>,
}

/// The numbers of this moment.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearsMoment {
    /// What is in, and what the module asks its clutches for.
    pub engaged: Option<String>,
    pub asked: Option<String>,
    /// In rpm; whether it is right is told on the road alone.
    pub revs: CheckReading,
    /// In °C.
    pub oil: CheckReading,
    /// Whether the mode is on that the gears are driven through in.
    pub sport: Option<bool>,
}

/// What the person is to do now, or why the seconds do not count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearsHint {
    StartTheEngine,
    WarmTheOil,
    LetItCool,
    /// The gear is to be selected.
    Select,
    /// It is selected: it is to stay in for so many seconds yet.
    Hold,
    /// The module has asked for it for so many seconds, and it is not in.
    DoesNotEngage,
    ChooseSport,
    MoreRevs,
    FewerRevs,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearsNow {
    pub hint: GearsHint,
    /// The gear it is about, or the one that comes next.
    pub gear: String,
    pub on_the_road: bool,
    pub seconds: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GearsSnapshot {
    pub state: GearsState,
    pub verdict: Option<GearsVerdict>,
    /// None while the check goes on.
    pub finding: Option<GearsFinding>,
    pub gears: Vec<GearsPlace>,
    /// Each is to stay in for so many seconds.
    pub held_for: u32,
    pub moment: GearsMoment,
    /// None until everything has been read once, and at the end.
    pub now: Option<GearsNow>,
    /// The fault codes the gearbox's module holds and those of the engine's;
    /// none where it has not said.
    pub gearbox_codes: Option<Vec<String>>,
    pub engine_codes: Option<Vec<String>>,
    /// `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

/// The check of a session kept on this computer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptGears {
    pub finding: GearsFinding,
    pub gears: Vec<GearsPlace>,
}

// ---------------------------------------------------------------------------
// SDD's check of the mixture an engine burns (`ADR-0058`): how much fuel the
// engine's module has to add or to take away. A newer engine tells it while it
// runs, an older one for every load at once, out of its memory. All of it is
// read.
// ---------------------------------------------------------------------------

/// Whether SDD has the check for the engine of this car.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimOffer {
    Ready,
    NoCheck,
    /// The loaded data are older than the check.
    NotInData,
    /// Some of its engines have it, and which it is has not been said.
    EngineNotStated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimState {
    Idle,
    Running,
    Finished,
}

/// How the check ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimVerdict {
    /// By itself: all there is was read.
    Done,
    /// The person ended it, or its time was up: what was measured stands.
    Ended,
    /// The engine's module was silent, or the cable was gone.
    NoAnswer,
}

/// What the numbers say, the first of these that is so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimFinding {
    /// Fuel is added beyond the usual: there is too little of it for the air.
    Lean,
    /// It is taken away beyond the usual.
    Rich,
    /// The one here and the other there.
    LeanAndRich,
    /// The engine has learned too little to be judged.
    Learning,
    /// Each row of cylinders is as it should be, and the two are far apart.
    RowsApart,
    /// Only the fine correction after the catalyst is off.
    AfterCatalyst,
    Good,
    /// The module answers, and tells none of it.
    NotTold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimMark {
    /// Not measured yet.
    Waiting,
    /// The module does not tell it.
    Silent,
    /// The engine has learned nothing there that would be worth a number.
    NotLearned,
    /// It has learned too few times to be judged.
    Learning,
    Good,
    /// Beyond the usual, and it may need no repair yet.
    Attention,
    Bad,
}

/// What is done to the fuel under one load, or at one load and speed: in per
/// cent of it, added above nought and taken away below.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FuelTrimValue {
    pub mark: FuelTrimMark,
    /// What the engine has learned to do every time.
    pub learned: Option<f64>,
    /// What it does beside that at this moment; none out of its memory.
    pub now: Option<f64>,
}

/// One row of cylinders.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FuelTrimRow {
    /// Their numbers; none where the data do not say which they are.
    pub cylinders: Vec<u8>,
    /// By the load, the least first; those of one load by the speed, the
    /// lowest first.
    pub values: Vec<FuelTrimValue>,
}

/// From how many revs to how many one of the speeds is: the first may have no
/// beginning, and the last has no end.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FuelTrimSpeeds {
    pub from: Option<f64>,
    pub to: Option<f64>,
}

/// What a learned number is held against.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FuelTrimLimits {
    pub min: f64,
    pub max: f64,
    /// As far from nought as this it is to be mended; none where anything
    /// beyond the usual is.
    pub repair: Option<f64>,
}

/// Where a mixture is off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimPlace {
    /// At idle and little above it, and nowhere else.
    Idle,
    /// Under load or at speed, and not at idle.
    Load,
    Everywhere,
    /// Here and there.
    Part,
}

/// A mixture that is off: how, where, and how far.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FuelTrimOff {
    /// `ATTENTION` or `BAD`.
    pub mark: FuelTrimMark,
    /// The rows of cylinders, counted from one.
    pub rows: Vec<u8>,
    pub place: FuelTrimPlace,
    /// At the other end of the engine's work it was measured and is as it
    /// should be.
    pub is_good_elsewhere: bool,
    /// The number farthest beyond what is usual, and the limit on its side.
    pub value: f64,
    pub limit: f64,
    /// It is what the engine does at this moment and not what it has learned.
    pub is_of_now: bool,
}

/// A number that is one for the whole engine, with what is usual for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FuelTrimFigure {
    pub mark: FuelTrimMark,
    pub value: Option<f64>,
    pub usual: f64,
    /// The row of cylinders it is of, counted from one; of two that are far
    /// apart the one farther from nought.
    pub row: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FuelTrimMoment {
    /// In rpm, °C and per cent of the tank.
    pub revs: CheckReading,
    pub coolant: CheckReading,
    pub fuel: CheckReading,
    /// Whether the mixture is corrected by the oxygen sensors.
    pub in_hand: Option<bool>,
}

/// What the person is to do now, the first thing that is wrong; `HOLD` where
/// nothing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimHint {
    StartTheEngine,
    AddFuel,
    WarmUp,
    LetItIdle,
    MoreRevs,
    FewerRevs,
    /// The engine does not go by its oxygen sensors yet.
    WaitForTheSensors,
    /// Something is wrong with them, and it will not.
    MendTheSensors,
    Hold,
}

/// How far the measuring has got.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FuelTrimLead {
    pub hint: FuelTrimHint,
    /// Which of the two it is: at idle, or at speed.
    pub at_speed: bool,
    pub seconds_left: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FuelTrimSnapshot {
    pub state: FuelTrimState,
    pub verdict: Option<FuelTrimVerdict>,
    pub finding: Option<FuelTrimFinding>,
    /// Out of the engine's memory. Otherwise it is measured while the engine
    /// runs: at idle, and then at speed.
    pub is_kept: bool,
    /// By how many loads it is parted; one where the engine runs.
    pub loads: u8,
    /// The speeds of each load; none where it is parted by the load alone.
    pub speeds: Vec<FuelTrimSpeeds>,
    pub rows: Vec<FuelTrimRow>,
    /// The cylinders stand in one line: what is called a row is so many of
    /// them.
    pub in_line: Option<u8>,
    pub limits: Option<FuelTrimLimits>,
    /// Whether the engine says how many times it has learned a number.
    pub counts: bool,
    pub off: Option<FuelTrimOff>,
    /// How far two rows are from each other where they are the farthest.
    pub apart: Option<FuelTrimFigure>,
    /// The fine correction after the catalyst, the farthest from nought.
    pub after: Option<FuelTrimFigure>,
    /// What may be wrong, the likeliest first.
    pub causes: Vec<ProcedureWording>,
    pub moment: FuelTrimMoment,
    /// None out of the memory, and once all is measured.
    pub lead: Option<FuelTrimLead>,
    /// `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

/// The check of a session kept on this computer: what it found, and the
/// numbers it goes by.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptFuelTrim {
    pub verdict: FuelTrimVerdict,
    pub finding: FuelTrimFinding,
    /// As the check itself has them.
    pub loads: u8,
    pub speeds: Vec<FuelTrimSpeeds>,
    pub rows: Vec<FuelTrimRow>,
    pub off: Option<FuelTrimOff>,
    pub apart: Option<FuelTrimFigure>,
    pub after: Option<FuelTrimFigure>,
}

// ---------------------------------------------------------------------------
// SDD's check of an engine's timing chain (`ADR-0067`): how far it has
// stretched, and how far the camshaft has shifted. Two angles are read out of
// the memory of the engine's module, with the engine warm and running.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TimingChainRequest {
    pub context: VehicleContextInput,
    /// The car's own number: it says the engine's capacity where SDD's menu
    /// asks for it.
    #[serde(default)]
    pub vin: Option<String>,
}

/// Whether SDD has the check for the engine of this car.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TimingChainOffer {
    Ready,
    NoCheck,
    /// The loaded data are older than the check.
    NotInData,
    /// Some of its engines have it, and which it is has not been said.
    EngineNotStated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TimingChainState {
    Idle,
    Running,
    Finished,
}

/// How the check ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TimingChainVerdict {
    /// By itself: there is a finding.
    Done,
    /// The person ended it, or its time was up.
    Ended,
    /// The engine's module was silent, or the cable was gone.
    NoAnswer,
}

/// What the check found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TimingChainFinding {
    /// Both angles are within SDD's limits.
    Good,
    /// The chain has stretched farther than it may.
    Stretched,
    /// The camshaft stands so far from where it was set that a piston may meet
    /// a valve.
    Valves,
    /// The angle is off the other way, which no wear does.
    SetWrong,
    /// The numbers are none that an engine can have.
    NotBelievable,
    /// SDD does not know where this software of the module's keeps them.
    UnknownSoftware,
    /// The module refused to give them, or said nothing when it was asked.
    NotTold,
}

/// What the check waits for, the first thing that is not so; `HOLD` where
/// nothing is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TimingChainHint {
    StartTheEngine,
    WarmUp,
    Hold,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TimingChainMoment {
    /// In rpm and °C.
    pub revs: CheckReading,
    pub coolant: CheckReading,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TimingChainSnapshot {
    pub state: TimingChainState,
    pub verdict: Option<TimingChainVerdict>,
    pub finding: Option<TimingChainFinding>,
    /// How far the chain has stretched and how far the camshaft stands from
    /// where it was set, in degrees: the limits at once, the number once it was
    /// read.
    pub stretch: CheckReading,
    pub shift: CheckReading,
    /// What the module calls its software, as it was last asked.
    pub software: Option<String>,
    /// Whether SDD knows where that software keeps the angles; nothing until
    /// the module has named it.
    pub is_known: Option<bool>,
    pub moment: TimingChainMoment,
    /// None once the check is over.
    pub hint: Option<TimingChainHint>,
    /// `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

/// The check of a session kept on this computer: what it found, and the two
/// angles in degrees.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptTimingChain {
    pub verdict: TimingChainVerdict,
    pub finding: Option<TimingChainFinding>,
    pub stretch: Option<f64>,
    pub shift: Option<f64>,
}

// ---------------------------------------------------------------------------
// SDD's two checks of the fluid a diesel's exhaust is cleaned with
// (`ADR-0059`): how much of it is in the tank, and the drive on which the
// engine tries whether the catalyst cleans. All of it is read.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdBlueRequest {
    pub context: VehicleContextInput,
    /// The car's own number: it says the year where SDD's menu asks for one.
    #[serde(default)]
    pub vin: Option<String>,
}

/// Whether SDD has the check of the level for this car.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdBlueOffer {
    Ready,
    NoCheck,
    /// The engine itself has said that this car has no such tank.
    NotFitted,
    /// The loaded data are older than the check.
    NotInData,
    /// Some of its engines have it, and which it is has not been said.
    EngineNotStated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdBlueState {
    Idle,
    Running,
    Finished,
}

/// How the check, or the drive after it, ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdBlueVerdict {
    /// By itself: all there is was read, or the engine has tried the catalyst.
    Done,
    /// The person ended it, or its time was up.
    Ended,
    /// The engine's module was silent, or the cable was gone.
    NoAnswer,
}

/// What the answers say, the first of these that is so; the last three are of
/// a drive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdBlueFinding {
    /// The engine knows of no such tank: this car has none.
    NotFitted,
    /// The module answers, and does not tell the level.
    NotTold,
    /// The circuit of the sensor in the tank is open.
    SensorOpen,
    /// The sensor sees no level: the tank is all but empty, or too full.
    Unseen,
    /// More is in the tank than it is to hold.
    TooFull,
    /// There is too little, and the engine keeps a code for it.
    AddFirst,
    /// Codes of the parts the fluid goes through: no drive mends those.
    Faults,
    /// There is enough, and the car warns that it will soon not start: the
    /// engine has still to try the catalyst, and does so on the road alone.
    DriveNeeded,
    MayAdd,
    Enough,
    /// The engine has tried it, and warns of nothing any more.
    CatalystGood,
    /// It has, and warns all the same.
    CauseRemains,
    /// The drive ended before it had.
    NotFinished,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdBlueLevel {
    /// None where the sensor sees no level.
    pub litres: Option<f64>,
    /// What the tank holds full.
    pub full: f64,
    /// Some of these cars have a larger tank, and which this one has only its
    /// configuration says.
    pub or_full: Option<f64>,
    /// What may be added, cut down to a tenth; below nought what is over.
    pub room: Option<f64>,
    /// For so many seconds more the sensor has to come to rest.
    pub settles_in: u32,
    /// It was measured before the drive.
    pub is_from_before: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdBlueSays {
    /// The car warns that it will soon not start.
    Warning,
    /// There is too little of the fluid.
    Low,
    /// A part the fluid goes through is broken.
    Fault,
}

/// A fault code that is about the fluid or its catalyst.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdBlueFault {
    /// As it is written: `P2BAF`.
    pub code: String,
    pub says: AdBlueSays,
    /// Its test fails, or failed the last time it ran; otherwise the module
    /// only still keeps the code.
    pub in_force: bool,
}

/// What the engine says of its own trial of the catalyst since its codes were
/// last cleared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdBlueCatalyst {
    Tried,
    NotTried,
    Untold,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdBlueMoment {
    /// In °C.
    pub fluid: CheckReading,
    /// In °C, against what it is to be in the drive.
    pub catalyst: CheckReading,
    /// The ammonia the catalyst holds, against what it is to hold when it is
    /// as warm as it is now.
    pub ammonia: CheckReading,
    pub engine_runs: Option<bool>,
    /// The fluid is under its pressure.
    pub pressure: Option<bool>,
    /// The NOx sensors work.
    pub sensors: Option<bool>,
    /// The engine does nothing out of the ordinary.
    pub ordinary: Option<bool>,
    /// The catalyst is taking the ammonia in for its trial.
    pub storing: Option<bool>,
}

/// What the driver is to do now, the first thing that is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdBlueHint {
    /// What the drive goes by is being read for the first time.
    Reading,
    StartTheEngine,
    /// The engine does not say how warm the catalyst is: there is only the
    /// speed to go by.
    Untold,
    /// It burns the soot off, or warms its exhaust: that is to end first.
    LetItFinish,
    WarmUp,
    /// The pressure was there and is gone: there are codes to look at.
    PressureLost,
    MoreGas,
    LessGas,
    WaitForThePressure,
    WaitForTheSensors,
    /// All is right: the minutes are counted.
    Hold,
    /// The ammonia is taken in: until the engine has tried the catalyst.
    HoldOn,
    /// It has: whether the warning goes out is seen in a moment.
    SeeTheWarning,
}

/// A part of the map where both are right: from one temperature to another,
/// and between how much ammonia.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdBlueZone {
    pub from: f64,
    pub to: f64,
    pub min: f64,
    pub max: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdBluePoint {
    pub catalyst: f64,
    pub ammonia: f64,
}

/// The drive.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdBlueRoad {
    pub seconds: u32,
    /// Both were right for so long, of the minutes that takes.
    pub right_seconds: u32,
    pub minutes: u8,
    /// Since so long the ammonia is being taken in.
    pub storing_seconds: Option<u32>,
    pub hint: AdBlueHint,
    /// The engine says itself when it has tried the catalyst. Where it does
    /// not, the warning on the instruments does, by going out.
    pub tells_the_end: bool,
    /// Where the catalyst has been, thinned out.
    pub trail: Vec<AdBluePoint>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AdBlueSnapshot {
    pub state: AdBlueState,
    pub verdict: Option<AdBlueVerdict>,
    pub finding: Option<AdBlueFinding>,
    pub level: Option<AdBlueLevel>,
    /// None until its codes are read.
    pub faults: Option<Vec<AdBlueFault>>,
    pub catalyst: AdBlueCatalyst,
    pub moment: AdBlueMoment,
    pub zone: Vec<AdBlueZone>,
    /// Whether SDD has the drive for this car.
    pub has_drive: bool,
    /// None before a drive.
    pub road: Option<AdBlueRoad>,
    /// `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

/// The check of a session kept on this computer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptAdBlue {
    pub finding: AdBlueFinding,
    pub level: Option<AdBlueLevel>,
    pub faults: Option<Vec<AdBlueFault>>,
    /// The seconds the drive took, where there was one.
    pub drove: Option<u32>,
}

// ---------------------------------------------------------------------------
// What the airbags' module remembers of a crash (`ADR-0060`). SDD reads the
// record out for the maker and shows the person nothing of it. It is read, and
// nothing is written.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CrashRecordRequest {
    pub context: VehicleContextInput,
    /// The car's own number: the module is this car's if it holds the same, and
    /// the number says on which side the driver sits.
    #[serde(default)]
    pub vin: Option<String>,
}

/// Whether the airbags' module of this car keeps such a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CrashRecordOffer {
    Ready,
    NoCheck,
    /// The module itself has said that it gives none.
    NotKept,
    /// The loaded data are older than the reading of it.
    NotInData,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CrashRecordState {
    Idle,
    Running,
    Finished,
}

/// What has come of asking for one of the records.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CrashRecordRead {
    Waiting,
    /// The module has nothing recorded there.
    Nothing,
    Read,
    /// What it gave is not of the kind this car's data describe.
    NotUnderstood,
    /// It does not give it.
    Refused,
    NoAnswer,
}

/// What came of a hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CrashOutcome {
    Airbags,
    /// Something else was fired, the belts say, and no airbag.
    Others,
    Nothing,
    /// The record does not say, or says two things.
    Untold,
}

/// Where the hit came from, as the car stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CrashFrom {
    Front,
    FrontLeft,
    Left,
    RearLeft,
    Rear,
    RearRight,
    Right,
    FrontRight,
}

/// A side of the car, as its driver sits in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CarSide {
    Left,
    Right,
}

/// What was fired. The driver's is on the driver's side, whichever that is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CrashPart {
    DriverBelt,
    PassengerBelt,
    RearLeftBelt,
    RearRightBelt,
    DriverAirbag,
    PassengerAirbag,
    DriverKneeAirbag,
    LeftSideAirbag,
    RightSideAirbag,
    LeftCurtain,
    RightCurtain,
    SteeringColumn,
    Bonnet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CrashSeat {
    Driver,
    Passenger,
    RearLeft,
    RearMiddle,
    RearRight,
}

/// One moment of the seconds before a hit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CrashMoment {
    /// So many seconds before it.
    pub before: f64,
    /// In km/h.
    pub speed: Option<f64>,
    /// How far the accelerator was pressed, in per cent.
    pub pedal: Option<f64>,
    pub brake: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CrashFired {
    pub part: CrashPart,
    /// In milliseconds from the beginning of the hit.
    pub after: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CrashBelt {
    pub seat: CrashSeat,
    /// Whether it was fastened; none where the record does not say.
    pub is_on: Option<bool>,
}

/// One hit as the module wrote it down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Crash {
    /// The module got to write down all of it.
    pub is_complete: bool,
    pub outcome: CrashOutcome,
    /// None where the record's own sensors do not confirm what its numbers say.
    pub from: Option<CrashFrom>,
    pub rolled_over: bool,
    /// By how much the hit changed the car's speed, in km/h, and in how many
    /// milliseconds.
    pub change: Option<f64>,
    pub within: Option<f64>,
    /// The last of them is the hit.
    pub moments: Vec<CrashMoment>,
    /// In the order of time; none where the record does not say what was fired.
    pub fired: Option<Vec<CrashFired>>,
    pub belts: Vec<CrashBelt>,
    /// How many times the ignition has been switched on since.
    pub ignitions: Option<u32>,
    /// What the car had gone by then, in km.
    pub odometer: Option<f64>,
}

/// What the airbags' module has told of its records.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CrashRecords {
    /// What has come of each of them, as they were asked for.
    pub records: Vec<CrashRecordRead>,
    /// The newest first.
    pub crashes: Vec<Crash>,
    /// They are hits of one trip: the ignition was not switched on between them.
    pub one_trip: bool,
    pub car_number: ModuleCarNumber,
    /// How many fault codes the module holds; none until it has told them.
    pub faults: Option<u32>,
    /// Where the driver sits, by the car's number.
    pub driver: Option<CarSide>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CrashRecordSnapshot {
    pub state: CrashRecordState,
    pub told: CrashRecords,
    /// `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

// ---------------------------------------------------------------------------
// What set the alarm off (`ADR-0065`): the last times the module of the car's
// body remembers. SDD shows them as some fifty numbers in a row. They are
// read, and nothing is written: to erase them the module is unlocked, which
// this product does not do.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AlarmMemoryRequest {
    pub context: VehicleContextInput,
    /// The car's own number: it says the year, by which some are asked another
    /// way, and on which side the driver sits.
    #[serde(default)]
    pub vin: Option<String>,
}

/// Whether the body's module of this car keeps such a memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlarmMemoryOffer {
    Ready,
    NoCheck,
    /// The module itself has said that it gives none.
    NotKept,
    /// The loaded data are older than the reading of it.
    NotInData,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlarmMemoryState {
    Idle,
    Running,
    Finished,
}

/// What has come of asking for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlarmMemoryRead {
    Waiting,
    Read,
    /// What it gave is not of the kind this car's data describe.
    NotUnderstood,
    /// It has one, and does not give it as the car stands now.
    NotNow,
    /// It does not give it.
    Refused,
    NoAnswer,
}

/// What can set the alarm off. A door is one that stood open, a lock one that
/// was unlocked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlarmCause {
    DriverDoor,
    PassengerDoor,
    RearLeftDoor,
    RearRightDoor,
    DriverLock,
    PassengerLock,
    RearLeftLock,
    RearRightLock,
    /// The rear one on the driver's side, whichever that is.
    RearDriverLock,
    RearPassengerLock,
    Bonnet,
    Tailgate,
    TailgateGlass,
    LowerTailgate,
    Roof,
    /// Something moved inside.
    Cabin,
    /// The car was lifted, or rocked.
    Tilt,
    /// Somebody tried to start it.
    Start,
    /// One of the alarm's own modules was taken off.
    Module,
    /// The button on the key.
    Panic,
}

/// One time the alarm went off, as the module wrote it down.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AlarmEvent {
    /// None where the module's number for it is not among those known.
    pub cause: Option<AlarmCause>,
    /// That number.
    pub number: u8,
    /// `2026-12-21`, by the car's own clock. None where the module does not
    /// keep the day, or what it keeps is no day.
    pub day: Option<String>,
    /// `05:47:12`, by the same clock.
    pub time: Option<String>,
    /// The clock has twelve hours, and the module does not say which half of
    /// the day it was.
    pub half_day: bool,
}

/// What the body's module has told of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AlarmMemory {
    pub read: AlarmMemoryRead,
    /// The newest first.
    pub events: Vec<AlarmEvent>,
    /// It remembers so many, and forgets the oldest for a new one.
    pub remembers: u32,
    /// It writes the day down beside the hour.
    pub has_days: bool,
    /// How many fault codes the module holds; none until it has told them.
    pub faults: Option<u32>,
    /// Where the driver sits, by the car's number.
    pub driver: Option<CarSide>,
}

/// The switch behind a cause, where this car shows it live: whether it sees
/// the bonnet closed can be looked at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AlarmSwitch {
    pub cause: AlarmCause,
    pub value: CodeLiveValue,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AlarmMemorySnapshot {
    pub state: AlarmMemoryState,
    pub told: AlarmMemory,
    pub switches: Vec<AlarmSwitch>,
    /// `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

// ---------------------------------------------------------------------------
// How far and how long the car was driven in each of its modes for rough
// ground (`ADR-0068`), by the module that counts it. SDD shows the numbers one
// under another. They are read, and nothing is written: SDD can have them
// erased, which this product does not do.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TerrainModesRequest {
    pub context: VehicleContextInput,
    /// The car's own number: it says what some of SDD's menus ask of a car.
    #[serde(default)]
    pub vin: Option<String>,
}

/// Whether a module of this car counts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TerrainModesOffer {
    Ready,
    NoCheck,
    /// The module itself has said that it gives none.
    NotKept,
    /// The loaded data are older than the reading of them.
    NotInData,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TerrainModesState {
    Idle,
    Running,
    Finished,
}

/// What has come of asking for the distances: of all of them, for without one
/// the sum of the rest says nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TerrainModesRead {
    Waiting,
    Read,
    /// What it gave is no distance a car can have gone.
    NotUnderstood,
    /// It counts, and does not say as the car stands now.
    NotNow,
    /// It does not give them.
    Refused,
    /// It was silent to one of them, or to all.
    NoAnswer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TerrainMode {
    /// On the road, or with nothing set.
    Standard,
    GrassGravelSnow,
    MudRuts,
    Sand,
    RockCrawl,
    /// For the road too, and a lively drive.
    Dynamic,
}

/// How far and how long the car was driven in one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TerrainModeDriven {
    pub mode: TerrainMode,
    pub km: u32,
    /// None where the module has not said, or what it counts the time in
    /// cannot be told from the car's own numbers.
    pub seconds: Option<u32>,
}

/// What the module has told of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TerrainModes {
    pub read: TerrainModesRead,
    /// The road first. A mode this car has not is not among them.
    pub modes: Vec<TerrainModeDriven>,
    /// How many fault codes the module holds; none until it has told them.
    pub faults: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TerrainModesSnapshot {
    pub state: TerrainModesState,
    pub told: TerrainModes,
    /// `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

// ---------------------------------------------------------------------------
// What the car remembers of its past (`ADR-0062`): the numbers a person wants
// to see before buying it. SDD lists each of them and gathers them nowhere.
// They are read, and nothing is written.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CarPastRequest {
    pub context: VehicleContextInput,
    /// The car's own number: each module is this car's if it holds the same.
    #[serde(default)]
    pub vin: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CarPastState {
    Idle,
    Running,
    Finished,
}

/// What a number tells of the car's past, by SDD's own name for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CarPastKind {
    /// How far it has gone since its fault codes were last erased, in km.
    ErasedKilometres,
    /// How many times the engine has warmed up since.
    ErasedWarmUps,
    /// How far it has gone with the engine's lamp on, in km.
    LampKilometres,
    /// Whether the module says that there was a crash: one, or nought.
    Crash,
    /// How many crashes it has counted.
    Crashes,
    /// How far since the oil was changed, and how far to the next service.
    OilKilometres,
    ServiceKilometres,
    /// How many times it ran too hot.
    HotCoolant,
    HotOil,
    HotGearbox,
    /// How far since the diesel's filter last burned itself clean, in km.
    FilterKilometres,
}

/// What has come of asking for one of the numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CarPastRead {
    Waiting,
    Told,
    /// The module answered, and there is no number in what it gave.
    Nothing,
    /// It does not give it.
    Refused,
    NoAnswer,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CarPastReading {
    pub ecu_family: String,
    pub kind: CarPastKind,
    pub read: CarPastRead,
    /// Kilometres or a count.
    pub number: Option<f64>,
}

/// Whose car a module says it is of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CarNumberReading {
    pub ecu_family: String,
    pub car_number: ModuleCarNumber,
    /// The number it holds, where that is another car's, or nobody can say
    /// which of them is the car's own.
    pub other: Option<String>,
}

/// The tests the engine makes of itself since its codes were erased: one that
/// is not finished yet says that they were erased, or the battery taken off,
/// not long ago.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct EngineOwnTests {
    pub done: u32,
    pub left: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CarPastSnapshot {
    pub state: CarPastState,
    pub asked: u32,
    pub planned: u32,
    pub readings: Vec<CarPastReading>,
    pub numbers: Vec<CarNumberReading>,
    /// Asked where no module has told how long ago the codes were erased.
    pub own_tests: Option<EngineOwnTests>,
    /// `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
    pub route_validation: String,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}

/// One code of a session kept on this computer: the block that held it, the
/// code worded as the loaded data words it, and whether the check's first
/// read of the block held it already.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptCode {
    pub ecu_family: String,
    pub dtc: DtcSummary,
    /// The first read did not hold it: the engine's start brought it, say.
    pub late: bool,
    /// What its module kept with it, where the session asked (`ADR-0052`).
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    pub kept: Option<FaultRecords>,
}

/// The car a kept session is of, as its file describes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptCar {
    /// The number the car gave of itself, where it gave one.
    pub vin: Option<String>,
    /// The year that number says.
    pub model_year: Option<u16>,
    /// The car as it was described to be read: its year is its marker's first.
    pub vehicle: VehicleContextInput,
}

/// A session kept on this computer, as its file holds it (the history of
/// ProwlOne DX, `ADR-0049`): what the check found, and what was done after it.
/// Read from the file, never written back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptSession {
    #[cfg_attr(test, ts(type = "number"))]
    pub started_unix_ms: u64,
    /// Whose it is: in the history of one car its own, in that of every car
    /// what the sessions are told apart by.
    #[serde(default)]
    pub car: Option<KeptCar>,
    /// The blocks the check asked, in its order: those that answered, and
    /// those that did not.
    pub answered: Vec<String>,
    pub silent: Vec<String>,
    /// The blocks that answered without giving their codes: a refusal, or an
    /// answer whose codes the file does not hold (2026-12-22). Their codes
    /// are not known, which is neither some nor none.
    pub untold: Vec<String>,
    /// The car's blocks the check did not ask: those behind a gateway that
    /// passes requests on only when told, and the rest.
    pub behind_gateway: Vec<String>,
    pub not_read: Vec<String>,
    /// The codes each block held by its last read before its codes were
    /// cleared: what the car had to say by the end of the session.
    pub codes: Vec<KeptCode>,
    /// The blocks whose codes were cleared.
    pub cleared: Vec<String>,
    /// The blocks a clear went out to and that did not answer it: whether
    /// they cleared is not known (2027-01-01).
    #[serde(default)]
    pub unanswered_clears: Vec<String>,
    /// The cable's voltage when the check began, and with the engine
    /// running where it ran.
    pub check_millivolts: Option<u32>,
    pub running_millivolts: Option<u32>,
    /// Each block's running total as the session's last mileage survey
    /// read it (`ADR-0024`).
    pub mileage: Vec<MileageReading>,
    /// The gateways whose blocks were read through them.
    pub gateways: Vec<String>,
    /// Whether live values were read.
    pub live_read: bool,
    /// The last check of the stop-start system (`ADR-0055`).
    #[serde(default)]
    pub stop_start: Option<KeptStopStart>,
    /// The last check for misfires by cylinder (`ADR-0056`).
    #[serde(default)]
    pub misfire: Option<KeptMisfire>,
    /// The last check of what the gearbox has learned (`ADR-0057`).
    #[serde(default)]
    pub gearbox: Option<KeptGearbox>,
    /// The last check of whether its gears engage and hold (`ADR-0057`).
    #[serde(default)]
    pub gears: Option<KeptGears>,
    /// The last check of the mixture the engine burns (`ADR-0058`).
    #[serde(default)]
    pub fuel_trim: Option<KeptFuelTrim>,
    /// The last check of the timing chain (`ADR-0067`).
    #[serde(default)]
    pub timing_chain: Option<KeptTimingChain>,
    /// The last check of the exhaust fluid, or the drive after it
    /// (`ADR-0059`).
    #[serde(default)]
    pub adblue: Option<KeptAdBlue>,
    /// What the airbags' module remembered of crashes, as it was last read
    /// (`ADR-0060`).
    #[serde(default)]
    pub crash_records: Option<CrashRecords>,
    /// What set the alarm off, as it was last read (`ADR-0065`).
    #[serde(default)]
    pub alarm_memory: Option<AlarmMemory>,
    /// How far it was driven in each of its modes for rough ground, as it was
    /// last read (`ADR-0068`).
    #[serde(default)]
    pub terrain_modes: Option<TerrainModes>,
    /// The blocks read through their gateway whose part number was not told
    /// from the gateway's: their codes may be the gateway's own (the re-audit
    /// of 2026-12-22, finding 10).
    #[serde(default)]
    pub may_be_gateway: Vec<String>,
    /// The application and the version that read the car, as the file names
    /// them; the version alone in a file from before 2.2.1.
    #[serde(default)]
    pub written_by: Option<String>,
}

/// The sessions kept on this computer, a car's or every car's, newest first,
/// the one under way left out: the window has it as it stands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SessionHistorySnapshot {
    /// Whether sessions are kept at all: the digital model's are not
    /// (`ADR-0020`).
    pub kept: bool,
    pub sessions: Vec<KeptSession>,
    /// Files in the folder that are no session of ours, left out.
    pub unreadable: u32,
}

/// What a file holds that was opened as a session's (`ADR-0049`, 2027-01-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SessionFileState {
    Opened,
    /// The file is gone, or the system does not give it.
    Unreadable,
    /// Another program's file, or only a part of one of ours.
    NotASession,
    /// The digital model's session, which is no car's (`ADR-0020`).
    DigitalModel,
    /// A session in which no car said a word.
    NoCar,
}

/// A session's file opened from where the person keeps it: carried here from
/// another computer, and not written to this one's history.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SessionFileSnapshot {
    pub state: SessionFileState,
    /// The session, its codes in the words of its own car's data; none
    /// unless it was opened.
    pub session: Option<KeptSession>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct MileageSurveySnapshot {
    pub state: MileageSurveyState,
    pub readings: Vec<MileageReading>,
    /// Reads planned, attempted and answered.
    pub planned: u32,
    pub asked: u32,
    pub answered: u32,
    /// The highest running total found, the module that holds it, and the
    /// unit the catalogue gives it.
    pub highest: Option<f64>,
    pub highest_module: Option<String>,
    pub unit: Option<String>,
    /// `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
    pub route_validation: String,
    /// Modules whose data name a mileage and that the survey could not
    /// plan, each once, with the resolver's reason: what is not read yet is
    /// said, not left out.
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<Vec<ModuleRefusal>>", optional))]
    pub refused: Vec<ModuleRefusal>,
    pub error: Option<DiagnosticError>,
    pub report_available: bool,
}
