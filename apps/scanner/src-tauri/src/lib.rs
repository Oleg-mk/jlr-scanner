//! ProwlOne's shell: the platform adapter of the application (ADR-0047). The services and their
//! composition live in `app-core`; each command here answers the interface with the core's method of the
//! same name, and the shell keeps what is the platform's own - the native dialogs, the folders, the file
//! manager.

use app_contracts::{
    AdapterSnapshot, AdapterVoltageSnapshot, BatteryReadRequest, BatteryReadSnapshot,
    CaptureSnapshot, CcfReadRequest, CcfReadSnapshot, DiagnosticSnapshot, DtcClearRequest,
    DtcClearSnapshot, DtcHelpRequest, DtcHelpSnapshot, LibrarySnapshot, LiveReadRequest,
    LiveReadSnapshot, MileageSurveyRequest, MileageSurveySnapshot, ModulePassportRequest,
    ModulePassportSnapshot, ModuleReadRequest, ModuleReadSnapshot, RoutineRunRequest,
    RoutineRunSnapshot, SessionReportSnapshot, StandardObdRequest, StandardObdSnapshot,
    SubNetworkReadRequest, SubNetworkReadSnapshot, VehicleCatalogueSnapshot, VehicleContextInput,
    VehicleSurveySnapshot, VinDecodeSnapshot,
};
use app_core::AppCore;
use std::collections::BTreeMap;
use std::sync::Arc;
use tauri::State;

/// What the core answers, waited for on a thread of its own. The core's
/// methods wait - for the cable, for a file, for each other - and the window
/// has as many threads for its commands as the computer has cores: on an old
/// laptop a module being read and a report being written left none for the
/// rest (2026-12-16).
async fn at_work<T: Send + 'static>(
    core: &Arc<AppCore>,
    ask: impl FnOnce(&Arc<AppCore>) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let core = Arc::clone(core);
    tauri::async_runtime::spawn_blocking(move || ask(&core))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn get_adapter_state(core: State<'_, Arc<AppCore>>) -> Result<AdapterSnapshot, String> {
    at_work(&core, move |core| core.get_adapter_state()).await
}

#[tauri::command]
async fn get_diagnostic_state(core: State<'_, Arc<AppCore>>) -> Result<DiagnosticSnapshot, String> {
    at_work(&core, move |core| core.get_diagnostic_state()).await
}

#[tauri::command]
async fn get_diagnostic_report_json(core: State<'_, Arc<AppCore>>) -> Result<String, String> {
    at_work(&core, move |core| core.get_diagnostic_report_json()).await
}

#[tauri::command]
async fn get_parameter_names(
    core: State<'_, Arc<AppCore>>,
    language: String,
) -> Result<BTreeMap<String, String>, String> {
    at_work(&core, move |core| core.get_parameter_names(language)).await
}

#[tauri::command]
async fn get_data_library(core: State<'_, Arc<AppCore>>) -> Result<LibrarySnapshot, String> {
    at_work(&core, move |core| core.get_data_library()).await
}

#[tauri::command]
async fn get_vehicle_catalogue(
    core: State<'_, Arc<AppCore>>,
) -> Result<VehicleCatalogueSnapshot, String> {
    at_work(&core, move |core| core.get_vehicle_catalogue()).await
}

/// What is drawn live of the car's modules (ADR-0061), with nothing asked of
/// the car.
#[tauri::command]
async fn live_lists(
    core: State<'_, Arc<AppCore>>,
    request: app_contracts::LiveListsRequest,
) -> Result<app_contracts::LiveLists, String> {
    at_work(&core, move |core| core.live_lists(request)).await
}

#[tauri::command]
async fn get_generic_identifiers(
    core: State<'_, Arc<AppCore>>,
) -> Result<Vec<app_contracts::ReadableIdentifierSummary>, String> {
    at_work(&core, move |core| core.get_generic_identifiers()).await
}

#[tauri::command]
async fn decode_vin(
    core: State<'_, Arc<AppCore>>,
    vin: String,
) -> Result<VinDecodeSnapshot, String> {
    at_work(&core, move |core| core.decode_vin(vin)).await
}

#[tauri::command]
async fn get_capture_state(core: State<'_, Arc<AppCore>>) -> Result<CaptureSnapshot, String> {
    at_work(&core, move |core| core.get_capture_state()).await
}

