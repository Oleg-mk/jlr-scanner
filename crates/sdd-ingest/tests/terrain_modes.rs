//! How far a car was driven in each of its modes for rough ground, into the
//! library's own form (`ADR-0068`), on menus and numbers made up for the test:
//! none of them is SDD's.

use knowledge::{
    KnowledgeRecord, KnowledgeStore, KnowledgeValue, RedistributionStatus, SourceId, SourceRecord,
    SourceType, TerrainMode, TerrainModesCheck, TerrainModesParts, TERRAIN_MODES_PARTS_ID,
};
use sdd_ingest::{
    ModelYearTimeline, TerrainModesShelf, TERRAIN_MODES_PARSER_ID, TERRAIN_MODES_PARSER_VERSION,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

/// An item that reads the numbers, and then has them erased.
fn menu(program: &str, qualifiers: &str) -> String {
    format!(
        "<configmenu><menuitem id=\"80\" parentid=\"0\"><qualifier>{qualifiers}</qualifier>\
         <job_list><job id=\"J_60\" type=\"{program}\"/>\
         <job id=\"J_70\" type=\"GA_MDXServices_01\" target=\"ERASE\"/></job_list>\
         </menuitem></configmenu>"
    )
}

fn parts() -> Value {
    json!({
        "modules": ["GROUND", "BOX"],
        "modes": [
            { "mode": "STANDARD", "time": 0x0A01, "distance": 0x0A11 },
            { "mode": "SAND", "time": 0x0A02, "distance": 0x0A12 },
            { "mode": "ROCK_CRAWL", "time": 0x0A03, "distance": 0x0A13 },
        ],
        "time_length": 4,
        "distance_length": 3,
        "seconds": [0.1, 1.0],
    })
}

fn shelf_of(parts: Value) -> Result<TerrainModesShelf, String> {
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("X100", "MY10").unwrap();
    let parts: TerrainModesParts = serde_json::from_value(parts).unwrap();
    let excepted = json!([{ "program": "X200", "without": ["ROCK_CRAWL"] }]);
    TerrainModesShelf::new(parts, serde_json::from_value(excepted).unwrap(), timeline)
        .map_err(|error| error.to_string())
}

fn stated<T: DeserializeOwned>(record: &KnowledgeRecord) -> T {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("{} is no text", record.id)
    };
    serde_json::from_str(value).unwrap()
}

#[test]
fn the_menus_say_which_cars_are_asked_and_the_program_which_have_fewer_modes() {
    let mut shelf = shelf_of(parts()).unwrap();
    let of_all_wheels = "<qual type=\"CM_QUAL_X\" value=\"VAL_Y\"/>";
    for (program, its, qualifiers) in [
        ("X100", "SA_TerrainOptimisation_01", ""),
        ("X200", "SA_TerrainOptimisation_02", of_all_wheels),
        ("X300", "SA_Another_01", ""),
    ] {
        shelf
            .insert(&menu(its, qualifiers), program, "MY10")
            .unwrap();
    }

    let source = SourceRecord {
        id: SourceId::new("made-up-terrain-modes").unwrap(),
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
        .ingest_batch(
            TERRAIN_MODES_PARSER_ID,
            TERRAIN_MODES_PARSER_VERSION,
            batch.clone(),
        )
        .unwrap();

    let [of_all, cars @ ..] = batch.records.as_slice() else {
        panic!("no records")
    };
    assert_eq!(of_all.entity.id, TERRAIN_MODES_PARTS_ID);
    let given: TerrainModesParts = serde_json::from_value(parts()).unwrap();
    assert_eq!(stated::<TerrainModesParts>(of_all), given);
    let said: Vec<(&str, TerrainModesCheck)> = cars
        .iter()
        .map(|record| (record.entity.id.as_str(), stated(record)))
        .collect();
    let of_four_wheels = TerrainModesCheck {
        when: Some("CM_QUAL_X=VAL_Y".into()),
        without: vec![TerrainMode::RockCrawl],
    };
    assert_eq!(
        said,
        [
            ("X100", TerrainModesCheck::default()),
            ("X200", of_four_wheels)
        ]
    );
}

#[test]
fn numbers_that_cannot_be_are_not_kept() {
    assert!(shelf_of(parts()).is_ok());
    for (place, instead) in [
        ("/modules", json!([])),
        ("/modules/1", json!("")),
        ("/time_length", json!(0)),
        ("/distance_length", json!(5)),
        ("/seconds", json!([])),
        ("/seconds/1", json!(0.0)),
        // A mode twice, one number for two things, and no road.
        ("/modes/2/mode", json!("SAND")),
        ("/modes/2/time", json!(0x0A12)),
        ("/modes/0/mode", json!("MUD_RUTS")),
    ] {
        let mut wrong = parts();
        *wrong.pointer_mut(place).unwrap() = instead;
        assert!(shelf_of(wrong).is_err(), "{place}");
    }
}
