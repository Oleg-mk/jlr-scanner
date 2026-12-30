//! The tank of exhaust fluid of the bench's car and the catalyst it is for,
//! for SDD's two checks of them (`ADR-0059`).
//!
//! A sound car has room for some more of the fluid, and its engine has tried
//! the catalyst long ago. One that warns has enough of it, and wants to be
//! driven: its driver starts the engine, lets the exhaust get warm, drives too
//! fast for a while and comes back to where it is right, so that all of it is
//! seen in a little over a minute. The drive goes by a clock of its own, from
//! the first time the module is asked how warm the catalyst is. A tank that is
//! filled too far shows its sensor nothing.

use crate::kept::Kept;
use crate::BenchAdBlue;
use app_contracts::VehicleContextInput;
use diagnostic_session::adblue::{AdBlueFlag, AdBlueOffer, AdBlueReading, AdBlueSays, CarAdBlue};
use diagnostic_session::KnowledgeLibrary;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// A check that asks for nothing for so long is over: the next one finds the
/// car standing again.
const OVER_AFTER: Duration = Duration::from_secs(5);

/// How much of the tank a sound car has in it, and how many litres one that
/// warns is short of a full one.
const IN_A_SOUND_ONE: f64 = 0.63;
const SHORT_OF_FULL: f64 = 0.8;
/// How warm the fluid is, in °C.
const FLUID: f64 = 16.0;

/// From when on after the first question the catalyst is so warm, in °C, and
/// holds so much ammonia, in grams to a litre: from one to the next it goes
/// evenly.
const ROAD: [(f64, [f64; 2]); 13] = [
    (0.0, [19.0, 3.35]),
    (6.0, [19.0, 3.35]),
    (12.0, [88.0, 3.34]),
    (17.0, [150.0, 3.3]),
    (22.0, [206.0, 3.1]),
    (26.0, [224.0, 2.9]),
    (32.0, [238.0, 2.6]),
    (38.0, [266.0, 2.41]),
    (43.0, [300.0, 2.1]),
    (46.0, [318.0, 1.9]),
    (51.0, [318.0, 1.9]),
    (56.0, [284.0, 2.16]),
    (60.0, [264.0, 2.4]),
];
/// The engine's speed on it.
const REVS: [(f64, f64); 5] = [
    (0.0, 0.0),
    (4.0, 760.0),
    (12.0, 1_540.0),
    (38.0, 2_180.0),
    (51.0, 1_460.0),
];
/// When the fluid has come under pressure, when the sensors have warmed up,
/// when the ammonia is taken in, and when the engine has tried the catalyst.
const PRESSURE: f64 = 17.0;
const SENSORS: f64 = 24.0;
const STORING: f64 = 63.0;
const TRIED: f64 = 78.0;

/// What a diesel's own trials are by the standard: those it has, and the bit
/// of this catalyst's while it is still open.
const ITS_TRIALS: [u8; 2] = [0x0E, 0xEB];
const OF_THE_CATALYST: u8 = 0x02;
const SINCE_CLEARED: u8 = 0x01;
const ENGINE_SPEED: u8 = 0x0C;
const IN_THIS_DRIVE: u8 = 0x41;

struct Trip {
    began: Instant,
    asked: Instant,
}

pub(crate) struct Exhaust {
    its: CarAdBlue,
    state: BenchAdBlue,
    /// How long each of its answers is.
    lengths: BTreeMap<u16, usize>,
    /// How high the fluid stands, as its sensor has it.
    height: f64,
    /// The engine has tried the catalyst since its codes were cleared, and in
    /// this drive.
    since_cleared: bool,
    in_this_drive: bool,
    /// It was good: the warning is not in force any more.
    is_good: bool,
    trip: Option<Trip>,
}

