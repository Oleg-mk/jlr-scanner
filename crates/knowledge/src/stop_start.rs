//! SDD's check of the stop-start system (`ADR-0055`).
//!
//! The check is a program of SDD's with two tables of its own: what is asked
//! of the modules, with the limits and the flags that keep the engine
//! running, and which of it each car has. The library keeps the first once for
//! all cars and the second by the programme and its model-years.
//!
//! All of it is read out of the car and nothing is written.

use crate::Wording;
use serde::{Deserialize, Serialize};

/// The claim the parts of the check are stated under, once for all cars. The
/// value is a [`StopStartParts`] in JSON.
pub const STOP_START_PARTS_CLAIM: &str = "sdd_stop_start_parts";

/// What the record of the parts is about: they are no one car's.
pub const STOP_START_PARTS_ID: &str = "STOP_START";

/// The claim the model-years of a programme state their check under. The
/// value is a [`StopStartCheck`] in JSON.
pub const STOP_START_CLAIM: &str = "sdd_stop_start";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StopStartParts {
    pub conditions: Vec<StopStartCondition>,
    /// Where the reasons stand on the screen, in its order.
    pub rows: Vec<StopStartRow>,
    pub reasons: Vec<StopStartReason>,
}

/// Which of the parts one car has.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopStartCheck {
    /// The cars of the model-years it is for, by the qualifiers of SDD's
    /// menus: `CM_ENGINE_TYPE=V6DIESEL&CM_QUAL_TRANS_TYPE=VAL_AUTO`.
    pub when: String,
    /// An automatic gearbox: the stop is asked for by the brake alone.
    pub automatic: bool,
    /// Conditions and reasons by their numbers, in SDD's order.
    pub conditions: Vec<String>,
    pub reasons: Vec<String>,
}

/// What a condition measures that the trial itself goes by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StopStartRole {
    EngineSpeed,
    RoadSpeed,
}

/// A number the car must have within limits.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StopStartCondition {
    /// SDD's number of it.
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<StopStartRole>,
    pub module: String,
    pub identifier: u16,
    /// How many bytes the answer has, and what they count in.
    pub length: u8,
    pub scale: f64,
    pub offset: f64,
    pub unit: String,
    pub min: f64,
    pub max: f64,
    /// The one value it has while the system keeps the engine stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped: Option<f64>,
    /// Asked of a car with an automatic gearbox only.
    #[serde(default, skip_serializing_if = "is_false")]
    pub automatic_only: bool,
    pub name: Wording,
    pub advice: StopStartAdvice,
}

/// One line of the screen: a switch of the driver's or a system of the car,
/// with all the reasons that are its own.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopStartRow {
    pub id: String,
    /// The driver can put it right from the seat.
    #[serde(default, skip_serializing_if = "is_false")]
    pub by_driver: bool,
    pub name: Wording,
    /// What is said under the name where nothing is in the way, and where
    /// something is that has no name of its own.
    pub good: Wording,
    pub bad: Wording,
}

/// A flag by which a module keeps the engine running.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopStartReason {
    /// The identifier and SDD's number within it: `047D-31`.
    pub id: String,
    pub row: String,
    pub module: String,
    pub identifier: u16,
    /// The bit, over the whole of the answer.
    pub mask: u32,
    /// The bit is set, not clear, where this is not in the way: of the stop,
    /// and of the start that follows it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub set_for_stop: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub set_for_start: bool,
    /// SDD shows it and does not count it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub not_counted: bool,
    /// What is in the way, said under the name of its line; none where the
    /// line's own words say it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Wording>,
    pub advice: StopStartAdvice,
}

/// What a person can do about it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopStartAdvice {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub says: Option<Wording>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Wording>,
    /// The page of the application it leads to: `BATTERY`, `FAULTS`,
    /// `CONFIGURATION`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
}

fn is_false(value: &bool) -> bool {
    !*value
}
