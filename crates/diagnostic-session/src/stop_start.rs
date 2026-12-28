//! SDD's check of the stop-start system for the car in hand (`ADR-0055`).
//!
//! SDD takes the first line of its table that answers for the car: the
//! programme, the car's own model-year, the engine and the gearbox, and for
//! an engine of two capacities the capacity. What it asks for is then the
//! same for every car of that line.

use crate::causes::{say_by_number, stated, wording};
use crate::conditions::{parse_ways, CarQualifiers, Offer};
use app_contracts::{ProcedureWording, VinDecodeSnapshot};
use diagnostic_environment::{
    DiagnosticEnvironmentResolver, ReadableIdentifier, ReadableQualification,
};
use knowledge::{
    ApplicabilityResolution, EntityKind, KnowledgeEntity, KnowledgeStore, StopStartCheck,
    StopStartParts, ValidationState, VehicleContext, Wording, STOP_START_CLAIM,
    STOP_START_PARTS_CLAIM, STOP_START_PARTS_ID,
};
pub use knowledge::{
    StopStartAdvice, StopStartCondition, StopStartReason, StopStartRole, StopStartRow,
};
use std::collections::{BTreeMap, BTreeSet};

const GEARBOX_QUALIFIER: &str = "CM_QUAL_TRANS_TYPE";

/// The ignition as the engine's module tells it, which SDD's program asks for
/// beside its tables: whether an engine at rest was stopped by the system or
/// by the key.
pub const POWER_MODE: u16 = 0xDD06;

/// Whether that answer says that the ignition is off. SDD's catalogue names
/// the states of its lower five bits: from `Key out` to `Post ignition`.
pub fn is_ignition_off(answer: &[u8]) -> bool {
    answer.first().is_some_and(|state| state & 0x1F <= 5)
}

/// An identifier of the check as one that may be read (`ADR-0012`): SDD's
/// own program asks for it, and the catalogue of the module need not list it.
pub fn readable(identifier: u16) -> ReadableIdentifier {
    ReadableIdentifier {
        identifier,
        parameters: Vec::new(),
        evidence: Vec::new(),
        validation_state: ValidationState::SourceBacked,
        qualification: ReadableQualification::Vehicle,
    }
}

/// The words of the library as the interface takes them.
pub fn said(words: &Wording) -> ProcedureWording {
    wording(Some(words))
}

