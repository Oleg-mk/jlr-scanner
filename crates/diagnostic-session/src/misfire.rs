//! How the cylinders of the car in hand stand, and under which number its
//! engine's module counts the misfires of each (`ADR-0056`).
//!
//! SDD's list of cars says it of every engine SDD has its check for, and of
//! no other: how many cylinders, in a row or in two banks, along the car or
//! across it, which of them is the first, and which monitor of the standard
//! (SAE J1979, service 06) is whose. On most engines the monitors go in the
//! cylinders' order; on some of the 2.0-litre petrol ones they do not, and
//! whoever takes them in order there looks at the neighbour.

use crate::conditions::CarQualifiers;

const NUMBER: &str = "NUM_CYLINDERS";
const FORMATION: &str = "CYL_FORMATION";
const DIRECTION: &str = "CYL_DIRECTION";
const NUMBERING: &str = "CYL_NUMBERING";
const MONITORS: &str = "CYLINDER_TO_MONITOR_ID_MAPPING";

/// The monitors the standard has for the misfires of single cylinders.
const FIRST_MONITOR: u8 = 0xA2;
const LAST_MONITOR: u8 = 0xAD;

/// The cylinders of one engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cylinders {
    /// The monitor of each cylinder, the first cylinder's first.
    pub monitors: Vec<u8>,
    /// Their numbers as they stand seen from above, the front of the car at
    /// the bottom: two to a row where the engine has two banks, one where it
    /// lies along the car, all in one row where it lies across.
    pub rows: Vec<Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CylinderOffer {
    /// SDD has no such check for this engine, or its list of cars leaves this
    /// year of the model out.
    NoCheck,
    /// The library knows nothing of any engine of this car: it is older than
    /// SDD's list of cars in it.
    NotInData,
    /// Which of the engines the car has decides it, and is not said.
    EngineNotStated,
    Ready(Cylinders),
}

/// What SDD's list of cars says of the cylinders of this one.
pub fn of_car(car: &CarQualifiers) -> CylinderOffer {
    if !car.is_of_the_list() {
        return CylinderOffer::NotInData;
    }
    let said = [NUMBER, FORMATION, DIRECTION, NUMBERING, MONITORS].map(|one| car.settled(one));
    if said.iter().any(Result::is_err) {
        return CylinderOffer::EngineNotStated;
    }
    let [number, formation, direction, numbering, monitors] = said.map(|one| one.ok().flatten());
    put_together(number, formation, direction, numbering, monitors)
        .map_or(CylinderOffer::NoCheck, CylinderOffer::Ready)
}

/// Whose misfires a monitor of single cylinders counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountsFor {
    /// The list says nothing of it: the monitors go in the cylinders' order.
    AsTheStandardHasIt,
    Cylinder(u8),
    /// It is another cylinder's on another of the engines this car may have.
    HangsOnTheEngine,
}

pub fn counts_for(car: &CarQualifiers, monitor: u8) -> CountsFor {
    let Ok(listed) = car.settled(MONITORS) else {
        return CountsFor::HangsOnTheEngine;
    };
    let place = listed
        .and_then(monitors_of)
        .and_then(|its| its.iter().position(|one| *one == monitor));
    place.map_or(CountsFor::AsTheStandardHasIt, |place| {
        CountsFor::Cylinder(place as u8 + 1)
    })
}

/// The monitors as the list writes them; nothing where one of them is no
/// cylinder's, or is there twice.
fn monitors_of(listed: &str) -> Option<Vec<u8>> {
    let mut monitors = Vec::new();
    for one in listed.split(',') {
        let one = u8::from_str_radix(one.trim(), 16).ok()?;
        let is_a_cylinders = (FIRST_MONITOR..=LAST_MONITOR).contains(&one);
        if !is_a_cylinders || monitors.contains(&one) {
            return None;
        }
        monitors.push(one);
    }
    Some(monitors)
}

