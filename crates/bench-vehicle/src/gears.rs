//! The gears of the bench's car, for SDD's check of whether every one of them
//! engages and holds (`ADR-0057`, amended on 2026-12-30).
//!
//! Its driver does what the check says: stands in every place of the lever
//! with the engine running, drives off, has the mode and then the revs wrong
//! at first, and holds each gear a little longer than is asked for. Of a
//! gearbox with a clutch that does not take hold the module asks for the gears
//! of that clutch in vain, keeps the last one that did in, and has written a
//! fault code down. The drive goes by its own clock, from the first time the
//! module is asked which gear it asks its clutches for, and begins again at
//! its end: what was not counted the first time is come to once more.

use crate::BenchGearbox;
use app_contracts::VehicleContextInput;
use diagnostic_session::gearbox::GearboxRole;
use diagnostic_session::gears::{clutches_of, CarGears, GearsPlace};
use diagnostic_session::KnowledgeLibrary;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// A check that asks for nothing for so long is over: the next one finds the
/// car standing again.
const OVER_AFTER: Duration = Duration::from_secs(5);

/// The clutch of the worn gearbox that does not take hold, and what its module
/// has written down of it: P2704-07, the time that clutch takes.
const SLIPS: &str = "E";
const CODES: [[u8; 3]; 1] = [[0x27, 0x04, 0x07]];

/// Longer than is asked for by so many seconds a gear is held; the first by
/// more, for the check looks round before it counts.
const OVER: f64 = 2.0;
const AT_FIRST: f64 = 3.0;
/// And so long one that does not engage is asked for.
const IN_VAIN: f64 = 14.0;
/// From one gear to the next.
const SHIFT: f64 = 0.4;
/// So long the driver has the mode wrong, and then the revs.
const WRONG: f64 = 3.0;

const IDLE: f64 = 706.0;
/// The revs of the gears, from the first on, by turns.
const REVS: [f64; 5] = [1_910.0, 1_820.0, 1_640.0, 1_760.0, 1_580.0];
/// The oil gets a little warmer on the way, in °C.
const OIL: f64 = 64.0;
const OIL_AT_LAST: f64 = 79.0;
const A_DEGREE_IN: f64 = 9.0;

/// How the car goes until a moment of its drive: the places are by their
/// numbers in the check's list.
struct Leg {
    until: f64,
    asked: usize,
    engaged: usize,
    is_in_the_mode: bool,
    revs: f64,
}

struct Trip {
    began: Instant,
    asked: Instant,
}

pub(crate) struct Gears {
    its: CarGears,
    slips: bool,
    legs: Vec<Leg>,
    trip: Option<Trip>,
}

impl Gears {
    /// None where SDD has no such check for the car.
    pub fn of(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        vin: &str,
        configuration: Option<&BTreeMap<String, String>>,
        state: BenchGearbox,
    ) -> Option<Self> {
        let its = library.gears(input, Some(vin), configuration)?;
        let slips = state == BenchGearbox::Slipping;
        Some(Self {
            legs: drive(&its, slips),
            its,
            slips,
            trip: None,
        })
    }

    /// The codes its module keeps because of what is wrong with it.
    pub fn codes_of(&self, family: &str) -> &'static [[u8; 3]] {
        match self.slips && family == self.its.ecu_family {
            true => &CODES,
            false => &[],
        }
    }

    /// What the module gives for this identifier while the gears are gone
    /// through; nothing where they are not, or it is none of the check's.
    pub fn answer(&mut self, family: &str, identifier: u16, now: Instant) -> Option<Vec<u8>> {
        let parts = &self.its.parts;
        let is_its_own = family == self.its.ecu_family;
        let goes_on = |trip: &Trip| now.duration_since(trip.asked) < OVER_AFTER;
        self.trip = self.trip.take().filter(goes_on);
        if is_its_own && identifier == parts.asked {
            let began = self.trip.as_ref().map_or(now, |trip| trip.began);
            self.trip = Some(Trip { began, asked: now });
        }
        let since = now.duration_since(self.trip.as_ref()?.began).as_secs_f64();
        let round = self.legs.last()?.until;
        let at = since % round;
        let leg = self.legs.iter().find(|leg| at < leg.until)?;
        let place = |index: usize| &parts.places[index];
        let is_of = |module: &Option<String>| module.as_deref() == Some(family);
        if is_its_own && identifier == parts.asked {
            return Some(vec![place(leg.asked).asked]);
        }
        if is_its_own && identifier == parts.engaged {
            return Some(vec![place(leg.engaged).engaged]);
        }
        if is_of(&self.its.lever_family) && identifier == parts.mode.identifier {
            // Any other number is another mode.
            let another = u8::from(parts.mode.is == 0);
            return Some(vec![if leg.is_in_the_mode {
                parts.mode.is
            } else {
                another
            }]);
        }
        let reading = parts.readings.iter().find(|one| {
            let is_asked = match one.role {
                GearboxRole::EngineSpeed => is_of(&self.its.engine_family),
                _ => is_its_own,
            };
            is_asked && one.identifier == identifier
        })?;
        let value = match reading.role {
            GearboxRole::EngineSpeed => leg.revs + 14.0 * (since * 2.1).sin(),
            _ => (OIL + since / A_DEGREE_IN).min(OIL_AT_LAST),
        };
        let counts = ((value - reading.offset) / reading.scale).round() as i64;
        let length = usize::from(reading.length).clamp(1, 8);
        Some(counts.to_be_bytes()[8 - length..].to_vec())
    }
}

/// Every place in turn, those of the lever first.
fn drive(its: &CarGears, slips: bool) -> Vec<Leg> {
    let places = &its.parts.places;
    let held = f64::from(its.parts.held);
    let highest = its.parts.revs.max;
    let of = |on_the_road: bool| {
        let its = places.iter().enumerate();
        its.filter(move |(_, place)| place.on_the_road == on_the_road)
            .map(|(index, _)| index)
    };
    let does_not_engage = |place: &GearsPlace| {
        slips && place.on_the_road && clutches_of(&place.name).contains(&SLIPS)
    };
    let mut legs: Vec<Leg> = Vec::new();
    let mut go = |seconds: f64, asked: usize, engaged: usize, is_in_the_mode: bool, revs: f64| {
        let before = legs.last().map_or(0.0, |leg| leg.until);
        legs.push(Leg {
            until: before + seconds,
            asked,
            engaged,
            is_in_the_mode,
            revs,
        });
    };
    let mut last = None;
    for index in of(false) {
        go(SHIFT, index, last.unwrap_or(index), false, IDLE);
        let over = if last.is_none() { AT_FIRST } else { OVER };
        go(held + over, index, index, false, IDLE);
        last = Some(index);
    }
    for (turn, index) in of(true).enumerate() {
        let revs = REVS[turn % REVS.len()];
        let before = last.unwrap_or(index);
        go(SHIFT, index, before, turn > 0, revs);
        if turn == 0 {
            go(WRONG, index, index, false, revs);
            go(WRONG, index, index, true, highest + 420.0);
        }
        if does_not_engage(&places[index]) {
            go(IN_VAIN, index, before, true, revs + 420.0);
            go(OVER, before, before, true, revs);
        } else {
            go(held + OVER, index, index, true, revs);
            last = Some(index);
        }
    }
    legs
}
