//! Which optional module this car carries, from its own configuration, as
//! SDD's data qualifies the module (ADR-0046).
//!
//! A choice in the configuration sets a qualifier — `PARAM_CCF_TV = TV_NO`
//! sets `CM_QUAL_TV = VAL_N_TV` — and SDD states three things in those
//! words: the qualifier it fits the module on, in the platform document's own
//! entry of it (since 2026-12-25), the qualifier it selects each of the
//! module's definitions by, and the qualifier it offers to configure the
//! module under. Read against the configuration one car holds, they say three
//! things and no more:
//!
//! - **not fitted**: the platform's qualifier, or one every one of the
//!   module's definitions (or, failing a word from them, every
//!   configure-module procedure) asks for, is set by this car to a value none
//!   of them accepts — the television module on a car whose configuration
//!   chose no television;
//! - **fitted**: the platform's qualifier is set to the value it names, or one
//!   of the module's definitions is selected by values this car's
//!   configuration sets, every one of them. A procedure offered is not a
//!   module fitted (the FCDIM of the first tester's L319 of 2010 was offered
//!   and never answered);
//! - **undetermined**: everything else — no statement, a definition for
//!   every car, a qualifier the configuration does not set (SDD sets the
//!   hardware ones from the module's own answer), two parameters setting one
//!   qualifier two ways, no configuration read, or the platform and another
//!   of SDD's documents contradicting each other on this car.
//!
//! The qualifiers that select a variant by year or by hardware never rule a
//! module out: a value they exclude names another variant, not an absence.

use crate::ccf::CcfParameter;
use std::collections::{BTreeMap, BTreeSet};

/// One way SDD states the module may be on a car: a definition selected by,
/// or a procedure offered under, these conditions — all of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Alternative {
    /// The definition's id or the menu item's, for the record.
    pub label: String,
    pub conditions: Vec<(String, String)>,
}

/// What SDD's data states about one optional module on one programme-year.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FamilyStatements {
    /// The platform document's own condition on the module.
    pub fitments: Vec<Alternative>,
    pub definitions: Vec<Alternative>,
    pub procedures: Vec<Alternative>,
}

/// The statements for every optional module of a car, by module family.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PresenceRules {
    pub families: BTreeMap<String, FamilyStatements>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    NotFitted,
    Fitted,
    Undetermined,
}

/// Which of SDD's statements decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Statement {
    ModuleFitment,
    ModuleDefinition,
    ConfigurationMenu,
}

/// A configuration row that decided, as the car holds it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cause {
    pub parameter: String,
    pub option: String,
    pub qualifier: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModulePresence {
    pub ecu_family: String,
    pub verdict: Verdict,
    pub statement: Option<Statement>,
    pub causes: Vec<Cause>,
}

/// Qualifier value -> the parameters and options that set it.
type Setters = BTreeMap<String, BTreeMap<String, BTreeSet<(String, String)>>>;

/// Every value each qualifier can take on this car's configuration, and
/// which parameter and option sets it.
fn reachable(layout: &[CcfParameter]) -> Setters {
    let mut found = Setters::new();
    for parameter in layout {
        for option in &parameter.options {
            for (qualifier, value) in &option.qualifiers {
                found
                    .entry(qualifier.clone())
                    .or_default()
                    .entry(value.clone())
                    .or_default()
                    .insert((parameter.name.clone(), option.name.clone()));
            }
        }
    }
    found
}

/// The values this car's configuration sets: per parameter, the option it
/// holds (by SDD's option name), through that option's maps. A name that two
/// options of one list share says what both do: which of them the car holds,
/// the name does not tell.
fn held(layout: &[CcfParameter], options: &BTreeMap<String, String>) -> Setters {
    let mut found = Setters::new();
    for parameter in layout {
        let Some(chosen) = options.get(&parameter.name) else {
            continue;
        };
        let those = parameter
            .options
            .iter()
            .filter(|option| &option.name == chosen);
        for (option, (qualifier, value)) in
            those.flat_map(|option| option.qualifiers.iter().map(move |said| (option, said)))
        {
            found
                .entry(qualifier.clone())
                .or_default()
                .entry(value.clone())
                .or_default()
                .insert((parameter.name.clone(), option.name.clone()));
        }
    }
    found
}

