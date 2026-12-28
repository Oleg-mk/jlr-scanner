//! SDD's check of what the automatic gearbox has learned (`ADR-0057`) from the
//! library to the verdict: two made-up gearboxes in the bench's car, one of
//! them driven until it has learned. The drive goes by the clock, so the tests
//! carry one of their own and no second of theirs is waited for.

use super::*;
use crate::adapter_unavailable;
use crate::gearbox_service::{GearboxService, GearboxStep};
use crate::live_read_service::LIVE_READ_FLOOR;
use app_contracts::{
    GearboxCarNumber, GearboxFinding, GearboxHint, GearboxMark, GearboxMeasured, GearboxOffer,
    GearboxPoint, GearboxRequest, GearboxSnapshot, GearboxState, GearboxVerdict, GearboxWay,
};
use bench_vehicle::BenchGearbox;
use diagnostic_session::gearbox::GearboxOffer as CarGearboxOffer;
use mongoose_jlr::MongooseUdsReadResult;
use sdd_ingest::{GearboxShelf, ModelYearTimeline};
use serde_json::{json, Value};
use std::time::Instant;

/// The number the bench gives its car where the session names none.
const BENCH_VIN: &str = "SAJBENCH000000001";

/// Two kinds of gearbox: `eight`, which is judged by the time and the
/// pressure, and `nine`, by the time alone and with the lever moved on the
/// spot. The second engine of the bench's car has none.
fn boxes(kind: &str) -> KnowledgeLibrary {
    let range = |min: f64, max: f64| json!({ "min": min, "max": max });
    let reading = |role: &str,
                   identifier: u16,
                   length: u8,
                   signed: bool,
                   scale: f64,
                   offset: f64| {
        json!({ "role": role, "identifier": identifier, "length": length, "signed": signed, "scale": scale, "offset": offset })
    };
    let lesson = |measure: &str, clutch: &str, way: &str, gear: u8, torque: Value| json!({ "measure": measure, "clutch": clutch, "way": way, "gear": gear, "revs": range(1_000.0, 1_800.0), "torque": torque });
    let held = range(50.0, 120.0);
    let of_eight = [
        lesson("TIME", "B", "HOLD", 5, held.clone()),
        lesson("TIME", "A", "HOLD", 5, held.clone()),
        lesson("TIME", "C", "HOLD", 3, held.clone()),
        lesson("TIME", "C", "HOLD", 6, held.clone()),
        lesson("PRESSURE", "A", "SHIFT_UP", 1, range(50.0, 150.0)),
        lesson("PRESSURE", "C", "ROLL_DOWN", 4, Value::Null),
    ];
    let of_nine = [
        lesson("TIME", "B", "HOLD", 4, held.clone()),
        lesson("TIME", "C", "HOLD_AND_LEAVE", 3, held),
    ];
    let kind_of = |id: &str| {
        let is_eight = id == "eight";
        let clutches =
            [("A", 0), ("B", 2), ("C", 4)].map(|(name, at)| json!({ "name": name, "at": at }));
        let pressure = match is_eight {
            true => range(-400.0, 400.0),
            false => Value::Null,
        };
        json!({
            "id": id,
            "module": "SYNTHMOD",
            "clutches": clutches[usize::from(!is_eight)..],
            "time": { "identifier": 0x0B01, "learned": 0x0B02, "unit": "ms", "limits": range(-30.0, 100.0), "scale": range(-50.0, 150.0) },
            "pressure": { "identifier": 0x0B03, "learned": 0x0B04, "unit": "mbar", "limits": pressure, "scale": range(-450.0, 700.0) },
            "learned_from": 3,
            "readings": [
                reading("GEAR", 0x0B05, 1, false, 1.0, 0.0),
                reading("ENGINE_SPEED", 0x0B06, 2, true, 0.25, 0.0),
                reading("TORQUE", 0x0B07, 2, true, 1.0, 0.0),
                reading("OIL", 0x0B08, 1, false, 1.0, -40.0),
            ],
            "places": [
                { "code": 70, "name": "P" }, { "code": 0, "name": "N" }, { "code": 129, "name": "D" },
                { "code": 130, "name": "R" }, { "code": 15 },
            ],
            "oil": range(50.0, 100.0),
            "on_the_spot": !is_eight,
            "lessons": match is_eight { true => of_eight.to_vec(), false => of_nine.to_vec() },
        })
    };
    let parts = json!({ "kinds": [kind_of("eight"), kind_of("nine")] });
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHA", "MY10").unwrap();
    let mut shelf = GearboxShelf::new(serde_json::from_value(parts).unwrap(), timeline).unwrap();
    let menu = format!(
        "<configmenu><menuitem id=\"1\" parentid=\"0\"><qualifier>\
         <qual type=\"CM_ENGINE_TYPE\" value=\"SYNTHENGINE\"/></qualifier>\
         <job_list><job id=\"J\" type=\"SA_TcmAdaptDispScr_01\" operation_type=\"{kind}\"/></job_list>\
         </menuitem></configmenu>"
    );
    shelf.insert(&menu, "SYNTHA", "MY10").unwrap();
    let batch = shelf
        .batch(&synthetic_source("bench-gearbox", &menu))
        .unwrap();
    let mut all = manifests(PLATFORM, RUN_PROFILE, "", CCF, DIDS);
    all.push((
        "gearbox.json".into(),
        serde_json::to_string(&batch).unwrap(),
    ));
    library_from(&all)
}

