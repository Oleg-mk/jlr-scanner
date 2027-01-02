//! The history on this computer (`ADR-0049`, amended 2026-12-21): the
//! sessions the application kept of a car, each as its file holds it - what
//! the check found and what was done after it - and since 2026-12-31 those of
//! every car. Since 2027-01-01 a session's file is opened from wherever a
//! person keeps it, too, and told the same way. Files are read, never written;
//! a file in the folder that is no session of ours is left out and counted.
//!
//! The rules are the prototype's, which the owner accepted for the page on
//! 2026-12-08 and 2026-12-15: a block's codes are those of its last read
//! before its codes were cleared - what the car had to say by the end of the
//! session - and a code the first read did not hold is marked late; the
//! voltage is the cable's when the check began, and where the engine ran,
//! with it running.

use crate::fault_record_service::number_the_events;
use crate::kline_read_service::KLINE_OPERATION_FAULT_MEMORY;
use crate::module_read_service::{
    bytes_of, dtc_summaries, DS2_FAULT_MEMORY_OPERATION, KWP_FAULT_CODES_OPERATION,
};
use crate::session_report_service::{autosave_folder, autosave_path};
use app_contracts::{
    AdBlueFinding, AlarmMemory, AlarmMemoryRead, CrashRecordRead, CrashRecords, CylinderMark,
    DtcSummary, FaultRecords, FuelTrimFinding, FuelTrimVerdict, GearboxFinding, GearsMark,
    KeptAdBlue, KeptCar, KeptCode, KeptFuelTrim, KeptGearbox, KeptGears, KeptMisfire, KeptSession,
    KeptStopStart, KeptTimingChain, MileageKind, MileageReading, SessionFileState,
    SessionHistorySnapshot, StopStartVerdict, TerrainModes, TerrainModesRead, VehicleContextInput,
};
use diagnostic_session::KnowledgeLibrary;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use uds_execution::decode_dtc_by_status_mask;

/// No battery shows this by itself: from here on the generator is charging.
const RUNNING_MV: u32 = 13_500;

/// A session's file as far as the history reads it; everything else in it
/// is passed over.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Bundle {
    application: Option<String>,
    application_version: Option<String>,
    session_mode: Option<String>,
    session_started_unix_ms: Option<u64>,
    survey: Option<Survey>,
    car_identifications: Vec<Identification>,
    module_reads: Vec<Read>,
    dtc_clears: Vec<Clear>,
    adapter_voltage_reads: Vec<Volts>,
    mileage_surveys: Vec<MileageRecord>,
    fault_records: Vec<FaultRecordsRecord>,
    sub_network_reads: Vec<GatewayRecord>,
    live_read_runs: Vec<serde::de::IgnoredAny>,
    stop_start_checks: Vec<serde_json::Value>,
    misfire_checks: Vec<serde_json::Value>,
    gearbox_checks: Vec<serde_json::Value>,
    gears_checks: Vec<serde_json::Value>,
    fuel_trim_checks: Vec<serde_json::Value>,
    timing_chain_checks: Vec<serde_json::Value>,
    adblue_checks: Vec<serde_json::Value>,
    crash_records: Vec<serde_json::Value>,
    alarm_memories: Vec<serde_json::Value>,
    terrain_modes: Vec<serde_json::Value>,
}

/// A reading of what the airbags' module remembers, as the session kept it.
#[derive(Deserialize)]
struct CrashReading {
    told: CrashRecords,
}

/// A reading of what set the alarm off, likewise.
#[derive(Deserialize)]
struct AlarmReading {
    told: AlarmMemory,
}