/// A qualifier that picks a variant — by year, series, hardware or software
/// download — rather than a module: what it excludes is another variant.
fn selects_a_variant(qualifier: &str) -> bool {
    [
        "YEAR",
        "SERIES",
        "VIN_RANGE",
        "HW",
        "HARDWARE",
        "SWDL",
        "CERT",
        "ARCHIVE",
        "V850",
    ]
    .iter()
    .any(|word| qualifier.contains(word))
}

/// A qualifier every alternative asks for, the values they accept, and the
/// values this configuration can set that none accepts.
struct Ruling {
    qualifier: String,
    accepted: BTreeSet<String>,
    excluded: BTreeSet<String>,
}

/// The configuration conditions of one statement's alternatives, and what
/// rules the module out. `None` when an alternative asks for nothing the
/// configuration speaks of — a definition for every car.
fn rulings(alternatives: &[Alternative], reachable: &Setters) -> Option<Vec<Ruling>> {
    // (qualifier, value, turned round): a menu item can ask for every car
    // but one, and such a test keeps a `!` after its name.
    let conditions: Vec<Vec<(&str, &str, bool)>> = alternatives
        .iter()
        .map(|alternative| {
            alternative
                .conditions
                .iter()
                .filter(|(qualifier, _)| qualifier.starts_with("CM_"))
                .map(|(qualifier, value)| match qualifier.strip_suffix('!') {
                    Some(name) => (name, value.as_str(), true),
                    None => (qualifier.as_str(), value.as_str(), false),
                })
                .collect()
        })
        .collect();
    if conditions.is_empty() || conditions.iter().any(Vec::is_empty) {
        return None;
    }
    let mut common: BTreeSet<&str> = conditions[0].iter().map(|(q, ..)| *q).collect();
    for alternative in &conditions[1..] {
        let these: BTreeSet<&str> = alternative.iter().map(|(q, ..)| *q).collect();
        common = common.intersection(&these).copied().collect();
    }
    let mut found = Vec::new();
    for qualifier in common {
        if selects_a_variant(qualifier) {
            continue;
        }
        let Some(values) = reachable.get(qualifier) else {
            continue;
        };
        // What each alternative accepts: the values it asks for or, where
        // it only turns some away, every other value the car can hold.
        let mut accepted: BTreeSet<String> = BTreeSet::new();
        for alternative in &conditions {
            let of = |turned: bool| {
                alternative
                    .iter()
                    .filter(move |(q, _, is)| *q == qualifier && *is == turned)
                    .map(|(_, value, _)| *value)
            };
            if of(false).next().is_some() {
                accepted.extend(of(false).map(str::to_string));
            } else {
                let refused: BTreeSet<&str> = of(true).collect();
                accepted.extend(
                    values
                        .keys()
                        .filter(|value| !refused.contains(value.as_str()))
                        .cloned(),
                );
            }
        }
        let excluded: BTreeSet<String> = values
            .keys()
            .filter(|value| !accepted.contains(*value))
            .cloned()
            .collect();
        if !excluded.is_empty() {
            found.push(Ruling {
                qualifier: qualifier.to_string(),
                accepted,
                excluded,
            });
        }
    }
    Some(found)
}

fn causes(held: &Setters, qualifier: &str, values: &BTreeSet<String>) -> Vec<Cause> {
    let mut found: Vec<Cause> = held
        .get(qualifier)
        .into_iter()
        .flatten()
        .filter(|(value, _)| values.contains(*value))
        .flat_map(|(value, rows)| {
            rows.iter().map(move |(parameter, option)| Cause {
                parameter: parameter.clone(),
                option: option.clone(),
                qualifier: qualifier.to_string(),
                value: value.clone(),
            })
        })
        .collect();
    found.sort();
    found
}

/// Ruled out: the car holds a value of a ruling qualifier that is excluded,
/// and none that is accepted. Two parameters disagreeing rule nothing out.
fn ruled_out(rulings: &[Ruling], held: &Setters) -> Option<Vec<Cause>> {
    rulings.iter().find_map(|ruling| {
        let values: BTreeSet<String> = held
            .get(&ruling.qualifier)
            .map(|values| values.keys().cloned().collect())
            .unwrap_or_default();
        let excluded = values.iter().any(|value| ruling.excluded.contains(value));
        let accepted = values.iter().any(|value| ruling.accepted.contains(value));
        (excluded && !accepted).then(|| causes(held, &ruling.qualifier, &ruling.excluded))
    })
}

