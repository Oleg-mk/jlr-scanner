//! Reading a module on a K-line (`ADR-0029` slice B).
//!
//! The shell's side of the serial lines, beside `module_read_service` rather
//! than inside it: a K-line read is planned from the same survey, shown in
//! the same panel and recorded in the same report shape, but it resolves
//! against a different protocol, carries no CAN identifier, and comes back as
//! bytes rather than as an ISO-TP payload.
//!
//! What it offers is what `ADR-0029` allows and nothing else: on DS2, the
//! identification and the fault memory, each module's by the method SDD
//! reads it with; on KWP2000, the fault codes. A
//! KWP2000 identification waits for the local identifiers SDD states per
//! module, which this library does not carry yet, and is refused rather than
//! guessed at with a default option.

use crate::module_read_service::{
    hex, preparation_error, DS2_FAULT_MEMORY_OPERATION, KWP_FAULT_CODES_OPERATION,
};
use crate::read_record::{serial_read_record, ReadIdentity, SerialOutcome, SerialRead};
use app_contracts::ModuleReadReport;
use app_contracts::{
    AdapterInfo, DecodedParameterSummary, DiagnosticError, DiagnosticErrorCategory,
    DiagnosticExecutionStage, DtcSummary, ModuleReadKind, ModuleReadRequest, ModuleReadSnapshot,
    ModuleReadState,
};
use diagnostic_environment::DiagnosticEnvironmentResolution;
use diagnostic_session::{
    validation_label, vehicle_context, KnowledgeLibrary, NO_DS2_FAULT_MEMORY_REASON,
};
use kline_execution::{
    decode_response, prepare_read_only_kline_read, KlineReadOutcome, KlineTarget,
    PreparedKlineTransaction, ReadOnlyKlineIntent,
};
use mongoose_jlr::{ExchangeTrace, MongooseKlineReadResult};
use std::time::Duration;

/// How long one module is given to answer on a serial line. A K-line module
/// answers in tens of milliseconds; a second is generous.
pub const KLINE_READ_TIMEOUT: Duration = Duration::from_secs(1);
pub const KLINE_OPERATION_IDENTIFICATION: &str = "KLINE_IDENTIFICATION";
pub const KLINE_OPERATION_FAULT_MEMORY: &str = "KLINE_FAULT_MEMORY";

/// A K-line read the library could plan.
pub struct PreparedKlineRead {
    pub transaction: PreparedKlineTransaction,
    pub operation: String,
    pub operation_id: &'static str,
    pub route_validation: String,
}

/// Planning and reading a K-line, with no state of its own: the snapshot
/// and the record go to the module read service, which is where the panel
/// and the session report already look.
pub struct KlineReadService;

