//! SDD's check of the stop-start system into the library's own form
//! (`ADR-0055`), on tables made up for the test: none of their numbers or
//! words is SDD's.

use knowledge::{
    KnowledgeRecord, KnowledgeStore, KnowledgeValue, RedistributionStatus, SourceId, SourceRecord,
    SourceType, StopStartCheck, StopStartParts, StopStartRole, STOP_START_PARTS_ID,
};
use sdd_ingest::{
    StopStartAdapter, StopStartWords, STOP_START_PARSER_ID, STOP_START_PARSER_VERSION,
};
use serde::de::DeserializeOwned;
use serde_json::json;

const TABLE: &str = r#"<?xml version="1.0"?>
<param_data>
 <param_lists>
  <param_list><param_list_name>base</param_list_name>
   <standard_params><pid_idents>1, 4,5,6 ,7</pid_idents></standard_params></param_list>
  <param_list><param_list_name>first</param_list_name>
   <bitmapped_params><ident>0A0B</ident><pid_idents>31,30,2,9</pid_idents></bitmapped_params>
   <bitmapped_params><ident>0C0D</ident><pid_idents>12</pid_idents>
     <only_display_on_fail>true</only_display_on_fail></bitmapped_params></param_list>
  <param_list><param_list_name>second</param_list_name>
   <bitmapped_params><ident>0A0B</ident><pid_idents>30</pid_idents></bitmapped_params></param_list>
 </param_lists>
 <standard_params>
  <param><param_number>1</param_number><module>PCM</module><address>0xAA46</address>
   <length>1</length><scale>1</scale><offset>40</offset><units>deg C</units><min>0</min><max>40</max></param>
  <param><param_number>4</param_number><module>PCM</module><address>0xAA0C</address>
   <length>2</length><scale>0.25</scale><offset>0</offset><units>Rpm</units><min>550</min><max>1900</max>
   <engine_stop_min>0</engine_stop_min><engine_stop_max>0</engine_stop_max></param>
  <param><param_number>5</param_number><module>PCM</module><address>0xAA0D</address>
   <length>1</length><scale>0.621</scale><offset>0</offset><units>Mph</units><min>10</min><max>50</max></param>
  <param><param_number>6</param_number><module>PCM</module><address>0xAA0D</address>
   <length>1</length><scale>1</scale><offset>0</offset><units>km/h</units><min>16</min><max>80</max>
   <engine_stop_min>0</engine_stop_min><engine_stop_max>0</engine_stop_max></param>
  <param><param_number>7</param_number><module>TCM</module><address>0x1A69</address>
   <length>1</length><scale>1</scale><offset>40</offset><units>deg C</units><min>20</min><max>100</max>
   <auto_vehicles_only>true</auto_vehicles_only></param>
  <param><param_number>8</param_number><module>GWM</module><address>0x4A28</address>
   <length>1</length><scale>1</scale><offset>0</offset><units>%</units><min>66</min><max>100</max></param>
 </standard_params>
 <bitmapped_params><ident>0A0B</ident>
  <param><param_number>31</param_number><title><driver_influence_section>true</driver_influence_section></title>
   <mask>0x80000000</mask><pass_is_zero_on_stop>true</pass_is_zero_on_stop><pass_is_zero_on_start>true</pass_is_zero_on_start></param>
  <param><param_number>30</param_number><title><driver_influence_section>true</driver_influence_section></title>
   <mask>0x40000000</mask><pass_is_zero_on_stop>true</pass_is_zero_on_stop><pass_is_zero_on_start>false</pass_is_zero_on_start>
   <include_check>false</include_check></param>
  <param><param_number>2</param_number><title/>
   <mask>0x00000004</mask><pass_is_zero_on_stop>true</pass_is_zero_on_stop><pass_is_zero_on_start>true</pass_is_zero_on_start>
   <ignore_failure_status>true</ignore_failure_status></param>
 </bitmapped_params>
 <bitmapped_params><ident>0C0D</ident><module>GWM</module>
  <param><param_number>12</param_number><title/>
   <mask>0x00000001</mask><pass_is_zero_on_stop>false</pass_is_zero_on_stop><pass_is_zero_on_start>false</pass_is_zero_on_start></param>
 </bitmapped_params>
