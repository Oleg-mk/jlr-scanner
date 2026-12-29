//! SDD's check of the mixture an engine burns, into the library's own form
//! (`ADR-0058`).
//!
//! What the check asks for, how the answers are written and the limits it
//! holds them against stand in programs of SDD's and in no table: the kinds of
//! answer are handed in as the library is to keep them. Which cars have the
//! check, and under what conditions, SDD's menus say. One of its programs is
//! for engines whose memories are parted in different ways, and picks among
//! them by the model-year and the engine: which has which is handed in too.

use crate::check_menu::{batch_of, json, started, OfCars, Stated};
use crate::routine_profile::{together, widest, written, MenuCondition};
use crate::ModelYearTimeline;
use knowledge::{
    FuelTrimCheck, FuelTrimGrid, FuelTrimKept, FuelTrimKind, FuelTrimLimit, FuelTrimMap,
    FuelTrimParts, FuelTrimRange, FuelTrimRevs, FuelTrimRole, FuelTrimRunning, FuelTrimSide,
    FuelTrimTold, FuelTrimWhere, IngestionBatch, KnowledgeError, SourceRecord, FUEL_TRIM_CLAIM,
    FUEL_TRIM_PARTS_CLAIM, FUEL_TRIM_PARTS_ID,
};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

pub const FUEL_TRIM_PARSER_ID: &str = "sdd-fuel-trim";
pub const FUEL_TRIM_PARSER_VERSION: &str = "1";

/// The programs a menu's item starts: two that ask an engine while it runs,
/// each with the kind it is for, and the one that reads the memory.
const RUNNING: [(&str, &str); 2] = [
    ("SA_FuelAdaptSingleBank", "ONE_ROW"),
    ("SA_FuelAdaptTwoBank", "TWO_ROWS"),
];
const MEMORY: &str = "SA_FuelAdaptionLinker";
const PROGRAMS: [&str; 3] = [RUNNING[0].0, RUNNING[1].0, MEMORY];

/// A memory is parted by no more loads than this, nor by more speeds.
const MOST_PARTS: u8 = 8;

/// The ways a car can meet an item of a menu in.
type Ways = Vec<BTreeSet<MenuCondition>>;

/// Which kind of memory some engines of a model-year have.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct FuelTrimMemory {
    pub program: String,
    pub marker: String,
    /// The engines it is for, each as `QUALIFIER=VALUE`; all that the menu
    /// offers the check for where none is named.
    #[serde(default)]
    pub engines: Vec<String>,
    /// [`FuelTrimKind::id`].
    pub kind: String,
}

/// The model-years whose menus have the check.
pub struct FuelTrimShelf {
    parts: FuelTrimParts,
    memories: Vec<FuelTrimMemory>,
    timeline: ModelYearTimeline,
    /// Programme, marker and kind -> the ways the check is offered.
    cars: BTreeMap<(String, String, String), Ways>,
}

