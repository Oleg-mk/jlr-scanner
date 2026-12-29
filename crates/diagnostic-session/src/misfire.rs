//! How the cylinders of the car in hand stand, and under which number its
//! engine's module counts the misfires of each (`ADR-0056`).
//!
//! SDD's list of cars says it of every engine SDD has its check for, and of
//! no other: how many cylinders, in a row or in two banks, along the car or
//! across it, which of them is the first, and which monitor of the standard
//! (SAE J1979, service 06) is whose. On most engines the monitors go in the
//! cylinders' order; on some of the 2.0-litre petrol ones they do not, and
//! whoever takes them in order there looks at the neighbour.
//!
//! The petrol engines of before 2010 have no check in SDD. Their modules
//! speak the standard too, and one that counts misfires says itself of how
//! many cylinders (amended 2026-12-29).

use crate::conditions::{CarQualifiers, NotSettled, ENGINE_QUALIFIER, ENGINE_SUB_TYPE_QUALIFIER};

const NUMBER: &str = "NUM_CYLINDERS";
const FORMATION: &str = "CYL_FORMATION";
const DIRECTION: &str = "CYL_DIRECTION";
const NUMBERING: &str = "CYL_NUMBERING";
const MONITORS: &str = "CYLINDER_TO_MONITOR_ID_MAPPING";
const FUEL: &str = "CM_QUAL_FUEL";
const SYSTEM: &str = "CM_QUAL_POWERTRAIN_SYSTEM";
/// The engine the list has no name for: it may be any.
const UNNAMED: &str = "BASE";

/// The names the engine's module has among SDD's.
pub const ENGINE_FAMILIES: [&str; 2] = ["PCM", "ECM"];

/// The monitors the standard has for the misfires of single cylinders.
const FIRST_MONITOR: u8 = 0xA2;
const LAST_MONITOR: u8 = 0xAD;

/// The cylinders of one engine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cylinders {
    /// The monitor of each cylinder, the first cylinder's first.
    pub monitors: Vec<u8>,
    /// Their numbers as they stand seen from above, the front of the car at
    /// the bottom: two to a row where the engine has two banks, one where it
    /// lies along the car, all in one row where it lies across. Empty where
    /// nothing says it.
    pub rows: Vec<Vec<u8>>,
}

