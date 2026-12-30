//! SDD's two checks of the fluid a diesel's exhaust is cleaned with, into the
//! library's own form (`ADR-0059`).
//!
//! What the checks ask for and the limits they hold the answers against stand
//! in two programs of SDD's: they are handed in as the library is to keep
//! them. What a tank holds at each height SDD has in a table of its own, by the
//! model and its year, and which cars have which check its menus say.

use crate::check_menu::{batch_of, json, started, OfCars, Started, Stated};
use crate::menu_item::attribute;
use crate::routine_profile::{qualifier_name, together, widest, written, MenuCondition};
use crate::ModelYearTimeline;
use knowledge::{
    AdBlueCheck, AdBlueExcept, AdBlueFlag, AdBlueOffered, AdBlueParts, AdBlueReading, AdBlueSays,
    AdBlueTank, IngestionBatch, KnowledgeError, SourceRecord, ADBLUE_CLAIM, ADBLUE_PARTS_CLAIM,
    ADBLUE_PARTS_ID,
};
use roxmltree::{Document, Node};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

pub const ADBLUE_PARSER_ID: &str = "sdd-adblue";
pub const ADBLUE_PARSER_VERSION: &str = "1";

/// The two programs, by how their names begin.
const LEVEL: &str = "SA_DEFLevelCheck";
const DRIVE: &str = "SA_SCRMonitor";

type Ways = Vec<BTreeSet<MenuCondition>>;
/// Programme and marker.
type ModelYear = (String, String);

/// The cars of a model-year that SDD's program turns away though its menu has
/// the item.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct AdBlueExcepted {
    pub program: String,
    pub marker: String,
    pub except: AdBlueExcept,
}

/// The model-years whose menus have the checks.
pub struct AdBlueShelf {
    parts: AdBlueParts,
    tanks: BTreeMap<ModelYear, Vec<AdBlueTank>>,
    excepted: Vec<AdBlueExcepted>,
    timeline: ModelYearTimeline,
    cars: BTreeMap<ModelYear, AdBlueCheck>,
}

