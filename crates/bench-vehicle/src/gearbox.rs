//! The automatic gearbox of the bench's car for SDD's check of what it has
//! learned (`ADR-0057`).
//!
//! A sound one is within the limits and has learned all it must. A worn one
//! has a clutch that takes longer to fill than it may. One that is still
//! learning is driven until it has: its driver has the revs too high at first
//! and then gives too little gas, and from there does what the check says, so
//! that all of it is seen in about a minute. The drive goes by its own clock,
//! from the first time the module is asked how often it has learned.
//!
//! An older gearbox, which SDD checks for the wear of a bush, is checked with
//! the engine at rest. Its worn one has the pressure of that clutch past the
//! limit and the codes the maker names beside it.

use crate::BenchGearbox;
use app_contracts::VehicleContextInput;
use diagnostic_session::gearbox::{
    next_lessons, GearboxClutch, GearboxKind, GearboxLesson, GearboxMeasured, GearboxOffer,
    GearboxPlace, GearboxRole, GearboxWay,
};
use diagnostic_session::KnowledgeLibrary;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// A check that asks for nothing for so long is over: the next one finds the
/// car standing again.
const OVER_AFTER: Duration = Duration::from_secs(5);

/// What the clutches A to E have learned: the time, how often, the pressure,
/// how often.
const LEARNED: [[i32; 4]; 5] = [
    [12, 9, -60, 7],
    [-4, 11, 35, 9],
    [18, 8, -120, 12],
    [7, 10, 20, 8],
    [61, 12, 145, 10],
];
/// The same of a clutch that is worn.
const WORN: [i32; 4] = [118, 21, 310, 17];

/// And of the older gearbox, which keeps the pressure alone: a sound one, and
/// one that has still to learn.
const LEARNED_BEFORE: [[i32; 4]; 5] = [
    [0, 0, -35, 148],
    [0, 0, 60, 212],
    [0, 0, -110, 305],
    [0, 0, 25, 97],
    [0, 0, 145, 176],
];
const YOUNG_BEFORE: [[i32; 4]; 5] = [
    [0, 0, -20, 1],
    [0, 0, 45, 4],
    [0, 0, -70, 5],
    [0, 0, 15, 1],
    [0, 0, 60, 2],
];
const WORN_BEFORE: [i32; 4] = [0, 0, 520, 187];
/// P0734 and P2704: the fourth gear's ratio, and the time the clutch takes.
const CODES_OF_THE_WEAR: [[u8; 3]; 2] = [[0x07, 0x34, 0x00], [0x27, 0x04, 0x00]];

const IDLE_REVS: f64 = 706.0;
const IDLE_TORQUE: f64 = 17.0;
const OIL: f64 = 81.0;
const COLD_OIL: f64 = 31.0;
/// So long the car stands with the brake held before the clutch has learned,
/// and so long after it: a little more than is asked for.
const HELD_TO_LEARN: f64 = 8.0;
const HELD_AFTER: f64 = 3.5;
const DRIVING_REVS: f64 = 1_500.0;
const DRIVING_TORQUE: f64 = 90.0;
/// So many times the lever goes to and fro.
const LEVER_MOVES: usize = 5;

/// How the car goes until a moment of its drive, and what a clutch has learned
/// by then.
struct Leg {
    until: f64,
    place: u8,
    revs: f64,
    torque: f64,
    taught: Option<(GearboxMeasured, String)>,
}

struct Trip {
    began: Instant,
    asked: Instant,
}

pub(crate) struct Gearbox {
    ecu_family: String,
    /// The engine's module, where the revs are asked from it.
    other_family: Option<String>,
    kind: GearboxKind,
    oil: f64,
    codes: &'static [[u8; 3]],
    /// By the clutch's name, in the order of [`LEARNED`].
    learned: BTreeMap<String, [i32; 4]>,
    legs: Vec<Leg>,
    trip: Option<Trip>,
}

