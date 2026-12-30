//! SDD's check of whether every gear of the automatic gearbox engages and
//! holds, for the car in hand (`ADR-0057`, amended on 2026-12-30).
//!
//! Which cars have it the menus of their model-years say, on the one condition
//! that the gearbox is an automatic one: that is presumed here as it is for
//! what the gearbox has learned.

use crate::causes::say_by_number;
use crate::check_records::{module_named, of_the_programme, parts};
use crate::conditions::{CarQualifiers, Offer};
use crate::gearbox::{holds, is_presumed, GearboxRole};
use app_contracts::VinDecodeSnapshot;
pub use knowledge::{GearsCheck, GearsMode, GearsParts, GearsPlace};
use knowledge::{KnowledgeStore, VehicleContext, GEARS_CLAIM, GEARS_PARTS_CLAIM, GEARS_PARTS_ID};

/// The gears of one car, with the modules that answer for them.
#[derive(Clone, Debug, PartialEq)]
pub struct CarGears {
    pub ecu_family: String,
    /// The engine's module, for its revs, and the gear lever's, for the mode:
    /// none where the car's data has no such module.
    pub engine_family: Option<String>,
    pub lever_family: Option<String>,
    pub parts: GearsParts,
}

/// None where SDD has no such check for the car, or the library is of an
/// edition from before it.
pub(crate) fn of_car(
    store: &KnowledgeStore,
    context: &VehicleContext,
    mut car: CarQualifiers,
    number: Option<&VinDecodeSnapshot>,
) -> Option<CarGears> {
    let parts: GearsParts = parts(store, GEARS_PARTS_ID, GEARS_PARTS_CLAIM)?;
    say_by_number(&mut car, context, number.filter(|decoded| decoded.valid));
    let checks: Vec<GearsCheck> = of_the_programme(store, context, GEARS_CLAIM);
    let is_its = |check: &GearsCheck| {
        let offer = holds(&car, check.when.as_deref());
        matches!(offer, Offer::Holds) || is_presumed(&offer)
    };
    if !checks.iter().any(is_its) {
        return None;
    }
    let of = |name: &str| module_named(store, context, name);
    let mut readings = parts.readings.iter();
    let revs = readings.find(|one| one.role == GearboxRole::EngineSpeed);
    Some(CarGears {
        ecu_family: of(&parts.module)?,
        engine_family: of(revs
            .and_then(|one| one.module.as_deref())
            .unwrap_or(&parts.module)),
        lever_family: of(&parts.mode.module),
        parts,
    })
}

/// The clutches that hold a gear closed, of those the gearbox's module keeps
/// what they have learned of. SDD's check does not say them: they stand in the
/// public description of this gearbox (the ZF 9HP, English Wikipedia), and the
/// gears SDD teaches each of the clutches in agree with it. The places of the
/// lever that drive nothing have none.
pub fn clutches_of(place: &str) -> &'static [&'static str] {
    match place {
        "R" => &["B", "D"],
        "1" => &["D"],
        "2" => &["C"],
        "3" => &["B"],
        "4" => &["E"],
        "5" => &["B", "E"],
        _ => &[],
    }
}
