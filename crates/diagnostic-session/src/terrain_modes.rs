//! How far and how long the car in hand was driven in each of its modes for
//! rough ground (`ADR-0068`).
//!
//! Which cars are asked SDD's menus say, and which module of theirs counts, the
//! modules' own lists of numbers. What is counted is the module's word. Only
//! what its times are in SDD says in two ways: its list has seconds, and its
//! program tenths of them. The car itself tells which holds: by the one word
//! it was driven as cars are, by the other ten times as fast or as slow.

use crate::causes::say_by_number;
use crate::check_records::{module_named, of_the_programme, parts};
use crate::conditions::{parse_ways, CarQualifiers, Offer};
use crate::live_list;
use app_contracts::{TerrainMode, VinDecodeSnapshot};
use knowledge::{
    self as data, KnowledgeStore, TerrainModesCheck, VehicleContext, TERRAIN_MODES_CLAIM,
    TERRAIN_MODES_PARTS_CLAIM, TERRAIN_MODES_PARTS_ID,
};
pub use knowledge::{TerrainModeNumbers, TerrainModesParts};

/// The average speed of a car on its roads in km/h, with all the standing at
/// lights: no car's is less, and none's more. One is less than ten times the
/// other, so that of the two words for a time only one can hold.
const SLOWEST: f64 = 12.0;
const FASTEST: f64 = 100.0;
/// After fewer kilometres than these nothing is said of it.
const ENOUGH: u32 = 20;
/// No car has gone farther.
const FARTHEST: u32 = 2_000_000;

/// What one car is asked for, and the module that counts it.
#[derive(Clone, Debug, PartialEq)]
pub struct CarTerrainModes {
    pub ecu_family: String,
    /// Of the modes those of this car alone, the road first.
    pub parts: TerrainModesParts,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TerrainModesOffer {
    /// SDD asks no module of this car, or nobody knows which.
    NoCheck,
    /// The library is of an edition from before it: whether the car counts is
    /// not known.
    NotInData,
    Ready(Box<CarTerrainModes>),
}

pub(crate) fn of_car(
    store: &KnowledgeStore,
    context: &VehicleContext,
    mut car: CarQualifiers,
    number: Option<&VinDecodeSnapshot>,
) -> TerrainModesOffer {
    let its: Option<TerrainModesParts> =
        parts(store, TERRAIN_MODES_PARTS_ID, TERRAIN_MODES_PARTS_CLAIM);
    let Some(mut parts) = its else {
        return TerrainModesOffer::NotInData;
    };
    say_by_number(&mut car, context, number.filter(|decoded| decoded.valid));
    let checks: Vec<TerrainModesCheck> = of_the_programme(store, context, TERRAIN_MODES_CLAIM);
    // What is not known of the car closes nothing: the module answers for
    // itself. One whose conditions cannot be read holds for nobody.
    let check = checks.into_iter().find(|check| {
        let ways = check.when.as_deref().map(parse_ways);
        let is_unread = ways.as_ref().is_some_and(Vec::is_empty);
        !is_unread && car.offer(&ways.unwrap_or_default()) != Offer::Fails
    });
    let Some(check) = check else {
        return TerrainModesOffer::NoCheck;
    };
    parts.modes.sort_by_key(|one| one.mode);
    for name in &parts.modules {
        let Some(ecu_family) = module_named(store, context, name) else {
            continue;
        };
        let has = live_list::identifiers(store, context, &car, &ecu_family);
        let modes: Vec<TerrainModeNumbers> = parts
            .modes
            .iter()
            .filter(|one| !check.without.contains(&one.mode))
            .filter(|one| has.contains(&one.time) && has.contains(&one.distance))
            .copied()
            .collect();
        if modes
            .first()
            .is_some_and(|one| one.mode == data::TerrainMode::Standard)
        {
            parts.modes = modes;
            return TerrainModesOffer::Ready(Box::new(CarTerrainModes { ecu_family, parts }));
        }
    }
    TerrainModesOffer::NoCheck
}

pub fn mode(one: data::TerrainMode) -> TerrainMode {
    use data::TerrainMode as Of;
    match one {
        Of::Standard => TerrainMode::Standard,
        Of::GrassGravelSnow => TerrainMode::GrassGravelSnow,
        Of::MudRuts => TerrainMode::MudRuts,
        Of::Sand => TerrainMode::Sand,
        Of::RockCrawl => TerrainMode::RockCrawl,
        Of::Dynamic => TerrainMode::Dynamic,
    }
}

// ------------------------------------------------------------ the numbers

/// What a module has answered for one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counted {
    So(u32),
    /// Nothing is counted there.
    Nothing,
    /// It is no such number.
    Unclear,
}

