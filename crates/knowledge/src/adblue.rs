//! SDD's two checks of the fluid a diesel's exhaust is cleaned with
//! (`ADR-0059`).
//!
//! The filler calls it AdBlue. The engine's module measures how high it stands
//! in its tank, and SDD makes litres of that by a table it has for each car.
//! The second check is a drive: only on the road does the engine try whether
//! the catalyst cleans, and the warning that it will soon not start goes out
//! when it has. SDD shows by the second how warm the catalyst is and how much
//! ammonia it holds, and between what limits both are to be meanwhile. The
//! library keeps once for all cars what is asked for and what it is held
//! against, and by the programme and its model-years the tanks and which cars
//! have which check.
//!
//! All of it is read out of the car and nothing is written.

use serde::{Deserialize, Serialize};

/// The claim the parts of both checks are stated under, once for all cars. The
/// value is an [`AdBlueParts`] in JSON.
pub const ADBLUE_PARTS_CLAIM: &str = "sdd_adblue_parts";

/// What the record of the parts is about: they are no one car's.
pub const ADBLUE_PARTS_ID: &str = "ADBLUE";

/// The claim the model-years of a programme state their checks under. The
/// value is an [`AdBlueCheck`] in JSON.
pub const ADBLUE_CLAIM: &str = "sdd_adblue";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdBlueParts {
    pub module: String,
    /// How high the fluid stands, in millimetres.
    pub level: AdBlueReading,
    /// How warm it is, in degrees.
    pub fluid: AdBlueReading,
    /// The level is to be believed so many seconds after the ignition is on.
    pub settles_s: u16,
    /// A tank as many litres short of full as this, or over it, is full.
    pub short_by: f64,
    pub over_by: f64,
    pub drive: AdBlueDrive,
    pub codes: Vec<AdBlueCode>,
}

/// A number in an answer of the module.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdBlueReading {
    pub identifier: u16,
    /// The first of its bytes, counted from the answer's first.
    pub at: u8,
    pub length: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub signed: bool,
    pub scale: f64,
    pub offset: f64,
}

/// Something that is so where the answer has these bytes there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdBlueFlag {
    pub identifier: u16,
    pub at: u8,
    pub is: Vec<u8>,
}

/// What the drive goes by.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdBlueDrive {
    /// How warm the catalyst is, in degrees, and the ammonia it holds.
    pub catalyst: AdBlueReading,
    pub ammonia: AdBlueReading,
    /// The fluid is under its pressure.
    pub pressure: AdBlueFlag,
    /// The sensors before and after the catalyst work.
    pub sensors: AdBlueFlag,
    /// The engine does nothing out of the ordinary: it burns no soot off, say.
    pub ordinary: AdBlueFlag,
    /// The catalyst is taking the ammonia in for its trial.
    pub storing: AdBlueFlag,
    /// It is tried while it is as warm as this.
    pub wanted: AdBlueRange,
    /// Colder than this the fluid is not brought under pressure.
    pub warm_from: f64,
    /// The ammonia that is right, by how warm the catalyst is: each up to its
    /// own temperature, the lowest first. Over the last none is.
    pub stored: Vec<AdBlueStored>,
    /// After so many minutes with both right the ammonia is taken in.
    pub minutes: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdBlueRange {
    pub min: f64,
    pub max: f64,
}

impl AdBlueRange {
    pub fn has(&self, value: f64) -> bool {
        (self.min..=self.max).contains(&value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdBlueStored {
    pub to: f64,
    pub min: f64,
    pub max: f64,
}

/// A fault code of the fluid, its pump, its sensors or its catalyst.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdBlueCode {
    /// As it is written: `P2BAF`.
    pub code: String,
    pub says: AdBlueSays,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdBlueSays {
    /// The car warns that it will soon not start: the drive is for this.
    Warning,
    /// There is too little of the fluid.
    Low,
    /// Something is broken, and no drive mends it.
    Fault,
}

/// The checks of the cars of one model-year.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdBlueCheck {
    /// The cars whose level is checked, by the qualifiers of SDD's menus; none
    /// where it is checked on all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// None where SDD has no drive for these years.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive: Option<AdBlueOffered>,
    pub tanks: Vec<AdBlueTank>,
    /// The cars whose level SDD does not check after all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub except: Option<AdBlueExcept>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdBlueOffered {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdBlueTank {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// What it holds when it is full, in litres.
    pub full: f64,
    /// What it holds at each height, in millimetres and litres, the lowest
    /// first.
    pub heights: Vec<[f64; 2]>,
}

impl AdBlueTank {
    /// The litres at a height: on the line between the two it is between, and
    /// over the highest as much as there.
    pub fn litres(&self, height: f64) -> f64 {
        let above = self.heights.partition_point(|[one, _]| *one <= height);
        let at = |index: usize| self.heights.get(index).copied();
        match (above.checked_sub(1).and_then(at), at(above)) {
            (Some([low, less]), Some([high, more])) => {
                less + (height - low) / (high - low) * (more - less)
            }
            (Some([_, most]), None) => most,
            (None, least) => least.map_or(0.0, |[_, litres]| litres),
        }
    }
}

/// The answer to one question by which a car is told that has the menu's item
/// and not the tank.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdBlueExcept {
    pub identifier: u16,
    /// The text begins so.
    pub begins: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_height_between_two_of_the_table_is_on_the_line_between_them() {
        let tank = AdBlueTank {
            heights: vec![[0.0, 0.0], [10.0, 1.0], [20.0, 5.0]],
            ..AdBlueTank::default()
        };
        let litres = [0.0, 5.0, 10.0, 15.0, 20.0, 90.0].map(|height| tank.litres(height));
        assert_eq!(litres, [0.0, 0.5, 1.0, 3.0, 5.0, 5.0]);
    }
}
