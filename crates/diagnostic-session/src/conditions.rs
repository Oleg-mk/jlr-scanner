//! What SDD's menu asks of a car, held against what is known of this one
//! (`ADR-0036`, amendment of 2026-12-19, the second).
//!
//! SDD puts a procedure on a car's menu when every condition of one of the
//! ways it is offered holds: the car's qualifier has a value or, turned
//! round, has not. It knows a qualifier's value from the car it was told of
//! — the engine, its capacity, and what its own list of cars states of that
//! variant — and from the configuration it read out of the car. A value it
//! does not know it asks the technician to choose.
//!
//! This product asks nobody. A way whose conditions all hold is the car's;
//! one with a condition the car fails is not; one that hangs on a qualifier
//! nothing here knows stays open, and what is done with an open way is the
//! rule of whoever plans the run (`routine_runs`).

use std::collections::{BTreeMap, BTreeSet};

/// The qualifier of the engine and of its capacity, as SDD's tables name
/// them (`sdd-ingest` records them so; a test asserts the literals agree).
pub const ENGINE_QUALIFIER: &str = "CM_ENGINE_TYPE";
pub const ENGINE_SUB_TYPE_QUALIFIER: &str = "CM_ENGINE_SUB_TYPE";
/// The programme and the model-year marker, which a description always
/// states where it states anything.
pub const MODEL_QUALIFIER: &str = "CM_MODEL";
pub const YEAR_QUALIFIER: &str = "CM_YEAR_BREAKPOINT";

/// What is held of a qualifier a variant has no value for: [`CarQualifiers::hold`]
/// takes no empty value, so nothing else is written so.
const NO_VALUE: &str = "";

/// One test: the car's qualifier has this value, or has not.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Condition {
    pub qualifier: String,
    pub value: String,
    pub negated: bool,
}

/// The ways of a record's `when`: parted by `|`, the conditions of one way
/// by `&`, each `QUALIFIER=VALUE` or `QUALIFIER!=VALUE`. A way with a part
/// that cannot be read is left out: nothing can say it holds.
pub fn parse_ways(text: &str) -> Vec<Vec<Condition>> {
    text.split('|')
        .filter_map(|way| {
            way.split('&')
                .map(|part| {
                    let (qualifier, value) = part.split_once('=')?;
                    let (qualifier, negated) = match qualifier.strip_suffix('!') {
                        Some(qualifier) => (qualifier, true),
                        None => (qualifier, false),
                    };
                    let (qualifier, value) = (qualifier.trim(), value.trim());
                    (!qualifier.is_empty() && !value.is_empty()).then(|| Condition {
                        qualifier: qualifier.to_string(),
                        value: value.to_string(),
                        negated,
                    })
                })
                .collect::<Option<Vec<Condition>>>()
        })
        .filter(|way| !way.is_empty())
        .collect()
}

/// Whether SDD's menu offers something on this car, as far as is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Every condition of one way holds.
    Holds,
    /// Every way has a condition this car fails.
    Fails,
    /// No way holds for certain, and these qualifiers are what it hangs on.
    Open(BTreeSet<String>),
}

/// More than one value is held, and nothing says which is the car's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotSettled;

/// What is known of one car in the words SDD's menus ask by.
///
/// SDD compares a value without regard to the case it is written in, so the
/// names and the values are kept in capitals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CarQualifiers {
    /// Qualifier -> the values the car holds. More than one where the
    /// sources do not settle it: two variants the description may be, two
    /// parameters of the configuration setting it two ways.
    held: BTreeMap<String, BTreeSet<String>>,
    /// The qualifiers this car's configuration can set, read or not.
    by_configuration: BTreeSet<String>,
    configuration_read: bool,
    /// The qualifiers SDD's list of cars states for a variant: one value to
    /// a variant, so more than one held is a description that may be
    /// several variants - an engine, or its capacity, not stated.
    by_variant: BTreeSet<String>,
}

impl CarQualifiers {
    /// One more value the car holds for a qualifier.
    pub fn hold(&mut self, qualifier: &str, value: &str) {
        let (qualifier, value) = (capitals(qualifier), capitals(value));
        if !qualifier.is_empty() && !value.is_empty() {
            self.held.entry(qualifier).or_default().insert(value);
        }
    }

    /// SDD's list of cars states this value for a variant the description
    /// may be.
    pub fn hold_of_a_variant(&mut self, qualifier: &str, value: &str) {
        self.by_variant.insert(capitals(qualifier));
        self.hold(qualifier, value);
    }

    /// SDD's list of cars gives a variant the description may be no value
    /// for a qualifier. No condition asks for that by name: a value beside
    /// it is another variant's, and is this car's only once the two are told
    /// apart.
    pub fn hold_none_of_a_variant(&mut self, qualifier: &str) {
        let qualifier = capitals(qualifier);
        self.by_variant.insert(qualifier.clone());
        self.held
            .entry(qualifier)
            .or_default()
            .insert(NO_VALUE.into());
    }

    /// The configuration of this car has an option that sets the qualifier.
    pub fn configuration_can_set(&mut self, qualifier: &str) {
        self.by_configuration.insert(capitals(qualifier));
    }

