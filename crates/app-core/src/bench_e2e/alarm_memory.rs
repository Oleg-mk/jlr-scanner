//! What set the alarm off (`ADR-0065`) from the library to the session's file:
//! made-up times in the bench's car, written down in two ways made up for the
//! tests.

use super::*;
use crate::adapter_unavailable;
use crate::alarm_memory_service::{AlarmMemoryDue, AlarmMemoryService};
use app_contracts::{
    AlarmCause, AlarmMemoryOffer, AlarmMemoryRead, AlarmMemoryRequest, AlarmMemorySnapshot,
    AlarmMemoryState, DiagnosticError, DiagnosticErrorCategory,
};
use bench_vehicle::BenchAlarm;
use diagnostic_session::alarm_memory::AlarmMemoryOffer as CarAlarmMemoryOffer;
use mongoose_jlr::MongooseUdsReadResult;
use sdd_ingest::{AlarmMemoryAsked, AlarmMemoryShelf};
use serde_json::{json, Value};

/// By the day and the hour, and by the hour alone.
const WITH_DAYS: &str = "FIRST_READ";
const HOURS_ALONE: &str = "SECOND_READ";

/// The library of a car that is asked in each of these ways; where there are
/// two, nothing says which is its own.
fn library_with(targets: &[&str]) -> KnowledgeLibrary {
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHA", "MY10").unwrap();
    let causes = json!({ "1": "DRIVER_DOOR", "6": "BONNET", "11": "CABIN", "12": "TILT" });
    let parts = json!({ "ways": [
        { "module": "SYNTHMOD", "identifier": 0x0A01, "count": 8, "every": 7, "cause": 0,
          "day": [1, 2, 3], "time": [4, 5, 6], "causes": causes },
        { "module": "SYNTHMOD", "identifier": 0x0A02, "count": 8, "every": 8, "cause": 0,
          "time": [1, 2, 3], "whole_day": 128, "causes": causes },
    ] });
    let asked = [(WITH_DAYS, 0), (HOURS_ALONE, 1)].map(|(target, way)| AlarmMemoryAsked {
        target: target.into(),
        way,
    });
    let parts = serde_json::from_value(parts).unwrap();
    let mut shelf = AlarmMemoryShelf::new(parts, asked.into(), timeline).unwrap();
    let item = |target: &&str| {
        let year = match targets {
            [_] => "",
            _ => "<qual type=\"CM_QUAL_X\" value=\"VAL_Y\"/>",
        };
        format!(
            "<menuitem id=\"80\" parentid=\"0\"><qualifier>{year}</qualifier><job_list>\
             <job id=\"J\" type=\"GA_MDXServices_01\" target=\"{target}\"/></job_list></menuitem>"
        )
    };
    let items: String = targets.iter().map(item).collect();
    let menu = format!("<configmenu>{items}</configmenu>");
    shelf.insert(&menu, "SYNTHA", "MY10").unwrap();
    let source = synthetic_source("bench-alarm-memory", &menu);
    let batch = serde_json::to_string(&shelf.batch(&source).unwrap()).unwrap();
    let mut all = manifests(PLATFORM, RUN_PROFILE, "", CCF, DIDS);
    all.push(("alarm_memory.json".into(), batch));
    library_from(&all)
}

fn request() -> AlarmMemoryRequest {
    AlarmMemoryRequest {
        context: vehicle(),
        vin: None,
    }
}

/// The bench's car with its alarm gone off so, asked over the cable.
fn asked(target: &str, alarm: BenchAlarm) -> (Arc<AppCore>, AlarmMemorySnapshot) {
    let core = Arc::new(core_at(library_with(&[target]), vehicle()));
    let mood = BenchMood {
        alarm,
        ..BenchMood::default()
    };
    core.connect_model(0, mood).unwrap();
    let offer = core.alarm_memory_offer(request()).unwrap();
    assert_eq!(offer, AlarmMemoryOffer::Ready);
    let begun = core.start_alarm_memory_read(request()).unwrap();
    assert_eq!(begun.state, AlarmMemoryState::Running, "{begun:?}");
    let end = to_its_end(
        &core,
        || core.get_alarm_memory_state().unwrap(),
        |seen| seen.state == AlarmMemoryState::Running,
    );
    assert_eq!(end.state, AlarmMemoryState::Finished, "{end:?}");
    (core, end)
}

