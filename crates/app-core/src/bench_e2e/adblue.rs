//! SDD's two checks of the exhaust fluid (`ADR-0059`) from the library to the
//! finding: a made-up tank and catalyst in the bench's car. The sensor's rest
//! and the drive go by the clock, so the tests carry one of their own and no
//! second of theirs is waited for.

use super::*;
use crate::adapter_unavailable;
use crate::adblue_service::{AdBlueService, AdBlueStep};
use crate::both_ways::{EitherRequest, EitherResult};
use crate::live_read_service::LIVE_READ_FLOOR;
use app_contracts::{
    AdBlueCatalyst, AdBlueFinding, AdBlueHint, AdBlueOffer, AdBlueRequest, AdBlueSays,
    AdBlueSnapshot, AdBlueState, AdBlueVerdict,
};
use bench_vehicle::{BenchAdBlue, BenchVehicle};
use diagnostic_session::adblue::AdBlueOffer as CarAdBlueOffer;
use mongoose_jlr::{MongooseJ1979ReadResult, MongooseUdsReadResult};
use sdd_ingest::{AdBlueShelf, ModelYearTimeline};
use serde_json::{json, Value};
use std::cell::Cell;
use std::time::Instant;

const LEVEL: u16 = 0x0D01;
const FLUID: u16 = 0x0D02;
const CATALYST: u16 = 0x0D03;
const ORDINARY: u16 = 0x0D04;
/// Fifteen litres, and a height of the sensor for each and for some more.
const TABLE: &str = "<DEFLevel><Vehicle model=\"SYNTHA\" year=\"MY10\">\
    <qual type=\"CM_ENGINE_TYPE\" value=\"SYNTHENGINE\"/><MAX>15000</MAX>\
    <meas mm=\"0\" capacity=\"0\"/><meas mm=\"10\" capacity=\"1000\"/>\
    <meas mm=\"160\" capacity=\"16000\"/></Vehicle></DEFLevel>";
const BOTH: [&str; 2] = ["SA_DEFLevelCheck_01", "SA_SCRMonitor_01"];

fn parts() -> Value {
    let reading = |identifier: u16, at: u8, scale: f64, offset: f64| json!({ "identifier": identifier, "at": at, "length": 2, "scale": scale, "offset": offset, "signed": identifier == FLUID });
    let flag = |identifier: u16, at: u8, is: &[u8]| json!({ "identifier": identifier, "at": at, "is": is });
    let range = |to: f64, min: f64, max: f64| json!({ "to": to, "min": min, "max": max });
    json!({
        "module": "PCM",
        "level": reading(LEVEL, 0, 0.25, 0.0),
        "fluid": reading(FLUID, 0, 1.0, 0.0),
        "settles_s": 30, "short_by": 0.5, "over_by": 0.3,
        "drive": {
            "catalyst": reading(CATALYST, 4, 0.1, -270.0), "ammonia": reading(CATALYST, 6, 0.001, 0.0),
            "pressure": flag(CATALYST, 0, &[4]), "sensors": flag(CATALYST, 1, &[1]),
            "storing": flag(CATALYST, 2, &[1]), "ordinary": flag(ORDINARY, 0, &[0, 1]),
            "wanted": { "min": 205.0, "max": 300.0 }, "warm_from": 150.0,
            "stored": [range(214.96, 2.9, 4.0), range(249.96, 2.2, 4.0), range(279.96, 1.9, 3.0), range(319.96, 1.4, 3.0)],
            "minutes": 7,
        },
        "codes": [{ "code": "P2BAF", "says": "WARNING" }, { "code": "P203F", "says": "LOW" }, { "code": "P20E8", "says": "FAULT" }],
    })
}

fn library_with(programs: &[&str]) -> KnowledgeLibrary {
    library_of(programs, parts())
}

