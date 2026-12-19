//! What a module declares it will accept, as the session reports it
//! (`ADR-0035`).
//!
//! The rows are knowledge and nothing sends them. What the session adds to
//! the ingest is the class each operation would have to be granted: a value
//! written into a module persists, an output driven by hand does not, and a
//! routine is a procedure of its own. Three classes, all three unused by
//! this build, and the row carries its own so the boundary is readable
//! beside the thing it stops.

use app_contracts::RoutineWithheld;
use knowledge::{
    sha256_bytes, ContentFingerprint, IngestionAdapter, IngestionBatch, RedistributionStatus,
    SourceId, SourceRecord, SourceType,
};
use sdd_ingest::{ModuleAccessAdapter, OdstInfoAdapter, RoutineProfileAdapter};

const MODULE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_mdx_module.xml");
const PROFILE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_routine_profile.xml");
const ODST: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_odst_info.xml");

fn source(id: &str, text: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: "Module index fixture".into(),
        source_type: SourceType::Synthetic,
        origin: "diagnostic-session test".into(),
        source_locator: "fixtures/knowledge/synthetic".into(),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(text.as_bytes())).unwrap(),
        ),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

/// One module index, serving the engines given (none for every engine).
fn index(id: &str, text: &str, engines: &[&str]) -> IngestionBatch {
    ModuleAccessAdapter::new(source(id, text), "SYNTHA", "MY10")
        .unwrap()
        .with_powertrains(engines.iter().map(|engine| engine.to_string()))
        .parse(text)
        .unwrap()
}

/// One run profile: how the routines of the car are run.
fn runs(text: &str) -> IngestionBatch {
    RoutineProfileAdapter::new(source("mdx-runs", text), "SYNTHA", "MY10")
        .unwrap()
        .parse(text)
        .unwrap()
}

fn library_of(batches: &[IngestionBatch]) -> diagnostic_session::KnowledgeLibrary {
    let manifests: Vec<(String, String)> = batches
        .iter()
        .enumerate()
        .map(|(at, batch)| {
            (
                format!("batch_{at}.json"),
                serde_json::to_string(batch).unwrap(),
            )
        })
        .collect();
    diagnostic_session::KnowledgeLibrary::from_manifests(
        manifests
            .iter()
            .map(|(name, text)| (name.as_str(), text.as_str())),
    )
}

fn library() -> diagnostic_session::KnowledgeLibrary {
    library_of(&[index("mdx-test", MODULE, &[]), runs(PROFILE)])
}

/// A run profile with one procedure of the reset, written as given.
fn one_procedure(session: &str, option: Option<&str>) -> String {
    procedures(&[(session, option)])
}

fn procedures(ways: &[(&str, Option<&str>)]) -> String {
    let each: String = ways
        .iter()
        .enumerate()
        .map(|(at, (session, option))| {
            let option = option
                .map(|byte| {
                    format!(
                        "<start_record><option_record><location type=\"literal\">{byte}</location>\
                         </option_record></start_record>"
                    )
                })
                .unwrap_or_default();
            format!(
                "<run_routine id=\"RESET_{at}\"><routine_setup><module>SYNTHMOD</module>\
                 <definition>MDX_SYNTHMOD</definition><routine>routine_0406</routine>\
                 <time>5000</time><session>{session}</session></routine_setup>\
                 <routine_start_parameters>{option}</routine_start_parameters></run_routine>"
            )
        })
        .collect();
    format!("<mdx_profile>{each}</mdx_profile>")
}

fn context() -> diagnostic_session::VehicleContext {
    diagnostic_session::VehicleContext {
        vehicle_program: Some("SYNTHA".into()),
        ..Default::default()
    }
}

#[test]
fn every_kind_carries_the_class_it_would_have_to_be_granted() {
    let library = library();
    let rows = library.accepted_operations(&context(), "SYNTHMOD");

    let classes: Vec<(&str, &str)> = rows
        .iter()
        .map(|row| (row.kind.as_str(), row.safety_class.as_str()))
        .collect();
    assert!(
        classes.contains(&("WRITE", "PERSISTENT_CHANGE")),
        "{classes:?}"
    );
    assert!(
        classes.contains(&("CONTROL", "VOLATILE_CONTROL")),
        "{classes:?}"
    );
    assert!(
        classes.contains(&("ROUTINE", "SERVICE_ROUTINE")),
        "{classes:?}"
    );
    // The readable identifier of the same fixture is nobody's operation.
    assert!(
        rows.iter().all(|row| row.identifier != "0x0100"),
        "{rows:?}"
    );
}

