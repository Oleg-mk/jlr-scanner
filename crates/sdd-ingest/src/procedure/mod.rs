//! SDD's service procedures, whole (`ADR-0051`).
//!
//! An item of the configuration menu is a list of jobs: a screen, a state of
//! the car to ask for, a routine of a module, a clearing of its codes, with
//! branches between them. SDD goes through the list with the car on the
//! cable. Here nobody goes through it: the list is read, the way through it
//! is found (`walk`) and told in the words a person reads (`telling`), and
//! that is what the library keeps.
//!
//! Two rules decide what is told. A procedure is told whole or not at all:
//! an item that starts a program of SDD's own, does work no told step speaks
//! of, or holds a sentence nobody has reviewed is left out and named. And
//! nothing of it can be sent: a record says that a module's routine is a
//! step, not what the request for it is, nor how a protected module is
//! unlocked.

mod document;
mod telling;
mod walk;

use crate::ccf::TextLookup;
use crate::menu_item::attribute;
use crate::routine_profile::{widest, written, Above, MenuCondition};
use crate::{
    evidence_class_for, qualified_applicability, validation_state_for, ModelYearTimeline,
    YEAR_BREAKPOINT_DIMENSION,
};
use document::{jobs_of, runs_of, Line, Runs, Screen};
use knowledge::{
    Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceId, EvidenceRecord,
    IngestionAdapter, IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord,
    KnowledgeValue, ServiceProcedure, SourceLocator, SourceRecord, Wording,
    SERVICE_PROCEDURE_CLAIM,
};
use roxmltree::{Document, Node};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telling::{asks, Teller};
use walk::{told, NotTold, Shelf};

pub const SERVICE_PROCEDURE_PARSER_ID: &str = "sdd-service-procedure";
const PARSER_VERSION: &str = "1.0.0";
/// A menu's headings are not nested deeper than this.
const DEEPEST_HEADING: usize = 8;

/// The reviewed words of the procedures. They are the product's own and are
/// kept with the library, not in the tree.
///
/// A sentence is filed under its key: its number in SDD's text database, and
/// `number|English` where the database has no words for the number.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ProcedureWords {
    /// Heading -> what the list is grouped by.
    pub groups: BTreeMap<String, Wording>,
    /// Name -> Ukrainian. A procedure whose name is not here is not told.
    pub titles: BTreeMap<String, String>,
    /// `kind|name|description` of a profile entry -> Ukrainian, `-` where it
    /// has no words of its own.
    pub steps: BTreeMap<String, String>,
    /// Sentence of a screen -> what it is to a person, and Ukrainian.
    pub lines: BTreeMap<String, (String, String)>,
    /// English and Russian to be used instead of SDD's.
    pub own: BTreeMap<String, OwnWords>,
    /// Screens that say it did not go well.
    pub failing: BTreeSet<String>,
    /// Words of a name or a heading, in small letters, whose items are not
    /// service procedures: the fitting of new modules, keys, software.
    pub outside: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct OwnWords {
    pub eng: String,
    pub rus: String,
}

/// SDD's screens by their file names.
#[derive(Clone, Debug, Default)]
pub struct ScreenLookup {
    screens: BTreeMap<String, Screen>,
}

impl ScreenLookup {
    pub fn insert_from_xml(&mut self, name: &str, input: &str) -> Result<(), KnowledgeError> {
        let screen =
            Screen::read(input).map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        self.screens.insert(name.to_string(), screen);
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.screens.len()
    }

    pub fn is_empty(&self) -> bool {
        self.screens.is_empty()
    }
}

/// An item the library does not tell, by its English name, and why.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LeftOut {
    pub name: String,
    pub reason: String,
}

/// One programme-year's configuration menu, with the run profile its items
/// talk to the modules by.
#[derive(Clone, Debug)]
pub struct ServiceProcedureAdapter {
    source: SourceRecord,
    program: String,
    marker: String,
    timeline: Option<ModelYearTimeline>,
    profile: String,
    screens: Arc<ScreenLookup>,
    texts: Arc<TextLookup>,
    words: Arc<ProcedureWords>,
}