impl Exhaust {
    /// None where SDD has no such check for the car.
    pub fn of(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        vin: &str,
        configuration: Option<&BTreeMap<String, String>>,
        state: BenchAdBlue,
    ) -> Option<Self> {
        let AdBlueOffer::Ready(its) = library.adblue(input, Some(vin), configuration) else {
            return None;
        };
        let parts = &its.parts;
        let drive = &parts.drive;
        let mut lengths = BTreeMap::new();
        let mut reaches = |identifier: u16, end: usize| {
            let length: &mut usize = lengths.entry(identifier).or_default();
            *length = end.max(*length);
        };
        for reading in [&parts.level, &parts.fluid, &drive.catalyst, &drive.ammonia] {
            let end = usize::from(reading.at) + usize::from(reading.length);
            reaches(reading.identifier, end);
        }
        for flag in flags(&its) {
            reaches(flag.identifier, usize::from(flag.at) + flag.is.len());
        }
        let litres = match state {
            BenchAdBlue::Sound => its.tank.full * IN_A_SOUND_ONE,
            BenchAdBlue::Warns => its.tank.full - SHORT_OF_FULL,
            BenchAdBlue::Overfull => 0.0,
        };
        let height = match litres > 0.0 {
            true => height_of(&its, litres),
            false => parts.level.offset,
        };
        Some(Self {
            state,
            lengths,
            height,
            since_cleared: true,
            in_this_drive: false,
            is_good: state != BenchAdBlue::Warns,
            trip: None,
            its: *its,
        })
    }

    /// Whether this is the module the check asks.
    pub fn is_of(&self, family: &str) -> bool {
        family == self.its.ecu_family
    }

    /// Whether a fault its module keeps by chance says something of the exhaust
    /// too. A car that is to show one trouble of it has no other.
    pub fn clashes_with(&self, fault: [u8; 3]) -> bool {
        let is_it = |code: &str| on_the_wire(code).is_some_and(|its| its[..2] == fault[..2]);
        self.state != BenchAdBlue::Sound && self.its.parts.codes.iter().any(|one| is_it(&one.code))
    }

    /// The warning its module keeps, where it warns.
    pub fn codes(&self) -> Vec<[u8; 3]> {
        let warnings = self.its.parts.codes.iter();
        let mut warnings = warnings.filter(|one| one.says == AdBlueSays::Warning);
        match self.state {
            BenchAdBlue::Warns => warnings
                .find_map(|one| on_the_wire(&one.code))
                .into_iter()
                .collect(),
            BenchAdBlue::Sound | BenchAdBlue::Overfull => Vec::new(),
        }
    }

    /// Where the drive has got to by now, and what the module says of the
    /// warning.
    pub fn settle(&mut self, kept: &mut Kept, now: Instant) {
        let is_over = |trip: &Trip| now.duration_since(trip.asked) >= OVER_AFTER;
        if self.trip.as_ref().is_some_and(is_over) {
            self.trip = None;
            self.in_this_drive = false;
        }
        if self.since(now).is_some_and(|since| since >= TRIED) {
            self.since_cleared = true;
            self.in_this_drive = true;
            self.is_good = true;
        }
        for code in self.codes() {
            kept.is_known_to(code, !self.is_good);
        }
    }

    /// Its codes were cleared, and with them what the engine has tried.
    pub fn forget(&mut self) {
        self.since_cleared = false;
        self.in_this_drive = false;
    }

    fn since(&self, now: Instant) -> Option<f64> {
        let trip = self.trip.as_ref()?;
        Some(now.duration_since(trip.began).as_secs_f64())
    }