#[tauri::command]
async fn get_capture_json(core: State<'_, Arc<AppCore>>) -> Result<String, String> {
    at_work(&core, move |core| core.get_capture_json()).await
}

#[tauri::command]
async fn get_module_read_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<ModuleReadSnapshot, String> {
    at_work(&core, move |core| core.get_module_read_state()).await
}

#[tauri::command]
async fn get_module_read_report_json(core: State<'_, Arc<AppCore>>) -> Result<String, String> {
    at_work(&core, move |core| core.get_module_read_report_json()).await
}

#[tauri::command]
async fn get_session_report_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<SessionReportSnapshot, String> {
    at_work(&core, move |core| core.get_session_report_state()).await
}

#[tauri::command]
async fn get_session_report_json(core: State<'_, Arc<AppCore>>) -> Result<String, String> {
    at_work(&core, move |core| core.get_session_report_json()).await
}

#[tauri::command]
async fn discover_adapters(core: State<'_, Arc<AppCore>>) -> Result<AdapterSnapshot, String> {
    at_work(&core, move |core| core.discover_adapters()).await
}

#[tauri::command]
async fn connect_adapter(
    core: State<'_, Arc<AppCore>>,
    port: Option<String>,
) -> Result<AdapterSnapshot, String> {
    at_work(&core, move |core| core.connect_adapter(port)).await
}

#[tauri::command]
async fn connect_bench(
    core: State<'_, Arc<AppCore>>,
    scenario: Option<u32>,
) -> Result<AdapterSnapshot, String> {
    at_work(&core, move |core| core.connect_bench(scenario)).await
}

#[tauri::command]
async fn disconnect_adapter(core: State<'_, Arc<AppCore>>) -> Result<AdapterSnapshot, String> {
    at_work(&core, move |core| core.disconnect_adapter()).await
}

#[tauri::command]
async fn read_calibration_identification(
    core: State<'_, Arc<AppCore>>,
) -> Result<DiagnosticSnapshot, String> {
    at_work(&core, move |core| core.read_calibration_identification()).await
}

#[tauri::command]
async fn load_data_library(
    core: State<'_, Arc<AppCore>>,
    directory: String,
) -> Result<LibrarySnapshot, String> {
    at_work(&core, move |core| core.load_data_library(directory)).await
}

#[tauri::command]
async fn survey_vehicle(
    core: State<'_, Arc<AppCore>>,
    context: VehicleContextInput,
) -> Result<VehicleSurveySnapshot, String> {
    at_work(&core, move |core| core.survey_vehicle(context)).await
}

#[tauri::command]
async fn capture_bus(
    core: State<'_, Arc<AppCore>>,
    route_id: String,
    seconds: u32,
    context: VehicleContextInput,
) -> Result<CaptureSnapshot, String> {
    at_work(&core, move |core| {
        core.capture_bus(route_id, seconds, context)
    })
    .await
}

#[tauri::command]
async fn read_module(
    core: State<'_, Arc<AppCore>>,
    request: ModuleReadRequest,
) -> Result<ModuleReadSnapshot, String> {
    at_work(&core, move |core| core.read_module(request)).await
}

/// SDD's help for one code, when a person opens it (ADR-0048, amended
/// 2026-12-16).
#[tauri::command]
async fn get_dtc_help(
    core: State<'_, Arc<AppCore>>,
    request: DtcHelpRequest,
) -> Result<DtcHelpSnapshot, String> {
    at_work(&core, move |core| core.get_dtc_help(request)).await
}

#[tauri::command]
async fn set_service_mode(
    core: State<'_, Arc<AppCore>>,
    on: bool,
) -> Result<SessionReportSnapshot, String> {
    at_work(&core, move |core| core.set_service_mode(on)).await
}

#[tauri::command]
async fn get_dtc_clear_state(core: State<'_, Arc<AppCore>>) -> Result<DtcClearSnapshot, String> {
    at_work(&core, move |core| core.get_dtc_clear_state()).await
}

#[tauri::command]
async fn clear_dtcs(
    core: State<'_, Arc<AppCore>>,
    request: DtcClearRequest,
) -> Result<DtcClearSnapshot, String> {
    at_work(&core, move |core| core.clear_dtcs(request)).await
}