impl ServiceProcedureAdapter {
    pub fn new(
        source: SourceRecord,
        program: impl Into<String>,
        marker: impl Into<String>,
        profile: impl Into<String>,
    ) -> Result<Self, KnowledgeError> {
        source.validate()?;
        Ok(Self {
            source,
            program: program.into(),
            marker: marker.into(),
            timeline: None,
            profile: profile.into(),
            screens: Arc::default(),
            texts: Arc::default(),
            words: Arc::default(),
        })
    }

    pub fn with_model_year_timeline(mut self, timeline: ModelYearTimeline) -> Self {
        self.timeline = Some(timeline);
        self
    }

    pub fn with_screens(mut self, screens: Arc<ScreenLookup>) -> Self {
        self.screens = screens;
        self
    }

    pub fn with_texts(mut self, texts: Arc<TextLookup>) -> Self {
        self.texts = texts;
        self
    }

    pub fn with_words(mut self, words: Arc<ProcedureWords>) -> Self {
        self.words = words;
        self
    }

    fn applicability(&self) -> Result<Applicability, KnowledgeError> {
        let mut applicability = qualified_applicability();
        applicability.vehicle_program = DimensionConstraint::one_of([self.program.clone()])?;
        applicability.other.insert(
            YEAR_BREAKPOINT_DIMENSION.to_string(),
            DimensionConstraint::one_of([self.marker.clone()])?,
        );
        if let Some(timeline) = &self.timeline {
            if let Some(range) = timeline.range_for(&self.program, &self.marker)? {
                applicability.model_year = range;
            }
        }
        applicability.validate()?;
        Ok(applicability)
    }

    /// The procedures of a menu, and the items of it that are not told.
    ///
    /// Items of one telling - the same procedure under two headings, or for
    /// two engines - are one procedure offered in as many ways.
    pub fn procedures(
        &self,
        menu: &str,
    ) -> Result<(Vec<ServiceProcedure>, Vec<LeftOut>), KnowledgeError> {
        let read =
            |text| Document::parse(text).map_err(|error| KnowledgeError::Parse(error.to_string()));
        let (menu, profile) = (read(menu)?, read(&self.profile)?);
        let root = menu.root_element();
        if root.tag_name().name() != "configmenu" {
            return Err(KnowledgeError::Parse(format!(
                "expected a <configmenu> root, found <{}>",
                root.tag_name().name()
            )));
        }
        let runs = runs_of(&profile);
        let asking = self
            .screens
            .screens
            .iter()
            .filter(|(_, screen)| asks(screen, &self.words, &self.texts))
            .map(|(name, _)| name.clone())
            .collect();
        let shelf = Shelf {
            runs: &runs,
            screens: &self.screens.screens,
            texts: &self.texts,
            failing: &self.words.failing,
            asking: &asking,
        };
        let items: Vec<Node<'_, '_>> = root
            .descendants()
            .filter(|node| node.is_element() && node.tag_name().name() == "menuitem")
            .collect();
        let mut by_id: BTreeMap<&str, Vec<Node<'_, '_>>> = BTreeMap::new();
        for item in &items {
            by_id.entry(attribute(*item, "id")).or_default().push(*item);
        }
        let mut above = Above::new(&by_id);
        type Ways = Vec<BTreeSet<MenuCondition>>;
        let mut found: Vec<(ServiceProcedure, Ways, BTreeSet<&str>)> = Vec::new();
        let mut left_out = BTreeSet::new();
        for item in &items {
            let title = Line::within(*item);
            let headings = headings_of(*item, &by_id);
            let Some(jobs) = self.jobs_of_a_procedure(*item, &title, &headings, &runs) else {
                continue;
            };
            let ways = above.ways_of(*item);
            if ways.is_empty() {
                continue;
            }
            let heading = headings.first().cloned().unwrap_or_default();
            let telling = told(shelf, &jobs)
                .map_err(|why| {
                    match why {
                        NotTold::TooLarge => "too large to be read",
                        NotTold::WorkUntold => "work of it is on a way nobody would read of",
                    }
                    .to_string()
                })
                .and_then(|told| {
                    let teller = Teller {
                        shelf,
                        words: &self.words,
                    };
                    teller
                        .tell(&title, &heading, &told)
                        .map_err(|unreviewed| format!("not reviewed: {}", unreviewed.0))
                });
            match telling {
                Ok(procedure) => {
                    let number = attribute(*item, "id");
                    match found.iter_mut().find(|(known, ..)| *known == procedure) {
                        Some((_, known, numbers)) => {
                            known.extend(ways);
                            numbers.insert(number);
                        }
                        None => found.push((procedure, ways, BTreeSet::from([number]))),
                    }
                }
                Err(reason) => {
                    left_out.insert(LeftOut {
                        name: title.english(&self.texts),
                        reason,
                    });
                }
            }
        }
        let procedures = found
            .into_iter()
            .map(|(procedure, ways, numbers)| ServiceProcedure {
                when: written(&widest(ways)),
                items: numbers.into_iter().map(str::to_string).collect(),
                ..procedure
            })
            .collect();
        Ok((procedures, left_out.into_iter().collect()))
    }

