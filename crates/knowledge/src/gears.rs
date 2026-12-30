//! SDD's check of whether every gear of an automatic gearbox engages and
//! holds (`ADR-0057`, amended on 2026-12-30).
//!
//! The gearbox's module says which gear it asks its clutches for, and which
//! one is in. SDD has the lever moved through its places on the spot and the
//! lower gears driven through on the road, and wants each of them to stay in
//! for some seconds without a break. What is asked for the library keeps once
//! for all cars, and by the programme and its model-years which of them have
//! the check.
//!
//! All of it is read out of the car and nothing is written.

use crate::gearbox::{GearboxRange, GearboxReading};
use serde::{Deserialize, Serialize};

/// The claim the parts of the check are stated under, once for all cars. The
/// value is a [`GearsParts`] in JSON.
pub const GEARS_PARTS_CLAIM: &str = "sdd_gearbox_gears_parts";

/// What that record is about: the check is no one car's.
pub const GEARS_PARTS_ID: &str = "GEARBOX_GEARS";

/// The claim the model-years of a programme state that they have the check
/// under. The value is a [`GearsCheck`] in JSON.
pub const GEARS_CLAIM: &str = "sdd_gearbox_gears";

/// That the cars of one model-year have the check.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GearsCheck {
    /// Which of them, by the qualifiers of SDD's menus; none where all do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GearsParts {
    /// The gearbox's own.
    pub module: String,
    /// The gear the module asks its clutches for, and the one that is in: a
    /// byte each.
    pub asked: u16,
    pub engaged: u16,
    /// The engine's speed, and how warm the gearbox's oil is.
    pub readings: Vec<GearboxReading>,
    /// The mode the gears are driven through in.
    pub mode: GearsMode,
    /// In the order they are offered in.
    pub places: Vec<GearsPlace>,
    /// Each stays in for so many seconds without a break,
    pub held: u16,
    /// the oil within these degrees all the while,
    pub oil: GearboxRange,
    /// and on the road the engine at these revs.
    pub revs: GearboxRange,
}

/// The module of the gear lever says the mode, in a byte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GearsMode {
    pub module: String,
    pub identifier: u16,
    pub is: u8,
}

/// A place of the lever, or a gear.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GearsPlace {
    /// `P`, `N` or `R`, or the gear's number.
    pub name: String,
    /// As the module writes it where it asks for it, and where it is in.
    pub asked: u8,
    pub engaged: u8,
    #[serde(default, skip_serializing_if = "is_false")]
    pub on_the_road: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}
