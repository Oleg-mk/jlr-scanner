//! SDD's check of an engine's timing chain (`ADR-0067`) from the library to the
//! finding, on a software, places and limits made up for the tests. The engine
//! warms up and has to have run for a while, so the tests carry a clock of
//! their own; only the one that goes over the bench's cable waits for the real
//! one.

use super::*;
use crate::adapter_unavailable;
use crate::live_read_service::LIVE_READ_FLOOR;
use crate::timing_chain_service::{TimingChainService, TimingChainStep};
use app_contracts::{
    CheckReading, TimingChainFinding, TimingChainHint, TimingChainOffer, TimingChainRequest,
    TimingChainSnapshot, TimingChainState, TimingChainVerdict,
};
use bench_vehicle::{BenchChain, BenchVehicle};
use diagnostic_session::timing_chain::TimingChainOffer as CarTimingChainOffer;
use mongoose_jlr::{MemoryExchange, MongooseMemoryResult, MongooseUdsReadResult};
use sdd_ingest::TimingChainShelf;
use serde_json::{json, Value};
use std::time::Instant;
use uds_execution::{MemoryReadStep, PreparedMemoryRead};

const SPEED: u16 = 0x0D01;
const COOLANT: u16 = 0x0D02;
/// What the software is asked by, the second where the first brought nothing
/// known.
const NAMES: [u16; 2] = [0x0D11, 0x0D12];
const FAMILY: &str = "SYNTHMOD";

/// The bench's car with an engine whose chain is checked. Its module calls its
/// software `SYNTH-A` by the first of the two and `SYNTH-B` by the second.
fn library_with_a_chain() -> KnowledgeLibrary {
    let reading = |identifier: u16, length: u8, scale: f64, offset: f64| json!({ "identifier": identifier, "length": length, "scale": scale, "offset": offset });
    let limit = |min: f64, max: f64| json!({ "min": min, "max": max });
    let parts = json!({
        "module": FAMILY,
        "speed": reading(SPEED, 2, 0.25, 0.0),
        "coolant": reading(COOLANT, 1, 1.0, -40.0),
        "warm_from": 65.0,
        "software": NAMES.map(|one| json!({ "identifier": one })),
        "length": 2,
        "scale": 0.02,
        "stretch": { "good": limit(-1.5, 6.0), "possible": limit(-30.0, 30.0) },
        "shift": { "good": limit(-5.0, 9.5), "possible": limit(-25.0, 25.0) },
        "average": limit(-5.0, 5.0),
    });
    let software = |identifier: u16, name: &str, [shift, average]: [&str; 2]| {
        format!(
            "<did id=\"0x{identifier:04X}\" ecu_value=\"{name}\"><EPMCAS_phiCasOfs>{shift}</EPMCAS_phiCasOfs>\
             <EPMCAS_phiDiffAvrg>{average}</EPMCAS_phiDiffAvrg></did>"
        )
    };
    let rows = [
        software(NAMES[0], "SYNTH-A", ["0xA0000010", "0xA0000020"]),
        software(NAMES[1], "SYNTH-B", ["0xA0000030", "0xA0000040"]),
    ]
    .concat();
    let table = format!(
        "<chain_wear_data><did_chain_wear_map>{rows}</did_chain_wear_map></chain_wear_data>"
    );
    let menu = "<configmenu><menuitem id=\"74\" parentid=\"0\"><qualifier>\
         <qual type=\"CM_ENGINE_TYPE\" value=\"SYNTHENGINE\"/></qualifier>\
         <job_list><job id=\"J\" type=\"SA_ChainWearDetection_01\"/></job_list></menuitem></configmenu>";
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHA", "MY10").unwrap();
    let parts = serde_json::from_value(parts).unwrap();
    let mut shelf = TimingChainShelf::new(parts, &table, timeline).unwrap();
    shelf.insert(menu, "SYNTHA", "MY10").unwrap();
    let batch = shelf
        .batch(&synthetic_source("bench-timing-chain", menu))
        .unwrap();
    let mut all = manifests(PLATFORM, RUN_PROFILE, "", CCF, DIDS);
    all.push((
        "timing_chain.json".into(),
        serde_json::to_string(&batch).unwrap(),
    ));
    library_from(&all)
}

