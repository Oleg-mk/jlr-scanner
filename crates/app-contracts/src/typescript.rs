//! The interface's contract types, generated from this crate.
//!
//! Until 2026-12-05 every type that crosses to the interface was written
//! twice: here, and by hand in the frontend. Nothing checked one against the
//! other, so a field renamed here showed in a tester's window as an empty
//! place, not as a failed build. The frontend's copy is now a file this
//! module writes - `apps/scanner/frontend/src/contracts.generated.ts` - and
//! the frontend's own modules re-export from it.
//!
//! It is test code and only test code: the derive and `ts-rs` exist under
//! `cfg(test)`, so nothing of it is in the application. The test below
//! compares the committed file with what the types declare today, and runs
//! with every `cargo test` - in the preflight and in CI - so a contract
//! changed here without the file fails there. To write the file anew:
//!
//! ```text
//! cargo test -p app-contracts write_the_interfaces_contract_types -- --ignored
//! ```

use crate::*;
use ts_rs::TS;

/// Where the two windows keep the generated file (ADR-0047): ProwlOne's and
/// ProwlOne DX's, word for word the same.
const TARGETS: [&str; 2] = [
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/scanner/frontend/src/contracts.generated.ts"
    ),
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/dx/frontend/src/contracts.generated.ts"
    ),
];

const HEADER: &str = "// GENERATED from the core's contract crate, app-contracts - do not edit.
// The types that cross between the core and the interface, as the core
// declares them. Changed there, this file is written anew with:
//   cargo test -p app-contracts write_the_interfaces_contract_types -- --ignored
// `cargo test` fails while the two differ.
";

/// A map of texts by language as the interface names it. `ts-rs` writes a
/// map as `{ [key in string]?: V }`, and its `type` override cannot be put
/// on a field that is also optional; these two stand in for the map's type
/// on the fields that are.
pub(crate) struct StringMap;
pub(crate) struct StringListMap;

macro_rules! named {
    ($marker:ident, $name:literal) => {
        impl TS for $marker {
            type WithoutGenerics = Self;
            fn name() -> String {
                $name.to_owned()
            }
            fn inline() -> String {
                $name.to_owned()
            }
            fn inline_flattened() -> String {
                panic!("{} cannot be flattened", $name)
            }
            fn decl() -> String {
                panic!("{} cannot be declared", $name)
            }
            fn decl_concrete() -> String {
                panic!("{} cannot be declared", $name)
            }
        }
    };
}
named!(StringMap, "Record<string, string>");
named!(StringListMap, "Record<string, Array<string>>");

/// One type's name, its documentation and its declaration.
type Declared = (&'static str, Option<&'static str>, String);

macro_rules! declared {
    ($($contract:ident),* $(,)?) => {
        vec![$((stringify!($contract), <$contract as TS>::DOCS, <$contract as TS>::decl())),*]
    };
}

