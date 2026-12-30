//! SDD's check of what the automatic gearbox has learned, for the car in hand
//! (`ADR-0057`), and what teaches a clutch that has learned too few times.
//!
//! Which cars have the check, and which of its kinds of gearbox, the menus of
//! their model-years say. Two of their conditions are met here in ways of
//! their own: a hybrid is told by its engine, and that the gearbox is an
//! automatic one by its module alone, for a manual one has none.
//!
//! The older six-speed gearboxes have a check of their own, for the wear of a
//! bush. It is looked for where the other is not to be had, and what teaches
//! such a gearbox hangs on the engine.

use crate::causes::say_by_number;
use crate::check_records::{module_named, of_the_programme, parts};
use crate::conditions::{parse_ways, CarQualifiers, Offer};
use app_contracts::VinDecodeSnapshot;
use knowledge::{
    GearboxCheck, GearboxDrive, GearboxParts, GearboxWearCheck, KnowledgeStore, VehicleContext,
    GEARBOX_CLAIM, GEARBOX_PARTS_CLAIM, GEARBOX_PARTS_ID, GEARBOX_WEAR_CLAIM,
    GEARBOX_WEAR_PARTS_CLAIM, GEARBOX_WEAR_PARTS_ID,
};
pub use knowledge::{
    GearboxClutch, GearboxKind, GearboxLesson, GearboxMeasure, GearboxMeasured, GearboxPlace,
    GearboxRange, GearboxReading, GearboxRole, GearboxShift, GearboxWay, GearboxWear,
};
use std::collections::BTreeSet;

const GEARBOX_QUALIFIER: &str = "CM_QUAL_TRANS_TYPE";

/// The gearbox of one car, with the module that answers for it.
#[derive(Clone, Debug, PartialEq)]
pub struct CarGearbox {
    pub ecu_family: String,
    /// The module that is asked for what the gearbox's own does not tell.
    pub other_family: Option<String>,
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
    let its = parts(store, GEARBOX_PARTS_ID, GEARBOX_PARTS_CLAIM);
    let Some(GearboxParts { kinds }) = its else {
        return GearboxOffer::NotInData;
    };
    say_by_number(&mut car, context, number.filter(|decoded| decoded.valid));
    match of_its_kinds(store, context, &car, kinds) {
        GearboxOffer::NoCheck => of_an_older(store, context, &car),
        offer => offer,
    }
}

/// Whether the ways of a menu's item hold for the car. One whose conditions
/// cannot be read holds for nobody.
pub(crate) fn holds(car: &CarQualifiers, when: Option<&str>) -> Offer {
    let ways = when.map(parse_ways);
    match ways.as_ref().is_some_and(Vec::is_empty) {
        true => Offer::Fails,
        false => car.offer(&ways.unwrap_or_default()),
    }
}

/// It hangs on nothing but that the gearbox is an automatic one, and that is
/// not waited for: a manual one has no module to ask.
pub(crate) fn is_presumed(offer: &Offer) -> bool {
    matches!(offer, Offer::Open(on) if on.iter().all(|one| one == GEARBOX_QUALIFIER))
}

/// None of the car's for certain, and `waits` where one of them may be.
fn none_of(context: &VehicleContext, waits: bool) -> GearboxOffer {
    // An engine that is stated and settles nothing is none of those SDD has
    // for these years.
    match waits && context.powertrain.is_none() {
        true => GearboxOffer::EngineNotStated,
        false => GearboxOffer::NoCheck,
    }
}

/// The check of what the gearbox has learned, by the kind the menus name.
fn of_its_kinds(
    store: &KnowledgeStore,
    context: &VehicleContext,
    car: &CarQualifiers,
    kinds: Vec<GearboxKind>,
) -> GearboxOffer {
    let (mut its, mut waits) = (None, false);
    let checks: Vec<GearboxCheck> = of_the_programme(store, context, GEARBOX_CLAIM);
    for check in checks {
        match holds(car, check.when.as_deref()) {
            Offer::Holds => its = Some(check.kind),
            offer if is_presumed(&offer) => its = its.or(Some(check.kind)),
            Offer::Open(_) => waits = true,
            Offer::Fails => {}
        }
    }
    match its {
        Some(kind) => ready(store, context, kinds.into_iter().find(|one| one.id == kind)),
        None => none_of(context, waits),
    }
}