impl AdBlueShelf {
    /// `table` is SDD's table of the tanks.
    pub fn new(
        parts: AdBlueParts,
        table: &str,
        excepted: Vec<AdBlueExcepted>,
        timeline: ModelYearTimeline,
    ) -> Result<Self, KnowledgeError> {
        makes_sense(&parts)?;
        Ok(Self {
            parts,
            tanks: tanks_of(table)?,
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
        let (levels, drives): (Vec<_>, Vec<_>) = started(menu, &[LEVEL, DRIVE])?
            .into_iter()
            .partition(|item| item.program == LEVEL);
        if levels.is_empty() {
            return match drives.is_empty() {
                true => Ok(()),
                false => wrong(
                    &format!("{program} {marker}"),
                    "the menu has the drive and does not check the level",
                ),
            };
        }
        let car = (program.to_string(), marker.to_string());
        let Some(tanks) = self.tanks.get(&car) else {
            return wrong(
                &format!("{program} {marker}"),
                "what its tank holds is not said",
            );
        };
        let mut excepted = self.excepted.iter();
        let excepted = excepted.find(|one| one.program == program && one.marker == marker);
        let check = AdBlueCheck {
            when: when_of(levels),
            drive: (!drives.is_empty()).then(|| AdBlueOffered {
                when: when_of(drives),
            }),
            tanks: tanks.clone(),
            except: excepted.map(|one| one.except.clone()),
        };
        self.cars.insert(car, check);
        Ok(())
    }

    /// The parts once, and a record for every model-year that has the checks.
    pub fn batch(&self, source: &SourceRecord) -> Result<IngestionBatch, KnowledgeError> {
        let stated = Stated {
            parts_id: ADBLUE_PARTS_ID,
            parts_claim: ADBLUE_PARTS_CLAIM,
            claim: ADBLUE_CLAIM,
            described: format!(
                "checks of the exhaust fluid: {} model-years",
                self.cars.len()
            ),
        };
        let cars = self.cars.iter().map(|((program, marker), check)| {
            Ok(OfCars {
                program,
                marker,
                kind: "adblue",
                value: json(check)?,
            })
        });
        batch_of(source, &self.timeline, stated, json(&self.parts)?, cars)
    }
}

fn wrong<T>(what: &str, why: &str) -> Result<T, KnowledgeError> {
    Err(KnowledgeError::Parse(format!(
        "the checks of the exhaust fluid, {what}: {why}"
    )))
}

fn when_of(items: Vec<Started>) -> Option<String> {
    let ways: Ways = items.into_iter().flat_map(|item| item.ways).collect();
    written(&widest(ways))
}

// ------------------------------------------------------- the table of tanks

/// The tanks of every model-year. The table has a car once for each of its
/// conditions: those with one tank are put together.
fn tanks_of(table: &str) -> Result<BTreeMap<ModelYear, Vec<AdBlueTank>>, KnowledgeError> {
    let document = Document::parse(table.trim_start_matches('\u{feff}'))
        .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
    let mut found: BTreeMap<ModelYear, Vec<(AdBlueTank, Ways)>> = BTreeMap::new();
    let cars = document.descendants();
    for car in cars.filter(|node| node.has_tag_name("Vehicle")) {
        let [program, marker] = ["model", "year"].map(|name| attribute(car, name).to_string());
        let tank = tank_of(car).ok_or_else(|| {
            KnowledgeError::Parse(format!("the tank of {program} {marker} cannot be read"))
        })?;
        let conditions = car.descendants().filter(|node| node.has_tag_name("qual"));
        let conditions: Vec<MenuCondition> = conditions
            .map(|one| MenuCondition {
                qualifier: qualifier_name(attribute(one, "type")),
                value: attribute(one, "value").to_string(),
                negated: false,
            })
            .collect();
        // A row that asks for two values of one thing is nobody's.
        let Some(way) = together(&conditions) else {
            continue;
        };
        let its = found.entry((program, marker)).or_default();
        match its.iter_mut().find(|(one, _)| *one == tank) {
            Some((_, ways)) => ways.push(way),
            None => its.push((tank, vec![way])),
        }
    }
    let whole = |(tank, ways): (AdBlueTank, Ways)| AdBlueTank {
        when: written(&widest(ways)),
        ..tank
    };
    let tanks = found.into_iter();
    Ok(tanks
        .map(|(car, its)| (car, its.into_iter().map(whole).collect()))
        .collect())
}

/// So many litres a table may end under what its tank holds full: one of SDD's
/// does by a hundredth.
const ROUNDED_BY: f64 = 0.05;

/// What the tank holds full and at each height: millilitres in the table, and
/// litres here.
fn tank_of(car: Node<'_, '_>) -> Option<AdBlueTank> {
    let litres = |text: &str| text.trim().parse::<f64>().ok().map(|ml| ml / 1000.0);
    let full = car.children().find(|node| node.has_tag_name("MAX"))?;
    let full = litres(full.text()?)?;
    let heights = car.descendants().filter(|node| node.has_tag_name("meas"));
    let heights = heights.map(|one| {
        let height = attribute(one, "mm").trim().parse::<f64>().ok()?;
        Some([height, litres(attribute(one, "capacity"))?])
    });
    let heights: Vec<[f64; 2]> = heights.collect::<Option<_>>()?;
    let rises = heights
        .windows(2)
        .all(|two| two[0][0] < two[1][0] && two[0][1] <= two[1][1]);
    let most = heights.last().map_or(0.0, |[_, most]| *most);
    let is_whole = heights.len() > 1 && rises && 0.0 < full && full <= most + ROUNDED_BY;
    is_whole.then_some(AdBlueTank {
        when: None,
        full,
        heights,
    })
}

// ------------------------------------------------ what was written by hand

/// Held against itself before it is kept.
fn makes_sense(parts: &AdBlueParts) -> Result<(), KnowledgeError> {
    let drive = &parts.drive;
    let is_told = |one: &&AdBlueReading| (1..=4).contains(&one.length) && one.scale > 0.0;
    let read = [&parts.level, &parts.fluid, &drive.catalyst, &drive.ammonia];
    if parts.module.is_empty() || !read.iter().all(is_told) {
        return wrong(
            "what is read",
            "no module, or a number of no length or scale",
        );
    }
    let is_flag = |one: &&AdBlueFlag| !one.is.is_empty();
    let flags = [
        &drive.pressure,
        &drive.sensors,
        &drive.ordinary,
        &drive.storing,
    ];
    if !flags.iter().all(is_flag) {
        return wrong("what is so or not", "nothing says it is");
    }
    if parts.settles_s == 0 || parts.short_by <= 0.0 || parts.over_by <= 0.0 {
        return wrong("the level", "no time to settle, or no room round full");
    }
    let rises = drive.stored.windows(2).all(|two| two[0].to < two[1].to);
    let is_range = drive.stored.iter().all(|one| one.min < one.max);
    let last = drive.stored.last().map_or(0.0, |one| one.to);
    let is_wanted = drive.wanted.min < drive.wanted.max && drive.wanted.max <= last;
    if !rises || !is_range || !is_wanted || drive.warm_from >= drive.wanted.min {
        return wrong("the drive", "its limits do not go together");
    }
    if drive.minutes == 0 {
        return wrong("the drive", "the ammonia is taken in in no time");
    }
    let is_code = |code: &str| {
        code.len() == 5
            && code.starts_with(['P', 'C', 'B', 'U'])
            && u16::from_str_radix(&code[1..], 16).is_ok()
    };
    if let Some(one) = parts.codes.iter().find(|one| !is_code(&one.code)) {
        return wrong(&one.code, "no fault code is written so");
    }
    let mut says = parts.codes.iter().map(|one| one.says);
    match says.any(|one| one == AdBlueSays::Warning) {
        true => Ok(()),
        false => wrong("the codes", "none of them is the warning the drive is for"),
    }
}
