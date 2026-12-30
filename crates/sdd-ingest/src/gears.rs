//! SDD's check of whether every gear of an automatic gearbox engages and
//! holds, into the library's own form (`ADR-0057`, amended on 2026-12-30).
//!
//! What it asks for, how long a gear is to stay in and what has to be right
//! meanwhile stand in a program of SDD's and in no table: they are handed in
//! as the library is to keep them. Which cars have the check SDD's menus say.

use crate::check_menu::{batch_of, json, started, OfCars, Stated};
use crate::routine_profile::{widest, written, MenuCondition};
use crate::ModelYearTimeline;
use knowledge::{
    GearboxRole, GearsCheck, GearsParts, IngestionBatch, KnowledgeError, SourceRecord, GEARS_CLAIM,
    GEARS_PARTS_CLAIM, GEARS_PARTS_ID,
};
use std::collections::{BTreeMap, BTreeSet};

pub const GEARS_PARSER_ID: &str = "sdd-gearbox-gears";
pub const GEARS_PARSER_VERSION: &str = "1";

/// The program a menu's item starts.
const PROGRAM: &str = "SA_TCMFuncVal";

/// The model-years whose menus have the check.
pub struct GearsShelf {
    parts: GearsParts,
    timeline: ModelYearTimeline,
    /// Programme and marker -> the ways the check is offered.
    cars: BTreeMap<(String, String), Vec<BTreeSet<MenuCondition>>>,
}

impl GearsShelf {
    pub fn new(parts: GearsParts, timeline: ModelYearTimeline) -> Result<Self, KnowledgeError> {
        makes_sense(&parts).map_err(|what| {
            KnowledgeError::Parse(format!("the check of a gearbox's gears: {what}"))
        })?;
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
        for item in started(menu, &[PROGRAM])? {
            self.cars
                .entry((program.into(), marker.into()))
                .or_default()
                .extend(item.ways);
        }
        Ok(())
    }

    /// The parts once, and a record for every model-year that has the check.
    pub fn batch(&self, source: &SourceRecord) -> Result<IngestionBatch, KnowledgeError> {
        let stated = Stated {
            parts_id: GEARS_PARTS_ID,
            parts_claim: GEARS_PARTS_CLAIM,
            claim: GEARS_CLAIM,
            described: format!(
                "check of whether every gear engages and holds: {} model-years",
                self.cars.len()
            ),
        };
        let cars = self.cars.iter().map(|((program, marker), ways)| {
            Ok(OfCars {
                program,
                marker,
                kind: "gears",
                value: json(&GearsCheck {
                    when: written(&widest(ways.clone())),
                })?,
            })
        });
        batch_of(source, &self.timeline, stated, json(&self.parts)?, cars)
    }
}

/// Written down by hand, so held against itself before it is kept.
fn makes_sense(parts: &GearsParts) -> Result<(), &'static str> {
    if parts.module.is_empty() || parts.mode.module.is_empty() || parts.held == 0 {
        return Err("no module, or no time to hold a gear for");
    }
    for role in [GearboxRole::EngineSpeed, GearboxRole::Oil] {
        let its = parts.readings.iter().filter(|one| one.role == role);
        if its.filter(|one| (1..=4).contains(&one.length)).count() != 1 {
            return Err("not one reading each of the revs and of the oil");
        }
    }
    if parts.readings.len() != 2 {
        return Err("a reading it does not go by");
    }
    if [&parts.oil, &parts.revs]
        .iter()
        .any(|one| one.min >= one.max)
    {
        return Err("the oil or the revs are within no range");
    }
    let places = &parts.places;
    let apart = |of: &dyn Fn(usize) -> String| {
        let told: BTreeSet<String> = (0..places.len()).map(of).collect();
        told.len() == places.len()
    };
    let are_told_apart = apart(&|at| places[at].name.clone())
        && apart(&|at| places[at].asked.to_string())
        && apart(&|at| places[at].engaged.to_string());
    match places.is_empty() || !are_told_apart {
        true => Err("no gears, or two that cannot be told apart"),
        false => Ok(()),
    }
}