fn asked(vin: &str) -> GearboxRequest {
    GearboxRequest {
        context: vehicle(),
        vin: Some(vin.into()),
    }
}

/// The whole check: what was shown after each read.
fn checked(
    kind: &str,
    state: BenchGearbox,
    instead: impl Fn(&[u8]) -> Option<Vec<u8>>,
) -> Vec<GearboxSnapshot> {
    let shown = seen_for(6_000, kind, state, instead);
    let end = shown.last().unwrap();
    assert_eq!(end.state, GearboxState::Finished, "{end:?}");
    shown
}

/// So many reads of the check, a tenth of a second to each. `instead` may
/// answer in the module's place; with nothing the module does not answer.
fn seen_for(
    reads: usize,
    kind: &str,
    state: BenchGearbox,
    instead: impl Fn(&[u8]) -> Option<Vec<u8>>,
) -> Vec<GearboxSnapshot> {
    let library = boxes(kind);
    let mood = BenchMood {
        gearbox: state,
        ..BenchMood::default()
    };
    let mut car = bench_vehicle::BenchVehicle::in_a_mood(&library, &vehicle(), None, 1, mood);
    let CarGearboxOffer::Ready(its) = library.gearbox(&vehicle(), None, None) else {
        panic!("no check");
    };
    let mut service = GearboxService::new();
    let mut now = Instant::now();
    service.start(&library, None, &asked(BENCH_VIN), *its, now);
    let mut shown = Vec::new();
    while shown.len() < reads {
        match service.next_step(now) {
            GearboxStep::Ended => break,
            GearboxStep::Rest => {}
            GearboxStep::Ask(due) => {
                let request = due.transaction.encoded_payload().to_vec();
                let given = instead(&request).unwrap_or_else(|| match request[..] {
                    [0x22, 0xF1, 0x90] => [&[0x62, 0xF1, 0x90], BENCH_VIN.as_bytes()].concat(),
                    [0x22, high, low] => {
                        let identifier = u16::from_be_bytes([high, low]);
                        let told = car.on_the_trip(&due.ecu_family, identifier, now);
                        [&[0x62, high, low], &told.unwrap()[..]].concat()
                    }
                    _ => vec![0x59, 0x02, 0xFF, 0x07, 0x30, 0x00, 0x08],
                });
                let result = MongooseUdsReadResult {
                    route: VehicleRouteId::HsCan,
                    responder: 0x7E9,
                    request_payload: request,
                    raw_diagnostic_response: given,
                    pending_responses: 0,
                    trace: Default::default(),
                };
                let result = match result.raw_diagnostic_response.is_empty() {
                    true => Err(adapter_unavailable()),
                    false => Ok(result),
                };
                service.record(due.index, result, None, true, now);
            }
        }
        shown.push(service.snapshot());
        now += LIVE_READ_FLOOR;
    }
    shown
}

