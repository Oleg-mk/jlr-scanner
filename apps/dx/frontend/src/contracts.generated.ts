// GENERATED from the core's contract crate, app-contracts - do not edit.
// The types that cross between the core and the interface, as the core
// declares them. Changed there, this file is written anew with:
//   cargo test -p app-contracts write_the_interfaces_contract_types -- --ignored
// `cargo test` fails while the two differ.

export type AdapterState = "NO_ADAPTER" | "ADAPTER_DETECTED" | "CONNECTING" | "CONNECTED" | "ERROR";

export type BoardCommunicationState = "UNAVAILABLE" | "PENDING" | "VERIFIED" | "FAILED";

export type InterfaceImplementationState = "AVAILABLE" | "UNSUPPORTED_BY_ADAPTER";

export type VehicleValidationState = "NOT_YET_VALIDATED" | "NOT_APPLICABLE";

export type AdapterErrorCode = "ADAPTER_NOT_FOUND" | "ADAPTER_SELECTION_REQUIRED" | "ADAPTER_ALREADY_IN_USE" | "UNABLE_TO_OPEN_ADAPTER" | "ADAPTER_DISCONNECTED" | "BOARD_COMMUNICATION_FAILED" | "DISCOVERY_FAILED" | "DISCONNECT_FAILED" | "SESSION_MODE_MISMATCH" | "SESSION_BUSY" | "BENCH_FAILED";

export type AdapterSummary = { name: string, port: string, usbVid: number, usbPid: number, serialNumber: string | null, driver: string | null, };

export type BoardInfoEvidence = { responseCommand: string, rawResponseHex: string, };

export type AdapterInfo = { name: string, connectionStatus: string, port: string, usbVid: number, usbPid: number, serialNumber: string | null, transport: string, driver: string | null, backend: string, boardInfo: BoardInfoEvidence, };

export type VehicleInterfaceCapability = { id: string, name: string, pins: string, nominalBitrate: number | null, hardwareConfirmed: boolean, fixtureTested: boolean, implementation: InterfaceImplementationState, vehicleValidation: VehicleValidationState, };

export type UserFacingError = { code: AdapterErrorCode, message: string, technicalDetails: string | null, };

export type AdapterSnapshot = { state: AdapterState, adapters: Array<AdapterSummary>, selectedAdapterPort: string | null, adapter: AdapterInfo | null, boardCommunication: BoardCommunicationState, capabilities: Array<VehicleInterfaceCapability>, selectionRequired: boolean, error: UserFacingError | null, vehicleMessage: string, 
/**
 * Serial devices of the adapter's own vendor that are not the adapter
 * this application speaks to. Reported so that a person is told what is
 * plugged in rather than told nothing; never opened, never connected.
 */
otherVendorDevices?: Array<AdapterSummary>, 
/**
 * The bench scenario the session is connected on (ADR-0020): `0` is the
 * healthy vehicle, any other number a picture of faults that number
 * always paints. Absent unless the bench is what is connected.
 */
benchScenario?: number | null, };

export type SupportedVehicleProfile = { make: string, model: string, vehicleProgram: string, modelYear: number, powertrain: string, module: string, ecuTarget: string, };

export type DiagnosticState = "UNAVAILABLE" | "READY" | "RUNNING" | "SUCCEEDED" | "FAILED";

export type DiagnosticErrorCategory = "ADAPTER_NOT_FOUND" | "ADAPTER_COMMUNICATION_FAILED" | "UNSUPPORTED_VEHICLE_PROFILE" | "CAN_CONNECTION_FAILED" | "NO_RESPONSE_FROM_ECU" | "UNEXPECTED_RESPONDER" | "MALFORMED_DIAGNOSTIC_RESPONSE" | "INTERNAL_FAILURE";

export type DiagnosticExecutionStage = "PREPARATION" | "ADAPTER_VALIDATION" | "CAN_CONNECTION" | "REQUEST_TRANSMISSION" | "RESPONSE_RECEPTION" | "ISO_TP_REASSEMBLY" | "DIAGNOSTIC_DECODE" | "COMPLETED" | "FRONTEND_COMMAND";

export type DiagnosticError = { category: DiagnosticErrorCategory, message: string, technicalDetails: string | null, stage: DiagnosticExecutionStage, };

/**
 * What the adapter did around one read (`ADR-0042`), written into every
 * read's record so a session file says how far a request got: whether the
 * transmit was acknowledged and with which status word, how many frames the
 * adapter delivered, what it said on its own, and how the close went. The
 * first two real-car sessions (2026-11-12) could show none of this.
 */
export type AdapterTrace = { 
/**
 * Outbound records the adapter acknowledged.
 */
transmits: number, 
/**
 * The status word of the last acknowledgement, as `0x00000100`.
 */
acknowledgementStatus: string | null, 
/**
 * That word's name in the vendor library's table (`ADR-0043`), as
 * `eMsgQueued`; absent for a word the table does not have.
 */
acknowledgementStatusName: string | null, 
/**
 * The firmware's words after that status, when it gave any.
 */
acknowledgementMessage: string | null, 
/**
 * From the write to the acknowledgement, in milliseconds.
 */
acknowledgementWaitMs: number | null, 
/**
 * Inbound records the adapter delivered while the route was open.
 */
inboundFrames: number, 
/**
 * The adapter's own indications, and the last of them in words.
 */
indications: number, lastIndication: string | null, 
/**
 * Answers to earlier commands that arrived late, and the last of them.
 */
staleFrames: number, lastStaleFrame: string | null, droppedFrames: number, droppedBytes: number, 
/**
 * The close's failure in words, when the route's close failed.
 */
closeError: string | null, 
/**
 * The pass entries the channel got before it listened (`ADR-0043`), in
 * words: format, status word and name, the word the answer carried.
 */
receiveFilters: Array<string>, 
/**
 * The indications counted by their status word, in words
 * (`ADR-0043`): `45 with 0x00000106 iMsgTxDone`.
 */
indicationsByStatus: Array<string>, 
/**
 * Which entries the channel listened behind (`ADR-0043`, amended
 * 2026-11-30): `narrow` - the module's own identifier - or
 * `everything`.
 */
receiveFilterMode: string | null, 
/**
 * Why the pass-all pair was used after the narrow entry: refused, or
 * no answer behind it. Absent when the narrow entry stood.
 */
narrowFallback: string | null, 
/**
 * How far an answer of several frames got before it broke off, and
 * what asking once more brought (`ADR-0043`, amended 2026-12-15).
 * Absent when every answer came whole.
 */
brokenAnswer: string | null, 
/**
 * How many times the module said it was busy and had its question put
 * again (`ADR-0043`, amended 2026-12-25). Absent when it never did.
 */
busyAnswers?: number, 
/**
 * What was done to bring the adapter back and what it answered, step
 * by step (`ADR-0043`, amended 2026-11-30, decision 12).
 */
recovery: Array<string>, 
/**
 * What the module was asked before the first request, where its bus
 * wants that (NGI), and what came of it.
 */
networkOpening?: string | null, 
/**
 * Milliseconds per stage (decision 13): the open, the entries, the
 * wait for the module after the transmit was acknowledged, the close.
 */
stageOpenMs: number | null, stageEntriesMs: number | null, stageWaitMs: number | null, stageCloseMs: number | null, };

export type DiagnosticSnapshot = { profile: SupportedVehicleProfile, operationName: string, state: DiagnosticState, calibrationId: string | null, error: DiagnosticError | null, reportAvailable: boolean, };

export type DiagnosticReport = { schemaVersion: number, applicationVersion: string, osName: string, osVersion: string, timestampUnixMs: number, sessionId: string, executionSource: string, adapterModel: string, usbVid: string, usbPid: string, adapterBoardInfoResult: string, selectedVehicleProfile: SupportedVehicleProfile, ecuTarget: string, logicalBus: string, physicalRoute: string, bitrateBps: number, protocol: string, requestId: string, expectedResponseId: string, capability: string, requestPayload: string, actualResponder: string | null, rawDiagnosticResponse: string | null, decodedResult: string | null, timeoutOrErrorCategory: DiagnosticErrorCategory | null, 
/**
 * The error in words — the adapter's own status among them — where the
 * read brought no answer; the category alone told the first real-car
 * report nothing (2026-11-12).
 */
errorMessage: string | null, executionStage: DiagnosticExecutionStage, };

/**
 * How much of the diagnostic data library the application holds.
 */
export type LibraryState = "NOT_LOADED" | "LOADED" | "PARTIALLY_LOADED" | "FAILED";

export type ManifestFailure = { file: string, message: string, };

export type LibrarySnapshot = { state: LibraryState, directory: string | null, manifestsLoaded: number, manifestsFailed: number, sources: number, records: number, failures: Array<ManifestFailure>, message: string, 
/**
 * Whose copy of the library this is, when it carries the owner's stamp.
 */
issue: LibraryIssue | null, };

/**
 * The stamp the owner puts on every library copy he hands out (`G4`): who
 * it was issued to, when, until when, a short code, and whether the copy
 * is what the owner signed. Since ADR-0019 the application loads a copy
 * only when `integrity` is `Matches`; otherwise the state is `Failed` and
 * this says why. The session report carries the issue of a loaded copy.
 */
export type LibraryIssue = { issuedTo: string, issuedOn: string, issueCode: string, 
/**
 * Inclusive last day of validity, `YYYY-MM-DD` UTC; empty on old stamps.
 */
validUntil: string, 
/**
 * Days from today to `valid_until`; negative once expired or unknown.
 */
daysLeft: number, issuer: string, 
/**
 * The edition of the application this copy opens.
 */
edition: LibraryEdition, integrity: LibraryIssueIntegrity, };

/**
 * An edition of ProwlOne DX (`ADR-0047`, decision 4): what a copy of the
 * library opens beside the data. Its card says it, under its signature.
 */
export type LibraryEdition = "FREE" | "PROFESSIONAL";

export type LibraryIssueIntegrity = "MATCHES" | "MISMATCH" | "STAMP_REMOVED" | "NO_STAMP" | "UNSIGNED" | "BAD_SIGNATURE" | "EXPIRED";

/**
 * Something a copy of the library from the owner's server waits for
 * (`ADR-0050`): it is asked for by its SHA-256.
 */
export type LibraryPart = { 
/**
 * As the library's contents name it: `programme/L319`.
 */
name: string, sha256: string, 
/**
 * Bytes; nothing where only the contents will say it.
 */
length: number, };

/**
 * What the user states about the vehicle, in the terms the SDD-derived
 * knowledge is qualified by. Until VIN decoding exists this is typed in.
 */
export type VehicleContextInput = { vehicleProgram: string, modelYear: number | null, powertrain: string | null, variant: string | null, market: string | null, 
/**
 * SDD's own model-year breakpoint marker, such as `MY10`.
 */
yearBreakpoint: string | null, };

export type RouteStatus = "REACHABLE" | "HYPOTHESIS" | "INDETERMINATE" | "CONFLICT" | "NOT_APPLICABLE";

export type ModuleApplicability = "APPLICABLE" | "INSUFFICIENT_CONTEXT" | "INSUFFICIENT_EVIDENCE";

export type RouteSummary = { status: RouteStatus, 
/**
 * Why the route is not usable, one line per unresolved or conflicting
 * fact, in the resolver's words. Empty when reachable.
 */
reasons: Array<string>, };

/**
 * Who SDD qualified a readable identifier to (ADR-0022, amended 2026-11-15):
 * `Vehicle` when a record behind it names a programme, a year marker, an
 * engine or a sub-type; `Module` when every record names the module type
 * alone. Older session files carry no mark and read as `Module`.
 */
export type IdentifierQualification = "module" | "vehicle" | "generic";

export type ReadableIdentifierSummary = { identifier: string, parameters: Array<string>, 
/**
 * The same names in SDD's other languages, by SDD's code (`rus`): each
 * list the length and order of `parameters`, English where the pack
 * lacks a name (`ADR-0034`, amended 2026-10-03).
 */
parameterTexts?: Record<string, Array<string>>, 
/**
 * Whether the catalogue reads this identifier as a quantity: a parameter
 * with a real unit (not `int`), a scaling, and no enumerated states - a
 * number a person watches, as engine speed or a voltage is, where a
 * switch reading Inactive/Active is a state. States, raw counts, texts
 * and blocks are offered too, under "everything" (2026-09-19).
 */
quantity?: boolean, 
/**
 * Who SDD qualified it to: the car, or the module type alone
 * (ADR-0022, amended 2026-11-15).
 */
qualification?: IdentifierQualification, 
/**
 * Whether it holds what the module is rather than what it measures: a
 * text such as a part number or a version, or a block of the car's
 * configuration. Read once, on a page of its own; not a value to watch.
 */
passport?: boolean, 
/**
 * Each parameter's unit, SDD's code (`kph`), in the order of
 * `parameters`; empty where the catalogue states none.
 */
units?: Array<string>, };

export type ModuleSurveyEntry = { ecuFamily: string, 
/**
 * SDD's own name for the module family in English, when the loaded
 * data has one.
 */
name: string | null, 
/**
 * The same name in every language the loaded data has, by SDD's
 * language code (`eng`, `rus`, `deu`, …).
 */
names: Record<string, string>, applicability: ModuleApplicability, logicalNetwork: string | null, requestId: string | null, responseId: string | null, backendRoute: string | null, pins: string | null, bitrateBps: number | null, protocol: string | null, 
/**
 * Weakest validation state of the route's facts, as the resolver reports
 * it, such as `SOURCE_BACKED` or `UNVERIFIED`.
 */
routeValidation: string, identifierRead: RouteSummary, dtcRead: RouteSummary, readableIdentifiers: Array<ReadableIdentifierSummary>, 
/**
 * The self tests the data declares for this module on this car
 * (`ADR-0032`); listed, never run.
 */
selfTests: Array<SelfTestSummary>, 
/**
 * What the data declares this module will accept on this car
 * (`ADR-0035`): identifiers it takes a value for, identifiers it lets
 * be driven, routines it can run. Listed, never sent.
 */
acceptedOperations?: Array<AcceptedOperationSummary>, 
/**
 * The gateway in front of the module's sub-network, as SDD states it
 * (`ADR-0039`); none for a module on a main bus.
 */
gateway?: GatewaySummary | null, 
/**
 * The platform document's `<fitment>` for this module on this car,
 * verbatim: `mandatory`, `optional` or `dealer`; none where the data
 * states none or its rows disagree. SDD draws a silent `optional`
 * module as not fitted, not as a fault.
 */
fitment?: string | null, 
/**
 * The module SDD connects this one through before it reads it, and the
 * method it runs there (`<method type="connect">`): the VIM through the
 * BCM, for one. This read-only stage sends no such command, so the
 * module's silence is expected and is not drawn as a fault.
 */
wake?: WakeSummary | null, };

