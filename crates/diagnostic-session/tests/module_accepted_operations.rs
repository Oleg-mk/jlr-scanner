//! What a module declares it will accept, as the session reports it
//! (`ADR-0035`).
//!
//! The rows are knowledge and nothing sends them. What the session adds to
//! the ingest is the class each operation would have to be granted: a value
//! written into a module persists, an output driven by hand does not, and a
//! routine is a procedure of its own. Three classes, all three unused by
//! this build, and the row carries its own so the boundary is readable
//! beside the thing it stops.

use app_contracts::{
    CauseKind, CauseRequest, RoutineOccasion, RoutineStep, RoutineWithheld, VehicleContextInput,
};
use knowledge::{
    sha256_bytes, AdviceKind, AdviceWay, Applicability, ClaimKey, Complaint, ComplaintList,
    ContentFingerprint, DiagnosticAdvice, EntityKind, EvidenceClass, EvidenceId, EvidenceRecord,
    IngestionAdapter, IngestionBatch, KnowledgeEntity, KnowledgeRecord, KnowledgeValue,
    RedistributionStatus, SourceId, SourceLocator, SourceRecord, SourceType, ValidationState,
    Wording, COMPLAINT_LIST_CLAIM, COMPLAINT_LIST_ID, DIAGNOSTIC_ADVICE_CLAIM,
};
use sdd_ingest::{
    CcfAdapter, ModelYearTimeline, ModuleAccessAdapter, OdstInfoAdapter, PlatformAdapter,
    ProcedureOffers, RoutineProfileAdapter, VariantQualifiersAdapter, YEAR_BREAKPOINT_DIMENSION,
};
use std::collections::BTreeMap;

const MODULE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_mdx_module.xml");
const PROFILE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_routine_profile.xml");
const ODST: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_odst_info.xml");
const PLATFORM: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_platform.xml");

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

/// One run profile: how the routines of the car are run, each offered by an
/// item of the car's menu on every car.
fn runs(text: &str) -> IngestionBatch {
    runs_under(text, &menu_of(text, ""))
}

/// The same, under the menu given.
fn runs_under(text: &str, menu: &str) -> IngestionBatch {
    RoutineProfileAdapter::new(source("mdx-runs", text), "SYNTHA", "MY10")
        .unwrap()
        .with_offers(ProcedureOffers::read(menu).unwrap())
        .parse(text)
        .unwrap()
}

