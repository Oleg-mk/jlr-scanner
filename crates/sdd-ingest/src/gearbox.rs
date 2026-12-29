//! SDD's check of what an automatic gearbox has learned, into the library's
//! own form (`ADR-0057`).
//!
//! What the check asks for and the limits it holds the answers against stand
//! in a program of SDD's and in no table: the kinds of gearbox are handed in
//! as the library is to keep them. Which cars have the check, of which kind
//! and under what conditions, SDD's menus say.

use crate::check_menu::{batch_of, json, started, OfCars, Stated};
use crate::routine_profile::{widest, written, MenuCondition};
use crate::ModelYearTimeline;
use knowledge::{
    GearboxCheck, GearboxKind, GearboxLesson, GearboxMeasure, GearboxParts, GearboxRange,
    GearboxRole, GearboxWay, IngestionBatch, KnowledgeError, SourceRecord, GEARBOX_CLAIM,
    GEARBOX_PARTS_CLAIM, GEARBOX_PARTS_ID,
};
use std::collections::{BTreeMap, BTreeSet};

pub const GEARBOX_PARSER_ID: &str = "sdd-gearbox";
pub const GEARBOX_PARSER_VERSION: &str = "1";

/// The program a menu's item starts: what the item hands it over with says
/// which kind of gearbox it is for.
const PROGRAM: &str = "SA_TcmAdaptDispScr";

/// A gear higher than this no gearbox of SDD's cars has.
const HIGHEST_GEAR: u8 = 9;

/// The model-years whose menus have the check.
pub struct GearboxShelf {
    parts: GearboxParts,
    timeline: ModelYearTimeline,
    /// Programme, marker and kind -> the ways the check is offered.
    cars: BTreeMap<(String, String, String), Vec<BTreeSet<MenuCondition>>>,
}

impl GearboxShelf {
    pub fn new(parts: GearboxParts, timeline: ModelYearTimeline) -> Result<Self, KnowledgeError> {
        parts.kinds.iter().try_for_each(makes_sense)?;
        if let Some(kind) = parts.kinds.iter().find(|one| !is_read_by_all(one)) {
            return Err(KnowledgeError::Parse(format!(
                "the gearbox of the kind {:?} belongs with those checked for wear",
                kind.id
            )));
        }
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
            let kind = item.operation;
            if !self.parts.kinds.iter().any(|one| one.id == kind) {
                return Err(KnowledgeError::Parse(format!(
                    "the menu of {program} {marker} checks a gearbox of the kind {kind:?}, \
                     which is not described"
                )));
            }
            self.cars
                .entry((program.into(), marker.into(), kind))
                .or_default()
                .extend(item.ways);
        }
        Ok(())
    }

    /// The kinds once, and a record for every model-year that has the check.
    pub fn batch(&self, source: &SourceRecord) -> Result<IngestionBatch, KnowledgeError> {
        let stated = Stated {
            parts_id: GEARBOX_PARTS_ID,
            parts_claim: GEARBOX_PARTS_CLAIM,
            claim: GEARBOX_CLAIM,
            described: format!(
                "check of what the gearbox has learned: {} kinds, {} model-years",
                self.parts.kinds.len(),
                self.cars.len()
            ),
        };
        let cars = self.cars.iter().map(|((program, marker, kind), ways)| {
            Ok(OfCars {
                program,
                marker,
                kind,
                value: json(&GearboxCheck {
                    kind: kind.clone(),
                    when: written(&widest(ways.clone())),
                })?,
            })
        });
        batch_of(source, &self.timeline, stated, json(&self.parts)?, cars)
    }
}

/// An application from before the check for wear reads the record of the kinds
/// whole or not at all: what it has no word for stands in the other's records.
fn is_read_by_all(kind: &GearboxKind) -> bool {
    let is_new = |one: &GearboxLesson| one.revs.is_none() || one.way == GearboxWay::Brake;
    kind.time.is_some() && !kind.lessons.iter().any(is_new)
}

/// Written down by hand, so held against itself before it is kept.
pub(crate) fn makes_sense(kind: &GearboxKind) -> Result<(), KnowledgeError> {
    let wrong = |what: String| {
        Err(KnowledgeError::Parse(format!(
            "the gearbox of the kind {:?}: {what}",
            kind.id
        )))
    };
    let is_range = |range: &GearboxRange| range.min < range.max;
    if kind.clutches.is_empty() || kind.module.is_empty() || kind.learned_from == 0 {
        return wrong("no clutch, no module or no count to go by".into());
    }
    let is_worn_somewhere = kind.wear.as_ref().map_or(true, |wear| {
        let is_its = kind.clutches.iter().any(|one| one.name == wear.clutch);
        is_its && kind.pressure.scale.has(wear.from.into())
    });
    if !is_worn_somewhere {
        return wrong("the wear is of no clutch, or off the scale".into());
    }
    for measure in kind.time.iter().chain([&kind.pressure]) {
        let GearboxMeasure { limits, scale, .. } = measure;
        let is_on_the_scale = limits.as_ref().map_or(true, |limits| {
            is_range(limits) && scale.min <= limits.min && limits.max <= scale.max
        });
        if !is_range(scale) || !is_on_the_scale {
            return wrong(format!("limits off the scale in {}", measure.unit));
        }
    }
    for role in [
        GearboxRole::Gear,
        GearboxRole::EngineSpeed,
        GearboxRole::Torque,
        GearboxRole::Oil,
    ] {
        let its = kind.readings.iter().filter(|one| one.role == role);
        if its.filter(|one| (1..=4).contains(&one.length)).count() != 1 {
            return wrong(format!("not one reading of {role:?}"));
        }
    }
    for lesson in &kind.lessons {
        let ranges = [
            lesson.revs.as_ref(),
            lesson.torque.as_ref(),
            lesson.speed.as_ref(),
        ];
        if !kind.clutches.iter().any(|one| one.name == lesson.clutch)
            || !(1..=HIGHEST_GEAR).contains(&lesson.gear)
            || !ranges.into_iter().flatten().all(is_range)
        {
            return wrong(format!("a lesson of {:?} cannot be", lesson.clutch));
        }
    }
    match is_range(&kind.oil) {
        true => Ok(()),
        false => wrong("the oil's temperature is no range".into()),
    }
}
