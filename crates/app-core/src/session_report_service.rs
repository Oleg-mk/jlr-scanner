//! One report for the whole session (F11, milestone M1).
//!
//! Every capture, module read and calibration read the shell records is kept
//! here as the JSON its own service produced, and saved together with the
//! library, the survey and the adapter as they are at the moment of saving.
//! Nothing is re-interpreted: each item carries its own validation state, and
//! the bundle says so about itself.

use app_contracts::{
    AdapterSnapshot, CrashRecordRead, CrashRecords, LibrarySnapshot, SessionReportSnapshot,
};
use serde::Serialize;
use serde_json::json;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub const SESSION_REPORT_SCHEMA: &str = "jlr-scanner.session-report";
pub const SESSION_REPORT_SCHEMA_VERSION: u32 = 1;

/// A session is either on the bench or on a real adapter, never both.
pub const SESSION_MODE_BENCH: &str = "bench";
pub const SESSION_MODE_REAL: &str = "real";

/// Three of the bundle's fields: what the car remembers of its past, the
/// readings of what the airbags' module remembers of crashes, and how many of
/// these that hold one were left out of a file.
const CAR_PASTS: &str = "car_pasts";
const CRASH_RECORDS: &str = "crash_records";
const CRASHES_LEFT_OUT: &str = "crash_records_left_out";

/// How many answers about the voltage at the connector a bundle keeps.
pub const ADAPTER_VOLTAGE_READS_KEPT: usize = 5_000;
/// Each is another word than the one before it: no session has so many.
const IGNITION_READS_KEPT: usize = 500;

/// One thing the session recorded: its own JSON, on one line. It is kept as
/// text because it never changes again, and the session is written to its file
/// over and over while a check runs (2026-12-17).
type Record = Arc<str>;

pub struct SessionReportService {
    started_unix_ms: u128,
    captures: Vec<Record>,
    module_reads: Vec<Record>,
    calibration_reads: Vec<Record>,
    /// Legislated OBD-II reads (ADR-0022, decision 7).
    standard_obd_reads: Vec<Record>,
    /// Live read runs, each with its own series (ADR-0022).
    live_read_runs: Vec<Record>,
    /// Mileage surveys: every module's answer side by side (ADR-0024).
    mileage_surveys: Vec<Record>,
    /// What the modules keep with their fault codes (`ADR-0052`).
    fault_records: Vec<Record>,
    /// Checks of the stop-start system (`ADR-0055`).
    stop_start_checks: Vec<Record>,
    /// Checks for misfires by cylinder (`ADR-0056`).
    misfire_checks: Vec<Record>,
    /// Checks of what the automatic gearbox has learned (`ADR-0057`).
    gearbox_checks: Vec<Record>,
    /// Checks of whether its gears engage and hold (`ADR-0057`).
    gears_checks: Vec<Record>,
    /// Checks of the mixture the engine burns (`ADR-0058`).
    fuel_trim_checks: Vec<Record>,
    /// Checks of the timing chain (`ADR-0067`).
    timing_chain_checks: Vec<Record>,
    /// Checks of the exhaust fluid, and the drives after them (`ADR-0059`).
    adblue_checks: Vec<Record>,
    /// Readings of what the airbags' module remembers of crashes (`ADR-0060`).
    crash_records: Vec<Record>,
    /// Those of them that hold a crash: how somebody drove before it, and what
    /// it did to them.
    crashes: Vec<Record>,
    /// Readings of what set the alarm off (`ADR-0065`).
    alarm_memories: Vec<Record>,
    /// And of the modes for rough ground (`ADR-0068`).
    terrain_modes: Vec<Record>,
    /// What the car remembers of its past (`ADR-0062`), and the same without
    /// what a module says of a crash.
    car_pasts: Vec<Record>,
    pasts_without_crashes: Vec<Record>,
    /// What modules answered beyond SDD's list for the car (`ADR-0064`).
    beyond_reads: Vec<Record>,
    /// Module passports: what each module says it is (ADR-0027).
    module_passports: Vec<Record>,
    /// Configuration reads: the car's configuration as its modules hold it
    /// (ADR-0028).
    ccf_reads: Vec<Record>,
    /// Battery readings (ADR-0030).
    battery_reads: Vec<Record>,
    /// Clears of fault codes (`ADR-0036`): the first records of an operation
    /// that changed what a module holds, each with what it erased.
    dtc_clears: Vec<Record>,
    /// Runs of a routine a module declares (`ADR-0036`, step 2), each with
    /// every exchange and the result as the module wrote it.
    routine_runs: Vec<Record>,
    /// The modules behind a gateway (ADR-0036, amendment of 2026-12-17), one
    /// record per run with every exchange of it.
    sub_network_reads: Vec<Record>,
    /// The searches for the car's number (ADR-0049), each with who was asked.
    car_identifications: Vec<Record>,
    /// The voltage at the connector, each answer the adapter gave
    /// (ADR-0030, amended 2026-11-15). Not a record of the car: it never
    /// makes a report available by itself, and the intake ignores it.
    adapter_voltage_reads: Vec<Record>,
    /// How the car's ignition stood, each time it was another than before
    /// (`ADR-0063`). It makes no report available by itself either.
    ignition_reads: Vec<Record>,
    /// The service mode switched on and off, and every start or clear that
    /// was refused before anything was sent, with the reason: a tester's
    /// file of 2026-12-10 held no self test and could not say whether one
    /// had been tried. Not a record of the car: it never makes a report
    /// available by itself.
    service_events: Vec<Record>,
    /// The service mode (`ADR-0036`): on for this session after the person's
    /// consent, off on every start and every new session, never remembered.
    service_mode: bool,
    mode: Option<String>,
    /// The bench scenario this session was connected on (ADR-0020), so the
    /// bundle can say which picture it holds even after the bench is gone.
    bench_scenario: Option<u32>,
    /// The application whose session this is. Two of them stand on one
    /// computer over one core (`ADR-0047`), and a tester's file has to say
    /// which of them read the car (2026-12-26).
    application: &'static str,
}

