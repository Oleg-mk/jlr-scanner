//! SDD's two checks of the fluid a diesel's exhaust is cleaned with, for the
//! car in hand (`ADR-0059`).
//!
//! Which cars have them the menus of their model-years say, and what the tank
//! holds a table of SDD's says in the same words. Some of those words only the
//! car's configuration knows, and that is read when the person asks for it.
//! The check does not wait for it: an engine with no such tank refuses the one
//! request it is about, and has said so by that. Once the configuration has
//! been read it is gone by.

use crate::causes::say_by_number;
use crate::check_records::{module_named, of_the_programme, parts};
use crate::conditions::{parse_ways, CarQualifiers, Condition, Offer};
use app_contracts::VinDecodeSnapshot;
use knowledge::{
    AdBlueCheck, KnowledgeStore, VehicleContext, ADBLUE_CLAIM, ADBLUE_PARTS_CLAIM, ADBLUE_PARTS_ID,
};
pub use knowledge::{
    AdBlueCode, AdBlueDrive, AdBlueExcept, AdBlueFlag, AdBlueParts, AdBlueRange, AdBlueReading,
    AdBlueSays, AdBlueStored, AdBlueTank,
};

/// How a qualifier that is the car's year is named, and how it says one.
const A_YEAR: &str = "_YEAR";
const THE_YEAR: &str = "VAL_";