    /// The configuration was read out of the car, whatever it set.
    pub fn configuration_was_read(&mut self) {
        self.configuration_read = true;
    }

    pub fn is_configuration_read(&self) -> bool {
        self.configuration_read
    }

    /// The values held for a qualifier; empty where nothing is known.
    pub fn values(&self, qualifier: &str) -> Vec<&str> {
        self.held
            .get(&capitals(qualifier))
            .into_iter()
            .flatten()
            .map(String::as_str)
            .filter(|value| *value != NO_VALUE)
            .collect()
    }

    /// The value held where one and only one is: nothing where the car has
    /// none, or nothing is known. Two held, or one variant's beside another
    /// that has none, do not say which is the car's.
    pub fn settled(&self, qualifier: &str) -> Result<Option<&str>, NotSettled> {
        let mut held = self.held.get(&capitals(qualifier)).into_iter().flatten();
        match (held.next(), held.next()) {
            (_, Some(_)) => Err(NotSettled),
            (one, None) => Ok(one.map(String::as_str).filter(|one| *one != NO_VALUE)),
        }
    }

    /// SDD's list of cars has a variant the description may be.
    pub fn is_of_the_list(&self) -> bool {
        !self.by_variant.is_empty()
    }

    /// The configuration would say one of these, and has not been read.
    pub fn waits_for_configuration(&self, qualifiers: &BTreeSet<String>) -> bool {
        !self.configuration_read
            && qualifiers
                .iter()
                .any(|qualifier| self.by_configuration.contains(&capitals(qualifier)))
    }

    /// Stating the engine, or its capacity, would say one of these: the
    /// engine itself, or what SDD's list of cars states by the variant.
    pub fn waits_for_the_engine(&self, qualifiers: &BTreeSet<String>) -> bool {
        qualifiers.iter().any(|qualifier| {
            let qualifier = capitals(qualifier);
            qualifier == ENGINE_QUALIFIER
                || qualifier == ENGINE_SUB_TYPE_QUALIFIER
                || self.by_variant.contains(&qualifier)
        })
    }

    /// Nothing is known of this qualifier after all.
    pub fn forget(&mut self, qualifier: &str) {
        self.held.remove(&capitals(qualifier));
    }

    /// Whether the car's value passes: `None` where it is not known, or two
    /// are held and only one of them does. A value is given in capitals.
    pub(crate) fn passes(&self, qualifier: &str, test: impl Fn(&str) -> bool) -> Option<bool> {
        let mut held = self.held.get(&capitals(qualifier))?.iter();
        let first = test(held.next()?);
        held.all(|value| test(value) == first).then_some(first)
    }

    fn holds(&self, condition: &Condition) -> Option<bool> {
        let wanted = capitals(&condition.value);
        self.passes(&condition.qualifier, |value| {
            (value == wanted) != condition.negated
        })
    }

    /// The offer of a procedure by its ways. No way at all is an offer on
    /// every car: the record names no condition.
    pub fn offer(&self, ways: &[Vec<Condition>]) -> Offer {
        offer_by(ways, |condition| {
            self.holds(condition)
                .ok_or_else(|| capitals(&condition.qualifier))
        })
    }
}

/// The offer of something by its ways, each condition answered by `holds`: by
/// what it hangs on where nothing says.
pub(crate) fn offer_by<T>(ways: &[Vec<T>], holds: impl Fn(&T) -> Result<bool, String>) -> Offer {
    if ways.is_empty() {
        return Offer::Holds;
    }
    let mut hangs_on = BTreeSet::new();
    for way in ways {
        let mut open = BTreeSet::new();
        let mut failed = false;
        for condition in way {
            match holds(condition) {
                Ok(true) => {}
                Ok(false) => {
                    failed = true;
                    break;
                }
                Err(qualifier) => {
                    open.insert(qualifier);
                }
            }
        }
        if failed {
            continue;
        }
        if open.is_empty() {
            return Offer::Holds;
        }
        hangs_on.extend(open);
    }
    if hangs_on.is_empty() {
        Offer::Fails
    } else {
        Offer::Open(hangs_on)
    }
}

