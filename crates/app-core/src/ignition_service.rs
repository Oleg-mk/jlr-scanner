//! What the car says of its own ignition (`ADR-0063`).
//!
//! The window used to say "on" of every car that had answered anything. The
//! first car it met stood at "Accessory", by all signs: most modules answer
//! there, and the engine's keeps its counts to itself. SDD asks the person to
//! switch the ignition on and looks no further, but for its stop-start
//! program, which asks the engine's module. This asks the same of the same
//! module, and where that one does not tell, of the next that is known to.

use crate::module_read_service::hex;
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use crate::stop_start_service::prepare;
use app_contracts::{
    AdapterInfo, DiagnosticError, IgnitionPosition, IgnitionSnapshot, IgnitionState,
    VehicleContextInput,
};
use diagnostic_session::stop_start::{ignition_of, tells_the_ignition, Ignition, POWER_MODE};
use diagnostic_session::{vehicle_context, KnowledgeLibrary};
use mongoose_jlr::{ExchangeTrace, MongooseUdsReadResult};
use serde_json::json;
use std::collections::BTreeSet;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_response, NegativeResponseCode, PreparedUdsTransaction, UdsReadOutcome,
};

pub const IGNITION_TIMEOUT: Duration = Duration::from_secs(1);
const IGNITION_SCHEMA: &str = "prowlone.ignition";
const IGNITION_OPERATION: &str = "IGNITION";

/// Whom to ask, one after another: the engine's module, as SDD does, and then
/// those its catalogue has the same number of.
const ASKED: [&str; 7] = ["PCM", "ECM", "BCM", "RCM", "TCM", "ATCM", "NCM"];

/// After so many that say nothing the car is asked no further: it sleeps, or
/// is not there.
const SILENT_AT_MOST: usize = 2;

/// One module that is known to tell it, on this car.
struct Entry {
    ecu_family: String,
    transaction: PreparedUdsTransaction,
    route_validation: String,
    /// It has said that it has no such number.
    is_without: bool,
}

/// One question on its way.
pub struct IgnitionDue {
    pub index: usize,
    pub transaction: PreparedUdsTransaction,
}

#[derive(Default)]
pub struct IgnitionService {
    /// The car the entries are of, and the link to it.
    whose: Option<(VehicleContextInput, u64)>,
    entries: Vec<Entry>,
    /// Which of them told it last: it is the first to be asked again.
    told_by: Option<usize>,
    /// Of this round: who has had their turn, and how many said nothing.
    asked: Vec<usize>,
    silent: usize,
    /// What is on record: the module and its word.
    recorded: Option<(usize, u8)>,
}

impl IgnitionService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_of(&self, context: &VehicleContextInput, link: u64) -> bool {
        self.whose
            .as_ref()
            .is_some_and(|(whose, on)| whose == context && *on == link)
    }

    /// Who is to be asked on this car: those that can be reached, and whose
    /// data have the number.
    pub fn plan(&mut self, library: &KnowledgeLibrary, context: &VehicleContextInput, link: u64) {
        let car = vehicle_context(context);
        let entries = ASKED
            .iter()
            .filter(|family| tells_the_ignition(library.store(), &car, family))
            .filter_map(|family| {
                let (transaction, route_validation) =
                    prepare(library, context, family, POWER_MODE).ok()?;
                Some(Entry {
                    ecu_family: family.to_string(),
                    transaction,
                    route_validation,
                    is_without: false,
                })
            })
            .collect();
        *self = Self {
            whose: Some((context.clone(), link)),
            entries,
            ..Self::default()
        };
    }

    /// The car is asked anew, but for the modules that keep silent on this
    /// link whatever they are asked.
    pub fn begin(&mut self, silent: BTreeSet<String>) {
        let is_silent = |index: &usize| silent.contains(&self.entries[*index].ecu_family);
        self.asked = (0..self.entries.len()).filter(is_silent).collect();
        self.silent = 0;
    }

    /// Whom to ask now; nobody once there is nobody left to ask.
    pub fn next_due(&mut self) -> Option<IgnitionDue> {
        if self.silent >= SILENT_AT_MOST {
            return None;
        }
        let first = self.told_by.into_iter();
        let index = first
            .chain(0..self.entries.len())
            .find(|index| !self.asked.contains(index) && !self.entries[*index].is_without)?;
        self.asked.push(index);
        Some(IgnitionDue {
            index,
            transaction: self.entries[index].transaction.clone(),
        })
    }

    /// What one of them said: the ignition by its word, where it gave one,
    /// and the record of the read where that word is new.
    pub fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, DiagnosticError>,
        trace: Option<&ExchangeTrace>,
        adapter: Option<&AdapterInfo>,
        synthetic: bool,
    ) -> Option<(IgnitionSnapshot, Option<String>)> {
        let (context, link) = self.whose.as_ref()?;
        let entry = self.entries.get_mut(index)?;
        let Ok(raw) = result else {
            self.silent += 1;
            return None;
        };
        let brought = decode_response(&entry.transaction, &raw.raw_diagnostic_response)
            .ok()
            .flatten();
        let word = match brought {
            Some(UdsReadOutcome::DataByIdentifier { data, .. }) => data.first().copied(),
            Some(UdsReadOutcome::Negative(refusal)) => {
                entry.is_without = matches!(
                    refusal.code,
                    NegativeResponseCode::RequestOutOfRange
                        | NegativeResponseCode::ServiceNotSupported
                );
                None
            }
            _ => None,
        }?;
        let position = match ignition_of(word)? {
            Ignition::Off => IgnitionPosition::Off,
            Ignition::Accessory => IgnitionPosition::Accessory,
            Ignition::On => IgnitionPosition::On,
            Ignition::Running => IgnitionPosition::Running,
        };
        self.told_by = Some(index);
        let snapshot = IgnitionSnapshot {
            state: IgnitionState::Told,
            position: Some(position),
            ecu_family: Some(entry.ecu_family.clone()),
            read_unix_ms: unix_ms(),
            synthetic,
            link: *link,
        };
        let is_new = self.recorded != Some((index, word));
        self.recorded = Some((index, word));
        let report = is_new.then(|| {
            let identity = ReadIdentity {
                context,
                ecu_family: &entry.ecu_family,
                operation: IGNITION_OPERATION,
                route_validation: match synthetic {
                    true => "SYNTHETIC",
                    false => entry.route_validation.as_str(),
                },
                adapter,
            };
            let answered = ReadOutcome::Answered(&raw);
            let told = format!("{} -> {position:?}", hex(&[word]));
            let record = read_record(identity, &entry.transaction, answered, Some(told), trace);
            json!({ "schema": IGNITION_SCHEMA, "position": position, "read": record }).to_string()
        });
        Some((snapshot, report))
    }
}

/// Asked, and nobody of this car told it.
pub fn not_told(link: u64, synthetic: bool) -> IgnitionSnapshot {
    IgnitionSnapshot {
        state: IgnitionState::NotTold,
        position: None,
        ecu_family: None,
        read_unix_ms: unix_ms(),
        synthetic,
        link,
    }
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}
