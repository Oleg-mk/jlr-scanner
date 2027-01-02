use crate::dtc_index::DTC_DESCRIPTION_CLAIM_PREFIX;
use crate::help_choice::{told_of_places, Told};
use crate::{
    child_element, child_text, evidence_class_for, preferred_segment, qualified_applicability,
    require_attribute, slugify, validation_state_for, CarList, ModelYearTimeline,
};
use knowledge::{
    names_a_text, Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceId,
    EvidenceRecord, IngestionAdapter, IngestionBatch, KnowledgeEntity, KnowledgeError,
    KnowledgeRecord, KnowledgeValue, SourceLocator, SourceRecord, ValidationState,
    KNOWLEDGE_SCHEMA_VERSION,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub const DTC_HELP_PARSER_ID: &str = "sdd-dtc-help";
const DTC_HELP_PARSER_VERSION: &str = "1.3.0";

/// Custom applicability dimension holding an SDD model-year designation.
///
/// SDD qualifies a DTC description with a designation such as `MY06`, and
/// enumerates each one separately rather than expressing a range. Half-year
/// designations such as `MY04_5` also occur. Mapping a designation onto a
/// calendar year is a small inference, but it is still an inference, so the
/// designation is recorded verbatim on its own dimension and `model_year` is
/// left unknown. A caller that knows the designation can match on it exactly.
///
/// This is deliberately the same treatment as
/// [`crate::YEAR_BREAKPOINT_DIMENSION`], kept separate because a designation
/// and a breakpoint are different things and must not be conflated.
pub const MODEL_YEAR_DESIGNATION_DIMENSION: &str = "sdd_model_year";

/// Custom applicability dimension holding the SDD DTC type, such as `BASE`.
pub const DTC_TYPE_DIMENSION: &str = "sdd_dtc_type";

/// Custom applicability dimension holding the SDD module data-name variant.
pub const MODULE_DATA_NAME_DIMENSION: &str = "sdd_module_data_name";

/// Custom applicability dimension holding SDD's own fault type for a help
/// screen — the same number the failure-type byte of a fault record carries.
pub const DTC_FAULT_TYPE_DIMENSION: &str = "sdd_fault_type";

/// Claim under which the help screen a car is given for a code is recorded.
/// Its value is the screen's name; the screen's own text is a claim of its
/// own, so a screen forty cars select is written once, not forty times.
pub const DTC_HELP_CLAIM: &str = "sdd_help";

/// Claim prefix under which one help screen's text is recorded, the screen's
/// name following the dot.
pub const DTC_HELP_SCREEN_CLAIM_PREFIX: &str = "sdd_help_screen.";
/// Claim key prefix for what a screen is made of: one line per item,
/// the mnemonic's name, U+001F, its text flattened to one line. Beside
/// the text claim, not instead of it, so a library issued before
/// 2026-09-12 still loads (`ADR-0026`, amendment).
pub const DTC_HELP_SCREEN_ITEMS_CLAIM_PREFIX: &str = "sdd_help_screen_items.";
/// The separator between an item's name and its text: a control
/// character no SDD text carries.
pub const DTC_HELP_ITEM_SEPARATOR: char = '\u{1F}';

/// SDD's code for the Russian help pack (`ADR-0034`). A pack in a language
/// other than English contributes the text of each screen and nothing else,
/// under the English claim's name with the language last —
/// `sdd_help_screen.<NAME>.rus`, as `sdd_failure_type.rus` already has it.
/// Screen names carry no dot and no lower-case letter, so the suffix cannot
/// be mistaken for part of a name.
pub const DTC_HELP_LANGUAGE_RUSSIAN: &str = "rus";

/// The two-letter code a help document declares in `<language isoCode>` for
/// the language a pack is said to be in; `None` for a code this adapter has
/// no pack for.
pub(crate) fn iso_code_for(language: &str) -> Option<&'static str> {
    match language {
        DTC_HELP_LANGUAGE_RUSSIAN => Some("ru"),
        "eng" => Some("en"),
        _ => None,
    }
}

