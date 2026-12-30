//! SDD's two checks of the exhaust fluid into the library's own form
//! (`ADR-0059`), on menus, a table and numbers made up for the test: none of
//! them is SDD's.

use knowledge::{
    AdBlueCheck, AdBlueExcept, AdBlueParts, KnowledgeRecord, KnowledgeStore, KnowledgeValue,
    RedistributionStatus, SourceId, SourceRecord, SourceType, ADBLUE_PARTS_ID,
};
use sdd_ingest::{
    AdBlueExcepted, AdBlueShelf, ModelYearTimeline, ADBLUE_PARSER_ID, ADBLUE_PARSER_VERSION,
    YEAR_BREAKPOINT_DIMENSION,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

const LEVEL: &str = "SA_DEFLevelCheck_01";
const DRIVE: &str = "SA_SCRMonitor_01";
const ENGINE: &str = "<qual type=\"type\" value=\"V6DIESEL\"/>";
const CLEAN: &str = "<qual type=\"CM_QUAL_EMISSIONS\" value=\"VAL_CLEAN\"/>";
const ABROAD: &str = "<qual type=\"CM_QUAL_FED\" value=\"VAL_FED\"/>";

fn menu(items: &[(&str, &[&str])]) -> String {
    let items = items.iter().map(|(program, qualifiers)| {
        format!(
            "<menuitem id=\"74\" parentid=\"0\"><qualifier>{}</qualifier><job_list>\
             <job id=\"J_01\" type=\"{program}\"/></job_list></menuitem>",
            qualifiers.concat()
        )
    });
    format!("<configmenu>{}</configmenu>", items.collect::<String>())
}

/// A car of the table: its conditions, what its tank holds, and the heights.
fn car(marker: &str, qualifiers: &[&str], full: &str, heights: &[(&str, &str)]) -> String {
    let heights = heights
        .iter()
        .map(|(mm, ml)| format!("<meas mm=\"{mm}\" capacity=\"{ml}\"/>"));
    format!(
        "<Vehicle model=\"X100\" year=\"{marker}\">{}<MAX>{full}</MAX>{}</Vehicle>",
        qualifiers.concat(),
        heights.collect::<String>()
    )
}

const HEIGHTS: [(&str, &str); 3] = [("0", "0"), ("10.50", "500"), ("90.00", "9500")];

fn parts() -> Value {
    let reading = |identifier: u16, at: u8| json!({ "identifier": identifier, "at": at, "length": 2, "scale": 0.5, "offset": 0.0 });
    let flag = |at: u8| json!({ "identifier": 0x0A03, "at": at, "is": [1] });
    json!({
        "module": "PCM",
        "level": reading(0x0A01, 0),
        "fluid": reading(0x0A02, 0),
        "settles_s": 20,
        "short_by": 0.4,
        "over_by": 0.2,
        "drive": {
            "catalyst": reading(0x0A03, 4), "ammonia": reading(0x0A03, 6),
            "pressure": flag(0), "sensors": flag(1), "ordinary": flag(2), "storing": flag(3),
            "wanted": { "min": 210.0, "max": 290.0 }, "warm_from": 140.0,
            "stored": [{ "to": 250.0, "min": 2.0, "max": 4.0 }, { "to": 300.0, "min": 1.0, "max": 3.0 }],
            "minutes": 6,
        },
        "codes": [{ "code": "P2BAF", "says": "WARNING" }, { "code": "P203F", "says": "LOW" }],
    })
}

fn shelf_of(parts: Value, table: &str) -> Result<AdBlueShelf, String> {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY14", "MY16"] {
        timeline.observe("X100", marker).unwrap();
    }
    let parts: AdBlueParts = serde_json::from_value(parts).unwrap();
    let excepted = AdBlueExcepted {
        program: "X100".into(),
        marker: "MY14".into(),
        except: AdBlueExcept {
            identifier: 0xF111,
            begins: "ABC".into(),
        },
    };
    AdBlueShelf::new(parts, table, vec![excepted], timeline).map_err(|error| error.to_string())
}

fn table(cars: &[String]) -> String {
    format!("<DEFLevel>{}</DEFLevel>", cars.concat())
}

fn stated<T: DeserializeOwned>(record: &KnowledgeRecord) -> T {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("{} is no text", record.id)
    };
    serde_json::from_str(value).unwrap()
}

