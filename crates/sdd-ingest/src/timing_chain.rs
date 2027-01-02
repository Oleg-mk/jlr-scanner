//! SDD's check of an engine's timing chain, into the library's own form
//! (`ADR-0067`).
//!
//! What is asked for and the limits stand in a program of SDD's: they are
//! handed in as the library is to keep them. Where the two angles are in each
//! version of the module's software SDD has in a table, and which cars have the
//! check its menus say.

use crate::check_menu::{batch_of, json, started, OfCars, Stated};
use crate::menu_item::attribute;
use crate::routine_profile::{widest, written};
use crate::ModelYearTimeline;
use knowledge::{
    IngestionBatch, KnowledgeError, SourceRecord, TimingChainCheck, TimingChainLimit,
    TimingChainParts, TimingChainPlaces, TIMING_CHAIN_CLAIM, TIMING_CHAIN_PARTS_CLAIM,
    TIMING_CHAIN_PARTS_ID,
};
use roxmltree::{Document, Node};
use std::collections::BTreeMap;

pub const TIMING_CHAIN_PARSER_ID: &str = "sdd-timing-chain";
pub const TIMING_CHAIN_PARSER_VERSION: &str = "1";

/// The program, by how its name begins.
const CHAIN: &str = "SA_ChainWearDetection";

/// What the table calls the two angles.
const SHIFT: &str = "EPMCAS_phiCasOfs";
const AVERAGE: &str = "EPMCAS_phiDiffAvrg";

/// The model-years whose menus have the check.
pub struct TimingChainShelf {
    parts: TimingChainParts,
    timeline: ModelYearTimeline,
    cars: BTreeMap<(String, String), TimingChainCheck>,
}

impl TimingChainShelf {
    /// `table` is SDD's table of the software it knows.
    pub fn new(
        mut parts: TimingChainParts,
        table: &str,
        timeline: ModelYearTimeline,
    ) -> Result<Self, KnowledgeError> {
        learn(&mut parts, table)?;
        makes_sense(&parts)?;
        Ok(Self {
            parts,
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
        let items = started(menu, &[CHAIN])?;
        if items.is_empty() {
            return Ok(());
        }
        let ways = items.into_iter().flat_map(|item| item.ways).collect();
        let check = TimingChainCheck {
            when: written(&widest(ways)),
        };
        self.cars
            .insert((program.to_string(), marker.to_string()), check);
        Ok(())
    }

    /// The table once, and a record for every model-year that has the check.
    pub fn batch(&self, source: &SourceRecord) -> Result<IngestionBatch, KnowledgeError> {
        let stated = Stated {
            parts_id: TIMING_CHAIN_PARTS_ID,
            parts_claim: TIMING_CHAIN_PARTS_CLAIM,
            claim: TIMING_CHAIN_CLAIM,
            described: format!("check of the timing chain: {} model-years", self.cars.len()),
        };
        let cars = self.cars.iter().map(|((program, marker), check)| {
            Ok(OfCars {
                program,
                marker,
                kind: "timing-chain",
                value: json(check)?,
            })
        });
        batch_of(source, &self.timeline, stated, json(&self.parts)?, cars)
    }
}

fn wrong<T>(what: &str, why: &str) -> Result<T, KnowledgeError> {
    Err(KnowledgeError::Parse(format!(
        "the check of the timing chain, {what}: {why}"
    )))
}

// ------------------------------------------------ the table of the software

/// Every software of the table under the identifier it is asked for by, and
/// every set of places once.
fn learn(parts: &mut TimingChainParts, table: &str) -> Result<(), KnowledgeError> {
    let document = Document::parse(table.trim_start_matches('\u{feff}'))
        .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
    let rows = document
        .descendants()
        .filter(|node| node.has_tag_name("did"));
    for row in rows {
        let name = attribute(row, "ecu_value").trim();
        let places = places_of(row).ok_or_else(|| {
            KnowledgeError::Parse(format!("the places of {name:?} cannot be read"))
        })?;
        let asked_by = attribute(row, "id").trim().trim_start_matches("0x");
        let asked_by = u16::from_str_radix(asked_by, 16).ok();
        let mut software = parts.software.iter_mut();
        let Some(software) = software.find(|one| Some(one.identifier) == asked_by) else {
            return wrong(name, "nobody asks for it by that identifier");
        };
        let line = match parts.places.iter().position(|one| *one == places) {
            Some(line) => line,
            None => {
                parts.places.push(places);
                parts.places.len() - 1
            }
        };
        let line = u8::try_from(line).map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        if name.is_empty() {
            return wrong("the table", "a software of no name");
        }
        let before = software.names.insert(name.to_string(), line);
        if before.is_some_and(|before| before != line) {
            return wrong(name, "two sets of places for one software");
        }
    }
    Ok(())
}

fn places_of(row: Node<'_, '_>) -> Option<TimingChainPlaces> {
    let place = |tag: &str| {
        let its = row.children().find(|node| node.has_tag_name(tag))?;
        let its = its.text()?.trim();
        is_a_place(its).then(|| its.to_string())
    };
    Some(TimingChainPlaces {
        shift: place(SHIFT)?,
        average: place(AVERAGE)?,
    })
}

/// Four bytes, as SDD writes them.
fn is_a_place(text: &str) -> bool {
    let digits = text.strip_prefix("0x").unwrap_or_default();
    digits.len() == 8 && digits.bytes().all(|one| one.is_ascii_hexdigit())
}

// ------------------------------------------------- what was written by hand

/// Held against itself before it is kept.
fn makes_sense(parts: &TimingChainParts) -> Result<(), KnowledgeError> {
    let is_told = |length: u8, scale: f64| (1..=4).contains(&length) && scale > 0.0;
    let beside = [&parts.speed, &parts.coolant];
    let all_told = beside.iter().all(|one| is_told(one.length, one.scale));
    if parts.module.is_empty() || !all_told || !is_told(parts.length, parts.scale) {
        return wrong(
            "what is read",
            "no module, or a number of no length or scale",
        );
    }
    if parts.software.iter().all(|one| one.names.is_empty()) {
        return wrong("the table", "it knows no software");
    }
    let is_range = |one: &TimingChainLimit| one.min < one.max;
    let inside = |within: &TimingChainLimit, one: &TimingChainLimit| {
        is_range(within) && within.holds(one.min) && within.holds(one.max)
    };
    let go_together = [&parts.stretch, &parts.shift]
        .iter()
        .all(|one| is_range(&one.good) && inside(&one.possible, &one.good));
    match go_together && is_range(&parts.average) && parts.warm_from > 0.0 {
        true => Ok(()),
        false => wrong("the limits", "they do not go together"),
    }
}
