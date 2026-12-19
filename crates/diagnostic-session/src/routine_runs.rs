//! How a routine is run on one car, or why this product does not run it
//! (`ADR-0036`, amendment of 2026-12-19).
//!
//! A module's index says the routine exists; SDD's run profile says how SDD
//! runs it, as `sdd-ingest`'s `routine_profile` records it. Here the two are
//! put together for one module of one car: the procedures that may be this
//! car's are gathered, and either they come to one way of running the
//! routine - the session, the byte after its number, the time, whether its
//! results are asked for - or the reason they do not is said.
//!
//! Nothing here guesses a way SDD does not state. A routine SDD unlocks the
//! module for stays listed with that as its reason: this product opens no
//! module's security.

use app_contracts::{RoutineRunPlan, RoutineWithheld};
use knowledge::{
    ApplicabilityResolution, ClaimKey, DimensionConstraint, KnowledgeQueryResult, KnowledgeValue,
};
use std::collections::{BTreeMap, BTreeSet};
use uds_execution::{RoutineRun, RoutineSession};

/// Namespace of how SDD runs a routine (`sdd-ingest`'s
/// `ROUTINE_RUN_NAMESPACE`); a test asserts the two literals agree.
pub(crate) const ROUTINE_RUN_NAMESPACE: &str = "sdd_module_routine_run";

/// One procedure of SDD's run profile for a routine of this module.
#[derive(Clone, Debug)]
pub(crate) struct RoutineWay {
    /// SDD opens the module's security first.
    protected: bool,
    /// The session, where SDD names the one this product can put a module in.
    session: Option<RoutineSession>,
    time_ms: u32,
    /// What follows the number in the start: nothing, or one byte. `None`
    /// for anything longer, and for bytes SDD computes as it goes.
    option: Option<Option<u8>>,
    /// How the first byte of the results is judged, where SDD asks for them.
    results: Option<String>,
    /// The procedure is one engine's, and this car's engine is not stated.
    engine_open: bool,
}

/// The procedures that may be this car's, by the routine's number.
pub(crate) type RoutineWays = BTreeMap<u16, Vec<RoutineWay>>;

/// The run procedures among one module's records for one car.
pub(crate) fn routine_ways(result: &KnowledgeQueryResult, engine_stated: bool) -> RoutineWays {
    let mut ways = RoutineWays::new();
    for entry in &result.records {
        if entry.applicability_resolution == ApplicabilityResolution::NotApplicable {
            continue;
        }
        let ClaimKey::IdentifierDefinition { namespace } = &entry.record.key else {
            continue;
        };
        if namespace != ROUTINE_RUN_NAMESPACE {
            continue;
        }
        let KnowledgeValue::IdentifierDefinition {
            identifier,
            encoding: Some(encoding),
            ..
        } = &entry.record.value
        else {
            continue;
        };
        let Some(number) = routine_number(identifier) else {
            continue;
        };
        let engine_open = !engine_stated
            && matches!(
                entry.record.applicability.powertrain,
                DimensionConstraint::OneOf { .. }
            );
        ways.entry(number)
            .or_default()
            .push(way(encoding, engine_open));
    }
    ways
}

/// A routine's number as the library writes it: `0x0406`.
pub(crate) fn routine_number(identifier: &str) -> Option<u16> {
    u16::from_str_radix(identifier.trim().trim_start_matches("0x"), 16).ok()
}

fn way(encoding: &str, engine_open: bool) -> RoutineWay {
    let fields = crate::parse_encoding(encoding);
    let field = |name: &str| fields.get(name).map(String::as_str).unwrap_or_default();
    RoutineWay {
        protected: field("access") != "open",
        session: match field("session") {
            "01" => Some(RoutineSession::Default),
            "03" => Some(RoutineSession::Extended),
            _ => None,
        },
        time_ms: field("time_ms").parse().unwrap_or_default(),
        option: match field("start") {
            "" => Some(None),
            one if one.len() == 2 => u8::from_str_radix(one, 16).ok().map(Some),
            _ => None,
        },
        results: (field("results") == "yes").then(|| field("answer").to_string()),
        engine_open,
    }
}

