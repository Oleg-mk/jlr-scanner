//! SDD's check of the mixture into the library's own form (`ADR-0058`), on
//! menus and numbers made up for the test: none of them is SDD's.

use knowledge::{
    FuelTrimCheck, FuelTrimParts, KnowledgeRecord, KnowledgeStore, KnowledgeValue,
    RedistributionStatus, SourceId, SourceRecord, SourceType, FUEL_TRIM_PARTS_ID,
};
use sdd_ingest::{
    FuelTrimMemory, FuelTrimShelf, ModelYearTimeline, FUEL_TRIM_PARSER_ID,
    FUEL_TRIM_PARSER_VERSION, YEAR_BREAKPOINT_DIMENSION,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

const ONE_ROW: &str = "SA_FuelAdaptSingleBank_01";
const TWO_ROWS: &str = "SA_FuelAdaptTwoBank_01";
const MEMORY: &str = "SA_FuelAdaptionLinker_01";

fn menu(items: &[(&str, &str)]) -> String {
    let item = |(program, qualifiers): &(&str, &str)| {
        format!(
            "<menuitem id=\"73\" parentid=\"0\"><qualifier>{qualifiers}</qualifier><job_list>\
             <job id=\"J_01\" type=\"GA_GUIServices_01\"/><job id=\"J_05\" type=\"{program}\"/>\
             </job_list></menuitem>"
        )
    };
    let items: String = items.iter().map(item).collect();
    format!("<configmenu>{items}</configmenu>")
}

fn engine(name: &str) -> String {
    format!("<qual type=\"CM_ENGINE_TYPE\" value=\"{name}\"/>")
}

fn kind(id: &str, told: Value) -> Value {
    let reading = |role: &str, identifier: u16| json!({ "role": role, "identifier": identifier, "length": 1, "scale": 1.0, "offset": 0.0 });
    json!({
        "id": id,
        "module": "PCM",
        "apart": { "usual": 2.0, "repair": 4.0 },
        "readings": [reading("ENGINE_SPEED", 0x0A01), reading("COOLANT", 0x0A02), reading("FUEL_LEVEL", 0x0A03), reading("LOOP", 0x0A04)],
        "told": told,
    })
}

fn running(rows: usize) -> Value {
    let row = json!({ "now": 0x0A05, "learned": 0x0A06 });
    let range = json!({ "min": -7.0, "max": 6.0 });
    json!({ "RUNNING": {
        "rows": vec![row; rows], "scale": 0.5, "offset": -64.0, "now": range, "learned": range,
        "in_hand": 2, "fault": 8, "coolant_from": 70.0, "fuel_above": 4.0,
    } })
}

/// A memory of two loads and three speeds, all in one answer.
fn kept() -> Value {
    let grid = |at: u16| json!({ "identifiers": [0x0A07], "at": at, "by_load": 12, "by_speed": 4 });
    let map = json!({
        "loads": 2, "speeds": 3, "revs": { "KNOWN": [900.0, 2100.0] }, "code": "FLOAT", "nought": 1.0,
        "rows": [grid(0), grid(24)], "limit": { "usual": 5.0, "repair": 9.0 },
        "learned": { "code": "BYTE", "rows": [grid(48), grid(54)], "shown_from": 10.0, "sure_from": 20.0 },
    });
    json!({ "KEPT": { "before": map, "after": [map] } })
}

fn causes() -> Vec<Value> {
    let said = json!({ "eng": "A leak", "rus": "Утечка", "ukr": "Витік" });
    let mut lists = Vec::new();
    for side in ["LEAN", "RICH"] {
        for place in ["IDLE", "LOAD", "EVERYWHERE"] {
            lists.push(json!({ "side": side, "place": place, "signs": ["leak"], "said": [said] }));
        }
    }
    lists
}

fn parts() -> Value {
    let kinds = [
        kind("ONE_ROW", running(1)),
        kind("TWO_ROWS", running(2)),
        kind("EARLY", kept()),
        kind("LATE", kept()),
    ];
    json!({ "kinds": kinds, "causes": causes() })
}

fn memory(marker: &str, engines: &[&str], kind: &str) -> FuelTrimMemory {
    FuelTrimMemory {
        program: "X100".into(),
        marker: marker.into(),
        engines: engines.iter().map(|one| one.to_string()).collect(),
        kind: kind.into(),
    }
}

fn shelf(memories: Vec<FuelTrimMemory>) -> FuelTrimShelf {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY08", "MY10", "MY12"] {
        timeline.observe("X100", marker).unwrap();
    }
    let parts: FuelTrimParts = serde_json::from_value(parts()).unwrap();
    FuelTrimShelf::new(parts, memories, timeline).unwrap()
}

