//! SDD's check of the older six-speed gearbox for wear into the library's own
//! form (`ADR-0057`), on menus and numbers made up for the test: none of them
//! is SDD's.

use knowledge::{
    GearboxKind, GearboxParts, GearboxRange, GearboxWay, GearboxWearCheck, KnowledgeRecord,
    KnowledgeStore, KnowledgeValue, RedistributionStatus, SourceId, SourceRecord, SourceType,
    GEARBOX_WEAR_PARTS_ID,
};
use sdd_ingest::{
    GearboxWearShelf, ModelYearTimeline, GEARBOX_WEAR_PARSER_ID, GEARBOX_WEAR_PARSER_VERSION,
    YEAR_BREAKPOINT_DIMENSION,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

const CHECK: &str = "<menuitem id=\"740\" parentid=\"0\"><job_list>\
    <job id=\"J_30\" type=\"SA_ZFLeadFreeBushWear_02\" operation_type=\"0\"/></job_list></menuitem>";

fn menu(items: &[&str]) -> String {
    format!("<configmenu>{}</configmenu>", items.concat())
}

/// An item of the drive: on which engines, and what each of its jobs sets.
fn drive(engine: &str, jobs: &[&[(&str, &str)]]) -> String {
    let jobs = jobs.iter().map(|sets| {
        let sets = sets.iter().map(|(name, value)| {
            format!("<expression stored_name=\"{name}\" value=\"{value}\" operator=\"ASSIGN\"/>")
        });
        let sets: String = sets.collect();
        format!("<job id=\"J_1\" type=\"EVALUATE_EXPRESSION\" operation_type=\"1\">{sets}</job>")
    });
    let jobs: String = jobs.collect();
    format!(
        "<menuitem id=\"736\" parentid=\"0\"><qualifier>{engine}</qualifier><job_list>{jobs}\
         <job id=\"J_50\" type=\"GA_ZF_TX_Adapt_01\" operation_type=\"0\"/></job_list></menuitem>"
    )
}

fn engine(value: &str) -> String {
    format!("<qual type=\"type\" value=\"{value}\"/>")
}

const TORQUE: [(&str, &str); 2] = [
    ("ZF_TCM_TORQUE_LIMIT_MIN", "11"),
    ("ZF_TCM_TORQUE_LIMIT_MAX", "33"),
];

fn kind() -> Value {
    let range = |min: f64, max: f64| json!({ "min": min, "max": max });
    let reading = |role: &str, identifier: u16| json!({ "role": role, "identifier": identifier, "length": 2, "scale": 1.0, "offset": 0.0 });
    let lesson = |clutch: &str, way: &str, gear: u8, torque: Value| json!({ "measure": "PRESSURE", "clutch": clutch, "way": way, "gear": gear, "torque": torque });
    json!({
        "id": "six",
        "module": "TCM",
        "clutches": [{ "name": "K", "at": 0, "engages": { "from": 5, "to": 4 } }, { "name": "L", "at": 2, "engages": { "from": 5 } }, { "name": "M", "at": 4 }],
        "pressure": { "identifier": 0x0A03, "learned": 0x0A04, "unit": "mbar", "scale": range(-50.0, 50.0) },
        "wear": { "clutch": "M", "from": 40 },
        "learned_from": 2,
        "readings": [reading("GEAR", 0x0A05), reading("ENGINE_SPEED", 0x0A06), reading("TORQUE", 0x0A07), reading("OIL", 0x0A08)],
        "places": [{ "code": 200, "name": "P" }],
        "oil": range(11.0, 22.0),
        "top": 5,
        "lessons": [
            lesson("M", "SHIFT_UP", 3, range(7.0, 9.0)), lesson("K", "ROLL_DOWN", 5, Value::Null), lesson("L", "BRAKE", 5, Value::Null),
        ],
    })
}

fn shelf(timeline: &ModelYearTimeline) -> GearboxWearShelf {
    GearboxWearShelf::new(serde_json::from_value(kind()).unwrap(), timeline.clone()).unwrap()
}

fn stated<T: DeserializeOwned>(record: &KnowledgeRecord) -> T {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("{} is no text", record.id)
    };
    serde_json::from_str(value).unwrap()
}

