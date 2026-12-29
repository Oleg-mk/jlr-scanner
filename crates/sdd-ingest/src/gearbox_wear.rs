//! SDD's check of the older six-speed gearbox for wear, into the library's own
//! form (`ADR-0057`, amended on 2026-12-29).
//!
//! What the check asks for, and the pressure it takes for a worn bush, stand
//! in a program of SDD's: the kind of gearbox is handed in as the library is
//! to keep it, and with it the drive that teaches its clutches, as SDD's page
//! has it where a menu says nothing else. The menus say which cars have the
//! check. They have an item for the drive too, for each of the engines, and it
//! says what torque teaches each clutch, whether one is taught by the brake,
//! and where the module tells how warm its oil is.

use crate::check_menu::{batch_of, json, started, OfCars, Started, Stated};
use crate::gearbox::makes_sense;
use crate::routine_profile::{widest, written, MenuCondition};
use crate::ModelYearTimeline;
use knowledge::{
    GearboxDrive, GearboxKind, GearboxLesson, GearboxParts, GearboxRange, GearboxWay,
    GearboxWearCheck, IngestionBatch, KnowledgeError, SourceRecord, GEARBOX_WEAR_CLAIM,
    GEARBOX_WEAR_PARTS_CLAIM, GEARBOX_WEAR_PARTS_ID,
};
use std::collections::{BTreeMap, BTreeSet};

pub const GEARBOX_WEAR_PARSER_ID: &str = "sdd-gearbox-wear";
pub const GEARBOX_WEAR_PARSER_VERSION: &str = "1";

/// The two programs, by how their names begin.
const CHECK: &str = "SA_ZFLeadFreeBushWear";
const DRIVE: &str = "GA_ZF_TX_Adapt";

/// What an item sets for the drive: in what order the clutches are taught, the
/// torque that teaches them, and where the oil's temperature is told. Of the
/// torque and of the shift there is one for each clutch too.
const ORDER: &str = "CLUTCH_ORDER";
const TORQUE_FROM: &str = "ZF_TCM_TORQUE_LIMIT_MIN";
const TORQUE_TO: &str = "ZF_TCM_TORQUE_LIMIT_MAX";
const OIL: &str = "TX_TEMP";

type Settings = [BTreeMap<String, String>];
type Ways = Vec<BTreeSet<MenuCondition>>;

/// The model-years whose menus have the check.
pub struct GearboxWearShelf {
    kind: GearboxKind,
    /// The drive as SDD's page has it by itself.
    lessons: Vec<GearboxLesson>,
    timeline: ModelYearTimeline,
    /// Programme and marker -> what its menu says.
    cars: BTreeMap<(String, String), GearboxWearCheck>,
}

