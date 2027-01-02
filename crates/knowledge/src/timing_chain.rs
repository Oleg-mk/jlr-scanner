//! How far the timing chain of an engine has stretched (`ADR-0067`).
//!
//! A chain turns the camshaft, and it grows longer with wear: the shaft then
//! stands at another angle to the crankshaft than it was set to. The engine's
//! module works out two angles of it and keeps them in its memory, each at a
//! place of its own in every version of the module's software. SDD has a table
//! of the versions it knows and the places in each, reads both with the engine
//! warm and running, and says whether the engine passes. The library keeps the
//! table and the limits once for all cars, and by the programme and its
//! model-years which cars have the check.
//!
//! All of it is read out of the car and nothing is written.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The claim the table and the limits are stated under, once for all cars. The
/// value is a [`TimingChainParts`] in JSON.
pub const TIMING_CHAIN_PARTS_CLAIM: &str = "sdd_timing_chain_parts";

/// What that record of the library's is about: the table is no one car's.
pub const TIMING_CHAIN_PARTS_ID: &str = "TIMING_CHAIN";

/// The claim the model-years of a programme state their check under. The value
/// is a [`TimingChainCheck`] in JSON.
pub const TIMING_CHAIN_CLAIM: &str = "sdd_timing_chain";

/// That the cars of one model-year have the check.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimingChainCheck {
    /// Which of them, by the qualifiers of SDD's menus; none where all do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimingChainParts {
    pub module: String,
    pub speed: TimingChainReading,
    pub coolant: TimingChainReading,
    /// So warm the engine is to be, in degrees Celsius.
    pub warm_from: f64,
    /// What the module is asked for the name of its software by, in this
    /// order: the next only where the table does not know what the first brought.
    pub software: Vec<TimingChainSoftware>,
    /// Where the two angles are, a line for every set of places there is.
    #[serde(default)]
    pub places: Vec<TimingChainPlaces>,
    /// An angle takes so many bytes, the least of them first, with a sign, and
    /// one of it is so many degrees.
    pub length: u8,
    pub scale: f64,
    /// How far the chain has stretched: the shaft's angle less the average.
    pub stretch: TimingChainLimits,
    /// How far the shaft stands from where it was set. Past this a piston may
    /// meet a valve.
    pub shift: TimingChainLimits,
    /// What the average may be at all.
    pub average: TimingChainLimit,
}

/// A number of this moment beside the two angles.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimingChainReading {
    pub identifier: u16,
    pub length: u8,
    pub scale: f64,
    pub offset: f64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimingChainSoftware {
    pub identifier: u16,
    /// What it may answer, and the place of its line among
    /// [`TimingChainParts::places`].
    #[serde(default)]
    pub names: BTreeMap<String, u8>,
}

/// The places of the two angles in the module's memory, as SDD writes them:
/// four bytes, `0x` before them, the highest first.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TimingChainPlaces {
    pub shift: String,
    pub average: String,
}

/// What a number may be where all is well, and what it may be at all: one
/// outside of that was read wrong, and says nothing of the chain.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimingChainLimits {
    pub good: TimingChainLimit,
    pub possible: TimingChainLimit,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimingChainLimit {
    pub min: f64,
    pub max: f64,
}

impl TimingChainLimit {
    pub fn holds(&self, number: f64) -> bool {
        (self.min..=self.max).contains(&number)
    }
}

impl TimingChainSoftware {
    /// The line of the places of this software; nothing where SDD has none.
    pub fn line_of(&self, name: &str) -> Option<u8> {
        self.names.get(bare(name)).copied()
    }
}

/// A name without what a module fills its answer up with.
fn bare(name: &str) -> &str {
    name.trim_matches(|one: char| one.is_whitespace() || one == '\0')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_known_with_what_fills_its_answer_up_and_not_by_a_part_of_it() {
        let software = TimingChainSoftware {
            identifier: 0xF1AA,
            names: BTreeMap::from([("AB12-34C567-CDE".to_string(), 3)]),
        };
        assert_eq!(software.line_of("AB12-34C567-CDE\0\0  "), Some(3));
        assert_eq!(software.line_of("AB12-34C567-CD"), None);
        assert_eq!(software.line_of(""), None);
    }

    #[test]
    fn a_limit_holds_its_own_ends() {
        let limit = TimingChainLimit {
            min: -1.0,
            max: 7.0,
        };
        assert!(limit.holds(-1.0) && limit.holds(7.0));
        assert!(!limit.holds(7.01) && !limit.holds(f64::NAN));
    }
}