impl SessionReportService {
    pub fn new() -> Self {
        Self::of("ProwlOne")
    }

    /// A session of the application so named.
    pub fn of(application: &'static str) -> Self {
        Self {
            started_unix_ms: unix_ms(),
            captures: Vec::new(),
            module_reads: Vec::new(),
            calibration_reads: Vec::new(),
            standard_obd_reads: Vec::new(),
            live_read_runs: Vec::new(),
            mileage_surveys: Vec::new(),
            fault_records: Vec::new(),
            stop_start_checks: Vec::new(),
            misfire_checks: Vec::new(),
            gearbox_checks: Vec::new(),
            gears_checks: Vec::new(),
            fuel_trim_checks: Vec::new(),
            timing_chain_checks: Vec::new(),
            adblue_checks: Vec::new(),
            crash_records: Vec::new(),
            crashes: Vec::new(),
            alarm_memories: Vec::new(),
            terrain_modes: Vec::new(),
            car_pasts: Vec::new(),
            pasts_without_crashes: Vec::new(),
            beyond_reads: Vec::new(),
            module_passports: Vec::new(),
            ccf_reads: Vec::new(),
            battery_reads: Vec::new(),
            dtc_clears: Vec::new(),
            routine_runs: Vec::new(),
            sub_network_reads: Vec::new(),
            car_identifications: Vec::new(),
            adapter_voltage_reads: Vec::new(),
            ignition_reads: Vec::new(),
            service_events: Vec::new(),
            service_mode: false,
            mode: None,
            bench_scenario: None,
            application,
        }
    }

    /// Switch the service mode for this session (`ADR-0036`, decision 2).
    pub fn set_service_mode(&mut self, on: bool) {
        if self.service_mode != on {
            let event = json!({
                "at_unix_ms": unix_ms(),
                "event": if on { "SERVICE_MODE_ON" } else { "SERVICE_MODE_OFF" },
            });
            self.service_events.push(event.to_string().into());
        }
        self.service_mode = on;
    }

    /// A service operation refused before anything was sent: which one, of
    /// which module, and the reason in the application's own words.
    pub fn add_service_refusal(&mut self, operation: &str, ecu_family: &str, reason: &str) {
        let event = json!({
            "at_unix_ms": unix_ms(),
            "event": "REFUSED",
            "operation": operation,
            "ecu_family": ecu_family,
            "reason": reason,
        });
        self.service_events.push(event.to_string().into());
    }

    /// A run of a service operation that begins, and on what: should the
    /// computer die on the way, the file still says that it was begun.
    pub fn add_service_start(&mut self, operation: &str, on: &str) {
        let event = json!({
            "at_unix_ms": unix_ms(),
            "event": "STARTED",
            "operation": operation,
            "on": on,
        });
        self.service_events.push(event.to_string().into());
    }

    /// Whether the operations of stage 2 may be offered in this session.
    pub fn service_mode(&self) -> bool {
        self.service_mode
    }

    /// Whether a record of `wanted` kind may join this session: yes while
    /// it is empty or already of that kind (ADR-0020).
    pub fn accepts(&self, wanted: &str) -> bool {
        !self.snapshot().report_available || self.mode.as_deref() == Some(wanted)
    }

    pub fn set_mode(&mut self, mode: &str) {
        self.mode = Some(mode.to_string());
        if mode != SESSION_MODE_BENCH {
            self.bench_scenario = None;
        }
    }

