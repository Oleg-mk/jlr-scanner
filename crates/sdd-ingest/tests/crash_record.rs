//! What the airbags' module remembers of a crash into the library's own form
//! (`ADR-0060`), on menus and places made up for the test: none of them is
//! SDD's.

use knowledge::{
    CrashRecordCheck, CrashRecordParts, DimensionConstraint, KnowledgeRecord, KnowledgeStore,
    KnowledgeValue, RedistributionStatus, SourceId, SourceRecord, SourceType,
    CRASH_RECORD_PARTS_ID,
};
use sdd_ingest::{
    CrashRecordKind, CrashRecordShelf, ModelYearTimeline, CRASH_RECORD_PARSER_ID,
    CRASH_RECORD_PARSER_VERSION, YEAR_BREAKPOINT_DIMENSION,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

const FOR_ALL: &str = "";
const WITH_AIRBAGS: &str = "<qual type=\"CM_QUAL_AIRBAGS\" value=\"VAL_FRONT\"/>";
const FOR_NOBODY: &str = "<qual type=\"\" value=\"\"/>";

fn menu(program: &str, qualifiers: &str) -> String {
    format!(
        "<configmenu><menuitem id=\"74\" parentid=\"0\"><qualifier>{qualifiers}</qualifier><job_list>\
         <job id=\"J_01\" type=\"{program}\" operation_type=\"\"/></job_list></menuitem></configmenu>"
    )
}

/// One kind that says the greatest change of speed, another that says the
/// changes one by one.
fn parts() -> Value {
    let number = |at: u16| json!({ "at": at, "length": 1, "scale": 1.0 });
    let series = |at: u16| json!({ "at": at, "length": 1, "scale": 1.0, "every": 1 });
    let kind = json!({
        "length": 90,
        "earlier": [0, 3],
        "words": [{ "at": 10, "is": [0, 1] }],
        "state": { "at": 10, "complete": 1, "incomplete": 0 },
        "lengthways": { "greatest": number(11), "when": number(12) },
        "sideways": { "greatest": number(13), "when": number(14) },
        "before": {
            "count": 3,
            "apart_ms": 500,
            "speed": series(20),
            "pedal": series(30),
            "brake": { "at": 40, "every": 1, "pressed": [1], "released": [0], "untold": [2] },
        },
        "times": {
            "length": 2,
            "scale": 0.5,
            "lines": [{ "part": "DRIVER_AIRBAG", "at": 50 }, { "part": "BONNET", "at": 52 }],
            "idle": [54],
        },
        "belts": [{ "seat": "DRIVER", "at": 60, "mask": 1, "on": [1], "off": [0] }],
        "cycle": number(70),
        "cycle_now": number(71),
    });
    let mut other = kind.clone();
    other["sideways"] = json!({ "each": { "at": 80, "length": 1, "signed": true, "scale": 1.0, "every": 1, "count": 9, "apart_ms": 10 } });
    json!({ "module": "BAGS", "records": [0x0A01, 0x0A02], "waits_s": 15, "layouts": [kind, other] })
}

fn kind(program: &str, layout: u8) -> CrashRecordKind {
    CrashRecordKind {
        program: program.into(),
        marker: "MY10".into(),
        layout,
    }
}

fn stated<T: DeserializeOwned>(record: &KnowledgeRecord) -> T {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("{} is no text", record.id)
    };
    serde_json::from_str(value).unwrap()
}

fn shelf(parts: Value, kinds: Vec<CrashRecordKind>) -> Option<CrashRecordShelf> {
    let parts = serde_json::from_value(parts).unwrap();
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("X100", "MY10").unwrap();
    CrashRecordShelf::new(parts, kinds, timeline).ok()
}

