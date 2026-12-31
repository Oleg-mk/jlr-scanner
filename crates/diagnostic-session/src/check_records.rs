//! What the checks of SDD's have in common in the library: a record of their
//! parts, once for every car; a record for each model-year that has the
//! check; a module by the name SDD has for it; and the year, where a menu asks
//! for that.

use crate::causes::stated;
use crate::conditions::{parse_ways, CarQualifiers};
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

/// How a qualifier that is the car's year is named, and how it says one: the
/// year itself, or that year and all after it.
const A_YEAR: &str = "_YEAR";
const THE_YEAR: &str = "VAL_";
const AND_AFTER: &str = "_ONWARDS";

/// A menu may ask for the year itself, by a word of the configuration's. The
/// car's number says that too.
pub(crate) fn say_the_year(car: &mut CarQualifiers, year: Option<u16>, when: Option<&str>) {
    let Some(year) = year else { return };
    let from = |value: &str| {
        let said = value.strip_prefix(THE_YEAR)?;
        let (said, and_after) = match said.strip_suffix(AND_AFTER) {
            Some(said) => (said, true),
            None => (said, false),
        };
        said.parse::<u16>().ok().map(|said| (said, and_after))
    };
    let ways = when.map(parse_ways).unwrap_or_default();
    let asked = ways.iter().flatten();
    let asked: Vec<_> = asked
        .filter(|one| one.qualifier.ends_with(A_YEAR))
        .filter_map(|one| Some((&one.qualifier, &one.value, from(&one.value)?)))
        .collect();
    for (qualifier, ..) in &asked {
        if !car.values(qualifier).is_empty() {
            continue;
        }
        // The year itself before one it only comes after.
        let its = |and_after: bool| {
            let mut of_it = asked.iter().filter(|(of, ..)| of == qualifier);
            of_it.find(|(_, _, (from, after))| match and_after {
                true => *after && year >= *from,
                false => !*after && year == *from,
            })
        };
        let value = its(false)
            .or_else(|| its(true))
            .map(|(_, value, _)| value.to_string());
        car.hold(qualifier, &value.unwrap_or(format!("{THE_YEAR}{year}")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_is_the_menus_own_word_for_it_and_one_and_all_after_it() {
        let when = "CM_QUAL_X_YEAR=VAL_2015_ONWARDS|CM_QUAL_X_YEAR=VAL_2016";
        let said = |year: Option<u16>, before: Option<&str>| {
            let mut car = CarQualifiers::default();
            if let Some(value) = before {
                car.hold("CM_QUAL_X_YEAR", value);
            }
            say_the_year(&mut car, year, Some(when));
            car.values("CM_QUAL_X_YEAR").join(" ")
        };
        assert_eq!(said(Some(2014), None), "VAL_2014");
        assert_eq!(said(Some(2015), None), "VAL_2015_ONWARDS");
        assert_eq!(said(Some(2016), None), "VAL_2016");
        assert_eq!(said(Some(2018), None), "VAL_2015_ONWARDS");
        assert_eq!(said(None, None), "");
        // The configuration's own word stands.
        assert_eq!(
            said(Some(2016), Some("VAL_2015_ONWARDS")),
            "VAL_2015_ONWARDS"
        );
    }
}
