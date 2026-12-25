use crate::dtc::iso_code_for;
use crate::{
    child_element, child_text, evidence_class_for, qualified_applicability, require_attribute,
    slugify, validation_state_for, ConverterCatalogue, ConverterInfo, ModelYearTimeline,
};
use knowledge::{
    Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceId, EvidenceRecord,
    IngestionAdapter, IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord,
    KnowledgeValue, SourceLocator, SourceRecord, ValidationState, YearConstraint,
    KNOWLEDGE_SCHEMA_VERSION,
};
use std::collections::BTreeMap;

pub const DID_FORMATTING_PARSER_ID: &str = "sdd-did-formatting";
const DID_FORMATTING_PARSER_VERSION: &str = "1.0.0";

/// Custom applicability dimension holding an SDD model-year breakpoint.
///
/// SDD qualifies data by a breakpoint such as `MY10` rather than by a year
/// range. Whether a breakpoint means "this model year" or "this model year and
/// later" is not stated in the published data, so the marker is recorded
/// verbatim on its own dimension and `model_year` stays unknown. Establishing
/// breakpoint semantics is a separate evidence question.
pub const YEAR_BREAKPOINT_DIMENSION: &str = "sdd_year_breakpoint";

/// The namespace of a language pack's parameter text (`ADR-0034`, amended
/// 2026-10-03): `sdd_parameter.<lang>`, the language last as the text
/// database names it. Such a record carries, as its encoding, `name=<the
/// parameter's name in that language>` and the converter's states named in
/// that language; it joins the English record by its id, which both packs
/// build from the same `KeyedData` and `ReadParameter` ids.
pub const PARAMETER_TEXT_NAMESPACE: &str = "sdd_parameter";

/// Adapter for the SDD DID formatting catalogues under `gradex/Snapshot`.
///
/// Every parameter in these files is a `ReadParameter`, so the corpus is
/// read-only by construction and is stage-1 material by nature rather than by
/// filtering. Any other parameter element is rejected instead of ignored.
#[derive(Clone, Debug)]
pub struct DidFormattingAdapter {
    source: SourceRecord,
    converters: ConverterCatalogue,
    timeline: Option<ModelYearTimeline>,
    /// `None` for the English catalogue; a language code for the same
    /// catalogue in another language, of which only the names are written
    /// (`ADR-0034`, amended 2026-10-03).
    language: Option<String>,
}

impl DidFormattingAdapter {
    pub fn new(
        source: SourceRecord,
        converters: ConverterCatalogue,
    ) -> Result<Self, KnowledgeError> {
        source.validate()?;
        Ok(Self {
            source,
            converters,
            timeline: None,
            language: None,
        })
    }

    /// Read this pack as the same catalogue in another language (`ADR-0034`,
    /// amended 2026-10-03): only the names are written, beside the English
    /// records they join by structure, and the document must declare that
    /// language itself.
    pub fn with_language(mut self, language: &str) -> Result<Self, KnowledgeError> {
        if iso_code_for(language).is_none() {
            return Err(KnowledgeError::Parse(format!(
                "no DID formatting pack is known for language code {language:?}"
            )));
        }
        self.language = Some(language.to_string());
        Ok(self)
    }

    /// Opt in to deriving calendar year ranges from breakpoints.
    ///
    /// See `ADR-0011`. Without this the marker is recorded verbatim and
    /// `model_year` stays unknown.
    pub fn with_timeline(mut self, timeline: ModelYearTimeline) -> Self {
        self.timeline = Some(timeline);
        self
    }
}

