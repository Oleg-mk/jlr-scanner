//! What a module may be read by on this car, and what of it is looked at with
//! each of its fault codes (`ADR-0061`).
//!
//! The catalogue lists a module's identifiers and the numbers in them. SDD's
//! live screen draws more: its list has every number once, with each of the
//! places it is read from on one car or another. The two are put together
//! here. Where both tell the same bits, the catalogue's word stays.
//!
//! A number of the list is offered where one of its places is this car's. A
//! condition that turns on what is not known leaves the place open, and the
//! module itself says whether it has it; of two open places that are not the
//! same nobody can say which is right, and the number is not offered.
//!
//! Beside them stands what SDD reads of the same module in other cars like
//! this one, and not in this one (`ADR-0064`).

use crate::causes::stated;
use crate::conditions::{parse_ways, CarQualifiers, Offer};
use crate::decode::{parse_encoding, placed_span, Encoding};
use crate::dtc_text::{RUSSIAN, UKRAINIAN};
use crate::identifier_summary;
use app_contracts::{CodeLiveValue, CodeLiveValues, ModuleLiveList};
use diagnostic_environment::{
    evidence_of, DiagnosticEnvironmentResolver, PlanEvidenceTrace, ReadableIdentifier,
    ReadableParameter, ReadableQualification,
};
use knowledge::{
    live_list_id, ApplicabilityResolution, EntityKind, KnowledgeEntity, KnowledgeStore, LiveList,
    LivePlace, LiveScale, LiveValue, LiveValueOf, ValidationState, VehicleContext, LIVE_LIST_CLAIM,
};
use std::collections::{BTreeMap, BTreeSet};

/// What a module may be read by on this car.
#[derive(Clone, Debug, Default)]
pub struct ReadBy {
    pub identifiers: Vec<ReadableIdentifier>,
    /// `P0087` -> what is looked at with it: the numbers, then what is one of
    /// a few states, each in SDD's order.
    pub codes: BTreeMap<String, Vec<LookedAt>>,
    /// What the module may have beyond those, for SDD reads it of the same
    /// module in other cars like this one: none of it is among `identifiers`,
    /// and only the module can say whether it has it.
    pub beyond: Vec<ReadableIdentifier>,
}

/// A number looked at with a fault code, by the names it is read under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookedAt {
    pub ecu_family: String,
    pub identifier: u16,
    pub parameter: String,
    /// A quantity or a count, and not one of a few states.
    pub is_measured: bool,
}

impl LookedAt {
    /// The same in a window's words.
    pub(crate) fn summary(&self) -> CodeLiveValue {
        CodeLiveValue {
            ecu_family: self.ecu_family.clone(),
            identifier: format!("0x{:04X}", self.identifier),
            parameter: self.parameter.clone(),
            is_measured: self.is_measured,
        }
    }
}

/// For each of the numbers asked for, what the module's list calls by the
/// first of its names that is there; nothing where this car has none of it.
pub(crate) fn called<'a>(
    store: &KnowledgeStore,
    context: &VehicleContext,
    car: &CarQualifiers,
    ecu_family: &str,
    numbers: impl Iterator<Item = &'a [String]>,
) -> Vec<Option<LookedAt>> {
    let module = Module::of(store, context, car, ecu_family);
    let named = |name: &String| {
        module.lists.iter().find_map(|(list, places)| {
            let mut values = list.values.iter();
            let at = values.position(|value| value.name.eng == *name)?;
            module.looked_at(places.get(at))
        })
    };
    numbers.map(|names| names.iter().find_map(named)).collect()
}

/// The identifiers a module is read by on this car.
pub(crate) fn identifiers(
    store: &KnowledgeStore,
    context: &VehicleContext,
    car: &CarQualifiers,
    ecu_family: &str,
) -> BTreeSet<u16> {
    let module = Module::of(store, context, car, ecu_family);
    module.identifiers.into_keys().collect()
}

