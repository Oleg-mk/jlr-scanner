//! SDD's live list on its way into the library (`ADR-0061`). The list, the
//! scales and the words here are synthetic.

use knowledge::{
    KnowledgeValue, LiveList, LiveValueOf, RedistributionStatus, SourceId, SourceRecord, SourceType,
};
use sdd_ingest::{ConverterCatalogue, LiveLeftOut, LiveListAdapter, LiveWords};
use std::collections::BTreeMap;

fn scale(id: &str, unit: &str, step: &str, states: &[(&str, &str)]) -> String {
    let states: String = states
        .iter()
        .map(|(count, name)| {
            format!(
                "<quantityState id=\"{count}\"><Properties><range><quantity lowValue=\"{count}\" \
                 highValue=\"{count}\"/></range><name>{name}</name></Properties></quantityState>"
            )
        })
        .collect();
    format!(
        "<COMPONENT><LinearConverter offsetFirst=\"true\" id=\"{id}\" multiplier=\"{step}\" \
         offset=\"0\"><Properties><outType quantity=\"Q\" unit=\"{unit}\"/></Properties>{states}\
         </LinearConverter></COMPONENT>"
    )
}

const UNSAID: &str = "<COMPONENT><MapConverter id=\"CVT_UNSAID\"><Properties><outType \
    quantity=\"Q\" unit=\"int\"/></Properties><MAP_BREAK_POINT x=\"0\" y=\"0\"/><MAP_BREAK_POINT \
    x=\"9\" y=\"700\"/></MapConverter></COMPONENT>";

const GATHERED: &str = r#"{
 "programme": "X100",
 "cars": ["CM_YEAR_BREAKPOINT=MY10&CM_ENGINE_TYPE=V6DIESEL", "CM_YEAR_BREAKPOINT=MY12"],
 "modules": {
  "PCM": {
   "values": [
    {"name": "Counted in secret", "rus": "", "at": [
      {"id": "0x0300", "size": 1, "bytes": "0..0", "mask": "0xff", "shift": 0, "scale": "CVT_UNSAID", "cars": 0}]},
    {"name": "Fuel rail pressure", "rus": "Давление", "at": [
      {"id": "0x0324", "size": 2, "bytes": "0..1", "mask": "0xffff", "shift": 0, "scale": "CVT_RAIL", "cars": 1},
      {"id": "0xF423", "size": 2, "bytes": "0..1", "mask": "0xffff", "shift": 0, "scale": "CVT_RAIL", "cars": 0}]},
    {"name": "Pump", "rus": "Насос", "at": [
      {"id": "0x0301", "size": 1, "bytes": "0..0", "mask": "0x1", "shift": 3, "scale": "CVT_ON_OFF", "cars": 1}]}
   ],
   "codes": {"P0087": [0, 2, 1, "RLM:0"], "P0088": [0]}
  },
  "RLM": {
   "values": [
    {"name": "Pump", "rus": "Насос", "at": [
      {"id": "0x3B03", "size": 1, "bytes": "0..0", "mask": "0x1", "shift": 0, "scale": "CVT_ON_OFF", "cars": 0}]}
   ]
  }
 }
}"#;

fn source() -> SourceRecord {
    SourceRecord {
        id: SourceId::new("live").unwrap(),
        title: "live".into(),
        source_type: SourceType::Synthetic,
        origin: "test".into(),
        source_locator: "test".into(),
        content_fingerprint: None,
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "synthetic".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

/// A number is kept with every place it stands in, on its own scale and by
/// its names; one nobody can read is not, and is taken out of the lists of
/// the codes it goes with.
#[test]
fn a_modules_list_and_what_goes_with_its_codes() {
    let mut scales = ConverterCatalogue::new();
    let mut russian = ConverterCatalogue::new();
    let on_off = [("0", "Off"), ("1", "On; at work")];
    for made in [
        scale("CVT_RAIL", "Pa", "10", &[]),
        scale("CVT_ON_OFF", "int", "1", &on_off),
        UNSAID.to_string(),
    ] {
        scales.insert_from_xml(&made).unwrap();
    }
    let on_off = [("0", "Выкл"), ("1", "Вкл")];
    russian
        .insert_from_xml(&scale("CVT_ON_OFF", "int", "1", &on_off))
        .unwrap();
    let words = LiveWords {
        names: BTreeMap::from([("Pump".into(), "Помпа".into())]),
        states: BTreeMap::from([("Off".into(), "вимкнено".into())]),
        russian: BTreeMap::from([("On; at work".into(), "Включено".into())]),
    };
    let adapter = LiveListAdapter {
        scales: &scales,
        russian: &russian,
        words: &words,
    };
    let mut left_out = LiveLeftOut::default();
    let batch = adapter.batch(&source(), GATHERED, &mut left_out).unwrap();

    let list = |at: usize| -> LiveList {
        let KnowledgeValue::Text { value } = &batch.records[at].value else {
            panic!("expected a list");
        };
        serde_json::from_str(value).unwrap()
    };
    let about: Vec<&str> = batch
        .records
        .iter()
        .map(|it| it.entity.id.as_str())
        .collect();
    assert_eq!(about, ["LIVE_LIST.PCM", "LIVE_LIST.RLM"]);
    let engine = list(0);
    let names: Vec<&str> = engine
        .values
        .iter()
        .map(|it| it.name.eng.as_str())
        .collect();
    assert_eq!(names, ["Fuel rail pressure", "Pump"]);
    assert_eq!(engine.values[1].name.ukr, "Помпа");
    let rail = &engine.values[0].places[1];
    assert_eq!(rail.identifier, 0xF423);
    assert_eq!(rail.place, "bytes=0..1;size=2;mask=0xffff;shift=0");
    assert_eq!(
        engine.cars[rail.cars as usize],
        "CM_YEAR_BREAKPOINT=MY10&CM_ENGINE_TYPE=V6DIESEL"
    );
    let told = &engine.scales[rail.scale as usize];
    assert_eq!(told.encoding, "scale=0.1;offset=0;offset_first=true");
    assert_eq!(told.unit.as_deref(), Some("bar"));
    let pump = &engine.scales[engine.values[1].places[0].scale as usize];
    assert_eq!(
        pump.encoding,
        "scale=1;offset=0;offset_first=true;states=0..0=Off|1..1=On%3B at work"
    );
    assert_eq!(pump.states["rus"], "states=0..0=Выкл|1..1=Включено");
    assert_eq!(pump.states["ukr"], "states=0..0=вимкнено");

    // The order is SDD's, less what nobody can read.
    assert_eq!(
        engine.codes["P0087"],
        [
            LiveValueOf::Own(1),
            LiveValueOf::Own(0),
            LiveValueOf::Another("RLM".into(), 0)
        ]
    );
    assert!(!engine.codes.contains_key("P0088"));
    assert_eq!((left_out.numbers, left_out.lists), (1, 1));
    assert_eq!(left_out.scales["CVT_UNSAID"], 1);
    assert_eq!(left_out.names["Fuel rail pressure"], "Давление");
    assert!(left_out.states.contains_key("On; at work"));
}
