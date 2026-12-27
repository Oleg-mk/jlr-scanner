//! A condition of SDD's rules in the words the library asks by.

use crate::routine_profile::{qualifier_name, ENGINE_SUB_TYPE_QUALIFIER};
use std::fmt;

/// What SDD asks of its own session and not of a car, with the value it has
/// in one of ours: signed in without the maker's restricted menus, as a
/// workshop that is no dealer, the car's data read.
const OF_THE_SESSION: [(&str, &str); 3] = [
    ("CM_QUAL_NOT_RESTRICTED", "FALSE"),
    ("REPAIRER_TYPE", "REPAIRER_NOT_ACCREDITED"),
    ("INITIAL_DATA_LOADED", "TRUE"),
];

/// Two more old names of the engine's, which only these files use.
const OLD_NAMES: [(&str, &str); 2] = [("CM_TYPE", "type"), ("CM_SUBTYPE", "subtype")];

/// The capacity asked for by another name: `VAL_SIZE_2_7_L`.
const ENGINE_SIZE: (&str, &str) = ("CM_QUAL_ENGINE_SIZE", "VAL_SIZE_");

/// One test: what is compared, how, and with what. The operators are those a
/// record writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Test {
    pub qualifier: String,
    pub operator: &'static str,
    pub value: String,
}

impl Test {
    pub fn is(qualifier: &str, value: &str) -> Self {
        let (qualifier, value) = (qualifier.trim(), value.trim());
        let (size, prefix) = ENGINE_SIZE;
        if qualifier == size {
            if let Some(litres) = value.strip_prefix(prefix).and_then(litres) {
                return Self {
                    qualifier: ENGINE_SUB_TYPE_QUALIFIER.into(),
                    operator: "=",
                    value: litres,
                };
            }
        }
        let older = OLD_NAMES
            .iter()
            .find(|(old, _)| *old == qualifier)
            .map_or(qualifier, |(_, name)| name);
        Self {
            qualifier: qualifier_name(older),
            operator: "=",
            value: value.to_string(),
        }
    }

    /// A comparison by the words SDD's own knows; `None` for any other
    /// spelling.
    pub fn by(comparator: &str, qualifier: &str, value: &str) -> Option<Self> {
        let operator = match comparator.trim() {
            "Equals" => "=",
            "Greater Than" => ">",
            "Greater Than Or Equal To" => ">=",
            "Less Than" => "<",
            "Less Than Or Equal To" => "<=",
            _ => return None,
        };
        Some(Self {
            operator,
            ..Self::is(qualifier, value)
        })
    }
}

impl fmt::Display for Test {
    fn fmt(&self, form: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(form, "{}{}{}", self.qualifier, self.operator, self.value)
    }
}

/// Whether a test comes out the same in every session of ours.
pub(super) fn settled(test: &Test) -> Option<bool> {
    OF_THE_SESSION
        .iter()
        .find(|(qualifier, _)| *qualifier == test.qualifier)
        .map(|(_, value)| *value == test.value)
}

/// The opposite of a written condition.
pub(super) fn turned(text: &str) -> String {
    const OPPOSITES: [(&str, &str); 6] = [
        ("!=", "="),
        (">=", "<"),
        ("<=", ">"),
        (">", "<="),
        ("<", ">="),
        ("=", "!="),
    ];
    // The first operator in the text is the condition's; of two that begin
    // at one place the longer.
    OPPOSITES
        .iter()
        .filter_map(|(operator, opposite)| Some((text.find(operator)?, operator, opposite)))
        .min_by_key(|(at, operator, _)| (*at, usize::MAX - operator.len()))
        .map(|(at, operator, opposite)| {
            format!("{}{opposite}{}", &text[..at], &text[at + operator.len()..])
        })
        .unwrap_or_else(|| text.to_string())
}

/// `2_7_L` as SDD writes a capacity: `2.7L`, whole litres without a decimal.
fn litres(text: &str) -> Option<String> {
    let (whole, tenths) = text.strip_suffix("_L")?.split_once('_')?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(whole) || !digits(tenths) {
        return None;
    }
    Some(match tenths {
        "0" => format!("{whole}L"),
        _ => format!("{whole}.{tenths}L"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_condition_is_written_by_the_names_the_library_keeps() {
        assert_eq!(
            Test::is("CM_TYPE", "V6DIESEL").to_string(),
            "CM_ENGINE_TYPE=V6DIESEL"
        );
        assert_eq!(
            Test::is("SUBTYPE", " 3L ").to_string(),
            "CM_ENGINE_SUB_TYPE=3L"
        );
        assert_eq!(
            Test::is("CM_QUAL_ENGINE_SIZE", "VAL_SIZE_3_0_L").to_string(),
            "CM_ENGINE_SUB_TYPE=3L"
        );
        assert_eq!(
            Test::by(
                "Less Than Or Equal To",
                "CM_THEFULLVIN",
                "SAL??????9???????"
            )
            .map(|test| test.to_string()),
            Some("CM_THEFULLVIN<=SAL??????9???????".into())
        );
        assert_eq!(
            Test::by("Less Than or Equal To", "CM_THEFULLVIN", "SAL"),
            None
        );
    }

    #[test]
    fn a_condition_turned_round_is_its_opposite() {
        for (one, other) in [("A=B", "A!=B"), ("A<B", "A>=B"), ("A>B", "A<=B")] {
            assert_eq!(turned(one), other);
            assert_eq!(turned(other), one);
        }
    }

    #[test]
    fn what_is_asked_of_the_session_is_settled_here() {
        assert_eq!(
            settled(&Test::is("CM_QUAL_NOT_RESTRICTED", "TRUE")),
            Some(false)
        );
        assert_eq!(
            settled(&Test::is("CM_QUAL_NOT_RESTRICTED", "FALSE")),
            Some(true)
        );
        assert_eq!(
            settled(&Test::is("REPAIRER_TYPE", "REPAIRER_ACCREDITED")),
            Some(false)
        );
        assert_eq!(settled(&Test::is("CM_TYPE", "V6DIESEL")), None);
    }
}
