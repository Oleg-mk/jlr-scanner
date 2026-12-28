//! Which screen of SDD's help on a code a car is given (`ADR-0054`).
//!
//! A document of help says whose its code is and offers screens, each to the
//! cars its rows name: a model of a model-year and, where the engines of one
//! model-year are told different things, the engine, its capacity or another
//! value SDD's list of cars states. Of the rows none of whose conditions the
//! car fails SDD takes the ones with the most conditions it meets, and of
//! equals the first. A condition on what nobody says of the car counts for
//! nothing.
//!
//! Until 2026-12-28 the conditions beside the model-year were not read, and
//! the first screen of a model-year was every engine's.
//!
//! Three things are not as SDD has them. A screen whose name says the engine
//! it is written for, and whose rows do not, is that engine's. Of equals the
//! first that says anything is taken. And where the answers differ by what
//! nobody says of the car, none of them is given.

use crate::variant::CarList;
use crate::xml::child_element;
use crate::{qualifier_name, ENGINE_QUALIFIER, ENGINE_SUB_TYPE_QUALIFIER};
use knowledge::{Applicability, DimensionConstraint, KnowledgeError};
use roxmltree::Node;
use std::collections::BTreeMap;

/// The words by which the name of a screen says the engine it is for. Where
/// a row of such a screen names an engine as well, it is this one.
const ENGINES_IN_NAMES: [(&str, &str); 5] = [
    ("V6DIESEL", "V6DIESEL"),
    ("V8DIESEL", "V8DIESEL"),
    ("V8D", "V8DIESEL"),
    ("GTDI", "GTDI"),
    ("AJ126", "V6SC"),
];

/// What SDD's list states of a car, name to value.
type Car = BTreeMap<String, String>;
/// What a row asks of it, the names in capitals. SDD compares a value without
/// regard to the case it is written in.
type Conditions = Vec<(String, String)>;

/// Whom something is told: every car of the model-year, or those of one
/// engine, or of one capacity of it.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct OfEngine {
    engine: Option<String>,
    capacity: Option<String>,
}

impl OfEngine {
    /// The record is of these cars alone.
    pub fn narrow(&self, applicability: &mut Applicability) -> Result<(), KnowledgeError> {
        if let Some(engine) = &self.engine {
            applicability.powertrain = DimensionConstraint::one_of([engine.clone()])?;
        }
        if let Some(capacity) = &self.capacity {
            applicability.variant = DimensionConstraint::one_of([capacity.clone()])?;
        }
        Ok(())
    }

    /// What it adds to the name of a record.
    pub fn in_a_name(&self) -> String {
        [&self.engine, &self.capacity]
            .into_iter()
            .flatten()
            .map(|word| format!("-{word}"))
            .collect()
    }
}

/// What is said of the code in one module of one model-year, for one failure
/// type.
pub(crate) struct Place<'a, T> {
    /// The first entry of the document that names the place.
    pub qualifier: Node<'a, 'a>,
    pub fault_type: Option<&'a str>,
    pub told: Vec<Told<'a, T>>,
}

pub(crate) struct Told<'a, T> {
    pub of: OfEngine,
    /// The number of the choice that led to it.
    pub data_name: &'a str,
    pub what: T,
}

/// Whose the code is, and the choice of screens it leads to.
struct Entry<'a> {
    qualifier: Node<'a, 'a>,
    data_name: &'a str,
    conditions: Conditions,
}

/// A screen and the cars it is offered to.
struct Offer<'a> {
    screen: &'a str,
    rows: Vec<((&'a str, &'a str), Conditions)>,
}

