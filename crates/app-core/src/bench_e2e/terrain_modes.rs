//! How far the car was driven in each of its modes for rough ground
//! (`ADR-0068`) from the library to the session's file: made-up kilometres in
//! the bench's car, under numbers made up for the tests.

use super::*;
use crate::adapter_unavailable;
use crate::terrain_modes_service::{TerrainModesDue, TerrainModesService};
use app_contracts::{
    DiagnosticError, DiagnosticErrorCategory, TerrainMode, TerrainModes, TerrainModesOffer,
    TerrainModesRead, TerrainModesRequest, TerrainModesState,
};
use bench_vehicle::BenchTerrain;
use diagnostic_session::terrain_modes::TerrainModesOffer as CarTerrainModesOffer;
use mongoose_jlr::MongooseUdsReadResult;
use sdd_ingest::TerrainModesShelf;
use serde_json::{json, Value};

/// The time and the distance of the road, of sand and of stones.
const TIMES: [u16; 3] = [0x0B01, 0x0B02, 0x0B03];
const DISTANCES: [u16; 3] = [0x0B11, 0x0B12, 0x0B13];
const ROAD: u16 = DISTANCES[0];

/// The library of a car whose module has all of these numbers.
fn library() -> KnowledgeLibrary {
    library_where("")
}

/// The same, asked only where the car is equipped as `qualifier` says.
fn library_where(qualifier: &str) -> KnowledgeLibrary {
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHA", "MY10").unwrap();
    let modes = ["STANDARD", "SAND", "ROCK_CRAWL"].iter().enumerate();
    let modes = modes
        .map(|(at, mode)| json!({ "mode": mode, "time": TIMES[at], "distance": DISTANCES[at] }));
    let parts = json!({
        "modules": ["NOT_OF_THIS_CAR", "SYNTHMOD"],
        "modes": modes.collect::<Vec<_>>(),
        "time_length": 4, "distance_length": 3, "seconds": [0.1, 1.0],
    });
    let parts = serde_json::from_value(parts).unwrap();
    let mut shelf = TerrainModesShelf::new(parts, Vec::new(), timeline).unwrap();
    let menu = format!(
        "<configmenu><menuitem id=\"80\" parentid=\"0\"><qualifier>{qualifier}</qualifier><job_list>\
         <job id=\"J\" type=\"SA_TerrainOptimisation_01\"/></job_list></menuitem></configmenu>"
    );
    shelf.insert(&menu, "SYNTHA", "MY10").unwrap();
    let source = synthetic_source("bench-terrain-modes", &menu);
    let batch = serde_json::to_string(&shelf.batch(&source).unwrap()).unwrap();
    let numbers = TIMES.iter().chain(&DISTANCES);
    let numbers = numbers.map(|identifier| (*identifier, 4, 0xFFFF, "A counter"));
    let dids = dids_with(&numbers.collect::<Vec<_>>());
    let mut all = manifests(PLATFORM, RUN_PROFILE, "", CCF, &dids);
    all.push(("terrain_modes.json".into(), batch));
    library_from(&all)
}

fn request() -> TerrainModesRequest {
    TerrainModesRequest {
        context: vehicle(),
        vin: None,
    }
}

/// `mode km hours`, a dash where the hours are not known.
fn said(told: &TerrainModes) -> Vec<String> {
    let line = |one: &app_contracts::TerrainModeDriven| {
        let hours = one.seconds.map(|all| f64::from(all) / 3600.0);
        let hours = hours.map_or("-".to_string(), |hours| format!("{hours:.1}"));
        format!("{:?} {} {hours}", one.mode, one.km)
    };
    told.modes.iter().map(line).collect()
}