impl FuelTrimShelf {
    pub fn new(
        parts: FuelTrimParts,
        memories: Vec<FuelTrimMemory>,
        timeline: ModelYearTimeline,
    ) -> Result<Self, KnowledgeError> {
        parts.kinds.iter().try_for_each(makes_sense)?;
        let described = |kind: &str| parts.kinds.iter().any(|one| one.id == kind);
        let named = memories.iter().map(|one| one.kind.as_str());
        let mut wanted = RUNNING.iter().map(|(_, kind)| *kind).chain(named);
        if let Some(kind) = wanted.find(|kind| !described(kind)) {
            return wrong(kind, "it is not described");
        }
        for side in [FuelTrimSide::Lean, FuelTrimSide::Rich] {
            for place in [
                FuelTrimWhere::Idle,
                FuelTrimWhere::Load,
                FuelTrimWhere::Everywhere,
            ] {
                let its = parts.causes.iter();
                let mut its = its.filter(|one| (one.side, one.place) == (side, place));
                let is_one = its.next().is_some_and(|one| !one.said.is_empty());
                if !is_one || its.next().is_some() {
                    return wrong("causes", &format!("not one list of {side:?} at {place:?}"));
                }
            }
        }
        Ok(Self {
            parts,
            memories,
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
        for item in started(menu, &PROGRAMS)? {
            let running = RUNNING.iter().find(|(name, _)| *name == item.program);
            let its = match running {
                Some((_, kind)) => vec![(kind.to_string(), item.ways)],
                None => self.of_its_memory(program, marker, &item.ways)?,
            };
            for (kind, ways) in its {
                self.cars
                    .entry((program.into(), marker.into(), kind))
                    .or_default()
                    .extend(ways);
            }
        }
        Ok(())
    }

    /// The kinds of memory this model-year has, each with the ways the menu
    /// offers the check to the engines that have it.
    fn of_its_memory(
        &self,
        program: &str,
        marker: &str,
        ways: &[BTreeSet<MenuCondition>],
    ) -> Result<Vec<(String, Ways)>, KnowledgeError> {
        let mut found = Vec::new();
        for memory in &self.memories {
            if memory.program != program || memory.marker != marker {
                continue;
            }
            let engines = match memory.engines.as_slice() {
                [] => vec![None],
                named => named
                    .iter()
                    .map(|one| engine(one).map(Some))
                    .collect::<Result<_, _>>()?,
            };
            let ways: Ways = ways
                .iter()
                .flat_map(|way| {
                    let with = |engine: &Option<MenuCondition>| together(way.iter().chain(engine));
                    engines.iter().filter_map(with)
                })
                .collect();
            if !ways.is_empty() {
                found.push((memory.kind.clone(), ways));
            }
        }
        match found.is_empty() {
            true => wrong(
                &format!("{program} {marker}"),
                "the menu reads its engines' memory, and which kind that is is not said",
            ),
            false => Ok(found),
        }
    }

    /// The kinds once, and a record for every model-year that has the check.
    pub fn batch(&self, source: &SourceRecord) -> Result<IngestionBatch, KnowledgeError> {
        let stated = Stated {
            parts_id: FUEL_TRIM_PARTS_ID,
            parts_claim: FUEL_TRIM_PARTS_CLAIM,
            claim: FUEL_TRIM_CLAIM,
            described: format!(
                "check of the mixture: {} kinds of answer, {} model-years",
                self.parts.kinds.len(),
                self.cars.len()
            ),
        };
        let cars = self.cars.iter().map(|((program, marker, kind), ways)| {
            Ok(OfCars {
                program,
                marker,
                kind,
                value: json(&FuelTrimCheck {
                    kind: kind.clone(),
                    when: written(&widest(ways.clone())),
                })?,
            })
        });
        batch_of(source, &self.timeline, stated, json(&self.parts)?, cars)
    }
}

fn wrong<T>(what: &str, why: &str) -> Result<T, KnowledgeError> {
    Err(KnowledgeError::Parse(format!(
        "the check of the mixture, {what}: {why}"
    )))
}

fn engine(named: &str) -> Result<MenuCondition, KnowledgeError> {
    match named.split_once('=') {
        Some((qualifier, value)) if !qualifier.is_empty() && !value.is_empty() => {
            Ok(MenuCondition {
                qualifier: qualifier.into(),
                value: value.into(),
                negated: false,
            })
        }
        _ => wrong(named, "no engine is named so"),
    }
}

/// Written down by hand, so held against itself before it is kept.
fn makes_sense(kind: &FuelTrimKind) -> Result<(), KnowledgeError> {
    let wrong = |why: &str| wrong(&kind.id, why);
    let is_told_once = |role: FuelTrimRole| {
        let its = kind.readings.iter().filter(|one| one.role == role);
        its.filter(|one| (1..=4).contains(&one.length)).count() == 1
    };
    if kind.id.is_empty() || kind.module.is_empty() || !is_limit(&kind.apart) {
        return wrong("no name, no module or no limit between the rows");
    }
    if !is_told_once(FuelTrimRole::EngineSpeed) || !is_told_once(FuelTrimRole::Coolant) {
        return wrong("the engine's speed or its temperature is not read");
    }
    match &kind.told {
        FuelTrimTold::Running(running) => {
            let FuelTrimRunning {
                rows, now, learned, ..
            } = running;
            let is_range = |range: &FuelTrimRange| range.min < 0.0 && 0.0 < range.max;
            if !is_told_once(FuelTrimRole::FuelLevel) || !is_told_once(FuelTrimRole::Loop) {
                return wrong("the tank or the loop is not read");
            }
            let has_rows = (1..=2).contains(&rows.len());
            match has_rows && running.in_hand != 0 && is_range(now) && is_range(learned) {
                true => Ok(()),
                false => wrong("no rows, no limits or no way to tell the loop"),
            }
        }
        FuelTrimTold::Kept(FuelTrimKept { before, after }) => {
            let rows = before.rows.len();
            let mut maps = std::iter::once(before).chain(after);
            match !after.is_empty() && maps.all(|map| map.rows.len() == rows && is_map(map)) {
                true => Ok(()),
                false => wrong("a memory cannot be parted so"),
            }
        }
    }
}

fn is_limit(limit: &FuelTrimLimit) -> bool {
    0.0 < limit.usual && limit.usual < limit.repair
}

fn is_map(map: &FuelTrimMap) -> bool {
    let is_grid = |grid: &FuelTrimGrid| {
        let answers = grid.identifiers.len();
        answers == 1 || answers == usize::from(map.loads)
    };
    let begins = match &map.revs {
        None => map.speeds,
        Some(FuelTrimRevs::Known(revs)) => revs.len() as u8,
        Some(FuelTrimRevs::Told { count, .. }) => *count,
    };
    let is_learned = map.learned.as_ref().map_or(true, |learned| {
        learned.rows.len() == map.rows.len()
            && learned.rows.iter().all(is_grid)
            && 0.0 < learned.shown_from
            && learned.shown_from < learned.sure_from
    });
    (1..=2).contains(&map.rows.len())
        && map.rows.iter().all(is_grid)
        && (1..=MOST_PARTS).contains(&map.loads)
        && (1..=MOST_PARTS).contains(&map.speeds)
        && (begins == map.speeds || begins + 1 == map.speeds)
        && 0.0 < map.nought
        && is_learned
        && is_limit(&map.limit)
}
