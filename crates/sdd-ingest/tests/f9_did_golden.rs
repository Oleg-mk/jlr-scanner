//! F9 golden tests for the SDD DID formatting catalogue.
//!
//! The fixtures are synthetic and prove parser behaviour only. The rejection
//! tests matter as much as the parsing ones: an unrecognised qualification or a
//! non-read parameter must stop ingestion rather than be quietly dropped, since
//! either would widen what the knowledge base claims beyond its source.

use knowledge::{
    sha256_bytes, ContentFingerprint, DimensionConstraint, EntityKind, EvidenceClass,
    KnowledgeQuery, KnowledgeStore, KnowledgeValue, RedistributionStatus, SourceId, SourceRecord,
    SourceType, ValidationState, YearConstraint,
};
use sdd_ingest::{ConverterCatalogue, DidFormattingAdapter, YEAR_BREAKPOINT_DIMENSION};

const FORMATTING: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_did_formatting.xml");
const CONVERTER: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_converter.xml");
const CONVERTER_KM: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_converter_km.xml");
const FORMATTING_RUS: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_did_formatting_rus.xml");
const CONVERTER_RUS: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_converter_rus.xml");

fn converters() -> ConverterCatalogue {
    let mut catalogue = ConverterCatalogue::new();
    catalogue.insert_from_xml(CONVERTER).unwrap();
    catalogue.insert_from_xml(CONVERTER_KM).unwrap();
    catalogue
}

fn source(source_type: SourceType) -> SourceRecord {
    SourceRecord {
        id: SourceId::new("f9-did").unwrap(),
        title: "F9 DID formatting fixture".into(),
        source_type,
        origin: "F9 golden test".into(),
        source_locator: "fixtures/knowledge/synthetic/f9_did_formatting.xml".into(),
        content_fingerprint: source_type
            .is_real_evidence()
            .then(|| ContentFingerprint::sha256(sha256_bytes(FORMATTING.as_bytes())).unwrap()),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

fn ingest(source_type: SourceType) -> KnowledgeStore {
    let adapter = DidFormattingAdapter::new(source(source_type), converters()).unwrap();
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter, FORMATTING).unwrap();
    store
}

fn reject(input: &str) -> String {
    let adapter = DidFormattingAdapter::new(source(SourceType::Documented), converters()).unwrap();
    let mut store = KnowledgeStore::new();
    let error = store
        .ingest(&adapter, input)
        .expect_err("input must be rejected");
    assert_eq!(store.sources().iter().count(), 0, "no partial write");
    error.to_string()
}

#[test]
fn converter_supplies_the_unit_and_a_missing_one_is_not_invented() {
    let store = ingest(SourceType::Documented);

    let record = store.get_record("f9-did.did.did-0x0301.p1").unwrap();
    assert_eq!(record.entity.kind, EntityKind::IdentifierParameter);
    assert_eq!(record.entity.id, "DID-0x0301");
    let KnowledgeValue::IdentifierDefinition {
        identifier,
        encoding,
        unit,
    } = &record.value
    else {
        panic!("expected an identifier definition");
    };
    assert_eq!(identifier, "0x0301");
    assert_eq!(unit.as_deref(), Some("V"));
    assert_eq!(
        encoding.as_deref(),
        Some("bytes=0..1;size=2;mask=0xffff;converter=CVT_SYNTH_VOLT;scale=1;offset=0;offset_first=true;states=65535..65535=Sensor short%3B value%3Dinvalid")
    );

    // The second packed parameter references a converter the catalogue does not
    // hold. It is still recorded, but no unit is guessed for it.
    let unknown_converter = store.get_record("f9-did.did.did-0x0343.p2").unwrap();
    let KnowledgeValue::IdentifierDefinition { unit, encoding, .. } = &unknown_converter.value
    else {
        panic!("expected an identifier definition");
    };
    assert_eq!(*unit, None);
    assert!(encoding.as_deref().unwrap().contains("mask=all"));
}

/// A value that shares its byte with others is a mask and the number of bits
/// it sits above bit 0. Both are written down, a value at bit 0 included, so
/// that a copy which says nothing of the place is told from one that says
/// "bit 0"; a value that fills its bytes needs neither (2026-12-25: until then
/// the shift was dropped, and 4,968 of SDD's 15,281 parameters were read from
/// bit 0). Where no byte is named, none is written.
#[test]
fn a_packed_values_own_bits_are_written_down() {
    let packed = FORMATTING
        .replace(
            "<ReadParameter id=\"1\" mask=\"-1\" lsbNumber=\"0\" msbNumber=\"3\">",
            "<ReadParameter id=\"1\" mask=\"7\" shift=\"5\" lsbNumber=\"2\" msbNumber=\"2\">",
        )
        .replace(
            "<ReadParameter id=\"2\" mask=\"-1\" lsbNumber=\"4\" msbNumber=\"7\">",
            "<ReadParameter id=\"2\" mask=\"1\">",
        );
    assert_ne!(packed, FORMATTING);
    let adapter = DidFormattingAdapter::new(source(SourceType::Documented), converters()).unwrap();
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter, &packed).unwrap();
    let encoding = |id: &str| match &store.get_record(id).unwrap().value {
        KnowledgeValue::IdentifierDefinition { encoding, .. } => encoding.clone().unwrap(),
        _ => panic!("expected an identifier definition"),
    };
    assert!(
        encoding("f9-did.did.did-0x0343.p1").starts_with("bytes=2..2;size=8;mask=0x7;shift=5;"),
        "{}",
        encoding("f9-did.did.did-0x0343.p1")
    );
    assert!(
        encoding("f9-did.did.did-0x0343.p2").starts_with("size=8;mask=0x1;shift=0;"),
        "{}",
        encoding("f9-did.did.did-0x0343.p2")
    );
    // A shift that is no number of bits stops the import: a value read from
    // a guessed place is worse than none.
    assert!(reject(&packed.replace("shift=\"5\"", "shift=\"left\"")).contains("shift"));
    assert!(reject(&packed.replace("shift=\"5\"", "shift=\"-1\"")).contains("shift"));
}

