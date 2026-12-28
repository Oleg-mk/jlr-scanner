//! SDD's check for misfires by cylinder (`ADR-0056`) from its list of cars to
//! the count of each cylinder: the bench's car with an engine whose monitors
//! do not go in the cylinders' order, and the module's answers made up where
//! a car would have to be broken for them.

use super::*;
use crate::live_read_service::LIVE_READ_FLOOR;
use crate::misfire_service::{MisfireService, MisfireStep};
use app_contracts::{
    CylinderMark, CylinderReading, MisfireOffer, MisfireSnapshot, MisfireState, MisfireVerdict,
    StandardObdSnapshot,
};
use diagnostic_session::misfire::Cylinders;
use mongoose_jlr::MongooseJ1979ReadResult;
use sdd_ingest::VariantQualifiersAdapter;
use std::cell::Cell;
use std::time::Instant;

/// Two engines of one model-year: a petrol one of four cylinders and a diesel
/// the list says nothing of.
const CARS: &str = r#"<vehicle_master><vehicle_range brand="synth"><vehicle>
    <variant id="PETROL">
        <qualifier model="SYNTHA" year="MY10"><qual type="Type" value="SYNTHENGINE"/></qualifier>
        <qualifier_map id="NUM_CYLINDERS" id_value="4"/>
        <qualifier_map id="CYL_FORMATION" id_value="I"/>
        <qualifier_map id="CYL_DIRECTION" id_value="L"/>
        <qualifier_map id="CYL_NUMBERING" id_value="D"/>
        <qualifier_map id="CYLINDER_TO_MONITOR_ID_MAPPING" id_value="A2,A5,A3,A4"/>
    </variant>
    <variant id="DIESEL">
        <qualifier model="SYNTHA" year="MY10"><qual type="Type" value="SYNTHDIESEL"/></qualifier>
    </variant>
</vehicle></vehicle_range></vehicle_master>"#;

/// The bench's car, its engine misfiring, in a library with SDD's list.
fn core_of_a_misfiring_car() -> Arc<AppCore> {
    let list = VariantQualifiersAdapter::new(synthetic_source("bench-cars", CARS))
        .and_then(|adapter| adapter.parse(CARS))
        .unwrap();
    let mut all = manifests(PLATFORM, RUN_PROFILE, "", CCF, DIDS);
    all.push(("cars.json".into(), serde_json::to_string(&list).unwrap()));
    let core = core_at(library_from(&all), vehicle());
    let mood = BenchMood {
        misfire: true,
        ..BenchMood::default()
    };
    core.connect_model(1, mood).unwrap();
    Arc::new(core)
}

fn asked_of(core: &AppCore, kind: StandardObdReadKind, items: &[&str]) -> StandardObdSnapshot {
    core.read_standard_obd(StandardObdRequest {
        context: vehicle(),
        responder: 0,
        kind,
        items: items.iter().map(ToString::to_string).collect(),
    })
    .unwrap()
}

fn counted(one: &CylinderReading) -> (u8, CylinderMark, Option<u32>, Option<u32>) {
    (one.number, one.mark, one.count, one.average)
}