</param_data>"#;

/// A line of the table of cars.
fn car(
    models: &[&str],
    engine: &str,
    years: &[&str],
    gearbox: &str,
    list: &str,
    of: &str,
) -> String {
    let each = |name: &str, all: &[&str]| -> String {
        all.iter()
            .map(|one| format!("<{name}>{one}</{name}>"))
            .collect()
    };
    let qualifiers = match of.split_once('=') {
        Some((name, value)) => format!(
            "<qualifiers><qualifier><qual_name>{name}</qual_name><qual_value>{value}</qual_value></qualifier></qualifiers>"
        ),
        None => String::new(),
    };
    format!(
        "<vehicle><models>{}</models><engine>{engine}</engine><model_years>{}</model_years>\
         <transmission>{gearbox}</transmission>{qualifiers}<param_list_name>{list}</param_list_name>\
         <standard_param_list>base</standard_param_list><automated_stop>true</automated_stop></vehicle>",
        each("model", models),
        each("my", years),
    )
}

fn words() -> StopStartWords {
    let said =
        |text: &str| json!({ "eng": text, "rus": format!("{text} р"), "ukr": format!("{text} у") });
    let row =
        |id: &str| json!({ "id": id, "name": said(id), "good": said("good"), "bad": said("bad") });
    serde_json::from_value(json!({
        "rows": [row("switch"), row("unused"), row("supply")],
        "conditions": {
            "1": { "name": said("Outside"), "advice": { "steps": [said("Wait.")] } },
            "4": { "name": said("Engine speed"), "advice": {} },
            "6": { "name": said("Road speed"), "advice": {} },
            "8": { "name": said("Charge"), "advice": {} },
        },
        "reasons": {
            "0A0B-31": { "row": "switch", "advice": { "says": said("It is off."), "page": "FAULTS" } },
            "0A0B-30": { "row": "switch", "advice": {} },
            "0C0D-12": { "row": "supply", "name": said("low charge"), "advice": {} },
        },
    }))
    .unwrap()
}

fn stated<T: DeserializeOwned>(record: &KnowledgeRecord) -> T {
    let KnowledgeValue::Text { value } = &record.value else {
        panic!("{} is no text", record.id)
    };
    serde_json::from_str(value).unwrap()
}