fn library_of(programs: &[&str], parts: Value) -> KnowledgeLibrary {
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHA", "MY10").unwrap();
    let parts = serde_json::from_value(parts).unwrap();
    let mut shelf = AdBlueShelf::new(parts, TABLE, Vec::new(), timeline).unwrap();
    let items = programs.iter().map(|program| {
        format!(
            "<menuitem id=\"74\" parentid=\"0\"><qualifier>\
             <qual type=\"CM_ENGINE_TYPE\" value=\"SYNTHENGINE\"/></qualifier>\
             <job_list><job id=\"J\" type=\"{program}\"/></job_list></menuitem>"
        )
    });
    let menu = format!("<configmenu>{}</configmenu>", items.collect::<String>());
    shelf.insert(&menu, "SYNTHA", "MY10").unwrap();
    let source = synthetic_source("bench-adblue", &menu);
    let batch = serde_json::to_string(&shelf.batch(&source).unwrap()).unwrap();
    // The module is the engine's, by its name and by the standard's address.
    let platform = PLATFORM.replace("SYNTHMOD", "PCM");
    let mut all = manifests(&platform, RUN_PROFILE, "", CCF, DIDS);
    all.push(("adblue.json".into(), batch));
    library_from(&all)
}

/// The bench's car and a check of it, with a clock of their own.
struct Checked {
    library: KnowledgeLibrary,
    car: BenchVehicle,
    service: AdBlueService,
    now: Instant,
    /// The larger tank it may have too.
    or_full: Option<f64>,
}

impl Checked {
    fn of(adblue: BenchAdBlue, programs: &[&str]) -> Self {
        let library = library_with(programs);
        let mood = BenchMood {
            adblue,
            ..BenchMood::default()
        };
        let car = BenchVehicle::in_a_mood(&library, &vehicle(), None, 0, mood);
        Self {
            library,
            car,
            service: AdBlueService::new(),
            now: Instant::now(),
            or_full: None,
        }
    }

    /// So many seconds of the check, or of the drive, and what was shown after
    /// every read. `instead` may answer in the module's place; with nothing it
    /// does not answer.
    fn go(
        &mut self,
        drives: bool,
        seconds: f64,
        instead: impl Fn(&[u8]) -> Option<Vec<u8>>,
    ) -> Vec<AdBlueSnapshot> {
        let CarAdBlueOffer::Ready(mut its) = self.library.adblue(&vehicle(), None, None) else {
            panic!("no check");
        };
        its.or_full = self.or_full;
        let request = AdBlueRequest {
            context: vehicle(),
            vin: None,
        };
        // Whatever was before is over, and the car stands again.
        self.now += Duration::from_secs(10);
        let begun = self.now;
        self.service
            .start(&self.library, None, &request, *its, drives, begun);
        let mut shown = Vec::new();
        while self.now.duration_since(begun).as_secs_f64() < seconds {
            let due = match self.service.next_step(self.now) {
                AdBlueStep::Ended => break,
                AdBlueStep::Rest => {
                    self.now += LIVE_READ_FLOOR;
                    continue;
                }
                AdBlueStep::Ask(due) => due,
            };
            let payload = match &due.transaction {
                EitherRequest::Module(transaction) => transaction.encoded_payload(),
                EitherRequest::Standard(transaction) => transaction.encoded_payload(),
            };
            let request_payload = payload.to_vec();
            let answer =
                instead(payload).or_else(|| self.car.answer_at(&due.ecu_family, payload, self.now));
            let answer = answer.filter(|answer| !answer.is_empty());
            let result = match &due.transaction {
                EitherRequest::Module(_) => EitherResult::Module(
                    answer
                        .map(|raw_diagnostic_response| MongooseUdsReadResult {
                            route: VehicleRouteId::HsCan,
                            responder: 0x7E8,
                            request_payload,
                            raw_diagnostic_response,
                            pending_responses: 0,
                            trace: Default::default(),
                        })
                        .ok_or_else(adapter_unavailable),
                ),
                EitherRequest::Standard(_) => EitherResult::Standard(
                    answer
                        .map(|raw_diagnostic_response| MongooseJ1979ReadResult {
                            route: VehicleRouteId::HsCan,
                            responder: 0x7E8,
                            request_payload,
                            raw_diagnostic_response,
                            pending_responses: 0,
                            trace: Default::default(),
                        })
                        .ok_or_else(adapter_unavailable),
                ),
            };
            self.service.record(due.index, result, None, true, self.now);
            shown.push(self.service.snapshot(self.now));
            self.now += LIVE_READ_FLOOR;
        }
        shown
    }

    fn standing(&mut self, instead: impl Fn(&[u8]) -> Option<Vec<u8>>) -> AdBlueSnapshot {
        let end = self.go(false, 60.0, instead).pop().unwrap();
        assert_eq!(end.state, AdBlueState::Finished, "{end:?}");
        assert_eq!(end.verdict, Some(AdBlueVerdict::Done), "{end:?}");
        end
    }
}

