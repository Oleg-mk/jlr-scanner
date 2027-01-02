//! How far a car was driven in each of its modes for rough ground, into the
//! library's own form (`ADR-0068`).
//!
//! Which number is which mode's, and what it is of, stands in a program of
//! SDD's: it is handed in as the library is to keep it, and held against
//! itself first. Which cars are asked SDD's menus say; which of them have
//! fewer modes than the rest, the program.

use crate::check_menu::{batch_of, json, started, OfCars, Stated};
use crate::routine_profile::{widest, written};
use crate::ModelYearTimeline;
use knowledge::{
    IngestionBatch, KnowledgeError, SourceRecord, TerrainMode, TerrainModesCheck,
    TerrainModesParts, TERRAIN_MODES_CLAIM, TERRAIN_MODES_PARTS_CLAIM, TERRAIN_MODES_PARTS_ID,
};
use std::collections::{BTreeMap, BTreeSet};

pub const TERRAIN_MODES_PARSER_ID: &str = "sdd-terrain-modes";
pub const TERRAIN_MODES_PARSER_VERSION: &str = "1";

/// The program, by how its name begins.
const TERRAIN: &str = "SA_TerrainOptimisation";

/// The modes the cars of one programme have not.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct TerrainModesExcepted {
    pub program: String,
    pub without: Vec<TerrainMode>,
}

/// The model-years whose menus have the item.
pub struct TerrainModesShelf {
    parts: TerrainModesParts,
    excepted: Vec<TerrainModesExcepted>,
    timeline: ModelYearTimeline,
    cars: BTreeMap<(String, String), TerrainModesCheck>,
}

impl TerrainModesShelf {
    pub fn new(
        parts: TerrainModesParts,
        excepted: Vec<TerrainModesExcepted>,
        timeline: ModelYearTimeline,
    ) -> Result<Self, KnowledgeError> {
        makes_sense(&parts)
            .map_err(|why| KnowledgeError::Parse(format!("the modes for rough ground: {why}")))?;
        Ok(Self {
            parts,
            excepted,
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
        let items = started(menu, &[TERRAIN])?;
        if items.is_empty() {
            return Ok(());
        }
        let ways = items.into_iter().flat_map(|item| item.ways).collect();
        let excepted = self.excepted.iter().find(|one| one.program == program);
        let check = TerrainModesCheck {
            when: written(&widest(ways)),
            without: excepted.map_or_else(Vec::new, |one| one.without.clone()),
        };
        self.cars.insert((program.into(), marker.into()), check);
        Ok(())
    }

    /// The numbers once, and a record for every model-year that is asked.
    pub fn batch(&self, source: &SourceRecord) -> Result<IngestionBatch, KnowledgeError> {
        let stated = Stated {
            parts_id: TERRAIN_MODES_PARTS_ID,
            parts_claim: TERRAIN_MODES_PARTS_CLAIM,
            claim: TERRAIN_MODES_CLAIM,
            described: format!("modes for rough ground: {} model-years", self.cars.len()),
        };
        let cars = self.cars.iter().map(|((program, marker), check)| {
            Ok(OfCars {
                program,
                marker,
                kind: "terrain",
                value: json(check)?,
            })
        });
        batch_of(source, &self.timeline, stated, json(&self.parts)?, cars)
    }
}

fn makes_sense(parts: &TerrainModesParts) -> Result<(), &'static str> {
    if parts.modules.is_empty() || parts.modules.iter().any(String::is_empty) {
        return Err("no module to ask");
    }
    let is_length = |length: u8| (1..=4).contains(&length);
    if !is_length(parts.time_length) || !is_length(parts.distance_length) {
        return Err("a number of no length, or of too many bytes");
    }
    let modes: BTreeSet<TerrainMode> = parts.modes.iter().map(|one| one.mode).collect();
    let asked = parts.modes.iter().flat_map(|one| [one.time, one.distance]);
    let asked: BTreeSet<u16> = asked.collect();
    if modes.len() != parts.modes.len() || asked.len() != 2 * parts.modes.len() {
        return Err("a mode twice, or one number for two things");
    }
    if !modes.contains(&TerrainMode::Standard) || modes.len() < 2 {
        return Err("no road among them, or nothing but the road");
    }
    match parts.seconds.is_empty() || parts.seconds.iter().any(|one| *one <= 0.0) {
        true => Err("nobody says what a time is counted in"),
        false => Ok(()),
    }
}
