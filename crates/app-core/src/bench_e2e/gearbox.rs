//! SDD's check of what the automatic gearbox has learned (`ADR-0057`) from the
//! library to the verdict: two made-up gearboxes in the bench's car, one of
//! them driven until it has learned. An older one is checked for the wear of
//! one clutch. The drive goes by the clock, so the tests carry one of their own
//! and no second of theirs is waited for.

use super::*;
use crate::adapter_unavailable;
use crate::gearbox_service::{GearboxService, GearboxStep};
use crate::live_read_service::LIVE_READ_FLOOR;
use app_contracts::{
    GearboxCarNumber, GearboxClutch, GearboxEnd, GearboxFinding, GearboxHint, GearboxMark,
    GearboxMeasured, GearboxOffer, GearboxPoint, GearboxRequest, GearboxShift, GearboxSnapshot,
    GearboxState, GearboxVerdict, GearboxWay, GearboxWear,
};
use bench_vehicle::BenchGearbox;
use diagnostic_session::gearbox::GearboxOffer as CarGearboxOffer;
use knowledge::{IngestionBatch, KnowledgeError};
use mongoose_jlr::MongooseUdsReadResult;
use sdd_ingest::{GearboxShelf, GearboxWearShelf, ModelYearTimeline};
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
    // No car of these tests has the older one, and it is known that none has.
    library_of_two(&batch, &older_shelf("").unwrap())
}

fn library_of_two(newer: &IngestionBatch, older: &IngestionBatch) -> KnowledgeLibrary {
    // The module that tells the revs is put where a way to it is known.
    let platform = PLATFORM.replace("<network>CAN_MS</network>", "<network>CAN_HS</network>");
    let mut all = manifests(&platform, RUN_PROFILE, "", CCF, DIDS);
    for (name, batch) in [("gearbox.json", newer), ("gearbox_wear.json", older)] {
        all.push((name.into(), serde_json::to_string(batch).unwrap()));
    }
    library_from(&all)
}

/// An older gearbox: five clutches with a pressure and no time, the fifth
/// judged, and the revs told by another module.
fn older_shelf(items: &str) -> Result<IngestionBatch, KnowledgeError> {
    let range = |min: f64, max: f64| json!({ "min": min, "max": max });
    let reading = |role: &str,
                   identifier: u16,
                   length: u8,
                   scale: f64,
                   offset: f64,
                   module: Value| json!({ "role": role, "identifier": identifier, "length": length, "scale": scale, "offset": offset, "module": module });
    let clutch = |name: &str, at: u8, from: u8, to: Value| json!({ "name": name, "at": at, "engages": { "from": from, "to": to } });
    let lesson = |clutch: &str, way: &str, gear: u8| json!({ "measure": "PRESSURE", "clutch": clutch, "way": way, "gear": gear, "torque": range(60.0, 120.0) });
    let kind = json!({
        "id": "six",
        "module": "SYNTHMOD",
        "clutches": [
            clutch("A", 0, 5, json!(4)), clutch("B", 2, 2, json!(3)), clutch("C", 4, 1, json!(2)),
            clutch("D", 6, 5, Value::Null), clutch("E", 8, 3, json!(4)),
        ],
        "pressure": { "identifier": 0x0B13, "learned": 0x0B14, "unit": "mbar", "scale": range(-450.0, 700.0) },
        "wear": { "clutch": "E", "from": 400 },
        "learned_from": 3,
        "readings": [
            reading("GEAR", 0x0B05, 1, 1.0, 0.0, Value::Null),
            reading("ENGINE_SPEED", 0x0B06, 2, 0.25, 0.0, json!("OTHERMOD")),
            reading("TORQUE", 0x0B07, 2, 1.0, 0.0, Value::Null),
            reading("OIL", 0x0B08, 1, 1.0, -40.0, Value::Null),
        ],
        "places": [{ "code": 70, "name": "P" }, { "code": 15 }],
        "oil": range(50.0, 100.0),
        "top": 5,
        "lessons": [
            lesson("C", "SHIFT_UP", 1), lesson("B", "SHIFT_UP", 2), lesson("E", "SHIFT_UP", 3),
            lesson("A", "ROLL_DOWN", 5), lesson("D", "BRAKE", 5),
        ],
    });
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHA", "MY10").unwrap();
    let mut shelf = GearboxWearShelf::new(serde_json::from_value(kind).unwrap(), timeline)?;
    let menu = format!("<configmenu>{items}</configmenu>");
    shelf.insert(&menu, "SYNTHA", "MY10")?;
    shelf.batch(&synthetic_source("bench-gearbox-wear", &menu))
}

const WEAR: &str = "<menuitem id=\"1\" parentid=\"0\"><job_list>\
    <job id=\"J\" type=\"SA_ZFLeadFreeBushWear_01\"/></job_list></menuitem>";

