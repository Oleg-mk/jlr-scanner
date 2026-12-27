//! What a driver complains of, and what SDD would look at first because of
//! it (`ADR-0053`).
//!
//! SDD keeps one list of complaints for all its cars and, for every
//! programme-year, rules that lead from them to an advice: a part to check, a
//! bulletin, a service function. A rule names the complaints it answers, the
//! fault codes that speak for it and the cars it is for, and weighs what it
//! says. The library keeps the rules folded by the advice they lead to.
//!
//! It is something to read. An advice names a document or an item of SDD's
//! menu by its number; it is no request to a module and holds none.

use crate::Wording;
use serde::{Deserialize, Serialize};

/// The claim the list of complaints is stated under, once for all cars. The
/// value is a [`ComplaintList`] in JSON.
pub const COMPLAINT_LIST_CLAIM: &str = "sdd_complaints";

/// What the record of the list is about: the list is no one car's.
pub const COMPLAINT_LIST_ID: &str = "COMPLAINTS";

/// The claim a programme-year states each advice under. The value is a
/// [`DiagnosticAdvice`] in JSON.
pub const DIAGNOSTIC_ADVICE_CLAIM: &str = "sdd_advice";

/// The qualifier of the car's whole number, which a condition compares by
/// more than equality ([`AdviceWay::when`]).
pub const FULL_NUMBER_QUALIFIER: &str = "CM_THEFULLVIN";

/// What a condition on the state of a code names: `CODE:PCM P00C6-00`, its
/// value one of `PERMANENT`, `INTERMITTENT`, `TEMPORARY`, `HISTORIC`.
pub const CODE_STATE_QUALIFIER: &str = "CODE:";

/// What a condition on a module's part number names: `PART:IPC`.
pub const PART_NUMBER_QUALIFIER: &str = "PART:";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComplaintList {
    /// In the list's own order, each after the one it stands under.
    pub items: Vec<Complaint>,
}

/// One line of the list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Complaint {
    /// SDD's number of it, which the rules name it by; with the number of the
    /// line above it, `111/1304`, where the list has the same number twice.
    pub id: String,
    /// The one it stands under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up: Option<String>,
    /// The whole of it in one phrase, for its name says little without those
    /// above it: "Lamp illuminated". A line nobody has a use for - no rule
    /// names it - has none, and is here for what stands under it.
    #[serde(default, skip_serializing_if = "is_unsaid")]
    pub phrase: Wording,
    /// The heading of the screen's list that begins with this line and holds
    /// all below it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Wording>,
    /// A heading of SDD's own list: it cannot be chosen.
    #[serde(default, skip_serializing_if = "is_false")]
    pub heading: bool,
    /// "Not in the list": to choose it is to choose the one above it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub rest: bool,
    /// The conditions it is offered under; absent where every car is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

/// What an advice is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdviceKind {
    /// A part or a circuit to check.
    Check,
    /// A technical bulletin of the maker's.
    Bulletin,
    /// A special service message of the maker's.
    Message,
    /// A guide of SDD's own.
    Help,
    /// An item of the service menu.
    Service,
    /// A test or a display of SDD's own programs.
    Function,
    /// A tool of the session: a module's self test, the live values.
    Tool,
    /// A module's software or configuration.
    Programming,
    /// SDD shows nothing for it: the rule only ties the codes it names to
    /// the complaints it names.
    Codes,
}

/// One advice, with every rule that leads to it on the cars the record is
/// for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticAdvice {
    pub kind: AdviceKind,
    /// The number of the document or of the menu's item; the module for
    /// [`AdviceKind::Codes`].
    pub number: String,
    #[serde(default, skip_serializing_if = "is_unsaid")]
    pub title: Wording,
    pub ways: Vec<AdviceWay>,
}

/// One rule, or several that differ only in the complaint or the code.
///
/// It holds when all of it does: a complaint of every list of
/// [`Self::complaints`] is the driver's, a code of every list of
/// [`Self::codes`] is the car's, and every condition of [`Self::when`] holds.
/// Almost every rule has one list of each at most.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AdviceWay {
    /// SDD's weight, up to 100.
    #[serde(rename = "w")]
    pub weight: u8,
    #[serde(rename = "s", default, skip_serializing_if = "Vec::is_empty")]
    pub complaints: Vec<Vec<String>>,
    /// `PCM P0235-94`; without the last part the code of any failure type.
    #[serde(rename = "d", default, skip_serializing_if = "Vec::is_empty")]
    pub codes: Vec<Vec<String>>,
    /// Each as a routine's record writes its own: ways parted by `|`, the
    /// conditions of one by `&`, each `A=B` or `A!=B`, and for
    /// [`FULL_NUMBER_QUALIFIER`] also `<`, `<=`, `>`, `>=`.
    #[serde(rename = "q", default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<String>,
}

fn is_false(value: &bool) -> bool {
    !value
}

fn is_unsaid(wording: &Wording) -> bool {
    *wording == Wording::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(eng: &str, rus: &str, ukr: &str) -> Wording {
        Wording {
            eng: eng.into(),
            rus: rus.into(),
            ukr: ukr.into(),
        }
    }

    #[test]
    fn a_complaint_and_an_advice_are_read_back_as_they_were_written() {
        let list = ComplaintList {
            items: vec![
                Complaint {
                    id: "1".into(),
                    group: Some(said("Lamps", "Лампы", "Лампи")),
                    heading: true,
                    ..Complaint::default()
                },
                Complaint {
                    id: "2".into(),
                    up: Some("1".into()),
                    phrase: said("Lamp: On", "Лампа: Горит", "Горить лампа"),
                    when: Some("CM_QUAL_TRANS_TYPE=VAL_MANUAL".into()),
                    ..Complaint::default()
                },
            ],
        };
        let written = serde_json::to_string(&list).unwrap();
        assert_eq!(
            serde_json::from_str::<ComplaintList>(&written).unwrap(),
            list
        );
        assert!(!written.contains("rest"), "what is not so is not written");

        let advice = DiagnosticAdvice {
            kind: AdviceKind::Check,
            number: "T1".into(),
            title: said("Sensor", "Датчик", "Датчик"),
            ways: vec![AdviceWay {
                weight: 85,
                complaints: vec![vec!["2".into()]],
                codes: vec![vec!["PCM P0100-11".into()]],
                when: vec!["CM_ENGINE_TYPE=V6DIESEL".into()],
            }],
        };
        let written = serde_json::to_string(&advice).unwrap();
        assert_eq!(
            written,
            r#"{"kind":"CHECK","number":"T1","title":{"eng":"Sensor","rus":"Датчик","ukr":"Датчик"},"ways":[{"w":85,"s":[["2"]],"d":[["PCM P0100-11"]],"q":["CM_ENGINE_TYPE=V6DIESEL"]}]}"#
        );
        assert_eq!(
            serde_json::from_str::<DiagnosticAdvice>(&written).unwrap(),
            advice
        );
    }
}