#[test]
fn how_far_in_each_mode_is_read_over_the_cable_and_kept_in_the_sessions_file() {
    for (terrain, lines) in [
        // What this module has no counter for was driven on its road.
        (
            BenchTerrain::Rough,
            [
                "Standard 117440 2919.3",
                "Sand 90 5.0",
                "RockCrawl 130 21.7",
            ],
        ),
        (
            BenchTerrain::Roads,
            ["Standard 117720 2838.0", "Sand 0 0.0", "RockCrawl 0 0.0"],
        ),
        (
            BenchTerrain::Erased,
            ["Standard 12400 324.6", "Sand 0 0.0", "RockCrawl 0 0.0"],
        ),
    ] {
        let core = Arc::new(core_at(library(), vehicle()));
        let mood = BenchMood {
            terrain,
            ..BenchMood::default()
        };
        core.connect_model(0, mood).unwrap();
        let offer = core.terrain_modes_offer(request()).unwrap();
        assert_eq!(offer, TerrainModesOffer::Ready);
        let begun = core.start_terrain_modes_read(request()).unwrap();
        assert_eq!(begun.state, TerrainModesState::Running, "{begun:?}");
        let end = to_its_end(
            &core,
            || core.get_terrain_modes_state().unwrap(),
            |seen| seen.state == TerrainModesState::Running,
        );
        assert_eq!(end.state, TerrainModesState::Finished, "{end:?}");
        assert_eq!(end.told.read, TerrainModesRead::Read);
        assert_eq!(end.told.faults, Some(0));
        assert_eq!(said(&end.told), lines);

        let session: Value =
            serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
        let kept = &session["terrain_modes"][0];
        assert_eq!(kept["schema"], "prowlone.terrain-modes");
        assert_eq!(kept["safety_class"], "READ_ONLY");
        assert_eq!(kept["seconds_in_one_of_a_time"]["taken"], 0.1);
        assert_eq!(kept["told"]["modes"][1]["mode"], "SAND");
        assert_eq!(kept["reads"].as_array().unwrap().len(), 7);
    }
}

/// The digital model is asked what it has as it stands, and not as any car of
/// its year may be: what is offered of it before its check is what opens after
/// one. Of a Discovery 4 of 2014 a crash was offered, and SDD has the record
/// of one for cars of 2015 on (2027-01-02).
#[test]
fn the_digital_model_is_offered_what_it_is_equipped_for_from_the_start() {
    let offers = ["VAL_SYNTH_HEATER", "VAL_N_SYNTH_HEATER"].map(|heater| {
        let qualifier = format!("<qual type=\"CM_QUAL_SYNTH_HEATER\" value=\"{heater}\"/>");
        let core = Arc::new(core_at(library_where(&qualifier), vehicle()));
        let offer = || core.terrain_modes_offer(request()).unwrap();
        let mood = BenchMood {
            ordinary: true,
            ..BenchMood::default()
        };
        core.disconnect_adapter().unwrap();
        let of_any = offer();
        core.connect_model(0, mood).unwrap();
        let of_the_model = offer();
        let read = core.start_ccf_read(CcfReadRequest { context: vehicle() });
        assert_eq!(read.unwrap().state, CcfReadState::Running);
        to_its_end(
            &core,
            || core.get_ccf_state().unwrap(),
            |seen| seen.state == CcfReadState::Running,
        );
        assert!(crate::lock_session(&core.session).holds_configuration());
        assert_eq!(offer(), of_the_model, "{heater}");
        core.disconnect_adapter().unwrap();
        // It is gone, and of the next car nothing is known yet.
        assert_eq!([of_any, offer()], [TerrainModesOffer::Ready; 2]);
        of_the_model
    });
    assert!(offers.contains(&TerrainModesOffer::Ready));
    assert!(offers.contains(&TerrainModesOffer::NoCheck));
}

