//! Evidence-first JLR knowledge foundation.
//!
//! This crate is read-only domain infrastructure. It has no protocol,
//! transport, operating-system, application-shell, or UI dependency.

mod applicability;
/// Which identifiers are the car's battery, and what each one is for
/// (ADR-0030).
pub mod battery;
mod complaint;
mod error;
mod evidence;
mod fault_causes;
mod gearbox;
mod ingestion;
/// Manifests on a disk: what counts as one, and how to read and write it
/// whether it is packed or not (ADR-0023).
pub mod manifest_file;
mod model;
/// How two JLR part numbers are compared (ADR-0033).
pub mod part_number;
mod procedure;
mod source;
mod stop_start;
mod store;

pub use applicability::{
    system_family, Applicability, ApplicabilityResolution, DimensionConstraint, VehicleContext,
    YearConstraint,
};
pub use battery::{
    battery_role, battery_unit, is_headline as is_headline_battery_parameter, BatteryRole,
};
pub use complaint::{
    AdviceKind, AdviceWay, Complaint, ComplaintList, DiagnosticAdvice, CODE_STATE_QUALIFIER,
    COMPLAINT_LIST_CLAIM, COMPLAINT_LIST_ID, DIAGNOSTIC_ADVICE_CLAIM, FULL_NUMBER_QUALIFIER,
    PART_NUMBER_QUALIFIER,
};
pub use error::KnowledgeError;
pub use evidence::{EvidenceClass, EvidenceId, EvidenceRecord, SourceLocator};
pub use fault_causes::{CausesOfType, FaultCauses, FAULT_CAUSES_CLAIM};
pub use gearbox::{
    GearboxCheck, GearboxClutch, GearboxKind, GearboxLesson, GearboxMeasure, GearboxMeasured,
    GearboxParts, GearboxPlace, GearboxRange, GearboxReading, GearboxRole, GearboxWay,
    GEARBOX_CLAIM, GEARBOX_PARTS_CLAIM, GEARBOX_PARTS_ID,
};
pub use ingestion::{
    IngestionAdapter, IngestionBatch, IngestionReceipt, JsonManifestAdapter,
    KNOWLEDGE_SCHEMA_VERSION,
};
pub use model::{
    names_a_text, CanIdFormat, ClaimKey, DiagnosticSafetyClass, EntityKind,
    ImplementationMarkerKind, KnowledgeEntity, KnowledgeRecord, KnowledgeValue, ValidationState,
    ISO9141_NODE_ADDRESSING_MODE,
};
pub use procedure::{
    Answer, ProcedureOption, ProcedureStep, ServiceProcedure, StepBy, StepKind, Wording,
    SERVICE_PROCEDURE_CLAIM,
};
pub use source::{
    sha256_bytes, sha256_file, ContentFingerprint, RedistributionStatus, RegistrationOutcome,
    SourceId, SourceRecord, SourceRegistry, SourceType,
};
pub use stop_start::{
    StopStartAdvice, StopStartCheck, StopStartCondition, StopStartParts, StopStartReason,
    StopStartRole, StopStartRow, STOP_START_CLAIM, STOP_START_PARTS_CLAIM, STOP_START_PARTS_ID,
};
pub use store::{
    ConflictReport, EvidenceTrace, KnowledgeQuery, KnowledgeQueryResult, KnowledgeStore,
    ResolvedKnowledge, MODULE_NAME_IN_WORDS_CLAIM, MODULE_SECOND_NAME_CLAIM,
};