/// Every contract type, in the order the crate declares them.
fn contracts() -> Vec<Declared> {
    declared![
        AdapterState,
        BoardCommunicationState,
        InterfaceImplementationState,
        VehicleValidationState,
        AdapterErrorCode,
        AdapterSummary,
        BoardInfoEvidence,
        AdapterInfo,
        VehicleInterfaceCapability,
        UserFacingError,
        AdapterSnapshot,
        SupportedVehicleProfile,
        DiagnosticState,
        DiagnosticErrorCategory,
        DiagnosticExecutionStage,
        DiagnosticError,
        AdapterTrace,
        DiagnosticSnapshot,
        DiagnosticReport,
        LibraryState,
        ManifestFailure,
        LibrarySnapshot,
        LibraryIssue,
        LibraryEdition,
        LibraryIssueIntegrity,
        LibraryPart,
        VehicleContextInput,
        RouteStatus,
        ModuleApplicability,
        RouteSummary,
        IdentifierQualification,
        ReadableIdentifierSummary,
        ModuleSurveyEntry,
        WakeSummary,
        RoutineRunPlan,
        RoutineStep,
        RoutineOccasion,
        RoutineWithheld,
        GatewaySummary,
        AcceptedOperationSummary,
        ProcedureWording,
        ProcedureStepBy,
        ProcedureStepKind,
        ProcedureAnswer,
        ProcedureOptionSummary,
        ProcedureStepSummary,
        ServiceProcedureSummary,
        ServiceProcedureList,
        HeldFaultCode,
        CauseRequest,
        FaultCausesRequest,
        FaultCausesList,
        LiveListsRequest,
        CodeLiveValue,
        CodeLiveValues,
        ModuleLiveList,
        LiveLists,
        BeyondRequest,
        BeyondState,
        BeyondEnd,
        BeyondAnswer,
        BeyondSnapshot,
        ComplaintSummary,
        ComplaintGroup,
        ComplaintChoice,
        CauseKind,
        CauseTurn,
        CauseSelfTest,
        CheckPage,
        CauseAdvice,
        CauseNotDone,
        CauseList,
        SelfTestSummary,
        VehicleSurveySnapshot,
        CaptureState,
        CaptureIdCount,
        CaptureSnapshot,
        ModuleReadState,
        ModuleReadKind,
        ModuleReadRequest,
        DtcClearRequest,
        DtcClearState,
        DtcClearSnapshot,
        RoutineRunRequest,
        RoutineRunState,
        RoutineVerdict,
        RoutineRunSnapshot,
        DtcSummary,
        DtcHelpRequest,
        DtcHelpSnapshot,
        DecodedParameterSummary,
        MarkerEntry,
        ProgrammeEntry,
        PowertrainVariants,
        SessionReportSnapshot,
        SubNetworkModuleRead,
        SubNetworkOutcome,
        SubNetworkReadRequest,
        SubNetworkReadSnapshot,
        SubNetworkReadState,
        DecodedAttribute,
        VinDecodeSnapshot,
        CarIdentificationState,
        CarNumberOutcome,
        CarNumberAsk,
        CarIdentificationSnapshot,
        VehicleCatalogueSnapshot,
        ModuleReadSnapshot,
        ReadTiming,
        ModuleReadReport,
        StandardObdReadKind,
        StandardObdRequest,
        StandardObdValue,
        StandardObdMonitor,
        LabelledValue,
        StandardObdSnapshot,
        LiveReadEntryRequest,
        LiveReadRequest,
        LiveReadState,
        LiveReadEntryStatus,
        LiveReadPoint,
        LiveReadValue,
        LiveReadSnapshot,
        MileageKind,
        MileageSurveyState,
        ModulePassportState,
        ModulePassportRequest,
        PassportReading,
        CatalogueComparison,
        ModulePassportSnapshot,
        BatteryReadState,
        BatteryReadRequest,
        BatteryReading,
        AdapterVoltageState,
        AdapterVoltageSnapshot,
        IgnitionPosition,
        IgnitionState,
        IgnitionSnapshot,
        BatteryReadSnapshot,
        ModuleRefusal,
        CcfReadState,
        CcfReadRequest,
        CcfReading,
        CcfOptionText,
        CcfDifference,
        CcfBlockRead,
        ConfigurationPresenceVerdict,
        ConfigurationPresenceStatement,
        ConfigurationPresenceCause,
        ConfigurationPresence,
        ConfiguredModuleRoutines,
        ConfiguredRoutines,
        CcfReadSnapshot,
        MileageSurveyRequest,
        MileageReading,
        MileageSurveySnapshot,
        FaultRecordsState,
        FaultRecordsRequest,
        FaultMoment,
        FaultCounters,
        FaultRecords,
        FaultRecordsSnapshot,
        StopStartOffer,
        StopStartRequest,
        StopStartState,
        StopStartStage,
        StopStartVerdict,
        StopStartMark,
        StopStartNeed,
        StopStartReading,
        StopStartLine,
        StopStartPage,
        StopStartHindrance,
        StopStartSnapshot,
        KeptStopStart,
        MisfireOffer,
        MisfireState,
        MisfireVerdict,
        CylinderMark,
        CylinderReading,
        MisfireSnapshot,
        KeptMisfire,
        GearboxRequest,
        GearboxOffer,
        GearboxState,
        GearboxVerdict,
        GearboxFinding,
        GearboxMark,
        GearboxMeasured,
        GearboxValue,
        GearboxShift,
        GearboxClutch,
        GearboxWear,
        GearboxScale,
        GearboxPoint,
        CheckReading,
        GearboxMoment,
        GearboxWay,
        GearboxHint,
        GearboxEnd,
        GearboxLesson,
        ModuleCarNumber,
        GearboxSnapshot,
        KeptGearbox,
        GearsState,
        GearsVerdict,
        GearsFinding,
        GearsMark,
        GearsPlace,
        GearsMoment,
        GearsHint,
        GearsNow,
        GearsSnapshot,
        KeptGears,
        FuelTrimOffer,
        FuelTrimState,
        FuelTrimVerdict,
        FuelTrimFinding,
        FuelTrimMark,
        FuelTrimValue,
        FuelTrimRow,
        FuelTrimSpeeds,
        FuelTrimLimits,
        FuelTrimPlace,
        FuelTrimOff,
        FuelTrimFigure,
        FuelTrimMoment,
        FuelTrimHint,
        FuelTrimLead,
        FuelTrimSnapshot,
        KeptFuelTrim,
        TimingChainRequest,
        TimingChainOffer,
        TimingChainState,
        TimingChainVerdict,
        TimingChainFinding,
        TimingChainHint,
        TimingChainMoment,
        TimingChainSnapshot,
        KeptTimingChain,
        AdBlueRequest,
        AdBlueOffer,
        AdBlueState,
        AdBlueVerdict,
        AdBlueFinding,
        AdBlueLevel,
        AdBlueSays,
        AdBlueFault,
        AdBlueCatalyst,
        AdBlueMoment,
        AdBlueHint,
        AdBlueZone,
        AdBluePoint,
        AdBlueRoad,
        AdBlueSnapshot,
        KeptAdBlue,
        CrashRecordRequest,
        CrashRecordOffer,
        CrashRecordState,
        CrashRecordRead,
        CrashOutcome,
        CrashFrom,
        CarSide,
        CrashPart,
        CrashSeat,
        CrashMoment,
        CrashFired,
        CrashBelt,
        Crash,
        CrashRecords,
        CrashRecordSnapshot,
        AlarmMemoryRequest,
        AlarmMemoryOffer,
        AlarmMemoryState,
        AlarmMemoryRead,
        AlarmCause,
        AlarmEvent,
        AlarmMemory,
        AlarmSwitch,
        AlarmMemorySnapshot,
        TerrainModesRequest,
        TerrainModesOffer,
        TerrainModesState,
        TerrainModesRead,
        TerrainMode,
        TerrainModeDriven,
        TerrainModes,
        TerrainModesSnapshot,
        CarPastRequest,
        CarPastState,
        CarPastKind,
        CarPastRead,
        CarPastReading,
        CarNumberReading,
        EngineOwnTests,
        CarPastSnapshot,
        KeptCode,
        KeptCar,
        KeptSession,
        SessionHistorySnapshot,
        SessionFileState,
        SessionFileSnapshot,
    ]
}