#[test]
fn the_cost_of_an_operation_is_carried_beside_it() {
    let library = library();
    let rows = library.accepted_operations(&context(), "SYNTHMOD");

    let control = rows
        .iter()
        .find(|row| row.identifier == "0x0300")
        .expect("the controllable identifier");
    assert_eq!(control.service.as_deref(), Some("0x2F"));
    assert_eq!(control.sessions, vec!["03".to_string()]);
    assert_eq!(control.security.as_deref(), Some("level_1"));

    let routine = rows
        .iter()
        .find(|row| row.identifier == "0x0400")
        .expect("the routine");
    assert_eq!(routine.name.as_deref(), Some("Synthetic clear adaptions"));
    assert_eq!(routine.max_run_time.as_deref(), Some("30"));
    assert_eq!(routine.restart_while_running.as_deref(), Some("no"));
    // SDD names no security level beside a routine anywhere in the corpus,
    // and the row says so by leaving it empty rather than by inventing one.
    assert!(routine.security.is_none(), "{routine:?}");
}

#[test]
fn a_module_of_another_name_is_given_nothing() {
    let library = library();
    assert!(library
        .accepted_operations(&context(), "OTHERMOD")
        .is_empty());
}

/// The same index, given as one engine's document (ADR-0035, amended
/// 2026-12-09): the diesel engine controller's, say.
fn diesel_library() -> diagnostic_session::KnowledgeLibrary {
    library_of(&[
        index("mdx-test-diesel", MODULE, &["V6DIESEL"]),
        runs(PROFILE),
    ])
}

#[test]
fn one_engines_reset_runs_only_on_that_engine_and_waits_while_the_engine_is_unstated() {
    let library = diesel_library();
    let reset = |powertrain: Option<&str>| {
        let mut context = context();
        context.powertrain = powertrain.map(str::to_string);
        library
            .accepted_operations(&context, "SYNTHMOD")
            .into_iter()
            .find(|row| row.identifier == "0x0406")
    };
    // The engine it serves: listed and run, as the reviewed table says.
    assert_eq!(
        reset(Some("V6DIESEL"))
            .and_then(|row| row.runnable)
            .as_deref(),
        Some("LEARNED_VALUES")
    );
    // Another engine: not this car's at all.
    assert!(reset(Some("V8NA")).is_none());
    // No engine stated: SDD's declaration is shown, and nothing runs it.
    let unstated = reset(None).expect("listed");
    assert_eq!(unstated.runnable, None);
    assert_eq!(unstated.withheld, Some(RoutineWithheld::EngineNotStated));

    // The index of every engine runs it whatever the description says.
    let every = library_runnable(None);
    assert_eq!(every.as_deref(), Some("LEARNED_VALUES"));
}

fn library_runnable(powertrain: Option<&str>) -> Option<String> {
    let mut context = context();
    context.powertrain = powertrain.map(str::to_string);
    library()
        .accepted_operations(&context, "SYNTHMOD")
        .into_iter()
        .find(|row| row.identifier == "0x0406")
        .and_then(|row| row.runnable)
}

/// The fixture's index beside a second document of the same module, which
/// gives the reset's number a name of its own and serves the engines given
/// (none for every engine), and a profile that runs the reset by its number
/// alone. The id decides which of the two is met first.
fn library_with_a_second_document(
    id: &str,
    name: &str,
    engines: &[&str],
) -> diagnostic_session::KnowledgeLibrary {
    library_of(&[
        index("mdx-test", MODULE, &[]),
        index(id, &second_document(name), engines),
        runs(&one_procedure("EXTENDED_LOCKED", None)),
    ])
}

fn second_document(name: &str) -> String {
    format!(
        "<MDX><ADMINISTRATION><SHORTNAME>SYNTHMOD</SHORTNAME></ADMINISTRATION><ECU_DATA>\
         <ROUTINE_IDENTIFIERS><ROUTINE ID=\"routine_0406\" SESSION_REFS=\"session_03\">\
         <NAME>{name}</NAME><NUMBER>0x0406</NUMBER></ROUTINE></ROUTINE_IDENTIFIERS>\
         </ECU_DATA></MDX>"
    )
}

