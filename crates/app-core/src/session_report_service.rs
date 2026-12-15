//! One report for the whole session (F11, milestone M1).
//!
//! Every capture, module read and calibration read the shell records is kept
//! here as the JSON its own service produced, and saved together with the
//! library, the survey and the adapter as they are at the moment of saving.
//! Nothing is re-interpreted: each item carries its own validation state, and
//! the bundle says so about itself.

use app_contracts::{
    AdapterSnapshot, LibrarySnapshot, SessionReportSnapshot, VehicleSurveySnapshot,
};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const SESSION_REPORT_SCHEMA: &str = "jlr-scanner.session-report";
pub const SESSION_REPORT_SCHEMA_VERSION: u32 = 1;

/// A session is either on the bench or on a real adapter, never both.
pub const SESSION_MODE_BENCH: &str = "bench";
pub const SESSION_MODE_REAL: &str = "real";

/// How many answers about the voltage at the connector a bundle keeps.
pub const ADAPTER_VOLTAGE_READS_KEPT: usize = 5_000;

pub struct SessionReportService {
    started_unix_ms: u128,
    captures: Vec<Value>,
    module_reads: Vec<Value>,
    calibration_reads: Vec<Value>,
    /// Legislated OBD-II reads (ADR-0022, decision 7).
    standard_obd_reads: Vec<Value>,
    /// Live read runs, each with its own series (ADR-0022).
    live_read_runs: Vec<Value>,
    /// Mileage surveys: every module's answer side by side (ADR-0024).
    mileage_surveys: Vec<Value>,
    /// Module passports: what each module says it is (ADR-0027).
    module_passports: Vec<Value>,
    /// Configuration reads: the car's configuration as its modules hold it
    /// (ADR-0028).
    ccf_reads: Vec<Value>,
    /// Battery readings (ADR-0030).
    battery_reads: Vec<Value>,
    /// Clears of fault codes (`ADR-0036`): the first records of an operation
    /// that changed what a module holds, each with what it erased.
    dtc_clears: Vec<Value>,
    /// Runs of a routine a module declares (`ADR-0036`, step 2), each with
    /// every exchange and the result as the module wrote it.
    routine_runs: Vec<Value>,
    /// The voltage at the connector, each answer the adapter gave
    /// (ADR-0030, amended 2026-11-15). Not a record of the car: it never
    /// makes a report available by itself, and the intake ignores it.
    adapter_voltage_reads: Vec<Value>,
    /// The service mode switched on and off, and every start or clear that
    /// was refused before anything was sent, with the reason: a tester's
    /// file of 2026-12-10 held no self test and could not say whether one
    /// had been tried. Not a record of the car: it never makes a report
    /// available by itself.
    service_events: Vec<Value>,
    /// The service mode (`ADR-0036`): on for this session after the person's
    /// consent, off on every start and every new session, never remembered.
    service_mode: bool,
    mode: Option<String>,
    /// The bench scenario this session was connected on (ADR-0020), so the
    /// bundle can say which picture it holds even after the bench is gone.
    bench_scenario: Option<u32>,
}

impl SessionReportService {
    pub fn new() -> Self {
        Self {
            started_unix_ms: unix_ms(),
            captures: Vec::new(),
            module_reads: Vec::new(),
            calibration_reads: Vec::new(),
            standard_obd_reads: Vec::new(),
            live_read_runs: Vec::new(),
            mileage_surveys: Vec::new(),
            module_passports: Vec::new(),
            ccf_reads: Vec::new(),
            battery_reads: Vec::new(),
            dtc_clears: Vec::new(),
            routine_runs: Vec::new(),
            adapter_voltage_reads: Vec::new(),
            service_events: Vec::new(),
            service_mode: false,
            mode: None,
            bench_scenario: None,
        }
    }

    /// Switch the service mode for this session (`ADR-0036`, decision 2).
    pub fn set_service_mode(&mut self, on: bool) {
        if self.service_mode != on {
            self.service_events.push(json!({
                "at_unix_ms": unix_ms(),
                "event": if on { "SERVICE_MODE_ON" } else { "SERVICE_MODE_OFF" },
            }));
        }
        self.service_mode = on;
    }

