//! The odometer, read from every module (ADR-0024).
//!
//! A car keeps its mileage in dozens of places, and a rolled-back car is
//! rolled back only where the tool could reach. This asks every module the
//! loaded data says holds a distance, once each, and puts the answers side by
//! side with the difference from the highest running total already worked out
//! — arithmetic over two numbers this product read itself.
//!
//! It draws no conclusion. No word for what a difference might mean appears
//! here or on screen; a module that says nothing is recorded as saying
//! nothing rather than as a zero, and the legislated counter that resets with
//! the codes is kept out by `diagnostic_session::mileage`.
//!
//! The shape is the live read's: the shell owns the plan and the rules, the
//! interface asks for one step at a time.

use crate::module_read_service::{ModuleReadService, PreparedModuleRead, SILENT_BEFORE};
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use app_contracts::{
    AdapterInfo, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage, MileageKind,
    MileageReading, MileageSurveySnapshot, MileageSurveyState, ModuleReadKind, ModuleReadReport,
    ModuleReadRequest, ModuleReadState, ModuleRefusal, VehicleContextInput,
};
use diagnostic_session::decode::decode_parameters;
use diagnostic_session::{mileage, vehicle_context, KnowledgeLibrary};
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uds_execution::{decode_response, PreparedUdsTransaction, UdsReadOutcome};

/// How long one module is given to answer.
pub const MILEAGE_READ_TIMEOUT: Duration = Duration::from_secs(2);
pub const MILEAGE_SCHEMA: &str = "prowlone.mileage-survey";
pub const MILEAGE_OPERATION: &str = "MILEAGE_SURVEY";
pub const MILEAGE_SAFETY_CLASS: &str = "READ_ONLY";

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

/// One read the survey still owes, with the transaction prepared at planning.
pub struct MileageDue {
    pub index: usize,
    pub ecu_family: String,
    pub transaction: PreparedUdsTransaction,
}

/// One of an identifier's parameters that is a mileage.
struct Wanted {
    /// SDD's own name for it.
    parameter: String,
    kind: MileageKind,
    /// The same name in SDD's other languages (ADR-0034, amended 2026-10-03).
    parameter_texts: std::collections::BTreeMap<String, String>,
}

struct Entry {
    ecu_family: String,
    identifier: u16,
    /// Which of the identifier's parameters are mileages, by SDD's name.
    wanted: Vec<Wanted>,
    route_id: String,
    route_validation: String,
    transaction: PreparedUdsTransaction,
    done: bool,
}

struct Run {
    id: u64,
    state: MileageSurveyState,
    started_unix_ms: u128,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    entries: Vec<Entry>,
    readings: Vec<MileageReading>,
    /// Each reading as the catalogue's scaling gave it, in the order of
    /// `readings`. The car's own counts may show a reading differently
    /// (`read_by_the_cars_own_counts`); that is worked out afresh after
    /// every read, from these.
    as_scaled: Vec<AsScaled>,
    /// The rows the car's own counts leave out of the comparison, by their
    /// place in `readings`; worked out with the rest after every read.
    not_compared: BTreeSet<usize>,
    /// One record per read made, answered or not, in the shape a single read
    /// leaves — what the intake turns into evidence.
    records: Vec<ModuleReadReport>,
    /// Modules the data describes but whose route could not be planned.
    refused: Vec<(String, String)>,
    /// The entries not asked for, by their place: their modules kept silent.
    passed_over: BTreeSet<usize>,
    asked: u32,
    answered: u32,
    synthetic: bool,
    error: Option<DiagnosticError>,
}

#[derive(Default)]
pub struct MileageService {
    run: Option<Run>,
    last_report: Option<Value>,
}

