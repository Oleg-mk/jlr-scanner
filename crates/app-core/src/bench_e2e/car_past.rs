//! What the car remembers of its past (`ADR-0062`) from the library to the
//! session's file: the bench's car, dressed for a sale, and a car whose data
//! name no such number, asked by the standard.

use super::*;
use crate::adapter_unavailable;
use crate::both_ways::{EitherRequest, EitherResult};
use crate::car_past_service::{CarPastDue, CarPastService};
use app_contracts::{
    CarPastKind, CarPastRead, CarPastRequest, CarPastSnapshot, CarPastState, DiagnosticError,
    DiagnosticErrorCategory, EngineOwnTests, ModuleCarNumber,
};
use bench_vehicle::{BenchCrashes, BenchPast};
use mongoose_jlr::MongooseUdsReadResult;
use serde_json::Value;

const ERASED: u16 = 0xF431;
const OIL: u16 = 0x0542;
const CRASH: u16 = 0x5B17;

/// The catalogue, and in it these numbers of SYNTHMOD's: the identifier, its
/// bytes, the mask and SDD's name.
fn dids_with(numbers: &[(u16, usize, u32, &str)]) -> String {
    let more: String = numbers
        .iter()
        .map(|(identifier, size, mask, name)| {
            format!(
                "<KeyedData id=\"DID 0x{identifier:04X} SYNTHMOD\"><Properties><enable>\
                 <STRING-TEST-TACTIC id=\"module\"><Properties>\
                 <string1 xlink:href=\"../snapshot.xml#ModuleId\"/><string2>SYNTHMOD</string2>\
                 </Properties></STRING-TEST-TACTIC></enable><keySize>{identifier}</keySize>\
                 <dataSize>{size}</dataSize></Properties>\
                 <ReadParameter id=\"1\" mask=\"{mask}\" lsbNumber=\"0\" msbNumber=\"{}\">\
                 <Properties><name><![CDATA[{name}]]></name></Properties>\
                 <SHORTCUT id=\"CVT_SYNTH_KM\" xlink:href=\"../Converters/CVT_SYNTH_KM.xml#CVT_SYNTH_KM\"/>\
                 </ReadParameter></KeyedData>",
                size - 1
            )
        })
        .collect();
    let end = "</KeyedDataRecordContainer>";
    DIDS.replacen(end, &format!("{more}{end}"), 1)
}

fn numbers_of_the_past() -> String {
    dids_with(&[
        (
            ERASED,
            2,
            0xFFFF,
            "Distance since diagnostic trouble codes cleared",
        ),
        (
            OIL,
            2,
            0xFFFF,
            "Accumulated distance since the last oil change",
        ),
        (CRASH, 1, 0x01, "Crash status  -  crash has occurred"),
    ])
}

/// The bench's car in this mood, asked over the cable of its past.
fn asked(library: KnowledgeLibrary, mood: BenchMood) -> (Arc<AppCore>, CarPastSnapshot) {
    let core = Arc::new(core_at(library, vehicle()));
    core.connect_model(0, mood).unwrap();
    let vin = core.identify_vehicle().unwrap().vin;
    assert!(vin.is_some());
    let context = vehicle();
    let begun = core.start_car_past_read(CarPastRequest { context, vin });
    assert_eq!(begun.unwrap().state, CarPastState::Running);
    let end = to_its_end(
        &core,
        || core.get_car_past_state().unwrap(),
        |seen| seen.state == CarPastState::Running,
    );
    assert_eq!(end.state, CarPastState::Finished, "{end:?}");
    assert_eq!(end.asked, end.planned);
    (core, end)
}

fn of(seen: &CarPastSnapshot, kind: CarPastKind) -> (CarPastRead, Option<f64>) {
    let mut its = seen.readings.iter().filter(|one| one.kind == kind);
    let first = its.next().unwrap_or_else(|| panic!("{kind:?}: {seen:?}"));
    assert!(its.next().is_none(), "{kind:?} is told once");
    (first.read, first.number)
}