#[test]
fn the_menus_say_which_cars_have_the_record_and_every_car_its_own_kind() {
    let kinds = vec![
        kind("X100", 0),
        kind("X200", 1),
        kind("X300", 0),
        kind("X400", 0),
    ];
    let mut shelf = shelf(parts(), kinds).unwrap();
    for (program, starts, of) in [
        ("X100", "SA_EventDataRecorder_01", WITH_AIRBAGS),
        ("X200", "SA_EventDataRecorder_01", FOR_ALL),
        // Another program of the same module, and an item no car can meet.
        ("X300", "SA_RestraintsWhatever_01", FOR_ALL),
        ("X400", "SA_EventDataRecorder_01", FOR_NOBODY),
    ] {
        shelf.insert(&menu(starts, of), program, "MY10").unwrap();
    }

    let source = SourceRecord {
        id: SourceId::new("made-up-crash-record").unwrap(),
        title: "Made-up menus".into(),
        source_type: SourceType::Synthetic,
        origin: "test".into(),
        source_locator: "inline".into(),
        content_fingerprint: None,
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "written for this test".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    };
    let batch = shelf.batch(&source).unwrap();
    let mut store = KnowledgeStore::new();
    store
        .ingest_batch(
            CRASH_RECORD_PARSER_ID,
            CRASH_RECORD_PARSER_VERSION,
            batch.clone(),
        )
        .unwrap();

    let [of_all, first, second] = batch.records.as_slice() else {
        panic!("{} records", batch.records.len())
    };
    assert_eq!(of_all.entity.id, CRASH_RECORD_PARTS_ID);
    let given: CrashRecordParts = serde_json::from_value(parts()).unwrap();
    assert_eq!(stated::<CrashRecordParts>(of_all), given);
    assert_eq!([&first.entity.id, &second.entity.id], ["X100", "X200"]);
    assert_eq!(
        first.applicability.other[YEAR_BREAKPOINT_DIMENSION],
        DimensionConstraint::one_of(["MY10".to_string()]).unwrap()
    );
    let checks = [first, second].map(stated::<CrashRecordCheck>);
    let when = Some("CM_QUAL_AIRBAGS=VAL_FRONT".to_string());
    assert_eq!(checks[0], CrashRecordCheck { when, layout: 0 });
    let when = None;
    assert_eq!(checks[1], CrashRecordCheck { when, layout: 1 });
}

#[test]
fn a_car_with_the_record_whose_places_are_not_known_is_refused() {
    let mut shelf = shelf(parts(), vec![kind("X100", 0)]).unwrap();
    let has_it = menu("SA_EventDataRecorder_01", FOR_ALL);
    assert!(shelf.insert(&has_it, "X100", "MY10").is_ok());
    assert!(shelf.insert(&has_it, "X200", "MY10").is_err());
}

#[test]
fn places_that_cannot_be_are_not_kept() {
    let spoilt = |spoil: &dyn Fn(&mut Value)| {
        let mut one = parts();
        spoil(&mut one);
        shelf(one, vec![kind("X100", 0)]).is_none()
    };
    assert!(!spoilt(&|_| {}));
    assert!(shelf(parts(), vec![kind("X100", 2)]).is_none());
    assert!(spoilt(&|one| one["records"] = json!([0x0A01, 0x0A01])));
    assert!(spoilt(&|one| one["layouts"] = json!([])));
    // Three bytes nearer to the beginning there is no such place.
    assert!(spoilt(&|one| one["layouts"][0]["cycle"]["at"] = json!(2)));
    assert!(spoilt(&|one| one["layouts"][0]["length"] = json!(71)));
    assert!(spoilt(
        &|one| one["layouts"][1]["sideways"]["each"]["count"] = json!(11)
    ));
    assert!(spoilt(&|one| one["layouts"][0]["words"] = json!([])));
    assert!(spoilt(
        &|one| one["layouts"][0]["times"]["idle"] = json!([50])
    ));
    assert!(spoilt(
        &|one| one["layouts"][0]["times"]["lines"][0]["kind"] = json!(61)
    ));
    assert!(spoilt(
        &|one| one["layouts"][0]["belts"][0]["mask"] = json!(0)
    ));
    assert!(spoilt(
        &|one| one["layouts"][0]["state"]["complete"] = json!(0)
    ));
}
