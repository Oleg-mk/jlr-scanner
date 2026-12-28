//! SDD's check of the stop-start system (`ADR-0055`) from the library to the
//! verdict: a made-up check of the bench's car, driven round the block by the
//! bench's own trip. The trial goes by the clock, so the tests carry one of
//! their own and no second of theirs is waited for.

use super::*;
use crate::live_read_service::LIVE_READ_FLOOR;
use crate::stop_start_service::{StopStartService, StopStartStep};
use app_contracts::{
    StopStartMark, StopStartNeed, StopStartOffer, StopStartPage, StopStartRequest,
    StopStartSnapshot, StopStartStage, StopStartState, StopStartVerdict,
};
use diagnostic_session::stop_start::{CarCheck, CheckOffer};
use mongoose_jlr::MongooseUdsReadResult;
use sdd_ingest::{StopStartAdapter, StopStartWords};
use serde_json::json;
use std::cell::Cell;
use std::time::Instant;

/// What the made-up check asks for: a temperature, the engine's speed, the
/// road speed and the charge, and the flags of a dozen reasons.
fn table() -> String {
    let condition = |number: &str, address: &str, form: &str, limits: &str| {
        let [length, scale, offset, unit] = form.split(' ').collect::<Vec<_>>()[..] else {
            panic!("{form}")
        };
        let (min, max) = limits.split_once("..").unwrap();
        let (max, at_rest) = max.split_once(" and ").unwrap_or((max, ""));
        let at_rest = match at_rest.is_empty() {
            true => String::new(),
            false => format!(
                "<engine_stop_min>{at_rest}</engine_stop_min><engine_stop_max>{at_rest}</engine_stop_max>"
            ),
        };
        format!(
            "<param><param_number>{number}</param_number><module>SYNTHMOD</module>\
             <address>{address}</address><length>{length}</length><scale>{scale}</scale>\
             <offset>{offset}</offset><units>{}</units><min>{min}</min><max>{max}</max>{at_rest}</param>",
            unit.replace('_', " ")
        )
    };
    let flag = |bit: u32, by_driver: bool, further: &str| {
        format!(
            "<param><param_number>{bit}</param_number><title><driver_influence_section>{by_driver}\
             </driver_influence_section></title><mask>0x{:08X}</mask>{further}</param>",
            1u32 << bit
        )
    };
    let clear = "<pass_is_zero_on_stop>true</pass_is_zero_on_stop><pass_is_zero_on_start>true</pass_is_zero_on_start>";
    let pedal = "<pass_is_zero_on_stop>true</pass_is_zero_on_stop><pass_is_zero_on_start>false</pass_is_zero_on_start>";
    let belt = "<pass_is_zero_on_stop>false</pass_is_zero_on_stop><pass_is_zero_on_start>false</pass_is_zero_on_start>";
    let shown = format!("{clear}<include_check>false</include_check>");
    let lists: String = [("auto", "31,30,29,13,7"), ("manual", "31,30,29,13,7,22")]
        .map(|(name, flags)| {
            format!(
                "<param_list><param_list_name>{name}</param_list_name>\
                 <standard_params><pid_idents>1,4,6,10</pid_idents></standard_params>\
                 <bitmapped_params><ident>0A0B</ident><pid_idents>{flags}</pid_idents></bitmapped_params></param_list>"
            )
        })
        .concat();
    format!(
        "<param_data><param_lists>{lists}<param_list><param_list_name>none</param_list_name></param_list></param_lists>\
         <standard_params>{}{}{}{}</standard_params>\
         <bitmapped_params><ident>0A0B</ident><module>SYNTHMOD</module>{}{}{}{}{}{}</bitmapped_params></param_data>",
        condition("1", "0x0A46", "1 1 40 deg_C", "0..40"),
        condition("4", "0x0A0C", "2 0.25 0 Rpm", "550..1900 and 0"),
        condition("6", "0x0A0D", "1 1 0 km/h", "16..80 and 0"),
        condition("10", "0x0A28", "1 1 0 %", "66..100"),
        flag(31, true, clear),
        flag(30, false, clear),
        flag(29, false, clear),
        flag(13, true, belt),
        flag(7, false, &shown),
        flag(22, true, pedal),
    )
}

