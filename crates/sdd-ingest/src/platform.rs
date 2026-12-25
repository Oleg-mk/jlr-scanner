use crate::layouts::ModuleLayouts;
use crate::{
    child_element, child_text, evidence_class_for, preferred_segment, qualified_applicability,
    require_attribute, validation_state_for, ModelYearTimeline, PARAMETER_TEXT_NAMESPACE,
    YEAR_BREAKPOINT_DIMENSION,
};
use knowledge::{
    Applicability, CanIdFormat, ClaimKey, DimensionConstraint, EntityKind, EvidenceId,
    EvidenceRecord, IngestionAdapter, IngestionBatch, KnowledgeEntity, KnowledgeError,
    KnowledgeRecord, KnowledgeValue, SourceLocator, SourceRecord, ValidationState,
    KNOWLEDGE_SCHEMA_VERSION,
};
use std::collections::BTreeMap;

pub const PLATFORM_PARSER_ID: &str = "sdd-platform";
const PLATFORM_PARSER_VERSION: &str = "1.0.0";

/// Claim key under which a module's SDD network membership is recorded.
pub const NETWORK_CLAIM: &str = "sdd_network";
/// Claim key under which a module's `<fitment>` is recorded verbatim —
/// `mandatory`, `optional` or `dealer`. SDD's own module screen draws a
/// silent `optional` module as not fitted, and only a silent `mandatory`
/// one as a fault.
pub const FITMENT_CLAIM: &str = "sdd_fitment";
/// Claim key under which the platform document's own condition on a module is
/// recorded, `when=<ID=VALUE>`: SDD fits the module on a car whose
/// configuration sets that qualifier to that value, and on no other
/// (`<CCF_qualifier>` beside the module's `<fitment>`; ADR-0046, amended
/// 2026-12-25).
pub const FITMENT_CONDITION_CLAIM: &str = "sdd_fitment_condition";
/// Claim key under which a module's `<method type="connect">` is recorded:
/// the module SDD runs it through (`pwr_module`) and the method's name, as
/// `module=BCM_SYSTEM_A;method=VIM_CONNECT_01`. SDD connects such a module
/// through the other one before it reads it; a read-only stage sends no
/// such command, so the module's silence is expected, not a fault.
pub const CONNECT_METHOD_CLAIM: &str = "sdd_connect_method";
/// Claim key under which a module's code name is recorded verbatim, the
/// text of `<module_code_name>` (`TVM_SYSTEM_A`): which of SDD's module
/// definitions (`presence.rs`) are this module's. A programme-year can hold
/// definitions of two codes under one acronym, `FEM_SYSTEM_A` beside
/// `FEM_SYSTEM_B`, and only the one the platform names is the car's.
pub const MODULE_CODE_CLAIM: &str = "sdd_module_code";
/// The gateway in front of a module's sub-network, as the platform document
/// states it (`ADR-0039`): `main_net`, `sub_net`, `gateway`, `access` and, for
/// an `enhanced` bus, the `prefix`, the masks and the network addresses of
/// its layout, verbatim, in the escaped `key=value;…` text of `ADR-0028`.
/// Recorded per module, as the bus facts are, so the survey reads it where
/// it reads the module.
pub const GATEWAY_CLAIM: &str = "sdd_gateway";
/// Custom claim holding a module's physical (node) address verbatim, for the
/// addressing schemes — `normal_fixed`, `enhanced` — whose CAN identifiers are
/// derived from a prefix and this address rather than stated. The derivation
/// is not performed here: the module is recorded so that it is *seen*, and it
/// resolves as unreachable until a later slice derives identifiers with the
/// standard as evidence.
pub const PHYSICAL_ADDRESS_CLAIM: &str = "sdd_physical_address";
/// Encoding descriptor of an identification identifier (ADR-0027): the whole
/// payload is a text — a part number, a serial, a VIN. The decoder shows
/// printable ASCII as text and anything else as bytes.
pub const IDENTIFICATION_ENCODING: &str = "text=ascii";
/// The module's data-identifier sets whose members are a module's
/// identification: its own set, the software part numbers, the pre-delivery
/// list. The module's own set also carries data that is not identification;
/// only its `0xF100`–`0xF1FF` members are taken (ADR-0027).
const IDENTIFICATION_SET_TYPES: [&str; 3] = ["NET", "SWDL", "PDI"];
const IDENTIFICATION_RANGE: std::ops::RangeInclusive<u16> = 0xF100..=0xF1FF;
/// The one service an identification identifier is read with.
const READ_DATA_BY_IDENTIFIER_SERVICE: &str = "0x22";

/// One `<did>` of a named data-identifier set, as the platform declares it.
#[derive(Clone, Debug)]
struct DeclaredIdentifier {
    identifier: u16,
    /// SDD's human text for it (`ECU Core Assembly Number`), or its
    /// attribute name when the text is absent.
    name: String,
    /// The service SDD reads it with, verbatim (`0x22`).
    service: Option<String>,
}

/// Adapter for the SDD `PLATFORM_<PROGRAM>_<YEAR>.xml` documents.
///
/// These carry the vehicle's network architecture and its module fitment list:
/// which buses exist, at what rate and identifier width, and which diagnostic
/// CAN identifiers reach each module. It is the addressing layer the rest of the
/// SDD corpus does not state.
///
/// # Only diagnostic-session addressing is ingested
///
/// Each module declares addresses for both a `diag` and a `prog` session.
/// Programming-session addressing is a route into software download, which is
/// outside every current stage, so it is **not ingested at all** rather than
/// recorded and hoped to be ignored. A route that exists in the knowledge base
/// is a route something can be built on.
#[derive(Clone, Debug)]
pub struct PlatformAdapter {
    source: SourceRecord,
    timeline: Option<ModelYearTimeline>,
    derive_normal_fixed: bool,
    /// Whether a physical address in the 11-bit identifier range on a
    /// normal 11-bit bus is derived to identifiers (ADR-0039, decision 6).
    derive_eleven_bit: bool,
    battery_formatting: Option<std::sync::Arc<BatteryFormatting>>,
    module_layouts: Option<std::sync::Arc<ModuleLayouts>>,
}

impl PlatformAdapter {
    pub fn new(source: SourceRecord) -> Result<Self, KnowledgeError> {
        source.validate()?;
        Ok(Self {
            source,
            timeline: None,
            derive_normal_fixed: false,
            derive_eleven_bit: false,
            battery_formatting: None,
            module_layouts: None,
        })
    }

    /// Opt in to deriving a calendar year range from the platform's marker.
    pub fn with_timeline(mut self, timeline: ModelYearTimeline) -> Self {
        self.timeline = Some(timeline);
        self
    }

    /// Opt in to deriving 29-bit CAN identifiers for physically addressed
    /// modules on `normal_fixed` buses (ADR-0017). The derived records cite
    /// the built-in standards and research manifests by evidence identifier,
    /// so the store must hold those manifests before such a batch is
    /// ingested; the application and the exporter both load them first.
    pub fn with_derived_normal_fixed_identifiers(mut self) -> Self {
        self.derive_normal_fixed = true;
        self
    }

    /// Derive, for a module with no `can_tx`/`can_rx` on a bus declared
    /// `normal` with 11-bit identifiers, the request identifier from its
    /// physical address and the response eight above it (ADR-0039,
    /// decision 6). The records cite the measured convention as research
    /// evidence and stay `Unverified`; the exporter asks for this.
    pub fn with_derived_eleven_bit_identifiers(mut self) -> Self {
        self.derive_eleven_bit = true;
        self
    }

    /// Give the adapter the byte descriptions of the battery identifiers
    /// (ADR-0030). The platform document names the module and the parameter;
    /// the DID formatting document describes the bytes but names no module,
    /// so its rows reach nothing on their own. Joined here, a battery
    /// parameter becomes readable for the module that serves it. Without the
    /// index the identifiers are still recorded, under the platform's own
    /// name, and their values are shown as the bytes they are.
    pub fn with_battery_formatting(
        mut self,
        formatting: std::sync::Arc<BatteryFormatting>,
    ) -> Self {
        self.battery_formatting = Some(formatting);
        self
    }

    /// Give the adapter what the modules' own indexes say of the bytes of
    /// their identifiers (ADR-0030, amended 2026-12-15). A battery parameter
    /// the DID formatting document does not describe takes its bytes from
    /// the index of the same module of the same car, under the platform's
    /// own name for it.
    pub fn with_module_layouts(mut self, layouts: std::sync::Arc<ModuleLayouts>) -> Self {
        self.module_layouts = Some(layouts);
        self
    }
}

/// How SDD's DID formatting document describes the bytes of one parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatteryFormattingRow {
    pub parameter: String,
    pub encoding: Option<String>,
    pub unit: Option<String>,
    /// The name in SDD's other languages, by SDD's code (`rus`), from the
    /// same document in that language (ADR-0034, amended 2026-10-03).
    pub name_texts: BTreeMap<String, String>,
}

/// The byte descriptions of the battery identifiers, by identifier
/// (ADR-0030). Built by the exporter from the DID formatting document and
/// handed to the platform adapter.
#[derive(Clone, Debug, Default)]
pub struct BatteryFormatting {
    rows: BTreeMap<u16, Vec<BatteryFormattingRow>>,
}