fn nothing_else(_: &[u8]) -> Option<Vec<u8>> {
    None
}

/// An answer in the module's place to one request for an identifier.
fn says(identifier: u16, told: &[u8]) -> impl Fn(&[u8]) -> Option<Vec<u8>> {
    let [high, low] = identifier.to_be_bytes();
    let answer = [&[0x62, high, low], told].concat();
    move |asked: &[u8]| (asked == [0x22, high, low]).then(|| answer.clone())
}

/// The module's codes, each with its state, in place of its own.
fn keeps(codes: &[([u8; 2], u8)]) -> impl Fn(&[u8]) -> Option<Vec<u8>> {
    let mut answer = vec![0x59, 0x02, 0xFF];
    for ([high, low], state) in codes {
        answer.extend([*high, *low, 0x00, *state]);
    }
    move |asked: &[u8]| (asked.first() == Some(&0x19)).then(|| answer.clone())
}

/// What the person was told on the road, each word once in its turn.
fn told(shown: &[AdBlueSnapshot]) -> Vec<AdBlueHint> {
    let roads = shown.iter().filter_map(|one| one.road.as_ref());
    let mut hints: Vec<_> = roads.map(|road| road.hint).collect();
    hints.dedup();
    hints
}

#[test]
fn what_may_be_added_is_said_when_the_sensor_has_come_to_rest() {
    let mut check = Checked::of(BenchAdBlue::Sound, &BOTH);
    let shown = check.go(false, 60.0, nothing_else);
    // The level stands there from the first second, and is judged at the end.
    let levels = shown.iter().filter_map(|one| one.level.clone());
    let left: Vec<u32> = levels.map(|one| one.settles_in).collect();
    assert!(left.windows(2).all(|pair| pair[1] <= pair[0]), "{left:?}");
    assert_eq!((left[0], left[left.len() - 1]), (30, 0));
    let before = &shown[shown.len() - 2];
    assert_eq!((before.state, before.finding), (AdBlueState::Running, None));
    assert!(shown.len() < 80, "{}", shown.len());

    let end = shown.last().unwrap();
    assert_eq!(end.verdict, Some(AdBlueVerdict::Done));
    assert_eq!(end.finding, Some(AdBlueFinding::MayAdd));
    let level = end.level.clone().unwrap();
    // 9.45 litres of 15, at 94.5 mm: a step of the sensor is 0.025 of one.
    assert_eq!(
        (level.litres, level.full, level.room),
        (Some(9.5), 15.0, Some(5.5))
    );
    assert!(!level.is_from_before && level.or_full.is_none());
    assert_eq!(end.faults.as_deref(), Some(&[][..]));
    assert_eq!(end.catalyst, AdBlueCatalyst::Tried);
    assert_eq!(end.moment.fluid.value, Some(16.0));
    assert_eq!(end.moment.catalyst.value, Some(19.0));
    assert_eq!(end.moment.catalyst.fits, None);
    assert_eq!(end.moment.engine_runs, Some(false));
    assert!(end.has_drive && end.road.is_none());
    let zone: Vec<_> = end.zone.iter().map(|one| (one.from, one.to)).collect();
    assert_eq!(zone[0].0, 205.0);
    assert_eq!(zone[zone.len() - 1].1, 300.0);
}