#[test]
fn a_car_dressed_for_a_sale_tells_of_its_past_over_the_cable() {
    let library = library_described(PLATFORM, RUN_PROFILE, "", CCF, &numbers_of_the_past());
    let mood = BenchMood {
        ordinary: true,
        crashes: BenchCrashes::Fired,
        past: BenchPast::Dressed,
        ..BenchMood::default()
    };
    let (core, end) = asked(library, mood);
    let told = |number: f64| (CarPastRead::Told, Some(number));
    assert_eq!(of(&end, CarPastKind::ErasedKilometres), told(14.0));
    assert_eq!(of(&end, CarPastKind::OilKilometres), told(8_420.0));
    assert_eq!(of(&end, CarPastKind::Crash), told(1.0));
    let its = end.numbers.iter().find(|one| one.ecu_family == "SYNTHMOD");
    assert_eq!(its.unwrap().car_number, ModuleCarNumber::Same);
    // A module has told it: the standard is not asked.
    assert_eq!(end.own_tests, None);

    let session: Value = serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let past = &session["car_pasts"][0];
    assert_eq!(past["schema"], "prowlone.car-past");
    assert_eq!(past["safety_class"], "READ_ONLY");
    assert_eq!(past["route_validation"], "SYNTHETIC");
    assert_eq!(signs_of_a_crash(&session), (1, 1, 0));
}

/// What a session's file has of it: the reading, the answer it was read out
/// of, and how many are said to be left out.
fn signs_of_a_crash(session: &Value) -> (usize, usize, u64) {
    let past = &session["car_pasts"][0];
    let count = |list: &str, name: &str, value: &str| {
        let its = past[list].as_array().unwrap().iter();
        its.filter(|one| one[name] == value).count()
    };
    (
        count("readings", "kind", "CRASH"),
        count("reads", "requestPayload", "22 5B 17"),
        past["crash_signs_left_out"].as_u64().unwrap(),
    )
}

/// The session's own copy has what a module says of a crash, and the file that
/// is sent not a word of it, unless the person has asked for it to go along.
#[test]
fn what_a_module_says_of_a_crash_is_left_out_of_the_file_that_is_sent() {
    let mut run = Run::over(&["SYNTHMOD"], Some(ITS_OWN));
    run.finish(|_, asked| {
        Ok(match asked {
            [0x22, 0xF1, 0x90] => number(ITS_OWN),
            [0x22, 0x5B, 0x17] => vec![0x62, 0x5B, 0x17, 0x01],
            [_, high, low] => vec![0x62, *high, *low, 0x00, 0x0E],
            _ => panic!("{asked:02X?}"),
        })
    });
    let told = run.service.take_report().unwrap();
    let core = AppCore::new();
    {
        let mut report = lock_session_report(&core.session_report);
        report.set_mode(SESSION_MODE_REAL);
        report
            .add_car_past(&told.whole, &told.without_crashes)
            .unwrap();
    }
    let base = std::env::temp_dir().join(format!("prowlone-past-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let written = |path: String| -> Value {
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    };
    let sent = |with_crashes: bool| {
        let place = base.join(format!("{with_crashes}.json"));
        let saved = core.save_session_report(with_crashes, |_| Ok(Some(place)));
        written(saved.unwrap().unwrap())
    };
    let kept = core.autosave_session_report(|| Ok(base.clone()));
    let kept = written(kept.unwrap().unwrap());
    assert_eq!(signs_of_a_crash(&kept), (1, 1, 0));
    assert_eq!(signs_of_a_crash(&sent(true)), (1, 1, 0));
    assert_eq!(signs_of_a_crash(&sent(false)), (0, 0, 1));
    std::fs::remove_dir_all(&base).ok();
}

/// The data name no such number of it: the engine is asked once by the
/// standard, and tells whether its own tests are over.
#[test]
fn an_engine_whose_data_name_nothing_is_asked_by_the_standard() {
    let library = library_of(&PLATFORM.replace("SYNTHMOD", "PCM"), RUN_PROFILE);
    let mood = BenchMood {
        ordinary: true,
        ..BenchMood::default()
    };
    let (core, end) = asked(library, mood);
    let erased = of(&end, CarPastKind::ErasedKilometres);
    assert_eq!(erased, (CarPastRead::Told, Some(21_460.0)));
    let tests = end.own_tests.expect("the engine says how its tests are");
    assert!(tests.done > 0 && tests.left == 0, "{tests:?}");
    let session: Value = serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let asked = session["car_pasts"][0]["reads"].as_array().unwrap();
    let by_the_standard = asked
        .iter()
        .filter(|one| one["request_hex"] == "01 01 21 30 31");
    assert_eq!(by_the_standard.count(), 1);
}

/// A run without a car: what each request brings, the test says.
struct Run {
    service: CarPastService,
    asked: Vec<Vec<u8>>,
}

impl Run {
    fn over(families: &[&str], vin: Option<&str>) -> Self {
        let placed = PLATFORM.replace("<network>CAN_MS</network>", "<network>CAN_HS</network>");
        let dids = numbers_of_the_past();
        let library = library_described(&placed, RUN_PROFILE, "", CCF, &dids);
        let request = CarPastRequest {
            context: vehicle(),
            vin: vin.map(String::from),
        };
        let families: Vec<String> = families.iter().map(|one| one.to_string()).collect();
        let mut service = CarPastService::new();
        let begun = service.start(&library, None, &request, &families);
        assert_eq!(begun.state, CarPastState::Running, "{begun:?}");
        Self {
            service,
            asked: Vec::new(),
        }
    }

    fn finish(
        &mut self,
        brings: impl Fn(&str, &[u8]) -> Result<Vec<u8>, DiagnosticError>,
    ) -> CarPastSnapshot {
        while let Some(due) = self.service.next_due() {
            let CarPastDue {
                index,
                ecu_family,
                request: EitherRequest::Module(transaction),
            } = due
            else {
                panic!("SYNTHMOD is no engine");
            };
            let request_payload = transaction.encoded_payload().to_vec();
            self.asked.push(request_payload.clone());
            let brought = brings(&ecu_family, &request_payload);
            let result = brought.map(|raw_diagnostic_response| MongooseUdsReadResult {
                route: VehicleRouteId::HsCan,
                responder: 0x7E8,
                request_payload,
                raw_diagnostic_response,
                pending_responses: 0,
                trace: Default::default(),
            });
            self.service
                .record(index, EitherResult::Module(result), None, false);
        }
        self.service.snapshot()
    }
}

const ITS_OWN: &str = "SAJTEST0000000001";
const ANOTHERS: &str = "SAJTEST0000000002";

fn number(vin: &str) -> Vec<u8> {
    [&[0x62, 0xF1, 0x90], vin.as_bytes()].concat()
}

fn silence() -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::NoResponseFromEcu,
        ..adapter_unavailable()
    }
}

