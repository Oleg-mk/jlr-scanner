//! What the body's module of the bench's car remembers of the alarm
//! (`ADR-0065`), laid out as its own answer is.
//!
//! The times are made up. Where each thing stands is taken from the library,
//! so the model shows every way there is; whether the library has them where a
//! car does, only a car can say.

use crate::BenchAlarm;
use app_contracts::VehicleContextInput;
use diagnostic_session::alarm_memory::{AlarmMemoryOffer, AlarmMemoryWay};
use diagnostic_session::KnowledgeLibrary;
use knowledge::AlarmCause::{self, Bonnet, Cabin, DriverDoor, Tilt};
use std::collections::BTreeMap;

/// What it was, and when: the year after 2000, the month and the day, the
/// hour, the minute and the second.
type Time = (AlarmCause, [u8; 3], [u8; 3]);

/// One night, the last of it first: something hangs on the mirror, and the
/// lorries rock the car as they go by.
const NIGHT: [Time; 8] = [
    (Cabin, [26, 12, 21], [5, 47, 12]),
    (Cabin, [26, 12, 21], [4, 20, 51]),
    (Cabin, [26, 12, 21], [3, 12, 8]),
    (Cabin, [26, 12, 21], [2, 38, 44]),
    (Tilt, [26, 12, 21], [1, 51, 30]),
    (Cabin, [26, 12, 21], [1, 15, 3]),
    (Cabin, [26, 12, 21], [0, 41, 27]),
    (Cabin, [26, 12, 20], [23, 58, 19]),
];

/// Two weeks of a switch that takes a closed bonnet for an open one.
const SWITCH: [Time; 7] = [
    (Bonnet, [26, 12, 28], [7, 42, 5]),
    (Bonnet, [26, 12, 27], [18, 5, 33]),
    (Bonnet, [26, 12, 26], [23, 16, 49]),
    (Bonnet, [26, 12, 24], [6, 30, 21]),
    (Bonnet, [26, 12, 22], [14, 48, 56]),
    (DriverDoor, [26, 12, 19], [21, 3, 10]),
    (Bonnet, [26, 12, 15], [9, 11, 38]),
];

/// What the body's module says for itself, whatever else it does.
pub(crate) struct Body {
    pub family: String,
    /// By the identifier.
    pub answers: BTreeMap<u16, Option<Vec<u8>>>,
}

impl Body {
    /// None where SDD reads no such memory of the car.
    pub fn of(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        vin: &str,
        configuration: Option<&BTreeMap<String, String>>,
        alarm: BenchAlarm,
    ) -> Option<Self> {
        let AlarmMemoryOffer::Ready(its) = library.alarm_memory(input, Some(vin), configuration)
        else {
            return None;
        };
        let times: &[Time] = match alarm {
            BenchAlarm::None => &[],
            BenchAlarm::Night => &NIGHT,
            BenchAlarm::Switch => &SWITCH,
        };
        let way = its.ways.first()?;
        Some(Self {
            family: its.ecu_family.clone(),
            answers: BTreeMap::from([(way.identifier, Some(written(way, times)))]),
        })
    }
}

fn written(way: &AlarmMemoryWay, times: &[Time]) -> Vec<u8> {
    let every = usize::from(way.every);
    let mut answer = vec![0; every * usize::from(way.count)];
    for (one, (cause, day, time)) in answer.chunks_exact_mut(every).zip(times) {
        let number = way.causes.iter().find(|(_, one)| *one == cause);
        one[usize::from(way.cause)] = number.map_or(0, |(number, _)| *number);
        for (at, part) in way.day.iter().flatten().zip(day) {
            one[usize::from(*at)] = *part;
        }
        for (at, part) in way.time.iter().zip(time) {
            one[usize::from(*at)] = *part;
        }
        // Its clock has twenty-four hours.
        one[usize::from(way.time[0])] |= way.whole_day.unwrap_or_default();
    }
    answer
}
