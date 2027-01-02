//! What set the alarm off, by the memory of the car in hand (`ADR-0065`).
//!
//! Which request the car's body module is asked by, and where in its answer
//! each thing stands, the library says by the programme and its model-years.
//! What is told is the module's own word: a time of day that is none, a day
//! that is none, and a cause nobody has a name for are left as unknown.

use crate::causes::say_by_number;
use crate::check_records::{module_named, of_the_programme, parts, say_the_year, sits};
use crate::conditions::{parse_ways, CarQualifiers, Offer};
use crate::live_list;
use app_contracts::{AlarmCause, AlarmEvent, AlarmSwitch, CarSide, VinDecodeSnapshot};
pub use knowledge::AlarmMemoryWay;
use knowledge::{
    self as data, AlarmMemoryCheck, AlarmMemoryParts, KnowledgeStore, VehicleContext,
    ALARM_MEMORY_CLAIM, ALARM_MEMORY_PARTS_CLAIM, ALARM_MEMORY_PARTS_ID,
};

/// No car that keeps such a memory is older: an earlier day is that of a clock
/// nobody has set.
const YEARS_FROM: u16 = 2009;

/// The memory of one car, with the module that keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct CarAlarmMemory {
    pub ecu_family: String,
    /// How it is asked. There are two where nothing says which is this car's:
    /// the second is for the module that refuses the first.
    pub ways: Vec<AlarmMemoryWay>,
    /// Where the driver sits, by the car's number.
    pub driver: Option<CarSide>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AlarmMemoryOffer {
    /// SDD reads none of this car.
    NoCheck,
    /// The library is of an edition from before it: whether the car has one is
    /// not known.
    NotInData,
    Ready(Box<CarAlarmMemory>),
}

pub(crate) fn of_car(
    store: &KnowledgeStore,
    context: &VehicleContext,
    mut car: CarQualifiers,
    number: Option<&VinDecodeSnapshot>,
) -> AlarmMemoryOffer {
    let its = parts(store, ALARM_MEMORY_PARTS_ID, ALARM_MEMORY_PARTS_CLAIM);
    let Some(AlarmMemoryParts { ways, .. }) = its else {
        return AlarmMemoryOffer::NotInData;
    };
    let number = number.filter(|decoded| decoded.valid);
    say_by_number(&mut car, context, number);
    let year = number.and_then(|decoded| decoded.model_year);
    let checks: Vec<AlarmMemoryCheck> = of_the_programme(store, context, ALARM_MEMORY_CLAIM);
    let (mut its_own, mut open) = (Vec::new(), Vec::new());
    for AlarmMemoryCheck { when, way } in checks {
        let Some(way) = ways.get(usize::from(way)) else {
            continue;
        };
        let when = when.as_deref();
        // Each menu has words of its own for the year.
        let mut car = car.clone();
        say_the_year(&mut car, year, when);
        match when.map(parse_ways) {
            Some(ways) if ways.is_empty() => {}
            ways => match car.offer(&ways.unwrap_or_default()) {
                Offer::Holds => its_own.push(way.clone()),
                Offer::Open(_) => open.push(way.clone()),
                Offer::Fails => {}
            },
        }
    }
    let mut ways = if its_own.is_empty() { open } else { its_own };
    let Some(ecu_family) = ways
        .first()
        .and_then(|way| module_named(store, context, &way.module))
    else {
        return AlarmMemoryOffer::NoCheck;
    };
    let module = ways[0].module.clone();
    ways.retain(|way| way.module == module);
    AlarmMemoryOffer::Ready(Box::new(CarAlarmMemory {
        ecu_family,
        ways,
        driver: sits(number),
    }))
}

/// What a driver complains of where this memory is the answer.
pub(crate) fn answers(store: &KnowledgeStore) -> Vec<String> {
    let its = parts(store, ALARM_MEMORY_PARTS_ID, ALARM_MEMORY_PARTS_CLAIM);
    its.map_or_else(Vec::new, |its: AlarmMemoryParts| its.complaints)
}

/// The switches behind the causes that this module shows live.
pub(crate) fn switches(
    store: &KnowledgeStore,
    context: &VehicleContext,
    car: &CarQualifiers,
    ecu_family: &str,
) -> Vec<AlarmSwitch> {
    let its = parts(store, ALARM_MEMORY_PARTS_ID, ALARM_MEMORY_PARTS_CLAIM);
    let Some(AlarmMemoryParts { switches, .. }) = its else {
        return Vec::new();
    };
    let called = switches.iter().map(|one| one.names.as_slice());
    let found = live_list::called(store, context, car, ecu_family, called);
    switches
        .iter()
        .zip(found)
        .filter_map(|(one, found)| {
            Some(AlarmSwitch {
                cause: cause(one.cause),
                value: found?.summary(),
            })
        })
        .collect()
}

// ------------------------------------------------------------- the answer

/// Every time the answer tells of, the newest first as the module has them;
/// nothing where it is not of this kind.
pub fn told(way: &AlarmMemoryWay, answer: &[u8]) -> Option<Vec<AlarmEvent>> {
    let every = usize::from(way.every);
    (answer.len() == every * usize::from(way.count)).then(|| {
        let times = answer.chunks_exact(every);
        times.filter_map(|one| event(way, one)).collect()
    })
}