impl BatteryFormatting {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record one description. A parameter the battery rule does not
    /// recognise is not a battery parameter and is not kept. What comes back
    /// is the row's index under its identifier — the same index again for a
    /// name already kept — so that a name in another language can find the
    /// row by structure.
    pub fn insert(
        &mut self,
        identifier: u16,
        parameter: &str,
        encoding: Option<&str>,
        unit: Option<&str>,
    ) -> Option<usize> {
        knowledge::battery_role(identifier, parameter)?;
        let rows = self.rows.entry(identifier).or_default();
        if let Some(index) = rows.iter().position(|row| row.parameter == parameter) {
            return Some(index);
        }
        rows.push(BatteryFormattingRow {
            parameter: parameter.to_string(),
            encoding: encoding.map(str::to_string),
            unit: unit.map(str::to_string),
            name_texts: BTreeMap::new(),
        });
        Some(rows.len() - 1)
    }

    /// The name of one kept row in another of SDD's languages (ADR-0034,
    /// amended 2026-10-03), from the same document in that language. The
    /// row is found by identifier and index — the structure both language
    /// packs share — never by text. A row that is not there, a language
    /// this product knows no pack of, or an empty name takes nothing, and
    /// the answer says whether anything was kept.
    pub fn insert_text(
        &mut self,
        identifier: u16,
        index: usize,
        language: &str,
        name: &str,
    ) -> bool {
        let name = name.trim();
        if crate::dtc::iso_code_for(language).is_none() || name.is_empty() {
            return false;
        }
        match self
            .rows
            .get_mut(&identifier)
            .and_then(|rows| rows.get_mut(index))
        {
            Some(row) => {
                row.name_texts
                    .insert(language.to_string(), name.to_string());
                true
            }
            None => false,
        }
    }

    /// How many kept rows carry a name in this language.
    pub fn named_in(&self, language: &str) -> usize {
        self.rows
            .values()
            .flatten()
            .filter(|row| row.name_texts.contains_key(language))
            .count()
    }

    pub fn rows_for(&self, identifier: u16) -> &[BatteryFormattingRow] {
        self.rows
            .get(&identifier)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub fn identifiers(&self) -> usize {
        self.rows.len()
    }
}

/// Evidence the derived normal-fixed identifiers cite, from the built-in
/// manifests `fixtures/knowledge/documented/iso15765_normal_fixed_addressing.json`
/// and `fixtures/knowledge/documented/normal_fixed_tester_address.json`. Its
/// identifier is as it was first written: issued libraries cite it.
pub const ISO15765_NORMAL_FIXED_LAYOUT_EVIDENCE: &str = "evidence-iso15765-2-normal-fixed-layout";
pub const NORMAL_FIXED_TESTER_ADDRESS_EVIDENCE: &str =
    "evidence-normal-fixed-tester-address-hypothesis";
/// The tester's source address: ISO 15765-4's external test equipment
/// address, and the one SDD sends on these buses (ADR-0017, amendment of
/// 2026-12-19).
pub const NORMAL_FIXED_TESTER_ADDRESS: u32 = 0xF1;
const NORMAL_FIXED_MODE: &str = "normal_fixed";
/// Evidence the derived 11-bit identifiers cite (ADR-0039, decision 6): the
/// measured convention that a module answers eight identifiers above the
/// one it is asked at, kept in
/// `fixtures/knowledge/documented/mongoose_jlr_network_addressed_routes.json`.
pub const ELEVEN_BIT_RESPONSE_OFFSET_EVIDENCE: &str =
    "evidence-eleven-bit-response-offset-convention";
/// The response identifier's distance above the request's on JLR's 11-bit
/// buses: 1,528 of 1,528 declared pairs in the 45 platform documents.
pub const ELEVEN_BIT_RESPONSE_OFFSET: u32 = 8;
const NORMAL_MODE: &str = "normal";

/// One declared bus, as the platform states it.
#[derive(Clone, Debug)]
struct Network {
    id: String,
    bitrate_bps: Option<u32>,
    can_id_format: Option<CanIdFormat>,
    addressing_mode: Option<String>,
    /// Application protocol the bus declares, such as `ISO14229`.
    diagnostic_protocol: Option<String>,
    /// The physical-addressing identifier prefix a `normal_fixed` bus
    /// declares (`0x18DA`), verbatim as a number.
    physical_prefix: Option<u32>,
    /// A serial K-line bus (`<iso>`), as the platform states it (ADR-0029).
    iso: Option<IsoBus>,
    /// The gateway in front of a sub-network (ADR-0039), where the platform
    /// declares one.
    gateway: Option<Gateway>,
}

/// The gateway in front of a sub-network, as the platform document states
/// it (ADR-0039): the module that fronts it and SDD's way through it,
/// verbatim. Knowledge about why a module is or is not reached, never an
/// instruction to reach it.
#[derive(Clone, Debug)]
struct Gateway {
    main_net: Option<String>,
    sub_net: Option<String>,
    module: String,
    access_method: String,
    /// The numbers of an `enhanced` 29-bit layout, verbatim; how they
    /// compose an identifier is not in the data and is not derived.
    enhanced: Option<EnhancedLayout>,
}

#[derive(Clone, Debug)]
struct EnhancedLayout {
    prefix: Option<String>,
    main_net_mask: Option<String>,
    sub_net_mask: Option<String>,
    main_net_address: Option<String>,
    sub_net_address: Option<String>,
}

impl Gateway {
    /// The claim's text: `main_net=…;sub_net=…;gateway=…;access=…`, and the
    /// layout's numbers after them where the bus is `enhanced`.
    fn fields_text(&self) -> String {
        let mut fields: Vec<(&str, &str)> = Vec::new();
        if let Some(main_net) = &self.main_net {
            fields.push(("main_net", main_net));
        }
        if let Some(sub_net) = &self.sub_net {
            fields.push(("sub_net", sub_net));
        }
        fields.push(("gateway", &self.module));
        fields.push(("access", &self.access_method));
        if let Some(layout) = &self.enhanced {
            for (name, value) in [
                ("prefix", &layout.prefix),
                ("main_net_mask", &layout.main_net_mask),
                ("sub_net_mask", &layout.sub_net_mask),
                ("main_net_address", &layout.main_net_address),
                ("sub_net_address", &layout.sub_net_address),
            ] {
                if let Some(value) = value {
                    fields.push((name, value));
                }
            }
        }
        fields
            .iter()
            .map(|(name, value)| format!("{name}={}", escape_field(value)))
            .collect::<Vec<_>>()
            .join(";")
    }
}

/// The separators of the claim's text, escaped inside a value (ADR-0028).
fn escape_field(text: &str) -> String {
    text.replace('%', "%25")
        .replace(';', "%3B")
        .replace('|', "%7C")
        .replace('=', "%3D")
}

/// The physical layer of a K-line bus: the baud rate, the byte framing, the
/// wake-up SDD names, and the J1962 pin the document connects it to — when
/// it states one; the L322's `DS2` bus states none.
#[derive(Clone, Debug, PartialEq, Eq)]
struct IsoBus {
    baud: u32,
    data_bits: Option<String>,
    parity: Option<String>,
    stop_bits: Option<String>,
    wakeup: Option<String>,
    pin: Option<u8>,
}

impl IsoBus {
    /// `data_bits=8;parity=even;stop_bits=1`, as SDD states it.
    fn settings(&self) -> String {
        let mut parts = Vec::new();
        if let Some(bits) = &self.data_bits {
            parts.push(format!("data_bits={bits}"));
        }
        if let Some(parity) = &self.parity {
            parts.push(format!("parity={parity}"));
        }
        if let Some(stop) = &self.stop_bits {
            parts.push(format!("stop_bits={stop}"));
        }
        parts.join(";")
    }
}

/// Addressing mode of a module on a K-line bus: the one-byte node address
/// SDD states, in both identifier fields, never a CAN identifier (ADR-0029).
/// The word is the knowledge model's, because the resolver reads it too.
pub use knowledge::ISO9141_NODE_ADDRESSING_MODE;
/// Claim keys on a K-line bus's own name: its byte framing and its wake-up.
pub const ISO_SETTINGS_CLAIM: &str = "sdd_iso_settings";
pub const ISO_WAKEUP_CLAIM: &str = "sdd_iso_wakeup";
/// The K-line protocols this product speaks (ADR-0029), by SDD's name.
pub const DS2_DIAGNOSTIC_PROTOCOL: &str = "DS2";
pub const KWP2000_DIAGNOSTIC_PROTOCOL: &str = "KW2000";
pub const DS2_ECU_IDENTIFICATION_CAPABILITY: &str = "ds2.ecu_identification.read_only";
pub const DS2_FAULT_MEMORY_CAPABILITY: &str = "ds2.fault_memory.read_only";
pub const KWP2000_READ_ECU_IDENTIFICATION_CAPABILITY: &str =
    "kwp2000.service1a.read_ecu_identification.read_only";
pub const KWP2000_READ_FAULT_BLOCKS_CAPABILITY: &str =
    "kwp2000.service21.read_fault_blocks.read_only";

/// Diagnostic protocol name SDD declares for buses spoken to with ISO 14229.
pub const UDS_DIAGNOSTIC_PROTOCOL: &str = "ISO14229";
/// Read-only UDS capabilities recorded for every module on such a bus
/// (ADR-0013). The literals are repeated by the UDS bridge, which cannot
/// depend on this crate; its tests assert that the two agree.
pub const UDS_READ_DATA_BY_IDENTIFIER_CAPABILITY: &str =
    "uds.service22.read_data_by_identifier.read_only";
pub const UDS_READ_DTC_INFORMATION_CAPABILITY: &str =
    "uds.service19.read_dtc_information.read_only";

impl IngestionAdapter for PlatformAdapter {
    fn parser_id(&self) -> &'static str {
        PLATFORM_PARSER_ID
    }

