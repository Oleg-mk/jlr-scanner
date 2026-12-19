//! How SDD runs a module's routines, from its run profiles (`ADR-0036`,
//! amendment of 2026-12-19).
//!
//! A module's own index says which routines exist (`crate::mdx`): a number,
//! a name, the sessions it is allowed in. It does not say how SDD runs one.
//! A second document of the programme-year does, `MDX_PROFILE_<CAR>.xml`:
//! one `<run_routine>` per procedure, naming the module, the routine, the
//! diagnostic session it is run in and whether the module is unlocked
//! first, how long it is given, the bytes sent with its start, whether its
//! results are asked for and how the first byte of that answer is judged.
//! A third, the configuration menu, says on which engines each procedure is
//! offered.
//!
//! Until 2026-12-19 only the index was read, and `ADR-0036` said from it
//! that no routine names a security level, a time or a parameter. The
//! profiles name all three. What is recorded here is SDD's own way of
//! running a routine, as it stands, and nothing in this crate sends any of
//! it.
//!
//! A procedure SDD unlocks the module for is recorded as that and no more:
//! the level and the bytes of it are left in the document, because this
//! product does not open a module's security and has no use for them.

use crate::platform::{parse_hex, slug};
use crate::{
    child_element, child_text, evidence_class_for, qualified_applicability, validation_state_for,
    ModelYearTimeline, YEAR_BREAKPOINT_DIMENSION,
};
use knowledge::{
    Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceId, EvidenceRecord,
    IngestionAdapter, IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord,
    KnowledgeValue, SourceLocator, SourceRecord, ValidationState,
};
use roxmltree::Node;
use std::collections::{BTreeMap, BTreeSet};

pub const ROUTINE_PROFILE_PARSER_ID: &str = "sdd-routine-profile";
const PARSER_VERSION: &str = "1.0.0";

/// Namespace of how SDD runs a routine on a module. The identifier is the
/// routine's; the encoding is `key=value;…`:
///
/// - `procedure` — SDD's own name of the procedure, `PCMD_4024`;
/// - `access` — `protected` where SDD unlocks the module first, and then
///   nothing below is written; `open` otherwise;
/// - `session` — `01` or `03`, the session SDD puts the module in before
///   the start; absent where SDD leaves the session as it finds it;
/// - `time_ms` — how long the routine is given;
/// - `start` — the option record of the start, in hex, absent where there
///   is none; `stored` where SDD computes it in an earlier step;
/// - `results` — `yes` where SDD asks for the routine's results;
/// - `stop` — `yes` where SDD can stop it;
/// - `answer` — how the first byte of the results is judged: `completion`
///   (0 passed, 1 failed, 2 aborted), `state` (its low half: 0 passed,
///   1 failed, 2 still running), `any` where no byte is judged;
/// - `offered` — `yes` where the configuration menu of the programme-year
///   offers the procedure.
pub const ROUTINE_RUN_NAMESPACE: &str = "sdd_module_routine_run";

/// The engine a menu item or a module definition is qualified by: SDD writes
/// it under two names.
const ENGINE_QUALIFIERS: [&str; 2] = ["type", "CM_ENGINE_TYPE"];

/// On which engines something applies: on every one, or on those named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Engines {
    Every,
    Of(BTreeSet<String>),
}

impl Engines {
    fn join(&mut self, other: &BTreeSet<String>) {
        match self {
            _ if other.is_empty() => *self = Self::Every,
            Self::Every => {}
            Self::Of(engines) => engines.extend(other.iter().cloned()),
        }
    }
}

/// Which procedures of a run profile the configuration menu offers, and on
/// which engines each.
///
/// The menu is a flat list of items, each naming its parent, and a
/// condition on a parent holds for everything under it: the engine is as
/// often on the heading as on the item that runs the procedure.
#[derive(Clone, Debug, Default)]
pub struct ProcedureOffers {
    offered: BTreeMap<String, Engines>,
}