#[test]
fn the_menus_say_which_cars_have_which_check_and_the_table_what_their_tanks_hold() {
    let small = [("0", "0"), ("10.50", "500"), ("60.00", "6000")];
    let manual = "<qual type=\"CM_QUAL_TRANS_TYPE\" value=\"VAL_MANUAL\"/>";
    let at_home = "<qual type=\"CM_QUAL_FED\" value=\"VAL_N_FED\"/>";
    let table = table(&[
        car("MY14", &[ENGINE], "9000", &HEIGHTS),
        car("MY16", &[ENGINE, ABROAD], "9000", &HEIGHTS),
        car("MY16", &[ENGINE, manual], "6000", &small),
        car("MY16", &[ENGINE, at_home], "9000", &HEIGHTS),
    ]);
    let mut shelf = shelf_of(parts(), &table).unwrap();
    let both = [
        (LEVEL, &[ENGINE, CLEAN][..]),
        (LEVEL, &[ENGINE, ABROAD]),
        (DRIVE, &[ENGINE, CLEAN]),
    ];
    shelf.insert(&menu(&both), "X100", "MY16").unwrap();
    let level = [(LEVEL, &[ENGINE][..])];
    shelf.insert(&menu(&level), "X100", "MY14").unwrap();
    // A menu of a year with neither.
    shelf
        .insert(&menu(&[("SA_Another_01", &[])]), "X100", "MY10")
        .unwrap();

    let source = SourceRecord {
        id: SourceId::new("made-up-adblue").unwrap(),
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
        .ingest_batch(ADBLUE_PARSER_ID, ADBLUE_PARSER_VERSION, batch.clone())
        .unwrap();

    let [its, older, newer] = &batch.records[..] else {
        panic!("{:?}", batch.records)
    };
    assert_eq!(its.entity.id, ADBLUE_PARTS_ID);
    assert_eq!(
        serde_json::to_value(stated::<AdBlueParts>(its)).unwrap(),
        parts()
    );
    let markers = [older, newer]
        .map(|one| format!("{:?}", one.applicability.other[YEAR_BREAKPOINT_DIMENSION]));
    assert!(markers[0].contains("MY14") && markers[1].contains("MY16"));

    let older: AdBlueCheck = stated(older);
    assert_eq!(older.when.as_deref(), Some("CM_ENGINE_TYPE=V6DIESEL"));
    assert_eq!((older.drive, older.tanks.len()), (None, 1));
    assert_eq!(older.except.unwrap().begins, "ABC");
    let newer: AdBlueCheck = stated(newer);
    let engine = "CM_ENGINE_TYPE=V6DIESEL";
    let ways = [
        format!("{engine}&CM_QUAL_EMISSIONS=VAL_CLEAN"),
        format!("{engine}&CM_QUAL_FED=VAL_FED"),
    ];
    assert_eq!(newer.when, Some(ways.join("|")));
    assert_eq!(newer.drive.unwrap().when.as_ref(), Some(&ways[0]));
    assert_eq!(newer.except, None);
    // The rows of one tank are one tank.
    let [large, small] = &newer.tanks[..] else {
        panic!("{:?}", newer.tanks)
    };
    let abroad = format!("{engine}&CM_QUAL_FED=VAL_FED|{engine}&CM_QUAL_FED=VAL_N_FED");
    assert_eq!(large.when, Some(abroad));
    assert_eq!((large.full, large.litres(10.5)), (9.0, 0.5));
    assert_eq!((small.full, small.heights.len()), (6.0, 3));
}

#[test]
fn what_does_not_go_together_is_not_taken_in() {
    let whole = table(&[car("MY16", &[ENGINE], "9000", &HEIGHTS)]);
    let with = |at: &str, value: Value| {
        let mut its = parts();
        *its.pointer_mut(at).unwrap() = value;
        shelf_of(its, &whole).map(|_| ())
    };
    assert_eq!(with("/settles_s", json!(20)), Ok(()));
    for (at, value) in [
        ("/module", json!("")),
        ("/level/scale", json!(0.0)),
        ("/drive/storing/is", json!([])),
        ("/short_by", json!(0.0)),
        ("/drive/stored/1/to", json!(280.0)),
        ("/drive/warm_from", json!(215.0)),
        ("/codes/1/code", json!("P2 AF")),
        ("/codes/0/says", json!("FAULT")),
    ] {
        assert!(with(at, value).is_err(), "{at}");
    }
    // A tank that holds more than its table goes to, and one that sinks.
    for (full, heights) in [
        ("9900", HEIGHTS),
        ("9000", [("0", "0"), ("90.00", "9500"), ("10.50", "500")]),
    ] {
        let table = table(&[car("MY16", &[ENGINE], full, &heights)]);
        assert!(shelf_of(parts(), &table).is_err());
    }
    let mut shelf = shelf_of(parts(), &whole).unwrap();
    let level = menu(&[(LEVEL, &[ENGINE])]);
    // No tank is known for this year, and no level is checked for this drive.
    assert!(shelf.insert(&level, "X100", "MY14").is_err());
    assert!(shelf
        .insert(&menu(&[(DRIVE, &[ENGINE])]), "X100", "MY16")
        .is_err());
}
