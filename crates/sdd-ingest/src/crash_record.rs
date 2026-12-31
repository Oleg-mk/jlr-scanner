//! What the airbags' module remembers of a crash, into the library's own form
//! (`ADR-0060`).
//!
//! SDD reads the record out for the maker. Where in it each thing stands its
//! data say, for every model-year anew, and only by the names of the fields:
//! the places are handed in as they were found, and are held against
//! themselves before they are kept. Which cars have the record SDD's menus
//! say.

use crate::check_menu::{batch_of, json, started, OfCars, Stated};
use crate::routine_profile::{widest, written};
use crate::ModelYearTimeline;
use knowledge::{
    CrashLayout, CrashRecordCheck, CrashRecordParts, IngestionBatch, KnowledgeError, SourceRecord,
    CRASH_RECORD_CLAIM, CRASH_RECORD_PARTS_CLAIM, CRASH_RECORD_PARTS_ID,
};
use std::collections::{BTreeMap, BTreeSet};

pub const CRASH_RECORD_PARSER_ID: &str = "sdd-crash-record";
pub const CRASH_RECORD_PARSER_VERSION: &str = "1";

/// The program a menu's item starts.
const PROGRAM: &str = "SA_EventDataRecorder";

/// The longest answer a module can give, less the head of this one.
const LONGEST: u16 = 4095 - 3;

/// Which kind of record the cars of one model-year have.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct CrashRecordKind {
    pub program: String,
    pub marker: String,
    /// Its place among the layouts.
    pub layout: u8,
}

/// The model-years whose menus have the record.
pub struct CrashRecordShelf {
    parts: CrashRecordParts,
    kinds: BTreeMap<(String, String), u8>,
    timeline: ModelYearTimeline,
    cars: BTreeMap<(String, String), CrashRecordCheck>,
}

impl CrashRecordShelf {
    pub fn new(
        parts: CrashRecordParts,
        kinds: Vec<CrashRecordKind>,
        timeline: ModelYearTimeline,
    ) -> Result<Self, KnowledgeError> {
        makes_sense(&parts).or_else(|why| wrong("the record of a crash", why))?;
        let its = |one: CrashRecordKind| ((one.program, one.marker), one.layout);
        let kinds: BTreeMap<_, _> = kinds.into_iter().map(its).collect();
        if kinds
            .values()
            .any(|kind| usize::from(*kind) >= parts.layouts.len())
        {
            return wrong("the record of a crash", "a kind that is not described");
        }
        Ok(Self {
            parts,
            kinds,
            timeline,
            cars: BTreeMap::new(),
        })
    }

    /// The menu of one model-year of a programme.
    pub fn insert(
        &mut self,
        menu: &str,
        program: &str,
        marker: &str,
    ) -> Result<(), KnowledgeError> {
        let items = started(menu, &[PROGRAM])?;
        if items.is_empty() {
            return Ok(());
        }
        let car = (program.to_string(), marker.to_string());
        let Some(layout) = self.kinds.get(&car) else {
            return wrong(
                &format!("the record of a crash of {program} {marker}"),
                "where in it each thing stands is not said",
            );
        };
        let ways = items.into_iter().flat_map(|item| item.ways).collect();
        let check = CrashRecordCheck {
            when: written(&widest(ways)),
            layout: *layout,
        };
        self.cars.insert(car, check);
        Ok(())
    }

    /// The kinds once, and a record for every model-year that has one.
    pub fn batch(&self, source: &SourceRecord) -> Result<IngestionBatch, KnowledgeError> {
        let stated = Stated {
            parts_id: CRASH_RECORD_PARTS_ID,
            parts_claim: CRASH_RECORD_PARTS_CLAIM,
            claim: CRASH_RECORD_CLAIM,
            described: format!("the record of a crash: {} model-years", self.cars.len()),
        };
        let cars = self.cars.iter().map(|((program, marker), check)| {
            Ok(OfCars {
                program,
                marker,
                kind: "crash-record",
                value: json(check)?,
            })
        });
        batch_of(source, &self.timeline, stated, json(&self.parts)?, cars)
    }
}

fn wrong<T>(what: &str, why: &str) -> Result<T, KnowledgeError> {
    Err(KnowledgeError::Parse(format!("{what}: {why}")))
}

fn makes_sense(parts: &CrashRecordParts) -> Result<(), &'static str> {
    if parts.module.is_empty() || !(1..=60).contains(&parts.waits_s) {
        return Err("no module, or no time to wait for it");
    }
    if parts.records.is_empty() || !are_apart(&parts.records) {
        return Err("no record to ask for, or one twice");
    }
    if parts.layouts.is_empty() {
        return Err("no kind of it is described");
    }
    parts.layouts.iter().try_for_each(of_a_kind)
}

fn of_a_kind(kind: &CrashLayout) -> Result<(), &'static str> {
    let Some(earliest) = kind.earlier.iter().max() else {
        return Err("where it begins is not said");
    };
    let is_within = |(at, length): (u16, u16)| {
        at >= *earliest && (1..=4).contains(&length) && at + length <= kind.length
    };
    if kind.length > LONGEST || !kind.spans().into_iter().all(is_within) {
        return Err("a place outside the answer");
    }
    // What tells the right beginning from a wrong one, where there are two.
    if kind.words.is_empty() || kind.words.iter().any(|words| words.is.is_empty()) {
        return Err("nothing to know it by");
    }
    let state = &kind.state;
    if [Some(state.incomplete), state.empty].contains(&Some(state.complete)) {
        return Err("a whole record looks like one that is not");
    }
    let times = &kind.times;
    let lines: Vec<u16> = times.lines.iter().map(|line| line.at).collect();
    if lines.is_empty() || !are_apart(&[&lines[..], &times.idle].concat()) {
        return Err("nothing to be fired, or one line for two things");
    }
    if times
        .lines
        .iter()
        .any(|line| line.kind.is_some() != kind.kinds.is_some())
    {
        return Err("a line whose kind of hit is not told, or cannot be");
    }
    if !are_apart(&kind.belts.iter().map(|belt| belt.seat).collect::<Vec<_>>())
        || kind
            .belts
            .iter()
            .any(|belt| belt.mask == 0 || belt.on == belt.off)
    {
        return Err("a belt told twice, or not at all");
    }
    match kind.before.count == 0 || kind.before.apart_ms == 0 {
        true => Err("no moments before the hit"),
        false => Ok(()),
    }
}

fn are_apart<T: Ord>(these: &[T]) -> bool {
    these.iter().collect::<BTreeSet<_>>().len() == these.len()
}
