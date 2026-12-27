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
//! A third, the configuration menu, says on which cars each procedure is
//! offered: by the engine, and by whatever else SDD's menu asks of the car.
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

use crate::menu_item::{alone, attribute, routines_of, Around};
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
/// - `offered` — `yes` where an item of the programme-year's configuration
///   menu runs the procedure, `no` where the menu was read and none does;
/// - `conditions` — `read` where the menu was read by its whole rule, the
///   conditions of every item and heading with it, which is every record
///   made since the second amendment of 2026-12-19. A record without it is
///   of a copy made before: its `offered=yes` meant that an item names the
///   procedure, under conditions nobody had read, and is not taken for an
///   offer on any car;
/// - `when` — the conditions it is offered under, absent where it is
///   offered on every car: the ways parted by `|`, the conditions of one
///   way, all of which must hold, by `&`, each `QUALIFIER=VALUE` or
///   `QUALIFIER!=VALUE` (ADR-0036, amendment of 2026-12-19, the second);
/// - `own` — `yes` where an item of that menu runs the procedure and does
///   nothing else to the car, `no` where every item that runs it is a
///   larger procedure of which it is one step. A record without it is of a
///   copy made before anybody asked (the third amendment of 2026-12-19);
/// - `own_when` — the conditions of those items, written as `when` is;
/// - `before`, `after` — what SDD asks for before the routine and after it,
///   in its order, parted by `,`: `ignition_on`, `gear_park`, `wait_10s`,
///   `ignition_off`, `clear_codes`, `read_codes`, as `menu_item` reads them;
/// - `screens` — the screens such an item shows before the routine, by
///   their names: the one that says when the reset is needed is among them.
pub const ROUTINE_RUN_NAMESPACE: &str = "sdd_module_routine_run";

/// The qualifier of the engine, and of its capacity, as SDD's own tables
/// name them.
pub const ENGINE_QUALIFIER: &str = "CM_ENGINE_TYPE";
pub const ENGINE_SUB_TYPE_QUALIFIER: &str = "CM_ENGINE_SUB_TYPE";

/// Four qualifiers SDD's documents write under an older name: the engine,
/// its capacity, the programme and the model-year marker. SDD takes the old
/// name for the new one in whatever case it is written.
const OLD_NAMES: [(&str, &str); 4] = [
    ("type", ENGINE_QUALIFIER),
    ("subtype", ENGINE_SUB_TYPE_QUALIFIER),
    ("model", "CM_MODEL"),
    ("year", "CM_YEAR_BREAKPOINT"),
];

/// A qualifier's name as SDD's tables keep it.
pub fn qualifier_name(written: &str) -> String {
    let written = written.trim();
    OLD_NAMES
        .iter()
        .find(|(old, _)| written.eq_ignore_ascii_case(old))
        .map(|(_, name)| name.to_string())
        .unwrap_or_else(|| written.to_string())
}

/// One test a menu item puts to the car: its qualifier has this value, or,
/// turned round by `operator="NOT"`, has not.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MenuCondition {
    pub qualifier: String,
    pub value: String,
    pub negated: bool,
}

/// On which engines something applies: on every one, or on those named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Engines {
    Every,
    Of(BTreeSet<String>),
}

/// Which procedures of a run profile the configuration menu runs, and on
/// which cars each.
///
/// SDD puts an item on a car's menu when every condition of the item holds
/// on that car, and hangs it under the item its `parentid` names. One id can
/// stand several times, each time under conditions of its own: the heading
/// of the diesel cars and the heading of the others. A procedure is
/// therefore offered in as many ways as there are items that run it and
/// chains of headings above them, and each way is the conditions of the item
/// and of every heading of one chain, all of which must hold.
///
/// Until 2026-12-19 only the engine was read out of this, from the nearest
/// heading that named one, and a condition turned round was read as it
/// stood: the procedure of every engine but one was recorded as that one's.
///
/// Beside the ways of every item that runs a procedure stand those of the
/// items that run it and nothing else, with what such an item asks for
/// around it (`menu_item`).
#[derive(Clone, Debug, Default)]
pub struct ProcedureOffers {
    offered: BTreeMap<String, Vec<BTreeSet<MenuCondition>>>,
    own: BTreeMap<String, OwnItem>,
}

/// The items of the menu that run one procedure and do nothing else to the
/// car: on which cars, and what they ask for around it.
#[derive(Clone, Debug, Default)]
pub struct OwnItem {
    ways: Vec<BTreeSet<MenuCondition>>,
    around: Around,
}

impl OwnItem {
    pub fn ways(&self) -> &[BTreeSet<MenuCondition>] {
        &self.ways
    }

