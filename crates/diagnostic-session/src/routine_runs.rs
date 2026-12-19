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
//!
//! Since the second amendment of 2026-12-19 a procedure is the car's only
//! where SDD's menu offers it on this car (`conditions`): by an item of the
//! menu, under conditions this car meets or may meet. A reset no item runs
//! is not run here either; a reset whose offer the car's configuration
//! settles waits for the configuration to be read. The self test is the one
//! routine SDD runs from its own list of modules, whatever its menu says of
//! it, so the menu's conditions only choose between its ways.
//!
//! Since the third amendment of that day the item must be the reset's own:
//! one that runs it and does nothing else to the car. Where SDD runs the
//! reset only as a step of something larger - the seat's, and the
//! calibration after it - running it alone is not what SDD does, and it
//! waits for the whole. And a reset that is run says what SDD asks for
//! before it and after it, and when it is needed (`routine_steps`).

use crate::conditions::{self, CarQualifiers, Offer};
use crate::routine_steps::{self, Around};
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
    /// Whether an item of the programme-year's menu runs the procedure;
    /// `None` where the copy of the library does not say, which is a copy
    /// made before the menus were read.
    offered: Option<bool>,
    /// Whether the conditions it is offered under hold on this car.
    offer: Offer,
    /// Whether an item of the menu runs the procedure and does nothing else
    /// to the car; `None` where the copy of the library does not say.
    own: Option<bool>,
    /// Whether the conditions of such an item hold on this car.
    own_offer: Offer,
    /// What such an item asks for around the procedure.
    around: Around,
}

/// What decides that a way SDD states is this car's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gate {
    /// A reset: SDD runs it from an item of the car's menu and from nowhere
    /// else, so it is run only where the menu offers it on this car by an
    /// item of its own.
    Menu,
    /// The self test: SDD runs it on any module of the car, and the menu's
    /// conditions only say which of two ways is this car's.
    Module,
}

/// The procedures that may be this car's, by the routine's number.
pub(crate) type RoutineWays = BTreeMap<u16, Vec<RoutineWay>>;

/// The run procedures among one module's records for one car.
pub(crate) fn routine_ways(
    result: &KnowledgeQueryResult,
    engine_stated: bool,
    car: &CarQualifiers,
) -> RoutineWays {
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
            .push(way(encoding, engine_open, car));
    }
    ways
}

/// A routine's number as the library writes it: `0x0406`.
pub(crate) fn routine_number(identifier: &str) -> Option<u16> {
    u16::from_str_radix(identifier.trim().trim_start_matches("0x"), 16).ok()
}

