//! The bench's car driven round the block for SDD's check of the stop-start
//! system (`ADR-0055`).
//!
//! It stands with its engine running, drives off, stops at the lights, lets
//! its engine rest and starts it again, and then does it once more: by its
//! own clock, from the first of the check's flags it is asked for. Nothing
//! else asks for those, so a live read finds the car as it always was.

use app_contracts::{StopStartRequest, VehicleContextInput};
use diagnostic_session::stop_start::{
    CarCheck, CheckOffer, StopStartCondition, StopStartReason, StopStartRole, POWER_MODE,
};
use diagnostic_session::KnowledgeLibrary;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// A check that asks for nothing for so long is over: the next one finds the
/// car standing again.
const OVER_AFTER: Duration = Duration::from_secs(5);

/// The trip, in seconds from its beginning: when the car moves off, when it
/// stands again, when its engine stops and when it starts.
const MOVES: f64 = 9.0;
const STANDS: f64 = 20.0;
const RESTS: f64 = 21.0;
const STARTS: f64 = 30.0;
/// The next trip moves off so long after the engine has started. A car whose
/// engine ran on stands as long.
const NEXT: f64 = 42.0;

/// `Running` of the ignition, and that the module is sure of it.
const IGNITION_ON: u8 = 0x67;

/// What the driver has not seen to yet when the check begins, and until when.
const AT_FIRST: [(&str, f64); 2] = [("belt", 3.0), ("climate", 5.0)];

struct Trip {
    began: Instant,
    asked: Instant,
}

/// Where the car is at a moment of its trip.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Moment {
    /// Since the check began, and since this trip of it did.
    seconds: f64,
    of_the_trip: f64,
    speed: f64,
    revs: f64,
}

pub(crate) struct Drive {
    check: CarCheck,
    /// Its battery is low: its modules ask for the engine, and it runs on.
    low_battery: bool,
    trip: Option<Trip>,
}

impl Drive {
    /// The car's own check; where its gearbox is not known, what either
    /// gearbox would be asked. A person is asked for the gearbox before the
    /// configuration of the bench's car says it, so where that leaves no check
    /// the car answers as it would without it. None where SDD has none.
    pub fn of(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        vin: &str,
        configuration: Option<&BTreeMap<String, String>>,
        low_battery: bool,
    ) -> Option<Self> {
        let offer = |automatic: Option<bool>, configuration| {
            let request = StopStartRequest {
                context: input.clone(),
                vin: Some(vin.to_string()),
                automatic,
            };
            library.stop_start(&request, configuration)
        };
        let of_its_own = match offer(None, configuration) {
            CheckOffer::NoCheck => offer(None, None),
            offered => offered,
        };
        let check = match of_its_own {
            CheckOffer::Ready(check) => *check,
            CheckOffer::GearboxNotStated => {
                let of_a_kind = |automatic: bool| match offer(Some(automatic), None) {
                    CheckOffer::Ready(check) => Some(*check),
                    _ => None,
                };
                let mut either = of_a_kind(true)?;
                if let Some(manual) = of_a_kind(false) {
                    either.reasons.extend(manual.reasons);
                    either.conditions.extend(manual.conditions);
                }
                either
            }
            CheckOffer::NoCheck | CheckOffer::NotInData | CheckOffer::EngineNotStated => {
                return None
            }
        };
        Some(Self {
            check,
            low_battery,
            trip: None,
        })
    }

    /// What the module gives for this identifier while the check goes on;
    /// nothing where no check does, or it is none of the check's.
    pub fn answer(&mut self, family: &str, identifier: u16, now: Instant) -> Option<Vec<u8>> {
        let is_a_flag = self
            .check
            .reasons
            .iter()
            .any(|(of, reason)| of == family && reason.identifier == identifier);
        let goes_on = self
            .trip
            .as_ref()
            .is_some_and(|trip| now.duration_since(trip.asked) < OVER_AFTER);
        match &mut self.trip {
            Some(trip) if goes_on => {
                if is_a_flag {
                    trip.asked = now;
                }
            }
            _ if is_a_flag => {
                self.trip = Some(Trip {
                    began: now,
                    asked: now,
                });
            }
            _ => return None,
        }
        let began = self.trip.as_ref()?.began;
        let at = self.at(now.duration_since(began).as_secs_f64());
        if is_a_flag {
            return Some(self.flags(family, identifier, at));
        }
        let asked = self
            .check
            .conditions
            .iter()
            .find(|(of, one)| of == family && one.identifier == identifier);
        if let Some((_, condition)) = asked {
            return Some(self.number(condition, at));
        }
        let of_the_engine = self
            .check
            .conditions
            .iter()
            .any(|(of, one)| of == family && one.role == Some(StopStartRole::EngineSpeed));
        (of_the_engine && identifier == POWER_MODE).then(|| vec![IGNITION_ON])
    }