    pub fn around(&self) -> &Around {
        &self.around
    }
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
        let mut by_id: BTreeMap<&str, Vec<Node<'_, '_>>> = BTreeMap::new();
        for item in &items {
            by_id.entry(attribute(*item, "id")).or_default().push(*item);
        }
        let mut above = Above::new(&by_id);
        let mut offered: BTreeMap<String, Vec<BTreeSet<MenuCondition>>> = BTreeMap::new();
        let mut owned: BTreeMap<String, OwnItem> = BTreeMap::new();
        for item in &items {
            let routines = routines_of(*item);
            if routines.is_empty() {
                continue;
            }
            let ways = above.ways_of(*item);
            if ways.is_empty() {
                continue;
            }
            for routine in &routines {
                offered
                    .entry(routine.to_string())
                    .or_default()
                    .extend(ways.iter().cloned());
            }
            if let Some((procedures, around)) = alone(*item) {
                for procedure in procedures {
                    let item = owned.entry(procedure.to_string()).or_default();
                    item.ways.extend(ways.iter().cloned());
                    item.around.join(around.clone());
                }
            }
        }
        Ok(Self {
            offered: offered
                .into_iter()
                .map(|(procedure, ways)| (procedure, widest(ways)))
                .collect(),
            own: owned
                .into_iter()
                .map(|(procedure, item)| {
                    let ways = widest(item.ways);
                    (procedure, OwnItem { ways, ..item })
                })
                .collect(),
        })
    }

    /// The ways the menu offers a procedure, each a set of conditions that
    /// must all hold; `None` where no item of the menu runs the procedure on
    /// any car of the programme-year.
    pub fn ways(&self, procedure: &str) -> Option<&[BTreeSet<MenuCondition>]> {
        self.offered.get(procedure).map(Vec::as_slice)
    }

    /// The engines the menu offers a procedure on; `None` where it offers it
    /// on no car. A way that names no engine, or only the engine it is not
    /// for, is a way of every engine: which one it leaves out is in its
    /// conditions.
    pub fn engines(&self, procedure: &str) -> Option<Engines> {
        let mut engines = BTreeSet::new();
        for way in self.offered.get(procedure)? {
            let named: Vec<&MenuCondition> = way
                .iter()
                .filter(|condition| {
                    !condition.negated && condition.qualifier.eq_ignore_ascii_case(ENGINE_QUALIFIER)
                })
                .collect();
            if named.is_empty() {
                return Some(Engines::Every);
            }
            engines.extend(named.into_iter().map(|condition| condition.value.clone()));
        }
        Some(Engines::Of(engines))
    }

    /// The conditions as a record carries them. `None` for a procedure
    /// offered on every car, and for one offered on none.
    pub fn when(&self, procedure: &str) -> Option<String> {
        written(self.offered.get(procedure)?)
    }

    /// The items that run this procedure and do nothing else to the car;
    /// `None` where every item that runs it does more, and where none does.
    pub fn own(&self, procedure: &str) -> Option<&OwnItem> {
        self.own.get(procedure)
    }

    pub fn procedures(&self) -> impl Iterator<Item = &str> {
        self.offered.keys().map(String::as_str)
    }

    /// Whether the menu offers a procedure to a car by these values alone:
    /// a qualifier's name, as SDD's tables keep it, and the car's value. A
    /// way counts where every condition of it is among them and holds.
    ///
    /// What SDD's list of cars states of one variant is such a set, and this
    /// is how a document of routines is told to serve that variant's engine:
    /// the menu runs one of its routines on that car and says so in the
    /// list's own terms - the diesel controller's on the hybrid, which the
    /// menu asks for by its powertrain. A condition on anything else - what
    /// the car's configuration would say - is not taken for granted here:
    /// a petrol engine of the diesel's capacity is not a diesel for want of
    /// knowing its filter. And a way that asks nothing says nothing of
    /// which car the document is for.
    pub fn offered_to(&self, procedure: &str, known: &BTreeMap<String, String>) -> bool {
        let held = |qualifier: &str| {
            known
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(qualifier))
                .map(|(_, value)| value.as_str())
        };
        self.offered.get(procedure).is_some_and(|ways| {
            ways.iter().any(|way| {
                !way.is_empty()
                    && way.iter().all(|condition| {
                        held(&condition.qualifier).is_some_and(|value| {
                            value.eq_ignore_ascii_case(&condition.value) != condition.negated
                        })
                    })
            })
        })
    }
}