fn capitals(text: &str) -> String {
    text.trim().to_ascii_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(held: &[(&str, &str)]) -> CarQualifiers {
        let mut car = CarQualifiers::default();
        for (qualifier, value) in held {
            car.hold(qualifier, value);
        }
        car
    }

    fn open(qualifiers: &[&str]) -> Offer {
        Offer::Open(qualifiers.iter().map(|name| name.to_string()).collect())
    }

    #[test]
    fn the_ways_of_a_record_are_read_with_the_condition_turned_round() {
        assert_eq!(
            parse_ways("CM_ENGINE_TYPE=V6DIESEL&CM_QUAL_DPF!=VAL_DPF_FITTED|CM_ENGINE_TYPE=V8NA"),
            vec![
                vec![
                    Condition {
                        qualifier: "CM_ENGINE_TYPE".into(),
                        value: "V6DIESEL".into(),
                        negated: false,
                    },
                    Condition {
                        qualifier: "CM_QUAL_DPF".into(),
                        value: "VAL_DPF_FITTED".into(),
                        negated: true,
                    },
                ],
                vec![Condition {
                    qualifier: "CM_ENGINE_TYPE".into(),
                    value: "V8NA".into(),
                    negated: false,
                }],
            ]
        );
        assert!(parse_ways("").is_empty());
        // A way that cannot be read is no way; the one beside it still is.
        assert_eq!(parse_ways("nonsense|CM_A=B").len(), 1);
        assert!(parse_ways("CM_A=B&nonsense").is_empty());
    }

    #[test]
    fn a_way_holds_when_every_condition_of_it_does() {
        let ways = parse_ways("CM_ENGINE_TYPE=V6DIESEL&CM_QUAL_DPF=VAL_DPF_FITTED");
        // No word on either: it hangs on both.
        assert_eq!(
            CarQualifiers::default().offer(&ways),
            open(&["CM_ENGINE_TYPE", "CM_QUAL_DPF"])
        );
        // The engine is the one asked for; the filter is not known.
        assert_eq!(
            car(&[("CM_ENGINE_TYPE", "V6Diesel")]).offer(&ways),
            open(&["CM_QUAL_DPF"])
        );
        // Both known: without regard to the case they are written in.
        assert_eq!(
            car(&[
                ("cm_engine_type", "v6diesel"),
                ("CM_QUAL_DPF", "VAL_DPF_FITTED")
            ])
            .offer(&ways),
            Offer::Holds
        );
        // One condition failed is the way failed, whatever else is open.
        assert_eq!(
            car(&[("CM_ENGINE_TYPE", "V8NA")]).offer(&ways),
            Offer::Fails
        );
        // No condition at all is an offer on every car.
        assert_eq!(CarQualifiers::default().offer(&[]), Offer::Holds);
    }

    #[test]
    fn a_condition_turned_round_holds_on_every_other_value() {
        let ways = parse_ways("CM_ENGINE_TYPE!=V8DIESEL");
        assert_eq!(
            car(&[("CM_ENGINE_TYPE", "V8NA")]).offer(&ways),
            Offer::Holds
        );
        assert_eq!(
            car(&[("CM_ENGINE_TYPE", "V8DIESEL")]).offer(&ways),
            Offer::Fails
        );
        assert_eq!(
            CarQualifiers::default().offer(&ways),
            open(&["CM_ENGINE_TYPE"])
        );
    }

    #[test]
    fn one_way_of_several_is_enough_and_all_must_fail_for_none() {
        let ways =
            parse_ways("CM_ENGINE_TYPE=V6DIESEL|CM_ENGINE_TYPE=V8NA&CM_QUAL_SEATS=VAL_MEMORY");
        assert_eq!(
            car(&[("CM_ENGINE_TYPE", "V6DIESEL")]).offer(&ways),
            Offer::Holds
        );
        assert_eq!(
            car(&[("CM_ENGINE_TYPE", "V8NA")]).offer(&ways),
            open(&["CM_QUAL_SEATS"])
        );
        assert_eq!(
            car(&[("CM_ENGINE_TYPE", "V8SC")]).offer(&ways),
            Offer::Fails
        );
    }

    #[test]
    fn two_values_held_settle_only_what_neither_is() {
        // The description may be either of two variants of the engine.
        let car = car(&[("CM_ENGINE_SUB_TYPE", "2.7L"), ("CM_ENGINE_SUB_TYPE", "3L")]);
        assert_eq!(
            car.offer(&parse_ways("CM_ENGINE_SUB_TYPE=3L")),
            open(&["CM_ENGINE_SUB_TYPE"])
        );
        assert_eq!(
            car.offer(&parse_ways("CM_ENGINE_SUB_TYPE=5L")),
            Offer::Fails
        );
        assert_eq!(
            car.offer(&parse_ways("CM_ENGINE_SUB_TYPE!=5L")),
            Offer::Holds
        );
    }

    #[test]
    fn what_the_configuration_would_say_waits_for_it_until_it_is_read() {
        let mut car = CarQualifiers::default();
        car.configuration_can_set("CM_QUAL_DPF");
        let dpf: BTreeSet<String> = ["CM_QUAL_DPF".to_string()].into();
        let year: BTreeSet<String> = ["CM_QUAL_VIN_YEAR".to_string()].into();
        assert!(car.waits_for_configuration(&dpf));
        // Nothing of this car's configuration sets it: reading would not help.
        assert!(!car.waits_for_configuration(&year));
        car.configuration_was_read();
        assert!(!car.waits_for_configuration(&dpf));
        assert!(car.waits_for_the_engine(&["CM_ENGINE_SUB_TYPE".to_string()].into()));
        assert!(!car.waits_for_the_engine(&dpf));
        // What SDD's list of cars states by the variant is settled by the
        // engine: two variants, two values, until the engine is stated.
        car.hold_of_a_variant("CM_QUAL_POWERTRAIN", "VAL_STANDARD");
        car.hold_of_a_variant("CM_QUAL_POWERTRAIN", "VAL_HYBRID");
        assert!(car.waits_for_the_engine(&["CM_QUAL_POWERTRAIN".to_string()].into()));
    }
}