/// Selected: one alternative whose every configuration condition is the
/// one value the car holds for that qualifier, and which asks for at least
/// one thing beyond a variant — a definition selected by the year alone says
/// the year, not the module.
fn selected(alternatives: &[Alternative], held: &Setters) -> Option<Vec<Cause>> {
    alternatives.iter().find_map(|alternative| {
        let conditions: Vec<&(String, String)> = alternative
            .conditions
            .iter()
            .filter(|(qualifier, _)| qualifier.starts_with("CM_"))
            .collect();
        if !conditions
            .iter()
            .any(|(qualifier, _)| !selects_a_variant(qualifier))
        {
            return None;
        }
        let satisfied = conditions.iter().all(|(qualifier, value)| {
            held.get(qualifier)
                .is_some_and(|values| values.len() == 1 && values.contains_key(value))
        });
        satisfied.then(|| {
            let mut found: Vec<Cause> = conditions
                .iter()
                .flat_map(|(qualifier, value)| {
                    causes(held, qualifier, &BTreeSet::from([value.clone()]))
                })
                .collect();
            found.sort();
            found.dedup();
            found
        })
    })
}

/// The verdict for every optional module the rules speak of, given the
/// configuration's layout and the option each parameter holds.
pub fn evaluate(
    rules: &PresenceRules,
    layout: &[CcfParameter],
    options: &BTreeMap<String, String>,
) -> Vec<ModulePresence> {
    let reachable = reachable(layout);
    let held = held(layout, options);
    rules
        .families
        .iter()
        .map(|(family, statements)| {
            let says = |statement, alternatives: &[Alternative]| {
                let rulings = rulings(alternatives, &reachable)?;
                let (verdict, causes) = match ruled_out(&rulings, &held) {
                    Some(causes) => (Verdict::NotFitted, causes),
                    // A procedure offered is not a module fitted.
                    None if statement == Statement::ConfigurationMenu => return None,
                    None => (Verdict::Fitted, selected(alternatives, &held)?),
                };
                Some(ModulePresence {
                    ecu_family: family.clone(),
                    verdict,
                    statement: Some(statement),
                    causes,
                })
            };
            let own = says(Statement::ModuleFitment, &statements.fitments);
            let other = says(Statement::ModuleDefinition, &statements.definitions)
                .or_else(|| says(Statement::ConfigurationMenu, &statements.procedures));
            let decided = match (own, other) {
                (Some(own), Some(other)) if own.verdict != other.verdict => None,
                (own, other) => own.or(other),
            };
            decided.unwrap_or_else(|| ModulePresence {
                ecu_family: family.clone(),
                verdict: Verdict::Undetermined,
                statement: None,
                causes: Vec::new(),
            })
        })
        .collect()
}