/// The checks of one car, with the module that answers for them.
#[derive(Clone, Debug, PartialEq)]
pub struct CarAdBlue {
    pub ecu_family: String,
    /// The request and the answer the module is diagnosed by, where they are
    /// where the standard has the engine's.
    pub identifiers: Option<(u32, u32)>,
    pub parts: AdBlueParts,
    pub tank: AdBlueTank,
    /// The larger tank it may have too.
    pub or_full: Option<f64>,
    pub has_drive: bool,
    pub except: Option<AdBlueExcept>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AdBlueOffer {
    /// SDD has none for this car.
    NoCheck,
    /// The library is of an edition from before the checks: whether the car
    /// has them is not known.
    NotInData,
    /// Some of its engines have them: which it is has to be said.
    EngineNotStated,
    Ready(Box<CarAdBlue>),
}

/// Whether something of SDD's is for this car.
enum Its {
    Yes,
    No,
    /// The engine has to be stated first.
    HangsOnTheEngine,
}

pub(crate) fn of_car(
    store: &KnowledgeStore,
    context: &VehicleContext,
    mut car: CarQualifiers,
    number: Option<&VinDecodeSnapshot>,
    identifiers: Option<(u32, u32)>,
) -> AdBlueOffer {
    let its: Option<AdBlueParts> = parts(store, ADBLUE_PARTS_ID, ADBLUE_PARTS_CLAIM);
    let Some(parts) = its else {
        return AdBlueOffer::NotInData;
    };
    let number = number.filter(|decoded| decoded.valid);
    say_by_number(&mut car, context, number);
    let year = number.and_then(|decoded| decoded.model_year);
    let mut waits = false;
    let checks: Vec<AdBlueCheck> = of_the_programme(store, context, ADBLUE_CLAIM);
    for check in checks {
        let drive = check.drive.as_ref();
        for when in [&check.when, &drive.and_then(|one| one.when.clone())] {
            say_the_year(&mut car, year, when.as_deref());
        }
        let of = |when: Option<&str>| is_its(&car, context, when);
        match of(check.when.as_deref()) {
            Its::Yes => {}
            Its::No => continue,
            Its::HangsOnTheEngine => {
                waits = true;
                continue;
            }
        }
        // Of two it may have the smaller is gone by: that one is never filled
        // over its brim.
        let is_its_own = |tank: &AdBlueTank| !matches!(of(tank.when.as_deref()), Its::No);
        let mut tanks: Vec<_> = check.tanks.iter().filter(|one| is_its_own(one)).collect();
        tanks.sort_by(|one, other| one.full.total_cmp(&other.full));
        let (Some(tank), Some(ecu_family)) =
            (tanks.first(), module_named(store, context, &parts.module))
        else {
            continue;
        };
        let largest = tanks.last().map(|one| one.full);
        return AdBlueOffer::Ready(Box::new(CarAdBlue {
            ecu_family,
            identifiers,
            or_full: largest.filter(|largest| *largest > tank.full),
            tank: (*tank).clone(),
            has_drive: drive.is_some_and(|one| matches!(of(one.when.as_deref()), Its::Yes)),
            except: check.except,
            parts,
        }));
    }
    match waits {
        true => AdBlueOffer::EngineNotStated,
        false => AdBlueOffer::NoCheck,
    }
}

fn is_its(car: &CarQualifiers, context: &VehicleContext, when: Option<&str>) -> Its {
    let ways = when.map(parse_ways);
    // Conditions that cannot be read hold for nobody.
    if ways.as_ref().is_some_and(Vec::is_empty) {
        return Its::No;
    }
    match car.offer(&ways.unwrap_or_default()) {
        Offer::Holds => Its::Yes,
        Offer::Fails => Its::No,
        // An engine that is stated and settles nothing is none of those SDD
        // has for these years.
        Offer::Open(on) if car.waits_for_the_engine(&on) => match context.powertrain {
            Some(_) => Its::No,
            None => Its::HangsOnTheEngine,
        },
        Offer::Open(_) => Its::Yes,
    }
}

/// A menu may ask for the year itself, by a word of the configuration's. The
/// car's number says that too.
fn say_the_year(car: &mut CarQualifiers, year: Option<u16>, when: Option<&str>) {
    let Some(year) = year else { return };
    let is_a_year = |one: &Condition| {
        let said = one.value.strip_prefix(THE_YEAR);
        one.qualifier.ends_with(A_YEAR) && said.is_some_and(|said| said.parse::<u16>().is_ok())
    };
    let ways = when.map(parse_ways).unwrap_or_default();
    for asked in ways.iter().flatten().filter(|one| is_a_year(one)) {
        if car.values(&asked.qualifier).is_empty() {
            car.hold(&asked.qualifier, &format!("{THE_YEAR}{year}"));
        }
    }
}

// ------------------------------------------------------------- the answers

/// The number, and whether anything but noughts was written there.
pub fn read(reading: &AdBlueReading, answer: &[u8]) -> Option<(f64, bool)> {
    let at = usize::from(reading.at);
    let bytes = answer.get(at..at + usize::from(reading.length))?;
    let whole = bytes
        .iter()
        .fold(0i64, |number, byte| number << 8 | i64::from(*byte));
    let range = 1i64 << (8 * bytes.len());
    let number = match reading.signed && whole >= range / 2 {
        true => whole - range,
        false => whole,
    };
    Some((number as f64 * reading.scale + reading.offset, whole != 0))
}

pub fn is_so(flag: &AdBlueFlag, answer: &[u8]) -> Option<bool> {
    let at = usize::from(flag.at);
    let bytes = answer.get(at..at + flag.is.len())?;
    Some(bytes == flag.is)
}

/// How much ammonia is right in a catalyst as warm as this: none where it is
/// too hot for any.
pub fn stored_at(drive: &AdBlueDrive, catalyst: f64) -> Option<AdBlueRange> {
    let its = drive.stored.iter().find(|one| catalyst <= one.to)?;
    Some(AdBlueRange {
        min: its.min,
        max: its.max,
    })
}

/// The parts of the map where both are right, the coldest first, each from one
/// temperature to another.
pub fn zone(drive: &AdBlueDrive) -> Vec<([f64; 2], AdBlueRange)> {
    let AdBlueRange { min, max } = drive.wanted;
    let mut from = min;
    let mut parts = Vec::new();
    for one in drive.stored.iter().filter(|one| one.to > min) {
        let to = one.to.min(max);
        if to > from {
            let stored = AdBlueRange {
                min: one.min,
                max: one.max,
            };
            parts.push(([from, to], stored));
        }
        from = to;
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_read_with_its_sign_and_nothing_out_of_a_short_answer() {
        let reading = AdBlueReading {
            identifier: 1,
            at: 1,
            length: 2,
            signed: true,
            scale: 0.5,
            offset: 1.0,
        };
        assert_eq!(read(&reading, &[9, 0xFF, 0xF6]), Some((-4.0, true)));
        assert_eq!(read(&reading, &[9, 0, 0, 7]), Some((1.0, false)));
        assert_eq!(read(&reading, &[9, 0]), None);
        let unsigned = AdBlueReading {
            signed: false,
            ..reading
        };
        assert_eq!(read(&unsigned, &[9, 0xFF, 0xFE]), Some((32_768.0, true)));
    }

    #[test]
    fn the_map_begins_and_ends_where_the_catalyst_is_warm_enough() {
        let flag = AdBlueFlag {
            identifier: 1,
            at: 0,
            is: vec![1],
        };
        let reading = AdBlueReading {
            identifier: 1,
            at: 0,
            length: 1,
            signed: false,
            scale: 1.0,
            offset: 0.0,
        };
        let stored = [(200.0, 3.0), (230.0, 2.0), (260.0, 1.0), (330.0, 0.5)];
        let drive = AdBlueDrive {
            catalyst: reading.clone(),
            ammonia: reading,
            pressure: flag.clone(),
            sensors: flag.clone(),
            ordinary: flag.clone(),
            storing: flag,
            wanted: AdBlueRange {
                min: 210.0,
                max: 300.0,
            },
            warm_from: 150.0,
            stored: stored
                .map(|(to, min)| AdBlueStored { to, min, max: 4.0 })
                .into(),
            minutes: 7,
        };
        let its = zone(&drive).into_iter();
        let its: Vec<_> = its.map(|(range, stored)| (range, stored.min)).collect();
        assert_eq!(
            its,
            [
                ([210.0, 230.0], 2.0),
                ([230.0, 260.0], 1.0),
                ([260.0, 300.0], 0.5)
            ]
        );
        assert_eq!(stored_at(&drive, 230.0).map(|one| one.min), Some(2.0));
        assert_eq!(stored_at(&drive, 331.0), None);
    }
}
