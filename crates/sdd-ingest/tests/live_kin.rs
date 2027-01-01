//! What the nearest kin of a module know beyond its own list (`ADR-0064`).
//! The lists and the scale here are synthetic.

use knowledge::{
    KnowledgeValue, LiveList, RedistributionStatus, SourceId, SourceRecord, SourceType,
};
use sdd_ingest::{ConverterCatalogue, LiveKin, LiveLeftOut, LiveListAdapter, LiveWords};
use serde_json::{json, Value};

const COUNT: &str = "<COMPONENT><LinearConverter offsetFirst=\"true\" id=\"CVT_COUNT\" \
    multiplier=\"1\" offset=\"0\"><Properties><outType quantity=\"Q\" unit=\"int\"/></Properties>\
    </LinearConverter></COMPONENT>";

fn source() -> SourceRecord {
    SourceRecord {
        id: SourceId::new("live").unwrap(),
        title: "live".into(),
        source_type: SourceType::Synthetic,
        origin: "test".into(),
        source_locator: "test".into(),
        content_fingerprint: None,
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "synthetic".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

/// A number of a list: its identifier, its name, its byte, and whose it is.
type Number<'a> = (u16, &'a str, usize, usize);

/// The list of one module of a programme, in two bytes a number.
fn gathered(programme: &str, cars: &[&str], numbers: &[Number<'_>]) -> String {
    let values: Vec<Value> = numbers
        .iter()
        .map(|(identifier, name, byte, cars)| {
            json!({"name": name, "rus": "", "at": [{
                "id": format!("0x{identifier:04X}"), "size": 2, "bytes": format!("{byte}..{byte}"),
                "mask": "0xff", "shift": 0, "scale": "CVT_COUNT", "cars": cars}]})
        })
        .collect();
    json!({"programme": programme, "cars": cars, "modules": {"PCM": {"values": values}}})
        .to_string()
}

/// The list of the first of these programmes, its kin sought among them all.
fn list_of(programmes: &[String]) -> LiveList {
    let mut scales = ConverterCatalogue::new();
    scales.insert_from_xml(COUNT).unwrap();
    let kin = LiveKin::of(programmes.iter().map(String::as_str)).unwrap();
    let adapter = LiveListAdapter {
        scales: &scales,
        russian: &ConverterCatalogue::new(),
        words: &LiveWords::default(),
        kin: &kin,
    };
    let batch = adapter
        .batch(&source(), &programmes[0], &mut LiveLeftOut::default())
        .unwrap();
    let KnowledgeValue::Text { value } = &batch.records[0].value else {
        panic!("expected a list");
    };
    serde_json::from_str(value).unwrap()
}

/// `053B Cylinder 1 @ whose`, in the order they are kept.
fn beyond(list: &LiveList) -> Vec<String> {
    let told = |value: &knowledge::LiveValue| {
        let [place] = value.places.as_slice() else {
            panic!("one place a value: {value:?}");
        };
        let whose = &list.cars[place.cars as usize];
        format!("{:04X} {} @ {whose}", place.identifier, value.name.eng)
    };
    list.beyond.iter().map(told).collect()
}

const V8: &str = "CM_YEAR_BREAKPOINT=MY14&CM_ENGINE_TYPE=V8SC&CM_ENGINE_SUB_TYPE=5L";
const V6: &str = "CM_YEAR_BREAKPOINT=MY14&CM_ENGINE_TYPE=V6SC";
const OWN: [Number<'static>; 8] = [
    (0x0100, "Speed", 0, 0),
    (0x0101, "Load", 0, 0),
    (0x0102, "Coolant", 0, 0),
    (0x0103, "Oil", 0, 0),
    (0x0104, "Air", 0, 0),
    (0x0105, "Fuel", 0, 0),
    (0x0106, "Spark", 0, 0),
    (0x0107, "Throttle", 0, 0),
];

/// A car whose list is for the most part this one's knows a number this one's
/// list has not: it is kept apart, for this very car, in the order of the
/// answer. What half a list in common knows is not.
#[test]
fn a_number_is_taken_from_the_kin_and_from_nobody_else() {
    let counted = [
        (0x053B, "Misfires  -  Cylinder 2", 1, 0),
        (0x053B, "Misfires  -  Cylinder 1", 0, 0),
    ];
    let kin = gathered("X200", &[V8], &[&OWN[..], &counted].concat());
    let strange = [(0x0777, "Trailer", 0, 0), (0x0778, "Winch", 0, 0)];
    let stranger = gathered("X300", &[V8], &[&OWN[..2], &strange].concat());
    let list = list_of(&[gathered("X100", &[V8], &OWN), kin, stranger]);

    let names: Vec<&str> = list
        .values
        .iter()
        .map(|one| one.name.eng.as_str())
        .collect();
    assert_eq!(names, OWN.map(|(_, name, _, _)| name));
    assert_eq!(
        beyond(&list),
        [
            format!("053B Misfires  -  Cylinder 1 @ {V8}"),
            format!("053B Misfires  -  Cylinder 2 @ {V8}"),
        ]
    );
}

/// A number that says one thing in one car and another in the next, or stands
/// at another place there, is not asked for; neither is one that would tell
/// what the list tells under another number already.
#[test]
fn a_number_with_two_meanings_or_nothing_new_is_left() {
    let kin = |programme: &str, more: &[Number<'_>]| {
        gathered(programme, &[V8], &[&OWN[..], more].concat())
    };
    let list = list_of(&[
        gathered("X100", &[V8], &OWN),
        kin(
            "X200",
            &[
                (0x0200, "Pump", 0, 0),
                (0x0201, "Valve", 0, 0),
                (0x0202, "Load", 0, 0),
                (0x0203, "Fan", 0, 0),
            ],
        ),
        kin("X300", &[(0x0200, "Heater", 0, 0), (0x0201, "Valve", 1, 0)]),
    ]);
    assert_eq!(beyond(&list), [format!("0203 Fan @ {V8}")]);
}

/// Of two that have a number the nearer one says what is in it, and the one
/// with the same engine is the nearer.
#[test]
fn the_car_with_the_same_engine_is_the_nearest() {
    let of_both = |numbers: &[Number<'static>]| -> Vec<Number<'static>> {
        let of = |whose: usize| numbers.iter().map(move |one| (one.0, one.1, one.2, whose));
        of(0).chain(of(1)).collect()
    };
    let mut kin = of_both(&OWN);
    kin.extend([
        (0x053B, "Misfires  -  Cylinder 1", 0, 0),
        (0x053B, "Misfires  -  Cylinder 8", 1, 0),
        // The other engine's list is the more alike of the two.
        (0x0600, "Turbine", 0, 0),
        (0x053B, "Misfires  -  Cylinder 1", 0, 1),
    ]);
    let list = list_of(&[
        gathered("X100", &[V8, V6], &of_both(&OWN)),
        gathered("X200", &[V8, V6], &kin),
    ]);
    assert_eq!(
        beyond(&list),
        [
            format!("053B Misfires  -  Cylinder 1 @ {V6}|{V8}"),
            format!("053B Misfires  -  Cylinder 8 @ {V8}"),
            format!("0600 Turbine @ {V6}|{V8}"),
        ]
    );
}

/// What to ask is the kin's word, and what the answer holds is that of a car
/// with the same engine, kin or not: an eight whose only kin is a six has eight
/// cylinders all the same, and a six has no eighth.
#[test]
fn an_engine_is_told_of_its_own_cylinders() {
    let cylinder = |at: usize, byte: usize| -> Number<'static> {
        let names = ["Misfires  -  Cylinder 1", "Misfires  -  Cylinder 8"];
        (0x053B, names[at], byte, 0)
    };
    let eight = gathered("X100", &[V8], &OWN);
    let six = gathered("X200", &[V6], &OWN);
    let kin_of_six = [(0x0600, "Turbine", 0, 0), cylinder(0, 0)];
    let kin_of_six = gathered("X300", &[V6], &[&OWN[..], &kin_of_six].concat());
    let no_kin = [cylinder(0, 0), cylinder(1, 1)];
    let no_kin = gathered("X400", &[V8], &[&OWN[..2], &no_kin].concat());
    let list = list_of(&[eight.clone(), kin_of_six, no_kin]);
    assert_eq!(
        beyond(&list),
        [
            format!("053B Misfires  -  Cylinder 1 @ {V8}"),
            format!("053B Misfires  -  Cylinder 8 @ {V8}"),
            format!("0600 Turbine @ {V8}"),
        ]
    );

    let of_an_eight = [cylinder(0, 0), cylinder(1, 1), (0x0700, "Cylinder 7", 0, 0)];
    let of_an_eight = gathered("X500", &[V8], &[&OWN[..], &of_an_eight].concat());
    let list = list_of(&[six, of_an_eight]);
    assert_eq!(
        beyond(&list),
        [format!("053B Misfires  -  Cylinder 1 @ {V6}")]
    );
}

/// An engine of four stands in one line: nothing of it is of a second bank.
#[test]
fn a_four_is_told_of_no_second_bank() {
    let four = "CM_YEAR_BREAKPOINT=MY14&CM_ENGINE_TYPE=I4DIESEL";
    let of_a_six = [
        (0x03E0, "Boost  -  Bank 1", 0, 0),
        (0x03E0, "Boost  -  Bank 2", 1, 0),
    ];
    let kin = gathered("X200", &[V6], &[&OWN[..], &of_a_six].concat());
    let list = list_of(&[gathered("X100", &[four], &OWN), kin.clone()]);
    assert_eq!(beyond(&list), [format!("03E0 Boost  -  Bank 1 @ {four}")]);
    let list = list_of(&[gathered("X100", &[V8], &OWN), kin]);
    assert_eq!(beyond(&list).len(), 2);
}

/// Where a list tells one engine apart and is silent of the others, the rest
/// of the year's cars are a car of their own, and the named engine is their kin
/// as any other is.
#[test]
fn the_engines_a_list_does_not_name_are_told_by_what_they_are_not() {
    let year = "CM_YEAR_BREAKPOINT=MY14";
    let own = [&OWN[..], &[(0x0300, "Blower", 0, 1)]].concat();
    let kin = gathered(
        "X200",
        &[year],
        &[&OWN[..], &[(0x0400, "Fan", 0, 0)]].concat(),
    );
    let list = list_of(&[gathered("X100", &[year, V6], &own), kin]);
    assert_eq!(
        beyond(&list),
        [
            format!("0300 Blower @ {year}&CM_ENGINE_TYPE!=V6SC"),
            format!("0400 Fan @ {year}&CM_ENGINE_TYPE!=V6SC|{V6}"),
        ]
    );
}