/// Conditions as a record carries them: the ways parted by `|`, the
/// conditions of one by `&`, each `QUALIFIER=VALUE` or `QUALIFIER!=VALUE`.
/// `None` where one of the ways asks nothing, which is every car.
pub(crate) fn written(ways: &[BTreeSet<MenuCondition>]) -> Option<String> {
    if ways.iter().any(BTreeSet::is_empty) {
        return None;
    }
    let way = |way: &BTreeSet<MenuCondition>| {
        way.iter()
            .map(|condition| {
                format!(
                    "{}{}{}",
                    plain(&condition.qualifier),
                    if condition.negated { "!=" } else { "=" },
                    plain(&condition.value)
                )
            })
            .collect::<Vec<_>>()
            .join("&")
    };
    Some(ways.iter().map(way).collect::<Vec<_>>().join("|"))
}

/// A word with the separators of the encoding taken out of it. None of
/// SDD's has one; a document that grew one must not split a field.
fn plain(word: &str) -> String {
    word.replace([';', '|', '&', '=', '!', ','], "_")
}

/// The conditions of one item; `None` for an item no car can meet. SDD
/// finds no value for a qualifier of no name, so such a test fails, and
/// turned round it holds on every car.
pub(crate) fn conditions_of(item: Node<'_, '_>) -> Option<Vec<MenuCondition>> {
    let mut found = Vec::new();
    for qual in item.descendants().filter(|node| {
        node.is_element()
            && node.tag_name().name() == "qual"
            && node
                .ancestors()
                .take_while(|above| *above != item)
                .any(|above| above.tag_name().name() == "qualifier")
    }) {
        let negated = attribute(qual, "operator").eq_ignore_ascii_case("NOT");
        let qualifier = qualifier_name(attribute(qual, "type"));
        if qualifier.is_empty() {
            if negated {
                continue;
            }
            return None;
        }
        found.push(MenuCondition {
            qualifier,
            value: attribute(qual, "value").to_string(),
            negated,
        });
    }
    Some(found)
}

/// The conditions of one way with what follows from the others left out;
/// `None` where they cannot hold together. SDD compares a value without
/// regard to the case it is written in.
pub(crate) fn together<'a>(
    conditions: impl IntoIterator<Item = &'a MenuCondition>,
) -> Option<BTreeSet<MenuCondition>> {
    type Sides<'a> = (
        BTreeMap<String, &'a MenuCondition>,
        BTreeMap<String, &'a MenuCondition>,
    );
    let mut by_qualifier: BTreeMap<String, Sides<'a>> = BTreeMap::new();
    for condition in conditions {
        let (wanted, refused) = by_qualifier
            .entry(condition.qualifier.to_ascii_uppercase())
            .or_default();
        let side = if condition.negated { refused } else { wanted };
        side.entry(condition.value.to_ascii_uppercase())
            .or_insert(condition);
    }
    let mut kept = BTreeSet::new();
    for (wanted, refused) in by_qualifier.into_values() {
        if wanted.len() > 1 || wanted.keys().any(|value| refused.contains_key(value)) {
            return None;
        }
        // The one value wanted says all the others are not.
        let said = if wanted.is_empty() { refused } else { wanted };
        kept.extend(said.into_values().cloned());
    }
    Some(kept)
}

/// The ways with every one left out that asks for more than another: on the
/// car that meets the longer one the shorter holds already.
pub(crate) fn widest(mut ways: Vec<BTreeSet<MenuCondition>>) -> Vec<BTreeSet<MenuCondition>> {
    ways.sort_by(|left, right| left.len().cmp(&right.len()).then_with(|| left.cmp(right)));
    ways.dedup();
    let mut kept: Vec<BTreeSet<MenuCondition>> = Vec::new();
    for way in ways {
        if !kept.iter().any(|narrower| narrower.is_subset(&way)) {
            kept.push(way);
        }
    }
    kept
}

/// The ways the headings above an item are on a screen.
pub(crate) struct Above<'a, 'input> {
    by_id: &'a BTreeMap<&'a str, Vec<Node<'a, 'input>>>,
    known: BTreeMap<&'a str, Vec<BTreeSet<MenuCondition>>>,
}

impl<'a, 'input> Above<'a, 'input> {
    pub(crate) fn new(by_id: &'a BTreeMap<&'a str, Vec<Node<'a, 'input>>>) -> Self {
        Self {
            by_id,
            known: BTreeMap::new(),
        }
    }