    fn parser_version(&self) -> &'static str {
        PLATFORM_PARSER_VERSION
    }

    fn parse(&self, input: &str) -> Result<IngestionBatch, KnowledgeError> {
        let document = roxmltree::Document::parse(input)
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let root = document.root_element();
        if root.tag_name().name() != "platform" {
            return Err(KnowledgeError::Parse(format!(
                "expected a <platform> root, found <{}>",
                root.tag_name().name()
            )));
        }

        let (program, marker) = qualification(root)?;
        let networks = networks(root)?;
        if networks.is_empty() {
            return Err(KnowledgeError::Parse(
                "<platform> declares no networks".into(),
            ));
        }

        let mut evidence = BTreeMap::new();
        let mut records = BTreeMap::new();
        let base = self.applicability(&program, &marker)?;
        let sets = identifier_sets(root)?;

        self.add_connector(root, &program, &base, &mut evidence, &mut records)?;
        for network in networks.values() {
            self.add_network(network, &program, &base, &mut evidence, &mut records)?;
        }
        self.add_modules(
            root,
            &networks,
            &sets,
            &program,
            &base,
            &mut evidence,
            &mut records,
        )?;

        if records.is_empty() {
            return Err(KnowledgeError::Parse(
                "<platform> yielded no usable claims".into(),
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
                    // A record citing evidence outside this batch is a derived
                    // one (ADR-0017) and keeps the state it was given.
                    let cites_only_own = record
                        .evidence_ids
                        .iter()
                        .all(|id| id.0.starts_with(&format!("{}.ev.", self.source.id.0)));
                    if cites_only_own {
                        record.validation_state = state;
                    }
                    record
                })
                .collect(),
        })
    }
}

pub(crate) fn parse_hex(text: &str) -> Option<u32> {
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    u32::from_str_radix(digits, 16).ok()
}

impl PlatformAdapter {
    fn applicability(&self, program: &str, marker: &str) -> Result<Applicability, KnowledgeError> {
        let mut applicability = qualified_applicability();
        applicability.vehicle_program = DimensionConstraint::one_of([program.to_string()])?;
        applicability.other.insert(
            YEAR_BREAKPOINT_DIMENSION.to_string(),
            DimensionConstraint::one_of([marker.to_string()])?,
        );
        if let Some(timeline) = &self.timeline {
            if let Some(range) = timeline.range_for(program, marker)? {
                applicability.model_year = range;
            }
        }
        applicability.validate()?;
        Ok(applicability)
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &self,
        record_id: String,
        locator: String,
        excerpt: String,
        entity: KnowledgeEntity,
        key: ClaimKey,
        value: KnowledgeValue,
        applicability: Applicability,
        evidence: &mut BTreeMap<String, EvidenceRecord>,
        records: &mut BTreeMap<String, KnowledgeRecord>,
    ) -> Result<(), KnowledgeError> {
        entity.validate()?;
        let evidence_id = format!("{}.ev.{record_id}", self.source.id.0);
        evidence.insert(
            evidence_id.clone(),
            EvidenceRecord {
                id: EvidenceId::new(evidence_id.clone())?,
                source_id: self.source.id.clone(),
                evidence_class: None,
                locator: SourceLocator {
                    description: locator,
                    document_page: None,
                    document_section: Some("platform".into()),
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
                key,
                value,
                applicability,
                evidence_ids: vec![EvidenceId::new(evidence_id)?],
                validation_state: ValidationState::Unverified,
            },
        );
        Ok(())
    }

    fn add_network(
        &self,
        network: &Network,
        program: &str,
        base: &Applicability,
        evidence: &mut BTreeMap<String, EvidenceRecord>,
        records: &mut BTreeMap<String, KnowledgeRecord>,
    ) -> Result<(), KnowledgeError> {
        let segment = preferred_segment(&network.id, "net_id")?;
        // The platform states a rate and an identifier width but never the
        // J1962 connector pins, so pins stay empty rather than assumed.
        self.push(
            format!("{}.network.{segment}", self.source.id.0),
            format!("network_architecture/network[@net_id='{}']", network.id),
            format!(
                "{program} {} rate={:?} width={:?}",
                network.id, network.bitrate_bps, network.can_id_format
            ),
            KnowledgeEntity {
                kind: EntityKind::NetworkRoute,
                id: format!("{program}-{segment}"),
            },
            ClaimKey::NetworkRoute,
            KnowledgeValue::NetworkRoute {
                logical_name: network.id.clone(),
                connector: None,
                pins: vec![],
                bitrate_bps: network.bitrate_bps,
            },
            base.clone(),
            evidence,
            records,
        )?;

        // The bus also states its application protocol, which F6 needs and the
        // rest of the corpus never supplies.
        if let Some(protocol) = &network.diagnostic_protocol {
            self.push(
                format!("{}.network.{segment}.protocol", self.source.id.0),
                format!(
                    "network_architecture/network[@net_id='{}']/protocol[@type='diagnostic']",
                    network.id
                ),
                format!("{program} {} diagnostic protocol {protocol}", network.id),
                KnowledgeEntity {
                    kind: EntityKind::NetworkRoute,
                    id: format!("{program}-{segment}"),
                },
                ClaimKey::UsesProtocolFamily,
                KnowledgeValue::ProtocolFamily {
                    name: protocol.clone(),
                },
                base.clone(),
                evidence,
                records,
            )?;
        }

        // A K-line bus (ADR-0029) states what a CAN bus never does: the pin
        // it is connected to, its baud rate, its byte framing and its wake-up.
        // These are recorded on the bus's own name, where the resolver looks
        // for a physical route, so the document's statement reaches the plan;
        // the adapter route that carries the bus is the adapter's own record.
        if let Some(iso) = &network.iso {
            let bus_locator = format!("network_architecture/network[@net_id='{}']/iso", network.id);
            let bus = KnowledgeEntity {
                kind: EntityKind::NetworkRoute,
                id: network.id.clone(),
            };
            self.push(
                format!("{}.iso.{segment}.route", self.source.id.0),
                bus_locator.clone(),
                format!(
                    "{program} {} K-line at {} baud{}",
                    network.id,
                    iso.baud,
                    iso.pin
                        .map(|pin| format!(" on J1962 pin {pin}"))
                        .unwrap_or_else(|| ", pin not stated".to_string())
                ),
                bus.clone(),
                ClaimKey::NetworkRoute,
                KnowledgeValue::NetworkRoute {
                    logical_name: network.id.clone(),
                    connector: iso.pin.map(|_| "J1962".to_string()),
                    pins: iso.pin.into_iter().collect(),
                    bitrate_bps: Some(iso.baud),
                },
                base.clone(),
                evidence,
                records,
            )?;
            let settings = iso.settings();
            if !settings.is_empty() {
                self.push(
                    format!("{}.iso.{segment}.settings", self.source.id.0),
                    format!("{bus_locator}/settings"),
                    format!("{program} {} framing {settings}", network.id),
                    bus.clone(),
                    ClaimKey::Custom {
                        name: ISO_SETTINGS_CLAIM.into(),
                    },
                    KnowledgeValue::Text { value: settings },
                    base.clone(),
                    evidence,
                    records,
                )?;
            }
            if let Some(wakeup) = &iso.wakeup {
                self.push(
                    format!("{}.iso.{segment}.wakeup", self.source.id.0),
                    format!("{bus_locator}/wakeup"),
                    format!("{program} {} wake-up {wakeup}", network.id),
                    bus,
                    ClaimKey::Custom {
                        name: ISO_WAKEUP_CLAIM.into(),
                    },
                    KnowledgeValue::Text {
                        value: wakeup.clone(),
                    },
                    base.clone(),
                    evidence,
                    records,
                )?;
            }
        }
        Ok(())
    }

    /// Record the diagnostic connector and the pins the platform declares.
    ///
    /// Pins are recorded as the document lists them and are **not** assigned to
    /// individual buses. The pin names imply an assignment, but implying is not
    /// stating, and a mis-assigned pin is a wrong physical connection.
    fn add_connector(
        &self,
        root: roxmltree::Node<'_, '_>,
        program: &str,
        base: &Applicability,
        evidence: &mut BTreeMap<String, EvidenceRecord>,
        records: &mut BTreeMap<String, KnowledgeRecord>,
    ) -> Result<(), KnowledgeError> {
        let Some(architecture) = child_element(root, "network_architecture") else {
            return Ok(());
        };
        let Some(connector) = child_element(architecture, "connector") else {
            return Ok(());
        };
        let Some(name) = child_text(connector, "name") else {
            return Ok(());
        };

        let mut pins = Vec::new();
        let mut described = Vec::new();
        for pin in connector
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "pin")
        {
            let (Some(pin_name), Some(number)) =
                (child_text(pin, "name"), child_text(pin, "number"))
            else {
                continue;
            };
            let number = number.parse::<u8>().map_err(|_| {
                KnowledgeError::Parse(format!(
                    "connector pin '{pin_name}' has a non-numeric number"
                ))
            })?;
            // The knowledge model only represents connector pins 1 to 16.
            if !(1..=16).contains(&number) {
                return Err(KnowledgeError::Parse(format!(
                    "connector pin '{pin_name}' is outside the 1-16 range"
                )));
            }
            pins.push(number);
            described.push(format!("{pin_name}={number}"));
        }
        if pins.is_empty() {
            return Ok(());
        }
        pins.sort_unstable();
        pins.dedup();

        self.push(
            format!("{}.connector", self.source.id.0),
            "network_architecture/connector".into(),
            format!("{program} {name}: {}", described.join(" ")),
            KnowledgeEntity {
                kind: EntityKind::NetworkRoute,
                id: format!("{program}-connector"),
            },
            ClaimKey::NetworkRoute,
            KnowledgeValue::NetworkRoute {
                logical_name: name.to_string(),
                connector: Some(name.to_string()),
                pins,
                bitrate_bps: None,
            },
            base.clone(),
            evidence,
            records,
        )
    }