    /// The scenario the bench answered on, kept for the bundle.
    pub fn set_bench_scenario(&mut self, scenario: u32) {
        self.bench_scenario = Some(scenario);
    }

    /// Whether this session is on the bench, in which case nothing it holds
    /// may be written to disk.
    /// When the session began: its file is named by it, and the history
    /// leaves it out by it.
    pub fn started_unix_ms(&self) -> u128 {
        self.started_unix_ms
    }

    pub fn is_bench(&self) -> bool {
        self.mode.as_deref() == Some(SESSION_MODE_BENCH)
    }

    pub fn snapshot(&self) -> SessionReportSnapshot {
        let total = self.captures.len()
            + self.module_reads.len()
            + self.calibration_reads.len()
            + self.standard_obd_reads.len()
            + self.live_read_runs.len()
            + self.mileage_surveys.len()
            + self.module_passports.len()
            + self.ccf_reads.len()
            + self.battery_reads.len()
            + self.dtc_clears.len()
            + self.routine_runs.len()
            + self.sub_network_reads.len()
            + self.stop_start_checks.len()
            + self.misfire_checks.len()
            + self.gearbox_checks.len()
            + self.gears_checks.len()
            + self.fuel_trim_checks.len()
            + self.timing_chain_checks.len()
            + self.adblue_checks.len()
            + self.crash_records.len()
            + self.crashes.len()
            + self.alarm_memories.len()
            + self.terrain_modes.len()
            + self.car_pasts.len()
            + self.beyond_reads.len()
            + self.car_identifications.len();
        SessionReportSnapshot {
            captures: self.captures.len() as u32,
            module_reads: self.module_reads.len() as u32,
            calibration_reads: self.calibration_reads.len() as u32,
            standard_obd_reads: self.standard_obd_reads.len() as u32,
            live_read_runs: self.live_read_runs.len() as u32,
            mileage_surveys: self.mileage_surveys.len() as u32,
            module_passports: self.module_passports.len() as u32,
            ccf_reads: self.ccf_reads.len() as u32,
            battery_reads: self.battery_reads.len() as u32,
            dtc_clears: self.dtc_clears.len() as u32,
            routine_runs: self.routine_runs.len() as u32,
            sub_network_reads: self.sub_network_reads.len() as u32,
            crashes: self.crashes.len() as u32,
            car_identifications: self.car_identifications.len() as u32,
            service_mode: self.service_mode,
            report_available: total > 0,
            mode: self.mode.clone(),
        }
    }

    pub fn add_capture(&mut self, json: &str) -> Result<(), String> {
        self.captures.push(record(json)?);
        Ok(())
    }

    pub fn add_module_read(&mut self, json: &str) -> Result<(), String> {
        self.module_reads.push(record(json)?);
        Ok(())
    }

    pub fn add_standard_obd_read(&mut self, json: &str) -> Result<(), String> {
        self.standard_obd_reads.push(record(json)?);
        Ok(())
    }

    /// One whole run of live reading, series and all (ADR-0022).
    pub fn add_live_read_run(&mut self, json: &str) -> Result<(), String> {
        self.live_read_runs.push(record(json)?);
        Ok(())
    }

    /// One whole mileage survey, every module's answer (ADR-0024).
    pub fn add_mileage_survey(&mut self, json: &str) -> Result<(), String> {
        self.mileage_surveys.push(record(json)?);
        Ok(())
    }

    /// One asking of what the modules keep with their codes (`ADR-0052`). The
    /// codes it is about are records of their own, so it is never alone.
    pub fn add_fault_records(&mut self, json: &str) -> Result<(), String> {
        self.fault_records.push(record(json)?);
        Ok(())
    }

    /// One check of what the automatic gearbox has learned (`ADR-0057`).
    pub fn add_gearbox_check(&mut self, json: &str) -> Result<(), String> {
        self.gearbox_checks.push(record(json)?);
        Ok(())
    }

    /// One check of whether its gears engage and hold (`ADR-0057`).
    pub fn add_gears_check(&mut self, json: &str) -> Result<(), String> {
        self.gears_checks.push(record(json)?);
        Ok(())
    }

    /// One check of the mixture the engine burns (`ADR-0058`).
    pub fn add_fuel_trim_check(&mut self, json: &str) -> Result<(), String> {
        self.fuel_trim_checks.push(record(json)?);
        Ok(())
    }

    /// One check of the timing chain (`ADR-0067`).
    pub fn add_timing_chain_check(&mut self, json: &str) -> Result<(), String> {
        self.timing_chain_checks.push(record(json)?);
        Ok(())
    }

    /// One check of the exhaust fluid, or a drive after it (`ADR-0059`).
    pub fn add_adblue_check(&mut self, json: &str) -> Result<(), String> {
        self.adblue_checks.push(record(json)?);
        Ok(())
    }

