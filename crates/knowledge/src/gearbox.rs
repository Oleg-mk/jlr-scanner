//! SDD's check of what an automatic gearbox has learned (`ADR-0057`).
//!
//! A gearbox's module corrects how long and how hard it fills each clutch, and
//! keeps the corrections with how many times it has made each. SDD reads them,
//! holds them against limits of its own, and where a clutch has learned too
//! few times leads a drive that teaches it. The library keeps the kinds of
//! gearbox once for all cars, and by the programme and its model-years which
//! of them a car has.
//!
//! The older six-speed gearboxes are checked by another program of SDD's, for
//! one thing: the wear of the bush through which the oil goes to one of the
//! clutches. Its module keeps the pressure and no time, SDD has a limit for
//! that clutch alone, and the drive that teaches differs from one engine to
//! another. They stand in records of their own, because an application from
//! before them reads the record of the kinds whole or not at all.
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

/// The kinds SDD checks for wear: a [`GearboxParts`] too.
pub const GEARBOX_WEAR_PARTS_CLAIM: &str = "sdd_gearbox_wear_parts";
pub const GEARBOX_WEAR_PARTS_ID: &str = "GEARBOX_WEAR";

/// And the model-years that have that check: a [`GearboxWearCheck`].
pub const GEARBOX_WEAR_CLAIM: &str = "sdd_gearbox_wear";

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

/// The check for wear of the cars of one model-year.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GearboxWearCheck {
    /// [`GearboxKind::id`].
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// The cars of these years that have a gearbox of another kind, by the
    /// drive SDD teaches it by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub except: Option<String>,
    /// The drives SDD's menu has for these years; none where it has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drives: Vec<GearboxDrive>,
}

/// The drive that teaches the clutches of the cars with some of the engines.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GearboxDrive {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// Where these cars tell how warm the oil is; none where it is where the
    /// kind says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oil: Option<u16>,
    pub lessons: Vec<GearboxLesson>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GearboxKind {
    /// SDD's word for the kind, as its menus have it.
    pub id: String,
    pub module: String,
    pub clutches: Vec<GearboxClutch>,
    /// None where the module keeps the pressure alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<GearboxMeasure>,
    pub pressure: GearboxMeasure,
    /// The clutch whose pressure says that its bush is worn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wear: Option<GearboxWear>,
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
    /// The highest gear the drive goes up to; none where it is the one above
    /// the last shift it teaches by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<u8>,
    /// What teaches each clutch, in the order they are offered. Of two for one
    /// clutch the second is for where the first is slow to.
    #[serde(default)]
    pub lessons: Vec<GearboxLesson>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GearboxClutch {
    pub name: String,
    /// Where its two bytes begin in every answer that has a number for each.
    pub at: u8,
    /// The shift it takes hold on, where SDD says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engages: Option<GearboxShift>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GearboxShift {
    pub from: u8,
    /// None where it is as the car is braked to rest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<u8>,
}

/// From this pressure on, and not under it, SDD has the gearbox replaced.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GearboxWear {
    pub clutch: String,
    pub from: i32,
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
    /// The module that tells it; none where it is the gearbox's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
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
    /// The car braked from it to rest, and the brake held there.
    Brake,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GearboxLesson {
    pub measure: GearboxMeasured,
    pub clutch: String,
    pub way: GearboxWay,
    pub gear: u8,
    /// None where SDD holds the revs against nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revs: Option<GearboxRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torque: Option<GearboxRange>,
    /// About how fast the car goes then, in km/h, where SDD says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<GearboxRange>,
}

fn is_false(value: &bool) -> bool {
    !*value
}