/// The menu's item of the drive for these engines, with what it sets for it.
fn drive(engines: &str, sets: &str) -> String {
    format!(
        "<menuitem id=\"2\" parentid=\"0\"><qualifier>{engines}</qualifier><job_list>\
         <job id=\"S\" type=\"EVALUATE_EXPRESSION\">{sets}</job>\
         <job id=\"J\" type=\"GA_ZF_TX_Adapt_01\"/></job_list></menuitem>"
    )
}

fn set(name: &str, value: &str) -> String {
    format!("<expression stored_name=\"{name}\" value=\"{value}\"/>")
}

/// Cars of one model-year with the older gearbox and these drives.
fn older(items: &str) -> KnowledgeLibrary {
    let none = GearboxShelf::new(Default::default(), ModelYearTimeline::new()).unwrap();
    let none = none.batch(&synthetic_source("bench-gearbox", "none"));
    library_of_two(&none.unwrap(), &older_shelf(items).unwrap())
}

/// The library of a test's gearbox, by its name.
fn library_for(kind: &str) -> KnowledgeLibrary {
    let braked = set("CLUTCH_A_LABEL", "5 >> Brake (Hold Brake 10s)");
    match kind {
        "six" => older(&(WEAR.to_string() + &drive("", ""))),
        "six, braked" => older(&(WEAR.to_string() + &drive("", &braked))),
        "six, no drive" => older(WEAR),
        _ => boxes(kind),
    }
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
    seen_by(reads, kind, state, |request, _| instead(request))
}