impl ProcedureOffers {
    pub fn read(menu: &str) -> Result<Self, KnowledgeError> {
        let document = roxmltree::Document::parse(menu)
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let root = document.root_element();
        if root.tag_name().name() != "configmenu" {
            return Err(KnowledgeError::Parse(format!(
                "expected a <configmenu> root, found <{}>",
                root.tag_name().name()
            )));
        }
        let items: Vec<Node<'_, '_>> = root
            .descendants()
            .filter(|node| node.is_element() && node.tag_name().name() == "menuitem")
            .collect();
        let by_id: BTreeMap<&str, Node<'_, '_>> = items
            .iter()
            .filter_map(|item| Some((item.attribute("id")?.trim(), *item)))
            .collect();
        let mut offered: BTreeMap<String, Engines> = BTreeMap::new();
        for item in &items {
            let targets: BTreeSet<&str> = item
                .descendants()
                .filter(|node| node.is_element() && node.tag_name().name() == "job")
                .filter_map(|job| job.attribute("target"))
                .map(str::trim)
                .filter(|target| !target.is_empty())
                .collect();
            if targets.is_empty() {
                continue;
            }
            let engines = engines_above(*item, &by_id);
            for target in targets {
                offered
                    .entry(target.to_string())
                    .and_modify(|known| known.join(&engines))
                    .or_insert_with(|| {
                        if engines.is_empty() {
                            Engines::Every
                        } else {
                            Engines::Of(engines.clone())
                        }
                    });
            }
        }
        Ok(Self { offered })
    }

    /// The engines the menu offers a procedure on; `None` where it offers it
    /// on no car of this programme-year.
    pub fn engines(&self, procedure: &str) -> Option<&Engines> {
        self.offered.get(procedure)
    }

    pub fn procedures(&self) -> impl Iterator<Item = (&str, &Engines)> {
        self.offered
            .iter()
            .map(|(procedure, engines)| (procedure.as_str(), engines))
    }
}

/// The engines an item is offered on: those its own condition names, or
/// those of the nearest heading above it that names any. Empty for an item
/// under no engine condition at all.
fn engines_above(item: Node<'_, '_>, by_id: &BTreeMap<&str, Node<'_, '_>>) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut at = Some(item);
    while let Some(node) = at {
        let engines: BTreeSet<String> = node
            .children()
            .filter(|child| child.is_element() && child.tag_name().name() == "qualifier")
            .flat_map(|qualifier| qualifier.children())
            .filter(|child| child.is_element() && child.tag_name().name() == "qual")
            .filter(|qual| {
                qual.attribute("type").is_some_and(|kind| {
                    ENGINE_QUALIFIERS
                        .iter()
                        .any(|name| kind.trim().eq_ignore_ascii_case(name))
                })
            })
            .filter_map(|qual| qual.attribute("value"))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .collect();
        if !engines.is_empty() {
            return engines;
        }
        let parent = node.attribute("parentid").map(str::trim).unwrap_or("");
        // A list that names its parents can name them in a ring.
        if !seen.insert(parent.to_string()) {
            break;
        }
        at = by_id.get(parent).copied();
    }
    BTreeSet::new()
}

/// One programme-year's run profile.
///
/// The document names the car nowhere, so the programme and the marker are
/// given to the adapter, as they are for a module's index; SDD's own list of
/// documents per car says which profile a programme-year has, and two
/// programme-years can share one.
#[derive(Clone, Debug)]
pub struct RoutineProfileAdapter {
    source: SourceRecord,
    program: String,
    marker: String,
    timeline: Option<ModelYearTimeline>,
    offers: ProcedureOffers,
    /// The engines each module document serves, for a procedure the menu
    /// names no engine for: the diesel controller's document is a diesel's.
    definition_engines: BTreeMap<String, BTreeSet<String>>,
}

impl RoutineProfileAdapter {
    pub fn new(
        source: SourceRecord,
        program: impl Into<String>,
        marker: impl Into<String>,
    ) -> Result<Self, KnowledgeError> {
        source.validate()?;
        let program = program.into();
        let marker = marker.into();
        if program.trim().is_empty() || marker.trim().is_empty() {
            return Err(KnowledgeError::InvalidRecord(
                "a run profile needs the programme and model-year marker it serves".into(),
            ));
        }
        Ok(Self {
            source,
            program,
            marker,
            timeline: None,
            offers: ProcedureOffers::default(),
            definition_engines: BTreeMap::new(),
        })
    }

    pub fn with_model_year_timeline(mut self, timeline: ModelYearTimeline) -> Self {
        self.timeline = Some(timeline);
        self
    }

    pub fn with_offers(mut self, offers: ProcedureOffers) -> Self {
        self.offers = offers;
        self
    }

    /// The engines a module document (`MDX_PCM_D`) serves.
    pub fn with_definition_engines(
        mut self,
        engines: impl IntoIterator<Item = (String, BTreeSet<String>)>,
    ) -> Self {
        self.definition_engines = engines
            .into_iter()
            .filter(|(_, engines)| !engines.is_empty())
            .collect();
        self
    }