/// A distance, in whole kilometres.
pub fn distance(parts: &TerrainModesParts, answer: &[u8]) -> Counted {
    match number(parts.distance_length, answer) {
        Counted::So(km) if km > FARTHEST => Counted::Unclear,
        counted => counted,
    }
}

/// A time, in what the module counts it in.
pub fn time(parts: &TerrainModesParts, answer: &[u8]) -> Counted {
    number(parts.time_length, answer)
}

fn number(length: u8, answer: &[u8]) -> Counted {
    if answer.len() != usize::from(length) {
        return Counted::Unclear;
    }
    if answer.iter().all(|byte| *byte == 0xFF) {
        return Counted::Nothing;
    }
    let highest_first = answer.iter().map(|byte| u32::from(*byte));
    Counted::So(highest_first.fold(0, |number, byte| number << 8 | byte))
}

/// How many seconds one of this module's times is, by how far it was driven on
/// the road and in what time; nothing where neither word gives the speed of a
/// car, or it has hardly been driven.
pub fn seconds_in_one(parts: &TerrainModesParts, km: u32, time: u32) -> Option<f64> {
    if km < ENOUGH || time == 0 {
        return None;
    }
    parts.seconds.iter().copied().find(|seconds| {
        let hours = f64::from(time) * seconds / 3600.0;
        (SLOWEST..=FASTEST).contains(&(f64::from(km) / hours))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parts() -> TerrainModesParts {
        serde_json::from_value(json!({
            "modules": ["GROUND"],
            "modes": [{ "mode": "STANDARD", "time": 1, "distance": 2 }],
            "time_length": 4,
            "distance_length": 3,
            "seconds": [0.1, 1.0],
        }))
        .unwrap()
    }

    #[test]
    fn a_distance_is_the_modules_own_number_or_none() {
        let its = |answer: &[u8]| distance(&parts(), answer);
        assert_eq!(its(&[0x01, 0xCB, 0x9C]), Counted::So(117_660));
        assert_eq!(its(&[0, 0, 0]), Counted::So(0));
        assert_eq!(its(&[0xFF; 3]), Counted::Nothing);
        // So far has no car gone, and so many bytes has no distance.
        assert_eq!(its(&[0x7F, 0xFF, 0xFF]), Counted::Unclear);
        assert_eq!(its(&[0, 0, 0, 1]), Counted::Unclear);
        assert_eq!(its(&[]), Counted::Unclear);
        assert_eq!(
            time(&parts(), &[0xFF, 0xFF, 0xFF, 0xFE]),
            Counted::So(u32::MAX - 1)
        );
    }

    #[test]
    fn the_cars_own_speed_says_what_a_time_is_counted_in() {
        // 117,660 km in 2,400 hours are 49 km/h.
        let hours = 2_400 * 3_600;
        let its = |km: u32, time: u32| seconds_in_one(&parts(), km, time);
        assert_eq!(its(117_660, 10 * hours), Some(0.1));
        assert_eq!(its(117_660, hours), Some(1.0));
        // By either word it was driven as no car is.
        assert_eq!(its(117_660, hours / 100), None);
        assert_eq!(its(117_660, 1_000 * hours.min(4_000_000)), None);
        assert_eq!(its(117_660, 0), None);
        // Hardly driven: a morning in the yard tells nothing.
        assert_eq!(its(19, 36_000), None);
    }
}
