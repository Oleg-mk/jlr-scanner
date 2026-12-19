//! F9 golden test for what SDD's own list of cars states of each variant
//! (`ADR-0036`, amendment of 2026-12-19, the second): the qualifier values
//! its menus ask a car for that no configuration file holds.

use knowledge::{
    sha256_bytes, ClaimKey, ContentFingerprint, DimensionConstraint, EntityKind, KnowledgeStore,
    KnowledgeValue, RedistributionStatus, SourceId, SourceRecord, SourceType,
};
use sdd_ingest::{VariantQualifiersAdapter, VARIANT_QUALIFIERS_CLAIM, YEAR_BREAKPOINT_DIMENSION};

const MANIFEST: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_vehicle_manifest.xml");

fn source() -> SourceRecord {
    SourceRecord {
        id: SourceId::new("f9-cars").unwrap(),
        title: "F9 list of cars fixture".into(),
        source_type: SourceType::Synthetic,
        origin: "F9 golden test".into(),
        source_locator: "fixtures/knowledge/synthetic".into(),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(MANIFEST.as_bytes())).unwrap(),
        ),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

fn one_of(value: &str) -> DimensionConstraint {
    DimensionConstraint::one_of([value.to_string()]).unwrap()
}

#[test]
fn a_variant_says_the_values_sdd_states_for_it_under_its_engine_and_capacity() {
    let mut store = KnowledgeStore::new();
    store
        .ingest(&VariantQualifiersAdapter::new(source()).unwrap(), MANIFEST)
        .unwrap();
    // The variant that names no car is not a record. The one that states
    // nothing beside its engine still says the engine.
    assert_eq!(store.record_count(), 3);
    assert_eq!(
        store
            .get_record("f9-cars.variant.syntha_my10_v8synth")
            .expect("the variant of an engine alone")
            .value,
        KnowledgeValue::Text {
            value: "CM_ENGINE_TYPE=V8SYNTH".into()
        }
    );

    let plain = store
        .get_record("f9-cars.variant.syntha_my10_v6synth")
        .expect("the variant of the one engine");
    assert_eq!(plain.entity.kind, EntityKind::VehicleProgram);
    assert_eq!(plain.entity.id, "SYNTHA");
    assert_eq!(
        plain.key,
        ClaimKey::Custom {
            name: VARIANT_QUALIFIERS_CLAIM.into()
        }
    );
    // Sorted, as SDD states them.
    assert_eq!(
        plain.value,
        KnowledgeValue::Text {
            value: "CM_ENGINE_TYPE=V6SYNTH&CM_QUAL_SYNTH_FUEL=VAL_SYNTH_DIESEL&CM_QUAL_SYNTH_POWERTRAIN=VAL_SYNTH_STANDARD"
                .into()
        }
    );
    assert_eq!(plain.applicability.vehicle_program, one_of("SYNTHA"));
    assert_eq!(
        plain.applicability.other.get(YEAR_BREAKPOINT_DIMENSION),
        Some(&one_of("MY10"))
    );
    assert_eq!(plain.applicability.powertrain, one_of("V6SYNTH"));
    assert!(!matches!(
        plain.applicability.variant,
        DimensionConstraint::OneOf { .. }
    ));

    let hybrid = store
        .get_record("f9-cars.variant.syntha_my10_hysynth_3l")
        .expect("the variant of an engine and its capacity");
    assert_eq!(
        hybrid.value,
        KnowledgeValue::Text {
            value: "CM_ENGINE_SUB_TYPE=3L&CM_ENGINE_TYPE=HYSYNTH&CM_QUAL_SYNTH_POWERTRAIN=VAL_SYNTH_HYBRID"
                .into()
        }
    );
    assert_eq!(hybrid.applicability.powertrain, one_of("HYSYNTH"));
    assert_eq!(hybrid.applicability.variant, one_of("3L"));
}

#[test]
fn another_document_is_refused() {
    let error = knowledge::IngestionAdapter::parse(
        &VariantQualifiersAdapter::new(source()).unwrap(),
        "<configmenu/>",
    )
    .unwrap_err();
    assert!(error.to_string().contains("vehicle_master"), "{error}");
}