pub(crate) fn of_module(
    store: &KnowledgeStore,
    context: &VehicleContext,
    car: &CarQualifiers,
    ecu_family: &str,
) -> ReadBy {
    let module = Module::of(store, context, car, ecu_family);
    let mut others: BTreeMap<String, Module> = BTreeMap::new();
    let mut codes = BTreeMap::new();
    for (list, places) in &module.lists {
        for (code, values) in &list.codes {
            let mut looked_at: Vec<LookedAt> = Vec::new();
            for value in values {
                let found = match value {
                    LiveValueOf::Own(at) => module.looked_at(places.get(*at as usize)),
                    LiveValueOf::Another(name, at) => {
                        let other = others
                            .entry(name.clone())
                            .or_insert_with(|| Module::of(store, context, car, name));
                        let places = other.lists.first().map(|(_, places)| places);
                        other.looked_at(places.and_then(|places| places.get(*at as usize)))
                    }
                };
                looked_at.extend(found.filter(|found| !looked_at.contains(found)));
            }
            if looked_at.is_empty() {
                continue;
            }
            looked_at.sort_by_key(|found| !found.is_measured);
            // What the module's own name says goes before the second one's.
            codes.entry(code.clone()).or_insert(looked_at);
        }
    }
    ReadBy {
        identifiers: module.identifiers.into_values().collect(),
        codes,
        beyond: module.beyond.into_values().collect(),
    }
}

/// The same in a window's words.
pub(crate) fn told(ecu_family: &str, read_by: &ReadBy) -> ModuleLiveList {
    let codes = read_by.codes.iter().map(|(code, values)| CodeLiveValues {
        code: code.clone(),
        values: values.iter().map(LookedAt::summary).collect(),
    });
    let identifiers = read_by.identifiers.iter().cloned();
    ModuleLiveList {
        ecu_family: ecu_family.to_string(),
        identifiers: identifiers.map(identifier_summary).collect(),
        codes: codes.collect(),
        beyond: read_by.beyond.len() as u32,
    }
}

/// Where a number of a list ended up: the identifier, and the name it has
/// there.
type Stands = Option<(u16, String)>;
/// What a list is worth as knowledge.
type Worth = (Vec<PlanEvidenceTrace>, ValidationState);

struct Module {
    ecu_family: String,
    identifiers: BTreeMap<u16, ReadableIdentifier>,
    beyond: BTreeMap<u16, ReadableIdentifier>,
    /// SDD's lists of the module, under each name it has, with where each of
    /// their numbers stands.
    lists: Vec<(LiveList, Vec<Stands>)>,
}

impl Module {
    fn of(
        store: &KnowledgeStore,
        context: &VehicleContext,
        car: &CarQualifiers,
        ecu_family: &str,
    ) -> Self {
        let own = DiagnosticEnvironmentResolver::readable_identifiers(store, context, ecu_family);
        let mut module = Self {
            ecu_family: ecu_family.to_string(),
            identifiers: own.into_iter().map(|one| (one.identifier, one)).collect(),
            beyond: BTreeMap::new(),
            lists: Vec::new(),
        };
        let mut lists: Vec<(LiveList, Worth)> = Vec::new();
        for name in store.names_of_module(ecu_family) {
            let about = KnowledgeEntity {
                kind: EntityKind::DiagnosticCapability,
                id: live_list_id(&name),
            };
            for record in store.records_about(&about) {
                if record.applicability.resolve(context) == ApplicabilityResolution::NotApplicable {
                    continue;
                }
                let Some(list) = stated::<LiveList>(record, LIVE_LIST_CLAIM) else {
                    continue;
                };
                let worth = (evidence_of(store, record), record.validation_state);
                lists.push((list, worth));
            }
        }
        let places = lists
            .iter()
            .map(|(list, worth)| module.take(list, car, worth));
        let places: Vec<Vec<Stands>> = places.collect();
        // All of its own first, under either of its names.
        for (list, worth) in &lists {
            module.take_beyond(list, car, worth);
        }
        let lists = lists.into_iter().map(|(list, _)| list);
        module.lists = lists.zip(places).collect();
        module
    }

    /// The numbers of a list put beside what the module has already.
    fn take(&mut self, list: &LiveList, car: &CarQualifiers, worth: &Worth) -> Vec<Stands> {
        let offers = offers_of(list, car);
        // SDD names this very car.
        let named = ReadableQualification::Vehicle;
        list.values
            .iter()
            .map(|value| {
                let place = place_of(value, &offers)?;
                let scale = list.scales.get(place.scale as usize)?;
                let name = put(&mut self.identifiers, named, value, place, scale, worth)?;
                Some((place.identifier, name))
            })
            .collect()
    }

    /// What the list says of other cars' modules, less what this one's has
    /// already: SDD names the module, and not this car.
    fn take_beyond(&mut self, list: &LiveList, car: &CarQualifiers, worth: &Worth) {
        let offers = offers_of(list, car);
        let named = ReadableQualification::Module;
        for value in &list.beyond {
            let place = place_of(value, &offers);
            let is_new = |place: &&LivePlace| !self.identifiers.contains_key(&place.identifier);
            let Some(place) = place.filter(is_new) else {
                continue;
            };
            if let Some(scale) = list.scales.get(place.scale as usize) {
                put(&mut self.beyond, named, value, place, scale, worth);
            }
        }
    }

