//! Which optional module a car carries, as SDD's own data qualifies it.
//!
//! The platform document says a module is `optional`, and of 56 of them on
//! which car (`<CCF_qualifier>`, recorded by `platform.rs`). Two other
//! documents say it of more, in the same vocabulary, the one the
//! configuration file speaks — a choice in the car's configuration sets a
//! qualifier (`PARAM_CCF_TV = TV_NO` sets `CM_QUAL_TV = VAL_N_TV`, `ccf.rs`
//! records those maps):
//!
//! - **The module's definitions**, `<PROGRAM>_<YEAR>/<MODULE>.xml`: every
//!   `<ECU>` carries the qualifier SDD selects that definition by. The
//!   television module of the L319 of 2010 has one definition, selected by
//!   `CM_QUAL_TV = VAL_TV`; a car whose configuration says `VAL_N_TV` gets
//!   no definition of it.
//! - **The configuration menu**, `CONFIG_MENU_<PROGRAM>[_<YEAR>].xml`: SDD
//!   offers "configure a new module" (item 40000's children) and "configure
//!   an existing module" (50000's) for a module only under the item's
//!   qualifier. A weaker statement — it gates a procedure, not a module —
//!   recorded as its own claim so nothing downstream mistakes one for the
//!   other.
//!
//! A menu item's condition can be turned round (`operator="NOT"`); it is
//! recorded so, `ID!=VALUE`.
//!
//! Both are recorded as SDD states them, conditions and all; what a
//! condition means for one car is decided where the car's configuration is
//! known (`diagnostic-session`'s `presence`). The engine (`type`, `subtype`)
//! of a definition narrows its applicability as the platform's does; every
//! other condition stays in the value.

use crate::{
    child_element, evidence_class_for, qualified_applicability, validation_state_for,
    ModelYearTimeline, YEAR_BREAKPOINT_DIMENSION,
};
use knowledge::{
    Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceId, EvidenceRecord,
    IngestionAdapter, IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord,
    KnowledgeValue, SourceLocator, SourceRecord, ValidationState,
};
use roxmltree::Node;
use std::collections::BTreeMap;

pub const MODULE_DEFINITION_PARSER_ID: &str = "sdd-module-definition";
pub const CONFIGURATION_MENU_PARSER_ID: &str = "sdd-configuration-menu";
const PARSER_VERSION: &str = "1.0.0";

/// Claim on an `EcuFamily`: one definition SDD holds of the module and the
/// configuration it selects it for — `code=<module code name>;ecu=<definition
/// id>;when=<ID=VALUE&…>`, `when` absent for a definition selected by the
/// programme and year alone.
pub const DEFINITION_CONDITION_CLAIM: &str = "sdd_definition_condition";
/// Claim on an `EcuFamily`: one configure-module procedure SDD offers for the
/// module and the configuration it offers it on — `item=<menu id>;when=…`.
pub const MENU_CONDITION_CLAIM: &str = "sdd_menu_condition";

/// The menu items whose children configure one module each: SDD's "Configure
/// new modules" and "Configure existing modules".
const CONFIGURE_MODULE_PARENTS: [&str; 2] = ["40000", "50000"];

/// The module definitions of one programme-year, one `<MODULE>.xml`.
///
/// Each definition states its own programme and marker
/// (`<qualifier model= year=>`), and those are what it is recorded under.
#[derive(Clone, Debug)]
pub struct ModuleDefinitionAdapter {
    source: SourceRecord,
    timeline: Option<ModelYearTimeline>,
}

impl ModuleDefinitionAdapter {
    pub fn new(source: SourceRecord) -> Result<Self, KnowledgeError> {
        source.validate()?;
        Ok(Self {
            source,
            timeline: None,
        })
    }

    pub fn with_timeline(mut self, timeline: ModelYearTimeline) -> Self {
        self.timeline = Some(timeline);
        self
    }
}