/**
 * How SDD reaches a module that answers nothing until another module
 * connects it (`<method type="connect">`): knowledge about why it is
 * silent, never an instruction to wake it.
 */
export type WakeSummary = { 
/**
 * The module SDD runs the method through, as SDD names it: `BCM_SYSTEM_A`.
 */
module: string, 
/**
 * The method's name, verbatim: `VIM_CONNECT_01`.
 */
method: string, };

/**
 * How SDD runs a routine on this module, as the loaded data says it
 * (`ADR-0036`, amendment of 2026-12-19): what this product does too, and
 * nothing beside it.
 */
export type RoutineRunPlan = { 
/**
 * The diagnostic session it is run in: `01`, the default one, or `03`,
 * the extended one opened for it and left after it.
 */
session: string, 
/**
 * How long it is given, in milliseconds.
 */
timeMs: number, 
/**
 * The byte that follows the routine's number in its start, in hex.
 * Absent where SDD sends none.
 */
startOption?: string | null, 
/**
 * How the first byte of its results is judged - `completion`, `state`
 * or `any` - where SDD asks for results. Absent where it asks for none:
 * the module's answer to the start is all there is.
 */
results?: string | null, 
/**
 * What SDD asks for before a reset and after it, in its own order (the
 * third amendment of 2026-12-19). The person at the car does it: the
 * product says it, and does not claim to have seen it done. Empty for
 * the self test, which has a screen of its own.
 */
before?: Array<RoutineStep>, after?: Array<RoutineStep>, 
/**
 * When SDD says this reset is needed. Empty where its data does not say.
 */
occasions?: Array<RoutineOccasion>, };

/**
 * One thing SDD has done before a reset or after it (`ADR-0036`, the third
 * amendment of 2026-12-19).
 */
export type RoutineStep = "IGNITION_ON" | "IGNITION_OFF" | "GEAR_PARK" | "WAIT_TEN_SECONDS" | "CLEAR_CODES" | "READ_CODES";

/**
 * When SDD says a reset is needed, in the screen it shows before it
 * (`ADR-0036`, the third amendment of 2026-12-19).
 */
export type RoutineOccasion = "OIL_CHANGED" | "GEARBOX_OIL_CHANGED" | "PARTICULATE_FILTER_REPLACED" | "FILTER_PRESSURE_SENSOR_REPLACED" | "INJECTION_PARTS_REPLACED" | "WATER_DRAINED" | "SHORT_CIRCUIT_MENDED" | "HEADLAMP_WARNING_LIT" | "BRAKE_DISCS_REPLACED" | "BATTERY_REPLACED" | "REFRIGERANT_CIRCUIT_OPENED" | "AIR_CONDITIONING_SERVICED" | "HIGH_PRESSURE_PUMP_REPLACED";

/**
 * Why a routine this product knows is not run on this module (`ADR-0036`,
 * amendment of 2026-12-19). Each is SDD's own data speaking, and the
 * interface says it in words.
 */
export type RoutineWithheld = "PROTECTED_ACCESS" | "NO_PROCEDURE" | "SEVERAL_WAYS" | "ENGINE_NOT_STATED" | "LIBRARY_OLDER" | "NOT_OFFERED" | "PART_OF_PROCEDURE" | "CONFIGURATION_NOT_READ";

/**
 * The gateway in front of a sub-network, as the platform document states
 * it (`ADR-0039`): knowledge about why a module is or is not reached,
 * never an instruction to reach it.
 */
export type GatewaySummary = { 
/**
 * The main bus the sub-network hangs off, such as `CAN_MS`.
 */
mainNet: string | null, 
/**
 * The sub-network's own name, such as `SUB_MOST`.
 */
subNet: string | null, 
/**
 * The module that fronts it, as SDD names it: `ACM_SYSTEM_A`.
 */
module: string, 
/**
 * SDD's way through it: `NETWORK_ADDRESSED`, `ROUTINE_CONTROL` or
 * `NGI_NETWORK_ADDRESSED`.
 */
accessMethod: string, 
/**
 * The numbers of an `enhanced` 29-bit layout where the bus declares
 * one — `prefix=0x6F;main_net_mask=3;…` — and nothing where it does
 * not. Recorded, not composed.
 */
layout: string | null, 
/**
 * The same gateway as the survey lists it: `FCDIM`. Absent where the
 * data names no such module on this car.
 */
gatewayFamily?: string | null, 
/**
 * The module's own address behind its gateway, as the data writes it:
 * `0x86`. Such a module has no identifiers on a bus the adapter reaches.
 */
nodeAddress?: string | null, };

/**
 * One operation a module declares it will accept (`ADR-0035`). It is
 * knowledge, not an offer: this product lists these and sends none of
 * them. Every field is SDD's own, and the safety class is the one the
 * operation would carry if a later decision ever allowed it.
 */
export type AcceptedOperationSummary = { 
/**
 * `WRITE` for a value the module takes, `CONTROL` for an output it
 * lets be driven, `ROUTINE` for a procedure it runs itself.
 */
kind: string, 
/**
 * The identifier, as SDD writes it: `0x0200`.
 */
identifier: string, 
/**
 * SDD's own name for it, where the data carries one.
 */
name: string | null, 
/**
 * The diagnostic service that would carry it — `0x2E`, `0x2F`, `0x31`.
 */
service: string | null, 
/**
 * The diagnostic sessions it requires, as bare numbers: `03`.
 */
sessions: Array<string>, 
/**
 * The security level standing in front of it, where SDD names one.
 * Absent means SDD names none, not that none exists on the car.
 */
security: string | null, 
/**
 * For a routine: the kind of the reviewed table's line this
 * declaration matches by identifier and name (`ADR-0036`, amendment
 * of 2026-11-28) - `LEARNED_VALUES`, `COUNTER` or `RECORD` - and so
 * the product runs it inside the service mode. None where it does
 * not; the self test is offered through its own list.
 */
runnable?: string | null, 
/**
 * For a routine of the reviewed table: what its line does -
 * `LEARNED_VALUES`, `COUNTER` or `RECORD` - whether or not it is run
 * here (`runnable` says that): what a person is told a reset that is not
 * run would have been.
 */
lineKind?: string | null, 
/**
 * For a routine of the reviewed table: the other names SDD's documents
 * for this car give the same number, where one of the names is not in
 * the table (`ADR-0036`, amendment of 2026-12-15). One number is one
 * command, so a number of two meanings is listed and not run.
 */
otherNames?: Array<string>, 
/**
 * For a runnable routine: how SDD runs it on this module.
 */
run?: RoutineRunPlan | null, 
/**
 * For a routine of the reviewed table that is not runnable here: why.
 */
withheld?: RoutineWithheld | null, 
/**
 * For a routine: how long SDD says it may run, and whether it may be
 * restarted while it is running.
 */
maxRunTime: string | null, restartWhileRunning: string | null, 
/**
 * The class this operation would carry: `PERSISTENT_CHANGE` for a
 * write, `VOLATILE_CONTROL` for a control, `SERVICE_ROUTINE` for a
 * routine. Stage 1 sends none of the three, and the row says so.
 */
safetyClass: string, };

/**
 * A sentence in the languages the interface speaks, by SDD's codes for them.
 */
export type ProcedureWording = { eng: string, rus: string, ukr: string, };

/**
 * Who does a step of a service procedure.
 */
export type ProcedureStepBy = "YOU" | "BLOCK" | "PROGRAM";

/**
 * What a step of a service procedure is. Those the window has words of its
 * own for come first; the rest carry theirs.
 */
export type ProcedureStepKind = "IGNITION_ON" | "IGNITION_OFF" | "ENGINE_RUN" | "ENGINE_OFF" | "GEAR_PARK" | "VOLTAGE" | "CLEAR_CODES" | "READ_CODES" | "WAIT" | "ONE_OF" | "TEXT" | "CHOICE" | "ROUTINE" | "OUTPUT" | "WRITE" | "READ" | "WATCH" | "RESTART" | "MESSAGE";

export type ProcedureAnswer = "YES" | "NO";

/**
 * One way on from a choice: words of its own, or a plain yes or no. With no
 * steps it leads straight to the step after the choice.
 */
export type ProcedureOptionSummary = { label: ProcedureWording | null, answer: ProcedureAnswer | null, steps: Array<ProcedureStepSummary>, };

/**
 * One step of a service procedure (`ADR-0051`).
 */
export type ProcedureStepSummary = { by: ProcedureStepBy, kind: ProcedureStepKind, 
/**
 * The module that does it, or that it is done to.
 */
ecuFamily: string | null, 
/**
 * The longest it may take.
 */
seconds: number | null, volts: string | null, 
/**
 * The module is unlocked for it first, which this product does not do.
 */
protected: boolean, 
/**
 * `0x0406`: which routine of the module it is, so that the list of the
 * module's routines can point at the procedure one of them is part of.
 */
routine: string | null, text: Array<ProcedureWording>, options: Array<ProcedureOptionSummary>, };

/**
 * One of SDD's service procedures, whole and in words (`ADR-0051`): to be
 * read. This product runs none of them, and nothing here is a request.
 */
export type ServiceProcedureSummary = { 
/**
 * The record it is kept under: the row's name in the window.
 */
id: string, title: ProcedureWording, 
/**
 * The system of the car it is listed under.
 */
group: ProcedureWording, 
/**
 * The modules its steps are done by, in the order of the steps.
 */
ecuFamilies: Array<string>, 
/**
 * How many steps there are on the longest way through.
 */
length: number, 
/**
 * What it is for, and after which work.
 */
why: Array<ProcedureWording>, steps: Array<ProcedureStepSummary>, 
/**
 * What to do where it did not go well.
 */
fails: Array<ProcedureWording>, 
/**
 * There are more ways to fail than belong in a list: the procedure
 * names the one it met.
 */
manyFails: boolean, };

/**
 * The service procedures of the car described (`ADR-0051`), with what is
 * known of it: its engine and, once read, its configuration.
 */
export type ServiceProcedureList = { procedures: Array<ServiceProcedureSummary>, 
/**
 * How many more there are that the engine decides, and which engine the
 * car has is not stated.
 */
waitingForEngine: number, 
/**
 * Some of those listed are for equipment the car may not have: its
 * configuration would say, and has not been read.
 */
byConfiguration: boolean, };

/**
 * One fault code the check found, as SDD's rules ask of it.
 */
export type HeldFaultCode = { ecuFamily: string, 
/**
 * `P0235-94`.
 */
code: string, 
/**
 * The status byte the module gave with it, where it gives one.
 */
status: number | null, };

/**
 * What the search for a cause goes by: the car, its codes and what the
 * driver complains of. Everything of it is known already; nothing is asked
 * of the car.
 */
export type CauseRequest = { context: VehicleContextInput, 
/**
 * The car's own number: some of the advice is for a run of numbers, and
 * the number says the market.
 */
vin: string | null, codes: Array<HeldFaultCode>, 
/**
 * The complaints chosen, by their numbers.
 */
complaints: Array<string>, };

/**
 * What the causes of the codes are asked by: the car and its codes
 * (`ADR-0054`). Nothing is asked of the car.
 */
export type FaultCausesRequest = { context: VehicleContextInput, codes: Array<HeldFaultCode>, };

/**
 * What may be wrong where the car keeps those codes.
 */
export type FaultCausesList = { 
/**
 * One list for every code of the request, in its order: empty where the
 * data has no word of it on this car.
 */
codes: Array<Array<ProcedureWording>>, };

/**
 * What is drawn live of a car is asked by: the car, and those of its modules
 * that answered (`ADR-0061`). Nothing is asked of the car.
 */
export type LiveListsRequest = { context: VehicleContextInput, ecuFamilies: Array<string>, };

/**
 * One value to look at where the car keeps a code, by the names it is offered
 * under in its module's list.
 */
export type CodeLiveValue = { ecuFamily: string, identifier: string, parameter: string, 
/**
 * A quantity or a count, and not one of a few states.
 */
isMeasured: boolean, };

export type CodeLiveValues = { 
/**
 * Without a failure type: `P0087`.
 */
code: string, 
/**
 * What is measured first, then the states, each in SDD's order.
 */
values: Array<CodeLiveValue>, };

/**
 * What one module may be read by on this car, by the catalogue and by SDD's
 * live list, and what of it is looked at with its fault codes.
 */
export type ModuleLiveList = { ecuFamily: string, identifiers: Array<ReadableIdentifierSummary>, codes: Array<CodeLiveValues>, 
/**
 * So many numbers more it may be asked for, once (`ADR-0064`).
 */
beyond: number, };

export type LiveLists = { 
/**
 * Those of the request that are read by identifier.
 */
modules: Array<ModuleLiveList>, };

export type BeyondRequest = { ecuFamily: string, context: VehicleContextInput, };

export type BeyondState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * Why a module was not asked to the end.
 */
export type BeyondEnd = "GAVE_WAY" | "SILENT" | "LOST";

/**
 * One number a module has beyond its list, with all that stands in it.
 */
export type BeyondAnswer = { identifier: ReadableIdentifierSummary, dataHex: string, 
/**
 * In the order of `identifier.parameters`.
 */
values: Array<DecodedParameterSummary>, };

export type BeyondSnapshot = { state: BeyondState, ecuFamily: string, startedUnixMs: number, planned: number, asked: number, answers: Array<BeyondAnswer>, 
/**
 * It has none of so many.
 */
refused: number, 
/**
 * So many it has and does not give as the car stands.
 */
notNow: number, 
/**
 * So many it answered otherwise than SDD says: what stands in them is
 * not known, and is not told.
 */
otherwise: number, unanswered: number, ended: BeyondEnd | null, routeValidation: string, error: DiagnosticError | null, };

/**
 * One complaint SDD has something to say to on this car.
 */
export type ComplaintSummary = { id: string, phrase: ProcedureWording, 
/**
 * The codes of the request that concern it, by their places there.
 */
codes: Array<number>, 
/**
 * A code of the car speaks of this very complaint, and not only of the
 * system it belongs to.
 */
byCode: boolean, };

