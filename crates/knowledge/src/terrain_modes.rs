//! How far and how long a car was driven in each of its modes for rough ground
//! (`ADR-0068`).
//!
//! Where a driver can set the car for mud or sand, one of its modules counts
//! the time and the distance in every such mode, and on the road between them.
//! SDD reads the numbers by ordinary requests and shows them one under
//! another. The library keeps once for all cars what is asked for and which of
//! the numbers is which, and by the programme and its model-years which cars
//! are asked.
//!
//! All of it is read out of the car and nothing is written: SDD can have the
//! numbers erased, which this product does not do.

use serde::{Deserialize, Serialize};

/// The claim the numbers are stated under, once for all cars. The value is a
/// [`TerrainModesParts`] in JSON.
pub const TERRAIN_MODES_PARTS_CLAIM: &str = "sdd_terrain_modes_parts";

/// What that record of the library's is about: the numbers are no one car's.
pub const TERRAIN_MODES_PARTS_ID: &str = "TERRAIN_MODES";

/// The claim the model-years of a programme state that they are asked under.
/// The value is a [`TerrainModesCheck`] in JSON.
pub const TERRAIN_MODES_CLAIM: &str = "sdd_terrain_modes";

/// That the cars of one model-year are asked.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerrainModesCheck {
    /// Which of them, by the qualifiers of SDD's menus; none where all are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// The modes these cars have not, though their module has a number for
    /// them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without: Vec<TerrainMode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TerrainModesParts {
    /// The modules that count in one car or another: in each car it is the
    /// first of them that has the numbers.
    pub modules: Vec<String>,
    pub modes: Vec<TerrainModeNumbers>,
    /// How many bytes a time takes and how many a distance, the highest of
    /// them first. A distance is in whole kilometres.
    pub time_length: u8,
    pub distance_length: u8,
    /// How many seconds one of a time may be. SDD has more than one word for
    /// it, and the car's own numbers say which holds.
    pub seconds: Vec<f64>,
}

/// What one mode's time and distance are asked for by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerrainModeNumbers {
    pub mode: TerrainMode,
    pub time: u16,
    pub distance: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TerrainMode {
    /// On the road, or with nothing set.
    Standard,
    GrassGravelSnow,
    MudRuts,
    Sand,
    RockCrawl,
    /// For the road too, and a lively drive.
    Dynamic,
}