fn as_it_is(_: &[u8]) -> Option<Vec<u8>> {
    None
}

/// What the driver was told on the way, each word once in its turn, with the
/// gear it was about.
fn told(shown: &[GearboxSnapshot]) -> Vec<(GearboxHint, u8)> {
    let mut hints: Vec<_> = shown
        .iter()
        .filter_map(|one| one.lesson.as_ref())
        .map(|lesson| (lesson.hint, lesson.gear))
        .collect();
    hints.dedup();
    hints
}

fn point(clutch: &str, measure: GearboxMeasured, value: i32, limit: i32) -> GearboxPoint {
    GearboxPoint {
        clutch: clutch.into(),
        measure,
        value,
        limit,
    }
}

#[test]
fn a_sound_gearbox_is_told_so_by_reading_everything_once() {
    let shown = checked("eight", BenchGearbox::Sound, as_it_is);
    assert_eq!(shown.len(), 10);
    assert_eq!((shown[0].finding, shown[0].codes), (None, None));
    assert_eq!(shown[0].clutches[0].mark, GearboxMark::Waiting);
    let end = shown.last().unwrap();
    assert_eq!(end.verdict, Some(GearboxVerdict::Done));
    assert_eq!(end.finding, Some(GearboxFinding::Good));
    assert_eq!(end.car_number, GearboxCarNumber::Same);
    assert_eq!(end.codes, Some(1));
    // C has -120 of 400 and 18 of 100, and nobody is nearer to a limit.
    let nearest = point("C", GearboxMeasured::Pressure, -120, -400);
    assert_eq!(end.nearest, Some(nearest));
    let first = &end.clutches[0];
    assert_eq!((first.name.as_str(), first.mark), ("A", GearboxMark::Good));
    assert_eq!((first.time.value, first.time.learned), (Some(12), Some(9)));
    let moment = &end.moment;
    assert_eq!(
        (moment.gear.as_deref(), moment.oil.value),
        (Some("P"), Some(81.0))
    );
    // Nothing is taught, so nothing is asked of the driver.
    assert_eq!((moment.revs.min, moment.revs.fits), (None, None));
    assert!(end.lesson.is_none() && !end.lever_after);
}

#[test]
fn a_clutch_beyond_its_limit_is_named_with_the_limit() {
    let end = checked("eight", BenchGearbox::Worn, as_it_is)
        .pop()
        .unwrap();
    assert_eq!(end.finding, Some(GearboxFinding::Outside));
    assert_eq!(end.outside, [point("C", GearboxMeasured::Time, 118, 100)]);
    assert_eq!(end.clutches[2].mark, GearboxMark::Bad);
    assert_eq!(end.clutches[2].pressure.mark, GearboxMark::Good);
    assert_eq!(end.nearest, None);
}

