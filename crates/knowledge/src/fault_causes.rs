//! What may be wrong where a module keeps a fault code (`ADR-0054`).
//!
//! SDD has screens of help for a code: one of its own for every module,
//! model-year and failure type it says something else of. The library keeps
//! what those screens say of the causes, for a module of a model-year all its
//! codes together.
//!
//! It is something to read. No field of it is a request to a module.

use crate::Wording;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The claim a module of a model-year states the causes of its codes under.
/// The value is a [`FaultCauses`] in JSON.
pub const FAULT_CAUSES_CLAIM: &str = "sdd_causes";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaultCauses {
    /// Every cause once: the lists name them by their places here.
    pub said: Vec<Wording>,
    /// `P0235` -> what may be wrong, by its failure types.
    pub codes: BTreeMap<String, Vec<CausesOfType>>,
}

/// One list of causes, in SDD's order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CausesOfType {
    /// The failure types it is for, each as its byte: `-94` is 148. None
    /// where SDD says it of the code whatever its type.
    #[serde(rename = "t", default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<u8>,
    #[serde(rename = "c")]
    pub causes: Vec<u32>,
}

impl FaultCauses {
    /// What it says of a code of this failure type and of no other, or, asked
    /// without one, of the code whatever its type.
    pub fn of(&self, code: &str, failure_type: Option<u8>) -> Vec<&Wording> {
        self.codes
            .get(code)
            .into_iter()
            .flatten()
            .filter(|list| match failure_type {
                Some(kind) => list.types.contains(&kind),
                None => list.types.is_empty(),
            })
            .flat_map(|list| &list.causes)
            .filter_map(|place| self.said.get(*place as usize))
            .collect()
    }
}