export type ComplaintGroup = { title: ProcedureWording, complaints: Array<ComplaintSummary>, };

/**
 * The complaints to choose from on the car described, by the systems of the
 * car, in SDD's order. Empty where the loaded data has none.
 */
export type ComplaintChoice = { groups: Array<ComplaintGroup>, };

/**
 * What an advice is.
 */
export type CauseKind = "CHECK" | "BULLETIN" | "GUIDE" | "SERVICE" | "SELF_TEST" | "CODE";

/**
 * How soon SDD would look at it.
 */
export type CauseTurn = "FIRST" | "NEXT" | "GENERAL";

export type CauseSelfTest = { ecuFamily: string, testId: string, };

/**
 * One of SDD's own checks this product makes on a page of its own.
 */
export type CheckPage = "STOP_START" | "MISFIRE" | "GEARBOX" | "FUEL_TRIM" | "AD_BLUE" | "ALARM_MEMORY";

/**
 * One thing to look at.
 */
export type CauseAdvice = { kind: CauseKind, turn: CauseTurn, 
/**
 * Nothing for a code, for a self test and for a check SDD's rules do not
 * name: the window has the name of the code, of the module and of its own
 * page already.
 */
title: ProcedureWording | null, 
/**
 * The number of the maker's document.
 */
number: string | null, 
/**
 * The codes it is here because of, by their places in the request; none
 * where the complaint alone brings it.
 */
codes: Array<number>, 
/**
 * The service procedure it is, by its record.
 */
procedure: string | null, selfTest: CauseSelfTest | null, 
/**
 * The page that makes this very check, where this car has it.
 */
page: CheckPage | null, 
/**
 * A module is unlocked for it, which this product does not do.
 */
protected: boolean, };

/**
 * Something SDD would do itself and this product does not: a self test, or a
 * service function.
 */
export type CauseNotDone = { kind: CauseKind, title: ProcedureWording, };

/**
 * What to look at because of the complaints chosen, the likeliest first.
 */
export type CauseList = { 
/**
 * The codes of the request that concern the complaints.
 */
codes: Array<number>, advice: Array<CauseAdvice>, notDone: Array<CauseNotDone>, 
/**
 * How many more there are that the engine decides, and which engine the
 * car has is not stated.
 */
waitingForEngine: number, 
/**
 * Some of it is for equipment the car may not have: its configuration
 * would say, and has not been read.
 */
byConfiguration: boolean, };

/**
 * One on-demand self test a module declares for this car (`ADR-0032`).
 * It is knowledge, not an operation: this product lists these and runs
 * none of them.
 */
export type SelfTestSummary = { 
/**
 * SDD's own identifier for the test, as it writes it.
 */
testId: string, 
/**
 * SDD's own name for the test.
 */
name: string, 
/**
 * How long the test runs, and how long the tester waits, in
 * milliseconds, where SDD states them.
 */
timeMs: number | null, timeoutMs: number | null, 
/**
 * What SDD tells whoever runs it, line by line, for this car. Empty
 * when the data carries no screen for it.
 */
description: Array<string>, 
/**
 * The same lines in SDD's other languages, by SDD's language code, each
 * list the same length and order as `description` (`ADR-0034`). Empty
 * until the ODST pack in another language is ingested; the words are
 * SDD's own either way.
 */
descriptionTexts: Record<string, Array<string>>, 
/**
 * SDD's own model-year markers for this test, as the data writes them
 * (`MY10`, `MY02_5`, `BASE`). Shown rather than matched: the marker
 * sits on a dimension this session does not state, so the list is what
 * the data does not rule out for this car, not what it confirms.
 */
modelYears: Array<string>, 
/**
 * How SDD runs the test on this module, where it can be run.
 */
run?: RoutineRunPlan | null, 
/**
 * Why it cannot, where SDD's own way of running it is closed to this
 * product.
 */
withheld?: RoutineWithheld | null, 
/**
 * The class every one of these carries: `SERVICE_ROUTINE`. Stage 1
 * runs none of them, and the row says so.
 */
safetyClass: string, };

export type VehicleSurveySnapshot = { context: VehicleContextInput, modules: Array<ModuleSurveyEntry>, reachable: number, hypothesis: number, unreachable: number, message: string, };

export type CaptureState = "IDLE" | "COMPLETED" | "FAILED";

export type CaptureIdCount = { id: string, extended: boolean, count: number, };

/**
 * What a listen-only capture established: counts, never an inference about
 * which vehicle bus was heard. The verdict says so in words.
 */
export type CaptureSnapshot = { state: CaptureState, routeId: string, pins: string, bitrateBps: number | null, requestedSeconds: number, listenedMs: number, frames: number, framesPerSecond: number, distinctIds: number, standardFrames: number, extendedFrames: number, droppedFrames: number, truncated: boolean, topIds: Array<CaptureIdCount>, verdict: string, error: string | null, captureAvailable: boolean, 
/**
 * Heard on the bench, not on a car (ADR-0020): every count is synthetic.
 */
synthetic: boolean, };

export type ModuleReadState = "IDLE" | "SUCCEEDED" | "FAILED";

export type ModuleReadKind = "FAULT_CODES" | "IDENTIFIER";

export type ModuleReadRequest = { ecuFamily: string, kind: ModuleReadKind, 
/**
 * Hexadecimal identifier such as `0x1945`; only for `Identifier` reads.
 */
identifier: string | null, context: VehicleContextInput, };

/**
 * The clear of one module's fault codes (`ADR-0036`, stage 2 step 1): the
 * first operation of this product that changes what a module holds. Offered
 * only in the service mode, for a module whose codes were read in this
 * session, after the person's confirmation.
 */
export type DtcClearRequest = { ecuFamily: string, context: VehicleContextInput, 
/**
 * The link to the car the person confirmed this on: the `link` of the
 * read the window showed them (the re-audit of 2026-12-22, finding
 * 01). The core sends nothing once the cable is on another link.
 */
link: number, };

export type DtcClearState = "IDLE" | "CLEARED" | "REFUSED" | "FAILED" | "UNKNOWN";

/**
 * What the clear came to, for the panel and the record (`ADR-0036`).
 */