#[test]
fn a_cylinder_that_misfires_is_found_by_its_own_number() {
    let core = core_of_a_misfiring_car();
    let of = |engine: Option<&str>| VehicleContextInput {
        powertrain: engine.map(str::to_string),
        ..vehicle()
    };
    let offered = |engine| core.misfire_offer(of(engine)).unwrap();
    assert_eq!(offered(Some("SYNTHENGINE")), MisfireOffer::Ready);
    assert_eq!(offered(Some("SYNTHDIESEL")), MisfireOffer::NoCheck);
    assert_eq!(offered(None), MisfireOffer::EngineNotStated);
    // The list is there and leaves out a year of the same model: SDD has no
    // such check for it, and no newer data will bring one.
    let of_another_year = VehicleContextInput {
        year_breakpoint: Some("MY05".into()),
        ..vehicle()
    };
    let left_out = core.misfire_offer(of_another_year.clone()).unwrap();
    assert_eq!(left_out, MisfireOffer::NoCheck);
    // The data of before the list say nothing of it either way.
    let older = core_at(library(), vehicle());
    let not_told = older.misfire_offer(of_another_year).unwrap();
    assert_eq!(not_told, MisfireOffer::NotInData);
    let refused = core.start_misfire_check(of(Some("SYNTHDIESEL"))).unwrap();
    assert_eq!(refused.state, MisfireState::Idle);
    assert!(refused.error.is_some());

    core.start_misfire_check(vehicle()).unwrap();
    let is_waiting = |one: &CylinderReading| one.mark == CylinderMark::Waiting;
    let seen = to_its_end(
        &core,
        || core.get_misfire_state().unwrap(),
        |seen| seen.cylinders.iter().any(is_waiting),
    );
    assert_eq!(seen.rows, [[4], [3], [2], [1]]);
    assert_eq!(
        (seen.engine_speed, seen.coolant, seen.road_speed),
        (Some(750.0), Some(83.0), Some(0.0))
    );
    assert_eq!(seen.watch_complete, Some(true));
    let ended = core.stop_misfire_check().unwrap();
    assert_eq!(ended.verdict, Some(MisfireVerdict::Ended));
    let [first, second, third, fourth] = &ended.cylinders[..] else {
        panic!("{ended:?}")
    };
    assert_eq!(counted(first), (1, CylinderMark::Good, Some(0), Some(0)));
    assert_eq!(counted(second), (2, CylinderMark::Good, Some(1), Some(0)));
    assert_eq!((third.mark, third.average), (CylinderMark::Bad, Some(96)));
    assert!(third.count >= Some(176), "{third:?}");
    assert_eq!(counted(fourth), (4, CylinderMark::Good, Some(0), Some(0)));

    // The code its module keeps names the same cylinder, and so does the
    // table of the standard's monitors: 0xA3 is the third one's here.
    let codes = asked_of(&core, StandardObdReadKind::StoredDtcs, &[]).dtcs;
    assert!(codes.iter().any(|one| one.code == "P0303"), "{codes:?}");
    let monitors = asked_of(&core, StandardObdReadKind::MonitorResults, &["0xA3"]).monitors;
    assert_eq!(monitors.len(), 2);
    assert!(monitors
        .iter()
        .all(|one| one.monitor == "misfire monitor, cylinder 3"));
    let map = asked_of(&core, StandardObdReadKind::MonitorResults, &["0xA0"]);
    assert_eq!(map.supported, ["0xA2", "0xA3", "0xA4", "0xA5"]);

    let session: serde_json::Value =
        serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let kept = session["misfire_checks"].as_array().unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["safety_class"], "READ_ONLY");
    assert_eq!(kept[0]["route_validation"], "SYNTHETIC");
    assert_eq!(kept[0]["cylinders"][2]["mark"], "BAD");
    assert_eq!(kept[0]["monitors"][1], "0xA5");
    assert_eq!(kept[0]["reads"].as_array().unwrap().len(), 6);
}

/// Where the engine decides which monitor is whose and is not said, the table
/// of the standard's monitors names no cylinder.
#[test]
fn a_monitor_whose_cylinder_hangs_on_the_engine_names_none() {
    let core = core_of_a_misfiring_car();
    let read = core.read_standard_obd(StandardObdRequest {
        context: VehicleContextInput {
            powertrain: None,
            ..vehicle()
        },
        responder: 0,
        kind: StandardObdReadKind::MonitorResults,
        items: vec!["0xA3".into()],
    });
    let said = &read.unwrap().monitors[0].monitor;
    assert_eq!(said, "misfire monitor, the cylinder depends on the engine");
}

/// The check by a clock of its own, a tenth of a second to a read, for so
/// many seconds or to its end. `says` is what the module answers at the
/// second it is asked, or nothing.
fn shown_for(seconds: f64, says: impl Fn(f64, &[u8]) -> Option<Vec<u8>>) -> Vec<MisfireSnapshot> {
    let cylinders = Cylinders {
        monitors: vec![0xA2, 0xA3, 0xA4, 0xA5],
        rows: vec![vec![1, 2, 3, 4]],
    };
    let begun = Instant::now();
    let mut now = begun;
    let mut service = MisfireService::new();
    let mut shown = vec![service.start(None, &vehicle(), cylinders, now)];
    while now.duration_since(begun).as_secs_f64() < seconds {
        match service.next_step(now) {
            MisfireStep::Ended => break,
            MisfireStep::Rest => {}
            MisfireStep::Ask(due) => {
                let request = due.transaction.encoded_payload().to_vec();
                let given = says(now.duration_since(begun).as_secs_f64(), &request);
                let result = given.map(|raw_diagnostic_response| MongooseJ1979ReadResult {
                    route: VehicleRouteId::HsCan,
                    responder: 0x7E8,
                    request_payload: request,
                    raw_diagnostic_response,
                    pending_responses: 0,
                    trace: Default::default(),
                });
                let silence = || crate::misfire_service::not_offered("no answer");
                service.record(due.index, result.ok_or_else(silence), None, false, now);
            }
        }
        shown.push(service.snapshot());
        now += LIVE_READ_FLOOR;
    }
    shown
}