/// One of them; none where nothing has been written there.
fn event(way: &AlarmMemoryWay, one: &[u8]) -> Option<AlarmEvent> {
    let at = |place: u8| one[usize::from(place)];
    let number = at(way.cause);
    if number == 0 || one.iter().all(|byte| *byte == 0xFF) {
        return None;
    }
    let [mut hour, minute, second] = way.time.map(at);
    let mut half_day = false;
    if let Some(mark) = way.whole_day {
        half_day = hour & mark == 0;
        hour &= !mark;
        // So late an hour tells its half of the day itself.
        half_day &= hour <= 12;
    }
    let is_time = hour < 24 && minute < 60 && second < 60;
    Some(AlarmEvent {
        cause: way.causes.get(&number).copied().map(cause),
        number,
        day: way.day.and_then(|places| day(places.map(at))),
        time: is_time.then(|| format!("{hour:02}:{minute:02}:{second:02}")),
        half_day: half_day && is_time,
    })
}

/// A day of the calendar, and not that of a clock nobody has set.
fn day([year, month, day]: [u8; 3]) -> Option<String> {
    let year = 2000 + u16::from(year);
    let is_leap = year % 4 == 0;
    let days = match month {
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        1..=12 => 31,
        _ => return None,
    };
    let is_day = (1..=days).contains(&day) && (YEARS_FROM..2100).contains(&year);
    is_day.then(|| format!("{year}-{month:02}-{day:02}"))
}

pub fn cause(one: data::AlarmCause) -> AlarmCause {
    use data::AlarmCause as Of;
    match one {
        Of::DriverDoor => AlarmCause::DriverDoor,
        Of::PassengerDoor => AlarmCause::PassengerDoor,
        Of::RearLeftDoor => AlarmCause::RearLeftDoor,
        Of::RearRightDoor => AlarmCause::RearRightDoor,
        Of::DriverLock => AlarmCause::DriverLock,
        Of::PassengerLock => AlarmCause::PassengerLock,
        Of::RearLeftLock => AlarmCause::RearLeftLock,
        Of::RearRightLock => AlarmCause::RearRightLock,
        Of::RearDriverLock => AlarmCause::RearDriverLock,
        Of::RearPassengerLock => AlarmCause::RearPassengerLock,
        Of::Bonnet => AlarmCause::Bonnet,
        Of::Tailgate => AlarmCause::Tailgate,
        Of::TailgateGlass => AlarmCause::TailgateGlass,
        Of::LowerTailgate => AlarmCause::LowerTailgate,
        Of::Roof => AlarmCause::Roof,
        Of::Cabin => AlarmCause::Cabin,
        Of::Tilt => AlarmCause::Tilt,
        Of::Start => AlarmCause::Start,
        Of::Module => AlarmCause::Module,
        Of::Panic => AlarmCause::Panic,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn way(with_days: bool) -> AlarmMemoryWay {
        let causes = json!({ "1": "DRIVER_DOOR", "11": "CABIN" });
        serde_json::from_value(match with_days {
            true => json!({
                "module": "BODY", "identifier": 1, "count": 2, "every": 7, "cause": 0,
                "day": [1, 2, 3], "time": [4, 5, 6], "causes": causes,
            }),
            false => json!({
                "module": "BOX", "identifier": 2, "count": 2, "every": 5, "cause": 0,
                "time": [1, 2, 3], "whole_day": 128, "causes": causes,
            }),
        })
        .unwrap()
    }

    /// `cause number day time half`, a dash for what is not known.
    fn said(way: &AlarmMemoryWay, answer: &[u8]) -> Option<Vec<String>> {
        let line = |one: AlarmEvent| {
            let cause = one.cause.map_or("-".into(), |cause| format!("{cause:?}"));
            let [day, time] = [one.day, one.time].map(|text| text.unwrap_or("-".into()));
            let half = if one.half_day { " half" } else { "" };
            format!("{cause} {} {day} {time}{half}", one.number)
        };
        Some(told(way, answer)?.into_iter().map(line).collect())
    }

    #[test]
    fn what_is_written_is_told_and_what_is_no_time_is_not() {
        let way = way(true);
        let two = |first: [u8; 7], second: [u8; 7]| {
            said(&way, &[first, second].concat()).unwrap_or(vec!["another kind".into()])
        };
        let nothing = [0; 7];
        assert_eq!(two(nothing, nothing), Vec::<String>::new());
        assert_eq!(two([0xFF; 7], nothing), Vec::<String>::new());
        assert_eq!(
            two([11, 26, 12, 21, 5, 47, 12], [1, 24, 2, 29, 0, 0, 0]),
            [
                "Cabin 11 2026-12-21 05:47:12",
                "DriverDoor 1 2024-02-29 00:00:00"
            ]
        );
        // A number nobody has a word for, a day that never was, and an hour
        // after the last; the clock of a car whose battery was taken off.
        assert_eq!(
            two([42, 26, 2, 29, 24, 0, 0], [11, 0, 1, 1, 0, 3, 0]),
            ["- 42 - -", "Cabin 11 - 00:03:00"]
        );
        // One byte more, or less, is another kind of answer.
        assert_eq!(said(&way, &[0; 13]), None);
        assert_eq!(said(&way, &[0; 15]), None);
    }

    #[test]
    fn of_a_clock_with_twelve_hours_the_half_of_the_day_is_not_known() {
        let way = way(false);
        assert_eq!(
            said(&way, &[11, 128 + 17, 5, 9, 1, 1, 5, 47, 0, 1]).unwrap(),
            ["Cabin 11 - 17:05:09", "DriverDoor 1 - 05:47:00 half"]
        );
        assert_eq!(
            said(&way, &[11, 17, 5, 9, 1, 0, 0, 0, 0, 0]).unwrap(),
            ["Cabin 11 - 17:05:09"]
        );
    }
}
