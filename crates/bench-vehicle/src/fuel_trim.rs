//! The mixture the engine of the bench's car burns, for SDD's check of it
//! (`ADR-0058`).
//!
//! A sound engine adds a little fuel here and takes a little away there. One
//! that draws air in past the meter adds the more, the less it works. One
//! short of fuel adds it where it works the hardest, in the last of its rows.
//!
//! One that keeps it all in its memory gives it at rest. One that has to be
//! running idles at first; then somebody presses the pedal, too far to begin
//! with, and holds it. That goes by a clock of its own, from the first time
//! the module is asked for a number of the check.

use crate::BenchMixture;
use app_contracts::VehicleContextInput;
use diagnostic_session::fuel_trim::{
    place_in, FuelTrimCode, FuelTrimGrid, FuelTrimKept, FuelTrimKind, FuelTrimMap, FuelTrimOffer,
    FuelTrimRevs, FuelTrimRole, FuelTrimRunning, FuelTrimTold,
};
use diagnostic_session::KnowledgeLibrary;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// A check that asks for nothing for so long is over: the next one finds the
/// engine idling again.
const OVER_AFTER: Duration = Duration::from_secs(5);

/// What a sound engine does to the fuel, in per cent: its two rows, by the
/// place of the number in them, over and over.
const SOUND: [[f64; 5]; 2] = [[1.6, 0.8, 1.2, 2.0, 2.7], [2.3, 1.2, 2.1, 2.8, 2.4]];
/// The same of one that is asked while it runs: idling, and at speed.
const RUNNING: [[f64; 2]; 2] = [[3.1, 2.3], [4.7, 3.9]];
/// And after the catalyst.
const AFTER: [f64; 2] = [0.2, 0.3];
/// What the air adds where it weighs the most, and the want of fuel where it
/// is felt the most.
const OF_THE_AIR: f64 = 17.0;
const OF_THE_WANT: f64 = 15.0;

/// From when on after the first question the engine turns at so many revs.
const PEDAL: [(f64, f64); 3] = [(0.0, 704.0), (27.0, 2_460.0), (29.5, 2_040.0)];
/// It is warm while it runs, and has cooled down where it stands.
const COOLANT: [f64; 2] = [91.0, 24.0];
const TANK: f64 = 46.0;

struct Trip {
    began: Instant,
    asked: Instant,
}

pub(crate) struct Mixture {
    ecu_family: String,
    kind: FuelTrimKind,
    state: BenchMixture,
    /// What it answers at any time, by the identifier.
    memory: BTreeMap<u16, Vec<u8>>,
    trip: Option<Trip>,
}

impl Mixture {
    /// None where SDD has no such check for the engine.
    pub fn of(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        state: BenchMixture,
    ) -> Option<Self> {
        let FuelTrimOffer::Ready(car) = library.fuel_trim(input) else {
            return None;
        };
        let memory = match &car.kind.told {
            FuelTrimTold::Kept(kept) => memory_of(kept, state),
            FuelTrimTold::Running(_) => BTreeMap::new(),
        };
        Some(Self {
            ecu_family: car.ecu_family,
            kind: car.kind,
            state,
            memory,
            trip: None,
        })
    }

    /// Whether this is the module the check asks.
    pub fn is_of(&self, family: &str) -> bool {
        family == self.ecu_family
    }

    /// The codes its module keeps for a mixture that is too lean: P0171 of the
    /// first row, P0174 of the second.
    pub fn codes(&self) -> Vec<[u8; 3]> {
        const LEAN: [[u8; 3]; 2] = [[0x01, 0x71, 0x00], [0x01, 0x74, 0x00]];
        let rows = match &self.kind.told {
            FuelTrimTold::Kept(kept) => kept.before.rows.len(),
            FuelTrimTold::Running(told) => told.rows.len(),
        };
        let its = &LEAN[..rows.min(LEAN.len())];
        match self.state {
            BenchMixture::Sound => Vec::new(),
            BenchMixture::Air => its.to_vec(),
            BenchMixture::Starved => its.last().copied().into_iter().collect(),
        }
    }