fn cars() -> String {
    [("VAL_AUTO", "auto", "MY10"), ("VAL_MANUAL", "manual", "MY11")]
        .map(|(gearbox, list, year)| {
            format!(
                "<vehicle><models><model>SYNTHA</model></models><engine>SYNTHENGINE</engine>\
                 <model_years><my>{year}</my></model_years><transmission>{gearbox}</transmission>\
                 <param_list_name>{list}</param_list_name><standard_param_list>none</standard_param_list></vehicle>"
            )
        })
        .concat()
}

fn words() -> StopStartWords {
    let said = |text: &str| json!({ "eng": text, "rus": text, "ukr": text });
    let row = |id: &str, name: &str| json!({ "id": id, "name": said(name), "good": said("fine"), "bad": said("asks for the engine") });
    let charge = json!({ "says": said("The charge is low."), "steps": [said("Drive for an hour.")], "page": "BATTERY" });
    let step = |text: &str| json!({ "steps": [said(text)] });
    serde_json::from_value(json!({
        "rows": [row("climate", "Climate"), row("clutch", "Clutch"), row("belt", "Belt"), row("supply", "Supply"), row("abs", "ABS")],
        "conditions": {
            "1": { "name": said("Outside"), "advice": step("Wait for other weather.") },
            "4": { "name": said("Engine speed"), "advice": step("Start the engine.") },
            "6": { "name": said("Road speed"), "advice": {} },
            "10": { "name": said("Charge"), "advice": charge },
        },
        "reasons": {
            "0A0B-31": { "row": "climate", "advice": step("Turn the fan down.") },
            "0A0B-30": { "row": "supply", "name": said("low charge"), "advice": charge },
            "0A0B-29": { "row": "supply", "advice": step("Look at the codes.") },
            "0A0B-13": { "row": "belt", "advice": step("Fasten the belt.") },
            "0A0B-7": { "row": "abs", "advice": step("Look at the codes.") },
            "0A0B-22": { "row": "clutch", "advice": step("Release the pedal.") },
        },
    }))
    .unwrap()
}

/// The bench's car with the made-up check in its library.
fn checked_library() -> KnowledgeLibrary {
    let cars = format!("<vehicles>{}</vehicles>", cars());
    let (batch, left_out) = StopStartAdapter::new(synthetic_source("bench-stop-start", &cars))
        .unwrap()
        .batch(&table(), &cars, &words())
        .unwrap();
    assert_eq!(left_out, Default::default());
    let mut all = manifests(PLATFORM, RUN_PROFILE, "", CCF, DIDS);
    all.push((
        "stop_start.json".into(),
        serde_json::to_string(&batch).unwrap(),
    ));
    library_from(&all)
}

fn asked(automatic: Option<bool>) -> StopStartRequest {
    StopStartRequest {
        context: vehicle(),
        vin: None,
        automatic,
    }
}

fn check_of(library: &KnowledgeLibrary, automatic: bool) -> CarCheck {
    match library.stop_start(&asked(Some(automatic)), None) {
        CheckOffer::Ready(check) => *check,
        other => panic!("{other:?}"),
    }
}