#[test]
fn a_warning_is_driven_away_and_the_engine_itself_says_when() {
    let mut check = Checked::of(BenchAdBlue::Warns, &BOTH);
    let end = check.standing(nothing_else);
    assert_eq!(end.finding, Some(AdBlueFinding::DriveNeeded));
    let warns = end.faults.unwrap();
    assert_eq!(warns.len(), 1);
    assert_eq!(
        (&*warns[0].code, warns[0].says, warns[0].in_force),
        ("P2BAF", AdBlueSays::Warning, true)
    );

    let shown = check.go(true, 200.0, nothing_else);
    use AdBlueHint::*;
    assert_eq!(
        told(&shown),
        [
            Reading,
            StartTheEngine,
            WarmUp,
            MoreGas,
            WaitForTheSensors,
            Hold,
            LessGas,
            Hold,
            HoldOn,
            SeeTheWarning
        ]
    );
    // Too hot is said beside the number, and the point is there.
    let hot = |one: &&AdBlueSnapshot| {
        let road = one.road.as_ref().unwrap();
        road.hint == LessGas && one.moment.catalyst.value == Some(318.0)
    };
    let hot = shown.iter().find(hot).unwrap();
    assert_eq!(hot.moment.catalyst.fits, Some(false));
    assert_eq!(hot.moment.catalyst.max, Some(300.0));
    let trail = &hot.road.as_ref().unwrap().trail;
    assert!(trail.len() > 8 && trail[0].catalyst == 19.0, "{trail:?}");

    let end = shown.last().unwrap();
    assert_eq!(end.verdict, Some(AdBlueVerdict::Done));
    assert_eq!(end.finding, Some(AdBlueFinding::CatalystGood));
    let road = end.road.as_ref().unwrap();
    assert!((78..85).contains(&road.seconds), "{road:?}");
    // In the zone from about the 22nd second to the 43rd and from the 54th on;
    // it all began anew when the ammonia was being taken in, and did not stop.
    assert!((38..50).contains(&road.right_seconds), "{road:?}");
    assert!(road.storing_seconds >= Some(14) && road.tells_the_end);
    // The level is the one from before the drive, and the code is still kept.
    let level = end.level.clone().unwrap();
    assert_eq!((level.litres, level.settles_in), (Some(14.2), 0));
    assert!(level.is_from_before);
    let code = &end.faults.as_ref().unwrap()[0];
    assert_eq!((&*code.code, code.in_force), ("P2BAF", false));

    // Checked once more, standing: nothing asks for a drive.
    let again = check.standing(nothing_else);
    assert_eq!(again.finding, Some(AdBlueFinding::MayAdd));
}

/// What a model keeps besides is drawn by chance. One that is there to show a
/// trouble of its exhaust has no other of it: a fault so drawn stood before
/// the drive its warning is there for (2026-12-29).
#[test]
fn a_model_that_warns_has_no_other_fault_of_its_exhaust_by_chance() {
    let mut parts = parts();
    let codes = parts["codes"].as_array_mut().unwrap();
    // What the bench falls back on where the library describes no codes.
    codes.push(json!({ "code": "U0100", "says": "FAULT" }));
    let library = library_of(&BOTH, parts);
    let kept = |adblue: BenchAdBlue, scenario: u32| -> Vec<[u8; 2]> {
        let mood = BenchMood {
            adblue,
            ..BenchMood::default()
        };
        let mut car = BenchVehicle::in_a_mood(&library, &vehicle(), None, scenario, mood);
        let answer = car.answer_at("PCM", &[0x19, 0x02, 0xAF], Instant::now());
        let answer = answer.unwrap();
        answer[3..].chunks(4).map(|one| [one[0], one[1]]).collect()
    };
    let drawn = |one: &u32| kept(BenchAdBlue::Sound, *one).contains(&[0xC1, 0x00]);
    let drawn: Vec<u32> = (1..30).filter(drawn).collect();
    assert!(!drawn.is_empty());
    for scenario in drawn {
        assert_eq!(kept(BenchAdBlue::Warns, scenario), [[0x2B, 0xAF]]);
    }
}

/// A sensor that sees nothing is not an empty tank: it is said, and what is
/// not connected is told from what is not seen.
#[test]
fn a_level_that_is_not_seen_is_not_called_empty() {
    let mut check = Checked::of(BenchAdBlue::Overfull, &BOTH);
    let end = check.standing(nothing_else);
    assert_eq!(end.finding, Some(AdBlueFinding::Unseen));
    let level = end.level.unwrap();
    assert_eq!((level.litres, level.room), (None, None));
    let open = check.standing(says(FLUID, &[0, 0]));
    assert_eq!(open.finding, Some(AdBlueFinding::SensorOpen));
    assert_eq!(open.moment.fluid.value, None);
    // Another refusal, or silence, leaves it untold.
    let busy = |asked: &[u8]| (asked == [0x22, 0x0D, 0x01]).then(|| vec![0x7F, 0x22, 0x22]);
    let untold = check.standing(busy);
    assert_eq!(untold.finding, Some(AdBlueFinding::NotTold));
    assert_eq!(untold.level, None);
}

