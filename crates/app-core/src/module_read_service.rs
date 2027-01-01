//! Live read of one module (ADR-0015): resolve the plan from the loaded
//! library, prepare the transaction, hand it to the adapter, decode the
//! answer, keep a report. The work happens in the crates; this file holds
//! the last result and the wording.

use crate::diagnostic_service::map_mongoose_error;
use crate::read_record::adapter_trace;
use app_contracts::{
    AdapterInfo, DecodedParameterSummary, DiagnosticError, DiagnosticErrorCategory,
    DiagnosticExecutionStage, DtcSummary, ModuleReadKind, ModuleReadReport, ModuleReadRequest,
    ModuleReadSnapshot, ModuleReadState, VehicleContextInput,
};
use diagnostic_environment::{
    DiagnosticEnvironmentResolution, ReadableIdentifier, ReadableParameter,
};
use diagnostic_session::decode::decode_parameters;
use diagnostic_session::{validation_label, vehicle_context, KnowledgeLibrary};
use mongoose_jlr::{ExchangeTrace, MongooseDiagnosticError, MongooseUdsReadResult};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_dtc_by_status_mask, decode_response, prepare_read_only_transaction,
    DiagnosticTargetIdentity, DtcRecord, DtcStatusMask, DtcStatusReport, PreparedUdsTransaction,
    ReadOnlyUdsIntent, UdsReadOutcome, READ_DATA_BY_IDENTIFIER_CAPABILITY,
    READ_DTC_INFORMATION_CAPABILITY,
};

static SESSION_COUNTER: AtomicU64 = AtomicU64::new(1);

/// The human names of the reads that bring a module's fault codes: over UDS,
/// and over the two K-line protocols. A clear (`ADR-0036`) is offered only
/// for a module one of these has read in this session.
pub const FAULT_CODES_OPERATION: &str = "Read fault codes";
pub const DS2_FAULT_MEMORY_OPERATION: &str = "Read the DS2 fault memory";
pub const KWP_FAULT_CODES_OPERATION: &str = "Read the KWP2000 fault codes";

/// A read the library could plan: the typed transaction plus what the UI
/// shows about it before anything is sent.
#[derive(Debug)]
pub struct PreparedModuleRead {
    pub transaction: PreparedUdsTransaction,
    pub operation: String,
    pub route_validation: String,
}

/// Why a module is not asked: it kept silent when it was asked before.
pub(crate) const SILENT_BEFORE: &str =
    "the module kept silent when it was asked before, so it was not asked again";

#[derive(Default)]
pub struct ModuleReadService {
    last: Option<(ModuleReadSnapshot, ModuleReadReport)>,
    /// The last successful fault-code read of each module in this session,
    /// by family: what a clear (`ADR-0036`) is allowed to erase, because the
    /// record already keeps it.
    fault_codes: BTreeMap<String, (ModuleReadSnapshot, ModuleReadReport)>,
    /// The link to the car each of those was read on (ADR-0036, amended
    /// 2026-12-22), and the link of the read in hand.
    links: BTreeMap<String, u64>,
    link: u64,
    /// Whether each module answered when it was last asked, and on which link
    /// to the car: see `hear`.
    presence: BTreeMap<String, (u64, bool)>,
}

impl ModuleReadService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> ModuleReadSnapshot {
        self.last
            .as_ref()
            .map(|(snapshot, _)| snapshot.clone())
            .unwrap_or_else(idle)
    }

    /// Resolve and prepare without touching the adapter. Every refusal is a
    /// `DiagnosticError` in the preparation stage with the resolver's words.
    pub fn prepare(
        library: &KnowledgeLibrary,
        request: &ModuleReadRequest,
    ) -> Result<PreparedModuleRead, DiagnosticError> {
        let context = vehicle_context(&request.context);
        let (capability, operation) = match request.kind {
            ModuleReadKind::FaultCodes => (
                READ_DTC_INFORMATION_CAPABILITY,
                FAULT_CODES_OPERATION.to_string(),
            ),
            ModuleReadKind::Identifier => (
                READ_DATA_BY_IDENTIFIER_CAPABILITY,
                format!(
                    "Read identifier {}",
                    request.identifier.as_deref().unwrap_or("(none)")
                ),
            ),
        };
        let (resolution, route_validation) =
            resolve_route(library, &context, &request.ecu_family, capability)?;

        let target = DiagnosticTargetIdentity::family(&request.ecu_family)
            .map_err(|error| preparation_error(error.to_string()))?;
        let intent = match request.kind {
            ModuleReadKind::FaultCodes => {
                ReadOnlyUdsIntent::read_dtc_information(target, DtcStatusMask::FailedOrStored)
            }
            ModuleReadKind::Identifier => {
                let identifier = parse_identifier(request.identifier.as_deref())?;
                ReadOnlyUdsIntent::read_data_by_identifier(target, identifier)
            }
        };
        // The module's identifiers are looked up only for a read that names
        // one: a fault-code read names none, and the list walks every record
        // of the module, the engine controller's being the longest.
        let readable = match request.kind {
            ModuleReadKind::Identifier => readable_for(library, &context, &request.ecu_family),
            ModuleReadKind::FaultCodes => Vec::new(),
        };
        let transaction = prepare_read_only_transaction(&resolution, intent, &readable)
            .map_err(|error| preparation_error(error.to_string()))?;
        Ok(PreparedModuleRead {
            transaction,
            operation,
            route_validation,
        })
    }
}

