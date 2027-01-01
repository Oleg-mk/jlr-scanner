use crate::{
    ApplicabilityResolution, ClaimKey, DimensionConstraint, EntityKind, EvidenceId, EvidenceRecord,
    IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord, KnowledgeValue,
    RegistrationOutcome, SourceRecord, SourceRegistry, SourceType, ValidationState, VehicleContext,
};
use std::collections::{BTreeMap, BTreeSet};

/// The second name SDD gives a module, under which it keeps everything else
/// it says of it (`ADR-0037`, amended 2026-12-19).
pub const MODULE_SECOND_NAME_CLAIM: &str = "module_second_name";
/// The second name of a module on a serial line: for the words of its codes.
pub const MODULE_NAME_IN_WORDS_CLAIM: &str = "module_name_in_words";

#[derive(Clone, Debug, Default)]
pub struct KnowledgeStore {
    sources: SourceRegistry,
    evidence: BTreeMap<EvidenceId, EvidenceRecord>,
    records: BTreeMap<String, KnowledgeRecord>,
    /*
     * Which records name a module, and which name a diagnostic
     * implementation. Without these a query walked every record in the
     * store, and a store holding the whole corpus is over half a million of
     * them. The bench asks once per module and a car has dozens, so
     * building one virtual vehicle read the library dozens of times over:
     * on the owner's own library and machine that was 65 seconds for one
     * car, and he named the feeling exactly - the loading goes from the
     * very beginning, every time (2026-09-18).
     *
     * A record is listed under a name when it carries that name the only
     * two ways a query can match one: as the entity it is about, or in the
     * one_of list of its applicability. Nothing else matches, so nothing
     * else is indexed, and the filter itself is still run over what the
     * index returns - the index narrows the walk and never decides it.
     */
    by_ecu_family: BTreeMap<String, BTreeSet<String>>,
    by_diagnostic_implementation: BTreeMap<String, BTreeSet<String>>,
    by_entity: BTreeMap<KnowledgeEntity, BTreeSet<String>>,
    /// The second name SDD gives a module, and whether only the words of its
    /// codes stand under it.
    second_names: BTreeMap<String, (String, bool)>,
    /// Every value each further sign of a car takes in the records.
    signs: BTreeMap<String, BTreeSet<String>>,
}