impl MileageService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> MileageSurveySnapshot {
        match &self.run {
            Some(run) => run.snapshot(self.last_report.is_some()),
            None => idle(self.last_report.is_some()),
        }
    }

    /// How far the car has gone, by the highest of its modules' running totals,
    /// where the last survey found one in kilometres.
    pub fn highest_kilometres(&self) -> Option<f64> {
        let (row, number) = self.run.as_ref()?.highest()?;
        (row.unit.as_deref() == Some("km")).then_some(number)
    }

    /// No survey begins, and the reason is the real one — no adapter — not
    /// a claim about the data.
    pub fn refuse(&mut self, error: DiagnosticError) -> MileageSurveySnapshot {
        self.run = None;
        let mut snapshot = idle(self.last_report.is_some());
        snapshot.state = MileageSurveyState::Finished;
        snapshot.error = Some(error);
        snapshot
    }

    /// Plan a survey: every module the survey can reach, every identifier the
    /// loaded data says carries a distance for it.
    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        context: &VehicleContextInput,
        families: &[String],
    ) -> MileageSurveySnapshot {
        let resolved = vehicle_context(context);
        let mut entries: Vec<Entry> = Vec::new();
        let mut refused = Vec::new();

        for family in families {
            let wanted = library.mileage_identifiers(&resolved, family);
            if wanted.is_empty() {
                continue;
            }
            // One read per identifier, however many of its parameters are
            // mileages.
            let mut by_identifier: std::collections::BTreeMap<u16, Vec<Wanted>> =
                std::collections::BTreeMap::new();
            for found in wanted {
                // The library's kind and the contract's are the same idea on
                // two sides of a boundary; the crossing is spelled out.
                let kind = match found.kind {
                    mileage::MileageKind::Current => MileageKind::Current,
                    mileage::MileageKind::Event => MileageKind::Event,
                };
                by_identifier
                    .entry(found.identifier)
                    .or_default()
                    .push(Wanted {
                        parameter: found.parameter,
                        kind,
                        parameter_texts: found.name_texts,
                    });
            }
            for (identifier, parameters) in by_identifier {
                let request = ModuleReadRequest {
                    ecu_family: family.clone(),
                    kind: ModuleReadKind::Identifier,
                    identifier: Some(format!("0x{identifier:04X}")),
                    context: context.clone(),
                };
                match ModuleReadService::prepare(library, &request) {
                    Ok(prepared) => {
                        entries.push(Entry::new(family, identifier, parameters, prepared))
                    }
                    Err(error) => refused.push((
                        family.clone(),
                        error.technical_details.unwrap_or(error.message),
                    )),
                }
            }
        }

        let planned = !entries.is_empty();
        let mut run = Run {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: if planned {
                MileageSurveyState::Running
            } else {
                MileageSurveyState::Finished
            },
            started_unix_ms: unix_ms(),
            context: context.clone(),
            adapter: adapter.cloned(),
            entries,
            readings: Vec::new(),
            as_scaled: Vec::new(),
            not_compared: BTreeSet::new(),
            records: Vec::new(),
            refused,
            passed_over: BTreeSet::new(),
            asked: 0,
            answered: 0,
            synthetic: false,
            error: None,
        };
        if !planned {
            run.error = Some(DiagnosticError {
                category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
                message: "The loaded data names no mileage for this vehicle".into(),
                technical_details: Some(
                    "no surveyed module lists an identifier whose parameter is a distance the car has travelled"
                        .into(),
                ),
                stage: DiagnosticExecutionStage::Preparation,
            });
        }
        self.run = Some(run);
        self.last_report = None;
        self.snapshot()
    }

    /// The modules that kept silent are not asked for what is left of them.
    pub fn pass_over(&mut self, silent: &BTreeSet<String>) {
        let Some(run) = self.run.as_mut() else { return };
        if !matches!(run.state, MileageSurveyState::Running) {
            return;
        }
        for (index, entry) in run.entries.iter_mut().enumerate() {
            if !entry.done && silent.contains(&entry.ecu_family) {
                entry.done = true;
                run.passed_over.insert(index);
            }
        }
        if run.entries.iter().all(|entry| entry.done) {
            run.finish();
            self.rebuild_report();
        }
    }

    /// The next read the survey owes, or `None` when it owes none.
    pub fn next_due(&mut self) -> Option<MileageDue> {
        let run = self.run.as_mut()?;
        if !matches!(run.state, MileageSurveyState::Running) {
            return None;
        }
        let index = run.entries.iter().position(|entry| !entry.done)?;
        run.entries[index].done = true;
        run.asked += 1;
        Some(MileageDue {
            index,
            ecu_family: run.entries[index].ecu_family.clone(),
            transaction: run.entries[index].transaction.clone(),
        })
    }

    /// Record what one module answered, or that it did not.
    /// `trace` is what the adapter did around the read (`ADR-0042`), for
    /// the record.
    pub fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
    ) -> MileageSurveySnapshot {
        if let Some(run) = self.run.as_mut() {
            run.record(index, result, trace.as_ref());
            if run.entries.iter().all(|entry| entry.done) {
                run.finish();
            }
        }
        self.rebuild_report();
        self.snapshot()
    }

    /// Stop before the end; what was read stays.
    pub fn finish(&mut self) -> MileageSurveySnapshot {
        if let Some(run) = self.run.as_mut() {
            run.finish();
        }
        self.rebuild_report();
        self.snapshot()
    }

    /// The bench answered this survey (ADR-0020): every reading is synthetic.
    pub fn mark_synthetic(&mut self) -> MileageSurveySnapshot {
        if let Some(run) = self.run.as_mut() {
            run.synthetic = true;
        }
        self.rebuild_report();
        self.snapshot()
    }

    fn rebuild_report(&mut self) {
        let finished = self
            .run
            .as_ref()
            .is_some_and(|run| matches!(run.state, MileageSurveyState::Finished));
        if !finished {
            return;
        }
        self.last_report = self.run.as_ref().map(build_report);
    }

    pub fn report_json(&self) -> Result<String, String> {
        let report = self
            .last_report
            .as_ref()
            .ok_or_else(|| "No mileage survey has been recorded yet".to_owned())?;
        serde_json::to_string_pretty(report).map_err(|error| error.to_string())
    }

    /// Handed to the session bundle once, so a second finish cannot record
    /// the same survey twice.
    pub fn take_report_json(&mut self) -> Option<String> {
        let json = self.report_json().ok();
        self.last_report = None;
        json
    }
}