    /// A service operation refused before anything was sent: which one, of
    /// which module, and the reason in the application's own words.
    pub fn add_service_refusal(&mut self, operation: &str, ecu_family: &str, reason: &str) {
        self.service_events.push(json!({
            "at_unix_ms": unix_ms(),
            "event": "REFUSED",
            "operation": operation,
            "ecu_family": ecu_family,
            "reason": reason,
        }));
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
    pub fn is_bench(&self) -> bool {
        self.mode.as_deref() == Some(SESSION_MODE_BENCH)
    }

    /// When this session began, the number that names its file on disk.
    pub fn started_unix_ms(&self) -> u128 {
        self.started_unix_ms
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
            + self.routine_runs.len();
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
            service_mode: self.service_mode,
            report_available: total > 0,
            mode: self.mode.clone(),
        }
    }

    pub fn add_capture(&mut self, json: &str) -> Result<(), String> {
        self.captures.push(parse(json)?);
        Ok(())
    }

    pub fn add_module_read(&mut self, json: &str) -> Result<(), String> {
        self.module_reads.push(parse(json)?);
        Ok(())
    }

    pub fn add_standard_obd_read(&mut self, json: &str) -> Result<(), String> {
        self.standard_obd_reads.push(parse(json)?);
        Ok(())
    }

    /// One whole run of live reading, series and all (ADR-0022).
    pub fn add_live_read_run(&mut self, json: &str) -> Result<(), String> {
        self.live_read_runs.push(parse(json)?);
        Ok(())
    }

    /// One whole mileage survey, every module's answer (ADR-0024).
    pub fn add_mileage_survey(&mut self, json: &str) -> Result<(), String> {
        self.mileage_surveys.push(parse(json)?);
        Ok(())
    }

    /// One whole module passport run, every identifier's text (ADR-0027).
    pub fn add_module_passport(&mut self, json: &str) -> Result<(), String> {
        self.module_passports.push(parse(json)?);
        Ok(())
    }

    /// One whole configuration read, every block of every module (ADR-0028).
    pub fn add_ccf_read(&mut self, json: &str) -> Result<(), String> {
        self.ccf_reads.push(parse(json)?);
        Ok(())
    }

    pub fn add_battery_read(&mut self, json: &str) -> Result<(), String> {
        self.battery_reads.push(parse(json)?);
        Ok(())
    }

    /// One clear of a module's fault codes, with what it erased (`ADR-0036`).
    pub fn add_dtc_clear(&mut self, json: &str) -> Result<(), String> {
        self.dtc_clears.push(parse(json)?);
        Ok(())
    }

    /// One run of a routine, with every exchange and its result (`ADR-0036`, step 2).
    /// One answer about the voltage at the connector. The oldest are let go
    /// past `ADAPTER_VOLTAGE_READS_KEPT`: a reading every five seconds is a
    /// few thousand in an afternoon.
    pub fn add_adapter_voltage_read(&mut self, json: &str) -> Result<(), String> {
        self.adapter_voltage_reads.push(parse(json)?);
        if self.adapter_voltage_reads.len() > ADAPTER_VOLTAGE_READS_KEPT {
            let excess = self.adapter_voltage_reads.len() - ADAPTER_VOLTAGE_READS_KEPT;
            self.adapter_voltage_reads.drain(..excess);
        }
        Ok(())
    }

    pub fn add_routine_run(&mut self, json: &str) -> Result<(), String> {
        self.routine_runs.push(parse(json)?);
        Ok(())
    }

    pub fn add_calibration_read(&mut self, json: &str) -> Result<(), String> {
        self.calibration_reads.push(parse(json)?);
        Ok(())
    }