/// And one of the modes for rough ground.
#[derive(Deserialize)]
struct TerrainReading {
    told: TerrainModes,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Read {
    ecu_family: String,
    operation: String,
    request_payload: String,
    fault_codes: Option<Vec<DtcSummary>>,
    raw_diagnostic_response: Option<String>,
    timeout_or_error_category: Option<serde::de::IgnoredAny>,
    timestamp_unix_ms: u64,
    vehicle: Option<VehicleContextInput>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Identification {
    reads: Vec<Read>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Clear {
    ecu_family: String,
    state: String,
    timestamp_unix_ms: u64,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Volts {
    state: String,
    millivolts: Option<u32>,
    read_unix_ms: u64,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct MileageRecord {
    readings: Vec<serde_json::Value>,
}

/// One asking of what the modules keep with their codes (`ADR-0052`).
#[derive(Default, Deserialize)]
#[serde(default)]
struct FaultRecordsRecord {
    started_unix_ms: u64,
    codes: Vec<serde_json::Value>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct GatewayRecord {
    modules: Vec<GatewayModule>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct GatewayModule {
    gateway: String,
    ecu_family: String,
    outcome: String,
    negative_response: Option<String>,
    fault_codes: Vec<GatewayCode>,
    /// Whether the block's part number told it from its gateway's; a record
    /// that says neither is taken as one that did not (2026-12-22).
    told_apart: Option<bool>,
}

/// A code a reading behind a gateway brought, as its record keeps it.
#[derive(Default, Deserialize)]
#[serde(default)]
struct GatewayCode {
    code: String,
    failure_type: String,
    status: String,
    description: Option<String>,
}

impl GatewayCode {
    fn summary(&self) -> DtcSummary {
        DtcSummary {
            code: self.code.clone(),
            failure_type: self.failure_type.clone(),
            status: self.status.clone(),
            present: None,
            description: self.description.clone(),
            description_scope: None,
            failure_type_text: None,
            failure_type_texts: BTreeMap::new(),
            description_texts: BTreeMap::new(),
            description_data_texts: BTreeMap::new(),
            help: Vec::new(),
            help_texts: BTreeMap::new(),
            help_note: None,
            help_pending: false,
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Survey {
    /// The car the modules were listed for.
    context: Option<VehicleContextInput>,
    modules: Vec<SurveyModule>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct SurveyModule {
    ecu_family: String,
    gateway: Option<SurveyGateway>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct SurveyGateway {
    access_method: String,
    gateway_family: Option<String>,
    node_address: Option<String>,
}

/// A kept session before its codes are worded: the bytes each block gave.
pub struct RawSession {
    session: KeptSession,
    /// Block, the answer's data after `59 02`, and the codes of the first read.
    reports: Vec<(String, Vec<u8>, BTreeSet<[u8; 3]>)>,
    /// What the blocks kept with their codes, the last asked of each.
    records: Vec<FaultRecords>,
}

/// What one read of a block's codes told (2026-12-22): the codes, by the UDS
/// answer's data or as a K-line read kept them; that it answered without
/// them; or nothing.
#[derive(Clone)]
enum Told {
    Uds(Vec<u8>),
    Kept(Vec<DtcSummary>),
    Untold,
    Silent,
}

impl Told {
    fn brought_codes(&self) -> bool {
        matches!(self, Told::Uds(_) | Told::Kept(_))
    }
}

/// A read of a block's codes, and what it told; `None` for a read of anything else.
fn told(read: &Read) -> Option<Told> {
    let uds = read.request_payload.trim().starts_with("19 02");
    // A K-line read of the fault memory is written under the operation's own
    // name, for DS2 and KWP2000 alike (the re-audit of 2026-12-22, finding
    // 08); the window's names for it are taken too, for a file that has them.
    let kline = read.operation == KLINE_OPERATION_FAULT_MEMORY
        || read.operation == DS2_FAULT_MEMORY_OPERATION
        || read.operation == KWP_FAULT_CODES_OPERATION;
    if !uds && !kline {
        return None;
    }
    if read.timeout_or_error_category.is_some() {
        return Some(Told::Silent);
    }
    if kline {
        return Some(match &read.fault_codes {
            Some(codes) => Told::Kept(codes.clone()),
            None => Told::Untold,
        });
    }
    let Some(bytes) = read.raw_diagnostic_response.as_deref().and_then(bytes_of) else {
        return Some(Told::Silent);
    };
    if bytes.first() == Some(&0x7F) {
        return Some(Told::Untold);
    }
    Some(match codes_data(read) {
        Some(data) => Told::Uds(data),
        None => Told::Silent,
    })
}

/// What one of the folder's files holds.
enum Held {
    /// A session of a car.
    Session(Box<Bundle>, u64),
    /// The digital model's, which is no car's.
    Bench,
    /// Not a session of ours, or not one that could be read.
    Nothing,
}

fn held_in(path: &Path) -> Held {
    std::fs::read(path).map_or(Held::Nothing, |bytes| held(&bytes))
}

fn held(bytes: &[u8]) -> Held {
    match serde_json::from_slice::<Bundle>(bytes) {
        Err(_) => Held::Nothing,
        Ok(bundle) if bundle.session_mode.as_deref() == Some("bench") => Held::Bench,
        Ok(bundle) => {
            let started = bundle.session_started_unix_ms.unwrap_or_default();
            Held::Session(Box::new(bundle), started)
        }
    }
}

/// The session files in `base`'s folder, those begun last first, and how many
/// entries the system would not give. No folder yet is no session kept yet; a
/// folder that cannot be read is said so, not taken for one with none (the
/// re-audit of 2026-12-22, finding 11).
fn files_of(base: &Path) -> Result<(Vec<PathBuf>, u32), String> {
    let mut files = Vec::new();
    let mut not_given = 0;
    let entries = match std::fs::read_dir(autosave_folder(base)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok((files, 0)),
        Err(error) => {
            return Err(format!(
                "the sessions kept on this computer could not be read: {error}"
            ))
        }
    };
    for entry in entries {
        // An entry the system would not give is one more file not read.
        let Ok(entry) = entry else {
            not_given += 1;
            continue;
        };
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("prowlone-session-") && name.ends_with(".json") {
            files.push(entry.path());
        }
    }
    // Each is named by the moment it began.
    files.sort();
    files.reverse();
    Ok((files, not_given))
}

/// The sessions `is_wanted` says yes to, newest first, but for the one that
/// began at `under_way`.
fn sessions_of(
    base: &Path,
    under_way: u128,
    is_wanted: impl Fn(&Bundle) -> bool,
) -> Result<(Vec<RawSession>, u32), String> {
    let (files, mut unreadable) = files_of(base)?;
    let mut found = Vec::new();
    for file in files {
        match held_in(&file) {
            Held::Nothing => unreadable += 1,
            Held::Session(bundle, started)
                if u128::from(started) != under_way && is_wanted(&bundle) =>
            {
                found.push(summary(*bundle, started));
            }
            Held::Session(..) | Held::Bench => {}
        }
    }
    found.sort_by_key(|one| std::cmp::Reverse(one.session.started_unix_ms));
    Ok((found, unreadable))
}

/// The sessions in `base`'s folder that are this car's: by the number it
/// read of itself, or - for a car that gave none - by its programme and
/// model-year mark in a session that read none either. The one that began at
/// `under_way` is left out.
pub fn kept_sessions(
    base: &Path,
    vin: Option<&str>,
    car: &VehicleContextInput,
    under_way: u128,
) -> Result<(Vec<RawSession>, u32), String> {
    sessions_of(base, under_way, |bundle| {
        match (vin, number_of(bundle).as_deref()) {
            (Some(ours), Some(theirs)) => ours.trim().eq_ignore_ascii_case(theirs),
            (None, None) => read_as(bundle).is_some_and(|vehicle| {
                vehicle
                    .vehicle_program
                    .eq_ignore_ascii_case(&car.vehicle_program)
                    && vehicle.year_breakpoint == car.year_breakpoint
            }),
            _ => false,
        }
    })
}

/// The sessions of every car in `base`'s folder. One in which no car said a
/// word is of no car, and is left out.
pub fn every_session(base: &Path, under_way: u128) -> Result<(Vec<RawSession>, u32), String> {
    sessions_of(base, under_way, is_of_a_car)
}

/// The one session that began then, where its file is still there and is one
/// of a car.
pub fn one_session(base: &Path, started: u64) -> Option<RawSession> {
    match held_in(&autosave_path(base, u128::from(started))) {
        Held::Session(bundle, its) if its == started && is_of_a_car(&bundle) => {
            Some(summary(*bundle, started))
        }
        _ => None,
    }
}

/// The session in a file a person opens, wherever it lies and whatever it is
/// called, or what the file is instead.
pub fn session_in(file: &Path) -> Result<RawSession, SessionFileState> {
    let bytes = std::fs::read(file).map_err(|_| SessionFileState::Unreadable)?;
    match held(&bytes) {
        Held::Session(bundle, started) if is_of_a_car(&bundle) => Ok(summary(*bundle, started)),
        Held::Bench => Err(SessionFileState::DigitalModel),
        // A session of ours says when it began; another program's file does not.
        Held::Nothing | Held::Session(_, 0) => Err(SessionFileState::NotASession),
        Held::Session(..) => Err(SessionFileState::NoCar),
    }
}

/// The car as the first of its modules was read as.
fn read_as(bundle: &Bundle) -> Option<&VehicleContextInput> {
    bundle
        .module_reads
        .iter()
        .find_map(|read| read.vehicle.as_ref())
}

/// The car of a session: as its modules were read, or listed where none was.
fn car_of(bundle: &Bundle) -> Option<&VehicleContextInput> {
    let listed = bundle
        .survey
        .as_ref()
        .and_then(|survey| survey.context.as_ref());
    read_as(bundle).or(listed)
}

fn is_of_a_car(bundle: &Bundle) -> bool {
    car_of(bundle).is_some() && (!bundle.module_reads.is_empty() || number_of(bundle).is_some())
}

impl RawSession {
    /// The car as it was described to be read.
    pub fn vehicle(&self) -> Option<&VehicleContextInput> {
        self.session.car.as_ref().map(|car| &car.vehicle)
    }

    /// The session with its codes as these data word them for `car`; bare
    /// where no data are given.
    fn told(
        self,
        library: Option<&KnowledgeLibrary>,
        car: Option<&VehicleContextInput>,
    ) -> KeptSession {
        let Self {
            mut session,
            reports,
            records,
        } = self;
        let car = car.cloned().unwrap_or_default();
        for (block, data, first) in reports {
            let Ok(report) = decode_dtc_by_status_mask(&data) else {
                continue;
            };
            let late: Vec<bool> = report
                .records
                .iter()
                .map(|record| !first.contains(&record.code))
                .collect();
            for (dtc, late) in dtc_summaries(&report, library, &block, &car)
                .into_iter()
                .zip(late)
            {
                session.codes.push(KeptCode {
                    ecu_family: block.clone(),
                    dtc,
                    late,
                    kept: None,
                });
            }
        }
        for code in &mut session.codes {
            let its = records.iter().rev().find(|kept| {
                kept.ecu_family == code.ecu_family
                    && kept.code == code.dtc.code
                    && kept.failure_type == code.dtc.failure_type
            });
            code.kept = its.cloned();
        }
        number_the_events(
            session
                .codes
                .iter_mut()
                .filter_map(|code| code.kept.as_mut()),
        );
        session
    }
}

/// The codes worded as the loaded data words them for this car.
pub fn worded(
    raw: Vec<RawSession>,
    library: &KnowledgeLibrary,
    car: &VehicleContextInput,
    unreadable: u32,
) -> SessionHistorySnapshot {
    let sessions = raw
        .into_iter()
        .map(|one| one.told(Some(library), Some(car)))
        .collect();
    SessionHistorySnapshot {
        kept: true,
        sessions,
        unreadable,
    }
}

/// Every car's sessions as a list of them shows them: each with its car, the
/// year its number says among it, and its codes bare. The words of a code are
/// in the data of its own car, and those are read for the session that is
/// opened, by [`whole`].
pub fn listed(
    raw: Vec<RawSession>,
    library: &KnowledgeLibrary,
    unreadable: u32,
) -> SessionHistorySnapshot {
    let mut years: BTreeMap<String, Option<u16>> = BTreeMap::new();
    let sessions = raw
        .into_iter()
        .map(|one| {
            let mut session = one.told(None, None);
            if let Some(car) = &mut session.car {
                car.model_year = car.vin.as_ref().and_then(|vin| {
                    *years
                        .entry(vin.clone())
                        .or_insert_with(|| library.decode_vin(vin).model_year)
                });
            }
            session
        })
        .collect();
    SessionHistorySnapshot {
        kept: true,
        sessions,
        unreadable,
    }
}

/// One session whole, its codes in the words of its own car's data, which the
/// caller has read in.
pub fn whole(raw: RawSession, library: &KnowledgeLibrary) -> KeptSession {
    let car = raw.vehicle().cloned();
    let mut session = raw.told(Some(library), car.as_ref());
    if let Some(car) = &mut session.car {
        car.model_year = car
            .vin
            .as_ref()
            .and_then(|vin| library.decode_vin(vin).model_year);
    }
    session
}

/// The car's number as the session read it: `62 F1 90` and seventeen
/// letters a VIN may hold.
fn number_of(bundle: &Bundle) -> Option<String> {
    bundle
        .car_identifications
        .iter()
        .flat_map(|identification| identification.reads.iter())
        .chain(bundle.module_reads.iter())
        .filter(|read| read.request_payload.trim().starts_with("22 F1 90"))
        .find_map(|read| {
            let bytes = bytes_of(read.raw_diagnostic_response.as_deref()?)?;
            let text = bytes.strip_prefix(&[0x62, 0xF1, 0x90])?.get(..17)?;
            let vin: String = text.iter().map(|byte| char::from(*byte)).collect();
            vin.chars()
                .all(|c| c.is_ascii_digit() || (c.is_ascii_uppercase() && !"IOQ".contains(c)))
                .then_some(vin)
        })
}

/// The answer to `19 02` as its data after `59 02`, where it is one.
fn codes_data(read: &Read) -> Option<Vec<u8>> {
    if read.timeout_or_error_category.is_some() {
        return None;
    }
    let bytes = bytes_of(read.raw_diagnostic_response.as_deref()?)?;
    let data = bytes.strip_prefix(&[0x59, 0x02])?.to_vec();
    decode_dtc_by_status_mask(&data).ok()?;
    Some(data)
}

fn summary(bundle: Bundle, started: u64) -> RawSession {
    let mut reads: Vec<(&Read, Told)> = bundle
        .module_reads
        .iter()
        .filter_map(|read| told(read).map(|told| (read, told)))
        .collect();
    reads.sort_by_key(|(read, _)| read.timestamp_unix_ms);
    // When a block's codes were first wiped, or may have been: a clear that
    // got no answer may have done its work, and the codes the check found
    // are those before it (2027-01-01).
    let mut wiped: BTreeMap<&str, u64> = BTreeMap::new();
    let mut cleared: BTreeSet<&str> = BTreeSet::new();
    for clear in &bundle.dtc_clears {
        match clear.state.as_str() {
            "CLEARED" => {
                cleared.insert(&clear.ecu_family);
            }
            "UNKNOWN" => {}
            _ => continue,
        }
        let at = wiped
            .entry(&clear.ecu_family)
            .or_insert(clear.timestamp_unix_ms);
        *at = (*at).min(clear.timestamp_unix_ms);
    }
    // A block's first answer, and its last before its codes were cleared:
    // one that brought codes stands over one that did not.
    let mut order: Vec<&str> = Vec::new();
    let mut first: BTreeMap<&str, Told> = BTreeMap::new();
    let mut last: BTreeMap<&str, Told> = BTreeMap::new();
    for (read, told) in &reads {
        let block = read.ecu_family.as_str();
        if !first.contains_key(block) {
            order.push(block);
            first.insert(block, told.clone());
            last.insert(block, told.clone());
        } else if (told.brought_codes()
            || matches!(told, Told::Untold)
                && last.get(block).is_some_and(|was| !was.brought_codes()))
            && read.timestamp_unix_ms < wiped.get(block).copied().unwrap_or(u64::MAX)
        {
            last.insert(block, told.clone());
        }
    }
    let mut answered = Vec::new();
    let mut silent = Vec::new();
    let mut untold = Vec::new();
    let mut reports = Vec::new();
    let mut codes = Vec::new();
    for block in &order {
        match last.get(block).cloned().unwrap_or(Told::Silent) {
            Told::Silent => silent.push(block.to_string()),
            Told::Untold => untold.push(block.to_string()),
            Told::Uds(data) => {
                answered.push(block.to_string());
                let held = match first.get(block) {
                    Some(Told::Uds(data)) => decode_dtc_by_status_mask(data)
                        .ok()
                        .map(|report| report.records.iter().map(|record| record.code).collect())
                        .unwrap_or_default(),
                    _ => BTreeSet::new(),
                };
                reports.push((block.to_string(), data, held));
            }
            Told::Kept(kept) => {
                answered.push(block.to_string());
                let held: BTreeSet<String> = match first.get(block) {
                    Some(Told::Kept(first)) => first.iter().map(|dtc| dtc.code.clone()).collect(),
                    _ => BTreeSet::new(),
                };
                for dtc in kept {
                    let late = !held.contains(&dtc.code);
                    codes.push(KeptCode {
                        ecu_family: block.to_string(),
                        dtc,
                        late,
                        kept: None,
                    });
                }
            }
        }
    }
    // The blocks read through a gateway, by what the reading said of each
    // (2026-12-22): their codes are this session's too.
    let mut through: BTreeMap<&str, &GatewayModule> = BTreeMap::new();
    for module in bundle
        .sub_network_reads
        .iter()
        .flat_map(|record| record.modules.iter())
    {
        through.insert(module.ecu_family.as_str(), module);
    }
    let mut gated_answered: Vec<&str> = Vec::new();
    // The blocks whose codes the gateway may have given: not told apart from it (finding 10).
    let mut may_be_gateway: Vec<String> = Vec::new();
    for (block, module) in &through {
        if first.contains_key(block) || module.outcome == "NOT_LISTED" {
            continue;
        }
        gated_answered.push(block);
        match module.outcome.as_str() {
            "ANSWERED" if module.negative_response.is_none() => {
                answered.push(block.to_string());
                if module.told_apart != Some(true) {
                    may_be_gateway.push(block.to_string());
                }
                for code in &module.fault_codes {
                    codes.push(KeptCode {
                        ecu_family: block.to_string(),
                        dtc: code.summary(),
                        late: false,
                        kept: None,
                    });
                }
            }
            "SILENT" => silent.push(block.to_string()),
            _ => untold.push(block.to_string()),
        }
    }
    // The blocks of the car the check did not ask.
    let asked: BTreeSet<&str> = order.iter().chain(gated_answered.iter()).copied().collect();
    let mut behind_gateway = Vec::new();
    let mut not_read = Vec::new();
    for module in bundle
        .survey
        .iter()
        .flat_map(|survey| survey.modules.iter())
    {
        if asked.contains(module.ecu_family.as_str()) {
            continue;
        }
        let gated = module.gateway.as_ref().is_some_and(|gateway| {
            gateway.access_method == "ROUTINE_CONTROL"
                && gateway.gateway_family.is_some()
                && gateway.node_address.is_some()
        });
        if gated {
            behind_gateway.push(module.ecu_family.clone());
        } else {
            not_read.push(module.ecu_family.clone());
        }
    }
    // The cable's voltage: when the check began, and with the engine running.
    let mut volts: Vec<(u64, u32)> = bundle
        .adapter_voltage_reads
        .iter()
        .filter(|read| read.state == "MEASURED")
        .filter_map(|read| Some((read.read_unix_ms, read.millivolts?)))
        .collect();
    volts.sort_unstable();
    let begun = reads.first().map(|(read, _)| read.timestamp_unix_ms);
    let check_millivolts = begun
        .and_then(|at| volts.iter().rev().find(|(when, _)| *when < at))
        .or(volts.first())
        .map(|(_, mv)| *mv);
    let mut running: Vec<u32> = volts
        .iter()
        .map(|(_, mv)| *mv)
        .filter(|mv| *mv >= RUNNING_MV)
        .collect();
    running.sort_unstable();
    let running_millivolts = running.get(running.len() / 2).copied();
    let mileage = bundle
        .mileage_surveys
        .last()
        .map(|record| {
            record
                .readings
                .iter()
                .filter_map(|reading| {
                    serde_json::from_value::<MileageReading>(reading.clone()).ok()
                })
                .filter(|reading| reading.kind == MileageKind::Current)
                .collect()
        })
        .unwrap_or_default();
    // With the codes a clear took away went what was kept with them: what was
    // asked after it is of the codes that came back.
    let records = bundle
        .fault_records
        .iter()
        .flat_map(|run| run.codes.iter().map(|code| (run.started_unix_ms, code)))
        .filter_map(|(at, code)| Some((at, FaultRecords::deserialize(code).ok()?)))
        .filter(|(at, kept)| {
            wiped
                .get(kept.ecu_family.as_str())
                .map_or(true, |cleared| at < cleared)
        })
        .map(|(_, kept)| kept)
        .collect();
    let gateways: BTreeSet<String> = bundle
        .sub_network_reads
        .iter()
        .flat_map(|record| record.modules.iter())
        .map(|module| module.gateway.clone())
        .filter(|gateway| !gateway.is_empty())
        .collect();
    let car = car_of(&bundle).map(|vehicle| KeptCar {
        vin: number_of(&bundle),
        model_year: None,
        vehicle: vehicle.clone(),
    });
    RawSession {
        session: KeptSession {
            car,
            started_unix_ms: if started > 0 {
                started
            } else {
                begun.unwrap_or_default()
            },
            answered,
            silent,
            untold,
            behind_gateway,
            not_read,
            codes,
            cleared: cleared.iter().map(|block| block.to_string()).collect(),
            unanswered_clears: wiped
                .keys()
                .filter(|block| !cleared.contains(*block))
                .map(|block| block.to_string())
                .collect(),
            check_millivolts,
            running_millivolts,
            mileage,
            gateways: gateways.into_iter().collect(),
            live_read: !bundle.live_read_runs.is_empty(),
            stop_start: last_end(&bundle.stop_start_checks, |one: &KeptStopStart| {
                one.verdict != StopStartVerdict::Ended
            }),
            // An engine that never said which cylinders it counts has told
            // nothing of them.
            misfire: last_end(&bundle.misfire_checks, |one: &KeptMisfire| {
                let is_any = |mark| one.cylinders.iter().any(|each| each.mark == mark);
                let is_told = !one.cylinders.is_empty();
                is_any(CylinderMark::Bad) || is_told && !is_any(CylinderMark::Waiting)
            }),
            gearbox: last_end(&bundle.gearbox_checks, |one: &KeptGearbox| {
                one.finding != GearboxFinding::NotTold
            }),
            // One that was left before anything had stayed in says nothing.
            gears: last_end(&bundle.gears_checks, |one: &KeptGears| {
                one.gears.iter().any(|gear| gear.mark != GearsMark::Waiting)
            }),
            // Broken off, it still knows a mixture that is off; that nothing is
            // off it knows only at its end.
            fuel_trim: last_end(&bundle.fuel_trim_checks, |one: &KeptFuelTrim| {
                let is_whole = one.verdict == FuelTrimVerdict::Done;
                one.off.is_some() || is_whole && one.finding != FuelTrimFinding::NotTold
            }),
            // What is kept of it is what the chain was found to be.
            timing_chain: last_end(&bundle.timing_chain_checks, |one: &KeptTimingChain| {
                one.stretch.is_some()
            }),
            // Of a drive too that ended before its time the level is kept.
            adblue: last_end(&bundle.adblue_checks, |one: &KeptAdBlue| {
                one.finding != AdBlueFinding::NotTold
            }),
            // One with a crash in it, or one that has told all: what is not
            // answered may be the crash.
            crash_records: last_end(&bundle.crash_records, |one: &CrashReading| {
                let told = &one.told;
                let is = |read| told.records.contains(&read);
                !told.crashes.is_empty()
                    || is(CrashRecordRead::NotUnderstood)
                    || !(is(CrashRecordRead::NoAnswer) || is(CrashRecordRead::Waiting))
            })
            .map(|one| one.told),
            // A module that did not answer, or could not then, has told
            // nothing.
            alarm_memory: last_end(&bundle.alarm_memories, |one: &AlarmReading| {
                let read = one.told.read;
                !matches!(
                    read,
                    AlarmMemoryRead::Waiting | AlarmMemoryRead::NoAnswer | AlarmMemoryRead::NotNow
                )
            })
            .map(|one| one.told),
            terrain_modes: last_end(&bundle.terrain_modes, |one: &TerrainReading| {
                let read = one.told.read;
                !matches!(
                    read,
                    TerrainModesRead::Waiting
                        | TerrainModesRead::NoAnswer
                        | TerrainModesRead::NotNow
                )
            })
            .map(|one| one.told),
            may_be_gateway,
            written_by: bundle.application_version.as_ref().map(|version| {
                match &bundle.application {
                    Some(name) => format!("{name} {version}"),
                    None => version.clone(),
                }
            }),
        },
        reports,
        records,
    }
}

/// Of the checks of one kind the last that came to its end: one only broken
/// off after it takes nothing from it (2026-12-28). One an older or a newer
/// program wrote otherwise is not told.
fn last_end<T: DeserializeOwned>(
    checks: &[serde_json::Value],
    has_end: impl Fn(&T) -> bool,
) -> Option<T> {
    let told = checks.iter().rev();
    told.filter_map(|check| T::deserialize(check).ok())
        .find(|one| has_end(one))
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_contracts::{GearsFinding, TimingChainFinding, TimingChainVerdict};
    use serde_json::json;

    const VIN: &str = "SALLAAA43AA000000";

    fn car() -> VehicleContextInput {
        VehicleContextInput {
            vehicle_program: "L319".into(),
            model_year: None,
            powertrain: None,
            variant: None,
            market: None,
            year_breakpoint: Some("MY10".into()),
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn read(block: &str, at: u64, answer: Option<&[u8]>) -> serde_json::Value {
        json!({
            "ecuFamily": block,
            "requestPayload": "19 02 FF",
            "rawDiagnosticResponse": answer.map(hex),
            "timeoutOrErrorCategory": if answer.is_none() { json!("NO_RESPONSE_FROM_ECU") } else { json!(null) },
            "timestampUnixMs": at,
            "vehicle": car(),
        })
    }

    /// A K-line read of the codes, with the codes it brought kept in its record (2026-12-22).
    fn kline_read(block: &str, at: u64, code: &str) -> serde_json::Value {
        json!({
            "ecuFamily": block,
            "operation": "Read the KWP2000 fault codes",
            "requestPayload": "18 02 FF 00",
            "rawDiagnosticResponse": "58 01 01 23 E0",
            "timeoutOrErrorCategory": null,
            "timestampUnixMs": at,
            "vehicle": car(),
            "faultCodes": [{
                "code": code, "failureType": "", "status": "", "present": true,
                "description": "Kept with the read", "descriptionScope": null, "failureTypeText": null,
                "failureTypeTexts": {}, "descriptionTexts": {}, "descriptionDataTexts": {},
                "help": [], "helpTexts": {}, "helpNote": null, "helpPending": false
            }],
        })
    }

    fn number(vin: &str) -> serde_json::Value {
        let mut answer = vec![0x62, 0xF1, 0x90];
        answer.extend_from_slice(vin.as_bytes());
        json!({ "reads": [{ "requestPayload": "22 F1 90", "rawDiagnosticResponse": hex(&answer), "timestampUnixMs": 1 }] })
    }

    fn kept_of(block: &str, code: &str, kilometres: f64) -> serde_json::Value {
        let first = json!({ "kilometres": kilometres, "kilometresAgo": 10.0, "atUnixMs": null, "readings": [] });
        json!({ "ecuFamily": block, "code": code, "failureType": "00", "first": first, "last": null,
                "counters": null, "event": 7 })
    }

    fn session(vin: &str, started: u64, mode: &str) -> serde_json::Value {
        // ABS answers with one code, then with a second before its codes are cleared, and once more after;
        // PCM is silent; IPC refuses; KMOD answers over a K-line; TEL is read through its gateway with a
        // code, RSE behind the same gateway is not seen by it, and VIM is on no line the check reads.
        let mut whole = json!({
            "session_mode": mode,
            "session_started_unix_ms": started,
            "survey": { "modules": [
                { "ecuFamily": "ABS" },
                { "ecuFamily": "PCM" },
                { "ecuFamily": "IPC" },
                { "ecuFamily": "KMOD" },
                { "ecuFamily": "TEL", "gateway": { "accessMethod": "ROUTINE_CONTROL", "gatewayFamily": "FCDIM", "nodeAddress": "0x0181" } },
                { "ecuFamily": "RSE", "gateway": { "accessMethod": "ROUTINE_CONTROL", "gatewayFamily": "FCDIM", "nodeAddress": "0x0183" } },
                { "ecuFamily": "VIM" }
            ] },
            "car_identifications": [number(vin)],
            "module_reads": [
                read("ABS", 10, Some(&[0x59, 0x02, 0xFF, 0x40, 0x40, 0x00, 0x09])),
                read("PCM", 11, None),
                read("IPC", 12, Some(&[0x7F, 0x19, 0x22])),
                kline_read("KMOD", 13, "B1234"),
                read("ABS", 20, Some(&[0x59, 0x02, 0xFF, 0x40, 0x40, 0x00, 0x09, 0x41, 0x21, 0x00, 0x08])),
                read("ABS", 40, Some(&[0x59, 0x02, 0xFF])),
            ],
            // Asked of both of its codes after the second read, and once more after the clear.
            "fault_records": [
                { "started_unix_ms": 15, "codes": [kept_of("ABS", "C0040", 90_000.0)] },
                { "started_unix_ms": 25, "codes": [
                    kept_of("ABS", "C0040", 149_000.0), kept_of("ABS", "C0121", 149_000.4),
                    { "strange": true }
                ] },
                { "started_unix_ms": 45, "codes": [kept_of("ABS", "C0040", 150_134.0)] }
            ],
            "dtc_clears": [{ "ecu_family": "ABS", "state": "CLEARED", "timestamp_unix_ms": 30 }],
            "adapter_voltage_reads": [
                { "state": "MEASURED", "millivolts": 12600, "readUnixMs": 5 },
                { "state": "MEASURED", "millivolts": 14100, "readUnixMs": 50 },
                { "state": "FAILED", "millivolts": null, "readUnixMs": 6 }
            ],
            "mileage_surveys": [{ "readings": [{
                "ecuFamily": "ABS", "identifier": "0xDD01", "parameter": "Total distance", "kind": "CURRENT",
                "state": "SUCCEEDED", "value": "150134", "unit": "km", "number": 150134.0, "raw": 150134,
                "difference": 0.0, "routeId": "hs-can", "routeValidation": "SOURCE_BACKED",
                "rawResponseHex": null, "negativeResponse": null, "note": null, "reason": null
            }] }],
            "sub_network_reads": [{ "modules": [
                { "ecu_family": "TEL", "gateway": "FCDIM", "outcome": "ANSWERED", "negative_response": null,
                  "fault_codes": [{ "code": "U0100", "failure_type": "00", "status": "08", "description": "Lost communication" }] },
                { "ecu_family": "RSE", "gateway": "FCDIM", "outcome": "NOT_LISTED", "negative_response": null, "fault_codes": [] }
            ] }],
            "live_read_runs": [{}],
            // Made twice, and begun once more and broken off: the second is the one the session is told by.
            "stop_start_checks": [
                { "verdict": "WORKS", "hindrances": [] },
                { "verdict": "NOT_STOPPED", "top_speed_kph": 38.0, "hindrances": [{
                    "names": [{ "eng": "Battery charge", "ukr": "Заряд батареї", "rus": "Заряд батареи" }],
                    "reasons": [], "says": null, "steps": [], "page": "BATTERY"
                }] },
                { "verdict": "ENDED", "hindrances": [] }
            ],
            "misfire_checks": [
                { "monitors": ["0xA2"], "cylinders": [
                    { "number": 1, "mark": "BAD", "count": 214, "average": 96, "grown": 38 },
                    { "number": 2, "mark": "SILENT", "count": null, "average": null, "grown": 0 }
                ] },
                { "cylinders": [
                    { "number": 1, "mark": "WAITING", "count": null, "average": null, "grown": 0 },
                    { "number": 2, "mark": "GOOD", "count": 0, "average": 0, "grown": 0 }
                ] },
                // An engine asked itself which it counts, before it had said so.
                { "cylinders": [] }
            ],
            // The second was broken off before it had said anything.
            "gearbox_checks": [
                { "finding": "OUTSIDE", "outside": [
                    { "clutch": "E", "measure": "TIME", "value": 118, "limit": 100 }
                ], "clutches": [{ "name": "E", "mark": "BAD",
                    "time": { "mark": "BAD", "value": 118, "learned": 21 },
                    "pressure": { "mark": "GOOD", "value": 310, "learned": 17 }
                }] },
                { "finding": null, "outside": [], "clutches": [] }
            ],
            // The second was left before any of them had stayed in.
            "gears_checks": [
                { "finding": "FAILS", "gears": [
                    { "name": "3", "onTheRoad": true, "mark": "HELD", "seconds": 10, "inVain": null, "stayed": null, "clutches": ["B"] },
                    { "name": "4", "onTheRoad": true, "mark": "FAILS", "seconds": 0, "inVain": 14, "stayed": "3", "clutches": ["E"] }
                ] },
                { "finding": "UNFINISHED", "gears": [
                    { "name": "P", "onTheRoad": false, "mark": "WAITING", "seconds": 0, "inVain": null, "stayed": null, "clutches": [] }
                ] }
            ],
            // The second was broken off half way: that nothing was off so far says nothing of the rest.
            "fuel_trim_checks": [
                { "verdict": "DONE", "finding": "LEAN", "after": null, "apart": null, "loads": 5, "speeds": [], "rows": [], "off": {
                    "mark": "BAD", "rows": [2], "place": "LOAD", "isGoodElsewhere": true,
                    "value": 17.4, "limit": 8.5, "isOfNow": false
                } },
                { "verdict": "ENDED", "finding": "GOOD", "after": null, "apart": null, "loads": 1, "speeds": [], "rows": [], "off": null }
            ],
            // The second was left while the engine was still warming up.
            "timing_chain_checks": [
                { "verdict": "DONE", "finding": "GOOD", "stretch": 3.4, "shift": 2.8 },
                { "verdict": "ENDED", "finding": null, "stretch": null, "shift": null }
            ],
            // The level, the drive, and a check broken off before it said anything.
            "adblue_checks": [
                { "finding": "DRIVE_NEEDED", "level": { "litres": 15.2, "full": 16.0, "orFull": null, "room": 0.8, "settlesIn": 0, "isFromBefore": false }, "faults": [], "drove": null },
                { "finding": "CATALYST_GOOD", "level": { "litres": 15.2, "full": 16.0, "orFull": null, "room": 0.8, "settlesIn": 0, "isFromBefore": true }, "faults": [{ "code": "P2BAF", "says": "WARNING", "inForce": false }], "drove": 1100 },
                { "finding": null, "level": null, "faults": null, "drove": null }
            ]
        });
        // The second reading was cut short: what it did not bring may be the crash.
        whole["crash_records"] = json!([
            { "told": { "records": ["READ", "NOTHING"], "oneTrip": false, "carNumber": "SAME", "faults": 1, "driver": "RIGHT", "crashes": [
                { "isComplete": true, "outcome": "AIRBAGS", "from": "FRONT_LEFT", "rolledOver": false, "change": 31.0, "within": 120.0,
                  "moments": [{ "before": 0.5, "speed": 60.0, "pedal": 0.0, "brake": true }, { "before": 0.0, "speed": 54.0, "pedal": 0.0, "brake": true }],
                  "fired": [{ "part": "DRIVER_AIRBAG", "after": 18.0 }], "belts": [{ "seat": "DRIVER", "isOn": true }],
                  "ignitions": 412, "odometer": null }
            ] } },
            { "told": { "records": ["NOTHING", "NO_ANSWER"], "oneTrip": false, "carNumber": "NOT_COMPARED", "faults": null, "driver": null, "crashes": [] } }
        ]);
        // And the module of the body could not say it the second time.
        whole["alarm_memories"] = json!([
            { "told": { "read": "READ", "remembers": 8, "hasDays": true, "faults": 0, "driver": "RIGHT", "events": [
                { "cause": "CABIN", "number": 11, "day": "2026-12-21", "time": "05:47:12", "halfDay": false }
            ] } },
            { "told": { "read": "NOT_NOW", "remembers": 8, "hasDays": true, "faults": null, "driver": null, "events": [] } }
        ]);
        // And the module that counts the ground was asked once.
        whole["terrain_modes"] = json!([
            { "told": { "read": "READ", "faults": 0, "modes": [
                { "mode": "STANDARD", "km": 114320, "seconds": 10044000 },
                { "mode": "SAND", "km": 90, "seconds": null }
            ] } }
        ]);
        whole
    }

    /// The car's own sessions, newest first, as the prototype reads a session (2026-12-15): a block's codes from
    /// its last read before the clear, a code the first read did not hold marked late, the voltage at the check
    /// and with the engine running. Another car's, the model's, the one under way and a broken file are left out.
    #[test]
    fn a_cars_kept_sessions_are_read_as_the_check_left_them() {
        let base = std::env::temp_dir().join(format!("prowlone-history-{}", std::process::id()));
        let folder = autosave_folder(&base);
        std::fs::create_dir_all(&folder).unwrap();
        let write = |name: &str, body: &serde_json::Value| {
            std::fs::write(folder.join(name), body.to_string()).unwrap()
        };
        // Its check ended with a word this program does not know.
        let mut newer = session(VIN, 100, "real");
        newer["stop_start_checks"] = json!([{ "verdict": "A_NEWER_WORD", "hindrances": [] }]);
        newer["misfire_checks"] =
            json!([{ "cylinders": [{ "number": 1, "mark": "A_NEWER_WORD" }] }]);
        newer["gearbox_checks"] =
            json!([{ "finding": "A_NEWER_WORD", "outside": [], "clutches": [] }]);
        newer["gears_checks"] = json!([{ "finding": "A_NEWER_WORD", "gears": [] }]);
        newer["timing_chain_checks"] =
            json!([{ "verdict": "DONE", "finding": "A_NEWER_WORD", "stretch": 3.0, "shift": 3.0 }]);
        newer["adblue_checks"] = json!([{ "finding": "A_NEWER_WORD" }]);
        newer["crash_records"] = json!([{ "told": { "records": ["A_NEWER_WORD"] } }]);
        newer["alarm_memories"] = json!([{ "told": { "read": "A_NEWER_WORD" } }]);
        newer["terrain_modes"] = json!([{ "told": { "read": "A_NEWER_WORD" } }]);
        newer["fuel_trim_checks"] = json!([{ "verdict": "DONE", "finding": "A_NEWER_WORD", "loads": 1, "speeds": [], "rows": [] }]);
        write("prowlone-session-100.json", &newer);
        write("prowlone-session-200.json", &session(VIN, 200, "real"));
        write(
            "prowlone-session-300.json",
            &session("SALLAAA43AA999999", 300, "real"),
        );
        write("prowlone-session-400.json", &session(VIN, 400, "bench"));
        write("prowlone-session-500.json", &session(VIN, 500, "real"));
        std::fs::write(folder.join("prowlone-session-600.json"), "{ not a session").unwrap();
        std::fs::write(folder.join("notes.json"), "{}").unwrap();

        let (raw, unreadable) = kept_sessions(&base, Some(VIN), &car(), 500).unwrap();
        let history = worded(raw, &KnowledgeLibrary::built_in(), &car(), unreadable);
        std::fs::remove_dir_all(&base).ok();

        assert!(history.kept);
        assert_eq!(history.unreadable, 1);
        let starts: Vec<u64> = history
            .sessions
            .iter()
            .map(|one| one.started_unix_ms)
            .collect();
        assert_eq!(starts, vec![200, 100]);
        let one = &history.sessions[0];
        // A refusal is neither silence nor an answer with no codes; a block read over a K-line or through
        // its gateway answered, with its codes (2026-12-22).
        assert_eq!(one.answered, vec!["ABS", "KMOD", "TEL"]);
        assert_eq!(one.silent, vec!["PCM"]);
        assert_eq!(one.untold, vec!["IPC"]);
        assert_eq!(one.behind_gateway, vec!["RSE"]);
        assert_eq!(one.not_read, vec!["VIM"]);
        assert_eq!(one.cleared, vec!["ABS"]);
        let codes: Vec<(&str, &str, bool)> = one
            .codes
            .iter()
            .map(|code| {
                (
                    code.ecu_family.as_str(),
                    code.dtc.status.as_str(),
                    code.late,
                )
            })
            .collect();
        assert_eq!(
            codes,
            vec![
                ("KMOD", "", false),
                ("TEL", "08", false),
                ("ABS", "09", false),
                ("ABS", "08", true)
            ]
        );
        // What a block kept with a code is what the last asking before its clear brought, and codes a few hundred
        // metres apart came together (2026-12-26).
        let came: Vec<Option<(Option<f64>, Option<u32>)>> = one
            .codes
            .iter()
            .map(|code| {
                let kept = code.kept.as_ref()?;
                Some((kept.first.as_ref()?.kilometres, kept.event))
            })
            .collect();
        assert_eq!(
            came,
            vec![
                None,
                None,
                Some((Some(149_000.0), Some(1))),
                Some((Some(149_000.4), Some(1)))
            ]
        );
        assert_eq!(one.check_millivolts, Some(12_600));
        assert_eq!(one.running_millivolts, Some(14_100));
        assert_eq!(one.mileage.len(), 1);
        assert_eq!(one.gateways, vec!["FCDIM"]);
        assert!(one.live_read);
        // Of two stop-start checks the later is told, and one only broken off after it takes nothing from it (the
        // misfires' too, 2026-12-28); one whose end is not understood is left untold, and its session is read all
        // the same (2026-12-27).
        let stop_start = one.stop_start.as_ref().unwrap();
        assert_eq!(stop_start.verdict, StopStartVerdict::NotStopped);
        assert_eq!(stop_start.hindrances[0].names[0].eng, "Battery charge");
        assert_eq!(history.sessions[1].stop_start, None);
        let told = |one: &app_contracts::CylinderReading| (one.number, one.count, one.average);
        let misfire = &one.misfire.as_ref().unwrap().cylinders;
        assert_eq!(told(&misfire[0]), (1, Some(214), Some(96)));
        assert_eq!(told(&misfire[1]), (2, None, None));
        assert_eq!(history.sessions[1].misfire, None);
        let gearbox = one.gearbox.as_ref().unwrap();
        assert_eq!(gearbox.finding, GearboxFinding::Outside);
        assert_eq!(gearbox.outside[0].value, 118);
        assert_eq!(gearbox.clutches[0].pressure.learned, Some(17));
        assert_eq!(history.sessions[1].gearbox, None);
        let gears = one.gears.as_ref().unwrap();
        assert_eq!(gears.finding, GearsFinding::Fails);
        let fourth = &gears.gears[1];
        assert_eq!(
            (fourth.in_vain, fourth.stayed.as_deref()),
            (Some(14), Some("3"))
        );
        assert_eq!(history.sessions[1].gears, None);
        let mixture = one.fuel_trim.as_ref().unwrap();
        assert_eq!(mixture.finding, FuelTrimFinding::Lean);
        assert_eq!(mixture.off.as_ref().unwrap().rows, [2]);
        assert_eq!(history.sessions[1].fuel_trim, None);
        // The chain as the first of its checks read it; the second was left while the engine was warming up.
        assert_eq!(
            one.timing_chain,
            Some(KeptTimingChain {
                verdict: TimingChainVerdict::Done,
                finding: Some(TimingChainFinding::Good),
                stretch: Some(3.4),
                shift: Some(2.8),
            })
        );
        assert_eq!(history.sessions[1].timing_chain, None);
        let fluid = one.adblue.as_ref().unwrap();
        assert_eq!(fluid.finding, AdBlueFinding::CatalystGood);
        assert_eq!(fluid.level.as_ref().unwrap().litres, Some(15.2));
        assert_eq!(fluid.drove, Some(1_100));
        assert_eq!(history.sessions[1].adblue, None);
        let crashes = one.crash_records.as_ref().unwrap();
        assert_eq!(crashes.records[0], CrashRecordRead::Read, "{crashes:?}");
        assert_eq!(crashes.crashes[0].ignitions, Some(412));
        assert_eq!(history.sessions[1].crash_records, None);
        let alarm = one.alarm_memory.as_ref().unwrap();
        assert_eq!(alarm.events[0].day.as_deref(), Some("2026-12-21"));
        assert_eq!(history.sessions[1].alarm_memory, None);
        let ground = one.terrain_modes.as_ref().unwrap();
        assert_eq!((ground.modes.len(), ground.modes[1].km), (2, 90));
        assert_eq!(ground.modes[0].seconds, Some(10_044_000));
        assert_eq!(history.sessions[1].terrain_modes, None);
    }

    /// Every car's sessions (2026-12-31): newest first, each with its own car and its codes by their numbers alone.
    /// The model's, the one under way, one in which no car said a word and a broken file are of no car.
    #[test]
    fn every_cars_sessions_are_listed_each_with_its_car() {
        let base = std::env::temp_dir().join(format!("prowlone-every-{}", std::process::id()));
        let folder = autosave_folder(&base);
        std::fs::create_dir_all(&folder).unwrap();
        let write = |started: u64, body: &serde_json::Value| {
            let name = format!("prowlone-session-{started}.json");
            std::fs::write(folder.join(name), body.to_string()).unwrap()
        };
        // The cable alone: its voltage was asked, and no car ever.
        let cable = json!({ "session_mode": "real", "session_started_unix_ms": 700, "module_reads": [],
                            "adapter_voltage_reads": [{ "state": "MEASURED", "millivolts": 0, "readUnixMs": 5 }] });
        write(700, &cable);
        write(400, &session(VIN, 400, "bench"));
        write(500, &session(VIN, 500, "real"));
        write(100, &session(VIN, 100, "real"));
        // Of another model, and one that gave no number.
        let mut old = session(VIN, 200, "real");
        old["car_identifications"] = json!([]);
        for read in old["module_reads"].as_array_mut().unwrap() {
            read["vehicle"]["vehicleProgram"] = json!("X350");
            read["vehicle"]["yearBreakpoint"] = json!("MY03");
        }
        write(200, &old);
        // Named, and the cable taken out before a module was asked.
        let mut named = session("SALLAAA43AA999999", 300, "real");
        named["module_reads"] = json!([]);
        named["sub_network_reads"] = json!([]);
        named["survey"]["context"] = json!(car());
        write(300, &named);
        std::fs::write(folder.join("prowlone-session-600.json"), "{ not a session").unwrap();

        let (raw, unreadable) = every_session(&base, 500).unwrap();
        let every = listed(raw, &KnowledgeLibrary::built_in(), unreadable);
        let one = one_session(&base, 100);
        let none = [400, 600, 700, 999].map(|started| one_session(&base, started).is_none());
        std::fs::remove_dir_all(&base).ok();

        assert_eq!(every.unreadable, 1);
        let cars: Vec<(u64, Option<&str>, &str)> = every
            .sessions
            .iter()
            .map(|one| {
                let car = one.car.as_ref().unwrap();
                let model = car.vehicle.vehicle_program.as_str();
                (one.started_unix_ms, car.vin.as_deref(), model)
            })
            .collect();
        assert_eq!(
            cars,
            [
                (300, Some("SALLAAA43AA999999"), "L319"),
                (200, None, "X350"),
                (100, Some(VIN), "L319")
            ]
        );
        let first = &every.sessions[2];
        assert_eq!(first.answered, ["ABS", "KMOD", "TEL"]);
        let abs = |one: &KeptSession| {
            let its = one.codes.iter().filter(|code| code.ecu_family == "ABS");
            its.map(|code| code.dtc.code.clone()).collect::<Vec<_>>()
        };
        assert_eq!(abs(first), ["C0040", "C0121"]);
        assert_eq!(every.sessions[0].answered, Vec::<String>::new());
        // The one that is opened is the same session, and says what its codes are: this program's own words
        // have the first of them.
        let mut one = whole(one.unwrap(), &KnowledgeLibrary::built_in());
        let texts = |one: &KeptSession| {
            let mut its = one.codes.iter().map(|code| &code.dtc);
            let known = its.find(|dtc| dtc.code == "C0040");
            known.unwrap().description_texts.len()
        };
        assert_eq!((texts(first), texts(&one)), (0, 2));
        for code in &mut one.codes {
            code.dtc.description_texts.clear();
        }
        assert_eq!(&one, first);
        assert_eq!(none, [true; 4]);
    }

    /// Finding 10 of the re-audit of 2026-12-22: a block read through its gateway whose part number was not told
    /// from the gateway's is kept as one whose codes the gateway may have given; one told apart is not, and one
    /// whose record says neither is taken as not told apart.
    #[test]
    fn a_code_the_gateway_may_have_given_is_kept_so() {
        let base =
            std::env::temp_dir().join(format!("prowlone-history-gateway-{}", std::process::id()));
        let folder = autosave_folder(&base);
        std::fs::create_dir_all(&folder).unwrap();
        let code = json!([{ "code": "B1A11", "failure_type": "13", "status": "09", "description": "Seen" }]);
        let row = |block: &str, told: Option<bool>| {
            let mut row = json!({ "ecu_family": block, "gateway": "FCDIM", "outcome": "ANSWERED",
                                  "negative_response": null, "fault_codes": code });
            if let Some(told) = told {
                row["told_apart"] = json!(told);
            }
            row
        };
        let body = json!({
            "session_mode": "real",
            "session_started_unix_ms": 100,
            "survey": { "modules": [
                { "ecuFamily": "TEL", "gateway": { "accessMethod": "ROUTINE_CONTROL", "gatewayFamily": "FCDIM", "nodeAddress": "0x0181" } },
                { "ecuFamily": "AMP", "gateway": { "accessMethod": "ROUTINE_CONTROL", "gatewayFamily": "FCDIM", "nodeAddress": "0x0182" } },
                { "ecuFamily": "NAV", "gateway": { "accessMethod": "ROUTINE_CONTROL", "gatewayFamily": "FCDIM", "nodeAddress": "0x0183" } }
            ] },
            "car_identifications": [number(VIN)],
            "module_reads": [read("ABS", 10, Some(&[0x59, 0x02, 0xFF]))],
            "sub_network_reads": [{ "modules": [row("TEL", Some(true)), row("AMP", Some(false)), row("NAV", None)] }]
        });
        std::fs::write(folder.join("prowlone-session-100.json"), body.to_string()).unwrap();
        let (raw, unreadable) = kept_sessions(&base, Some(VIN), &car(), 0).unwrap();
        let history = worded(raw, &KnowledgeLibrary::built_in(), &car(), unreadable);
        std::fs::remove_dir_all(&base).ok();
        let one = &history.sessions[0];
        assert_eq!(one.may_be_gateway, vec!["AMP", "NAV"], "{one:?}");
    }

    /// Finding 08: a K-line read under the operation's own name - as the writer keeps it - with no code is a block
    /// that answered with none; one with no codes in its record is a block whose codes are not known.
    #[test]
    fn a_kline_read_with_no_code_and_one_with_none_kept_are_told_apart() {
        let base =
            std::env::temp_dir().join(format!("prowlone-history-kline-{}", std::process::id()));
        let folder = autosave_folder(&base);
        std::fs::create_dir_all(&folder).unwrap();
        let mut none = kline_read("DS2MOD", 10, "UNUSED");
        none["operation"] = json!(KLINE_OPERATION_FAULT_MEMORY);
        none["faultCodes"] = json!([]);
        let mut refused = kline_read("STARMOD", 11, "UNUSED");
        refused["operation"] = json!(KLINE_OPERATION_FAULT_MEMORY);
        refused.as_object_mut().unwrap().remove("faultCodes");
        let body = json!({
            "session_mode": "real",
            "session_started_unix_ms": 100,
            "car_identifications": [number(VIN)],
            "module_reads": [none, refused]
        });
        std::fs::write(folder.join("prowlone-session-100.json"), body.to_string()).unwrap();
        let (raw, unreadable) = kept_sessions(&base, Some(VIN), &car(), 0).unwrap();
        let history = worded(raw, &KnowledgeLibrary::built_in(), &car(), unreadable);
        std::fs::remove_dir_all(&base).ok();
        let one = &history.sessions[0];
        assert_eq!(one.answered, vec!["DS2MOD"], "{one:?}");
        assert_eq!(one.untold, vec!["STARMOD"], "{one:?}");
        assert!(one.codes.is_empty(), "{one:?}");
    }

    /// A clear that went out and was not answered may have wiped the codes (the third review, 2026-12-23): it is told
    /// apart from one that was answered, and what the check had found stays what the session tells.
    #[test]
    fn a_clear_without_an_answer_is_told_and_takes_no_code_away() {
        let base =
            std::env::temp_dir().join(format!("prowlone-history-unsure-{}", std::process::id()));
        let folder = autosave_folder(&base);
        std::fs::create_dir_all(&folder).unwrap();
        let clear = |block: &str, state: &str, at: u64| json!({ "ecu_family": block, "state": state, "timestamp_unix_ms": at });
        let body = json!({
            "session_mode": "real",
            "session_started_unix_ms": 100,
            "car_identifications": [number(VIN)],
            "module_reads": [
                read("ABS", 10, Some(&[0x59, 0x02, 0xFF, 0x40, 0x40, 0x00, 0x09])),
                read("PCM", 11, Some(&[0x59, 0x02, 0xFF, 0x01, 0x71, 0x00, 0x09])),
                read("IPC", 12, Some(&[0x59, 0x02, 0xFF, 0x9A, 0x01, 0x00, 0x08])),
                read("ABS", 31, Some(&[0x59, 0x02, 0xFF])),
                read("PCM", 34, Some(&[0x59, 0x02, 0xFF])),
            ],
            "fault_records": [{ "started_unix_ms": 15, "codes": [kept_of("ABS", "C0040", 90_000.0)] }],
            // PCM was asked twice, and answered the second time; IPC refused.
            "dtc_clears": [
                clear("ABS", "UNKNOWN", 30), clear("PCM", "UNKNOWN", 32), clear("PCM", "CLEARED", 33), clear("IPC", "REFUSED", 35)
            ]
        });
        std::fs::write(folder.join("prowlone-session-100.json"), body.to_string()).unwrap();
        let (raw, unreadable) = kept_sessions(&base, Some(VIN), &car(), 0).unwrap();
        let history = worded(raw, &KnowledgeLibrary::built_in(), &car(), unreadable);
        std::fs::remove_dir_all(&base).ok();
        let one = &history.sessions[0];
        let codes: Vec<(&str, &str, bool)> = one
            .codes
            .iter()
            .map(|code| {
                (
                    code.ecu_family.as_str(),
                    code.dtc.code.as_str(),
                    code.kept.is_some(),
                )
            })
            .collect();
        assert_eq!(
            codes,
            vec![
                ("ABS", "C0040", true),
                ("PCM", "P0171", false),
                ("IPC", "B1A01", false)
            ]
        );
        assert_eq!(one.cleared, vec!["PCM"]);
        assert_eq!(one.unanswered_clears, vec!["ABS"]);
    }

    /// A session's file carried here from another computer (2027-01-01) is read wherever it lies and whatever it was
    /// renamed to; one that shows no car says why.
    #[test]
    fn a_sessions_file_is_opened_wherever_it_lies() {
        let base = std::env::temp_dir().join(format!("prowlone-carried-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let put = |name: &str, body: &str| {
            let path = base.join(name);
            std::fs::write(&path, body).unwrap();
            path
        };
        let opened = session_in(&put(
            "from a friend (1).json",
            &session(VIN, 100, "real").to_string(),
        ))
        .map(|raw| whole(raw, &KnowledgeLibrary::built_in()));
        let why = |path: &Path| session_in(path).err();
        let refusals = [
            why(&put("model.json", &session(VIN, 100, "bench").to_string())),
            why(&put("other.json", "{ \"name\": \"something else\" }")),
            why(&put("half.json", "{ \"session_mode\": \"real\", ")),
            why(&put(
                "no car.json",
                "{ \"session_mode\": \"real\", \"session_started_unix_ms\": 100 }",
            )),
            why(&base.join("gone.json")),
        ];
        std::fs::remove_dir_all(&base).ok();
        let one = opened.expect("it is a car's session");
        assert_eq!(one.started_unix_ms, 100);
        assert_eq!(one.car.unwrap().vin.as_deref(), Some(VIN));
        assert_eq!(one.answered, vec!["ABS", "KMOD", "TEL"]);
        use SessionFileState::{DigitalModel, NoCar, NotASession, Unreadable};
        assert_eq!(
            refusals,
            [
                Some(DigitalModel),
                Some(NotASession),
                Some(NotASession),
                Some(NoCar),
                Some(Unreadable)
            ]
        );
    }

    /// A car that gave no number has the sessions of its programme and year mark that read none either.
    #[test]
    fn a_car_without_a_number_has_the_sessions_that_have_none() {
        let base =
            std::env::temp_dir().join(format!("prowlone-history-none-{}", std::process::id()));
        let folder = autosave_folder(&base);
        std::fs::create_dir_all(&folder).unwrap();
        let mut nameless = session(VIN, 100, "real");
        nameless["car_identifications"] = json!([]);
        std::fs::write(
            folder.join("prowlone-session-100.json"),
            nameless.to_string(),
        )
        .unwrap();
        std::fs::write(
            folder.join("prowlone-session-200.json"),
            session(VIN, 200, "real").to_string(),
        )
        .unwrap();
        let (raw, _) = kept_sessions(&base, None, &car(), 0).unwrap();
        std::fs::remove_dir_all(&base).ok();
        let starts: Vec<u64> = raw.iter().map(|one| one.session.started_unix_ms).collect();
        assert_eq!(starts, vec![100]);
    }
}
