//! What the airbags' module remembers of a crash (`ADR-0060`) from the library
//! to the session's file: made-up hits in the bench's car, written down in two
//! kinds of record made up for the tests.

use super::*;
use crate::adapter_unavailable;
use crate::crash_record_service::{CrashRecordDue, CrashRecordService};
use crate::SESSION_MODE_REAL;
use app_contracts::{
    CrashFrom, CrashOutcome, CrashPart, CrashRecordOffer, CrashRecordRead, CrashRecordRequest,
    CrashRecordSnapshot, CrashRecordState, DiagnosticError, DiagnosticErrorCategory,
    ModuleCarNumber,
};
use bench_vehicle::BenchCrashes;
use diagnostic_session::crash_record::CrashRecordOffer as CarCrashRecordOffer;
use mongoose_jlr::MongooseUdsReadResult;
use sdd_ingest::{CrashRecordKind, CrashRecordShelf};
use serde_json::Value;

const KINDS: &str = include_str!("../../../../fixtures/knowledge/synthetic/f9_crash_record.json");
/// Round and round, as long as a car's is; and one that says the kind of hit.
const LONG: u8 = 0;
const SHORT: u8 = 1;

fn library_with(layout: u8) -> KnowledgeLibrary {
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHA", "MY10").unwrap();
    let kind = CrashRecordKind {
        program: "SYNTHA".into(),
        marker: "MY10".into(),
        layout,
    };
    let parts = serde_json::from_str(KINDS).unwrap();
    let mut shelf = CrashRecordShelf::new(parts, vec![kind], timeline).unwrap();
    let menu = "<configmenu><menuitem id=\"74\" parentid=\"0\"><qualifier></qualifier><job_list>\
                <job id=\"J\" type=\"SA_EventDataRecorder_01\"/></job_list></menuitem></configmenu>";
    shelf.insert(menu, "SYNTHA", "MY10").unwrap();
    let source = synthetic_source("bench-crash-record", menu);
    let batch = serde_json::to_string(&shelf.batch(&source).unwrap()).unwrap();
    let mut all = manifests(PLATFORM, RUN_PROFILE, "", CCF, DIDS);
    all.push(("crash_record.json".into(), batch));
    library_from(&all)
}

fn request(vin: Option<String>) -> CrashRecordRequest {
    CrashRecordRequest {
        context: vehicle(),
        vin,
    }
}

/// The bench's car with these crashes behind it, asked over the cable.
fn asked(layout: u8, crashes: BenchCrashes) -> (Arc<AppCore>, CrashRecordSnapshot) {
    let core = Arc::new(core_at(library_with(layout), vehicle()));
    // The made-up car has this module alone: its own number is the one it says
    // while it is its own.
    let vin = core.identify_vehicle().unwrap().vin;
    assert!(vin.is_some());
    let mood = BenchMood {
        crashes,
        ..BenchMood::default()
    };
    core.connect_model(0, mood).unwrap();
    let request = || request(vin.clone());
    let offer = core.crash_record_offer(request()).unwrap();
    assert_eq!(offer, CrashRecordOffer::Ready);
    let begun = core.start_crash_record_read(request()).unwrap();
    assert_eq!(begun.state, CrashRecordState::Running, "{begun:?}");
    let end = to_its_end(
        &core,
        || core.get_crash_record_state().unwrap(),
        |seen| seen.state == CrashRecordState::Running,
    );
    assert_eq!(end.state, CrashRecordState::Finished, "{end:?}");
    (core, end)
}

fn session_of(core: &AppCore) -> Value {
    serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap()
}