/// The whole trial, a tenth of a second to a read: what was shown after each.
/// `instead` may answer in the car's place, or with nothing for a module that
/// does not answer.
fn driven(
    automatic: bool,
    mood: BenchMood,
    instead: impl Fn(u16, &[u8]) -> Option<Vec<u8>>,
) -> Vec<StopStartSnapshot> {
    let library = checked_library();
    let mut car = bench_vehicle::BenchVehicle::in_a_mood(&library, &vehicle(), None, 1, mood);
    let mut service = StopStartService::new();
    let mut now = Instant::now();
    service.start(
        &library,
        None,
        &vehicle(),
        check_of(&library, automatic),
        now,
    );
    let mut shown = Vec::new();
    while shown.len() < 4_000 {
        match service.next_step(now) {
            StopStartStep::Ended => return shown,
            StopStartStep::Rest => {}
            StopStartStep::Ask(due) => {
                let request = due.transaction.encoded_payload().to_vec();
                let identifier = u16::from_be_bytes([request[1], request[2]]);
                let given = car.on_the_trip(&due.ecu_family, identifier, now);
                let given = given.expect("the trip answers whatever the check asks");
                let data = instead(identifier, &given).unwrap_or(given);
                let result = MongooseUdsReadResult {
                    route: VehicleRouteId::HsCan,
                    responder: 0x7E8,
                    request_payload: request.clone(),
                    raw_diagnostic_response: match data.is_empty() {
                        true => data,
                        false => [&[0x62, request[1], request[2]], data.as_slice()].concat(),
                    },
                    pending_responses: 0,
                    trace: Default::default(),
                };
                service.record(due.index, Ok(result), None, true, now);
            }
        }
        shown.push(service.snapshot(now));
        now += LIVE_READ_FLOOR;
    }
    panic!("the check has no end: {:?}", shown.last())
}

fn as_it_is(_: u16, _: &[u8]) -> Option<Vec<u8>> {
    None
}

/// The steps the car went through, each once.
fn steps(shown: &[StopStartSnapshot]) -> Vec<StopStartStage> {
    let mut steps: Vec<StopStartStage> = shown.iter().map(|one| one.stage).collect();
    steps.dedup();
    steps
}

fn names(shown: &StopStartSnapshot) -> Vec<Vec<&str>> {
    let of = |one: &app_contracts::StopStartHindrance| -> usize { one.names.len() };
    assert!(shown.hindrances.iter().all(|one| of(one) > 0));
    shown
        .hindrances
        .iter()
        .map(|one| one.names.iter().map(|name| name.eng.as_str()).collect())
        .collect()
}

fn mark(shown: &StopStartSnapshot, line: &str) -> StopStartMark {
    let found = shown.lines.iter().find(|one| one.id == line);
    found.unwrap_or_else(|| panic!("no line {line}")).mark
}

fn reading<'a>(shown: &'a StopStartSnapshot, id: &str) -> &'a app_contracts::StopStartReading {
    shown.readings.iter().find(|one| one.id == id).unwrap()
}

#[test]
fn the_check_is_the_cars_own_and_what_is_not_known_is_asked_for() {
    let library = checked_library();
    let offer = |request: &StopStartRequest| match library.stop_start(request, None) {
        CheckOffer::Ready(check) => (StopStartOffer::Ready, Some(check.automatic)),
        CheckOffer::NoCheck => (StopStartOffer::NoCheck, None),
        CheckOffer::NotInData => (StopStartOffer::NotInData, None),
        CheckOffer::EngineNotStated => (StopStartOffer::EngineNotStated, None),
        CheckOffer::GearboxNotStated => (StopStartOffer::GearboxNotStated, None),
    };
    assert_eq!(
        offer(&asked(None)),
        (StopStartOffer::GearboxNotStated, None)
    );
    for automatic in [true, false] {
        let said = offer(&asked(Some(automatic)));
        assert_eq!(said, (StopStartOffer::Ready, Some(automatic)));
    }
    let mut other = asked(Some(true));
    other.context.powertrain = None;
    assert_eq!(offer(&other), (StopStartOffer::EngineNotStated, None));
    other.context.powertrain = Some("ANOTHER".into());
    assert_eq!(offer(&other), (StopStartOffer::NoCheck, None));
    // The model's description covers 2010 and 2011, and the manual gearbox has
    // a check in the second of them only.
    let mut other = asked(None);
    other.context.year_breakpoint = Some("MY12".into());
    other.context.model_year = Some(2012);
    assert_eq!(offer(&other), (StopStartOffer::NoCheck, None));
}

