//! What a module may be read by on this car, by the catalogue and by SDD's
//! live list, and what is looked at with its fault codes (`ADR-0061`). The
//! list, the scales and the catalogue here are made up.

use diagnostic_session::live_list::ReadBy;
use diagnostic_session::{vehicle_context, KnowledgeLibrary};
use knowledge::{
    Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceClass, EvidenceId,
    EvidenceRecord, IngestionBatch, KnowledgeEntity, KnowledgeRecord, KnowledgeValue,
    RedistributionStatus, SourceId, SourceLocator, SourceRecord, SourceType, ValidationState,
    YearConstraint, KNOWLEDGE_SCHEMA_VERSION,
};
use sdd_ingest::{
    AlarmMemoryShelf, ConverterCatalogue, LiveKin, LiveLeftOut, LiveListAdapter, LiveWords,
    ModelYearTimeline,
};

const DIESEL_OF_2010: &str = "CM_YEAR_BREAKPOINT=MY10&CM_ENGINE_TYPE=V6DIESEL";

fn source(id: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: "Made up".into(),
        source_type: SourceType::Synthetic,
        origin: "test".into(),
        source_locator: "inline".into(),
        content_fingerprint: None,
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "written for this test".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

/// The catalogue's own: one number of the engine's module, in the first two
/// bytes of an answer.
const RAIL_PRESSURE: [&str; 4] = [
    "0x0324",
    "Rail pressure",
    "bytes=0..1;size=3;mask=0xffff;scale=1;offset=0;offset_first=true",
    "bar",
];

/// Numbers of the engine's module: the identifier, the name, how it is told
/// and its unit.
fn catalogue(numbers: &[[&str; 4]]) -> IngestionBatch {
    let source = source("made-up-catalogue");
    let evidence_id = EvidenceId::new("made-up-catalogue.ev").unwrap();
    let applicability = Applicability {
        vehicle_program: DimensionConstraint::one_of(["SYNTHA".to_string()]).unwrap(),
        model_year: YearConstraint::Any,
        architecture_generation: DimensionConstraint::Any,
        ecu_family: DimensionConstraint::one_of(["PCM".to_string()]).unwrap(),
        powertrain: DimensionConstraint::Any,
        variant: DimensionConstraint::Any,
        market: DimensionConstraint::Any,
        diagnostic_implementation: DimensionConstraint::Any,
        other: Default::default(),
    };
    IngestionBatch {
        schema_version: KNOWLEDGE_SCHEMA_VERSION,
        source: source.clone(),
        evidence: vec![EvidenceRecord {
            id: evidence_id.clone(),
            source_id: source.id.clone(),
            evidence_class: Some(EvidenceClass::SyntheticTest),
            locator: SourceLocator {
                description: "a line".into(),
                document_page: None,
                document_section: None,
                record_key: None,
                capture_timestamp_us: None,
            },
            excerpt: None,
            notes: None,
        }],
        records: numbers
            .iter()
            .enumerate()
            .map(|(at, [identifier, name, encoding, unit])| KnowledgeRecord {
                id: format!("made-up-catalogue.did.{identifier}.p{at}"),
                entity: KnowledgeEntity {
                    kind: EntityKind::IdentifierParameter,
                    id: format!("DID-{identifier}"),
                },
                key: ClaimKey::ParameterDefinition {
                    parameter: name.to_string(),
                },
                value: KnowledgeValue::IdentifierDefinition {
                    identifier: identifier.to_string(),
                    encoding: Some(encoding.to_string()),
                    unit: Some(unit.to_string()),
                },
                applicability: applicability.clone(),
                evidence_ids: vec![evidence_id.clone()],
                validation_state: ValidationState::Unverified,
            })
            .collect(),
    }
}

fn live_list() -> IngestionBatch {
    let mut scales = ConverterCatalogue::new();
    for (id, unit, states) in [
        ("CVT_BAR", "bar", String::new()),
        ("CVT_INT", "int", String::new()),
        (
            "CVT_ON_OFF",
            "int",
            ["Off", "On"]
                .iter()
                .enumerate()
                .map(|(count, name)| {
                    format!(
                        "<quantityState id=\"{count}\"><Properties><range><quantity \
                         lowValue=\"{count}\" highValue=\"{count}\"/></range><name>{name}</name>\
                         </Properties></quantityState>"
                    )
                })
                .collect(),
        ),
    ] {
        scales
            .insert_from_xml(&format!(
                "<COMPONENT><LinearConverter offsetFirst=\"true\" id=\"{id}\" multiplier=\"1\" \
                 offset=\"0\"><Properties><outType quantity=\"Q\" unit=\"{unit}\"/></Properties>\
                 {states}</LinearConverter></COMPONENT>"
            ))
            .unwrap();
    }
    let at = |id: &str, bytes: &str, mask: &str, scale: &str, cars: usize| {
        format!(
            r#"{{"id": "{id}", "size": 3, "bytes": "{bytes}", "mask": "{mask}", "shift": 0, "scale": "{scale}", "cars": {cars}}}"#
        )
    };
    let value = |name: &str, places: &[String]| {
        format!(
            r#"{{"name": "{name}", "rus": "", "at": [{}]}}"#,
            places.join(", ")
        )
    };
    let gathered = format!(
        r#"{{
         "programme": "SYNTHA",
         "cars": ["{DIESEL_OF_2010}", "CM_YEAR_BREAKPOINT=MY12", "CM_QUAL_PUMP=VAL_FITTED", "CM_QUAL_PUMP=VAL_ANOTHER"],
         "modules": {{
          "PCM": {{
           "values": [{}],
           "codes": {{"P0087": [2, 0, 3, 1, 4, "RLM:0"], "P0088": [4]}}
          }},
          "RLM": {{"values": [{}]}}
         }}
        }}"#,
        [
            value(
                "Fuel rail pressure",
                &[
                    at("0x0324", "0..1", "0xffff", "CVT_BAR", 0),
                    at("0xF423", "0..1", "0xffff", "CVT_BAR", 1),
                ]
            ),
            value("Starts", &[at("0x0324", "2..2", "0xff", "CVT_INT", 0)]),
            value("Pump", &[at("0x0301", "0..0", "0x1", "CVT_ON_OFF", 0)]),
            value("Second pump", &[at("0x0302", "0..0", "0xff", "CVT_INT", 2)]),
            value(
                "Third pump",
                &[
                    at("0x0303", "0..0", "0xff", "CVT_INT", 2),
                    at("0x0304", "0..0", "0xff", "CVT_INT", 3),
                ]
            ),
        ]
        .join(", "),
        value("Height", &[at("0x3B03", "0..0", "0xff", "CVT_BAR", 0)]),
    );
    let adapter = LiveListAdapter {
        scales: &scales,
        russian: &ConverterCatalogue::new(),
        words: &LiveWords::default(),
        kin: &LiveKin::default(),
    };
    adapter
        .batch(
            &source("made-up-list"),
            &gathered,
            &mut LiveLeftOut::default(),
        )
        .unwrap()
}