#[test]
fn bit_packed_parameters_are_kept_apart_by_byte_range() {
    let store = ingest(SourceType::Documented);

    let first = store.get_record("f9-did.did.did-0x0343.p1").unwrap();
    let second = store.get_record("f9-did.did.did-0x0343.p2").unwrap();
    assert_eq!(first.entity, second.entity);
    assert_ne!(first.key, second.key);

    let KnowledgeValue::IdentifierDefinition { encoding, .. } = &first.value else {
        panic!("expected an identifier definition");
    };
    assert!(encoding.as_deref().unwrap().starts_with("bytes=0..3"));
    let KnowledgeValue::IdentifierDefinition { encoding, .. } = &second.value else {
        panic!("expected an identifier definition");
    };
    assert!(encoding.as_deref().unwrap().starts_with("bytes=4..7"));
}

#[test]
fn qualification_maps_onto_applicability_without_inventing_a_year_range() {
    let store = ingest(SourceType::Documented);

    let module_only = store
        .get_record("f9-did.did.did-0x1945-synthmod.p1")
        .unwrap();
    assert_eq!(
        module_only.applicability.ecu_family,
        DimensionConstraint::one_of(["SYNTHMOD".to_string()]).unwrap()
    );
    // The expression tests module but not model, and SDD qualification is a
    // conjunction, so model is unconstrained rather than undetermined. Any is
    // what lets a module-scoped record resolve at all; Unknown would silently
    // make the whole qualified corpus unusable.
    assert_eq!(
        module_only.applicability.vehicle_program,
        DimensionConstraint::Any
    );
    // The same predicate reading applies to the year: no year test means the
    // entry is enabled for every model year, so it is Any rather than Unknown.
    assert_eq!(module_only.applicability.model_year, YearConstraint::Any);

    let fully = store
        .get_record("f9-did.did.did-0x0347-synthmod-1.p1")
        .unwrap();
    assert_eq!(
        fully.applicability.vehicle_program,
        DimensionConstraint::one_of(["SYNTHA".to_string()]).unwrap()
    );
    assert_eq!(
        fully.applicability.powertrain,
        DimensionConstraint::one_of(["SYNTHENGINE".to_string()]).unwrap()
    );

    // The breakpoint is recorded verbatim on its own dimension, and the model
    // year stays unknown because the source never states what MY10 spans.
    assert_eq!(fully.applicability.model_year, YearConstraint::Unknown);
    assert_eq!(
        fully.applicability.other.get(YEAR_BREAKPOINT_DIMENSION),
        Some(&DimensionConstraint::one_of(["MY10".to_string()]).unwrap())
    );
}