    /// What the module gives for this identifier while the check goes on;
    /// nothing where it is none of the check's.
    pub fn answer(&mut self, family: &str, identifier: u16, now: Instant) -> Option<Vec<u8>> {
        if !self.is_of(family) {
            return None;
        }
        let is_of_the_check = match &self.kind.told {
            FuelTrimTold::Kept(_) => self.memory.contains_key(&identifier),
            FuelTrimTold::Running(told) => {
                let sensors = self.reading_of(identifier) == Some(FuelTrimRole::Loop);
                let mut rows = told.rows.iter();
                sensors || rows.any(|row| [row.now, row.learned].contains(&identifier))
            }
        };
        let trip = self
            .trip
            .take()
            .filter(|trip| now.duration_since(trip.asked) < OVER_AFTER);
        self.trip = match is_of_the_check {
            true => Some(Trip {
                began: trip.map_or(now, |trip| trip.began),
                asked: now,
            }),
            false => trip,
        };
        let since = now.duration_since(self.trip.as_ref()?.began).as_secs_f64();
        if let Some(answer) = self.memory.get(&identifier) {
            return Some(answer.clone());
        }
        match &self.kind.told {
            FuelTrimTold::Running(told) => self
                .while_running(told, identifier, since)
                .or_else(|| self.moment(identifier, Some((told, since)))),
            FuelTrimTold::Kept(_) => self.moment(identifier, None),
        }
    }

    fn reading_of(&self, identifier: u16) -> Option<FuelTrimRole> {
        let mut its = self.kind.readings.iter();
        its.find(|one| one.identifier == identifier)
            .map(|one| one.role)
    }

    /// What is added to a row at this moment, or has been learned.
    fn while_running(
        &self,
        told: &FuelTrimRunning,
        identifier: u16,
        since: f64,
    ) -> Option<Vec<u8>> {
        let mut rows = told.rows.iter();
        let row = rows.position(|row| [row.now, row.learned].contains(&identifier))?;
        let at_speed = usize::from(revs_at(since) > PEDAL[0].1);
        let value = match told.rows[row].learned == identifier {
            true => {
                let is_last = row + 1 == told.rows.len();
                let off = self.beyond(is_last, at_speed as f64, 1.0);
                RUNNING[row % 2][at_speed] + off * 0.62
            }
            false => 0.4 + 1.9 * (since * 1.7 + row as f64).sin(),
        };
        let raw = ((value - told.offset) / told.scale).round();
        Some(vec![raw.clamp(0.0, 255.0) as u8])
    }

    /// How much more fuel is wanted than a sound engine would, at a load and a
    /// speed from nought to one.
    fn beyond(&self, is_last_row: bool, load: f64, speed: f64) -> f64 {
        beyond(self.state, is_last_row, load, speed)
    }

    /// The engine's speed, its warmth, the tank, and whether it goes by its
    /// sensors.
    fn moment(&self, identifier: u16, running: Option<(&FuelTrimRunning, f64)>) -> Option<Vec<u8>> {
        let mut readings = self.kind.readings.iter();
        let reading = readings.find(|one| one.identifier == identifier)?;
        let value = match (reading.role, running) {
            (FuelTrimRole::EngineSpeed, Some((_, since))) => {
                revs_at(since) + 14.0 * (since * 2.1).sin()
            }
            (FuelTrimRole::EngineSpeed, None) => 0.0,
            (FuelTrimRole::Coolant, _) => COOLANT[usize::from(running.is_none())],
            (FuelTrimRole::FuelLevel, _) => TANK,
            // The state of each row's sensors in a byte of its own.
            (FuelTrimRole::Loop, _) => return Some(vec![running?.0.in_hand; 2]),
        };
        let raw = ((value - reading.offset) / reading.scale).round() as u64;
        let length = usize::from(reading.length).clamp(1, 8);
        Some(raw.to_be_bytes()[8 - length..].to_vec())
    }
}

fn revs_at(since: f64) -> f64 {
    let its = PEDAL.iter().rev().find(|(from, _)| since >= *from);
    its.unwrap_or(&PEDAL[0]).1
}