/// What the engine's module of a car may be read by.
fn read_by(marker: &str, engine: Option<&str>) -> std::sync::Arc<ReadBy> {
    read_by_with(&[RAIL_PRESSURE], marker, engine)
}

fn read_by_with(
    numbers: &[[&str; 4]],
    marker: &str,
    engine: Option<&str>,
) -> std::sync::Arc<ReadBy> {
    read_by_of(&live_list(), numbers, marker, engine)
}

fn read_by_of(
    live_list: &IngestionBatch,
    numbers: &[[&str; 4]],
    marker: &str,
    engine: Option<&str>,
) -> std::sync::Arc<ReadBy> {
    let library = library_of(&[
        ("did_catalogue.json", &catalogue(numbers)),
        ("live_list.json", live_list),
    ]);
    library.read_by(&vehicle_context(&car(marker, engine)), "PCM")
}

fn library_of(manifests: &[(&str, &IngestionBatch)]) -> KnowledgeLibrary {
    let manifests = manifests
        .iter()
        .map(|(name, batch)| (*name, serde_json::to_string(batch).unwrap()));
    let manifests: Vec<_> = manifests.collect();
    KnowledgeLibrary::from_manifests(manifests.iter().map(|(name, text)| (*name, &text[..])))
}

fn car(marker: &str, engine: Option<&str>) -> app_contracts::VehicleContextInput {
    app_contracts::VehicleContextInput {
        vehicle_program: "SYNTHA".into(),
        model_year: None,
        year_breakpoint: Some(marker.into()),
        powertrain: engine.map(str::to_string),
        ..Default::default()
    }
}

