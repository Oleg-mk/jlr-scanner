//! SDD's check of whether every gear engages and holds (`ADR-0057`, amended on
//! 2026-12-30) from the library to the verdict: a made-up gearbox in the
//! bench's car, driven through its gears. The seconds go by a clock the tests
//! carry with them, and none of them is waited for.

use super::*;
use crate::adapter_unavailable;
use crate::gears_service::{GearsService, GearsStep};
use crate::live_read_service::LIVE_READ_FLOOR;
use app_contracts::{
    GearboxRequest, GearsFinding, GearsHint, GearsMark, GearsPlace, GearsSnapshot, GearsState,
    GearsVerdict,
};
use bench_vehicle::BenchGearbox;
use mongoose_jlr::MongooseUdsReadResult;
use sdd_ingest::GearsShelf;
use serde_json::{json, Value};
use std::time::Instant;

const ASKED: u16 = 0x0C01;
const ENGAGED: u16 = 0x0C02;
const REVS: u16 = 0x0C03;
const OIL: u16 = 0x0C04;
const MODE: u16 = 0x0C05;

/// A gearbox whose gears are each to stay in for so long; the revs and the
/// mode are another module's to tell. A car with the second engine has it too:
/// the menu asks for an automatic gearbox and for nothing else.
fn gearbox_held_for(seconds: u16) -> KnowledgeLibrary {
    let place = |name: &str, asked: u8, engaged: u8| json!({ "name": name, "asked": asked, "engaged": engaged });
    let gear = |number: u8| json!({ "name": number.to_string(), "asked": number, "engaged": number, "on_the_road": true });
    let mut places = vec![place("P", 70, 70), place("N", 50, 128), place("R", 60, 130)];
    places.extend((1..=5).map(gear));
    let parts = json!({
        "module": "SYNTHMOD",
        "asked": ASKED,
        "engaged": ENGAGED,
        "readings": [
            { "role": "ENGINE_SPEED", "module": "OTHERMOD", "identifier": REVS, "length": 2, "scale": 0.25, "offset": 0.0 },
            { "role": "OIL", "identifier": OIL, "length": 1, "scale": 1.0, "offset": -40.0 },
        ],
        "mode": { "module": "OTHERMOD", "identifier": MODE, "is": 7 },
        "places": places,
        "held": seconds,
        "oil": { "min": 50.0, "max": 110.0 },
        "revs": { "min": 1_000.0, "max": 3_000.0 },
    });
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHA", "MY10").unwrap();
    let mut shelf = GearsShelf::new(serde_json::from_value(parts).unwrap(), timeline).unwrap();
    let menu = "<configmenu><menuitem id=\"1\" parentid=\"0\"><qualifier>\
         <qual type=\"CM_QUAL_TRANS_TYPE\" value=\"VAL_AUTO\"/></qualifier>\
         <job_list><job id=\"J\" type=\"SA_TCMFuncVal_01\"/></job_list></menuitem></configmenu>";
    shelf.insert(menu, "SYNTHA", "MY10").unwrap();
    let batch = shelf.batch(&synthetic_source("bench-gears", menu)).unwrap();
    // The module that tells the revs is put where a way to it is known.
    let platform = PLATFORM.replace("<network>CAN_MS</network>", "<network>CAN_HS</network>");
    let mut all = manifests(&platform, RUN_PROFILE, "", CCF, DIDS);
    all.push((
        "gearbox_gears.json".into(),
        serde_json::to_string(&batch).unwrap(),
    ));
    library_from(&all)
}

