//! SDD's check of the mixture an engine burns (`ADR-0058`) from the library to
//! the finding: made-up engines in the bench's car, two that are asked while
//! they run and three that keep it in their memory. The measuring goes by the
//! clock, so the tests carry one of their own and no second of theirs is
//! waited for.

use super::*;
use crate::adapter_unavailable;
use crate::fuel_trim_service::{FuelTrimService, FuelTrimStep};
use crate::live_read_service::LIVE_READ_FLOOR;
use app_contracts::{
    FuelTrimFinding, FuelTrimHint, FuelTrimMark, FuelTrimOffer, FuelTrimPlace, FuelTrimSnapshot,
    FuelTrimSpeeds, FuelTrimState, FuelTrimVerdict, VehicleContextInput,
};
use bench_vehicle::BenchMixture;
use diagnostic_session::fuel_trim::FuelTrimOffer as CarFuelTrimOffer;
use mongoose_jlr::MongooseUdsReadResult;
use sdd_ingest::{FuelTrimMemory, FuelTrimShelf, ModelYearTimeline};
use serde_json::{json, Value};
use std::time::Instant;

const SPEED: u16 = 0x0C01;
const COOLANT: u16 = 0x0C02;
const TANK: u16 = 0x0C03;
const SENSORS: u16 = 0x0C04;
/// What is told of the two rows, and the parts of the memories.
const ROWS: [[u16; 2]; 2] = [[0x0C05, 0x0C06], [0x0C07, 0x0C08]];
const MEMORY: u16 = 0x0C10;
const AFTER: u16 = 0x0C20;

fn kinds() -> Value {
    let reading = |role: &str, identifier: u16, length: u8, scale: f64, offset: f64| json!({ "role": role, "identifier": identifier, "length": length, "scale": scale, "offset": offset });
    let range = |min: f64, max: f64| json!({ "min": min, "max": max });
    let limit = |usual: f64, repair: f64| json!({ "usual": usual, "repair": repair });
    let moment = [
        reading("ENGINE_SPEED", SPEED, 2, 0.25, 0.0),
        reading("LOOP", SENSORS, 1, 1.0, 0.0),
        reading("COOLANT", COOLANT, 1, 1.0, -40.0),
        reading("FUEL_LEVEL", TANK, 1, 0.5, 0.0),
    ];
    let kind = |id: &str, told: Value| json!({ "id": id, "module": "SYNTHMOD", "readings": moment, "apart": limit(3.0, 5.0), "told": told });
    let running = |rows: usize| {
        let rows: Vec<_> = ROWS[..rows]
            .iter()
            .map(|[now, learned]| json!({ "now": now, "learned": learned }))
            .collect();
        json!({ "RUNNING": {
            "rows": rows, "scale": 0.5, "offset": -64.0, "now": range(-6.0, 5.0), "learned": range(-12.0, 10.0),
            "in_hand": 2, "fault": 8, "coolant_from": 70.0, "fuel_above": 4.0,
        } })
    };
    let grid = |identifiers: &[u16], at: u16, by_load: u16, by_speed: u16| json!({ "identifiers": identifiers, "at": at, "by_load": by_load, "by_speed": by_speed });
    let after = |loads: u8, second: u16| json!({ "loads": loads, "speeds": loads, "code": "FLOAT", "nought": 1.0, "rows": [grid(&[AFTER], 8, 4, 12), grid(&[AFTER], second, 4, 12)], "limit": limit(1.0, 1.5) });
    let kept = |before: Value| json!({ "KEPT": { "before": before, "after": [after(3, 44), after(1, 12)] } });
    let by_loads = json!({
        "loads": 5, "speeds": 1, "code": "FLOAT", "nought": 1.0, "limit": limit(8.5, 15.0),
        "rows": [grid(&[MEMORY], 0, 4, 0), grid(&[MEMORY], 20, 4, 0)],
        "learned": { "code": "FLOAT", "rows": [grid(&[MEMORY], 40, 4, 0), grid(&[MEMORY], 60, 4, 0)], "shown_from": 250.0, "sure_from": 375.0 },
    });
    let by_speeds_too = json!({
        "loads": 4, "speeds": 4, "code": "WORD", "nought": 32768.0, "limit": limit(8.5, 15.0),
        "rows": [grid(&[MEMORY], 8, 10, 2), grid(&[MEMORY], 48, 10, 2)],
        "revs": { "TOLD": { "identifier": MEMORY, "at": 0, "count": 4, "code": "WORD", "scale": 0.25 } },
        "learned": { "code": "BYTE", "rows": [grid(&[MEMORY], 88, 5, 1), grid(&[MEMORY], 108, 5, 1)], "shown_from": 128.0, "sure_from": 192.0 },
    });
    let answers = |first: u16| [MEMORY + first, MEMORY + first + 2, MEMORY + first + 4];
    let by_answers = json!({
        "loads": 3, "speeds": 3, "code": "FLOAT", "nought": 1.0, "limit": limit(8.5, 15.0),
        "rows": [grid(&answers(0), 0, 0, 4), grid(&answers(1), 0, 0, 4)], "revs": { "KNOWN": [1_300.0, 3_000.0] },
    });
    let mut in_line = kind("ANSWERS", kept(by_answers));
    in_line["in_line"] = json!(3);
    json!([
        kind("ONE_ROW", running(1)),
        kind("TWO_ROWS", running(2)),
        kind("LOADS", kept(by_loads)),
        kind("FIELDS", kept(by_speeds_too)),
        in_line,
    ])
}