impl IngestionAdapter for DidFormattingAdapter {
    fn parser_id(&self) -> &'static str {
        DID_FORMATTING_PARSER_ID
    }

    fn parser_version(&self) -> &'static str {
        DID_FORMATTING_PARSER_VERSION
    }

    fn parse(&self, input: &str) -> Result<IngestionBatch, KnowledgeError> {
        let document = roxmltree::Document::parse(input)
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let component = document.root_element();
        if component.tag_name().name() != "COMPONENT" {
            return Err(KnowledgeError::Parse(format!(
                "expected a <COMPONENT> root, found <{}>",
                component.tag_name().name()
            )));
        }

        // The document names its own language; a pack mounted under the
        // wrong name must not write one language under the other's claim.
        let expected = match self.language.as_deref() {
            Some(language) => iso_code_for(language).unwrap_or("en"),
            None => "en",
        };
        if let Some(declared) = component.attribute("langcode") {
            if declared != expected {
                return Err(KnowledgeError::Parse(format!(
                    "the document declares langcode {declared:?}, this pack is read as {expected:?}"
                )));
            }
        }
        // The converters name their states in the pack's language too, and
        // declare no language: the words are checked instead.
        if let Some(cyrillic) = self.converters.states_mostly_cyrillic() {
            let expect_cyrillic = self.language.as_deref() == Some("rus");
            if cyrillic != expect_cyrillic {
                return Err(KnowledgeError::Parse(format!(
                    "the converter catalogue names its states {} in Cyrillic, which does not fit a pack read as {expected:?}",
                    if cyrillic { "mostly" } else { "not" }
                )));
            }
        }

        let mut evidence = BTreeMap::new();
        let mut records = BTreeMap::new();
        for container in component.children().filter(|node| {
            node.is_element() && node.tag_name().name() == "KeyedDataRecordContainer"
        }) {
            for keyed in container
                .children()
                .filter(|node| node.is_element() && node.tag_name().name() == "KeyedData")
            {
                self.add_keyed_data(keyed, &mut evidence, &mut records)?;
            }
        }
        if records.is_empty() {
            return Err(KnowledgeError::Parse(
                "no DID parameter definitions were found".into(),
            ));
        }

        let class = evidence_class_for(self.source.source_type);
        let state = validation_state_for(self.source.source_type);
        Ok(IngestionBatch {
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
        })
    }
}

