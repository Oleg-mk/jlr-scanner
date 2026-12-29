//! SDD's check of what an automatic gearbox has learned into the library's own
//! form (`ADR-0057`), on menus and numbers made up for the test: none of them
//! is SDD's.

use knowledge::{
    DimensionConstraint, GearboxCheck, GearboxParts, KnowledgeRecord, KnowledgeStore,
    KnowledgeValue, RedistributionStatus, SourceId, SourceRecord, SourceType, YearConstraint,
    GEARBOX_PARTS_ID,
};
use sdd_ingest::{
    GearboxShelf, ModelYearTimeline, GEARBOX_PARSER_ID, GEARBOX_PARSER_VERSION,
    YEAR_BREAKPOINT_DIMENSION,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

/// A menu with these items under a heading that is itself for some cars only.
fn menu(items: &str) -> String {
    format!(
        "<configmenu><menuitem id=\"7\" parentid=\"0\"><qualifier>\
         <qual type=\"CM_QUAL_BODY\" value=\"VAL_SALOON\"/></qualifier></menuitem>{items}</configmenu>"
    )
}

fn item(kind: &str, under: &str, qualifiers: &str) -> String {
    format!(
        "<menuitem id=\"73\" parentid=\"{under}\"><qualifier>{qualifiers}</qualifier><job_list>\
         <job id=\"J_01\" type=\"GA_GUIServices_01\" operation_type=\"0\" target=\"Says.xml\"/>\
         <job id=\"J_05\" type=\"SA_TcmAdaptDispScr_01\" operation_type=\"{kind}\"/>\
         </job_list></menuitem>"
    )
}

fn kind(id: &str) -> Value {
    let range = |min: f64, max: f64| json!({ "min": min, "max": max });
    let reading = |role: &str, identifier: u16| json!({ "role": role, "identifier": identifier, "length": 2, "scale": 1.0, "offset": 0.0 });
    json!({
        "id": id,
        "module": "TCM",
        "clutches": [{ "name": "K", "at": 0 }, { "name": "L", "at": 2 }],
        "time": { "identifier": 0x0A01, "learned": 0x0A02, "unit": "ms", "limits": range(-7.0, 9.0), "scale": range(-20.0, 20.0) },
        "pressure": { "identifier": 0x0A03, "learned": 0x0A04, "unit": "mbar", "scale": range(-50.0, 50.0) },
        "learned_from": 2,
        "readings": [reading("GEAR", 0x0A05), reading("ENGINE_SPEED", 0x0A06), reading("TORQUE", 0x0A07), reading("OIL", 0x0A08)],
        "places": [{ "code": 200, "name": "P" }, { "code": 201 }],
        "oil": range(11.0, 22.0),
        "lessons": [{ "measure": "TIME", "clutch": "L", "way": "HOLD", "gear": 2, "revs": range(1.0, 2.0) }],
    })
}

fn parts(kinds: &[Value]) -> GearboxParts {
    serde_json::from_value(json!({ "kinds": kinds })).unwrap()
}

fn stated<T: DeserializeOwned>(record: &KnowledgeRecord) -> T {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("{} is no text", record.id)
    };
    serde_json::from_str(value).unwrap()
}

#[test]
fn the_menus_say_which_cars_have_the_check_and_for_which_gearbox() {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY10", "MY12"] {
        timeline.observe("X100", marker).unwrap();
    }
    let mut shelf =
        GearboxShelf::new(parts(&[kind("eight"), kind("nine")]), timeline.clone()).unwrap();
    let automatic = "<qual type=\"CM_QUAL_TRANS_TYPE\" value=\"VAL_AUTO\"/>";
    let nobody = "<qual type=\"\" value=\"\"/>";
    let of = |items: &[String]| menu(&items.concat());
    shelf
        .insert(&of(&[item("eight", "7", automatic)]), "X100", "MY10")
        .unwrap();
    // The same check twice, once of every car: the narrower says nothing more.
    let twice = [item("nine", "0", automatic), item("nine", "0", "")];
    shelf.insert(&of(&twice), "X100", "MY12").unwrap();
    // A menu without the check, and one with an item no car can meet.
    shelf.insert(&menu(""), "X200", "MY10").unwrap();
    shelf
        .insert(&of(&[item("nine", "0", nobody)]), "X300", "MY10")
        .unwrap();

    let source = SourceRecord {
        id: SourceId::new("made-up-gearbox").unwrap(),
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
        .ingest_batch(GEARBOX_PARSER_ID, GEARBOX_PARSER_VERSION, batch.clone())
        .unwrap();

    let [kinds, first, second] = batch.records.as_slice() else {
        panic!("{} records", batch.records.len())
    };
    assert_eq!(kinds.entity.id, GEARBOX_PARTS_ID);
    assert_eq!(stated::<GearboxParts>(kinds).kinds.len(), 2);
    let car = |record: &KnowledgeRecord| {
        let of = &record.applicability;
        let marker = of.other[YEAR_BREAKPOINT_DIMENSION].clone();
        (record.entity.id.clone(), marker, of.model_year.clone())
    };
    let of_a_marker = |marker: &str| DimensionConstraint::one_of([marker.to_string()]).unwrap();
    let years =
        |marker: &str| -> YearConstraint { timeline.range_for("X100", marker).unwrap().unwrap() };
    assert_eq!(
        car(first),
        ("X100".into(), of_a_marker("MY10"), years("MY10"))
    );
    assert_eq!(
        car(second),
        ("X100".into(), of_a_marker("MY12"), years("MY12"))
    );
    // Its own condition with that of the heading it hangs under.
    let check: GearboxCheck = stated(first);
    assert_eq!(check.kind, "eight");
    assert_eq!(
        check.when.as_deref(),
        Some("CM_QUAL_BODY=VAL_SALOON&CM_QUAL_TRANS_TYPE=VAL_AUTO")
    );
    let check: GearboxCheck = stated(second);
    assert_eq!((check.kind.as_str(), check.when), ("nine", None));
}

#[test]
fn what_cannot_be_is_not_kept() {
    let mut shelf = GearboxShelf::new(parts(&[kind("eight")]), ModelYearTimeline::new()).unwrap();
    let another = menu(&item("ten", "0", ""));
    assert!(shelf.insert(&another, "X100", "MY10").is_err());

    let spoilt = |spoil: &dyn Fn(&mut Value)| {
        let mut one = kind("eight");
        spoil(&mut one);
        GearboxShelf::new(parts(&[one]), ModelYearTimeline::new()).is_err()
    };
    assert!(spoilt(&|one| one["lessons"][0]["clutch"] = json!("M")));
    assert!(spoilt(&|one| one["lessons"][0]["gear"] = json!(10)));
    assert!(spoilt(&|one| one["time"]["limits"]["max"] = json!(21.0)));
    assert!(spoilt(&|one| one["readings"][3]["role"] = json!("GEAR")));
    assert!(!spoilt(&|_| {}));
    // An application from before the check for wear reads these records whole
    // or not at all: what it has no word for is not put among them.
    assert!(spoilt(&|one| one["time"] = Value::Null));
    assert!(spoilt(&|one| one["lessons"][0]["revs"] = Value::Null));
    assert!(spoilt(&|one| one["lessons"][0]["way"] = json!("BRAKE")));
}