/// The bench's car with an engine that tells its mixture so. The second engine
/// it may have has no check.
fn engine(kind: &str) -> KnowledgeLibrary {
    engine_of(PLATFORM, kind)
}

fn engine_of(platform: &str, kind: &str) -> KnowledgeLibrary {
    let mut causes = Vec::new();
    for side in ["LEAN", "RICH"] {
        for place in ["IDLE", "LOAD", "EVERYWHERE"] {
            let said = format!("{side} {place}");
            causes.push(json!({ "side": side, "place": place, "signs": [], "said": [{ "eng": said, "rus": said, "ukr": said }] }));
        }
    }
    let parts = json!({ "kinds": kinds(), "causes": causes });
    let memory = FuelTrimMemory {
        program: "SYNTHA".into(),
        marker: "MY10".into(),
        engines: Vec::new(),
        kind: kind.into(),
    };
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHA", "MY10").unwrap();
    let parts = serde_json::from_value(parts).unwrap();
    let mut shelf = FuelTrimShelf::new(parts, vec![memory], timeline).unwrap();
    let program = match kind {
        "ONE_ROW" => "SA_FuelAdaptSingleBank_01",
        "TWO_ROWS" => "SA_FuelAdaptTwoBank_01",
        _ => "SA_FuelAdaptionLinker_01",
    };
    let menu = format!(
        "<configmenu><menuitem id=\"1\" parentid=\"0\"><qualifier>\
         <qual type=\"CM_ENGINE_TYPE\" value=\"SYNTHENGINE\"/></qualifier>\
         <job_list><job id=\"J\" type=\"{program}\"/></job_list></menuitem></configmenu>"
    );
    shelf.insert(&menu, "SYNTHA", "MY10").unwrap();
    let batch = shelf
        .batch(&synthetic_source("bench-mixture", &menu))
        .unwrap();
    let mut all = manifests(platform, RUN_PROFILE, "", CCF, DIDS);
    all.push((
        "fuel_trim.json".into(),
        serde_json::to_string(&batch).unwrap(),
    ));
    library_from(&all)
}

/// So many reads of the check, a tenth of a second to each, and what was shown
/// after every one. `instead` may answer in the module's place; with nothing
/// the module does not answer.
struct Check {
    service: FuelTrimService,
    shown: Vec<FuelTrimSnapshot>,
}