    /// One reading of what the airbags' module remembers (`ADR-0060`). It is
    /// kept with the crashes unless it is sure to hold none.
    pub fn add_crash_record(&mut self, json: &str) -> Result<(), String> {
        #[derive(serde::Deserialize)]
        struct Reading {
            told: CrashRecords,
        }
        let holds_none = |read: &CrashRecordRead| {
            matches!(
                read,
                CrashRecordRead::Nothing | CrashRecordRead::Refused | CrashRecordRead::NoAnswer
            )
        };
        let reading = serde_json::from_str::<Reading>(json);
        match reading.is_ok_and(|one| one.told.records.iter().all(holds_none)) {
            true => self.crash_records.push(record(json)?),
            false => self.crashes.push(record(json)?),
        }
        Ok(())
    }

    /// One reading of what set the alarm off (`ADR-0065`).
    pub fn add_alarm_memory(&mut self, json: &str) -> Result<(), String> {
        self.alarm_memories.push(record(json)?);
        Ok(())
    }

    /// One reading of how far the car was driven in each of its modes for
    /// rough ground (`ADR-0068`).
    pub fn add_terrain_modes(&mut self, json: &str) -> Result<(), String> {
        self.terrain_modes.push(record(json)?);
        Ok(())
    }

    /// One asking of the car's past (`ADR-0062`): as it was, and as it goes
    /// into a file that is sent without a word on crashes.
    pub fn add_car_past(&mut self, whole: &str, without_crashes: &str) -> Result<(), String> {
        let without_crashes = record(without_crashes)?;
        self.car_pasts.push(record(whole)?);
        self.pasts_without_crashes.push(without_crashes);
        Ok(())
    }

    /// One check for misfires by cylinder (`ADR-0056`).
    pub fn add_misfire_check(&mut self, json: &str) -> Result<(), String> {
        self.misfire_checks.push(record(json)?);
        Ok(())
    }

    /// One check of the stop-start system (`ADR-0055`): like the asking above
    /// it follows the reading of the codes, and is never alone.
    pub fn add_stop_start_check(&mut self, json: &str) -> Result<(), String> {
        self.stop_start_checks.push(record(json)?);
        Ok(())
    }

    /// What one module answered beyond its list, every question with it
    /// (`ADR-0064`).
    pub fn add_beyond_read(&mut self, json: &str) -> Result<(), String> {
        self.beyond_reads.push(record(json)?);
        Ok(())
    }

    /// One whole module passport run, every identifier's text (ADR-0027).
    pub fn add_module_passport(&mut self, json: &str) -> Result<(), String> {
        self.module_passports.push(record(json)?);
        Ok(())
    }

    /// One whole configuration read, every block of every module (ADR-0028).
    pub fn add_ccf_read(&mut self, json: &str) -> Result<(), String> {
        self.ccf_reads.push(record(json)?);
        Ok(())
    }

    /// One search for the car's number, the silent addresses with it
    /// (ADR-0049).
    pub fn add_car_identification(&mut self, json: &str) -> Result<(), String> {
        self.car_identifications.push(record(json)?);
        Ok(())
    }

    /// One reading of the battery. One said anew, once the car's configuration
    /// was read (ADR-0030, amended 2026-12-26), takes the place it had.
    pub fn add_battery_read(&mut self, json: &str) -> Result<(), String> {
        #[derive(serde::Deserialize)]
        struct Named {
            battery_read_id: Option<String>,
        }
        let id = |json: &str| {
            serde_json::from_str::<Named>(json)
                .ok()
                .and_then(|named| named.battery_read_id)
        };
        let read = record(json)?;
        let its = id(&read);
        match self
            .battery_reads
            .iter_mut()
            .find(|kept| its.is_some() && id(kept) == its)
        {
            Some(kept) => *kept = read,
            None => self.battery_reads.push(read),
        }
        Ok(())
    }

    /// One clear of a module's fault codes, with what it erased (`ADR-0036`).
    pub fn add_dtc_clear(&mut self, json: &str) -> Result<(), String> {
        self.dtc_clears.push(record(json)?);
        Ok(())
    }

    /// One run of a routine, with every exchange and its result (`ADR-0036`, step 2).
    /// One answer about the voltage at the connector. The oldest are let go
    /// past `ADAPTER_VOLTAGE_READS_KEPT`: a reading every five seconds is a
    /// few thousand in an afternoon.
    pub fn add_adapter_voltage_read(&mut self, json: &str) -> Result<(), String> {
        self.adapter_voltage_reads.push(record(json)?);
        if self.adapter_voltage_reads.len() > ADAPTER_VOLTAGE_READS_KEPT {
            let excess = self.adapter_voltage_reads.len() - ADAPTER_VOLTAGE_READS_KEPT;
            self.adapter_voltage_reads.drain(..excess);
        }
        Ok(())
    }

