//! The answers on a made-up list and made-up rules, one thing at a time.

use super::*;
use app_contracts::{
    DecodedAttribute, ProcedureStepBy, ProcedureStepKind, ServiceProcedureList,
    ServiceProcedureSummary,
};
use knowledge::{
    Applicability, DimensionConstraint, EvidenceClass, EvidenceId, EvidenceRecord, IngestionBatch,
    JsonManifestAdapter, RedistributionStatus, SourceId, SourceLocator, SourceRecord, SourceType,
    ValidationState,
};
use serde_json::{json, Value};

/// A made-up list of complaints: the engine with its general line, one
/// line under another, "not in the list", and lamps with no general one;
/// further down another part of the engine, under the same name.
fn list() -> Value {
    let named = |id: &str, up: &str, text: &str| json!({"id": id, "up": up, "phrase": {"eng": text, "rus": text, "ukr": text}});
    let mut engine = named("10", "1", "Engine");
    engine["group"] = json!({"eng": "Engine", "rus": "Двигатель", "ukr": "Двигун"});
    let mut clutch = named("22", "20", "Clutch lamp");
    clutch["when"] = json!("CM_QUAL_TRANS_TYPE=VAL_MANUAL");
    json!({"items": [
        {"id": "1", "heading": true},
        engine,
        named("11", "10", "No power"),
        named("111", "11", "No power when cold"),
        named("12", "10", "Noise"),
        {"id": "19", "up": "10", "rest": true},
        {"id": "20", "up": "1", "heading": true,
         "group": {"eng": "Lamps", "rus": "Лампы", "ukr": "Лампи"}},
        named("21", "20", "Warning lamp"),
        clutch,
        named("23", "20", "Lamp nobody has a word on"),
        {"id": "30", "up": "1", "heading": true,
         "group": {"eng": "Engine", "rus": "Двигатель", "ukr": "Двигун"}},
        named("31", "30", "It knocks"),
    ]})
}

/// An advice under one rule.
fn advice(kind: &str, number: &str, title: &str, way: Value) -> Value {
    json!({"kind": kind, "number": number,
           "title": {"eng": title, "rus": title, "ukr": title}, "ways": [way]})
}

fn rules() -> Vec<Value> {
    vec![
        advice(
            "CHECK",
            "T1",
            "Boost sensor",
            json!({"w": 85, "s": [["11"]], "d": [["PCM P0235-94"]]}),
        ),
        // The same part under another number, and by the complaint alone.
        advice(
            "CHECK",
            "T2",
            "boost sensor",
            json!({"w": 90, "s": [["12"]]}),
        ),
        advice(
            "BULLETIN",
            "B1",
            "Of other markets",
            json!({"w": 80, "s": [["10"]], "q": ["CM_QUAL_REGIONS!=VAL_NAS"]}),
        ),
        advice(
            "BULLETIN",
            "NA_B1NAS1",
            "Of the American market",
            json!({"w": 80, "s": [["10"]], "q": ["CM_QUAL_REGIONS=VAL_NAS"]}),
        ),
        advice(
            "CODES",
            "BCM",
            "",
            json!({"w": 0, "s": [["21"]], "d": [["BCM B1D13"]]}),
        ),
        advice("CHECK", "T3", "Fuses", json!({"w": 40, "s": [["19"]]})),
        advice("CHECK", "T7", "Bearings", json!({"w": 40, "s": [["31"]]})),
        advice(
            "CHECK",
            "T4",
            "Diesel pump",
            json!({"w": 78, "s": [["11"]], "q": ["CM_ENGINE_TYPE=V6DIESEL&CM_ENGINE_SUB_TYPE=3L"]}),
        ),
        advice(
            "CHECK",
            "T5",
            "Early loom",
            json!({"w": 60, "s": [["11"]], "q": ["CM_THEFULLVIN<=SAJ??????9?700000"]}),
        ),
        advice(
            "SERVICE",
            "73590",
            "Forget what was learnt",
            json!({"w": 60, "s": [["11"]]}),
        ),
        advice(
            "TOOL",
            "ODST_PCM_0202",
            "Self test",
            json!({"w": 60, "s": [["11"]]}),
        ),
        // A self test this car's modules do not have.
        advice(
            "TOOL",
            "ODST_EPB_0202",
            "Park brake",
            json!({"w": 60, "s": [["11"]]}),
        ),
        // A program for another engine: nothing of it while none is stated.
        advice(
            "FUNCTION",
            "73521",
            "A program for the diesel",
            json!({"w": 60, "s": [["11"]], "q": ["CM_ENGINE_TYPE=V6DIESEL"]}),
        ),
        advice(
            "FUNCTION",
            "73520",
            "A program of the maker's",
            json!({"w": 60, "s": [["11"]]}),
        ),
        // Two of SDD's checks this product makes: the car has the first.
        advice(
            "SERVICE",
            "74280",
            "Which cylinder",
            json!({"w": 60, "s": [["11"]]}),
        ),
        advice(
            "FUNCTION",
            "74310",
            "Stops and starts",
            json!({"w": 60, "s": [["11"]]}),
        ),
        advice(
            "PROGRAMMING",
            "50100",
            "Programming",
            json!({"w": 75, "s": [["11"]]}),
        ),
        // SDD's word on a code, whatever the complaint.
        advice(
            "MESSAGE",
            "SSM1",
            "On the code",
            json!({"w": 75, "d": [["PCM P0235-94"]]}),
        ),
        advice(
            "CHECK",
            "T6",
            "Seldom failing sensor",
            json!({"w": 80, "s": [["23"]], "q": ["CODE:PCM P0235-94=INTERMITTENT"]}),
        ),
    ]
}

