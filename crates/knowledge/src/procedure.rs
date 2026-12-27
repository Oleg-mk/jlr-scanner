//! A service procedure as the library keeps it: every step of it, in order,
//! by whom each is done, in the words a person reads (`ADR-0051`).
//!
//! It is something to read. No field of it is a request to a module, and a
//! routine's number stands in it only so that a list of routines can point
//! at the procedure one of them is a step of.

use serde::{Deserialize, Serialize};

/// The claim a programme-year states each of its procedures under. The value
/// is a [`ServiceProcedure`] in JSON.
pub const SERVICE_PROCEDURE_CLAIM: &str = "sdd_procedure";

/// A sentence in the languages of the interface. One left empty is a
/// sentence that language has already said in the line above.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wording {
    pub eng: String,
    pub rus: String,
    pub ukr: String,
}

/// Who does a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StepBy {
    /// The person at the car.
    You,
    /// A module of the car.
    Block,
    /// The program that leads the procedure.
    Program,
}

/// What a step is. The first ten have the interface's own words; the rest
/// carry theirs in [`ProcedureStep::text`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StepKind {
    IgnitionOn,
    IgnitionOff,
    EngineRun,
    EngineOff,
    GearPark,
    /// The battery is measured before the work: [`ProcedureStep::volts`] is
    /// the least it may be.
    Voltage,
    ClearCodes,
    ReadCodes,
    /// Nothing is done for [`ProcedureStep::seconds`].
    Wait,
    /// One of these is shown, by what the module answered.
    OneOf,
    Text,
    /// The person answers, and goes one of [`ProcedureStep::options`].
    Choice,
    Routine,
    Output,
    Write,
    Read,
    /// A value is shown until the person sees what was waited for.
    Watch,
    Restart,
    Message,
}

/// An answer that is yes or no and has no words of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Answer {
    Yes,
    No,
}

/// One way on from a choice; with no steps it leads straight to the step
/// after the choice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcedureOption {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Wording>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
    pub steps: Vec<ProcedureStep>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcedureStep {
    pub who: StepBy,
    #[serde(rename = "do")]
    pub kind: StepKind,
    /// The module, where one does the step or it is done to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<String>,
    /// The longest it may take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volts: Option<String>,
    /// The module is unlocked for it first, which this product does not do.
    #[serde(default, skip_serializing_if = "is_false")]
    pub protected: bool,
    /// `0x0406`: which routine of the module it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routine: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text: Vec<Wording>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<ProcedureOption>,
}

fn is_false(value: &bool) -> bool {
    !value
}

impl ProcedureStep {
    pub fn new(who: StepBy, kind: StepKind) -> Self {
        Self {
            who,
            kind,
            block: None,
            seconds: None,
            volts: None,
            protected: false,
            routine: None,
            text: Vec::new(),
            options: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceProcedure {
    pub title: Wording,
    /// The system of the car it is listed under.
    pub group: Wording,
    /// The conditions it is offered under, as a routine's record writes
    /// them; absent where every car of the programme-year is offered it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// What it is for, and after which work.
    pub why: Vec<Wording>,
    pub steps: Vec<ProcedureStep>,
    /// What to do where it did not go well.
    pub fails: Vec<Wording>,
    /// There are more ways to fail than belong in a list: the procedure
    /// names the one it met.
    #[serde(rename = "manyFails", default, skip_serializing_if = "is_false")]
    pub many_fails: bool,
    /// The numbers it has in SDD's menu, by which an advice names it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<String>,
}

impl ServiceProcedure {
    /// How many steps there are on the longest way through.
    pub fn length(&self) -> usize {
        length(&self.steps)
    }

    /// Every step, those of every option among them.
    pub fn every_step(&self) -> Vec<&ProcedureStep> {
        let mut found = Vec::new();
        gather(&self.steps, &mut found);
        found
    }
}

fn length(steps: &[ProcedureStep]) -> usize {
    steps
        .iter()
        .map(|step| {
            1 + step
                .options
                .iter()
                .map(|option| length(&option.steps))
                .max()
                .unwrap_or_default()
        })
        .sum()
}

fn gather<'a>(steps: &'a [ProcedureStep], found: &mut Vec<&'a ProcedureStep>) {
    for step in steps {
        found.push(step);
        for option in &step.options {
            gather(&option.steps, found);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_procedure_is_kept_as_it_is_written_and_counted_by_its_longest_way() {
        let written = r#"{"title":{"eng":"Seat","rus":"","ukr":"Сидіння"},"group":{"eng":"Seats","rus":"","ukr":"Сидіння"},"why":[],"steps":[{"who":"YOU","do":"IGNITION_ON"},{"who":"YOU","do":"CHOICE","text":[{"eng":"Which side?","rus":"","ukr":"Який бік?"}],"options":[{"label":{"eng":"Left","rus":"","ukr":"Ліве"},"steps":[{"who":"BLOCK","do":"ROUTINE","block":"DSM","seconds":40,"protected":true,"routine":"0x0406"},{"who":"PROGRAM","do":"CLEAR_CODES","block":"DSM"}]},{"answer":"NO","steps":[]}]}],"fails":[]}"#;
        let procedure: ServiceProcedure = serde_json::from_str(written).unwrap();
        assert_eq!(serde_json::to_string(&procedure).unwrap(), written);
        assert_eq!(procedure.length(), 4);
        assert_eq!(procedure.every_step().len(), 4);
        assert!(procedure.every_step()[2].protected);
    }
}
