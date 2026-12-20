//! The car that names itself (ADR-0049).
//!
//! Everything this product reads begins with a person saying which car it
//! is. ProwlOne DX is for the car's owner, who should not have to: once the
//! ignition is on it asks the car for its number, and the VIN tables say the
//! rest. SDD does the same when it meets a car - one module after another, at
//! addresses most of JLR's cars share, until one gives a number - and the
//! order is the library's (`diagnostic_session::car_number`), not this file's.
//!
//! Each ask is an ordinary prepared read, `22 F1 90`, over the path every
//! read takes; the run ends at the first number and is recorded whole, the
//! silent addresses with it, so a tester's file says who gave the number and
//! who did not.

use crate::module_read_service::{map_live_error_with_trace, preparation_error};
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use app_contracts::{
    AdapterInfo, CarIdentificationSnapshot, CarIdentificationState, CarNumberAsk, CarNumberOutcome,
    DiagnosticError, DiagnosticErrorCategory, ModuleReadReport, VehicleContextInput,
    VinDecodeSnapshot,
};
use diagnostic_environment::DiagnosticEnvironmentResolver;
use diagnostic_session::car_number::{number_in, CAR_NUMBER_IDENTIFIER};
use diagnostic_session::KnowledgeLibrary;
use mongoose_jlr::{ExchangeTrace, MongooseDiagnosticError, MongooseUdsReadResult};
use serde_json::{json, Value};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uds_execution::{
    prepare_read_only_transaction, DiagnosticTargetIdentity, PreparedUdsTransaction,
    ReadOnlyUdsIntent, READ_DATA_BY_IDENTIFIER_CAPABILITY,
};

/// How long one address is given. Most of the ten are not on the car in
/// front of us and say nothing; the modules of the cars read so far began
/// their answers within a third of a second.
pub const CAR_NUMBER_TIMEOUT: Duration = Duration::from_secs(1);
pub const IDENTIFICATION_SCHEMA: &str = "prowlone.car-identification";
pub const IDENTIFICATION_OPERATION: &str = "CAR_IDENTIFICATION";
pub const IDENTIFICATION_SAFETY_CLASS: &str = "READ_ONLY";

/// One ask the run still owes.
pub struct CarNumberDue {
    pub index: usize,
    pub transaction: PreparedUdsTransaction,
}

struct Entry {
    ecu_family: String,
    transaction: PreparedUdsTransaction,
    outcome: Option<CarNumberOutcome>,
}

struct Run {
    state: CarIdentificationState,
    started_unix_ms: u128,
    adapter: AdapterInfo,
    entries: Vec<Entry>,
    records: Vec<ModuleReadReport>,
    vin: Option<String>,
    decoded: Option<VinDecodeSnapshot>,
    vehicle: Option<VehicleContextInput>,
    error: Option<DiagnosticError>,
    synthetic: bool,
}

#[derive(Default)]
pub struct IdentificationService {
    run: Option<Run>,
    refused: Option<DiagnosticError>,
}