#[tauri::command]
async fn get_standard_obd_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<StandardObdSnapshot, String> {
    at_work(&core, move |core| core.get_standard_obd_state()).await
}

#[tauri::command]
async fn read_standard_obd(
    core: State<'_, Arc<AppCore>>,
    request: StandardObdRequest,
) -> Result<StandardObdSnapshot, String> {
    at_work(&core, move |core| core.read_standard_obd(request)).await
}

#[tauri::command]
async fn live_read_csv(core: State<'_, Arc<AppCore>>) -> Result<String, String> {
    at_work(&core, move |core| core.live_read_csv()).await
}

#[tauri::command]
async fn get_live_read_state(core: State<'_, Arc<AppCore>>) -> Result<LiveReadSnapshot, String> {
    at_work(&core, move |core| core.get_live_read_state()).await
}

#[tauri::command]
async fn get_routine_run_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<RoutineRunSnapshot, String> {
    at_work(&core, move |core| core.get_routine_run_state()).await
}

#[tauri::command]
async fn start_routine_run(
    core: State<'_, Arc<AppCore>>,
    request: RoutineRunRequest,
) -> Result<RoutineRunSnapshot, String> {
    at_work(&core, move |core| core.start_routine_run(request)).await
}

#[tauri::command]
async fn stop_routine_run(core: State<'_, Arc<AppCore>>) -> Result<RoutineRunSnapshot, String> {
    at_work(&core, move |core| core.stop_routine_run()).await
}

#[tauri::command]
async fn start_live_read(
    core: State<'_, Arc<AppCore>>,
    request: LiveReadRequest,
) -> Result<LiveReadSnapshot, String> {
    at_work(&core, move |core| core.start_live_read(request)).await
}

#[tauri::command]
async fn stop_live_read(core: State<'_, Arc<AppCore>>) -> Result<LiveReadSnapshot, String> {
    at_work(&core, move |core| core.stop_live_read()).await
}

#[tauri::command]
async fn get_mileage_state(core: State<'_, Arc<AppCore>>) -> Result<MileageSurveySnapshot, String> {
    at_work(&core, move |core| core.get_mileage_state()).await
}

#[tauri::command]
async fn start_mileage_survey(
    core: State<'_, Arc<AppCore>>,
    request: MileageSurveyRequest,
) -> Result<MileageSurveySnapshot, String> {
    at_work(&core, move |core| core.start_mileage_survey(request)).await
}

#[tauri::command]
async fn finish_mileage_survey(
    core: State<'_, Arc<AppCore>>,
) -> Result<MileageSurveySnapshot, String> {
    at_work(&core, move |core| core.finish_mileage_survey()).await
}

#[tauri::command]
async fn get_sub_network_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<SubNetworkReadSnapshot, String> {
    at_work(&core, move |core| core.get_sub_network_state()).await
}

#[tauri::command]
async fn start_sub_network_read(
    core: State<'_, Arc<AppCore>>,
    request: SubNetworkReadRequest,
) -> Result<SubNetworkReadSnapshot, String> {
    at_work(&core, move |core| core.start_sub_network_read(request)).await
}

#[tauri::command]
async fn finish_sub_network_read(
    core: State<'_, Arc<AppCore>>,
) -> Result<SubNetworkReadSnapshot, String> {
    at_work(&core, move |core| core.finish_sub_network_read()).await
}

#[tauri::command]
async fn get_passport_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<ModulePassportSnapshot, String> {
    at_work(&core, move |core| core.get_passport_state()).await
}

#[tauri::command]
async fn start_module_passport(
    core: State<'_, Arc<AppCore>>,
    request: ModulePassportRequest,
) -> Result<ModulePassportSnapshot, String> {
    at_work(&core, move |core| core.start_module_passport(request)).await
}

#[tauri::command]
async fn finish_module_passport(
    core: State<'_, Arc<AppCore>>,
) -> Result<ModulePassportSnapshot, String> {
    at_work(&core, move |core| core.finish_module_passport()).await
}

#[tauri::command]
async fn get_ccf_state(core: State<'_, Arc<AppCore>>) -> Result<CcfReadSnapshot, String> {
    at_work(&core, move |core| core.get_ccf_state()).await
}

