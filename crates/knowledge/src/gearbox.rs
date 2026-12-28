//! SDD's check of what an automatic gearbox has learned (`ADR-0057`).
//!
//! A gearbox's module corrects how long and how hard it fills each clutch, and
//! keeps the corrections with how many times it has made each. SDD reads them,
//! holds them against limits of its own, and where a clutch has learned too
//! few times leads a drive that teaches it. The library keeps the kinds of
//! gearbox once for all cars, and by the programme and its model-years which
//! of them a car has.
//!
//! All of it is read out of the car and nothing is written.

use serde::{Deserialize, Serialize};

/// The claim the kinds of gearbox are stated under, once for all cars. The
/// value is a [`GearboxParts`] in JSON.
pub const GEARBOX_PARTS_CLAIM: &str = "sdd_gearbox_parts";

/// What the record of the kinds is about: they are no one car's.
pub const GEARBOX_PARTS_ID: &str = "GEARBOX";

/// The claim the model-years of a programme state their check under. The
/// value is a [`GearboxCheck`] in JSON.
pub const GEARBOX_CLAIM: &str = "sdd_gearbox";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GearboxParts {
    pub kinds: Vec<GearboxKind>,
}

/// Which kind of gearbox the check of one car is for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GearboxCheck {
    /// [`GearboxKind::id`].
    pub kind: String,
    /// The cars of the model-years it is for, by the qualifiers of SDD's
    /// menus; none where it is for all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GearboxKind {
    /// SDD's word for the kind, as its menus have it.
    pub id: String,
    pub module: String,
    pub clutches: Vec<GearboxClutch>,
    pub time: GearboxMeasure,
    pub pressure: GearboxMeasure,
    /// What was learned fewer times than this is not judged yet.
    pub learned_from: u16,
    pub readings: Vec<GearboxReading>,
    /// What the lever's places are written as. A number that is none of them
    /// is the gear itself.
    pub places: Vec<GearboxPlace>,
    /// The oil a clutch learns at, in degrees.
    pub oil: GearboxRange,
    /// The lever is moved to and fro on the spot before the drive and after.
    #[serde(default, skip_serializing_if = "is_false")]
    pub on_the_spot: bool,
    /// What teaches each clutch, in the order they are offered. Of two for one
    /// clutch the second is for where the first is slow to.
    pub lessons: Vec<GearboxLesson>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GearboxClutch {
    pub name: String,
    /// Where its two bytes begin in every answer that has a number for each.
    pub at: u8,
}

/// One of the two things a clutch is corrected in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxMeasured {
    Time,
    Pressure,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GearboxMeasure {
    /// The corrections, and how many times each was learned.
    pub identifier: u16,
    pub learned: u16,
    pub unit: String,
    /// What a sound gearbox keeps within; none where SDD shows the number and
    /// does not judge it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<GearboxRange>,
    /// From where to where SDD's own scale of it runs.
    pub scale: GearboxRange,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GearboxRange {
    pub min: f64,
    pub max: f64,
}

impl GearboxRange {
    pub fn has(&self, value: f64) -> bool {
        (self.min..=self.max).contains(&value)
    }
}

/// A number of this moment, which the drive goes by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxRole {
    Gear,
    EngineSpeed,
    /// At the gearbox's input.
    Torque,
    Oil,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GearboxReading {
    pub role: GearboxRole,
    pub identifier: u16,
    pub length: u8,
    #[serde(default, skip_serializing_if = "is_false")]
    pub signed: bool,
    pub scale: f64,
    pub offset: f64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GearboxPlace {
    pub code: u8,
    /// `P`, `R`, `N` or `D`; none for a shift under way, which is no place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// How a gear teaches a clutch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearboxWay {
    /// The gear is held.
    Hold,
    /// It is held, and left for the next one after every time it taught.
    HoldAndLeave,
    /// The shift up out of it.
    ShiftUp,
    /// The shift down out of it, the car rolling with no brake.
    RollDown,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GearboxLesson {
    pub measure: GearboxMeasured,
    pub clutch: String,
    pub way: GearboxWay,
    pub gear: u8,
    pub revs: GearboxRange,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torque: Option<GearboxRange>,
    /// About how fast the car goes then, in km/h, where SDD says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<GearboxRange>,
}

fn is_false(value: &bool) -> bool {
    !*value
}