/// Adapter for a single SDD `rdsDtcHelp0x____.xml` document.
///
/// Each document is self-contained: it carries the fault code, the description
/// texts, and the qualifiers that say which module, model, and model-year
/// designation each description belongs to. Descriptions are recorded per
/// qualifier so applicability stays exact rather than being widened to the
/// union of everything the file mentions.
#[derive(Clone, Debug)]
pub struct DtcHelpAdapter {
    source: SourceRecord,
    timeline: Option<ModelYearTimeline>,
    /// The engines of each model-year, which are given screens of their own.
    cars: Arc<CarList>,
    /// `None` for the English pack, which carries the descriptions and the
    /// selections; a language code for a pack that carries only the words of
    /// the same names and screens (`ADR-0034`).
    language: Option<String>,
    /// The reviewed words the English names are told in, where the language
    /// is one SDD ships no pack in.
    words: Option<NamesInWords>,
}

/// The names of the codes in reviewed words of ours: the English name to the
/// language they are in. One table for every document.
pub type NamesInWords = Arc<BTreeMap<String, String>>;

impl DtcHelpAdapter {
    pub fn new(source: SourceRecord) -> Result<Self, KnowledgeError> {
        source.validate()?;
        Ok(Self {
            source,
            timeline: None,
            cars: Arc::default(),
            language: None,
            words: None,
        })
    }

    /// SDD's list of cars. Without it nobody says which engines a model-year
    /// has, and a screen given to one of them alone is given to none.
    pub fn with_cars(mut self, cars: Arc<CarList>) -> Self {
        self.cars = cars;
        self
    }

    /// Read this pack as the same names and screens in another language: only
    /// their words are written, as claims suffixed with the code, and the
    /// document must declare that language itself (`ADR-0034`).
    pub fn with_language(mut self, language: &str) -> Result<Self, KnowledgeError> {
        if iso_code_for(language).is_none() {
            return Err(KnowledgeError::Parse(format!(
                "no help pack is known for language code {language:?}"
            )));
        }
        self.language = Some(language.to_string());
        Ok(self)
    }

    /// Tell the names of the English pack in a language SDD ships none in, by
    /// reviewed words of ours, and none of its screens (`ADR-0034`, amended
    /// 2027-01-01). A name with no words is left out.
    pub fn in_words(mut self, language: &str, words: NamesInWords) -> Result<Self, KnowledgeError> {
        if iso_code_for(language).is_some() {
            return Err(KnowledgeError::Parse(format!(
                "the help in {language:?} is SDD's own, no words of ours stand for it"
            )));
        }
        self.language = Some(language.to_string());
        self.words = Some(words);
        Ok(self)
    }

    /// `.rus` on a claim written from a Russian pack; nothing on the English.
    fn language_suffix(&self) -> String {
        self.language
            .as_deref()
            .map(|code| format!(".{code}"))
            .unwrap_or_default()
    }

    /// Opt in to deriving calendar year ranges from designations. See `ADR-0011`.
    pub fn with_timeline(mut self, timeline: ModelYearTimeline) -> Self {
        self.timeline = Some(timeline);
        self
    }
}