/// Of two tanks it may have the smaller is gone by, until there is more in it
/// than that one holds.
#[test]
fn a_tank_with_more_in_it_than_the_smaller_one_holds_is_the_larger() {
    let mut check = Checked::of(BenchAdBlue::Sound, &BOTH);
    check.or_full = Some(20.0);
    let mut found = |litres: f64| {
        let height = ((litres * 10.0) / 0.25) as u16;
        let end = check.standing(says(LEVEL, &height.to_be_bytes()));
        let level = end.level.unwrap();
        (end.finding.unwrap(), level.full, level.or_full, level.room)
    };
    let larger = Some(20.0);
    assert_eq!(found(9.5), (AdBlueFinding::MayAdd, 15.0, larger, Some(5.5)));
    assert_eq!(
        found(15.2),
        (AdBlueFinding::Enough, 15.0, larger, Some(-0.2))
    );
    assert_eq!(found(16.0), (AdBlueFinding::MayAdd, 20.0, None, Some(4.0)));
}

/// What stands in the tank against what it holds, and the codes: the first of
/// them that is so is said.
#[test]
fn the_tank_and_the_codes_are_gone_by_in_their_order() {
    let mut check = Checked::of(BenchAdBlue::Sound, &BOTH);
    let mut found = |litres: f64, codes: &[([u8; 2], u8)]| {
        let height = ((litres * 10.0) / 0.25) as u16;
        let (level, codes) = (says(LEVEL, &height.to_be_bytes()), keeps(codes));
        let end = check.standing(|asked| level(asked).or_else(|| codes(asked)));
        (end.finding.unwrap(), end.level.unwrap().room.unwrap())
    };
    use AdBlueFinding::*;
    const WARNS: [u8; 2] = [0x2B, 0xAF];
    const LOW: [u8; 2] = [0x20, 0x3F];
    const FAULT: [u8; 2] = [0x20, 0xE8];
    assert_eq!(found(14.5, &[]), (Enough, 0.5));
    assert_eq!(found(14.4, &[]), (MayAdd, 0.6));
    assert_eq!(found(15.3, &[]), (Enough, -0.3));
    assert_eq!(found(15.4, &[]), (TooFull, -0.4));
    // Little in the tank explains the rest; then what is broken; and only
    // then the drive.
    let all = [(WARNS, 0x2F), (LOW, 0x09), (FAULT, 0x09)];
    assert_eq!(found(4.0, &all), (AddFirst, 11.0));
    assert_eq!(found(14.5, &all), (Faults, 0.5));
    assert_eq!(found(14.5, &all[..2]), (DriveNeeded, 0.5));
    // A code whose test has passed since is kept, and says nothing of now; one
    // that has not been tried in this cycle is as it was.
    assert_eq!(found(14.5, &[(WARNS, 0x2C), (FAULT, 0x28)]), (Enough, 0.5));
    assert_eq!(found(14.5, &[(WARNS, 0x4C)]), (DriveNeeded, 0.5));

    // SDD has no drive for this car: the warning leads to the codes.
    let mut abroad = Checked::of(BenchAdBlue::Warns, &BOTH[..1]);
    let end = abroad.standing(nothing_else);
    assert_eq!(end.finding, Some(AdBlueFinding::Faults));
    assert!(!end.has_drive);
}

/// Whatever keeps the engine from trying the catalyst is said, the first thing
/// first.
#[test]
fn what_is_wrong_on_the_road_is_said_in_the_order_it_is_put_right() {
    use AdBlueHint::*;
    let mut check = Checked::of(BenchAdBlue::Warns, &BOTH);
    let mut hint = |asks: u16, given: &'static [u8]| {
        let shown = check.go(true, 30.0, says(asks, given));
        let last = shown.last().unwrap().road.clone().unwrap();
        last.hint
    };
    // Soot is being burned off: the exhaust is not in its ordinary way.
    assert_eq!(hint(ORDINARY, &[0, 2]), LetItFinish);
    // 5,000 tenths over -270 °C are 230: warm as it should be, and 1.0 of
    // ammonia is too little, 4.5 too much.
    assert_eq!(
        hint(CATALYST, &[4, 1, 0, 0, 0x13, 0x88, 0x03, 0xE8]),
        LessGas
    );
    assert_eq!(
        hint(CATALYST, &[4, 1, 0, 0, 0x13, 0x88, 0x11, 0x94]),
        MoreGas
    );
    assert_eq!(
        hint(CATALYST, &[0, 1, 0, 0, 0x13, 0x88, 0x0C, 0x1C]),
        WaitForThePressure
    );
    assert_eq!(hint(CATALYST, &[0; 8]), Untold);

    // The pressure was there, and is lost.
    let began = Cell::new(None);
    let lost = |asked: &[u8]| {
        let its = asked == [0x22, 0x0D, 0x03];
        let count = began.get().unwrap_or(0) + u32::from(its);
        began.set(Some(count));
        let pressure = if count < 40 { 4 } else { 0 };
        let told = [0x62, 0x0D, 0x03, pressure, 1, 0, 0, 0x13, 0x88, 0x0C, 0x1C];
        its.then(|| told.to_vec())
    };
    let shown = check.go(true, 30.0, lost);
    assert_eq!(told(&shown), [Reading, Hold, PressureLost]);
}