    pub fn add_ignition_read(&mut self, json: &str) -> Result<(), String> {
        if self.ignition_reads.len() < IGNITION_READS_KEPT {
            self.ignition_reads.push(record(json)?);
        }
        Ok(())
    }

    pub fn add_routine_run(&mut self, json: &str) -> Result<(), String> {
        self.routine_runs.push(record(json)?);
        Ok(())
    }

    pub fn add_sub_network_read(&mut self, json: &str) -> Result<(), String> {
        self.sub_network_reads.push(record(json)?);
        Ok(())
    }

    pub fn add_calibration_read(&mut self, json: &str) -> Result<(), String> {
        self.calibration_reads.push(record(json)?);
        Ok(())
    }

    /// The whole session ready to be written, or why there is nothing to
    /// write. `survey` is the survey's own JSON.
    pub fn bundle(
        &self,
        adapter: &AdapterSnapshot,
        library: &LibrarySnapshot,
        survey: Option<Record>,
    ) -> Result<SessionBundle, String> {
        if !self.snapshot().report_available {
            return Err("Nothing has been recorded in this session yet.".into());
        }
        Ok(SessionBundle {
            started_unix_ms: self.started_unix_ms,
            fields: vec![
                ("schema", one(SESSION_REPORT_SCHEMA)?),
                ("schema_version", one(&SESSION_REPORT_SCHEMA_VERSION)?),
                ("application", one(self.application)?),
                ("application_version", one(env!("CARGO_PKG_VERSION"))?),
                ("application_build", one(build_id())?),
                (
                    "session_mode",
                    one(self.mode.as_deref().unwrap_or(SESSION_MODE_REAL))?,
                ),
                // Which picture the bench painted: null for a real session,
                // and for a bench one the number that reproduces exactly
                // these codes from the same library.
                ("bench_scenario", one(&self.bench_scenario)?),
                ("session_started_unix_ms", one(&self.started_unix_ms)?),
                ("saved_unix_ms", one(&unix_ms())?),
                (
                    "validation",
                    one("session bundle; every item carries its own validation state and none is vehicle-confirmed by being here")?,
                ),
                ("adapter", one(adapter)?),
                ("library", one(library)?),
                ("survey", Field::One(survey.unwrap_or_else(|| "null".into()))),
                ("car_identifications", many(&self.car_identifications)),
                ("captures", many(&self.captures)),
                ("module_reads", many(&self.module_reads)),
                ("calibration_reads", many(&self.calibration_reads)),
                ("standard_obd_reads", many(&self.standard_obd_reads)),
                ("live_read_runs", many(&self.live_read_runs)),
                ("mileage_surveys", many(&self.mileage_surveys)),
                ("fault_records", many(&self.fault_records)),
                ("stop_start_checks", many(&self.stop_start_checks)),
                ("misfire_checks", many(&self.misfire_checks)),
                ("gearbox_checks", many(&self.gearbox_checks)),
                ("gears_checks", many(&self.gears_checks)),
                ("fuel_trim_checks", many(&self.fuel_trim_checks)),
                ("timing_chain_checks", many(&self.timing_chain_checks)),
                ("adblue_checks", many(&self.adblue_checks)),
                (
                    CRASH_RECORDS,
                    many(&[&self.crash_records[..], &self.crashes].concat()),
                ),
                (CRASHES_LEFT_OUT, one(&0)?),
                ("alarm_memories", many(&self.alarm_memories)),
                ("terrain_modes", many(&self.terrain_modes)),
                (CAR_PASTS, many(&self.car_pasts)),
                ("beyond_reads", many(&self.beyond_reads)),
                ("module_passports", many(&self.module_passports)),
                ("ccf_reads", many(&self.ccf_reads)),
                ("battery_reads", many(&self.battery_reads)),
                ("dtc_clears", many(&self.dtc_clears)),
                ("routine_runs", many(&self.routine_runs)),
                ("sub_network_reads", many(&self.sub_network_reads)),
                ("service_mode", one(&self.service_mode)?),
                ("service_events", many(&self.service_events)),
                ("adapter_voltage_reads", many(&self.adapter_voltage_reads)),
                ("ignition_reads", many(&self.ignition_reads)),
            ],
        })
    }

    /// The same without the crashes, and with how many of them are left out:
    /// for a file that is to be sent.
    pub fn without_crashes(&self, mut whole: SessionBundle) -> Result<SessionBundle, String> {
        for (name, field) in &mut whole.fields {
            match *name {
                CRASH_RECORDS => *field = many(&self.crash_records),
                CRASHES_LEFT_OUT => *field = one(&self.crashes.len())?,
                CAR_PASTS => *field = many(&self.pasts_without_crashes),
                _ => {}
            }
        }
        Ok(whole)
    }
}