fn checked_for(
    reads: usize,
    kind: &str,
    mixture: BenchMixture,
    instead: impl Fn(u16) -> Option<Vec<u8>>,
) -> Check {
    let library = engine(kind);
    let mood = BenchMood {
        mixture,
        ..BenchMood::default()
    };
    let mut car = bench_vehicle::BenchVehicle::in_a_mood(&library, &vehicle(), None, 1, mood);
    let CarFuelTrimOffer::Ready(its) = library.fuel_trim(&vehicle()) else {
        panic!("no check");
    };
    let mut service = FuelTrimService::new();
    let mut now = Instant::now();
    service.start(&library, None, &vehicle(), *its, None, now);
    let mut shown = Vec::new();
    while shown.len() < reads {
        match service.next_step(now) {
            FuelTrimStep::Ended => break,
            FuelTrimStep::Rest => {}
            FuelTrimStep::Ask(due) => {
                let request = due.transaction.encoded_payload().to_vec();
                let [0x22, high, low] = request[..] else {
                    panic!("{request:02X?}")
                };
                let identifier = u16::from_be_bytes([high, low]);
                let told = |told: Vec<u8>| [&[0x62, high, low], &told[..]].concat();
                let given = instead(identifier).unwrap_or_else(|| {
                    // Before its first number of the fuel is asked for the
                    // engine idles, is warm and has its tank half full.
                    let of_the_car = car.on_the_trip(&due.ecu_family, identifier, now);
                    told(of_the_car.unwrap_or(match identifier {
                        SPEED => vec![0x0B, 0x00],
                        COOLANT => vec![131],
                        _ => vec![92],
                    }))
                });
                let result = match given.is_empty() {
                    true => Err(adapter_unavailable()),
                    false => Ok(MongooseUdsReadResult {
                        route: VehicleRouteId::HsCan,
                        responder: 0x7E9,
                        request_payload: request,
                        raw_diagnostic_response: given,
                        pending_responses: 0,
                        trace: Default::default(),
                    }),
                };
                service.record(due.index, result, None, true, now);
            }
        }
        shown.push(service.snapshot());
        now += LIVE_READ_FLOOR;
    }
    Check { service, shown }
}

fn checked(kind: &str, mixture: BenchMixture) -> Vec<FuelTrimSnapshot> {
    let shown = checked_for(2_000, kind, mixture, |_| None).shown;
    let end = shown.last().unwrap();
    assert_eq!(end.state, FuelTrimState::Finished, "{end:?}");
    assert_eq!(end.verdict, Some(FuelTrimVerdict::Done));
    shown
}

fn end_of(kind: &str, mixture: BenchMixture) -> FuelTrimSnapshot {
    checked(kind, mixture).pop().unwrap()
}

/// What is off: how, in which rows and where, whether it is good elsewhere,
/// and the number with its limit.
type Off = (FuelTrimFinding, Vec<u8>, FuelTrimPlace, bool, [f64; 2]);

fn off(end: &FuelTrimSnapshot) -> Off {
    let off = end.off.as_ref().unwrap_or_else(|| panic!("{end:?}"));
    (
        end.finding.unwrap(),
        off.rows.clone(),
        off.place,
        off.is_good_elsewhere,
        [off.value, off.limit],
    )
}

/// What the person was told on the way, each word once in its turn, and at
/// which of the two speeds.
fn told(shown: &[FuelTrimSnapshot]) -> Vec<(FuelTrimHint, bool)> {
    let leads = shown.iter().filter_map(|one| one.lead.as_ref());
    let mut hints: Vec<_> = leads.map(|lead| (lead.hint, lead.at_speed)).collect();
    hints.dedup();
    hints
}

#[test]
fn an_engine_asked_while_it_runs_is_measured_at_idle_and_at_speed() {
    let shown = checked("TWO_ROWS", BenchMixture::Sound);
    use FuelTrimHint::*;
    assert_eq!(
        told(&shown),
        [
            (Hold, false),
            (MoreRevs, true),
            (FewerRevs, true),
            (Hold, true)
        ]
    );
    // Twenty seconds and three before them, then half a minute and three.
    let left = |at_speed: bool| {
        let leads = shown.iter().filter_map(|one| one.lead.as_ref());
        let held = leads.filter(|one| one.hint == Hold && one.at_speed == at_speed);
        let left: Vec<u32> = held.map(|one| one.seconds_left).collect();
        assert!(left.windows(2).all(|pair| pair[1] <= pair[0]), "{left:?}");
        (left[0], *left.last().unwrap())
    };
    assert_eq!((left(false), left(true)), ((23, 1), (33, 1)));
    assert!(shown.len() < 700, "{}", shown.len());

    // Idle was measured, and the other is on its way: only its moment is told.
    let is_between = |one: &&FuelTrimSnapshot| {
        one.rows[1].values[0].mark == FuelTrimMark::Good && one.rows[1].values[1].now.is_some()
    };
    let between = shown.iter().find(is_between).unwrap();
    assert_eq!(between.finding, None);
    assert_eq!(between.rows[1].values[1].mark, FuelTrimMark::Waiting);
    assert_eq!(between.rows[1].values[1].learned, None);
    assert_eq!(between.moment.revs.max, Some(2_250.0));
    assert_eq!(between.moment.revs.fits, Some(true));
    assert_eq!(between.moment.in_hand, Some(true));
    assert_eq!(between.apart.as_ref().unwrap().value, Some(1.5));

    let end = shown.last().unwrap();
    assert_eq!(end.finding, Some(FuelTrimFinding::Good));
    let learned = |row: usize| {
        let values = end.rows[row].values.iter();
        values.map(|one| one.learned.unwrap()).collect::<Vec<_>>()
    };
    assert_eq!((learned(0), learned(1)), (vec![3.0, 2.5], vec![4.5, 4.0]));
    assert!(end.lead.is_none() && end.off.is_none() && end.causes.is_empty());
    assert!(!end.is_kept && end.after.is_none());
    let speeds: Vec<_> = end.speeds.iter().map(|one| (one.from, one.to)).collect();
    let of = |from: f64, to: f64| (Some(from), Some(to));
    assert_eq!(end.loads, 1);
    assert_eq!(speeds, [of(300.0, 1_100.0), of(1_750.0, 2_250.0)]);
}