/// What a module may be read by on this car: the catalogue's list of it and
/// what SDD draws live of it (ADR-0061), what it may know beyond them
/// (ADR-0064), then SDD's generic identifiers it does not already hold
/// (ADR-0044) - offered as SDD offers them, and declined by the module at read
/// time when it lacks one.
pub(crate) fn readable_for(
    library: &KnowledgeLibrary,
    context: &diagnostic_session::VehicleContext,
    ecu_family: &str,
) -> Vec<ReadableIdentifier> {
    let read_by = library.read_by(context, ecu_family);
    let mut beyond: BTreeMap<u16, ReadableIdentifier> = BTreeMap::new();
    for one in &read_by.beyond {
        beyond.insert(one.identifier, one.clone());
    }
    let mut readable = read_by.identifiers.clone();
    let own: BTreeSet<u16> = readable.iter().map(|entry| entry.identifier).collect();
    for entry in library.generic_identifiers() {
        if let Some(known) = beyond.get_mut(&entry.identifier) {
            // Both lists offer it, and each by its own names.
            let named: BTreeSet<String> = known
                .parameters
                .iter()
                .map(|one| one.name.clone())
                .collect();
            let others = entry.parameters.iter();
            let others = others.filter(|one| !named.contains(&one.name));
            known.parameters.extend(others.cloned());
        } else if !own.contains(&entry.identifier) {
            readable.push(entry.clone());
        }
    }
    readable.extend(beyond.into_values());
    readable
}

/// An answer's values, as a window is told them.
pub(crate) fn values_of(
    parameters: &[ReadableParameter],
    data: &[u8],
) -> Vec<DecodedParameterSummary> {
    let values = decode_parameters(parameters, data).into_iter();
    values
        .map(|value| DecodedParameterSummary {
            name: value.name,
            name_texts: value.name_texts,
            raw: value.raw,
            value: value.value,
            unit: value.unit,
            state: value.state,
            state_texts: value.state_texts,
            note: value.note,
        })
        .collect()
}

/// The module's route for `capability`, resolved, with its validation
/// label; every refusal is a preparation error in the resolver's words.
pub(crate) fn resolve_route(
    library: &KnowledgeLibrary,
    context: &diagnostic_session::VehicleContext,
    ecu_family: &str,
    capability: &str,
) -> Result<(Arc<DiagnosticEnvironmentResolution>, String), DiagnosticError> {
    let resolution = library
        .route(context, ecu_family, capability)
        .map_err(|error| preparation_error(error.to_string()))?;
    let route_validation = match resolution.as_ref() {
        DiagnosticEnvironmentResolution::Resolved(plan) => {
            validation_label(plan.validation_state).to_string()
        }
        DiagnosticEnvironmentResolution::Indeterminate {
            unresolved_facts, ..
        } => {
            let facts: Vec<String> = unresolved_facts
                .iter()
                .map(|fact| format!("{:?}: {}", fact.field, fact.reason))
                .collect();
            return Err(preparation_error(format!(
                "the route to {} cannot be resolved from the loaded data: {}",
                ecu_family,
                facts.join("; ")
            )));
        }
        DiagnosticEnvironmentResolution::Conflict { conflicts, .. } => {
            let fields: Vec<String> = conflicts
                .iter()
                .map(|conflict| format!("{:?}", conflict.field))
                .collect();
            return Err(preparation_error(format!(
                "the loaded data disagrees about {} for {}",
                fields.join(", "),
                ecu_family
            )));
        }
    };
    Ok((resolution, route_validation))
}

impl ModuleReadService {
    pub fn finish(
        &mut self,
        request: &ModuleReadRequest,
        prepared: Option<&PreparedModuleRead>,
        adapter: Option<&AdapterInfo>,
        library: Option<&KnowledgeLibrary>,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
    ) -> ModuleReadSnapshot {
        self.finish_with_trace(request, prepared, adapter, library, result, None)
    }