    /// The jobs of an item that is a service procedure: it has a name, it
    /// does something with a module, all of it is in the documents, and
    /// neither its name nor a heading above it puts it outside.
    fn jobs_of_a_procedure(
        &self,
        item: Node<'_, '_>,
        title: &Line,
        headings: &[Line],
        runs: &Runs,
    ) -> Option<Vec<document::Job>> {
        let outside = |line: &Line| {
            let name = line.english(&self.texts).to_lowercase();
            self.words.outside.iter().any(|word| name.contains(word))
        };
        if title.is_empty() || outside(title) || headings.iter().any(outside) {
            return None;
        }
        let jobs = jobs_of(item, runs)?;
        jobs.iter()
            .any(|job| {
                matches!(
                    job.work,
                    document::Work::Run(_)
                        | document::Work::ClearCodes(_)
                        | document::Work::ReadCodes(_)
                )
            })
            .then_some(jobs)
    }
}

/// The names of the headings above an item, the nearest first.
fn headings_of(item: Node<'_, '_>, by_id: &BTreeMap<&str, Vec<Node<'_, '_>>>) -> Vec<Line> {
    let mut names = Vec::new();
    let mut parent = attribute(item, "parentid");
    while let Some(heading) = by_id.get(parent).and_then(|headings| headings.first()) {
        if names.len() == DEEPEST_HEADING {
            break;
        }
        names.push(Line::within(*heading));
        parent = attribute(*heading, "parentid");
    }
    names
}

impl IngestionAdapter for ServiceProcedureAdapter {
    fn parser_id(&self) -> &'static str {
        SERVICE_PROCEDURE_PARSER_ID
    }

    fn parser_version(&self) -> &'static str {
        PARSER_VERSION
    }

    fn parse(&self, input: &str) -> Result<IngestionBatch, KnowledgeError> {
        let (procedures, _) = self.procedures(input)?;
        let applicability = self.applicability()?;
        let mut evidence = Vec::new();
        let mut records = Vec::new();
        for (index, procedure) in procedures.iter().enumerate() {
            let record_id = format!("{}.procedure.{index:03}", self.source.id.0);
            let evidence_id = EvidenceId::new(format!("{}.ev.{record_id}", self.source.id.0))?;
            evidence.push(EvidenceRecord {
                id: evidence_id.clone(),
                source_id: self.source.id.clone(),
                evidence_class: Some(evidence_class_for(self.source.source_type)),
                locator: SourceLocator {
                    description: format!("menu item \"{}\"", procedure.title.eng),
                    document_page: None,
                    document_section: Some("service_procedure".into()),
                    record_key: None,
                    capture_timestamp_us: None,
                },
                excerpt: None,
                notes: None,
            });
            records.push(KnowledgeRecord {
                id: record_id,
                entity: KnowledgeEntity {
                    kind: EntityKind::VehicleProgram,
                    id: self.program.clone(),
                },
                key: ClaimKey::Custom {
                    name: SERVICE_PROCEDURE_CLAIM.to_string(),
                },
                value: KnowledgeValue::Text {
                    value: serde_json::to_string(procedure)
                        .map_err(|error| KnowledgeError::Parse(error.to_string()))?,
                },
                applicability: applicability.clone(),
                evidence_ids: vec![evidence_id],
                validation_state: validation_state_for(self.source.source_type),
            });
        }
        Ok(IngestionBatch {
            schema_version: knowledge::KNOWLEDGE_SCHEMA_VERSION,
            source: self.source.clone(),
            evidence,
            records,
        })
    }
}