/// A newer application on data of an earlier edition: of this car nothing is
/// known, and that is not "it has no such check".
#[test]
fn data_older_than_the_check_say_so() {
    let library = library_from(&manifests(PLATFORM, RUN_PROFILE, "", CCF, DIDS));
    let offer = library.stop_start(&asked(Some(true)), None);
    assert_eq!(offer, CheckOffer::NotInData);
}

#[test]
fn an_engine_that_stops_and_starts_by_itself_works() {
    let shown = driven(true, BenchMood::default(), as_it_is);
    assert_eq!(
        steps(&shown),
        [
            StopStartStage::Standing,
            StopStartStage::Driving,
            StopStartStage::Stopping,
            StopStartStage::Restarting
        ]
    );
    // Nothing is counted until everything was asked once; then the driver's
    // own come first, and what lets go goes out of the count.
    assert_eq!(shown[0].in_the_way, None);
    let first = shown.iter().find(|one| one.in_the_way.is_some()).unwrap();
    assert_eq!(first.in_the_way, Some(2));
    assert_eq!(names(first), [["Climate"], ["Belt"]]);
    assert_eq!(reading(first, "6").need, StopStartNeed::Above);
    assert_eq!(reading(first, "6").mark, StopStartMark::Waiting);
    assert_eq!(reading(first, "4").mark, StopStartMark::Good);
    let before = shown
        .iter()
        .rfind(|one| one.stage == StopStartStage::Standing)
        .unwrap();
    assert_eq!(before.in_the_way, Some(0));
    assert_eq!(names(before), Vec::<Vec<&str>>::new());

    let end = shown.last().unwrap();
    assert_eq!(end.state, StopStartState::Finished);
    assert_eq!(end.verdict, Some(StopStartVerdict::Works));
    assert!(end.top_speed.unwrap() > 30.0, "{:?}", end.top_speed);
    let (stopped, rested) = (end.stopped_after_ms.unwrap(), end.rested_ms.unwrap());
    assert!((500..=1_500).contains(&stopped), "{stopped} ms");
    assert!((8_000..=10_000).contains(&rested), "{rested} ms");
    assert!(end.hindrances.is_empty());
}

#[test]
fn an_engine_that_runs_on_is_told_by_what_stood_in_its_way() {
    let low = BenchMood {
        low_battery: true,
        ..BenchMood::default()
    };
    let shown = driven(true, low, as_it_is);
    let end = shown.last().unwrap();
    assert_eq!(end.verdict, Some(StopStartVerdict::NotStopped));
    assert_eq!((end.stood_ms, end.stand_limit_ms), (Some(10_000), 10_000));
    // The same is to be done for both: it is said once, and what the car
    // says of its supply as a whole is not told beside what it named.
    assert_eq!(names(end), [["Charge", "Supply"]]);
    assert_eq!(end.hindrances[0].reasons[0].eng, "low charge");
    assert_eq!(end.hindrances[0].page, Some(StopStartPage::Battery));
    let supply = end.lines.iter().find(|one| one.id == "supply").unwrap();
    assert_eq!(supply.says[0].eng, "low charge");
    assert_eq!(reading(end, "4").need, StopStartNeed::Nought);
    assert_eq!(reading(end, "4").mark, StopStartMark::Bad);
    // In motion nothing is a cross but what a number says of itself.
    let moving = shown
        .iter()
        .find(|one| one.stage == StopStartStage::Driving)
        .unwrap();
    assert_eq!(mark(moving, "supply"), StopStartMark::Waiting);
    assert_eq!(reading(moving, "10").mark, StopStartMark::Bad);
    assert!(moving.hindrances.is_empty());
}

#[test]
fn a_flag_sdd_only_shows_is_counted_once_the_car_was_driven() {
    let with_abs = |identifier: u16, given: &[u8]| {
        (identifier == 0x0A0B).then(|| {
            let word = u32::from_be_bytes(given.try_into().unwrap()) | 1 << 7;
            word.to_be_bytes().to_vec()
        })
    };
    let low = BenchMood {
        low_battery: true,
        ..BenchMood::default()
    };
    let shown = driven(true, low, |identifier, given| with_abs(identifier, given));
    let standing = shown
        .iter()
        .rfind(|one| one.stage == StopStartStage::Standing);
    assert_eq!(mark(standing.unwrap(), "abs"), StopStartMark::Waiting);
    let end = shown.last().unwrap();
    assert_eq!(mark(end, "abs"), StopStartMark::Bad);
    assert_eq!(names(end), [vec!["Charge", "Supply"], vec!["ABS"]]);
}