/// Two records of four thousand bytes each, which is all one answer can be.
#[test]
fn two_crashes_are_read_over_the_cable_the_last_one_first() {
    use CrashPart::{DriverAirbag, DriverBelt, LeftCurtain};
    let belted = [
        (DriverBelt, 14.0),
        (DriverAirbag, 18.0),
        (LeftCurtain, 26.0),
    ];
    for (layout, front, rear, fired) in [
        (
            LONG,
            CrashFrom::FrontLeft,
            Some(CrashFrom::Rear),
            &belted[..],
        ),
        // It has no line for the belts, and says the side by what it fired.
        (SHORT, CrashFrom::Front, None, &belted[1..]),
    ] {
        let (core, end) = asked(layout, BenchCrashes::Both);
        let told = end.told;
        assert_eq!(told.records, [CrashRecordRead::Read; 2]);
        assert_eq!(told.car_number, ModuleCarNumber::Same);
        assert_eq!((told.faults, told.one_trip), (Some(1), false));
        let [last, first] = &told.crashes[..] else {
            panic!("{told:?}");
        };
        assert_eq!((last.ignitions, first.ignitions), (Some(412), Some(2_310)));
        assert_eq!((last.from, first.from), (Some(front), rear));
        assert_eq!(last.outcome, CrashOutcome::Airbags);
        assert_eq!(first.outcome, CrashOutcome::Nothing);
        assert_eq!((last.change, first.change), (Some(31.0), Some(11.0)));
        let went_off = last.fired.iter().flatten();
        let went_off: Vec<_> = went_off.map(|one| (one.part, one.after)).collect();
        assert_eq!(went_off, fired);
        // However the moments lie in it, the last of them is the hit.
        let end = &last.moments[last.moments.len() - 2..];
        let speeds: Vec<_> = end.iter().map(|one| (one.before, one.speed)).collect();
        assert_eq!(speeds, [(0.5, Some(60.0)), (0.0, Some(54.0))]);
        assert_eq!(end[1].brake, Some(true));

        let session = session_of(&core);
        let kept = &session["crash_records"][0];
        assert_eq!(kept["schema"], "prowlone.crash-record");
        assert_eq!(kept["safety_class"], "READ_ONLY");
        assert_eq!(kept["reads"].as_array().unwrap().len(), 4);
        assert_eq!(session["crash_records_left_out"], 0);
    }
}

#[test]
fn a_module_with_nothing_to_give_has_recorded_no_crash() {
    let (core, end) = asked(LONG, BenchCrashes::None);
    assert_eq!(end.told.records, [CrashRecordRead::Nothing; 2]);
    assert!(end.told.crashes.is_empty());
    assert_eq!(end.told.car_number, ModuleCarNumber::Same);
    assert_eq!(end.told.faults, Some(0));
    assert_eq!(
        lock_session_report(&core.session_report).snapshot().crashes,
        0
    );

    // Of another car's module it is said that it is one.
    let (_, end) = asked(LONG, BenchCrashes::AnotherCars);
    assert_eq!(end.told.car_number, ModuleCarNumber::Another);
    assert_eq!(end.told.records, [CrashRecordRead::Nothing; 2]);
}

