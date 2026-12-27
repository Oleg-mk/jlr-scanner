//! SDD's service procedures, whole (`ADR-0051`). Every document here is made
//! up for the test: it is laid out as SDD's are and says nothing of a car.

use knowledge::{
    Answer, IngestionAdapter, KnowledgeValue, RedistributionStatus, ServiceProcedure, SourceId,
    SourceRecord, SourceType, StepBy, StepKind, SERVICE_PROCEDURE_CLAIM,
};
use sdd_ingest::{ProcedureWords, ScreenLookup, ServiceProcedureAdapter, TextLookup};
use std::sync::Arc;

const PROFILE: &str = r#"<profile>
  <run_routine id="SEAT_0406">
    <title><tm id="@SEAT">Seat motor calibration</tm></title>
    <description><tm id="@SEAT_D">Drives the seat to both of its ends.</tm></description>
    <routine_setup><module>DSM</module><routine>routine_0406</routine><time>39500</time>
      <session>EXTENDED_UNLOCKED</session><sec_level>0x05</sec_level></routine_setup>
  </run_routine>
  <run_routine id="BRAKE_3000">
    <title><tm id="@BRAKE">Parking brake</tm></title>
    <description><tm id="@BRAKE_D">The parking brake is applied by this routine.</tm></description>
    <routine_setup><module>ABS</module><routine>routine_3000</routine><time>500</time>
      <session>EXTENDED_LOCKED</session></routine_setup>
  </run_routine>
  <run_routine id="BRAKE_3001">
    <title><tm id="@BRAKE">Parking brake</tm></title>
    <description><tm id="@BRAKE_D">The parking brake is released by this routine.</tm></description>
    <routine_setup><module>ABS</module><routine>routine_3001</routine><time>500</time>
      <session>EXTENDED_LOCKED</session></routine_setup>
  </run_routine>
  <rw_identifier id="SEAT_READ">
    <title><tm id="@SEAT_READ">Seat position</tm></title>
    <module>DSM</module><operation type="read"/>
  </rw_identifier>
  <message id="SEAT_DTC_CLEAR"><module>DSM</module><location type="literal">0x14FFFFFF</location></message>
</profile>"#;

const SCREENS: [(&str, &str); 6] = [
    (
        "SeatInfo.xml",
        r#"<dialog><title><tm id="@T"/></title><message>
             <text><tm id="@WHY">Needed after the seat module is replaced.</tm></text>
             <text><tm id="@CLEAR_SEAT">Take everything off the seat</tm></text></message>
           <question><text><tm id="@GO">Go on?</tm></text><return value="YES"/><return value="NO"/></question></dialog>"#,
    ),
    (
        "Side.xml",
        r#"<dialog><title><tm id="@SIDE">Which seat?</tm></title><location type="stored">SIDE</location>
           <menu_select_single><text><tm id="@LEFT">- Left seat</tm></text><text><tm id="@RIGHT">Right seat</tm></text>
             <return value="L"/><return value="R"/></menu_select_single></dialog>"#,
    ),
    (
        "TimedDelay10s.xml",
        r#"<dialog><timed_delay><text><tm id="@WAITS">Please wait.</tm></text><duration>10000</duration></timed_delay></dialog>"#,
    ),
    (
        "SeatFail.xml",
        r#"<dialog><message><text><tm id="@STUCK">The seat did not reach its end.</tm></text></message></dialog>"#,
    ),
    (
        "Replaced.xml",
        r#"<dialog><question><text><tm id="@REPLACED">Has the brake been replaced?</tm></text>
             <return value="BRAKE_REPLACED"/><return value="BRAKE_NOT_REPLACED"/></question></dialog>"#,
    ),
    (
        "New.xml",
        r#"<dialog><message><text><tm id="@NEW">Nobody has read this sentence.</tm></text></message></dialog>"#,
    ),
];