impl DidFormattingAdapter {
    fn add_keyed_data(
        &self,
        keyed: roxmltree::Node<'_, '_>,
        evidence: &mut BTreeMap<String, EvidenceRecord>,
        records: &mut BTreeMap<String, KnowledgeRecord>,
    ) -> Result<(), KnowledgeError> {
        let keyed_id = require_attribute(keyed, "id")?;
        let properties = child_element(keyed, "Properties").ok_or_else(|| {
            KnowledgeError::Parse(format!("<KeyedData id='{keyed_id}'> has no <Properties>"))
        })?;

        let key_size = child_text(properties, "keySize")
            .ok_or_else(|| {
                KnowledgeError::Parse(format!("<KeyedData id='{keyed_id}'> has no keySize"))
            })?
            .parse::<u32>()
            .map_err(|_| {
                KnowledgeError::Parse(format!(
                    "<KeyedData id='{keyed_id}'> has a non-numeric keySize"
                ))
            })?;
        let identifier = format!("0x{key_size:04X}");
        verify_identifier_matches_id(keyed_id, key_size, &identifier)?;

        let data_size = child_text(properties, "dataSize")
            .and_then(|value| value.parse::<i64>().ok())
            .filter(|size| *size > 0);

        // SDD qualifies a record in one of two places: the "Fully Qualified"
        // catalogue tests model, year and engine on the <KeyedData>, the
        // "Fully Qualified Bit" catalogue tests only the module there and
        // puts model, year and engine on each <ReadParameter>. Both are read:
        // the record's tests are collected here and each parameter's own are
        // added to them below. Until 2026-11-15 the parameter's were skipped,
        // and 5,687 bit-packed parameters of the real corpus were exported as
        // enabled for every programme and engine.
        let keyed_enable = child_element(properties, "enable");
        let keyed_tests = match keyed_enable {
            Some(enable) => enable_tests(enable, keyed_id, &BTreeMap::new())?,
            None => BTreeMap::new(),
        };

        let keyed_slug = slugify(keyed_id, "KeyedData id")?;
        let entity = KnowledgeEntity {
            kind: EntityKind::IdentifierParameter,
            id: format!("DID-{identifier}"),
        };

        // Anything that is not a ReadParameter would be a non-read access path.
        // Rejecting rather than skipping keeps the read-only guarantee honest.
        for child in keyed.children().filter(|node| node.is_element()) {
            let name = child.tag_name().name();
            if name != "Properties" && name != "ReadParameter" {
                return Err(KnowledgeError::Parse(format!(
                    "<KeyedData id='{keyed_id}'> contains unsupported non-read element <{name}>"
                )));
            }
        }

        for parameter in keyed
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "ReadParameter")
        {
            let parameter_id = require_attribute(parameter, "id")?;
            let name = child_element(parameter, "Properties")
                .and_then(|properties| child_text(properties, "name"))
                .ok_or_else(|| {
                    KnowledgeError::Parse(format!(
                        "ReadParameter {parameter_id} of '{keyed_id}' has no name"
                    ))
                })?;
            let converter_id = child_element(parameter, "SHORTCUT")
                .and_then(|shortcut| shortcut.attribute("id"))
                .map(str::trim)
                .filter(|value| !value.is_empty());
            let parameter_enable = child_element(parameter, "Properties")
                .and_then(|properties| child_element(properties, "enable"));
            let applicability = match (keyed_enable, parameter_enable) {
                (None, None) => Applicability::default(),
                (_, Some(enable)) => {
                    let scope = format!("{keyed_id}'/ReadParameter '{parameter_id}");
                    let tests = enable_tests(enable, &scope, &keyed_tests)?;
                    applicability_from_tests(&tests, &scope, self.timeline.as_ref())?
                }
                (Some(_), None) => {
                    applicability_from_tests(&keyed_tests, keyed_id, self.timeline.as_ref())?
                }
            };

            let record_id = format!(
                "{}.did.{keyed_slug}.p{}",
                self.source.id.0,
                slugify(parameter_id, "ReadParameter id")?
            );
            let evidence_id = format!("{}.ev.{record_id}", self.source.id.0);

            let converter = converter_id.and_then(|id| self.converters.get(id));
            let unit = converter.and_then(|info| info.out_unit.clone());
            let encoding = encoding_descriptor(parameter, data_size, converter_id, converter)
                .map_err(|reason| {
                    KnowledgeError::Parse(format!(
                        "ReadParameter {parameter_id} of '{keyed_id}' {reason}"
                    ))
                })?;

            insert_unique(
                evidence,
                evidence_id.clone(),
                EvidenceRecord {
                    id: EvidenceId::new(evidence_id.clone())?,
                    source_id: self.source.id.clone(),
                    evidence_class: None,
                    locator: SourceLocator {
                        description: format!(
                            "KeyedData[@id='{keyed_id}']/ReadParameter[@id='{parameter_id}']"
                        ),
                        document_page: None,
                        document_section: Some("Snapshot DID formatting".into()),
                        record_key: Some(keyed_id.to_string()),
                        capture_timestamp_us: None,
                    },
                    excerpt: Some(truncate(&format!("{identifier} {parameter_id}: {name}"))),
                    notes: None,
                },
                "evidence",
            )?;
            // The English catalogue is the parameter's record: its name is the
            // claim, its layout the value. Another language's pack writes,
            // under the same record id, only the name and the states in that
            // language, as the encoding's text: the join is the id both packs
            // build from the same KeyedData and ReadParameter ids.
            let (key, value) = match &self.language {
                None => (
                    ClaimKey::ParameterDefinition {
                        parameter: name.to_string(),
                    },
                    KnowledgeValue::IdentifierDefinition {
                        identifier: identifier.clone(),
                        encoding: Some(encoding),
                        unit,
                    },
                ),
                Some(language) => (
                    ClaimKey::IdentifierDefinition {
                        namespace: format!("{PARAMETER_TEXT_NAMESPACE}.{language}"),
                    },
                    KnowledgeValue::IdentifierDefinition {
                        identifier: identifier.clone(),
                        encoding: Some(format!("name={};{encoding}", escape_state_name(name))),
                        unit: None,
                    },
                ),
            };
            insert_unique(
                records,
                record_id.clone(),
                KnowledgeRecord {
                    id: record_id,
                    entity: entity.clone(),
                    key,
                    value,
                    applicability: applicability.clone(),
                    evidence_ids: vec![EvidenceId::new(evidence_id)?],
                    // Overwritten once the source type is known.
                    validation_state: ValidationState::Unverified,
                },
                "knowledge record",
            )?;
        }
        Ok(())
    }
}