fn request_for(powertrain: Option<&str>) -> TimingChainRequest {
    TimingChainRequest {
        context: VehicleContextInput {
            powertrain: powertrain.map(str::to_string),
            ..vehicle()
        },
        vin: None,
    }
}

/// A check against the bench's car, a tenth of a second to every step, with a
/// clock of its own.
struct Check {
    service: TimingChainService,
    car: BenchVehicle,
    now: Instant,
    /// The link to the car everything goes over.
    link: u64,
    /// What was asked for, in order: the identifiers, and a zero for the two
    /// places.
    asked: Vec<u16>,
    shown: Vec<TimingChainSnapshot>,
}

impl Check {
    fn of(chain: BenchChain) -> Self {
        let library = library_with_a_chain();
        let mood = BenchMood {
            chain,
            ..BenchMood::default()
        };
        let car = BenchVehicle::in_a_mood(&library, &vehicle(), None, 1, mood);
        let CarTimingChainOffer::Ready(its) = library.timing_chain(&vehicle(), None, None) else {
            panic!("no check");
        };
        let now = Instant::now();
        let mut service = TimingChainService::new();
        let begun = service.start(&library, None, &vehicle(), *its, now);
        assert_eq!(begun.state, TimingChainState::Running, "{begun:?}");
        Self {
            service,
            car,
            now,
            link: 1,
            asked: Vec::new(),
            shown: Vec::new(),
        }
    }

    /// So many steps of it. `instead` may answer in the module's place: with
    /// nothing in its answer the module keeps silent.
    fn goes_on(&mut self, steps: usize, instead: impl Fn(&[u8]) -> Option<Vec<u8>>) {
        for _ in 0..steps {
            let now = self.now;
            let car = &mut self.car;
            let mut answer = |request: &[u8]| {
                let told = instead(request).or_else(|| car.answer_at(FAMILY, request, now));
                told.filter(|bytes| !bytes.is_empty())
            };
            match self.service.next_step(now) {
                TimingChainStep::Ended => return,
                TimingChainStep::Rest => {}
                TimingChainStep::Ask(due) => {
                    let request = due.transaction.encoded_payload().to_vec();
                    let [0x22, high, low] = request[..] else {
                        panic!("{request:02X?}")
                    };
                    self.asked.push(u16::from_be_bytes([high, low]));
                    let told = answer(&request);
                    let result = told.map(|raw_diagnostic_response| MongooseUdsReadResult {
                        route: VehicleRouteId::HsCan,
                        responder: 0x7E8,
                        request_payload: request,
                        raw_diagnostic_response,
                        pending_responses: 0,
                        trace: Default::default(),
                    });
                    let result = result.ok_or_else(adapter_unavailable);
                    self.service
                        .record(due.index, result, None, true, self.link, now);
                }
                TimingChainStep::Measure(due) => {
                    assert_eq!(due.link, self.link);
                    self.asked.push(0);
                    let result = read_of(&due.read, answer);
                    self.service.measure(Ok(result), None, true, now);
                }
            }
            self.shown.push(self.service.snapshot());
            self.now += LIVE_READ_FLOOR;
        }
    }

    fn until_it_ends(mut self, instead: impl Fn(&[u8]) -> Option<Vec<u8>>) -> Self {
        self.goes_on(2_000, instead);
        let end = self.end();
        assert_eq!(end.state, TimingChainState::Finished, "{end:?}");
        assert_eq!(end.hint, None);
        self
    }

    fn end(&self) -> &TimingChainSnapshot {
        self.shown.last().unwrap()
    }

    fn says(&self) -> (Option<TimingChainVerdict>, Option<TimingChainFinding>) {
        (self.end().verdict, self.end().finding)
    }

    fn times(&self, identifier: u16) -> usize {
        self.asked.iter().filter(|one| **one == identifier).count()
    }

    /// What the person was told on the way, each word once in its turn.
    fn hints(&self) -> Vec<TimingChainHint> {
        let mut hints: Vec<_> = self.shown.iter().filter_map(|one| one.hint).collect();
        hints.dedup();
        hints
    }
}