impl Entry {
    fn new(
        family: &str,
        identifier: u16,
        wanted: Vec<Wanted>,
        prepared: PreparedModuleRead,
    ) -> Self {
        Self {
            ecu_family: family.to_string(),
            identifier,
            wanted,
            route_id: prepared.transaction.backend_route().to_string(),
            route_validation: prepared.route_validation,
            transaction: prepared.transaction,
            done: false,
        }
    }

    /// A row for each of its mileages, before anything is known of them.
    fn rows(&self) -> Vec<MileageReading> {
        self.wanted
            .iter()
            .map(|wanted| MileageReading {
                ecu_family: self.ecu_family.clone(),
                identifier: format!("0x{:04X}", self.identifier),
                parameter: wanted.parameter.clone(),
                parameter_texts: wanted.parameter_texts.clone(),
                kind: wanted.kind,
                state: ModuleReadState::Failed,
                value: None,
                unit: None,
                number: None,
                raw: None,
                difference: None,
                route_id: self.route_id.clone(),
                route_validation: self.route_validation.clone(),
                raw_response_hex: None,
                negative_response: None,
                note: None,
                reason: None,
            })
            .collect()
    }
}

impl Run {
    fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
    ) {
        let Some(entry) = self.entries.get(index) else {
            return;
        };
        // The record first, from what was sent and what came back.
        let identity = ReadIdentity {
            context: &self.context,
            ecu_family: &entry.ecu_family,
            operation: MILEAGE_OPERATION,
            route_validation: if self.synthetic {
                "SYNTHETIC"
            } else {
                entry.route_validation.as_str()
            },
            adapter: self.adapter.as_ref(),
        };
        let outcome = match &result {
            Ok(raw) => ReadOutcome::Answered(raw),
            Err(error) => ReadOutcome::Failed(error),
        };
        let record = read_record(identity, &entry.transaction, outcome, None, trace);
        self.records.push(record);
        let mut rows = entry.rows();

        match result {
            Ok(raw) => {
                let response_hex = hex(&raw.raw_diagnostic_response);
                for row in rows.iter_mut() {
                    row.raw_response_hex = Some(response_hex.clone());
                }
                match decode_response(&entry.transaction, &raw.raw_diagnostic_response) {
                    Ok(Some(UdsReadOutcome::DataByIdentifier { data, .. })) => {
                        let parameters = entry
                            .transaction
                            .readable_identifier()
                            .map(|identifier| identifier.parameters.clone())
                            .unwrap_or_default();
                        let decoded = decode_parameters(&parameters, &data);
                        let mut any = false;
                        for row in rows.iter_mut() {
                            match decoded.iter().find(|value| value.name == row.parameter) {
                                Some(value) => {
                                    row.state = ModuleReadState::Succeeded;
                                    row.value = value.value.clone();
                                    row.unit = value.unit.clone();
                                    row.raw = value.raw;
                                    row.note = value.note.clone();
                                    row.number = value
                                        .value
                                        .as_deref()
                                        .and_then(|text| text.parse::<f64>().ok());
                                    say_where_nothing_is_stored(row, entry.identifier);
                                    any = true;
                                }
                                None => {
                                    row.reason =
                                        Some("the answer does not carry this parameter".to_string())
                                }
                            }
                        }
                        // One read answered, however many of its parameters
                        // are mileages: `asked` and `answered` count the
                        // same thing.
                        if any {
                            self.answered += 1;
                        }
                    }
                    Ok(Some(UdsReadOutcome::Negative(negative))) => {
                        let text = format!("{:?}", negative.code);
                        for row in rows.iter_mut() {
                            row.state = ModuleReadState::Succeeded;
                            row.negative_response = Some(text.clone());
                        }
                    }
                    Ok(Some(UdsReadOutcome::DtcReport(_) | UdsReadOutcome::DtcRecords(_))) => {
                        set_reason(&mut rows, "a fault-code report answered an identifier read");
                    }
                    Ok(None) => {
                        set_reason(&mut rows, "the final answer was still ResponsePending");
                    }
                    Err(error) => set_reason(&mut rows, &error.to_string()),
                }
            }
            Err(error) => {
                let text = error
                    .technical_details
                    .clone()
                    .unwrap_or_else(|| error.message.clone());
                set_reason(&mut rows, &text);
            }
        }

        self.as_scaled.extend(rows.iter().map(AsScaled::of));
        self.readings.extend(rows);
        self.recompute_differences();
    }

    /// The reference is the highest running total on the car, not the
    /// cluster's: the cluster is precisely what gets rewritten.
    ///
    /// A difference is arithmetic between two numbers counted in the same
    /// unit. A module answering in miles, or in a raw count the catalogue
    /// does not scale, is not subtracted from one answering in kilometres:
    /// its row carries no difference and says so.
    ///
    /// Before the arithmetic, the readings are set against the car's own
    /// counts (`ADR-0024`, amended 2026-12-05): a count several modules hold
    /// alike is one odometer, whatever scale the catalogue gives each.
    fn recompute_differences(&mut self) {
        for (row, scaled) in self.readings.iter_mut().zip(&self.as_scaled) {
            scaled.restore(row);
        }
        self.not_compared = read_by_the_cars_own_counts(&mut self.readings);
        let Some((reference, unit)) = self
            .highest()
            .map(|(row, number)| (number, row.unit.clone()))
        else {
            for row in self.readings.iter_mut() {
                row.difference = None;
            }
            return;
        };
        for (index, row) in self.readings.iter_mut().enumerate() {
            if self.not_compared.contains(&index) {
                // Its note says why.
                row.difference = None;
            } else if row.unit == unit {
                row.difference = row.number.map(|value| value - reference);
            } else {
                row.difference = None;
                if row.number.is_some() && row.note.is_none() {
                    row.note = Some(match (&row.unit, &unit) {
                        (Some(theirs), Some(ours)) => {
                            format!(
                                "counted in {theirs}, the highest reading in {ours}; not compared"
                            )
                        }
                        (None, Some(ours)) => {
                            format!("a raw count with no unit, the highest reading in {ours}; not compared")
                        }
                        _ => "counted in a different unit from the highest reading; not compared"
                            .to_string(),
                    });
                }
            }
        }
    }

    fn finish(&mut self) {
        if matches!(self.state, MileageSurveyState::Finished) {
            return;
        }
        self.state = MileageSurveyState::Finished;
        // The modules not asked again may keep a mileage, and that is said:
        // after those that were asked.
        for index in &self.passed_over {
            let mut rows = self.entries[*index].rows();
            set_reason(&mut rows, SILENT_BEFORE);
            self.as_scaled.extend(rows.iter().map(AsScaled::of));
            self.readings.extend(rows);
        }
        self.recompute_differences();
    }

    /// The reads there are to make.
    fn planned(&self) -> usize {
        self.entries.len() - self.passed_over.len()
    }

    /// The highest running total that carries a unit. A raw count the
    /// catalogue does not scale cannot be the reference, because nothing
    /// could be compared with it.
    ///
    /// A reading shown as the other modules read it (`ADR-0024`, amended
    /// 2026-12-05) is never the one named: it holds the same number as
    /// theirs, and the module named should be one that reads it so itself.
    /// Nor is one that is not compared: the cluster's own store named
    /// 14,523,648 km the highest on an X152 (2026-12-20).
    fn highest(&self) -> Option<(&MileageReading, f64)> {
        self.readings
            .iter()
            .zip(&self.as_scaled)
            .enumerate()
            .filter(|(index, (row, scaled))| {
                row.kind == MileageKind::Current
                    && row.unit.is_some()
                    && row.value == scaled.value
                    && !self.not_compared.contains(index)
            })
            .map(|(_, (row, _))| row)
            .filter_map(|row| row.number.map(|number| (row, number)))
            .fold(None, |best, (row, number)| match best {
                Some((_, seen)) if seen >= number => best,
                _ => Some((row, number)),
            })
    }

    fn snapshot(&self, report_available: bool) -> MileageSurveySnapshot {
        let highest = self.highest();
        MileageSurveySnapshot {
            state: self.state,
            readings: self
                .readings
                .iter()
                .cloned()
                .map(|mut row| {
                    if self.synthetic {
                        row.route_validation = "SYNTHETIC".into();
                    }
                    row
                })
                .collect(),
            planned: self.planned() as u32,
            asked: self.asked,
            answered: self.answered,
            highest: highest.map(|(_, number)| number),
            highest_module: highest.map(|(row, _)| row.ecu_family.clone()),
            unit: highest.and_then(|(row, _)| row.unit.clone()),
            route_validation: if self.synthetic {
                "SYNTHETIC".into()
            } else {
                self.entries
                    .first()
                    .map(|entry| entry.route_validation.clone())
                    .unwrap_or_default()
            },
            refused: self
                .refused
                .iter()
                .fold(Vec::new(), |mut once, (family, reason)| {
                    if !once
                        .iter()
                        .any(|known: &ModuleRefusal| &known.ecu_family == family)
                    {
                        once.push(ModuleRefusal {
                            ecu_family: family.clone(),
                            reason: reason.clone(),
                        });
                    }
                    once
                }),
            error: self.error.clone(),
            report_available,
        }
    }
}