#[test]
fn a_module_out_of_another_car_is_told_with_the_number_it_holds() {
    let brings = |family: &str, asked: &[u8]| match (family, asked) {
        ("SYNTHMOD", [0x22, 0xF1, 0x90]) => Ok(number(ITS_OWN)),
        (_, [0x22, 0xF1, 0x90]) => Ok(number(ANOTHERS)),
        // Nothing counted, a number, and a refusal.
        (_, [0x22, 0xF4, 0x31]) => Ok(vec![0x62, 0xF4, 0x31, 0x00, 0x0E]),
        (_, [0x22, 0x05, 0x42]) => Ok(vec![0x62, 0x05, 0x42, 0xFF, 0xFF]),
        _ => Ok(vec![0x7F, 0x22, 0x31]),
    };
    let families = ["SYNTHMOD", "OTHERMOD"];
    let numbers = |vin: Option<&str>| {
        let end = Run::over(&families, vin).finish(brings);
        assert_eq!(of(&end, CarPastKind::ErasedKilometres).1, Some(14.0));
        let oil = of(&end, CarPastKind::OilKilometres);
        assert_eq!(oil, (CarPastRead::Nothing, None));
        let crash = of(&end, CarPastKind::Crash);
        assert_eq!(crash, (CarPastRead::Refused, None));
        let its = end.numbers.into_iter();
        its.map(|one| (one.car_number, one.other))
            .collect::<Vec<_>>()
    };
    let anothers = Some(ANOTHERS.to_string());
    assert_eq!(
        numbers(Some(ITS_OWN)),
        [
            (ModuleCarNumber::Same, None),
            (ModuleCarNumber::Another, anothers.clone())
        ]
    );
    // The car has given no number of its own: nobody can say whose they are.
    assert_eq!(
        numbers(None),
        [
            (ModuleCarNumber::NotCompared, Some(ITS_OWN.to_string())),
            (ModuleCarNumber::NotCompared, anothers)
        ]
    );
}

#[test]
fn a_silent_module_is_passed_over_and_what_it_was_to_tell_is_not_told() {
    let mut run = Run::over(&["SYNTHMOD"], Some(ITS_OWN));
    let silent = BTreeSet::from(["SYNTHMOD".to_string()]);
    run.service.pass_over(&silent);
    let end = run.finish(|_, _| Err(silence()));
    assert!(run.asked.is_empty());
    assert_eq!(end.state, CarPastState::Finished);
    assert_eq!(of(&end, CarPastKind::Crash), (CarPastRead::NoAnswer, None));
    assert_eq!(end.numbers[0].car_number, ModuleCarNumber::Untold);
    assert_eq!(end.own_tests, None::<EngineOwnTests>);
    // Nothing was brought, and there is nothing to keep.
    assert!(run.service.take_report().is_none());
}