/// The engine has tried the catalyst and warns all the same: the cause is
/// still there. A drive broken off before that says nothing of the catalyst.
/// Where nothing would tell the end, the person is told to watch for it.
#[test]
fn a_drive_ends_with_what_the_engine_says_and_with_nothing_more() {
    let mut check = Checked::of(BenchAdBlue::Warns, &BOTH);
    let fails = keeps(&[([0x2B, 0xAF], 0x2F)]);
    let shown = check.go(true, 200.0, &fails);
    let end = shown.last().unwrap();
    assert_eq!(end.finding, Some(AdBlueFinding::CauseRemains));
    assert_eq!(end.verdict, Some(AdBlueVerdict::Done));
    // Half a minute was given to the warning.
    let seconds = end.road.as_ref().unwrap().seconds;
    assert!((106..115).contains(&seconds), "{seconds}");

    let shown = check.go(true, 40.0, &fails);
    assert_eq!(shown.last().unwrap().state, AdBlueState::Running);
    check.service.finish(AdBlueVerdict::Ended, check.now);
    let end = check.service.snapshot(check.now);
    assert_eq!(end.finding, Some(AdBlueFinding::NotFinished));

    // No warning, and no word of the standard.
    let mut quiet = Checked::of(BenchAdBlue::Sound, &BOTH);
    let refuses = |asked: &[u8]| (asked.first() == Some(&0x01)).then(|| vec![0x7F, 0x01, 0x12]);
    let shown = quiet.go(true, 120.0, refuses);
    let end = shown.last().unwrap();
    assert_eq!(end.state, AdBlueState::Running);
    assert_eq!(end.catalyst, AdBlueCatalyst::Untold);
    assert!(!end.road.as_ref().unwrap().tells_the_end);

    let nobody = |_: &[u8]| Some(Vec::new());
    let silent = check.go(true, 60.0, nobody);
    let end = silent.last().unwrap();
    assert_eq!(end.verdict, Some(AdBlueVerdict::NoAnswer));
    assert_eq!(end.finding, Some(AdBlueFinding::NotFinished));
}

/// After its codes were cleared the engine has still to try the catalyst: the
/// drive is worth it with no code at all, and its end is told all the same.
#[test]
fn the_engines_own_word_ends_a_drive_that_no_code_asked_for() {
    let mut check = Checked::of(BenchAdBlue::Sound, &BOTH);
    let now = check.now;
    check.car.answer_at("PCM", &[0x10, 0x03], now).unwrap();
    let clear = [0x14, 0xFF, 0xFF, 0xFF];
    let cleared = check.car.answer_at("PCM", &clear, now).unwrap();
    assert_eq!(cleared, [0x54]);
    let end = check.standing(nothing_else);
    assert_eq!(end.catalyst, AdBlueCatalyst::NotTried);
    assert_eq!(end.finding, Some(AdBlueFinding::MayAdd));
    let shown = check.go(true, 200.0, nothing_else);
    let end = shown.last().unwrap();
    assert_eq!(end.finding, Some(AdBlueFinding::CatalystGood));
    assert_eq!(end.catalyst, AdBlueCatalyst::Tried);
}

/// The engine's own word is asked for again where it is refused for now, its
/// ignition not fully on: only a refusal for good is taken for one.
#[test]
fn a_word_refused_for_now_is_asked_for_again() {
    let mut check = Checked::of(BenchAdBlue::Sound, &BOTH);
    let now = check.now;
    check.car.answer_at("PCM", &[0x10, 0x03], now).unwrap();
    let clear = [0x14, 0xFF, 0xFF, 0xFF];
    check.car.answer_at("PCM", &clear, now).unwrap();
    let refused = Cell::new(0);
    let not_now = |asked: &[u8]| {
        let is_refused = asked.first() == Some(&0x01) && refused.get() < 4;
        refused.set(refused.get() + u8::from(is_refused));
        is_refused.then(|| vec![0x7F, 0x01, 0x22])
    };
    let shown = check.go(true, 200.0, not_now);
    let end = shown.last().unwrap();
    assert_eq!(refused.get(), 4);
    assert_eq!(end.catalyst, AdBlueCatalyst::Tried);
}