/// The session as it goes into its file. The records in it are the ones the
/// session keeps, shared and not copied, so putting it together takes no time
/// worth the name and it is written with the session let go: no module's
/// answer waits for a file.
pub struct SessionBundle {
    started_unix_ms: u128,
    fields: Vec<(&'static str, Field)>,
}

enum Field {
    One(Record),
    /// A list, each record on a line of its own.
    Many(Vec<Record>),
}

fn one(value: &(impl Serialize + ?Sized)) -> Result<Field, String> {
    serde_json::to_string(value)
        .map(|json| Field::One(json.into()))
        .map_err(|error| error.to_string())
}

fn many(records: &[Record]) -> Field {
    Field::Many(records.to_vec())
}

impl SessionBundle {
    /// The name its file goes by.
    pub fn file_name(&self) -> String {
        session_file_name(self.started_unix_ms)
    }

    /// The bundle as one JSON document, a field to a line.
    pub fn write_to(&self, out: &mut dyn Write) -> std::io::Result<()> {
        out.write_all(b"{")?;
        for (index, (name, field)) in self.fields.iter().enumerate() {
            let comma = if index == 0 { "" } else { "," };
            write!(out, "{comma}\n\"{name}\":")?;
            match field {
                Field::One(json) => out.write_all(json.as_bytes())?,
                Field::Many(records) => {
                    out.write_all(b"[")?;
                    for (index, record) in records.iter().enumerate() {
                        out.write_all(if index == 0 { b"\n" } else { b",\n" })?;
                        out.write_all(record.as_bytes())?;
                    }
                    out.write_all(b"]")?;
                }
            }
        }
        out.write_all(b"\n}\n")
    }

    /// The same as text, for the window: the person saves or prints it.
    pub fn to_json(&self) -> Result<String, String> {
        let mut json = Vec::new();
        self.write_to(&mut json)
            .map_err(|error| error.to_string())?;
        String::from_utf8(json).map_err(|error| error.to_string())
    }
}

impl Default for SessionReportService {
    fn default() -> Self {
        Self::new()
    }
}

/// The folder the application keeps its own copy of every session in:
/// `ProwlOne` inside the folder the caller names (Downloads, where the save
/// dialog opens too).
pub fn autosave_folder(base: &Path) -> PathBuf {
    base.join("ProwlOne")
}

/// The name a session's file goes by: the moment the session began.
pub fn session_file_name(started_unix_ms: u128) -> String {
    format!("prowlone-session-{started_unix_ms}.json")
}

/// Where a session's own copy lives: one file per session, named by the
/// moment the session began, so every write replaces the last.
pub fn autosave_path(base: &Path, started_unix_ms: u128) -> PathBuf {
    autosave_folder(base).join(session_file_name(started_unix_ms))
}

/// Write the session's copy of itself. On 2026-12-03 a tester's laptop shut
/// down instead of hibernating and a whole session went with it, because
/// the report lived in the running application until the button was
/// pressed. Now the shell writes the bundle after every recorded operation:
/// to a temporary file first, then into place, so a crash mid-write leaves
/// the last complete copy and not half a file. Resolves to the path written.
pub fn write_autosave(base: &Path, bundle: &SessionBundle) -> Result<PathBuf, String> {
    let folder = autosave_folder(base);
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("could not create {}: {error}", folder.display()))?;
    let path = autosave_path(base, bundle.started_unix_ms);
    write_whole(&path, bundle)?;
    Ok(path)
}

/// A session's file, written to a temporary one first and then into place:
/// what stands under its name is the whole of it or the last whole one.
pub fn write_whole(path: &Path, bundle: &SessionBundle) -> Result<(), String> {
    let staging = path.with_extension("json.part");
    std::fs::File::create(&staging)
        .and_then(|file| {
            let mut file = BufWriter::new(file);
            bundle.write_to(&mut file)?;
            file.flush()
        })
        .map_err(|error| format!("could not write {}: {error}", staging.display()))?;
    std::fs::rename(&staging, path)
        .map_err(|error| format!("could not replace {}: {error}", path.display()))
}

/// A record as it is kept: checked to be JSON, and its line breaks and
/// indents, which are for a person's eye, left out.
fn record(json: &str) -> Result<Record, String> {
    serde_json::from_str::<serde::de::IgnoredAny>(json)
        .map_err(|error| format!("report is not JSON: {error}"))?;
    let mut line = String::with_capacity(json.len());
    let (mut quoted, mut escaped) = (false, false);
    for character in json.chars() {
        if quoted {
            line.push(character);
            match character {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => quoted = false,
                _ => {}
            }
        } else if !character.is_ascii_whitespace() {
            quoted = character == '"';
            line.push(character);
        }
    }
    Ok(line.into())
}

