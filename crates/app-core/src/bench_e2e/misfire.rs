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
use diagnostic_session::misfire::{CylinderOffer, Cylinders, EngineToAsk};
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
        <qualifier_map id="CM_QUAL_FUEL" id_value="VAL_DIESEL"/>
    </variant>
</vehicle></vehicle_range></vehicle_master>"#;

/// Two petrol engines of a year SDD has no such check for. Two years on the
/// model has the first of them still, with its cylinders in the list, and
/// another in place of the second, by the same name.
const OLDER_CARS: &str = r#"<vehicle_master><vehicle_range brand="synth"><vehicle>
    <variant id="SIX">
        <qualifier model="SYNTHA" year="MY10"><qual type="Type" value="V6NA"/><qual type="SubType" value="3L"/></qualifier>
    </variant>
    <variant id="EIGHT">
        <qualifier model="SYNTHA" year="MY10"><qual type="Type" value="V8NA"/></qualifier>
    </variant>
    <variant id="SIX_LATER">
        <qualifier model="SYNTHA" year="MY12"><qual type="Type" value="V6NA"/><qual type="SubType" value="3L"/></qualifier>
        <qualifier_map id="NUM_CYLINDERS" id_value="6"/>
        <qualifier_map id="CYL_FORMATION" id_value="V"/>
        <qualifier_map id="CYL_DIRECTION" id_value="L"/>
        <qualifier_map id="CYL_NUMBERING" id_value="I"/>
    </variant>
    <variant id="EIGHT_LATER">
        <qualifier model="SYNTHA" year="MY12"><qual type="Type" value="V8NA"/><qual type="SubType" value="5L"/></qualifier>
        <qualifier_map id="NUM_CYLINDERS" id_value="8"/>
        <qualifier_map id="CYL_FORMATION" id_value="V"/>
        <qualifier_map id="CYL_DIRECTION" id_value="L"/>
        <qualifier_map id="CYL_NUMBERING" id_value="I"/>
    </variant>
</vehicle></vehicle_range></vehicle_master>"#;

/// The bench's car, its engine misfiring, in a library with SDD's list.
fn core_of_a_misfiring_car() -> Arc<AppCore> {
    misfiring(PLATFORM, CARS, vehicle())
}