/// Compact, deterministic description of where a parameter sits in the payload.
fn encoding_descriptor(
    parameter: roxmltree::Node<'_, '_>,
    data_size: Option<i64>,
    converter_id: Option<&str>,
    converter: Option<&ConverterInfo>,
) -> Result<String, String> {
    let mut parts = Vec::new();
    let mut width = data_size;
    if let (Some(lsb), Some(msb)) = (
        parameter.attribute("lsbNumber"),
        parameter.attribute("msbNumber"),
    ) {
        parts.push(format!("bytes={}..{}", lsb.trim(), msb.trim()));
        width = match (lsb.trim().parse::<i64>(), msb.trim().parse::<i64>()) {
            (Ok(lsb), Ok(msb)) => Some(msb - lsb + 1),
            _ => None,
        };
    }
    if let Some(size) = data_size {
        parts.push(format!("size={size}"));
    }
    if let Some(mask) = parameter.attribute("mask").map(str::trim) {
        // SDD writes a full-width mask as the signed value -1.
        match mask.parse::<i64>() {
            Ok(-1) => parts.push("mask=all".into()),
            Ok(value) if value >= 0 => parts.push(format!("mask=0x{value:x}")),
            _ => parts.push(format!("mask={mask}")),
        }
        // Where in its bytes the value sits: bit 0 unless SDD says otherwise.
        // Written for every value that does not fill its bytes, so that a
        // copy which says "bit 0" is told from one cut before 2026-12-25,
        // which says nothing. A value that fills them has one place only.
        let shift = match parameter.attribute("shift").map(str::trim) {
            Some(shift) => shift
                .parse::<u32>()
                .map_err(|_| format!("has a shift that is no number of bits: '{shift}'"))?,
            None => 0,
        };
        let fills = mask.parse::<i64>().is_ok_and(|mask| {
            mask == -1
                || mask == 0xFF && width.is_none()
                || width.is_some_and(|width| {
                    (1..8).contains(&width) && mask == (1_i64 << (8 * width)) - 1
                })
        });
        if shift > 0 || !fills {
            parts.push(format!("shift={shift}"));
        }
    }
    if let Some(converter) = converter_id {
        parts.push(format!("converter={converter}"));
    }
    // The converter's arithmetic, verbatim, so a value can be presented as
    // SDD presents it (ADR-0014 M1). Nothing is derived here.
    if let Some(info) = converter {
        if !info.map_points.is_empty() {
            let points: Vec<String> = info
                .map_points
                .iter()
                .map(|(x, y)| format!("{x}:{y}"))
                .collect();
            parts.push(format!("map={}", points.join("|")));
        } else if let Some(multiplier) = &info.multiplier {
            parts.push(format!("scale={multiplier}"));
            if let Some(offset) = &info.offset {
                parts.push(format!("offset={offset}"));
            }
            if let Some(offset_first) = info.offset_first {
                parts.push(format!("offset_first={offset_first}"));
            }
        }
        if !info.states.is_empty() {
            let states: Vec<String> = info
                .states
                .iter()
                .map(|state| {
                    format!(
                        "{}..{}={}",
                        state.low,
                        state.high,
                        escape_state_name(&state.name)
                    )
                })
                .collect();
            parts.push(format!("states={}", states.join("|")));
        }
    }
    Ok(parts.join(";"))
}

/// Keep a state name from breaking the descriptor's own separators. The
/// decoder reverses exactly these four replacements.
pub(crate) fn escape_state_name(name: &str) -> String {
    name.replace('%', "%25")
        .replace(';', "%3B")
        .replace('|', "%7C")
        .replace('=', "%3D")
}