    /// What the module gives for this identifier now; nothing where it is none
    /// of the check's.
    pub fn answer(&mut self, family: &str, identifier: u16, now: Instant) -> Option<Vec<u8>> {
        if !self.is_of(family) {
            return None;
        }
        let mut answer = vec![0; *self.lengths.get(&identifier)?];
        let drive = &self.its.parts.drive;
        if identifier == drive.catalyst.identifier {
            let began = self.trip.as_ref().map_or(now, |trip| trip.began);
            self.trip = Some(Trip { began, asked: now });
        }
        let since = self.since(now).unwrap_or_default();
        let parts = &self.its.parts;
        let [warm, ammonia] = [0, 1].map(|which| on_the_road(since, which));
        // Nought stands for nothing measured, and is not written.
        for (reading, value) in [
            (&parts.level, self.height),
            (&parts.fluid, FLUID),
            (&parts.drive.catalyst, warm),
            (&parts.drive.ammonia, ammonia),
        ] {
            if reading.identifier == identifier {
                number_at(&mut answer, reading, value);
            }
        }
        let is_on = [since >= PRESSURE, since >= SENSORS, true, since >= STORING];
        for (flag, is_on) in flags(&self.its).into_iter().zip(is_on) {
            if flag.identifier == identifier && is_on {
                let at = usize::from(flag.at);
                answer[at..at + flag.is.len()].copy_from_slice(&flag.is);
            }
        }
        Some(answer)
    }

    /// What the engine says of one of these by the standard; nothing where it
    /// is none of them. `lamp` is the first byte of its codes, as they are.
    pub fn by_the_standard(&self, pid: u8, lamp: u8, now: Instant) -> Option<Vec<u8>> {
        let trials = |first: u8, is_tried: bool| {
            let [always, some] = ITS_TRIALS;
            let open = if is_tried { 0 } else { OF_THE_CATALYST };
            Some(vec![first, always, some, open])
        };
        match pid {
            SINCE_CLEARED => trials(lamp, self.since_cleared),
            IN_THIS_DRIVE => trials(0, self.in_this_drive),
            ENGINE_SPEED => {
                let since = self.since(now)?;
                let mut its = REVS.iter().rev();
                let revs = its.find(|(from, _)| since >= *from)?.1;
                let sways = if revs > 0.0 { 18.0 * since.sin() } else { 0.0 };
                Some((((revs + sways) * 4.0) as u16).to_be_bytes().to_vec())
            }
            _ => None,
        }
    }
}

/// The pressure, the sensors, the engine's ordinary way and the ammonia being
/// taken in: in the order they are answered in.
fn flags(its: &CarAdBlue) -> [&AdBlueFlag; 4] {
    let drive = &its.parts.drive;
    [
        &drive.pressure,
        &drive.sensors,
        &drive.ordinary,
        &drive.storing,
    ]
}

/// How high the fluid stands with so much of it in the tank.
fn height_of(its: &CarAdBlue, litres: f64) -> f64 {
    let level = &its.parts.level;
    let heights = (1..u16::MAX).map(|raw| f64::from(raw) * level.scale + level.offset);
    let mut enough = heights.filter(|height| its.tank.litres(*height) >= litres);
    enough.next().unwrap_or(level.offset)
}

fn on_the_road(since: f64, which: usize) -> f64 {
    let next = ROAD.iter().position(|(from, _)| *from > since);
    let Some(next) = next else {
        return ROAD[ROAD.len() - 1].1[which];
    };
    let (from, then) = ROAD[next - 1];
    let (to, after) = ROAD[next];
    let part = (since - from) / (to - from);
    then[which] + part * (after[which] - then[which])
}

fn number_at(answer: &mut [u8], reading: &AdBlueReading, value: f64) {
    let raw = ((value - reading.offset) / reading.scale).round() as i64;
    let length = usize::from(reading.length).clamp(1, 8);
    let at = usize::from(reading.at);
    answer[at..at + length].copy_from_slice(&raw.to_be_bytes()[8 - length..]);
}

/// A code of five characters as a module sends it, with no kind of fault.
fn on_the_wire(code: &str) -> Option<[u8; 3]> {
    let system = "PCBU".find(code.chars().next()?)? as u16;
    let number = u16::from_str_radix(code.get(1..)?, 16).ok()?;
    let [high, low] = (system << 14 | number).to_be_bytes();
    Some([high, low, 0])
}