/// The check of one car, every part of it with the module it is read from.
#[derive(Clone, Debug, PartialEq)]
pub struct CarCheck {
    pub automatic: bool,
    pub conditions: Vec<(String, StopStartCondition)>,
    pub reasons: Vec<(String, StopStartReason)>,
    /// The lines its reasons stand in.
    pub rows: Vec<StopStartRow>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CheckOffer {
    /// SDD has none for this car.
    NoCheck,
    /// The library is of an edition from before the check: whether the car has
    /// one is not known.
    NotInData,
    /// Some of its engines have one: which it is has to be said.
    EngineNotStated,
    GearboxNotStated,
    Ready(Box<CarCheck>),
}

/// `years` are those the description of the car covers: the table goes by
/// the car's own year, which its number says; without one the car is of any
/// of them. `gearbox` is as the person named it, whether automatic: taken
/// where nothing the car says of itself settles it.
pub(crate) fn of_car(
    store: &KnowledgeStore,
    context: &VehicleContext,
    years: &[u16],
    mut car: CarQualifiers,
    number: Option<&VinDecodeSnapshot>,
    gearbox: Option<bool>,
) -> CheckOffer {
    let Some(parts) = parts(store) else {
        return CheckOffer::NotInData;
    };
    let number = number.filter(|decoded| decoded.valid);
    say_by_number(&mut car, context, number);
    if let Some(automatic) = gearbox.filter(|_| car.values(GEARBOX_QUALIFIER).len() != 1) {
        car.forget(GEARBOX_QUALIFIER);
        car.hold(
            GEARBOX_QUALIFIER,
            match automatic {
                true => "VAL_AUTO",
                false => "VAL_MANUAL",
            },
        );
    }
    let own_year = number.and_then(|decoded| decoded.model_year);
    let years = own_year.as_ref().map_or(years, std::slice::from_ref);
    let (mut holds, mut open) = (Vec::new(), Vec::new());
    for check in checks(store, context, years) {
        match car.offer(&parse_ways(&check.when)) {
            Offer::Holds => holds.push(check),
            Offer::Open(hangs_on) => open.push((hangs_on, check)),
            Offer::Fails => {}
        }
    }
    // Of two that answer for the car the one with more to say of it stood
    // first in the table: a line after a general one was never reached.
    holds.sort_by_key(|check| std::cmp::Reverse(check.when.matches('&').count()));
    let hangs_on: BTreeSet<&str> = open
        .iter()
        .flat_map(|(on, _)| on.iter().map(String::as_str))
        .collect();
    let chosen = match holds.into_iter().next() {
        Some(check) => check,
        None if open.is_empty() => return CheckOffer::NoCheck,
        // Cars of one gearbox only: nobody has to be asked for it.
        None if hangs_on.iter().all(|one| *one == GEARBOX_QUALIFIER) => {
            let kinds: BTreeSet<bool> = open.iter().map(|(_, check)| check.automatic).collect();
            if kinds.len() > 1 {
                return CheckOffer::GearboxNotStated;
            }
            open.swap_remove(0).1
        }
        None => return CheckOffer::EngineNotStated,
    };
    match put_together(store, context, chosen, parts) {
        Some(check) => CheckOffer::Ready(Box::new(check)),
        None => CheckOffer::NoCheck,
    }
}

/// The lines of the table for cars of this programme and of one of the years.
fn checks(store: &KnowledgeStore, context: &VehicleContext, years: &[u16]) -> Vec<StopStartCheck> {
    let Some(programme) = &context.vehicle_program else {
        return Vec::new();
    };
    let programme = KnowledgeEntity {
        kind: EntityKind::VehicleProgram,
        id: programme.clone(),
    };
    let of_a_year = |year: &u16| VehicleContext {
        model_year: Some(*year),
        ..context.clone()
    };
    let cars: Vec<VehicleContext> = match years.is_empty() {
        true => vec![context.clone()],
        false => years.iter().map(of_a_year).collect(),
    };
    store
        .records_about(&programme)
        .filter(|record| {
            cars.iter().any(|car| {
                record.applicability.resolve(car) != ApplicabilityResolution::NotApplicable
            })
        })
        .filter_map(|record| stated(record, STOP_START_CLAIM))
        .collect()
}

fn parts(store: &KnowledgeStore) -> Option<StopStartParts> {
    let every_car = KnowledgeEntity {
        kind: EntityKind::DiagnosticCapability,
        id: STOP_START_PARTS_ID.into(),
    };
    let mut records = store.records_about(&every_car);
    records.find_map(|record| stated(record, STOP_START_PARTS_CLAIM))
}

/// The parts of this check, each with the module of this car that answers for
/// it; nothing where the car's engine module is not among those known.
fn put_together(
    store: &KnowledgeStore,
    context: &VehicleContext,
    check: StopStartCheck,
    parts: StopStartParts,
) -> Option<CarCheck> {
    let mut modules: BTreeMap<String, String> = BTreeMap::new();
    for family in DiagnosticEnvironmentResolver::enumerate_ecu_families(store, context) {
        if family.resolution == ApplicabilityResolution::NotApplicable {
            continue;
        }
        for name in store.names_of_module(&family.ecu_family) {
            modules
                .entry(name)
                .or_insert_with(|| family.ecu_family.clone());
        }
    }
    let asked = |ids: &[String], id: &str| ids.iter().any(|one| one == id);
    let conditions: Vec<(String, StopStartCondition)> = parts
        .conditions
        .into_iter()
        .filter(|one| asked(&check.conditions, &one.id))
        .filter(|one| check.automatic || !one.automatic_only)
        .filter_map(|one| Some((modules.get(&one.module)?.clone(), one)))
        .collect();
    let reasons: Vec<(String, StopStartReason)> = parts
        .reasons
        .into_iter()
        .filter(|one| asked(&check.reasons, &one.id))
        .filter_map(|one| Some((modules.get(&one.module)?.clone(), one)))
        .collect();
    // Without the engine's own numbers there is no telling whether it stops.
    if conditions
        .iter()
        .filter(|(_, one)| one.role.is_some())
        .count()
        < 2
    {
        return None;
    }
    let mut rows = parts.rows;
    rows.retain(|row| reasons.iter().any(|(_, reason)| reason.row == row.id));
    Some(CarCheck {
        automatic: check.automatic,
        conditions,
        reasons,
        rows,
    })
}
