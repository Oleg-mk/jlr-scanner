//! SDD's check of the timing chain into the library's own form (`ADR-0067`),
//! on menus, software and places made up for the test: none of them is SDD's.

use knowledge::{
    KnowledgeRecord, KnowledgeStore, KnowledgeValue, RedistributionStatus, SourceId, SourceRecord,
    SourceType, TimingChainCheck, TimingChainParts, TIMING_CHAIN_PARTS_ID,
};
use sdd_ingest::{
    ModelYearTimeline, TimingChainShelf, TIMING_CHAIN_PARSER_ID, TIMING_CHAIN_PARSER_VERSION,
    YEAR_BREAKPOINT_DIMENSION,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

const DIESEL: &str = "<qual type=\"type\" value=\"I4DIESEL\"/>";

fn menu(program: &str) -> String {
    format!(
        "<configmenu><menuitem id=\"74\" parentid=\"0\"><qualifier>{DIESEL}</qualifier><job_list>\
         <job id=\"J_60\" type=\"{program}\"/></job_list></menuitem></configmenu>"
    )
}

/// A software of the table, by what it is asked for and where its angles are.
fn software(identifier: &str, name: &str, [shift, average]: [&str; 2]) -> String {
    format!(
        "<did id=\"{identifier}\" ecu_value=\"{name}\"><EPMCAS_phiCasOfs>{shift}</EPMCAS_phiCasOfs>\
         <EPMCAS_phiDiffAvrg>{average}</EPMCAS_phiDiffAvrg>\
         <EPMCAS_phiCasOfsAvg>0x00000000</EPMCAS_phiCasOfsAvg></did>"
    )
}

fn table(rows: &[String]) -> String {
    format!(
        "<chain_wear_data><did_chain_wear_map>{}</did_chain_wear_map></chain_wear_data>",
        rows.concat()
    )
}

const ONE: [&str; 2] = ["0xA0000010", "0xA0000020"];
const OTHER: [&str; 2] = ["0xA0000030", "0xA0000040"];

/// What is written by hand: no software in it, and no places.
fn parts() -> Value {
    let reading = |identifier: u16| json!({ "identifier": identifier, "length": 1, "scale": 1.0, "offset": -40.0 });
    json!({
        "module": "PCM",
        "speed": reading(0x0A01),
        "coolant": reading(0x0A02),
        "warm_from": 55.0,
        "software": [{ "identifier": 0xF1AA }, { "identifier": 0xF1BB }],
        "length": 2,
        "scale": 0.5,
        "stretch": { "good": { "min": -2.0, "max": 5.0 }, "possible": { "min": -20.0, "max": 20.0 } },
        "shift": { "good": { "min": -4.0, "max": 8.0 }, "possible": { "min": -15.0, "max": 15.0 } },
        "average": { "min": -3.0, "max": 3.0 },
    })
}

fn shelf_of(parts: Value, rows: &[String]) -> Result<TimingChainShelf, String> {
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("X100", "MY16").unwrap();
    let parts: TimingChainParts = serde_json::from_value(parts).unwrap();
    TimingChainShelf::new(parts, &table(rows), timeline).map_err(|error| error.to_string())
}

fn stated<T: DeserializeOwned>(record: &KnowledgeRecord) -> T {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("{} is no text", record.id)
    };
    serde_json::from_str(value).unwrap()
}

#[test]
fn the_menus_say_which_cars_have_it_and_the_table_where_the_angles_are() {
    let rows = [
        software("0xF1AA", "AB12-AAA", ONE),
        software("0xF1AA", "AB12-AAB", OTHER),
        software("0xF1BB", "AB12-BAA", ONE),
    ];
    let mut shelf = shelf_of(parts(), &rows).unwrap();
    let its = menu("SA_ChainWearDetection_01");
    shelf.insert(&its, "X100", "MY16").unwrap();
    shelf
        .insert(&menu("SA_Another_01"), "X200", "MY16")
        .unwrap();

    let source = SourceRecord {
        id: SourceId::new("made-up-timing-chain").unwrap(),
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
            TIMING_CHAIN_PARSER_ID,
            TIMING_CHAIN_PARSER_VERSION,
            batch.clone(),
        )
        .unwrap();

    let [its, car] = &batch.records[..] else {
        panic!("{:?}", batch.records)
    };
    assert_eq!(its.entity.id, TIMING_CHAIN_PARTS_ID);
    let its: TimingChainParts = stated(its);
    // Two sets of places for three software.
    assert_eq!(its.places.len(), 2);
    let line = |by: usize, name: &str| {
        let line = its.software[by].line_of(name)?;
        Some(&its.places[usize::from(line)])
    };
    let of_one = line(0, "AB12-AAA").unwrap();
    assert_eq!([&of_one.shift, &of_one.average], ONE);
    assert_eq!(line(0, "AB12-AAB").unwrap().shift, OTHER[0]);
    assert_eq!(line(1, "AB12-BAA"), Some(of_one));
    // It is known by the identifier the table has it under, and by no other.
    assert_eq!(line(0, "AB12-BAA"), None);

    let year = format!("{:?}", car.applicability.other[YEAR_BREAKPOINT_DIMENSION]);
    assert!(year.contains("MY16"), "{year}");
    let car: TimingChainCheck = stated(car);
    assert_eq!(car.when.as_deref(), Some("CM_ENGINE_TYPE=I4DIESEL"));
}

#[test]
fn what_does_not_go_together_is_not_kept() {
    let good = || vec![software("0xF1AA", "AB12-AAA", ONE)];
    assert!(shelf_of(parts(), &good()).is_ok());
    let wrong_rows = [
        // A place that is none, one that is missing, a software of no name,
        // one asked for by what nobody asks, one with two sets, and no table.
        vec![software("0xF1AA", "AB12-AAA", ["0xA000", ONE[1]])],
        vec!["<did id=\"0xF1AA\" ecu_value=\"AB12-AAA\"/>".to_string()],
        vec![software("0xF1AA", "", ONE)],
        vec![software("0xF1CC", "AB12-AAA", ONE)],
        [good(), vec![software("0xF1AA", "AB12-AAA", OTHER)]].concat(),
        vec![],
    ];
    for rows in wrong_rows {
        assert!(shelf_of(parts(), &rows).is_err(), "{rows:?}");
    }
    let turned = json!({ "min": 5.0, "max": -2.0 });
    for (place, instead) in [
        ("/module", json!("")),
        ("/scale", json!(0.0)),
        ("/length", json!(0)),
        ("/coolant/length", json!(9)),
        ("/warm_from", json!(0.0)),
        ("/average", turned.clone()),
        ("/stretch/good", turned),
        // What is good is not possible.
        ("/shift/possible", json!({ "min": -1.0, "max": 1.0 })),
    ] {
        let mut wrong = parts();
        *wrong.pointer_mut(place).unwrap() = instead;
        assert!(shelf_of(wrong, &good()).is_err(), "{place}");
    }
}