/// The file as the types declare it today.
fn generated() -> String {
    let mut file = String::from(HEADER);
    for (_, docs, declaration) in contracts() {
        file.push('\n');
        if let Some(docs) = docs {
            file.push_str(docs);
        }
        file.push_str("export ");
        file.push_str(&declaration);
        file.push('\n');
    }
    file
}

/// Nothing of the crate's public surface may be left out of the file: a
/// type added here and forgotten in the list above would again be one the
/// frontend writes by hand.
#[test]
fn every_public_type_of_the_crate_is_in_the_list() {
    let source = include_str!("lib.rs");
    let listed: Vec<&str> = contracts().into_iter().map(|(name, _, _)| name).collect();
    let mut missing = Vec::new();
    for line in source.lines() {
        let Some(rest) = line
            .strip_prefix("pub struct ")
            .or_else(|| line.strip_prefix("pub enum "))
        else {
            continue;
        };
        let name = rest
            .split(|character: char| !character.is_alphanumeric() && character != '_')
            .next()
            .unwrap_or_default();
        if !listed.contains(&name) {
            missing.push(name);
        }
    }
    assert!(
        missing.is_empty(),
        "not in the list of `typescript.rs`: {missing:?}"
    );
}

#[test]
fn the_interfaces_contract_types_are_what_the_core_declares() {
    for target in TARGETS {
        let committed = std::fs::read_to_string(target)
            .unwrap_or_else(|error| panic!("cannot read {target}: {error}"))
            .replace("\r\n", "\n");
        assert!(
            committed == generated(),
            "the contracts changed and {target} did not; write it anew with\n  cargo test -p app-contracts write_the_interfaces_contract_types -- --ignored\nand commit it with the change"
        );
    }
}

/// Writes the file. Ignored, so that a test run never changes the tree by
/// itself; run it by name after changing a contract.
#[test]
#[ignore = "writes the frontend's generated file; run by name"]
fn write_the_interfaces_contract_types() {
    for target in TARGETS {
        std::fs::write(target, generated())
            .unwrap_or_else(|error| panic!("cannot write {target}: {error}"));
    }
}