#[test]
fn a_clutch_that_has_still_to_learn_is_taught_on_the_road() {
    let shown = checked("eight", BenchGearbox::Learning, as_it_is);
    let first = shown.iter().find_map(|one| one.lesson.clone()).unwrap();
    assert_eq!(first.clutches, ["B", "A"]);
    assert_eq!((first.way, first.gear), (GearboxWay::Hold, 5));
    use GearboxHint::*;
    assert_eq!(
        told(&shown),
        [
            (TakeTheGear, 5),
            (FewerRevs, 5),
            (MoreGas, 5),
            (GoesWell, 5),
            // The time is learned, and the pressure is by the shifts up and
            // down: from the gear it was in, and then from rest.
            (LetItRoll, 5),
            (GoUp, 5),
            (LetItRoll, 5),
            (GoUp, 5),
        ]
    );
    let is_too_fast = |one: &&GearboxSnapshot| {
        one.lesson
            .as_ref()
            .is_some_and(|lesson| lesson.hint == FewerRevs)
    };
    let moment = &shown.iter().find(is_too_fast).unwrap().moment;
    assert_eq!(
        (moment.gear_fits, moment.revs.fits),
        (Some(true), Some(false))
    );
    assert_eq!(moment.revs.max, Some(1_800.0));
    let of_the_shifts = shown
        .iter()
        .rev()
        .find_map(|one| one.lesson.clone())
        .unwrap();
    assert_eq!(of_the_shifts.measure, GearboxMeasured::Pressure);
    assert_eq!(
        (of_the_shifts.way, of_the_shifts.down_to),
        (GearboxWay::UpAndDown, Some(3))
    );
    // Once the last has learned everything is read again before it is judged.
    let findings: Vec<_> = {
        let mut all: Vec<_> = shown.iter().map(|one| one.finding).collect();
        all.dedup();
        all
    };
    let (learning, good) = (Some(GearboxFinding::Learning), Some(GearboxFinding::Good));
    assert_eq!(findings, [None, learning, None, good]);
    let end = shown.last().unwrap();
    assert!(end.clutches.iter().all(|one| one.time.learned >= Some(3)));
    // The whole of it takes under a minute.
    assert!(shown.len() < 600, "{}", shown.len());
}

#[test]
fn a_gearbox_with_a_lever_to_move_says_so_before_the_drive_and_after() {
    let shown = checked("nine", BenchGearbox::Learning, as_it_is);
    use GearboxHint::*;
    let hints = told(&shown);
    assert_eq!(
        hints[..6],
        [
            (MoveTheLever, 4),
            (TakeTheGear, 4),
            (FewerRevs, 4),
            (MoreGas, 4),
            (GoesWell, 4),
            (TakeTheGear, 3),
        ]
    );
    // What teaches one gear at a time is left after every time it taught.
    let left = hints.iter().position(|one| *one == (LeaveTheGear, 3));
    let left = left.unwrap_or_else(|| panic!("{hints:?}"));
    assert_eq!(
        hints[left - 1..left + 2],
        [(GoesWell, 3), (LeaveTheGear, 3), (TakeTheGear, 3)]
    );
    let end = shown.last().unwrap();
    assert_eq!(end.finding, Some(GearboxFinding::Good));
    assert!(end.lever_after);
    // Its pressure is shown, and nobody judges it.
    assert_eq!(end.clutches[0].pressure.mark, GearboxMark::NotJudged);
    assert_eq!(end.pressure.as_ref().unwrap().max, None);
    assert_eq!(end.clutches[0].mark, GearboxMark::Good);
}

/// The answers of a module whose driver holds this gear as he should, and whose
/// clutches have learned the time so many times and go on so.
fn held(gear: u8, learned: [u8; 3]) -> impl Fn(&[u8]) -> Option<Vec<u8>> {
    let [a, b, c] = learned;
    move |request: &[u8]| {
        let data = match request {
            [0x22, 0x0B, 0x02] => vec![0, a, 0, b, 0, c],
            [0x22, 0x0B, 0x05] => vec![gear],
            [0x22, 0x0B, 0x06] => vec![0x15, 0x18],
            [0x22, 0x0B, 0x07] => vec![0x00, 0x50],
            _ => return None,
        };
        Some([&[0x62, request[1], request[2]], &data[..]].concat())
    }
}

/// A clutch that learns nothing for a while though all is as it should be is
/// taught in its other gear, or by leaving the gear and coming back.
#[test]
fn a_clutch_slow_to_learn_is_taught_another_way() {
    use GearboxHint::*;
    let sound = BenchGearbox::Sound;
    let seen = seen_for(700, "eight", sound, held(3, [3, 3, 1]));
    assert_eq!(told(&seen), [(GoesWell, 3), (TryAnother, 6)]);
    let slow_in = seen.last().unwrap().lesson.as_ref().unwrap().slow_in;
    assert_eq!(slow_in, Some(3));
    let seen = seen_for(700, "eight", sound, held(5, [3, 1, 3]));
    assert_eq!(told(&seen), [(GoesWell, 5), (TryAnother, 5)]);
    // Not before the three quarters of a minute are over.
    let waited = |one: &GearboxSnapshot| {
        let lesson = one.lesson.as_ref();
        lesson.map_or(true, |lesson| lesson.hint != TryAnother)
    };
    let waited = seen.iter().take_while(|one| waited(one)).count();
    assert!((450..=470).contains(&waited), "{waited}");
}

