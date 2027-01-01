//! What a module knows beyond its list (`ADR-0064`), from the library to the
//! session's file: two made-up cars of kin, the second's list the longer.

use super::*;
use crate::adapter_unavailable;
use crate::beyond_service::BeyondService;
use crate::lock_service;
use app_contracts::{
    BeyondAnswer, BeyondEnd, BeyondRequest, BeyondSnapshot, BeyondState, DiagnosticErrorCategory,
    LiveListsRequest, LiveReadEntryRequest, LiveReadRequest, LiveReadState,
};
use mongoose_jlr::MongooseUdsReadResult;
use sdd_ingest::{LiveKin, LiveLeftOut, LiveListAdapter, LiveWords};
use serde_json::Value;
use std::time::Instant;

const MODULE: &str = "SYNTHMOD";
/// So many of the numbers are in both lists, and so many in the kin's alone.
const COMMON: u16 = 40;
const MORE: u16 = 24;

fn list_of(programme: &str, numbers: u16) -> String {
    let values: Vec<Value> = (0..numbers)
        .map(|at| {
            serde_json::json!({"name": format!("Number {at}"), "rus": format!("Число {at}"), "at": [{
                "id": format!("0x{:04X}", 0x6000 + at), "size": 2, "bytes": "0..1",
                "mask": "0xffff", "shift": 0, "scale": "CVT_COUNT", "cars": 0}]})
        })
        .collect();
    serde_json::json!({"programme": programme, "cars": ["CM_YEAR_BREAKPOINT=MY10"],
        "modules": {MODULE: {"values": values}}})
    .to_string()
}

fn library_with_kin() -> KnowledgeLibrary {
    let mut scales = ConverterCatalogue::new();
    let count = "<COMPONENT><LinearConverter offsetFirst=\"true\" id=\"CVT_COUNT\" \
        multiplier=\"1\" offset=\"0\"><Properties><outType quantity=\"Q\" unit=\"int\"/>\
        </Properties></LinearConverter></COMPONENT>";
    scales.insert_from_xml(count).unwrap();
    let lists = [list_of("SYNTHA", COMMON), list_of("SYNTHB", COMMON + MORE)];
    let adapter = LiveListAdapter {
        scales: &scales,
        russian: &ConverterCatalogue::new(),
        words: &LiveWords::default(),
        kin: &LiveKin::of(lists.iter().map(String::as_str)).unwrap(),
    };
    let source = synthetic_source("bench-live-list", &lists[0]);
    let batch = adapter.batch(&source, &lists[0], &mut LiveLeftOut::default());
    let mut all = manifests(PLATFORM, RUN_PROFILE, "", CCF, DIDS);
    let batch = serde_json::to_string(&batch.unwrap()).unwrap();
    all.push(("live_list.json".into(), batch));
    library_from(&all)
}

fn request() -> BeyondRequest {
    BeyondRequest {
        ecu_family: MODULE.into(),
        context: vehicle(),
    }
}

fn asked_to_the_end(core: &AppCore) -> BeyondSnapshot {
    to_its_end(
        core,
        || core.get_beyond_state().unwrap(),
        |seen| seen.state == BeyondState::Running,
    )
}

/// The module is asked once for each number its kin have and its list has
/// not. What it has is told with its names and its values, what it refuses is
/// counted, and the session's file keeps every question.
#[test]
fn a_module_is_asked_once_for_what_its_kin_know() {
    let core = Arc::new(core_at(library_with_kin(), vehicle()));
    let lists = core.live_lists(LiveListsRequest {
        context: vehicle(),
        ecu_families: vec![MODULE.into()],
    });
    let [list] = &lists.unwrap().modules[..] else {
        panic!("one module");
    };
    assert_eq!(list.beyond, u32::from(MORE));
    let listed = |number: u16| {
        let number = format!("0x{number:04X}");
        list.identifiers.iter().any(|one| one.identifier == number)
    };
    assert!(listed(0x6000) && !listed(0x6000 + COMMON));

    let begun = core.start_beyond_read(request()).unwrap();
    assert_eq!(begun.state, BeyondState::Running, "{begun:?}");
    let end = asked_to_the_end(&core);
    assert_eq!((end.planned, end.asked), (24, 24), "{end:?}");
    assert_eq!((end.ended, end.otherwise, end.unanswered), (None, 0, 0));
    let answered = end.answers.len() as u32;
    assert_eq!(answered + end.refused + end.not_now, 24);
    assert!(answered > 0 && end.refused > 0, "{end:?}");
    let BeyondAnswer {
        identifier, values, ..
    } = &end.answers[0];
    assert_eq!(identifier.parameters, [values[0].name.clone()]);
    assert!(identifier.parameter_texts["rus"][0].starts_with("Число"));
    assert!(values[0].value.is_some(), "{values:?}");

    let session = core.get_session_report_json().unwrap();
    let session: Value = serde_json::from_str(&session).unwrap();
    let [kept] = &session["beyond_reads"].as_array().unwrap()[..] else {
        panic!("one record a module: {session}");
    };
    assert_eq!(kept["schema"], "prowlone.beyond-read");
    assert_eq!(kept["safety_class"], "READ_ONLY");
    assert_eq!(kept["route_validation"], "SYNTHETIC");
    assert_eq!(kept["reads"].as_array().unwrap().len(), 24);

    // What it has answered is read on as any other number of its is.
    let entry = LiveReadEntryRequest {
        ecu_family: MODULE.into(),
        identifier: identifier.identifier.clone(),
    };
    let live = core.start_live_read(LiveReadRequest {
        context: vehicle(),
        entries: vec![entry],
    });
    assert_eq!(live.unwrap().state, LiveReadState::Running);
    let until = Instant::now() + Duration::from_secs(10);
    while core.get_live_read_state().unwrap().values.is_empty() {
        assert!(Instant::now() < until, "nothing was read");
        std::thread::sleep(Duration::from_millis(10));
    }
    let read = core.stop_live_read().unwrap();
    assert_eq!(read.values[0].name, values[0].name);
}