/// How somebody drove before a crash is for the person at the computer. The
/// session's own copy keeps it; the file that is sent has it only where they
/// say so, and otherwise says that it is left out.
#[test]
fn a_crash_is_left_out_of_the_file_that_is_sent_unless_it_is_asked_for() {
    let record = |crashes: BenchCrashes| {
        let (core, _) = asked(LONG, crashes);
        session_of(&core)["crash_records"][0].to_string()
    };
    let (crash, none) = (record(BenchCrashes::Fired), record(BenchCrashes::None));
    let core = AppCore::new();
    {
        let mut report = lock_session_report(&core.session_report);
        report.set_mode(SESSION_MODE_REAL);
        report.add_crash_record(&none).unwrap();
        report.add_crash_record(&crash).unwrap();
        // One this version cannot read may be one too.
        report
            .add_crash_record(r#"{"told":{"records":["A_NEWER_WORD"]}}"#)
            .unwrap();
        assert_eq!(report.snapshot().crashes, 2);
    }
    let base = std::env::temp_dir().join(format!("prowlone-crashes-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let written = |path: String| -> (usize, u64) {
        let text = std::fs::read_to_string(path).unwrap();
        let session: Value = serde_json::from_str(&text).unwrap();
        let kept = session["crash_records"].as_array().unwrap().len();
        (kept, session["crash_records_left_out"].as_u64().unwrap())
    };
    let sent = |with_crashes: bool| {
        let place = base.join(format!("{with_crashes}.json"));
        let saved = core.save_session_report(with_crashes, |_| Ok(Some(place)));
        written(saved.unwrap().unwrap())
    };
    assert_eq!(sent(false), (1, 2));
    assert_eq!(sent(true), (3, 0));
    let own = core.autosave_session_report(|| Ok(base.clone()));
    assert_eq!(written(own.unwrap().unwrap()), (3, 0));
    std::fs::remove_dir_all(&base).ok();
}

/// A run without a car: what each request brings, the test says.
struct Run {
    service: CrashRecordService,
    asked: Vec<Vec<u8>>,
}

impl Run {
    fn new() -> Self {
        let library = library_with(LONG);
        let CarCrashRecordOffer::Ready(its) = library.crash_record(&vehicle(), None, None) else {
            panic!("no record");
        };
        let mut service = CrashRecordService::new();
        let begun = service.start(&library, None, &request(None), *its);
        assert_eq!(begun.state, CrashRecordState::Running, "{begun:?}");
        Self {
            service,
            asked: Vec::new(),
        }
    }

    fn finish(
        &mut self,
        brings: impl Fn(&[u8], usize) -> Result<Vec<u8>, DiagnosticError>,
    ) -> CrashRecordSnapshot {
        while let Some(due) = self.service.next_due() {
            let CrashRecordDue {
                index, transaction, ..
            } = *due;
            let request_payload = transaction.encoded_payload().to_vec();
            let before = self.asked.iter().filter(|one| **one == request_payload);
            let brought = brings(&request_payload, before.count());
            self.asked.push(request_payload.clone());
            let result = brought.map(|raw_diagnostic_response| MongooseUdsReadResult {
                route: VehicleRouteId::HsCan,
                responder: 0x7E8,
                request_payload,
                raw_diagnostic_response,
                pending_responses: 0,
                trace: Default::default(),
            });
            self.service.record(index, result, None, true);
        }
        self.service.snapshot()
    }
}

fn silence() -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::NoResponseFromEcu,
        ..adapter_unavailable()
    }
}

/// A record is waited for a quarter of a minute: a module that has answered
/// nothing by then is not asked for it.
#[test]
fn a_silent_module_is_not_waited_for() {
    let mut run = Run::new();
    let end = run.finish(|_, _| Err(silence()));
    assert_eq!(run.asked.len(), 2, "{:?}", run.asked);
    assert_eq!(end.state, CrashRecordState::Finished);
    assert_eq!(end.told.records, [CrashRecordRead::NoAnswer; 2]);
    assert_eq!(end.told.car_number, ModuleCarNumber::Untold);
    assert!(!run.service.has_said_none(&vehicle()));
}

#[test]
fn a_module_that_refuses_its_records_gives_none() {
    let refuses = |by: u8| {
        let mut run = Run::new();
        let end = run.finish(|asked, _| Ok(vec![0x7F, asked[0], by]));
        (end.told.records, run.service.has_said_none(&vehicle()))
    };
    assert_eq!(refuses(0x31), (vec![CrashRecordRead::Refused; 2], true));
    assert_eq!(refuses(0x22), (vec![CrashRecordRead::Nothing; 2], false));
}

/// An answer that came broken is asked for once more, and silence is not.
#[test]
fn a_broken_answer_is_asked_for_once_more() {
    let mut run = Run::new();
    let end = run.finish(|asked, before| match (asked, before) {
        ([0x22, 0x0A, 0x01], 0) => Err(adapter_unavailable()),
        ([0x22, 0x0A, 0x02], _) => Err(silence()),
        _ => Ok(vec![0x7F, asked[0], 0x22]),
    });
    let [first, second] = end.told.records[..] else {
        panic!("{end:?}");
    };
    assert_eq!(first, CrashRecordRead::Nothing);
    assert_eq!(second, CrashRecordRead::NoAnswer);
    assert_eq!(run.asked.len(), 5, "{:?}", run.asked);
}