fn store() -> KnowledgeStore {
    let id = EvidenceId::new("made-up.ev").unwrap();
    let source = SourceRecord {
        id: SourceId::new("made-up").unwrap(),
        title: "Made up".into(),
        source_type: SourceType::Synthetic,
        origin: "diagnostic-session test".into(),
        source_locator: "written for this test".into(),
        content_fingerprint: None,
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "written for this test".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    };
    let record = |place: usize, kind: EntityKind, of: &str, claim: &str, value: &Value| {
        let mut applicability = Applicability::default();
        if kind == EntityKind::VehicleProgram {
            applicability.vehicle_program = DimensionConstraint::one_of([of.to_string()]).unwrap();
        }
        KnowledgeRecord {
            id: format!("made-up.{place}"),
            entity: KnowledgeEntity {
                kind,
                id: of.into(),
            },
            key: ClaimKey::Custom { name: claim.into() },
            value: KnowledgeValue::Text {
                value: value.to_string(),
            },
            applicability,
            evidence_ids: vec![id.clone()],
            validation_state: ValidationState::Unverified,
        }
    };
    let complaints = EntityKind::DiagnosticCapability;
    let mut records = vec![record(
        0,
        complaints,
        COMPLAINT_LIST_ID,
        COMPLAINT_LIST_CLAIM,
        &list(),
    )];
    for (place, one) in rules().iter().enumerate() {
        let programme = EntityKind::VehicleProgram;
        records.push(record(
            place + 1,
            programme,
            "SYNTHA",
            DIAGNOSTIC_ADVICE_CLAIM,
            one,
        ));
    }
    let batch = IngestionBatch {
        schema_version: knowledge::KNOWLEDGE_SCHEMA_VERSION,
        source: source.clone(),
        evidence: vec![EvidenceRecord {
            id: id.clone(),
            source_id: source.id,
            evidence_class: Some(EvidenceClass::SyntheticTest),
            locator: SourceLocator {
                description: "made up".into(),
                document_page: None,
                document_section: None,
                record_key: None,
                capture_timestamp_us: None,
            },
            excerpt: None,
            notes: None,
        }],
        records,
    };
    let mut store = KnowledgeStore::new();
    store
        .ingest(
            &JsonManifestAdapter,
            &serde_json::to_string(&batch).unwrap(),
        )
        .unwrap();
    store
}

fn car(engine: Option<&str>) -> VehicleContext {
    VehicleContext {
        vehicle_program: Some("SYNTHA".into()),
        powertrain: engine.map(str::to_string),
        ..VehicleContext::default()
    }
}