impl KlineReadService {
    /// Plan a K-line read, or say this module is not one.
    ///
    /// `None` means the loaded data places this module on no K-line protocol
    /// this product speaks — the caller then reads it the way it reads every
    /// CAN module. `Some(Err(_))` is a module that is on a K-line and still
    /// cannot be read, with the reason.
    pub fn prepare(
        library: &KnowledgeLibrary,
        request: &ModuleReadRequest,
    ) -> Option<Result<PreparedKlineRead, DiagnosticError>> {
        let context = vehicle_context(&request.context);
        let target = match KlineTarget::family(&request.ecu_family) {
            Ok(target) => target,
            Err(error) => return Some(Err(preparation_error(error.to_string()))),
        };

        // Which protocol this module speaks on its line is decided by which
        // capability the data gives it, not by a guess; and a DS2 module
        // gives its fault memory in a way of its own, which the data names.
        let ds2_method = library.ds2_fault_memory_method(&context, &request.ecu_family);
        let candidates: Vec<(&str, ReadOnlyKlineIntent, &'static str, &str)> = match request.kind {
            ModuleReadKind::FaultCodes => ds2_method
                .map(|method| {
                    (
                        ds2::FAULT_MEMORY_CAPABILITY,
                        ReadOnlyKlineIntent::Ds2FaultMemory {
                            target: target.clone(),
                            method,
                        },
                        KLINE_OPERATION_FAULT_MEMORY,
                        DS2_FAULT_MEMORY_OPERATION,
                    )
                })
                .into_iter()
                .chain([(
                    kwp2000::READ_FAULT_BLOCKS_CAPABILITY,
                    ReadOnlyKlineIntent::KwpFaultBlocks {
                        target: target.clone(),
                    },
                    KLINE_OPERATION_FAULT_MEMORY,
                    KWP_FAULT_CODES_OPERATION,
                )])
                .collect(),
            ModuleReadKind::Identifier => [(
                ds2::ECU_IDENTIFICATION_CAPABILITY,
                ReadOnlyKlineIntent::Ds2Identification {
                    target: target.clone(),
                },
                KLINE_OPERATION_IDENTIFICATION,
                "Read the DS2 identification",
            )]
            .to_vec(),
        };

        for (capability, intent, operation_id, operation) in &candidates {
            let Ok(resolution) = library.route(&context, &request.ecu_family, capability) else {
                continue;
            };
            let DiagnosticEnvironmentResolution::Resolved(plan) = resolution.as_ref() else {
                continue;
            };
            let route_validation = validation_label(plan.validation_state).to_string();
            return Some(
                prepare_read_only_kline_read(&resolution, intent.clone())
                    .map(|transaction| PreparedKlineRead {
                        transaction,
                        operation: (*operation).to_string(),
                        operation_id,
                        route_validation,
                    })
                    .map_err(|error| preparation_error(error.to_string())),
            );
        }

        // A DS2 module whose fault memory SDD reads by no method: the line
        // and the module are known, and a request whose answer nobody could
        // read is not sent.
        if matches!(request.kind, ModuleReadKind::FaultCodes)
            && ds2_method.is_none()
            && library
                .route(&context, &request.ecu_family, ds2::FAULT_MEMORY_CAPABILITY)
                .is_ok_and(|resolution| {
                    matches!(
                        resolution.as_ref(),
                        DiagnosticEnvironmentResolution::Resolved(_)
                    )
                })
        {
            return Some(Err(preparation_error(NO_DS2_FAULT_MEMORY_REASON.into())));
        }

        // A KWP2000 module asked for an identification: the service exists
        // and the local identifier SDD states per module does not reach this
        // library yet, so the answer is that, not a default option sent to a
        // car (`ADR-0029`'s rule about guessing).
        if matches!(request.kind, ModuleReadKind::Identifier)
            && library
                .route(
                    &context,
                    &request.ecu_family,
                    kwp2000::READ_FAULT_BLOCKS_CAPABILITY,
                )
                .is_ok_and(|resolution| {
                    matches!(
                        resolution.as_ref(),
                        DiagnosticEnvironmentResolution::Resolved(_)
                    )
                })
        {
            return Some(Err(preparation_error(
                "a KWP2000 identification is read by a local identifier this module's data does \
                 not state; the fault codes can be read instead"
                    .into(),
            )));
        }
        None
    }