/// SDD's "Fully Qualified Bit" catalogue tests the module on the KeyedData
/// and model, year and engine on each ReadParameter. Each parameter's own
/// tests join the record's; two parameters of one record can therefore
/// apply to different cars, and neither applies to every car (2026-11-15:
/// until then the parameter's tests were skipped and 5,687 real parameters
/// were exported as enabled everywhere).
#[test]
fn a_parameters_own_tests_join_the_records() {
    let store = ingest(SourceType::Documented);
    let first = store
        .get_record("f9-did.did.did-0x0914-synthmod.p1")
        .unwrap();
    assert_eq!(
        first.applicability.ecu_family,
        DimensionConstraint::one_of(["SYNTHMOD".to_string()]).unwrap()
    );
    assert_eq!(
        first.applicability.vehicle_program,
        DimensionConstraint::one_of(["SYNTHA".to_string()]).unwrap()
    );
    assert_eq!(
        first.applicability.powertrain,
        DimensionConstraint::one_of(["SYNTHDIESEL".to_string()]).unwrap()
    );
    assert_eq!(first.applicability.variant, DimensionConstraint::Any);
    assert_eq!(
        first.applicability.other.get(YEAR_BREAKPOINT_DIMENSION),
        Some(&DimensionConstraint::one_of(["MY05".to_string()]).unwrap())
    );

    let second = store
        .get_record("f9-did.did.did-0x0914-synthmod.p2")
        .unwrap();
    assert_eq!(
        second.applicability.powertrain,
        DimensionConstraint::one_of(["SYNTHENGINE".to_string()]).unwrap()
    );
    assert_eq!(
        second.applicability.variant,
        DimensionConstraint::one_of(["2.7L".to_string()]).unwrap()
    );
    assert_eq!(
        second.applicability.other.get(YEAR_BREAKPOINT_DIMENSION),
        Some(&DimensionConstraint::one_of(["MY10".to_string()]).unwrap())
    );

    // A parameter that re-tests the module against another value contradicts
    // its record; either reading would widen the claim, so it is refused.
    let contradiction = FORMATTING.replace(
        "<string2>SYNTHDIESEL</string2>",
        "<string2>SYNTHDIESEL</string2></Properties></STRING-TEST-TACTIC><STRING-TEST-TACTIC id=\"module\"><Properties><string1/><string2>OTHERMOD</string2>",
    );
    assert!(reject(&contradiction).contains("twice with different values"));
}

#[test]
fn unsupported_qualification_and_non_read_access_are_rejected() {
    // An unrecognised tactic would silently widen applicability if ignored.
    let unknown_tactic = FORMATTING.replace(
        "<STRING-TEST-TACTIC id=\"type\">",
        "<STRING-TEST-TACTIC id=\"marketRegion\">",
    );
    assert!(reject(&unknown_tactic).contains("unrecognised qualification"));

    // Disjunction is not modelled, so it must stop rather than be flattened.
    // Both tags are swapped so the document stays well formed and it is the
    // qualification guard that rejects it, not the XML parser.
    let disjunction = FORMATTING
        .replace("<AND id=\"Row1\">", "<OR id=\"Row1\">")
        .replace("</AND>", "</OR>");
    assert!(reject(&disjunction).contains("unsupported <OR> qualification"));

    // Anything other than a ReadParameter would be a non-read access path.
    // Both tags are swapped so the document stays well formed.
    let writeable = FORMATTING
        .replace("<ReadParameter", "<WriteParameter")
        .replace("</ReadParameter>", "</WriteParameter>");
    assert!(reject(&writeable).contains("non-read element"));
}

#[test]
fn a_key_size_disagreeing_with_the_declared_identifier_is_rejected() {
    let mismatched = FORMATTING.replace("<keySize>769</keySize>", "<keySize>770</keySize>");
    assert!(reject(&mismatched).contains("keySize"));
}

#[test]
fn classification_follows_the_source_type() {
    let synthetic = ingest(SourceType::Synthetic);
    assert_eq!(
        synthetic
            .get_record("f9-did.did.did-0x0301.p1")
            .unwrap()
            .validation_state,
        ValidationState::Unverified
    );
    assert_eq!(
        synthetic.trace_back("f9-did.did.did-0x0301.p1").unwrap()[0]
            .evidence
            .evidence_class,
        Some(EvidenceClass::SyntheticTest)
    );

    let documented = ingest(SourceType::Documented);
    assert_eq!(
        documented
            .get_record("f9-did.did.did-0x0301.p1")
            .unwrap()
            .validation_state,
        ValidationState::SourceBacked
    );
    assert_eq!(
        documented.trace_back("f9-did.did.did-0x0301.p1").unwrap()[0]
            .evidence
            .evidence_class,
        Some(EvidenceClass::OemDocumentation)
    );
}