fn misfiring(platform: &str, cars: &str, car: VehicleContextInput) -> Arc<AppCore> {
    let list = VariantQualifiersAdapter::new(synthetic_source("bench-cars", cars))
        .and_then(|adapter| adapter.parse(cars))
        .unwrap();
    let mut all = manifests(platform, RUN_PROFILE, "", CCF, DIDS);
    all.push(("cars.json".into(), serde_json::to_string(&list).unwrap()));
    let core = core_at(library_from(&all), car);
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

/// A petrol engine SDD has no such check for: its own module is asked which
/// cylinders it counts, and then for each of them. They stand as they do in
/// the year of the model that has the same engine with them, and where no
/// year has it nothing is said of how they stand.
#[test]
fn an_engine_sdd_has_no_check_for_is_asked_itself() {
    let of = |engine: &str| VehicleContextInput {
        powertrain: Some(engine.into()),
        variant: (engine == "V6NA").then(|| "3L".into()),
        ..vehicle()
    };
    let near = PLATFORM.replace("SYNTHMOD", "PCM");
    let six: [&[u8]; 3] = [&[5, 6], &[3, 4], &[1, 2]];
    for (engine, rows, cylinders, bad) in [("V6NA", &six[..], 6, 6), ("V8NA", &[], 8, 6)] {
        let core = misfiring(&near, OLDER_CARS, of(engine));
        let offer = core.misfire_offer(of(engine)).unwrap();
        assert_eq!(offer, MisfireOffer::Ready, "{engine}");
        let begun = core.start_misfire_check(of(engine)).unwrap();
        assert!(begun.cylinders.is_empty(), "{begun:?}");
        let is_told = |seen: &MisfireSnapshot| {
            let marks = seen.cylinders.iter().map(|one| one.mark);
            !seen.cylinders.is_empty() && !marks.into_iter().any(|one| one == CylinderMark::Waiting)
        };
        let seen = to_its_end(
            &core,
            || core.get_misfire_state().unwrap(),
            |seen| seen.state == MisfireState::Running && !is_told(seen),
        );
        assert_eq!(seen.rows, rows, "{engine}");
        assert_eq!(seen.cylinders.len(), cylinders, "{engine}");
        let found: Vec<u8> = seen
            .cylinders
            .iter()
            .filter(|one| one.mark == CylinderMark::Bad)
            .map(|one| one.number)
            .collect();
        assert_eq!(found, [bad], "{engine}");
        core.stop_misfire_check().unwrap();
        let session: serde_json::Value =
            serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
        let kept = &session["misfire_checks"][0];
        assert_eq!(kept["monitors"].as_array().unwrap().len(), cylinders);
        assert_eq!(kept["cylinders_told_by"], "THE_ENGINE");
    }
    // Its module is at none of the standard's addresses: nobody there would
    // hear the question.
    let elsewhere = misfiring(PLATFORM, OLDER_CARS, of("V8NA"));
    let offer = elsewhere.misfire_offer(of("V8NA")).unwrap();
    assert_eq!(offer, MisfireOffer::NoCheck);
}

/// The same of an engine whose module goes by the standard's 29-bit
/// identifiers, as those of the Land Rovers of before 2010 do.
#[test]
fn an_engine_at_a_long_address_is_asked_there() {
    let far = PLATFORM
        .replace("SYNTHMOD", "PCM")
        .replace("0x7E0", "0x18DA10F1")
        .replace("0x7E8", "0x18DAF110")
        .replacen("<identifier>11<", "<identifier>29<", 1)
        .replacen("<normal/>", "<normal_fixed/>", 1);
    let car = VehicleContextInput {
        powertrain: Some("V8NA".into()),
        ..vehicle()
    };
    let core = misfiring(&far, OLDER_CARS, car.clone());
    assert_eq!(
        core.misfire_offer(car.clone()).unwrap(),
        MisfireOffer::Ready
    );
    core.start_misfire_check(car).unwrap();
    let seen = to_its_end(
        &core,
        || core.get_misfire_state().unwrap(),
        |seen| seen.state == MisfireState::Running && seen.engine_speed.is_none(),
    );
    assert_eq!(seen.engine_speed, Some(750.0));
    core.stop_misfire_check().unwrap();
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

fn shown_for(seconds: f64, says: impl Fn(f64, &[u8]) -> Option<Vec<u8>>) -> Vec<MisfireSnapshot> {
    let four = Cylinders {
        monitors: vec![0xA2, 0xA3, 0xA4, 0xA5],
        rows: vec![vec![1, 2, 3, 4]],
    };
    shown_of(CylinderOffer::Ready(four), seconds, says)
}

/// The check by a clock of its own, a tenth of a second to a read, for so
/// many seconds or to its end. `says` is what the module answers at the
/// second it is asked, or nothing.
fn shown_of(
    engine: CylinderOffer,
    seconds: f64,
    says: impl Fn(f64, &[u8]) -> Option<Vec<u8>>,
) -> Vec<MisfireSnapshot> {
    let begun = Instant::now();
    let mut now = begun;
    let mut service = MisfireService::new();
    let mut shown = vec![service.start(None, &vehicle(), engine, now)];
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

/// An engine that is to say itself which cylinders it counts: one whose
/// module names none has no counts, and one that has not said a word is not
/// there.
#[test]
fn an_engine_that_never_says_what_it_counts_ends_the_check() {
    let shown = |says: fn(f64, &[u8]) -> Option<Vec<u8>>| {
        let older = EngineToAsk {
            identifiers: (0x7E0, 0x7E8),
            elsewhere: None,
        };
        let shown = shown_of(CylinderOffer::AskTheEngine(older), 20.0, says);
        shown.last().unwrap().clone()
    };
    let refuses = shown(|_, request| match request {
        [0x06, _] => Some(vec![0x7F, 0x06, 0x12]),
        other => Some(sound(other, |_| (0, 0))),
    });
    assert_eq!(refuses.verdict, Some(MisfireVerdict::NotCounted));
    assert!(refuses.cylinders.is_empty());
    let is_silent = shown(|_, _| None);
    assert_eq!(is_silent.verdict, Some(MisfireVerdict::NoAnswer));
}

/// An engine that refuses for now, its ignition not fully on, is not one that
/// counts nothing: it is asked on, and its counts stand as soon as it gives
/// them (ProwlOne DX's first car, 2027-01-01).
#[test]
fn an_engine_that_refuses_for_now_is_asked_until_it_tells() {
    let four = Cylinders {
        monitors: vec![0xA2, 0xA3, 0xA4, 0xA5],
        rows: vec![vec![1, 2, 3, 4]],
    };
    let older = EngineToAsk {
        identifiers: (0x7E0, 0x7E8),
        elsewhere: None,
    };
    for engine in [
        CylinderOffer::Ready(four),
        CylinderOffer::AskTheEngine(older),
    ] {
        let shown = shown_of(engine, 14.0, |second, request| {
            Some(match request {
                _ if second < 6.0 => vec![0x7F, request[0], 0x22],
                [0x06, 0xA0] => vec![0x46, 0xA0, 0x78, 0x00, 0x00, 0x00],
                _ => sound(request, |_| (7, 0)),
            })
        });
        let waits = &shown[50];
        assert_eq!((waits.state, waits.verdict), (MisfireState::Running, None));
        assert!(waits.refuses_for_now);
        let end = shown.last().unwrap();
        assert!(!end.refuses_for_now);
        let counts: Vec<_> = end.cylinders.iter().map(|one| one.count).collect();
        assert_eq!(counts, [Some(7); 4]);
    }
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