    /// Record what the line carried back, or why nothing did. `trace` is
    /// what the adapter did around the read (`ADR-0042`), fetched after it
    /// whatever it returned.
    pub fn finish(
        request: &ModuleReadRequest,
        prepared: &PreparedKlineRead,
        adapter: Option<&AdapterInfo>,
        library: Option<&KnowledgeLibrary>,
        synthetic: bool,
        result: Result<MongooseKlineReadResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
    ) -> (ModuleReadSnapshot, ModuleReadReport) {
        let transaction = &prepared.transaction;
        let mut snapshot = idle();
        snapshot.ecu_family = request.ecu_family.clone();
        snapshot.operation = prepared.operation.clone();
        snapshot.route_id = transaction.backend_route().to_string();
        snapshot.route_validation = if synthetic {
            "SYNTHETIC".into()
        } else {
            prepared.route_validation.clone()
        };
        snapshot.request_hex = hex(transaction.encoded_payload());
        snapshot.responder = Some(format!("node 0x{:02X}", transaction.node_address()));

        let mut decoded_result = None;
        let outcome = match result {
            Ok(raw) => {
                snapshot.raw_response_hex = Some(hex(&raw.raw_line_bytes));
                match decode_response(transaction, &raw.exchanges) {
                    Ok(decoded) => {
                        snapshot.state = ModuleReadState::Succeeded;
                        decoded_result = Some(describe(&decoded));
                        fill(&mut snapshot, &decoded, request, library);
                        Ok(raw)
                    }
                    Err(error) => {
                        snapshot.state = ModuleReadState::Failed;
                        let error = DiagnosticError {
                            category: DiagnosticErrorCategory::MalformedDiagnosticResponse,
                            message: "Malformed diagnostic response".into(),
                            technical_details: Some(error.to_string()),
                            stage: DiagnosticExecutionStage::DiagnosticDecode,
                        };
                        snapshot.error = Some(error.clone());
                        Err(error)
                    }
                }
            }
            Err(error) => {
                snapshot.state = ModuleReadState::Failed;
                snapshot.error = Some(error.clone());
                Err(error)
            }
        };
        snapshot.report_available = true;

        // The same record a single read leaves everywhere else, so the
        // intake needs to know nothing about K-lines (ADR-0016).
        let identity = ReadIdentity {
            context: &request.context,
            ecu_family: &request.ecu_family,
            operation: prepared.operation_id,
            route_validation: if synthetic {
                "SYNTHETIC"
            } else {
                prepared.route_validation.as_str()
            },
            adapter,
        };
        let line = SerialRead {
            logical_network: transaction.logical_network(),
            connector: transaction.physical_connector(),
            pins: transaction.physical_pins(),
            backend_route: transaction.backend_route(),
            bitrate_bps: transaction.bitrate_bps(),
            protocol_family: transaction.protocol_family(),
            node_address: transaction.node_address(),
            capability: transaction.capability_id(),
            request: transaction.encoded_payload(),
        };
        let record = match &outcome {
            Ok(raw) => serial_read_record(
                identity,
                &line,
                SerialOutcome::Answered(&raw.raw_line_bytes),
                decoded_result,
                trace.or(Some(&raw.trace)),
            ),
            Err(error) => {
                serial_read_record(identity, &line, SerialOutcome::Failed(error), None, trace)
            }
        };
        // The codes it brought go with the record: the history reads a K-line
        // module's codes from there (2026-12-22).
        let mut record = record;
        if request.kind == ModuleReadKind::FaultCodes
            && snapshot.error.is_none()
            && snapshot.negative_response.is_none()
        {
            record.fault_codes = Some(snapshot.dtcs.clone());
        }
        (snapshot, record)
    }
}

/// What the answer was, in one line for the record.
fn describe(outcome: &KlineReadOutcome) -> String {
    match outcome {
        KlineReadOutcome::Ds2Identification { bytes, text, .. } => {
            format!("identification: {text:?} ({} bytes)", bytes.len())
        }
        KlineReadOutcome::Ds2FaultMemory { faults, missed, .. } => {
            let mut said = format!("{} fault code(s)", faults.len());
            for fault in faults {
                said.push_str(&format!(
                    "; 0x{:04X}{}{}",
                    fault.code,
                    match fault.present {
                        Some(true) => " present",
                        Some(false) => " stored",
                        None => "",
                    },
                    fault
                        .seen
                        .map(|times| format!(", seen {times}"))
                        .unwrap_or_default()
                ));
            }
            if *missed > 0 {
                said.push_str(&format!("; {missed} counted and not given"));
            }
            said
        }
        KlineReadOutcome::Ds2NotAccepted { status, .. } => {
            format!("the module did not accept the request; its status byte is 0x{status:02X}")
        }
        KlineReadOutcome::KwpIdentification { option, bytes, .. } => {
            format!("identification 0x{option:02X}: {} byte(s)", bytes.len())
        }
        KlineReadOutcome::KwpFaults(faults) => {
            let mut said = format!("{} fault(s)", faults.len());
            for fault in faults {
                let blocks: Vec<String> = fault
                    .blocks()
                    .map(|block| format!("0x{block:02X}"))
                    .collect();
                said.push_str(&format!("; {} in {}", fault.code(), blocks.join(" and ")));
            }
            said
        }
        KlineReadOutcome::KwpNegative { code, text } => {
            format!("negative response 0x{code:02X}: {text}")
        }
    }
}