impl GearboxWearShelf {
    pub fn new(mut kind: GearboxKind, timeline: ModelYearTimeline) -> Result<Self, KnowledgeError> {
        makes_sense(&kind)?;
        if kind.wear.is_none() || kind.lessons.is_empty() {
            return Err(KnowledgeError::Parse(format!(
                "the gearbox of the kind {:?} is checked for no wear, or taught by no drive",
                kind.id
            )));
        }
        // Of a car whose menu has no drive none is known.
        let lessons = std::mem::take(&mut kind.lessons);
        Ok(Self {
            kind,
            lessons,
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
        let items = started(menu, &[CHECK, DRIVE])?;
        let (checks, drives): (Vec<_>, Vec<_>) =
            items.into_iter().partition(|item| item.program == CHECK);
        if checks.is_empty() {
            return Ok(());
        }
        let order: String = self.lessons.iter().map(|one| &*one.clutch).collect();
        let is_anothers = |drive: &Started| {
            let mut orders = drive.settings.iter().filter_map(|set| set.get(ORDER));
            orders.any(|its| *its != order)
        };
        let (others, own): (Vec<_>, Vec<_>) = drives.into_iter().partition(is_anothers);
        let drives = own.iter().map(|item| {
            self.drive(item).map_err(|why| {
                KnowledgeError::Parse(format!("the drive of {program} {marker}: {why}"))
            })
        });
        let drives = drives.collect::<Result<_, _>>()?;
        let except = ways_of(others);
        // Another's drive on every car: none of them has this gearbox.
        if except.iter().any(BTreeSet::is_empty) {
            return Ok(());
        }
        let check = GearboxWearCheck {
            kind: self.kind.id.clone(),
            when: written(&ways_of(checks)),
            except: written(&except).filter(|ways| !ways.is_empty()),
            drives,
        };
        self.cars.insert((program.into(), marker.into()), check);
        Ok(())
    }

    fn drive(&self, item: &Started) -> Result<GearboxDrive, String> {
        let settings = item.settings.as_slice();
        let mut lessons = self.lessons.clone();
        for lesson in &mut lessons {
            if let Some(label) = said(settings, &format!("CLUTCH_{}_LABEL", lesson.clutch))? {
                (lesson.way, lesson.gear) =
                    way_of(label).ok_or_else(|| format!("{label:?} is no shift"))?;
            }
            // The foot is off the pedal where the car rolls or is braked.
            lesson.torque = match lesson.way {
                GearboxWay::ShiftUp => torque_of(settings, &lesson.clutch)?.or(lesson.torque),
                _ => None,
            };
        }
        let oil = said(settings, OIL)?.map(|name| {
            let identifier = name
                .strip_prefix(OIL)
                .and_then(|name| name.strip_prefix('_'));
            let identifier = identifier.and_then(|digits| u16::from_str_radix(digits, 16).ok());
            identifier.ok_or_else(|| format!("{name:?} is no place to ask for the oil"))
        });
        Ok(GearboxDrive {
            when: written(&widest(item.ways.clone())),
            oil: oil.transpose()?,
            lessons,
        })
    }

    /// The kind once, and a record for every model-year that has the check.
    pub fn batch(&self, source: &SourceRecord) -> Result<IngestionBatch, KnowledgeError> {
        let stated = Stated {
            parts_id: GEARBOX_WEAR_PARTS_ID,
            parts_claim: GEARBOX_WEAR_PARTS_CLAIM,
            claim: GEARBOX_WEAR_CLAIM,
            described: format!(
                "check of the older gearbox for wear: {} model-years",
                self.cars.len()
            ),
        };
        let parts = GearboxParts {
            kinds: vec![self.kind.clone()],
        };
        let cars = self.cars.iter().map(|((program, marker), check)| {
            Ok(OfCars {
                program,
                marker,
                kind: &check.kind,
                value: json(check)?,
            })
        });
        batch_of(source, &self.timeline, stated, json(&parts)?, cars)
    }
}

fn ways_of(items: Vec<Started>) -> Ways {
    widest(items.into_iter().flat_map(|item| item.ways).collect())
}

/// What the item sets under this name, where it sets one thing.
fn said<'a>(settings: &'a Settings, name: &str) -> Result<Option<&'a str>, String> {
    let its: BTreeSet<&str> = settings
        .iter()
        .filter_map(|set| set.get(name).map(String::as_str))
        .collect();
    match its.len() {
        0 | 1 => Ok(its.into_iter().next()),
        _ => Err(format!("{name} is set to {its:?}")),
    }
}

/// `1 >> 2`, `5 >> 4 Coast`, `5 >> Brake (Hold Brake 10s)`: how the clutch is
/// taught, and out of which gear.
fn way_of(label: &str) -> Option<(GearboxWay, u8)> {
    let (from, to) = label.split_once(">>")?;
    let from: u8 = from.trim().parse().ok()?;
    let to = to.split_whitespace().next()?;
    let way = match to.parse::<u8>() {
        Ok(to) if to == from + 1 => GearboxWay::ShiftUp,
        Ok(to) if to + 1 == from => GearboxWay::RollDown,
        Err(_) if to.eq_ignore_ascii_case("brake") => GearboxWay::Brake,
        _ => return None,
    };
    Some((way, from))
}

/// The torque that teaches this clutch. Where the item sets it twice, for two
/// versions of the module, what is right for both.
fn torque_of(settings: &Settings, clutch: &str) -> Result<Option<GearboxRange>, String> {
    let mut torque: Option<GearboxRange> = None;
    for set in settings {
        let of = |name: &str| {
            set.get(&format!("{name}_{clutch}"))
                .or_else(|| set.get(name))
        };
        let (Some(from), Some(to)) = (of(TORQUE_FROM), of(TORQUE_TO)) else {
            continue;
        };
        let number = |text: &str| {
            text.parse::<f64>()
                .map_err(|_| format!("{text:?} is no torque"))
        };
        let (min, max) = (number(from)?, number(to)?);
        let both = torque.map_or(GearboxRange { min, max }, |one| GearboxRange {
            min: one.min.max(min),
            max: one.max.min(max),
        });
        if both.min >= both.max {
            return Err(format!("no torque is right for {clutch}"));
        }
        torque = Some(both);
    }
    Ok(torque)
}
