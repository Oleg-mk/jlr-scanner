//! What a number read out of a module is in (`ADR-0061`): the unit it is
//! given, and the sign.
//!
//! The scales here are synthetic. Their names are made up in the manner of
//! SDD's, because the step of a scale by points stands in its name.

use knowledge::{
    ClaimKey, IngestionAdapter, KnowledgeValue, RedistributionStatus, SourceId, SourceRecord,
    SourceType,
};
use sdd_ingest::{ConverterCatalogue, DidFormattingAdapter};

fn linear(id: &str, quantity: &str, unit: &str, step: &str, offset: &str) -> String {
    format!(
        "<COMPONENT id=\"{id} Component\"><LinearConverter offsetFirst=\"true\" id=\"{id}\" \
         multiplier=\"{step}\" offset=\"{offset}\"><Properties><outType quantity=\"{quantity}\" \
         unit=\"{unit}\"/></Properties></LinearConverter></COMPONENT>"
    )
}

fn by_points(id: &str, quantity: &str, unit: &str, points: &[(u32, &str)]) -> String {
    let points: String = points
        .iter()
        .map(|(x, y)| format!("<MAP_BREAK_POINT x=\"{x}\" y=\"{y}\"/>"))
        .collect();
    format!(
        "<COMPONENT id=\"{id} Component\"><MapConverter id=\"{id}\"><Properties><outType \
         quantity=\"{quantity}\" unit=\"{unit}\"/></Properties>{points}</MapConverter></COMPONENT>"
    )
}

/// How the import writes down a value of two bytes on this scale.
fn read(converter: &str) -> (String, Option<String>) {
    read_as(converter, 2, "65535")
}