    /// ADR-0017: a physically addressed module on a `normal_fixed` 29-bit bus
    /// gets the identifiers ISO 15765-2 composes from the bus's prefix, the
    /// module's address and the tester's address. The record cites the
    /// module's own physical-address evidence, the standard, and the tester
    /// address SDD sends, and stays `Unverified` until a module answers.
    /// Nothing is derived when the bus is not `normal_fixed`, is not 29-bit,
    /// declares no prefix, or the address is not one byte.
    #[allow(clippy::too_many_arguments)]
    fn derive_normal_fixed_addressing(
        &self,
        segment: &str,
        suffix: &str,
        acronym: &str,
        program: &str,
        physical: &str,
        network: &Network,
        entity: &KnowledgeEntity,
        base: &Applicability,
        evidence: &mut BTreeMap<String, EvidenceRecord>,
        records: &mut BTreeMap<String, KnowledgeRecord>,
    ) -> Result<(), KnowledgeError> {
        if network.addressing_mode.as_deref() != Some(NORMAL_FIXED_MODE)
            || network.can_id_format != Some(CanIdFormat::Extended29Bit)
        {
            return Ok(());
        }
        let Some(prefix) = network.physical_prefix else {
            return Ok(());
        };
        let Some(address) = parse_hex(physical).filter(|value| *value <= 0xFF) else {
            return Ok(());
        };
        let request = (prefix << 16) | (address << 8) | NORMAL_FIXED_TESTER_ADDRESS;
        let response = (prefix << 16) | (NORMAL_FIXED_TESTER_ADDRESS << 8) | address;

        let record_id = format!("{}.module.{segment}.addressing{suffix}", self.source.id.0);
        let own_evidence_id = format!(
            "{}.ev.{}.module.{segment}.physical_address{suffix}",
            self.source.id.0, self.source.id.0
        );
        if !evidence.contains_key(&own_evidence_id) {
            return Err(KnowledgeError::Parse(format!(
                "derived addressing for {acronym} has no physical-address evidence to cite"
            )));
        }
        records.insert(
            record_id.clone(),
            KnowledgeRecord {
                id: record_id,
                entity: entity.clone(),
                key: ClaimKey::DiagnosticAddressing,
                value: KnowledgeValue::DiagnosticAddressing {
                    request_id: Some(request),
                    response_id: Some(response),
                    functional_request_id: None,
                    can_id_format: Some(CanIdFormat::Extended29Bit),
                    addressing_mode: Some(NORMAL_FIXED_MODE.to_string()),
                },
                applicability: base.clone(),
                evidence_ids: {
                    // The model wants evidence identifiers sorted and unique.
                    let mut ids = vec![
                        EvidenceId::new(own_evidence_id)?,
                        EvidenceId::new(ISO15765_NORMAL_FIXED_LAYOUT_EVIDENCE)?,
                        EvidenceId::new(NORMAL_FIXED_TESTER_ADDRESS_EVIDENCE)?,
                    ];
                    ids.sort();
                    ids
                },
                // Research evidence is among the sources: the store admits
                // nothing stronger, and nothing stronger is claimed.
                validation_state: ValidationState::Unverified,
            },
        );
        let _ = program;
        Ok(())
    }

