//! SDD's check of what the automatic gearbox has learned, for the car in hand
//! (`ADR-0057`), and what teaches a clutch that has learned too few times.
//!
//! Which cars have the check, and which of its kinds of gearbox, the menus of
//! their model-years say. Two of their conditions are met here in ways of
//! their own: a hybrid is told by its engine, and that the gearbox is an
//! automatic one by its module alone, for a manual one has none.

use crate::causes::{say_by_number, stated};
use crate::conditions::{parse_ways, CarQualifiers, Offer};
use app_contracts::VinDecodeSnapshot;
use diagnostic_environment::DiagnosticEnvironmentResolver;
use knowledge::{
    ApplicabilityResolution, EntityKind, GearboxCheck, GearboxParts, KnowledgeEntity,
    KnowledgeStore, VehicleContext, GEARBOX_CLAIM, GEARBOX_PARTS_CLAIM, GEARBOX_PARTS_ID,
};
pub use knowledge::{
    GearboxClutch, GearboxKind, GearboxLesson, GearboxMeasure, GearboxMeasured, GearboxPlace,
    GearboxRange, GearboxReading, GearboxRole, GearboxWay,
};
use std::collections::BTreeSet;

const GEARBOX_QUALIFIER: &str = "CM_QUAL_TRANS_TYPE";