impl Gearbox {
    /// None where SDD has no such check for the car.
    pub fn of(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        vin: &str,
        configuration: Option<&BTreeMap<String, String>>,
        state: BenchGearbox,
    ) -> Option<Self> {
        let GearboxOffer::Ready(its) = library.gearbox(input, Some(vin), configuration) else {
            return None;
        };
        let kind = its.kind;
        let is_older = kind.wear.is_some();
        let numbers = match (is_older, state) {
            (false, _) => LEARNED,
            (true, BenchGearbox::Learning) => YOUNG_BEFORE,
            (true, _) => LEARNED_BEFORE,
        };
        let clutches = kind.clutches.iter();
        let mut learned: BTreeMap<String, [i32; 4]> = clutches
            .map(|one| {
                let place = usize::from(one.at / 2) % numbers.len();
                (one.name.clone(), numbers[place])
            })
            .collect();
        let mut codes: &[[u8; 3]] = &[];
        if state == BenchGearbox::Worn {
            if let Some(last) = learned.values_mut().last() {
                *last = if is_older { WORN_BEFORE } else { WORN };
            }
            codes = if is_older { &CODES_OF_THE_WEAR } else { &[] };
        }
        let mut road = Road::new(&kind);
        if state == BenchGearbox::Learning {
            if !is_older {
                forget(&kind, &mut learned);
            }
            road.drive(learned.clone());
        }
        // An older one is checked with the engine at rest, and cold.
        let is_at_rest = is_older && state != BenchGearbox::Learning;
        let legs = road.stand(!is_at_rest);
        Some(Self {
            ecu_family: its.ecu_family,
            other_family: its.other_family,
            kind,
            oil: if is_at_rest { COLD_OIL } else { OIL },
            codes,
            learned,
            legs,
            trip: None,
        })
    }

    /// The codes its module keeps because of what is wrong with it.
    pub fn codes_of(&self, family: &str) -> &'static [[u8; 3]] {
        match family == self.ecu_family {
            true => self.codes,
            false => &[],
        }
    }

    /// What the module gives for this identifier; nothing where it is none of
    /// the check's.
    pub fn answer(&mut self, family: &str, identifier: u16, now: Instant) -> Option<Vec<u8>> {
        let is_its_own = family == self.ecu_family;
        if !is_its_own && self.other_family.as_deref() != Some(family) {
            return None;
        }
        let kind = &self.kind;
        let trip = self
            .trip
            .take()
            .filter(|trip| now.duration_since(trip.asked) < OVER_AFTER);
        let time = kind.time.as_ref();
        let counts = [time.map(|one| one.learned), Some(kind.pressure.learned)];
        self.trip = match is_its_own && counts.contains(&Some(identifier)) {
            true => Some(Trip {
                began: trip.map_or(now, |trip| trip.began),
                asked: now,
            }),
            false => trip,
        };
        let since = self.trip.as_ref();
        let since = since.map_or(0.0, |trip| now.duration_since(trip.began).as_secs_f64());
        // Another's module is this gearbox's to speak for while it is checked.
        if !is_its_own && self.trip.is_none() {
            return None;
        }
        let columns = [
            time.map(|one| one.identifier),
            time.map(|one| one.learned),
            Some(kind.pressure.identifier),
            Some(kind.pressure.learned),
        ];
        let column = columns.iter().position(|one| *one == Some(identifier));
        if let Some(column) = column.filter(|_| is_its_own) {
            return Some(self.table(column, since));
        }
        let reading = kind
            .readings
            .iter()
            .find(|one| one.identifier == identifier && one.module.is_none() == is_its_own)?;
        let leg = self.legs.iter().find(|leg| since < leg.until)?;
        let value = match reading.role {
            GearboxRole::Gear => f64::from(leg.place),
            GearboxRole::EngineSpeed if leg.revs > 0.0 => leg.revs + 14.0 * (since * 2.1).sin(),
            GearboxRole::Torque if leg.revs > 0.0 => leg.torque + 2.0 * (since * 1.3).sin(),
            GearboxRole::EngineSpeed | GearboxRole::Torque => 0.0,
            GearboxRole::Oil => self.oil,
        };
        let counts = ((value - reading.offset) / reading.scale).round() as i64;
        let length = usize::from(reading.length).clamp(1, 8);
        Some(counts.to_be_bytes()[8 - length..].to_vec())
    }

    /// One number of every clutch, each two bytes at its own place.
    fn table(&self, column: usize, since: f64) -> Vec<u8> {
        let end = |clutch: &GearboxClutch| usize::from(clutch.at) + 2;
        let length = self.kind.clutches.iter().map(end).max();
        let mut answer = vec![0; length.unwrap_or_default()];
        for clutch in &self.kind.clutches {
            let is_so = |leg: &&Leg| {
                leg.until <= since
                    && leg.taught.as_ref().is_some_and(|(measure, name)| {
                        count_of(*measure) == column && *name == clutch.name
                    })
            };
            let taught = self.legs.iter().filter(is_so).count() as i32;
            let number = self.learned[&clutch.name][column] + taught;
            let at = usize::from(clutch.at);
            answer[at..at + 2].copy_from_slice(&(number as i16).to_be_bytes());
        }
        answer
    }
}

