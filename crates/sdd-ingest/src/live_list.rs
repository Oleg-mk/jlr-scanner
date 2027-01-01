//! What SDD draws live out of a module and what goes with each of its codes,
//! into the library's own form (`ADR-0061`).
//!
//! The places and the names are handed in by programme, as they were
//! gathered. How a number is read is said by SDD's published scales, as it
//! is for the catalogue: a number on a scale that says nothing of it, or
//! that no file is of, is a count nobody can read, and is left out.
//!
//! What the same module's nearest kin know beyond its own list is kept beside
//! it, and apart from it (`ADR-0064`).

use crate::did::escape_state_name;
use crate::live_kin::LiveKin;
use crate::scales::{its_own_name, of_this_identifier, told};
use crate::{
    evidence_class_for, qualified_applicability, slugify, validation_state_for, ConverterCatalogue,
    ConverterInfo,
};
use knowledge::{
    live_list_id, Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceId,
    EvidenceRecord, IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord,
    KnowledgeValue, LiveList, LivePlace, LiveScale, LiveValue, LiveValueOf, SourceLocator,
    SourceRecord, Wording, YearConstraint, KNOWLEDGE_SCHEMA_VERSION, LIVE_LIST_CLAIM,
};
use serde::Deserialize;
use std::collections::BTreeMap;

pub const LIVE_LIST_PARSER_ID: &str = "sdd-live-list";
pub const LIVE_LIST_PARSER_VERSION: &str = "2";

/// The numbers of one programme, as they were gathered.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Gathered {
    pub(crate) programme: String,
    /// Which cars a place is for, each once.
    pub(crate) cars: Vec<String>,
    pub(crate) modules: BTreeMap<String, GatheredModule>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct GatheredModule {
    pub(crate) values: Vec<GatheredValue>,
    #[serde(default)]
    codes: BTreeMap<String, Vec<GatheredOf>>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct GatheredValue {
    pub(crate) name: String,
    #[serde(default)]
    rus: String,
    pub(crate) at: Vec<GatheredPlace>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct GatheredPlace {
    /// `0x0324`.
    pub(crate) id: String,
    /// How long the answer is.
    pub(crate) size: usize,
    /// `0..1`.
    pub(crate) bytes: String,
    pub(crate) mask: String,
    pub(crate) shift: u32,
    pub(crate) scale: String,
    pub(crate) cars: usize,
}

/// A number of the module's own by its place, or `RLM:17` of another.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum GatheredOf {
    Own(usize),
    Another(String),
}

/// The Ukrainian of the names and of the states, by SDD's English. It is
/// written for this product and comes with the library.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct LiveWords {
    #[serde(default)]
    pub names: BTreeMap<String, String>,
    #[serde(default)]
    pub states: BTreeMap<String, String>,
    /// The Russian of a state where SDD's own says another thing.
    #[serde(default)]
    pub russian: BTreeMap<String, String>,
}

/// What of the lists did not come into the library, and what has no words.
#[derive(Clone, Debug, Default)]
pub struct LiveLeftOut {
    pub numbers: usize,
    pub lists: usize,
    /// Scales with no file, and scales that do not say how a count is read,
    /// each with how many places are on it.
    pub scales: BTreeMap<String, usize>,
    /// Without Ukrainian, each with its Russian.
    pub names: BTreeMap<String, String>,
    pub states: BTreeMap<String, String>,
}

/// SDD's scales in two languages, our words, and what the kin of each module
/// know.
pub struct LiveListAdapter<'a> {
    pub scales: &'a ConverterCatalogue,
    pub russian: &'a ConverterCatalogue,
    pub words: &'a LiveWords,
    pub kin: &'a LiveKin,
}

/// A module's list on its way: each of its cars and of its scales once.
#[derive(Default)]
struct Making {
    list: LiveList,
    scales: BTreeMap<LiveScale, u32>,
    cars: BTreeMap<String, u32>,
}