/// The check of the bench's car in so many reads, a tenth of a second to each,
/// and what was shown after every one. `instead` may answer in a module's
/// place: it is told the read's number and the request; with nothing in its
/// answer nobody answers.
fn seen(
    reads: usize,
    state: BenchGearbox,
    instead: impl Fn(usize, &[u8]) -> Option<Vec<u8>>,
) -> (GearsService, Vec<GearsSnapshot>) {
    let library = gearbox_held_for(10);
    let mood = BenchMood {
        gearbox: state,
        ..BenchMood::default()
    };
    let mut car = bench_vehicle::BenchVehicle::in_a_mood(&library, &vehicle(), None, 1, mood);
    let its = library.gears(&vehicle(), None, None).expect("a check");
    let mut service = GearsService::new();
    let mut now = Instant::now();
    service.start(&library, None, &vehicle(), its, now);
    let mut shown = Vec::new();
    while shown.len() < reads {
        match service.next_step(now) {
            GearsStep::Ended => break,
            GearsStep::Rest => {}
            GearsStep::Ask(due) => {
                let request = due.transaction.encoded_payload().to_vec();
                let given = instead(shown.len(), &request).unwrap_or_else(|| match request[..] {
                    [0x22, high, low] => {
                        let identifier = u16::from_be_bytes([high, low]);
                        match car.on_the_trip(&due.ecu_family, identifier, now) {
                            Some(told) => [&[0x62, high, low], &told[..]].concat(),
                            None => vec![0x7F, 0x22, 0x31],
                        }
                    }
                    _ => vec![0x59, 0x02, 0xFF, 0x27, 0x04, 0x07, 0x08],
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
    (service, shown)
}

fn as_it_is(_: usize, _: &[u8]) -> Option<Vec<u8>> {
    None
}

/// One number of the car's told otherwise, at whatever moment.
fn told_as(identifier: u16, bytes: &'static [u8]) -> impl Fn(usize, &[u8]) -> Option<Vec<u8>> {
    let [high, low] = identifier.to_be_bytes();
    move |_, request| (*request == [0x22, high, low]).then(|| [&[0x62, high, low], bytes].concat())
}

fn refused(identifiers: &'static [u16]) -> impl Fn(usize, &[u8]) -> Option<Vec<u8>> {
    move |_, request| {
        let is_it = |one: &u16| request[1..] == one.to_be_bytes();
        (request[0] == 0x22 && identifiers.iter().any(is_it)).then(|| vec![0x7F, 0x22, 0x31])
    }
}

/// What the person was told on the way, each word once in its turn.
fn told(shown: &[GearsSnapshot]) -> Vec<(GearsHint, String)> {
    let now = shown.iter().filter_map(|one| one.now.as_ref());
    let mut words: Vec<_> = now.map(|now| (now.hint, now.gear.clone())).collect();
    words.dedup();
    words
}

fn marks(gears: &[GearsPlace]) -> Vec<(&str, GearsMark, u32)> {
    let its = gears.iter();
    its.map(|gear| (gear.name.as_str(), gear.mark, gear.seconds))
        .collect()
}

#[test]
fn every_gear_that_engages_stays_in_for_its_time_and_the_check_ends_by_itself() {
    let (_, shown) = seen(3_000, BenchGearbox::Sound, as_it_is);
    let end = shown.last().unwrap();
    assert_eq!(end.verdict, Some(GearsVerdict::Done), "{end:?}");
    assert_eq!(end.finding, Some(GearsFinding::Good));
    let names = ["P", "N", "R", "1", "2", "3", "4", "5"];
    let held = names.map(|name| (name, GearsMark::Held, 10));
    assert_eq!(marks(&end.gears), held);
    assert_eq!(end.gears[2].clutches, ["B", "D"]);
    assert_eq!(end.gears[6].in_vain, None);
    // Said in time: what is wrong before the seconds of a gear can count, and
    // of one that is held the next.
    use GearsHint::*;
    let words = told(&shown);
    let of = |hint: GearsHint, gear: &str| (hint, gear.to_string());
    let expected = [
        of(Hold, "P"),
        of(Select, "N"),
        of(Hold, "N"),
        of(Select, "R"),
        of(Hold, "R"),
        of(Select, "1"),
        of(ChooseSport, "1"),
        of(FewerRevs, "1"),
        of(Hold, "1"),
        of(Select, "2"),
        of(Hold, "2"),
        of(Select, "3"),
        of(Hold, "3"),
        of(Select, "4"),
        of(Hold, "4"),
        of(Select, "5"),
        of(Hold, "5"),
    ];
    assert_eq!(words, expected);
    // The first number on the way, and what the last of them was.
    let first = shown.iter().find_map(|one| one.now.clone()).unwrap();
    assert_eq!((first.seconds, first.on_the_road), (Some(10), false));
    let seventh = shown.iter().find(|one| one.gears[0].seconds == 7).unwrap();
    assert_eq!(seventh.gears[0].mark, GearsMark::Holding);
    assert_eq!(seventh.now.as_ref().unwrap().seconds, Some(3));
    // On the spot the revs are held against nothing.
    let revs = &seventh.moment.revs;
    assert_eq!((revs.fits, revs.max), (None, Some(3_000.0)));
    assert_eq!(seventh.moment.sport, Some(false));
    let moment = &end.moment;
    assert_eq!(moment.engaged.as_deref(), Some("5"));
    assert_eq!(
        (moment.revs.fits, moment.oil.fits),
        (Some(true), Some(true))
    );
    assert_eq!(moment.sport, Some(true));
}

#[test]
fn a_gear_asked_for_in_vain_does_not_engage_and_it_is_said_what_stayed_in() {
    let (mut service, shown) = seen(3_000, BenchGearbox::Slipping, as_it_is);
    let end = shown.last().unwrap();
    assert_eq!(end.verdict, Some(GearsVerdict::Done), "{end:?}");
    assert_eq!(end.finding, Some(GearsFinding::Fails));
    let of = |at: usize| {
        let gear = &end.gears[at];
        (gear.mark, gear.stayed.as_deref(), gear.clutches.len())
    };
    assert_eq!(of(5), (GearsMark::Held, None, 1));
    assert_eq!(of(6), (GearsMark::Fails, Some("3"), 1));
    assert_eq!(of(7), (GearsMark::Fails, Some("3"), 2));
    assert!((13..=14).contains(&end.gears[6].in_vain.unwrap()));
    assert_eq!(end.gearbox_codes, Some(vec!["P2704".to_string()]));
    let fails = shown.iter().filter_map(|one| one.now.as_ref());
    let mut fails = fails.filter(|now| now.hint == GearsHint::DoesNotEngage);
    let first = fails.next().unwrap();
    assert_eq!((first.gear.as_str(), first.seconds), ("4", Some(5)));

    let (report, _) = service.take_report_json().unwrap();
    let report: Value = serde_json::from_str(&report).unwrap();
    assert_eq!(report["finding"], "FAILS");
    assert_eq!(report["gears"][6]["inVain"], end.gears[6].in_vain.unwrap());
    assert_eq!(report["gone_without"], json!([]));
    let is_slip = |one: &Value| one["asked"] == 4 && one["engaged"] == 3;
    assert!(report["changes"].as_array().unwrap().iter().any(is_slip));
}

#[test]
fn ended_by_the_person_the_check_keeps_what_it_has_seen() {
    let stopped = |state: BenchGearbox, reads: usize| {
        let (mut service, _) = seen(reads, state, as_it_is);
        service.finish(GearsVerdict::Ended);
        service.snapshot()
    };
    let end = stopped(BenchGearbox::Sound, 300);
    assert_eq!(end.verdict, Some(GearsVerdict::Ended));
    assert_eq!(end.finding, Some(GearsFinding::Unfinished));
    assert_eq!(
        marks(&end.gears)[..3],
        [
            ("P", GearsMark::Held, 10),
            ("N", GearsMark::Held, 10),
            ("R", GearsMark::Waiting, 0)
        ]
    );
    // A gear has failed by then: that is what the check says, and not that it
    // was broken off.
    let end = stopped(BenchGearbox::Slipping, 870);
    assert_eq!(end.verdict, Some(GearsVerdict::Done), "{end:?}");
    assert_eq!(end.finding, Some(GearsFinding::Fails));
    assert_eq!(end.gears[7].mark, GearsMark::Waiting);
}

#[test]
fn a_gear_that_was_out_for_a_moment_begins_its_seconds_anew() {
    let [high, low] = ENGAGED.to_be_bytes();
    let slips_once = |read: usize, request: &[u8]| {
        let is_then = (60..70).contains(&read) && *request == [0x22, high, low];
        is_then.then(|| vec![0x62, high, low, 128])
    };
    let (_, shown) = seen(150, BenchGearbox::Sound, slips_once);
    let seconds: Vec<_> = shown.iter().map(|one| one.gears[0].seconds).collect();
    assert_eq!(seconds[58], 5);
    assert_eq!(shown[69].gears[0].mark, GearsMark::Waiting);
    // It was in for more than ten seconds by now, and not without a break.
    assert_eq!(seconds[130], 5);
    assert_eq!(shown[130].gears[0].in_vain, None);
}

#[test]
fn what_keeps_the_seconds_from_counting_is_said() {
    for (instead, hint) in [
        (told_as(REVS, &[0, 0]), GearsHint::StartTheEngine),
        (told_as(OIL, &[71]), GearsHint::WarmTheOil),
        (told_as(OIL, &[151]), GearsHint::LetItCool),
    ] {
        let (_, shown) = seen(100, BenchGearbox::Sound, instead);
        assert_eq!(told(&shown), [(hint, "P".to_string())]);
        assert_eq!(shown.last().unwrap().gears[0].mark, GearsMark::Waiting);
    }
}

#[test]
fn what_a_module_does_not_tell_is_gone_without_and_the_gears_are_not() {
    let (mut service, shown) = seen(3_000, BenchGearbox::Sound, refused(&[MODE, OIL, REVS]));
    let end = shown.last().unwrap();
    assert_eq!(end.finding, Some(GearsFinding::Good), "{end:?}");
    assert_eq!((end.moment.sport, end.moment.oil.value), (None, None));
    let (report, _) = service.take_report_json().unwrap();
    let report: Value = serde_json::from_str(&report).unwrap();
    assert_eq!(report["gone_without"], json!(["Revs", "Mode", "Oil"]));

    for untold in [&[ASKED], &[ENGAGED]] {
        let (_, shown) = seen(300, BenchGearbox::Sound, refused(untold));
        let end = shown.last().unwrap();
        assert_eq!(end.verdict, Some(GearsVerdict::Done));
        assert_eq!(end.finding, Some(GearsFinding::NotTold));
        assert!(shown.len() < 10, "{}", shown.len());
    }
    let (_, shown) = seen(300, BenchGearbox::Sound, |_, _| Some(Vec::new()));
    let end = shown.last().unwrap();
    assert_eq!(end.verdict, Some(GearsVerdict::NoAnswer));
}

/// The same through the core, with its own clock: offered, ended by the
/// person, and kept in the session.
#[test]
fn a_check_of_the_gears_is_kept_in_the_session() {
    let request = || GearboxRequest {
        context: vehicle(),
        vin: None,
    };
    let without = core_at(library(), vehicle());
    assert!(!without.gears_offer(request()).unwrap());
    let core = Arc::new(core_at(gearbox_held_for(1), vehicle()));
    assert!(core.gears_offer(request()).unwrap());
    core.start_gears_check(request()).unwrap();
    let is_held = |seen: &GearsSnapshot| seen.gears[0].mark == GearsMark::Held;
    let seen = to_its_end(
        &core,
        || core.get_gears_state().unwrap(),
        |seen| seen.state == GearsState::Running && !is_held(seen),
    );
    assert!(is_held(&seen), "{seen:?}");
    let end = core.stop_gears_check().unwrap();
    assert_eq!(end.verdict, Some(GearsVerdict::Ended));
    assert_eq!(end.route_validation, "SYNTHETIC");
    let session: Value = serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let kept = session["gears_checks"].as_array().unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["safety_class"], "READ_ONLY");
    assert_eq!(kept[0]["finding"], "UNFINISHED");
    assert_eq!(kept[0]["gears"][0]["mark"], "HELD");
}
