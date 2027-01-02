//! The timing chain of the engine of the bench's car, for SDD's check of it
//! (`ADR-0067`).
//!
//! Its engine runs and is still cool when it is first asked, and is warm in a
//! few seconds: long enough to be seen warming, and no longer. Its module names
//! a software SDD knows the places of, and gives the two angles at them in the
//! extended session alone, as a module of a car does.

use crate::{BenchChain, EXTENDED_SESSION};
use app_contracts::VehicleContextInput;
use diagnostic_session::timing_chain::{TimingChainOffer, TimingChainParts, TimingChainReading};
use diagnostic_session::KnowledgeLibrary;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// A check that asks for nothing for so long is over: the next one finds the
/// engine cool again.
const OVER_AFTER: Duration = Duration::from_secs(5);

/// The angle of the shaft and the average, in degrees: with a sound chain, and
/// with one that has stretched.
const SOUND: [f64; 2] = [4.1, 0.7];
const STRETCHED: [f64; 2] = [9.2, 0.4];
/// The crankshaft and the camshaft do not go together.
const OUT_OF_STEP: [u8; 3] = [0x00, 0x16, 0x76];

const REVS: f64 = 790.0;
/// How warm the engine is at first and at the most, and by how much warmer in
/// a second.
const COOL: f64 = 51.0;
const WARM: f64 = 84.0;
const A_SECOND: f64 = 1.0;

struct Trip {
    began: Instant,
    asked: Instant,
}

pub(crate) struct Chain {
    ecu_family: String,
    parts: TimingChainParts,
    state: BenchChain,
    /// By what its software is asked for, and its name.
    software: (u16, String),
    /// Where the two angles are in it.
    places: [Vec<u8>; 2],
    trip: Option<Trip>,
}

impl Chain {
    /// None where SDD has no such check for the engine. `own` is the number the
    /// module carries under an identifier, where it is known: its own software
    /// goes before one of the table's, where the table has it.
    pub fn of(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        vin: &str,
        equipped: Option<&BTreeMap<String, String>>,
        state: BenchChain,
        own: impl Fn(&str, u16) -> Option<String>,
    ) -> Option<Self> {
        let TimingChainOffer::Ready(car) = library.timing_chain(input, Some(vin), equipped) else {
            return None;
        };
        let asked = &car.parts.software;
        let its_own = asked.iter().find_map(|one| {
            let name = own(&car.ecu_family, one.identifier)?;
            let line = one.line_of(&name)?;
            Some((one.identifier, name, line))
        });
        let of_the_table = || {
            let first = asked.iter().find(|one| !one.names.is_empty())?;
            let (name, line) = first.names.first_key_value()?;
            Some((first.identifier, name.clone(), *line))
        };
        let (identifier, name, line) = its_own.or_else(of_the_table)?;
        let places = car.parts.places.get(usize::from(line))?;
        let bytes = |place: &String| {
            let whole = u32::from_str_radix(place.trim_start_matches("0x"), 16).ok()?;
            Some(whole.to_be_bytes().to_vec())
        };
        Some(Self {
            places: [bytes(&places.shift)?, bytes(&places.average)?],
            ecu_family: car.ecu_family,
            parts: car.parts,
            state,
            software: (identifier, name),
            trip: None,
        })
    }

    /// Whether this is the module the check asks.
    pub fn is_of(&self, family: &str) -> bool {
        family == self.ecu_family
    }

    /// The code the engine's module keeps for a chain that has stretched.
    pub fn codes_of(&self, family: &str) -> &[[u8; 3]] {
        match self.state {
            BenchChain::Stretched if self.is_of(family) => &[OUT_OF_STEP],
            _ => &[],
        }
    }

    /// What the module gives for this identifier: the name of its software at
    /// any time, and how the engine is while the check goes on.
    pub fn answer(&mut self, family: &str, identifier: u16, now: Instant) -> Option<Vec<u8>> {
        if !self.is_of(family) {
            return None;
        }
        let mut asked = self.parts.software.iter();
        let is_a_name = asked.any(|one| one.identifier == identifier);
        let is = |reading: &TimingChainReading| reading.identifier == identifier;
        let is_of_the_moment = is(&self.parts.speed) || is(&self.parts.coolant);
        if !is_a_name && !is_of_the_moment {
            return None;
        }
        let trip = self
            .trip
            .take()
            .filter(|trip| now.duration_since(trip.asked) < OVER_AFTER);
        let began = trip.map(|trip| trip.began).or(is_a_name.then_some(now));
        self.trip = began.map(|began| Trip { began, asked: now });
        let (by, name) = &self.software;
        if is_a_name {
            return (*by == identifier).then(|| name.as_bytes().to_vec());
        }
        let since = now.duration_since(began?).as_secs_f64();
        let number = |reading: &TimingChainReading, value: f64| {
            let raw = ((value - reading.offset) / reading.scale).round() as u64;
            let length = usize::from(reading.length).clamp(1, 8);
            raw.to_be_bytes()[8 - length..].to_vec()
        };
        Some(match is(&self.parts.speed) {
            true => number(&self.parts.speed, REVS + 12.0 * (since * 2.1).sin()),
            false => number(&self.parts.coolant, (COOL + A_SECOND * since).min(WARM)),
        })
    }

    /// What the module gives at a place of its memory: one of its two, in full,
    /// and in the extended session alone.
    pub fn at_the_place(&self, address: &[u8], size: u8, session: u8) -> Vec<u8> {
        if session != EXTENDED_SESSION {
            return vec![0x7F, 0x23, 0x7F];
        }
        let turn = self.places.iter().position(|place| place == address);
        let Some(turn) = turn.filter(|_| size == self.parts.length) else {
            return vec![0x7F, 0x23, 0x31];
        };
        let angle = match self.state {
            BenchChain::Sound => SOUND[turn],
            BenchChain::Stretched => STRETCHED[turn],
        };
        let raw = (angle / self.parts.scale).round() as i64;
        let bytes = raw.to_le_bytes();
        [&[0x63], &bytes[..usize::from(size).min(bytes.len())]].concat()
    }
}
