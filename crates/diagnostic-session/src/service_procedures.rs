//! SDD's service procedures of one car, to be read step by step
//! (`ADR-0051`).
//!
//! The library keeps every procedure whole, in words, with the conditions
//! SDD's menu offers it under (`sdd-ingest`'s `procedure`). Here the
//! conditions are held against what is known of this car, as those of its
//! resets are (`conditions`), and what is left is its list. Nothing of it is
//! run, and nothing in it says how it would be.

use crate::conditions::{self, CarQualifiers, Offer};
use app_contracts::{
    ProcedureAnswer, ProcedureOptionSummary, ProcedureStepBy, ProcedureStepKind,
    ProcedureStepSummary, ProcedureWording, ServiceProcedureList, ServiceProcedureSummary,
};
use knowledge::{
    Answer, ApplicabilityResolution, ClaimKey, EntityKind, KnowledgeEntity, KnowledgeStore,
    KnowledgeValue, ProcedureStep, ServiceProcedure, StepBy, StepKind, VehicleContext, Wording,
    SERVICE_PROCEDURE_CLAIM,
};
use std::collections::{BTreeMap, BTreeSet};

/// The car's procedures, and which of the numbers of SDD's menu is which.
#[derive(Default)]
pub(crate) struct Gathered {
    pub list: ServiceProcedureList,
    /// The number of a menu's item -> its place in the list.
    pub items: BTreeMap<String, usize>,
    /// The numbers of those that wait for the engine to be stated.
    pub waiting_items: BTreeSet<String>,
}

/// The procedures of the car described. One whose conditions the car fails
/// is not its own; one the engine decides waits for the engine to be stated,
/// for with several engines the list would hold each one's; one the
/// configuration decides is listed, and the list says so.
pub(crate) fn of_car(
    store: &KnowledgeStore,
    context: &VehicleContext,
    car: &CarQualifiers,
) -> Gathered {
    let mut all = Gathered::default();
    let Some(programme) = &context.vehicle_program else {
        return all;
    };
    let programme = KnowledgeEntity {
        kind: EntityKind::VehicleProgram,
        id: programme.clone(),
    };
    let mut waiting = BTreeSet::new();
    let mut found: Vec<ServiceProcedure> = Vec::new();
    for record in store.records_about(&programme) {
        let (ClaimKey::Custom { name }, KnowledgeValue::Text { value }) =
            (&record.key, &record.value)
        else {
            continue;
        };
        if name != SERVICE_PROCEDURE_CLAIM
            || record.applicability.resolve(context) == ApplicabilityResolution::NotApplicable
        {
            continue;
        }
        // An edition newer than this program may hold a step it has no words
        // for: such a procedure is not shown in part.
        let Ok(procedure) = serde_json::from_str::<ServiceProcedure>(value) else {
            continue;
        };
        if let Some(when) = &procedure.when {
            match offer(when, car) {
                Offer::Fails => continue,
                Offer::Open(qualifiers) if car.waits_for_the_engine(&qualifiers) => {
                    waiting.insert(procedure.title.eng);
                    all.waiting_items.extend(procedure.items);
                    continue;
                }
                Offer::Open(qualifiers) => {
                    all.list.by_configuration |= car.waits_for_configuration(&qualifiers);
                }
                Offer::Holds => {}
            }
        }
        // SDD's menu can hold one procedure under two headings.
        let known = found
            .iter()
            .position(|known| same_telling(known, &procedure));
        for item in &procedure.items {
            let place = known.unwrap_or(found.len());
            all.items.entry(item.clone()).or_insert(place);
        }
        if known.is_none() {
            all.list.procedures.push(summary(&record.id, &procedure));
            found.push(procedure);
        }
    }
    all.list.waiting_for_engine = u32::try_from(waiting.len()).unwrap_or(u32::MAX);
    all
}