#[test]
fn what_set_the_alarm_off_is_read_over_the_cable_and_kept_in_the_sessions_file() {
    for (target, day) in [(WITH_DAYS, Some("2026-12-21")), (HOURS_ALONE, None)] {
        let (core, end) = asked(target, BenchAlarm::Night);
        let told = end.told;
        assert_eq!(told.read, AlarmMemoryRead::Read);
        assert_eq!((told.events.len(), told.remembers), (8, 8));
        assert_eq!((told.has_days, told.faults), (day.is_some(), Some(0)));
        let last = &told.events[0];
        assert_eq!(last.cause, Some(AlarmCause::Cabin));
        assert_eq!(last.day.as_deref(), day);
        assert_eq!(last.time.as_deref(), Some("05:47:12"));
        assert!(!last.half_day);
        assert_eq!(told.events[4].cause, Some(AlarmCause::Tilt));

        let session: Value =
            serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
        let kept = &session["alarm_memories"][0];
        assert_eq!(kept["schema"], "prowlone.alarm-memory");
        assert_eq!(kept["safety_class"], "READ_ONLY");
        assert_eq!(kept["told"]["events"][7]["time"], "23:58:19");
        assert_eq!(kept["reads"].as_array().unwrap().len(), 2);
    }
    let (_, end) = asked(WITH_DAYS, BenchAlarm::None);
    assert_eq!(end.told.read, AlarmMemoryRead::Read);
    assert!(end.told.events.is_empty());
}

/// A run without a car: what each request brings, the test says. What was
/// asked for, in order, and what came of it.
fn run(
    brings: impl Fn(&[u8], usize) -> Result<Vec<u8>, DiagnosticError>,
) -> (Vec<u16>, AlarmMemoryService) {
    let library = library_with(&[WITH_DAYS, HOURS_ALONE]);
    let CarAlarmMemoryOffer::Ready(its) = library.alarm_memory(&vehicle(), None, None) else {
        panic!("no memory");
    };
    let mut service = AlarmMemoryService::new();
    let begun = service.start(&library, None, &request(), *its);
    assert_eq!(begun.state, AlarmMemoryState::Running, "{begun:?}");
    let mut asked = Vec::new();
    while let Some(due) = service.next_due() {
        let AlarmMemoryDue {
            index, transaction, ..
        } = *due;
        let request_payload = transaction.encoded_payload().to_vec();
        let identifier = match request_payload[..] {
            [0x22, high, low] => u16::from_be_bytes([high, low]),
            _ => 0,
        };
        let before = asked.iter().filter(|one| **one == identifier).count();
        asked.push(identifier);
        let brought = brings(&request_payload, before);
        let result = brought.map(|raw_diagnostic_response| MongooseUdsReadResult {
            route: VehicleRouteId::HsCan,
            responder: 0x7E8,
            request_payload,
            raw_diagnostic_response,
            pending_responses: 0,
            trace: Default::default(),
        });
        service.record(index, result, None, true);
    }
    (asked, service)
}

/// Nobody knows which of two ways is this car's until its module has refused
/// one of them. That it cannot now is another word than that it has none.
#[test]
fn a_module_that_refuses_one_way_is_asked_in_the_other() {
    let refuses = |by: u8| move |asked: &[u8], _| Ok(vec![0x7F, asked[0], by]);
    let (asked, service) = run(|asked, _| match asked {
        [0x22, 0x0A, 0x02] => Ok([&[0x62, 0x0A, 0x02][..], &[0; 64]].concat()),
        _ => Ok(vec![0x7F, asked[0], 0x31]),
    });
    assert_eq!(asked, [0, 0x0A01, 0x0A02]);
    let told = service.snapshot().told;
    assert_eq!((told.read, told.has_days), (AlarmMemoryRead::Read, false));
    assert!(!service.has_said_none(&vehicle()));

    let (asked, service) = run(refuses(0x31));
    assert_eq!(asked, [0, 0x0A01, 0x0A02]);
    assert_eq!(service.snapshot().told.read, AlarmMemoryRead::Refused);
    assert!(service.has_said_none(&vehicle()));

    let (asked, service) = run(refuses(0x22));
    assert_eq!(asked, [0, 0x0A01]);
    assert_eq!(service.snapshot().told.read, AlarmMemoryRead::NotNow);
    assert!(!service.has_said_none(&vehicle()));
}

#[test]
fn what_brings_no_answer_is_asked_for_once_more() {
    let silence = || DiagnosticError {
        category: DiagnosticErrorCategory::NoResponseFromEcu,
        ..adapter_unavailable()
    };
    let (asked, service) = run(|_, _| Err(silence()));
    assert_eq!(asked, [0, 0, 0x0A01, 0x0A01]);
    assert_eq!(service.snapshot().told.read, AlarmMemoryRead::NoAnswer);

    // It answers the second time, and with fewer bytes than its kind has.
    let (asked, service) = run(|asked, before| match (asked, before) {
        ([0x22, ..], 1) => Ok(vec![0x62, asked[1], asked[2], 0, 0]),
        _ => Err(silence()),
    });
    assert_eq!(asked, [0, 0, 0x0A01, 0x0A01]);
    assert_eq!(service.snapshot().told.read, AlarmMemoryRead::NotUnderstood);
}