/// A live reading that goes on does not keep the module from being asked, and
/// goes on while it is.
#[test]
fn the_reading_goes_on_while_a_module_is_asked() {
    let core = Arc::new(core_at(library_with_kin(), vehicle()));
    let entry = LiveReadEntryRequest {
        ecu_family: MODULE.into(),
        identifier: "0x6000".into(),
    };
    let live = core.start_live_read(LiveReadRequest {
        context: vehicle(),
        entries: vec![entry],
    });
    assert_eq!(live.unwrap().state, LiveReadState::Running);
    core.start_beyond_read(request()).unwrap();
    let before = core.get_live_read_state().unwrap().samples;
    let end = asked_to_the_end(&core);
    assert_eq!((end.asked, end.ended), (24, None), "{end:?}");
    let read = core.stop_live_read().unwrap();
    // In turn: a sample for about every question.
    assert!(
        read.samples - before >= 8,
        "{} then {}",
        before,
        read.samples
    );
}

/// A run without a car: what each request brings, the test says.
fn told(brings: impl Fn(usize) -> Result<Vec<u8>, DiagnosticErrorCategory>) -> BeyondSnapshot {
    let library = library_with_kin();
    let mut service = BeyondService::new();
    let adapter = lock_service(&core_at(library_with_kin(), vehicle()).adapter).connected_adapter();
    service.start(&library, &adapter.unwrap(), &request());
    while let Some(due) = service.next_due() {
        let request_payload = due.transaction.encoded_payload().to_vec();
        let error = |category| app_contracts::DiagnosticError {
            category,
            ..adapter_unavailable()
        };
        let result = brings(due.index).map_err(error).map(|data| {
            let is_refusal = data.first() == Some(&0x7F);
            let head = [0x62, request_payload[1], request_payload[2]];
            MongooseUdsReadResult {
                route: VehicleRouteId::HsCan,
                responder: 0x7E8,
                request_payload,
                raw_diagnostic_response: if is_refusal {
                    data
                } else {
                    [&head[..], &data].concat()
                },
                pending_responses: 0,
                trace: Default::default(),
            }
        });
        service.record(due.index, result, None, false);
    }
    service.snapshot()
}

/// An answer of another length than SDD's is no answer to what was asked:
/// what stands in it is not known, and it is not told.
#[test]
fn an_answer_of_another_length_is_not_told() {
    let end = told(|at| match at {
        0 => Ok(vec![0x01, 0x02]),
        1 => Ok(vec![0x01, 0x02, 0x03]),
        2 => Ok(vec![0x7F, 0x22, 0x22]),
        _ => Ok(vec![0x7F, 0x22, 0x31]),
    });
    let values: Vec<_> = end.answers.iter().flat_map(|one| &one.values).collect();
    assert_eq!(values.len(), 1, "{end:?}");
    assert_eq!(values[0].value.as_deref(), Some("258"));
    assert_eq!((end.otherwise, end.not_now, end.refused), (1, 1, 21));
    assert_eq!((end.state, end.ended), (BeyondState::Finished, None));
}

#[test]
fn a_module_that_fell_silent_is_not_asked_for_the_rest() {
    let silence = DiagnosticErrorCategory::NoResponseFromEcu;
    let end = told(|at| match at {
        0 | 3 => Ok(vec![0x00, 0x07]),
        _ => Err(silence),
    });
    assert_eq!((end.asked, end.unanswered), (7, 5), "{end:?}");
    assert_eq!(end.ended, Some(BeyondEnd::Silent));
    assert_eq!(end.answers.len(), 2);
}