impl IngestionAdapter for ModuleDefinitionAdapter {
    fn parser_id(&self) -> &'static str {
        MODULE_DEFINITION_PARSER_ID
    }

    fn parser_version(&self) -> &'static str {
        PARSER_VERSION
    }

    fn parse(&self, input: &str) -> Result<IngestionBatch, KnowledgeError> {
        let document = roxmltree::Document::parse(input)
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let root = document.root_element();
        let mut evidence = BTreeMap::new();
        let mut records = BTreeMap::new();
        let definitions: Vec<Node<'_, '_>> = if root.tag_name().name() == "ECU" {
            vec![root]
        } else {
            root.children()
                .filter(|node| node.is_element() && node.tag_name().name() == "ECU")
                .collect()
        };
        if definitions.is_empty() {
            return Err(KnowledgeError::Parse(format!(
                "expected <ECU> definitions, found <{}> with none",
                root.tag_name().name()
            )));
        }
        for definition in definitions {
            let Some(ecu) = definition
                .attribute("id")
                .map(str::trim)
                .filter(|id| !id.is_empty())
            else {
                continue;
            };
            let code = code_name(ecu);
            let family = knowledge::system_family(code).to_string();
            for qualifier in definition
                .children()
                .filter(|node| node.is_element() && node.tag_name().name() == "qualifier")
            {
                // Two of SDD's files write one car's code in small letters,
                // `x152`; the timeline and every other table say `X152`.
                let (Some(program), Some(marker)) = (
                    qualifier
                        .attribute("model")
                        .map(|text| text.trim().to_ascii_uppercase())
                        .filter(|text| !text.is_empty()),
                    qualifier
                        .attribute("year")
                        .map(str::trim)
                        .filter(|text| !text.is_empty()),
                ) else {
                    continue;
                };
                let quals = quals(qualifier);
                let mut applicability = applicability(&self.timeline, &program, marker)?;
                let mut when = Vec::new();
                for (kind, value) in &quals {
                    if kind.eq_ignore_ascii_case("type") {
                        applicability.powertrain = DimensionConstraint::one_of([value.clone()])?;
                    } else if kind.eq_ignore_ascii_case("subtype") {
                        applicability.variant = DimensionConstraint::one_of([value.clone()])?;
                    } else {
                        when.push((kind.clone(), value.clone()));
                    }
                }
                applicability.validate()?;
                let condition = encode_condition(&when);
                let record_id = format!(
                    "{}.def.{}.{}",
                    self.source.id.0,
                    crate::platform::slug(&family),
                    digest(&format!(
                        "{ecu}/{program}/{marker}/{}",
                        encode_condition(&quals)
                    ))
                );
                let mut value = format!("code={};ecu={}", escape(code), escape(ecu));
                if !condition.is_empty() {
                    value.push_str(&format!(";when={condition}"));
                }
                push(
                    &self.source,
                    "module_definition",
                    record_id,
                    format!("ECU[@id='{ecu}']/qualifier[@model='{program}'][@year='{marker}']"),
                    format!(
                        "{program} {marker} {family}: definition {ecu} selected {}",
                        if quals.is_empty() {
                            "by the programme and year alone".to_string()
                        } else {
                            format!("when {}", encode_condition(&quals))
                        }
                    ),
                    family.clone(),
                    DEFINITION_CONDITION_CLAIM,
                    value,
                    applicability,
                    &mut evidence,
                    &mut records,
                )?;
            }
        }
        Ok(batch(&self.source, evidence, records))
    }
}

/// SDD's configuration menu of one programme-year, read for the qualifier
/// under which it offers to configure each module.
///
/// The document names neither programme nor year; they are given to the
/// adapter — by the exporter, from the configuration description beside it
/// (`CCF_DATA_<same suffix>.xml`), which states both.
#[derive(Clone, Debug)]
pub struct ConfigurationMenuAdapter {
    source: SourceRecord,
    program: String,
    marker: String,
    timeline: Option<ModelYearTimeline>,
}

impl ConfigurationMenuAdapter {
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
                "a configuration menu needs the programme and model-year marker it serves".into(),
            ));
        }
        Ok(Self {
            source,
            program,
            marker,
            timeline: None,
        })
    }

    pub fn with_timeline(mut self, timeline: ModelYearTimeline) -> Self {
        self.timeline = Some(timeline);
        self
    }
}