    fn applicability(
        &self,
        module: &str,
        engines: Option<&BTreeSet<String>>,
    ) -> Result<Applicability, KnowledgeError> {
        let mut applicability = qualified_applicability();
        applicability.vehicle_program = DimensionConstraint::one_of([self.program.clone()])?;
        applicability.ecu_family = DimensionConstraint::one_of([module.to_string()])?;
        applicability.other.insert(
            YEAR_BREAKPOINT_DIMENSION.to_string(),
            DimensionConstraint::one_of([self.marker.clone()])?,
        );
        if let Some(timeline) = &self.timeline {
            if let Some(range) = timeline.range_for(&self.program, &self.marker)? {
                applicability.model_year = range;
            }
        }
        if let Some(engines) = engines {
            applicability.powertrain = DimensionConstraint::one_of(engines.iter().cloned())?;
        }
        applicability.validate()?;
        Ok(applicability)
    }

    /// The engines one procedure is for: the menu's, where it names any;
    /// otherwise those of the document that defines the routine.
    fn engines_of(&self, procedure: &str, definition: &str) -> Option<BTreeSet<String>> {
        match self.offers.engines(procedure) {
            Some(Engines::Of(engines)) => Some(engines.clone()),
            _ => self.definition_engines.get(definition).cloned(),
        }
    }
}

impl IngestionAdapter for RoutineProfileAdapter {
    fn parser_id(&self) -> &'static str {
        ROUTINE_PROFILE_PARSER_ID
    }

    fn parser_version(&self) -> &'static str {
        PARSER_VERSION
    }

    fn parse(&self, input: &str) -> Result<IngestionBatch, KnowledgeError> {
        let document = roxmltree::Document::parse(input)
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let mut evidence = BTreeMap::new();
        let mut records = BTreeMap::new();
        let mut taken = BTreeSet::new();
        for procedure in document
            .descendants()
            .filter(|node| node.is_element() && node.tag_name().name() == "run_routine")
        {
            let Some(name) = procedure
                .attribute("id")
                .map(str::trim)
                .filter(|name| !name.is_empty())
            else {
                continue;
            };
            // Two procedures of one name: SDD looks one up by its name and
            // takes the first it meets, so the others are never run.
            if !taken.insert(name.to_string()) {
                continue;
            }
            let Some(setup) = child_element(procedure, "routine_setup") else {
                continue;
            };
            let (Some(module), Some(identifier)) = (
                child_text(setup, "module").and_then(module_of),
                child_text(setup, "routine")
                    .and_then(|text| text.rsplit_once('_'))
                    .and_then(|(_, number)| parse_hex(number))
                    .and_then(|number| u16::try_from(number).ok()),
            ) else {
                continue;
            };
            let definition = child_text(setup, "definition")
                .unwrap_or_default()
                .trim_end_matches(".xml")
                .to_string();
            let encoding = encoding(name, procedure, setup, self.offers.engines(name).is_some());
            let engines = self.engines_of(name, &definition);
            let identifier_text = format!("0x{identifier:04X}");
            let record_id = format!(
                "{}.run.{}.{identifier:04x}.{}",
                self.source.id.0,
                slug(&module),
                slug(name)
            );
            let evidence_id = format!("{}.ev.{record_id}", self.source.id.0);
            let note = match &engines {
                Some(engines) => format!(
                    " (engines {})",
                    engines.iter().cloned().collect::<Vec<_>>().join(", ")
                ),
                None => String::new(),
            };
            evidence.insert(
                evidence_id.clone(),
                EvidenceRecord {
                    id: EvidenceId::new(evidence_id.clone())?,
                    source_id: self.source.id.clone(),
                    evidence_class: None,
                    locator: SourceLocator {
                        description: format!(
                            "{module} run_routine[@id='{name}'] {identifier_text}{note}"
                        ),
                        document_page: None,
                        document_section: Some("routine_profile".into()),
                        record_key: Some(format!("ROUTINE-{identifier_text}")),
                        capture_timestamp_us: None,
                    },
                    excerpt: Some(
                        format!("{module} {name}: {encoding}")
                            .chars()
                            .take(500)
                            .collect(),
                    ),
                    notes: None,
                },
            );
            records.insert(
                record_id.clone(),
                KnowledgeRecord {
                    id: record_id,
                    entity: KnowledgeEntity {
                        kind: EntityKind::DiagnosticCapability,
                        id: format!("ROUTINE-{identifier_text}"),
                    },
                    key: ClaimKey::IdentifierDefinition {
                        namespace: ROUTINE_RUN_NAMESPACE.to_string(),
                    },
                    value: KnowledgeValue::IdentifierDefinition {
                        identifier: identifier_text,
                        encoding: Some(encoding),
                        unit: None,
                    },
                    applicability: self.applicability(&module, engines.as_ref())?,
                    evidence_ids: vec![EvidenceId::new(evidence_id)?],
                    validation_state: ValidationState::Unverified,
                },
            );
        }
        let class = evidence_class_for(self.source.source_type);
        let state = validation_state_for(self.source.source_type);
        Ok(IngestionBatch {
            schema_version: knowledge::KNOWLEDGE_SCHEMA_VERSION,
            source: self.source.clone(),
            evidence: evidence
                .into_values()
                .map(|mut record: EvidenceRecord| {
                    record.evidence_class = Some(class);
                    record
                })
                .collect(),
            records: records
                .into_values()
                .map(|mut record: KnowledgeRecord| {
                    record.validation_state = state;
                    record
                })
                .collect(),
        })
    }
}