    /// `finish`, with what the adapter did around the read (`ADR-0042`) for
    /// the record — fetched after the read whatever it returned, so a read
    /// that brought nothing still says how far the request got.
    pub fn finish_with_trace(
        &mut self,
        request: &ModuleReadRequest,
        prepared: Option<&PreparedModuleRead>,
        adapter: Option<&AdapterInfo>,
        library: Option<&KnowledgeLibrary>,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
    ) -> ModuleReadSnapshot {
        let mut snapshot = idle();
        snapshot.ecu_family = request.ecu_family.clone();
        if let Some(prepared) = prepared {
            snapshot.operation = prepared.operation.clone();
            snapshot.route_id = prepared.transaction.backend_route().to_string();
            snapshot.route_validation = prepared.route_validation.clone();
            snapshot.request_hex = hex(prepared.transaction.encoded_payload());
        }

        let outcome: Result<(MongooseUdsReadResult, UdsReadOutcome), DiagnosticError> =
            match (result, prepared) {
                (Ok(raw), Some(prepared)) => {
                    match decode_response(&prepared.transaction, &raw.raw_diagnostic_response) {
                        Ok(Some(outcome)) => Ok((raw, outcome)),
                        Ok(None) => Err(DiagnosticError {
                            category: DiagnosticErrorCategory::MalformedDiagnosticResponse,
                            message: "Malformed diagnostic response".into(),
                            technical_details: Some(
                                "the final answer was still ResponsePending".into(),
                            ),
                            stage: DiagnosticExecutionStage::DiagnosticDecode,
                        }),
                        Err(error) => Err(DiagnosticError {
                            category: DiagnosticErrorCategory::MalformedDiagnosticResponse,
                            message: "Malformed diagnostic response".into(),
                            technical_details: Some(error.to_string()),
                            stage: DiagnosticExecutionStage::DiagnosticDecode,
                        }),
                    }
                }
                (Ok(_), None) => Err(DiagnosticError {
                    category: DiagnosticErrorCategory::InternalFailure,
                    message: "Diagnostic execution failed".into(),
                    technical_details: Some("a result arrived without a prepared read".into()),
                    stage: DiagnosticExecutionStage::Preparation,
                }),
                (Err(error), _) => Err(error),
            };

        snapshot.request_reached_bus = trace
            .as_ref()
            .or(outcome.as_ref().ok().map(|(raw, _)| &raw.trace))
            .and_then(ExchangeTrace::reached_the_bus);

        let mut decoded_result = None;
        match &outcome {
            Ok((raw, decoded)) => {
                snapshot.state = ModuleReadState::Succeeded;
                snapshot.responder = Some(format!("0x{:03X}", raw.responder));
                snapshot.raw_response_hex = Some(hex(&raw.raw_diagnostic_response));
                snapshot.pending_responses = raw.pending_responses;
                match decoded {
                    UdsReadOutcome::DataByIdentifier { identifier, data } => {
                        snapshot.data_hex = Some(hex(data));
                        let parameters = prepared
                            .and_then(|value| value.transaction.readable_identifier())
                            .map(|identifier| identifier.parameters.clone())
                            .unwrap_or_default();
                        snapshot.parameters = values_of(&parameters, data);
                        decoded_result = Some(format!(
                            "identifier 0x{identifier:04X}: {} ({} bytes)",
                            hex(data),
                            data.len()
                        ));
                    }
                    UdsReadOutcome::DtcReport(report) => {
                        snapshot.dtcs =
                            dtc_summaries(report, library, &request.ecu_family, &request.context);
                        decoded_result = Some(format!(
                            "{} fault code(s), availability mask 0x{:02X}",
                            report.records.len(),
                            report.status_availability_mask
                        ));
                    }
                    // What a module keeps of one code is asked by the run of
                    // `fault_record_service`, never by a single read.
                    UdsReadOutcome::DtcRecords(_) => {
                        decoded_result = Some("the records of one fault code".into());
                    }
                    UdsReadOutcome::Negative(negative) => {
                        snapshot.negative_response = Some(format!("{:?}", negative.code));
                        decoded_result = Some(format!(
                            "negative response {:?} to service 0x{:02X}",
                            negative.code, negative.request_service_id
                        ));
                    }
                }
            }
            Err(error) => {
                snapshot.state = ModuleReadState::Failed;
                snapshot.error = Some(error.clone());
            }
        }
        snapshot.report_available = true;
        // The link the read was made over, for the clear or the routine the
        // person confirms on it to name back (the re-audit of 2026-12-22).
        snapshot.link = self.link;

        let report = build_report(
            request,
            prepared,
            adapter,
            &snapshot,
            outcome.as_ref().ok().map(|(raw, _)| raw),
            decoded_result,
            trace.as_ref(),
        );
        self.hear(
            &request.ecu_family,
            self.link,
            request.kind == ModuleReadKind::FaultCodes,
            snapshot.error.as_ref(),
        );
        self.last = Some((snapshot.clone(), report));
        self.remember_fault_codes();
        snapshot
    }