fn way(encoding: &str, engine_open: bool, car: &CarQualifiers) -> RoutineWay {
    let fields = crate::parse_encoding(encoding);
    let field = |name: &str| fields.get(name).map(String::as_str).unwrap_or_default();
    // A record that names conditions and none of them can be read is a way
    // nothing can say holds.
    let offer = |when: &str| match conditions::parse_ways(when) {
        ways if ways.is_empty() && !when.is_empty() => Offer::Fails,
        ways => car.offer(&ways),
    };
    let around = routine_steps::around(field("before"), field("after"), field("screens"));
    RoutineWay {
        // Taken for an offer, or for none, only where the record says the
        // menu's conditions were read with it. A copy made before says
        // `offered=yes` of a procedure an item names under conditions nobody
        // had read: that is not an offer on this car.
        offered: match (field("conditions"), field("offered")) {
            ("read", "yes") => Some(true),
            ("read", "no") => Some(false),
            _ => None,
        },
        offer: offer(field("when")),
        // An item that asks for something this product has no sentence for
        // is not one it can walk the person through: the reset is not run.
        own: match field("own") {
            "yes" => Some(around.is_some()),
            "no" => Some(false),
            _ => None,
        },
        own_offer: offer(field("own_when")),
        around: around.unwrap_or_default(),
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
    gate: Gate,
    car: &CarQualifiers,
) -> Result<RoutineRunPlan, RoutineWithheld> {
    let open: Vec<(&RoutineWay, RoutineSession, Option<u8>)> = ways
        .iter()
        .filter(|way| !way.protected)
        .filter_map(|way| Some((way, way.session?, way.option?)))
        .filter(|(_, _, option)| covered.contains(option))
        .collect();
    if open.is_empty() {
        return Err(if ways.iter().any(|way| way.protected) {
            RoutineWithheld::ProtectedAccess
        } else {
            RoutineWithheld::NoProcedure
        });
    }
    // Which of them SDD offers on this car, and by what item.
    let mine = |way: &RoutineWay| way.offer != Offer::Fails;
    let offered = |way: &RoutineWay| way.offered == Some(true) && mine(way);
    let condition = |way: &RoutineWay| match gate {
        Gate::Menu => way.own_offer.clone(),
        Gate::Module => way.offer.clone(),
    };
    let ours: Vec<(&RoutineWay, RoutineSession, Option<u8>)> = match gate {
        Gate::Menu => {
            // A copy made before the menus were read says of no procedure
            // whether SDD offers it, and one made before their items were
            // read whole does not say by what item. That is the copy's age
            // and not SDD's silence: the reset is not run, and the reason
            // is the copy.
            if open
                .iter()
                .any(|(way, ..)| way.offered.is_none() || way.own.is_none())
            {
                return Err(RoutineWithheld::LibraryOlder);
            }
            let own: Vec<_> = open
                .iter()
                .copied()
                .filter(|(way, ..)| way.own == Some(true) && way.own_offer != Offer::Fails)
                .collect();
            if own.is_empty() {
                // SDD has an item for it on this car and unlocks the module
                // in it; or runs it here only as a step of something larger,
                // unlocked or not; or offers none of it here.
                let unlocked = |way: &&RoutineWay| way.protected;
                return Err(
                    if ways
                        .iter()
                        .filter(unlocked)
                        .any(|way| way.own == Some(true) && way.own_offer != Offer::Fails)
                    {
                        RoutineWithheld::ProtectedAccess
                    } else if open.iter().any(|(way, ..)| offered(way)) {
                        RoutineWithheld::PartOfProcedure
                    } else if ways.iter().filter(unlocked).any(offered) {
                        RoutineWithheld::ProtectedAccess
                    } else {
                        RoutineWithheld::NotOffered
                    },
                );
            }
            own
        }
        Gate::Module => {
            let chosen: Vec<_> = open.iter().copied().filter(|(way, ..)| mine(way)).collect();
            if chosen.is_empty() {
                open
            } else {
                chosen
            }
        }
    };
    // Every way belongs to an engine, and which engine the car has is not
    // known: whether any of them is this car's is not known either.
    if ours.iter().all(|(way, ..)| way.engine_open) {
        return Err(RoutineWithheld::EngineNotStated);
    }
    // What the ways that are not certain hang on.
    let hangs_on: BTreeSet<String> = ours
        .iter()
        .filter_map(|(way, ..)| match condition(way) {
            Offer::Open(qualifiers) => Some(qualifiers),
            _ => None,
        })
        .flatten()
        .collect();
    let undecided = || {
        if ours.iter().any(|(way, ..)| way.engine_open) || car.waits_for_the_engine(&hangs_on) {
            Some(RoutineWithheld::EngineNotStated)
        } else if car.waits_for_configuration(&hangs_on) {
            Some(RoutineWithheld::ConfigurationNotRead)
        } else {
            None
        }
    };
    let options: BTreeSet<Option<u8>> = ours.iter().map(|(_, _, option)| *option).collect();
    if options.len() > 1 {
        return Err(undecided().unwrap_or(RoutineWithheld::SeveralWays));
    }
    // One way, and SDD offers it under a condition: where the description
    // or the configuration would say whether this car meets it, it waits
    // for them. A condition nothing here can learn does not hold a reset
    // back: SDD itself asks the technician then, and it is the technician
    // who asked for the reset.
    if gate == Gate::Menu && !ours.iter().any(|(way, ..)| condition(way) == Offer::Holds) {
        if let Some(reason) = undecided() {
            return Err(reason);
        }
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
    // The self test has a screen of its own, and its steps are there.
    let mut around = Around::default();
    if gate == Gate::Menu {
        for way in chosen() {
            around.join(&way.around);
        }
    }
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
        before: around.before,
        after: around.after,
        occasions: around.occasions,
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
    use app_contracts::{RoutineOccasion, RoutineStep};

    /// What a record says of a procedure an item of the menu runs, and runs
    /// alone, on every car or under these conditions.
    fn offered(when: &str) -> String {
        match when {
            "" => "offered=yes;conditions=read;own=yes".into(),
            when => format!("offered=yes;conditions=read;when={when};own=yes;own_when={when}"),
        }
    }

    /// Such a procedure, on a car nothing is known of.
    fn open(encoding: &str) -> RoutineWay {
        way(
            &format!("access=open;{};{encoding}", offered("")),
            false,
            &CarQualifiers::default(),
        )
    }

    fn one_engines(encoding: &str) -> RoutineWay {
        way(
            &format!("access=open;{};{encoding}", offered("")),
            true,
            &CarQualifiers::default(),
        )
    }

    fn protected() -> RoutineWay {
        way(
            "access=protected;offered=yes;conditions=read",
            false,
            &CarQualifiers::default(),
        )
    }

    /// The plan of a reset, on a car nothing is known of.
    fn reset(
        ways: &[RoutineWay],
        covered: &[Option<u8>],
    ) -> Result<RoutineRunPlan, RoutineWithheld> {
        plan(ways, covered, Gate::Menu, &CarQualifiers::default())
    }

    /// A car whose configuration can say whether a filter is fitted and
    /// which year its seats are of.
    fn car(read: Option<&[(&str, &str)]>) -> CarQualifiers {
        let mut car = CarQualifiers::default();
        car.configuration_can_set("CM_QUAL_SYNTH_FILTER");
        car.configuration_can_set("CM_QUAL_SYNTH_YEAR");
        if let Some(held) = read {
            car.configuration_was_read();
            for (qualifier, value) in held {
                car.hold(qualifier, value);
            }
        }
        car
    }

    fn on(car: &CarQualifiers, encodings: &[&str]) -> Vec<RoutineWay> {
        encodings
            .iter()
            .map(|encoding| way(&format!("access=open;{encoding}"), false, car))
            .collect()
    }

    /// The same, each under the conditions written after its `@`.
    fn under(car: &CarQualifiers, encodings: &[&str]) -> Vec<RoutineWay> {
        encodings
            .iter()
            .map(|written| {
                let (encoding, when) = written.split_once('@').unwrap_or((written, ""));
                way(
                    &format!("access=open;{encoding};{}", offered(when)),
                    false,
                    car,
                )
            })
            .collect()
    }

    const PLAIN: &[Option<u8>] = &[None];
    const PLAIN_OR_ZERO: &[Option<u8>] = &[None, Some(0)];

    #[test]
    fn one_procedure_is_the_way() {
        let plan = reset(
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
            reset(&way, PLAIN_OR_ZERO).unwrap().start_option.as_deref(),
            Some("00")
        );
        // Another function of the same number: SDD does not run this reset
        // on this car at all.
        for other in ["start=0B", "start=0B01", "start=stored"] {
            assert_eq!(
                reset(&[open(&format!("session=03;{other}"))], PLAIN_OR_ZERO),
                Err(RoutineWithheld::NoProcedure),
                "{other}"
            );
        }
    }

    #[test]
    fn a_module_sdd_unlocks_first_is_not_run_and_one_it_runs_open_is() {
        assert_eq!(
            reset(&[protected()], PLAIN),
            Err(RoutineWithheld::ProtectedAccess)
        );
        assert_eq!(reset(&[], PLAIN), Err(RoutineWithheld::NoProcedure));
        // The same command, once behind the security and once without it.
        assert!(reset(&[protected(), open("session=01;time_ms=5000")], PLAIN).is_ok());
        // A session left as it is found is not one this product runs in.
        assert_eq!(
            reset(&[open("time_ms=5000")], PLAIN),
            Err(RoutineWithheld::NoProcedure)
        );
    }

    #[test]
    fn one_command_in_two_sessions_is_run_in_the_extended_one_with_its_own_time() {
        let plan = reset(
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
            reset(
                &[open("session=03"), open("session=03;start=00")],
                PLAIN_OR_ZERO
            ),
            Err(RoutineWithheld::SeveralWays)
        );
        assert_eq!(
            reset(
                &[open("session=03"), one_engines("session=03;start=00")],
                PLAIN_OR_ZERO
            ),
            Err(RoutineWithheld::EngineNotStated)
        );
        assert_eq!(
            reset(&[one_engines("session=03")], PLAIN),
            Err(RoutineWithheld::EngineNotStated)
        );
        // The way of every engine, and one engine's own that is the same.
        assert!(reset(&[open("session=03"), one_engines("session=03")], PLAIN).is_ok());
    }

    #[test]
    fn a_reset_no_item_of_the_menu_runs_is_not_run_here_either() {
        let nobody = CarQualifiers::default();
        // SDD has the procedure in its profile and offers it on no car of
        // this programme-year.
        let ways = on(
            &nobody,
            &["session=03;time_ms=1000;offered=no;conditions=read;own=no"],
        );
        assert_eq!(
            plan(&ways, PLAIN, Gate::Menu, &nobody),
            Err(RoutineWithheld::NotOffered)
        );
        // A copy made before the menus were read says neither: the reason
        // is the copy, and the self test, which no menu gates, still runs.
        let silent = on(&nobody, &["session=03;time_ms=1000"]);
        assert_eq!(
            plan(&silent, PLAIN, Gate::Menu, &nobody),
            Err(RoutineWithheld::LibraryOlder)
        );
        assert!(plan(&silent, PLAIN, Gate::Module, &nobody).is_ok());
        // And the copies made for 1.2.22 say "yes" of a procedure an item
        // names, with the item's conditions unread: no offer either.
        let unread = on(&nobody, &["session=03;time_ms=1000;offered=yes"]);
        assert_eq!(
            plan(&unread, PLAIN, Gate::Menu, &nobody),
            Err(RoutineWithheld::LibraryOlder)
        );
        // Nor do those made for 1.2.23, which do not say whether the item
        // does anything beside the reset.
        let unasked = on(
            &nobody,
            &["session=03;time_ms=1000;offered=yes;conditions=read"],
        );
        assert_eq!(
            plan(&unasked, PLAIN, Gate::Menu, &nobody),
            Err(RoutineWithheld::LibraryOlder)
        );
        // Beside one it does offer, and unlocks the module for.
        let mut ways = ways;
        ways.push(protected());
        assert_eq!(
            plan(&ways, PLAIN, Gate::Menu, &nobody),
            Err(RoutineWithheld::ProtectedAccess)
        );
        // The self test is run from SDD's own list of modules: no item of
        // the menu has to name it.
        let ways = on(&nobody, &["session=03;time_ms=1000"]);
        assert!(plan(&ways, PLAIN, Gate::Module, &nobody).is_ok());
    }

    /// SDD resets the seat and then calibrates it, in one item. The reset
    /// without the calibration leaves the seat worse than it was found, and
    /// SDD does it nowhere.
    #[test]
    fn a_reset_sdd_runs_only_inside_a_larger_procedure_waits_for_the_whole() {
        let nobody = CarQualifiers::default();
        let part = "session=03;time_ms=1000;offered=yes;conditions=read;own=no";
        let ways = on(&nobody, &[part]);
        assert_eq!(
            plan(&ways, PLAIN, Gate::Menu, &nobody),
            Err(RoutineWithheld::PartOfProcedure)
        );
        // The self test is the same routine wherever it stands.
        assert!(plan(&ways, PLAIN, Gate::Module, &nobody).is_ok());
        // Beside it, an item of the reset's own that unlocks the module:
        // "only as a step" would not be true of SDD.
        let mut unlocked = on(&nobody, &[part]);
        unlocked.push(way(
            "access=protected;offered=yes;conditions=read;own=yes",
            false,
            &nobody,
        ));
        assert_eq!(
            plan(&unlocked, PLAIN, Gate::Menu, &nobody),
            Err(RoutineWithheld::ProtectedAccess)
        );
        // An item of its own on another car is no item of its own on this.
        let mut other = CarQualifiers::default();
        other.hold("CM_MODEL", "SYNTHA");
        let elsewhere =
            "session=03;time_ms=1000;offered=yes;conditions=read;own=yes;own_when=CM_MODEL=SYNTHB";
        assert_eq!(
            plan(&on(&other, &[elsewhere]), PLAIN, Gate::Menu, &other),
            Err(RoutineWithheld::PartOfProcedure)
        );
        // Neither here nor there: the larger procedure is not for this car.
        let nowhere =
            "session=03;time_ms=1000;offered=yes;conditions=read;when=CM_MODEL=SYNTHB;own=no";
        assert_eq!(
            plan(&on(&other, &[nowhere]), PLAIN, Gate::Menu, &other),
            Err(RoutineWithheld::NotOffered)
        );
        // A step this product has no sentence for: the item cannot be
        // walked, and the reset is not run with that step left out.
        let unsaid =
            "session=03;time_ms=1000;offered=yes;conditions=read;own=yes;before=engine_run";
        assert_eq!(
            plan(&on(&nobody, &[unsaid]), PLAIN, Gate::Menu, &nobody),
            Err(RoutineWithheld::PartOfProcedure)
        );
    }

    #[test]
    fn a_reset_says_what_sdd_asks_for_around_it_and_the_self_test_does_not() {
        let nobody = CarQualifiers::default();
        let ways = under(
            &nobody,
            &["session=03;time_ms=1000;before=gear_park,ignition_on;after=ignition_off,clear_codes;screens=MakeSure,DPFCounterReset"],
        );
        let reset = plan(&ways, PLAIN, Gate::Menu, &nobody).unwrap();
        assert_eq!(
            reset.before,
            [RoutineStep::GearPark, RoutineStep::IgnitionOn]
        );
        assert_eq!(
            reset.after,
            [RoutineStep::IgnitionOff, RoutineStep::ClearCodes]
        );
        assert_eq!(reset.occasions, [RoutineOccasion::OilChanged]);
        let test = plan(&ways, PLAIN, Gate::Module, &nobody).unwrap();
        assert!(test.before.is_empty() && test.after.is_empty() && test.occasions.is_empty());
    }

    #[test]
    fn a_reset_offered_under_a_condition_waits_for_the_configuration_that_settles_it() {
        let way = "session=03;time_ms=1000@CM_QUAL_SYNTH_FILTER=VAL_SYNTH_FITTED";
        // Not read yet, and the configuration would say.
        let unread = car(None);
        assert_eq!(
            plan(&under(&unread, &[way]), PLAIN, Gate::Menu, &unread),
            Err(RoutineWithheld::ConfigurationNotRead)
        );
        // Read: the car has the filter, and SDD offers the reset on it.
        let fitted = car(Some(&[("CM_QUAL_SYNTH_FILTER", "VAL_SYNTH_FITTED")]));
        assert!(plan(&under(&fitted, &[way]), PLAIN, Gate::Menu, &fitted).is_ok());
        // Read: the car has none, and SDD does not offer it.
        let bare = car(Some(&[("CM_QUAL_SYNTH_FILTER", "VAL_SYNTH_NONE")]));
        assert_eq!(
            plan(&under(&bare, &[way]), PLAIN, Gate::Menu, &bare),
            Err(RoutineWithheld::NotOffered)
        );
        // Read, and this car's configuration does not say: nothing here can
        // learn it, and the reset is not held back for it.
        let silent = car(Some(&[]));
        assert!(plan(&under(&silent, &[way]), PLAIN, Gate::Menu, &silent).is_ok());
        // Nor on a car whose configuration has no word for it at all.
        let nobody = CarQualifiers::default();
        assert!(plan(&under(&nobody, &[way]), PLAIN, Gate::Menu, &nobody).is_ok());
    }

    #[test]
    fn two_ways_told_apart_by_the_configuration_are_one_way_once_it_is_read() {
        let ways = [
            "session=03;time_ms=1000@CM_QUAL_SYNTH_YEAR=VAL_SYNTH_2012",
            "session=03;time_ms=2000;start=00@CM_QUAL_SYNTH_YEAR=VAL_SYNTH_2013",
        ];
        let unread = car(None);
        assert_eq!(
            plan(&under(&unread, &ways), PLAIN_OR_ZERO, Gate::Menu, &unread),
            Err(RoutineWithheld::ConfigurationNotRead)
        );
        let later = car(Some(&[("CM_QUAL_SYNTH_YEAR", "VAL_SYNTH_2013")]));
        let plan = plan(&under(&later, &ways), PLAIN_OR_ZERO, Gate::Menu, &later).unwrap();
        assert_eq!(plan.start_option.as_deref(), Some("00"));
        assert_eq!(plan.time_ms, 2000);
        // Read, and still not said: two ways, and nothing tells them apart.
        let silent = car(Some(&[]));
        assert_eq!(
            super::plan(&under(&silent, &ways), PLAIN_OR_ZERO, Gate::Menu, &silent),
            Err(RoutineWithheld::SeveralWays)
        );
    }

    #[test]
    fn a_way_of_another_engine_or_capacity_is_not_this_cars() {
        let way = "session=01;time_ms=5000@CM_ENGINE_TYPE=V6SYNTH&CM_ENGINE_SUB_TYPE=3L";
        // The engine stated is another one.
        let mut other = CarQualifiers::default();
        other.hold(conditions::ENGINE_QUALIFIER, "V8SYNTH");
        assert_eq!(
            plan(&under(&other, &[way]), PLAIN, Gate::Menu, &other),
            Err(RoutineWithheld::NotOffered)
        );
        // The engine is the one, and which capacity of the two is not said.
        let mut either = CarQualifiers::default();
        either.hold(conditions::ENGINE_QUALIFIER, "V6SYNTH");
        either.hold(conditions::ENGINE_SUB_TYPE_QUALIFIER, "2.7L");
        either.hold(conditions::ENGINE_SUB_TYPE_QUALIFIER, "3L");
        assert_eq!(
            plan(&under(&either, &[way]), PLAIN, Gate::Menu, &either),
            Err(RoutineWithheld::EngineNotStated)
        );
        let mut this = CarQualifiers::default();
        this.hold(conditions::ENGINE_QUALIFIER, "V6SYNTH");
        this.hold(conditions::ENGINE_SUB_TYPE_QUALIFIER, "3L");
        assert!(plan(&under(&this, &[way]), PLAIN, Gate::Menu, &this).is_ok());
    }

    #[test]
    fn for_the_self_test_the_conditions_only_choose_between_its_ways() {
        let ways = [
            "session=01;time_ms=5000@CM_QUAL_SYNTH_YEAR=VAL_SYNTH_2012",
            "session=03;time_ms=9000@CM_QUAL_SYNTH_YEAR=VAL_SYNTH_2013",
        ];
        let later = car(Some(&[("CM_QUAL_SYNTH_YEAR", "VAL_SYNTH_2013")]));
        let chosen = plan(&under(&later, &ways), PLAIN, Gate::Module, &later).unwrap();
        assert_eq!((chosen.session.as_str(), chosen.time_ms), ("03", 9000));
        // A year neither names: SDD still runs the self test of the module.
        let other = car(Some(&[("CM_QUAL_SYNTH_YEAR", "VAL_SYNTH_2014")]));
        assert!(plan(&under(&other, &ways), PLAIN, Gate::Module, &other).is_ok());
    }
}