/// Where in [`LEARNED`] it stands how often this was learned.
fn count_of(measure: GearboxMeasured) -> usize {
    match measure {
        GearboxMeasured::Time => 1,
        GearboxMeasured::Pressure => 3,
    }
}

/// The clutches its first gear teaches have the time to learn yet, one that is
/// taught gear by gear some of it, and of the pressure the first shift up and
/// the one down want one more.
fn forget(kind: &GearboxKind, learned: &mut BTreeMap<String, [i32; 4]>) {
    let enough = i32::from(kind.learned_from);
    let first = next_lessons(kind, |_, _| Some(0));
    let mut left: Vec<(&GearboxLesson, i32)> = Vec::new();
    for (place, lesson) in first.into_iter().enumerate() {
        left.push((lesson, (1 - place as i32).max(0)));
    }
    for way in [
        GearboxWay::HoldAndLeave,
        GearboxWay::ShiftUp,
        GearboxWay::RollDown,
    ] {
        let lesson = kind.lessons.iter().find(|one| one.way == way);
        let has = match way {
            GearboxWay::HoldAndLeave => enough - 2,
            _ => enough - 1,
        };
        left.extend(lesson.map(|lesson| (lesson, has)));
    }
    for (lesson, times) in left {
        if let Some(its) = learned.get_mut(&lesson.clutch) {
            its[count_of(lesson.measure)] = times;
        }
    }
}

/// The drive as it is put together, leg by leg.
struct Road<'a> {
    kind: &'a GearboxKind,
    legs: Vec<Leg>,
    at: f64,
    gear: u8,
}

impl<'a> Road<'a> {
    fn new(kind: &'a GearboxKind) -> Self {
        Self {
            kind,
            legs: Vec::new(),
            at: 0.0,
            gear: 1,
        }
    }

    fn go(&mut self, seconds: f64, place: u8, revs: f64, torque: f64) {
        self.at += seconds;
        self.legs.push(Leg {
            until: self.at,
            place,
            revs,
            torque,
            taught: None,
        });
    }

    /// What the leg just driven has taught.
    fn teach(&mut self, lesson: &GearboxLesson, learned: &mut BTreeMap<String, [i32; 4]>) {
        if let Some(leg) = self.legs.last_mut() {
            leg.taught = Some((lesson.measure, lesson.clutch.clone()));
        }
        if let Some(its) = learned.get_mut(&lesson.clutch) {
            its[count_of(lesson.measure)] += 1;
        }
    }

    fn lever(&self, name: &str) -> u8 {
        let is_it = |place: &&GearboxPlace| place.name.as_deref() == Some(name);
        let place = self.kind.places.iter().find(is_it);
        place.map_or(0, |place| place.code)
    }

    /// From here on it stands, its engine running or not.
    fn stand(mut self, runs: bool) -> Vec<Leg> {
        let place = self.lever("P");
        let [revs, torque] = if runs {
            [IDLE_REVS, IDLE_TORQUE]
        } else {
            [0.0; 2]
        };
        self.go(f64::INFINITY, place, revs, torque);
        self.legs
    }

    fn drive(&mut self, mut learned: BTreeMap<String, [i32; 4]>) {
        let kind = self.kind;
        let place = self.lever("P");
        self.go(2.5, place, IDLE_REVS, IDLE_TORQUE);
        if kind.on_the_spot {
            for to in ["D", "R"] {
                for name in ["N", to].repeat(LEVER_MOVES) {
                    let place = self.lever(name);
                    self.go(0.9, place, IDLE_REVS, IDLE_TORQUE);
                }
            }
        }
        let mut is_first = true;
        let mut before = None;
        loop {
            let lessons = next_lessons(kind, |clutch, measure| {
                learned.get(clutch).map(|its| its[count_of(measure)])
            });
            // The driver goes on as he was until he is told of the next.
            let next = lessons.first().map(|one| (one.way, one.gear));
            if before.is_some() && before != next {
                self.go(1.6, self.gear, DRIVING_REVS, DRIVING_TORQUE);
            }
            before = next;
            let Some(first) = lessons.first() else { return };
            match first.way {
                GearboxWay::Hold | GearboxWay::HoldAndLeave => {
                    self.hold(&lessons, is_first, &mut learned);
                    is_first = false;
                }
                GearboxWay::ShiftUp | GearboxWay::RollDown | GearboxWay::Brake => {
                    self.up_and_down(&lessons, &mut learned);
                }
            }
        }
    }