/// `ID=VALUE&ID=VALUE`, as the ingest encodes a condition. A test a menu
/// item turns round is `ID!=VALUE`, and keeps the `!` after its name here.
pub fn parse_condition(text: &str) -> Vec<(String, String)> {
    text.split('&')
        .filter_map(|part| {
            let (id, value) = part.split_once('=')?;
            let unescape = |text: &str| {
                text.replace("%3D", "=")
                    .replace("%26", "&")
                    .replace("%3B", ";")
                    .replace("%25", "%")
                    .trim()
                    .to_string()
            };
            let (id, value) = (unescape(id), unescape(value));
            (!id.is_empty() && !value.is_empty()).then_some((id, value))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ccf::CcfOption;

    fn option(name: &str, value: u64, maps: &[(&str, &str)]) -> CcfOption {
        CcfOption {
            value,
            name: name.into(),
            code: String::new(),
            text_en: String::new(),
            text_ru: String::new(),
            qualifiers: maps
                .iter()
                .map(|(q, v)| (q.to_string(), v.to_string()))
                .collect(),
        }
    }

    fn parameter(name: &str, options: Vec<CcfOption>) -> CcfParameter {
        CcfParameter {
            block: "CCF".into(),
            name: name.into(),
            start_byte: 0,
            stop_byte: 0,
            start_bit: 0,
            stop_bit: 7,
            mask: 0xFF,
            kind: "ENUM".into(),
            display: true,
            edit: false,
            scope: "base".into(),
            group: String::new(),
            group_title_en: String::new(),
            group_title_ru: String::new(),
            title_en: String::new(),
            title_ru: String::new(),
            options,
        }
    }

    /// A synthetic configuration in the shape SDD's maps take: a screen
    /// that sets one qualifier, a tuner that sets the same one, an audio
    /// level with three values, a year, and a heater.
    fn layout() -> Vec<CcfParameter> {
        vec![
            parameter(
                "PARAM_SYNTH_SCREEN",
                vec![
                    option("UNDEF", 0, &[]),
                    option("SCREEN", 1, &[("CM_QUAL_SYNTH_TV", "VAL_TV")]),
                    option("NO_SCREEN", 3, &[("CM_QUAL_SYNTH_TV", "VAL_N_TV")]),
                ],
            ),
            parameter(
                "PARAM_SYNTH_TUNER",
                vec![
                    option("NO_TUNER", 1, &[("CM_QUAL_SYNTH_TV", "VAL_N_TV")]),
                    option("TUNER", 2, &[("CM_QUAL_SYNTH_TV", "VAL_TV")]),
                ],
            ),
            parameter(
                "PARAM_SYNTH_AUDIO",
                vec![
                    option("LOW", 1, &[("CM_QUAL_SYNTH_AUDIO", "VAL_LOW")]),
                    option("MID", 2, &[("CM_QUAL_SYNTH_AUDIO", "VAL_MID")]),
                    option("HIGH", 3, &[("CM_QUAL_SYNTH_AUDIO", "VAL_HIGH")]),
                ],
            ),
            parameter(
                "PARAM_SYNTH_YEAR",
                vec![
                    option("Y10", 1, &[("CM_QUAL_CCF_MODEL_YEAR", "VAL_201000")]),
                    option("Y11", 2, &[("CM_QUAL_CCF_MODEL_YEAR", "VAL_201100")]),
                ],
            ),
            parameter(
                "PARAM_SYNTH_HEATER",
                vec![
                    option("FALSE", 0, &[("CM_QUAL_SYNTH_HEATER", "VAL_N_HEATER")]),
                    option("TRUE", 1, &[("CM_QUAL_SYNTH_HEATER", "VAL_HEATER")]),
                ],
            ),
        ]
    }

    fn alternative(label: &str, conditions: &[(&str, &str)]) -> Alternative {
        Alternative {
            label: label.into(),
            conditions: conditions
                .iter()
                .map(|(q, v)| (q.to_string(), v.to_string()))
                .collect(),
        }
    }

    fn rules() -> PresenceRules {
        let mut families = BTreeMap::new();
        // One definition, selected by the television qualifier.
        families.insert(
            "SYNTHTV".to_string(),
            FamilyStatements {
                fitments: Vec::new(),
                definitions: vec![alternative(
                    "SYNTHTV_SYSTEM_A_4",
                    &[("CM_QUAL_SYNTH_TV", "VAL_TV")],
                )],
                procedures: vec![alternative("42100", &[("CM_QUAL_SYNTH_TV", "VAL_TV")])],
            },
        );
        // Definitions for every audio level: a variant, never an absence.
        families.insert(
            "SYNTHACM".to_string(),
            FamilyStatements {
                fitments: Vec::new(),
                definitions: ["VAL_LOW", "VAL_MID", "VAL_HIGH"]
                    .iter()
                    .map(|value| {
                        alternative("SYNTHACM_SYSTEM_A_1", &[("CM_QUAL_SYNTH_AUDIO", value)])
                    })
                    .collect(),
                procedures: Vec::new(),
            },
        );
        // The amplifier exists only on the high level.
        families.insert(
            "SYNTHAMP".to_string(),
            FamilyStatements {
                fitments: Vec::new(),
                definitions: vec![alternative(
                    "SYNTHAMP_SYSTEM_A_3",
                    &[("CM_QUAL_SYNTH_AUDIO", "VAL_HIGH")],
                )],
                procedures: Vec::new(),
            },
        );
        // A definition for every car; the menu offers it only with a heater.
        families.insert(
            "SYNTHHTR".to_string(),
            FamilyStatements {
                fitments: Vec::new(),
                definitions: vec![alternative("SYNTHHTR_SYSTEM_A_4", &[])],
                procedures: vec![alternative(
                    "42850",
                    &[("CM_QUAL_SYNTH_HEATER", "VAL_HEATER")],
                )],
            },
        );
        // Definitions by year: what a year excludes is another variant.
        families.insert(
            "SYNTHCCM".to_string(),
            FamilyStatements {
                fitments: Vec::new(),
                definitions: vec![alternative(
                    "SYNTHCCM_SYSTEM_A_3",
                    &[("CM_QUAL_CCF_MODEL_YEAR", "VAL_201000")],
                )],
                procedures: Vec::new(),
            },
        );
        // A hardware qualifier SDD sets from the module's own answer.
        families.insert(
            "SYNTHVIM".to_string(),
            FamilyStatements {
                fitments: Vec::new(),
                definitions: vec![
                    alternative(
                        "SYNTHVIM_SYSTEM_A_3",
                        &[("CM_QUAL_HARDWARE_ID", "VAL_OLD_HW")],
                    ),
                    alternative(
                        "SYNTHVIM_SYSTEM_A_3",
                        &[("CM_QUAL_HARDWARE_ID", "VAL_NEW_HW")],
                    ),
                ],
                procedures: Vec::new(),
            },
        );
        // Offered by the menu, nothing in the definitions: never "fitted".
        families.insert(
            "SYNTHDIM".to_string(),
            FamilyStatements {
                fitments: Vec::new(),
                definitions: vec![alternative("SYNTHDIM_SYSTEM_A_2", &[])],
                procedures: vec![alternative("40800", &[("CM_QUAL_SYNTH_AUDIO", "VAL_HIGH")])],
            },
        );
        PresenceRules { families }
    }

    fn car(choices: &[(&str, &str)]) -> BTreeMap<String, String> {
        choices
            .iter()
            .map(|(p, o)| (p.to_string(), o.to_string()))
            .collect()
    }

    fn verdicts(
        choices: &[(&str, &str)],
    ) -> BTreeMap<String, (Verdict, Option<Statement>, Vec<Cause>)> {
        evaluate(&rules(), &layout(), &car(choices))
            .into_iter()
            .map(|presence| {
                (
                    presence.ecu_family,
                    (presence.verdict, presence.statement, presence.causes),
                )
            })
            .collect()
    }

    fn cause(parameter: &str, option: &str, qualifier: &str, value: &str) -> Cause {
        Cause {
            parameter: parameter.into(),
            option: option.into(),
            qualifier: qualifier.into(),
            value: value.into(),
        }
    }

    #[test]
    fn a_car_without_the_option_is_told_the_module_is_not_fitted_and_why() {
        let found = verdicts(&[
            ("PARAM_SYNTH_SCREEN", "NO_SCREEN"),
            ("PARAM_SYNTH_TUNER", "NO_TUNER"),
            ("PARAM_SYNTH_AUDIO", "MID"),
            ("PARAM_SYNTH_YEAR", "Y11"),
            ("PARAM_SYNTH_HEATER", "FALSE"),
        ]);
        assert_eq!(
            found["SYNTHTV"],
            (
                Verdict::NotFitted,
                Some(Statement::ModuleDefinition),
                vec![
                    cause(
                        "PARAM_SYNTH_SCREEN",
                        "NO_SCREEN",
                        "CM_QUAL_SYNTH_TV",
                        "VAL_N_TV"
                    ),
                    cause(
                        "PARAM_SYNTH_TUNER",
                        "NO_TUNER",
                        "CM_QUAL_SYNTH_TV",
                        "VAL_N_TV"
                    ),
                ]
            )
        );
        assert_eq!(found["SYNTHAMP"].0, Verdict::NotFitted);
        // The menu rules the heater module out where its definitions cannot.
        assert_eq!(
            found["SYNTHHTR"],
            (
                Verdict::NotFitted,
                Some(Statement::ConfigurationMenu),
                vec![cause(
                    "PARAM_SYNTH_HEATER",
                    "FALSE",
                    "CM_QUAL_SYNTH_HEATER",
                    "VAL_N_HEATER"
                )]
            )
        );
        assert_eq!(found["SYNTHDIM"].0, Verdict::NotFitted);
        // A definition for every level is a variant: fitted on this one.
        assert_eq!(found["SYNTHACM"].0, Verdict::Fitted);
        // A year another definition would serve is not an absence.
        assert_eq!(found["SYNTHCCM"].0, Verdict::Undetermined);
        // SDD sets the hardware qualifier from the module, not the car.
        assert_eq!(found["SYNTHVIM"].0, Verdict::Undetermined);
    }

    #[test]
    fn a_car_with_the_option_is_told_the_module_is_fitted_only_where_a_definition_says_so() {
        let found = verdicts(&[
            ("PARAM_SYNTH_SCREEN", "SCREEN"),
            ("PARAM_SYNTH_TUNER", "TUNER"),
            ("PARAM_SYNTH_AUDIO", "HIGH"),
            ("PARAM_SYNTH_YEAR", "Y10"),
            ("PARAM_SYNTH_HEATER", "TRUE"),
        ]);
        assert_eq!(
            found["SYNTHTV"],
            (
                Verdict::Fitted,
                Some(Statement::ModuleDefinition),
                vec![
                    cause("PARAM_SYNTH_SCREEN", "SCREEN", "CM_QUAL_SYNTH_TV", "VAL_TV"),
                    cause("PARAM_SYNTH_TUNER", "TUNER", "CM_QUAL_SYNTH_TV", "VAL_TV"),
                ]
            )
        );
        assert_eq!(found["SYNTHAMP"].0, Verdict::Fitted);
        // The menu offering a procedure is not a module fitted.
        assert_eq!(found["SYNTHHTR"].0, Verdict::Undetermined);
        assert_eq!(found["SYNTHDIM"].0, Verdict::Undetermined);
        // The year its one definition asks for, held: still only a
        // variant's word, so nothing is claimed.
        assert_eq!(found["SYNTHCCM"].0, Verdict::Undetermined);
    }

    #[test]
    fn two_parameters_disagreeing_or_no_configuration_decide_nothing() {
        let found = verdicts(&[
            ("PARAM_SYNTH_SCREEN", "NO_SCREEN"),
            ("PARAM_SYNTH_TUNER", "TUNER"),
        ]);
        assert_eq!(found["SYNTHTV"], (Verdict::Undetermined, None, Vec::new()));
        let nothing = verdicts(&[]);
        assert!(nothing
            .values()
            .all(|(verdict, _, _)| *verdict == Verdict::Undetermined));
        // An option the layout does not list, or one that maps nothing.
        let undefined = verdicts(&[
            ("PARAM_SYNTH_SCREEN", "UNDEF"),
            ("PARAM_SYNTH_TUNER", "GONE"),
        ]);
        assert_eq!(undefined["SYNTHTV"].0, Verdict::Undetermined);
    }

    /// SDD calls two options of one setting by one name: of a Range Rover of
    /// 2016 "rear air conditioning" says both that there is none and that there
    /// is, and a transfer box of one speed is called as the one of two. The
    /// name was read as the first of them, and the module that answers for the
    /// second was said not to be in the car (2027-01-02).
    #[test]
    fn a_name_two_options_share_rules_nothing_out() {
        let layout = [parameter(
            "PARAM_SYNTH_REAR",
            vec![
                option("NONE", 1, &[("CM_QUAL_SYNTH_REAR", "VAL_N_REAR")]),
                option("REAR", 9, &[("CM_QUAL_SYNTH_REAR", "VAL_N_REAR")]),
                option("REAR", 10, &[("CM_QUAL_SYNTH_REAR", "VAL_REAR")]),
            ],
        )];
        let mut rules = PresenceRules::default();
        rules.families.insert(
            "SYNTHREAR".to_string(),
            FamilyStatements {
                fitments: vec![alternative("", &[("CM_QUAL_SYNTH_REAR", "VAL_REAR")])],
                ..FamilyStatements::default()
            },
        );
        let verdict =
            |said: &str| evaluate(&rules, &layout, &car(&[("PARAM_SYNTH_REAR", said)]))[0].verdict;
        assert_eq!(verdict("REAR"), Verdict::Undetermined);
        assert_eq!(verdict("NONE"), Verdict::NotFitted);
    }

    /// The platform document's own condition on a module says both that it is
    /// fitted and that it is not, where the other two statements know nothing
    /// or, as the menu, never say "fitted". A car that sets nothing of it, or
    /// sets it two ways, leaves the word to them; and where SDD's documents
    /// contradict each other nothing is claimed.
    #[test]
    fn the_platforms_own_condition_says_fitted_and_not_fitted() {
        let mut rules = PresenceRules::default();
        let television = || vec![alternative("", &[("CM_QUAL_SYNTH_TV", "VAL_TV")])];
        rules.families.insert(
            "SYNTHTV".to_string(),
            FamilyStatements {
                fitments: television(),
                definitions: vec![alternative("SYNTHTV_SYSTEM_A_4", &[])],
                procedures: vec![alternative("42100", &[("CM_QUAL_SYNTH_TV", "VAL_TV")])],
            },
        );
        rules.families.insert(
            "SYNTHDIM".to_string(),
            FamilyStatements {
                fitments: television(),
                definitions: vec![alternative(
                    "SYNTHDIM_SYSTEM_A_2",
                    &[("CM_QUAL_SYNTH_AUDIO", "VAL_HIGH")],
                )],
                procedures: Vec::new(),
            },
        );
        let verdicts = |choices: &[(&str, &str)]| {
            evaluate(&rules, &layout(), &car(choices))
                .into_iter()
                .map(|found| (found.verdict, found.statement, found.causes))
                .collect::<Vec<_>>()
        };
        let screen = |option: &str, value: &str| {
            vec![cause(
                "PARAM_SYNTH_SCREEN",
                option,
                "CM_QUAL_SYNTH_TV",
                value,
            )]
        };
        let own = Some(Statement::ModuleFitment);
        assert_eq!(
            verdicts(&[("PARAM_SYNTH_SCREEN", "SCREEN")]),
            vec![(Verdict::Fitted, own, screen("SCREEN", "VAL_TV")); 2]
        );
        assert_eq!(
            verdicts(&[("PARAM_SYNTH_SCREEN", "NO_SCREEN")]),
            vec![(Verdict::NotFitted, own, screen("NO_SCREEN", "VAL_N_TV")); 2]
        );
        let unknown = (Verdict::Undetermined, None, Vec::new());
        let two_ways = [
            ("PARAM_SYNTH_SCREEN", "NO_SCREEN"),
            ("PARAM_SYNTH_TUNER", "TUNER"),
        ];
        assert_eq!(verdicts(&two_ways), vec![unknown.clone(); 2]);
        // Two parameters disagree and the definitions still know their own.
        let found = verdicts(&[&two_ways[..], &[("PARAM_SYNTH_AUDIO", "LOW")]].concat());
        assert_eq!(found[0].0, Verdict::NotFitted);
        assert_eq!(found[0].1, Some(Statement::ModuleDefinition));
        // The platform says "not fitted" and a definition is selected.
        let against = verdicts(&[
            ("PARAM_SYNTH_SCREEN", "NO_SCREEN"),
            ("PARAM_SYNTH_AUDIO", "HIGH"),
        ]);
        assert_eq!(against[0], unknown);
        assert_eq!(against[1].0, Verdict::NotFitted);
    }

    #[test]
    fn a_condition_reads_back_as_the_ingest_wrote_it() {
        assert_eq!(
            parse_condition("CM_QUAL_TV=VAL_TV&CM_QUAL_X=A%26B%3DC&=VAL_NO_ID&BROKEN"),
            vec![
                ("CM_QUAL_TV".to_string(), "VAL_TV".to_string()),
                ("CM_QUAL_X".to_string(), "A&B=C".to_string()),
            ]
        );
        assert!(parse_condition("").is_empty());
    }

    /// SDD's menu can offer a module's procedure on every car but one
    /// (`operator="NOT"`). Until 2026-12-19 the test was read as it stood,
    /// and the module was ruled out on every car but that one.
    #[test]
    fn a_procedure_of_every_car_but_one_rules_the_module_out_on_that_one_alone() {
        let mut rules = PresenceRules::default();
        rules.families.insert(
            "SYNTHAUX".to_string(),
            FamilyStatements {
                fitments: Vec::new(),
                definitions: Vec::new(),
                procedures: vec![alternative(
                    "41900",
                    &[("CM_QUAL_SYNTH_HEATER!", "VAL_HEATER")],
                )],
            },
        );
        let verdict = |heater: &str| {
            let found = evaluate(&rules, &layout(), &car(&[("PARAM_SYNTH_HEATER", heater)]));
            (
                found[0].verdict,
                found[0].statement,
                found[0].causes.clone(),
            )
        };
        assert_eq!(
            verdict("TRUE"),
            (
                Verdict::NotFitted,
                Some(Statement::ConfigurationMenu),
                vec![cause(
                    "PARAM_SYNTH_HEATER",
                    "TRUE",
                    "CM_QUAL_SYNTH_HEATER",
                    "VAL_HEATER"
                )]
            )
        );
        assert_eq!(verdict("FALSE").0, Verdict::Undetermined);
        assert_eq!(
            parse_condition("CM_QUAL_SYNTH_HEATER!=VAL_HEATER"),
            vec![(
                "CM_QUAL_SYNTH_HEATER!".to_string(),
                "VAL_HEATER".to_string()
            )]
        );
    }
}