/// A module that has finished its watch, on an engine that runs; its counts
/// are `of` each cylinder, this drive's and the average.
fn sound(request: &[u8], of: impl Fn(usize) -> (u16, u16)) -> Vec<u8> {
    match request {
        [0x01, 0x01] => vec![0x41, 0x01, 0x00, 0x07, 0xEF, 0x00],
        [0x01, ..] => vec![0x41, 0x0C, 0x0B, 0x20, 0x05, 0x80, 0x0D, 0x00, 0x04, 0x3D],
        [0x06, monitor] => {
            let (now, average) = of(usize::from(*monitor - 0xA1));
            let test = |test, count| (*monitor, test, 0x24, count, 0, 0xFFFF);
            obd_j1979::bench::monitor_result_response(&[test(0x0B, average), test(0x0C, now)])
        }
        other => panic!("{other:02X?} is none of the check's"),
    }
}

#[test]
fn a_cylinder_misfires_from_the_fifth_on_or_drive_after_drive() {
    let shown = shown_for(3.0, |_, request| {
        Some(sound(request, |cylinder| {
            [(4, 0), (5, 0), (0, 1), (0, 0)][cylinder - 1]
        }))
    });
    let marks: Vec<CylinderMark> = shown
        .last()
        .unwrap()
        .cylinders
        .iter()
        .map(|one| one.mark)
        .collect();
    use CylinderMark::{Bad, Good};
    assert_eq!(marks, [Good, Bad, Bad, Good]);
}

/// The engine started anew counts from nought: what came before it is not
/// lost, and what comes after is not taken for less.
#[test]
fn a_count_that_begins_again_goes_on() {
    let shown = shown_for(12.0, |second, request| {
        let count = if second < 4.0 {
            10 + second as u16
        } else {
            (second - 4.0) as u16
        };
        Some(sound(request, |_| (count, 0)))
    });
    let first = &shown.last().unwrap().cylinders[0];
    assert_eq!(first.count, Some(7));
    assert_eq!(first.grown, 3 + 7);
}

#[test]
fn a_module_that_has_not_finished_its_watch_is_asked_until_it_has() {
    let asked = Cell::new(0);
    let shown = shown_for(10.0, |second, request| {
        let mut said = sound(request, |_| (0, 0));
        if request == [0x01, 0x01] {
            asked.set(asked.get() + 1);
            said[3] = if second < 5.0 { 0x17 } else { 0x07 };
        }
        Some(said)
    });
    let complete: Vec<Option<bool>> = shown.iter().map(|one| one.watch_complete).collect();
    let mut told = complete.clone();
    told.dedup();
    assert_eq!(told, [None, Some(false), Some(true)]);
    let until = complete.iter().position(|one| *one == Some(true)).unwrap();
    assert!((50..65).contains(&until), "{until}");
    assert!((5..=9).contains(&asked.get()), "{} times", asked.get());
}

#[test]
fn a_module_that_counts_nothing_or_says_nothing_ends_the_check() {
    let refuses = shown_for(20.0, |_, request| match request {
        [0x06, _] => Some(vec![0x7F, 0x06, 0x12]),
        other => Some(sound(other, |_| (0, 0))),
    });
    let end = refuses.last().unwrap();
    assert_eq!(end.verdict, Some(MisfireVerdict::NotCounted));
    assert!(refuses.len() < 12, "{}", refuses.len());
    assert!(end
        .cylinders
        .iter()
        .all(|one| one.mark == CylinderMark::Silent));

    let is_silent = shown_for(20.0, |second, request| {
        (second < 3.0).then(|| sound(request, |_| (7, 0)))
    });
    let end = is_silent.last().unwrap();
    assert_eq!(end.verdict, Some(MisfireVerdict::NoAnswer));
    assert!((125..140).contains(&is_silent.len()), "{}", is_silent.len());
    // What it counted before that stands.
    assert!(end.cylinders.iter().all(|one| one.count == Some(7)));
}
