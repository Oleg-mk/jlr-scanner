//! The fault-code help SDD carries, chosen for the car in front of us.
//!
//! SDD writes a different help screen for the same code depending on the
//! module, the model, the model year and the fault type. Two thirds of the
//! corpus's codes carry one; the rest carry a placeholder. What matters here
//! is that the right screen is chosen or none is: the neighbouring model
//! year's causes and actions would send someone to the wrong part.
//!
//! Since `ADR-0034` the words are SDD's own: English from the English pack,
//! and the same screen in Russian from the Russian one, joined line to line
//! by the mnemonic's name.

use knowledge::{
    sha256_bytes, ContentFingerprint, IngestionAdapter, RedistributionStatus, SourceId,
    SourceRecord, SourceType, VehicleContext,
};
use sdd_ingest::{
    CarList, DtcDescriptionAdapter, DtcHelpAdapter, ModelYearTimeline, DTC_HELP_LANGUAGE_RUSSIAN,
};

const FIXTURE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_dtc_help.xml");
const FIXTURE_RUS: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_dtc_help_rus.xml");

fn source(id: &str, locator: &str, text: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: format!("DTC help fixture {id}"),
        source_type: SourceType::Synthetic,
        origin: "diagnostic-session test".into(),
        source_locator: locator.into(),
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

fn timeline() -> ModelYearTimeline {
    // The designations the fixture uses, so a calendar year can tell MY06 from
    // MY07 (ADR-0011); MY08 bounds MY07 from above.
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY06", "MY07", "MY08"] {
        timeline.observe("SYNTHA", marker).unwrap();
    }
    timeline
}

/// The English pack alone — what every library issued before 2026-09-13 is.
fn english_library() -> diagnostic_session::KnowledgeLibrary {
    let batch = DtcHelpAdapter::new(source(
        "dtc-help-test",
        "fixtures/knowledge/synthetic/f9_dtc_help.xml",
        FIXTURE,
    ))
    .unwrap()
    .with_timeline(timeline())
    .parse(FIXTURE)
    .unwrap();
    diagnostic_session::KnowledgeLibrary::from_manifests([(
        "dtc_help.json",
        serde_json::to_string(&batch).unwrap().as_str(),
    )])
}

/// Both packs, as the exporter writes them since `ADR-0034`: one bundle,
/// the Russian text beside the English under its own source.
fn library() -> diagnostic_session::KnowledgeLibrary {
    let english = DtcHelpAdapter::new(source(
        "dtc-help-test",
        "fixtures/knowledge/synthetic/f9_dtc_help.xml",
        FIXTURE,
    ))
    .unwrap()
    .with_timeline(timeline())
    .parse(FIXTURE)
    .unwrap();
    let russian = DtcHelpAdapter::new(source(
        "dtc-help-test-rus",
        "fixtures/knowledge/synthetic/f9_dtc_help_rus.xml",
        FIXTURE_RUS,
    ))
    .unwrap()
    .with_timeline(timeline())
    .with_language(DTC_HELP_LANGUAGE_RUSSIAN)
    .unwrap()
    .parse(FIXTURE_RUS)
    .unwrap();
    let english = serde_json::to_string(&english).unwrap();
    let russian = serde_json::to_string(&russian).unwrap();
    diagnostic_session::KnowledgeLibrary::from_manifests([
        ("dtc_help.json", english.as_str()),
        ("dtc_help.json", russian.as_str()),
    ])
}

fn car(model_year: Option<u16>) -> VehicleContext {
    VehicleContext {
        vehicle_program: Some("SYNTHA".into()),
        model_year,
        ..VehicleContext::default()
    }
}

/// The help stands under the module's second name (ADR-0037, amended
/// 2026-12-19), for a module on a CAN bus and for one on a serial line.
#[test]
fn the_help_is_found_under_the_second_name_sdd_gives_the_module() {
    for (module, second) in [("KVM", "RFA"), ("LR_SCLM_L322", "SCLM")] {
        let text = FIXTURE.replace("SYNTHMOD", second);
        let batch = DtcHelpAdapter::new(source(
            "dtc-help-second-name",
            "fixtures/knowledge/synthetic/f9_dtc_help.xml",
            &text,
        ))
        .unwrap()
        .with_timeline(timeline())
        .parse(&text)
        .unwrap();
        let library = diagnostic_session::KnowledgeLibrary::from_manifests([(
            "dtc_help.json",
            serde_json::to_string(&batch).unwrap().as_str(),
        )]);
        let described = library.describe_dtc_with_help("0x0000", 17, module, &car(Some(2006)));
        assert_eq!(
            described.help.first().map(String::as_str),
            Some("Possible causes:"),
            "{module}"
        );
        // Another module of the car has no part in it.
        let other = library.describe_dtc_with_help("0x0000", 17, "PCM", &car(Some(2006)));
        assert!(other.help.is_empty(), "{:?}", other.help);
    }
}