/// What is said of a running total whose store is empty.
const NOTHING_STORED: &str = "no mileage is stored in this module";

/// A count that says nothing is stored is no mileage: the row says so and
/// takes no part in the comparison. The answer's bytes stay with it.
fn say_where_nothing_is_stored(row: &mut MileageReading, identifier: u16) {
    if row.kind == MileageKind::Current
        && row
            .raw
            .is_some_and(|count| mileage::nothing_stored(identifier, count))
    {
        row.value = None;
        row.unit = None;
        row.number = None;
        row.raw = None;
        row.note = Some(NOTHING_STORED.to_string());
    }
}

/// What the catalogue's scaling made of one reading.
struct AsScaled {
    value: Option<String>,
    unit: Option<String>,
    number: Option<f64>,
    raw: Option<u64>,
    note: Option<String>,
}

impl AsScaled {
    fn of(row: &MileageReading) -> Self {
        Self {
            value: row.value.clone(),
            unit: row.unit.clone(),
            number: row.number,
            raw: row.raw,
            note: row.note.clone(),
        }
    }

    fn restore(&self, row: &mut MileageReading) {
        row.value = self.value.clone();
        row.unit = self.unit.clone();
        row.number = self.number;
        row.raw = self.raw;
        row.note = self.note.clone();
    }
}

