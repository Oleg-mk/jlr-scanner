//! What the checks of SDD's have in common in the library: a record of their
//! parts, once for every car; a record for each model-year that has the
//! check; and a module by the name SDD has for it.

use crate::causes::stated;
use diagnostic_environment::DiagnosticEnvironmentResolver;
use knowledge::{
    ApplicabilityResolution, EntityKind, KnowledgeEntity, KnowledgeStore, VehicleContext,
};
use serde::de::DeserializeOwned;

/// The parts of a check: nothing where the library is of an edition from
/// before it.
pub(crate) fn parts<T: DeserializeOwned>(
    store: &KnowledgeStore,
    id: &str,
    claim: &str,
) -> Option<T> {
    let every_car = KnowledgeEntity {
        kind: EntityKind::DiagnosticCapability,
        id: id.into(),
    };
    let mut records = store.records_about(&every_car);
    records.find_map(|record| stated(record, claim))
}

/// What is stated under the claim of the model-years this car may be of.
pub(crate) fn of_the_programme<T: DeserializeOwned>(
    store: &KnowledgeStore,
    context: &VehicleContext,
    claim: &str,
) -> Vec<T> {
    let Some(programme) = &context.vehicle_program else {
        return Vec::new();
    };
    let programme = KnowledgeEntity {
        kind: EntityKind::VehicleProgram,
        id: programme.clone(),
    };
    store
        .records_about(&programme)
        .filter(|record| {
            record.applicability.resolve(context) != ApplicabilityResolution::NotApplicable
        })
        .filter_map(|record| stated(record, claim))
        .collect()
}

/// The module of this car SDD calls by this name.
pub(crate) fn module_named(
    store: &KnowledgeStore,
    context: &VehicleContext,
    name: &str,
) -> Option<String> {
    DiagnosticEnvironmentResolver::enumerate_ecu_families(store, context)
        .into_iter()
        .filter(|family| family.resolution != ApplicabilityResolution::NotApplicable)
        .map(|family| family.ecu_family)
        .find(|family| {
            let mut names = store.names_of_module(family).into_iter();
            names.any(|one| one == name)
        })
}