#[test]
fn the_model_year_chooses_the_screen_and_the_fault_type_chooses_the_wording() {
    let library = library();

    // A 2006 car gets the screen SDD gives MY06 for fault type 17, in SDD's
    // own English, colon and all (`ADR-0034`).
    let described = library.describe_dtc_with_help("0x0000", 17, "SYNTHMOD", &car(Some(2006)));
    assert_eq!(
        described.help,
        vec![
            "Possible causes:".to_string(),
            "Synthetic sensor circuit open, resistance above 2.30 ohms between -40°C and +85°C"
                .to_string(),
            "Actions required:".to_string(),
            "Refer to the synthetic circuit diagrams and test the sensor circuit.".to_string(),
        ]
    );
    assert!(described.help_note.is_none());

    // A 2007 car gets the other one — the same code, the same fault type.
    let later = library.describe_dtc_with_help("0x0000", 17, "SYNTHMOD", &car(Some(2007)));
    assert_eq!(
        later.help,
        vec![
            "Possible causes:".to_string(),
            "Synthetic sensor circuit – short to ground".to_string(),
        ]
    );
}

/// A library exported before 2026-12-17 gives 1,531 codes the name of a text
/// for a description, and `J_14229_DTC_U0256` stood on the screen where the
/// words belong. Such a name is never said: the words another entry has are,
/// the generic one's; with none, there is no description and the help stands.
#[test]
fn the_name_of_a_text_is_never_said_for_a_description() {
    let english = DtcHelpAdapter::new(source(
        "dtc-help-test",
        "fixtures/knowledge/synthetic/f9_dtc_help.xml",
        FIXTURE,
    ))
    .unwrap()
    .with_timeline(timeline())
    .parse(FIXTURE)
    .unwrap();
    let exported_before = serde_json::to_string(&english)
        .unwrap()
        .replace("Synthetic watchdog reset", "SYNTH_14229_DTC_0000")
        // A lettered code: only that one takes a wording for any module.
        .replace("DTC-0x0000", "DTC-P0000");
    let index = r#"<dtcDescriptionList><dtc id="P0000">Synthetic generic wording</dtc></dtcDescriptionList>"#;
    let generic = DtcDescriptionAdapter::new(source("dtc-index-test", "synthetic", index))
        .unwrap()
        .parse(index)
        .unwrap();
    let generic = serde_json::to_string(&generic).unwrap();
    let named_too = generic
        .replace("dtc-index-test", "dtc-index-test-rus")
        .replace(
            r#"{"kind":"alias"}"#,
            r#"{"kind":"custom","name":"sdd_dtc_description.rus"}"#,
        )
        .replace("Synthetic generic wording", "SYNTH_14229_DTC_0000_RUS");
    assert_ne!(named_too, generic);

    let car = car(Some(2006));
    let nameless = diagnostic_session::KnowledgeLibrary::from_manifests([(
        "dtc_help.json",
        exported_before.as_str(),
    )]);
    let said = nameless.describe_dtc_with_help("P0000", 17, "SYNTHMOD", &car);
    assert_eq!(said.description, None);
    assert_eq!(said.description_scope, None);
    assert_eq!(said.help.len(), 4, "the help is still offered");

    let worded = diagnostic_session::KnowledgeLibrary::from_manifests([
        ("dtc_help.json", exported_before.as_str()),
        ("dtc_index.json", generic.as_str()),
        ("dtc_index.json", named_too.as_str()),
    ]);
    let said = worded.describe_dtc("P0000", 17, "SYNTHMOD");
    assert_eq!(
        said.description.as_deref(),
        Some("Synthetic generic wording")
    );
    assert_eq!(said.description_scope.as_deref(), Some("generic"));
    assert!(said.description_data_texts.is_empty());
}

#[test]
fn the_russian_pack_gives_the_same_screen_line_for_line_by_name() {
    let library = library();

    // The MY07 screen: both lines have Russian.
    let later = library.describe_dtc_with_help("0x0000", 17, "SYNTHMOD", &car(Some(2007)));
    assert_eq!(
        later.help_texts.get("rus"),
        Some(&vec![
            "Возможные причины:".to_string(),
            "Синтетическая цепь датчика – короткое замыкание на массу".to_string(),
        ]),
        "{:?}",
        later.help_texts
    );
    // Russian is the only other language the library has; nothing is
    // invented for a language SDD does not ship.
    assert_eq!(later.help_texts.len(), 1);

    // The MY06 screen: the Russian pack has no text for SYNTH_ACTION_1, so
    // that line keeps its English and the list stays the screen's length.
    let described = library.describe_dtc_with_help("0x0000", 17, "SYNTHMOD", &car(Some(2006)));
    let russian = described.help_texts.get("rus").expect("the Russian screen");
    assert_eq!(russian.len(), described.help.len());
    assert_eq!(russian[0], "Возможные причины:");
    assert_eq!(russian[2], "Необходимые действия:");
    assert_eq!(
        russian[3],
        "Refer to the synthetic circuit diagrams and test the sensor circuit."
    );
}

