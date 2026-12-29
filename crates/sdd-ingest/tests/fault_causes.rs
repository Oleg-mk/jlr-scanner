//! The possible causes of SDD's help on codes into the library's own form
//! (`ADR-0054`), on documents made up for the test: none of their words or
//! numbers is SDD's.

use knowledge::{
    CausesOfType, ClaimKey, DimensionConstraint, FaultCauses, KnowledgeRecord, KnowledgeStore,
    KnowledgeValue, RedistributionStatus, SourceId, SourceRecord, SourceType, Wording,
    FAULT_CAUSES_CLAIM,
};
use sdd_ingest::{
    CarList, CauseShelf, CauseWords, ModelYearTimeline, MODEL_YEAR_DESIGNATION_DIMENSION,
};

fn source() -> SourceRecord {
    SourceRecord {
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
    }
}

/// A document of one code. Each selection is a failure type, its cars as
/// `MODULE MODEL YEAR`, and the names of the texts of its screen.
fn document(code: &str, chosen: &[(&str, &[&str], &[&str])], texts: &[(&str, &str)]) -> String {
    let mut selections = String::new();
    let mut choices = String::new();
    let mut screens = String::new();
    for (at, (kind, cars, items)) in chosen.iter().enumerate() {
        let kind = match kind.is_empty() {
            true => String::new(),
            false => format!(r#" faultType="{kind}""#),
        };
        let mut qualifiers = String::new();
        let mut pairs = String::new();
        for car in *cars {
            let words: Vec<&str> = car.split(' ').collect();
            qualifiers += &format!(
                r#"<dtcQualifier module="{}" moduleDataName="ANY" dtcType="BASE" model="{}" year="{}"/>"#,
                words[0], words[1], words[2]
            );
            pairs += &format!(
                r#"<helpScreenQualifier model="{}" year="{}"/>"#,
                words[1], words[2]
            );
        }
        selections += &format!(
            r#"<dtcDescriptionSelection dtcDescriptionId="1"{kind} helpScreenDataNameId="{at}">{qualifiers}</dtcDescriptionSelection>"#
        );
        choices += &format!(
            r#"<helpScreenDataName id="{at}" name="N{at}"><helpScreenSelection helpScreenId="{at}">{pairs}</helpScreenSelection></helpScreenDataName>"#
        );
        let items: String = items
            .iter()
            .map(|name| format!(r#"<helpScreenItem mnemonicName="{name}"/>"#))
            .collect();
        screens += &format!(r#"<helpScreen id="{at}" name="S{at}">{items}</helpScreen>"#);
    }
    let texts: String = texts
        .iter()
        .map(|(name, text)| format!(r#"<mnemonic name="{name}"><![CDATA[{text}]]></mnemonic>"#))
        .collect();
    format!(
        "<dtcHelp><dtcCode>{code}</dtcCode><dtcDescriptionQualification>{selections}</dtcDescriptionQualification><helpScreenQualification>{choices}</helpScreenQualification><helpScreenList>{screens}</helpScreenList><helpScreenMnemonicList>{texts}</helpScreenMnemonicList></dtcHelp>"
    )
}

fn words(rows: &[(&str, Option<&str>)]) -> CauseWords {
    CauseWords {
        rows: rows
            .iter()
            .map(|(row, said)| (row.to_string(), said.map(str::to_string)))
            .collect(),
    }
}

fn told(record: &KnowledgeRecord) -> FaultCauses {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("the causes are written as text");
    };
    serde_json::from_str(value).unwrap()
}

/// The English of all the causes that one document gives its one car.
fn causes_of(screen: &[&str], texts: &[(&str, &str)]) -> Vec<String> {
    let mut shelf = CauseShelf::new(ModelYearTimeline::default(), CarList::default());
    let text = document("P1A00", &[("17", &["AAA X000 MY01"], screen)], texts);
    shelf.insert(&text, None).unwrap();
    let (batch, _) = shelf.batch(&source(), &CauseWords::default()).unwrap();
    batch
        .records
        .first()
        .map(|record| told(record).said.into_iter().map(|one| one.eng).collect())
        .unwrap_or_default()
}

const HEADING: (&str, &str) = ("J_I_FIRST", "Possible causes:");

#[test]
fn what_stands_under_the_heading_is_a_cause_where_its_name_says_nothing_else() {
    let texts = [
        HEADING,
        ("A_CAUSE_1", "The lamp is broken."),
        ("PLAIN_2", "The wire is cut"),
        ("A_NOTE_1", "The lamp is behind the door"),
        ("A_TITLE_1", "When it is looked at"),
        ("PLAIN_3", "The key is turned"),
        ("J_I_THEN", "Actions required:"),
        ("PLAIN_4", "Change the lamp"),
        ("A_CAUSE_9", "Nothing under the actions is a cause"),
    ];
    let screen: Vec<&str> = texts.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        causes_of(&screen, &texts),
        ["The lamp is broken", "The wire is cut"]
    );
    // Without a heading a text says of itself that it is one.
    assert_eq!(
        causes_of(&["PLAIN_2", "A_CAUSE_1"], &texts),
        ["The lamp is broken"]
    );
}

#[test]
fn an_older_text_holds_the_heading_and_every_cause_in_rows_of_its_own() {
    let text = "Possible causes of this Diagnostic Trouble Code: the lamp is broken\n1) Wire   cut\n2) Wire - wet\nActions required\nChange the lamp";
    assert_eq!(
        causes_of(&["OLD_1"], &[("OLD_1", text)]),
        ["The lamp is broken", "Wire cut", "Wire – wet"]
    );
}

#[test]
fn a_module_of_a_model_year_says_each_cause_once_for_all_its_codes() {
    let texts = [
        HEADING,
        ("A_CAUSE_1", "Lamp broken\nWire cut"),
        ("A_CAUSE_2", "Wire cut"),
        ("A_CAUSE_3", "Nothing to say"),
        ("A_CAUSE_4", "Cut of the wire"),
    ];
    let russian = [
        ("A_CAUSE_1", "Лампа разбита\nОбрыв провода"),
        ("A_CAUSE_2", "Обрыв\nпровода"),
    ];
    let both = ["AAA X000 MY01", "AAA X000 MY02"];
    let chosen: [(&str, &[&str], &[&str]); 5] = [
        ("17", &both, &["J_I_FIRST", "A_CAUSE_1"]),
        ("19", &both[..1], &["J_I_FIRST", "A_CAUSE_1", "A_CAUSE_4"]),
        ("148", &both[..1], &["A_CAUSE_2", "A_CAUSE_3"]),
        ("20", &both[..1], &["A_CAUSE_3"]),
        ("", &["BBB X000 MY01"], &["A_CAUSE_2"]),
    ];
    let mut shelf = CauseShelf::new(ModelYearTimeline::default(), CarList::default());
    shelf
        .insert(
            &document("P1A00", &chosen, &texts),
            Some(&document("P1A00", &chosen, &russian)),
        )
        .unwrap();
    // Of two screens that answer the same question the first is taken.
    let again: [(&str, &[&str], &[&str]); 2] = [
        ("1", &both[..1], &["A_CAUSE_2"]),
        ("1", &both[..1], &["A_CAUSE_1"]),
    ];
    shelf
        .insert(&document("P1A01", &again, &texts), None)
        .unwrap();
    let written = words(&[
        ("Lamp broken", Some("Лампа розбита")),
        ("Wire cut", Some("Обрив дроту")),
        ("Cut of the wire", Some("Обрив дроту")),
        ("Nothing to say", None),
    ]);
    let (batch, unwritten) = shelf.batch(&source(), &written).unwrap();
    assert!(unwritten.is_empty());

    let of = |module: &str, year: &str| -> FaultCauses {
        let record = batch
            .records
            .iter()
            .find(|record| {
                record.entity.id == module
                    && record.applicability.other[MODEL_YEAR_DESIGNATION_DIMENSION]
                        == DimensionConstraint::one_of([year.to_string()]).unwrap()
            })
            .unwrap();
        assert_eq!(
            record.key,
            ClaimKey::Custom {
                name: FAULT_CAUSES_CLAIM.into()
            }
        );
        assert_eq!(
            record.applicability.vehicle_program,
            DimensionConstraint::one_of(["X000".to_string()]).unwrap()
        );
        // Nothing of how the code is read stands in its way to a car.
        assert_eq!(record.applicability.other.len(), 1);
        told(record)
    };
    let lamp = Wording {
        eng: "Lamp broken".into(),
        rus: "Лампа разбита".into(),
        ukr: "Лампа розбита".into(),
    };
    let wire = Wording {
        eng: "Wire cut".into(),
        rus: "Обрыв провода".into(),
        ukr: "Обрив дроту".into(),
    };
    let list = |types: &[u8], causes: &[u32]| CausesOfType {
        types: types.to_vec(),
        causes: causes.to_vec(),
    };
    let first = of("AAA", "MY01");
    assert_eq!(first.said[..2], [lamp.clone(), wire.clone()]);
    // The same said in other words is not said again, and a code nothing is
    // left of is not there; the rows of a text that has another number of
    // them in Russian have none.
    assert_eq!(first.codes["P1A00"].len(), 2);
    assert_eq!(first.codes["P1A00"][0], list(&[17, 19], &[0, 1]));
    assert_eq!(first.codes["P1A00"][1].types, [148]);
    let spoken = |kind: u8, code: &str| -> Vec<String> {
        first
            .of(code, Some(kind))
            .iter()
            .map(|one| one.ukr.clone())
            .collect()
    };
    assert_eq!(spoken(148, "P1A00"), ["Обрив дроту"]);
    assert_eq!(first.of("P1A00", Some(148))[0].rus, "");
    assert_eq!(spoken(1, "P1A01"), ["Обрив дроту"]);
    assert!(spoken(20, "P1A00").is_empty());
    assert_eq!(of("AAA", "MY02").said, [lamp, wire]);
    // One the screens tie to no failure type is of the code itself.
    assert_eq!(of("BBB", "MY01").codes["P1A00"], [list(&[], &[0])]);

    let mut store = KnowledgeStore::new();
    store.ingest_batch("test", "1", batch).unwrap();
}

#[test]
fn a_row_nobody_has_written_is_told_and_kept_in_sdds_own_words() {
    let texts = [("A_CAUSE_1", "Lamp broken")];
    let mut shelf = CauseShelf::new(ModelYearTimeline::default(), CarList::default());
    let chosen: [(&str, &[&str], &[&str]); 1] = [("17", &["AAA X000 MY01"], &["A_CAUSE_1"])];
    let russian = document("P1A00", &chosen, &[("A_CAUSE_1", "Лампа разбита")]);
    shelf
        .insert(&document("P1A00", &chosen, &texts), Some(&russian))
        .unwrap();
    let (batch, unwritten) = shelf.batch(&source(), &CauseWords::default()).unwrap();
    assert_eq!(unwritten["Lamp broken"], "Лампа разбита");
    assert_eq!(told(&batch.records[0]).said[0].ukr, "");
}

#[test]
fn a_row_that_ends_as_a_heading_does_is_said_without_its_colon() {
    let texts = [("A_CAUSE_1", "Ignition switch failed:")];
    let mut shelf = CauseShelf::new(ModelYearTimeline::default(), CarList::default());
    let chosen: [(&str, &[&str], &[&str]); 1] = [("17", &["AAA X000 MY01"], &["A_CAUSE_1"])];
    let russian = document("P1A00", &chosen, &[("A_CAUSE_1", "Замок неисправен;")]);
    shelf
        .insert(&document("P1A00", &chosen, &texts), Some(&russian))
        .unwrap();
    let (batch, _) = shelf.batch(&source(), &CauseWords::default()).unwrap();
    let said = &told(&batch.records[0]).said[0];
    assert_eq!(said.eng, "Ignition switch failed");
    assert_eq!(said.rus, "Замок неисправен");
}

/// SDD writes the causes of a misfire once, under the code of a misfire
/// anywhere, and sends the reader there from the code of each cylinder.
#[test]
fn a_code_that_sends_to_another_ones_causes_has_them() {
    let mut shelf = CauseShelf::new(ModelYearTimeline::default(), CarList::default());
    let mut insert = |code: &str, cars: &[&str], texts: &[(&str, &str)]| {
        let screen: Vec<&str> = texts.iter().map(|(name, _)| *name).collect();
        let text = document(code, &[("00", cars, &screen)], texts);
        shelf.insert(&text, None).unwrap();
    };
    let near = ["AAA X000 MY01"];
    insert(
        "P1A00",
        &near,
        &[("A_CAUSE_1", "Lamp broken"), ("A_CAUSE_2", "Wire cut")],
    );
    let there = ("A_CAUSE_1", "Refer to P1A0000 possible sources");
    insert("P1A01", &near, &[there]);
    insert(
        "P1A02",
        &near,
        &[
            ("A_CAUSE_0", "Wire cut"),
            ("A_CAUSE_1", "Refer to P1A00-00 possible sources"),
        ],
    );
    // Another module, which says nothing of that code.
    insert("P1A01", &["BBB X000 MY01"], &[there]);
    // Two that send to each other come to no cause.
    insert(
        "P1A03",
        &near,
        &[("A_CAUSE_1", "Refer to P1A0400 possible sources")],
    );
    insert(
        "P1A04",
        &near,
        &[("A_CAUSE_1", "Refer to P1A0300 possible sources")],
    );
    let (batch, _) = shelf.batch(&source(), &CauseWords::default()).unwrap();
    let causes = |record: usize, code: &str| -> Vec<String> {
        let said = told(&batch.records[record]);
        let lists = &said.codes[code];
        assert_eq!(lists.len(), 1, "{code}");
        let named = |at: &u32| said.said[*at as usize].eng.clone();
        lists[0].causes.iter().map(named).collect()
    };
    assert_eq!(causes(0, "P1A01"), ["Lamp broken", "Wire cut"]);
    assert_eq!(causes(0, "P1A02"), ["Wire cut", "Lamp broken"]);
    assert_eq!(causes(1, "P1A01"), ["Refer to P1A0000 possible sources"]);
    assert_eq!(causes(0, "P1A03"), ["Refer to P1A0400 possible sources"]);
}
