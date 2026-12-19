//! F9 golden tests for the two statements SDD makes about which optional
//! module a car carries: the qualifier a module's definition is selected by,
//! and the qualifier a configure-module procedure is offered under. Both are
//! recorded as stated; nothing here decides anything about a car.

use knowledge::{
    sha256_bytes, ClaimKey, ContentFingerprint, DimensionConstraint, EntityKind, KnowledgeQuery,
    KnowledgeStore, KnowledgeValue, RedistributionStatus, SourceId, SourceRecord, SourceType,
};
use sdd_ingest::{
    ConfigurationMenuAdapter, ModuleDefinitionAdapter, DEFINITION_CONDITION_CLAIM,
    MENU_CONDITION_CLAIM, YEAR_BREAKPOINT_DIMENSION,
};

const DEFINITIONS: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_module_definition.xml");
const MENU: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_config_menu.xml");

fn source(id: &str, text: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: format!("F9 presence fixture {id}"),
        source_type: SourceType::Documented,
        origin: "F9 golden test".into(),
        source_locator: format!("fixtures/knowledge/synthetic/{id}.xml"),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(text.as_bytes())).unwrap(),
        ),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

/// family, claim, value, powertrain, variant, marker — sorted.
type Row = (String, String, String, String, String, String);

fn rows(store: &KnowledgeStore) -> Vec<Row> {
    let mut rows: Vec<Row> = store
        .query(&KnowledgeQuery::default().include_indeterminate(true))
        .records
        .iter()
        .map(|resolved| {
            let record = &resolved.record;
            assert_eq!(record.entity.kind, EntityKind::EcuFamily);
            let claim = match &record.key {
                ClaimKey::Custom { name } => name.clone(),
                other => panic!("unexpected key {other:?}"),
            };
            let value = match &record.value {
                KnowledgeValue::Text { value } => value.clone(),
                other => panic!("unexpected value {other:?}"),
            };
            assert_eq!(
                record.applicability.vehicle_program,
                DimensionConstraint::one_of(["SYNTHA".to_string()]).unwrap()
            );
            let one = |constraint: &DimensionConstraint| match constraint {
                DimensionConstraint::OneOf { values } => values.join("/"),
                _ => "any".to_string(),
            };
            (
                record.entity.id.clone(),
                claim,
                value,
                one(&record.applicability.powertrain),
                one(&record.applicability.variant),
                record
                    .applicability
                    .other
                    .get(YEAR_BREAKPOINT_DIMENSION)
                    .map(one)
                    .unwrap_or_default(),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn row(family: &str, claim: &str, value: &str, powertrain: &str, variant: &str) -> Row {
    (
        family.into(),
        claim.into(),
        value.into(),
        powertrain.into(),
        variant.into(),
        "MY10".into(),
    )
}

#[test]
fn every_definition_is_recorded_with_the_qualifier_it_is_selected_by() {
    let adapter =
        ModuleDefinitionAdapter::new(source("f9-module-definition", DEFINITIONS)).unwrap();
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter, DEFINITIONS).unwrap();
    assert_eq!(
        rows(&store),
        vec![
            // The engine narrows the definition as the platform's rows are
            // narrowed; the configuration test stays in the value. The same
            // definition's second qualifier names the year alone.
            row(
                "SYNTHAUD",
                DEFINITION_CONDITION_CLAIM,
                "code=SYNTHAUD_SYSTEM_A;ecu=SYNTHAUD_SYSTEM_A_2",
                "any",
                "any"
            ),
            row(
                "SYNTHAUD",
                DEFINITION_CONDITION_CLAIM,
                "code=SYNTHAUD_SYSTEM_A;ecu=SYNTHAUD_SYSTEM_A_2;when=CM_QUAL_SYNTH_AUDIO=VAL_SYNTH_HIGH",
                "SYNTHENGINE",
                "3L"
            ),
            // The stray space SDD writes before a value is not part of it.
            row(
                "SYNTHTV",
                DEFINITION_CONDITION_CLAIM,
                "code=SYNTHTV_SYSTEM_A;ecu=SYNTHTV_SYSTEM_A_4;when=CM_QUAL_SYNTH_TV=VAL_SYNTH_TV",
                "any",
                "any"
            ),
        ],
        "a definition with no qualifier names no car, and one with no id is no definition"
    );
}

#[test]
fn every_configure_module_procedure_is_recorded_with_the_qualifier_it_is_offered_under() {
    let adapter =
        ConfigurationMenuAdapter::new(source("f9-config-menu", MENU), "SYNTHA", "MY10").unwrap();
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter, MENU).unwrap();
    assert_eq!(
        rows(&store),
        vec![
            // Offered on every car but one: the test is turned round, and
            // is recorded so.
            row(
                "SYNTHARM",
                MENU_CONDITION_CLAIM,
                "item=41900;when=CM_QUAL_SYNTH_ARMOUR!=VAL_SYNTH_ARMOUR",
                "any",
                "any"
            ),
            // Named by the fault codes it clears last.
            row(
                "SYNTHHTR",
                MENU_CONDITION_CLAIM,
                "item=52850;when=CM_QUAL_SYNTH_HEATER=VAL_SYNTH_HEATER",
                "any",
                "any"
            ),
            // One job list configuring two modules: the same statement on each.
            row("SYNTHIMC", MENU_CONDITION_CLAIM, "item=53470", "any", "any"),
            // Named by its software download; two tests, trimmed and sorted.
            row(
                "SYNTHSOD",
                MENU_CONDITION_CLAIM,
                "item=41850;when=CM_QUAL_SYNTH_MARKET=VAL_SYNTH_ROW&CM_QUAL_SYNTH_SOD=VAL_SYNTH_SOD",
                "any",
                "any"
            ),
            // Named by its job list; offered on every car.
            row("SYNTHTCU", MENU_CONDITION_CLAIM, "item=53470", "any", "any"),
            // Named by its title. The same title under another parent is
            // not a configure-module procedure and is not recorded.
            row(
                "SYNTHTV",
                MENU_CONDITION_CLAIM,
                "item=42100;when=CM_QUAL_SYNTH_TV=VAL_SYNTH_TV",
                "any",
                "any"
            ),
        ]
    );
}

#[test]
fn a_menu_without_its_programme_and_year_is_refused() {
    assert!(ConfigurationMenuAdapter::new(source("f9-config-menu", MENU), "SYNTHA", " ").is_err());
    assert!(ConfigurationMenuAdapter::new(source("f9-config-menu", MENU), "", "MY10").is_err());
}