/// What the document says at every place it names. `says` is what a screen
/// says, by its number: nothing where it is empty.
pub(crate) fn told_of_places<'a, T: Copy + PartialEq>(
    root: Node<'a, 'a>,
    cars: &CarList,
    says: impl Fn(&str) -> Option<T>,
) -> Vec<Place<'a, T>> {
    let choices = choices(root);
    let mut places: BTreeMap<_, Vec<Entry<'a>>> = BTreeMap::new();
    for selection in elements(
        child_element(root, "dtcDescriptionQualification"),
        "dtcDescriptionSelection",
    ) {
        // The fault-type screen is the one that carries causes and actions;
        // the general one stands in when there is none.
        let data_name = selection
            .attribute("faultTypeHelpScreenDataNameId")
            .or_else(|| selection.attribute("helpScreenDataNameId"))
            .unwrap_or_default();
        for qualifier in elements(Some(selection), "dtcQualifier") {
            let Some(model_year) = model_year(qualifier) else {
                continue;
            };
            let module = qualifier.attribute("module");
            places
                .entry((model_year, module, selection.attribute("faultType")))
                .or_default()
                .push(Entry {
                    qualifier,
                    data_name,
                    conditions: conditions(qualifier),
                });
        }
    }
    let nobody_known = [Car::new()];
    places
        .into_iter()
        .map(|((model_year, _, fault_type), entries)| {
            let listed = match cars.of(model_year.0, model_year.1) {
                [] => &nobody_known[..],
                listed => listed,
            };
            let said = listed
                .iter()
                .map(|car| said_to(car, model_year, &entries, &choices, &says))
                .collect();
            Place {
                qualifier: entries[0].qualifier,
                fault_type,
                told: by_engine(listed, said),
            }
        })
        .collect()
}

/// What one car is told, and the choice that led to it.
fn said_to<'a, T: Copy + PartialEq>(
    car: &Car,
    model_year: (&str, &str),
    entries: &[Entry<'a>],
    choices: &BTreeMap<&str, Vec<Offer<'a>>>,
    says: &impl Fn(&str) -> Option<T>,
) -> Option<(&'a str, T)> {
    let mut found = Vec::new();
    for (entry, unsaid) in best(entries, |entry| fit(&entry.conditions, car)) {
        let offers = choices.get(entry.data_name).map_or(&[][..], Vec::as_slice);
        // Of the rows of one screen SDD counts the last that fits.
        let fits = |offer: &Offer| {
            offer
                .rows
                .iter()
                .filter(|(of, _)| *of == model_year)
                .filter_map(|(_, conditions)| fit(conditions, car))
                .next_back()
        };
        for (offer, too) in best(offers, fits) {
            found.extend(says(offer.screen).map(|what| (entry.data_name, what, unsaid || too)));
        }
    }
    let (data_name, what, _) = *found.first()?;
    let unsaid = found.iter().any(|(_, _, unsaid)| *unsaid);
    let differ = found.iter().any(|(_, other, _)| *other != what);
    (!(unsaid && differ)).then_some((data_name, what))
}

/// How many of the conditions a car meets, and whether nobody says whether it
/// meets another. Nothing where it fails one.
fn fit(conditions: &Conditions, car: &Car) -> Option<(usize, bool)> {
    let mut met = 0;
    let mut unsaid = false;
    for (name, value) in conditions {
        match car.get(name) {
            None => unsaid = true,
            Some(own) if own.eq_ignore_ascii_case(value) => met += 1,
            Some(_) => return None,
        }
    }
    Some((met, unsaid))
}

/// Those that fit best, in their order, each with whether nobody says it
/// fits for certain.
fn best<T>(offers: &[T], fits: impl Fn(&T) -> Option<(usize, bool)>) -> Vec<(&T, bool)> {
    let fitting: Vec<_> = offers
        .iter()
        .filter_map(|offer| fits(offer).map(|(met, unsaid)| (offer, met, unsaid)))
        .collect();
    let most = fitting.iter().map(|(_, met, _)| *met).max();
    fitting
        .into_iter()
        .filter(|(_, met, _)| Some(*met) == most)
        .map(|(offer, _, unsaid)| (offer, unsaid))
        .collect()
}