/// A record that names conditions and none of them can be read is one
/// nothing can say holds.
fn offer(when: &str, car: &CarQualifiers) -> Offer {
    match conditions::parse_ways(when) {
        ways if ways.is_empty() => Offer::Fails,
        ways => car.offer(&ways),
    }
}

fn same_telling(one: &ServiceProcedure, other: &ServiceProcedure) -> bool {
    one.title == other.title
        && one.steps == other.steps
        && one.why == other.why
        && one.fails == other.fails
}

fn summary(id: &str, procedure: &ServiceProcedure) -> ServiceProcedureSummary {
    let mut ecu_families: Vec<String> = Vec::new();
    for step in procedure.every_step() {
        if let Some(block) = step
            .block
            .as_ref()
            .filter(|one| !ecu_families.contains(one))
        {
            ecu_families.push(block.clone());
        }
    }
    ServiceProcedureSummary {
        id: id.to_string(),
        title: wording(&procedure.title),
        group: wording(&procedure.group),
        ecu_families,
        length: u32::try_from(procedure.length()).unwrap_or(u32::MAX),
        why: wordings(&procedure.why),
        steps: steps(&procedure.steps),
        fails: wordings(&procedure.fails),
        many_fails: procedure.many_fails,
    }
}

fn wording(words: &Wording) -> ProcedureWording {
    ProcedureWording {
        eng: words.eng.clone(),
        rus: words.rus.clone(),
        ukr: words.ukr.clone(),
    }
}

fn wordings(lines: &[Wording]) -> Vec<ProcedureWording> {
    lines.iter().map(wording).collect()
}

fn steps(steps: &[ProcedureStep]) -> Vec<ProcedureStepSummary> {
    steps
        .iter()
        .map(|step| ProcedureStepSummary {
            by: match step.who {
                StepBy::You => ProcedureStepBy::You,
                StepBy::Block => ProcedureStepBy::Block,
                StepBy::Program => ProcedureStepBy::Program,
            },
            kind: kind(step.kind),
            ecu_family: step.block.clone(),
            seconds: step.seconds,
            volts: step.volts.clone(),
            protected: step.protected,
            routine: step.routine.clone(),
            text: wordings(&step.text),
            options: step
                .options
                .iter()
                .map(|option| ProcedureOptionSummary {
                    label: option.label.as_ref().map(wording),
                    answer: option.answer.map(|answer| match answer {
                        Answer::Yes => ProcedureAnswer::Yes,
                        Answer::No => ProcedureAnswer::No,
                    }),
                    steps: self::steps(&option.steps),
                })
                .collect(),
        })
        .collect()
}

fn kind(kind: StepKind) -> ProcedureStepKind {
    match kind {
        StepKind::IgnitionOn => ProcedureStepKind::IgnitionOn,
        StepKind::IgnitionOff => ProcedureStepKind::IgnitionOff,
        StepKind::EngineRun => ProcedureStepKind::EngineRun,
        StepKind::EngineOff => ProcedureStepKind::EngineOff,
        StepKind::GearPark => ProcedureStepKind::GearPark,
        StepKind::Voltage => ProcedureStepKind::Voltage,
        StepKind::ClearCodes => ProcedureStepKind::ClearCodes,
        StepKind::ReadCodes => ProcedureStepKind::ReadCodes,
        StepKind::Wait => ProcedureStepKind::Wait,
        StepKind::OneOf => ProcedureStepKind::OneOf,
        StepKind::Text => ProcedureStepKind::Text,
        StepKind::Choice => ProcedureStepKind::Choice,
        StepKind::Routine => ProcedureStepKind::Routine,
        StepKind::Output => ProcedureStepKind::Output,
        StepKind::Write => ProcedureStepKind::Write,
        StepKind::Read => ProcedureStepKind::Read,
        StepKind::Watch => ProcedureStepKind::Watch,
        StepKind::Restart => ProcedureStepKind::Restart,
        StepKind::Message => ProcedureStepKind::Message,
    }
}