/// A menu in SDD's shape with one item for every procedure of a profile,
/// each under the conditions given (`<qual .../>` elements, or nothing).
fn menu_of(profile: &str, quals: &str) -> String {
    let items: String = profile
        .split("<run_routine id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .enumerate()
        .map(|(at, name)| {
            format!(
                "<menuitem id=\"{}\" parentid=\"0\"><qualifier>{quals}</qualifier><job_list>\
                 <job id=\"J_10\" target=\"{name}\" type=\"GA_MDXServices_01\" \
                 funcName=\"ControlRoutine\"/></job_list></menuitem>",
                100 + at
            )
        })
        .collect();
    format!("<configmenu>{items}</configmenu>")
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

/// The screens of the self tests, as the ODST pack gives them.
fn screens() -> IngestionBatch {
    OdstInfoAdapter::new(source("odst-test", ODST))
        .unwrap()
        .parse(ODST)
        .unwrap()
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
    // What it would have been is said all the same: the window tells a person so.
    assert_eq!(unstated.line_kind.as_deref(), Some("LEARNED_VALUES"));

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
        assert_eq!(row.line_kind.as_deref(), Some("LEARNED_VALUES"), "{id}");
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
    // The module's index and the screen of its self test: what a copy from
    // before the run profiles holds of a routine.
    let bundle = serde_json::to_string(&vec![index("mdx-test", MODULE, &[]), screens()]).unwrap();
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
            edition: None,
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
        let test = library
            .self_tests(&context(), "SYNTHMOD")
            .into_iter()
            .find(|test| test.test_id == "202")
            .expect("the screen of the self test");
        (row.withheld, test.withheld, test.run.is_some())
    };
    // The older copy has a procedure for no routine, the self test's
    // neither: it is not run the way of the index and the screen, which is
    // SDD's way for some modules and not for others (amended the same day,
    // the second amendment).
    assert_eq!(
        issued_on("2026-12-15"),
        (
            Some(RoutineWithheld::LibraryOlder),
            Some(RoutineWithheld::LibraryOlder),
            false
        )
    );
    // A copy of the day the profiles came: a module SDD's profile does not
    // have is run by its index and its screen, as before.
    assert_eq!(
        issued_on("2026-12-19"),
        (Some(RoutineWithheld::NoProcedure), None, true)
    );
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

/// The profile with the self test behind the module's security.
fn behind_security() -> String {
    let locked = "<time>2500</time>\n\t\t\t<session>EXTENDED_LOCKED</session>";
    assert!(PROFILE.contains(locked));
    PROFILE.replace(locked, &locked.replace("LOCKED", "UNLOCKED"))
}

/// The self test is settled by the same data: the profile's way where it has
/// the module, the index and the screen where it has not, and the reason
/// where SDD opens the module's security for it.
#[test]
fn the_self_test_is_run_as_the_profile_says_or_as_the_index_and_the_screen_do() {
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

    let withheld = test(&[
        index("mdx-test", MODULE, &[]),
        runs(&behind_security()),
        screens(),
    ]);
    assert_eq!(withheld.run, None);
    assert_eq!(withheld.withheld, Some(RoutineWithheld::ProtectedAccess));

    // A module whose index does not declare the routine is given neither.
    let undeclared = test(&[runs(PROFILE), screens()]);
    assert_eq!((undeclared.run, undeclared.withheld), (None, None));
}

/// One complaint, and a rule of SDD's that answers it with the module's own
/// test.
fn advice_of_the_self_test() -> IngestionBatch {
    let list = ComplaintList {
        items: vec![Complaint {
            id: "11".into(),
            ..Complaint::default()
        }],
    };
    let advice = DiagnosticAdvice {
        kind: AdviceKind::Tool,
        number: "ODST_SYNTHMOD_0202".into(),
        title: Wording::default(),
        ways: vec![AdviceWay {
            weight: 40,
            complaints: vec![vec!["11".into()]],
            ..AdviceWay::default()
        }],
    };
    let evidence = EvidenceId::new("advice-test.ev").unwrap();
    let source = source("advice-test", "written for this test");
    let record = |kind: EntityKind, id: &str, claim: &str, said: String| KnowledgeRecord {
        id: format!("advice-test.{claim}"),
        entity: KnowledgeEntity {
            kind,
            id: id.into(),
        },
        key: ClaimKey::Custom { name: claim.into() },
        value: KnowledgeValue::Text { value: said },
        applicability: Applicability::default(),
        evidence_ids: vec![evidence.clone()],
        validation_state: ValidationState::Unverified,
    };
    let records = vec![
        record(
            EntityKind::DiagnosticCapability,
            COMPLAINT_LIST_ID,
            COMPLAINT_LIST_CLAIM,
            serde_json::to_string(&list).unwrap(),
        ),
        record(
            EntityKind::VehicleProgram,
            "SYNTHA",
            DIAGNOSTIC_ADVICE_CLAIM,
            serde_json::to_string(&advice).unwrap(),
        ),
    ];
    IngestionBatch {
        schema_version: knowledge::KNOWLEDGE_SCHEMA_VERSION,
        evidence: vec![EvidenceRecord {
            id: evidence.clone(),
            source_id: source.id.clone(),
            evidence_class: Some(EvidenceClass::SyntheticTest),
            locator: SourceLocator {
                description: "written for this test".into(),
                document_page: None,
                document_section: None,
                record_key: None,
                capture_timestamp_us: None,
            },
            excerpt: None,
            notes: None,
        }],
        source,
        records,
    }
}

/// An advice leads to a module's own test where this product runs it. One it
/// does not run stands among what it does not do (`ADR-0053`), and is no key
/// to a page that has no such test.
#[test]
fn an_advice_leads_to_a_self_test_only_where_it_is_run() {
    // Which modules the car has.
    let modules = PlatformAdapter::new(source("platform-test", PLATFORM))
        .unwrap()
        .parse(PLATFORM)
        .unwrap();
    let answered = |profile: &str| {
        let library = library_of(&[
            modules.clone(),
            index("mdx-test", MODULE, &[]),
            runs(profile),
            screens(),
            advice_of_the_self_test(),
        ]);
        let request = CauseRequest {
            context: VehicleContextInput {
                vehicle_program: "SYNTHA".into(),
                ..VehicleContextInput::default()
            },
            vin: None,
            codes: Vec::new(),
            complaints: vec!["11".into()],
        };
        let list = library.causes(&request, None);
        let led = list.advice.iter().filter_map(|one| one.self_test.clone());
        let led: Vec<String> = led.map(|test| test.test_id).collect();
        let not_done: Vec<CauseKind> = list.not_done.iter().map(|one| one.kind).collect();
        (led, not_done)
    };
    assert_eq!(answered(PROFILE), (vec!["202".to_string()], Vec::new()));
    let not_run = answered(&behind_security());
    assert_eq!(not_run, (Vec::new(), vec![CauseKind::SelfTest]));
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

const CCF: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_ccf_data.xml");
const CARS: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_vehicle_manifest.xml");
const MENU: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_routine_menu.xml");

/// The reset of one module on one car, with what is known of that car.
fn reset_of(
    library: &diagnostic_session::KnowledgeLibrary,
    context: &diagnostic_session::VehicleContext,
    configuration: Option<&[(&str, &str)]>,
) -> app_contracts::AcceptedOperationSummary {
    let held: Option<BTreeMap<String, String>> = configuration.map(|pairs| {
        pairs
            .iter()
            .map(|(parameter, option)| (parameter.to_string(), option.to_string()))
            .collect()
    });
    let car = library.car_qualifiers(context, held.as_ref());
    library
        .accepted_operations_of_car(context, "SYNTHMOD", &car)
        .into_iter()
        .find(|row| row.identifier == "0x0406")
        .expect("the number is listed")
}

/// A reset SDD has in its run profile and no item of its menu runs is one
/// SDD does not run on the car, and neither does this product (ADR-0036,
/// amendment of 2026-12-19, the second).
#[test]
fn a_reset_no_item_of_sdds_menu_runs_is_not_offered() {
    let profile = one_procedure("DEFAULT", None);
    let nowhere = library_of(&[
        index("mdx-test", MODULE, &[]),
        runs_under(&profile, "<configmenu/>"),
    ]);
    let row = reset_row(&nowhere, None);
    assert_eq!(row.runnable, None);
    assert_eq!(row.withheld, Some(RoutineWithheld::NotOffered));
    // The same procedure with an item that runs it.
    let somewhere = library_of(&[index("mdx-test", MODULE, &[]), runs(&profile)]);
    assert_eq!(reset_row(&somewhere, None).withheld, None);
}

/// SDD's item for a seat resets it and calibrates it. The reset alone is in
/// no item, and this product does not run it alone either; where an item
/// runs the reset and nothing else, the reset is offered with the steps and
/// the occasion that item gives.
#[test]
fn a_reset_is_offered_by_an_item_of_its_own_with_the_steps_around_it() {
    let profile = one_procedure("DEFAULT", None);
    let item = |jobs: &str| {
        format!(
            "<configmenu><menuitem id=\"100\" parentid=\"0\"><job_list>{jobs}</job_list>\
             </menuitem></configmenu>"
        )
    };
    let run = "<job id=\"J_30\" target=\"RESET_0\" type=\"GA_MDXServices_01\" \
               funcName=\"ControlRoutine\"/>";
    let row = |menu: &str| {
        reset_row(
            &library_of(&[index("mdx-test", MODULE, &[]), runs_under(&profile, menu)]),
            None,
        )
    };
    let calibrated = row(&item(&format!(
        "{run}<job id=\"J_40\" target=\"SEAT_CALIBRATE\" type=\"GA_MDXServices_01\" \
         funcName=\"ControlRoutine\"/>"
    )));
    assert_eq!(calibrated.runnable, None);
    assert_eq!(calibrated.withheld, Some(RoutineWithheld::PartOfProcedure));

    let alone = row(&item(&format!(
        "<job id=\"J_10\" target=\"BatteryReplacement.xml\" type=\"GA_GUIServices_01\"/>\
         <job id=\"J_20\" target=\"STATE_VALUE_IGNITION_ON\" type=\"GA_StateModelServices_01\"/>\
         {run}\
         <job id=\"J_40\" target=\"STATE_VALUE_IGNITION_OFF\" type=\"GA_StateModelServices_01\"/>\
         <job id=\"J_50\" target=\"\" type=\"SA_DTCClearRead_04\" module_type=\"SYNTHMOD\"/>"
    )));
    assert_eq!(alone.withheld, None);
    let plan = alone.run.expect("the reset's own item");
    assert_eq!(plan.before, [RoutineStep::IgnitionOn]);
    assert_eq!(
        plan.after,
        [RoutineStep::IgnitionOff, RoutineStep::ClearCodes]
    );
    assert_eq!(plan.occasions, [RoutineOccasion::BatteryReplaced]);
}

/// A copy of the library made after the run profiles came and before the
/// menus were read holds how a reset is run and not whether SDD offers it.
/// That is said of the copy - "not offered" would be said of SDD, and SDD
/// may well offer it. The self test, which no menu gates, runs with it.
#[test]
fn a_copy_that_does_not_say_what_sdds_menu_offers_says_so_of_itself() {
    let unsaid = RoutineProfileAdapter::new(source("mdx-runs", PROFILE), "SYNTHA", "MY10")
        .unwrap()
        .parse(PROFILE)
        .unwrap();
    let library = library_of(&[index("mdx-test", MODULE, &[]), unsaid, screens()]);
    let row = reset_row(&library, None);
    assert_eq!(row.runnable, None);
    assert_eq!(row.withheld, Some(RoutineWithheld::LibraryOlder));
    let test = library
        .self_tests(&context(), "SYNTHMOD")
        .into_iter()
        .find(|test| test.test_id == "202")
        .expect("the screen of the self test");
    assert_eq!(test.withheld, None);
    assert!(test.run.is_some());
    // The same profile under its menu: the reset is one the menu runs on
    // no car, and that is said of SDD.
    let said = library_of(&[
        index("mdx-test", MODULE, &[]),
        runs_under(PROFILE, MENU),
        screens(),
    ]);
    assert_eq!(
        reset_row(&said, None).withheld,
        Some(RoutineWithheld::NotOffered)
    );
}

/// SDD offers a procedure under what the car's configuration says of the
/// car. Until the configuration is read the reset waits for it; once read,
/// the car either meets the condition or is not offered the reset.
#[test]
fn a_reset_offered_by_the_configuration_waits_for_it_and_then_follows_it() {
    let profile = one_procedure("DEFAULT", None);
    let menu = menu_of(
        &profile,
        "<qual type=\"CM_QUAL_SYNTH_HEATER\" value=\"VAL_SYNTH_HEATER\"/>",
    );
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY08", "MY10", "MY12"] {
        timeline.observe("SYNTHA", marker).unwrap();
    }
    let layout = CcfAdapter::new(source("ccf-test", CCF))
        .unwrap()
        .with_timeline(timeline)
        .parse(CCF)
        .unwrap();
    let library = library_of(&[
        index("mdx-test", MODULE, &[]),
        runs_under(&profile, &menu),
        layout,
    ]);
    let mut context = context();
    context.model_year = Some(2010);
    context
        .other
        .insert(YEAR_BREAKPOINT_DIMENSION.to_string(), "MY10".to_string());

    let unread = reset_of(&library, &context, None);
    assert_eq!(unread.runnable, None);
    assert_eq!(unread.withheld, Some(RoutineWithheld::ConfigurationNotRead));

    let heated = reset_of(
        &library,
        &context,
        Some(&[("PARAM_SYNTH_HEATED_SEATS", "TRUE")]),
    );
    assert_eq!(heated.runnable.as_deref(), Some("LEARNED_VALUES"));
    assert_eq!(heated.withheld, None);

    let plain = reset_of(
        &library,
        &context,
        Some(&[("PARAM_SYNTH_HEATED_SEATS", "FALSE")]),
    );
    assert_eq!(plain.runnable, None);
    assert_eq!(plain.withheld, Some(RoutineWithheld::NotOffered));

    // Read, and the parameter is not among what the car gave: nothing here
    // can learn it, and the reset is not held back for it.
    assert_eq!(reset_of(&library, &context, Some(&[])).withheld, None);
}

/// What SDD's own list of cars states of a variant settles a condition no
/// configuration holds: the reset of the hybrid is the hybrid's.
#[test]
fn a_reset_offered_to_one_variant_of_sdds_list_of_cars_is_that_variants() {
    let profile = one_procedure("DEFAULT", None);
    let menu = menu_of(
        &profile,
        "<qual type=\"CM_QUAL_SYNTH_POWERTRAIN\" value=\"VAL_SYNTH_HYBRID\"/>",
    );
    let cars = VariantQualifiersAdapter::new(source("cars-test", CARS))
        .unwrap()
        .parse(CARS)
        .unwrap();
    let library = library_of(&[
        index("mdx-test", MODULE, &[]),
        runs_under(&profile, &menu),
        cars,
    ]);
    let of = |engine: Option<&str>| {
        let mut context = context();
        context.powertrain = engine.map(str::to_string);
        reset_of(&library, &context, None)
    };
    assert_eq!(of(Some("HYSYNTH")).withheld, None);
    assert_eq!(
        of(Some("V6SYNTH")).withheld,
        Some(RoutineWithheld::NotOffered)
    );
    // Which variant the car is, is the engine's to say.
    assert_eq!(of(None).withheld, Some(RoutineWithheld::EngineNotStated));
    // An engine SDD's list states nothing of: nothing can say, and SDD
    // itself would ask.
    assert_eq!(of(Some("V8SYNTH")).withheld, None);
}

/// The session judges a condition by the names the ingest records it under.
#[test]
fn the_engine_and_its_capacity_are_named_as_the_ingest_records_them() {
    assert_eq!(
        diagnostic_session::conditions::ENGINE_QUALIFIER,
        sdd_ingest::ENGINE_QUALIFIER
    );
    assert_eq!(
        diagnostic_session::conditions::ENGINE_SUB_TYPE_QUALIFIER,
        sdd_ingest::ENGINE_SUB_TYPE_QUALIFIER
    );
    assert_eq!(
        sdd_ingest::qualifier_name("Type"),
        diagnostic_session::conditions::ENGINE_QUALIFIER
    );
    assert_eq!(
        sdd_ingest::qualifier_name(" subtype "),
        diagnostic_session::conditions::ENGINE_SUB_TYPE_QUALIFIER
    );
    assert_eq!(
        sdd_ingest::qualifier_name("Model"),
        diagnostic_session::conditions::MODEL_QUALIFIER
    );
    assert_eq!(
        sdd_ingest::qualifier_name("YEAR"),
        diagnostic_session::conditions::YEAR_QUALIFIER
    );
    assert_eq!(sdd_ingest::qualifier_name("CM_QUAL_TV"), "CM_QUAL_TV");
}
