//! What set the alarm off (`ADR-0065`).
//!
//! The module of the car's body remembers the last eight times: what it was,
//! and when it was by the car's own clock. Most of SDD's menus have an item
//! that reads them out by an ordinary request and shows the values one after
//! another. They are laid out in a few ways. The library keeps these once for
//! all cars, and by the programme and its model-years which of them a car has.
//!
//! All of it is read out of the car and nothing is written: to erase it the
//! module is unlocked, which this product does not do.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The claim the ways are stated under, once for all cars. The value is an
/// [`AlarmMemoryParts`] in JSON.
pub const ALARM_MEMORY_PARTS_CLAIM: &str = "sdd_alarm_memory_parts";

/// What that record of the library's is about: the ways are no one car's.
pub const ALARM_MEMORY_PARTS_ID: &str = "ALARM_MEMORY";

/// The claim the model-years of a programme state which way is theirs under.
/// The value is an [`AlarmMemoryCheck`] in JSON; a model-year has as many of
/// them as its menu has ways to ask.
pub const ALARM_MEMORY_CLAIM: &str = "sdd_alarm_memory";

/// That the cars of one model-year are asked for it, and in which way.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlarmMemoryCheck {
    /// Which of them, by the qualifiers of SDD's menus; none where all are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// The place of the way among [`AlarmMemoryParts::ways`].
    pub way: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlarmMemoryParts {
    pub ways: Vec<AlarmMemoryWay>,
    /// What a driver complains of where this is the answer, by the numbers of
    /// SDD's list. The word is ours: SDD's own rules send nobody here.
    #[serde(default)]
    pub complaints: Vec<String>,
    #[serde(default)]
    pub switches: Vec<AlarmSwitch>,
}

/// Which module is asked, by what, and where in its answer each thing stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlarmMemoryWay {
    pub module: String,
    pub identifier: u16,
    /// It remembers so many times, the last of them first.
    pub count: u8,
    /// Each takes so many bytes, and the places below are among these.
    pub every: u8,
    pub cause: u8,
    /// The year, counted from 2000, the month and the day; nothing where it
    /// does not keep the day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<[u8; 3]>,
    /// The hour, the minute and the second.
    pub time: [u8; 3],
    /// The bit of the hour's byte that is set where the car's clock has
    /// twenty-four hours. Where it has twelve, nobody says which half of the
    /// day it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whole_day: Option<u8>,
    /// What the number of a cause means. Nought is not among them: nothing has
    /// set the alarm off there.
    pub causes: BTreeMap<u8, AlarmCause>,
}

/// What the switch behind a cause is called where it is read live: in SDD's
/// English, one car's name or another's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlarmSwitch {
    pub cause: AlarmCause,
    pub names: Vec<String>,
}

/// What can set it off. A door is one that stood open, a lock one that was
/// unlocked; the driver's side of the car is the driver's, not the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlarmCause {
    DriverDoor,
    PassengerDoor,
    RearLeftDoor,
    RearRightDoor,
    DriverLock,
    PassengerLock,
    RearLeftLock,
    RearRightLock,
    RearDriverLock,
    RearPassengerLock,
    Bonnet,
    Tailgate,
    TailgateGlass,
    LowerTailgate,
    /// The roof of an open car.
    Roof,
    /// Something moved inside: the sensors over the seats.
    Cabin,
    /// The car was lifted, or rocked.
    Tilt,
    /// Somebody tried to start it.
    Start,
    /// One of the alarm's own modules was taken off.
    Module,
    /// The button on the key.
    Panic,
}