/// What the cable brings of a reading by address: the session, each place, and
/// the session left.
fn read_of(
    read: &PreparedMemoryRead,
    mut answer: impl FnMut(&[u8]) -> Option<Vec<u8>>,
) -> MongooseMemoryResult {
    let exchange = |step: MemoryReadStep| {
        let request = match step {
            MemoryReadStep::OpenSession => vec![0x10, 0x03],
            MemoryReadStep::CloseSession => vec![0x10, 0x01],
            MemoryReadStep::Place(_) => read.payload(step).unwrap().to_vec(),
        };
        MemoryExchange {
            step,
            answer: answer(&request),
            request,
            late: Vec::new(),
            failure: None,
        }
    };
    MongooseMemoryResult {
        route: VehicleRouteId::HsCan,
        responder: 0x7E8,
        exchanges: read.steps().into_iter().map(exchange).collect(),
        session_left: true,
        link_lost: false,
        trace: Default::default(),
    }
}

fn of(reading: &CheckReading) -> (Option<f64>, Option<bool>) {
    (reading.value, reading.fits)
}

#[test]
fn a_chain_is_measured_once_its_engine_is_warm_and_has_run() {
    use TimingChainHint::{Hold, WarmUp};
    let check = Check::of(BenchChain::Sound).until_it_ends(|_| None);
    assert_eq!(check.hints(), [Hold, WarmUp, Hold]);
    // The software once and by the first of the two, how the engine is over
    // and over, and the two places at the very end and once.
    assert_eq!(check.asked[0], NAMES[0]);
    assert_eq!((check.times(NAMES[0]), check.times(NAMES[1])), (1, 0));
    assert_eq!((check.asked.last(), check.times(0)), (Some(&0), 1));
    assert!(check.times(SPEED).abs_diff(check.times(COOLANT)) <= 1);

    let before = &check.shown[check.shown.len() - 2];
    assert_eq!(before.software.as_deref(), Some("SYNTH-A"));
    assert_eq!((before.is_known, before.finding), (Some(true), None));
    assert_eq!(of(&before.stretch), (None, None));
    assert_eq!(
        (before.stretch.min, before.stretch.max),
        (Some(-1.5), Some(6.0))
    );
    assert_eq!(
        (before.shift.min, before.shift.max),
        (Some(-5.0), Some(9.5))
    );
    assert_eq!(before.moment.coolant.fits, Some(true));
    assert_eq!(before.moment.coolant.min, Some(65.0));
    assert_eq!(before.moment.revs.fits, Some(true));

    assert_eq!(
        check.says(),
        (
            Some(TimingChainVerdict::Done),
            Some(TimingChainFinding::Good)
        )
    );
    assert_eq!(of(&check.end().stretch), (Some(3.4), Some(true)));
    assert_eq!(of(&check.end().shift), (Some(4.1), Some(true)));

    let worn = Check::of(BenchChain::Stretched).until_it_ends(|_| None);
    assert_eq!(worn.says().1, Some(TimingChainFinding::Stretched));
    assert_eq!(of(&worn.end().stretch), (Some(8.8), Some(false)));
    assert_eq!(of(&worn.end().shift), (Some(9.2), Some(true)));
}

/// An engine that is warm already is given its ten seconds, from when it was
/// first seen running; and one that is stopped on the way begins them anew.
#[test]
fn an_engine_that_has_only_just_started_is_given_its_time() {
    let warm = |revs: u8| {
        move |request: &[u8]| {
            let [0x22, high, low] = *request else {
                return None;
            };
            let told = match u16::from_be_bytes([high, low]) {
                SPEED => vec![revs, 0],
                COOLANT => vec![125],
                _ => return None,
            };
            Some([&[0x62, high, low], &told[..]].concat())
        }
    };
    let (stands, runs) = (warm(0), warm(0x0C));
    let mut check = Check::of(BenchChain::Sound);
    check.goes_on(300, stands);
    assert_eq!(check.end().hint, Some(TimingChainHint::StartTheEngine));
    assert_eq!(check.end().moment.revs.fits, Some(false));
    check.goes_on(60, runs);
    assert_eq!(check.end().hint, Some(TimingChainHint::Hold));
    check.goes_on(10, stands);
    check.goes_on(90, runs);
    assert_eq!((check.times(0), check.end().finding), (0, None));
    check.goes_on(20, runs);
    assert_eq!(check.end().finding, Some(TimingChainFinding::Good));
}