impl LiveListAdapter<'_> {
    /// One record for every module of the programme `gathered` is of.
    pub fn batch(
        &self,
        source: &SourceRecord,
        gathered: &str,
        left_out: &mut LiveLeftOut,
    ) -> Result<IngestionBatch, KnowledgeError> {
        source.validate()?;
        let gathered: Gathered = serde_json::from_str(gathered)
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let mut modules = BTreeMap::new();
        for (module, its) in &gathered.modules {
            let (mut making, places) = self.module(its, &gathered.cars, left_out)?;
            self.beyond(&mut making, &gathered.programme, module, left_out)?;
            modules.insert(module, (making.list, places));
        }
        let mut applicability = qualified_applicability();
        applicability.vehicle_program = DimensionConstraint::one_of([gathered.programme.clone()])?;
        applicability.model_year = YearConstraint::Any;
        let mut evidence = Vec::new();
        let mut records = Vec::new();
        for (module, (list, _)) in &modules {
            let mut list = list.clone();
            for (code, looked_at) in &gathered.modules[*module].codes {
                let of = |one: &GatheredOf| match one {
                    GatheredOf::Own(at) => {
                        let (_, places) = &modules[module];
                        Some(LiveValueOf::Own(*places.get(at)?))
                    }
                    GatheredOf::Another(named) => {
                        let (other, at) = named.split_once(':')?;
                        let (other, (_, places)) = modules.get_key_value(&other.to_string())?;
                        let at = places.get(&at.parse().ok()?)?;
                        Some(LiveValueOf::Another((*other).clone(), *at))
                    }
                };
                let looked_at: Vec<LiveValueOf> = looked_at.iter().filter_map(of).collect();
                match looked_at.is_empty() {
                    true => left_out.lists += 1,
                    false => drop(list.codes.insert(code.clone(), looked_at)),
                }
            }
            if list.values.is_empty() && list.codes.is_empty() {
                continue;
            }
            let (evidence_id, record) =
                a_record(source, &gathered.programme, module, &list, &applicability)?;
            evidence.push(EvidenceRecord {
                id: evidence_id,
                source_id: source.id.clone(),
                evidence_class: Some(evidence_class_for(source.source_type)),
                locator: SourceLocator {
                    description: format!(
                        "what is drawn live of {module} of {}: {} numbers, {} codes, \
                         {} more of the same module in other cars",
                        gathered.programme,
                        list.values.len(),
                        list.codes.len(),
                        list.beyond.len()
                    ),
                    document_page: None,
                    document_section: Some("live list".into()),
                    record_key: None,
                    capture_timestamp_us: None,
                },
                excerpt: None,
                notes: None,
            });
            records.push(record);
        }
        Ok(IngestionBatch {
            schema_version: KNOWLEDGE_SCHEMA_VERSION,
            source: source.clone(),
            evidence,
            records,
        })
    }

    /// The numbers of a module that can be read, and where each of those
    /// handed in stands among them.
    fn module(
        &self,
        its: &GatheredModule,
        cars: &[String],
        left_out: &mut LiveLeftOut,
    ) -> Result<(Making, BTreeMap<usize, u32>), KnowledgeError> {
        let mut making = Making::default();
        let mut places = BTreeMap::new();
        for (at, value) in its.values.iter().enumerate() {
            let mut stands = Vec::new();
            for place in &value.at {
                let whose = cars.get(place.cars).ok_or_else(|| {
                    KnowledgeError::Parse(format!("{}: cars that are not described", value.name))
                })?;
                match self.place(&mut making, place, whose, left_out)? {
                    Some(place) => stands.push(place),
                    None => *left_out.scales.entry(place.scale.clone()).or_default() += 1,
                }
            }
            if stands.is_empty() {
                left_out.numbers += 1;
                continue;
            }
            places.insert(at, making.list.values.len() as u32);
            let value = self.value(value, stands, left_out);
            making.list.values.push(value);
        }
        Ok((making, places))
    }

    /// What its nearest kin know beyond the list, put apart from it.
    fn beyond(
        &self,
        making: &mut Making,
        programme: &str,
        module: &str,
        left_out: &mut LiveLeftOut,
    ) -> Result<(), KnowledgeError> {
        for known in self.kin.beyond(programme, module) {
            // What nobody can read was told of with the kin's own list.
            if let Some(place) = self.place(making, &known.place, &known.whose, left_out)? {
                let value = self.value(&known.value, vec![place], left_out);
                making.list.beyond.push(value);
            }
        }
        Ok(())
    }

    /// A place with the cars it is for and the scale it is on, or nothing
    /// where the scale cannot be read by.
    fn place(
        &self,
        making: &mut Making,
        place: &GatheredPlace,
        whose: &str,
        left_out: &mut LiveLeftOut,
    ) -> Result<Option<LivePlace>, KnowledgeError> {
        let Some(scale) = self.scale(place, left_out)? else {
            return Ok(None);
        };
        let Making { list, scales, cars } = making;
        let scale = *scales.entry(scale).or_insert_with_key(|scale| {
            list.scales.push(scale.clone());
            list.scales.len() as u32 - 1
        });
        let cars = *cars.entry(whose.to_string()).or_insert_with(|| {
            list.cars.push(whose.to_string());
            list.cars.len() as u32 - 1
        });
        Ok(Some(LivePlace {
            cars,
            identifier: identifier(&place.id)?,
            place: format!(
                "bytes={};size={};mask={};shift={}",
                place.bytes, place.size, place.mask, place.shift
            ),
            scale,
        }))
    }

    /// A number by its names, and where it stands.
    fn value(
        &self,
        value: &GatheredValue,
        places: Vec<LivePlace>,
        left_out: &mut LiveLeftOut,
    ) -> LiveValue {
        let first = places.first().map_or(0, |place| place.identifier);
        let eng = its_own_name(first, &value.name).into_owned();
        let rus = its_own_name(first, &value.rus).into_owned();
        let ukr = self.words.names.get(&eng).cloned();
        if ukr.is_none() {
            left_out.names.insert(eng.clone(), rus.clone());
        }
        LiveValue {
            name: Wording {
                eng,
                rus,
                ukr: ukr.unwrap_or_default(),
            },
            places,
        }
    }

    /// How the number of a place is read: nothing where its scale says
    /// neither a number nor a state of it.
    fn scale(
        &self,
        place: &GatheredPlace,
        left_out: &mut LiveLeftOut,
    ) -> Result<Option<LiveScale>, KnowledgeError> {
        let Some(scale) = self.scales.get(&place.scale) else {
            return Ok(None);
        };
        let asked = identifier(&place.id)?;
        let scale = &*of_this_identifier(asked, scale);
        let mask = place.mask.strip_prefix("0x").unwrap_or(&place.mask);
        let mask = u64::from_str_radix(mask, 16).map_err(|_| {
            KnowledgeError::Parse(format!("{}: {} is no mask", place.id, place.mask))
        })?;
        let its = told(scale, mask as f64);
        let is_a_number = its
            .encoding
            .split(';')
            .any(|part| part.starts_with("scale="));
        if !is_a_number && scale.states.is_empty() {
            return Ok(None);
        }
        let mut states = BTreeMap::new();
        if let Some(russian) = self.russian.get(&place.scale) {
            let russian = &*of_this_identifier(asked, russian);
            let theirs = russian.states.iter().map(|theirs| {
                let mut same = scale.states.iter();
                let same = same.find(|it| it.low == theirs.low && it.high == theirs.high);
                let right = same.and_then(|it| self.words.russian.get(&it.name));
                Some(right.unwrap_or(&theirs.name).as_str())
            });
            insert_states(&mut states, "rus", russian, theirs);
        }
        for state in &scale.states {
            if !self.words.states.contains_key(&state.name) {
                left_out.states.entry(state.name.clone()).or_default();
            }
        }
        let ours = scale
            .states
            .iter()
            .map(|state| self.words.states.get(&state.name).map(String::as_str));
        insert_states(&mut states, "ukr", scale, ours);
        Ok(Some(LiveScale {
            encoding: its.encoding,
            unit: its.unit,
            states,
        }))
    }
}

