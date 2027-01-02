//! What set the alarm off into the library's own form (`ADR-0065`), on menus
//! and places made up for the test: none of them is SDD's.

use knowledge::{
    AlarmMemoryCheck, AlarmMemoryParts, KnowledgeRecord, KnowledgeStore, KnowledgeValue,
    RedistributionStatus, SourceId, SourceRecord, SourceType, ALARM_MEMORY_PARTS_ID,
};
use sdd_ingest::{
    AlarmMemoryAsked, AlarmMemoryShelf, ModelYearTimeline, ALARM_MEMORY_PARSER_ID,
    ALARM_MEMORY_PARSER_VERSION,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

const FOR_ALL: &str = "";
const FOR_NOBODY: &str = "<qual type=\"\" value=\"\"/>";

fn of_year(year: &str) -> String {
    format!("<qual type=\"CM_QUAL_X_YEAR\" value=\"{year}\"/>")
}

/// An item that asks for the memory, and then has it erased.
fn item(target: &str, qualifiers: &str) -> String {
    format!(
        "<menuitem id=\"80\" parentid=\"0\"><qualifier>{qualifiers}</qualifier><job_list>\
         <job id=\"J_10\" target=\"Whatever.xml\" type=\"GA_GUIServices_01\"/>\
         <job id=\"J_40\" target=\"{target}_READ\" type=\"GA_MDXServices_01\"/>\
         <job id=\"J_85\" target=\"{target}_WRITE\" type=\"GA_MDXServices_01\"/>\
         </job_list></menuitem>"
    )
}

fn menu(items: &[String]) -> String {
    format!("<configmenu>{}</configmenu>", items.concat())
}

/// One way with the day, another without it.
fn parts() -> Value {
    json!({
        "ways": [
            {
                "module": "BODY", "identifier": 0xC0AA, "count": 3, "every": 7, "cause": 0,
                "day": [1, 2, 3], "time": [4, 5, 6],
                "causes": { "1": "DRIVER_DOOR", "6": "BONNET" },
            },
            {
                "module": "BOX", "identifier": 0xC0BB, "count": 3, "every": 5, "cause": 0,
                "time": [1, 2, 3], "whole_day": 128,
                "causes": { "11": "CABIN" },
            },
        ],
        "complaints": ["7"],
        "switches": [{ "cause": "BONNET", "names": ["A bonnet"] }],
    })
}

fn asked() -> Vec<AlarmMemoryAsked> {
    [("BODY_READ", 0), ("BOX_READ", 1)]
        .map(|(target, way)| AlarmMemoryAsked {
            target: target.into(),
            way,
        })
        .into()
}

fn shelf(parts: Value, asked: Vec<AlarmMemoryAsked>) -> Option<AlarmMemoryShelf> {
    let parts = serde_json::from_value(parts).unwrap();
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("X100", "MY10").unwrap();
    AlarmMemoryShelf::new(parts, asked, timeline).ok()
}

fn stated<T: DeserializeOwned>(record: &KnowledgeRecord) -> T {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("{} is no text", record.id)
    };
    serde_json::from_str(value).unwrap()
}

#[test]
fn the_menus_say_which_cars_are_asked_and_in_which_way() {
    let mut shelf = shelf(parts(), asked()).unwrap();
    for (program, items) in [
        ("X100", vec![item("BODY", FOR_ALL)]),
        // One menu for cars of four years, and two ways to ask them.
        (
            "X200",
            vec![
                item("BODY", &of_year("VAL_201000")),
                item("BODY", &of_year("VAL_201100")),
                item("BOX", &of_year("VAL_201200")),
                item("BOX", &of_year("VAL_201300")),
            ],
        ),
        // Another request of the same kind, and an item no car can meet.
        ("X300", vec![item("SEATS", FOR_ALL)]),
        ("X400", vec![item("BODY", FOR_NOBODY)]),
    ] {
        shelf.insert(&menu(&items), program, "MY10").unwrap();
    }

    let source = SourceRecord {
        id: SourceId::new("made-up-alarm-memory").unwrap(),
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
            ALARM_MEMORY_PARSER_ID,
            ALARM_MEMORY_PARSER_VERSION,
            batch.clone(),
        )
        .unwrap();

    let [of_all, cars @ ..] = batch.records.as_slice() else {
        panic!("no records")
    };
    assert_eq!(of_all.entity.id, ALARM_MEMORY_PARTS_ID);
    let given: AlarmMemoryParts = serde_json::from_value(parts()).unwrap();
    assert_eq!(stated::<AlarmMemoryParts>(of_all), given);
    let said: Vec<(&str, AlarmMemoryCheck)> = cars
        .iter()
        .map(|record| (record.entity.id.as_str(), stated(record)))
        .collect();
    let check = |when: Option<&str>, way| AlarmMemoryCheck {
        when: when.map(Into::into),
        way,
    };
    assert_eq!(
        said,
        [
            ("X100", check(None, 0)),
            (
                "X200",
                check(
                    Some("CM_QUAL_X_YEAR=VAL_201000|CM_QUAL_X_YEAR=VAL_201100"),
                    0
                )
            ),
            (
                "X200",
                check(
                    Some("CM_QUAL_X_YEAR=VAL_201200|CM_QUAL_X_YEAR=VAL_201300"),
                    1
                )
            ),
        ]
    );
}

#[test]
fn places_that_cannot_be_are_not_kept() {
    let spoilt = |spoil: &dyn Fn(&mut Value)| {
        let mut one = parts();
        spoil(&mut one);
        shelf(one, asked()).is_none()
    };
    assert!(!spoilt(&|_| {}));
    assert!(spoilt(&|one| one["ways"] = json!([])));
    assert!(spoilt(&|one| one["ways"][0]["every"] = json!(6)));
    assert!(spoilt(&|one| one["ways"][0]["time"] = json!([3, 5, 6])));
    assert!(spoilt(&|one| one["ways"][0]["count"] = json!(0)));
    assert!(spoilt(&|one| one["ways"][1]["whole_day"] = json!(0)));
    assert!(spoilt(
        &|one| one["ways"][0]["causes"]["0"] = json!("BONNET")
    ));
    assert!(spoilt(&|one| one["ways"][1]["causes"] = json!({})));
    assert!(spoilt(&|one| one["switches"][0]["names"] = json!([])));
}