/// The same, with what the page last said before the eyes of the one who drives.
fn seen_by(
    reads: usize,
    kind: &str,
    state: BenchGearbox,
    mut instead: impl FnMut(&[u8], Option<&GearboxSnapshot>) -> Option<Vec<u8>>,
) -> Vec<GearboxSnapshot> {
    let library = library_for(kind);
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
                let given = instead(&request, shown.last()).unwrap_or_else(|| match request[..] {
                    [0x22, 0xF1, 0x90] => [&[0x62, 0xF1, 0x90], BENCH_VIN.as_bytes()].concat(),
                    [0x22, high, low] => {
                        let identifier = u16::from_be_bytes([high, low]);
                        // The engine's module is the gearbox's to speak for
                        // only while the gearbox is asked what it has learned.
                        match car.on_the_trip(&due.ecu_family, identifier, now) {
                            Some(told) => [&[0x62, high, low], &told[..]].concat(),
                            None => vec![0x7F, 0x22, 0x31],
                        }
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
    let time = first.time.as_ref().unwrap();
    assert_eq!((time.value, time.learned), (Some(12), Some(9)));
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
            (StartAgain, 5),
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
    let has_learned = |one: &GearboxClutch| one.time.as_ref().unwrap().learned >= Some(3);
    assert!(end.clutches.iter().all(has_learned));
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
    assert_eq!(blank.car_number, GearboxCarNumber::Untold);
    assert_eq!(blank.finding, Some(GearboxFinding::Outside));

    let untold = end(&answers([0x0B, 0x01], vec![0x7F, 0x22, 0x31]));
    assert_eq!(untold.finding, Some(GearboxFinding::NotTold));
    let time = untold.clutches[2].time.as_ref().unwrap();
    assert_eq!(time.mark, GearboxMark::Silent);
    assert_eq!(untold.clutches[2].pressure.mark, GearboxMark::Good);

    let silent = checked("eight", BenchGearbox::Worn, |_| Some(Vec::new()));
    let end = silent.last().unwrap();
    assert_eq!(end.verdict, Some(GearboxVerdict::NoAnswer));
    assert_eq!(end.finding, None);
}

/// The oil reaches one of an older gearbox's clutches by a bush that wears, and
/// that one is judged; the others are shown beside it.
#[test]
fn an_older_gearbox_is_checked_for_the_wear_of_one_clutch() {
    let end = checked("six", BenchGearbox::Sound, as_it_is).pop().unwrap();
    assert_eq!(end.finding, Some(GearboxFinding::Good));
    let marks: Vec<_> = end.clutches.iter().map(|one| one.mark).collect();
    use GearboxMark::{Good, NotJudged};
    assert_eq!(marks, [NotJudged, NotJudged, NotJudged, NotJudged, Good]);
    assert!(end.time.is_none() && end.clutches.iter().all(|one| one.time.is_none()));
    let (clutch, from) = ("E".to_string(), 400);
    assert_eq!(end.wear, Some(GearboxWear { clutch, from }));
    let nearest = point("E", GearboxMeasured::Pressure, 145, 400);
    assert_eq!(end.nearest, Some(nearest));
    let engages = [&end.clutches[0], &end.clutches[3]].map(|one| one.engages.unwrap());
    let shift = |from: u8, to: Option<u8>| GearboxShift { from, to };
    assert_eq!(engages, [shift(5, Some(4)), shift(5, None)]);
    // The engine is at rest, and it is its own module that says so.
    let moment = &end.moment;
    assert_eq!(
        (moment.revs.value, moment.oil.value),
        (Some(0.0), Some(31.0))
    );

    let end = checked("six", BenchGearbox::Worn, as_it_is).pop().unwrap();
    assert_eq!(end.finding, Some(GearboxFinding::Outside));
    let past = point("E", GearboxMeasured::Pressure, 520, 400);
    assert_eq!((&end.outside[..], end.nearest), (&[past][..], None));
    // Of the codes in the module, those such wear brings.
    assert_eq!((end.codes, end.wear_codes), (Some(1), vec!["P0730".into()]));
}

/// The limit itself is past it. It is said whatever the others still have to
/// learn; but not of a clutch that has learned too few times itself.
#[test]
fn wear_is_said_of_a_clutch_that_has_learned_and_of_no_other() {
    let found = |pressure: i16, learned: [u8; 5]| {
        let answer = move |request: &[u8]| {
            let data = match request {
                [0x22, 0x0B, 0x13] => [&[0; 8], &pressure.to_be_bytes()[..]].concat(),
                [0x22, 0x0B, 0x14] => learned.iter().flat_map(|times| [0, *times]).collect(),
                _ => return None,
            };
            Some([&[0x62, request[1], request[2]], &data[..]].concat())
        };
        let shown = seen_for(30, "six", BenchGearbox::Sound, answer);
        shown.last().unwrap().finding.unwrap()
    };
    use GearboxFinding::{Good, Learning, Outside};
    assert_eq!(found(399, [3; 5]), Good);
    assert_eq!(found(400, [3; 5]), Outside);
    assert_eq!(found(400, [0, 1, 3, 3, 3]), Outside);
    assert_eq!(found(520, [3, 3, 3, 3, 2]), Learning);
    assert_eq!(found(-90, [3, 3, 3, 1, 3]), Learning);
}

#[test]
fn an_older_gearbox_is_taught_by_the_shifts_the_roll_and_the_brake() {
    use GearboxHint::{Brake, GoUp, LetItRoll};
    let shown = checked("six", BenchGearbox::Learning, as_it_is);
    let first = shown.iter().find_map(|one| one.lesson.clone()).unwrap();
    assert_eq!(first.clutches, ["E", "A", "D"]);
    assert_eq!((first.gear, first.down_to), (5, Some(4)));
    assert_eq!(first.ends, GearboxEnd::BrakeHeld);
    let around = [(GoUp, 5), (LetItRoll, 5), (Brake, 5)];
    assert_eq!(told(&shown), [around, around].concat());
    // The brake is held for ten seconds once the car stands.
    let hints: Vec<_> = shown
        .iter()
        .filter_map(|one| Some((one.lesson.as_ref()?.hint, one.moment.gear.clone()?)))
        .collect();
    let begins = hints.iter().position(|one| *one == (Brake, "1".into()));
    let held = hints[begins.unwrap()..].iter();
    let held = held.take_while(|(hint, _)| *hint == Brake).count();
    assert!((98..=106).contains(&held), "{held}");
    let end = shown.last().unwrap();
    assert_eq!(end.finding, Some(GearboxFinding::Good));
    assert!(shown.len() < 700, "{}", shown.len());

    // Where one that rolls elsewhere is taught by the brake too, none rolls.
    let shown = checked("six, braked", BenchGearbox::Learning, as_it_is);
    let around = [(GoUp, 5), (Brake, 5)];
    assert_eq!(told(&shown), [around, around].concat());
}

/// He does what the page says and nothing else, a gear at a time; each clutch
/// learns by the shift that teaches it. Whoever drives so is done with it.
#[test]
fn one_who_drives_as_the_page_says_teaches_every_clutch() {
    // What teaches each clutch, in the order its module tells of them: up from
    // this gear, down from it with the pedal let go, or the brake held. One with
    // nothing has learned already.
    use GearboxHint::{Brake, GoUp, LetItRoll, StartAgain};
    let up = |gear: u8| Some((GoUp, gear));
    let (rolls, stands) = (Some((LetItRoll, 5)), Some((Brake, 1)));
    let drives = [
        ("eight", 0x04, vec![up(1), None, Some((LetItRoll, 4))]),
        ("six", 0x14, vec![rolls, up(2), up(1), stands, up(3)]),
        ("six", 0x14, vec![rolls, None, None, None, up(3)]),
    ];
    for (kind, counts, taught_by) in drives {
        let (mut gear, mut asked, mut stood) = (1_u8, 0, 0);
        let has = |one: &Option<_>| if one.is_none() { 3 } else { 0 };
        let mut learned: Vec<u8> = taught_by.iter().map(has).collect();
        let shown = seen_by(3_000, kind, BenchGearbox::Sound, |request, last| {
            let data = match request {
                [0x22, 0x0B, low] if *low == counts => {
                    learned.iter().flat_map(|times| [0, *times]).collect()
                }
                [0x22, 0x0B, 0x05] => {
                    asked += 1;
                    let hint = last?.lesson.as_ref()?.hint;
                    stood = if hint == Brake && gear == 1 {
                        stood + 1
                    } else {
                        0
                    };
                    let is_held = stood == 20;
                    if asked % 3 == 0 || is_held {
                        let teaches = |one: &Option<_>| *one == Some((hint, gear));
                        let its = taught_by.iter().position(teaches);
                        if let Some(at) = its.filter(|_| hint != Brake || is_held) {
                            learned[at] += 1;
                        }
                        gear = match hint {
                            GoUp => gear + 1,
                            LetItRoll | Brake | StartAgain => gear.saturating_sub(1).max(1),
                            _ => gear,
                        };
                    }
                    vec![gear]
                }
                [0x22, 0x0B, 0x06] => vec![0x17, 0x70],
                [0x22, 0x0B, 0x07] => vec![0x00, 0x50],
                [0x22, 0x0B, 0x08] => vec![120],
                _ => return None,
            };
            Some([&[0x62, request[1], request[2]], &data[..]].concat())
        });
        let end = shown.last().unwrap();
        assert_eq!(
            end.finding,
            Some(GearboxFinding::Good),
            "{kind} {learned:?}"
        );
    }
}

/// A module whose program is too old tells no count, and nothing is made of the
/// pressure alone; and where SDD's menu has no drive none is made up.
#[test]
fn of_an_older_gearbox_too_only_what_is_known_is_said() {
    let refused = |request: &[u8]| (request[1..] == [0x0B, 0x14]).then(|| vec![0x7F, 0x22, 0x31]);
    let end = checked("six", BenchGearbox::Worn, refused).pop().unwrap();
    assert_eq!(end.finding, Some(GearboxFinding::NotTold));
    assert_eq!(end.clutches[4].mark, GearboxMark::Silent);

    let end = checked("six, no drive", BenchGearbox::Learning, as_it_is)
        .pop()
        .unwrap();
    assert_eq!(end.verdict, Some(GearboxVerdict::Done));
    assert_eq!(end.finding, Some(GearboxFinding::Learning));
    assert!(end.lesson.is_none());
}

/// Which cars have it hangs on the engine only where one of them has another
/// gearbox, or is taught in a way of its own.
#[test]
fn whose_gearbox_it_is_and_what_teaches_it_the_engine_says() {
    let is = |engine: &str| format!("<qual type=\"type\" value=\"{engine}\"/>");
    let anothers = drive(&is("ANOTHER"), &set("CLUTCH_ORDER", "EDCBA"));
    let warm = drive(&is("SYNTHENGINE"), &set("TX_TEMP", "TX_TEMP_0B18"));
    let library = older(&(WEAR.to_string() + &warm + &anothers));
    let of = |library: &KnowledgeLibrary, engine: Option<&str>| {
        let powertrain = engine.map(str::to_string);
        let context = VehicleContextInput {
            powertrain,
            ..vehicle()
        };
        library.gearbox(&context, None, None)
    };
    let CarGearboxOffer::Ready(its) = of(&library, Some("SYNTHENGINE")) else {
        panic!("no check");
    };
    assert_eq!(its.other_family.as_deref(), Some("OTHERMOD"));
    assert_eq!(its.kind.lessons.len(), 5);
    let mut asked = its.kind.readings.iter().map(|one| one.identifier);
    assert!(asked.any(|one| one == 0x0B18));
    assert_eq!(of(&library, Some("ANOTHER")), CarGearboxOffer::NoCheck);
    assert_eq!(of(&library, None), CarGearboxOffer::EngineNotStated);
    // One and the same with every engine: nobody is asked which it is.
    let alike = older(WEAR);
    assert!(matches!(of(&alike, None), CarGearboxOffer::Ready(_)));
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

    // An edition from before the older one's check does not say who has it.
    let mut before = manifests(PLATFORM, RUN_PROFILE, "", CCF, DIDS);
    let none = GearboxShelf::new(Default::default(), ModelYearTimeline::new()).unwrap();
    let none = none.batch(&synthetic_source("bench-gearbox", "none"));
    before.push((
        "gearbox.json".into(),
        serde_json::to_string(&none.unwrap()).unwrap(),
    ));
    let before = core_at(library_from(&before), vehicle());
    let not_told = before.gearbox_offer(asked(BENCH_VIN)).unwrap();
    assert_eq!(not_told, GearboxOffer::NotInData);
}