    /// What a read told of its module being there: an answer, a refusal too,
    /// or silence (2026-12-26). The check asks for the codes, and its word is
    /// the last one; any other read that meets silence says so only of a
    /// module nobody has asked yet, for one that answered the check and is
    /// silent to one identifier is there. A read that failed before the module
    /// says nothing of it.
    pub fn hear(
        &mut self,
        ecu_family: &str,
        link: u64,
        check: bool,
        error: Option<&DiagnosticError>,
    ) {
        let answered = match error.map(|error| error.category) {
            None | Some(DiagnosticErrorCategory::MalformedDiagnosticResponse) => true,
            Some(DiagnosticErrorCategory::NoResponseFromEcu) => false,
            Some(_) => return,
        };
        let asked = self
            .presence
            .get(ecu_family)
            .is_some_and(|(on, _)| *on == link);
        if answered || check || !asked {
            self.presence
                .insert(ecu_family.to_string(), (link, answered));
        }
    }

    /// The modules that kept silent on this link: what else they may hold is
    /// not asked for. Two seconds each, for every identifier, were 323 of the
    /// 333 the third tester waited for the passports.
    pub fn silent_on(&self, link: u64) -> BTreeSet<String> {
        self.presence
            .iter()
            .filter(|(_, known)| **known == (link, false))
            .map(|(family, _)| family.clone())
            .collect()
    }

    /// A run over the modules begins. Where none has answered on this link the
    /// silence was the car's and no module's own - the ignition was off - and
    /// every module is asked anew.
    pub fn forget_a_silent_car(&mut self, link: u64) {
        if !self.presence.values().any(|known| *known == (link, true)) {
            self.presence.clear();
        }
    }

    /// The last read was answered by the bench (ADR-0020): its validation is
    /// `SYNTHETIC`, in the snapshot and in the report, whatever the route's
    /// own state was.
    pub fn mark_synthetic(&mut self) -> ModuleReadSnapshot {
        if let Some((snapshot, report)) = self.last.as_mut() {
            snapshot.route_validation = "SYNTHETIC".into();
            report.route_validation = "SYNTHETIC".into();
        }
        self.remember_fault_codes();
        self.snapshot()
    }

    /// Keep the last read where it is a module's successful fault-code read,
    /// so a clear can be offered for that module and can say what it erased.
    fn remember_fault_codes(&mut self) {
        let Some((snapshot, report)) = &self.last else {
            return;
        };
        let brings_codes = matches!(
            snapshot.operation.as_str(),
            FAULT_CODES_OPERATION | DS2_FAULT_MEMORY_OPERATION | KWP_FAULT_CODES_OPERATION
        );
        // A refusal brought no codes: it is no read of them (ADR-0036,
        // amended 2026-12-22), and a read that brought them stays.
        if brings_codes
            && snapshot.state == ModuleReadState::Succeeded
            && snapshot.negative_response.is_none()
        {
            self.fault_codes.insert(
                snapshot.ecu_family.clone(),
                (snapshot.clone(), report.clone()),
            );
            self.links.insert(snapshot.ecu_family.clone(), self.link);
        }
    }

    /// What was read of a module is not what it holds any more: a clear went
    /// to it, or a routine ran in it. Its codes ground no clear until they are
    /// read again (the third review, finding 03); the read itself stays on the
    /// session's record.
    pub fn forget_fault_codes(&mut self, ecu_family: &str) {
        self.fault_codes.remove(ecu_family);
        self.links.remove(ecu_family);
    }

    /// The link to the car the next read is made on.
    pub fn on_link(&mut self, link: u64) {
        self.link = link;
    }

    /// The last fault-code read of a module, if it was made on this link to
    /// the car: a clear erases only what was read of the car it is sent to.
    pub fn last_fault_codes_on(
        &self,
        ecu_family: &str,
        link: u64,
    ) -> Option<&(ModuleReadSnapshot, ModuleReadReport)> {
        self.fault_codes
            .get(ecu_family)
            .filter(|_| self.links.get(ecu_family) == Some(&link))
    }

    /// The codes a module gave over UDS when they were last read on this link,
    /// as it wrote them: what it can be asked about one by one (`ADR-0052`).
    pub fn uds_codes_on(&self, ecu_family: &str, link: u64) -> Option<Vec<DtcRecord>> {
        let (snapshot, _) = self.last_fault_codes_on(ecu_family, link)?;
        if snapshot.operation != FAULT_CODES_OPERATION {
            return None;
        }
        let answer = bytes_of(snapshot.raw_response_hex.as_deref()?)?;
        let report = decode_dtc_by_status_mask(answer.strip_prefix(&[0x59, 0x02])?).ok()?;
        Some(report.records)
    }

    /// The last successful fault-code read of a module in this session, on
    /// whatever link; the clear itself asks `last_fault_codes_on`.
    #[cfg(test)]
    pub fn last_fault_codes(
        &self,
        ecu_family: &str,
    ) -> Option<&(ModuleReadSnapshot, ModuleReadReport)> {
        self.fault_codes.get(ecu_family)
    }