impl IdentificationService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Nothing is asked, and the reason is the real one: there is no adapter.
    pub fn refuse(&mut self, error: DiagnosticError) -> CarIdentificationSnapshot {
        self.run = None;
        self.refused = Some(error);
        self.snapshot()
    }

    /// Plan the asks, in the library's order.
    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: &AdapterInfo,
    ) -> Result<(), DiagnosticError> {
        self.refused = None;
        let entries = library
            .car_number_steps()
            .into_iter()
            .map(|step| {
                let route = library
                    .route(
                        &step.context,
                        &step.ecu_family,
                        READ_DATA_BY_IDENTIFIER_CAPABILITY,
                    )
                    .map_err(|error| preparation_error(error.to_string()))?;
                let readable = DiagnosticEnvironmentResolver::readable_identifiers(
                    library.store(),
                    &step.context,
                    &step.ecu_family,
                );
                let target = DiagnosticTargetIdentity::family(&step.ecu_family)
                    .map_err(|error| preparation_error(error.to_string()))?;
                let transaction = prepare_read_only_transaction(
                    &route,
                    ReadOnlyUdsIntent::read_data_by_identifier(target, CAR_NUMBER_IDENTIFIER),
                    &readable,
                )
                .map_err(|error| preparation_error(error.to_string()))?;
                Ok(Entry {
                    ecu_family: step.ecu_family,
                    transaction,
                    outcome: None,
                })
            })
            .collect::<Result<Vec<_>, DiagnosticError>>()?;
        self.run = Some(Run {
            state: CarIdentificationState::Running,
            started_unix_ms: unix_ms(),
            adapter: adapter.clone(),
            entries,
            records: Vec::new(),
            vin: None,
            decoded: None,
            vehicle: None,
            error: None,
            synthetic: false,
        });
        Ok(())
    }

    /// The next module to ask, until one has given a number.
    pub fn next_due(&self) -> Option<CarNumberDue> {
        let run = self.run.as_ref()?;
        if run.state != CarIdentificationState::Running || run.vin.is_some() {
            return None;
        }
        run.entries
            .iter()
            .enumerate()
            .find(|(_, entry)| entry.outcome.is_none())
            .map(|(index, entry)| CarNumberDue {
                index,
                transaction: entry.transaction.clone(),
            })
    }

    /// What one module said, or that it said nothing.
    pub fn record(
        &mut self,
        index: usize,
        result: Result<MongooseUdsReadResult, MongooseDiagnosticError>,
        trace: Option<&ExchangeTrace>,
        synthetic: bool,
    ) {
        let Some(run) = self.run.as_mut() else {
            return;
        };
        run.synthetic |= synthetic;
        let Some(entry) = run.entries.get_mut(index) else {
            return;
        };
        let answer = result.map_err(|error| map_live_error_with_trace(error, trace));
        let number = answer
            .as_ref()
            .ok()
            .and_then(|raw| number_in(&raw.raw_diagnostic_response));
        entry.outcome = Some(match &answer {
            Ok(_) if number.is_some() => CarNumberOutcome::Answered,
            Ok(raw) if raw.raw_diagnostic_response.first() == Some(&0x7F) => {
                CarNumberOutcome::Refused
            }
            Ok(_) => CarNumberOutcome::NoNumber,
            Err(_) => CarNumberOutcome::Silent,
        });
        run.records.push(read_record(
            ReadIdentity {
                context: &nobody(),
                ecu_family: &entry.ecu_family,
                operation: "Read the car's number",
                route_validation: if run.synthetic {
                    "SYNTHETIC"
                } else {
                    "SOURCE_BACKED"
                },
                adapter: Some(&run.adapter),
            },
            &entry.transaction,
            match &answer {
                Ok(raw) => ReadOutcome::Answered(raw),
                Err(error) => ReadOutcome::Failed(error),
            },
            None,
            trace,
        ));
        run.vin = number;
    }

    /// The cable is gone: the rest of the list would fail the same way.
    pub fn give_up(&mut self, error: DiagnosticError) {
        if let Some(run) = self.run.as_mut() {
            run.error = Some(error);
        }
    }

    pub fn vin(&self) -> Option<String> {
        self.run.as_ref().and_then(|run| run.vin.clone())
    }

    /// The run is over: what the number came to, where there was one.
    pub fn finish(
        &mut self,
        car: Option<(VinDecodeSnapshot, Option<VehicleContextInput>)>,
    ) -> CarIdentificationSnapshot {
        if let Some(run) = self.run.as_mut() {
            run.state = CarIdentificationState::Finished;
            if let Some((decoded, vehicle)) = car {
                run.decoded = Some(decoded);
                run.vehicle = vehicle;
            } else if run.error.is_none() {
                run.error = Some(DiagnosticError {
                    category: DiagnosticErrorCategory::NoResponseFromEcu,
                    message: "No module gave the car's number".into(),
                    technical_details: Some(format!(
                        "{} addresses asked; the ignition may be off",
                        run.records.len()
                    )),
                    stage: app_contracts::DiagnosticExecutionStage::Completed,
                });
            }
        }
        self.snapshot()
    }

    pub fn snapshot(&self) -> CarIdentificationSnapshot {
        let Some(run) = &self.run else {
            return CarIdentificationSnapshot {
                state: if self.refused.is_some() {
                    CarIdentificationState::Finished
                } else {
                    CarIdentificationState::Idle
                },
                planned: 0,
                asks: Vec::new(),
                vin: None,
                decoded: None,
                vehicle: None,
                synthetic: false,
                error: self.refused.clone(),
            };
        };
        CarIdentificationSnapshot {
            state: run.state,
            planned: run.entries.len() as u32,
            asks: run
                .entries
                .iter()
                .filter_map(|entry| {
                    Some(CarNumberAsk {
                        ecu_family: entry.ecu_family.clone(),
                        route_id: entry.transaction.backend_route().to_string(),
                        request_id: format!(
                            "0x{:03X}",
                            entry.transaction.physical_request_id().value()
                        ),
                        outcome: entry.outcome?,
                    })
                })
                .collect(),
            vin: run.vin.clone(),
            decoded: run.decoded.clone(),
            vehicle: run.vehicle.clone(),
            synthetic: run.synthetic,
            error: run.error.clone(),
        }
    }

    /// The run for the session's file; nothing where nothing was asked.
    pub fn report_json(&self) -> Option<String> {
        let run = self.run.as_ref().filter(|run| !run.records.is_empty())?;
        let snapshot = self.snapshot();
        let report: Value = json!({
            "schema": IDENTIFICATION_SCHEMA,
            "schema_version": 1,
            "operation": IDENTIFICATION_OPERATION,
            "safety_class": IDENTIFICATION_SAFETY_CLASS,
            "application_version": env!("CARGO_PKG_VERSION"),
            "started_unix_ms": run.started_unix_ms as u64,
            "synthetic": run.synthetic,
            "asks": snapshot.asks,
            "vehicle_context": snapshot.vehicle,
            "programme_in_the_tables": run.decoded.as_ref().and_then(|decoded| decoded.program.clone()),
            "model_year": run.decoded.as_ref().and_then(|decoded| decoded.model_year),
            "adapter": run.adapter,
            "reads": run.records,
        });
        serde_json::to_string(&report).ok()
    }
}

/// The car of a record made before any car was known.
fn nobody() -> VehicleContextInput {
    VehicleContextInput {
        vehicle_program: String::new(),
        model_year: None,
        powertrain: None,
        variant: None,
        market: None,
        year_breakpoint: None,
    }
}

fn unix_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
