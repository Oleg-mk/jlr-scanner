//! What SDD draws live out of a module, and which of it goes with each of the
//! module's fault codes (`ADR-0061`).
//!
//! SDD has one list of every number it can draw. A number stands in it once,
//! with each of the places it is read from on one car or another, and beside
//! a fault code SDD keeps the numbers that are to be looked at with it. The
//! library keeps the list by the programme and the module.
//!
//! All of it is read out of a module and nothing is written.

use crate::Wording;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The claim a programme states the list of one module under. The value is a
/// [`LiveList`] in JSON.
pub const LIVE_LIST_CLAIM: &str = "sdd_live_list";

/// What such a record is about: a module's list. It is not about the module
/// itself, so that nobody who asks the store of a module is handed it.
pub fn live_list_id(module: &str) -> String {
    format!("LIVE_LIST.{module}")
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveList {
    /// The cars a place is for, by the qualifiers of SDD's menus: the ways a
    /// car can be one of them. Nothing in it is every car of the programme.
    pub cars: Vec<String>,
    pub scales: Vec<LiveScale>,
    /// In SDD's order.
    pub values: Vec<LiveValue>,
    /// `P0087` -> what is looked at with it, in SDD's order.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub codes: BTreeMap<String, Vec<LiveValueOf>>,
    /// What SDD lists of the same module in other cars like this one, and not
    /// in this one (`ADR-0064`): the module may have it, and only the module
    /// can say. In the order of the answers, each in the one place it has.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beyond: Vec<LiveValue>,
}

/// How a number is read out of its bytes, and what it is told in.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LiveScale {
    /// In the words of a parameter's encoding, without the place.
    #[serde(rename = "e")]
    pub encoding: String,
    #[serde(rename = "u", default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The states by name in another language, in the same words.
    #[serde(rename = "s", default, skip_serializing_if = "BTreeMap::is_empty")]
    pub states: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveValue {
    #[serde(flatten)]
    pub name: Wording,
    #[serde(rename = "at")]
    pub places: Vec<LivePlace>,
}

/// Where a number stands on some of the cars.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LivePlace {
    /// The place of the cars among [`LiveList::cars`].
    #[serde(rename = "c")]
    pub cars: u32,
    #[serde(rename = "i")]
    pub identifier: u16,
    /// Its bytes in the answer, in the words of a parameter's encoding.
    #[serde(rename = "p")]
    pub place: String,
    /// The place of the scale among [`LiveList::scales`].
    #[serde(rename = "s")]
    pub scale: u32,
}

/// One of the numbers looked at with a code: of the module's own by its place
/// among [`LiveList::values`], or of another module's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LiveValueOf {
    Own(u32),
    Another(String, u32),
}