impl KnowledgeStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sources(&self) -> &SourceRegistry {
        &self.sources
    }

    pub fn register_source(
        &mut self,
        source: SourceRecord,
    ) -> Result<RegistrationOutcome, KnowledgeError> {
        self.sources.register(source)
    }

    pub fn add_evidence(
        &mut self,
        evidence: EvidenceRecord,
    ) -> Result<RegistrationOutcome, KnowledgeError> {
        evidence.validate(&self.sources)?;
        match self.evidence.get(&evidence.id) {
            Some(existing) if existing == &evidence => Ok(RegistrationOutcome::ExistingEquivalent),
            Some(_) => Err(KnowledgeError::DuplicateConflict {
                kind: "evidence",
                id: evidence.id.0,
            }),
            None => {
                self.evidence.insert(evidence.id.clone(), evidence);
                Ok(RegistrationOutcome::Inserted)
            }
        }
    }

    pub fn add_record(
        &mut self,
        record: KnowledgeRecord,
    ) -> Result<RegistrationOutcome, KnowledgeError> {
        record.validate_shape()?;
        self.validate_record_evidence(&record)?;
        match self.records.get(&record.id) {
            Some(existing) if existing == &record => Ok(RegistrationOutcome::ExistingEquivalent),
            Some(_) => Err(KnowledgeError::DuplicateConflict {
                kind: "knowledge record",
                id: record.id,
            }),
            None => {
                self.index_record(&record);
                self.records.insert(record.id.clone(), record);
                Ok(RegistrationOutcome::Inserted)
            }
        }
    }

    pub fn get_record(&self, id: &str) -> Option<&KnowledgeRecord> {
        self.records.get(id)
    }

    pub fn get_evidence(&self, id: &EvidenceId) -> Option<&EvidenceRecord> {
        self.evidence.get(id)
    }

    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    /// Every record about one entity - what a programme states of itself -
    /// found by the entity and not by a walk of the store.
    pub fn records_about(
        &self,
        entity: &KnowledgeEntity,
    ) -> impl Iterator<Item = &KnowledgeRecord> {
        self.by_entity
            .get(entity)
            .into_iter()
            .flatten()
            .filter_map(|id| self.records.get(id))
    }

    /// The names this module's data stands under: its own, then the second
    /// one SDD gives it (`ADR-0037`, amended 2026-12-19). SDD's module lists
    /// name a module twice, and its words, tests, values and part numbers
    /// use the second name where the two differ: the keyless vehicle module
    /// is `KVM` on the car and `RFA` everywhere else.
    pub fn names_of_module(&self, ecu_family: &str) -> Vec<String> {
        let second = self.second_names.get(ecu_family);
        std::iter::once(ecu_family.to_string())
            .chain(
                second
                    .filter(|(_, words_only)| !words_only)
                    .map(|(name, _)| name.clone()),
            )
            .collect()
    }

    /// The names the words of this module's fault codes stand under. A
    /// module on a serial line shares them, and nothing else, with a module
    /// of the same kind on a CAN bus.
    pub fn names_in_words(&self, ecu_family: &str) -> Vec<String> {
        std::iter::once(ecu_family.to_string())
            .chain(
                self.second_names
                    .get(ecu_family)
                    .map(|(name, _)| name.clone()),
            )
            .collect()
    }

    /// Every module whose words stand under a second name, with both: for
    /// what must speak of modules without the store at hand.
    pub fn second_names(&self) -> BTreeMap<String, Vec<String>> {
        self.second_names
            .keys()
            .map(|module| (module.clone(), self.names_in_words(module)))
            .collect()
    }

    pub fn evidence_count(&self) -> usize {
        self.evidence.len()
    }

    /// Apply a parsed batch atomically without cloning the store.
    ///
    /// The batch's source is registered first, then every evidence record and
    /// every knowledge record is validated against the store plus the batch
    /// itself; a rejected batch takes its source out again if it was the one
    /// that put it in, so it leaves no partial write. Only then is anything
    /// inserted. Nothing is copied: the source registry used to be cloned for
    /// every batch so that a refusal could drop the clone, and with twelve
    /// thousand manifests each copying a registry that grows to twelve
    /// thousand entries, that copy was two fifths of a library's load
    /// (measured 2026-12-05: 18.8 of 46 seconds).
    pub(crate) fn apply_batch(&mut self, batch: IngestionBatch) -> Result<(), KnowledgeError> {
        let outcome = self.sources.register(batch.source.clone())?;
        if let Err(error) = self.validate_batch(&batch) {
            if outcome == RegistrationOutcome::Inserted {
                self.sources.unregister(&batch.source.id);
            }
            return Err(error);
        }
        for evidence in batch.evidence {
            self.evidence.insert(evidence.id.clone(), evidence);
        }
        for record in batch.records {
            self.index_record(&record);
            self.records.insert(record.id.clone(), record);
        }
        Ok(())
    }

    /// Phase one of [`Self::apply_batch`]: the batch's evidence and records
    /// against the store plus the batch itself, the batch's source already
    /// registered. Mutates nothing.
    fn validate_batch(&self, batch: &IngestionBatch) -> Result<(), KnowledgeError> {
        let mut pending_evidence: BTreeMap<&EvidenceId, &EvidenceRecord> = BTreeMap::new();
        for evidence in &batch.evidence {
            evidence.validate(&self.sources)?;
            let conflict = || KnowledgeError::DuplicateConflict {
                kind: "evidence",
                id: evidence.id.0.clone(),
            };
            if self
                .evidence
                .get(&evidence.id)
                .is_some_and(|existing| existing != evidence)
            {
                return Err(conflict());
            }
            if pending_evidence
                .insert(&evidence.id, evidence)
                .is_some_and(|previous| previous != evidence)
            {
                return Err(conflict());
            }
        }
        let mut pending_records: BTreeMap<&str, &KnowledgeRecord> = BTreeMap::new();
        for record in &batch.records {
            record.validate_shape()?;
            validate_record_evidence_with(record, &self.sources, |id| {
                pending_evidence
                    .get(id)
                    .copied()
                    .or_else(|| self.evidence.get(id))
            })?;
            let conflict = || KnowledgeError::DuplicateConflict {
                kind: "knowledge record",
                id: record.id.clone(),
            };
            if self
                .records
                .get(&record.id)
                .is_some_and(|existing| existing != record)
            {
                return Err(conflict());
            }
            if pending_records
                .insert(&record.id, record)
                .is_some_and(|previous| previous != record)
            {
                return Err(conflict());
            }
        }
        Ok(())
    }

    /// List a record under every name a query can find it by.
    ///
    /// Written to allocate a key only when the name is new. A store holding
    /// the whole corpus is indexed half a million times over as it loads, so
    /// a `String` made and thrown away on every one of them is a minute of
    /// the person's time rather than a tidier line.
    fn index_record(&mut self, record: &KnowledgeRecord) {
        let id = &record.id;
        let list = |index: &mut BTreeMap<String, BTreeSet<String>>, name: &str| {
            if let Some(listed) = index.get_mut(name) {
                listed.insert(id.clone());
            } else {
                index.insert(name.to_owned(), BTreeSet::from([id.clone()]));
            }
        };
        if let Some(listed) = self.by_entity.get_mut(&record.entity) {
            listed.insert(id.clone());
        } else {
            self.by_entity
                .insert(record.entity.clone(), BTreeSet::from([id.clone()]));
        }
        if record.entity.kind == EntityKind::EcuFamily {
            list(&mut self.by_ecu_family, &record.entity.id);
            if let (ClaimKey::Custom { name }, KnowledgeValue::Text { value }) =
                (&record.key, &record.value)
            {
                if name == MODULE_SECOND_NAME_CLAIM || name == MODULE_NAME_IN_WORDS_CLAIM {
                    self.second_names.insert(
                        record.entity.id.clone(),
                        (value.clone(), name == MODULE_NAME_IN_WORDS_CLAIM),
                    );
                }
            }
        }
        if let DimensionConstraint::OneOf { values } = &record.applicability.ecu_family {
            for value in values {
                list(&mut self.by_ecu_family, value);
                // A record scoped to a module's diagnostic system is listed
                // under the module as well (ADR-0037), so that a query naming
                // the module reaches it.
                let family = crate::applicability::system_family(value);
                if family != value {
                    list(&mut self.by_ecu_family, family);
                }
            }
        }
        for (sign, constraint) in &record.applicability.other {
            if let DimensionConstraint::OneOf { values } = constraint {
                match self.signs.get_mut(sign) {
                    Some(known) => known.extend(values.iter().cloned()),
                    None => {
                        self.signs
                            .insert(sign.clone(), values.iter().cloned().collect());
                    }
                }
            }
        }
        if record.entity.kind == EntityKind::DiagnosticImplementation {
            list(&mut self.by_diagnostic_implementation, &record.entity.id);
        }
        if let DimensionConstraint::OneOf { values } =
            &record.applicability.diagnostic_implementation
        {
            for value in values {
                list(&mut self.by_diagnostic_implementation, value);
            }
        }
    }

    /// The records a query could possibly match, in the order a walk of the
    /// whole store would meet them, or `None` when the query names nothing
    /// to narrow by and the walk is the whole store.
    fn candidates(&self, query: &KnowledgeQuery) -> Option<Vec<&String>> {
        let by_family = query
            .ecu_family
            .as_ref()
            .map(|name| self.by_ecu_family.get(name));
        let by_implementation = query
            .diagnostic_implementation
            .as_ref()
            .map(|name| self.by_diagnostic_implementation.get(name));
        let narrowed: Vec<&String> = match (by_family, by_implementation) {
            // Nothing to narrow by: the walk is the whole store.
            (None, None) => return None,
            // A name nothing was ever listed under matches nothing, which is
            // what the walk concluded after reading everything.
            (Some(None), _) | (_, Some(None)) => Vec::new(),
            (Some(Some(family)), None) => family.iter().collect(),
            (None, Some(Some(implementation))) => implementation.iter().collect(),
            (Some(Some(family)), Some(Some(implementation))) => {
                family.intersection(implementation).collect()
            }
        };
        // A record about the named entity answers the query whatever else it
        // names, so it joins the candidates rather than being narrowed away.
        let Some(entity) = query.or_entity.as_ref().and_then(|e| self.by_entity.get(e)) else {
            return Some(narrowed);
        };
        let joined: BTreeSet<&String> = narrowed.into_iter().chain(entity.iter()).collect();
        Some(joined.into_iter().collect())
    }

    pub fn query(&self, query: &KnowledgeQuery) -> KnowledgeQueryResult {
        let mut resolved = Vec::new();
        match self.candidates(query) {
            Some(candidates) => {
                for id in candidates {
                    if let Some(record) = self.records.get(id) {
                        self.resolve_into(record, query, &mut resolved);
                    }
                }
            }
            None => {
                for record in self.records.values() {
                    self.resolve_into(record, query, &mut resolved);
                }
            }
        }
        let conflicts = detect_conflicts(&resolved);
        KnowledgeQueryResult {
            records: resolved,
            conflicts,
        }
    }

    /// The records that are a car's, or may be, of those wanted: by reference,
    /// each with how it applies, in the order a query gives them in.
    ///
    /// A query that names no module walks the whole store, and copies every
    /// record of the car's with all the evidence it has: thirty thousand of
    /// them, a tenth of a second on a fast computer and a whole one on an old
    /// laptop. The check of one car asked so some thirty times over, and the
    /// car waited for the computer (2027-01-01). Whoever looks for a few
    /// records, and for no evidence of them, asks here.
    pub fn of_vehicle<'a>(
        &'a self,
        context: &'a VehicleContext,
        is_wanted: impl Fn(&KnowledgeRecord) -> bool + 'a,
    ) -> impl Iterator<Item = (&'a KnowledgeRecord, ApplicabilityResolution)> + 'a {
        self.records
            .values()
            .filter(move |record| is_wanted(record))
            .map(move |record| (record, self.resolution(record, context)))
            .filter(|(_, resolution)| *resolution != ApplicabilityResolution::NotApplicable)
    }

    /// The same of what is said of one thing: found by the thing, with no walk
    /// of the store.
    pub fn of_vehicle_about<'a>(
        &'a self,
        context: &'a VehicleContext,
        entity: &KnowledgeEntity,
    ) -> impl Iterator<Item = (&'a KnowledgeRecord, ApplicabilityResolution)> + 'a {
        self.records_about(entity)
            .map(move |record| (record, self.resolution(record, context)))
            .filter(|(_, resolution)| *resolution != ApplicabilityResolution::NotApplicable)
    }

    /// One record measured against one query, and kept if it answers it.
    fn resolve_into(
        &self,
        record: &KnowledgeRecord,
        query: &KnowledgeQuery,
        resolved: &mut Vec<ResolvedKnowledge>,
    ) {
        if !matches_entity_filters(record, query) {
            return;
        }
        let resolution = query
            .vehicle_context
            .as_ref()
            .map_or(ApplicabilityResolution::InsufficientContext, |context| {
                self.resolution(record, context)
            });
        match resolution {
            ApplicabilityResolution::NotApplicable => return,
            ApplicabilityResolution::InsufficientContext
            | ApplicabilityResolution::InsufficientEvidence
                if !query.include_indeterminate =>
            {
                return
            }
            _ => {}
        }
        let evidence = record
            .evidence_ids
            .iter()
            .filter_map(|id| self.trace_evidence(id))
            .collect();
        resolved.push(ResolvedKnowledge {
            record: record.clone(),
            applicability_resolution: resolution,
            evidence,
        });
    }

    /// How a record applies to a car, the signs that decide nothing of its
    /// module passed over.
    fn resolution(
        &self,
        record: &KnowledgeRecord,
        context: &VehicleContext,
    ) -> ApplicabilityResolution {
        let resolution = record.applicability.resolve(context);
        if resolution != ApplicabilityResolution::InsufficientContext
            || record.entity.kind != EntityKind::EcuFamily
        {
            return resolution;
        }
        let mut told = context.clone();
        for (sign, constraint) in &record.applicability.other {
            let DimensionConstraint::OneOf { values } = constraint else {
                continue;
            };
            if let (false, Some(value)) = (context.other.contains_key(sign), values.first()) {
                if self.decides_nothing(sign, &record.entity, context) {
                    told.other.insert(sign.clone(), value.clone());
                }
            }
        }
        record.applicability.resolve(&told)
    }

    /// SDD splits what it says of a car by signs of its own - the year within
    /// a marker, an armoured body - and a car's description here has no word
    /// for them. Where a module is described the same for every value a sign
    /// takes, the sign decides nothing of it and the module does not wait for
    /// it: the diesel of the Discovery 4 of 2014 on stands at one address in
    /// all three years its block is split by, and was never read for want of
    /// the year (2026-12-27). One difference in anything said of the module,
    /// or a value it is not described for, and it waits as before.
    fn decides_nothing(
        &self,
        sign: &str,
        module: &KnowledgeEntity,
        context: &VehicleContext,
    ) -> bool {
        let Some(all) = self.signs.get(sign).filter(|all| all.len() > 1) else {
            return false;
        };
        let mut said: BTreeMap<(&ClaimKey, &KnowledgeValue), BTreeSet<&String>> = BTreeMap::new();
        for record in self.records_about(module) {
            let Some(DimensionConstraint::OneOf { values }) = record.applicability.other.get(sign)
            else {
                continue;
            };
            let mut told = context.clone();
            told.other.insert(
                sign.to_string(),
                values.first().cloned().unwrap_or_default(),
            );
            if record.applicability.resolve(&told) == ApplicabilityResolution::Applicable {
                said.entry((&record.key, &record.value))
                    .or_default()
                    .extend(values);
            }
        }
        !said.is_empty() && said.values().all(|values| values.len() == all.len())
    }

    pub fn trace_back(&self, record_id: &str) -> Result<Vec<EvidenceTrace>, KnowledgeError> {
        let record = self
            .records
            .get(record_id)
            .ok_or_else(|| KnowledgeError::InvalidRecord(format!("unknown record: {record_id}")))?;
        record
            .evidence_ids
            .iter()
            .map(|id| {
                self.trace_evidence(id)
                    .ok_or_else(|| KnowledgeError::MissingEvidence(id.0.clone()))
            })
            .collect()
    }

    /// A piece of evidence with the source it is from.
    pub fn trace_evidence(&self, id: &EvidenceId) -> Option<EvidenceTrace> {
        let evidence = self.evidence.get(id)?.clone();
        let source = self.sources.get(&evidence.source_id)?.clone();
        Some(EvidenceTrace { evidence, source })
    }

    fn validate_record_evidence(&self, record: &KnowledgeRecord) -> Result<(), KnowledgeError> {
        validate_record_evidence_with(record, &self.sources, |id| self.evidence.get(id))
    }
}