#[test]
fn the_two_tables_become_the_parts_once_and_a_check_for_every_car() {
    let source = SourceRecord {
        id: SourceId::new("made-up-stop-start").unwrap(),
        title: "Made-up tables".into(),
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
    let cars = [
        car(
            &["L901", "L902"],
            "V6DIESEL",
            &["MY13", "MY15", "MY16", "MY18"],
            "VAL_AUTO",
            "first",
            "",
        ),
        // Answered for in 2015 by the line above; 2014 is its own.
        car(
            &["L901"],
            "V6DIESEL",
            &["MY14", "MY15"],
            "VAL_AUTO",
            "second",
            "",
        ),
        car(
            &["L901"],
            "I4DIESEL",
            &["MY16"],
            "VAL_MANUAL",
            "second",
            "CM_ENGINE_SUB_TYPE=2L",
        ),
        car(
            &["L903"],
            "I4DIESEL",
            &["MY16"],
            "VAL_MANUAL",
            "nowhere",
            "",
        ),
    ];
    let cars = format!("<vehicles_root>{}</vehicles_root>", cars.concat());
    let adapter = StopStartAdapter::new(source).unwrap();
    let (batch, left_out) = adapter.batch(TABLE, &cars, &words()).unwrap();

    let parts: StopStartParts = stated(&batch.records[0]);
    assert_eq!(batch.records[0].entity.id, STOP_START_PARTS_ID);
    // The speed once, in kilometres; what no list names and what has no
    // words yet is not among them.
    let conditions: Vec<_> = parts
        .conditions
        .iter()
        .map(|one| (one.id.as_str(), one.role, one.unit.as_str(), one.stopped))
        .collect();
    assert_eq!(
        conditions,
        [
            ("1", None, "degC", None),
            ("4", Some(StopStartRole::EngineSpeed), "rpm", Some(0.0)),
            ("6", Some(StopStartRole::RoadSpeed), "kph", Some(0.0)),
        ]
    );
    let outside = &parts.conditions[0];
    assert_eq!((outside.identifier, outside.length), (0xAA46, 1));
    assert_eq!((outside.scale, outside.offset), (1.0, -40.0));
    assert_eq!((outside.min, outside.max), (0.0, 40.0));

    // Which lines are the driver's, SDD's sections say.
    let rows: Vec<_> = parts
        .rows
        .iter()
        .map(|row| (row.id.as_str(), row.by_driver))
        .collect();
    assert_eq!(rows, [("switch", true), ("supply", false)]);
    let reasons: Vec<_> = parts
        .reasons
        .iter()
        .map(|one| {
            let set = (one.set_for_stop, one.set_for_start);
            (one.id.as_str(), one.module.as_str(), one.mask, set)
        })
        .collect();
    assert_eq!(
        reasons,
        [
            ("0A0B-31", "PCM", 0x8000_0000, (false, false)),
            ("0A0B-30", "PCM", 0x4000_0000, (false, true)),
            // SDD's number of a flag is not always the number of its bit.
            ("0C0D-12", "GWM", 1, (true, true)),
        ]
    );
    assert!(parts.reasons[1].not_counted && !parts.reasons[0].not_counted);

    let checks: Vec<(String, String, StopStartCheck)> = batch.records[1..]
        .iter()
        .map(|record| {
            let years = serde_json::to_value(&record.applicability.model_year).unwrap();
            let years = format!("{}-{}", years["model_year_from"], years["model_year_to"]);
            (record.entity.id.clone(), years, stated(record))
        })
        .collect();
    let of: Vec<_> = checks
        .iter()
        .map(|(program, years, check)| {
            (
                program.as_str(),
                years.as_str(),
                check.when.as_str(),
                check.reasons.len(),
            )
        })
        .collect();
    let diesel = "CM_ENGINE_TYPE=V6DIESEL&CM_QUAL_TRANS_TYPE=VAL_AUTO";
    // A year the table leaves out has no check, and the first line that
    // answers for a car is the one SDD takes.
    assert_eq!(
        of,
        [
            ("L901", "2013-2013", diesel, 3),
            ("L901", "2015-2016", diesel, 3),
            ("L902", "2013-2013", diesel, 3),
            ("L902", "2015-2016", diesel, 3),
            ("L901", "2014-2014", diesel, 1),
            (
                "L901",
                "2016-2016",
                "CM_ENGINE_TYPE=I4DIESEL&CM_QUAL_TRANS_TYPE=VAL_MANUAL&CM_ENGINE_SUB_TYPE=2L",
                1
            ),
        ]
    );
    assert!(checks[0].2.automatic && !checks[5].2.automatic);
    assert_eq!(checks[0].2.conditions, ["1", "4", "6"]);

    let named = |set: &std::collections::BTreeSet<String>| {
        set.iter().map(String::as_str).collect::<Vec<_>>().join(" ")
    };
    assert_eq!(named(&left_out.not_described), "0A0B-9");
    assert_eq!(named(&left_out.no_words), "7");
    assert_eq!(named(&left_out.no_list), "nowhere");
    assert_eq!(named(&left_out.answered_before), "second L901 MY15");

    KnowledgeStore::default()
        .ingest_batch(STOP_START_PARSER_ID, STOP_START_PARSER_VERSION, batch)
        .unwrap();
}