impl IngestionAdapter for DtcHelpAdapter {
    fn parser_id(&self) -> &'static str {
        DTC_HELP_PARSER_ID
    }

    fn parser_version(&self) -> &'static str {
        DTC_HELP_PARSER_VERSION
    }

    fn parse(&self, input: &str) -> Result<IngestionBatch, KnowledgeError> {
        let document = roxmltree::Document::parse(input)
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let root = document.root_element();
        if root.tag_name().name() != "dtcHelp" {
            return Err(KnowledgeError::Parse(format!(
                "expected a <dtcHelp> root, found <{}>",
                root.tag_name().name()
            )));
        }

        let code = child_text(root, "dtcCode")
            .ok_or_else(|| KnowledgeError::Parse("<dtcHelp> has no <dtcCode>".into()))?;
        let code_slug = slugify(code, "dtcCode")?;

        // A pack read as Russian must say it is Russian, and the English pack
        // must say English: the two are the same 6,171 file names, and a
        // root mounted under the wrong name would otherwise write one
        // language's text under the other's claim.
        let expected_iso = self
            .language
            .as_deref()
            .and_then(iso_code_for)
            .unwrap_or("en");
        if let Some(declared) =
            child_element(root, "language").and_then(|node| node.attribute("isoCode"))
        {
            if declared != expected_iso {
                return Err(KnowledgeError::Parse(format!(
                    "{code}: the document declares language {declared:?}, this pack is read as {expected_iso:?}"
                )));
            }
        }

        // Description texts are keyed by id and referenced by the qualifiers.
        let mut descriptions = BTreeMap::new();
        let mut only_named = false;
        if let Some(list) = child_element(root, "dtcDescriptionList") {
            for entry in list
                .children()
                .filter(|node| node.is_element() && node.tag_name().name() == "dtcDescription")
            {
                let id = require_attribute(entry, "id")?;
                let text = entry.text().map(str::trim).unwrap_or_default();
                if text.is_empty() {
                    continue;
                }
                // The name of a sentence this data does not have: no wording.
                if names_a_text(text) {
                    only_named = true;
                    continue;
                }
                descriptions.insert(id.to_string(), text.to_string());
            }
        }

        let mut evidence = BTreeMap::new();
        let mut records = BTreeMap::new();
        // The raw code stays verbatim in the evidence locator and excerpt, so a
        // malformed identifier normalises rather than discarding the document.
        let entity = KnowledgeEntity {
            kind: EntityKind::DiagnosticTroubleCode,
            id: format!("DTC-{}", preferred_segment(code, "dtcCode")?),
        };
        entity.validate()?;

        // The descriptions and which car gets which are the English pack's to
        // say; another language's pack has the same structure and adds only
        // its words (`ADR-0034`).
        let qualification = child_element(root, "dtcDescriptionQualification");
        if let (Some(language), Some(qualification)) = (&self.language, qualification) {
            for ((description_id, module), programmes) in names_shown(qualification, &descriptions)?
            {
                let text = &descriptions[&description_id];
                let told = match &self.words {
                    None => text,
                    Some(words) => {
                        let english = text.split_whitespace().collect::<Vec<_>>().join(" ");
                        match words.get(&english) {
                            Some(told) => told,
                            None => continue,
                        }
                    }
                };
                let name = format!(
                    "dtc.{code_slug}.{}.{}.{language}",
                    slugify(&description_id, "dtcDescriptionId")?,
                    slugify(&module, "module")?
                );
                let evidence_id = EvidenceId::new(format!("{}.ev.{name}", self.source.id.0))?;
                let mut applicability = qualified_applicability();
                applicability.ecu_family = DimensionConstraint::one_of([module.clone()])?;
                applicability.vehicle_program = DimensionConstraint::one_of(programmes)?;
                evidence.insert(
                    evidence_id.0.clone(),
                    EvidenceRecord {
                        id: evidence_id.clone(),
                        source_id: self.source.id.clone(),
                        evidence_class: None,
                        locator: SourceLocator {
                            description: format!(
                                "dtcDescriptionSelection[@dtcDescriptionId='{description_id}']/dtcQualifier[@module='{module}']"
                            ),
                            document_page: None,
                            document_section: Some("dtcDescriptionQualification".into()),
                            record_key: Some(code.to_string()),
                            capture_timestamp_us: None,
                        },
                        excerpt: Some(truncate(&format!("{code}: {text}"))),
                        notes: None,
                    },
                );
                let id = format!("{}.{name}", self.source.id.0);
                records.insert(
                    id.clone(),
                    KnowledgeRecord {
                        id,
                        entity: entity.clone(),
                        key: ClaimKey::Custom {
                            name: format!("{DTC_DESCRIPTION_CLAIM_PREFIX}{language}"),
                        },
                        value: KnowledgeValue::Text {
                            value: told.to_string(),
                        },
                        applicability,
                        evidence_ids: vec![evidence_id],
                        validation_state: ValidationState::Unverified,
                    },
                );
            }
        }
        // Our words are the names' alone: what the screens say of the causes
        // is told in words elsewhere (`ADR-0054`).
        if self.words.is_some() {
            return Ok(self.batch(evidence, records));
        }
        // A name is listed anew under every kind of fault that has a help screen
        // of its own, mostly with the same qualifiers: each is told once.
        let mut listed: BTreeMap<&str, BTreeSet<Vec<(&str, &str)>>> = BTreeMap::new();
        if let (None, Some(qualification)) = (&self.language, qualification) {
            for selection in qualification.children().filter(|node| {
                node.is_element() && node.tag_name().name() == "dtcDescriptionSelection"
            }) {
                let description_id = require_attribute(selection, "dtcDescriptionId")?;
                // A qualifier pointing at a description the file does not define
                // would leave a record with no meaning, so it is skipped rather
                // than recorded as an empty claim.
                let Some(text) = descriptions.get(description_id) else {
                    continue;
                };

                let listed = listed.entry(description_id).or_default();
                for qualifier in selection
                    .children()
                    .filter(|node| node.is_element() && node.tag_name().name() == "dtcQualifier")
                {
                    let index = listed.len();
                    let says = qualifier.attributes();
                    if !listed.insert(says.map(|one| (one.name(), one.value())).collect()) {
                        continue;
                    }
                    let applicability =
                        applicability_from_qualifier(qualifier, self.timeline.as_ref())?;
                    let record_id = format!(
                        "{}.dtc.{code_slug}.{}.{index}",
                        self.source.id.0,
                        slugify(description_id, "dtcDescriptionId")?
                    );
                    let evidence_id = format!("{}.ev.{record_id}", self.source.id.0);

                    evidence.insert(
                        evidence_id.clone(),
                        EvidenceRecord {
                            id: EvidenceId::new(evidence_id.clone())?,
                            source_id: self.source.id.clone(),
                            evidence_class: None,
                            locator: SourceLocator {
                                description: format!(
                                    "dtcDescriptionSelection[@dtcDescriptionId='{description_id}']/dtcQualifier[{index}]"
                                ),
                                document_page: None,
                                document_section: Some("dtcDescriptionQualification".into()),
                                record_key: Some(code.to_string()),
                                capture_timestamp_us: None,
                            },
                            excerpt: Some(truncate(&format!("{code}: {text}"))),
                            notes: None,
                        },
                    );
                    records.insert(
                        record_id.clone(),
                        KnowledgeRecord {
                            id: record_id,
                            entity: entity.clone(),
                            key: ClaimKey::Alias,
                            value: KnowledgeValue::Text {
                                value: text.clone(),
                            },
                            applicability,
                            evidence_ids: vec![EvidenceId::new(evidence_id)?],
                            // Overwritten once the source type is known.
                            validation_state: ValidationState::Unverified,
                        },
                    );
                }
            }
        }

        // ------------------------------------------------------------------
        // The help layer.
        //
        // Beside the descriptions, the document carries screens of help text:
        // possible causes, actions required, monitoring conditions, in SDD's
        // own words. A screen is chosen by model, model year, fault type and,
        // where they differ by it, the engine (`help_choice`); it names
        // mnemonics, and the document's own string table holds their text.
        // Two thirds of the corpus's codes carry one.
        //
        // The chain is recorded as it stands — which screen a car is given,
        // and separately what each screen says — because one screen serves
        // dozens of model-and-year pairs and its text would otherwise be
        // written dozens of times.
        let mnemonics = mnemonic_texts(root);
        // Screen number → (its name, what it says, joined by newline; its
        // items by name with each text flattened).
        let screens: BTreeMap<String, (String, String, String)> = help_screens(root)
            .into_iter()
            .filter_map(|(id, (screen_name, items))| {
                let named: Vec<(&String, &String)> = items
                    .iter()
                    .filter_map(|item| mnemonics.get(item).map(|text| (item, text)))
                    .collect();
                let text = named
                    .iter()
                    .map(|(_, text)| text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                // A screen with nothing in it is no help; SDD has many.
                if text.trim().is_empty() {
                    return None;
                }
                // The same screen by name: a mnemonic's text may hold a
                // newline, and the name is the unit a translation is
                // keyed by, so each item is one line here whatever its
                // text does.
                let item_lines = named
                    .iter()
                    .map(|(name, text)| {
                        format!(
                            "{name}{DTC_HELP_ITEM_SEPARATOR}{}",
                            text.split_whitespace().collect::<Vec<_>>().join(" ")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                Some((id, (screen_name, text, item_lines)))
            })
            .collect();
        let mut used_screens: BTreeMap<String, (String, String)> = BTreeMap::new();

        let says = |screen: &str| screens.get(screen);
        for place in told_of_places(root, &self.cars, says) {
            for told in &place.told {
                let Told {
                    of,
                    data_name,
                    what: (screen_name, text, item_lines),
                } = told;
                used_screens.insert(screen_name.clone(), (text.clone(), item_lines.clone()));
                if self.language.is_some() {
                    continue;
                }

                let mut applicability =
                    applicability_from_qualifier(place.qualifier, self.timeline.as_ref())?;
                if let Some(fault_type) = place.fault_type {
                    applicability.other.insert(
                        DTC_FAULT_TYPE_DIMENSION.to_string(),
                        DimensionConstraint::one_of([fault_type.to_string()])?,
                    );
                }
                of.narrow(&mut applicability)?;
                applicability.validate()?;

                let named = |name: &str| place.qualifier.attribute(name).unwrap_or("any");
                let (module, model, year) = (named("module"), named("model"), named("year"));
                let record_id = format!(
                    "{}.dtc.{code_slug}.help.{}",
                    self.source.id.0,
                    slugify(
                        &format!(
                            "{module}-{model}-{year}-{}{}",
                            place.fault_type.unwrap_or("any"),
                            of.in_a_name()
                        ),
                        "help qualifier"
                    )?
                );
                let evidence_id = format!(
                    "{}.ev.{}.dtc.{code_slug}.helpdata.{}",
                    self.source.id.0,
                    self.source.id.0,
                    slugify(data_name, "helpScreenDataNameId")?
                );
                evidence
                    .entry(evidence_id.clone())
                    .or_insert_with(|| EvidenceRecord {
                        id: EvidenceId::new(evidence_id.clone()).expect("a validated id"),
                        source_id: self.source.id.clone(),
                        evidence_class: None,
                        locator: SourceLocator {
                            description: format!(
                                "helpScreenQualification/helpScreenDataName[@id='{data_name}']"
                            ),
                            document_page: None,
                            document_section: Some("helpScreenQualification".into()),
                            record_key: Some(code.to_string()),
                            capture_timestamp_us: None,
                        },
                        excerpt: Some(truncate(&format!("{code}: {screen_name}"))),
                        notes: None,
                    });
                records.insert(
                    record_id.clone(),
                    KnowledgeRecord {
                        id: record_id,
                        entity: entity.clone(),
                        key: ClaimKey::Custom {
                            name: DTC_HELP_CLAIM.to_string(),
                        },
                        value: KnowledgeValue::Text {
                            value: screen_name.clone(),
                        },
                        applicability,
                        evidence_ids: vec![EvidenceId::new(evidence_id)?],
                        validation_state: ValidationState::Unverified,
                    },
                );
            }
        }

        // What each selected screen says, written once whatever selects it —
        // and, for a pack in another language, the only thing written.
        let suffix = self.language_suffix();
        for (screen_name, (text, item_lines)) in used_screens {
            let screen_slug = slugify(&screen_name, "helpScreen name")?;
            let record_id = format!(
                "{}.dtc.{code_slug}.helpscreen.{screen_slug}{suffix}",
                self.source.id.0
            );
            // The English evidence id repeats the source id inside the record
            // id, as every F9 adapter's does, and the longest in the corpus is
            // 119 of the 128 characters an id may have. A language pack's
            // source id is longer by its code and the record id by the
            // suffix, which would carry fifteen of them past the limit — so
            // for a language pack the record id enters without its source
            // prefix, which the evidence id already begins with.
            let evidence_id = match &self.language {
                None => format!("{}.ev.{record_id}", self.source.id.0),
                Some(_) => format!(
                    "{}.ev.dtc.{code_slug}.helpscreen.{screen_slug}{suffix}",
                    self.source.id.0
                ),
            };
            evidence.insert(
                evidence_id.clone(),
                EvidenceRecord {
                    id: EvidenceId::new(evidence_id.clone())?,
                    source_id: self.source.id.clone(),
                    evidence_class: None,
                    locator: SourceLocator {
                        description: format!("helpScreenList/helpScreen[@name='{screen_name}']"),
                        document_page: None,
                        document_section: Some("helpScreenList".into()),
                        record_key: Some(code.to_string()),
                        capture_timestamp_us: None,
                    },
                    excerpt: Some(truncate(&text)),
                    notes: None,
                },
            );
            records.insert(
                record_id.clone(),
                KnowledgeRecord {
                    id: record_id,
                    entity: entity.clone(),
                    key: ClaimKey::Custom {
                        name: format!("{DTC_HELP_SCREEN_CLAIM_PREFIX}{screen_name}{suffix}"),
                    },
                    value: KnowledgeValue::Text { value: text },
                    // A screen's text is the same wherever it is selected; the
                    // selection above is what a car has to match.
                    applicability: qualified_applicability(),
                    evidence_ids: vec![EvidenceId::new(evidence_id.clone())?],
                    validation_state: ValidationState::Unverified,
                },
            );
            // The same screen as the names of its items, on the same
            // evidence, so a translation keyed by name reaches every line.
            let items_record_id = format!(
                "{}.dtc.{code_slug}.helpscreenitems.{screen_slug}{suffix}",
                self.source.id.0
            );
            records.insert(
                items_record_id.clone(),
                KnowledgeRecord {
                    id: items_record_id,
                    entity: entity.clone(),
                    key: ClaimKey::Custom {
                        name: format!("{DTC_HELP_SCREEN_ITEMS_CLAIM_PREFIX}{screen_name}{suffix}"),
                    },
                    value: KnowledgeValue::Text { value: item_lines },
                    applicability: qualified_applicability(),
                    evidence_ids: vec![EvidenceId::new(evidence_id)?],
                    validation_state: ValidationState::Unverified,
                },
            );
        }

        // A document with no selected screen is a third of the corpus: in
        // English it still carries its descriptions, in another language it
        // carries nothing this adapter writes, and that is not a fault of the
        // document — the batch is simply empty. So it is of an English one
        // whose descriptions are only names.
        if records.is_empty() && self.language.is_none() && !only_named {
            return Err(KnowledgeError::Parse(format!(
                "no qualified descriptions were found for {code}"
            )));
        }

        Ok(self.batch(evidence, records))
    }
}

impl DtcHelpAdapter {
    fn batch(
        &self,
        evidence: BTreeMap<String, EvidenceRecord>,
        records: BTreeMap<String, KnowledgeRecord>,
    ) -> IngestionBatch {
        let class = evidence_class_for(self.source.source_type);
        let state = validation_state_for(self.source.source_type);
        IngestionBatch {
            schema_version: KNOWLEDGE_SCHEMA_VERSION,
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
        }
    }
}

/// Which name of a code the module of each programme is shown by, as the
/// English records of this document say it: of several - a module's other
/// model-years may have another - the one that stands first among them. The
/// name's number and the module, with the programmes.
fn names_shown(
    qualification: roxmltree::Node<'_, '_>,
    descriptions: &BTreeMap<String, String>,
) -> Result<BTreeMap<(String, String), BTreeSet<String>>, KnowledgeError> {
    let mut selections: BTreeMap<&str, Vec<roxmltree::Node<'_, '_>>> = BTreeMap::new();
    for selection in qualification
        .children()
        .filter(|node| node.is_element() && node.tag_name().name() == "dtcDescriptionSelection")
    {
        let id = require_attribute(selection, "dtcDescriptionId")?;
        if descriptions.contains_key(id) {
            selections.entry(id).or_default().push(selection);
        }
    }
    let mut shown: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    let mut named = BTreeSet::new();
    for (id, selections) in selections {
        let qualifiers = selections.iter().flat_map(|selection| selection.children());
        for qualifier in
            qualifiers.filter(|node| node.is_element() && node.tag_name().name() == "dtcQualifier")
        {
            let of = |name: &str| {
                qualifier
                    .attribute(name)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
            };
            let (Some(module), Some(programme)) = (of("module"), of("model")) else {
                continue;
            };
            if named.insert((module, programme)) {
                shown
                    .entry((id.to_string(), module.to_string()))
                    .or_default()
                    .insert(programme.to_string());
            }
        }
    }
    Ok(shown)
}

/// The document's own string table: mnemonic name to the text it stands for.
/// The text is CDATA, so every text descendant is taken, not just the first.
pub(crate) fn mnemonic_texts(root: roxmltree::Node<'_, '_>) -> BTreeMap<String, String> {
    let mut texts = BTreeMap::new();
    let Some(list) = child_element(root, "helpScreenMnemonicList") else {
        return texts;
    };
    for entry in list
        .children()
        .filter(|node| node.is_element() && node.tag_name().name() == "mnemonic")
    {
        let Some(name) = entry.attribute("name") else {
            continue;
        };
        let text: String = entry
            .descendants()
            .filter(|node| node.is_text())
            .filter_map(|node| node.text())
            .collect();
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        texts.insert(name.to_string(), text.to_string());
    }
    texts
}

/// Screen id to its name and the mnemonics it shows, in the order it shows
/// them: a heading, then what belongs under it.
pub(crate) fn help_screens(
    root: roxmltree::Node<'_, '_>,
) -> BTreeMap<String, (String, Vec<String>)> {
    let mut screens = BTreeMap::new();
    let Some(list) = child_element(root, "helpScreenList") else {
        return screens;
    };
    for screen in list
        .children()
        .filter(|node| node.is_element() && node.tag_name().name() == "helpScreen")
    {
        let (Some(id), Some(name)) = (screen.attribute("id"), screen.attribute("name")) else {
            continue;
        };
        let items: Vec<String> = screen
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "helpScreenItem")
            .filter_map(|node| node.attribute("mnemonicName").map(str::to_string))
            .collect();
        screens.insert(id.to_string(), (name.to_string(), items));
    }
    screens
}

/// Map one `dtcQualifier` onto applicability.
///
/// An attribute the parser does not understand is rejected rather than dropped,
/// because a silently ignored qualifier would widen the claim beyond its source.
pub(crate) fn applicability_from_qualifier(
    qualifier: roxmltree::Node<'_, '_>,
    timeline: Option<&ModelYearTimeline>,
) -> Result<Applicability, KnowledgeError> {
    let mut applicability = qualified_applicability();
    let mut designation = None;
    let mut program = None;
    for attribute in qualifier.attributes() {
        let value = attribute.value().trim();
        if value.is_empty() {
            continue;
        }
        match attribute.name() {
            "module" => {
                applicability.ecu_family = DimensionConstraint::one_of([value.to_string()])?
            }
            "model" => {
                program = Some(value);
                applicability.vehicle_program = DimensionConstraint::one_of([value.to_string()])?
            }
            "year" => {
                designation = Some(value);
                applicability.other.insert(
                    MODEL_YEAR_DESIGNATION_DIMENSION.to_string(),
                    DimensionConstraint::one_of([value.to_string()])?,
                );
            }
            "dtcType" => {
                applicability.other.insert(
                    DTC_TYPE_DIMENSION.to_string(),
                    DimensionConstraint::one_of([value.to_string()])?,
                );
            }
            "moduleDataName" => {
                applicability.other.insert(
                    MODULE_DATA_NAME_DIMENSION.to_string(),
                    DimensionConstraint::one_of([value.to_string()])?,
                );
            }
            other => {
                return Err(KnowledgeError::Parse(format!(
                    "dtcQualifier carries an unrecognised attribute '{other}'"
                )))
            }
        }
    }
    if applicability == qualified_applicability() {
        return Err(KnowledgeError::Parse(
            "dtcQualifier carries no usable qualification".into(),
        ));
    }
    // The verbatim designation above is always kept; the derived range is an
    // opt-in re-expression of it.
    if let (Some(timeline), Some(program), Some(designation)) = (timeline, program, designation) {
        if let Some(range) = timeline.range_for(program, designation)? {
            applicability.model_year = range;
        }
    }
    applicability.validate()?;
    Ok(applicability)
}

fn truncate(value: &str) -> String {
    value.chars().take(500).collect()
}