#[test]
fn a_software_nobody_knows_is_told_at_once_and_nothing_is_read_by_address() {
    // Each by its own identifier: the second is asked only where the first
    // brought nothing known.
    let named = |names: [&'static str; 2]| {
        move |request: &[u8]| {
            let turn = NAMES
                .iter()
                .position(|one| request[1..] == one.to_be_bytes())?;
            Some(match names[turn] {
                "" => vec![0x7F, 0x22, 0x31],
                name => [&[0x62], &request[1..], name.as_bytes(), &[0, 0]].concat(),
            })
        }
    };
    let by_the_second = Check::of(BenchChain::Sound).until_it_ends(named(["SYNTH-B", "SYNTH-B"]));
    assert_eq!(by_the_second.end().software.as_deref(), Some("SYNTH-B"));
    assert_eq!(by_the_second.end().is_known, Some(true));
    assert_eq!(by_the_second.asked[..2], NAMES);

    let unknown = Check::of(BenchChain::Sound).until_it_ends(named(["SYNTH-X", "SYNTH-Y"]));
    assert_eq!(
        unknown.says(),
        (
            Some(TimingChainVerdict::Done),
            Some(TimingChainFinding::UnknownSoftware)
        )
    );
    assert_eq!(unknown.end().software.as_deref(), Some("SYNTH-X"));
    assert_eq!(unknown.end().is_known, Some(false));
    assert_eq!(unknown.asked, NAMES);

    let unnamed = Check::of(BenchChain::Sound).until_it_ends(named(["", ""]));
    assert_eq!(unnamed.says().1, Some(TimingChainFinding::NotTold));
    assert_eq!(
        (unnamed.end().software.as_ref(), unnamed.end().is_known),
        (None, None)
    );
}

/// Numbers no engine has, two that were not worked out yet, a module that
/// refuses the places, and one that says nothing: none of them is a chain in
/// order.
#[test]
fn what_was_not_read_is_not_called_good() {
    let angles = |shift: i16, average: i16| {
        let told = [shift, average].map(i16::to_le_bytes);
        move |request: &[u8]| {
            let turn = match request {
                [0x23, .., 0x10, 2] => 0,
                [0x23, .., 0x20, 2] => 1,
                _ => return None,
            };
            Some([&[0x63], &told[turn][..]].concat())
        }
    };
    let found = |shift, average| {
        let check = Check::of(BenchChain::Sound).until_it_ends(angles(shift, average));
        let end = check.end();
        (end.finding.unwrap(), end.stretch.value, end.shift.value)
    };
    use TimingChainFinding::{NotBelievable, NotTold, SetWrong, Valves};
    assert_eq!(found(500, 25), (Valves, Some(9.5), Some(10.0)));
    assert_eq!(found(-100, 0), (SetWrong, Some(-2.0), Some(-2.0)));
    assert_eq!(found(400, 400), (NotBelievable, None, None));
    assert_eq!(found(0, 0), (NotBelievable, None, None));

    // Asked three times, and how the engine is before each of them.
    let refuses = |request: &[u8]| (request[0] == 0x23).then(|| vec![0x7F, 0x23, 0x33]);
    let refused = Check::of(BenchChain::Sound).until_it_ends(refuses);
    assert_eq!(
        refused.says(),
        (Some(TimingChainVerdict::Done), Some(NotTold))
    );
    assert_eq!(refused.times(0), 3);
    let end = &refused.asked[refused.asked.len() - 7..];
    assert_eq!((end[0], end[3], end[6]), (0, 0, 0), "{end:04X?}");
    assert!(end[1..3].contains(&SPEED) && end[1..3].contains(&COOLANT));
    assert_eq!(refused.end().stretch.value, None);

    let silent = Check::of(BenchChain::Sound).until_it_ends(|_| Some(Vec::new()));
    assert_eq!(silent.says(), (Some(TimingChainVerdict::NoAnswer), None));
}