    /// ADR-0039, decision 6: the MY10 documents of the L319, L320 and L322
    /// give a MOST module a physical address in the 11-bit identifier range
    /// and no `can_tx`/`can_rx`. Every one of the 1,528 declared pairs in the
    /// corpus answers eight above its request, so the address is read as the
    /// request and the response derived - a hypothesis, cited as such, that
    /// the first answered read confirms per vehicle. A one-byte address on
    /// such a bus is a node address, not an identifier, and is left alone.
    #[allow(clippy::too_many_arguments)]
    fn derive_eleven_bit_addressing(
        &self,
        segment: &str,
        suffix: &str,
        acronym: &str,
        physical: &str,
        network: &Network,
        entity: &KnowledgeEntity,
        base: &Applicability,
        evidence: &mut BTreeMap<String, EvidenceRecord>,
        records: &mut BTreeMap<String, KnowledgeRecord>,
    ) -> Result<(), KnowledgeError> {
        if network.addressing_mode.as_deref() != Some(NORMAL_MODE)
            || network.can_id_format != Some(CanIdFormat::Standard11Bit)
            || network.iso.is_some()
        {
            return Ok(());
        }
        let Some(request) = parse_hex(physical)
            .filter(|value| *value > 0xFF && *value + ELEVEN_BIT_RESPONSE_OFFSET <= 0x7FF)
        else {
            return Ok(());
        };
        let response = request + ELEVEN_BIT_RESPONSE_OFFSET;
        let record_id = format!("{}.module.{segment}.addressing{suffix}", self.source.id.0);
        let own_evidence_id = format!(
            "{}.ev.{}.module.{segment}.physical_address{suffix}",
            self.source.id.0, self.source.id.0
        );
        if !evidence.contains_key(&own_evidence_id) {
            return Err(KnowledgeError::Parse(format!(
                "derived addressing for {acronym} has no physical-address evidence to cite"
            )));
        }
        records.insert(
            record_id.clone(),
            KnowledgeRecord {
                id: record_id,
                entity: entity.clone(),
                key: ClaimKey::DiagnosticAddressing,
                value: KnowledgeValue::DiagnosticAddressing {
                    request_id: Some(request),
                    response_id: Some(response),
                    functional_request_id: None,
                    can_id_format: Some(CanIdFormat::Standard11Bit),
                    addressing_mode: Some(NORMAL_MODE.to_string()),
                },
                applicability: base.clone(),
                evidence_ids: {
                    let mut ids = vec![
                        EvidenceId::new(own_evidence_id)?,
                        EvidenceId::new(ELEVEN_BIT_RESPONSE_OFFSET_EVIDENCE)?,
                    ];
                    ids.sort();
                    ids
                },
                // Research evidence is among the sources: nothing stronger is
                // claimed until the module answers.
                validation_state: ValidationState::Unverified,
            },
        );
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn add_modules(
        &self,
        root: roxmltree::Node<'_, '_>,
        networks: &BTreeMap<String, Network>,
        sets: &BTreeMap<String, Vec<DeclaredIdentifier>>,
        program: &str,
        base: &Applicability,
        evidence: &mut BTreeMap<String, EvidenceRecord>,
        records: &mut BTreeMap<String, KnowledgeRecord>,
    ) -> Result<(), KnowledgeError> {
        let Some(fitment) = child_element(root, "module_fitment") else {
            return Ok(());
        };
        for module in fitment
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "module")
        {
            let Some(code_name) = child_element(module, "module_code_name") else {
                continue;
            };
            let acronym = require_attribute(code_name, "acronym")?;
            let segment = preferred_segment(acronym, "module acronym")?;
            // One acronym can appear several times under different tests, each
            // with its own address; the suffix keeps the rows apart and the
            // narrowed applicability says which car each row is for.
            let quals = module_quals(module);
            let suffix = qual_suffix(&quals);
            let qualifier_note = if quals.is_empty() {
                "none".to_string()
            } else {
                qual_text(&quals)
            };
            let base = &qualified_by_module(base, &quals)?;
            let network_id = child_text(module, "network").unwrap_or_default();
            let network = networks.get(network_id);

            // Only the diagnostic session is ingested; see the type comment.
            let request = address(module, "can_tx", "diag")?;
            let response = address(module, "can_rx", "diag")?;
            let physical = address_text(module, "phys", "diag");
            if request.is_none() && response.is_none() && physical.is_none() {
                continue;
            }

            let entity = KnowledgeEntity {
                kind: EntityKind::EcuFamily,
                id: segment.clone(),
            };
            let fitment_note = child_text(module, "fitment").unwrap_or("unstated");

            if request.is_some() || response.is_some() {
                self.push(
                format!("{}.module.{segment}.addressing{suffix}", self.source.id.0),
                format!("module_fitment/module[module_code_name/@acronym='{acronym}']"),
                format!(
                    "{program} {acronym} tx={request:?} rx={response:?} net={network_id} fitment={fitment_note} qualifier={qualifier_note}"
                ),
                entity.clone(),
                ClaimKey::DiagnosticAddressing,
                KnowledgeValue::DiagnosticAddressing {
                    request_id: request,
                    response_id: response,
                    functional_request_id: None,
                    can_id_format: network.and_then(|network| network.can_id_format),
                    addressing_mode: network.and_then(|network| network.addressing_mode.clone()),
                },
                base.clone(),
                evidence,
                records,
            )?;
            }
            // On a K-line bus the one-byte node address is the address the
            // protocol speaks to (ADR-0029): recorded as the module's
            // addressing, in both fields, under a mode no CAN path accepts.
            if let (Some(physical), Some(network)) = (physical.as_deref(), network) {
                if network.iso.is_some() && request.is_none() && response.is_none() {
                    if let Some(node) = parse_hex(physical.trim()).filter(|node| *node <= 0xFF) {
                        self.push(
                            format!("{}.module.{segment}.node_address{suffix}", self.source.id.0),
                            format!(
                                "module_fitment/module[module_code_name/@acronym='{acronym}']/address[@type='phys'][@session='diag']; network_architecture/network[@net_id='{network_id}']/iso"
                            ),
                            format!(
                                "{program} {acronym} K-line node address {physical} on {network_id} fitment={fitment_note} qualifier={qualifier_note}"
                            ),
                            entity.clone(),
                            ClaimKey::DiagnosticAddressing,
                            KnowledgeValue::DiagnosticAddressing {
                                request_id: Some(node),
                                response_id: Some(node),
                                functional_request_id: None,
                                can_id_format: None,
                                addressing_mode: Some(ISO9141_NODE_ADDRESSING_MODE.to_string()),
                            },
                            base.clone(),
                            evidence,
                            records,
                        )?;
                    }
                }
            }
            if let Some(physical) = physical.as_deref() {
                self.push(
                    format!("{}.module.{segment}.physical_address{suffix}", self.source.id.0),
                    format!(
                        "module_fitment/module[module_code_name/@acronym='{acronym}']/address[@type='phys'][@session='diag']"
                    ),
                    format!(
                        "{program} {acronym} physical address {physical} on {network_id}; CAN identifiers follow the bus addressing scheme and are not derived"
                    ),
                    entity.clone(),
                    ClaimKey::Custom {
                        name: PHYSICAL_ADDRESS_CLAIM.to_string(),
                    },
                    KnowledgeValue::Text {
                        value: physical.to_string(),
                    },
                    base.clone(),
                    evidence,
                    records,
                )?;
            }
            if self.derive_normal_fixed && request.is_none() && response.is_none() {
                if let (Some(physical), Some(network)) = (physical.as_deref(), network) {
                    self.derive_normal_fixed_addressing(
                        &segment, &suffix, acronym, program, physical, network, &entity, base,
                        evidence, records,
                    )?;
                }
            }
            if self.derive_eleven_bit && request.is_none() && response.is_none() {
                if let (Some(physical), Some(network)) = (physical.as_deref(), network) {
                    self.derive_eleven_bit_addressing(
                        &segment, &suffix, acronym, physical, network, &entity, base, evidence,
                        records,
                    )?;
                }
            }

            if !network_id.is_empty() {
                self.push(
                    format!("{}.module.{segment}.network{suffix}", self.source.id.0),
                    format!("module_fitment/module[module_code_name/@acronym='{acronym}']/network"),
                    format!("{program} {acronym} on {network_id}"),
                    entity.clone(),
                    ClaimKey::Custom {
                        name: NETWORK_CLAIM.to_string(),
                    },
                    KnowledgeValue::Text {
                        value: network_id.to_string(),
                    },
                    base.clone(),
                    evidence,
                    records,
                )?;
            }
            if let Some(fitment) = child_text(module, "fitment")
                .map(str::trim)
                .filter(|text| !text.is_empty())
            {
                self.push(
                    format!("{}.module.{segment}.fitment{suffix}", self.source.id.0),
                    format!("module_fitment/module[module_code_name/@acronym='{acronym}']/fitment"),
                    format!("{program} {acronym} fitment {fitment}"),
                    entity.clone(),
                    ClaimKey::Custom {
                        name: FITMENT_CLAIM.to_string(),
                    },
                    KnowledgeValue::Text {
                        value: fitment.to_string(),
                    },
                    base.clone(),
                    evidence,
                    records,
                )?;
            }
            if let Some(condition) = child_element(module, "CCF_qualifier") {
                let when = crate::presence::encode_condition(&[(
                    require_attribute(condition, "type")?.trim().to_string(),
                    require_attribute(condition, "value")?.trim().to_string(),
                )]);
                self.push(
                    format!(
                        "{}.module.{segment}.fitment_condition{suffix}",
                        self.source.id.0
                    ),
                    format!("module_fitment/module[module_code_name/@acronym='{acronym}']/CCF_qualifier"),
                    format!("{program} {acronym} fitted when {when}"),
                    entity.clone(),
                    ClaimKey::Custom {
                        name: FITMENT_CONDITION_CLAIM.to_string(),
                    },
                    KnowledgeValue::Text {
                        value: format!("when={when}"),
                    },
                    base.clone(),
                    evidence,
                    records,
                )?;
            }
            if let Some(code) = code_name
                .text()
                .map(str::trim)
                .filter(|text| !text.is_empty())
            {
                self.push(
                    format!("{}.module.{segment}.code{suffix}", self.source.id.0),
                    format!("module_fitment/module[module_code_name/@acronym='{acronym}']/module_code_name"),
                    format!("{program} {acronym} is SDD's module {code}"),
                    entity.clone(),
                    ClaimKey::Custom {
                        name: MODULE_CODE_CLAIM.to_string(),
                    },
                    KnowledgeValue::Text {
                        value: code.to_string(),
                    },
                    base.clone(),
                    evidence,
                    records,
                )?;
            }
            // The module SDD connects this one through before reading it, and
            // the method it runs there: recorded, never run (ADR-0044's VIM).
            if let Some(method) = module.children().find(|node| {
                node.is_element()
                    && node.tag_name().name() == "method"
                    && node.attribute("type") == Some("connect")
            }) {
                if let (Some(power), Some(name)) = (
                    method
                        .attribute("pwr_module")
                        .map(str::trim)
                        .filter(|v| !v.is_empty()),
                    method.text().map(str::trim).filter(|v| !v.is_empty()),
                ) {
                    self.push(
                        format!("{}.module.{segment}.connect{suffix}", self.source.id.0),
                        format!("module_fitment/module[module_code_name/@acronym='{acronym}']/method[@type='connect']"),
                        format!("{program} {acronym} connected through {power} by {name} before SDD reads it"),
                        entity.clone(),
                        ClaimKey::Custom {
                            name: CONNECT_METHOD_CLAIM.to_string(),
                        },
                        KnowledgeValue::Text {
                            value: format!("module={power};method={name}"),
                        },
                        base.clone(),
                        evidence,
                        records,
                    )?;
                }
            }
            // The gateway in front of the module's sub-network (ADR-0039):
            // recorded per module, as the bus facts are below, so the survey
            // reads it where it reads the module.
            if let Some(gateway) = network.and_then(|network| network.gateway.as_ref()) {
                self.push(
                    format!("{}.module.{segment}.gateway{suffix}", self.source.id.0),
                    format!("network_architecture/network[@net_id='{network_id}']/gateway"),
                    format!(
                        "{program} {acronym} on {network_id} behind {} by {}",
                        gateway.module, gateway.access_method
                    ),
                    entity.clone(),
                    ClaimKey::Custom {
                        name: GATEWAY_CLAIM.to_string(),
                    },
                    KnowledgeValue::Text {
                        value: gateway.fields_text(),
                    },
                    base.clone(),
                    evidence,
                    records,
                )?;
            }
            if let Some(network) = network {
                self.add_module_bus_facts(
                    network, &entity, acronym, &suffix, program, base, evidence, records,
                )?;
            }
            self.add_identification(
                module, sets, acronym, &segment, &suffix, program, base, evidence, records,
            )?;
            self.add_battery(
                module, sets, acronym, &segment, &suffix, program, base, evidence, records,
            )?;
        }
        Ok(())
    }