const WORDS: &str = r##"{
  "groups": {"@SEATS": {"eng": "Seats", "rus": "Сиденья", "ukr": "Сидіння"}},
  "titles": {"@SEAT_CAL": "Калібрування сидіння", "@BRAKE_BOTH": "Стоянкове гальмо", "@ODD": "Дивна", "@UNREAD": "Непрочитана"},
  "steps": {
    "routine|@SEAT|@SEAT_D": "Рухає сидіння від упору до упору",
    "routine|@BRAKE|Parking brake|@BRAKE_D|The parking brake is applied by this routine.": "Затягує гальмо",
    "routine|@BRAKE|Parking brake|@BRAKE_D|The parking brake is released by this routine.": "Відпускає гальмо",
    "read|@SEAT_READ|Seat position|": "-"
  },
  "lines": {
    "@WHY": ["w", "Потрібно після заміни блока сидіння."],
    "@CLEAR_SEAT": ["y", "Приберіть усе із сидіння"],
    "@GO|Go on?": ["-", ""],
    "@SIDE|Which seat?": ["T", "Яке сидіння?"],
    "@LEFT|- Left seat": ["P", "Ліве"],
    "@RIGHT|Right seat": ["P", "Праве"],
    "@WAITS|Please wait.": ["r", "Чекає."],
    "@STUCK|The seat did not reach its end.": ["f", "Сидіння не дійшло до упору."],
    "@REPLACED|Has the brake been replaced?": ["q", "Чи замінено гальмо?"]
  },
  "own": {},
  "failing": ["SeatFail.xml"],
  "outside": ["configure new"]
}"##;