/// Every number of the module as `0x0324 name`.
fn numbers(read_by: &ReadBy) -> Vec<String> {
    let of = |one: &diagnostic_environment::ReadableIdentifier| {
        let number = one.identifier;
        let names = one.parameters.iter().map(|it| it.name.clone());
        names
            .map(move |name| format!("0x{number:04X} {name}"))
            .collect::<Vec<_>>()
    };
    read_by.identifiers.iter().flat_map(of).collect()
}

fn looked_at(read_by: &ReadBy, code: &str) -> Vec<String> {
    let list = read_by.codes.get(code).into_iter().flatten();
    list.map(|one| {
        format!(
            "{} 0x{:04X} {}",
            one.ecu_family, one.identifier, one.parameter
        )
    })
    .collect()
}

/// SDD's list has what the catalogue has not, and the same bits are not told
/// twice: the catalogue's name for them stays, and a code leads to it. The
/// numbers of a code stand before what is on or off, a number of another
/// module among them.
#[test]
fn the_list_is_put_beside_the_catalogue_and_a_code_leads_into_both() {
    let its = read_by("MY10", Some("V6DIESEL"));
    assert_eq!(
        numbers(&its),
        [
            "0x0301 Pump",
            "0x0302 Second pump",
            "0x0324 Rail pressure",
            "0x0324 Starts",
        ]
    );
    assert_eq!(
        looked_at(&its, "P0087"),
        [
            "PCM 0x0324 Rail pressure",
            "PCM 0x0302 Second pump",
            "PCM 0x0324 Starts",
            "RLM 0x3B03 Height",
            "PCM 0x0301 Pump",
        ]
    );
    let measured: Vec<bool> = its.codes["P0087"].iter().map(|it| it.is_measured).collect();
    assert_eq!(measured, [true, true, true, true, false]);
    // Its only number stands in one of two places, and nothing says in which.
    assert!(!its.codes.contains_key("P0088"));
}

/// A number is read where it stands on this car, and not where it stands on
/// another.
#[test]
fn another_model_year_has_the_number_elsewhere() {
    let its = read_by("MY12", Some("V6DIESEL"));
    assert_eq!(
        numbers(&its),
        [
            "0x0302 Second pump",
            "0x0324 Rail pressure",
            "0xF423 Fuel rail pressure",
        ]
    );
    assert_eq!(
        looked_at(&its, "P0087"),
        ["PCM 0xF423 Fuel rail pressure", "PCM 0x0302 Second pump"]
    );
    // Nobody has said which engine: what one of them has may be this car's.
    let unstated = read_by("MY10", None);
    assert!(numbers(&unstated).contains(&"0x0324 Starts".to_string()));
    let another = read_by("MY10", Some("V8NA"));
    assert!(!numbers(&another).contains(&"0x0324 Starts".to_string()));
}

/// Where the catalogue names no byte for a value of a byte or less, it stands
/// in the first of the answer: so the reader takes it, and so it is set beside
/// the list. The list's own is the same number, told once, and a code leads
/// to it.
#[test]
fn a_byte_the_catalogue_does_not_name_is_the_first_here_as_well() {
    let pump = |name| {
        [
            "0x0301",
            name,
            "size=3;mask=0x1;shift=0;scale=1;offset=0;states=0..0=Off|1..1=On",
            "int",
        ]
    };
    for name in ["Pump", "Pump of the catalogue"] {
        let its = read_by_with(&[RAIL_PRESSURE, pump(name)], "MY10", Some("V6DIESEL"));
        let pumps: Vec<String> = numbers(&its)
            .into_iter()
            .filter(|one| one.starts_with("0x0301"))
            .collect();
        assert_eq!(pumps, [format!("0x0301 {name}")]);
        assert_eq!(
            looked_at(&its, "P0087").last(),
            Some(&format!("PCM 0x0301 {name}"))
        );
    }
}