    fn looked_at(&self, stands: Option<&Stands>) -> Option<LookedAt> {
        let (identifier, name) = stands?.as_ref()?;
        let parameters = &self.identifiers.get(identifier)?.parameters;
        let parameter = parameters.iter().find(|one| one.name == *name)?;
        let states = parameter.encoding.as_deref().map(parse_encoding);
        let has_states = states.is_some_and(|its| !its.states.is_empty());
        let is_a_quantity = parameter.unit.as_deref().is_some_and(|unit| unit != "int");
        Some(LookedAt {
            ecu_family: self.ecu_family.clone(),
            identifier: *identifier,
            parameter: name.clone(),
            is_measured: is_a_quantity || !has_states,
        })
    }
}

/// Whose of this car's each of the list's cars are.
fn offers_of(list: &LiveList, car: &CarQualifiers) -> Vec<Offer> {
    let ways = list.cars.iter().map(|ways| parse_ways(ways));
    ways.map(|ways| car.offer(&ways)).collect()
}

/// One number put among the rest: under the name the same bits have already,
/// or as it is. None where its name is that of other bits of the identifier.
fn put(
    identifiers: &mut BTreeMap<u16, ReadableIdentifier>,
    qualification: ReadableQualification,
    value: &LiveValue,
    place: &LivePlace,
    scale: &LiveScale,
    (evidence, validation_state): &Worth,
) -> Option<String> {
    let encoding = format!("{};{}", place.place, scale.encoding);
    let its = parse_encoding(&encoding);
    let bits = bits_of(&its);
    let identifier = identifiers
        .entry(place.identifier)
        .or_insert_with(|| ReadableIdentifier {
            identifier: place.identifier,
            parameters: Vec::new(),
            evidence: evidence.clone(),
            validation_state: *validation_state,
            qualification,
        });
    for told in &mut identifier.parameters {
        let theirs = told.encoding.as_deref().map(parse_encoding);
        let theirs = theirs.unwrap_or_default();
        if bits.is_some() && bits_of(&theirs) == bits {
            // The states have our words in the list alone.
            if let (true, Some(ours)) = (
                theirs.states == its.states,
                scale.states.get(UKRAINIAN).cloned(),
            ) {
                told.encoding_texts
                    .entry(UKRAINIAN.to_string())
                    .or_insert(ours);
            }
            return Some(told.name.clone());
        }
        if told.name == value.name.eng {
            return None;
        }
    }
    let named = [(RUSSIAN, &value.name.rus), (UKRAINIAN, &value.name.ukr)];
    identifier.parameters.push(ReadableParameter {
        name: value.name.eng.clone(),
        encoding: Some(encoding),
        unit: scale.unit.clone(),
        name_texts: named
            .into_iter()
            .filter(|(_, name)| !name.is_empty())
            .map(|(language, name)| (language.to_string(), name.clone()))
            .collect(),
        encoding_texts: scale.states.clone(),
    });
    Some(value.name.eng.clone())
}

/// The place a number stands in on this car: the first that is its own, or
/// the only one that may be.
fn place_of<'a>(value: &'a LiveValue, offers: &[Offer]) -> Option<&'a LivePlace> {
    let offer = |place: &LivePlace| offers.get(place.cars as usize);
    let places = || value.places.iter();
    if let Some(own) = places().find(|place| offer(place) == Some(&Offer::Holds)) {
        return Some(own);
    }
    let mut open = places().filter(|place| matches!(offer(place), Some(Offer::Open(_))));
    let first = open.next()?;
    let same = |other: &LivePlace| {
        (other.identifier, &other.place, other.scale)
            == (first.identifier, &first.place, first.scale)
    };
    open.all(same).then_some(first)
}

/// The bits of the answer a parameter is told by: where the last of them is,
/// counted from the first bit of the answer, and how many they are. Where no
/// byte is named, they are where the reader takes them from.
fn bits_of(encoding: &Encoding) -> Option<(usize, usize)> {
    let (from, to) = placed_span(encoding, encoding.size.unwrap_or(0))?;
    let room = 8 * (to + 1).checked_sub(from)?;
    let many = match encoding.mask {
        Some(mask) => room.min(64 - mask.leading_zeros() as usize),
        None => room,
    };
    let last = (8 * to + 7).checked_sub(encoding.shift.unwrap_or(0) as usize)?;
    Some((last, many))
}