/// The string equality tests of an SDD `enable` expression, by tactic, added
/// to the tests already in force (`inherited`: the record's, when the
/// expression is a parameter's).
///
/// Only a conjunction of string equality tests is understood. Any other
/// operator or an unrecognised tactic is rejected, because silently ignoring a
/// qualification would widen applicability beyond what the source states. A
/// tactic tested twice with different values is rejected for the same reason:
/// the source would be contradicting itself, and either reading widens it.
fn enable_tests(
    enable: roxmltree::Node<'_, '_>,
    keyed_id: &str,
    inherited: &BTreeMap<&'static str, String>,
) -> Result<BTreeMap<&'static str, String>, KnowledgeError> {
    let mut tests = inherited.clone();
    for node in enable.descendants().filter(|node| node.is_element()) {
        match node.tag_name().name() {
            "OR" | "NOT" | "XOR" => {
                return Err(KnowledgeError::Parse(format!(
                    "<KeyedData id='{keyed_id}'> uses an unsupported <{}> qualification",
                    node.tag_name().name()
                )))
            }
            "STRING-TEST-TACTIC" => {
                let tactic = require_attribute(node, "id")?;
                let value = child_element(node, "Properties")
                    .and_then(|properties| child_text(properties, "string2"))
                    .ok_or_else(|| {
                        KnowledgeError::Parse(format!(
                            "tactic '{tactic}' of '{keyed_id}' has no comparison value"
                        ))
                    })?;
                let tactic: &'static str = match tactic {
                    "module" => "module",
                    "model" => "model",
                    "type" => "type",
                    "subType" => "subType",
                    "year" => "year",
                    other => {
                        return Err(KnowledgeError::Parse(format!(
                        "<KeyedData id='{keyed_id}'> uses an unrecognised qualification '{other}'"
                    )))
                    }
                };
                match tests.get(tactic) {
                    Some(existing) if existing == value => {}
                    Some(_) => {
                        return Err(KnowledgeError::Parse(format!(
                            "<KeyedData id='{keyed_id}'> qualifies '{tactic}' twice with different values"
                        )))
                    }
                    None => {
                        tests.insert(tactic, value.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    Ok(tests)
}

/// Applicability from the tests in force on a record or a parameter.
fn applicability_from_tests(
    tests: &BTreeMap<&'static str, String>,
    keyed_id: &str,
    timeline: Option<&ModelYearTimeline>,
) -> Result<Applicability, KnowledgeError> {
    let mut applicability = qualified_applicability();
    let module = tests.get("module");
    let model = tests.get("model");
    let powertrain = tests.get("type");
    let variant = tests.get("subType");
    let breakpoint = tests.get("year");

    if let Some(value) = module {
        applicability.ecu_family = DimensionConstraint::one_of([value.to_string()])?;
    }
    if let Some(value) = model {
        applicability.vehicle_program = DimensionConstraint::one_of([value.to_string()])?;
    }
    if let Some(value) = powertrain {
        applicability.powertrain = DimensionConstraint::one_of([value.to_string()])?;
    }
    if let Some(value) = variant {
        applicability.variant = DimensionConstraint::one_of([value.to_string()])?;
    }
    if let Some(value) = breakpoint {
        applicability.other.insert(
            YEAR_BREAKPOINT_DIMENSION.to_string(),
            DimensionConstraint::one_of([value.to_string()])?,
        );
        // The verbatim marker above is always kept; the derived range is an
        // opt-in re-expression of it, so the derivation stays reversible.
        if let (Some(timeline), Some(program)) = (timeline, model) {
            if let Some(range) = timeline.range_for(program, value)? {
                applicability.model_year = range;
            }
        }
    }
    // An enable expression is a predicate: a qualification it does not test is
    // one it does not constrain. With no year test the entry is enabled for
    // every model year, which is a statement, not the absence of one.
    if breakpoint.is_none() {
        applicability.model_year = YearConstraint::Any;
    }
    applicability
        .validate()
        .map_err(|error| KnowledgeError::Parse(format!("<KeyedData id='{keyed_id}'>: {error}")))?;
    Ok(applicability)
}

/// Cross-check the decimal `keySize` against the hex identifier in the element id.
fn verify_identifier_matches_id(
    keyed_id: &str,
    key_size: u32,
    identifier: &str,
) -> Result<(), KnowledgeError> {
    let Some(token) = keyed_id
        .split_whitespace()
        .find(|token| token.starts_with("0x") || token.starts_with("0X"))
    else {
        return Ok(());
    };
    let declared = u32::from_str_radix(token.trim_start_matches("0x").trim_start_matches("0X"), 16)
        .map_err(|_| {
            KnowledgeError::Parse(format!("'{keyed_id}' has an unparsable identifier token"))
        })?;
    if declared != key_size {
        return Err(KnowledgeError::Parse(format!(
            "'{keyed_id}' declares {token} but keySize is {key_size} ({identifier})"
        )));
    }
    Ok(())
}

fn insert_unique<T: PartialEq>(
    map: &mut BTreeMap<String, T>,
    id: String,
    value: T,
    kind: &str,
) -> Result<(), KnowledgeError> {
    match map.get(&id) {
        Some(existing) if existing == &value => Ok(()),
        Some(_) => Err(KnowledgeError::Parse(format!(
            "conflicting {kind} generated for id {id}"
        ))),
        None => {
            map.insert(id, value);
            Ok(())
        }
    }
}

fn truncate(value: &str) -> String {
    value.chars().take(500).collect()
}