fn stated<T: DeserializeOwned>(record: &KnowledgeRecord) -> T {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("{} is no text", record.id)
    };
    serde_json::from_str(value).unwrap()
}

#[test]
fn the_menus_say_which_engines_have_the_check_and_what_they_tell() {
    let small = "CM_ENGINE_SUB_TYPE=4L";
    let large = "CM_ENGINE_SUB_TYPE=5L";
    let mut shelf = shelf(vec![
        memory("MY08", &[], "EARLY"),
        memory("MY10", &["CM_ENGINE_TYPE=V6NA", small], "EARLY"),
        memory("MY10", &[large], "LATE"),
    ]);
    let not_a_diesel = "<qual type=\"CM_ENGINE_TYPE\" value=\"V6DIESEL\" operator=\"NOT\"/>";
    let of = |items: &[(&str, &str)]| menu(items);
    shelf.insert(&of(&[(MEMORY, "")]), "X100", "MY08").unwrap();
    let petrol = [(MEMORY, not_a_diesel)];
    shelf.insert(&of(&petrol), "X100", "MY10").unwrap();
    // Two engines of one model-year, each with a check of its own.
    let (four, six) = (engine("GTDI"), engine("V6SC"));
    let newer = [(ONE_ROW, four.as_str()), (TWO_ROWS, six.as_str())];
    shelf.insert(&of(&newer), "X100", "MY12").unwrap();
    shelf.insert(&of(&[]), "X200", "MY10").unwrap();

    let source = SourceRecord {
        id: SourceId::new("made-up-mixture").unwrap(),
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
    KnowledgeStore::new()
        .ingest_batch(FUEL_TRIM_PARSER_ID, FUEL_TRIM_PARSER_VERSION, batch.clone())
        .unwrap();

    let [kinds, cars @ ..] = batch.records.as_slice() else {
        panic!("no records")
    };
    assert_eq!(kinds.entity.id, FUEL_TRIM_PARTS_ID);
    assert_eq!(stated::<FuelTrimParts>(kinds).kinds.len(), 4);
    let told: Vec<String> = cars
        .iter()
        .map(|record| {
            let marker = &record.applicability.other[YEAR_BREAKPOINT_DIMENSION];
            let marker = serde_json::to_value(marker).unwrap()["values"][0].clone();
            let FuelTrimCheck { kind, when } = stated(record);
            let marker = marker.as_str().unwrap().to_string();
            format!("{marker} {kind} {}", when.as_deref().unwrap_or("all"))
        })
        .collect();
    // That it is no diesel follows from the engine being named, and not from
    // its capacity.
    let of_the_small = "CM_ENGINE_SUB_TYPE=4L&CM_ENGINE_TYPE!=V6DIESEL";
    let of_the_large = "CM_ENGINE_SUB_TYPE=5L&CM_ENGINE_TYPE!=V6DIESEL";
    assert_eq!(
        told,
        [
            "MY08 EARLY all".to_string(),
            format!("MY10 EARLY CM_ENGINE_TYPE=V6NA|{of_the_small}"),
            format!("MY10 LATE {of_the_large}"),
            "MY12 ONE_ROW CM_ENGINE_TYPE=GTDI".into(),
            "MY12 TWO_ROWS CM_ENGINE_TYPE=V6SC".into(),
        ]
    );
}

#[test]
fn what_cannot_be_is_not_kept() {
    // A memory nobody has said the kind of.
    let nobody = shelf(Vec::new()).insert(&menu(&[(MEMORY, "")]), "X100", "MY08");
    assert!(nobody.is_err());

    let spoilt = |spoil: &dyn Fn(&mut Value)| {
        let mut its = parts();
        spoil(&mut its);
        let parts: FuelTrimParts = serde_json::from_value(its).unwrap();
        FuelTrimShelf::new(parts, Vec::new(), ModelYearTimeline::new()).is_err()
    };
    let before = |its: &mut Value, name: &str, to: Value| {
        its["kinds"][2]["told"]["KEPT"]["before"][name] = to;
    };
    assert!(!spoilt(&|_| {}));
    assert!(spoilt(&|its| before(its, "loads", json!(0))));
    assert!(spoilt(&|its| before(
        its,
        "revs",
        json!({ "KNOWN": [900.0] })
    )));
    assert!(spoilt(&|its| before(its, "learned", {
        json!({ "code": "BYTE", "rows": [], "shown_from": 10.0, "sure_from": 20.0 })
    })));
    assert!(spoilt(
        &|its| its["kinds"][1]["readings"][3]["role"] = json!("COOLANT")
    ));
    assert!(spoilt(&|its| its["kinds"][0]["id"] = json!("ANOTHER")));
    assert!(spoilt(&|its| its["causes"][4]["said"] = json!([])));
}