/// The check of an older gearbox for wear, with the drive its engine has.
fn of_an_older(
    store: &KnowledgeStore,
    context: &VehicleContext,
    car: &CarQualifiers,
) -> GearboxOffer {
    let its = parts(store, GEARBOX_WEAR_PARTS_ID, GEARBOX_WEAR_PARTS_CLAIM);
    let Some(GearboxParts { kinds }) = its else {
        return GearboxOffer::NotInData;
    };
    let of = |when: Option<&str>| match holds(car, when) {
        offer if is_presumed(&offer) => Offer::Holds,
        offer => offer,
    };
    let mut waits = false;
    let checks: Vec<GearboxWearCheck> = of_the_programme(store, context, GEARBOX_WEAR_CLAIM);
    for check in checks {
        // A car of the same years with another gearbox is told by its engine.
        let except = check.except.as_deref();
        let is_anothers = except.map_or(Offer::Fails, |except| of(Some(except)));
        match (of(check.when.as_deref()), is_anothers) {
            (Offer::Holds, Offer::Fails) => {}
            (Offer::Fails, _) | (_, Offer::Holds) => continue,
            _ => {
                waits = true;
                continue;
            }
        }
        let (mut its, mut hangs) = (None, false);
        for drive in check.drives {
            match of(drive.when.as_deref()) {
                Offer::Holds => its = its.or(Some(drive)),
                Offer::Open(_) => hangs = true,
                Offer::Fails => {}
            }
        }
        if its.is_none() && hangs && context.powertrain.is_none() {
            waits = true;
            continue;
        }
        let kind = kinds.iter().find(|one| one.id == check.kind).cloned();
        return ready(store, context, kind.map(|kind| driven(kind, its)));
    }
    none_of(context, waits)
}

/// The kind with what teaches it on this car: nothing where SDD's menu has no
/// drive for it.
fn driven(mut kind: GearboxKind, drive: Option<GearboxDrive>) -> GearboxKind {
    let GearboxDrive { oil, lessons, .. } = drive.unwrap_or_default();
    let of_the_oil = |one: &&mut GearboxReading| one.role == GearboxRole::Oil;
    if let (Some(oil), Some(reading)) = (oil, kind.readings.iter_mut().find(of_the_oil)) {
        reading.identifier = oil;
    }
    kind.lessons = lessons;
    kind
}

fn ready(
    store: &KnowledgeStore,
    context: &VehicleContext,
    kind: Option<GearboxKind>,
) -> GearboxOffer {
    let of = |mut kind: GearboxKind| {
        let ecu_family = module_named(store, context, &kind.module)?;
        let mut others = kind.readings.iter().filter_map(|one| one.module.as_deref());
        let other_family = others
            .next()
            .and_then(|name| module_named(store, context, name));
        if other_family.is_none() {
            kind.readings.retain(|one| one.module.is_none());
        }
        Some(CarGearbox {
            ecu_family,
            other_family,
            kind,
        })
    };
    match kind.and_then(of) {
        Some(its) => GearboxOffer::Ready(Box::new(its)),
        None => GearboxOffer::NoCheck,
    }
}

/// Whether a worn bush brings this fault code, by its first two bytes: P0729
/// to P0735, P0783 and P2702 to P2704, as the maker's own public bulletins on
/// this wear have them (LTB00514NAS1 and JTB00305NAS1, April 2015).
pub fn is_of_the_wear(code: [u8; 3]) -> bool {
    matches!(
        u16::from_be_bytes([code[0], code[1]]),
        0x0729 | 0x0730..=0x0735 | 0x0783 | 0x2702..=0x2704
    )
}

/// What teaches the clutches that have learned fewer times than they must, as
/// far as one drive does: those one gear teaches while it is held, or all
/// those taught by the shifts from rest to the top and down to rest. The first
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
    let is_a_shift = |way: GearboxWay| {
        matches!(
            way,
            GearboxWay::ShiftUp | GearboxWay::RollDown | GearboxWay::Brake
        )
    };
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