impl IngestionAdapter for ConfigurationMenuAdapter {
    fn parser_id(&self) -> &'static str {
        CONFIGURATION_MENU_PARSER_ID
    }

    fn parser_version(&self) -> &'static str {
        PARSER_VERSION
    }

    fn parse(&self, input: &str) -> Result<IngestionBatch, KnowledgeError> {
        let document = roxmltree::Document::parse(input)
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let root = document.root_element();
        if root.tag_name().name() != "configmenu" {
            return Err(KnowledgeError::Parse(format!(
                "expected a <configmenu> root, found <{}>",
                root.tag_name().name()
            )));
        }
        let base = applicability(&self.timeline, &self.program, &self.marker)?;
        let mut evidence = BTreeMap::new();
        let mut records = BTreeMap::new();
        for item in root
            .descendants()
            .filter(|node| node.is_element() && node.tag_name().name() == "menuitem")
        {
            if !CONFIGURE_MODULE_PARENTS.contains(&item.attribute("parentid").unwrap_or_default()) {
                continue;
            }
            let id = item.attribute("id").unwrap_or_default().trim();
            let quals = child_element(item, "qualifier")
                .map(menu_quals)
                .unwrap_or_default();
            let condition = encode_condition(&quals);
            // One procedure can configure two modules at once — SDD writes
            // `module="ISC,IMC"` on the job list — and it is the same
            // statement about each.
            for family in menu_modules(item) {
                let record_id = format!(
                    "{}.menu.{}.{}",
                    self.source.id.0,
                    crate::platform::slug(&family),
                    digest(&format!("{id}/{condition}"))
                );
                let mut value = format!("item={}", escape(id));
                if !condition.is_empty() {
                    value.push_str(&format!(";when={condition}"));
                }
                push(
                    &self.source,
                    "configuration_menu",
                    record_id,
                    format!("configmenu/menuitem[@id='{id}']"),
                    format!(
                        "{} {} {family}: configure-module item {id} offered {}",
                        self.program,
                        self.marker,
                        if quals.is_empty() {
                            "on every car".to_string()
                        } else {
                            format!("when {condition}")
                        }
                    ),
                    family,
                    MENU_CONDITION_CLAIM,
                    value,
                    base.clone(),
                    &mut evidence,
                    &mut records,
                )?;
            }
        }
        Ok(batch(&self.source, evidence, records))
    }
}