    /// The module's identification identifiers (ADR-0027): the members of
    /// its `SWDL` and `PDI` sets and the `0xF100`–`0xF1FF` members of its own
    /// `NET` set, each recorded in the DID catalogue's own shape so that the
    /// resolver's readable list and the transaction gate admit them as they
    /// admit a catalogue parameter. A set the document references but never
    /// defines states nothing and yields nothing; a member read with any
    /// service but `0x22` is not a read this product makes and is left out.
    #[allow(clippy::too_many_arguments)]
    fn add_identification(
        &self,
        module: roxmltree::Node<'_, '_>,
        sets: &BTreeMap<String, Vec<DeclaredIdentifier>>,
        acronym: &str,
        segment: &str,
        suffix: &str,
        program: &str,
        base: &Applicability,
        evidence: &mut BTreeMap<String, EvidenceRecord>,
        records: &mut BTreeMap<String, KnowledgeRecord>,
    ) -> Result<(), KnowledgeError> {
        for reference in module.children().filter(|node| {
            node.is_element()
                && node.tag_name().name() == "data_identifier_set"
                && node
                    .attribute("type")
                    .is_some_and(|kind| IDENTIFICATION_SET_TYPES.contains(&kind))
        }) {
            let kind = reference.attribute("type").unwrap_or_default();
            // The set's name is the element's own text; a qualifier may
            // follow it as a child element.
            let Some(set_name) = reference
                .text()
                .map(str::trim)
                .filter(|name| !name.is_empty())
            else {
                continue;
            };
            let Some(members) = sets.get(set_name) else {
                continue;
            };
            let set_quals = module_quals(reference);
            let set_suffix = qual_suffix(&set_quals);
            let mut applicability = qualified_by_module(base, &set_quals)?;
            applicability.ecu_family = DimensionConstraint::one_of([acronym.to_string()])?;
            applicability.validate()?;
            let qualifier_note = if set_quals.is_empty() {
                String::new()
            } else {
                format!(" set qualifier={}", qual_text(&set_quals))
            };

            for member in members {
                if member.service.as_deref() != Some(READ_DATA_BY_IDENTIFIER_SERVICE) {
                    continue;
                }
                if kind == "NET" && !IDENTIFICATION_RANGE.contains(&member.identifier) {
                    continue;
                }
                let identifier = format!("0x{:04X}", member.identifier);
                let record_id = format!(
                    "{}.module.{segment}.identification.{}{suffix}{set_suffix}",
                    self.source.id.0,
                    identifier.to_ascii_lowercase()
                );
                // The same identifier reached through two of the module's
                // sets is one identifier; the first set to name it speaks.
                if records.contains_key(&record_id) {
                    continue;
                }
                self.push(
                    record_id,
                    format!(
                        "module_fitment/module[module_code_name/@acronym='{acronym}']/data_identifier_set[@type='{kind}']; data_identifier_set[@id='{set_name}']/did[@id='{identifier}']"
                    ),
                    format!(
                        "{program} {acronym} {kind} {set_name}: {identifier} {} service 0x22{qualifier_note}",
                        member.name
                    ),
                    KnowledgeEntity {
                        kind: EntityKind::IdentifierParameter,
                        id: format!("DID-{identifier}"),
                    },
                    ClaimKey::ParameterDefinition {
                        parameter: member.name.clone(),
                    },
                    KnowledgeValue::IdentifierDefinition {
                        identifier,
                        encoding: Some(IDENTIFICATION_ENCODING.to_string()),
                        unit: None,
                    },
                    applicability.clone(),
                    evidence,
                    records,
                )?;
            }
        }
        Ok(())
    }

