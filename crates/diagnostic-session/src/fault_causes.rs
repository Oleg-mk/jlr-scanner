//! What may be wrong where this car keeps its fault codes (`ADR-0054`).
//!
//! SDD has something of its own to say for a module, a model-year and a
//! failure type. The right list is given or none is: the causes of the
//! neighbouring model-year would send a person to the wrong part.

use crate::causes::{stated, wording};
use app_contracts::{HeldFaultCode, ProcedureWording};
use knowledge::{
    ApplicabilityResolution, EntityKind, FaultCauses, KnowledgeEntity, KnowledgeStore,
    VehicleContext, Wording, FAULT_CAUSES_CLAIM,
};
use std::collections::BTreeMap;

/// For each of the codes, in their order, what may be wrong: nothing where
/// the data has no word of it on this car.
pub(crate) fn of_codes(
    store: &KnowledgeStore,
    context: &VehicleContext,
    codes: &[HeldFaultCode],
) -> Vec<Vec<ProcedureWording>> {
    let mut read: BTreeMap<String, Vec<FaultCauses>> = BTreeMap::new();
    let mut lists = Vec::with_capacity(codes.len());
    for held in codes {
        let names = store.names_in_words(&held.ecu_family);
        for name in &names {
            read.entry(name.clone())
                .or_insert_with(|| of_module(store, context, name));
        }
        let (code, kind) = parted(&held.code);
        // What is said of the failure type goes before what is said of the
        // code whatever its type, and the module's own name before the
        // second one SDD has for it.
        let told = [Some(kind), None].iter().find_map(|kind| {
            names
                .iter()
                .find_map(|name| the_one(read[name].iter().map(|causes| causes.of(code, *kind))))
        });
        let told = told.unwrap_or_default();
        lists.push(told.into_iter().map(|one| wording(Some(one))).collect());
    }
    lists
}

/// What SDD's help says for this module on cars this one may be.
fn of_module(store: &KnowledgeStore, context: &VehicleContext, name: &str) -> Vec<FaultCauses> {
    let module = KnowledgeEntity {
        kind: EntityKind::EcuFamily,
        id: name.to_string(),
    };
    store
        .records_about(&module)
        .filter(|record| {
            record.applicability.resolve(context) != ApplicabilityResolution::NotApplicable
        })
        .filter_map(|record| stated(record, FAULT_CAUSES_CLAIM))
        .collect()
}

/// The list, where the model-years this car may be of have one and the same;
/// an empty one where they differ, and nothing where none has any.
fn the_one<'a>(lists: impl Iterator<Item = Vec<&'a Wording>>) -> Option<Vec<&'a Wording>> {
    let mut lists = lists.filter(|list| !list.is_empty());
    let first = lists.next()?;
    match lists.all(|list| list == first) {
        true => Some(first),
        false => Some(Vec::new()),
    }
}

/// `P0235-94` is the code and its failure type; one written without a type is
/// of type nought.
fn parted(code: &str) -> (&str, u8) {
    let (code, kind) = code.trim().split_once('-').unwrap_or((code.trim(), ""));
    (code, u8::from_str_radix(kind, 16).unwrap_or(0))
}
