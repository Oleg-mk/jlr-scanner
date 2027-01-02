//! SDD's check of an engine's timing chain, for the car in hand (`ADR-0067`),
//! and what the two angles it reads say.
//!
//! Which cars have it the menus of their model-years say, by the engine and
//! its capacity. Where the angles are is a matter of the software of the
//! engine's module, and that the module says itself when it is asked.

use crate::causes::say_by_number;
use crate::check_records::{module_named, of_the_programme, parts};
use crate::conditions::{parse_ways, CarQualifiers, Offer};
use crate::fuel_trim::tenths;
use app_contracts::{CheckReading, TimingChainFinding, VinDecodeSnapshot};
use knowledge::{
    KnowledgeStore, TimingChainCheck, VehicleContext, TIMING_CHAIN_CLAIM, TIMING_CHAIN_PARTS_CLAIM,
    TIMING_CHAIN_PARTS_ID,
};
pub use knowledge::{
    TimingChainLimit, TimingChainLimits, TimingChainParts, TimingChainPlaces, TimingChainReading,
};

/// The check of one car, with the module that answers for it.
#[derive(Clone, Debug, PartialEq)]
pub struct CarTimingChain {
    pub ecu_family: String,
    pub parts: TimingChainParts,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TimingChainOffer {
    /// SDD has none for this engine.
    NoCheck,
    /// The library is of an edition from before the check: whether the car has
    /// one is not known.
    NotInData,
    /// Some of its engines have one: which it is, or its capacity, has to be
    /// said.
    EngineNotStated,
    Ready(Box<CarTimingChain>),
}

pub(crate) fn of_car(
    store: &KnowledgeStore,
    context: &VehicleContext,
    mut car: CarQualifiers,
    number: Option<&VinDecodeSnapshot>,
) -> TimingChainOffer {
    let its: Option<TimingChainParts> =
        parts(store, TIMING_CHAIN_PARTS_ID, TIMING_CHAIN_PARTS_CLAIM);
    let Some(parts) = its else {
        return TimingChainOffer::NotInData;
    };
    say_by_number(&mut car, context, number.filter(|decoded| decoded.valid));
    let checks: Vec<TimingChainCheck> = of_the_programme(store, context, TIMING_CHAIN_CLAIM);
    let mut waits = false;
    for check in checks {
        let ways = check.when.as_deref().map(parse_ways);
        // One whose conditions cannot be read holds for nobody.
        if ways.as_ref().is_some_and(Vec::is_empty) {
            continue;
        }
        match car.offer(&ways.unwrap_or_default()) {
            Offer::Holds => {
                return match module_named(store, context, &parts.module) {
                    Some(ecu_family) => {
                        TimingChainOffer::Ready(Box::new(CarTimingChain { ecu_family, parts }))
                    }
                    None => TimingChainOffer::NoCheck,
                }
            }
            Offer::Open(on) => waits |= car.waits_for_the_engine(&on),
            Offer::Fails => {}
        }
    }
    match waits {
        true => TimingChainOffer::EngineNotStated,
        false => TimingChainOffer::NoCheck,
    }
}

// ---------------------------------------------------------- the two angles

/// An angle out of the memory, in degrees; nothing where the answer is of
/// another length.
pub fn angle(parts: &TimingChainParts, bytes: &[u8]) -> Option<f64> {
    if bytes.is_empty() || bytes.len() != usize::from(parts.length) {
        return None;
    }
    let whole = bytes
        .iter()
        .rev()
        .fold(0i64, |number, byte| number << 8 | i64::from(*byte));
    let range = 1i64 << (8 * bytes.len());
    let number = match whole >= range / 2 {
        true => whole - range,
        false => whole,
    };
    Some(number as f64 * parts.scale)
}

/// How far the chain has stretched, and how far the camshaft stands from where
/// it was set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    stretch: f64,
    shift: f64,
}

impl Measured {
    /// The two of these angles; nothing where one of the numbers is none that
    /// an engine can have, or both are exactly nought: nobody has worked them
    /// out yet.
    pub fn of(parts: &TimingChainParts, shift: f64, average: f64) -> Option<Self> {
        let stretch = shift - average;
        let is_possible = (shift != 0.0 || average != 0.0)
            && parts.average.holds(average)
            && parts.stretch.possible.holds(stretch)
            && parts.shift.possible.holds(shift);
        is_possible.then_some(Self { stretch, shift })
    }

    pub fn stretch(&self, parts: &TimingChainParts) -> CheckReading {
        against(Some(self.stretch), &parts.stretch.good)
    }

