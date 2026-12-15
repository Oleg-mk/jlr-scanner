//! What a module declares it will accept, as the session reports it
//! (`ADR-0035`).
//!
//! The rows are knowledge and nothing sends them. What the session adds to
//! the ingest is the class each operation would have to be granted: a value
//! written into a module persists, an output driven by hand does not, and a
//! routine is a procedure of its own. Three classes, all three unused by
//! this build, and the row carries its own so the boundary is readable
//! beside the thing it stops.

use knowledge::{
    sha256_bytes, ContentFingerprint, IngestionAdapter, RedistributionStatus, SourceId,
    SourceRecord, SourceType,
};
use sdd_ingest::ModuleAccessAdapter;

const MODULE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_mdx_module.xml");

fn library() -> diagnostic_session::KnowledgeLibrary {
    let source = SourceRecord {
        id: SourceId::new("mdx-test").unwrap(),
        title: "Module index fixture".into(),
        source_type: SourceType::Synthetic,
        origin: "diagnostic-session test".into(),
        source_locator: "fixtures/knowledge/synthetic".into(),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(MODULE.as_bytes())).unwrap(),
        ),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    };
    let batch = ModuleAccessAdapter::new(source, "SYNTHA", "MY10")
        .unwrap()
        .parse(MODULE)
        .unwrap();
    let manifest = serde_json::to_string(&batch).unwrap();
    diagnostic_session::KnowledgeLibrary::from_manifests([(
        "module_access.json",
        manifest.as_str(),
    )])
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
    let source = SourceRecord {
        id: SourceId::new("mdx-test-diesel").unwrap(),
        title: "Module index fixture, one engine's".into(),
        source_type: SourceType::Synthetic,
        origin: "diagnostic-session test".into(),
        source_locator: "fixtures/knowledge/synthetic".into(),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(MODULE.as_bytes())).unwrap(),
        ),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    };
    let batch = ModuleAccessAdapter::new(source, "SYNTHA", "MY10")
        .unwrap()
        .with_powertrains(["V6DIESEL".to_string()])
        .parse(MODULE)
        .unwrap();
    let manifest = serde_json::to_string(&batch).unwrap();
    diagnostic_session::KnowledgeLibrary::from_manifests([(
        "module_access.json",
        manifest.as_str(),
    )])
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
/// (none for every engine). The id decides which of the two is met first.
fn library_with_a_second_document(
    id: &str,
    name: &str,
    engines: &[&str],
) -> diagnostic_session::KnowledgeLibrary {
    let second = format!(
        "<MDX><ADMINISTRATION><SHORTNAME>SYNTHMOD</SHORTNAME></ADMINISTRATION><ECU_DATA>\
         <ROUTINE_IDENTIFIERS><ROUTINE ID=\"routine_0406\" SESSION_REFS=\"session_03\">\
         <NAME>{name}</NAME><NUMBER>0x0406</NUMBER></ROUTINE></ROUTINE_IDENTIFIERS>\
         </ECU_DATA></MDX>"
    );
    let manifest = |id: &str, text: &str, engines: &[&str]| {
        let source = SourceRecord {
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
        };
        let batch = ModuleAccessAdapter::new(source, "SYNTHA", "MY10")
            .unwrap()
            .with_powertrains(engines.iter().map(|engine| engine.to_string()))
            .parse(text)
            .unwrap();
        serde_json::to_string(&batch).unwrap()
    };
    let first = manifest("mdx-test", MODULE, &[]);
    let second = manifest(id, &second, engines);
    diagnostic_session::KnowledgeLibrary::from_manifests([
        ("module_access.json", first.as_str()),
        ("module_access_second.json", second.as_str()),
    ])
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