/// The module a procedure is run on, as the rest of the library names it:
/// SDD writes a system's module here as `AAM_SYSTEM_A`. `generic` is the
/// pattern the other entries are written from, and no module.
fn module_of(name: &str) -> Option<String> {
    let family = knowledge::system_family(name.trim());
    (!family.is_empty() && !family.eq_ignore_ascii_case("generic")).then(|| family.to_string())
}

/// What one procedure says of its run, in the fields of
/// [`ROUTINE_RUN_NAMESPACE`].
fn encoding(name: &str, procedure: Node<'_, '_>, setup: Node<'_, '_>, offered: bool) -> String {
    let mut fields: Vec<(&str, String)> = vec![("procedure", name.replace([';', '='], "_"))];
    let session = child_text(setup, "session").unwrap_or_default();
    let yes = |said: bool| if said { "yes" } else { "" }.to_string();
    if session.contains("UNLOCKED") || child_element(setup, "sec_level").is_some() {
        fields.push(("access", "protected".into()));
        fields.push(("offered", yes(offered)));
        return join(&fields);
    }
    fields.push(("access", "open".into()));
    fields.push((
        "session",
        match session {
            "DEFAULT" => "01".into(),
            "EXTENDED_LOCKED" => "03".into(),
            _ => String::new(),
        },
    ));
    fields.push((
        "time_ms",
        child_text(setup, "time")
            .and_then(|text| text.parse::<u32>().ok())
            .map(|time| time.to_string())
            .unwrap_or_default(),
    ));
    fields.push((
        "start",
        option_record(procedure, "routine_start_parameters"),
    ));
    let results = child_element(procedure, "routine_request_results_parameters");
    fields.push(("results", yes(results.is_some())));
    fields.push((
        "stop",
        yes(child_element(procedure, "routine_stop_parameters").is_some()),
    ));
    if results.is_some() {
        fields.push((
            "answer",
            judged(child_text(procedure, "specification")).into(),
        ));
    }
    fields.push(("offered", yes(offered)));
    join(&fields)
}

/// How the first byte of a results answer is judged, by the specification a
/// procedure names. Where it names none SDD reads the second one's byte.
fn judged(specification: Option<&str>) -> &'static str {
    match specification {
        None => "completion",
        Some(text) if text.starts_with("GGDS_002") => "completion",
        Some(text) if text.starts_with("GGDS_003") => "state",
        Some(_) => "any",
    }
}

/// The option record a procedure sends with one of its steps, in hex;
/// `stored` where SDD takes it from an earlier step of its own.
fn option_record(procedure: Node<'_, '_>, parameters: &str) -> String {
    let Some(record) = child_element(procedure, parameters).and_then(|step| {
        step.descendants()
            .find(|node| node.is_element() && node.tag_name().name() == "option_record")
    }) else {
        return String::new();
    };
    let mut bytes = String::new();
    for location in record
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "location")
    {
        let text: String = location
            .text()
            .unwrap_or_default()
            .split_whitespace()
            .collect();
        let digits = text
            .strip_prefix("0x")
            .or_else(|| text.strip_prefix("0X"))
            .unwrap_or(&text);
        let literal = location.attribute("type") == Some("literal")
            && !digits.is_empty()
            && digits.len() % 2 == 0
            && digits.bytes().all(|byte| byte.is_ascii_hexdigit());
        if !literal {
            return "stored".into();
        }
        bytes.push_str(&digits.to_ascii_uppercase());
    }
    bytes
}

fn join(fields: &[(&str, String)]) -> String {
    fields
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join(";")
}