/// The same through the core, with its own clock: offered, refused where the
/// data have none or the engine has no such tank, broken off, and kept in the
/// session.
#[test]
fn a_check_of_the_exhaust_fluid_is_kept_in_the_session() {
    let core = Arc::new(core_at(library_with(&BOTH), vehicle()));
    let of = |powertrain: Option<&str>| AdBlueRequest {
        context: VehicleContextInput {
            powertrain: powertrain.map(str::to_string),
            ..vehicle()
        },
        vin: None,
    };
    let its = || of(Some("SYNTHENGINE"));
    let offer = |powertrain| core.adblue_offer(of(powertrain)).unwrap();
    assert_eq!(offer(Some("SYNTHENGINE")), AdBlueOffer::Ready);
    assert_eq!(offer(Some("ANOTHER")), AdBlueOffer::NoCheck);
    assert_eq!(offer(None), AdBlueOffer::EngineNotStated);
    let older = core_at(library(), vehicle());
    assert_eq!(older.adblue_offer(its()).unwrap(), AdBlueOffer::NotInData);
    let refused = core.start_adblue_check(of(Some("ANOTHER")), false);
    let refused = refused.unwrap();
    assert_eq!(refused.state, AdBlueState::Idle);
    assert!(refused.error.is_some());

    let mood = BenchMood {
        adblue: BenchAdBlue::Warns,
        ..BenchMood::default()
    };
    core.connect_model(0, mood).unwrap();
    core.start_adblue_check(its(), false).unwrap();
    let state = || core.get_adblue_state().unwrap();
    let is_untold = |seen: &AdBlueSnapshot| {
        seen.state == AdBlueState::Running && (seen.faults.is_none() || seen.level.is_none())
    };
    let seen = to_its_end(&core, state, is_untold);
    assert_eq!(seen.route_validation, "SYNTHETIC");
    assert_eq!(seen.level.unwrap().litres, Some(14.2));
    assert!(seen.faults.unwrap()[0].in_force);
    // The drive takes the place of the check that was still going on.
    core.start_adblue_check(its(), true).unwrap();
    let is_unasked = |seen: &AdBlueSnapshot| {
        seen.moment.catalyst.value.is_none() || seen.moment.engine_runs.is_none()
    };
    let seen = to_its_end(&core, state, is_unasked);
    let road = seen.road.unwrap();
    assert_eq!(road.hint, AdBlueHint::StartTheEngine);
    assert!(seen.level.unwrap().is_from_before);
    let ended = core.stop_adblue_check().unwrap();
    assert_eq!(ended.finding, Some(AdBlueFinding::NotFinished));

    let session: Value = serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let kept = session["adblue_checks"].as_array().unwrap();
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[1]["safety_class"], "READ_ONLY");
    assert_eq!(kept[1]["finding"], "NOT_FINISHED");
    assert_eq!(kept[1]["level"]["litres"], 14.2);
    assert_eq!(kept[1]["faults"][0]["code"], "P2BAF");
    assert!(kept[1]["drove"].is_u64());
    let reads = kept[1]["reads"].as_array().unwrap();
    assert_eq!(reads.len(), 6);
    assert!(reads.iter().all(|read| !read.is_null()));
}

/// An engine that knows of no such level has no such tank: that is its own
/// word, and the page of this car is closed by it.
#[test]
fn an_engine_without_the_tank_says_so_by_its_first_answer() {
    let mut check = Checked::of(BenchAdBlue::Sound, &BOTH);
    let refuses = |asked: &[u8]| (asked == [0x22, 0x0D, 0x01]).then(|| vec![0x7F, 0x22, 0x31]);
    let shown = check.go(false, 60.0, refuses);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].finding, Some(AdBlueFinding::NotFitted));
    assert_eq!(shown[0].verdict, Some(AdBlueVerdict::Done));
    assert!(check.service.has_said_none(&vehicle()));
    let another = VehicleContextInput {
        powertrain: Some("ANOTHER".into()),
        ..vehicle()
    };
    assert!(!check.service.has_said_none(&another));
}