    /// Take in a read another path made — today the K-line's (`ADR-0029`
    /// slice B). The panel and the session report read from here, so a read
    /// that does not pass through this service would otherwise be invisible
    /// to both.
    pub fn adopt(
        &mut self,
        mut snapshot: ModuleReadSnapshot,
        report: ModuleReadReport,
    ) -> ModuleReadSnapshot {
        snapshot.link = self.link;
        self.last = Some((snapshot.clone(), report));
        self.remember_fault_codes();
        snapshot
    }

    /// The last read's record, for the session's own.
    pub fn last_record(&self) -> Option<ModuleReadReport> {
        self.last.as_ref().map(|(_, report)| report.clone())
    }

    pub fn report_json(&self) -> Result<String, String> {
        let (_, report) = self
            .last
            .as_ref()
            .ok_or_else(|| "No module read report is available yet".to_owned())?;
        serde_json::to_string_pretty(report).map_err(|error| error.to_string())
    }
}

pub fn map_live_error(error: MongooseDiagnosticError) -> DiagnosticError {
    map_mongoose_error(error)
}

/// The error in the shell's words, with what the adapter did around the
/// read appended (`ADR-0042`): whether the transmit was acknowledged and
/// with which word, how many frames came, what the adapter said on its own,
/// how the close went — so the record says what the first two real-car
/// sessions could not.
pub fn map_live_error_with_trace(
    error: MongooseDiagnosticError,
    trace: Option<&ExchangeTrace>,
) -> DiagnosticError {
    let mut mapped = map_mongoose_error(error);
    if let Some(trace) = trace {
        let details = mapped.technical_details.take().unwrap_or_default();
        mapped.technical_details = Some(if details.is_empty() {
            format!("adapter: {trace}")
        } else {
            format!("{details}; adapter: {trace}")
        });
    }
    mapped
}

pub fn adapter_unavailable() -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::AdapterNotFound,
        message: "Adapter not found".into(),
        technical_details: Some("connect and verify the adapter before reading a module".into()),
        stage: DiagnosticExecutionStage::AdapterValidation,
    }
}

/// The codes a read of them brought, for its record: `None` where the module
/// gave none to tell of, and no code where it said it holds none. SDD's help
/// on each stays in the library, being most of the text.
pub(crate) fn codes_for_the_record(
    kind: ModuleReadKind,
    snapshot: &ModuleReadSnapshot,
) -> Option<Vec<DtcSummary>> {
    let given = kind == ModuleReadKind::FaultCodes
        && snapshot.error.is_none()
        && snapshot.negative_response.is_none();
    given.then(|| {
        snapshot
            .dtcs
            .iter()
            .map(|dtc| DtcSummary {
                help: Vec::new(),
                help_texts: BTreeMap::new(),
                help_note: None,
                help_pending: false,
                ..dtc.clone()
            })
            .collect()
    })
}

/// The codes of one answer, worded as the loaded data words them for the
/// module that gave it.
pub(crate) fn dtc_summaries(
    report: &DtcStatusReport,
    library: Option<&KnowledgeLibrary>,
    ecu_family: &str,
    context: &VehicleContextInput,
) -> Vec<DtcSummary> {
    report
        .records
        .iter()
        .map(|record| {
            let code = record.j2012_code();
            let described = library
                .map(|library| {
                    library.describe_dtc_at_once(
                        &code,
                        record.failure_type_byte(),
                        ecu_family,
                        &vehicle_context(context),
                    )
                })
                .unwrap_or_default();
            DtcSummary {
                code,
                failure_type: format!("{:02X}", record.failure_type_byte()),
                status: format!("{:02X}", record.status),
                present: None,
                description: described.description,
                description_scope: described.description_scope,
                failure_type_text: described.failure_type_text,
                failure_type_texts: described.failure_type_texts,
                description_data_texts: described.description_data_texts,
                description_texts: described.description_texts,
                help: described.help,
                help_texts: described.help_texts,
                help_note: described.help_note,
                help_pending: described.help_pending,
            }
        })
        .collect()
}

pub(crate) fn idle() -> ModuleReadSnapshot {
    ModuleReadSnapshot {
        state: ModuleReadState::Idle,
        ecu_family: String::new(),
        operation: String::new(),
        route_id: String::new(),
        route_validation: String::new(),
        request_hex: String::new(),
        responder: None,
        raw_response_hex: None,
        data_hex: None,
        parameters: Vec::new(),
        dtcs: Vec::new(),
        negative_response: None,
        pending_responses: 0,
        request_reached_bus: None,
        error: None,
        report_available: false,
        link: 0,
    }
}

pub(crate) fn preparation_error(details: String) -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The module cannot be read with the loaded data".into(),
        technical_details: Some(details),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn parse_identifier(text: Option<&str>) -> Result<u16, DiagnosticError> {
    let text = text
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| preparation_error("no identifier was chosen".into()))?;
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    u16::from_str_radix(digits, 16)
        .map_err(|_| preparation_error(format!("'{text}' is not a 16-bit identifier")))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The bytes a record keeps as text.