/// The answer in the snapshot the panel already draws.
fn fill(
    snapshot: &mut ModuleReadSnapshot,
    outcome: &KlineReadOutcome,
    request: &ModuleReadRequest,
    library: Option<&KnowledgeLibrary>,
) {
    match outcome {
        KlineReadOutcome::Ds2Identification { bytes, text, .. } => {
            snapshot.data_hex = Some(hex(bytes));
            snapshot.parameters = vec![DecodedParameterSummary {
                name: "Identification".into(),
                name_texts: Default::default(),
                raw: None,
                value: Some(text.clone()),
                unit: None,
                state: None,
                state_texts: Default::default(),
                note: (!text.chars().any(|c| c.is_alphanumeric()))
                    .then(|| "the module's answer holds no printable text".to_string()),
            }];
        }
        KlineReadOutcome::KwpIdentification {
            option,
            bytes,
            text,
        } => {
            snapshot.data_hex = Some(hex(bytes));
            snapshot.parameters = vec![DecodedParameterSummary {
                name: format!("Identification 0x{option:02X}"),
                name_texts: Default::default(),
                raw: None,
                value: Some(text.clone()),
                unit: None,
                state: None,
                state_texts: Default::default(),
                note: None,
            }];
        }
        KlineReadOutcome::Ds2FaultMemory { faults, .. } => {
            snapshot.dtcs = faults
                .iter()
                .map(|fault| ds2_row(fault, request, library))
                .collect();
        }
        KlineReadOutcome::KwpFaults(faults) => {
            // The module gives no state with a fault, and SDD keeps none.
            snapshot.dtcs = faults
                .iter()
                .map(|fault| dtc_row(fault.code(), request, library))
                .collect();
        }
        KlineReadOutcome::Ds2NotAccepted { status, .. } => {
            snapshot.negative_response = Some(format!("0x{status:02X}"));
        }
        KlineReadOutcome::KwpNegative { code, text } => {
            snapshot.negative_response = Some(format!("0x{code:02X} {text}"));
        }
    }
}

/// One fault of a DS2 module, under the number SDD files it by. SDD writes
/// most of these numbers with four digits and a few modules' with two, so
/// both are looked up; and on the one module whose method keeps the
/// component alone while the index writes its kind beside it, the number with
/// the kind is the code where the index holds it for this module.
fn ds2_row(
    fault: &ds2::Ds2Fault,
    request: &ModuleReadRequest,
    library: Option<&KnowledgeLibrary>,
) -> DtcSummary {
    let mut numbers = Vec::new();
    numbers.extend(fault.with_kind.map(|code| format!("0x{code:04X}")));
    numbers.push(format!("0x{:04X}", fault.code));
    if let Ok(short) = u8::try_from(fault.code) {
        numbers.push(format!("0x{short:02X}"));
    }
    let plain = format!("0x{:04X}", fault.code);
    let described = numbers
        .into_iter()
        .map(|code| dtc_row(code, request, library))
        .find(|row| row.description_scope.as_deref() == Some("module"));
    let mut row = described.unwrap_or_else(|| dtc_row(plain, request, library));
    row.present = fault.present;
    row
}

/// One fault the module reported. The wording is SDD's where the index holds
/// that code for this module, and absent where it does not: the number a
/// K-line module reports is its own, and nothing is invented around it. A
/// failure type and a status byte are things of ISO 14229: a fault of these
/// protocols has neither, and neither is said of it.
fn dtc_row(
    code: String,
    request: &ModuleReadRequest,
    library: Option<&KnowledgeLibrary>,
) -> DtcSummary {
    let described = library
        .map(|library| {
            library.describe_dtc_at_once(
                &code,
                0,
                &request.ecu_family,
                &vehicle_context(&request.context),
            )
        })
        .unwrap_or_default();
    DtcSummary {
        code,
        failure_type: String::new(),
        status: String::new(),
        present: None,
        description: described.description,
        description_scope: described.description_scope,
        failure_type_text: None,
        failure_type_texts: Default::default(),
        description_data_texts: described.description_data_texts,
        description_texts: described.description_texts,
        help: described.help,
        help_texts: described.help_texts,
        help_note: described.help_note,
        help_pending: described.help_pending,
    }
}

fn idle() -> ModuleReadSnapshot {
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
