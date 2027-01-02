//! Evidence-first JLR knowledge foundation.
//!
//! This crate is read-only domain infrastructure. It has no protocol,
//! transport, operating-system, application-shell, or UI dependency.

mod adblue;
mod alarm_memory;
mod applicability;
/// Which identifiers are the car's battery, and what each one is for
/// (ADR-0030).
pub mod battery;
mod complaint;
mod crash_record;
mod error;
mod evidence;
mod fault_causes;
mod fuel_trim;
mod gearbox;
mod gears;
mod ingestion;
mod live_list;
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
mod terrain_modes;
mod timing_chain;

pub use adblue::{
    AdBlueCheck, AdBlueCode, AdBlueDrive, AdBlueExcept, AdBlueFlag, AdBlueOffered, AdBlueParts,
    AdBlueRange, AdBlueReading, AdBlueSays, AdBlueStored, AdBlueTank, ADBLUE_CLAIM,
    ADBLUE_PARTS_CLAIM, ADBLUE_PARTS_ID,
};
pub use alarm_memory::{
    AlarmCause, AlarmMemoryCheck, AlarmMemoryParts, AlarmMemoryWay, AlarmSwitch,
    ALARM_MEMORY_CLAIM, ALARM_MEMORY_PARTS_CLAIM, ALARM_MEMORY_PARTS_ID,
};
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
pub use crash_record::{
    CrashBefore, CrashBelt, CrashBrake, CrashEach, CrashForce, CrashKinds, CrashLayout, CrashLine,
    CrashNumber, CrashOutcomeBits, CrashPart, CrashRecordCheck, CrashRecordParts, CrashRing,
    CrashSeat, CrashSensors, CrashSeries, CrashState, CrashTimes, CrashWords, CRASH_RECORD_CLAIM,
    CRASH_RECORD_PARTS_CLAIM, CRASH_RECORD_PARTS_ID,
};
pub use error::KnowledgeError;
pub use evidence::{EvidenceClass, EvidenceId, EvidenceRecord, SourceLocator};
pub use fault_causes::{CausesOfType, FaultCauses, FAULT_CAUSES_CLAIM};
pub use fuel_trim::{
    FuelTrimCauses, FuelTrimCheck, FuelTrimCode, FuelTrimGrid, FuelTrimKept, FuelTrimKind,
    FuelTrimLearned, FuelTrimLimit, FuelTrimMap, FuelTrimParts, FuelTrimRange, FuelTrimReading,
    FuelTrimRevs, FuelTrimRole, FuelTrimRow, FuelTrimRunning, FuelTrimSide, FuelTrimTold,
    FuelTrimWhere, FUEL_TRIM_CLAIM, FUEL_TRIM_PARTS_CLAIM, FUEL_TRIM_PARTS_ID,
};
pub use gearbox::{
    GearboxCheck, GearboxClutch, GearboxDrive, GearboxKind, GearboxLesson, GearboxMeasure,
    GearboxMeasured, GearboxParts, GearboxPlace, GearboxRange, GearboxReading, GearboxRole,
    GearboxShift, GearboxWay, GearboxWear, GearboxWearCheck, GEARBOX_CLAIM, GEARBOX_PARTS_CLAIM,
    GEARBOX_PARTS_ID, GEARBOX_WEAR_CLAIM, GEARBOX_WEAR_PARTS_CLAIM, GEARBOX_WEAR_PARTS_ID,
};
pub use gears::{
    GearsCheck, GearsMode, GearsParts, GearsPlace, GEARS_CLAIM, GEARS_PARTS_CLAIM, GEARS_PARTS_ID,
};
pub use ingestion::{
    IngestionAdapter, IngestionBatch, IngestionReceipt, JsonManifestAdapter,
    KNOWLEDGE_SCHEMA_VERSION,
};
pub use live_list::{
    live_list_id, LiveList, LivePlace, LiveScale, LiveValue, LiveValueOf, LIVE_LIST_CLAIM,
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
pub use terrain_modes::{
    TerrainMode, TerrainModeNumbers, TerrainModesCheck, TerrainModesParts, TERRAIN_MODES_CLAIM,
    TERRAIN_MODES_PARTS_CLAIM, TERRAIN_MODES_PARTS_ID,
};
pub use timing_chain::{
    TimingChainCheck, TimingChainLimit, TimingChainLimits, TimingChainParts, TimingChainPlaces,
    TimingChainReading, TimingChainSoftware, TIMING_CHAIN_CLAIM, TIMING_CHAIN_PARTS_CLAIM,
    TIMING_CHAIN_PARTS_ID,
};