/// The one way SDD runs this routine on this car, among the procedures that
/// may be the car's, where the byte after the number is one the reviewed
/// line covers.
pub(crate) fn plan(
    ways: &[RoutineWay],
    covered: &[Option<u8>],
) -> Result<RoutineRunPlan, RoutineWithheld> {
    let ours: Vec<(&RoutineWay, RoutineSession, Option<u8>)> = ways
        .iter()
        .filter(|way| !way.protected)
        .filter_map(|way| Some((way, way.session?, way.option?)))
        .filter(|(_, _, option)| covered.contains(option))
        .collect();
    if ours.is_empty() {
        return Err(if ways.iter().any(|way| way.protected) {
            RoutineWithheld::ProtectedAccess
        } else {
            RoutineWithheld::NoProcedure
        });
    }
    // Every way belongs to an engine, and which engine the car has is not
    // known: whether any of them is this car's is not known either.
    if ours.iter().all(|(way, ..)| way.engine_open) {
        return Err(RoutineWithheld::EngineNotStated);
    }
    let options: BTreeSet<Option<u8>> = ours.iter().map(|(_, _, option)| *option).collect();
    if options.len() > 1 {
        return Err(if ours.iter().any(|(way, ..)| way.engine_open) {
            RoutineWithheld::EngineNotStated
        } else {
            RoutineWithheld::SeveralWays
        });
    }
    // Two procedures of one command in two sessions: SDD offers both on one
    // car, and the module's index allows every routine in the extended one.
    let session = if ours
        .iter()
        .any(|(_, session, _)| *session == RoutineSession::Extended)
    {
        RoutineSession::Extended
    } else {
        RoutineSession::Default
    };
    let chosen = || {
        ours.iter()
            .filter(|(_, theirs, _)| *theirs == session)
            .map(|(way, ..)| way)
    };
    Ok(RoutineRunPlan {
        session: match session {
            RoutineSession::Default => "01",
            RoutineSession::Extended => "03",
        }
        .into(),
        time_ms: chosen().map(|way| way.time_ms).max().unwrap_or_default(),
        start_option: options
            .into_iter()
            .next()
            .flatten()
            .map(|option| format!("{option:02X}")),
        results: chosen().find_map(|way| way.results.clone()),
    })
}

/// The plan as the execution layer takes it; `None` for a session or a byte
/// that is not one of ours.
pub fn routine_run(plan: &RoutineRunPlan) -> Option<RoutineRun> {
    Some(RoutineRun {
        session: match plan.session.as_str() {
            "01" => RoutineSession::Default,
            "03" => RoutineSession::Extended,
            _ => return None,
        },
        option: match &plan.start_option {
            None => None,
            Some(text) => Some(u8::from_str_radix(text, 16).ok()?),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(encoding: &str) -> RoutineWay {
        way(&format!("access=open;{encoding}"), false)
    }

    fn one_engines(encoding: &str) -> RoutineWay {
        way(&format!("access=open;{encoding}"), true)
    }

    fn protected() -> RoutineWay {
        way("access=protected", false)
    }

    const PLAIN: &[Option<u8>] = &[None];
    const PLAIN_OR_ZERO: &[Option<u8>] = &[None, Some(0)];

    #[test]
    fn one_procedure_is_the_way() {
        let plan = plan(
            &[open("session=01;time_ms=5000;results=yes;answer=state")],
            PLAIN,
        )
        .unwrap();
        assert_eq!(plan.session, "01");
        assert_eq!(plan.time_ms, 5000);
        assert_eq!(plan.start_option, None);
        assert_eq!(plan.results.as_deref(), Some("state"));
        assert_eq!(
            routine_run(&plan),
            Some(RoutineRun {
                session: RoutineSession::Default,
                option: None,
            })
        );
    }

    #[test]
    fn the_byte_must_be_one_the_reviewed_line_covers() {
        let way = [open("session=03;time_ms=1000;start=00")];
        assert_eq!(
            plan(&way, PLAIN_OR_ZERO).unwrap().start_option.as_deref(),
            Some("00")
        );
        // Another function of the same number: SDD does not run this reset
        // on this car at all.
        for other in ["start=0B", "start=0B01", "start=stored"] {
            assert_eq!(
                plan(&[open(&format!("session=03;{other}"))], PLAIN_OR_ZERO),
                Err(RoutineWithheld::NoProcedure),
                "{other}"
            );
        }
    }

    #[test]
    fn a_module_sdd_unlocks_first_is_not_run_and_one_it_runs_open_is() {
        assert_eq!(
            plan(&[protected()], PLAIN),
            Err(RoutineWithheld::ProtectedAccess)
        );
        assert_eq!(plan(&[], PLAIN), Err(RoutineWithheld::NoProcedure));
        // The same command, once behind the security and once without it.
        assert!(plan(&[protected(), open("session=01;time_ms=5000")], PLAIN).is_ok());
        // A session left as it is found is not one this product runs in.
        assert_eq!(
            plan(&[open("time_ms=5000")], PLAIN),
            Err(RoutineWithheld::NoProcedure)
        );
    }

    #[test]
    fn one_command_in_two_sessions_is_run_in_the_extended_one_with_its_own_time() {
        let plan = plan(
            &[
                open("session=01;time_ms=20000;results=yes;answer=any"),
                open("session=03;time_ms=6000"),
            ],
            PLAIN,
        )
        .unwrap();
        assert_eq!(plan.session, "03");
        assert_eq!(plan.time_ms, 6000);
        assert_eq!(plan.results, None);
    }

    #[test]
    fn two_commands_are_several_ways_until_the_engine_tells_them_apart() {
        assert_eq!(
            plan(
                &[open("session=03"), open("session=03;start=00")],
                PLAIN_OR_ZERO
            ),
            Err(RoutineWithheld::SeveralWays)
        );
        assert_eq!(
            plan(
                &[open("session=03"), one_engines("session=03;start=00")],
                PLAIN_OR_ZERO
            ),
            Err(RoutineWithheld::EngineNotStated)
        );
        assert_eq!(
            plan(&[one_engines("session=03")], PLAIN),
            Err(RoutineWithheld::EngineNotStated)
        );
        // The way of every engine, and one engine's own that is the same.
        assert!(plan(&[open("session=03"), one_engines("session=03")], PLAIN).is_ok());
    }
}