#[tauri::command]
async fn start_ccf_read(
    core: State<'_, Arc<AppCore>>,
    request: CcfReadRequest,
) -> Result<CcfReadSnapshot, String> {
    at_work(&core, move |core| core.start_ccf_read(request)).await
}

#[tauri::command]
async fn finish_ccf_read(core: State<'_, Arc<AppCore>>) -> Result<CcfReadSnapshot, String> {
    at_work(&core, move |core| core.finish_ccf_read()).await
}

#[tauri::command]
async fn read_adapter_voltage(
    core: State<'_, Arc<AppCore>>,
) -> Result<AdapterVoltageSnapshot, String> {
    at_work(&core, move |core| core.read_adapter_voltage()).await
}

#[tauri::command]
async fn get_battery_state(core: State<'_, Arc<AppCore>>) -> Result<BatteryReadSnapshot, String> {
    at_work(&core, move |core| core.get_battery_state()).await
}

#[tauri::command]
async fn start_battery_read(
    core: State<'_, Arc<AppCore>>,
    request: BatteryReadRequest,
) -> Result<BatteryReadSnapshot, String> {
    at_work(&core, move |core| core.start_battery_read(request)).await
}

#[tauri::command]
async fn finish_battery_read(core: State<'_, Arc<AppCore>>) -> Result<BatteryReadSnapshot, String> {
    at_work(&core, move |core| core.finish_battery_read()).await
}

/// The session's own copy of its report, written by the shell without a
/// dialog after every recorded operation, into `ProwlOne` under Downloads
/// (the folder the save dialog opens in). One file per session, replaced
/// on every write; see the core's `session_report_service::write_autosave`
/// for why.
/// Resolves to the path written, or `None` when there is nothing to write:
/// an empty session, or the bench, which writes nothing to disk (ADR-0020).
#[tauri::command]
async fn autosave_session_report(
    app: tauri::AppHandle,
    core: State<'_, Arc<AppCore>>,
) -> Result<Option<String>, String> {
    use tauri::Manager;
    at_work(&core, move |core| {
        core.autosave_session_report(|| {
            app.path()
                .download_dir()
                .or_else(|_| app.path().home_dir())
                .map_err(|error| format!("no folder to keep the session in: {error}"))
        })
    })
    .await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// Save text where the user chooses. The shell opens the native dialog and
/// writes the file itself; a webview's own download link is not something a
/// tester can rely on. Resolves to the path written, or `None` when the
/// dialog was cancelled.
///
/// `format` is `json` unless the caller says `csv` — an exported live
/// series (ADR-0022 §5, amended) — or `html`, the readable report
/// (ADR-0031). It picks the dialog's filter and nothing else about the
/// write changes; the bench still writes nothing.
#[tauri::command]
async fn save_text_file(
    app: tauri::AppHandle,
    core: State<'_, Arc<AppCore>>,
    suggested_name: String,
    contents: String,
    format: Option<String>,
) -> Result<Option<String>, String> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;
    // On the bench nothing is written to disk (ADR-0020): the refusal lives
    // here, in the command that writes, not in a button.
    if core.is_bench_session() {
        return Err(
            "bench session: nothing is written to disk; the report is shown on screen only".into(),
        );
    }
    let (label, extension) = match format.as_deref() {
        Some("csv") => ("CSV", "csv"),
        // The readable report (ADR-0031): one web page any browser prints.
        Some("html") => ("Web page", "html"),
        _ => ("JSON", "json"),
    };
    // The dialog opens in Downloads, not wherever the last dialog was: that
    // was the library's folder after choosing it, and a report saved there
    // stopped the library loading (the owner, 2026-11-15).
    let mut dialog = app
        .dialog()
        .file()
        .set_file_name(&suggested_name)
        .add_filter(label, &[extension]);
    if let Some(folder) = app
        .path()
        .download_dir()
        .ok()
        .or_else(|| app.path().home_dir().ok())
    {
        dialog = dialog.set_directory(folder);
    }
    let Some(chosen) = dialog.blocking_save_file() else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|error| error.to_string())?;
    // Every JSON file in the library's folder is read as a manifest, and a
    // stamped copy accepts no file it was not issued with: nothing this
    // application writes may land there.
    if let Some(parent) = path.parent() {
        if core.is_library_folder(parent) {
            return Err(format!(
                "not saved: {} is the library's folder, and a file saved there stops the library loading; choose another folder, such as Downloads",
                parent.display()
            ));
        }
    }
    std::fs::write(&path, contents)
        .map_err(|error| format!("could not write {}: {error}", path.display()))?;
    Ok(Some(path.display().to_string()))
}