fn reset_row(
    library: &diagnostic_session::KnowledgeLibrary,
    powertrain: Option<&str>,
) -> app_contracts::AcceptedOperationSummary {
    let mut context = context();
    context.powertrain = powertrain.map(str::to_string);
    let rows = library.accepted_operations(&context, "SYNTHMOD");
    let mut resets = rows.into_iter().filter(|row| row.identifier == "0x0406");
    let row = resets.next().expect("the number is listed");
    assert!(resets.next().is_none(), "one number, one row");
    row
}

/// SDD calls one number a reset in one document of a car and "Component
/// Replacement" in the other (ADR-0036, amended 2026-12-15). The module
/// knows the number, not the name, so the product runs neither.
#[test]
fn a_number_with_a_second_name_outside_the_table_is_listed_and_not_run() {
    for (id, listed, other) in [
        (
            "mdx-a-second",
            "Synthetic part replaced",
            "Reset All Adaptions",
        ),
        (
            "mdx-z-second",
            "Reset All Adaptions",
            "Synthetic part replaced",
        ),
    ] {
        let library = library_with_a_second_document(id, "Synthetic part replaced", &[]);
        let row = reset_row(&library, None);
        assert_eq!(row.name.as_deref(), Some(listed), "{id}");
        assert_eq!(row.runnable, None, "{id}: whichever document comes first");
        assert_eq!(row.other_names, vec![other.to_string()], "{id}");
    }
}

#[test]
fn two_names_the_table_covers_are_one_reset_and_it_runs() {
    let library = library_with_a_second_document("mdx-z-second", "Clear adaption values", &[]);
    let row = reset_row(&library, None);
    assert_eq!(row.runnable.as_deref(), Some("LEARNED_VALUES"));
    assert!(row.other_names.is_empty(), "{row:?}");
}

/// A second name is the car's only where its document is: another engine's
/// takes nothing from this one, and while the engine is not stated the
/// number waits, because the second document may be this car's.
#[test]
fn another_engines_second_name_counts_until_the_engine_is_stated() {
    let library =
        library_with_a_second_document("mdx-z-second", "Synthetic part replaced", &["V8NA"]);
    let settled = reset_row(&library, Some("V6DIESEL"));
    assert_eq!(settled.runnable.as_deref(), Some("LEARNED_VALUES"));
    assert!(settled.other_names.is_empty(), "{settled:?}");

    for powertrain in [Some("V8NA"), None] {
        let row = reset_row(&library, powertrain);
        assert_eq!(row.runnable, None, "{powertrain:?}");
        assert_eq!(
            row.other_names,
            vec!["Synthetic part replaced".to_string()],
            "{powertrain:?}"
        );
    }
}

/// Where SDD's run of the reset carries a byte after the number, the byte
/// says which of the number's functions is meant, and the other name is
/// another function (ADR-0036, amended 2026-12-19).
#[test]
fn a_byte_after_the_number_tells_its_two_names_apart() {
    for id in ["mdx-a-second", "mdx-z-second"] {
        let library = library_of(&[
            index("mdx-test", MODULE, &[]),
            index(id, &second_document("Synthetic part replaced"), &[]),
            runs(&one_procedure("EXTENDED_LOCKED", Some("0x00"))),
        ]);
        let row = reset_row(&library, None);
        assert_eq!(row.name.as_deref(), Some("Reset All Adaptions"), "{id}");
        assert_eq!(row.runnable.as_deref(), Some("LEARNED_VALUES"), "{id}");
        assert_eq!(
            row.run.and_then(|run| run.start_option).as_deref(),
            Some("00"),
            "{id}"
        );
        assert!(row.other_names.is_empty(), "{id}");
    }
}

/// And where SDD's data closes the reset by itself, that is the reason the
/// row gives, under the reset's own name.
#[test]
fn a_reason_of_sdds_own_comes_before_a_second_name() {
    for id in ["mdx-a-second", "mdx-z-second"] {
        let library = library_of(&[
            index("mdx-test", MODULE, &[]),
            index(id, &second_document("Synthetic part replaced"), &[]),
            runs(&one_procedure("EXTENDED_UNLOCKED", None)),
        ]);
        let row = reset_row(&library, None);
        assert_eq!(row.name.as_deref(), Some("Reset All Adaptions"), "{id}");
        assert_eq!(row.withheld, Some(RoutineWithheld::ProtectedAccess), "{id}");
        assert_eq!(row.runnable, None, "{id}");
        assert!(row.other_names.is_empty(), "{id}");
    }
}