#[test]
fn every_parameter_is_recorded_and_ingestion_is_idempotent() {
    let adapter = DidFormattingAdapter::new(source(SourceType::Documented), converters()).unwrap();
    let mut store = KnowledgeStore::new();
    let first = store.ingest(&adapter, FORMATTING).unwrap();
    let second = store.ingest(&adapter, FORMATTING).unwrap();
    assert_eq!(first, second);
    // Five formatting parameters, plus the two on 0xDD01 that the mileage
    // survey reads: the distance itself and the lamp counter beside it, plus
    // the two parameter-qualified ones on 0x0914.
    assert_eq!(first.record_ids.len(), 9);

    let all = store.query(&KnowledgeQuery::default().include_indeterminate(true));
    assert_eq!(all.records.len(), 9);
}

/// ADR-0034, amended 2026-10-03: the same catalogue in Russian writes the
/// names beside the English, under the record id both packs build from the
/// same KeyedData and ReadParameter ids; the English record is untouched. A
/// pack read under the wrong language is refused by the document's own
/// langcode, and a catalogue whose states are in the wrong script by its words.
#[test]
fn a_russian_pack_writes_the_names_beside_the_english_joined_by_structure() {
    use knowledge::ClaimKey;
    use sdd_ingest::PARAMETER_TEXT_NAMESPACE;

    let mut store = ingest(SourceType::Documented);
    let mut russian = ConverterCatalogue::new();
    russian.insert_from_xml(CONVERTER_RUS).unwrap();
    let mut source_rus = source(SourceType::Documented);
    source_rus.id = SourceId::new("f9-did-rus").unwrap();
    source_rus.content_fingerprint =
        Some(ContentFingerprint::sha256(sha256_bytes(FORMATTING_RUS.as_bytes())).unwrap());
    let adapter = DidFormattingAdapter::new(source_rus.clone(), russian.clone())
        .unwrap()
        .with_language("rus")
        .unwrap();
    store.ingest(&adapter, FORMATTING_RUS).unwrap();

    let english = store.get_record("f9-did.did.did-0x0301.p1").unwrap();
    let russian_record = store
        .get_record("f9-did-rus.did.did-0x0301.p1")
        .expect("the Russian record, under the same id tail");
    assert_eq!(russian_record.entity, english.entity);
    assert_eq!(
        russian_record.key,
        ClaimKey::IdentifierDefinition {
            namespace: format!("{PARAMETER_TEXT_NAMESPACE}.rus"),
        }
    );
    let KnowledgeValue::IdentifierDefinition {
        identifier,
        encoding,
        unit,
    } = &russian_record.value
    else {
        panic!("expected an identifier definition");
    };
    assert_eq!(identifier, "0x0301");
    assert_eq!(*unit, None);
    let encoding = encoding.as_deref().unwrap();
    assert!(
        encoding.starts_with("name=Синтетическое показание давления;"),
        "{encoding}"
    );
    assert!(
        encoding.contains(
            "states=65535..65535=Короткое замыкание датчика%3B значение%3Dнедействительно"
        ),
        "{encoding}"
    );
    // The English record is what it always was.
    assert_eq!(
        english.key,
        ClaimKey::ParameterDefinition {
            parameter: "Synthetic pressure reading".into()
        }
    );
    // Every parameter has its Russian twin, by id.
    for tail in [
        "did.did-0x0343.p1",
        "did.did-0x0343.p2",
        "did.did-0x1945-synthmod.p1",
    ] {
        assert!(
            store.get_record(&format!("f9-did.{tail}")).is_some(),
            "{tail}"
        );
        assert!(
            store.get_record(&format!("f9-did-rus.{tail}")).is_some(),
            "{tail}"
        );
    }

    // A Russian file read as English is refused by its own langcode.
    let as_english = DidFormattingAdapter::new(source_rus.clone(), russian).unwrap();
    assert!(KnowledgeStore::new()
        .ingest(&as_english, FORMATTING_RUS)
        .is_err());
    // An English catalogue cannot serve a pack read as Russian.
    let wrong_catalogue = DidFormattingAdapter::new(source_rus, converters())
        .unwrap()
        .with_language("rus")
        .unwrap();
    assert!(KnowledgeStore::new()
        .ingest(&wrong_catalogue, FORMATTING_RUS)
        .is_err());
    // And a language SDD has no pack for here is not a language.
    assert!(
        DidFormattingAdapter::new(source(SourceType::Documented), converters())
            .unwrap()
            .with_language("deu")
            .is_err()
    );
}