#[test]
fn an_engine_stopped_by_the_key_is_not_the_systems_doing() {
    let accessory = |identifier: u16, _: &[u8]| (identifier == 0xDD06).then(|| vec![0x64]);
    let shown = driven(true, BenchMood::default(), accessory);
    let end = shown.last().unwrap();
    assert_eq!(end.verdict, Some(StopStartVerdict::IgnitionOff));
}

#[test]
fn an_engine_that_stays_at_rest_did_not_start() {
    let stopped = Cell::new(false);
    let end = driven(true, BenchMood::default(), |identifier, given| {
        let revs = identifier == 0x0A0C;
        stopped.set(stopped.get() || (revs && given == [0, 0]));
        (revs && stopped.get()).then(|| vec![0, 0])
    })
    .pop()
    .unwrap();
    assert_eq!(end.verdict, Some(StopStartVerdict::NotStarted));
    assert!(end.stopped_after_ms.is_some());
    let rested = end.rested_ms.unwrap();
    assert!((285_000..287_000).contains(&rested), "{rested} ms");
}

#[test]
fn an_engine_module_that_goes_silent_ends_the_check() {
    let shown = driven(true, BenchMood::default(), |identifier, _| {
        (identifier == 0x0A0C).then(Vec::new)
    });
    let end = shown.last().unwrap();
    assert_eq!(end.verdict, Some(StopStartVerdict::NoAnswer));
    // Ten seconds of its silence, a tenth to a read.
    assert!((95..=110).contains(&shown.len()), "{}", shown.len());
}

#[test]
fn a_manual_gearbox_has_a_pedal_to_see_to() {
    let shown = driven(false, BenchMood::default(), as_it_is);
    let end = shown.last().unwrap();
    assert_eq!(end.verdict, Some(StopStartVerdict::Works));
    assert_eq!(end.stand_limit_ms, 15_000);
    // Pressed or released, the pedal is in nobody's way while the engine rests.
    assert!(shown
        .iter()
        .filter(|one| one.stage == StopStartStage::Restarting)
        .all(|one| mark(one, "clutch") == StopStartMark::Good));
}

/// The same through the core, with its own clock: begun, ended by the person,
/// and kept in the session.
#[test]
fn a_check_the_person_ends_is_kept_in_the_session() {
    let core = Arc::new(core_at(checked_library(), vehicle()));
    assert_eq!(
        core.stop_start_offer(asked(None)).unwrap(),
        StopStartOffer::GearboxNotStated
    );
    let refused = core.start_stop_start(asked(None)).unwrap();
    assert_eq!(refused.state, StopStartState::Idle);
    assert!(refused.error.is_some());

    core.start_stop_start(asked(Some(true))).unwrap();
    let looked_over = to_its_end(
        &core,
        || core.get_stop_start_state().unwrap(),
        |seen| seen.in_the_way.is_none(),
    );
    assert_eq!(looked_over.in_the_way, Some(2), "{looked_over:?}");
    assert_eq!(looked_over.route_validation, "SYNTHETIC");
    let ended = core.stop_stop_start().unwrap();
    assert_eq!(ended.verdict, Some(StopStartVerdict::Ended));

    let session: serde_json::Value =
        serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let kept = session["stop_start_checks"].as_array().unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["safety_class"], "READ_ONLY");
    assert_eq!(kept[0]["verdict"], "ENDED");
    assert_eq!(kept[0]["hindrances"][0]["names"][0]["eng"], "Climate");
    assert_eq!(kept[0]["reads"].as_array().unwrap().len(), 5);
}