/// Show a file the application has just written in the system's own file
/// manager, so it can be attached to a message (ADR-0031). Nothing is sent
/// anywhere and nothing is opened: the folder is shown with the file
/// selected. A path the application did not just write is not revealed —
/// the caller passes back what `save_text_file` returned.
#[tauri::command]
async fn reveal_in_folder(path: String) -> Result<(), String> {
    let file = std::path::Path::new(&path);
    if !file.is_file() {
        return Err(format!("{path} is not a file this application wrote"));
    }
    let result = if cfg!(target_os = "windows") {
        std::process::Command::new("explorer")
            .arg(format!("/select,{path}"))
            .spawn()
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open")
            .arg("-R")
            .arg(&path)
            .spawn()
    } else {
        let folder = file.parent().unwrap_or(file);
        std::process::Command::new("xdg-open").arg(folder).spawn()
    };
    // Windows Explorer answers with a non-zero exit code even when it
    // opens, so only a failure to start the program is an error here.
    result
        .map(|_| ())
        .map_err(|error| format!("could not show {path}: {error}"))
}

/// Start a new session once the user confirms in a native dialog: the
/// report, the survey and every capture and read of the current session are
/// dropped; the adapter connection and the loaded library stay. Resolves to
/// whether the reset happened. A repeated survey alone does not do this —
/// the report keeps accumulating — which is why the action exists.
#[tauri::command]
async fn start_new_session(
    app: tauri::AppHandle,
    title: String,
    message: String,
    confirm_label: String,
    cancel_label: String,
) -> bool {
    use tauri::Manager;
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
    let confirmed = app
        .dialog()
        .message(&message)
        .title(&title)
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            confirm_label,
            cancel_label,
        ))
        .blocking_show();
    if !confirmed {
        return false;
    }
    app.state::<Arc<AppCore>>().start_new_session();
    true
}

/// Let the user choose the data library through the native dialog: the
/// archive as it was sent, or the library's own file in a folder it was
/// unpacked to. A dialog for a folder does not show an archive at all (the
/// owner, 2026-12-20). Resolves to the path, or `None` when cancelled.
#[tauri::command]
async fn pick_library(app: tauri::AppHandle, label: String) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let Some(chosen) = app
        .dialog()
        .file()
        .add_filter(label, &["zip", "prowlone"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|error| error.to_string())?;
    Ok(Some(path.display().to_string()))
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Arc::new(AppCore::new()))
        .invoke_handler(tauri::generate_handler![
            get_adapter_state,
            discover_adapters,
            connect_adapter,
            connect_bench,
            disconnect_adapter,
            get_diagnostic_state,
            read_calibration_identification,
            get_diagnostic_report_json,
            get_parameter_names,
            get_data_library,
            load_data_library,
            survey_vehicle,
            get_vehicle_catalogue,
            decode_vin,
            live_lists,
            get_generic_identifiers,
            get_capture_state,
            capture_bus,
            get_capture_json,
            get_module_read_state,
            read_module,
            get_dtc_help,
            get_standard_obd_state,
            read_standard_obd,
            get_live_read_state,
            live_read_csv,
            start_live_read,
            stop_live_read,
            get_mileage_state,
            start_mileage_survey,
            finish_mileage_survey,
            get_passport_state,
            start_module_passport,
            finish_module_passport,
            get_sub_network_state,
            start_sub_network_read,
            finish_sub_network_read,
            read_adapter_voltage,
            get_battery_state,
            start_battery_read,
            finish_battery_read,
            get_ccf_state,
            start_ccf_read,
            finish_ccf_read,
            get_module_read_report_json,
            set_service_mode,
            get_dtc_clear_state,
            clear_dtcs,
            get_routine_run_state,
            start_routine_run,
            stop_routine_run,
            get_session_report_state,
            get_session_report_json,
            autosave_session_report,
            save_text_file,
            reveal_in_folder,
            pick_library,
            start_new_session
        ])
        .run(tauri::generate_context!())
        .expect("failed to run ProwlOne");
}