fn source() -> SourceRecord {
    SourceRecord {
        id: SourceId::new("made-up-menu").unwrap(),
        title: "Made up".into(),
        source_type: SourceType::Synthetic,
        origin: "test".into(),
        source_locator: "test".into(),
        content_fingerprint: None,
        acquired_on: None,
        declared_vehicle_programs: Vec::new(),
        provenance: "written for this test".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

fn adapter() -> ServiceProcedureAdapter {
    let mut texts = TextLookup::new();
    for (id, english, russian) in [
        ("@SEATS", "Seats", None),
        ("@SEAT_CAL", "Seat calibration", Some("Калибровка сиденья")),
        ("@SEAT", "Seat motor calibration", None),
        ("@SEAT_D", "Drives the seat to both of its ends", None),
        ("@BRAKE_BOTH", "Parking brake check", None),
        ("@ODD", "Odd one", None),
        ("@UNREAD", "Unread one", None),
        ("@WHY", "Needed after the seat module is replaced", None),
        (
            "@CLEAR_SEAT",
            "Take everything off the seat",
            Some("Уберите все с сиденья"),
        ),
    ] {
        texts.insert(id, Some(english), russian);
    }
    let mut screens = ScreenLookup::default();
    for (name, text) in SCREENS {
        screens.insert_from_xml(name, text).unwrap();
    }
    let words: ProcedureWords = serde_json::from_str(WORDS).unwrap();
    ServiceProcedureAdapter::new(source(), "X000", "MY10", PROFILE)
        .unwrap()
        .with_screens(Arc::new(screens))
        .with_texts(Arc::new(texts))
        .with_words(Arc::new(words))
}

/// A menu of one heading and the items given under it.
fn menu(items: &str) -> String {
    format!(
        r#"<configmenu><menuitem id="1" parentid="0"><tm id="@SEATS"/></menuitem>{items}</configmenu>"#
    )
}

const SEAT: &str = r#"
    <job id="J_00" type="PC_BATTERY_CHECK" target="50"/>
    <job id="J_10" type="GA_GUIServices" target="SeatInfo.xml"><branch result="NO" goto="END"/></job>
    <job id="J_20" type="GA_BatteryVoltageCheck" target="12.5"/>
    <job id="J_30" type="GA_StateModelServices" funcName="NORMAL" target="STATE_VALUE_IGNITION_ON"/>
    <job id="J_40" type="GA_MDXServices" funcName="ControlRoutine" target="SEAT_0406">
      <branch result="FAIL_XX" goto="J_80"/></job>
    <job id="J_50" type="GA_GUIServices" target="TimedDelay10s.xml"/>
    <job id="J_52" type="GA_MDXServices" target="SEAT_READ"/>
    <job id="J_55" type="GA_GUIServices" target="TimedDelay10s.xml"/>
    <job id="J_60" type="GA_StateModelServices" funcName="ENSURE" target="STATE_VALUE_IGNITION_ON"/>
    <job id="J_65" type="GA_StateModelServices" funcName="NORMAL" target="STATE_VALUE_IGNITION_OFF"/>
    <job id="J_70" type="GA_MDXServices" funcName="Message" target="SEAT_DTC_CLEAR"><branch goto="END"/></job>
    <job id="J_80" type="GA_GUIServices" target="SeatFail.xml"/>
    <job id="END" type="GA_StateModelServices" funcName="NORMAL" target="STATE_VALUE_IGNITION_OFF"/>"#;

fn seat(id: &str, engine: &str) -> String {
    format!(
        r#"<menuitem id="{id}" parentid="1"><tm id="@SEAT_CAL"/>
           <qualifier><qual type="type" value="{engine}"/></qualifier>{SEAT}</menuitem>"#
    )
}

#[test]
fn a_procedure_is_told_step_by_step_with_who_does_each_and_what_may_fail() {
    let batch = adapter()
        .parse(&menu(&(seat("2", "V8") + &seat("3", "V6"))))
        .unwrap();

    // One telling on two engines is one procedure offered two ways.
    assert_eq!(batch.records.len(), 1);
    let record = &batch.records[0];
    assert_eq!(record.entity.id, "X000");
    assert_eq!(
        record.key,
        knowledge::ClaimKey::Custom {
            name: SERVICE_PROCEDURE_CLAIM.into()
        }
    );
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("a procedure is kept as a text")
    };
    let told: ServiceProcedure = serde_json::from_str(value).unwrap();
    assert_eq!(
        told.when.as_deref(),
        Some("CM_ENGINE_TYPE=V6|CM_ENGINE_TYPE=V8")
    );
    // And both numbers of SDD's menu, by which its rules name it.
    assert_eq!(told.items, ["2", "3"]);
    assert_eq!(told.title.eng, "Seat calibration");
    assert_eq!(told.title.rus, "Калибровка сиденья");
    assert_eq!(told.group.ukr, "Сидіння");
    assert_eq!(told.why[0].ukr, "Потрібно після заміни блока сидіння.");
    // The Russian has no words for it: the English stands there.
    assert_eq!(told.why[0].rus, "Needed after the seat module is replaced.");
    assert_eq!(told.fails[0].ukr, "Сидіння не дійшло до упору.");

    let steps: Vec<(StepBy, StepKind)> = told
        .steps
        .iter()
        .map(|step| (step.who, step.kind))
        .collect();
    assert_eq!(
        steps,
        [
            (StepBy::You, StepKind::Text),
            (StepBy::Program, StepKind::Voltage),
            (StepBy::You, StepKind::IgnitionOn),
            (StepBy::Block, StepKind::Routine),
            // Two waits in a row are one, and the ignition that is on is not
            // asked for again.
            (StepBy::Program, StepKind::Wait),
            (StepBy::You, StepKind::IgnitionOff),
            (StepBy::Program, StepKind::ClearCodes),
        ]
    );
    let routine = &told.steps[3];
    assert_eq!(routine.block.as_deref(), Some("DSM"));
    assert_eq!(routine.seconds, Some(40));
    assert_eq!(routine.routine.as_deref(), Some("0x0406"));
    assert!(routine.protected);
    assert_eq!(told.steps[4].seconds, Some(20));
    assert_eq!(told.steps[6].block.as_deref(), Some("DSM"));
    // That the module is unlocked is said; by what is left in the document.
    assert!(!value.contains("sec_level") && !value.contains("0x05"));
}

#[test]
fn a_choice_is_told_every_way_and_what_all_ways_begin_with_before_it() {
    let brake = |routine: &str, id: &str, next: &str| {
        format!(
            r#"<job id="{id}a" type="GA_StateModelServices" target="STATE_VALUE_IGNITION_ON"/>
               <job id="{id}" type="GA_MDXServices" target="{routine}"><branch goto="{next}"/></job>"#
        )
    };
    let item = format!(
        r#"<menuitem id="2" parentid="1"><tm id="@BRAKE_BOTH"/>
             <job id="Q" type="GA_GUIServices" target="Replaced.xml"><branch result="BRAKE_NOT_REPLACED" goto="END"/></job>
             <job id="S" type="GA_GUIServices" target="Side.xml">
               <branch stored_name="SIDE" operator="EQ" value="R" goto="Ra"/></job>
             {}{}
             <job id="END" type="GA_StateModelServices" target="STATE_VALUE_IGNITION_OFF"/></menuitem>"#,
        brake("BRAKE_3000", "L", "END"),
        brake("BRAKE_3001", "R", "END"),
    );
    let (told, left_out) = adapter().procedures(&menu(&item)).unwrap();
    assert_eq!(left_out, []);
    let question = &told[0].steps[0];
    assert_eq!(question.kind, StepKind::Choice);
    assert_eq!(question.text[0].ukr, "Чи замінено гальмо?");
    assert_eq!(question.options[0].answer, Some(Answer::Yes));
    assert_eq!(question.options[1].answer, Some(Answer::No));
    assert!(question.options[1].steps.is_empty());

    let [ignition, side] = &question.options[0].steps[..] else {
        panic!("{:?}", question.options[0].steps)
    };
    assert_eq!(ignition.kind, StepKind::IgnitionOn);
    let ways: Vec<(&str, &str)> = side
        .options
        .iter()
        .map(|option| {
            (
                option.label.as_ref().unwrap().eng.as_str(),
                option.steps[0].text[0].ukr.as_str(),
            )
        })
        .collect();
    // One number stands beside two sentences, and each routine has its own.
    assert_eq!(
        ways,
        [
            ("Left seat", "Затягує гальмо."),
            ("Right seat", "Відпускає гальмо."),
        ]
    );
    assert_eq!(told[0].steps[1].kind, StepKind::IgnitionOff);
    assert_eq!(told[0].length(), 5);
}

#[test]
fn what_cannot_be_told_whole_is_left_out_and_named() {
    let item = |id: &str, title: &str, jobs: &str| {
        format!(r#"<menuitem id="{id}" parentid="1"><tm id="{title}"/>{jobs}</menuitem>"#)
    };
    let seat = r#"<job id="J" type="GA_MDXServices" target="SEAT_0406"/>"#;
    let items = [
        // A sentence nobody has reviewed.
        item(
            "2",
            "@UNREAD",
            &format!(r#"<job id="A" type="GA_GUIServices" target="New.xml"/>{seat}"#),
        ),
        // Work on a way the telling does not go: the module's answer parts
        // two routines that say different things.
        item(
            "3",
            "@ODD",
            r#"<job id="A" type="GA_MDXServices" target="SEAT_READ">
                 <branch stored_name="V" operator="EQ" value="1" goto="C"/></job>
               <job id="B" type="GA_MDXServices" target="BRAKE_3000"><branch goto="END"/></job>
               <job id="C" type="GA_MDXServices" target="BRAKE_3001"/>
               <job id="END" type="GA_StateModelServices" target="STATE_VALUE_IGNITION_OFF"/>"#,
        ),
        // A name nobody has reviewed.
        item("4", "@NOBODY", seat),
        // A program of SDD's own does part of it: it is not in the documents,
        // so it is not a procedure this reading knows of.
        item(
            "5",
            "@SEAT_CAL",
            &format!(r#"{seat}<job id="K" type="SA_BrakeBleed"/>"#),
        ),
    ];
    let (told, left_out) = adapter().procedures(&menu(&items.concat())).unwrap();
    assert_eq!(told, []);
    let left_out: Vec<(&str, &str)> = left_out
        .iter()
        .map(|item| (item.name.as_str(), item.reason.as_str()))
        .collect();
    assert_eq!(
        left_out,
        [
            ("", "not reviewed: title @NOBODY"),
            ("Odd one", "work of it is on a way nobody would read of"),
            (
                "Unread one",
                "not reviewed: sentence @NEW|Nobody has read this sentence."
            ),
        ]
    );

    // And what stands under a heading that puts it outside is not looked at.
    let outside = r#"<configmenu><menuitem id="1" parentid="0"><tm id="">Configure new modules</tm></menuitem>
        <menuitem id="2" parentid="1"><tm id="@SEATS"/></menuitem>
        <menuitem id="3" parentid="2"><tm id="@SEAT_CAL"/><job id="J" type="GA_MDXServices" target="SEAT_0406"/></menuitem></configmenu>"#;
    assert_eq!(adapter().procedures(outside).unwrap(), (vec![], vec![]));
}