pub(crate) fn bytes_of(hex: &str) -> Option<Vec<u8>> {
    hex.split_whitespace()
        .map(|byte| u8::from_str_radix(byte, 16).ok())
        .collect()
}

fn build_report(
    request: &ModuleReadRequest,
    prepared: Option<&PreparedModuleRead>,
    adapter: Option<&AdapterInfo>,
    snapshot: &ModuleReadSnapshot,
    raw: Option<&MongooseUdsReadResult>,
    decoded_result: Option<String>,
    trace: Option<&ExchangeTrace>,
) -> ModuleReadReport {
    let timestamp_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(u64::MAX);
    let counter = SESSION_COUNTER.fetch_add(1, Ordering::Relaxed);
    let transaction = prepared.map(|value| &value.transaction);
    ModuleReadReport {
        schema_version: 1,
        application_version: env!("CARGO_PKG_VERSION").into(),
        timestamp_unix_ms,
        session_id: format!("f10-{timestamp_unix_ms}-{counter}"),
        execution_source: "LIVE_MONGOOSE".into(),
        adapter_model: adapter
            .map(|value| value.name.clone())
            .unwrap_or_else(|| "MongoosePro JLR".into()),
        usb_vid: adapter
            .map(|value| format!("{:04X}", value.usb_vid))
            .unwrap_or_else(|| "18E1".into()),
        usb_pid: adapter
            .map(|value| format!("{:04X}", value.usb_pid))
            .unwrap_or_else(|| "0104".into()),
        adapter_board_info_result: adapter
            .map(|value| format!("OK / {}", value.board_info.response_command))
            .unwrap_or_else(|| "NOT_AVAILABLE".into()),
        vehicle: request.context.clone(),
        ecu_family: request.ecu_family.clone(),
        operation: snapshot.operation.clone(),
        logical_bus: transaction
            .map(|value| value.logical_network().to_string())
            .unwrap_or_default(),
        backend_route: snapshot.route_id.clone(),
        physical_route: transaction
            .map(|value| {
                format!(
                    "{} pins {}",
                    value.physical_connector(),
                    value
                        .physical_pins()
                        .iter()
                        .map(u8::to_string)
                        .collect::<Vec<_>>()
                        .join("/")
                )
            })
            .unwrap_or_default(),
        bitrate_bps: transaction.map(|value| value.bitrate_bps()),
        route_validation: snapshot.route_validation.clone(),
        protocol: transaction
            .map(|value| value.protocol_family().to_string())
            .unwrap_or_default(),
        request_id: transaction
            .map(|value| format!("0x{:03X}", value.physical_request_id().value()))
            .unwrap_or_default(),
        expected_response_id: transaction
            .map(|value| format!("0x{:03X}", value.expected_response_id().value()))
            .unwrap_or_default(),
        capability: transaction
            .map(|value| value.capability_id().to_string())
            .unwrap_or_default(),
        request_payload: snapshot.request_hex.clone(),
        actual_responder: snapshot.responder.clone(),
        raw_diagnostic_response: raw.map(|value| hex(&value.raw_diagnostic_response)),
        decoded_result,
        pending_responses: raw.map(|value| value.pending_responses).unwrap_or(0),
        timeout_or_error_category: snapshot.error.as_ref().map(|value| value.category),
        error_message: snapshot
            .error
            .as_ref()
            .map(app_contracts::DiagnosticError::words),
        adapter_trace: trace.or(raw.map(|value| &value.trace)).map(adapter_trace),
        timing: None,
        fault_codes: codes_for_the_record(request.kind, snapshot),
        execution_stage: snapshot
            .error
            .as_ref()
            .map(|value| value.stage)
            .unwrap_or(DiagnosticExecutionStage::Completed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_contracts::VehicleContextInput;
    use diagnostic_environment::{ReadableIdentifier, ValidationState};
    use jlr_profiles::{x250_2010_supercharged_ecm_environment, ECU_FAMILY};
    use mongoose_jlr::{TransmitAcknowledgement, UnsolicitedFrame, VehicleRouteId};
    use uds_execution::UDS_PROTOCOL_FAMILY;

    fn request(kind: ModuleReadKind) -> ModuleReadRequest {
        ModuleReadRequest {
            ecu_family: ECU_FAMILY.into(),
            kind,
            identifier: Some("0x1945".into()),
            context: VehicleContextInput {
                vehicle_program: "PROG".into(),
                model_year: Some(2010),
                ..VehicleContextInput::default()
            },
        }
    }

    /// A prepared read built on the F8 profile's route evidence with the
    /// fields a UDS read needs, so that decoding and reporting can be tested
    /// without a library.
    fn prepared(kind: ModuleReadKind) -> PreparedModuleRead {
        let DiagnosticEnvironmentResolution::Resolved(mut plan) =
            x250_2010_supercharged_ecm_environment()
        else {
            unreachable!()
        };
        plan.protocol_family.value = UDS_PROTOCOL_FAMILY.into();
        plan.addressing_mode.value = "normal".into();
        let target = DiagnosticTargetIdentity::family(ECU_FAMILY).unwrap();
        let (intent, capability, operation) = match kind {
            ModuleReadKind::FaultCodes => (
                ReadOnlyUdsIntent::read_dtc_information(target, DtcStatusMask::FailedOrStored),
                READ_DTC_INFORMATION_CAPABILITY,
                "Read fault codes",
            ),
            ModuleReadKind::Identifier => (
                ReadOnlyUdsIntent::read_data_by_identifier(target, 0x1945),
                READ_DATA_BY_IDENTIFIER_CAPABILITY,
                "Read identifier 0x1945",
            ),
        };
        plan.read_only_capability.value.id = capability.into();
        let readable = ReadableIdentifier {
            identifier: 0x1945,
            parameters: Vec::new(),
            evidence: Vec::new(),
            validation_state: ValidationState::SourceBacked,
            qualification: diagnostic_environment::ReadableQualification::Module,
        };
        PreparedModuleRead {
            transaction: prepare_read_only_transaction(
                &DiagnosticEnvironmentResolution::Resolved(plan),
                intent,
                &[readable],
            )
            .unwrap(),
            operation: operation.into(),
            route_validation: "SOURCE_BACKED".into(),
        }
    }

    fn raw(bytes: &[u8]) -> MongooseUdsReadResult {
        MongooseUdsReadResult {
            route: VehicleRouteId::HsCan,
            responder: 0x7E8,
            request_payload: vec![0x19, 0x02, 0xAF],
            raw_diagnostic_response: bytes.to_vec(),
            pending_responses: 1,
            trace: ExchangeTrace::default(),
        }
    }

    /// `ADR-0042`: what the adapter did around a read that brought nothing
    /// is in the record — structured, and in the error's words.
    #[test]
    fn a_failed_read_carries_the_adapter_trace_in_its_record_and_its_words() {
        let mut service = ModuleReadService::new();
        let prepared = prepared(ModuleReadKind::Identifier);
        let trace = ExchangeTrace {
            transmits: 1,
            last_acknowledgement: Some(TransmitAcknowledgement {
                status: 0x100,
                message: String::new(),
                waited_ms: 3,
            }),
            indications: 1,
            last_indication: Some(UnsolicitedFrame {
                command: 0x000A,
                sequence: 4,
                status: Some(0),
            }),
            ..ExchangeTrace::default()
        };
        let snapshot = service.finish_with_trace(
            &request(ModuleReadKind::Identifier),
            Some(&prepared),
            None,
            None,
            Err(map_live_error_with_trace(
                MongooseDiagnosticError::Timeout,
                Some(&trace),
            )),
            Some(trace),
        );
        assert_eq!(snapshot.state, ModuleReadState::Failed);

        let report: ModuleReadReport =
            serde_json::from_str(&service.report_json().unwrap()).unwrap();
        let recorded = report.adapter_trace.expect("the trace is in the record");
        assert_eq!(recorded.transmits, 1);
        assert_eq!(
            recorded.acknowledgement_status.as_deref(),
            Some("0x00000100")
        );
        assert_eq!(
            recorded.acknowledgement_status_name.as_deref(),
            Some("eMsgQueued")
        );
        assert_eq!(recorded.acknowledgement_message, None);
        assert_eq!(recorded.acknowledgement_wait_ms, Some(3));
        assert_eq!(recorded.inbound_frames, 0);
        assert_eq!(recorded.indications, 1);
        assert_eq!(
            recorded.last_indication.as_deref(),
            Some("0x000A sequence 4 status 0x00000000 eSuccess")
        );
        let words = report.error_message.expect("the error in words");
        assert!(
            words.starts_with("No response from ECU: no response from ECU before timeout; adapter: transmit acknowledged with status 0x00000100 eMsgQueued after 3 ms; 0 inbound frames; 1 indication(s)"),
            "{words}"
        );
    }

    #[test]
    fn a_library_without_the_module_refuses_at_preparation_with_the_resolver_words() {
        let library = KnowledgeLibrary::built_in();
        let error =
            ModuleReadService::prepare(&library, &request(ModuleReadKind::FaultCodes)).unwrap_err();
        assert_eq!(error.stage, DiagnosticExecutionStage::Preparation);
        assert_eq!(
            error.category,
            DiagnosticErrorCategory::UnsupportedVehicleProfile
        );
        assert!(error
            .technical_details
            .as_deref()
            .unwrap()
            .contains("cannot be resolved"));
    }

    #[test]
    fn a_dtc_report_is_decoded_into_codes_and_reported() {
        let mut service = ModuleReadService::new();
        assert_eq!(service.snapshot().state, ModuleReadState::Idle);
        let prepared = prepared(ModuleReadKind::FaultCodes);
        let snapshot = service.finish(
            &request(ModuleReadKind::FaultCodes),
            Some(&prepared),
            None,
            None,
            Ok(raw(&[
                0x59, 0x02, 0xFF, 0x03, 0x01, 0x00, 0x08, 0xC1, 0x23, 0x45, 0x2F,
            ])),
        );
        assert_eq!(snapshot.state, ModuleReadState::Succeeded);
        assert_eq!(snapshot.route_id, "hs-can");
        assert_eq!(snapshot.request_hex, "19 02 AF");
        assert_eq!(snapshot.responder.as_deref(), Some("0x7E8"));
        assert_eq!(snapshot.pending_responses, 1);
        let codes: Vec<_> = snapshot
            .dtcs
            .iter()
            .map(|dtc| format!("{}-{} {}", dtc.code, dtc.failure_type, dtc.status))
            .collect();
        assert_eq!(codes, vec!["P0301-00 08", "U0123-45 2F"]);
        assert!(snapshot.report_available);

        let report: ModuleReadReport =
            serde_json::from_str(&service.report_json().unwrap()).unwrap();
        assert_eq!(report.execution_source, "LIVE_MONGOOSE");
        assert_eq!(report.request_payload, "19 02 AF");
        assert_eq!(report.route_validation, "SOURCE_BACKED");
        assert_eq!(
            report.decoded_result.as_deref(),
            Some("2 fault code(s), availability mask 0xFF")
        );
        assert_eq!(report.execution_stage, DiagnosticExecutionStage::Completed);
    }

    /// ADR-0036, amended 2026-12-22: a refusal is no read of the codes, and a
    /// read counts for a clear only on the link to the car it was made on.
    #[test]
    fn only_a_read_that_brought_the_codes_counts_and_only_on_its_link() {
        let mut service = ModuleReadService::new();
        let prepared = prepared(ModuleReadKind::FaultCodes);
        service.on_link(7);
        let refused = service.finish(
            &request(ModuleReadKind::FaultCodes),
            Some(&prepared),
            None,
            None,
            Ok(raw(&[0x7F, 0x19, 0x22])),
        );
        assert_eq!(refused.state, ModuleReadState::Succeeded);
        assert!(service.last_fault_codes_on(ECU_FAMILY, 7).is_none());

        let codes = [0x59, 0x02, 0xFF, 0x03, 0x01, 0x00, 0x08];
        service.finish(
            &request(ModuleReadKind::FaultCodes),
            Some(&prepared),
            None,
            None,
            Ok(raw(&codes)),
        );
        assert!(service.last_fault_codes_on(ECU_FAMILY, 7).is_some());
        assert!(service.last_fault_codes_on(ECU_FAMILY, 8).is_none());

        // A refusal after it leaves the read that brought the codes standing.
        service.finish(
            &request(ModuleReadKind::FaultCodes),
            Some(&prepared),
            None,
            None,
            Ok(raw(&[0x7F, 0x19, 0x22])),
        );
        let kept = service.last_fault_codes_on(ECU_FAMILY, 7).expect("kept");
        assert_eq!(kept.0.dtcs.len(), 1);
    }

    #[test]
    fn a_negative_response_is_a_completed_read_that_says_so() {
        let mut service = ModuleReadService::new();
        let prepared = prepared(ModuleReadKind::Identifier);
        let snapshot = service.finish(
            &request(ModuleReadKind::Identifier),
            Some(&prepared),
            None,
            None,
            Ok(raw(&[0x7F, 0x22, 0x31])),
        );
        assert_eq!(snapshot.state, ModuleReadState::Succeeded);
        assert_eq!(
            snapshot.negative_response.as_deref(),
            Some("RequestOutOfRange")
        );
        assert!(snapshot.data_hex.is_none());
    }

    #[test]
    fn silence_is_reported_as_no_response_with_the_route_still_named() {
        let mut service = ModuleReadService::new();
        let prepared = prepared(ModuleReadKind::Identifier);
        let snapshot = service.finish(
            &request(ModuleReadKind::Identifier),
            Some(&prepared),
            None,
            None,
            Err(map_live_error(MongooseDiagnosticError::Timeout)),
        );
        assert_eq!(snapshot.state, ModuleReadState::Failed);
        assert_eq!(
            snapshot.error.as_ref().unwrap().category,
            DiagnosticErrorCategory::NoResponseFromEcu
        );
        assert_eq!(snapshot.route_id, "hs-can");
        let report: ModuleReadReport =
            serde_json::from_str(&service.report_json().unwrap()).unwrap();
        assert_eq!(
            report.timeout_or_error_category,
            Some(DiagnosticErrorCategory::NoResponseFromEcu)
        );
    }
}