/// The modules a configure-module item serves, as SDD names them (a list
/// split at its commas), each name a module name or left out.
fn menu_modules(item: Node<'_, '_>) -> Vec<String> {
    menu_module(item)
        .map(|names| {
            names
                .split(',')
                .map(str::trim)
                .filter(|name| {
                    !name.is_empty()
                        && name
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                })
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// The module a configure-module item serves: the module its title names
/// (`@J_14229_M_DESC_TVM`), else the module its software download names,
/// else the module its job list belongs to, else the module whose fault
/// codes it clears at the end.
fn menu_module(item: Node<'_, '_>) -> Option<String> {
    let title = child_element(item, "tm")
        .and_then(|tm| tm.attribute("id"))
        .unwrap_or_default();
    if let Some((_, name)) = title.rsplit_once("DESC_") {
        if !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return Some(name.to_string());
        }
    }
    let jobs: Vec<Node<'_, '_>> = item
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "job")
        .collect();
    let named = |prefix: &str| {
        jobs.iter()
            .find(|job| {
                job.attribute("type")
                    .unwrap_or_default()
                    .starts_with(prefix)
            })
            .and_then(|job| job.attribute("module_type"))
            .map(str::trim)
            .filter(|module| !module.is_empty())
            .map(str::to_string)
    };
    named("SWDL")
        .or_else(|| {
            child_element(item, "job_list")
                .and_then(|list| list.attribute("module"))
                .map(str::trim)
                .filter(|module| !module.is_empty())
                .map(str::to_string)
        })
        .or_else(|| named("SA_DTCClear"))
}

/// The `<qual>` tests of a qualifier, trimmed: `type=` as most write it, or
/// `subtype=` as the module definitions write the engine's capacity.
fn quals(qualifier: Node<'_, '_>) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = qualifier
        .children()
        .filter(|node| node.is_element() && node.tag_name().name() == "qual")
        .filter_map(|qual| {
            let kind = qual
                .attribute("type")
                .or_else(|| qual.attribute("subtype"))?
                .trim();
            let value = qual.attribute("value")?.trim();
            (!kind.is_empty() && !value.is_empty()).then(|| (kind.to_string(), value.to_string()))
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The tests of a menu item's qualifier. A menu can turn one round with
/// `operator="NOT"` - the item of every car but the armoured one - and a
/// test turned round is written with `!` after its name, so that the
/// condition reads `CM_QUAL_ARMOUR!=VAL_B6_ARMOUR`. Until 2026-12-19 the
/// operator was not read, and such an item was recorded as the armoured
/// car's own.
fn menu_quals(qualifier: Node<'_, '_>) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = qualifier
        .children()
        .filter(|node| node.is_element() && node.tag_name().name() == "qual")
        .filter_map(|qual| {
            let kind = qual.attribute("type")?.trim();
            let value = qual.attribute("value")?.trim();
            let turned = qual
                .attribute("operator")
                .is_some_and(|operator| operator.trim().eq_ignore_ascii_case("NOT"));
            (!kind.is_empty() && !value.is_empty()).then(|| {
                (
                    format!("{kind}{}", if turned { "!" } else { "" }),
                    value.to_string(),
                )
            })
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// `TVM_SYSTEM_A_4` is definition 4 of the module code `TVM_SYSTEM_A`.
fn code_name(ecu: &str) -> &str {
    match ecu.rsplit_once('_') {
        Some((code, number))
            if !code.is_empty()
                && !number.is_empty()
                && number.bytes().all(|b| b.is_ascii_digit()) =>
        {
            code
        }
        _ => ecu,
    }
}

fn applicability(
    timeline: &Option<ModelYearTimeline>,
    program: &str,
    marker: &str,
) -> Result<Applicability, KnowledgeError> {
    let mut applicability = qualified_applicability();
    applicability.vehicle_program = DimensionConstraint::one_of([program.to_string()])?;
    applicability.other.insert(
        YEAR_BREAKPOINT_DIMENSION.to_string(),
        DimensionConstraint::one_of([marker.to_string()])?,
    );
    if let Some(timeline) = timeline {
        if let Some(range) = timeline.range_for(program, marker)? {
            applicability.model_year = range;
        }
    }
    applicability.validate()?;
    Ok(applicability)
}

/// `ID=VALUE&ID=VALUE`, each part escaped.
pub(crate) fn encode_condition(quals: &[(String, String)]) -> String {
    quals
        .iter()
        .map(|(kind, value)| format!("{}={}", escape(kind), escape(value)))
        .collect::<Vec<_>>()
        .join("&")
}

/// The separators of these encodings, escaped inside a part.
fn escape(text: &str) -> String {
    text.replace('%', "%25")
        .replace(';', "%3B")
        .replace('&', "%26")
        .replace('=', "%3D")
}

fn digest(text: &str) -> String {
    knowledge::sha256_bytes(text.as_bytes())[..12].to_string()
}

#[allow(clippy::too_many_arguments)]
fn push(
    source: &SourceRecord,
    section: &str,
    record_id: String,
    locator: String,
    excerpt: String,
    family: String,
    claim: &str,
    value: String,
    applicability: Applicability,
    evidence: &mut BTreeMap<String, EvidenceRecord>,
    records: &mut BTreeMap<String, KnowledgeRecord>,
) -> Result<(), KnowledgeError> {
    let entity = KnowledgeEntity {
        kind: EntityKind::EcuFamily,
        id: family,
    };
    entity.validate()?;
    let evidence_id = format!("{}.ev.{record_id}", source.id.0);
    evidence.insert(
        evidence_id.clone(),
        EvidenceRecord {
            id: EvidenceId::new(evidence_id.clone())?,
            source_id: source.id.clone(),
            evidence_class: None,
            locator: SourceLocator {
                description: locator,
                document_page: None,
                document_section: Some(section.to_string()),
                record_key: Some(entity.id.clone()),
                capture_timestamp_us: None,
            },
            excerpt: Some(excerpt.chars().take(500).collect()),
            notes: None,
        },
    );
    records.insert(
        record_id.clone(),
        KnowledgeRecord {
            id: record_id,
            entity,
            key: ClaimKey::Custom {
                name: claim.to_string(),
            },
            value: KnowledgeValue::Text { value },
            applicability,
            evidence_ids: vec![EvidenceId::new(evidence_id)?],
            validation_state: ValidationState::Unverified,
        },
    );
    Ok(())
}

fn batch(
    source: &SourceRecord,
    evidence: BTreeMap<String, EvidenceRecord>,
    records: BTreeMap<String, KnowledgeRecord>,
) -> IngestionBatch {
    let class = evidence_class_for(source.source_type);
    let state = validation_state_for(source.source_type);
    IngestionBatch {
        schema_version: knowledge::KNOWLEDGE_SCHEMA_VERSION,
        source: source.clone(),
        evidence: evidence
            .into_values()
            .map(|mut record| {
                record.evidence_class = Some(class);
                record
            })
            .collect(),
        records: records
            .into_values()
            .map(|mut record| {
                record.validation_state = state;
                record
            })
            .collect(),
    }
}