fn number(vin: &str, says: &[(&str, &str)]) -> VinDecodeSnapshot {
    VinDecodeSnapshot {
        vin: vin.into(),
        valid: true,
        message: String::new(),
        decode_model: None,
        candidates: Vec::new(),
        program: None,
        model_year: None,
        attributes: says
            .iter()
            .map(|(name, value)| DecodedAttribute {
                name: (*name).into(),
                value: (*value).into(),
            })
            .collect(),
        table_version: None,
        suggested_powertrain: Some("V6DIESEL".into()),
        suggested_variant: None,
    }
}

fn codes() -> Vec<HeldFaultCode> {
    [
        ("PCM", "P0235-94", 0x2F),
        ("BCM", "B1D13-11", 0x08),
        ("HCM", "B1041-00", 0x08),
    ]
    .map(|(module, code, status)| HeldFaultCode {
        ecu_family: module.into(),
        code: code.into(),
        status: Some(status),
    })
    .to_vec()
}

fn known(engine: Option<&str>) -> CarQualifiers {
    let mut known = CarQualifiers::default();
    if let Some(engine) = engine {
        known.hold("CM_ENGINE_TYPE", engine);
    }
    known
}

/// What is asked, answered in short: the kind, the turn, the name or the
/// number, and the codes it is here because of.
fn asked(
    engine: Option<&str>,
    number: Option<&VinDecodeSnapshot>,
    chosen: &[&str],
) -> (CauseList, Vec<String>) {
    asked_of(engine, number, chosen, &[])
}

/// The same where a page of ours answers the complaints of `ours`.
fn asked_of(
    engine: Option<&str>,
    number: Option<&VinDecodeSnapshot>,
    chosen: &[&str],
    ours: &[&str],
) -> (CauseList, Vec<String>) {
    let (store, context) = (store(), car(engine));
    let ours = ours.iter().map(|line| line.to_string()).collect();
    let case = Case::new(&store, &context, known(engine), number, &codes())
        .answered(ours, CheckPage::AlarmMemory);
    let words = |text: &str| ProcedureWording {
        eng: text.into(),
        rus: text.into(),
        ukr: text.into(),
    };
    let procedures = Gathered {
        list: ServiceProcedureList {
            procedures: vec![ServiceProcedureSummary {
                id: "ours".into(),
                title: words("Our words for it"),
                group: words("Engine"),
                ecu_families: vec![],
                length: 1,
                why: vec![],
                steps: vec![ProcedureStepSummary {
                    by: ProcedureStepBy::Block,
                    kind: ProcedureStepKind::Routine,
                    ecu_family: None,
                    seconds: None,
                    volts: None,
                    protected: true,
                    routine: None,
                    text: vec![],
                    options: vec![],
                }],
                fails: vec![],
                many_fails: false,
            }],
            ..ServiceProcedureList::default()
        },
        items: BTreeMap::from([("73590".to_string(), 0)]),
        waiting_items: BTreeSet::new(),
    };
    let chosen: Vec<String> = chosen.iter().map(|line| line.to_string()).collect();
    let own = Own {
        procedures: &procedures,
        self_test: &|module, routine| {
            (module == "PCM" && routine == "0202").then(|| CauseSelfTest {
                ecu_family: "PCM".into(),
                test_id: "202".into(),
            })
        },
        has: &|page| page == CheckPage::Misfire,
    };
    let list = causes(&case, &chosen, &own);
    let short = list
        .advice
        .iter()
        .map(|one| {
            let name = one.title.as_ref().map(|title| title.ukr.as_str());
            let name = one.number.as_deref().or(name).unwrap_or("-");
            format!("{:?} {:?} {name} {:?}", one.turn, one.kind, one.codes)
        })
        .collect();
    (list, short)
}