    /// The ways an item is on a screen: its own conditions with those of
    /// every heading of one chain above it. None where no car can meet them.
    pub(crate) fn ways_of(&mut self, item: Node<'a, 'input>) -> Vec<BTreeSet<MenuCondition>> {
        let Some(own) = conditions_of(item) else {
            return Vec::new();
        };
        let mut path = BTreeSet::from([attribute(item, "id")]);
        let (headings, _) = self.of(attribute(item, "parentid"), &mut path);
        headings
            .iter()
            .filter_map(|higher| together(higher.iter().chain(own.iter())))
            .collect()
    }

    /// The ways the heading of this id is on a screen, with every heading
    /// above it, and whether the walk met a ring. An item at the top hangs
    /// under `0`. A heading that is not in the list is on no screen, and so
    /// is whatever hangs under it; a list can also name its parents in a
    /// ring, which leads to the top by no way.
    fn of(
        &mut self,
        parent: &'a str,
        path: &mut BTreeSet<&'a str>,
    ) -> (Vec<BTreeSet<MenuCondition>>, bool) {
        if parent.is_empty() || parent == "0" {
            return (vec![BTreeSet::new()], false);
        }
        if let Some(known) = self.known.get(parent) {
            return (known.clone(), false);
        }
        let Some(headings) = self.by_id.get(parent) else {
            return (Vec::new(), false);
        };
        if !path.insert(parent) {
            return (Vec::new(), true);
        }
        let mut found = Vec::new();
        let mut ringed = false;
        for heading in headings {
            let Some(own) = conditions_of(*heading) else {
                continue;
            };
            let (higher, met) = self.of(attribute(*heading, "parentid"), path);
            ringed |= met;
            for way in higher {
                found.extend(together(way.iter().chain(own.iter())));
            }
        }
        path.remove(parent);
        let found = widest(found);
        // What was found past a ring is true of this walk alone.
        if !ringed {
            self.known.insert(parent, found.clone());
        }
        (found, ringed)
    }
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
    /// What the programme-year's menu offers; `None` where no menu was read,
    /// and then no record says whether its procedure is offered.
    offers: Option<ProcedureOffers>,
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
            offers: None,
            definition_engines: BTreeMap::new(),
        })
    }

    pub fn with_model_year_timeline(mut self, timeline: ModelYearTimeline) -> Self {
        self.timeline = Some(timeline);
        self
    }

    /// The programme-year's menu, read: from here on every record says
    /// whether an item of it runs its procedure.
    pub fn with_offers(mut self, offers: ProcedureOffers) -> Self {
        self.offers = Some(offers);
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
        match self
            .offers
            .as_ref()
            .and_then(|offers| offers.engines(procedure))
        {
            Some(Engines::Of(engines)) => Some(engines),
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
            let encoding = encoding(name, procedure, setup, self.offers.as_ref());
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
fn encoding(
    name: &str,
    procedure: Node<'_, '_>,
    setup: Node<'_, '_>,
    menu: Option<&ProcedureOffers>,
) -> String {
    let mut fields: Vec<(&str, String)> = vec![("procedure", name.replace([';', '='], "_"))];
    let session = child_text(setup, "session").unwrap_or_default();
    let yes = |said: bool| if said { "yes" } else { "" }.to_string();
    if session.contains("UNLOCKED") || child_element(setup, "sec_level").is_some() {
        fields.push(("access", "protected".into()));
        fields.extend(menu.map(|menu| said_of(menu, name)).unwrap_or_default());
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
    if let Some(menu) = menu {
        fields.extend(said_of(menu, name));
        fields.extend(menu.own(name).map(asked_around).unwrap_or_default());
    }
    join(&fields)
}

/// What the menu that was read says of a procedure: whether an item runs it,
/// said both ways, with the mark that the conditions were read too; and
/// whether an item runs it and nothing else, said both ways as well.
fn said_of(menu: &ProcedureOffers, name: &str) -> Vec<(&'static str, String)> {
    let yes = |said: bool| if said { "yes" } else { "no" }.to_string();
    let own = menu.own(name);
    vec![
        ("offered", yes(menu.ways(name).is_some())),
        ("conditions", "read".into()),
        ("when", menu.when(name).unwrap_or_default()),
        ("own", yes(own.is_some())),
        (
            "own_when",
            own.and_then(|item| written(&item.ways)).unwrap_or_default(),
        ),
    ]
}

/// What an item of the procedure's own asks for around it.
fn asked_around(item: &OwnItem) -> Vec<(&'static str, String)> {
    let list = |words: &[String]| words.iter().map(|word| plain(word)).collect::<Vec<_>>();
    vec![
        ("before", list(&item.around.before).join(",")),
        ("after", list(&item.around.after).join(",")),
        ("screens", list(&item.around.screens).join(",")),
    ]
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