/// The widest counter a module was seen to keep short: sixteen bits.
const SHORT_COUNTER_MASK: u64 = 0xFFFF;

/// The count most modules of one car hold.
struct CarsCount {
    count: u64,
    /// How many modules hold it.
    holders: usize,
    /// How most of them read it - the value, its unit, and how many do -
    /// where one reading leads and two modules give it.
    read: Option<(Option<String>, Option<String>, usize)>,
}

/// The car's own count: the one the most modules hold, if one count leads
/// and at least two modules hold it.
fn the_cars_count(readings: &[MileageReading]) -> Option<CarsCount> {
    let current: Vec<&MileageReading> = readings
        .iter()
        .filter(|row| row.kind == MileageKind::Current && row.raw.is_some() && row.number.is_some())
        .collect();
    let mut holders: BTreeMap<u64, BTreeSet<&str>> = BTreeMap::new();
    for row in &current {
        if let Some(raw) = row.raw {
            holders.entry(raw).or_default().insert(&row.ecu_family);
        }
    }
    let most = holders.values().map(BTreeSet::len).max().unwrap_or(0);
    let mut leading = holders.iter().filter(|(_, modules)| modules.len() == most);
    let (Some((&count, _)), None) = (leading.next(), leading.next()) else {
        return None;
    };
    if most < 2 {
        return None;
    }

    let mut readers: BTreeMap<(Option<&str>, Option<&str>), BTreeSet<&str>> = BTreeMap::new();
    for row in current.iter().filter(|row| row.raw == Some(count)) {
        readers
            .entry((row.value.as_deref(), row.unit.as_deref()))
            .or_default()
            .insert(&row.ecu_family);
    }
    let widest = readers.values().map(BTreeSet::len).max().unwrap_or(0);
    let mut agreed = readers
        .iter()
        .filter(|(_, modules)| modules.len() == widest);
    let read = match (agreed.next(), agreed.next()) {
        (Some(((value, unit), modules)), None) if widest >= 2 => Some((
            value.map(str::to_string),
            unit.map(str::to_string),
            modules.len(),
        )),
        _ => None,
    };
    Some(CarsCount {
        count,
        holders: most,
        read,
    })
}

/// The readings set against the car's own counts (`ADR-0024`, amended
/// 2026-12-05 and 2026-12-20), from what one survey of one car holds and
/// nothing else.
///
/// Every module's running total is the same odometer, and most modules
/// answer it with the same count. The catalogue scales that count module by
/// module, and on a car it has been seen to scale one module's by a tenth
/// where the module sent the very number the others sent (the first
/// tester's ABS, 2026-11-15: 150,134 from eighteen modules, shown as
/// 15,013.4 for one). So:
///
/// - the count most modules hold - at least two of them - is the car's;
/// - a module holding that same count under another scale is shown as the
///   majority of those modules read it, and its note says what the
///   catalogue's scale would have made of it;
/// - a module whose count is the lower sixteen bits of the car's is not
///   compared, and its note says so: that is what a counter that begins
///   again after 65,535 holds;
/// - the store the cluster keeps for itself is read whichever way round its
///   bytes give the car's count, for the clusters of 2010 and later write
///   them from the last; where neither way does, it has no value and is not
///   compared, and its note names both.
///
/// Any other count is left exactly as the catalogue scales it: nothing is
/// inferred from a number no other module shares. Only running totals are
/// looked at; the mileage at an event is another day's number. Returns the
/// readings that are not to be compared.
fn read_by_the_cars_own_counts(readings: &mut [MileageReading]) -> BTreeSet<usize> {
    let car = the_cars_count(readings);
    let mut not_compared = BTreeSet::new();
    for (index, row) in readings.iter_mut().enumerate() {
        if row.kind != MileageKind::Current || row.number.is_none() {
            continue;
        }
        let Some(raw) = row.raw else { continue };
        if row.identifier == format!("0x{:04X}", mileage::CLUSTER_ODOMETER) {
            if !read_the_clusters_store(row, raw, car.as_ref()) {
                not_compared.insert(index);
            }
            continue;
        }
        let Some(car) = &car else { continue };
        match &car.read {
            Some((value, unit, modules))
                if raw == car.count && (&row.value, &row.unit) != (value, unit) =>
            {
                let theirs = match (&row.value, &row.unit) {
                    (Some(value), Some(unit)) => format!("{value} {unit}"),
                    (Some(value), None) => value.clone(),
                    _ => "nothing".to_string(),
                };
                row.note = Some(format!(
                    "the same count as {modules} other module(s); SDD's data scales it to {theirs} for this module; shown as the others read it"
                ));
                shown_as(row, value.clone(), unit.clone());
            }
            _ => {}
        }
        if car.count > SHORT_COUNTER_MASK
            && raw != car.count
            && raw == car.count & SHORT_COUNTER_MASK
        {
            row.note = Some(format!(
                "equal to the lower part of the count {} other module(s) hold, as a counter that begins again after 65,535 would be; not compared",
                car.holders
            ));
            not_compared.insert(index);
        }
    }
    not_compared
}