/// The gearbox of one car, with the module that answers for it.
#[derive(Clone, Debug, PartialEq)]
pub struct CarGearbox {
    pub ecu_family: String,
    pub kind: GearboxKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GearboxOffer {
    /// SDD has none for this car.
    NoCheck,
    /// The library is of an edition from before the check: whether the car has
    /// one is not known.
    NotInData,
    /// Some of its engines have one: which it is has to be said.
    EngineNotStated,
    Ready(Box<CarGearbox>),
}

pub(crate) fn of_car(
    store: &KnowledgeStore,
    context: &VehicleContext,
    mut car: CarQualifiers,
    number: Option<&VinDecodeSnapshot>,
) -> GearboxOffer {
    let Some(parts) = parts(store) else {
        return GearboxOffer::NotInData;
    };
    say_by_number(&mut car, context, number.filter(|decoded| decoded.valid));
    let (mut its, mut waits) = (None, false);
    for check in checks(store, context) {
        let ways = check.when.as_deref().map(parse_ways);
        // One whose conditions cannot be read holds for nobody.
        if ways.as_ref().is_some_and(Vec::is_empty) {
            continue;
        }
        match car.offer(&ways.unwrap_or_default()) {
            Offer::Holds => its = Some(check.kind),
            Offer::Open(on) if on.iter().all(|one| one == GEARBOX_QUALIFIER) => {
                its = its.or(Some(check.kind));
            }
            Offer::Open(_) => waits = true,
            Offer::Fails => {}
        }
    }
    let Some(kind) = its else {
        // An engine that is stated and settles nothing is none of those SDD
        // has for these years.
        return match waits && context.powertrain.is_none() {
            true => GearboxOffer::EngineNotStated,
            false => GearboxOffer::NoCheck,
        };
    };
    let kind = parts.kinds.into_iter().find(|one| one.id == kind);
    kind.and_then(|kind| {
        let ecu_family = module_named(store, context, &kind.module)?;
        Some(GearboxOffer::Ready(Box::new(CarGearbox {
            ecu_family,
            kind,
        })))
    })
    .unwrap_or(GearboxOffer::NoCheck)
}

fn parts(store: &KnowledgeStore) -> Option<GearboxParts> {
    let every_car = KnowledgeEntity {
        kind: EntityKind::DiagnosticCapability,
        id: GEARBOX_PARTS_ID.into(),
    };
    let mut records = store.records_about(&every_car);
    records.find_map(|record| stated(record, GEARBOX_PARTS_CLAIM))
}

fn checks(store: &KnowledgeStore, context: &VehicleContext) -> Vec<GearboxCheck> {
    let Some(programme) = &context.vehicle_program else {
        return Vec::new();
    };
    let programme = KnowledgeEntity {
        kind: EntityKind::VehicleProgram,
        id: programme.clone(),
    };
    store
        .records_about(&programme)
        .filter(|record| {
            record.applicability.resolve(context) != ApplicabilityResolution::NotApplicable
        })
        .filter_map(|record| stated(record, GEARBOX_CLAIM))
        .collect()
}

/// The module of this car SDD calls by this name.
fn module_named(store: &KnowledgeStore, context: &VehicleContext, name: &str) -> Option<String> {
    DiagnosticEnvironmentResolver::enumerate_ecu_families(store, context)
        .into_iter()
        .filter(|family| family.resolution != ApplicabilityResolution::NotApplicable)
        .map(|family| family.ecu_family)
        .find(|family| {
            let mut names = store.names_of_module(family).into_iter();
            names.any(|one| one == name)
        })
}

/// What teaches the clutches that have learned fewer times than they must, as
/// far as one drive does: those one gear teaches while it is held, or all
/// those taught by the shifts from rest to the top and down again. The first
/// lesson of the kind's own order comes first; `learned` says how many times a
/// clutch has, where its module has told.
pub fn next_lessons(
    kind: &GearboxKind,
    learned: impl Fn(&str, GearboxMeasured) -> Option<i32>,
) -> Vec<&GearboxLesson> {
    let is_wanted = |lesson: &GearboxLesson| {
        learned(&lesson.clutch, lesson.measure)
            .is_some_and(|times| times < i32::from(kind.learned_from))
    };
    let is_a_shift = |way: GearboxWay| matches!(way, GearboxWay::ShiftUp | GearboxWay::RollDown);
    let Some(first) = kind.lessons.iter().find(|lesson| is_wanted(lesson)) else {
        return Vec::new();
    };
    let mut taught = BTreeSet::new();
    kind.lessons
        .iter()
        .filter(|one| one.measure == first.measure && is_wanted(one))
        .filter(|one| match is_a_shift(first.way) {
            true => is_a_shift(one.way),
            false => one.way == first.way && one.gear == first.gear,
        })
        .filter(|one| taught.insert(&one.clutch))
        .collect()
}

/// The lesson of another gear for the clutch of this one, where this is slow.
pub fn instead_of<'a>(kind: &'a GearboxKind, slow: &GearboxLesson) -> Option<&'a GearboxLesson> {
    kind.lessons.iter().find(|one| {
        one.measure == slow.measure && one.clutch == slow.clutch && one.gear != slow.gear
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn kind() -> GearboxKind {
        let range = json!({ "min": 1.0, "max": 2.0 });
        let lesson = |measure: &str, clutch: &str, way: &str, gear: u8| json!({ "measure": measure, "clutch": clutch, "way": way, "gear": gear, "revs": range });
        serde_json::from_value(json!({
            "id": "1", "module": "TCM", "clutches": [], "learned_from": 3, "readings": [], "places": [], "oil": range,
            "time": { "identifier": 1, "learned": 2, "unit": "ms", "scale": range },
            "pressure": { "identifier": 3, "learned": 4, "unit": "mbar", "scale": range },
            "lessons": [
                lesson("TIME", "E", "HOLD", 7), lesson("TIME", "C", "HOLD", 4), lesson("TIME", "C", "HOLD", 8),
                lesson("TIME", "B", "HOLD", 7), lesson("PRESSURE", "E", "SHIFT_UP", 1), lesson("PRESSURE", "B", "ROLL_DOWN", 6),
            ],
        }))
        .unwrap()
    }

    /// The clutches taught and the gear of the first of them.
    fn taught(time: [i32; 3], pressure: [i32; 3]) -> (String, u8) {
        let kind = kind();
        let lessons = next_lessons(&kind, |clutch, measure| {
            let of = match measure {
                GearboxMeasured::Time => time,
                GearboxMeasured::Pressure => pressure,
            };
            "BCE".find(clutch).map(|at| of[at])
        });
        let clutches = lessons.iter().map(|one| one.clutch.as_str()).collect();
        (clutches, lessons.first().map_or(0, |one| one.gear))
    }

    #[test]
    fn one_gear_teaches_all_it_can_before_the_next_and_the_time_before_the_pressure() {
        assert_eq!(taught([0, 0, 2], [0, 0, 0]), ("EB".into(), 7));
        assert_eq!(taught([1, 0, 3], [0, 0, 0]), ("C".into(), 4));
        assert_eq!(taught([1, 3, 3], [0, 0, 0]), ("B".into(), 7));
        assert_eq!(taught([3, 3, 3], [0, 0, 0]), ("EB".into(), 1));
        assert_eq!(taught([3, 3, 3], [2, 9, 5]), ("B".into(), 6));
        assert_eq!(taught([3, 3, 3], [3, 0, 3]), (String::new(), 0));
    }

    #[test]
    fn a_clutch_slow_to_learn_in_one_gear_has_another() {
        let kind = kind();
        let other = |at: usize| instead_of(&kind, &kind.lessons[at]).map(|one| one.gear);
        assert_eq!((other(0), other(1)), (None, Some(8)));
    }
}