#[test]
fn the_menus_say_which_cars_have_the_check_and_what_teaches_each_clutch() {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY06", "MY10"] {
        timeline.observe("X100", marker).unwrap();
    }
    let mut shelf = shelf(&timeline);
    let of_m = [
        ("ZF_TCM_TORQUE_LIMIT_MIN_M", "20"),
        ("ZF_TCM_TORQUE_LIMIT_MAX_M", "44"),
        ("TX_TEMP", "TX_TEMP_0B1C"),
    ];
    let of_the_first = [&TORQUE[..], &of_m[..]].concat();
    let braked = [("CLUTCH_K_LABEL", "5 >> Brake (Hold Brake 10s)")];
    // Set twice, for two versions of the module: what is right for both.
    let wider = [
        ("ZF_TCM_TORQUE_LIMIT_MIN", "5"),
        ("ZF_TCM_TORQUE_LIMIT_MAX", "25"),
    ];
    let anothers = [("CLUTCH_ORDER", "LKM"), ("CLUTCH_K_LABEL", "6 >> 7")];
    let small = "<qual type=\"CM_ENGINE_SUB_TYPE\" value=\"4L\"/>";
    let items = [
        CHECK,
        &drive(&engine("V6DIESEL"), &[&braked, &of_the_first]),
        &drive(&engine("V8NA"), &[&TORQUE, &wider]),
        &drive(&engine("V6NA"), &[]),
        &drive(&(engine("V8DIESEL") + small), &[&anothers]),
    ];
    shelf.insert(&menu(&items), "X100", "MY10").unwrap();
    // The check and no drive, a drive and no check, and nobody's gearbox.
    shelf.insert(&menu(&[CHECK]), "X100", "MY06").unwrap();
    let alone = drive("", &[&TORQUE]);
    shelf.insert(&menu(&[&alone]), "X200", "MY10").unwrap();
    let of_all = drive("", &[&anothers]);
    shelf
        .insert(&menu(&[CHECK, &of_all]), "X300", "MY10")
        .unwrap();

    let source = SourceRecord {
        id: SourceId::new("made-up-wear").unwrap(),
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
            GEARBOX_WEAR_PARSER_ID,
            GEARBOX_WEAR_PARSER_VERSION,
            batch.clone(),
        )
        .unwrap();
    let [parts, early, late] = batch.records.as_slice() else {
        panic!("{} records", batch.records.len())
    };
    assert_eq!(parts.entity.id, GEARBOX_WEAR_PARTS_ID);
    let its: GearboxKind = stated::<GearboxParts>(parts).kinds.remove(0);
    // What teaches a car is said of that car, or not at all.
    assert!(its.lessons.is_empty());
    assert_eq!(its.wear.unwrap().from, 40);
    for (record, marker) in [(early, "MY06"), (late, "MY10")] {
        assert_eq!(record.entity.id, "X100");
        let its = &record.applicability.other[YEAR_BREAKPOINT_DIMENSION];
        assert!(format!("{its:?}").contains(marker));
    }
    let early: GearboxWearCheck = stated(early);
    assert_eq!((early.when, early.drives.len()), (None, 0));

    let late: GearboxWearCheck = stated(late);
    assert_eq!((late.kind.as_str(), late.when), ("six", None));
    assert_eq!(
        late.except.as_deref(),
        Some("CM_ENGINE_SUB_TYPE=4L&CM_ENGINE_TYPE=V8DIESEL")
    );
    let range = |min: f64, max: f64| Some(GearboxRange { min, max });
    let told: Vec<_> = late
        .drives
        .iter()
        .map(|drive| {
            let [m, k, l] = drive.lessons.as_slice() else {
                panic!("{:?}", drive.lessons)
            };
            assert_eq!((k.torque, l.torque, k.gear, l.gear), (None, None, 5, 5));
            assert_eq!((m.way, m.gear), (GearboxWay::ShiftUp, 3));
            assert_eq!(l.way, GearboxWay::Brake);
            (drive.when.as_deref().unwrap(), drive.oil, m.torque, k.way)
        })
        .collect();
    use GearboxWay::{Brake, RollDown};
    assert_eq!(
        told,
        [
            (
                "CM_ENGINE_TYPE=V6DIESEL",
                Some(0x0B1C),
                range(20.0, 44.0),
                Brake
            ),
            ("CM_ENGINE_TYPE=V8NA", None, range(11.0, 25.0), RollDown),
            // Where the item says nothing, what SDD's page has by itself.
            ("CM_ENGINE_TYPE=V6NA", None, range(7.0, 9.0), RollDown),
        ]
    );
}

#[test]
fn what_cannot_be_read_is_not_guessed() {
    let timeline = ModelYearTimeline::new();
    let refuses = |sets: &[&[(&str, &str)]]| {
        let its = menu(&[CHECK, &drive("", sets)]);
        shelf(&timeline).insert(&its, "X100", "MY10").is_err()
    };
    assert!(!refuses(&[&TORQUE]));
    assert!(refuses(&[&[("CLUTCH_K_LABEL", "5 >> 3")]]));
    assert!(refuses(&[&[("CLUTCH_K_LABEL", "coast")]]));
    assert!(refuses(&[&[("TX_TEMP", "OIL")]]));
    let hot = [("TX_TEMP", "TX_TEMP_0B1C")];
    let cold = [("TX_TEMP", "TX_TEMP_0B1D")];
    assert!(refuses(&[&hot, &cold]));
    let above = [
        ("ZF_TCM_TORQUE_LIMIT_MIN", "33"),
        ("ZF_TCM_TORQUE_LIMIT_MAX", "50"),
    ];
    assert!(refuses(&[&TORQUE, &above]));

    let spoilt = |spoil: &dyn Fn(&mut Value)| {
        let mut one = kind();
        spoil(&mut one);
        let one = serde_json::from_value(one).unwrap();
        GearboxWearShelf::new(one, ModelYearTimeline::new()).is_err()
    };
    assert!(!spoilt(&|_| {}));
    assert!(spoilt(&|one| one["wear"] = Value::Null));
    assert!(spoilt(&|one| one["wear"]["clutch"] = json!("Z")));
    assert!(spoilt(&|one| one["wear"]["from"] = json!(51)));
    assert!(spoilt(&|one| one["lessons"] = json!([])));
}