#[test]
fn the_complaints_offered_are_those_the_cars_rules_answer() {
    /// A complaint by its number, the codes that concern it, whether they speak of it alone.
    type Said<'a> = (&'a str, &'a [u32], bool);
    let (store, context) = (store(), car(Some("V8NA")));
    let case = Case::new(&store, &context, known(Some("V8NA")), None, &codes());
    let choice = complaints(&case);
    let said: Vec<(&str, Vec<Said<'_>>)> = choice
        .groups
        .iter()
        .map(|group| {
            let lines = group.complaints.iter();
            let lines = lines.map(|one| (one.id.as_str(), one.codes.as_slice(), one.by_code));
            (group.title.ukr.as_str(), lines.collect())
        })
        .collect();
    assert_eq!(
        said,
        vec![
            (
                "Двигун",
                // The general line has the codes of all under it, and the
                // code itself speaks of the line it names. One system is one
                // group, in however many parts SDD's list has it.
                vec![
                    ("10", &[0][..], false),
                    ("11", &[0][..], true),
                    ("12", &[][..], false),
                    ("31", &[][..], false)
                ]
            ),
            // The state of a code is a word on the code too; the lamp of
            // a clutch waits for nothing: nobody has said it has none.
            ("Лампи", vec![("21", &[1][..], true)]),
        ]
    );
}

#[test]
fn what_to_look_at_comes_by_its_weight_with_the_codes_it_is_here_for() {
    let (list, short) = asked(Some("V8NA"), None, &["11"]);
    assert_eq!(
        short,
        vec![
            "First Check Boost sensor [0]",
            "First Bulletin B1 []",
            "First Bulletin B1NAS1 []",
            "Next Bulletin SSM1 [0]",
            "Next Check Which cylinder []",
            "Next Check Early loom []",
            "Next SelfTest - []",
            "Next Service Our words for it []",
        ]
    );
    assert_eq!(list.codes, [0]);
    // The procedure, the self test and the check of SDD's that this car has
    // are pages of this product's own; the rest SDD does itself, and it is
    // said so.
    assert_eq!(list.advice[4].page, Some(CheckPage::Misfire));
    let service = &list.advice[7];
    assert_eq!(
        (service.procedure.as_deref(), service.protected),
        (Some("ours"), true)
    );
    assert_eq!(list.advice[6].self_test.as_ref().unwrap().test_id, "202");
    let not_done: Vec<(CauseKind, &str)> = list
        .not_done
        .iter()
        .map(|one| (one.kind, one.title.eng.as_str()))
        .collect();
    assert_eq!(
        not_done,
        [
            (CauseKind::Service, "Programming"),
            (CauseKind::SelfTest, "Park brake"),
            (CauseKind::Service, "A program of the maker's"),
            (CauseKind::Service, "Stops and starts"),
        ]
    );
    assert_eq!(list.waiting_for_engine, 0, "the pump is another engine's");
}

#[test]
fn choosing_a_line_chooses_all_it_stands_under_and_all_under_it() {
    // By the complaint alone: no code of the car is of a noise.
    let (list, short) = asked(Some("V8NA"), None, &["12"]);
    assert_eq!(
        short,
        [
            "First Check boost sensor []",
            "First Bulletin B1 []",
            "First Bulletin B1NAS1 []"
        ]
    );
    assert!(
        list.codes.is_empty(),
        "and the word on the code is not said"
    );
    // The general line is all of it, "not in the list" with it; one part
    // under two names is one row, by its heaviest rule.
    let (_, short) = asked(Some("V8NA"), None, &["10"]);
    assert_eq!(short[0], "First Check Boost sensor [0]");
    assert!(!short.iter().any(|row| row.contains("boost sensor")));
    assert_eq!(short.last().unwrap(), "General Check Fuses []");
    // A code nothing else first came by is a row of its own.
    let (_, short) = asked(Some("V8NA"), None, &["21"]);
    assert_eq!(short, ["First Code - [1]"]);
    // Nothing chosen, or a line of another edition: nothing to say.
    assert_eq!(asked(None, None, &[]).0, CauseList::default());
    assert_eq!(asked(None, None, &["777"]).0, CauseList::default());
}

/// SDD has nothing to say to some complaints the car itself can answer.
#[test]
fn a_complaint_our_own_page_answers_is_offered_and_answered_first() {
    let (store, context) = (store(), car(Some("V8NA")));
    let offered = |ours: &[&str]| {
        let ours = ours.iter().map(|line| line.to_string()).collect();
        let case = Case::new(&store, &context, known(Some("V8NA")), None, &[])
            .answered(ours, CheckPage::AlarmMemory);
        let groups = complaints(&case).groups.into_iter();
        let lines = groups.flat_map(|group| group.complaints);
        lines.map(|one| one.id).collect::<Vec<_>>()
    };
    // Of a line no edition has, nothing comes.
    assert_eq!(offered(&["777"]), offered(&[]));
    assert!(!offered(&[]).contains(&"23".to_string()));
    assert!(offered(&["23"]).contains(&"23".to_string()));

    let ours = |chosen: &str| {
        let (list, short) = asked_of(Some("V8NA"), None, &[chosen], &["23", "111"]);
        let pages = list.advice.iter().map(|one| one.page);
        (pages.collect::<Vec<_>>(), short)
    };
    let (pages, short) = ours("23");
    assert_eq!(pages[0], Some(CheckPage::AlarmMemory));
    assert_eq!(short[0], "First Check - []");
    // Chosen with the line above it, and not with another's.
    let (pages, short) = ours("11");
    assert_eq!(pages[0], Some(CheckPage::AlarmMemory));
    assert_eq!(short[1], "First Check Boost sensor [0]");
    assert!(!ours("12").0.contains(&Some(CheckPage::AlarmMemory)));
}

#[test]
fn what_the_engine_decides_waits_until_it_is_stated() {
    let (list, short) = asked(None, None, &["11"]);
    assert_eq!(list.waiting_for_engine, 1);
    assert!(!short.iter().any(|row| row.contains("Diesel pump")));
    let diesel = |list: &CauseList| {
        list.not_done
            .iter()
            .any(|one| one.title.eng.contains("diesel"))
    };
    assert!(!diesel(&list), "it may be another engine's");
    // Stated: the list of cars gives its capacity no word, the number
    // does; without either the advice is not kept back.
    let (list, short) = asked(Some("V6DIESEL"), None, &["11"]);
    assert_eq!(list.waiting_for_engine, 0);
    assert!(diesel(&list));
    assert!(short.contains(&"First Check Diesel pump []".to_string()));
    for (litres, is_said) in [("3.0L V6 Diesel", true), ("2.7L V6 Diesel", false)] {
        let number = number("SAJWA0E70AM000001", &[("Engine", litres)]);
        let (_, short) = asked(Some("V6DIESEL"), Some(&number), &["11"]);
        assert_eq!(
            short.iter().any(|row| row.contains("Diesel pump")),
            is_said,
            "{litres}"
        );
    }
}

#[test]
fn the_cars_number_says_its_market_and_the_run_it_is_of() {
    let american = number("SAJWA0E799M650000", &[("Market", "USA")]);
    let (_, short) = asked(Some("V8NA"), Some(&american), &["11"]);
    assert!(short.contains(&"First Bulletin B1NAS1 []".to_string()));
    assert!(!short.contains(&"First Bulletin B1 []".to_string()));
    assert!(short.contains(&"Next Check Early loom []".to_string()));
    let later = number("SAJWA0E799M750000", &[("Market", "ROW")]);
    let (_, short) = asked(Some("V8NA"), Some(&later), &["11"]);
    assert!(short.contains(&"First Bulletin B1 []".to_string()));
    assert!(!short
        .iter()
        .any(|row| row.contains("NAS1") || row.contains("Early loom")));
}

#[test]
fn a_condition_is_read_with_its_sign_and_its_places() {
    let passes = |text: &str, value: &str| Term::read(text).unwrap().passes(value);
    assert!(passes("A=SALM*", "SALMA0E799M650000"));
    assert!(!passes("A=SALM*", "SALLA0E799M650000"));
    assert!(passes("A=SAL??????9??", "SALMA0E799M6"));
    assert!(passes("A!=VAL_NAS", "VAL_ROW"));
    assert!(passes("VIN_ModelYear>=2012", "2012"));
    assert!(!passes("VIN_ModelYear<2012", "2012"));
    // The places marked with `?` are left out of both.
    let limit = "N<=SAL??????9?779287";
    assert!(passes(limit, "SALZZZZZZ9Z779287"));
    assert!(passes(limit, "SALZZZZZZ8Z999999"));
    assert!(!passes(limit, "SALAAAAAA9A779288"));
    assert!(!passes("N<SAL??????9?779287", "SALZZZZZZ9Z779287"));
    assert!(Term::all("A=B&nonsense").is_none());
    let states = [0x09, 0x08, 0x04, 0x20].map(state_of);
    assert_eq!(
        states,
        ["PERMANENT", "INTERMITTENT", "TEMPORARY", "HISTORIC"]
    );
}