fn beyond(state: BenchMixture, is_last_row: bool, load: f64, speed: f64) -> f64 {
    match state {
        BenchMixture::Air => OF_THE_AIR * (1.0 - load).powi(2),
        BenchMixture::Starved if is_last_row => OF_THE_WANT * load.powf(1.5) * speed,
        BenchMixture::Starved | BenchMixture::Sound => 0.0,
    }
}

/// An engine's memory, as its module gives it: every answer whole.
fn memory_of(kept: &FuelTrimKept, state: BenchMixture) -> BTreeMap<u16, Vec<u8>> {
    let mut memory = BTreeMap::new();
    let FuelTrimMap { loads, speeds, .. } = kept.before;
    let part = |at: u8, of: u8, alone: f64| match of {
        1 => alone,
        _ => f64::from(at) / f64::from(of - 1),
    };
    let rows = kept.before.rows.len();
    write(&mut memory, &kept.before, |row, load, speed| {
        let (at_load, at_speed) = (part(load, loads, 0.0), part(speed, speeds, 1.0));
        // Air drawn in is lost in all that a fast engine breathes.
        let thinned = match (state, speeds) {
            (BenchMixture::Air, 2..) => (1.0 - at_speed).powf(1.5),
            _ => 1.0,
        };
        let place = usize::from(load) + usize::from(speed) * 2;
        let sound = SOUND[row % 2][place % 5];
        sound + thinned * beyond(state, row + 1 == rows, at_load, at_speed)
    });
    if let Some(after) = kept.after.first() {
        write(&mut memory, after, |row, _, _| AFTER[row % 2]);
    }
    memory
}

fn write(
    memory: &mut BTreeMap<u16, Vec<u8>>,
    map: &FuelTrimMap,
    per_cent: impl Fn(usize, u8, u8) -> f64,
) {
    let places = || (0..map.loads).flat_map(|load| (0..map.speeds).map(move |speed| (load, speed)));
    let mut put = |grid: &FuelTrimGrid, (load, speed): (u8, u8), code, number: f64| {
        if let Some((identifier, at)) = place_in(grid, load, speed) {
            number_at(memory.entry(identifier).or_default(), at, code, number);
        }
    };
    for (row, grid) in map.rows.iter().enumerate() {
        for (load, speed) in places() {
            let factor = (per_cent(row, load, speed) + 100.0) / 100.0;
            put(grid, (load, speed), map.code, factor * map.nought);
        }
    }
    // Nobody pulls hard at the lowest revs, and seldom a little above them.
    if let Some(learned) = &map.learned {
        for grid in &learned.rows {
            for (load, speed) in places() {
                let is_hard = map.speeds > 2 && load + 1 == map.loads;
                let times = match speed {
                    0 if is_hard => 0.0,
                    1 if is_hard => (learned.shown_from + learned.sure_from) / 2.0,
                    _ => learned.sure_from * 1.3,
                };
                put(grid, (load, speed), learned.code, times.floor());
            }
        }
    }
    if let Some(FuelTrimRevs::Told {
        identifier,
        at,
        code,
        scale,
        ..
    }) = &map.revs
    {
        for (place, revs) in [615.0, 900.0, 1_800.0, 3_000.0].into_iter().enumerate() {
            let at = usize::from(*at) + place * code.length();
            let answer = memory.entry(*identifier).or_default();
            number_at(answer, at, *code, f64::round(revs / scale));
        }
    }
}

fn number_at(answer: &mut Vec<u8>, at: usize, code: FuelTrimCode, number: f64) {
    let bytes = match code {
        FuelTrimCode::Float => (number as f32).to_be_bytes().to_vec(),
        FuelTrimCode::Word => (number.round() as u16).to_be_bytes().to_vec(),
        FuelTrimCode::Byte => vec![number as u8],
    };
    let end = at + bytes.len();
    if answer.len() < end {
        answer.resize(end, 0);
    }
    answer[at..end].copy_from_slice(&bytes);
}
