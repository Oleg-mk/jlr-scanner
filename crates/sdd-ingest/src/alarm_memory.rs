//! What set the alarm off, into the library's own form (`ADR-0065`).
//!
//! An item of SDD's menus reads it by one of a few requests for an identifier.
//! What each of them asks for, and where in the answer each thing stands, is
//! handed in as it was found in SDD's descriptions of the modules, and is held
//! against itself before it is kept. Which cars are asked, and by which
//! request, the menus say.

use crate::check_menu::{batch_of, json, started_by, OfCars, Stated};
use crate::menu_item::attribute;
use crate::routine_profile::{widest, written};
use crate::ModelYearTimeline;
use knowledge::{
    AlarmMemoryCheck, AlarmMemoryParts, AlarmMemoryWay, IngestionBatch, KnowledgeError,
    SourceRecord, ALARM_MEMORY_CLAIM, ALARM_MEMORY_PARTS_CLAIM, ALARM_MEMORY_PARTS_ID,
};
use std::collections::{BTreeMap, BTreeSet};

pub const ALARM_MEMORY_PARSER_ID: &str = "sdd-alarm-memory";
pub const ALARM_MEMORY_PARSER_VERSION: &str = "1";

/// The job that reads an identifier, or writes one.
const READS: &str = "GA_MDXServices_01";

/// The longest answer a module can give, less the head of this one.
const LONGEST: u16 = 4095 - 3;

/// One of the requests, by the name the menus have for it.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct AlarmMemoryAsked {
    pub target: String,
    /// The place of what it asks for among the ways.
    pub way: u8,
}

/// The model-years whose menus have the item.
pub struct AlarmMemoryShelf {
    parts: AlarmMemoryParts,
    asked: BTreeMap<String, u8>,
    timeline: ModelYearTimeline,
    cars: BTreeMap<(String, String, u8), AlarmMemoryCheck>,
}

impl AlarmMemoryShelf {
    pub fn new(
        parts: AlarmMemoryParts,
        asked: Vec<AlarmMemoryAsked>,
        timeline: ModelYearTimeline,
    ) -> Result<Self, KnowledgeError> {
        makes_sense(&parts, &asked)
            .map_err(|why| KnowledgeError::Parse(format!("the alarm's memory: {why}")))?;
        let asked = asked.into_iter().map(|one| (one.target, one.way));
        Ok(Self {
            parts,
            asked: asked.collect(),
            timeline,
            cars: BTreeMap::new(),
        })
    }

    /// The menu of one model-year of a programme. It may have an item for each
    /// year of its cars, and ask the one in another way than the other.
    pub fn insert(
        &mut self,
        menu: &str,
        program: &str,
        marker: &str,
    ) -> Result<(), KnowledgeError> {
        let items = started_by(menu, |job| {
            let is_read = attribute(job, "type") == READS;
            let way = self.asked.get(attribute(job, "target"));
            way.copied().filter(|_| is_read)
        })?;
        let mut by_way: BTreeMap<u8, Vec<_>> = BTreeMap::new();
        for item in items {
            by_way.entry(item.program).or_default().extend(item.ways);
        }
        for (way, ways) in by_way {
            let check = AlarmMemoryCheck {
                when: written(&widest(ways)),
                way,
            };
            self.cars
                .insert((program.into(), marker.into(), way), check);
        }
        Ok(())
    }

    /// The ways once, and a record for every model-year and each way it is
    /// asked in.
    pub fn batch(&self, source: &SourceRecord) -> Result<IngestionBatch, KnowledgeError> {
        let years: BTreeSet<_> = self.cars.keys().map(|(car, year, _)| (car, year)).collect();
        let stated = Stated {
            parts_id: ALARM_MEMORY_PARTS_ID,
            parts_claim: ALARM_MEMORY_PARTS_CLAIM,
            claim: ALARM_MEMORY_CLAIM,
            described: format!("what set the alarm off: {} model-years", years.len()),
        };
        let kinds: Vec<String> = (0..self.parts.ways.len())
            .map(|way| format!("alarm-{way}"))
            .collect();
        let cars = self.cars.iter().map(|((program, marker, way), check)| {
            Ok(OfCars {
                program,
                marker,
                kind: &kinds[usize::from(*way)],
                value: json(check)?,
            })
        });
        batch_of(source, &self.timeline, stated, json(&self.parts)?, cars)
    }
}

fn makes_sense(parts: &AlarmMemoryParts, asked: &[AlarmMemoryAsked]) -> Result<(), &'static str> {
    if asked
        .iter()
        .any(|one| usize::from(one.way) >= parts.ways.len())
    {
        return Err("a request for what is not described");
    }
    let has_no_name = |names: &[String]| names.is_empty() || names.iter().any(String::is_empty);
    if parts.switches.iter().any(|one| has_no_name(&one.names)) {
        return Err("a switch without a name");
    }
    parts.ways.iter().try_for_each(of_a_way)
}

fn of_a_way(way: &AlarmMemoryWay) -> Result<(), &'static str> {
    if way.module.is_empty() || way.count == 0 {
        return Err("no module to ask, or nothing it remembers");
    }
    if u16::from(way.count) * u16::from(way.every) > LONGEST {
        return Err("more than one answer can hold");
    }
    let day = way.day.iter().flatten();
    let places: Vec<u8> = day.chain(&way.time).chain([&way.cause]).copied().collect();
    let apart: BTreeSet<&u8> = places.iter().collect();
    if places.iter().any(|at| *at >= way.every) || apart.len() != places.len() {
        return Err("a place outside of its bytes, or one place for two things");
    }
    if way.whole_day.is_some_and(|bit| bit.count_ones() != 1) {
        return Err("the clock's mark is not one bit");
    }
    match way.causes.is_empty() || way.causes.contains_key(&0) {
        true => Err("no causes, or a word for nothing among them"),
        false => Ok(()),
    }
}