/// A place is one of the software named over the same link: where the cable was
/// taken up again there may be another car, and its software is asked first.
#[test]
fn nothing_is_read_by_address_over_another_link_than_the_software_was_named_on() {
    let mut check = Check::of(BenchChain::Sound);
    check.goes_on(50, |_| None);
    assert_eq!(
        (check.times(NAMES[0]), check.end().is_known),
        (1, Some(true))
    );
    check.link = 2;
    check.goes_on(1, |_| None);
    assert_eq!(check.end().is_known, None);
    check.goes_on(1, |_| None);
    assert_eq!(
        (check.times(NAMES[0]), check.end().is_known),
        (2, Some(true))
    );
    // And where the reading itself was not sent for it.
    check.service.ask_anew();
    check.goes_on(1, |_| None);
    assert_eq!(check.times(NAMES[0]), 3);
    let check = check.until_it_ends(|_| None);
    assert_eq!(check.says().1, Some(TimingChainFinding::Good));
}

/// The same over the bench's cable and with the real clock: offered, read in
/// the extended session and that one left, ended by itself and kept in the
/// session's file.
#[test]
fn a_check_of_the_chain_is_kept_in_the_session() {
    let core = Arc::new(core_at(library_with_a_chain(), vehicle()));
    let offer = |powertrain| core.timing_chain_offer(request_for(powertrain)).unwrap();
    assert_eq!(offer(Some("SYNTHENGINE")), TimingChainOffer::Ready);
    assert_eq!(offer(Some("ANOTHER")), TimingChainOffer::NoCheck);
    assert_eq!(offer(None), TimingChainOffer::EngineNotStated);
    let older = core_at(library(), vehicle());
    let not_told = older.timing_chain_offer(request_for(Some("SYNTHENGINE")));
    assert_eq!(not_told.unwrap(), TimingChainOffer::NotInData);
    let refused = core.start_timing_chain_check(request_for(Some("ANOTHER")));
    let refused = refused.unwrap();
    assert_eq!(refused.state, TimingChainState::Idle);
    assert!(refused.error.is_some());

    let mood = BenchMood {
        chain: BenchChain::Stretched,
        ..BenchMood::default()
    };
    core.connect_model(1, mood).unwrap();
    let codes = core.read_module(ModuleReadRequest {
        ecu_family: FAMILY.into(),
        kind: ModuleReadKind::FaultCodes,
        identifier: None,
        context: vehicle(),
    });
    let mut codes = codes.unwrap().dtcs.into_iter();
    assert!(codes.any(|one| one.code == "P0016"));

    core.start_timing_chain_check(request_for(Some("SYNTHENGINE")))
        .unwrap();
    let end = to_its_end(
        &core,
        || core.get_timing_chain_state().unwrap(),
        |seen| seen.state == TimingChainState::Running,
    );
    assert_eq!(end.finding, Some(TimingChainFinding::Stretched), "{end:?}");
    assert_eq!(end.route_validation, "SYNTHETIC");
    let session: Value = serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let [kept] = &session["timing_chain_checks"].as_array().unwrap()[..] else {
        panic!("{}", session["timing_chain_checks"])
    };
    assert_eq!(kept["schema"], "prowlone.timing-chain-check");
    assert_eq!(kept["safety_class"], "READ_ONLY");
    assert_eq!(
        (&kept["finding"], &kept["stretch"]),
        (&json!("STRETCHED"), &json!(8.8))
    );
    assert_eq!(kept["software"], "SYNTH-A");
    // The name, the speed and the coolant; then one reading of four steps.
    assert_eq!(kept["reads"].as_array().unwrap().len(), 3);
    let [reading] = &kept["readings_of_places"].as_array().unwrap()[..] else {
        panic!("{}", kept["readings_of_places"])
    };
    assert_eq!(reading["session_left"], true);
    let exchanges = reading["exchanges"].as_array().unwrap();
    let steps: Vec<_> = exchanges
        .iter()
        .map(|one| {
            (
                one["step"].as_str().unwrap(),
                one["request"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        steps,
        [
            ("OPEN_SESSION", "10 03"),
            ("READ_MEMORY", "23 14 A0 00 00 10 02"),
            ("READ_MEMORY", "23 14 A0 00 00 20 02"),
            ("CLOSE_SESSION", "10 01"),
        ]
    );
}