/// A copy of the library issued before it held how SDD runs a routine says
/// that of itself, and not that SDD has no procedure (ADR-0036, amended
/// 2026-12-19). The day the first copy with them was issued is the line.
#[test]
fn a_copy_older_than_the_run_profiles_says_so_of_itself() {
    use diagnostic_session::issue::{
        key_id, public_key_hex, sign, signing_key_from_hex, IssueFields, ISSUER_NAME,
    };
    let key = signing_key_from_hex(&"0102030405060708".repeat(4)).unwrap();
    let bundle = serde_json::to_string(&vec![index("mdx-test", MODULE, &[])]).unwrap();
    let issued_on = |day: &str| {
        let dir =
            std::env::temp_dir().join(format!("prowlone-older-copy-{day}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fields = IssueFields {
            issued_to: "A tester".into(),
            issued_on: day.into(),
            valid_until: "2027-01-31".into(),
            issue_code: "AB12-CD34".into(),
            issuer: ISSUER_NAME.into(),
            bundles: [(
                "module_access.json".to_string(),
                sha256_bytes(bundle.as_bytes()),
            )]
            .into(),
        };
        let stamp = fields.to_stamp(&key_id(&public_key_hex(&key)), &sign(&fields, &key));
        std::fs::write(dir.join("module_access.json"), &bundle).unwrap();
        std::fs::write(dir.join("issued_to.json"), stamp.to_string()).unwrap();
        let library = diagnostic_session::KnowledgeLibrary::load_directory_with(
            &dir,
            "2026-12-20",
            &[public_key_hex(&key).as_str()],
            true,
        );
        std::fs::remove_dir_all(&dir).unwrap();
        let surveyed = library.survey(&app_contracts::VehicleContextInput {
            vehicle_program: "SYNTHA".into(),
            ..Default::default()
        });
        let row = reset_row(&library, None);
        assert_eq!(row.runnable, None);
        for module in &surveyed.modules {
            for other in &module.accepted_operations {
                if other.identifier == row.identifier {
                    assert_eq!(other.withheld, row.withheld, "the survey says the same");
                }
            }
        }
        row.withheld
    };
    assert_eq!(issued_on("2026-12-15"), Some(RoutineWithheld::LibraryOlder));
    assert_eq!(issued_on("2026-12-19"), Some(RoutineWithheld::NoProcedure));
}

/// A reviewed reset runs the way SDD's data runs it, or says why not
/// (ADR-0036, amended 2026-12-19).
#[test]
fn a_reset_is_run_as_sdd_runs_it_or_says_why_not() {
    let row = |profile: Option<String>| {
        let mut batches = vec![index("mdx-test", MODULE, &[])];
        batches.extend(profile.map(|text| runs(&text)));
        reset_row(&library_of(&batches), None)
    };
    let open = row(Some(one_procedure("DEFAULT", None)));
    assert_eq!(open.runnable.as_deref(), Some("LEARNED_VALUES"));
    assert_eq!(open.withheld, None);
    let run = open.run.expect("the way SDD runs it");
    assert_eq!((run.session.as_str(), run.time_ms), ("01", 5000));
    assert_eq!((run.start_option, run.results), (None, None));

    for (profile, reason) in [
        // The index names the routine; nothing says how it is run.
        (None, RoutineWithheld::NoProcedure),
        // The module's security is opened first.
        (
            Some(one_procedure("EXTENDED_UNLOCKED", Some("0x00"))),
            RoutineWithheld::ProtectedAccess,
        ),
        // SDD runs the number with another byte: another function of it.
        (
            Some(one_procedure("EXTENDED_LOCKED", Some("0x0B"))),
            RoutineWithheld::NoProcedure,
        ),
        // With the byte and without it, and nothing says which is the car's.
        (
            Some(procedures(&[
                ("EXTENDED_LOCKED", None),
                ("EXTENDED_LOCKED", Some("0x00")),
            ])),
            RoutineWithheld::SeveralWays,
        ),
    ] {
        let row = row(profile);
        assert_eq!(row.runnable, None, "{reason:?}");
        assert_eq!(row.run, None, "{reason:?}");
        assert_eq!(row.withheld, Some(reason));
        assert_eq!(
            row.name.as_deref(),
            Some("Reset All Adaptions"),
            "listed all the same"
        );
    }
    // A routine outside the reviewed table is nobody's to explain.
    let library = library_of(&[index("mdx-test", MODULE, &[])]);
    let other = library
        .accepted_operations(&context(), "SYNTHMOD")
        .into_iter()
        .find(|row| row.identifier == "0x0400")
        .expect("listed");
    assert_eq!((other.run, other.withheld), (None, None));
}

/// The self test is settled by the same data: the profile's way where it has
/// the module, the index and the screen where it has not, and the reason
/// where SDD opens the module's security for it.
#[test]
fn the_self_test_is_run_as_the_profile_says_or_as_the_index_and_the_screen_do() {
    let screens = || {
        OdstInfoAdapter::new(source("odst-test", ODST))
            .unwrap()
            .parse(ODST)
            .unwrap()
    };
    let test = |batches: &[IngestionBatch]| {
        library_of(batches)
            .self_tests(&context(), "SYNTHMOD")
            .into_iter()
            .find(|test| test.test_id == "202")
            .expect("the screen of the self test")
    };
    let profiled = test(&[index("mdx-test", MODULE, &[]), runs(PROFILE), screens()]);
    let run = profiled.run.expect("the profile has the module");
    // The longer of the two times: the screen's three seconds, not the
    // profile's two and a half.
    assert_eq!((run.session.as_str(), run.time_ms), ("03", 3000));
    assert_eq!(run.results.as_deref(), Some("completion"));
    assert_eq!(profiled.withheld, None);

    let by_the_index = test(&[index("mdx-test", MODULE, &[]), screens()]);
    let run = by_the_index.run.expect("the index and the screen");
    assert_eq!((run.session.as_str(), run.time_ms), ("03", 3000));
    assert_eq!(run.results, None, "nothing says the module keeps any");

    let behind_security = PROFILE.replace(
        "<time>2500</time>\n\t\t\t<session>EXTENDED_LOCKED</session>",
        "<time>2500</time>\n\t\t\t<session>EXTENDED_UNLOCKED</session>",
    );
    let behind_security = behind_security.as_str();
    assert_ne!(behind_security, PROFILE);
    let withheld = test(&[
        index("mdx-test", MODULE, &[]),
        runs(behind_security),
        screens(),
    ]);
    assert_eq!(withheld.run, None);
    assert_eq!(withheld.withheld, Some(RoutineWithheld::ProtectedAccess));

    // A module whose index does not declare the routine is given neither.
    let undeclared = test(&[runs(PROFILE), screens()]);
    assert_eq!((undeclared.run, undeclared.withheld), (None, None));
}

/// SDD gives many of the engine controller's self tests to some engines only
/// (ADR-0032, amended 2026-12-19): the test waits until this car's engine is
/// known, runs on an engine it is given to, and is not another engine's.
#[test]
fn a_self_test_sdd_gives_to_one_engine_waits_for_the_engine() {
    let every_engines = "<odstTestQualifier model=\"SYNTHA\" year=\"BASE\"/>";
    assert!(ODST.contains(every_engines));
    let one_engines = ODST.replace(
        every_engines,
        "<odstTestQualifier model=\"SYNTHA\" year=\"MY10\">\
         <qual type=\"TYPE\" value=\"SYNTHENGINE\"/></odstTestQualifier>",
    );
    let library = library_of(&[
        index("mdx-test", MODULE, &[]),
        runs(PROFILE),
        OdstInfoAdapter::new(source("odst-test", &one_engines))
            .unwrap()
            .parse(&one_engines)
            .unwrap(),
    ]);
    let test = |engine: Option<&str>| {
        let car = diagnostic_session::VehicleContext {
            powertrain: engine.map(str::to_string),
            ..context()
        };
        library
            .self_tests(&car, "SYNTHMOD")
            .into_iter()
            .find(|test| test.test_id == "202")
    };

    let unknown = test(None).expect("listed all the same");
    assert_eq!(unknown.run, None);
    assert_eq!(unknown.withheld, Some(RoutineWithheld::EngineNotStated));

    let given = test(Some("SYNTHENGINE")).expect("this engine's");
    assert!(given.run.is_some());
    assert_eq!(given.withheld, None);

    assert!(test(Some("OTHERENGINE")).is_none());
}