fn unix_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or(0)
}

/// The commit CI built, seven characters, or "local" for a build made by
/// hand; set through `JLR_BUILD_SHA` at compile time. With the version it
/// names the build a report came from.
fn build_id() -> &'static str {
    match option_env!("JLR_BUILD_SHA") {
        Some(sha) if sha.len() >= 7 => &sha[..7],
        Some(sha) => sha,
        None => "local",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_contracts::AdapterSnapshot;
    use serde_json::Value;

    fn bundle_of(service: &SessionReportService) -> SessionBundle {
        service
            .bundle(
                &AdapterSnapshot::default(),
                &LibrarySnapshot::default(),
                None,
            )
            .unwrap()
    }

    #[test]
    fn the_autosave_is_one_file_per_session_replaced_on_every_write() {
        let base = std::env::temp_dir().join(format!("prowlone-autosave-test-{}", unix_ms()));
        let mut service = SessionReportService {
            started_unix_ms: 1_796_281_506_891,
            ..SessionReportService::new()
        };
        let reads_in = |path: &Path| {
            let written: Value =
                serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            written["module_reads"].as_array().unwrap().len()
        };
        service.add_module_read(r#"{"session":"read-1"}"#).unwrap();
        let first = write_autosave(&base, &bundle_of(&service)).unwrap();
        assert_eq!(
            first,
            base.join("ProwlOne")
                .join("prowlone-session-1796281506891.json")
        );
        assert_eq!(reads_in(&first), 1);
        service.add_module_read(r#"{"session":"read-2"}"#).unwrap();
        let second = write_autosave(&base, &bundle_of(&service)).unwrap();
        assert_eq!(first, second);
        assert_eq!(reads_in(&second), 2);
        assert!(
            !first.with_extension("json.part").exists(),
            "no staging file is left behind"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn an_empty_session_has_no_report_and_says_so() {
        let service = SessionReportService::new();
        assert!(!service.snapshot().report_available);
        let error = service
            .bundle(
                &AdapterSnapshot::default(),
                &LibrarySnapshot::default(),
                None,
            )
            .err()
            .unwrap();
        assert!(error.contains("Nothing has been recorded"));
    }

    /// A file with no self test in it says whether one was tried: the mode
    /// switched on, the start refused and why. None of it makes a report of
    /// a session in which nothing was read.
    #[test]
    fn the_service_mode_and_a_refused_start_are_on_the_record() {
        let mut service = SessionReportService::new();
        service.set_service_mode(true);
        service.set_service_mode(true);
        service.add_service_refusal("ROUTINE", "SYNTHMOD", "a routine is already running");
        assert!(!service.snapshot().report_available);

        service
            .add_module_read(r#"{"session":"read-1","dtcs":[]}"#)
            .unwrap();
        let json = bundle_of(&service).to_json().unwrap();
        let bundle: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(bundle["service_mode"], true);
        let events = bundle["service_events"].as_array().unwrap();
        assert_eq!(events.len(), 2, "a switch that changes nothing is none");
        assert_eq!(events[0]["event"], "SERVICE_MODE_ON");
        assert_eq!(events[1]["event"], "REFUSED");
        assert_eq!(events[1]["ecu_family"], "SYNTHMOD");
        assert_eq!(events[1]["reason"], "a routine is already running");
    }

    #[test]
    fn recorded_items_are_counted_and_bundled_verbatim() {
        let mut service = SessionReportService::new();
        service
            .add_capture(r#"{"name":"cap-1","frames":3}"#)
            .unwrap();
        service
            .add_module_read(r#"{"session":"read-1","dtcs":[]}"#)
            .unwrap();
        assert!(service.add_calibration_read("not json").is_err());

        let snapshot = service.snapshot();
        assert_eq!(snapshot.captures, 1);
        assert_eq!(snapshot.module_reads, 1);
        assert_eq!(snapshot.calibration_reads, 0);
        assert!(snapshot.report_available);

        let json = bundle_of(&service).to_json().unwrap();
        let bundle: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(bundle["schema"], SESSION_REPORT_SCHEMA);
        assert_eq!(bundle["captures"][0]["name"], "cap-1");
        assert_eq!(bundle["module_reads"][0]["session"], "read-1");
        assert!(bundle["survey"].is_null());
        assert!(bundle["validation"]
            .as_str()
            .unwrap()
            .contains("none is vehicle-confirmed"));
    }

    /// A person's indents are left out of a record as it is kept; nothing
    /// inside a string is.
    #[test]
    fn a_record_is_kept_on_one_line_and_says_the_same() {
        let written = "{\n  \"name\" : \"two  spaces, a \\\"quote\\\" and a \\\\\",\r\n\t\"list\": [ 1, 2 ],\n  \"line\": \"a\\nb\"\n}";
        let kept = record(written).unwrap();
        assert!(!kept.contains('\n') && !kept.contains("\": "));
        assert_eq!(
            serde_json::from_str::<Value>(&kept).unwrap(),
            serde_json::from_str::<Value>(written).unwrap()
        );
        assert!(record("not json").is_err());
    }

    /// The file is written every ten seconds of a check. Until 2026-12-17
    /// each time copied every record and built its text again, 1.7 MB of it,
    /// with the session held; now the records in it are the session's own.
    #[test]
    fn a_bundle_shares_the_records_and_builds_none_again() {
        let mut service = SessionReportService::new();
        service.add_ccf_read(r#"{"ccf_read_id":"ccf-1"}"#).unwrap();
        service.add_module_read(r#"{"session":"read-1"}"#).unwrap();
        let records = |bundle: &SessionBundle, wanted: &str| {
            let (_, field) = bundle
                .fields
                .iter()
                .find(|(name, _)| *name == wanted)
                .unwrap();
            match field {
                Field::Many(records) => records.clone(),
                Field::One(_) => panic!("{wanted} is a list"),
            }
        };
        let first = bundle_of(&service);
        service.add_module_read(r#"{"session":"read-2"}"#).unwrap();
        let second = bundle_of(&service);
        assert!(Arc::ptr_eq(
            &records(&first, "ccf_reads")[0],
            &records(&second, "ccf_reads")[0]
        ));
        assert_eq!(records(&first, "module_reads").len(), 1);
        assert_eq!(records(&second, "module_reads").len(), 2);
    }

    /// The names a session's file has had since 1.2.15 and before, which the
    /// intake, the readable report and the owner's tools read it by.
    #[test]
    fn the_bundle_has_every_field_it_always_had() {
        let mut service = SessionReportService::new();
        for add in [
            SessionReportService::add_capture,
            SessionReportService::add_module_read,
            SessionReportService::add_calibration_read,
            SessionReportService::add_standard_obd_read,
            SessionReportService::add_live_read_run,
            SessionReportService::add_mileage_survey,
            SessionReportService::add_fault_records,
            SessionReportService::add_stop_start_check,
            SessionReportService::add_misfire_check,
            SessionReportService::add_gearbox_check,
            SessionReportService::add_gears_check,
            SessionReportService::add_fuel_trim_check,
            SessionReportService::add_timing_chain_check,
            SessionReportService::add_adblue_check,
            SessionReportService::add_crash_record,
            SessionReportService::add_alarm_memory,
            SessionReportService::add_terrain_modes,
            SessionReportService::add_beyond_read,
            SessionReportService::add_module_passport,
            SessionReportService::add_ccf_read,
            SessionReportService::add_battery_read,
            SessionReportService::add_dtc_clear,
            SessionReportService::add_routine_run,
            SessionReportService::add_sub_network_read,
            SessionReportService::add_car_identification,
            SessionReportService::add_adapter_voltage_read,
            SessionReportService::add_ignition_read,
        ] {
            add(&mut service, "{ \"one\": 1 }").unwrap();
        }
        service.add_car_past("{}", "{}").unwrap();
        service.set_service_mode(true);
        let written: Value = serde_json::from_str(&bundle_of(&service).to_json().unwrap()).unwrap();
        let mut lists = Vec::new();
        let mut others = Vec::new();
        for (name, value) in written.as_object().unwrap() {
            match value.as_array() {
                Some(list) => {
                    assert_eq!(list.len(), 1, "{name}");
                    lists.push(name.as_str());
                }
                None => others.push(name.as_str()),
            }
        }
        assert_eq!(
            lists,
            [
                "adapter_voltage_reads",
                "adblue_checks",
                "alarm_memories",
                "battery_reads",
                "beyond_reads",
                "calibration_reads",
                "captures",
                "car_identifications",
                "car_pasts",
                "ccf_reads",
                "crash_records",
                "dtc_clears",
                "fault_records",
                "fuel_trim_checks",
                "gearbox_checks",
                "gears_checks",
                "ignition_reads",
                "live_read_runs",
                "mileage_surveys",
                "misfire_checks",
                "module_passports",
                "module_reads",
                "routine_runs",
                "service_events",
                "standard_obd_reads",
                "stop_start_checks",
                "sub_network_reads",
                "terrain_modes",
                "timing_chain_checks",
            ]
        );
        assert_eq!(
            others,
            [
                "adapter",
                "application",
                "application_build",
                "application_version",
                "bench_scenario",
                "crash_records_left_out",
                "library",
                "saved_unix_ms",
                "schema",
                "schema_version",
                "service_mode",
                "session_mode",
                "session_started_unix_ms",
                "survey",
                "validation",
            ]
        );
    }
}
