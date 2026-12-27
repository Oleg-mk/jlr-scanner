//! SDD's rules of diagnosis into the library's own form (`ADR-0053`), on
//! files made up for the test: none of their words or numbers is SDD's.

use knowledge::{
    AdviceKind, ClaimKey, ComplaintList, DiagnosticAdvice, KnowledgeStore, KnowledgeValue,
    RedistributionStatus, SourceId, SourceRecord, SourceType, Wording, DIAGNOSTIC_ADVICE_CLAIM,
};
use sdd_ingest::{
    ComplaintListAdapter, DiagnosisWords, DiagnosisYear, DiagnosticAdviceAdapter,
    ModelYearTimeline, RuleShelf,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

fn source(id: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: "Made-up rules".into(),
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

const LINKS: &str = r#"xmlns:xlink="http://www.w3.org/1999/xlink""#;

fn complaint(id: &str) -> String {
    format!(
        r#"<T-SYMPTOM-MAP-TERM id="t"><Properties><symptom xlink:href="../../Common/Symptom%20List/SymptomList.xml#SymptomList/1/{id}"/></Properties></T-SYMPTOM-MAP-TERM>"#
    )
}

fn code(module: &str, code: &str, kind: &str) -> String {
    format!(
        r#"<T-SYMPTOM-MAP-TERM id="t"><Properties><symptom><VDATA-DTC id="{code}" failureCode="{kind}" moduleId="{module}"/></symptom></Properties></T-SYMPTOM-MAP-TERM>"#
    )
}

fn test(qualifier: &str, value: &str) -> String {
    format!(
        r#"<STRING-TEST-TACTIC id="{value}"><Properties><string1><VDATA-QUALIFIER id="{qualifier}"/></string1><string2><![CDATA[{value}]]></string2></Properties></STRING-TEST-TACTIC>"#
    )
}

fn condition(qualifier: &str, value: &str, not: bool) -> String {
    let not = if not { r#" not="true""# } else { "" };
    format!(
        r#"<T-SYMPTOM-MAP-TERM id="t"{not}><Properties><symptom>{}</symptom></Properties></T-SYMPTOM-MAP-TERM>"#,
        test(qualifier, value)
    )
}

fn number(comparator: &str, target: &str) -> String {
    format!(
        r#"<T-SYMPTOM-MAP-TERM id="t"><Properties><symptom><STRING-RANGE-TACTIC id="r"><Properties><string1><VDATA-QUALIFIER id="CM_THEFULLVIN"/></string1><Comparator><![CDATA[{comparator}]]></Comparator><target><![CDATA[{target}]]></target></Properties></STRING-RANGE-TACTIC></symptom></Properties></T-SYMPTOM-MAP-TERM>"#
    )
}

fn list(folder: &str, name: &str) -> String {
    format!(
        r#"<T-SYMPTOM-MAP-TERM id="t"><Properties><symptom xlink:href="../../../Common/Expressions/{folder}/EXPRESSION.xml#{name}"/></Properties></T-SYMPTOM-MAP-TERM>"#
    )
}

fn rule(kind: &str, number: &str, title: &str, weight: u8, terms: &[String]) -> String {
    format!(
        r#"<T-SYMPTOM-MAP-RULE id="r" weight="{weight}"><Properties><candidate><{kind}-CANDIDATE id="x"><Properties><procref proc-uid-ref="{number}" title="{title}"/></Properties></{kind}-CANDIDATE></candidate></Properties>{}</T-SYMPTOM-MAP-RULE>"#,
        terms.concat()
    )
}

fn map(rules: &[String]) -> String {
    format!(
        r#"<T-SYMPTOM-MAP-TACTIC {LINKS}>{}</T-SYMPTOM-MAP-TACTIC>"#,
        rules.concat()
    )
}

fn year(marker: (&str, &str), titles: &str) -> String {
    format!(
        r#"<isip langcode="en" model-name="X900" model-year="{}" quarter="{}"><section>{titles}</section><session-type type="diag"><gradex-symptom-map-procref proc-uid="/Common/One%20Map/Recommendations/A.xml"/></session-type><session-type type="pdi"><gradex-symptom-map-procref proc-uid="/Common/Another.xml"/></session-type></isip>"#,
        marker.0, marker.1
    )
}

fn timeline() -> ModelYearTimeline {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY06_5", "MY10", "MY13"] {
        timeline.observe("X900", marker).unwrap();
    }
    timeline
}

fn adapter(rules: &[String], lists: &str, years: Vec<DiagnosisYear>) -> DiagnosticAdviceAdapter {
    let mut shelf = RuleShelf::default();
    shelf
        .insert_map("Common/One Map/recommendations/A.xml", &map(rules))
        .unwrap();
    shelf
        .insert_lists(
            "X900_MY10_00",
            &format!("<COMPONENT {LINKS}>{lists}</COMPONENT>"),
        )
        .unwrap();
    let words = DiagnosisWords {
        titles: BTreeMap::from([(
            "pump sensor failure".to_string(),
            Wording {
                rus: "Датчик насоса, рус".into(),
                ukr: "Датчик насоса".into(),
                ..Wording::default()
            },
        )]),
        ..DiagnosisWords::default()
    };
    DiagnosticAdviceAdapter::new(
        source("test-x900-diagnosis"),
        years,
        timeline(),
        Arc::new(shelf),
        Arc::new(words),
    )
    .unwrap()
}

fn ten() -> DiagnosisYear {
    DiagnosisYear::read(&year(("MY10", "00"), "")).unwrap()
}

fn only(rules: &[String], lists: &str) -> Vec<DiagnosticAdvice> {
    let (advice, _) = adapter(rules, lists, vec![ten()]).advice().unwrap();
    advice.into_iter().map(|(advice, _)| advice).collect()
}

#[test]
fn a_rule_says_its_complaints_its_codes_and_its_conditions() {
    let advice = only(
        &[
            rule(
                "SPA-PINPOINT",
                "T1",
                "PUMP SENSOR FAILURE",
                85,
                &[
                    complaint("300"),
                    code("PCM", "P0235", "148"),
                    condition("CM_TYPE", "V6DIESEL", false),
                    condition("CM_QUAL_REGIONS", "VAL_NAS", true),
                    condition("CM_QUAL_NOT_RESTRICTED", "FALSE", false),
                    number("Greater Than Or Equal To", "SAJ??????A???????"),
                ],
            ),
            // The same for another complaint: one way, not two.
            rule(
                "SPA-PINPOINT",
                "T1",
                "PUMP SENSOR FAILURE",
                85,
                &[
                    complaint("224"),
                    code("PCM", "P0235", "148"),
                    condition("CM_TYPE", "V6DIESEL", false),
                    condition("CM_QUAL_REGIONS", "VAL_NAS", true),
                    number("Greater Than Or Equal To", "SAJ??????A???????"),
                ],
            ),
        ],
        "",
    );
    assert_eq!(advice.len(), 1);
    let advice = &advice[0];
    assert_eq!(
        (advice.kind, advice.number.as_str()),
        (AdviceKind::Check, "T1")
    );
    assert_eq!(
        advice.title,
        Wording {
            eng: "Pump sensor failure".into(),
            rus: "Датчик насоса, рус".into(),
            ukr: "Датчик насоса".into(),
        }
    );
    assert_eq!(advice.ways.len(), 1);
    let way = &advice.ways[0];
    assert_eq!(way.weight, 85);
    assert_eq!(way.complaints, [["224", "300"]]);
    assert_eq!(way.codes, [["PCM P0235-94"]]);
    assert_eq!(
        way.when,
        [
            "CM_ENGINE_TYPE=V6DIESEL",
            "CM_QUAL_REGIONS!=VAL_NAS",
            "CM_THEFULLVIN>=SAJ??????A???????",
        ]
    );
}

#[test]
fn a_shared_list_is_put_in_its_place() {
    let lists = format!(
        r##"<EXPRESSION id="ENGINES"><AND id="Row1">{}{}</AND><AND id="Row2"><SHORTCUT id="again" xlink:href="#ENGINES/Row1/V6DIESEL"/>{}</AND></EXPRESSION>
        <EXPRESSION id="LAMPS"><AND id="Row1"><SHORTCUT id="a" xlink:href="../../Symptom%20List/SymptomList.xml#SymptomList/1/300"/></AND><AND id="Row2"><VDATA-DTC id="U0100" failureCode="0" moduleId="BCM"/></AND></EXPRESSION>
        <EXPRESSION id="BOTH "><AND id="Row1"><SHORTCUT id="a" xlink:href="#LAMPS"/></AND></EXPRESSION>"##,
        test("CM_TYPE", "V6DIESEL"),
        test("CM_SUBTYPE", "2.7L"),
        test("CM_QUAL_ENGINE_SIZE", "VAL_SIZE_3_0_L"),
    );
    let advice = only(
        &[rule(
            "DOC-TSB",
            "B7",
            "TSB B7 - Lamps",
            80,
            &[
                list("X900_MY10_00", "ENGINES"),
                list("X900_MY10_00", "BOTH%20"),
            ],
        )],
        &lists,
    );
    assert_eq!(advice.len(), 1);
    assert_eq!(advice[0].title.eng, "Lamps");
    let engines = "CM_ENGINE_SUB_TYPE=2.7L&CM_ENGINE_TYPE=V6DIESEL|CM_ENGINE_SUB_TYPE=3L&CM_ENGINE_TYPE=V6DIESEL";
    // The list takes a complaint or a code: a way of each.
    let ways = &advice[0].ways;
    assert_eq!(ways.len(), 2);
    assert!(ways.iter().all(|way| way.when == [engines]));
    assert!(ways
        .iter()
        .any(|way| way.complaints == [["300"]] && way.codes.is_empty()));
    assert!(ways
        .iter()
        .any(|way| way.complaints.is_empty() && way.codes == [["BCM U0100-00"]]));
}

#[test]
fn what_is_no_rule_of_ours_is_left_out_and_counted() {
    let rules = [
        // For the maker's own restricted menus.
        rule(
            "PAGMCP-FUNC",
            "1",
            "One",
            90,
            &[
                complaint("300"),
                condition("CM_QUAL_NOT_RESTRICTED", "TRUE", false),
            ],
        ),
        // For a dealer.
        rule(
            "PAGMCP-FUNC",
            "2",
            "Two",
            90,
            &[
                complaint("300"),
                condition("REPAIRER_TYPE", "REPAIRER_ACCREDITED", false),
            ],
        ),
        // By a comparison SDD's own does not know.
        rule(
            "DOC-TSB",
            "3",
            "Three",
            80,
            &[
                complaint("300"),
                number("Less Than or Equal To", "SAJ??????A???????"),
            ],
        ),
        // Switched off.
        rule(
            "DOC-TSB",
            "4",
            "Four",
            80,
            &[complaint("300"), list("X900_MY10_00", "DisabledCandidate")],
        ),
        // On every car.
        rule(
            "DOC-HELP",
            "5",
            "Five",
            50,
            &[condition("CM_TYPE", "V6DIESEL", false)],
        ),
        // For an engine this model-year has not got.
        rule(
            "SPA-PINPOINT",
            "6",
            "Six",
            85,
            &[complaint("300"), condition("CM_TYPE", "V8NA", false)],
        ),
        rule("PAGMCP-TOOL", "clearDTCs", "Clear", 79, &[complaint("300")]),
        rule(
            "DOC-TSB",
            "8",
            "Eight",
            80,
            &[complaint("300"), list("X900_MY10_00", "LOST")],
        ),
        rule(
            "DOC-TSB",
            "9",
            "Nine",
            80,
            &[complaint("300"), list("X900_MY10_00", "EnabledCandidate")],
        ),
    ];
    let year = ten().with_engines(vec![BTreeMap::from([(
        "CM_ENGINE_TYPE".to_string(),
        "V6DIESEL".to_string(),
    )])]);
    let (advice, left_out) = adapter(&rules, "", vec![year]).advice().unwrap();
    let numbers: Vec<_> = advice
        .iter()
        .map(|(advice, _)| advice.number.as_str())
        .collect();
    assert_eq!(numbers, ["9"]);
    let counted: Vec<_> = left_out
        .rules
        .iter()
        .map(|(why, count)| (why.as_str(), *count))
        .collect();
    assert_eq!(
        counted,
        [
            ("a key of SDD's own window", 1),
            ("for no engine of the model-year", 1),
            ("holds in no session of ours", 4),
            ("not read: no such list: \"LOST\"", 1),
            (
                "stands on every car, whatever its complaint and its codes",
                1
            ),
        ]
    );
    // A name nobody has written is named, so that somebody can.
    assert_eq!(left_out.names.keys().collect::<Vec<_>>(), ["Nine"]);
}

#[test]
fn a_rule_that_shows_nothing_still_ties_a_code_to_a_complaint() {
    let advice = only(
        &[
            rule(
                "SPA-DUMMY",
                "GROUP",
                "Group",
                0,
                &[complaint("300"), code("PCM", "P0001", "0")],
            ),
            rule(
                "SPA-DUMMY",
                "GROUP",
                "Group",
                0,
                &[complaint("300"), code("BCM", "B1001", "17")],
            ),
            rule(
                "SPA-DUMMY",
                "GROUP",
                "Group",
                0,
                &[code("BCM", "B1001", "17")],
            ),
        ],
        "",
    );
    let told: Vec<_> = advice
        .iter()
        .map(|advice| {
            (
                advice.kind,
                advice.number.as_str(),
                &advice.ways[0].codes[0][0],
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            (AdviceKind::Codes, "BCM", &"BCM B1001-11".to_string()),
            (AdviceKind::Codes, "PCM", &"PCM P0001-00".to_string()),
        ]
    );
    assert_eq!(advice[0].title, Wording::default());
}

#[test]
fn model_years_that_say_the_same_are_one_record() {
    let rules = [
        rule(
            "SPA-PINPOINT",
            "T1",
            "Pump sensor failure",
            85,
            &[complaint("300")],
        ),
        rule("SPA-PINPOINT", "T2", "Valve", 85, &[complaint("300")]),
    ];
    let titles = r#"<spa-pinpoint-procref proc-uid="T2" title="Valve of 2006"/>"#;
    let years = vec![
        DiagnosisYear::read(&year(("MY06", "50"), titles)).unwrap(),
        ten(),
        DiagnosisYear::read(&year(("MY13", "00"), "")).unwrap(),
    ];
    let adapter = adapter(&rules, "", years);
    let (batch, _) = adapter.batch().unwrap();
    let mut store = KnowledgeStore::new();
    store.ingest_batch("test", "1", batch.clone()).unwrap();
    let told: BTreeSet<(String, String, String)> = batch
        .records
        .iter()
        .map(|record| {
            assert_eq!(
                record.key,
                ClaimKey::Custom {
                    name: DIAGNOSTIC_ADVICE_CLAIM.into()
                }
            );
            let KnowledgeValue::Text { value } = &record.value else {
                panic!("an advice is kept as text");
            };
            let advice: DiagnosticAdvice = serde_json::from_str(value).unwrap();
            (
                advice.title.eng,
                serde_json::to_string(&record.applicability.other).unwrap(),
                serde_json::to_string(&record.applicability.model_year).unwrap(),
            )
        })
        .collect();
    let of = |markers: &str| {
        format!(r#"{{"sdd_year_breakpoint":{{"state":"one_of","values":[{markers}]}}}}"#)
    };
    let years = |from: &str, to: &str| {
        format!(r#"{{"state":"range","model_year_from":{from},"model_year_to":{to}}}"#)
    };
    assert_eq!(
        told,
        BTreeSet::from([
            (
                "Pump sensor failure".to_string(),
                of(r#""MY06_5","MY10","MY13""#),
                years("2006", "null")
            ),
            (
                "Valve".to_string(),
                of(r#""MY10","MY13""#),
                years("2010", "null")
            ),
            (
                "Valve of 2006".to_string(),
                of(r#""MY06_5""#),
                years("2006", "2009")
            ),
        ])
    );
}

#[test]
fn the_list_of_complaints_keeps_its_order_and_says_each_in_one_phrase() {
    let item = |id: &str, attributes: &str, name: &str, inner: &str| {
        format!(
            r#"<TAXONOMY-ITEM id="{id}" {attributes}><Properties><name><![CDATA[{name}]]></name></Properties>{inner}</TAXONOMY-ITEM>"#
        )
    };
    let clutch = |shudders: &str| {
        format!(
            r#"<TAXONOMY-ITEM id="7" selectable="true"><Properties><enable>{}</enable><name><![CDATA[Clutch]]></name></Properties>{}</TAXONOMY-ITEM>"#,
            test("CM_QUAL_TRANS_TYPE", "VAL_MANUAL"),
            // A number the list has given out already.
            item("5", r#"selectable="true""#, shudders, "")
        )
    };
    let tree = |[gauge, lamp, on, other, shudders]: [&str; 5]| {
        let open = r#"selectable="true""#;
        let below = [
            item("5", open, on, ""),
            item(
                "6",
                r#"selectable="true" selectionMode="selectParent""#,
                other,
                "",
            ),
        ]
        .concat();
        let gauge = item("3", open, gauge, &item("4", open, lamp, &below));
        let closed = r#"selectable="false""#;
        let system = item(
            "2",
            closed,
            "Instruments",
            &[gauge, clutch(shudders)].concat(),
        );
        format!(
            "<COMPONENT><TAXONOMY-SET>{}</TAXONOMY-SET></COMPONENT>",
            item("1", closed, "Electrical", &system)
        )
    };
    let english = tree(["Gauges", "Engine  lamp ", "On", "Not listed", "On"]);
    let russian = tree([
        "Приборы",
        "Лампа двигателя",
        "Горит",
        "Нет в списке",
        "Включено",
    ]);
    let words = DiagnosisWords {
        groups: BTreeMap::from([(
            "3".to_string(),
            Wording {
                eng: "Lamps".into(),
                rus: "Лампы".into(),
                ukr: "Лампи".into(),
            },
        )]),
        phrases: BTreeMap::from([
            ("4".to_string(), "Лампа двигуна: щось не так".to_string()),
            ("5".to_string(), "Горить лампа двигуна".to_string()),
            ("7/5".to_string(), "Зчеплення ввімкнене".to_string()),
        ]),
        ..DiagnosisWords::default()
    };
    let adapter = ComplaintListAdapter::new(source("test-complaints"), Arc::new(words)).unwrap();
    let batch = adapter.batch(&english, &russian).unwrap();
    let KnowledgeValue::Text { value } = &batch.records[0].value else {
        panic!("the list is kept as text");
    };
    let list: ComplaintList = serde_json::from_str(value).unwrap();
    let ids: Vec<_> = list
        .items
        .iter()
        .map(|item| (item.id.as_str(), item.up.as_deref()))
        .collect();
    assert_eq!(
        ids,
        [
            ("1", None),
            ("2", Some("1")),
            ("3", Some("2")),
            ("4", Some("3")),
            ("5", Some("4")),
            ("6", Some("4")),
            ("7", Some("2")),
            ("7/5", Some("7")),
        ]
    );
    assert!(list.items[1].heading && !list.items[2].heading);
    assert_eq!(list.items[2].group.as_ref().unwrap().ukr, "Лампи");
    let said = |at: usize| {
        let phrase = &list.items[at].phrase;
        [phrase.eng.as_str(), &phrase.rus, &phrase.ukr]
    };
    // Alone where no other line has the name, with those above it where its
    // own says too little.
    assert_eq!(
        said(3),
        [
            "Engine lamp",
            "Лампа двигателя",
            "Лампа двигуна: щось не так"
        ]
    );
    assert_eq!(
        said(4),
        [
            "Engine lamp: On",
            "Лампа двигателя: Горит",
            "Горить лампа двигуна"
        ]
    );
    assert_eq!(
        said(7),
        ["Clutch: On", "Clutch: Включено", "Зчеплення ввімкнене"]
    );
    assert_eq!(
        said(5),
        ["", "", ""],
        "nobody has written it: it is not offered"
    );
    assert!(list.items[5].rest);
    assert_eq!(
        list.items[6].when.as_deref(),
        Some("CM_QUAL_TRANS_TYPE=VAL_MANUAL")
    );
    let mut store = KnowledgeStore::new();
    store.ingest_batch("test", "1", batch).unwrap();
}

#[test]
fn two_complaints_of_one_number_are_told_apart_by_the_line_above() {
    let list = r#"<COMPONENT><TAXONOMY-SET><TAXONOMY-ITEM id="1"><TAXONOMY-ITEM id="2"><TAXONOMY-ITEM id="5"/></TAXONOMY-ITEM><TAXONOMY-ITEM id="3"><TAXONOMY-ITEM id="5"/></TAXONOMY-ITEM></TAXONOMY-ITEM></TAXONOMY-SET></COMPONENT>"#;
    let mut shelf = RuleShelf::default();
    shelf.insert_complaints(list).unwrap();
    shelf
        .insert_map(
            "Common/One Map/recommendations/A.xml",
            &map(&[
                rule("DOC-TSB", "1", "One", 80, &[complaint("2/5")]),
                rule("DOC-TSB", "2", "Two", 80, &[complaint("3/5")]),
            ]),
        )
        .unwrap();
    let adapter = DiagnosticAdviceAdapter::new(
        source("test-x900-diagnosis"),
        vec![ten()],
        timeline(),
        Arc::new(shelf),
        Arc::new(DiagnosisWords::default()),
    )
    .unwrap();
    let (advice, _) = adapter.advice().unwrap();
    let named: Vec<_> = advice
        .iter()
        .map(|(advice, _)| {
            (
                advice.number.as_str(),
                advice.ways[0].complaints[0][0].as_str(),
            )
        })
        .collect();
    assert_eq!(named, [("1", "5"), ("2", "3/5")]);
}