/// The states of a scale by their names in one language: those it has words
/// for.
fn insert_states<'a>(
    states: &mut BTreeMap<String, String>,
    language: &str,
    scale: &ConverterInfo,
    names: impl Iterator<Item = Option<&'a str>>,
) {
    let named: Vec<String> = scale
        .states
        .iter()
        .zip(names)
        .filter_map(|(state, name)| {
            let name = escape_state_name(name?);
            Some(format!("{}..{}={name}", state.low, state.high))
        })
        .collect();
    if !named.is_empty() {
        states.insert(language.to_string(), format!("states={}", named.join("|")));
    }
}

pub(crate) fn identifier(written: &str) -> Result<u16, KnowledgeError> {
    written
        .strip_prefix("0x")
        .and_then(|digits| u16::from_str_radix(digits, 16).ok())
        .ok_or_else(|| KnowledgeError::Parse(format!("{written} is no identifier")))
}

fn a_record(
    source: &SourceRecord,
    programme: &str,
    module: &str,
    list: &LiveList,
    applicability: &Applicability,
) -> Result<(EvidenceId, KnowledgeRecord), KnowledgeError> {
    let place = slugify(&format!("{programme}-{module}"), "the live list's module")?;
    let evidence_id = EvidenceId::new(format!("{}.ev.{place}", source.id.0))?;
    let record = KnowledgeRecord {
        id: format!("{}.{place}", source.id.0),
        entity: KnowledgeEntity {
            kind: EntityKind::DiagnosticCapability,
            id: live_list_id(module),
        },
        key: ClaimKey::Custom {
            name: LIVE_LIST_CLAIM.into(),
        },
        value: KnowledgeValue::Text {
            value: serde_json::to_string(list)
                .map_err(|error| KnowledgeError::Parse(error.to_string()))?,
        },
        applicability: applicability.clone(),
        evidence_ids: vec![evidence_id.clone()],
        validation_state: validation_state_for(source.source_type),
    };
    Ok((evidence_id, record))
}