/// A switch the alarm goes by (`ADR-0065`) is found by the name SDD's list has
/// for it, whatever it is read by here; where the car shows none, there is none.
#[test]
fn the_switch_behind_a_cause_is_found_by_its_name_in_the_list() {
    let parts = serde_json::json!({
        "ways": [],
        "switches": [
            { "cause": "BONNET", "names": ["Another car's", "Pump"] },
            { "cause": "TAILGATE", "names": ["Another car's"] },
        ],
    });
    let parts = serde_json::from_value(parts).unwrap();
    let shelf = AlarmMemoryShelf::new(parts, Vec::new(), ModelYearTimeline::new()).unwrap();
    let pump = [
        "0x0301",
        "Pump of the catalogue",
        "size=3;mask=0x1;shift=0;scale=1;offset=0;states=0..0=Off|1..1=On",
        "int",
    ];
    let library = library_of(&[
        ("did_catalogue.json", &catalogue(&[pump])),
        ("live_list.json", &live_list()),
        (
            "alarm_memory.json",
            &shelf.batch(&source("made-up-alarm")).unwrap(),
        ),
    ]);
    let switches = |marker| {
        let found = library.alarm_switches(&car(marker, Some("V6DIESEL")), "PCM");
        let said = found.iter().map(|one| {
            let value = &one.value;
            format!("{:?} {} {}", one.cause, value.identifier, value.parameter)
        });
        said.collect::<Vec<_>>()
    };
    assert_eq!(switches("MY10"), ["Bonnet 0x0301 Pump of the catalogue"]);
    assert!(switches("MY12").is_empty());
}

/// What SDD reads of the same module in other cars like this one stands apart
/// from the module's own list, for the very car whose list is like theirs, and
/// without what the catalogue has of it already.
#[test]
fn what_the_kin_know_stands_apart_from_the_modules_own() {
    let value = |identifier: u16, cars: usize| {
        serde_json::json!({"name": format!("Number {identifier:04X}"), "rus": "", "at": [{
            "id": format!("0x{identifier:04X}"), "size": 1, "bytes": "0..0", "mask": "0xff",
            "shift": 0, "scale": "CVT_INT", "cars": cars}]})
    };
    let list = |programme: &str, values: &[serde_json::Value]| {
        serde_json::json!({"programme": programme,
            "cars": ["CM_YEAR_BREAKPOINT=MY10", "CM_YEAR_BREAKPOINT=MY12"],
            "modules": {"PCM": {"values": values}}})
        .to_string()
    };
    let common = || (0x0700..0x0708).map(|number| value(number, 0));
    let own: Vec<_> = common().chain([value(0x0800, 1)]).collect();
    // The rail's pressure is in the catalogue of this car's module.
    let theirs: Vec<_> = common()
        .chain([value(0x0324, 0), value(0x0900, 0)])
        .collect();
    let lists = [list("SYNTHA", &own), list("SYNTHB", &theirs)];
    let mut scales = ConverterCatalogue::new();
    scales
        .insert_from_xml(
            "<COMPONENT><LinearConverter offsetFirst=\"true\" id=\"CVT_INT\" multiplier=\"1\" \
             offset=\"0\"><Properties><outType quantity=\"Q\" unit=\"int\"/></Properties>\
             </LinearConverter></COMPONENT>",
        )
        .unwrap();
    let adapter = LiveListAdapter {
        scales: &scales,
        russian: &ConverterCatalogue::new(),
        words: &LiveWords::default(),
        kin: &LiveKin::of(lists.iter().map(String::as_str)).unwrap(),
    };
    let batch = adapter.batch(
        &source("made-up-list"),
        &lists[0],
        &mut LiveLeftOut::default(),
    );
    let batch = batch.unwrap();
    let beyond = |marker: &str| -> Vec<String> {
        let its = read_by_of(&batch, &[RAIL_PRESSURE], marker, None);
        let named = its.beyond.iter().map(|one| &one.parameters[0].name);
        assert!(named
            .clone()
            .all(|name| !numbers(&its).iter().any(|own| own.ends_with(name))));
        named.cloned().collect()
    };
    assert_eq!(beyond("MY10"), ["Number 0900"]);
    assert!(beyond("MY12").is_empty());
}