#[test]
fn a_library_without_the_russian_pack_reads_as_it_always_did() {
    let library = english_library();
    let described = library.describe_dtc_with_help("0x0000", 17, "SYNTHMOD", &car(Some(2006)));
    assert_eq!(described.help.len(), 4);
    assert!(
        described.help_texts.is_empty(),
        "{:?}",
        described.help_texts
    );
}

#[test]
fn a_car_described_too_loosely_is_told_so_rather_than_given_the_wrong_screen() {
    let library = library();
    // No model year: both screens survive, and neither is shown.
    let vague = library.describe_dtc_with_help("0x0000", 17, "SYNTHMOD", &car(None));
    assert!(vague.help.is_empty());
    assert!(vague.help_texts.is_empty());
    assert!(
        vague
            .help_note
            .as_deref()
            .is_some_and(|note| note.contains("model year")),
        "{:?}",
        vague.help_note
    );
}

/// Until 2026-12-28 the first screen of a model-year was every engine's.
#[test]
fn an_engine_is_given_its_own_screen_and_one_with_none_is_given_none() {
    let engine = |name: &str| format!(r#"<qual type="TYPE" value="{name}"/>"#);
    let row = |name: &str| {
        let engine = engine(name);
        format!(r#"<helpScreenQualifier model="SYNTHA" year="MY06">{engine}</helpScreenQualifier>"#)
    };
    // Both screens of the failure type are of one model-year now.
    let (before, screens) = FIXTURE
        .split_once(r#"<helpScreenDataName id="9002""#)
        .unwrap();
    let screens = screens
        .replacen(
            r#"<helpScreenQualifier model="SYNTHA" year="MY06"/>"#,
            &row("V6DIESEL"),
            1,
        )
        .replacen(
            r#"<helpScreenQualifier model="SYNTHA" year="MY07"/>"#,
            &row("V8SC"),
            1,
        );
    let text = format!(r#"{before}<helpScreenDataName id="9002"{screens}"#);
    let listed: String = ["V6DIESEL", "V8SC", "GTDI"]
        .map(|name| {
            let engine = engine(name);
            format!(
                r#"<variant><qualifier model="SYNTHA" year="MY06">{engine}</qualifier></variant>"#
            )
        })
        .concat();
    let cars = CarList::read(&format!("<vehicle_master>{listed}</vehicle_master>")).unwrap();
    let batch = DtcHelpAdapter::new(source("dtc-help-engines", "a document of the test", &text))
        .unwrap()
        .with_timeline(timeline())
        .with_cars(cars.into())
        .parse(&text)
        .unwrap();
    let library = diagnostic_session::KnowledgeLibrary::from_manifests([(
        "dtc_help.json",
        serde_json::to_string(&batch).unwrap().as_str(),
    )]);
    let help_of = |engine: Option<&str>| {
        let car = VehicleContext {
            powertrain: engine.map(str::to_string),
            ..car(Some(2006))
        };
        library
            .describe_dtc_with_help("0x0000", 17, "SYNTHMOD", &car)
            .help
    };
    assert!(help_of(Some("V6DIESEL"))[1].contains("circuit open"));
    assert!(help_of(Some("V8SC"))[1].contains("short to ground"));
    assert!(help_of(Some("GTDI")).is_empty());
    assert!(help_of(None).is_empty());
}

#[test]
fn help_belongs_to_the_module_and_the_fault_type_that_carry_it() {
    let library = library();

    // Another module's read of the same code gets no help from this one.
    let elsewhere = library.describe_dtc_with_help("0x0000", 17, "OTHERMOD", &car(Some(2006)));
    assert!(elsewhere.help.is_empty());
    assert!(elsewhere.help_note.is_none());

    // A fault type the data has no screen for gets nothing, not the nearest
    // screen: the code is the same, the fault is not.
    let other_fault = library.describe_dtc_with_help("0x0000", 18, "SYNTHMOD", &car(Some(2006)));
    assert!(other_fault.help.is_empty());

    // A code the data does not carry at all.
    let unknown = library.describe_dtc_with_help("P0301", 0, "SYNTHMOD", &car(Some(2006)));
    assert!(unknown.help.is_empty());
    assert!(unknown.help_note.is_none());
}