/// The record-level evidence rules, over any evidence lookup, so that a batch
/// can be validated against the store plus itself before anything is written.
fn validate_record_evidence_with<'a>(
    record: &KnowledgeRecord,
    sources: &SourceRegistry,
    lookup: impl Fn(&EvidenceId) -> Option<&'a EvidenceRecord>,
) -> Result<(), KnowledgeError> {
    {
        let mut source_ids = BTreeSet::new();
        let mut source_types = BTreeSet::new();
        for id in &record.evidence_ids {
            let evidence =
                lookup(id).ok_or_else(|| KnowledgeError::MissingEvidence(id.0.clone()))?;
            let source = sources
                .get(&evidence.source_id)
                .ok_or_else(|| KnowledgeError::MissingSource(evidence.source_id.0.clone()))?;
            source_ids.insert(source.id.clone());
            source_types.insert(source.source_type);
        }

        let contains_synthetic = source_types.contains(&SourceType::Synthetic);
        if contains_synthetic && source_types.len() > 1 {
            return Err(KnowledgeError::ValidationViolation(
                "synthetic evidence cannot be mixed with real/research evidence".into(),
            ));
        }
        let all_real = source_types.iter().all(|kind| kind.is_real_evidence());
        let has_capture = source_types.contains(&SourceType::Captured);
        let valid = match record.validation_state {
            ValidationState::Unverified => true,
            ValidationState::SourceBacked => all_real,
            ValidationState::Corroborated => all_real && source_ids.len() >= 2,
            ValidationState::CaptureValidated => all_real && has_capture,
            ValidationState::Contradicted | ValidationState::Deprecated => all_real,
        };
        if !valid {
            return Err(KnowledgeError::ValidationViolation(format!(
                "{:?} is not supported by the referenced source classes",
                record.validation_state
            )));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default)]
pub struct KnowledgeQuery {
    pub vehicle_context: Option<VehicleContext>,
    pub ecu_family: Option<String>,
    pub diagnostic_implementation: Option<String>,
    /// A record about this entity answers the query whatever module or
    /// implementation it names, the way a caller that asks about a module
    /// and the bus it sits on wants both. Without it such a caller had to
    /// ask for everything and sort it out itself, which meant reading the
    /// whole store once per module (2026-09-18).
    pub or_entity: Option<KnowledgeEntity>,
    pub include_indeterminate: bool,
}

impl KnowledgeQuery {
    pub fn for_vehicle(context: VehicleContext) -> Self {
        Self {
            vehicle_context: Some(context),
            ..Self::default()
        }
    }

    pub fn include_indeterminate(mut self, include: bool) -> Self {
        self.include_indeterminate = include;
        self
    }

    pub fn with_ecu_family(mut self, ecu_family: impl Into<String>) -> Self {
        self.ecu_family = Some(ecu_family.into());
        self
    }

    pub fn with_diagnostic_implementation(mut self, implementation: impl Into<String>) -> Self {
        self.diagnostic_implementation = Some(implementation.into());
        self
    }

    /// Also answer with the records about this entity, whatever else they name.
    pub fn with_entity(mut self, entity: KnowledgeEntity) -> Self {
        self.or_entity = Some(entity);
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceTrace {
    pub evidence: EvidenceRecord,
    pub source: SourceRecord,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedKnowledge {
    pub record: KnowledgeRecord,
    pub applicability_resolution: ApplicabilityResolution,
    pub evidence: Vec<EvidenceTrace>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConflictReport {
    pub entity: crate::KnowledgeEntity,
    pub key: crate::ClaimKey,
    pub record_ids: Vec<String>,
    pub values: Vec<KnowledgeValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeQueryResult {
    pub records: Vec<ResolvedKnowledge>,
    pub conflicts: Vec<ConflictReport>,
}

fn matches_entity_filters(record: &KnowledgeRecord, query: &KnowledgeQuery) -> bool {
    // A record about the named entity is wanted whatever else it names.
    if query
        .or_entity
        .as_ref()
        .is_some_and(|entity| &record.entity == entity)
    {
        return true;
    }
    if let Some(expected) = &query.ecu_family {
        let entity_match =
            record.entity.kind == EntityKind::EcuFamily && record.entity.id == *expected;
        // A module's diagnostic system is the module's (ADR-0037).
        if !entity_match && !record.applicability.ecu_family.mentions_module(expected) {
            return false;
        }
    }
    if let Some(expected) = &query.diagnostic_implementation {
        let entity_match = record.entity.kind == EntityKind::DiagnosticImplementation
            && record.entity.id == *expected;
        if !entity_match
            && !record
                .applicability
                .diagnostic_implementation
                .mentions(expected)
        {
            return false;
        }
    }
    true
}

fn detect_conflicts(records: &[ResolvedKnowledge]) -> Vec<ConflictReport> {
    let mut grouped: BTreeMap<_, Vec<&KnowledgeRecord>> = BTreeMap::new();
    for resolved in records {
        grouped
            .entry((resolved.record.entity.clone(), resolved.record.key.clone()))
            .or_default()
            .push(&resolved.record);
    }
    let mut conflicts = Vec::new();
    for ((entity, key), group) in grouped {
        let values: BTreeSet<_> = group.iter().map(|record| record.value.clone()).collect();
        if values.len() < 2 {
            continue;
        }
        conflicts.push(ConflictReport {
            entity,
            key,
            record_ids: group.iter().map(|record| record.id.clone()).collect(),
            values: values.into_iter().collect(),
        });
    }
    conflicts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Applicability, ClaimKey, ContentFingerprint, DimensionConstraint, EvidenceRecord,
        KnowledgeEntity, RedistributionStatus, SourceId, SourceLocator, YearConstraint,
    };

    fn documented_source(id: &str) -> SourceRecord {
        SourceRecord {
            id: SourceId::new(id).unwrap(),
            title: format!("Documented source {id}"),
            source_type: SourceType::Documented,
            origin: "Traceable documentation".into(),
            source_locator: format!("document:{id}"),
            content_fingerprint: Some(
                ContentFingerprint::sha256(crate::sha256_bytes(id.as_bytes())).unwrap(),
            ),
            acquired_on: None,
            declared_vehicle_programs: vec![],
            provenance: "Exact document identity and locator".into(),
            redistribution_status: crate::RedistributionStatus::RestrictedMetadataOnly,
            notes: None,
        }
    }

    fn evidence(id: &str, source_id: &str) -> EvidenceRecord {
        EvidenceRecord {
            id: EvidenceId::new(id).unwrap(),
            source_id: SourceId::new(source_id).unwrap(),
            evidence_class: None,
            locator: SourceLocator {
                description: "section 1".into(),
                document_page: Some(1),
                document_section: Some("1".into()),
                record_key: None,
                capture_timestamp_us: None,
            },
            excerpt: Some("minimal trace".into()),
            notes: None,
        }
    }

    fn applicability() -> Applicability {
        Applicability {
            vehicle_program: DimensionConstraint::one_of(vec!["PROGRAM-A".into()]).unwrap(),
            model_year: YearConstraint::Any,
            architecture_generation: DimensionConstraint::Any,
            ecu_family: DimensionConstraint::one_of(vec!["ECU-A".into()]).unwrap(),
            powertrain: DimensionConstraint::Any,
            variant: DimensionConstraint::Any,
            market: DimensionConstraint::Any,
            diagnostic_implementation: DimensionConstraint::one_of(vec!["IMPL-A".into()]).unwrap(),
            other: BTreeMap::new(),
        }
    }

    fn record(id: &str, evidence_id: &str, value: &str) -> KnowledgeRecord {
        KnowledgeRecord {
            id: id.into(),
            entity: KnowledgeEntity {
                kind: EntityKind::DiagnosticImplementation,
                id: "IMPL-A".into(),
            },
            key: ClaimKey::UsesProtocolFamily,
            value: KnowledgeValue::ProtocolFamily { name: value.into() },
            applicability: applicability(),
            evidence_ids: vec![EvidenceId::new(evidence_id).unwrap()],
            validation_state: ValidationState::SourceBacked,
        }
    }

    /// A record that names a module in a way no query can match, so that the
    /// index has something it must leave out and the walk has something it
    /// must reject.
    fn record_for(
        id: &str,
        evidence_id: &str,
        kind: EntityKind,
        entity_id: &str,
        family: DimensionConstraint,
        implementation: DimensionConstraint,
    ) -> KnowledgeRecord {
        KnowledgeRecord {
            id: id.into(),
            entity: KnowledgeEntity {
                kind,
                id: entity_id.into(),
            },
            key: ClaimKey::UsesProtocolFamily,
            value: KnowledgeValue::ProtocolFamily { name: "UDS".into() },
            applicability: Applicability {
                vehicle_program: DimensionConstraint::one_of(vec!["PROGRAM-A".into()]).unwrap(),
                model_year: YearConstraint::Any,
                architecture_generation: DimensionConstraint::Any,
                ecu_family: family,
                powertrain: DimensionConstraint::Any,
                variant: DimensionConstraint::Any,
                market: DimensionConstraint::Any,
                diagnostic_implementation: implementation,
                other: BTreeMap::new(),
            },
            evidence_ids: vec![EvidenceId::new(evidence_id).unwrap()],
            validation_state: ValidationState::SourceBacked,
        }
    }

    /// The index narrows the walk; it must never decide it.
    ///
    /// A query naming a module used to read every record in the store, and a
    /// store holding the whole corpus is over half a million of them. What
    /// the index must guarantee is that narrowing changes the speed and
    /// nothing else: for every name, what comes back is exactly what the
    /// filter would have kept from a walk of everything.
    /// ADR-0037, amended 2026-12-19: SDD names a module twice, and a module on
    /// a serial line shares with its namesake the words of its codes alone.
    #[test]
    fn a_module_answers_to_the_second_name_sdd_gives_it() {
        let mut store = KnowledgeStore::new();
        store
            .register_source(documented_source("source-names"))
            .unwrap();
        store
            .add_evidence(evidence("evidence-names", "source-names"))
            .unwrap();
        for (module, second, claim) in [
            ("KVM", "RFA", MODULE_SECOND_NAME_CLAIM),
            ("LR_DSM_L322", "DSM", MODULE_NAME_IN_WORDS_CLAIM),
        ] {
            store
                .add_record(KnowledgeRecord {
                    id: format!("name-{module}"),
                    entity: KnowledgeEntity {
                        kind: EntityKind::EcuFamily,
                        id: module.into(),
                    },
                    key: ClaimKey::Custom { name: claim.into() },
                    value: KnowledgeValue::Text {
                        value: second.into(),
                    },
                    applicability: applicability(),
                    evidence_ids: vec![EvidenceId::new("evidence-names").unwrap()],
                    validation_state: ValidationState::SourceBacked,
                })
                .unwrap();
        }
        assert_eq!(store.names_of_module("KVM"), ["KVM", "RFA"]);
        assert_eq!(store.names_in_words("KVM"), ["KVM", "RFA"]);
        assert_eq!(store.names_of_module("LR_DSM_L322"), ["LR_DSM_L322"]);
        assert_eq!(store.names_in_words("LR_DSM_L322"), ["LR_DSM_L322", "DSM"]);
        // A module with one name has one, and the second name leads nowhere
        // back: what is asked of the RFA of another car is not the KVM's.
        assert_eq!(store.names_of_module("PCM"), ["PCM"]);
        assert_eq!(store.names_in_words("RFA"), ["RFA"]);
        assert_eq!(store.second_names().len(), 2);
    }

    #[test]
    fn narrowing_by_name_returns_exactly_what_a_walk_of_everything_would() {
        let mut store = KnowledgeStore::new();
        store.register_source(documented_source("s-a")).unwrap();
        for id in ["e-1", "e-2", "e-3", "e-4", "e-5", "e-6", "e-7"] {
            store.add_evidence(evidence(id, "s-a")).unwrap();
        }
        let one_of = |value: &str| DimensionConstraint::one_of(vec![value.to_owned()]).unwrap();
        // Named in the applicability; named as the entity; named as neither;
        // unconstrained, which names nothing and so matches no name at all.
        store
            .add_record(record_for(
                "r-1",
                "e-1",
                EntityKind::DiagnosticImplementation,
                "IMPL-A",
                one_of("ECU-A"),
                one_of("IMPL-A"),
            ))
            .unwrap();
        store
            .add_record(record_for(
                "r-2",
                "e-2",
                EntityKind::EcuFamily,
                "ECU-A",
                DimensionConstraint::Any,
                DimensionConstraint::Any,
            ))
            .unwrap();
        store
            .add_record(record_for(
                "r-3",
                "e-3",
                EntityKind::DiagnosticImplementation,
                "IMPL-B",
                one_of("ECU-B"),
                one_of("IMPL-B"),
            ))
            .unwrap();
        store
            .add_record(record_for(
                "r-4",
                "e-4",
                EntityKind::DiagnosticImplementation,
                "IMPL-A",
                DimensionConstraint::Any,
                DimensionConstraint::Any,
            ))
            .unwrap();
        store
            .add_record(record_for(
                "r-5",
                "e-5",
                EntityKind::DiagnosticImplementation,
                "IMPL-A",
                DimensionConstraint::Unknown,
                one_of("IMPL-A"),
            ))
            .unwrap();
        store
            .add_record(record_for(
                "r-6",
                "e-6",
                EntityKind::EcuFamily,
                "ECU-A",
                one_of("ECU-B"),
                one_of("IMPL-B"),
            ))
            .unwrap();
        // Scoped to one of ECU-A's diagnostic systems, the way SDD's
        // configuration documents scope a block address (ADR-0037).
        store
            .add_record(record_for(
                "r-7",
                "e-7",
                EntityKind::IdentifierParameter,
                "DID-CCF",
                one_of("ECU-A_SYSTEM_A"),
                DimensionConstraint::Any,
            ))
            .unwrap();

        let context = VehicleContext {
            vehicle_program: Some("PROGRAM-A".into()),
            model_year: Some(2012),
            architecture_generation: None,
            ecu_family: None,
            powertrain: None,
            variant: None,
            market: None,
            diagnostic_implementation: None,
            other: BTreeMap::new(),
        };
        let everything =
            store.query(&KnowledgeQuery::for_vehicle(context.clone()).include_indeterminate(true));

        for query in [
            KnowledgeQuery::for_vehicle(context.clone())
                .with_ecu_family("ECU-A")
                .include_indeterminate(true),
            KnowledgeQuery::for_vehicle(context.clone())
                .with_ecu_family("ECU-B")
                .include_indeterminate(true),
            KnowledgeQuery::for_vehicle(context.clone())
                .with_diagnostic_implementation("IMPL-A")
                .include_indeterminate(true),
            KnowledgeQuery::for_vehicle(context.clone())
                .with_ecu_family("ECU-A")
                .with_diagnostic_implementation("IMPL-A")
                .include_indeterminate(true),
            // A name nothing was ever listed under: the walk reads every
            // record and keeps none, and so must the index.
            KnowledgeQuery::for_vehicle(context.clone())
                .with_ecu_family("ECU-NOWHERE")
                .include_indeterminate(true),
            // A module and an entity together: what is about that entity
            // joins what names that module, rather than being narrowed away.
            // This is what a caller asking about a module and the bus it
            // sits on needs, and getting it wrong would quietly lose the
            // record that says where the module is reached.
            KnowledgeQuery::for_vehicle(context.clone())
                .with_ecu_family("ECU-A")
                .with_entity(KnowledgeEntity {
                    kind: EntityKind::DiagnosticImplementation,
                    id: "IMPL-B".into(),
                })
                .include_indeterminate(true),
            KnowledgeQuery::for_vehicle(context.clone())
                .with_ecu_family("ECU-NOWHERE")
                .with_entity(KnowledgeEntity {
                    kind: EntityKind::EcuFamily,
                    id: "ECU-A".into(),
                })
                .include_indeterminate(true),
        ] {
            let walked: Vec<_> = everything
                .records
                .iter()
                .filter(|resolved| matches_entity_filters(&resolved.record, &query))
                .cloned()
                .collect();
            let narrowed = store.query(&query);
            let ids = |records: &[ResolvedKnowledge]| {
                records
                    .iter()
                    .map(|resolved| resolved.record.id.clone())
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                ids(&narrowed.records),
                ids(&walked),
                "narrowed by {:?} / {:?}",
                query.ecu_family,
                query.diagnostic_implementation
            );
            assert_eq!(narrowed.records, walked);
        }

        // The entity case above is only worth running if it unites two
        // different sets: one record found by the module, one by the entity.
        let united = store.query(
            &KnowledgeQuery::for_vehicle(context.clone())
                .with_ecu_family("ECU-A")
                .with_entity(KnowledgeEntity {
                    kind: EntityKind::DiagnosticImplementation,
                    id: "IMPL-B".into(),
                })
                .include_indeterminate(true),
        );
        let united: Vec<_> = united
            .records
            .iter()
            .map(|resolved| resolved.record.id.as_str())
            .collect();
        assert!(united.contains(&"r-1"), "found by its module: {united:?}");
        assert!(united.contains(&"r-3"), "found by its entity: {united:?}");

        // A module's diagnostic system is the module's (ADR-0037): the record
        // scoped to ECU-A_SYSTEM_A answers a query naming ECU-A, applicable,
        // and not a query naming ECU-B.
        // The context names the module too, as a read of that module does.
        let of_module = |family: &str| VehicleContext {
            ecu_family: Some(family.into()),
            ..context.clone()
        };
        let of_a = store.query(
            &KnowledgeQuery::for_vehicle(of_module("ECU-A"))
                .with_ecu_family("ECU-A")
                .include_indeterminate(true),
        );
        let system_scoped = of_a
            .records
            .iter()
            .find(|resolved| resolved.record.id == "r-7")
            .expect("the system-scoped record is the module's");
        assert_eq!(
            system_scoped.applicability_resolution,
            ApplicabilityResolution::Applicable
        );
        let of_b = store.query(
            &KnowledgeQuery::for_vehicle(of_module("ECU-B"))
                .with_ecu_family("ECU-B")
                .include_indeterminate(true),
        );
        assert!(of_b
            .records
            .iter()
            .all(|resolved| resolved.record.id != "r-7"));

        // The whole point: a name is answered without reading the store.
        assert!(store
            .candidates(
                &KnowledgeQuery::for_vehicle(context)
                    .with_ecu_family("ECU-A")
                    .include_indeterminate(true)
            )
            .is_some_and(|candidates| candidates.len() < store.record_count()));
    }

    /// The records of a car by reference are those a query copies, in its
    /// order and applying as they do there.
    #[test]
    fn a_cars_records_by_reference_are_those_of_a_query() {
        let mut store = KnowledgeStore::new();
        store.register_source(documented_source("source")).unwrap();
        store.add_evidence(evidence("evidence", "source")).unwrap();
        for (id, programme) in [
            ("c", "CAR-A"),
            ("a", "CAR-B"),
            ("b", "CAR-A"),
            ("d", "CAR-A"),
        ] {
            let mut of_a_car = record(id, "evidence", id);
            of_a_car.applicability.vehicle_program = DimensionConstraint::OneOf {
                values: vec![programme.into()],
            };
            if id == "d" {
                of_a_car.applicability.powertrain = DimensionConstraint::OneOf {
                    values: vec!["V8".into()],
                };
            }
            store.add_record(of_a_car).unwrap();
        }
        let context = VehicleContext {
            vehicle_program: Some("CAR-A".into()),
            ..VehicleContext::default()
        };

        let asked =
            store.query(&KnowledgeQuery::for_vehicle(context.clone()).include_indeterminate(true));
        let copied: Vec<_> = asked
            .records
            .iter()
            .map(|one| (one.record.id.as_str(), one.applicability_resolution))
            .collect();
        let looked_at: Vec<_> = store
            .of_vehicle(&context, |_| true)
            .map(|(record, resolution)| (record.id.as_str(), resolution))
            .collect();
        assert_eq!(looked_at, copied);
        assert_eq!(looked_at.len(), 3);
        assert_eq!(
            looked_at.last(),
            Some(&("d", ApplicabilityResolution::InsufficientContext))
        );
        let chosen = store.of_vehicle(&context, |record| record.id != "b");
        assert_eq!(chosen.count(), 2);
    }

    #[test]
    fn missing_source_and_missing_evidence_are_rejected_and_trace_back_works() {
        let mut store = KnowledgeStore::new();
        assert!(matches!(
            store.add_evidence(evidence("e-a", "s-a")),
            Err(KnowledgeError::MissingSource(_))
        ));
        store.register_source(documented_source("s-a")).unwrap();
        store.add_evidence(evidence("e-a", "s-a")).unwrap();
        assert!(matches!(
            store.add_record(record("r-missing", "missing", "UDS")),
            Err(KnowledgeError::MissingEvidence(_))
        ));
        store.add_record(record("r-a", "e-a", "UDS")).unwrap();
        let trace = store.trace_back("r-a").unwrap();
        assert_eq!(trace[0].source.id.0, "s-a");
        assert_eq!(trace[0].evidence.locator.document_page, Some(1));
    }

    #[test]
    fn contradictory_claims_coexist_and_query_reports_conflict() {
        let mut store = KnowledgeStore::new();
        for (source_id, evidence_id) in [("s-a", "e-a"), ("s-b", "e-b")] {
            store.register_source(documented_source(source_id)).unwrap();
            store
                .add_evidence(evidence(evidence_id, source_id))
                .unwrap();
        }
        store.add_record(record("r-a", "e-a", "UDS")).unwrap();
        store.add_record(record("r-b", "e-b", "KWP2000")).unwrap();

        let context = VehicleContext {
            vehicle_program: Some("PROGRAM-A".into()),
            model_year: Some(2012),
            architecture_generation: None,
            ecu_family: Some("ECU-A".into()),
            powertrain: None,
            variant: None,
            market: None,
            diagnostic_implementation: Some("IMPL-A".into()),
            other: BTreeMap::new(),
        };
        let result = store.query(&KnowledgeQuery::for_vehicle(context));
        assert_eq!(result.records.len(), 2);
        assert_eq!(result.conflicts.len(), 1);
        assert_eq!(
            result.conflicts[0].record_ids,
            vec!["r-a".to_string(), "r-b".to_string()]
        );
    }

    #[test]
    fn duplicate_source_evidence_does_not_corroborate_and_synthetic_cannot_promote() {
        let mut store = KnowledgeStore::new();
        store.register_source(documented_source("s-a")).unwrap();
        store.add_evidence(evidence("e-a", "s-a")).unwrap();
        store.add_evidence(evidence("e-b", "s-a")).unwrap();
        let mut claimed = record("r-a", "e-a", "UDS");
        claimed.evidence_ids.push(EvidenceId::new("e-b").unwrap());
        claimed.validation_state = ValidationState::Corroborated;
        assert!(matches!(
            store.add_record(claimed),
            Err(KnowledgeError::ValidationViolation(_))
        ));

        let mut synthetic = documented_source("s-synthetic");
        synthetic.source_type = SourceType::Synthetic;
        synthetic.content_fingerprint = None;
        synthetic.redistribution_status = RedistributionStatus::Permitted;
        store.register_source(synthetic).unwrap();
        let mut synthetic_evidence = evidence("e-synthetic", "s-synthetic");
        synthetic_evidence.evidence_class = Some(crate::EvidenceClass::SyntheticTest);
        store.add_evidence(synthetic_evidence).unwrap();
        let claimed = record("r-synthetic", "e-synthetic", "UDS");
        assert!(matches!(
            store.add_record(claimed),
            Err(KnowledgeError::ValidationViolation(_))
        ));
    }
}