#[test]
fn a_lean_mixture_is_told_with_its_place_and_what_may_be_wrong_there() {
    use FuelTrimFinding::Lean;
    use FuelTrimPlace::{Idle, Load};
    let air = end_of("ONE_ROW", BenchMixture::Air);
    assert_eq!(off(&air), (Lean, vec![1], Idle, true, [13.5, 10.0]));
    assert_eq!(air.rows[0].values[0].mark, FuelTrimMark::Bad);
    assert_eq!(air.causes[0].eng, "LEAN IDLE");
    assert!(air.apart.is_none());
    let starved = end_of("TWO_ROWS", BenchMixture::Starved);
    assert_eq!(off(&starved), (Lean, vec![2], Load, true, [13.0, 10.0]));
    assert_eq!(starved.causes[0].eng, "LEAN LOAD");
    let apart = starved.apart.unwrap();
    assert_eq!((apart.value, apart.row), (Some(10.5), Some(2)));
    assert_eq!(apart.mark, FuelTrimMark::Bad);
}

#[test]
fn an_engine_that_keeps_it_all_is_read_at_rest_and_at_once() {
    use FuelTrimFinding::{Good, Lean};
    use FuelTrimPlace::{Idle, Load};
    let at_once = |kind: &str| checked(kind, BenchMixture::Sound);
    // Its memory, the correction after the catalyst and the four of the moment.
    let shown = at_once("LOADS");
    assert_eq!(shown.len(), 6);
    let end = shown.last().unwrap();
    assert_eq!((end.finding, end.is_kept), (Some(Good), true));
    assert_eq!((end.loads, end.speeds.len(), end.counts), (5, 0, true));
    assert_eq!(end.rows[1].values[3].learned, Some(2.8));
    assert_eq!(end.moment.revs.value, Some(0.0));
    let after = end.after.as_ref().unwrap();
    assert_eq!((after.value, after.usual), (Some(0.3), 1.0));
    assert_eq!(after.mark, FuelTrimMark::Good);

    // The table stands before a word of the memory has come.
    let begun = checked_for(0, "FIELDS", BenchMixture::Sound, |_| None).service;
    let unknown = |one: &FuelTrimSpeeds| (one.from, one.to) == (None, None);
    let speeds = begun.snapshot().speeds;
    assert!(speeds.len() == 4 && speeds.iter().all(unknown));

    let fields = at_once("FIELDS").pop().unwrap();
    let speeds: Vec<_> = fields.speeds.iter().map(|one| (one.from, one.to)).collect();
    let of = |from: f64, to: Option<f64>| (Some(from), to);
    assert_eq!(
        speeds,
        [
            of(615.0, Some(900.0)),
            of(900.0, Some(1_800.0)),
            of(1_800.0, Some(3_000.0)),
            of(3_000.0, None)
        ]
    );
    // The hardest work at the lowest revs is not learned, and little above
    // them not for sure: it is shown there, and not gone by.
    let hard: Vec<_> = fields.rows[0].values[12..]
        .iter()
        .map(|one| (one.mark, one.learned.is_some()))
        .collect();
    use FuelTrimMark::{Learning, NotLearned};
    let good = (FuelTrimMark::Good, true);
    assert_eq!(hard, [(NotLearned, false), (Learning, true), good, good]);

    let answers = at_once("ANSWERS").pop().unwrap();
    assert_eq!((answers.in_line, answers.counts), (Some(3), false));
    let first = &answers.speeds[0];
    assert_eq!((first.from, first.to), (None, Some(1_300.0)));

    for (kind, air, starved) in [
        ("LOADS", 18.6, 17.4),
        ("FIELDS", 19.3, 17.1),
        ("ANSWERS", 19.3, 16.2),
    ] {
        let end = end_of(kind, BenchMixture::Air);
        let (finding, rows, place, is_good_elsewhere, [value, limit]) = off(&end);
        assert_eq!((finding, rows, place), (Lean, vec![1, 2], Idle), "{kind}");
        assert_eq!((is_good_elsewhere, limit), (true, 8.5), "{kind}");
        assert!((value - air).abs() < 0.8, "{kind}: {value}");
        assert_eq!(end.causes[0].eng, "LEAN IDLE", "{kind}");
        let end = end_of(kind, BenchMixture::Starved);
        let (finding, rows, place, _, [value, _]) = off(&end);
        assert_eq!((finding, rows, place), (Lean, vec![2], Load), "{kind}");
        assert!((value - starved).abs() < 0.8, "{kind}: {value}");
    }
}

