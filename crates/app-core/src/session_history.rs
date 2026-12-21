//! The car's history on this computer (`ADR-0049`, amended 2026-12-21): the
//! sessions the application kept of it, each as its file holds it - what the
//! check found and what was done after it. Files are read, never written; a
//! file that is no session of ours is left out and counted.
//!
//! The rules are the prototype's, which the owner accepted for the page on
//! 2026-12-08 and 2026-12-15: a block's codes are those of its last read
//! before its codes were cleared - what the car had to say by the end of the
//! session - and a code the first read did not hold is marked late; the
//! voltage is the cable's when the check began, and where the engine ran,
//! with it running.

use crate::module_read_service::dtc_summaries;
use crate::session_report_service::autosave_folder;
use app_contracts::{
    KeptCode, KeptSession, MileageKind, MileageReading, SessionHistorySnapshot, VehicleContextInput,
};
use diagnostic_session::KnowledgeLibrary;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use uds_execution::decode_dtc_by_status_mask;

/// No battery shows this by itself: from here on the generator is charging.
const RUNNING_MV: u32 = 13_500;

/// A session's file as far as the history reads it; everything else in it
/// is passed over.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Bundle {
    session_mode: Option<String>,
    session_started_unix_ms: Option<u64>,
    survey: Option<Survey>,
    car_identifications: Vec<Identification>,
    module_reads: Vec<Read>,
    dtc_clears: Vec<Clear>,
    adapter_voltage_reads: Vec<Volts>,
    mileage_surveys: Vec<MileageRecord>,
    sub_network_reads: Vec<GatewayRecord>,
    live_read_runs: Vec<serde::de::IgnoredAny>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Read {
    ecu_family: String,
    request_payload: String,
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

#[derive(Default, Deserialize)]
#[serde(default)]
struct GatewayRecord {
    modules: Vec<GatewayModule>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct GatewayModule {
    gateway: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Survey {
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
) -> (Vec<RawSession>, u32) {
    let mut found = Vec::new();
    let mut unreadable = 0;
    let Ok(entries) = std::fs::read_dir(autosave_folder(base)) else {
        return (found, 0);
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("prowlone-session-") || !name.ends_with(".json") {
            continue;
        }
        let Some(bundle) = std::fs::read(entry.path())
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Bundle>(&bytes).ok())
        else {
            unreadable += 1;
            continue;
        };
        if bundle.session_mode.as_deref() == Some("bench") {
            continue;
        }
        let started = bundle.session_started_unix_ms.unwrap_or_default();
        if u128::from(started) == under_way {
            continue;
        }
        let its = number_of(&bundle);
        let same = match (vin, its.as_deref()) {
            (Some(ours), Some(theirs)) => ours.trim().eq_ignore_ascii_case(theirs),
            (None, None) => bundle
                .module_reads
                .iter()
                .find_map(|read| read.vehicle.as_ref())
                .is_some_and(|vehicle| {
                    vehicle
                        .vehicle_program
                        .eq_ignore_ascii_case(&car.vehicle_program)
                        && vehicle.year_breakpoint == car.year_breakpoint
                }),
            _ => false,
        };
        if same {
            found.push(summary(bundle, started));
        }
    }
    found.sort_by_key(|one| std::cmp::Reverse(one.session.started_unix_ms));
    (found, unreadable)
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
        .map(
            |RawSession {
                 mut session,
                 reports,
             }| {
                for (block, data, first) in reports {
                    let Ok(report) = decode_dtc_by_status_mask(&data) else {
                        continue;
                    };
                    let late: Vec<bool> = report
                        .records
                        .iter()
                        .map(|record| !first.contains(&record.code))
                        .collect();
                    for (dtc, late) in dtc_summaries(&report, Some(library), &block, car)
                        .into_iter()
                        .zip(late)
                    {
                        session.codes.push(KeptCode {
                            ecu_family: block.clone(),
                            dtc,
                            late,
                        });
                    }
                }
                session
            },
        )
        .collect();
    SessionHistorySnapshot {
        kept: true,
        sessions,
        unreadable,
    }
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

fn bytes_of(hex: &str) -> Option<Vec<u8>> {
    hex.split_whitespace()
        .map(|byte| u8::from_str_radix(byte, 16).ok())
        .collect()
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
    let mut reads: Vec<&Read> = bundle
        .module_reads
        .iter()
        .filter(|read| read.request_payload.trim().starts_with("19 02"))
        .collect();
    reads.sort_by_key(|read| read.timestamp_unix_ms);
    let mut wiped: BTreeMap<&str, u64> = BTreeMap::new();
    for clear in bundle
        .dtc_clears
        .iter()
        .filter(|clear| clear.state == "CLEARED")
    {
        let at = wiped
            .entry(&clear.ecu_family)
            .or_insert(clear.timestamp_unix_ms);
        *at = (*at).min(clear.timestamp_unix_ms);
    }
    // A block's first answer, and its last before its codes were cleared.
    let mut order: Vec<&str> = Vec::new();
    let mut first: BTreeMap<&str, Option<Vec<u8>>> = BTreeMap::new();
    let mut last: BTreeMap<&str, Option<Vec<u8>>> = BTreeMap::new();
    for read in &reads {
        let block = read.ecu_family.as_str();
        let data = codes_data(read);
        if !first.contains_key(block) {
            order.push(block);
            first.insert(block, data.clone());
            last.insert(block, data);
        } else if data.is_some()
            && read.timestamp_unix_ms < wiped.get(block).copied().unwrap_or(u64::MAX)
        {
            last.insert(block, data);
        }
    }
    let mut answered = Vec::new();
    let mut silent = Vec::new();
    let mut reports = Vec::new();
    for block in &order {
        match last.get(block).cloned().flatten() {
            None => silent.push(block.to_string()),
            Some(data) => {
                answered.push(block.to_string());
                let held = first
                    .get(block)
                    .cloned()
                    .flatten()
                    .and_then(|data| decode_dtc_by_status_mask(&data).ok())
                    .map(|report| report.records.iter().map(|record| record.code).collect())
                    .unwrap_or_default();
                reports.push((block.to_string(), data, held));
            }
        }
    }
    // The blocks of the car the check did not ask.
    let asked: BTreeSet<&str> = order.iter().copied().collect();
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
    let begun = reads.first().map(|read| read.timestamp_unix_ms);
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
    let gateways: BTreeSet<String> = bundle
        .sub_network_reads
        .iter()
        .flat_map(|record| record.modules.iter())
        .map(|module| module.gateway.clone())
        .filter(|gateway| !gateway.is_empty())
        .collect();
    RawSession {
        session: KeptSession {
            started_unix_ms: if started > 0 {
                started
            } else {
                begun.unwrap_or_default()
            },
            answered,
            silent,
            behind_gateway,
            not_read,
            codes: Vec::new(),
            cleared: wiped.keys().map(|block| block.to_string()).collect(),
            check_millivolts,
            running_millivolts,
            mileage,
            gateways: gateways.into_iter().collect(),
            live_read: !bundle.live_read_runs.is_empty(),
        },
        reports,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

    fn number(vin: &str) -> serde_json::Value {
        let mut answer = vec![0x62, 0xF1, 0x90];
        answer.extend_from_slice(vin.as_bytes());
        json!({ "reads": [{ "requestPayload": "22 F1 90", "rawDiagnosticResponse": hex(&answer), "timestampUnixMs": 1 }] })
    }

    fn session(vin: &str, started: u64, mode: &str) -> serde_json::Value {
        // ABS answers with one code, then with a second before its codes are cleared, and once more after;
        // PCM is silent; TEL stands behind a gateway and VIM on no line the check reads.
        json!({
            "session_mode": mode,
            "session_started_unix_ms": started,
            "survey": { "modules": [
                { "ecuFamily": "ABS" },
                { "ecuFamily": "PCM" },
                { "ecuFamily": "TEL", "gateway": { "accessMethod": "ROUTINE_CONTROL", "gatewayFamily": "FCDIM", "nodeAddress": "0x0181" } },
                { "ecuFamily": "VIM" }
            ] },
            "car_identifications": [number(vin)],
            "module_reads": [
                read("ABS", 10, Some(&[0x59, 0x02, 0xFF, 0x40, 0x40, 0x00, 0x09])),
                read("PCM", 11, None),
                read("ABS", 20, Some(&[0x59, 0x02, 0xFF, 0x40, 0x40, 0x00, 0x09, 0x41, 0x21, 0x00, 0x08])),
                read("ABS", 40, Some(&[0x59, 0x02, 0xFF])),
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
            "sub_network_reads": [{ "modules": [{ "ecu_family": "TEL", "gateway": "FCDIM", "outcome": "ANSWERED" }] }],
            "live_read_runs": [{}]
        })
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
        write("prowlone-session-100.json", &session(VIN, 100, "real"));
        write("prowlone-session-200.json", &session(VIN, 200, "real"));
        write(
            "prowlone-session-300.json",
            &session("SALLAAA43AA999999", 300, "real"),
        );
        write("prowlone-session-400.json", &session(VIN, 400, "bench"));
        write("prowlone-session-500.json", &session(VIN, 500, "real"));
        std::fs::write(folder.join("prowlone-session-600.json"), "{ not a session").unwrap();
        std::fs::write(folder.join("notes.json"), "{}").unwrap();

        let (raw, unreadable) = kept_sessions(&base, Some(VIN), &car(), 500);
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
        assert_eq!(one.answered, vec!["ABS"]);
        assert_eq!(one.silent, vec!["PCM"]);
        assert_eq!(one.behind_gateway, vec!["TEL"]);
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
        assert_eq!(codes, vec![("ABS", "09", false), ("ABS", "08", true)]);
        assert_eq!(one.check_millivolts, Some(12_600));
        assert_eq!(one.running_millivolts, Some(14_100));
        assert_eq!(one.mileage.len(), 1);
        assert_eq!(one.gateways, vec!["FCDIM"]);
        assert!(one.live_read);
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
        let (raw, _) = kept_sessions(&base, None, &car(), 0);
        std::fs::remove_dir_all(&base).ok();
        let starts: Vec<u64> = raw.iter().map(|one| one.session.started_unix_ms).collect();
        assert_eq!(starts, vec![100]);
    }
}
