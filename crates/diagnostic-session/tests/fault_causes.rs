//! What may be wrong where the car keeps a code (`ADR-0054`), chosen for the
//! car in front of us: its module, its model-year and the code's failure
//! type. A list of the neighbouring model-year would send a person to the
//! wrong part, so the right one is given or none is.

use app_contracts::{FaultCausesRequest, HeldFaultCode, ProcedureWording, VehicleContextInput};
use diagnostic_session::KnowledgeLibrary;
use knowledge::{RedistributionStatus, SourceId, SourceRecord, SourceType};
use sdd_ingest::{CarList, CauseShelf, CauseWords, ModelYearTimeline};

/// SDD's help on `P1A00`, made up for the test: every screen is one cause.
fn library() -> KnowledgeLibrary {
    let screens: [(&str, &str, &str, &str); 7] = [
        ("PCM", "MY06", "17", "Wire of 2006"),
        ("PCM", "MY07", "17", "Wire of 2007"),
        ("PCM", "MY06", "18", "Plug"),
        ("PCM", "MY07", "18", "Plug"),
        ("PCM", "MY06", "", "Anything of the module"),
        ("RFA", "MY06", "17", "Key"),
        ("ABS", "MY06", "17", "Wheel"),
    ];
    let mut parts = [const { String::new() }; 4];
    for (at, (module, year, kind, cause)) in screens.iter().enumerate() {
        let kind = match kind.is_empty() {
            true => String::new(),
            false => format!(r#"faultType="{kind}""#),
        };
        parts[0] += &format!(
            r#"<dtcDescriptionSelection {kind} helpScreenDataNameId="{at}"><dtcQualifier module="{module}" model="SYNTHA" year="{year}"/></dtcDescriptionSelection>"#
        );
        parts[1] += &format!(
            r#"<helpScreenDataName id="{at}"><helpScreenSelection helpScreenId="{at}"><helpScreenQualifier model="SYNTHA" year="{year}"/></helpScreenSelection></helpScreenDataName>"#
        );
        parts[2] += &format!(
            r#"<helpScreen id="{at}" name="S{at}"><helpScreenItem mnemonicName="CAUSE_{at}"/></helpScreen>"#
        );
        parts[3] += &format!(r#"<mnemonic name="CAUSE_{at}">{cause}</mnemonic>"#);
    }
    library_of(&["MY06", "MY07", "MY08"], &[], parts)
}

/// The library of one document on `P1A00`: whom the code is of, which screens
/// there are for whom, what is on them, and the texts. `engines` are those
/// SDD's list has for the first of the model-years.
fn library_of(markers: &[&str], engines: &[&str], parts: [String; 4]) -> KnowledgeLibrary {
    let mut timeline = ModelYearTimeline::new();
    for marker in markers {
        timeline.observe("SYNTHA", marker).unwrap();
    }
    let [selections, choices, list, texts] = parts;
    let listed: String = engines
        .iter()
        .map(|engine| {
            let of = quals(engine);
            let year = markers[0];
            format!(
                r#"<variant><qualifier model="SYNTHA" year="{year}">{of}</qualifier></variant>"#
            )
        })
        .collect();
    let cars = CarList::read(&format!("<vehicle_master>{listed}</vehicle_master>")).unwrap();
    let mut shelf = CauseShelf::new(timeline, cars);
    shelf
        .insert(&format!("<dtcHelp><dtcCode>P1A00</dtcCode><dtcDescriptionQualification>{selections}</dtcDescriptionQualification><helpScreenQualification>{choices}</helpScreenQualification><helpScreenList>{list}</helpScreenList><helpScreenMnemonicList>{texts}</helpScreenMnemonicList></dtcHelp>"), None)
        .unwrap();
    let source = SourceRecord {
        id: SourceId::new("made-up-causes").unwrap(),
        title: "Made-up help".into(),
        source_type: SourceType::Synthetic,
        origin: "test".into(),
        source_locator: "inline".into(),
        content_fingerprint: None,
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "written for this test".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    };
    let words = CauseWords {
        rows: [("Plug".to_string(), Some("Роз’єм".to_string()))].into(),
    };
    let (batch, _) = shelf.batch(&source, &words).unwrap();
    KnowledgeLibrary::from_manifests([(
        "fault_causes.json",
        serde_json::to_string(&batch).unwrap().as_str(),
    )])
}

/// The English of what is said of these codes on a car of this year.
fn said(year: Option<u16>, codes: &[(&str, &str)]) -> Vec<Vec<String>> {
    let request = FaultCausesRequest {
        context: VehicleContextInput {
            vehicle_program: "SYNTHA".into(),
            model_year: year,
            ..VehicleContextInput::default()
        },
        codes: codes
            .iter()
            .map(|(module, code)| HeldFaultCode {
                ecu_family: module.to_string(),
                code: code.to_string(),
                status: None,
            })
            .collect(),
    };
    let told = library().fault_causes(&request);
    let english = |list: &Vec<ProcedureWording>| list.iter().map(|one| one.eng.clone()).collect();
    told.codes.iter().map(english).collect()
}

#[test]
fn a_code_has_the_causes_of_its_module_its_model_year_and_its_failure_type() {
    // -11 is failure type 17. Every code has a list, in the order asked.
    assert_eq!(
        said(
            Some(2006),
            &[
                ("PCM", "P1A00-11"),
                ("ABS", "P1A00-11"),
                ("PCM", "P1A01-11")
            ]
        ),
        [vec!["Wire of 2006"], vec!["Wheel"], vec![]]
    );
    assert_eq!(said(Some(2007), &[("PCM", "P1A00-11")]), [["Wire of 2007"]]);
    // A type nothing is said of has what is said of the code itself.
    assert_eq!(
        said(Some(2006), &[("PCM", "P1A00-13"), ("ABS", "P1A00-13")]),
        [vec!["Anything of the module"], vec![]]
    );
}

#[test]
fn where_the_model_year_is_not_stated_only_what_all_of_them_say_is_said() {
    assert_eq!(
        said(None, &[("PCM", "P1A00-12"), ("PCM", "P1A00-11")]),
        [vec!["Plug"], vec![]]
    );
}

#[test]
fn the_causes_are_found_under_the_second_name_sdd_gives_the_module() {
    assert_eq!(said(Some(2006), &[("KVM", "P1A00-11")]), [["Key"]]);
}

#[test]
fn a_cause_nobody_has_written_in_a_language_is_said_in_sdds_english() {
    let request = FaultCausesRequest {
        context: VehicleContextInput {
            vehicle_program: "SYNTHA".into(),
            model_year: Some(2007),
            ..VehicleContextInput::default()
        },
        codes: ["P1A00-12", "P1A00-11"]
            .map(|code| HeldFaultCode {
                ecu_family: "PCM".into(),
                code: code.into(),
                status: None,
            })
            .into(),
    };
    let told = library().fault_causes(&request).codes;
    assert_eq!(told[0][0].ukr, "Роз’єм");
    assert_eq!(told[1][0].ukr, "Wire of 2007");
    assert_eq!(told[1][0].rus, "Wire of 2007");
}

/// `V6DIESEL 3L` as SDD's documents ask for it, or nothing.
fn quals(engine: &str) -> String {
    let (engine, litres) = engine.split_once(' ').unwrap_or((engine, ""));
    [("TYPE", engine), ("SUBTYPE", litres)]
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| format!(r#"<qual type="{name}" value="{value}"/>"#))
        .collect()
}

/// SDD's help on a code of an engine, made up for the test. It says beside a
/// screen whose engine it is for, or leaves that to the screen's own name.
fn library_of_engines() -> KnowledgeLibrary {
    // Whom the code is of, and the screens in SDD's order: the name, whom it
    // is for and the cause on it.
    type Screens = [(&'static str, &'static str, &'static str)];
    let codes: [(&str, &[&str], &Screens); 3] = [
        (
            "17",
            &["V6DIESEL", "V8SC", "V6SC", "GTDI"],
            &[
                ("P1A00_PCM_V6DIESEL_100", "", "Glow plug"),
                ("P1A00_PCM_HLP_2", "V8SC", "Coil"),
                ("P1A00_PCM_HLP_3", "V6SC", ""),
            ],
        ),
        (
            "18",
            &["V6DIESEL"],
            &[
                ("P1A00_PCM_HLP_4", "V6DIESEL 2.7L", "Small pump"),
                ("P1A00_PCM_HLP_5", "V6DIESEL 3L", "Large pump"),
            ],
        ),
        ("19", &["V6DIESEL"], &[("P1A00_PCM_HLP_6", "", "Any pump")]),
    ];
    let mut parts = [const { String::new() }; 4];
    for (at, (kind, engines, screens)) in codes.iter().enumerate() {
        let cars: String = engines
            .iter()
            .map(|engine| {
                let engine = quals(engine);
                format!(r#"<dtcQualifier module="PCM" model="SYNTHA" year="MY06">{engine}</dtcQualifier>"#)
            })
            .collect();
        parts[0] += &format!(
            r#"<dtcDescriptionSelection faultType="{kind}" helpScreenDataNameId="{at}">{cars}</dtcDescriptionSelection>"#
        );
        parts[1] += &format!(r#"<helpScreenDataName id="{at}">"#);
        for (name, engine, cause) in *screens {
            let engine = quals(engine);
            parts[1] += &format!(
                r#"<helpScreenSelection helpScreenId="{name}" helpScreenName="{name}"><helpScreenQualifier model="SYNTHA" year="MY06">{engine}</helpScreenQualifier></helpScreenSelection>"#
            );
            parts[2] += &format!(
                r#"<helpScreen id="{name}" name="{name}"><helpScreenItem mnemonicName="CAUSE_{name}"/></helpScreen>"#
            );
            parts[3] += &format!(r#"<mnemonic name="CAUSE_{name}">{cause}</mnemonic>"#);
        }
        parts[1] += "</helpScreenDataName>";
    }
    let engines = ["V6DIESEL 2.7L", "V6DIESEL 3L", "V8SC", "V6SC", "GTDI"];
    library_of(&["MY06"], &engines, parts)
}

fn said_on(engine: Option<&str>, litres: Option<&str>, code: &str) -> Vec<String> {
    let request = FaultCausesRequest {
        context: VehicleContextInput {
            vehicle_program: "SYNTHA".into(),
            model_year: Some(2006),
            powertrain: engine.map(str::to_string),
            variant: litres.map(str::to_string),
            ..VehicleContextInput::default()
        },
        codes: vec![HeldFaultCode {
            ecu_family: "PCM".into(),
            code: code.into(),
            status: None,
        }],
    };
    let told = library_of_engines().fault_causes(&request);
    told.codes[0].iter().map(|one| one.eng.clone()).collect()
}

/// Until 2026-12-28 the first screen of the model-year was every engine's: a
/// petrol V8 that misfired was told what a diesel's injectors do.
#[test]
fn a_code_has_the_causes_of_the_engine_it_is_read_on() {
    assert_eq!(said_on(Some("V8SC"), None, "P1A00-11"), ["Coil"]);
    // Nothing beside the screen says whose it is: its name does.
    assert_eq!(said_on(Some("V6DIESEL"), None, "P1A00-11"), ["Glow plug"]);
    // Its own screen has nothing on it, and none is for this engine.
    assert!(said_on(Some("V6SC"), None, "P1A00-11").is_empty());
    assert!(said_on(Some("GTDI"), None, "P1A00-11").is_empty());
    // The engine is not stated, and they are told different things.
    assert!(said_on(None, None, "P1A00-11").is_empty());
}

#[test]
fn an_engine_that_comes_in_two_capacities_has_the_causes_of_its_own() {
    let diesel = Some("V6DIESEL");
    assert_eq!(said_on(diesel, Some("3L"), "P1A00-12"), ["Large pump"]);
    assert_eq!(said_on(diesel, Some("2.7L"), "P1A00-12"), ["Small pump"]);
    assert!(said_on(diesel, None, "P1A00-12").is_empty());
}

#[test]
fn a_code_that_is_the_diesels_alone_says_nothing_on_a_petrol_engine() {
    assert_eq!(said_on(Some("V6DIESEL"), None, "P1A00-13"), ["Any pump"]);
    assert!(said_on(Some("V8SC"), None, "P1A00-13").is_empty());
    // One list and no other: true of the car whatever its engine turns out
    // to be, if it has the code at all.
    assert_eq!(said_on(None, None, "P1A00-13"), ["Any pump"]);
}