fn source() -> SourceRecord {
    SourceRecord {
        id: SourceId::new("scales").unwrap(),
        title: "scales".into(),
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

fn read_as(converter: &str, size: u32, mask: &str) -> (String, Option<String>) {
    let mut catalogue = ConverterCatalogue::new();
    let id = catalogue.insert_from_xml(converter).unwrap().id.clone();
    let document = format!(
        "<COMPONENT langcode=\"en\"><KeyedDataRecordContainer id=\"DIDs\"><KeyedData \
         id=\"DID 0x0301\"><Properties><keySize>769</keySize><dataSize>{size}</dataSize>\
         </Properties><ReadParameter id=\"1\" mask=\"{mask}\"><Properties><name>A value</name>\
         </Properties><SHORTCUT id=\"{id}\"/></ReadParameter></KeyedData>\
         </KeyedDataRecordContainer></COMPONENT>"
    );
    let batch = DidFormattingAdapter::new(source(), catalogue)
        .unwrap()
        .parse(&document)
        .unwrap();
    let KnowledgeValue::IdentifierDefinition { encoding, unit, .. } = &batch.records[0].value
    else {
        panic!("expected an identifier definition");
    };
    let encoding = encoding.clone().unwrap();
    let at = encoding.find("converter=").unwrap();
    let scale = encoding[at..].split_once(';').unwrap().1.to_string();
    (scale, unit.clone())
}

fn unit_of(converter: &str) -> (String, String) {
    let (scale, unit) = read(converter);
    (scale, unit.unwrap_or_default())
}

/// SDD's published scales call the kilopascal a pascal: the barometric
/// pressure counts one to a kilopascal by the public standard too, and would
/// be shown as 101 Pa.
#[test]
fn a_pressure_is_in_kilopascals() {
    let barometric = linear("CVT_N_PAS_OFF_0_RES_1", "Pressure", "Pa", "1", "0");
    let (scale, unit) = read_as(&barometric, 1, "255");
    assert_eq!(unit.as_deref(), Some("kPa"));
    assert_eq!(scale, "scale=1;offset=0;offset_first=true");
}

/// A pressure that reaches beyond a hundred bar is one of a fuel rail or of a
/// brake line, and nobody counts those in hundreds of thousands of kPa.
#[test]
fn a_rails_pressure_is_in_bar() {
    let rail = linear("CVT_N_PAS_OFF_0_RES_10", "Pressure", "Pa", "10", "0");
    let expected = "scale=0.1;offset=0;offset_first=true";
    assert_eq!(unit_of(&rail), (expected.into(), "bar".into()));
}

/// The small current is in thousandths of an ampere: an oxygen sensor's
/// counts 256 to a milliampere by the public standard.
#[test]
fn a_small_current_is_in_milliamperes() {
    let sensor = linear(
        "CVT_N_OFF_128M_RES_0PT0039MA",
        "Current",
        "uA",
        "0.00390625",
        "-32768",
    );
    let expected = "scale=0.00390625;offset=-32768;offset_first=true";
    assert_eq!(unit_of(&sensor), (expected.into(), "mA".into()));
}

/// What would be shown as nought to the thousandth, or in hundreds of
/// thousands, is given the unit its step calls for.
#[test]
fn a_step_too_fine_or_too_coarse_for_its_unit_takes_another() {
    for (quantity, unit, step, scale, shown) in [
        ("Time", "s", "0.000001", "0.001", "ms"),
        ("Time", "s", "0.1", "0.1", "s"),
        ("Length", "m", "1000", "1", "km"),
        ("Length", "m", "0.001", "1", "mm"),
        ("Length", "m", "0.01", "0.01", "m"),
        ("Dimensionless", "noUnits", "2.5", "2.5", ""),
        ("Voltage", "V", "0.1", "0.1", "V"),
    ] {
        let expected = format!("scale={scale};offset=0;offset_first=true");
        let made = linear("CVT_SYNTH", quantity, unit, step, "0");
        assert_eq!(unit_of(&made), (expected, shown.into()), "{step} {unit}");
    }
}

/// A number that can be below nought SDD publishes by four points, the upper
/// half of the counts going back to the lowest number. In what they are is not
/// the same everywhere - thousandths, whole ones, the step a second time - but
/// the step itself stands in the name, and the points say it by its digits.
#[test]
fn a_number_that_can_be_below_nought_has_its_sign() {
    let thousandths = by_points(
        "CVT_M_TORQ_OFF_0_RES_0PT1_SGN",
        "Torque",
        "Nm",
        &[
            (0, "0"),
            (32767, "3276700"),
            (32768, "-3276800"),
            (65535, "-100"),
        ],
    );
    let points = "map=0:0|32767:3276700|32768:-3276800|65535:-100";
    let expected = format!("{points};scale=0.1;offset=0;offset_first=false;signed=16");
    assert_eq!(unit_of(&thousandths), (expected, "Nm".into()));
    let of = |made: String| {
        let (encoding, unit) = unit_of(&made);
        let told = encoding.split_once(';').map(|(_, told)| told.to_string());
        (told.unwrap_or_default(), unit)
    };
    let twice = by_points(
        "CVT_N_TORQ_OFF_0_RES_0PT25_SGN",
        "Torque",
        "Nm",
        &[(0, "0"), (32767, "2048"), (32768, "-2048"), (65535, "0")],
    );
    let expected = "scale=0.25;offset=0;offset_first=false;signed=16";
    assert_eq!(of(twice), (expected.into(), "Nm".into()));
    let of_a_byte = by_points(
        "CVT_KPA_OFF_0_RES_1000_SGN",
        "Pressure",
        "Pa",
        &[(0, "0"), (127, "127000"), (128, "-128000"), (255, "-1000")],
    );
    let expected = "scale=1;offset=0;offset_first=false;signed=8";
    assert_eq!(of(of_a_byte), (expected.into(), "kPa".into()));
    let of_gravity = by_points(
        "CVT_M_GVT_OFF_0_RES_0PT004_SGN",
        "Acceleration",
        "m/s^2",
        &[
            (0, "0"),
            (32767, "1285777080"),
            (32768, "-1285816320"),
            (65535, "-39240"),
        ],
    );
    let expected = "scale=0.03924;offset=0;offset_first=false;signed=16";
    assert_eq!(of(of_gravity), (expected.into(), "m/s^2".into()));
    // The last count is a step below nought, and a step is not little beside
    // the whole of a byte; or it is written as one count below.
    for (end, step, points) in [
        ("-2000", "2", ["254000", "-256000"]),
        ("-1", "1", ["127", "-128"]),
    ] {
        let made = by_points(
            &format!("CVT_M_DEG_OFF_0_RES_{step}_SGN"),
            "Angle",
            "deg",
            &[(0, "0"), (127, points[0]), (128, points[1]), (255, end)],
        );
        let expected = format!("scale={step};offset=0;offset_first=false;signed=8");
        assert_eq!(of(made), (expected, "deg".into()));
    }
}

/// Two or three points in a line are a step and an offset.
#[test]
fn points_in_a_line_are_a_step_and_an_offset() {
    let trim = by_points(
        "CVT_N_PCT_OFF_100M_RES_0PT78215",
        "Dimensionless",
        "pct",
        &[(0, "-100000"), (128, "0"), (255, "100000")],
    );
    let expected = "map=0:-100000|128:0|255:100000;scale=0.78125;offset=-100;offset_first=false";
    assert_eq!(unit_of(&trim), (expected.into(), "pct".into()));
    let height = by_points(
        "CVT_N_MM_OFF_200M_RES_1",
        "Length",
        "m",
        &[(0, "-200"), (65535, "65335")],
    );
    let expected = "map=0:-200|65535:65335;scale=1;offset=-200;offset_first=false";
    assert_eq!(unit_of(&height), (expected.into(), "mm".into()));
}

/// Where the points and the name do not agree nothing is made of them: the
/// counts are shown as they are, without a unit, as before.
#[test]
fn points_that_do_not_bear_the_name_out_are_left_as_they_are() {
    for (id, unit, points) in [
        // A hundredth in the points, one in the name.
        (
            "CVT_N_TORQ_OFF_0_RES_1_SGN",
            "Nm",
            [
                (0, "0"),
                (32767, "3276700"),
                (32768, "-3276800"),
                (65535, "-1"),
            ],
        ),
        // The upper half does not go back.
        (
            "CVT_SYNTH_OFF_0_RES_5_SGN",
            "V",
            [
                (0, "0"),
                (32767, "159903"),
                (32768, "159908"),
                (65535, "-5"),
            ],
        ),
        // No step in the name.
        (
            "CVT_M_SED_RADIO_FREQ",
            "int",
            [
                (0, "0"),
                (1329, "531000"),
                (2425, "979000"),
                (38800, "9790000"),
            ],
        ),
    ] {
        let (encoding, _) = read(&by_points(id, "Dimensionless", unit, &points));
        assert!(
            encoding.starts_with("map=") && !encoding.contains(';'),
            "{id}: {encoding}"
        );
    }
}

/// Two bits of the fuel system's state, as SDD's file has them: what each is
/// called and what nought and one of it are.
fn fuel_system(language: Option<&str>, yes: &str, names: [&str; 2], no: &str) -> [String; 2] {
    let state = |count: u8, name: &str| {
        format!(
            "<quantityState id=\"State {count}\"><Properties><range><quantity lowValue=\"{count}\" \
             highValue=\"{count}\"/></range><name>{name}</name></Properties></quantityState>"
        )
    };
    let scale = format!(
        "<COMPONENT id=\"CVT_S_YES_NO Component\"><LinearConverter offsetFirst=\"true\" \
         id=\"CVT_S_YES_NO\" multiplier=\"1\" offset=\"0\"><Properties><outType \
         quantity=\"Dimensionless\" unit=\"int\"/></Properties>{}{}</LinearConverter></COMPONENT>",
        state(0, yes),
        state(1, no)
    );
    let bit = |place: usize| {
        format!(
            "<ReadParameter id=\"{place}\" mask=\"1\" shift=\"{place}\"><Properties><name>{}</name>\
             </Properties><SHORTCUT id=\"CVT_S_YES_NO\"/></ReadParameter>",
            names[place]
        )
    };
    let document = format!(
        "<COMPONENT langcode=\"{}\"><KeyedDataRecordContainer id=\"DIDs\"><KeyedData \
         id=\"DID 0xF403\"><Properties><keySize>62467</keySize><dataSize>2</dataSize>\
         </Properties>{}{}</KeyedData></KeyedDataRecordContainer></COMPONENT>",
        language.map_or("en", |_| "ru"),
        bit(0),
        bit(1)
    );
    let mut catalogue = ConverterCatalogue::new();
    catalogue.insert_from_xml(&scale).unwrap();
    let mut adapter = DidFormattingAdapter::new(source(), catalogue).unwrap();
    if let Some(language) = language {
        adapter = adapter.with_language(language).unwrap();
    }
    let mut told = adapter.parse(&document).unwrap().records.into_iter();
    [(); 2].map(|()| {
        let record = told.next().unwrap();
        let KnowledgeValue::IdentifierDefinition { encoding, .. } = record.value else {
            panic!("expected an identifier definition");
        };
        let encoding = encoding.unwrap();
        let its = |what: &str| {
            let mut parts = encoding.split(';');
            parts.find_map(|part| part.strip_prefix(what)).unwrap()
        };
        let name = match record.key {
            ClaimKey::ParameterDefinition { parameter } => parameter,
            _ => its("name=").to_string(),
        };
        format!("{name}: {}", its("states="))
    })
}

/// The standard sets a bit of the fuel system's state where it is so. SDD's
/// one scale of yes and no calls nought a yes, and gives most of the bits the
/// name of the identifiers after theirs: both are set right, in its Russian
/// too.
#[test]
fn the_fuel_systems_state_is_told_the_right_way_round() {
    let names = [
        "Fuel system status  -  (Parameter 1)  Open loop",
        "Short term fuel trim - bank 1  -  (Parameter 2)  Closed loop",
    ];
    assert_eq!(
        fuel_system(None, "Yes", names, "No"),
        [
            "Fuel system status  -  (Parameter 1)  Open loop: 0..0=No|1..1=Yes",
            "Fuel system status  -  (Parameter 2)  Closed loop: 0..0=No|1..1=Yes",
        ]
    );
    let names = [
        "Состояние топливной системы  -  (Параметр 1)  Без связи",
        "Расчетная нагрузка  -  (Параметр 2)  Со связью",
    ];
    assert_eq!(
        fuel_system(Some("rus"), "Да", names, "Нет"),
        [
            "Состояние топливной системы  -  (Параметр 1)  Без связи: 0..0=Нет|1..1=Да",
            "Состояние топливной системы  -  (Параметр 2)  Со связью: 0..0=Нет|1..1=Да",
        ]
    );
}