    fn climb_to(&mut self, gear: u8) {
        while self.gear != gear {
            self.go(0.8, self.gear, DRIVING_REVS, DRIVING_TORQUE);
            self.gear = match self.gear < gear {
                true => self.gear + 1,
                false => self.gear - 1,
            };
        }
    }

    /// One gear held until it has taught every clutch once more. The driver
    /// has to find the revs and the gas for it the first time.
    fn hold(
        &mut self,
        lessons: &[&GearboxLesson],
        is_first: bool,
        learned: &mut BTreeMap<String, [i32; 4]>,
    ) {
        let first = lessons[0];
        self.climb_to(first.gear);
        let limits = first.revs;
        let revs = limits.map_or(DRIVING_REVS, |one| DRIVING_REVS.clamp(one.min, one.max));
        let highest = limits.map_or(DRIVING_REVS, |one| one.max);
        let torque = first.torque.map_or(DRIVING_TORQUE, |one| {
            DRIVING_TORQUE.clamp(one.min + 5.0, one.max - 5.0)
        });
        if is_first {
            self.go(3.5, first.gear, highest + 420.0, torque);
            self.go(
                2.5,
                first.gear,
                revs,
                first.torque.map_or(torque, |one| one.min * 0.4),
            );
        }
        for lesson in lessons {
            self.go(2.2, first.gear, revs, torque);
            self.teach(lesson, learned);
            if lesson.way == GearboxWay::HoldAndLeave {
                self.go(2.0, first.gear, revs, torque);
                self.go(1.6, first.gear + 1, revs, torque);
            }
        }
    }

    /// From rest up through the gears, down again rolling, and to rest with the
    /// brake where that teaches.
    fn up_and_down(
        &mut self,
        lessons: &[&GearboxLesson],
        learned: &mut BTreeMap<String, [i32; 4]>,
    ) {
        let of = |way: GearboxWay, gear: u8| {
            let mut its = lessons.iter();
            its.find(|one| one.way == way && one.gear == gear).copied()
        };
        let top = lessons.iter().map(|one| one.gear).max().unwrap_or_default() + 1;
        let top = self.kind.top.map_or(top, |highest| top.min(highest));
        while self.gear > 1 {
            self.go(0.6, self.gear, 900.0, -14.0);
            self.gear -= 1;
        }
        self.go(2.5, 1, IDLE_REVS, IDLE_TORQUE);
        for gear in 1..top {
            let lesson = of(GearboxWay::ShiftUp, gear);
            let torque = lesson.and_then(|one| one.torque);
            let torque = torque.map_or(DRIVING_TORQUE, |one| (one.min + one.max) / 2.0);
            self.go(1.3, gear, DRIVING_REVS, torque);
            if let Some(lesson) = lesson {
                self.teach(lesson, learned);
            }
        }
        self.gear = top;
        let rolled = |one: &&&GearboxLesson| one.way == GearboxWay::RollDown;
        if let Some(down_to) = lessons.iter().filter(rolled).map(|one| one.gear - 1).min() {
            while self.gear > down_to {
                self.go(1.5, self.gear, 1_150.0, -8.0);
                if let Some(lesson) = of(GearboxWay::RollDown, self.gear) {
                    self.teach(lesson, learned);
                }
                self.gear -= 1;
            }
            self.go(1.0, self.gear, 1_050.0, 20.0);
        }
        let braked = |one: &&&GearboxLesson| one.way == GearboxWay::Brake;
        let mut braked: Vec<_> = lessons.iter().filter(braked).collect();
        // The last of them learns while it stands, another on the way there.
        let Some(at_rest) = braked.pop() else { return };
        while self.gear > 1 {
            self.go(0.8, self.gear, 900.0, -14.0);
            if let Some(lesson) = braked.pop() {
                self.teach(lesson, learned);
            }
            self.gear -= 1;
        }
        self.go(HELD_TO_LEARN, 1, IDLE_REVS, IDLE_TORQUE);
        self.teach(at_rest, learned);
        self.go(HELD_AFTER, 1, IDLE_REVS, IDLE_TORQUE);
    }
}