    /// The charge of the car's own battery, a second one's left aside.
    fn charge(&self) -> Option<&StopStartCondition> {
        let mut conditions = self.check.conditions.iter().map(|(_, one)| one);
        conditions.find(|one| one.unit == "pct" && one.advice.page.as_deref() == Some("BATTERY"))
    }

    fn at(&self, since: f64) -> Moment {
        // The first trip waits for the driver; the next ones begin at the lights.
        let seconds = match since < NEXT {
            true => since,
            false => MOVES + (since - NEXT) % (NEXT - MOVES),
        };
        let idle = 660.0 + 25.0 * (seconds * 1.7).sin();
        let (speed, revs) = if seconds < MOVES || seconds >= STANDS {
            let rests = (RESTS..STARTS).contains(&seconds) && !self.low_battery;
            (0.0, if rests { 0.0 } else { idle })
        } else {
            // Up to 38 km/h and down again.
            let way = (seconds - MOVES) / (STANDS - MOVES);
            let speed = 38.0 * (way * std::f64::consts::PI).sin();
            (speed.max(1.0), 900.0 + 28.0 * speed)
        };
        Moment {
            seconds: since,
            of_the_trip: seconds,
            speed,
            revs,
        }
    }

    /// The flags of one answer, each as it is where it is not in the way but
    /// for those that are.
    fn flags(&self, family: &str, identifier: u16, at: Moment) -> Vec<u8> {
        let its = || {
            self.check
                .reasons
                .iter()
                .filter(|(of, reason)| of == family && reason.identifier == identifier)
                .map(|(_, reason)| reason)
        };
        // A low battery asks by the flags of the supply as a whole, and by
        // the one of what is to be done about its charge.
        let charge = self.charge().map(|condition| &condition.advice);
        let asks = |reason: &StopStartReason| {
            AT_FIRST
                .iter()
                .any(|(row, until)| *row == reason.row && at.seconds < *until)
                || (self.low_battery
                    && reason.row == "supply"
                    && (reason.name.is_none() || Some(&reason.advice) == charge))
        };
        let word = its()
            .filter(|reason| {
                // The pedal that starts it again is pressed for a moment.
                let is_starting = (STARTS - 1.0..STARTS + 1.0).contains(&at.of_the_trip);
                let set = match is_starting {
                    true => reason.set_for_start,
                    false => reason.set_for_stop,
                };
                set != asks(reason)
            })
            .fold(0u32, |word, reason| word | reason.mask);
        let highest = its().fold(0u32, |all, reason| all | reason.mask);
        let bytes = (32 - highest.leading_zeros() as usize).div_ceil(8).max(1);
        word.to_be_bytes()[4 - bytes..].to_vec()
    }

    /// A number of a warm car that stands well, but for its battery where
    /// that is low.
    fn number(&self, condition: &StopStartCondition, at: Moment) -> Vec<u8> {
        let share = match condition.unit.as_str() {
            "V" => 0.18,
            "pct" => 0.4,
            _ => 0.52,
        };
        let value = match condition.role {
            Some(StopStartRole::EngineSpeed) => at.revs,
            Some(StopStartRole::RoadSpeed) => at.speed,
            None if self.low_battery && self.charge() == Some(condition) => condition.min - 7.0,
            None => condition.min + share * (condition.max - condition.min),
        };
        let counts = ((value - condition.offset) / condition.scale)
            .round()
            .max(0.0) as u64;
        let length = usize::from(condition.length).clamp(1, 8);
        counts.to_be_bytes()[8 - length..].to_vec()
    }
}