/// A run without a car: what each request brings, the test says. What was
/// asked for, in order, and what came of it.
fn run(
    brings: impl Fn(u16) -> Result<Vec<u8>, DiagnosticError>,
) -> (Vec<u16>, TerrainModesService) {
    let library = library();
    let CarTerrainModesOffer::Ready(its) = library.terrain_modes(&vehicle(), None, None) else {
        panic!("no such module");
    };
    let mut service = TerrainModesService::new();
    let begun = service.start(&library, None, &request(), *its);
    assert_eq!(begun.state, TerrainModesState::Running, "{begun:?}");
    let mut asked = Vec::new();
    while let Some(due) = service.next_due() {
        let TerrainModesDue {
            index, transaction, ..
        } = *due;
        let request_payload = transaction.encoded_payload().to_vec();
        let identifier = match request_payload[..] {
            [0x22, high, low] => u16::from_be_bytes([high, low]),
            _ => 0,
        };
        asked.push(identifier);
        let result = brings(identifier).map(|raw_diagnostic_response| MongooseUdsReadResult {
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

fn silence() -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::NoResponseFromEcu,
        ..adapter_unavailable()
    }
}

/// An answer to this identifier, or the module's refusal of it.
fn told(identifier: u16, bytes: &[u8]) -> Result<Vec<u8>, DiagnosticError> {
    Ok([&[0x62], &identifier.to_be_bytes()[..], bytes].concat())
}
fn refused(identifier: u16, by: u8) -> Result<Vec<u8>, DiagnosticError> {
    Ok(vec![0x7F, if identifier == 0 { 0x19 } else { 0x22 }, by])
}
/// A car that has gone 100,000 km, 1,000 of them on stones, and has no sand;
/// its times are in seconds.
fn answers(identifier: u16) -> Result<Vec<u8>, DiagnosticError> {
    let hours = |hours: u32| (hours * 3_600).to_be_bytes();
    match identifier {
        ROAD => told(identifier, &[0x01, 0x82, 0xB8]),
        0x0B12 => refused(identifier, 0x31),
        0x0B13 => told(identifier, &[0x00, 0x03, 0xE8]),
        0x0B01 => told(identifier, &hours(2_475)),
        0x0B03 => told(identifier, &hours(100)),
        _ => refused(identifier, 0x11),
    }
}

/// A mode the car has not is not among them, and of it nothing more is asked.
/// What the times are in, the car's own speed on the road says.
#[test]
fn a_mode_the_car_has_not_is_left_out_and_its_speed_says_what_a_time_is() {
    let (asked, service) = run(answers);
    assert_eq!(asked, [0, ROAD, 0x0B12, 0x0B13, 0x0B01, 0x0B03]);
    let told = service.snapshot().told;
    assert_eq!(told.read, TerrainModesRead::Read);
    assert_eq!(
        said(&told),
        ["Standard 99000 2475.0", "RockCrawl 1000 100.0"]
    );
    assert_eq!(told.faults, None);
    assert!(!service.has_said_none(&vehicle()));

    // Time is not told: the kilometres stand without it.
    let (asked, service) = run(|identifier| match identifier {
        0x0B01 => Err(silence()),
        _ => answers(identifier),
    });
    assert_eq!(asked[4..], [0x0B01, 0x0B01]);
    let told = service.snapshot().told;
    assert_eq!(told.read, TerrainModesRead::Read);
    assert_eq!(said(&told), ["Standard 99000 -", "RockCrawl 1000 -"]);
}

/// Without one of the distances the rest say nothing, and nothing more is
/// asked: a car with no such module is not waited for a dozen times.
#[test]
fn a_distance_that_is_not_told_ends_the_reading() {
    let ends = |brings: &dyn Fn(u16) -> Result<Vec<u8>, DiagnosticError>| {
        let (asked, service) = run(brings);
        let none = service.has_said_none(&vehicle());
        (asked, service.snapshot().told.read, none)
    };
    let road = |identifier, bytes: &[u8]| match identifier {
        ROAD => told(identifier, bytes),
        _ => answers(identifier),
    };
    use TerrainModesRead::{NoAnswer, NotNow, NotUnderstood, Refused};
    assert_eq!(
        ends(&|_| Err(silence())),
        (vec![0, 0, ROAD, ROAD], NoAnswer, false)
    );
    assert_eq!(
        ends(&|identifier| refused(identifier, 0x31)),
        (vec![0, ROAD], Refused, true)
    );
    assert_eq!(
        ends(&|identifier| road(identifier, &[0xFF; 3])),
        (vec![0, ROAD], Refused, true)
    );
    assert_eq!(
        ends(&|identifier| refused(identifier, 0x22)),
        (vec![0, ROAD], NotNow, false)
    );
    assert_eq!(
        ends(&|identifier| road(identifier, &[0, 1])),
        (vec![0, ROAD], NotUnderstood, false)
    );
    let stones = |identifier| match identifier {
        0x0B13 => Err(silence()),
        _ => answers(identifier),
    };
    let (asked, service) = run(stones);
    assert_eq!(asked, [0, ROAD, 0x0B12, 0x0B13, 0x0B13]);
    let told = service.snapshot().told;
    assert_eq!(told.read, NoAnswer);
    assert_eq!(told.modes[0].mode, TerrainMode::Standard);
}