/// Whatever is not as it should be is said, the first thing first, and nothing
/// is measured meanwhile.
#[test]
fn what_keeps_the_engine_from_being_measured_is_said() {
    use FuelTrimHint::*;
    let hint = |identifier: u16, given: Vec<u8>| {
        let answer = [&[0x62, 0x0C, identifier as u8], &given[..]].concat();
        let instead = |one: u16| (one == identifier).then(|| answer.clone());
        let seen = checked_for(100, "ONE_ROW", BenchMixture::Sound, instead).shown;
        let end = seen.last().unwrap();
        assert_eq!(end.rows[0].values[0].now, None, "{end:?}");
        assert_eq!(told(&seen).len(), 1, "{:?}", told(&seen));
        end.lead.as_ref().unwrap().hint
    };
    assert_eq!(hint(SPEED, vec![0, 0]), StartTheEngine);
    assert_eq!(hint(SPEED, vec![0x15, 0xE0]), LetItIdle);
    assert_eq!(hint(TANK, vec![6]), AddFuel);
    assert_eq!(hint(COOLANT, vec![0x40]), WarmUp);
    assert_eq!(hint(SENSORS, vec![1]), WaitForTheSensors);
    assert_eq!(hint(SENSORS, vec![8]), MendTheSensors);
}

/// Broken off half way, it says what it has measured and that the rest is not
/// known; what the module does not tell is not called good; and one that says
/// nothing is not there.
#[test]
fn what_was_not_measured_is_not_made_up() {
    let mut check = checked_for(300, "ONE_ROW", BenchMixture::Air, |_| None);
    check.service.finish(FuelTrimVerdict::Ended);
    let end = check.service.snapshot();
    let half = (FuelTrimFinding::Lean, vec![1], FuelTrimPlace::Idle, false);
    let (finding, rows, place, is_good_elsewhere, _) = off(&end);
    assert_eq!((finding, rows, place, is_good_elsewhere), half);
    assert_eq!(end.rows[0].values[1].mark, FuelTrimMark::Waiting);

    let refused = |identifiers: &'static [u16]| {
        let refusal = |one: u16| identifiers.contains(&one).then(|| vec![0x7F, 0x22, 0x31]);
        move |kind: &str| {
            let shown = checked_for(2_000, kind, BenchMixture::Air, refusal).shown;
            shown.last().unwrap().clone()
        }
    };
    let untold = refused(&[ROWS[0][0], ROWS[0][1]])("ONE_ROW");
    assert_eq!(untold.finding, Some(FuelTrimFinding::NotTold));
    assert_eq!(untold.verdict, Some(FuelTrimVerdict::Done));
    let untold = refused(&[MEMORY])("LOADS");
    assert_eq!(untold.finding, Some(FuelTrimFinding::NotTold));
    assert_eq!(untold.rows[0].values[4].mark, FuelTrimMark::Silent);
    assert_eq!(untold.after.unwrap().mark, FuelTrimMark::Good);

    let nobody = |_: u16| Some(Vec::new());
    let silent = checked_for(2_000, "LOADS", BenchMixture::Air, nobody).shown;
    let end = silent.last().unwrap();
    assert_eq!(end.verdict, Some(FuelTrimVerdict::NoAnswer));
    assert_eq!(end.finding, Some(FuelTrimFinding::NotTold));
}