/// Nothing where one of its words is none of those SDD has: a cylinder shown
/// in the wrong place is worse than none.
fn put_together(
    number: Option<&str>,
    formation: Option<&str>,
    direction: Option<&str>,
    numbering: Option<&str>,
    monitors: Option<&str>,
) -> Option<Cylinders> {
    let number: u8 = number?.trim().parse().ok()?;
    let in_order = FIRST_MONITOR..=LAST_MONITOR;
    if number == 0 || usize::from(number) > in_order.len() {
        return None;
    }
    let half = number / 2;
    let is_in_two_banks = match formation? {
        "V" if number % 2 == 0 => true,
        "I" => false,
        _ => return None,
    };
    let rows = match (is_in_two_banks, direction?, numbering?) {
        // Two banks: numbered in turn by one numbering, bank after bank by
        // the other.
        (true, "L", "I") => (1..=half)
            .rev()
            .map(|at| vec![2 * at - 1, 2 * at])
            .collect(),
        (true, "L", "D") => (1..=half).rev().map(|at| vec![at, half + at]).collect(),
        (false, "L", _) => (1..=number).rev().map(|at| vec![at]).collect(),
        (false, "T", _) => vec![(1..=number).collect()],
        _ => return None,
    };
    let monitors = match monitors {
        None => in_order.take(usize::from(number)).collect(),
        Some(listed) => monitors_of(listed)?,
    };
    (monitors.len() == usize::from(number)).then_some(Cylinders { monitors, rows })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine(said: &[(&str, &str)]) -> CarQualifiers {
        let mut car = CarQualifiers::default();
        car.hold_none_of_a_variant("CM_ENGINE_SUB_TYPE");
        for (qualifier, value) in said {
            car.hold_of_a_variant(qualifier, value);
        }
        car
    }

    fn of(number: &str, formation: &str, direction: &str, numbering: &str) -> CarQualifiers {
        engine(&[
            (NUMBER, number),
            (FORMATION, formation),
            (DIRECTION, direction),
            (NUMBERING, numbering),
        ])
    }

    fn rows(car: &CarQualifiers) -> Vec<Vec<u8>> {
        match of_car(car) {
            CylinderOffer::Ready(cylinders) => cylinders.rows,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn every_engine_of_sdds_list_stands_as_its_picture_has_it() {
        let eight = |numbering| rows(&of("8", "V", "L", numbering));
        assert_eq!(eight("I"), [[7, 8], [5, 6], [3, 4], [1, 2]]);
        assert_eq!(eight("D"), [[4, 8], [3, 7], [2, 6], [1, 5]]);
        assert_eq!(rows(&of("6", "V", "L", "D")), [[3, 6], [2, 5], [1, 4]]);
        assert_eq!(rows(&of("4", "I", "L", "D")), [[4], [3], [2], [1]]);
        assert_eq!(rows(&of("6", "I", "T", "I")), [[1, 2, 3, 4, 5, 6]]);
    }

    #[test]
    fn a_monitor_is_its_cylinders_and_not_the_next_ones() {
        let in_order = of("4", "I", "L", "D");
        assert_eq!(counts_for(&in_order, 0xA3), CountsFor::AsTheStandardHasIt);
        let mut out_of_order = of("4", "I", "L", "D");
        out_of_order.hold_of_a_variant(MONITORS, "A2,A5,A3,A4");
        let theirs = [0xA2, 0xA3, 0xA4, 0xA5].map(|one| counts_for(&out_of_order, one));
        assert_eq!(theirs, [1, 3, 4, 2].map(CountsFor::Cylinder));
        // Another engine of the same model-year has them in order.
        out_of_order.hold_none_of_a_variant(MONITORS);
        let either = counts_for(&out_of_order, 0xA3);
        assert_eq!(either, CountsFor::HangsOnTheEngine);
    }

    #[test]
    fn what_is_not_known_is_not_drawn() {
        assert_eq!(of_car(&CarQualifiers::default()), CylinderOffer::NotInData);
        assert_eq!(of_car(&engine(&[])), CylinderOffer::NoCheck);
        // A diesel and a petrol engine of one model-year: which it is, is to
        // be said first.
        let mut either = of("8", "V", "L", "I");
        either.hold_none_of_a_variant(NUMBER);
        assert_eq!(of_car(&either), CylinderOffer::EngineNotStated);
        for words in [
            ["8", "W", "L", "I"],
            ["5", "V", "L", "I"],
            ["4", "I", "?", "I"],
        ] {
            let [number, formation, direction, numbering] = words;
            let car = of(number, formation, direction, numbering);
            assert_eq!(of_car(&car), CylinderOffer::NoCheck, "{words:?}");
        }
        for listed in ["A2,A3", "A2,A3,A3,A4", "A2,A3,A4,01"] {
            let mut car = of("4", "I", "L", "D");
            car.hold_of_a_variant(MONITORS, listed);
            assert_eq!(of_car(&car), CylinderOffer::NoCheck, "{listed}");
        }
    }
}