/// The store the cluster keeps for itself, whichever way round its three
/// bytes stand (`ADR-0024`, decision 13). Whether it can be compared.
fn read_the_clusters_store(row: &mut MileageReading, raw: u64, car: Option<&CarsCount>) -> bool {
    let turned = mileage::turned_round(raw);
    if turned == raw || car.is_some_and(|car| car.count == raw) {
        return true;
    }
    if let Some(car) = car.filter(|car| car.count == turned) {
        row.note = Some(format!(
            "its three bytes stand the other way round; read so, it is the count {} other module(s) hold",
            car.holders
        ));
        match &car.read {
            Some((value, unit, _)) => shown_as(row, value.clone(), unit.clone()),
            None => shown_as(row, Some(turned.to_string()), row.unit.clone()),
        }
        return true;
    }
    let known = if car.is_some() {
        "neither is the count the other modules hold"
    } else {
        "no count of other modules says which is right"
    };
    row.note = Some(format!(
        "its three bytes make {raw} km one way round and {turned} km the other; {known}; not compared"
    ));
    shown_as(row, None, None);
    row.raw = None;
    false
}

/// A reading shown as something other than the catalogue's scale made it;
/// the answer's bytes stay with it as they came.
fn shown_as(row: &mut MileageReading, value: Option<String>, unit: Option<String>) {
    row.number = value.as_deref().and_then(|text| text.parse::<f64>().ok());
    row.value = value;
    row.unit = unit;
}

fn set_reason(rows: &mut [MileageReading], reason: &str) {
    for row in rows.iter_mut() {
        row.reason = Some(reason.to_string());
    }
}

fn build_report(run: &Run) -> Value {
    json!({
        "schema": MILEAGE_SCHEMA,
        "schema_version": 1,
        "survey_id": format!("mileage-{}", run.id),
        "application_version": env!("CARGO_PKG_VERSION"),
        "operation": MILEAGE_OPERATION,
        "safety_class": MILEAGE_SAFETY_CLASS,
        "route_validation": if run.synthetic { "SYNTHETIC" } else { "SOURCE_BACKED" },
        "validation": "readings, not a verdict: each row is what one module answered when asked, and a difference is arithmetic over two of those readings",
        "started_unix_ms": run.started_unix_ms,
        "vehicle_context": run.context,
        "adapter": run.adapter,
        "planned": run.planned(),
        "asked": run.asked,
        "answered": run.answered,
        "highest": run.highest().map(|(row, number)| json!({
            "ecu_family": row.ecu_family,
            "value": number,
            "unit": row.unit,
        })),
        // Every row says what its value is worth, on the bench as on
        // screen (ADR-0020, decision 6).
        "readings": run.readings.iter().cloned().map(|mut row| {
            if run.synthetic {
                row.route_validation = "SYNTHETIC".into();
            }
            row
        }).collect::<Vec<_>>(),
        // Every read as a single read records it, for the intake.
        "reads": run.records.iter().cloned().map(|mut record| {
            if run.synthetic {
                record.route_validation = "SYNTHETIC".into();
            }
            record
        }).collect::<Vec<_>>(),
        "not_planned": run.refused.iter().map(|(family, reason)| json!({
            "ecu_family": family,
            "reason": reason,
        })).collect::<Vec<_>>(),
    })
}

fn idle(report_available: bool) -> MileageSurveySnapshot {
    MileageSurveySnapshot {
        state: MileageSurveyState::Idle,
        readings: Vec::new(),
        planned: 0,
        asked: 0,
        answered: 0,
        highest: None,
        highest_module: None,
        unit: None,
        route_validation: String::new(),
        refused: Vec::new(),
        error: None,
        report_available,
    }
}