/// After the catalyst some engines give a number for each load and speed, and
/// some one for each row: the length of the answer says which.
#[test]
fn what_is_corrected_after_the_catalyst_is_read_by_the_length_of_the_answer() {
    let short: Vec<u8> = [0.0f32, 0.0, 1.012, 0.984]
        .iter()
        .flat_map(|one| one.to_be_bytes())
        .collect();
    let answer = [&[0x62, 0x0C, 0x20], &short[..]].concat();
    let instead = |one: u16| (one == AFTER).then(|| answer.clone());
    let shown = checked_for(100, "LOADS", BenchMixture::Sound, instead).shown;
    let end = shown.last().unwrap();
    let after = end.after.as_ref().unwrap();
    assert_eq!((after.value, after.row), (Some(-1.6), Some(2)));
    assert_eq!(after.mark, FuelTrimMark::Bad);
    assert_eq!(end.finding, Some(FuelTrimFinding::AfterCatalyst));
}

/// The same through the core, with its own clock: offered, ended by itself,
/// and kept in the session.
#[test]
fn a_check_of_the_mixture_is_kept_in_the_session() {
    let core = Arc::new(core_at(engine("FIELDS"), vehicle()));
    let with = |powertrain: Option<&str>| VehicleContextInput {
        powertrain: powertrain.map(str::to_string),
        ..vehicle()
    };
    let offer = |powertrain| core.fuel_trim_offer(with(powertrain)).unwrap();
    assert_eq!(offer(Some("SYNTHENGINE")), FuelTrimOffer::Ready);
    assert_eq!(offer(Some("ANOTHER")), FuelTrimOffer::NoCheck);
    assert_eq!(offer(None), FuelTrimOffer::EngineNotStated);
    let older = core_at(library(), vehicle());
    let not_told = older.fuel_trim_offer(vehicle()).unwrap();
    assert_eq!(not_told, FuelTrimOffer::NotInData);
    let refused = core.start_fuel_trim_check(with(Some("ANOTHER"))).unwrap();
    assert_eq!(refused.state, FuelTrimState::Idle);
    assert!(refused.error.is_some());

    core.start_fuel_trim_check(vehicle()).unwrap();
    let end = to_its_end(
        &core,
        || core.get_fuel_trim_state().unwrap(),
        |seen| seen.state == FuelTrimState::Running,
    );
    assert_eq!(end.finding, Some(FuelTrimFinding::Good), "{end:?}");
    assert_eq!(end.route_validation, "SYNTHETIC");
    let session: Value = serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let kept = session["fuel_trim_checks"].as_array().unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["safety_class"], "READ_ONLY");
    assert_eq!(kept[0]["finding"], "GOOD");
    assert_eq!(kept[0]["rows"][0]["values"][3]["learned"], 0.8);
    assert_eq!(kept[0]["reads"].as_array().unwrap().len(), 6);
}

/// The model's engine keeps the codes of a lean mixture in the very module the
/// check asks, at whichever address that one stands.
#[test]
fn the_models_module_keeps_the_codes_of_its_mixture_at_any_address() {
    let elsewhere = PLATFORM.replace("0x7E0", "0x7D0").replace("0x7E8", "0x7D8");
    for platform in [PLATFORM, &elsewhere] {
        let core = core_at(engine_of(platform, "FIELDS"), vehicle());
        let mood = BenchMood {
            mixture: BenchMixture::Air,
            ..BenchMood::default()
        };
        core.connect_model(1, mood).unwrap();
        let read = core.read_module(ModuleReadRequest {
            ecu_family: "SYNTHMOD".into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: vehicle(),
        });
        let codes: Vec<_> = read.unwrap().dtcs.into_iter().map(|one| one.code).collect();
        for lean in ["P0171", "P0174"] {
            assert!(codes.iter().any(|code| code == lean), "{codes:?}");
        }
    }
}