export type DtcClearSnapshot = { state: DtcClearState, ecuFamily: string, 
/**
 * `DTC_CLEAR`.
 */
operation: string, 
/**
 * `SERVICE_ROUTINE`.
 */
safetyClass: string, routeId: string, routeValidation: string, protocol: string, 
/**
 * The diagnostic session the module answered in - `0x01` or `0x03` -
 * or none on a serial line, which has no sessions.
 */
session: string | null, requestHex: string, rawResponseHex: string | null, 
/**
 * The module's refusal, in the protocol's own word for it.
 */
refusal: string | null, 
/**
 * The codes the module held when they were read in this session,
 * before the clear: what the clear erased, kept.
 */
codesBefore: Array<DtcSummary>, 
/**
 * What the module answered when its codes were read again after the
 * clear; `None` until that read has happened.
 */
codesAfter: Array<DtcSummary> | null, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * A run of a routine a module declares (`ADR-0036`, step 2): the
 * on-demand self test first. The request names the module, the test as
 * the ODST pack names it, and the car.
 */
export type RoutineRunRequest = { ecuFamily: string, 
/**
 * The test's identifier in the ODST pack: `202` for the self test;
 * empty for a reset.
 */
testId: string, 
/**
 * A reset of the reviewed table (`ADR-0036`, amendment of
 * 2026-11-28): the routine identifier as the index writes it,
 * `0x4013`. None for the self test.
 */
routine?: string | null, context: VehicleContextInput, 
/**
 * The link to the car the person confirmed this on: the `link` of the
 * read the window showed them (the re-audit of 2026-12-22, finding
 * 01). The core sends nothing once the cable is on another link.
 */
link: number, };

export type RoutineRunState = "IDLE" | "RUNNING" | "COMPLETED" | "REFUSED" | "STOPPED" | "TIMED_OUT" | "FAILED" | "UNKNOWN";

/**
 * What a routine's results say of it, read as SDD reads their first byte
 * (`ADR-0036`, amendment of 2026-12-19).
 */
export type RoutineVerdict = "PASSED" | "FAILED" | "ABORTED";

export type RoutineRunSnapshot = { state: RoutineRunState, ecuFamily: string, 
/**
 * The routine: `0x0202` for the self test, the reset's identifier
 * otherwise.
 */
routine: string, testId: string, 
/**
 * SDD's own name for the test or the reset.
 */
testName: string, 
/**
 * What the routine does, by the reviewed table: `SELF_TEST`,
 * `LEARNED_VALUES`, `COUNTER` or `RECORD`.
 */
kind: string, 
/**
 * Whether the data gives the routine a screen: the self test has one, a
 * reset has none.
 */
screen: boolean, 
/**
 * `ROUTINE_RUN`.
 */
operation: string, 
/**
 * `SERVICE_ROUTINE`.
 */
safetyClass: string, routeId: string, routeValidation: string, 
/**
 * The diagnostic session the run was answered in.
 */
session: string | null, 
/**
 * How long SDD gives the routine, and the longest it is waited for.
 */
timeMs: number, timeoutMs: number, startedUnixMs: number | null, elapsedMs: number, 
/**
 * The routine status record the module answered with, as bytes.
 */
resultHex: string | null, 
/**
 * What its results say of the routine, where SDD asks for them and
 * judges them; none where it asks for none.
 */
verdict?: RoutineVerdict | null, 
/**
 * How many times the module gave no answer while the routine ran. A
 * module busy with its own test can be silent, and the run goes on.
 */
unanswered: number, 
/**
 * The module's refusal, in the protocol's own word for it.
 */
refusal: string | null, 
/**
 * The codes the module held before the run, as read of this car on the
 * link the run went over; null where they were not read so, and then
 * no code after the run is called new (the re-audit of 2026-12-22).
 */
codesBefore: Array<DtcSummary> | null, 
/**
 * What the module answered when read again once the run had ended;
 * null until then.
 */
codesAfter: Array<DtcSummary> | null, 
/**
 * The codes after the run that were not there before: what the test
 * logged.
 */
codesFound: Array<DtcSummary>, 
/**
 * Every exchange so far, request then answer, in hex.
 */
exchanges: Array<[string, string]>, error: DiagnosticError | null, reportAvailable: boolean, };

export type DtcSummary = { code: string, failureType: string, 
/**
 * The ISO 14229 status byte, in hex; empty where the module speaks a
 * protocol that has none.
 */
status: string, 
/**
 * Whether the fault is present now, where a protocol without that byte
 * says so in its own way; absent where the byte says it, and where the
 * module does not.
 */
present?: boolean | null, 
/**
 * SDD's wording for the code, when the library holds it.
 */
description: string | null, 
/**
 * `module` when the wording is scoped to the module read, `generic`
 * when it is the programme-independent entry.
 */
descriptionScope: string | null, 
/**
 * SDD's wording for the failure type byte, when the library holds it.
 */
failureTypeText: string | null, 
/**
 * The same wording in every language the loaded data has, by SDD's
 * language code.
 */
failureTypeTexts: Record<string, string>, 
/**
 * Our own wording for the codes the standard defines, by interface
 * language code; the English stays in `description`. Empty when the
 * code has no wording of ours.
 */
descriptionTexts: Record<string, string>, 
/**
 * SDD's own description in its other languages, by SDD's language code
 * (`rus`), with the same scope as `description` (`ADR-0034`, amended).
 * Empty for a library issued without the Russian pack.
 */
descriptionDataTexts: Record<string, string>, 
/**
 * The help for this code on this car: possible causes, actions
 * required, monitoring conditions, line by line as the screen shows it,
 * in SDD's own English (`ADR-0034`).
 */
help: Array<string>, 
/**
 * The same screen in SDD's other languages, by SDD's language code
 * (`rus`), each the same length and order as `help`; a line the other
 * language's screen lacks keeps the English. Empty for a library issued
 * without the Russian pack.
 */
helpTexts: Record<string, Array<string>>, 
/**
 * Why there is no help, when the reason is worth saying.
 */
helpNote: string | null, 
/**
 * The library may hold help for this code and it was not read: a library
 * file's help is most of the file, and a check does not stop for it
 * (`ADR-0048`, amended 2026-12-16). `DtcHelpRequest` brings it.
 */
helpPending: boolean, };

/**
 * The help of one code, asked for when a person opens it.
 */
export type DtcHelpRequest = { 
/**
 * The code as its row says it, `U0241`.
 */
code: string, 
/**
 * The failure type byte as its row says it, `87`; empty where the row has
 * none.
 */
failureType: string, ecuFamily: string, context: VehicleContextInput, };

/**
 * What the library says of it: the three help fields of `DtcSummary`.
 */
export type DtcHelpSnapshot = { help: Array<string>, helpTexts: Record<string, Array<string>>, helpNote: string | null, };

/**
 * One decoded parameter of an identifier read.
 */
export type DecodedParameterSummary = { name: string, 
/**
 * The name in SDD's other languages, by SDD's code (`ADR-0034`,
 * amended 2026-10-03).
 */
nameTexts?: Record<string, string>, raw: number | null, value: string | null, unit: string | null, 
/**
 * SDD's name for the raw-count range, when the catalogue names it.
 */
state: string | null, 
/**
 * The same state named in SDD's other languages (`ADR-0034`, amended
 * 2026-10-03).
 */
stateTexts?: Record<string, string>, note: string | null, };

export type MarkerEntry = { marker: string, modelYearFrom: number | null, modelYearTo: number | null, };

export type ProgrammeEntry = { program: string, markers: Array<MarkerEntry>, powertrains: Array<string>, 
/**
 * What SDD splits an engine into where it does — the naturally aspirated
 * V8 of an X250 by displacement, for one — because those halves answer at
 * different addresses. Empty when the programme's data splits nothing.
 */
variants: Array<string>, 
/**
 * The variants paired with each engine of the programme, so a card can
 * offer the halves of the chosen engine and not another's: the 2.7 and
 * 3.0 diesels of a Discovery 4 are no variants of its V8 (the first
 * tester, 2026-11-12). One entry per engine, empty where the data
 * splits that engine into nothing.
 */
variantsByPowertrain?: Array<PowertrainVariants>, };

/**
 * The variants SDD's data pairs with one engine of a programme.
 */
export type PowertrainVariants = { powertrain: string, variants: Array<string>, };

/**
 * What one session has recorded so far and whether a report can be saved.
 */
export type SessionReportSnapshot = { captures: number, moduleReads: number, calibrationReads: number, 
/**
 * Legislated OBD-II reads (ADR-0022, decision 7).
 */
standardObdReads: number, 
/**
 * Live read runs recorded whole, with their series (ADR-0022).
 */
liveReadRuns: number, 
/**
 * Mileage surveys recorded whole (ADR-0024).
 */
mileageSurveys: number, 
/**
 * Module passports recorded whole (ADR-0027).
 */
modulePassports: number, 
/**
 * Configuration reads recorded whole (ADR-0028).
 */
ccfReads: number, 
/**
 * Battery readings recorded in this session (ADR-0030).
 */
batteryReads: number, 
/**
 * Clears of fault codes recorded in this session (`ADR-0036`).
 */
dtcClears: number, 
/**
 * Routine runs recorded in this session (`ADR-0036`, step 2).
 */
routineRuns: number, 
/**
 * Readings of the modules behind a gateway recorded in this session
 * (`ADR-0036`, amendment of 2026-12-17).
 */
subNetworkReads: number, 
/**
 * Readings of the airbags' module that hold a crash (`ADR-0060`): the
 * file that is sent leaves them out unless the person says otherwise.
 */
crashes: number, 
/**
 * Searches for the car's number (`ADR-0049`).
 */
carIdentifications: number, 
/**
 * Whether the service mode is on for this session (`ADR-0036`): the
 * operations of stage 2 exist in the interface only while it is.
 */
serviceMode: boolean, reportAvailable: boolean, 
/**
 * `bench` or `real`, once an adapter of either kind took part; a session
 * is one or the other, never both (ADR-0020).
 */
mode: string | null, };

/**
 * One module behind a gateway, as its reading left it.
 */
export type SubNetworkModuleRead = { ecuFamily: string, 
/**
 * The gateway it was read through, as the survey lists it: `FCDIM`.
 */
gateway: string, 
/**
 * The module's own address behind it: `0x86`.
 */
nodeAddress: string, outcome: SubNetworkOutcome, 
/**
 * Why the gateway did not pass the requests on, by the standard's name.
 */
refusal: string | null, partNumber: string | null, gatewayPartNumber: string | null, 
/**
 * Whether the part number tells this module from its gateway. Where one
 * of the two is not known the fault codes may be the gateway's own.
 */
toldApart: boolean, 
/**
 * The fault codes, as every other module's are told.
 */
read: ModuleReadSnapshot, };

/**
 * How far the reading of one module behind a gateway got.
 */
export type SubNetworkOutcome = "ANSWERED" | "SILENT" | "NOT_PASSED_ON" | "GATEWAY_SILENT" | "GATEWAY_ANSWERED" | "NOT_LISTED" | "FAILED";

export type SubNetworkReadRequest = { 
/**
 * The sub-network to read, as the data names it: `SUB_MOST`. What sits
 * on it, behind which gateway and at which address is the data's word.
 */
subNetwork: string, context: VehicleContextInput, };

export type SubNetworkReadSnapshot = { state: SubNetworkReadState, 
/**
 * The sub-network read, as the data names it.
 */
subNetwork: string, operation: string, safetyClass: string, routeValidation: string, 
/**
 * Modules planned, asked so far, and answered.
 */
planned: number, asked: number, answered: number, 
/**
 * The module being asked now.
 */
current: string | null, modules: Array<SubNetworkModuleRead>, 
/**
 * Why nothing was started, or why the run ended before its time.
 */
error: DiagnosticError | null, reportAvailable: boolean, };

export type SubNetworkReadState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * One attribute SDD's VIN tables read off a VIN, by the table's own name.
 */
export type DecodedAttribute = { name: string, value: string, };

/**
 * What SDD's VIN tables say about a VIN, and what they do not.
 */
export type VinDecodeSnapshot = { 
/**
 * The VIN as decoded: upper case, without spaces or hyphens.
 */
vin: string, 
/**
 * Whether it is a VIN by format at all.
 */
valid: boolean, message: string, decodeModel: number | null, 
/**
 * Every decode model whose rules claim the VIN, in SDD's order.
 */
candidates: Array<number>, 
/**
 * The programme, when the tables name it (`Model`).
 */
program: string | null, modelYear: number | null, attributes: Array<DecodedAttribute>, tableVersion: string | null, 
/**
 * The programme's engine code the decoded engine text points at, when
 * it points at exactly one of them; the person confirms it on the card.
 * Never a choice between two.
 */
suggestedPowertrain?: string | null, 
/**
 * Likewise the variant, where the data splits that engine and the
 * text names the displacement.
 */
suggestedVariant?: string | null, };

export type CarIdentificationState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * What one module asked for the car's number came back with.
 */
export type CarNumberOutcome = "ANSWERED" | "REFUSED" | "NO_NUMBER" | "SILENT";

export type CarNumberAsk = { ecuFamily: string, routeId: string, requestId: string, outcome: CarNumberOutcome, };

export type CarIdentificationSnapshot = { state: CarIdentificationState, 
/**
 * How many modules the search may ask, and those it has asked so far.
 */
planned: number, asks: Array<CarNumberAsk>, vin: string | null, decoded: VinDecodeSnapshot | null, 
/**
 * The car as the survey takes it. Absent where the number names no car
 * of the loaded library: the person chooses then.
 */
vehicle: VehicleContextInput | null, 
/**
 * The bench's car gave it.
 */
synthetic: boolean, error: DiagnosticError | null, };

/**
 * What the loaded library can describe: the programmes SDD knows, their
 * breakpoint markers with derived model years, and the engines their data
 * is qualified by. Empty until a library with vehicle data is loaded.
 */
export type VehicleCatalogueSnapshot = { programmes: Array<ProgrammeEntry>, };

export type ModuleReadSnapshot = { state: ModuleReadState, ecuFamily: string, operation: string, routeId: string, routeValidation: string, requestHex: string, responder: string | null, rawResponseHex: string | null, dataHex: string | null, parameters: Array<DecodedParameterSummary>, dtcs: Array<DtcSummary>, 
/**
 * The negative response code, when the module declined; a completed
 * read, not a failure of the application.
 */
negativeResponse: string | null, pendingResponses: number, 
/**
 * Whether the request got onto the bus: the adapter said the transmit
 * completed, which takes another node's acknowledgement. Absent where
 * nothing was transmitted or the read went over a K-line.
 */
requestReachedBus?: boolean | null, error: DiagnosticError | null, reportAvailable: boolean, 
/**
 * The link to the car the read was made over (ADR-0036, amended
 * 2026-12-22): a clear or a routine the person confirms on this read
 * names it back, and goes out only while the cable is on that car.
 */
link: number, };

/**
 * Three moments of one module read, by the computer's own clock: when the
 * command reached the application, when the request was ready to be sent,
 * when the answer was on the session's record. From one read's `recorded` to
 * the next one's `asked` is the window's time; to `ready`, the library's;
 * from there the cable's, whose stages are in the trace. The first tester's
 * files could not say which of the three a slow check was waiting for
 * (2026-12-17).
 */
export type ReadTiming = { askedUnixMs: number, readyUnixMs: number, recordedUnixMs: number, };

export type ModuleReadReport = { schemaVersion: number, applicationVersion: string, timestampUnixMs: number, sessionId: string, executionSource: string, adapterModel: string, usbVid: string, usbPid: string, adapterBoardInfoResult: string, vehicle: VehicleContextInput, ecuFamily: string, operation: string, logicalBus: string, backendRoute: string, physicalRoute: string, bitrateBps: number | null, routeValidation: string, protocol: string, requestId: string, expectedResponseId: string, capability: string, requestPayload: string, actualResponder: string | null, rawDiagnosticResponse: string | null, decodedResult: string | null, pendingResponses: number, timeoutOrErrorCategory: DiagnosticErrorCategory | null, 
/**
 * The error in words — the adapter's own status among them — where the
 * read brought no answer; the category alone told the first real-car
 * report nothing (2026-11-12).
 */
errorMessage: string | null, 
/**
 * What the adapter did around the read (`ADR-0042`), answered or not.
 */
adapterTrace: AdapterTrace | null, 
/**
 * Where the time around the read went. Absent in a read that is part of
 * a run, and in files from before 1.2.21.
 */
timing: ReadTiming | null, 
/**
 * The codes a read of them brought, without SDD's help on each: the
 * session's printed report names them from here (2026-12-26), and the
 * history takes a K-line module's codes from here (2026-12-22). Absent
 * on other reads, and in files written before.
 */
faultCodes: Array<DtcSummary> | null, executionStage: DiagnosticExecutionStage, };

/**
 * Which legislated service to ask for. Two of the standard's services are
 * absent by design: clearing codes (04) changes the vehicle, and control of
 * on-board systems (08) is not a read.
 */
export type StandardObdReadKind = "CURRENT_DATA" | "FREEZE_FRAME" | "STORED_DTCS" | "PENDING_DTCS" | "PERMANENT_DTCS" | "MONITOR_RESULTS" | "VEHICLE_INFORMATION";

export type StandardObdRequest = { kind: StandardObdReadKind, 
/**
 * Which of the standard's eight responders, 0–7; 0 is the engine
 * controller on nearly every car.
 */
responder: number, 
/**
 * Hexadecimal bytes such as `0x0C`: PIDs for current data and the freeze
 * frame, MIDs for monitors, the InfoType for vehicle information. Empty
 * asks for the support map where the service has one.
 */
items: Array<string>, 
/**
 * The car the tester described, for the report; the request itself does
 * not depend on it.
 */
context: VehicleContextInput, };

/**
 * One value of a legislated answer, as the standard decodes it.
 */
export type StandardObdValue = { pid: string, name: string, unit: string, 
/**
 * The value as text; `None` for a PID whose layout the codec does not
 * carry, whose bytes are in `raw_hex`.
 */
value: string | null, 
/**
 * The same value as a number, for a gauge or a trend, when it is one.
 */
number: number | null, rawHex: string, 
/**
 * `number`, `text`, `flag`, `supported` or `raw`.
 */
kind: string, };

export type StandardObdMonitor = { mid: string, monitor: string, tid: string, uas: string, unit: string, value: number | null, minimum: number | null, maximum: number | null, rawValue: number, rawMinimum: number, rawMaximum: number, passed: boolean, };

export type LabelledValue = { label: string, value: string, };

export type StandardObdSnapshot = { state: ModuleReadState, kind: StandardObdReadKind | null, 
/**
 * `0x7E0 → 0x7E8`: the responder asked and the one that answers.
 */
responder: string, operation: string, 
/**
 * `SOURCE_BACKED` for a live answer — the standard is the source — or
 * `SYNTHETIC` on the bench.
 */
routeValidation: string, requestHex: string, rawResponseHex: string | null, 
/**
 * From a support map: the PIDs, MIDs or InfoTypes the module answers.
 */
supported: Array<string>, values: Array<StandardObdValue>, 
/**
 * `stored`, `pending` or `permanent` when `dtcs` is a list.
 */
dtcKind: string | null, dtcs: Array<DtcSummary>, freezeFrame: number | null, monitors: Array<StandardObdMonitor>, information: Array<LabelledValue>, 
/**
 * The module's refusal, code and meaning; an answer, not a failure.
 */
negativeResponse: string | null, pendingResponses: number, error: DiagnosticError | null, reportAvailable: boolean, };

export type LiveReadEntryRequest = { ecuFamily: string, 
/**
 * Hexadecimal identifier such as `0x1945`, chosen from the survey.
 */
identifier: string, };

export type LiveReadRequest = { entries: Array<LiveReadEntryRequest>, context: VehicleContextInput, };

export type LiveReadState = "IDLE" | "RUNNING" | "STOPPED";

/**
 * One entry of the running set, and what has become of it.
 */
export type LiveReadEntryStatus = { ecuFamily: string, identifier: string, routeId: string, routeValidation: string, reads: number, 
/**
 * Failures in a row; three drops the entry (ADR-0022, decision 4).
 */
failures: number, dropped: boolean, 
/**
 * Why it was dropped, or why it never entered the set.
 */
reason: string | null, lastResponseHex: string | null, negativeResponse: string | null, };

/**
 * One moment of a run: how far into it, and what the parameter read.
 */
export type LiveReadPoint = { 
/**
 * Milliseconds since the run began.
 */
atMs: number, value: number, };

/**
 * One parameter as the run has seen it: the latest value the catalogue
 * decodes, and the smallest and largest of the run (ADR-0022, decision 6).
 */
export type LiveReadValue = { ecuFamily: string, identifier: string, name: string, nameTexts?: Record<string, string>, value: string | null, unit: string | null, 
/**
 * SDD's name for the raw-count range, when the catalogue names it.
 */
state: string | null, stateTexts?: Record<string, string>, note: string | null, raw: number | null, minimum: number | null, maximum: number | null, samples: number, 
/**
 * Milliseconds since the run began, at the last sample.
 */
atMs: number, 
/**
 * The run so far, oldest first, for a line on screen: the most recent
 * readings that were numbers, capped in the service. The whole run
 * stays in the report and the spreadsheet.
 */
series?: Array<LiveReadPoint>, };

export type LiveReadSnapshot = { state: LiveReadState, entries: Array<LiveReadEntryStatus>, values: Array<LiveReadValue>, 
/**
 * Complete passes over the set.
 */
rounds: number, samples: number, elapsedMs: number, 
/**
 * The round time the run actually achieves, shown beside the values so a
 * parameter that refreshes every two seconds is shown to (decision 3).
 */
roundMs: number | null, cadenceFloorMs: number, timeCapMs: number, 
/**
 * `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
 */
routeValidation: string, stoppedReason: string | null, error: DiagnosticError | null, reportAvailable: boolean, };

export type MileageKind = "CURRENT" | "EVENT";

export type MileageSurveyState = "IDLE" | "RUNNING" | "FINISHED";

export type ModulePassportState = "IDLE" | "RUNNING" | "FINISHED";

export type ModulePassportRequest = { context: VehicleContextInput, 
/**
 * The modules to ask; `None` asks every module the survey reaches.
 */
ecuFamilies: Array<string> | null, };

/**
 * One identifier's answer from one module, or its silence.
 */
export type PassportReading = { ecuFamily: string, identifier: string, 
/**
 * SDD's own name for the identifier, in English: the row's identity.
 */
parameter: string, 
/**
 * The same name in SDD's other languages, by SDD's code (`ADR-0034`,
 * amended 2026-10-03); empty where the loaded data has none.
 */
parameterTexts?: Record<string, string>, state: ModuleReadState, 
/**
 * The text the module holds, padding trimmed; bytes when not text.
 */
value: string | null, routeId: string, routeValidation: string, rawResponseHex: string | null, 
/**
 * The module's refusal: an answer, not a failure of the application.
 */
negativeResponse: string | null, 
/**
 * What the decoder says about a value it shows as bytes.
 */
note: string | null, 
/**
 * Why the module said nothing.
 */
reason: string | null, 
/**
 * What JLR's own catalogue names for this number (`ADR-0033`), where
 * the catalogue carries the module at all. A comparison, never a
 * verdict: nothing here says a module should be programmed, and
 * nothing in this product could.
 */
catalogue: CatalogueComparison | null, };

/**
 * One number a module reported, set against JLR's IVS part lineage
 * (`ADR-0033`).
 */
export type CatalogueComparison = { 
/**
 * `AGREES`, `DIFFERS`, `NOT_NAMED` — the catalogue carries this
 * assembly and names no part for this identifier — or `NO_ASSEMBLY`,
 * the catalogue does not carry the assembly the module reports.
 */
state: string, 
/**
 * The number the catalogue names, where it names one.
 */
expected: string | null, 
/**
 * SDD's own part type: `Strategy`, `Calibration`, `Hardware`, …
 */
partType: string | null, 
/**
 * The assembly the comparison was made against, as the catalogue
 * writes it.
 */
assembly: string | null, 
/**
 * The date the catalogue itself carries, so its age is visible.
 */
dated: string | null, };

export type ModulePassportSnapshot = { state: ModulePassportState, readings: Array<PassportReading>, 
/**
 * Every assembly JLR's own catalogue carries for each module of the run
 * (`ADR-0033`), as the catalogue writes it: how many there are, and
 * which of them came after the one a module carries. Knowledge, never a
 * verdict.
 */
assemblies?: Record<string, Array<string>>, 
/**
 * Reads planned, attempted and answered.
 */
planned: number, asked: number, answered: number, 
/**
 * Modules asked.
 */
modules: number, 
/**
 * The modules that kept silent, to the check or to their first request
 * here, and were not asked for the rest (2026-12-26).
 */
silent?: Array<string>, 
/**
 * `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

export type BatteryReadState = "IDLE" | "RUNNING" | "FINISHED";

export type BatteryReadRequest = { context: VehicleContextInput, 
/**
 * The modules to ask; `None` asks every module the survey reaches.
 */
ecuFamilies: Array<string> | null, };

/**
 * One battery parameter as one module answered it, or its silence.
 */
export type BatteryReading = { ecuFamily: string, identifier: string, 
/**
 * SDD's own name for the parameter, in English: the row's identity.
 */
parameter: string, 
/**
 * The same name in SDD's other languages, by SDD's code (`ADR-0034`,
 * amended 2026-10-03); empty where the loaded data has none.
 */
parameterTexts?: Record<string, string>, 
/**
 * What the parameter is for: `CHARGE`, `VOLTAGE`, `CURRENT`,
 * `TEMPERATURE`, `DRAIN`, `HEALTH`, `HISTORY`, `CONFIGURATION`,
 * `HYBRID` (`ADR-0030`).
 */
role: string, 
/**
 * Whether the reading belongs on the card's face.
 */
headline: boolean, state: ModuleReadState, 
/**
 * The decoded value where the loaded data describes the bytes, the
 * bytes themselves where it does not.
 */
value: string | null, 
/**
 * The name the data give the range the value falls in, where they name
 * one: a battery type, a relay's state (ADR-0034). The value stays the
 * number it is.
 */
named?: string | null, 
/**
 * The unit the data states, never one inferred from a name.
 */
unit: string | null, routeId: string, routeValidation: string, rawResponseHex: string | null, 
/**
 * The module's refusal: an answer, not a failure of the application.
 */
negativeResponse: string | null, 
/**
 * What the decoder says about a value it shows as bytes.
 */
note: string | null, 
/**
 * Why the module said nothing.
 */
reason: string | null, };

/**
 * What became of one ask for the voltage at the connector (ADR-0030,
 * amended 2026-11-15).
 */
export type AdapterVoltageState = "NO_ADAPTER" | "BUSY" | "MEASURED" | "OFF_SCALE" | "NO_BATTERY" | "REFUSED" | "UNSUPPORTED" | "FAILED";

/**
 * The battery voltage at the connector, as the adapter measures it
 * (ADR-0030, amended 2026-11-15): the answer to one `cGetValue`, value id
 * 3, asked between operations.
 */
export type AdapterVoltageSnapshot = { state: AdapterVoltageState, millivolts: number | null, 
/**
 * The firmware's status word, `0x00000000` for a value.
 */
status: string | null, 
/**
 * Its name from the library's table, where the table has one.
 */
statusName: string | null, 
/**
 * The firmware's words, or why the ask failed.
 */
message: string | null, 
/**
 * The word at body +8 of the answer, recorded because its meaning is
 * unknown.
 */
word: string | null, readUnixMs: number, 
/**
 * The bench answered, not an adapter on a car.
 */
synthetic: boolean, 
/**
 * The link to the car the core holds once this reading is taken (the
 * re-audit of 2026-12-22, finding 12): a read made over another is no
 * ground for a clear or a routine, and the window says so. 0 where the
 * adapter was not asked.
 */
link: number, };

/**
 * How the ignition stands, by a module's own word.
 */
export type IgnitionPosition = "OFF" | "ACCESSORY" | "ON" | "RUNNING";

export type IgnitionState = "NOT_ASKED" | "TOLD" | "NOT_TOLD" | "BUSY";

/**
 * What the car says of its own ignition (`ADR-0063`): one read of one
 * module, between operations.
 */
export type IgnitionSnapshot = { state: IgnitionState, position: IgnitionPosition | null, 
/**
 * The module that told it.
 */
ecuFamily: string | null, readUnixMs: number, 
/**
 * The bench answered, not a car.
 */
synthetic: boolean, 
/**
 * The link to the car it was asked over.
 */
link: number, };

export type BatteryReadSnapshot = { state: BatteryReadState, readings: Array<BatteryReading>, 
/**
 * Reads planned, attempted and answered.
 */
planned: number, asked: number, answered: number, 
/**
 * Modules the run covers.
 */
modules: number, 
/**
 * `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
 */
routeValidation: string, 
/**
 * When the run began, so a reading taken minutes ago is not mistaken
 * for a fresh one. Milliseconds since the epoch.
 */
readUnixMs: number | null, 
/**
 * The upper edge of SDD's own *low* voltage band, in millivolts, from
 * its battery monitor's configuration (`ADR-0030`, amendment of
 * 2026-09-19). Carried here so that the interface can say a reading
 * is low in SDD's terms without holding a number of its own. Zero
 * means no band is known and nothing is said.
 */
sddLowVoltageMaxMv: number, 
/**
 * Whether the car has the sensor its battery monitor measures with, as
 * its own configuration says (`ADR-0030`, amended 2026-12-26). On a car
 * without it the module may answer all the same: such a reading carries
 * its bytes, a note and no value. Absent while the configuration has
 * not been read, and where it does not say.
 */
sensor?: boolean | null, 
/**
 * Modules asked for but not planned, each with the resolver's reason.
 */
refused: Array<ModuleRefusal>, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * A module the run could not plan, with the reason as the resolver gave it.
 */
export type ModuleRefusal = { ecuFamily: string, reason: string, };

export type CcfReadState = "IDLE" | "RUNNING" | "FINISHED";

export type CcfReadRequest = { context: VehicleContextInput, };

/**
 * One parameter of the configuration as one module holds it.
 */
export type CcfReading = { 
/**
 * The module the value was read from.
 */
ecuFamily: string, 
/**
 * `sync` for the keeper of the master copy, `copy` otherwise.
 */
role: string, block: string, 
/**
 * SDD's name for the parameter: the row's identity.
 */
parameter: string, group: string, 
/**
 * SDD's texts, English and Russian; empty when SDD has none.
 */
groupTitleEn: string, groupTitleRu: string, titleEn: string, titleRu: string, 
/**
 * `ENUM`, `BOOL`, `BIN`, `ASCII`, `BCD`, `UNDEF`.
 */
kind: string, 
/**
 * Whether SDD's editor shows this row.
 */
display: boolean, scope: string, valueEn: string | null, valueRu: string | null, optionName: string | null, optionCode: string | null, 
/**
 * Every value SDD lists for a parameter its editor shows, in its order
 * and its words; empty for the rest.
 */
options?: Array<CcfOptionText>, raw: number | null, hex: string | null, note: string | null, };

/**
 * One value a parameter of the configuration can hold, as SDD names it.
 */
export type CcfOptionText = { name: string, textEn: string, textRu: string, };

/**
 * A parameter a copy holds differently from the master: two readings side
 * by side, and nothing said about which is right.
 */
export type CcfDifference = { block: string, parameter: string, masterModule: string, masterValue: string | null, copyModule: string, copyValue: string | null, };

/**
 * One block read from one module, answered or not.
 */
export type CcfBlockRead = { ecuFamily: string, role: string, identifier: string, blocks: Array<string>, state: ModuleReadState, bytes: number | null, routeValidation: string, rawResponseHex: string | null, negativeResponse: string | null, reason: string | null, };

/**
 * Whether the car's configuration says an optional module is fitted
 * (ADR-0046), in SDD's own words: a qualifier the configuration sets, read
 * against the qualifier SDD fits the module on, selects its definitions by
 * or offers its configure-module procedures under.
 */
export type ConfigurationPresenceVerdict = "NOT_FITTED" | "FITTED" | "UNDETERMINED";

/**
 * Which of SDD's statements decided.
 */
export type ConfigurationPresenceStatement = "MODULE_FITMENT" | "MODULE_DEFINITION" | "CONFIGURATION_MENU";

/**
 * A row of the configuration that decided, as the car holds it.
 */
export type ConfigurationPresenceCause = { 
/**
 * SDD's name for the parameter, the readings' row identity.
 */
parameter: string, 
/**
 * SDD's name for the option the car holds.
 */
option: string, 
/**
 * The qualifier the option sets, and its value.
 */
qualifier: string, value: string, };

/**
 * One optional module of the car, as its configuration speaks of it.
 */
export type ConfigurationPresence = { ecuFamily: string, verdict: ConfigurationPresenceVerdict, statement?: ConfigurationPresenceStatement | null, causes: Array<ConfigurationPresenceCause>, };

/**
 * The routines of one module as the configuration read out of the car
 * settles them (`ADR-0036`, amendment of 2026-12-19, the second): the rows
 * that take the place of the survey's for that module.
 */
export type ConfiguredModuleRoutines = { ecuFamily: string, selfTests: Array<SelfTestSummary>, acceptedOperations: Array<AcceptedOperationSummary>, };

/**
 * What the car's configuration changed in the survey of the car, once it
 * was read: SDD offers a procedure by the configuration, and a survey made
 * before the read could only say that it waits for it.
 */
export type ConfiguredRoutines = { 
/**
 * The description the survey was made for. The rows are of that survey
 * and of no other: a car described otherwise since is surveyed anew,
 * with the configuration already in it.
 */
context: VehicleContextInput, 
/**
 * The modules whose rows the configuration changed.
 */
modules: Array<ConfiguredModuleRoutines>, };

export type CcfReadSnapshot = { state: CcfReadState, 
/**
 * `did` when the car's configuration is read block by block; `vdf` when
 * one answer holds all of it behind a list of its blocks; absent when the data
 * says nothing.
 */
scheme: string | null, 
/**
 * The module keeping the master copy, when the data names one.
 */
masterModule: string | null, reads: Array<CcfBlockRead>, 
/**
 * The master's configuration, every parameter of every block read.
 */
readings: Array<CcfReading>, 
/**
 * Where a copy differs from the master.
 */
differences: Array<CcfDifference>, 
/**
 * Every optional module of the car the configuration speaks of, as the
 * master's configuration decides it (ADR-0046); empty before a read and
 * with a library from before SDD's statements were exported.
 */
presence?: Array<ConfigurationPresence>, 
/**
 * The routines the configuration settled, once it was read: absent
 * before the read, and where no survey of the car was made.
 */
routines?: ConfiguredRoutines | null, planned: number, asked: number, answered: number, 
/**
 * Rows SDD's editor hides, counted so the switch can say how many.
 */
hidden: number, routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

export type MileageSurveyRequest = { context: VehicleContextInput, };

/**
 * One module's answer, or its silence.
 */
export type MileageReading = { ecuFamily: string, identifier: string, 
/**
 * SDD's own name for the parameter.
 */
parameter: string, 
/**
 * The same name in SDD's other languages, by SDD's code (`ADR-0034`,
 * amended 2026-10-03); empty where the loaded data has none.
 */
parameterTexts?: Record<string, string>, kind: MileageKind, state: ModuleReadState, value: string | null, unit: string | null, number: number | null, raw: number | null, 
/**
 * How far this reading is from the highest running total found on the
 * car. Arithmetic over two numbers this product read itself — never a
 * verdict about anyone.
 */
difference: number | null, routeId: string, routeValidation: string, rawResponseHex: string | null, 
/**
 * The module's refusal: an answer, not a failure of the application.
 */
negativeResponse: string | null, 
/**
 * What the decoder says about a value it could not scale.
 */
note: string | null, 
/**
 * Why the module said nothing.
 */
reason: string | null, };

export type MileageSurveySnapshot = { state: MileageSurveyState, readings: Array<MileageReading>, 
/**
 * Reads planned, attempted and answered.
 */
planned: number, asked: number, answered: number, 
/**
 * The highest running total found, the module that holds it, and the
 * unit the catalogue gives it.
 */
highest: number | null, highestModule: string | null, unit: string | null, 
/**
 * `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
 */
routeValidation: string, 
/**
 * Modules whose data name a mileage and that the survey could not
 * plan, each once, with the resolver's reason: what is not read yet is
 * said, not left out.
 */
refused?: Array<ModuleRefusal>, error: DiagnosticError | null, reportAvailable: boolean, };

export type FaultRecordsState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * What each module keeps with its fault codes (`ADR-0052`): when a code was
 * set, first and last, under which conditions, and how often.
 */
export type FaultRecordsRequest = { context: VehicleContextInput, 
/**
 * The modules whose codes are asked about, in the window's order. One
 * whose codes were not read on this connection is left out: what is not
 * known to be set has nothing to be asked about.
 */
ecuFamilies: Array<string>, };

/**
 * One moment a module wrote down with a code.
 */
export type FaultMoment = { 
/**
 * The car's distance then, and how many kilometres ago that was by the
 * module's own count.
 */
kilometres: number | null, kilometresAgo: number | null, 
/**
 * When it was, by the module's clock: only where the clock's pace was
 * measured on this car, for SDD's data gives it more than one.
 */
atUnixMs: number | null, 
/**
 * The other readings of that moment: the supply voltage, temperatures,
 * whatever the module's maker chose.
 */
readings: Array<DecodedParameterSummary>, };

/**
 * The counters a module keeps of one code, in its operation cycles.
 */
export type FaultCounters = { cyclesSinceLast: number | null, 
/**
 * Those of them in which the module tested for the fault and found none.
 */
passedSinceLast: number | null, cyclesSinceFirst: number | null, occurrences: number | null, 
/**
 * The state of the module's own test now: above nothing it is failing, at
 * 127 it has failed; below nothing it passes; at nothing it has not run.
 */
testNow: number | null, };

/**
 * What a module keeps with one code.
 */
export type FaultRecords = { ecuFamily: string, code: string, failureType: string, first: FaultMoment | null, last: FaultMoment | null, counters: FaultCounters | null, 
/**
 * The codes that came together, by the distance of their first time:
 * SDD's rule, no more than a kilometre from one to the next. The events
 * are numbered in the order of the distance; a code without one has none.
 */
event: number | null, };

export type FaultRecordsSnapshot = { state: FaultRecordsState, 
/**
 * Every code of this car asked about so far, those of this run last; one
 * whose module keeps nothing of it has neither moment nor counters.
 */
codes: Array<FaultRecords>, 
/**
 * Requests planned, made and answered.
 */
planned: number, asked: number, answered: number, 
/**
 * `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * Whether SDD has the check for this car, or what has to be said first.
 */
export type StopStartOffer = "READY" | "NO_CHECK" | "NOT_IN_DATA" | "ENGINE_NOT_STATED" | "GEARBOX_NOT_STATED";

export type StopStartRequest = { context: VehicleContextInput, 
/**
 * The car's own number: SDD's table goes by its year, and the number may
 * say the gearbox.
 */
vin: string | null, 
/**
 * Whether the gearbox is an automatic one, as the person named it: only
 * where nothing the car says of itself does.
 */
automatic: boolean | null, };

export type StopStartState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * The steps of the check, one after another.
 */
export type StopStartStage = "STANDING" | "DRIVING" | "STOPPING" | "RESTARTING";

/**
 * How the check ended.
 */
export type StopStartVerdict = "WORKS" | "NOT_STOPPED" | "NOT_STARTED" | "IGNITION_OFF" | "NO_ANSWER" | "ENDED";

export type StopStartMark = "WAITING" | "GOOD" | "BAD" | "SILENT";

/**
 * What a condition asks for at this step.
 */
export type StopStartNeed = "WITHIN" | "ABOVE" | "NOUGHT";

/**
 * A number the car must have, as last read.
 */
export type StopStartReading = { id: string, name: ProcedureWording, value: number | null, unit: string, min: number, max: number, need: StopStartNeed, mark: StopStartMark, };

/**
 * A switch of the driver's or a system of the car, and what it says.
 */
export type StopStartLine = { id: string, 
/**
 * The driver can put it right from the seat.
 */
byDriver: boolean, name: ProcedureWording, 
/**
 * Each thing it says: one, where nothing is in the way.
 */
says: Array<ProcedureWording>, mark: StopStartMark, };

/**
 * The page of the application an advice leads to.
 */
export type StopStartPage = "BATTERY" | "FAULTS" | "CONFIGURATION";

/**
 * What is in the way, and what a person can do about it.
 */
export type StopStartHindrance = { 
/**
 * The conditions and the lines it is about: more than one where the
 * same is to be done for them.
 */
names: Array<ProcedureWording>, 
/**
 * What the car's own reasons are called, where it named them.
 */
reasons: Array<ProcedureWording>, says: ProcedureWording | null, steps: Array<ProcedureWording>, page: StopStartPage | null, };

export type StopStartSnapshot = { state: StopStartState, stage: StopStartStage, verdict: StopStartVerdict | null, 
/**
 * An automatic gearbox: the engine stops with the brake pressed, and
 * starts when it is released. A manual one: in neutral with the clutch
 * released, and when it is pressed.
 */
automatic: boolean, readings: Array<StopStartReading>, lines: Array<StopStartLine>, 
/**
 * What is in the way now; once the check is over, what was.
 */
hindrances: Array<StopStartHindrance>, 
/**
 * How many crosses there are while the car stands before the drive; none
 * said until everything was asked once.
 */
inTheWay: number | null, 
/**
 * The speed to pass and the highest reached, in km/h.
 */
speedNeeded: number, topSpeed: number | null, 
/**
 * How long the engine is given to stop once the car stands, and how long
 * the car has stood.
 */
standLimitMs: number, stoodMs: number | null, 
/**
 * How soon the engine stopped, and how long it has rested.
 */
stoppedAfterMs: number | null, restedMs: number | null, 
/**
 * `SOURCE_BACKED` or the route's own state; `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * The check of a session kept on this computer: how it ended, and what was
 * in the way.
 */
export type KeptStopStart = { verdict: StopStartVerdict, hindrances: Array<StopStartHindrance>, };

/**
 * Whether SDD has the check for the engine of this car, or the engine can be
 * asked itself which cylinders it counts.
 */
export type MisfireOffer = "READY" | "NO_CHECK" | "NOT_IN_DATA" | "ENGINE_NOT_STATED";

export type MisfireState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * How the check ended.
 */
export type MisfireVerdict = "ENDED" | "NO_ANSWER" | "NOT_COUNTED";

export type CylinderMark = "WAITING" | "SILENT" | "GOOD" | "BAD";

export type CylinderReading = { number: number, mark: CylinderMark, 
/**
 * How often it has not fired since the engine was started - since the
 * last start, where the engine is at rest - and how often on average
 * over the last ten drives.
 */
count: number | null, average: number | null, 
/**
 * How many of them came while the check went on.
 */
grown: number, };

export type MisfireSnapshot = { state: MisfireState, verdict: MisfireVerdict | null, 
/**
 * The cylinders in the order of their numbers. None until the engine has
 * said which it counts, where SDD's list has none of it.
 */
cylinders: Array<CylinderReading>, 
/**
 * Their numbers as they stand seen from above, the front of the car at
 * the bottom; empty where that is not known.
 */
rows: Array<Array<number>>, 
/**
 * In rpm, °C, km/h and per cent.
 */
engineSpeed: number | null, coolant: number | null, roadSpeed: number | null, load: number | null, 
/**
 * Whether the module has finished its own watch for misfires: before
 * that a nought is no word yet. None where it has not said.
 */
watchComplete: boolean | null, 
/**
 * Its module hears the check and does not tell for now, the conditions not
 * being right: an ignition not fully on, most likely. It is asked on.
 */
refusesForNow: boolean, 
/**
 * `SOURCE_BACKED`: the standard's own request; `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * The check of a session kept on this computer: what each cylinder had.
 */
export type KeptMisfire = { cylinders: Array<CylinderReading>, };

export type GearboxRequest = { context: VehicleContextInput, 
/**
 * The car's own number: the module is to have the same.
 */
vin: string | null, };

/**
 * Whether SDD has the check for this car.
 */
export type GearboxOffer = "READY" | "NO_CHECK" | "NOT_IN_DATA" | "ENGINE_NOT_STATED" | "NO_ANSWER";

export type GearboxState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * How the check ended.
 */
export type GearboxVerdict = "DONE" | "ENDED" | "NO_ANSWER";

/**
 * What the numbers say, the first of these that is so (SDD's own order).
 */
export type GearboxFinding = "ANOTHER_CAR" | "LEARNING" | "OUTSIDE" | "GOOD" | "NOT_TOLD";

export type GearboxMark = "WAITING" | "SILENT" | "LEARNING" | "GOOD" | "BAD" | "NOT_JUDGED";

/**
 * How long a clutch is filled, or how hard.
 */
export type GearboxMeasured = "TIME" | "PRESSURE";

export type GearboxValue = { mark: GearboxMark, 
/**
 * How far the module has corrected it, and how many times it has.
 */
value: number | null, learned: number | null, };

export type GearboxShift = { from: number, 
/**
 * None where it is as the car is braked to rest.
 */
to: number | null, };

/**
 * One clutch, by its letter.
 */
export type GearboxClutch = { name: string, mark: GearboxMark, 
/**
 * None where the module keeps no time.
 */
time: GearboxValue | null, pressure: GearboxValue, 
/**
 * The shift it takes hold on, where SDD says it.
 */
engages: GearboxShift | null, };

/**
 * An older gearbox is checked for one thing, the wear of the bush the oil
 * goes to this clutch by: from this pressure on, and not under it, it is worn.
 */
export type GearboxWear = { clutch: string, from: number, };

/**
 * What a correction is shown against.
 */
export type GearboxScale = { unit: string, from: number, to: number, 
/**
 * The limits; none where SDD sets none.
 */
min: number | null, max: number | null, };

/**
 * A clutch at its limit, or nearest to it.
 */
export type GearboxPoint = { clutch: string, measure: GearboxMeasured, value: number, limit: number, };

/**
 * A number of this moment, on a page of any check. Where it is to be within
 * `min` and `max` for the check to go on, `fits` says whether it is.
 */
export type CheckReading = { value: number | null, min: number | null, max: number | null, fits: boolean | null, };

export type GearboxMoment = { 
/**
 * `P`, `R`, `N`, `D`, or the gear's number.
 */
gear: string | null, gearFits: boolean | null, 
/**
 * In rpm, °C and Nm.
 */
revs: CheckReading, oil: CheckReading, torque: CheckReading, };

/**
 * How the clutches are taught on the road.
 */
export type GearboxWay = "HOLD" | "HOLD_AND_LEAVE" | "UP_AND_DOWN";

export type GearboxHint = "START_THE_ENGINE" | "WARM_THE_OIL" | "LET_IT_COOL" | "MOVE_THE_LEVER" | "TAKE_THE_GEAR" | "LEAVE_THE_GEAR" | "GO_UP" | "LET_IT_ROLL" | "BRAKE" | "START_AGAIN" | "MORE_REVS" | "FEWER_REVS" | "MORE_GAS" | "LESS_GAS" | "TRY_ANOTHER" | "GOES_WELL";

/**
 * What the driver is to do at this very moment, the first thing that is
 * wrong; `GOES_WELL` where nothing is.
 * What a round of the drive by the shifts ends with, before the next begins.
 */
export type GearboxEnd = "GOES_ON" | "AT_REST" | "BRAKE_HELD";

/**
 * The drive that teaches: which clutches, and how.
 */
export type GearboxLesson = { measure: GearboxMeasured, clutches: Array<string>, way: GearboxWay, 
/**
 * The gear that is held, or the highest the drive goes up to.
 */
gear: number, 
/**
 * The gear it comes down to with no brake.
 */
downTo: number | null, ends: GearboxEnd, 
/**
 * The gear it was slow to learn in, where another teaches it instead.
 */
slowIn: number | null, 
/**
 * About how fast the car goes, in km/h.
 */
speedFrom: number | null, speedTo: number | null, hint: GearboxHint, };

/**
 * Whether the module holds this car's number.
 */
export type ModuleCarNumber = "WAITING" | "SAME" | "ANOTHER" | "UNTOLD" | "NOT_COMPARED";

export type GearboxSnapshot = { state: GearboxState, verdict: GearboxVerdict | null, finding: GearboxFinding | null, clutches: Array<GearboxClutch>, 
/**
 * So many times a clutch must have learned.
 */
learnedFrom: number, time: GearboxScale | null, pressure: GearboxScale | null, 
/**
 * Of an older gearbox, which is checked for wear and for nothing else.
 */
wear: GearboxWear | null, moment: GearboxMoment, 
/**
 * None where nothing has to be taught.
 */
lesson: GearboxLesson | null, 
/**
 * Of clutches that are all within the limits, the one nearest to them.
 */
nearest: GearboxPoint | null, outside: Array<GearboxPoint>, carNumber: ModuleCarNumber, 
/**
 * How many fault codes the module holds; none where it has not said.
 */
codes: number | null, 
/**
 * Those of them this wear brings, of a gearbox that is checked for it.
 */
wearCodes: Array<string>, 
/**
 * A clutch was taught while the check went on, and this gearbox wants the
 * lever moved to and fro once more after it.
 */
leverAfter: boolean, 
/**
 * `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * The check of a session kept on this computer: what it found, and the
 * numbers it goes by, for one who is to judge of the gearbox.
 */
export type KeptGearbox = { finding: GearboxFinding, clutches: Array<GearboxClutch>, outside: Array<GearboxPoint>, 
/**
 * Of an older gearbox, which is checked for wear and for nothing else.
 */
wear: GearboxWear | null, };

export type GearsState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * How the check ended.
 */
export type GearsVerdict = "DONE" | "ENDED" | "NO_ANSWER";

/**
 * What it says of the gearbox.
 */
export type GearsFinding = "GOOD" | "FAILS" | "UNFINISHED" | "NOT_TOLD";

/**
 * How a gear has done so far.
 */
export type GearsMark = "WAITING" | "HOLDING" | "HELD" | "FAILS";

/**
 * A place of the lever, or a gear.
 */
export type GearsPlace = { 
/**
 * `P`, `N`, `R`, or the gear's number.
 */
name: string, onTheRoad: boolean, mark: GearsMark, 
/**
 * The whole seconds it has stayed in without a break.
 */
seconds: number, 
/**
 * For so many seconds at the longest the module asked for it and another
 * stayed in; none where it engaged as a gear does.
 */
inVain: number | null, 
/**
 * What stayed in then, where that is a gear or a place.
 */
stayed: string | null, 
/**
 * The clutches that hold it closed, where that is known.
 */
clutches: Array<string>, };

/**
 * The numbers of this moment.
 */
export type GearsMoment = { 
/**
 * What is in, and what the module asks its clutches for.
 */
engaged: string | null, asked: string | null, 
/**
 * In rpm; whether it is right is told on the road alone.
 */
revs: CheckReading, 
/**
 * In °C.
 */
oil: CheckReading, 
/**
 * Whether the mode is on that the gears are driven through in.
 */
sport: boolean | null, };

/**
 * What the person is to do now, or why the seconds do not count.
 */
export type GearsHint = "START_THE_ENGINE" | "WARM_THE_OIL" | "LET_IT_COOL" | "SELECT" | "HOLD" | "DOES_NOT_ENGAGE" | "CHOOSE_SPORT" | "MORE_REVS" | "FEWER_REVS";

export type GearsNow = { hint: GearsHint, 
/**
 * The gear it is about, or the one that comes next.
 */
gear: string, onTheRoad: boolean, seconds: number | null, };

export type GearsSnapshot = { state: GearsState, verdict: GearsVerdict | null, 
/**
 * None while the check goes on.
 */
finding: GearsFinding | null, gears: Array<GearsPlace>, 
/**
 * Each is to stay in for so many seconds.
 */
heldFor: number, moment: GearsMoment, 
/**
 * None until everything has been read once, and at the end.
 */
now: GearsNow | null, 
/**
 * The fault codes the gearbox's module holds and those of the engine's;
 * none where it has not said.
 */
gearboxCodes: Array<string> | null, engineCodes: Array<string> | null, 
/**
 * `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * The check of a session kept on this computer.
 */
export type KeptGears = { finding: GearsFinding, gears: Array<GearsPlace>, };

/**
 * Whether SDD has the check for the engine of this car.
 */
export type FuelTrimOffer = "READY" | "NO_CHECK" | "NOT_IN_DATA" | "ENGINE_NOT_STATED";

export type FuelTrimState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * How the check ended.
 */
export type FuelTrimVerdict = "DONE" | "ENDED" | "NO_ANSWER";

/**
 * What the numbers say, the first of these that is so.
 */
export type FuelTrimFinding = "LEAN" | "RICH" | "LEAN_AND_RICH" | "LEARNING" | "ROWS_APART" | "AFTER_CATALYST" | "GOOD" | "NOT_TOLD";

export type FuelTrimMark = "WAITING" | "SILENT" | "NOT_LEARNED" | "LEARNING" | "GOOD" | "ATTENTION" | "BAD";

/**
 * What is done to the fuel under one load, or at one load and speed: in per
 * cent of it, added above nought and taken away below.
 */
export type FuelTrimValue = { mark: FuelTrimMark, 
/**
 * What the engine has learned to do every time.
 */
learned: number | null, 
/**
 * What it does beside that at this moment; none out of its memory.
 */
now: number | null, };

/**
 * One row of cylinders.
 */
export type FuelTrimRow = { 
/**
 * Their numbers; none where the data do not say which they are.
 */
cylinders: Array<number>, 
/**
 * By the load, the least first; those of one load by the speed, the
 * lowest first.
 */
values: Array<FuelTrimValue>, };

/**
 * From how many revs to how many one of the speeds is: the first may have no
 * beginning, and the last has no end.
 */
export type FuelTrimSpeeds = { from: number | null, to: number | null, };

/**
 * What a learned number is held against.
 */
export type FuelTrimLimits = { min: number, max: number, 
/**
 * As far from nought as this it is to be mended; none where anything
 * beyond the usual is.
 */
repair: number | null, };

/**
 * Where a mixture is off.
 */
export type FuelTrimPlace = "IDLE" | "LOAD" | "EVERYWHERE" | "PART";

/**
 * A mixture that is off: how, where, and how far.
 */
export type FuelTrimOff = { 
/**
 * `ATTENTION` or `BAD`.
 */
mark: FuelTrimMark, 
/**
 * The rows of cylinders, counted from one.
 */
rows: Array<number>, place: FuelTrimPlace, 
/**
 * At the other end of the engine's work it was measured and is as it
 * should be.
 */
isGoodElsewhere: boolean, 
/**
 * The number farthest beyond what is usual, and the limit on its side.
 */
value: number, limit: number, 
/**
 * It is what the engine does at this moment and not what it has learned.
 */
isOfNow: boolean, };

/**
 * A number that is one for the whole engine, with what is usual for it.
 */
export type FuelTrimFigure = { mark: FuelTrimMark, value: number | null, usual: number, 
/**
 * The row of cylinders it is of, counted from one; of two that are far
 * apart the one farther from nought.
 */
row: number | null, };

export type FuelTrimMoment = { 
/**
 * In rpm, °C and per cent of the tank.
 */
revs: CheckReading, coolant: CheckReading, fuel: CheckReading, 
/**
 * Whether the mixture is corrected by the oxygen sensors.
 */
inHand: boolean | null, };

/**
 * What the person is to do now, the first thing that is wrong; `HOLD` where
 * nothing is.
 */
export type FuelTrimHint = "START_THE_ENGINE" | "ADD_FUEL" | "WARM_UP" | "LET_IT_IDLE" | "MORE_REVS" | "FEWER_REVS" | "WAIT_FOR_THE_SENSORS" | "MEND_THE_SENSORS" | "HOLD";

/**
 * How far the measuring has got.
 */
export type FuelTrimLead = { hint: FuelTrimHint, 
/**
 * Which of the two it is: at idle, or at speed.
 */
atSpeed: boolean, secondsLeft: number, };

export type FuelTrimSnapshot = { state: FuelTrimState, verdict: FuelTrimVerdict | null, finding: FuelTrimFinding | null, 
/**
 * Out of the engine's memory. Otherwise it is measured while the engine
 * runs: at idle, and then at speed.
 */
isKept: boolean, 
/**
 * By how many loads it is parted; one where the engine runs.
 */
loads: number, 
/**
 * The speeds of each load; none where it is parted by the load alone.
 */
speeds: Array<FuelTrimSpeeds>, rows: Array<FuelTrimRow>, 
/**
 * The cylinders stand in one line: what is called a row is so many of
 * them.
 */
inLine: number | null, limits: FuelTrimLimits | null, 
/**
 * Whether the engine says how many times it has learned a number.
 */
counts: boolean, off: FuelTrimOff | null, 
/**
 * How far two rows are from each other where they are the farthest.
 */
apart: FuelTrimFigure | null, 
/**
 * The fine correction after the catalyst, the farthest from nought.
 */
after: FuelTrimFigure | null, 
/**
 * What may be wrong, the likeliest first.
 */
causes: Array<ProcedureWording>, moment: FuelTrimMoment, 
/**
 * None out of the memory, and once all is measured.
 */
lead: FuelTrimLead | null, 
/**
 * `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * The check of a session kept on this computer: what it found, and the
 * numbers it goes by.
 */
export type KeptFuelTrim = { verdict: FuelTrimVerdict, finding: FuelTrimFinding, 
/**
 * As the check itself has them.
 */
loads: number, speeds: Array<FuelTrimSpeeds>, rows: Array<FuelTrimRow>, off: FuelTrimOff | null, apart: FuelTrimFigure | null, after: FuelTrimFigure | null, };

export type TimingChainRequest = { context: VehicleContextInput, 
/**
 * The car's own number: it says the engine's capacity where SDD's menu
 * asks for it.
 */
vin: string | null, };

/**
 * Whether SDD has the check for the engine of this car.
 */
export type TimingChainOffer = "READY" | "NO_CHECK" | "NOT_IN_DATA" | "ENGINE_NOT_STATED";

export type TimingChainState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * How the check ended.
 */
export type TimingChainVerdict = "DONE" | "ENDED" | "NO_ANSWER";

/**
 * What the check found.
 */
export type TimingChainFinding = "GOOD" | "STRETCHED" | "VALVES" | "SET_WRONG" | "NOT_BELIEVABLE" | "UNKNOWN_SOFTWARE" | "NOT_TOLD";

/**
 * What the check waits for, the first thing that is not so; `HOLD` where
 * nothing is missing.
 */
export type TimingChainHint = "START_THE_ENGINE" | "WARM_UP" | "HOLD";

export type TimingChainMoment = { 
/**
 * In rpm and °C.
 */
revs: CheckReading, coolant: CheckReading, };

export type TimingChainSnapshot = { state: TimingChainState, verdict: TimingChainVerdict | null, finding: TimingChainFinding | null, 
/**
 * How far the chain has stretched and how far the camshaft stands from
 * where it was set, in degrees: the limits at once, the number once it was
 * read.
 */
stretch: CheckReading, shift: CheckReading, 
/**
 * What the module calls its software, as it was last asked.
 */
software: string | null, 
/**
 * Whether SDD knows where that software keeps the angles; nothing until
 * the module has named it.
 */
isKnown: boolean | null, moment: TimingChainMoment, 
/**
 * None once the check is over.
 */
hint: TimingChainHint | null, 
/**
 * `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * The check of a session kept on this computer: what it found, and the two
 * angles in degrees.
 */
export type KeptTimingChain = { verdict: TimingChainVerdict, finding: TimingChainFinding | null, stretch: number | null, shift: number | null, };

export type AdBlueRequest = { context: VehicleContextInput, 
/**
 * The car's own number: it says the year where SDD's menu asks for one.
 */
vin: string | null, };

/**
 * Whether SDD has the check of the level for this car.
 */
export type AdBlueOffer = "READY" | "NO_CHECK" | "NOT_FITTED" | "NOT_IN_DATA" | "ENGINE_NOT_STATED";

export type AdBlueState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * How the check, or the drive after it, ended.
 */
export type AdBlueVerdict = "DONE" | "ENDED" | "NO_ANSWER";

/**
 * What the answers say, the first of these that is so; the last three are of
 * a drive.
 */
export type AdBlueFinding = "NOT_FITTED" | "NOT_TOLD" | "SENSOR_OPEN" | "UNSEEN" | "TOO_FULL" | "ADD_FIRST" | "FAULTS" | "DRIVE_NEEDED" | "MAY_ADD" | "ENOUGH" | "CATALYST_GOOD" | "CAUSE_REMAINS" | "NOT_FINISHED";

export type AdBlueLevel = { 
/**
 * None where the sensor sees no level.
 */
litres: number | null, 
/**
 * What the tank holds full.
 */
full: number, 
/**
 * Some of these cars have a larger tank, and which this one has only its
 * configuration says.
 */
orFull: number | null, 
/**
 * What may be added, cut down to a tenth; below nought what is over.
 */
room: number | null, 
/**
 * For so many seconds more the sensor has to come to rest.
 */
settlesIn: number, 
/**
 * It was measured before the drive.
 */
isFromBefore: boolean, };

export type AdBlueSays = "WARNING" | "LOW" | "FAULT";

/**
 * A fault code that is about the fluid or its catalyst.
 */
export type AdBlueFault = { 
/**
 * As it is written: `P2BAF`.
 */
code: string, says: AdBlueSays, 
/**
 * Its test fails, or failed the last time it ran; otherwise the module
 * only still keeps the code.
 */
inForce: boolean, };

/**
 * What the engine says of its own trial of the catalyst since its codes were
 * last cleared.
 */
export type AdBlueCatalyst = "TRIED" | "NOT_TRIED" | "UNTOLD";

export type AdBlueMoment = { 
/**
 * In °C.
 */
fluid: CheckReading, 
/**
 * In °C, against what it is to be in the drive.
 */
catalyst: CheckReading, 
/**
 * The ammonia the catalyst holds, against what it is to hold when it is
 * as warm as it is now.
 */
ammonia: CheckReading, engineRuns: boolean | null, 
/**
 * The fluid is under its pressure.
 */
pressure: boolean | null, 
/**
 * The NOx sensors work.
 */
sensors: boolean | null, 
/**
 * The engine does nothing out of the ordinary.
 */
ordinary: boolean | null, 
/**
 * The catalyst is taking the ammonia in for its trial.
 */
storing: boolean | null, };

/**
 * What the driver is to do now, the first thing that is wrong.
 */
export type AdBlueHint = "READING" | "START_THE_ENGINE" | "UNTOLD" | "LET_IT_FINISH" | "WARM_UP" | "PRESSURE_LOST" | "MORE_GAS" | "LESS_GAS" | "WAIT_FOR_THE_PRESSURE" | "WAIT_FOR_THE_SENSORS" | "HOLD" | "HOLD_ON" | "SEE_THE_WARNING";

/**
 * A part of the map where both are right: from one temperature to another,
 * and between how much ammonia.
 */
export type AdBlueZone = { from: number, to: number, min: number, max: number, };

export type AdBluePoint = { catalyst: number, ammonia: number, };

/**
 * The drive.
 */
export type AdBlueRoad = { seconds: number, 
/**
 * Both were right for so long, of the minutes that takes.
 */
rightSeconds: number, minutes: number, 
/**
 * Since so long the ammonia is being taken in.
 */
storingSeconds: number | null, hint: AdBlueHint, 
/**
 * The engine says itself when it has tried the catalyst. Where it does
 * not, the warning on the instruments does, by going out.
 */
tellsTheEnd: boolean, 
/**
 * Where the catalyst has been, thinned out.
 */
trail: Array<AdBluePoint>, };

export type AdBlueSnapshot = { state: AdBlueState, verdict: AdBlueVerdict | null, finding: AdBlueFinding | null, level: AdBlueLevel | null, 
/**
 * None until its codes are read.
 */
faults: Array<AdBlueFault> | null, catalyst: AdBlueCatalyst, moment: AdBlueMoment, zone: Array<AdBlueZone>, 
/**
 * Whether SDD has the drive for this car.
 */
hasDrive: boolean, 
/**
 * None before a drive.
 */
road: AdBlueRoad | null, 
/**
 * `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * The check of a session kept on this computer.
 */
export type KeptAdBlue = { finding: AdBlueFinding, level: AdBlueLevel | null, faults: Array<AdBlueFault> | null, 
/**
 * The seconds the drive took, where there was one.
 */
drove: number | null, };

export type CrashRecordRequest = { context: VehicleContextInput, 
/**
 * The car's own number: the module is this car's if it holds the same, and
 * the number says on which side the driver sits.
 */
vin: string | null, };

/**
 * Whether the airbags' module of this car keeps such a record.
 */
export type CrashRecordOffer = "READY" | "NO_CHECK" | "NOT_KEPT" | "NOT_IN_DATA";

export type CrashRecordState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * What has come of asking for one of the records.
 */
export type CrashRecordRead = "WAITING" | "NOTHING" | "READ" | "NOT_UNDERSTOOD" | "REFUSED" | "NO_ANSWER";

/**
 * What came of a hit.
 */
export type CrashOutcome = "AIRBAGS" | "OTHERS" | "NOTHING" | "UNTOLD";

/**
 * Where the hit came from, as the car stands.
 */
export type CrashFrom = "FRONT" | "FRONT_LEFT" | "LEFT" | "REAR_LEFT" | "REAR" | "REAR_RIGHT" | "RIGHT" | "FRONT_RIGHT";

/**
 * A side of the car, as its driver sits in it.
 */
export type CarSide = "LEFT" | "RIGHT";

/**
 * What was fired. The driver's is on the driver's side, whichever that is.
 */
export type CrashPart = "DRIVER_BELT" | "PASSENGER_BELT" | "REAR_LEFT_BELT" | "REAR_RIGHT_BELT" | "DRIVER_AIRBAG" | "PASSENGER_AIRBAG" | "DRIVER_KNEE_AIRBAG" | "LEFT_SIDE_AIRBAG" | "RIGHT_SIDE_AIRBAG" | "LEFT_CURTAIN" | "RIGHT_CURTAIN" | "STEERING_COLUMN" | "BONNET";

export type CrashSeat = "DRIVER" | "PASSENGER" | "REAR_LEFT" | "REAR_MIDDLE" | "REAR_RIGHT";

/**
 * One moment of the seconds before a hit.
 */
export type CrashMoment = { 
/**
 * So many seconds before it.
 */
before: number, 
/**
 * In km/h.
 */
speed: number | null, 
/**
 * How far the accelerator was pressed, in per cent.
 */
pedal: number | null, brake: boolean | null, };

export type CrashFired = { part: CrashPart, 
/**
 * In milliseconds from the beginning of the hit.
 */
after: number, };

export type CrashBelt = { seat: CrashSeat, 
/**
 * Whether it was fastened; none where the record does not say.
 */
isOn: boolean | null, };

/**
 * One hit as the module wrote it down.
 */
export type Crash = { 
/**
 * The module got to write down all of it.
 */
isComplete: boolean, outcome: CrashOutcome, 
/**
 * None where the record's own sensors do not confirm what its numbers say.
 */
from: CrashFrom | null, rolledOver: boolean, 
/**
 * By how much the hit changed the car's speed, in km/h, and in how many
 * milliseconds.
 */
change: number | null, within: number | null, 
/**
 * The last of them is the hit.
 */
moments: Array<CrashMoment>, 
/**
 * In the order of time; none where the record does not say what was fired.
 */
fired: Array<CrashFired> | null, belts: Array<CrashBelt>, 
/**
 * How many times the ignition has been switched on since.
 */
ignitions: number | null, 
/**
 * What the car had gone by then, in km.
 */
odometer: number | null, };

/**
 * What the airbags' module has told of its records.
 */
export type CrashRecords = { 
/**
 * What has come of each of them, as they were asked for.
 */
records: Array<CrashRecordRead>, 
/**
 * The newest first.
 */
crashes: Array<Crash>, 
/**
 * They are hits of one trip: the ignition was not switched on between them.
 */
oneTrip: boolean, carNumber: ModuleCarNumber, 
/**
 * How many fault codes the module holds; none until it has told them.
 */
faults: number | null, 
/**
 * Where the driver sits, by the car's number.
 */
driver: CarSide | null, };

export type CrashRecordSnapshot = { state: CrashRecordState, told: CrashRecords, 
/**
 * `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

export type AlarmMemoryRequest = { context: VehicleContextInput, 
/**
 * The car's own number: it says the year, by which some are asked another
 * way, and on which side the driver sits.
 */
vin: string | null, };

/**
 * Whether the body's module of this car keeps such a memory.
 */
export type AlarmMemoryOffer = "READY" | "NO_CHECK" | "NOT_KEPT" | "NOT_IN_DATA";

export type AlarmMemoryState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * What has come of asking for it.
 */
export type AlarmMemoryRead = "WAITING" | "READ" | "NOT_UNDERSTOOD" | "NOT_NOW" | "REFUSED" | "NO_ANSWER";

/**
 * What can set the alarm off. A door is one that stood open, a lock one that
 * was unlocked.
 */
export type AlarmCause = "DRIVER_DOOR" | "PASSENGER_DOOR" | "REAR_LEFT_DOOR" | "REAR_RIGHT_DOOR" | "DRIVER_LOCK" | "PASSENGER_LOCK" | "REAR_LEFT_LOCK" | "REAR_RIGHT_LOCK" | "REAR_DRIVER_LOCK" | "REAR_PASSENGER_LOCK" | "BONNET" | "TAILGATE" | "TAILGATE_GLASS" | "LOWER_TAILGATE" | "ROOF" | "CABIN" | "TILT" | "START" | "MODULE" | "PANIC";

/**
 * One time the alarm went off, as the module wrote it down.
 */
export type AlarmEvent = { 
/**
 * None where the module's number for it is not among those known.
 */
cause: AlarmCause | null, 
/**
 * That number.
 */
number: number, 
/**
 * `2026-12-21`, by the car's own clock. None where the module does not
 * keep the day, or what it keeps is no day.
 */
day: string | null, 
/**
 * `05:47:12`, by the same clock.
 */
time: string | null, 
/**
 * The clock has twelve hours, and the module does not say which half of
 * the day it was.
 */
halfDay: boolean, };

/**
 * What the body's module has told of them.
 */
export type AlarmMemory = { read: AlarmMemoryRead, 
/**
 * The newest first.
 */
events: Array<AlarmEvent>, 
/**
 * It remembers so many, and forgets the oldest for a new one.
 */
remembers: number, 
/**
 * It writes the day down beside the hour.
 */
hasDays: boolean, 
/**
 * How many fault codes the module holds; none until it has told them.
 */
faults: number | null, 
/**
 * Where the driver sits, by the car's number.
 */
driver: CarSide | null, };

/**
 * The switch behind a cause, where this car shows it live: whether it sees
 * the bonnet closed can be looked at.
 */
export type AlarmSwitch = { cause: AlarmCause, value: CodeLiveValue, };

export type AlarmMemorySnapshot = { state: AlarmMemoryState, told: AlarmMemory, switches: Array<AlarmSwitch>, 
/**
 * `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

export type TerrainModesRequest = { context: VehicleContextInput, 
/**
 * The car's own number: it says what some of SDD's menus ask of a car.
 */
vin: string | null, };

/**
 * Whether a module of this car counts them.
 */
export type TerrainModesOffer = "READY" | "NO_CHECK" | "NOT_KEPT" | "NOT_IN_DATA";

export type TerrainModesState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * What has come of asking for the distances: of all of them, for without one
 * the sum of the rest says nothing.
 */
export type TerrainModesRead = "WAITING" | "READ" | "NOT_UNDERSTOOD" | "NOT_NOW" | "REFUSED" | "NO_ANSWER";

export type TerrainMode = "STANDARD" | "GRASS_GRAVEL_SNOW" | "MUD_RUTS" | "SAND" | "ROCK_CRAWL" | "DYNAMIC";

/**
 * How far and how long the car was driven in one of them.
 */
export type TerrainModeDriven = { mode: TerrainMode, km: number, 
/**
 * None where the module has not said, or what it counts the time in
 * cannot be told from the car's own numbers.
 */
seconds: number | null, };

/**
 * What the module has told of them.
 */
export type TerrainModes = { read: TerrainModesRead, 
/**
 * The road first. A mode this car has not is not among them.
 */
modes: Array<TerrainModeDriven>, 
/**
 * How many fault codes the module holds; none until it has told them.
 */
faults: number | null, };

export type TerrainModesSnapshot = { state: TerrainModesState, told: TerrainModes, 
/**
 * `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

export type CarPastRequest = { context: VehicleContextInput, 
/**
 * The car's own number: each module is this car's if it holds the same.
 */
vin: string | null, };

export type CarPastState = "IDLE" | "RUNNING" | "FINISHED";

/**
 * What a number tells of the car's past, by SDD's own name for it.
 */
export type CarPastKind = "ERASED_KILOMETRES" | "ERASED_WARM_UPS" | "LAMP_KILOMETRES" | "CRASH" | "CRASHES" | "OIL_KILOMETRES" | "SERVICE_KILOMETRES" | "HOT_COOLANT" | "HOT_OIL" | "HOT_GEARBOX" | "FILTER_KILOMETRES";

/**
 * What has come of asking for one of the numbers.
 */
export type CarPastRead = "WAITING" | "TOLD" | "NOTHING" | "REFUSED" | "NO_ANSWER";

export type CarPastReading = { ecuFamily: string, kind: CarPastKind, read: CarPastRead, 
/**
 * Kilometres or a count.
 */
number: number | null, };

/**
 * Whose car a module says it is of.
 */
export type CarNumberReading = { ecuFamily: string, carNumber: ModuleCarNumber, 
/**
 * The number it holds, where that is another car's, or nobody can say
 * which of them is the car's own.
 */
other: string | null, };

/**
 * The tests the engine makes of itself since its codes were erased: one that
 * is not finished yet says that they were erased, or the battery taken off,
 * not long ago.
 */
export type EngineOwnTests = { done: number, left: number, };

export type CarPastSnapshot = { state: CarPastState, asked: number, planned: number, readings: Array<CarPastReading>, numbers: Array<CarNumberReading>, 
/**
 * Asked where no module has told how long ago the codes were erased.
 */
ownTests: EngineOwnTests | null, 
/**
 * `SOURCE_BACKED`, or `SYNTHETIC` on the bench.
 */
routeValidation: string, error: DiagnosticError | null, reportAvailable: boolean, };

/**
 * One code of a session kept on this computer: the block that held it, the
 * code worded as the loaded data words it, and whether the check's first
 * read of the block held it already.
 */
export type KeptCode = { ecuFamily: string, dtc: DtcSummary, 
/**
 * The first read did not hold it: the engine's start brought it, say.
 */
late: boolean, 
/**
 * What its module kept with it, where the session asked (`ADR-0052`).
 */
kept?: FaultRecords | null, };

/**
 * The car a kept session is of, as its file describes it.
 */
export type KeptCar = { 
/**
 * The number the car gave of itself, where it gave one.
 */
vin: string | null, 
/**
 * The year that number says.
 */
modelYear: number | null, 
/**
 * The car as it was described to be read: its year is its marker's first.
 */
vehicle: VehicleContextInput, };

/**
 * A session kept on this computer, as its file holds it (the history of
 * ProwlOne DX, `ADR-0049`): what the check found, and what was done after it.
 * Read from the file, never written back.
 */
export type KeptSession = { startedUnixMs: number, 
/**
 * Whose it is: in the history of one car its own, in that of every car
 * what the sessions are told apart by.
 */
car: KeptCar | null, 
/**
 * The blocks the check asked, in its order: those that answered, and
 * those that did not.
 */
answered: Array<string>, silent: Array<string>, 
/**
 * The blocks that answered without giving their codes: a refusal, or an
 * answer whose codes the file does not hold (2026-12-22). Their codes
 * are not known, which is neither some nor none.
 */
untold: Array<string>, 
/**
 * The car's blocks the check did not ask: those behind a gateway that
 * passes requests on only when told, and the rest.
 */
behindGateway: Array<string>, notRead: Array<string>, 
/**
 * The codes each block held by its last read before its codes were
 * cleared: what the car had to say by the end of the session.
 */
codes: Array<KeptCode>, 
/**
 * The blocks whose codes were cleared.
 */
cleared: Array<string>, 
/**
 * The blocks a clear went out to and that did not answer it: whether
 * they cleared is not known (2027-01-01).
 */
unansweredClears: Array<string>, 
/**
 * The cable's voltage when the check began, and with the engine
 * running where it ran.
 */
checkMillivolts: number | null, runningMillivolts: number | null, 
/**
 * Each block's running total as the session's last mileage survey
 * read it (`ADR-0024`).
 */
mileage: Array<MileageReading>, 
/**
 * The gateways whose blocks were read through them.
 */
gateways: Array<string>, 
/**
 * Whether live values were read.
 */
liveRead: boolean, 
/**
 * The last check of the stop-start system (`ADR-0055`).
 */
stopStart: KeptStopStart | null, 
/**
 * The last check for misfires by cylinder (`ADR-0056`).
 */
misfire: KeptMisfire | null, 
/**
 * The last check of what the gearbox has learned (`ADR-0057`).
 */
gearbox: KeptGearbox | null, 
/**
 * The last check of whether its gears engage and hold (`ADR-0057`).
 */
gears: KeptGears | null, 
/**
 * The last check of the mixture the engine burns (`ADR-0058`).
 */
fuelTrim: KeptFuelTrim | null, 
/**
 * The last check of the timing chain (`ADR-0067`).
 */
timingChain: KeptTimingChain | null, 
/**
 * The last check of the exhaust fluid, or the drive after it
 * (`ADR-0059`).
 */
adblue: KeptAdBlue | null, 
/**
 * What the airbags' module remembered of crashes, as it was last read
 * (`ADR-0060`).
 */
crashRecords: CrashRecords | null, 
/**
 * What set the alarm off, as it was last read (`ADR-0065`).
 */
alarmMemory: AlarmMemory | null, 
/**
 * How far it was driven in each of its modes for rough ground, as it was
 * last read (`ADR-0068`).
 */
terrainModes: TerrainModes | null, 
/**
 * The blocks read through their gateway whose part number was not told
 * from the gateway's: their codes may be the gateway's own (the re-audit
 * of 2026-12-22, finding 10).
 */
mayBeGateway: Array<string>, 
/**
 * The application and the version that read the car, as the file names
 * them; the version alone in a file from before 2.2.1.
 */
writtenBy: string | null, };

/**
 * The sessions kept on this computer, a car's or every car's, newest first,
 * the one under way left out: the window has it as it stands.
 */
export type SessionHistorySnapshot = { 
/**
 * Whether sessions are kept at all: the digital model's are not
 * (`ADR-0020`).
 */
kept: boolean, sessions: Array<KeptSession>, 
/**
 * Files in the folder that are no session of ours, left out.
 */
unreadable: number, };

/**
 * What a file holds that was opened as a session's (`ADR-0049`, 2027-01-01).
 */
export type SessionFileState = "OPENED" | "UNREADABLE" | "NOT_A_SESSION" | "DIGITAL_MODEL" | "NO_CAR";

/**
 * A session's file opened from where the person keeps it: carried here from
 * another computer, and not written to this one's history.
 */
export type SessionFileSnapshot = { state: SessionFileState, 
/**
 * The session, its codes in the words of its own car's data; none
 * unless it was opened.
 */
session: KeptSession | null, };