fn unix_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or(0)
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One running total as the catalogue's scaling gives it.
    fn reading(family: &str, raw: u64, value: &str, unit: Option<&str>) -> MileageReading {
        MileageReading {
            ecu_family: family.into(),
            identifier: "0xDD01".into(),
            parameter: "Total distance".into(),
            parameter_texts: BTreeMap::new(),
            kind: MileageKind::Current,
            state: ModuleReadState::Succeeded,
            value: Some(value.into()),
            unit: unit.map(str::to_string),
            number: value.parse().ok(),
            raw: Some(raw),
            difference: None,
            route_id: "hs-can".into(),
            route_validation: "SOURCE_BACKED".into(),
            raw_response_hex: None,
            negative_response: None,
            note: None,
            reason: None,
        }
    }

    fn by<'a>(readings: &'a [MileageReading], family: &str) -> &'a MileageReading {
        readings
            .iter()
            .find(|row| row.ecu_family == family)
            .expect("the module is in the survey")
    }

    /// The first tester's car, 2026-11-15: the count 150,134 from the
    /// modules, the ABS's scaled by a tenth in the catalogue, the parking
    /// brake's `00 4A 76` where the others sent `02 4A 76`.
    fn the_car() -> Vec<MileageReading> {
        vec![
            reading("ABS", 150_134, "15013.4", Some("km")),
            reading("APIM", 150_134, "150134", Some("km")),
            reading("BCM", 150_134, "150134", Some("km")),
            reading("IPC", 150_134, "150134", Some("km")),
            reading("PBM", 19_062, "19062", Some("km")),
        ]
    }

    #[test]
    fn a_count_the_other_modules_hold_is_read_as_they_read_it() {
        let mut readings = the_car();
        let not_compared = read_by_the_cars_own_counts(&mut readings);

        let abs = by(&readings, "ABS");
        assert_eq!(abs.value.as_deref(), Some("150134"));
        assert_eq!(abs.number, Some(150_134.0));
        assert_eq!(abs.unit.as_deref(), Some("km"));
        // The count itself is untouched, and the note keeps the catalogue's figure.
        assert_eq!(abs.raw, Some(150_134));
        assert_eq!(
            abs.note.as_deref(),
            Some("the same count as 3 other module(s); SDD's data scales it to 15013.4 km for this module; shown as the others read it")
        );
        // The modules that agree are left alone.
        assert_eq!(by(&readings, "BCM").note, None);
        assert!(!not_compared.contains(&0));
    }

    #[test]
    fn a_count_that_is_the_lower_part_of_the_cars_is_not_compared() {
        let mut readings = the_car();
        let not_compared = read_by_the_cars_own_counts(&mut readings);

        let brake = by(&readings, "PBM");
        // 150,134 is 0x024A76; the module holds 0x4A76.
        assert_eq!(brake.value.as_deref(), Some("19062"));
        assert_eq!(
            brake.note.as_deref(),
            Some("equal to the lower part of the count 4 other module(s) hold, as a counter that begins again after 65,535 would be; not compared")
        );
        assert_eq!(not_compared, BTreeSet::from([4]));
    }

    #[test]
    fn a_count_no_other_module_shares_stays_as_the_catalogue_scales_it() {
        // A module a tenth behind in its own count is a different number:
        // nothing is inferred from it, and the difference will say so.
        let mut readings = the_car();
        readings.push(reading("TCM", 149_000, "149000", Some("km")));
        let before = readings[5].clone();
        let not_compared = read_by_the_cars_own_counts(&mut readings);
        assert_eq!(readings[5], before);
        assert!(!not_compared.contains(&5));

        // Two modules with two counts: no count leads, nothing is touched.
        let mut two = vec![
            reading("ABS", 150_134, "15013.4", Some("km")),
            reading("PBM", 19_062, "19062", Some("km")),
        ];
        let untouched = two.clone();
        assert!(read_by_the_cars_own_counts(&mut two).is_empty());
        assert_eq!(two, untouched);

        // One count, two scales, one module each: neither reading leads.
        let mut split = vec![
            reading("ABS", 150_134, "15013.4", Some("km")),
            reading("BCM", 150_134, "150134", Some("km")),
        ];
        let untouched = split.clone();
        assert!(read_by_the_cars_own_counts(&mut split).is_empty());
        assert_eq!(split, untouched);
    }

    /// A survey as it stands after some of its reads, without the reads.
    fn survey(readings: Vec<MileageReading>) -> Run {
        let mut run = Run {
            id: 1,
            state: MileageSurveyState::Running,
            started_unix_ms: 0,
            context: VehicleContextInput::default(),
            adapter: None,
            entries: Vec::new(),
            as_scaled: readings.iter().map(AsScaled::of).collect(),
            not_compared: BTreeSet::new(),
            readings,
            records: Vec::new(),
            refused: Vec::new(),
            passed_over: BTreeSet::new(),
            asked: 0,
            answered: 0,
            synthetic: false,
            error: None,
        };
        run.recompute_differences();
        run
    }

    #[test]
    fn the_differences_follow_the_cars_counts_and_are_worked_out_afresh_after_every_read() {
        // Two answers in: one count under two scales, and neither leads, so
        // the catalogue's scale stands and the difference is what it makes.
        let mut run = survey(the_car().into_iter().take(2).collect());
        assert_eq!(by(&run.readings, "ABS").value.as_deref(), Some("15013.4"));
        assert_eq!(
            by(&run.readings, "ABS").difference,
            Some(15_013.4 - 150_134.0)
        );

        // The rest of the car answers: the count is the car's, the ABS is
        // read as the others read it, and the parking brake is not compared.
        for row in the_car().into_iter().skip(2) {
            run.as_scaled.push(AsScaled::of(&row));
            run.readings.push(row);
            run.recompute_differences();
        }
        assert_eq!(by(&run.readings, "ABS").value.as_deref(), Some("150134"));
        assert_eq!(by(&run.readings, "ABS").difference, Some(0.0));
        assert_eq!(by(&run.readings, "IPC").difference, Some(0.0));
        assert_eq!(by(&run.readings, "PBM").difference, None);
        assert!(by(&run.readings, "PBM").note.is_some());
        // The highest is named after a module that reads it so itself.
        assert_eq!(
            run.highest()
                .map(|(row, number)| (row.ecu_family.as_str(), number)),
            Some(("APIM", 150_134.0))
        );

        // Worked out again, it comes out the same: the note is not stacked
        // on a reading already rewritten.
        let settled = run.readings.clone();
        run.recompute_differences();
        assert_eq!(run.readings, settled);
    }

    /// A cluster with nothing in its odometer store answers all ones, and a
    /// car of 16,777,215 km is not what the survey may then say is its
    /// highest (ADR-0024, amended 2026-12-19).
    #[test]
    fn an_empty_store_takes_no_part_in_the_comparison() {
        let mut readings = the_car();
        let mut empty = reading("IPC", 0xFF_FFFF, "16777215", Some("km"));
        empty.identifier = "0x61BB".into();
        say_where_nothing_is_stored(&mut empty, 0x61BB);
        assert_eq!(empty.value, None);
        assert_eq!(empty.raw, None);
        assert_eq!(empty.note.as_deref(), Some(NOTHING_STORED));
        readings.push(empty);

        let run = survey(readings);
        assert_eq!(run.highest().map(|(_, number)| number), Some(150_134.0));
        assert_eq!(run.readings[5].difference, None);
        assert_eq!(run.readings[5].note.as_deref(), Some(NOTHING_STORED));

        // What the odometer stood at when something was recorded is another
        // day's number, and is left as it is.
        let mut event = reading("TCM", 0xFF_FFFF, "16777215", Some("km"));
        event.kind = MileageKind::Event;
        let before = event.clone();
        say_where_nothing_is_stored(&mut event, 0x1EC2);
        assert_eq!(event, before);
    }

    /// An X152 of MY14, 2026-12-20: `00 9D DD` from the modules, the
    /// cluster among them, and `DD 9D 00` from the cluster's own store.
    fn the_second_car() -> Vec<MileageReading> {
        let mut store = reading("IPC", 14_523_648, "14523648", Some("km"));
        store.identifier = "0x61BB".into();
        vec![
            reading("ABS", 40_413, "4041.3", Some("km")),
            reading("BCM", 40_413, "40413", Some("km")),
            reading("GWM", 40_413, "40413", Some("km")),
            store,
            reading("IPC", 40_413, "40413", Some("km")),
        ]
    }

    #[test]
    fn the_clusters_own_store_is_read_whichever_way_round_gives_the_cars_count() {
        let run = survey(the_second_car());
        let store = &run.readings[3];
        assert_eq!(store.value.as_deref(), Some("40413"));
        assert_eq!(store.unit.as_deref(), Some("km"));
        assert_eq!(store.difference, Some(0.0));
        assert_eq!(
            store.note.as_deref(),
            Some("its three bytes stand the other way round; read so, it is the count 4 other module(s) hold")
        );
        // What came stays as it came.
        assert_eq!(store.raw, Some(14_523_648));
        assert_eq!(
            run.highest()
                .map(|(row, number)| (row.ecu_family.as_str(), number)),
            Some(("BCM", 40_413.0))
        );
        assert!(run.readings.iter().all(|row| row.difference == Some(0.0)));

        // An older cluster writes the count as it stands, and says nothing.
        let mut older = the_second_car();
        older[3] = AsStored(40_413).into();
        let run = survey(older);
        assert_eq!(run.readings[3].note, None);
        assert_eq!(run.readings[3].difference, Some(0.0));
    }

    #[test]
    fn a_clusters_store_that_is_neither_way_the_cars_count_is_named_and_not_compared() {
        // 90,000 km in a cluster whose car has gone 40,413.
        let mut other = the_second_car();
        other[3] = AsStored(0x90_5F01).into();
        let run = survey(other);
        let store = &run.readings[3];
        assert_eq!((store.value.as_deref(), store.raw), (None, None));
        assert_eq!(store.difference, None);
        assert_eq!(
            store.note.as_deref(),
            Some("its three bytes make 9461505 km one way round and 90000 km the other; neither is the count the other modules hold; not compared")
        );
        assert_eq!(run.highest().map(|(_, number)| number), Some(40_413.0));

        // With nothing to set it against, no way round is chosen.
        let run = survey(vec![AsStored(14_523_648).into()]);
        assert_eq!(run.highest(), None);
        assert_eq!(
            run.readings[0].note.as_deref(),
            Some("its three bytes make 14523648 km one way round and 40413 km the other; no count of other modules says which is right; not compared")
        );
        // The same three bytes either way need no choice.
        let run = survey(vec![AsStored(0x01_0001).into()]);
        assert_eq!(run.highest().map(|(_, number)| number), Some(65_537.0));
    }

    /// The cluster's own store as the catalogue reads it, first byte first.
    struct AsStored(u64);

    impl From<AsStored> for MileageReading {
        fn from(AsStored(raw): AsStored) -> Self {
            let mut row = reading("IPC", raw, &raw.to_string(), Some("km"));
            row.identifier = "0x61BB".into();
            row
        }
    }

    #[test]
    fn the_mileage_at_an_event_is_never_set_against_the_running_totals() {
        let mut readings = the_car();
        let mut event = reading("RCM", 150_134, "15013.4", Some("km"));
        event.kind = MileageKind::Event;
        readings.push(event.clone());
        read_by_the_cars_own_counts(&mut readings);
        assert_eq!(readings[5], event);
    }
}
