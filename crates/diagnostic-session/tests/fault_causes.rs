//! What may be wrong where the car keeps a code (`ADR-0054`), chosen for the
//! car in front of us: its module, its model-year and the code's failure
//! type. A list of the neighbouring model-year would send a person to the
//! wrong part, so the right one is given or none is.

use app_contracts::{FaultCausesRequest, HeldFaultCode, ProcedureWording, VehicleContextInput};
use diagnostic_session::KnowledgeLibrary;
use knowledge::{RedistributionStatus, SourceId, SourceRecord, SourceType};
use sdd_ingest::{CauseShelf, CauseWords, ModelYearTimeline};

/// SDD's help on `P1A00`, made up for the test: every screen is one cause.
fn library() -> KnowledgeLibrary {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY06", "MY07", "MY08"] {
        timeline.observe("SYNTHA", marker).unwrap();
    }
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
    let [selections, choices, list, texts] = parts;
    let mut shelf = CauseShelf::new(timeline);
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