    /// The whole session as one JSON document, or why there is none yet.
    pub fn report_json(
        &self,
        adapter: &AdapterSnapshot,
        library: &LibrarySnapshot,
        survey: Option<&VehicleSurveySnapshot>,
    ) -> Result<String, String> {
        if !self.snapshot().report_available {
            return Err("Nothing has been recorded in this session yet.".into());
        }
        let bundle = json!({
            "schema": SESSION_REPORT_SCHEMA,
            "schema_version": SESSION_REPORT_SCHEMA_VERSION,
            "application_version": env!("CARGO_PKG_VERSION"),
            "application_build": build_id(),
            "session_mode": self.mode.as_deref().unwrap_or(SESSION_MODE_REAL),
            // Which picture the bench painted: null for a real session, and
            // for a bench one the number that reproduces exactly these codes
            // from the same library.
            "bench_scenario": self.bench_scenario,
            "session_started_unix_ms": self.started_unix_ms,
            "saved_unix_ms": unix_ms(),
            "validation": "session bundle; every item carries its own validation state and none is vehicle-confirmed by being here",
            "adapter": adapter,
            "library": library,
            "survey": survey,
            "captures": self.captures,
            "module_reads": self.module_reads,
            "calibration_reads": self.calibration_reads,
            "standard_obd_reads": self.standard_obd_reads,
            "live_read_runs": self.live_read_runs,
            "mileage_surveys": self.mileage_surveys,
            "module_passports": self.module_passports,
            "ccf_reads": self.ccf_reads,
            "battery_reads": self.battery_reads,
            "dtc_clears": self.dtc_clears,
            "routine_runs": self.routine_runs,
            "service_mode": self.service_mode,
            "service_events": self.service_events,
            "adapter_voltage_reads": self.adapter_voltage_reads,
        });
        serde_json::to_string_pretty(&bundle).map_err(|error| error.to_string())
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

/// Where a session's own copy lives: one file per session, named by the
/// moment the session began, so every write replaces the last.
pub fn autosave_path(base: &Path, started_unix_ms: u128) -> PathBuf {
    autosave_folder(base).join(format!("prowlone-session-{started_unix_ms}.json"))
}

/// Write the session's copy of itself. On 2026-12-03 a tester's laptop shut
/// down instead of hibernating and a whole session went with it, because
/// the report lived in the running application until the button was
/// pressed. Now the shell writes the bundle after every recorded operation:
/// to a temporary file first, then into place, so a crash mid-write leaves
/// the last complete copy and not half a file. Resolves to the path written.
pub fn write_autosave(base: &Path, started_unix_ms: u128, json: &str) -> Result<PathBuf, String> {
    let folder = autosave_folder(base);
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("could not create {}: {error}", folder.display()))?;
    let path = autosave_path(base, started_unix_ms);
    let staging = path.with_extension("json.part");
    std::fs::write(&staging, json)
        .map_err(|error| format!("could not write {}: {error}", staging.display()))?;
    std::fs::rename(&staging, &path)
        .map_err(|error| format!("could not replace {}: {error}", path.display()))?;
    Ok(path)
}

fn parse(json: &str) -> Result<Value, String> {
    serde_json::from_str(json).map_err(|error| format!("report is not JSON: {error}"))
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

    #[test]
    fn the_autosave_is_one_file_per_session_replaced_on_every_write() {
        let base = std::env::temp_dir().join(format!("prowlone-autosave-test-{}", unix_ms()));
        let first = write_autosave(&base, 1_796_281_506_891, "{\"a\":1}").unwrap();
        assert_eq!(
            first,
            base.join("ProwlOne")
                .join("prowlone-session-1796281506891.json")
        );
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "{\"a\":1}");
        let second = write_autosave(&base, 1_796_281_506_891, "{\"a\":2}").unwrap();
        assert_eq!(first, second);
        assert_eq!(std::fs::read_to_string(&second).unwrap(), "{\"a\":2}");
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
            .report_json(
                &AdapterSnapshot::default(),
                &LibrarySnapshot::default(),
                None,
            )
            .unwrap_err();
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
        let json = service
            .report_json(
                &AdapterSnapshot::default(),
                &LibrarySnapshot::default(),
                None,
            )
            .unwrap();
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

        let json = service
            .report_json(
                &AdapterSnapshot::default(),
                &LibrarySnapshot::default(),
                None,
            )
            .unwrap();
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
}