/// Whose module it is comes before anything it has learned; what the module
/// does not tell is not called good; and one that says nothing is not there.
#[test]
fn what_the_module_does_not_say_is_not_made_up() {
    let answers = |identifier: [u8; 2], given: Vec<u8>| {
        move |request: &[u8]| (request[1..] == identifier).then(|| given.clone())
    };
    let end = |instead: &dyn Fn(&[u8]) -> Option<Vec<u8>>| {
        checked("eight", BenchGearbox::Worn, instead).pop().unwrap()
    };
    let another = [&[0x62, 0xF1, 0x90], &b"SYNTHVEHC00000002"[..]].concat();
    let another = end(&answers([0xF1, 0x90], another));
    assert_eq!(another.finding, Some(GearboxFinding::AnotherCar));
    let blank = [&[0x62, 0xF1, 0x90], &[0xFF; 17][..]].concat();
    let blank = end(&answers([0xF1, 0x90], blank));
    assert_eq!(blank.car_number, GearboxCarNumber::NotCompared);
    assert_eq!(blank.finding, Some(GearboxFinding::Outside));

    let untold = end(&answers([0x0B, 0x01], vec![0x7F, 0x22, 0x31]));
    assert_eq!(untold.finding, Some(GearboxFinding::NotTold));
    assert_eq!(untold.clutches[2].time.mark, GearboxMark::Silent);
    assert_eq!(untold.clutches[2].pressure.mark, GearboxMark::Good);

    let silent = checked("eight", BenchGearbox::Worn, |_| Some(Vec::new()));
    let end = silent.last().unwrap();
    assert_eq!(end.verdict, Some(GearboxVerdict::NoAnswer));
    assert_eq!(end.finding, None);
}

/// The same through the core, with its own clock: offered, ended by itself,
/// and kept in the session.
#[test]
fn a_check_of_the_gearbox_is_kept_in_the_session() {
    let core = Arc::new(core_at(boxes("eight"), vehicle()));
    let offer = |powertrain: Option<&str>| {
        let mut request = asked(BENCH_VIN);
        request.context.powertrain = powertrain.map(str::to_string);
        core.gearbox_offer(request).unwrap()
    };
    assert_eq!(offer(Some("SYNTHENGINE")), GearboxOffer::Ready);
    assert_eq!(offer(Some("ANOTHER")), GearboxOffer::NoCheck);
    assert_eq!(offer(None), GearboxOffer::EngineNotStated);
    let older = core_at(library(), vehicle());
    let not_told = older.gearbox_offer(asked(BENCH_VIN)).unwrap();
    assert_eq!(not_told, GearboxOffer::NotInData);
    let mut another = asked(BENCH_VIN);
    another.context.powertrain = Some("ANOTHER".into());
    let refused = core.start_gearbox_check(another).unwrap();
    assert_eq!(refused.state, GearboxState::Idle);
    assert!(refused.error.is_some());

    let own = core.identify_vehicle().unwrap().vin.unwrap();
    core.start_gearbox_check(asked(&own)).unwrap();
    let end = to_its_end(
        &core,
        || core.get_gearbox_state().unwrap(),
        |seen| seen.state == GearboxState::Running,
    );
    assert_eq!(end.finding, Some(GearboxFinding::Good), "{end:?}");
    assert_eq!(end.car_number, GearboxCarNumber::Same);
    assert_eq!(end.route_validation, "SYNTHETIC");
    let session: Value = serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let kept = session["gearbox_checks"].as_array().unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["safety_class"], "READ_ONLY");
    assert_eq!(kept[0]["finding"], "GOOD");
    assert_eq!(kept[0]["clutches"][0]["time"]["value"], 12);
    assert_eq!(kept[0]["reads"].as_array().unwrap().len(), 10);
}