    pub fn shift(&self, parts: &TimingChainParts) -> CheckReading {
        against(Some(self.shift), &parts.shift.good)
    }

    /// What they say, the worst first: an engine whose piston may meet a valve
    /// is not one with a stretched chain and nothing more.
    pub fn finding(&self, parts: &TimingChainParts) -> TimingChainFinding {
        let stretch = &parts.stretch.good;
        if !parts.shift.good.holds(self.shift) {
            TimingChainFinding::Valves
        } else if self.stretch > stretch.max {
            TimingChainFinding::Stretched
        } else if self.stretch < stretch.min {
            TimingChainFinding::SetWrong
        } else {
            TimingChainFinding::Good
        }
    }
}

/// An angle in tenths of a degree beside its limits. What is past a limit by
/// less than a tenth is not shown as standing at it.
pub fn against(value: Option<f64>, good: &TimingChainLimit) -> CheckReading {
    let shown = value.map(|value| {
        let rounded = tenths(value);
        match good.holds(value) {
            false if value > good.max && rounded <= good.max => tenths(good.max + 0.1),
            false if value < good.min && rounded >= good.min => tenths(good.min - 0.1),
            _ => rounded,
        }
    });
    CheckReading {
        value: shown,
        min: Some(good.min),
        max: Some(good.max),
        fits: value.map(|value| good.holds(value)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Limits made up for the test.
    fn parts() -> TimingChainParts {
        let limit = |min: f64, max: f64| json!({ "min": min, "max": max });
        let reading = json!({ "identifier": 1, "length": 1, "scale": 1.0, "offset": 0.0 });
        serde_json::from_value(json!({
            "module": "PCM", "speed": reading, "coolant": reading, "warm_from": 50.0,
            "software": [], "length": 2, "scale": 0.25,
            "stretch": { "good": limit(-2.0, 6.0), "possible": limit(-30.0, 30.0) },
            "shift": { "good": limit(-5.0, 9.0), "possible": limit(-20.0, 20.0) },
            "average": limit(-4.0, 4.0),
        }))
        .unwrap()
    }

    #[test]
    fn an_angle_has_its_least_byte_first_and_a_sign() {
        let parts = parts();
        assert_eq!(angle(&parts, &[0x0A, 0x00]), Some(2.5));
        assert_eq!(angle(&parts, &[0x00, 0x01]), Some(64.0));
        assert_eq!(angle(&parts, &[0xFC, 0xFF]), Some(-1.0));
        for other in [&[][..], &[0x0A], &[0x0A, 0x00, 0x00]] {
            assert_eq!(angle(&parts, other), None);
        }
    }

    #[test]
    fn what_the_two_say_is_told_the_worst_first() {
        let parts = parts();
        let says = |shift, average| Some(Measured::of(&parts, shift, average)?.finding(&parts));
        assert_eq!(says(3.0, 1.0), Some(TimingChainFinding::Good));
        // To its very limit.
        assert_eq!(says(6.0, 0.0), Some(TimingChainFinding::Good));
        assert_eq!(says(8.0, 1.0), Some(TimingChainFinding::Stretched));
        assert_eq!(says(-4.0, 1.0), Some(TimingChainFinding::SetWrong));
        // Past both, and past the second alone, on either side.
        assert_eq!(says(10.0, 1.0), Some(TimingChainFinding::Valves));
        assert_eq!(says(9.5, 3.9), Some(TimingChainFinding::Valves));
        assert_eq!(says(-5.5, -3.9), Some(TimingChainFinding::Valves));
        // An average, a shift and a stretch that no engine has.
        // And two that were not worked out.
        for (shift, average) in [(3.0, 4.5), (21.0, 0.0), (f64::NAN, 0.0), (0.0, 0.0)] {
            assert_eq!(says(shift, average), None, "{shift} {average}");
        }
    }

    #[test]
    fn what_is_past_a_limit_is_not_shown_as_standing_at_it() {
        let good = parts().stretch.good;
        let shown = |value: f64| {
            let its = against(Some(value), &good);
            (its.value.unwrap(), its.fits.unwrap())
        };
        assert_eq!(shown(3.44), (3.4, true));
        assert_eq!(shown(5.98), (6.0, true));
        assert_eq!(shown(6.0), (6.0, true));
        assert_eq!(shown(6.02), (6.1, false));
        assert_eq!(shown(6.2), (6.2, false));
        assert_eq!(shown(-2.02), (-2.1, false));
        assert_eq!(against(None, &good).fits, None);
    }
}
