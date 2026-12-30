//! SDD's check of whether every gear engages and holds into the library's own
//! form (`ADR-0057`), on menus and numbers made up for the test: none of them
//! is SDD's.

use knowledge::{
    DimensionConstraint, GearsCheck, GearsParts, KnowledgeRecord, KnowledgeStore, KnowledgeValue,
    RedistributionStatus, SourceId, SourceRecord, SourceType, GEARS_PARTS_ID,
};
use sdd_ingest::{
    GearsShelf, ModelYearTimeline, GEARS_PARSER_ID, GEARS_PARSER_VERSION, YEAR_BREAKPOINT_DIMENSION,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

fn menu(program: &str, qualifiers: &str) -> String {
    format!(
        "<configmenu><menuitem id=\"74\" parentid=\"0\"><qualifier>{qualifiers}</qualifier><job_list>\
         <job id=\"J_01\" type=\"{program}\" operation_type=\"\"/></job_list></menuitem></configmenu>"
    )
}

fn parts() -> Value {
    let reading = |role: &str, identifier: u16| json!({ "role": role, "identifier": identifier, "length": 1, "scale": 1.0, "offset": 0.0 });
    json!({
        "module": "TCM",
        "asked": 0x0A01,
        "engaged": 0x0A02,
        "readings": [reading("ENGINE_SPEED", 0x0A03), reading("OIL", 0x0A04)],
        "mode": { "module": "LEVER", "identifier": 0x0A05, "is": 3 },
        "places": [
            { "name": "P", "asked": 90, "engaged": 91 },
            { "name": "1", "asked": 1, "engaged": 1, "on_the_road": true },
        ],
        "held": 4,
        "oil": { "min": 11.0, "max": 22.0 },
        "revs": { "min": 1.0, "max": 2.0 },
    })
}

fn stated<T: DeserializeOwned>(record: &KnowledgeRecord) -> T {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("{} is no text", record.id)
    };
    serde_json::from_str(value).unwrap()
}

#[test]
fn the_menus_say_which_cars_have_the_check_of_the_gears() {
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("X100", "MY10").unwrap();
    let parts: GearsParts = serde_json::from_value(parts()).unwrap();
    let mut shelf = GearsShelf::new(parts.clone(), timeline).unwrap();
    let automatic = "<qual type=\"CM_QUAL_TRANS_TYPE\" value=\"VAL_AUTO\"/>";
    let nobody = "<qual type=\"\" value=\"\"/>";
    for (program, starts, of) in [
        ("X100", "SA_TCMFuncVal_01", automatic),
        // Another check of the same module, and one no car can meet.
        ("X200", "SA_TcmAdaptDispScr_01", automatic),
        ("X300", "SA_TCMFuncVal_01", nobody),
    ] {
        shelf.insert(&menu(starts, of), program, "MY10").unwrap();
    }

    let source = SourceRecord {
        id: SourceId::new("made-up-gears").unwrap(),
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
        .ingest_batch(GEARS_PARSER_ID, GEARS_PARSER_VERSION, batch.clone())
        .unwrap();

    let [of_all, car] = batch.records.as_slice() else {
        panic!("{} records", batch.records.len())
    };
    assert_eq!(of_all.entity.id, GEARS_PARTS_ID);
    assert_eq!(stated::<GearsParts>(of_all), parts);
    assert_eq!(car.entity.id, "X100");
    assert_eq!(
        car.applicability.other[YEAR_BREAKPOINT_DIMENSION],
        DimensionConstraint::one_of(["MY10".to_string()]).unwrap()
    );
    let when = Some("CM_QUAL_TRANS_TYPE=VAL_AUTO".to_string());
    assert_eq!(stated::<GearsCheck>(car), GearsCheck { when });
}

#[test]
fn a_check_of_the_gears_that_cannot_be_is_not_kept() {
    let spoilt = |spoil: &dyn Fn(&mut Value)| {
        let mut one = parts();
        spoil(&mut one);
        let one = serde_json::from_value(one).unwrap();
        GearsShelf::new(one, ModelYearTimeline::new()).is_err()
    };
    assert!(!spoilt(&|_| {}));
    assert!(spoilt(&|one| one["held"] = json!(0)));
    assert!(spoilt(&|one| one["places"] = json!([])));
    assert!(spoilt(&|one| one["places"][1]["engaged"] = json!(91)));
    assert!(spoilt(
        &|one| one["readings"][1]["role"] = json!("ENGINE_SPEED")
    ));
    assert!(spoilt(&|one| one["revs"]["max"] = json!(1.0)));
}
