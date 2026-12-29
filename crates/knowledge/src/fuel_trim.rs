//! SDD's check of the mixture a petrol engine burns (`ADR-0058`).
//!
//! The engine's module sees by its oxygen sensors how far the mixture is from
//! what it was to be, and gives more fuel or less until it is right. What it
//! had to do time and again it keeps as learned. SDD asks the newer engines
//! for it while they run, and the older ones for their whole memory at once: a
//! number for every load, or for every load and speed. The library keeps the
//! kinds of answer once for all cars, and by the programme and its model-years
//! which of them a car has.
//!
//! All of it is read out of the car and nothing is written.

use crate::Wording;
use serde::{Deserialize, Serialize};

/// The claim the kinds of answer are stated under, once for all cars. The
/// value is a [`FuelTrimParts`] in JSON.
pub const FUEL_TRIM_PARTS_CLAIM: &str = "sdd_fuel_trim_parts";

/// What the record of the kinds is about: they are no one car's.
pub const FUEL_TRIM_PARTS_ID: &str = "FUEL_TRIM";

/// The claim the model-years of a programme state their check under. The
/// value is a [`FuelTrimCheck`] in JSON.
pub const FUEL_TRIM_CLAIM: &str = "sdd_fuel_trim";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FuelTrimParts {
    pub kinds: Vec<FuelTrimKind>,
    /// What may be wrong, by which way the mixture is off and where.
    pub causes: Vec<FuelTrimCauses>,
}

/// Which kind of answer the engine of one car gives.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelTrimCheck {
    /// [`FuelTrimKind::id`].
    pub kind: String,
    /// The cars of the model-years it is for, by the qualifiers of SDD's
    /// menus; none where it is for all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FuelTrimKind {
    pub id: String,
    pub module: String,
    pub readings: Vec<FuelTrimReading>,
    /// How far two rows of cylinders may be from each other.
    pub apart: FuelTrimLimit,
    /// The cylinders stand in one line, and what is told by rows is told of
    /// so many of them each.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_line: Option<u8>,
    pub told: FuelTrimTold,
}

/// How an engine tells what it has learned.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimTold {
    /// For the load it is under at the moment, while it runs.
    Running(FuelTrimRunning),
    /// For every load at once, out of its memory.
    Kept(FuelTrimKept),
}

/// A number of this moment beside the mixture's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimRole {
    EngineSpeed,
    Coolant,
    FuelLevel,
    /// Whether the mixture is corrected by the oxygen sensors at all.
    Loop,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FuelTrimReading {
    pub role: FuelTrimRole,
    pub identifier: u16,
    pub length: u8,
    pub scale: f64,
    pub offset: f64,
}

/// What an engine is asked while it runs. Every number of it is one byte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FuelTrimRunning {
    pub rows: Vec<FuelTrimRow>,
    /// From the byte to per cent of the fuel.
    pub scale: f64,
    pub offset: f64,
    /// What a sound engine keeps within, at this moment and as learned.
    pub now: FuelTrimRange,
    pub learned: FuelTrimRange,
    /// The bits one of which says that the sensors have the mixture in hand,
    /// and those that say a fault keeps them from it.
    pub in_hand: u8,
    pub fault: u8,
    /// The engine is warm from here on, in degrees.
    pub coolant_from: f64,
    /// Less than this in the tank, in per cent, and the numbers say nothing.
    pub fuel_above: f64,
}

/// Where one row of cylinders tells what is added to its fuel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelTrimRow {
    pub now: u16,
    pub learned: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FuelTrimRange {
    pub min: f64,
    pub max: f64,
}

impl FuelTrimRange {
    pub fn has(&self, value: f64) -> bool {
        (self.min..=self.max).contains(&value)
    }
}

/// How far from nought is still usual, and from where on it is to be mended.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FuelTrimLimit {
    pub usual: f64,
    pub repair: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FuelTrimKept {
    /// What is added to the fuel by the sensors before the catalyst.
    pub before: FuelTrimMap,
    /// The fine correction by those after it: the first of these the answer is
    /// long enough for.
    pub after: Vec<FuelTrimMap>,
}

/// The engine's memory, parted by the load and by its speed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FuelTrimMap {
    pub loads: u8,
    /// One where it is parted by the load alone.
    pub speeds: u8,
    /// From how many revs on each of the speeds is. One fewer than there are
    /// speeds where the first is from rest; none where nobody says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revs: Option<FuelTrimRevs>,
    pub code: FuelTrimCode,
    /// What is written where nothing is added and nothing taken away.
    pub nought: f64,
    /// Every row of cylinders.
    pub rows: Vec<FuelTrimGrid>,
    /// How many times each was learned; none where the engine does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub learned: Option<FuelTrimLearned>,
    pub limit: FuelTrimLimit,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimRevs {
    /// They stand in SDD's program.
    Known(Vec<f64>),
    /// The engine tells them: so many, one after another.
    Told {
        identifier: u16,
        at: u16,
        count: u8,
        code: FuelTrimCode,
        scale: f64,
    },
}

/// How a number is written, its highest byte first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimCode {
    /// Four bytes, as IEEE 754 has it.
    Float,
    /// Two bytes with no sign.
    Word,
    Byte,
}

impl FuelTrimCode {
    pub fn length(self) -> usize {
        match self {
            Self::Float => 4,
            Self::Word => 2,
            Self::Byte => 1,
        }
    }
}

/// Where the numbers of one row of cylinders stand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelTrimGrid {
    /// One answer for all of them, or one for each load, the least first.
    pub identifiers: Vec<u16>,
    /// Where in it the number of the least load at the lowest speed begins,
    /// and how much farther those of the next load and of the next speed do.
    pub at: u16,
    pub by_load: u16,
    pub by_speed: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FuelTrimLearned {
    pub code: FuelTrimCode,
    pub rows: Vec<FuelTrimGrid>,
    /// Learned fewer times, a number is not shown.
    pub shown_from: f64,
    /// Learned so many times, it can be gone by.
    pub sure_from: f64,
}

/// Which way a mixture is off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimSide {
    /// Fuel is added: there was too little of it for the air.
    Lean,
    Rich,
}

/// Where it is off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FuelTrimWhere {
    Idle,
    Load,
    Everywhere,
}

/// What may be wrong with a mixture that is off in this way and in this place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelTrimCauses {
    pub side: FuelTrimSide,
    pub place: FuelTrimWhere,
    /// What the likelier of SDD's own causes of the code begin with, in its
    /// English and in small letters, the likeliest first.
    pub signs: Vec<String>,
    /// The causes themselves, for an engine SDD names none for.
    pub said: Vec<Wording>,
}