/// A petrol engine SDD has no such check for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineToAsk {
    /// The request and the response its module is diagnosed by.
    pub identifiers: (u32, u32),
    /// The same engine in another year of the model, where the list has it
    /// with its cylinders.
    pub elsewhere: Option<Cylinders>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CylinderOffer {
    /// SDD has no such check for this engine, or its list of cars leaves this
    /// year of the model out; and there is no petrol engine to be asked.
    NoCheck,
    /// The library knows nothing of any engine of this car: it is older than
    /// SDD's list of cars in it.
    NotInData,
    /// Which of the engines the car has decides it, and is not said.
    EngineNotStated,
    /// The engine says itself which cylinders it counts.
    AskTheEngine(EngineToAsk),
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

/// Whether this is a petrol engine, by SDD's list of cars: it names the fuel
/// of every diesel and sets every hybrid apart.
pub fn is_petrol(car: &CarQualifiers) -> Result<bool, NotSettled> {
    let is_named = car
        .settled(ENGINE_QUALIFIER)?
        .is_some_and(|its| its != UNNAMED);
    let is_diesel = car.settled(FUEL)? == Some("VAL_DIESEL");
    let is_hybrid = car.settled(SYSTEM)? == Some("VAL_HYBRID_SYSTEM");
    Ok(is_named && !is_diesel && !is_hybrid)
}

/// The cylinders of this same engine in the years of the model the list has
/// them for: the same by its name and by its capacity, both stated. A name
/// alone does not tell: the list gives no capacity to the supercharged V8 of
/// an XK, neither the 4.2 litres of 2007 nor the 5 of 2010. Nothing where two
/// years differ.
pub fn elsewhere(car: &CarQualifiers, variants: &[Vec<(String, String)>]) -> Option<Cylinders> {
    let mut found = None;
    for variant in variants {
        let mut one = CarQualifiers::default();
        for (qualifier, value) in variant {
            one.hold_of_a_variant(qualifier, value);
        }
        let is_said_alike = |word: &str| {
            let both = (car.settled(word), one.settled(word));
            matches!(both, (Ok(Some(ours)), Ok(Some(its))) if ours == its)
        };
        let is_the_same =
            is_said_alike(ENGINE_QUALIFIER) && is_said_alike(ENGINE_SUB_TYPE_QUALIFIER);
        let CylinderOffer::Ready(its) = of_car(&one) else {
            continue;
        };
        if !is_the_same || found.as_ref() == Some(&its) {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(its);
    }
    found
}

/// The cylinders of an engine whose module says which monitors it has: as
/// many as the last of them is, by the standard's order. The same engine of
/// another year says more of them, where it is counted by the same monitors.
pub fn by_its_own_word(supported: &[u8], elsewhere: Option<Cylinders>) -> Option<Cylinders> {
    let of_a_cylinder = |one: &&u8| (FIRST_MONITOR..=LAST_MONITOR).contains(*one);
    let last = *supported.iter().filter(of_a_cylinder).max()?;
    let monitors: Vec<u8> = (FIRST_MONITOR..=last).collect();
    let is_counted_alike = |its: &Cylinders| {
        let mut theirs = its.monitors.clone();
        theirs.sort_unstable();
        theirs == monitors
    };
    Some(elsewhere.filter(is_counted_alike).unwrap_or(Cylinders {
        monitors,
        rows: Vec::new(),
    }))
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
        let mut car = engine_of(said);
        car.hold_none_of_a_variant(ENGINE_SUB_TYPE_QUALIFIER);
        car
    }

    fn engine_of(said: &[(&str, &str)]) -> CarQualifiers {
        let mut car = CarQualifiers::default();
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

    /// SDD's list names the fuel of every diesel and sets a hybrid apart; an
    /// engine that is neither is a petrol one. One the list has no name for
    /// is not taken for it.
    #[test]
    fn a_petrol_engine_is_told_from_the_others() {
        let is = |said: &[(&str, &str)]| is_petrol(&engine(said));
        let named = |more: (&'static str, &'static str)| is(&[(ENGINE_QUALIFIER, "V8NA"), more]);
        assert_eq!(is(&[(ENGINE_QUALIFIER, "V8NA")]), Ok(true));
        assert_eq!(named((SYSTEM, "VAL_STAND_SYSTEM")), Ok(true));
        assert_eq!(named((SYSTEM, "VAL_HYBRID_SYSTEM")), Ok(false));
        assert_eq!(named((FUEL, "VAL_DIESEL")), Ok(false));
        assert_eq!(is(&[(ENGINE_QUALIFIER, UNNAMED)]), Ok(false));
        // A diesel and a petrol engine of one model-year.
        let mut either = engine(&[(ENGINE_QUALIFIER, "V8NA"), (FUEL, "VAL_DIESEL")]);
        either.hold_none_of_a_variant(FUEL);
        assert_eq!(is_petrol(&either), Err(NotSettled));
    }

    /// The same engine is the same name and the same capacity, and both are
    /// stated: an XK of 2007 has the supercharged V8 of 4.2 litres and three
    /// years on the one of 5, and the list says neither capacity.
    #[test]
    fn the_same_engine_of_another_year_is_known_by_its_name_and_capacity() {
        let listed = |name: &str, capacity: &str, cylinders: &str| {
            let said = [
                (ENGINE_QUALIFIER, name),
                (ENGINE_SUB_TYPE_QUALIFIER, capacity),
                (NUMBER, cylinders),
                (FORMATION, "V"),
                (DIRECTION, "L"),
                (NUMBERING, "I"),
            ];
            let stated = said.into_iter().filter(|(_, value)| !value.is_empty());
            stated
                .map(|(word, value)| (word.into(), value.into()))
                .collect::<Vec<(String, String)>>()
        };
        let list = [
            listed("V8NA", "4.2L", "8"),
            listed("V8NA", "5L", "8"),
            listed("V8SC", "", "8"),
            listed("V6SC", "3L", "6"),
        ];
        let rows = |said: &[(&str, &str)]| elsewhere(&engine_of(said), &list).map(|its| its.rows);
        let eight = [[7, 8], [5, 6], [3, 4], [1, 2]].map(Vec::from).to_vec();
        let of = |name: &'static str, capacity: &'static str| {
            [
                (ENGINE_QUALIFIER, name),
                (ENGINE_SUB_TYPE_QUALIFIER, capacity),
            ]
        };
        assert_eq!(rows(&of("V8NA", "4.2L")), Some(eight));
        assert_eq!(rows(&of("V8NA", "3.5L")), None);
        assert_eq!(rows(&of("V8SC", "4.2L")), None);
        assert_eq!(rows(&[(ENGINE_QUALIFIER, "V8SC")]), None);
        assert_eq!(rows(&of("I6PETROL", "3.2L")), None);
        // Two years that have it differently.
        let other = [list[3].clone(), listed("V6SC", "3L", "8")];
        assert_eq!(elsewhere(&engine_of(&of("V6SC", "3L")), &other), None);
    }

    /// The last of its monitors is its last cylinder's, by the standard's
    /// order; the engine's own summary, before the first, is none.
    #[test]
    fn an_engines_own_word_says_how_many_cylinders_it_counts() {
        let told = |supported: &[u8]| by_its_own_word(supported, None).map(|its| its.monitors);
        assert_eq!(
            told(&[0xA1, 0xA2, 0xA3, 0xA4]),
            Some(vec![0xA2, 0xA3, 0xA4])
        );
        assert_eq!(
            told(&[0xA2, 0xA5, 0xC0]),
            Some(vec![0xA2, 0xA3, 0xA4, 0xA5])
        );
        assert_eq!(told(&[0x01, 0xA1, 0xAE]), None);
        // The other year's engine is this one only where as many are counted.
        let CylinderOffer::Ready(four) = of_car(&of("4", "V", "L", "I")) else {
            panic!("four in two banks");
        };
        let by_four = by_its_own_word(&[0xA2, 0xA3, 0xA4, 0xA5], Some(four.clone()));
        assert_eq!(by_four, Some(four.clone()));
        let by_six = by_its_own_word(&[0xA2, 0xA7], Some(four)).unwrap();
        assert_eq!((by_six.monitors.len(), by_six.rows.len()), (6, 0));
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