/// What each of the cars is told, by their engines where it is not one and
/// the same.
fn by_engine<'a, T: Copy + PartialEq>(
    cars: &[Car],
    said: Vec<Option<(&'a str, T)>>,
) -> Vec<Told<'a, T>> {
    let one_thing = |said: &[Option<(&'a str, T)>]| {
        let first = said.first().copied().flatten()?;
        said.iter()
            .all(|other| other.is_some_and(|(_, what)| what == first.1))
            .then_some(first)
    };
    let told = |engine: Option<&str>, capacity: Option<&str>, (data_name, what)| Told {
        of: OfEngine {
            engine: engine.map(str::to_string),
            capacity: capacity.map(str::to_string),
        },
        data_name,
        what,
    };
    if let Some(one) = one_thing(&said) {
        return vec![told(None, None, one)];
    }
    let mut engines: BTreeMap<&str, BTreeMap<Option<&str>, Vec<_>>> = BTreeMap::new();
    for (car, said) in cars.iter().zip(said) {
        if let Some(engine) = car.get(ENGINE_QUALIFIER) {
            let capacity = car.get(ENGINE_SUB_TYPE_QUALIFIER).map(String::as_str);
            let capacities = engines.entry(engine).or_default();
            capacities.entry(capacity).or_default().push(said);
        }
    }
    let mut list = Vec::new();
    for (engine, capacities) in engines {
        let of_all: Vec<_> = capacities.values().flatten().copied().collect();
        match one_thing(&of_all) {
            Some(one) => list.push(told(Some(engine), None, one)),
            // An engine the list gives no capacity cannot be told from the
            // others by it.
            None => list.extend(capacities.iter().filter_map(|(capacity, said)| {
                Some(told(Some(engine), Some((*capacity)?), one_thing(said)?))
            })),
        }
    }
    list
}

/// The choices of the document by their numbers, each its screens in order.
fn choices<'a>(root: Node<'a, 'a>) -> BTreeMap<&'a str, Vec<Offer<'a>>> {
    let names: BTreeMap<&str, &str> = elements(child_element(root, "helpScreenList"), "helpScreen")
        .filter_map(|screen| Some((screen.attribute("id")?, screen.attribute("name")?)))
        .collect();
    let mut choices = BTreeMap::new();
    for choice in elements(
        child_element(root, "helpScreenQualification"),
        "helpScreenDataName",
    ) {
        let Some(number) = choice.attribute("id") else {
            continue;
        };
        let offers = elements(Some(choice), "helpScreenSelection").filter_map(|selection| {
            let screen = selection.attribute("helpScreenId")?;
            let named = names.get(screen).and_then(|name| engine_in(name));
            let rows = elements(Some(selection), "helpScreenQualifier")
                .filter_map(|row| {
                    let mut conditions = conditions(row);
                    if !conditions.iter().any(|(name, _)| name == ENGINE_QUALIFIER) {
                        conditions.extend(
                            named.map(|engine| (ENGINE_QUALIFIER.to_string(), engine.to_string())),
                        );
                    }
                    Some((model_year(row)?, conditions))
                })
                .collect();
            Some(Offer { screen, rows })
        });
        choices.insert(number, offers.collect());
    }
    choices
}

/// The engine the name of a screen says it is written for.
fn engine_in(name: &str) -> Option<&'static str> {
    name.split('_').find_map(|word| {
        ENGINES_IN_NAMES
            .iter()
            .find(|(written, _)| word.eq_ignore_ascii_case(written))
            .map(|(_, engine)| *engine)
    })
}

fn model_year<'a>(row: Node<'a, 'a>) -> Option<(&'a str, &'a str)> {
    Some((row.attribute("model")?, row.attribute("year")?))
}

/// What a row asks of a car beside its model and model-year.
fn conditions(row: Node<'_, '_>) -> Conditions {
    elements(Some(row), "qual")
        .filter_map(|asked| {
            let name = qualifier_name(asked.attribute("type")?);
            let value = asked.attribute("value")?.trim();
            Some((name.to_ascii_uppercase(), value.to_string()))
        })
        .filter(|(name, value)| !name.is_empty() && !value.is_empty())
        .collect()
}

fn elements<'a>(
    parent: Option<Node<'a, 'a>>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'a>> {
    parent
        .into_iter()
        .flat_map(|parent| parent.children())
        .filter(move |node| node.has_tag_name(name))
}