    /// The module's battery parameters (ADR-0030): the members of any set it
    /// declares whose identifier the battery rule names, recorded in the DID
    /// catalogue's own shape so that the resolver's readable list and the
    /// transaction gate admit them as they admit a catalogue parameter.
    ///
    /// The bytes come from SDD's DID formatting document where the exporter
    /// has given the adapter its descriptions — that document names no
    /// module, so on its own it reaches nothing — and where it has none the
    /// platform's own name stands alone and the value is shown as bytes. A
    /// name the exporter has joined from the same document in another
    /// language is recorded beside the English one, the way the catalogue's
    /// own twins are (ADR-0034, amended 2026-10-03).
    #[allow(clippy::too_many_arguments)]
    fn add_battery(
        &self,
        module: roxmltree::Node<'_, '_>,
        sets: &BTreeMap<String, Vec<DeclaredIdentifier>>,
        acronym: &str,
        segment: &str,
        suffix: &str,
        program: &str,
        base: &Applicability,
        evidence: &mut BTreeMap<String, EvidenceRecord>,
        records: &mut BTreeMap<String, KnowledgeRecord>,
    ) -> Result<(), KnowledgeError> {
        let marker = match base.other.get(YEAR_BREAKPOINT_DIMENSION) {
            Some(DimensionConstraint::OneOf { values }) if values.len() == 1 => {
                Some(values[0].as_str())
            }
            _ => None,
        };
        for reference in module
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "data_identifier_set")
        {
            let kind = reference.attribute("type").unwrap_or_default();
            let Some(set_name) = reference
                .text()
                .map(str::trim)
                .filter(|name| !name.is_empty())
            else {
                continue;
            };
            let Some(members) = sets.get(set_name) else {
                continue;
            };
            let set_quals = module_quals(reference);
            let set_suffix = qual_suffix(&set_quals);
            let mut applicability = qualified_by_module(base, &set_quals)?;
            applicability.ecu_family = DimensionConstraint::one_of([acronym.to_string()])?;
            applicability.validate()?;
            let qualifier_note = if set_quals.is_empty() {
                String::new()
            } else {
                format!(" set qualifier={}", qual_text(&set_quals))
            };

            for member in members {
                if member.service.as_deref() != Some(READ_DATA_BY_IDENTIFIER_SERVICE) {
                    continue;
                }
                let Some(role) = knowledge::battery_role(member.identifier, &member.name) else {
                    continue;
                };
                let identifier = format!("0x{:04X}", member.identifier);
                let described: Vec<BatteryFormattingRow> = self
                    .battery_formatting
                    .as_ref()
                    .map(|formatting| formatting.rows_for(member.identifier).to_vec())
                    .unwrap_or_default();
                let rows: Vec<BatteryFormattingRow> = if described.is_empty() {
                    vec![BatteryFormattingRow {
                        parameter: member.name.clone(),
                        encoding: None,
                        unit: None,
                        name_texts: BTreeMap::new(),
                    }]
                } else {
                    described
                };
                // The one row nothing describes takes the bytes the module's
                // own index gives; a described one keeps its description.
                let indexed = match (&self.module_layouts, marker, rows.as_slice()) {
                    (Some(layouts), Some(marker), [row]) if row.encoding.is_none() => {
                        layouts.get(program, marker, acronym, member.identifier)
                    }
                    _ => None,
                };
                for (index, mut row) in rows.into_iter().enumerate() {
                    if let Some(layout) = indexed {
                        row.encoding = Some(layout.encoding.clone());
                        row.unit = layout.unit.clone();
                    }
                    let record_id = format!(
                        "{}.module.{segment}.battery.{}.{index}{suffix}{set_suffix}",
                        self.source.id.0,
                        identifier.to_ascii_lowercase()
                    );
                    // The same identifier reached through two of the module's
                    // sets is one parameter; the first set to name it speaks.
                    if records.contains_key(&record_id) {
                        continue;
                    }
                    let bytes_note = if indexed.is_some() {
                        "; bytes as the module's own index describes them"
                    } else if row.encoding.is_some() {
                        "; bytes as the DID formatting document describes them"
                    } else {
                        "; bytes not described by the loaded data"
                    };
                    let locator = format!(
                        "module_fitment/module[module_code_name/@acronym='{acronym}']/data_identifier_set[@type='{kind}']; data_identifier_set[@id='{set_name}']/did[@id='{identifier}']"
                    );
                    self.push(
                        record_id.clone(),
                        locator.clone(),
                        format!(
                            "{program} {acronym} battery {} {identifier} {} service 0x22{bytes_note}{qualifier_note}",
                            role.as_str().to_ascii_lowercase(),
                            row.parameter
                        ),
                        KnowledgeEntity {
                            kind: EntityKind::IdentifierParameter,
                            id: format!("DID-{identifier}"),
                        },
                        ClaimKey::ParameterDefinition {
                            parameter: row.parameter.clone(),
                        },
                        KnowledgeValue::IdentifierDefinition {
                            identifier: identifier.clone(),
                            encoding: row.encoding.clone(),
                            unit: row.unit.clone(),
                        },
                        applicability.clone(),
                        evidence,
                        records,
                    )?;
                    // The same name in SDD's other languages (ADR-0034,
                    // amended 2026-10-03), as the DID formatting document in
                    // that language gives it: one record per language under
                    // the English record's id with the language appended,
                    // keyed as the catalogue's own twins are, on the same
                    // module, so the resolver joins it by the id it already
                    // joins the catalogue's twins by.
                    for (language, name) in &row.name_texts {
                        self.push(
                            format!("{record_id}.{language}"),
                            locator.clone(),
                            format!(
                                "{program} {acronym} battery {} {identifier} {} named in {language} as the DID formatting document in that language names it: {name}{qualifier_note}",
                                role.as_str().to_ascii_lowercase(),
                                row.parameter
                            ),
                            KnowledgeEntity {
                                kind: EntityKind::IdentifierParameter,
                                id: format!("DID-{identifier}"),
                            },
                            ClaimKey::IdentifierDefinition {
                                namespace: format!("{PARAMETER_TEXT_NAMESPACE}.{language}"),
                            },
                            KnowledgeValue::IdentifierDefinition {
                                identifier: identifier.clone(),
                                encoding: Some(format!("name={}", escape_field(name))),
                                unit: None,
                            },
                            applicability.clone(),
                            evidence,
                            records,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Bus facts SDD states once per network, recorded on the module that sits
    /// on it (ADR-0013). Width and addressing mode were already copied this
    /// way; the bus name, its diagnostic protocol and the read-only UDS
    /// capabilities that protocol carries now follow. The bus's own rate stays
    /// on the network record: a plan carries the route's rate (ADR-0015). Both facts come from
    /// this one document, so each evidence locator cites both elements.
    #[allow(clippy::too_many_arguments)]
    fn add_module_bus_facts(
        &self,
        network: &Network,
        entity: &KnowledgeEntity,
        acronym: &str,
        variant: &str,
        program: &str,
        base: &Applicability,
        evidence: &mut BTreeMap<String, EvidenceRecord>,
        records: &mut BTreeMap<String, KnowledgeRecord>,
    ) -> Result<(), KnowledgeError> {
        let segment = &entity.id;
        let module_locator =
            format!("module_fitment/module[module_code_name/@acronym='{acronym}']/network");
        let network_locator = format!("network_architecture/network[@net_id='{}']", network.id);

        self.push(
            format!("{}.module.{segment}.bus{variant}", self.source.id.0),
            format!("{module_locator}; {network_locator}"),
            format!("{program} {acronym} on {}", network.id),
            entity.clone(),
            ClaimKey::NetworkRoute,
            KnowledgeValue::NetworkRoute {
                logical_name: network.id.clone(),
                connector: None,
                pins: vec![],
                bitrate_bps: None,
            },
            base.clone(),
            evidence,
            records,
        )?;

        let Some(protocol) = &network.diagnostic_protocol else {
            return Ok(());
        };
        self.push(
            format!("{}.module.{segment}.protocol{variant}", self.source.id.0),
            format!("{module_locator}; {network_locator}/protocol[@type='diagnostic']"),
            format!(
                "{program} {acronym} on {} diagnostic protocol {protocol}",
                network.id
            ),
            entity.clone(),
            ClaimKey::UsesProtocolFamily,
            KnowledgeValue::ProtocolFamily {
                name: protocol.clone(),
            },
            base.clone(),
            evidence,
            records,
        )?;

        // Only a protocol this product speaks gets read-only capabilities:
        // ISO 14229 over CAN, and over K-line DS2 and KWP2000 (ADR-0029).
        // KWP2000* and ROSCO are named on their modules and get none, so the
        // survey says the protocol is not spoken rather than trying another.
        let read_services: &[(&str, &str)] = match protocol.as_str() {
            UDS_DIAGNOSTIC_PROTOCOL => &[
                (
                    "read_data_by_identifier",
                    UDS_READ_DATA_BY_IDENTIFIER_CAPABILITY,
                ),
                ("read_dtc_information", UDS_READ_DTC_INFORMATION_CAPABILITY),
            ],
            DS2_DIAGNOSTIC_PROTOCOL => &[
                ("ds2_identification", DS2_ECU_IDENTIFICATION_CAPABILITY),
                ("ds2_fault_memory", DS2_FAULT_MEMORY_CAPABILITY),
            ],
            KWP2000_DIAGNOSTIC_PROTOCOL => &[
                (
                    "kwp_read_ecu_identification",
                    KWP2000_READ_ECU_IDENTIFICATION_CAPABILITY,
                ),
                (
                    "kwp_read_fault_blocks",
                    KWP2000_READ_FAULT_BLOCKS_CAPABILITY,
                ),
            ],
            _ => return Ok(()),
        };
        // ADR-0029: DS2 and KWP2000 are spoken on a K-line only. The same
        // names on a CAN bus — KWP2000 over ISO 15765, should a document
        // ever declare it — are not what the protocol crates speak, so a
        // module there earns none of their capabilities.
        if protocol.as_str() != UDS_DIAGNOSTIC_PROTOCOL && network.iso.is_none() {
            return Ok(());
        }
        for &(suffix, capability) in read_services {
            self.push(
                format!(
                    "{}.module.{segment}.capability.{suffix}{variant}",
                    self.source.id.0
                ),
                format!("{module_locator}; {network_locator}/protocol[@type='diagnostic']"),
                format!("{program} {acronym}: {protocol} read service {capability}"),
                entity.clone(),
                ClaimKey::SupportsCapability {
                    capability: capability.to_string(),
                },
                KnowledgeValue::Capability {
                    name: capability.to_string(),
                    supported: true,
                    // A read service of the protocol SDD declares for this
                    // module. Stamping READ_ONLY is what admits it to stage 1.
                    safety_class: Some(knowledge::DiagnosticSafetyClass::ReadOnly),
                },
                base.clone(),
                evidence,
                records,
            )?;
        }
        Ok(())
    }
}

/// The `<qual>` tests a module's own `<qualifier>` carries, in document order.
///
/// SDD uses these to say that one acronym means different hardware depending
/// on the engine, the build year or the market — and gives each its own
/// diagnostic address. They must reach the record, or the rows collide and
/// only one address of several survives.
pub(crate) fn module_quals(module: roxmltree::Node<'_, '_>) -> Vec<(String, String)> {
    let Some(qualifier) = child_element(module, "qualifier") else {
        return Vec::new();
    };
    qualifier
        .children()
        .filter(|node| node.is_element() && node.tag_name().name() == "qual")
        .filter_map(|qual| {
            let kind = qual.attribute("type")?.trim();
            let value = qual.attribute("value")?.trim();
            (!kind.is_empty() && !value.is_empty()).then(|| (kind.to_string(), value.to_string()))
        })
        .collect()
}

/// The tests as one canonical line, for the evidence note and the digest.
pub(crate) fn qual_text(quals: &[(String, String)]) -> String {
    let mut parts: Vec<String> = quals
        .iter()
        .map(|(kind, value)| format!("{kind}={value}"))
        .collect();
    parts.sort();
    parts.dedup();
    parts.join(",")
}

/// The record-id suffix that keeps two qualified rows apart; empty when the
/// module carries no test, so the ids of the unqualified majority do not move.
///
/// A digest rather than the words themselves: a stable id may be 128
/// characters and an evidence id repeats the source id inside itself, so the
/// readable form pushed the longest rows over the limit. The words stay in
/// the evidence note, where they cost nothing.
pub(crate) fn qual_suffix(quals: &[(String, String)]) -> String {
    if quals.is_empty() {
        return String::new();
    }
    let digest = knowledge::sha256_bytes(qual_text(quals).as_bytes());
    format!(".q{}", &digest[..8])
}

pub(crate) fn slug(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect()
}

/// `base` narrowed by the module's own qualifier.
///
/// SDD's `type` is the powertrain and its `SubType` refines it — 4.2L against
/// 5L of the same V8 — which is what `variant` is for. Anything naming a
/// market is the market. Everything else keeps SDD's own name under `other`,
/// because inventing a dimension for it would claim to understand more than
/// the document says.
pub(crate) fn qualified_by_module(
    base: &Applicability,
    quals: &[(String, String)],
) -> Result<Applicability, KnowledgeError> {
    if quals.is_empty() {
        return Ok(base.clone());
    }
    let mut applicability = base.clone();
    for (kind, value) in quals {
        let constraint = DimensionConstraint::one_of([value.to_string()])?;
        if kind.eq_ignore_ascii_case("type") {
            applicability.powertrain = constraint;
        } else if kind.eq_ignore_ascii_case("subtype") {
            applicability.variant = constraint;
        } else if kind.to_ascii_uppercase().contains("MARKET") {
            applicability.market = constraint;
        } else {
            applicability
                .other
                .insert(format!("sdd_qual_{}", slug(kind)), constraint);
        }
    }
    applicability.validate()?;
    Ok(applicability)
}

/// Vehicle program and model-year marker, taken from the document's qualifiers.
///
/// Derived from the content rather than the file name, and required to be
/// unambiguous: a platform describing more than one program or marker would
/// make every claim in it ambiguous, so it is rejected instead of guessed.
pub(crate) fn qualification(
    root: roxmltree::Node<'_, '_>,
) -> Result<(String, String), KnowledgeError> {
    let mut programs = std::collections::BTreeSet::new();
    let mut markers = std::collections::BTreeSet::new();
    for qualifier in root
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "qualifier")
    {
        if let Some(model) = qualifier.attribute("model").map(str::trim) {
            if !model.is_empty() {
                programs.insert(model.to_string());
            }
        }
        if let Some(year) = qualifier.attribute("year").map(str::trim) {
            if !year.is_empty() {
                markers.insert(year.to_string());
            }
        }
    }
    match (programs.len(), markers.len()) {
        (1, 1) => Ok((
            programs.into_iter().next().expect("checked"),
            markers.into_iter().next().expect("checked"),
        )),
        _ => Err(KnowledgeError::Parse(format!(
            "<platform> must name exactly one program and one model-year marker; found {programs:?} and {markers:?}"
        ))),
    }
}

/// The named data-identifier sets a platform defines at its root, each a
/// list of `<did>` elements with the identifier, SDD's attribute name, the
/// service it is read with and, usually, a human text.
fn identifier_sets(
    root: roxmltree::Node<'_, '_>,
) -> Result<BTreeMap<String, Vec<DeclaredIdentifier>>, KnowledgeError> {
    let mut sets = BTreeMap::new();
    for set in root.children().filter(|node| {
        node.is_element()
            && node.tag_name().name() == "data_identifier_set"
            && node.has_attribute("id")
    }) {
        let id = require_attribute(set, "id")?.to_string();
        let mut members = Vec::new();
        for did in set
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "did")
        {
            let raw = require_attribute(did, "id")?;
            let Some(identifier) = parse_hex(raw).and_then(|value| u16::try_from(value).ok())
            else {
                return Err(KnowledgeError::Parse(format!(
                    "data_identifier_set '{id}' declares a did '{raw}' that is not a 16-bit identifier"
                )));
            };
            let attribute_name = did.attribute("name").map(str::trim).unwrap_or_default();
            let name = child_text(did, "tm")
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .unwrap_or(attribute_name)
                .to_string();
            if name.is_empty() {
                return Err(KnowledgeError::Parse(format!(
                    "data_identifier_set '{id}' declares did {raw} with no name"
                )));
            }
            members.push(DeclaredIdentifier {
                identifier,
                name,
                service: did
                    .attribute("service_id")
                    .map(|value| value.trim().to_string()),
            });
        }
        sets.insert(id, members);
    }
    Ok(sets)
}

fn networks(root: roxmltree::Node<'_, '_>) -> Result<BTreeMap<String, Network>, KnowledgeError> {
    let mut networks = BTreeMap::new();
    let Some(architecture) = child_element(root, "network_architecture") else {
        return Ok(networks);
    };
    // The connector's pin names, so a K-line bus that states its connection
    // by name can be placed on the pin the same document numbers.
    let mut pin_numbers: BTreeMap<String, u8> = BTreeMap::new();
    if let Some(connector) = child_element(architecture, "connector") {
        for pin in connector
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "pin")
        {
            if let (Some(name), Some(number)) = (child_text(pin, "name"), child_text(pin, "number"))
            {
                if let Ok(number) = number.trim().parse::<u8>() {
                    pin_numbers.insert(name.trim().to_string(), number);
                }
            }
        }
    }
    for node in architecture
        .children()
        .filter(|node| node.is_element() && node.tag_name().name() == "network")
    {
        let id = require_attribute(node, "net_id")?.to_string();
        let can = child_element(node, "can");
        // A K-line bus states its rate in baud, its byte framing, its wake-up
        // and, sometimes, the pin it is connected to (ADR-0029).
        let iso = match child_element(node, "iso") {
            Some(iso) => {
                let Some(baud) =
                    child_text(iso, "rate").and_then(|rate| rate.trim().parse::<u32>().ok())
                else {
                    return Err(KnowledgeError::Parse(format!(
                        "network '{id}' is a K-line bus that states no rate"
                    )));
                };
                let settings = child_element(iso, "settings");
                let attribute = |name: &str| {
                    settings
                        .and_then(|settings| settings.attribute(name))
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .map(str::to_string)
                };
                let pin = child_element(iso, "connection")
                    .and_then(|connection| child_text(connection, "pin"))
                    .map(str::trim)
                    .and_then(|name| pin_numbers.get(name).copied());
                Some(IsoBus {
                    baud,
                    data_bits: attribute("data_bits"),
                    parity: attribute("parity"),
                    stop_bits: attribute("stop_bits"),
                    wakeup: child_element(iso, "wakeup")
                        .and_then(|wakeup| wakeup.attribute("type"))
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .map(str::to_string),
                    pin,
                })
            }
            None => None,
        };
        let bitrate_bps = match &iso {
            // A K-line bus's rate is its baud rate, stated as such.
            Some(iso) => Some(iso.baud),
            None => can
                .and_then(|can| child_text(can, "rate"))
                .and_then(|rate| rate.parse::<u32>().ok())
                // SDD states the CAN rate in kbit/s.
                .and_then(|rate| rate.checked_mul(1000)),
        };
        let can_id_format = match can.and_then(|can| child_text(can, "identifier")) {
            Some("11") => Some(CanIdFormat::Standard11Bit),
            Some("29") => Some(CanIdFormat::Extended29Bit),
            Some(other) => {
                return Err(KnowledgeError::Parse(format!(
                    "network '{id}' declares an unsupported identifier width '{other}'"
                )))
            }
            None => None,
        };
        let diagnostic_protocol = node
            .children()
            .find(|child| {
                child.is_element()
                    && child.tag_name().name() == "protocol"
                    && child.attribute("type") == Some("diagnostic")
            })
            .and_then(|child| child.text())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let scheme = child_element(node, "addressing")
            .and_then(|addressing| child_element(addressing, "can_iso15765"))
            .and_then(|iso| iso.children().find(|child| child.is_element()));
        let addressing_mode = scheme.map(|child| child.tag_name().name().to_string());
        let physical_prefix = scheme
            .filter(|child| child.tag_name().name() == NORMAL_FIXED_MODE)
            .and_then(|fixed| {
                fixed
                    .children()
                    .find(|child| {
                        child.is_element()
                            && child.tag_name().name() == "can_id_prefix"
                            && child.attribute("type") == Some("phys")
                    })
                    .and_then(|prefix| prefix.text())
                    .and_then(|text| parse_hex(text.trim()))
            });
        // The gateway in front of a sub-network (ADR-0039): the module that
        // fronts it and the way SDD reaches through it, verbatim; for an
        // `enhanced` bus the numbers of its layout as well, recorded and
        // not composed.
        let attribute = |name: &str| {
            node.attribute(name)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        };
        let gateway = child_element(node, "gateway").and_then(|gateway| {
            let module = child_text(gateway, "gateway_module")?.trim().to_string();
            let access_method = child_text(gateway, "access_method")?.trim().to_string();
            if module.is_empty() || access_method.is_empty() {
                return None;
            }
            let enhanced = scheme
                .filter(|child| child.tag_name().name() == "enhanced")
                .map(|enhanced| {
                    let typed = |tag: &str, kind: &str| {
                        enhanced
                            .children()
                            .find(|child| {
                                child.is_element()
                                    && child.tag_name().name() == tag
                                    && child.attribute("type") == Some(kind)
                            })
                            .and_then(|child| child.text())
                            .map(str::trim)
                            .filter(|text| !text.is_empty())
                            .map(str::to_string)
                    };
                    EnhancedLayout {
                        prefix: typed("can_id_prefix", "all"),
                        main_net_mask: typed("network_mask", "main_net"),
                        sub_net_mask: typed("network_mask", "sub_net"),
                        main_net_address: typed("network_address", "main_net"),
                        sub_net_address: typed("network_address", "sub_net"),
                    }
                });
            Some(Gateway {
                main_net: attribute("main_net"),
                sub_net: attribute("sub_net"),
                module,
                access_method,
                enhanced,
            })
        });
        networks.insert(
            id.clone(),
            Network {
                id,
                bitrate_bps,
                can_id_format,
                addressing_mode,
                diagnostic_protocol,
                physical_prefix,
                iso,
                gateway,
            },
        );
    }
    Ok(networks)
}

/// The verbatim text of one `<address>` value, for schemes whose identifiers
/// this adapter does not derive.
fn address_text(module: roxmltree::Node<'_, '_>, direction: &str, session: &str) -> Option<String> {
    module
        .children()
        .find(|child| {
            child.is_element()
                && child.tag_name().name() == "address"
                && child.attribute("type") == Some(direction)
                && child.attribute("session") == Some(session)
        })
        .and_then(|node| node.text())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

/// One `<address>` value for the given direction and session.
fn address(
    module: roxmltree::Node<'_, '_>,
    direction: &str,
    session: &str,
) -> Result<Option<u32>, KnowledgeError> {
    let Some(node) = module.children().find(|child| {
        child.is_element()
            && child.tag_name().name() == "address"
            && child.attribute("type") == Some(direction)
            && child.attribute("session") == Some(session)
    }) else {
        return Ok(None);
    };
    let Some(text) = node.text().map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    let parsed = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .map(|hex| u32::from_str_radix(hex, 16))
        .unwrap_or_else(|| text.parse::<u32>())
        .map_err(|_| {
            KnowledgeError::Parse(format!("address '{text}' is not a usable identifier"))
        })?;
    Ok(Some(parsed))
}

#[cfg(test)]
mod qualifier_tests {
    use super::*;

    #[test]
    fn the_suffix_is_short_stable_and_order_independent() {
        let one = vec![
            ("type".to_string(), "V6DIESEL".to_string()),
            ("SubType".to_string(), "2.7L".to_string()),
        ];
        let other = vec![
            ("SubType".to_string(), "2.7L".to_string()),
            ("type".to_string(), "V6DIESEL".to_string()),
        ];
        let suffix = qual_suffix(&one);
        assert_eq!(suffix, qual_suffix(&other), "attribute order cannot matter");
        assert_eq!(suffix.len(), 10, "short enough for a stable id: {suffix}");
        assert!(
            qual_suffix(&[]).is_empty(),
            "an unqualified module keeps its id"
        );
        assert_ne!(
            suffix,
            qual_suffix(&[("type".to_string(), "V8SC".to_string())]),
            "different tests, different rows"
        );
    }
}
