//! What the airbags' module of the car in hand remembers of a crash, and what
//! its record says (`ADR-0060`).
//!
//! Which cars have the record, and which of the few kinds of it, the library
//! says by the programme and its model-years. What is told of a record is told
//! only where the record itself bears it out: that it begins where it is read
//! from, that a line without anything on it shows nothing fired, that the
//! sensors name the side its numbers do.

use crate::causes::say_by_number;
use crate::check_records::{module_named, of_the_programme, parts, say_the_year};
use crate::conditions::{parse_ways, CarQualifiers, Offer};
use app_contracts::{
    Crash, CrashBelt, CrashFired, CrashFrom, CrashMoment, CrashOutcome, CrashPart, CrashSeat,
    CrashSide, VinDecodeSnapshot,
};
pub use knowledge::CrashLayout;
use knowledge::{
    self as data, CrashForce, CrashNumber, CrashRecordCheck, CrashRecordParts, CrashSeries,
    KnowledgeStore, VehicleContext, CRASH_RECORD_CLAIM, CRASH_RECORD_PARTS_CLAIM,
    CRASH_RECORD_PARTS_ID,
};

/// What is said to have been fired later than this was not fired at all.
const FIRED_WITHIN_MS: f64 = 10_000.0;
/// No hit changes the speed of a car by more, and none goes faster.
const CHANGE_AT_MOST: f64 = 250.0;
const SPEED_AT_MOST: f64 = 400.0;
const GONE_AT_MOST: f64 = 3_000_000.0;
/// The hit came from a corner where the smaller of the two changes of speed is
/// so much of the larger.
const A_CORNER_FROM: f64 = 0.4;
/// The clock beside the moments goes on by no more than this in all of them,
/// whatever it counts in; and by something, where there are so many.
const CLOCK_GOES_ON_BY: f64 = 10_000.0;
const CLOCK_GOES_ON_IN: usize = 4;

/// The record of one car, with the module that keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct CarCrashRecord {
    pub ecu_family: String,
    pub records: Vec<u16>,
    pub waits_s: u16,
    pub layout: CrashLayout,
    /// Where the driver sits, by the car's number.
    pub driver: Option<CrashSide>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CrashRecordOffer {
    /// SDD reads none of this car.
    NoCheck,
    /// The library is of an edition from before it: whether the car has one is
    /// not known.
    NotInData,
    Ready(Box<CarCrashRecord>),
}

pub(crate) fn of_car(
    store: &KnowledgeStore,
    context: &VehicleContext,
    mut car: CarQualifiers,
    number: Option<&VinDecodeSnapshot>,
) -> CrashRecordOffer {
    let its = parts(store, CRASH_RECORD_PARTS_ID, CRASH_RECORD_PARTS_CLAIM);
    let Some(CrashRecordParts {
        module,
        records,
        waits_s,
        layouts,
    }) = its
    else {
        return CrashRecordOffer::NotInData;
    };
    let number = number.filter(|decoded| decoded.valid);
    say_by_number(&mut car, context, number);
    let year = number.and_then(|decoded| decoded.model_year);
    let checks: Vec<CrashRecordCheck> = of_the_programme(store, context, CRASH_RECORD_CLAIM);
    let kind = checks.into_iter().find(|check| {
        let when = check.when.as_deref();
        say_the_year(&mut car, year, when);
        let ways = when.map(parse_ways);
        // What is not known of the car is no reason to pass it over: the
        // module itself says whether it has a record.
        !ways.as_ref().is_some_and(Vec::is_empty)
            && car.offer(&ways.unwrap_or_default()) != Offer::Fails
    });
    let layout = kind.and_then(|kind| layouts.into_iter().nth(kind.layout.into()));
    match (layout, module_named(store, context, &module)) {
        (Some(layout), Some(ecu_family)) => CrashRecordOffer::Ready(Box::new(CarCrashRecord {
            ecu_family,
            records,
            waits_s,
            layout,
            driver: sits(number),
        })),
        _ => CrashRecordOffer::NoCheck,
    }
}

fn sits(number: Option<&VinDecodeSnapshot>) -> Option<CrashSide> {
    let mut attributes = number?.attributes.iter();
    let wheel = attributes.find(|one| one.name == "Driver")?;
    [("LHD", CrashSide::Left), ("RHD", CrashSide::Right)]
        .into_iter()
        .find(|(word, _)| wheel.value.starts_with(word))
        .map(|(_, side)| side)
}

// ------------------------------------------------------------- the record

/// What the module's answer to one request for a record says.
#[derive(Clone, Debug, PartialEq)]
pub enum CrashTold {
    /// Nothing has ever been written there.
    Nothing,
    /// It is not of the kind the car's data describe.
    NotUnderstood,
    Crash(Box<Crash>),
}

pub fn told(layout: &CrashLayout, answer: &[u8]) -> CrashTold {
    if is_blank(layout, answer) {
        return CrashTold::Nothing;
    }
    let beginnings = layout.earlier.iter().map(|earlier| Answer {
        layout,
        bytes: answer,
        earlier: *earlier,
    });
    let fits: Vec<(Answer<'_>, Moments)> = beginnings
        .filter_map(|answer| Some((answer, answer.fits()?)))
        .collect();
    // Of two places it might begin at, the one whose clock goes on.
    let sure: Vec<_> = fits.iter().filter(|(_, moments)| moments.goes_on).collect();
    match (sure.as_slice(), fits.as_slice()) {
        ([(answer, moments)], _) | ([], [(answer, moments)]) => answer.told(moments),
        _ => CrashTold::NotUnderstood,
    }
}

/// Every byte alike but those that say how often the ignition has been switched
/// on by now: these are not the record's.
fn is_blank(layout: &CrashLayout, answer: &[u8]) -> bool {
    let now = layout.cycle_now;
    let furthest = layout.earlier.iter().max().copied().unwrap_or_default();
    let counts =
        usize::from(now.at.saturating_sub(furthest))..usize::from(now.at) + usize::from(now.length);
    let mut others = answer
        .iter()
        .enumerate()
        .filter(|(at, _)| !counts.contains(at))
        .map(|(_, byte)| *byte);
    let first = others.next();
    matches!(first, None | Some(0x00 | 0xFF)) && others.all(|byte| Some(byte) == first)
}

/// The moments before the hit, the oldest first, by their places.
struct Moments {
    places: Vec<u16>,
    /// The clock beside them bears the order out.
    goes_on: bool,
}

/// The answer, read as if the record began so many bytes before the first.
#[derive(Clone, Copy)]
struct Answer<'a> {
    layout: &'a CrashLayout,
    bytes: &'a [u8],
    earlier: u16,
}

impl Answer<'_> {
    fn some(&self, at: u16, length: u16) -> Option<&[u8]> {
        let at = usize::from(at.checked_sub(self.earlier)?);
        self.bytes.get(at..at + usize::from(length))
    }

    fn byte(&self, at: u16) -> Option<u8> {
        self.some(at, 1).map(|bytes| bytes[0])
    }

    fn number(&self, of: &CrashNumber) -> Option<f64> {
        let mut bytes = self.some(of.at, of.length.into())?.to_vec();
        if of.low_first {
            bytes.reverse();
        }
        let whole = bytes
            .iter()
            .fold(0i64, |number, byte| number << 8 | i64::from(*byte));
        let range = 1i64 << (8 * bytes.len());
        let whole = match of.signed && whole >= range / 2 {
            true => whole - range,
            false => whole,
        };
        Some(whole as f64 * of.scale + of.offset)
    }

    fn nth(&self, of: &CrashSeries, place: u16) -> Option<f64> {
        self.number(&CrashNumber {
            at: of.first.at + place * of.every,
            ..of.first
        })
    }

    /// The moments, where this is a record of the kind that begins here.
    fn fits(&self) -> Option<Moments> {
        let reaches = |(at, length)| self.some(at, length).is_some();
        let says = |words: &data::CrashWords| {
            self.byte(words.at)
                .is_some_and(|byte| words.is.contains(&byte))
        };
        if !self.layout.spans().into_iter().all(reaches) || !self.layout.words.iter().all(says) {
            return None;
        }
        let before = &self.layout.before;
        let count = u16::from(before.count);
        let mut places: Vec<u16> = match before.ring {
            None => (0..count).collect(),
            Some(ring) => {
                let [start, filled] =
                    [ring.start, ring.filled].map(|at| self.byte(at).map(u16::from));
                let (start, filled) = (start?, filled?);
                if start >= count || filled > count {
                    return None;
                }
                (0..filled).map(|one| (start + one) % count).collect()
            }
        };
        let brake = &before.brake;
        let knows = |place: &u16| {
            let said = self.byte(brake.at + place * brake.every);
            let mut words = brake.pressed.iter().chain(&brake.released);
            said.is_some_and(|said| words.any(|one| *one == said) || brake.untold.contains(&said))
        };
        if !places.iter().all(knows) {
            return None;
        }
        let goes_on = match &before.clock {
            None => false,
            Some(clock) => self.in_time(clock, &mut places)?,
        };
        Some(Moments { places, goes_on })
    }

    /// Puts the moments in the order of their clock, which may turn back once,
    /// where the round of them begins. None where it is no clock, and false
    /// where it stands still.
    fn in_time(&self, clock: &CrashSeries, places: &mut [u16]) -> Option<bool> {
        let at = |place: &u16| self.nth(clock, *place);
        let turn = |places: &[u16]| {
            let mut pairs = places.windows(2);
            pairs.position(|two| at(&two[1]) < at(&two[0]))
        };
        if let Some(turn) = turn(places) {
            places.rotate_left(turn + 1);
        }
        let ends = places.first().and_then(at).zip(places.last().and_then(at));
        let by = ends.map_or(0.0, |(first, last)| last - first);
        if turn(places).is_some() || by > CLOCK_GOES_ON_BY {
            return None;
        }
        Some(by > 0.0 && places.len() >= CLOCK_GOES_ON_IN)
    }

    fn told(&self, moments: &Moments) -> CrashTold {
        let layout = self.layout;
        let state = self.byte(layout.state.at);
        if state.is_some() && state == layout.state.empty {
            return CrashTold::Nothing;
        }
        let said = layout
            .outcome
            .and_then(|bits| Some((bits, self.byte(bits.at)?)));
        let by_word = said.and_then(|(bits, said)| {
            [
                (bits.airbags, CrashOutcome::Airbags),
                (bits.others, CrashOutcome::Others),
                (bits.nothing, CrashOutcome::Nothing),
            ]
            .into_iter()
            .find(|(bit, _)| said & bit != 0)
            .map(|(_, outcome)| outcome)
        });
        let fired = self.fired();
        let [lengthways, sideways] =
            [&layout.lengthways, &layout.sideways].map(|of| self.force(of));
        let has_fired = fired.as_ref().is_some_and(|fired| !fired.is_empty());
        let is_hit = [&lengthways, &sideways]
            .iter()
            .any(|force| force.is_some_and(|(change, _)| change != 0.0));
        // One that can say what came of the hit and says nothing at all.
        if layout.outcome.is_some() && by_word.is_none() && !has_fired && !is_hit {
            return CrashTold::Nothing;
        }
        let (outcome, fired) = agreed(by_word, fired);
        let witness = self.witness(fired.as_deref().unwrap_or_default());
        let of = |force: Option<(f64, f64)>| force.map_or(0.0, |(change, _)| change);
        let from = came_from(of(lengthways), of(sideways), &witness);
        let forces = [lengthways, sideways].into_iter().flatten();
        let greatest = forces.reduce(|one, other| match other.0.abs() > one.0.abs() {
            true => other,
            false => one,
        });
        let greatest = greatest.filter(|(change, _)| *change != 0.0);
        let since = self.count(&layout.cycle_now).zip(self.count(&layout.cycle));
        CrashTold::Crash(Box::new(Crash {
            is_complete: state == Some(layout.state.complete),
            outcome,
            from,
            rolled_over: witness.over,
            change: greatest.map(|(change, _)| change.abs()),
            within: greatest.map(|(_, within)| within),
            moments: self.moments(&moments.places),
            fired,
            belts: self.belts(),
            ignitions: since
                .filter(|(now, then)| now >= then)
                .map(|(now, then)| (now - then) as u32),
            odometer: layout
                .odometer
                .and_then(|odometer| self.number(&odometer))
                .filter(|gone| (0.0..=GONE_AT_MOST).contains(gone)),
        }))
    }

    /// A count, unless it was never written.
    fn count(&self, of: &CrashNumber) -> Option<f64> {
        let is_written = |bytes: &[u8]| bytes.iter().any(|byte| *byte != 0xFF);
        self.some(of.at, of.length.into())
            .filter(|bytes| is_written(bytes))
            .and_then(|_| self.number(of))
    }

    /// The greatest change of speed one way, with its sign, and when it was
    /// reached.
    fn force(&self, of: &CrashForce) -> Option<(f64, f64)> {
        let (change, within) = match of {
            CrashForce::Greatest { greatest, when } => (self.number(greatest)?, self.number(when)?),
            CrashForce::Each { each } => (0..u16::from(each.count))
                .filter_map(|place| {
                    let within = f64::from(place) * f64::from(each.apart_ms);
                    Some((self.nth(&each.series, place)?, within))
                })
                .reduce(|one, other| match other.0.abs() > one.0.abs() {
                    true => other,
                    false => one,
                })?,
        };
        (change.abs() <= CHANGE_AT_MOST).then_some((change, within.max(0.0)))
    }

    fn moments(&self, places: &[u16]) -> Vec<CrashMoment> {
        let before = &self.layout.before;
        let last = places.len().saturating_sub(1);
        let within = |of: &CrashSeries, place: u16, most: f64| {
            self.nth(of, place)
                .filter(|number| (0.0..=most).contains(number))
        };
        let moment = |(at, place): (usize, &u16)| {
            let said = self.byte(before.brake.at + place * before.brake.every);
            let is_one_of = |words: &[u8]| said.is_some_and(|said| words.contains(&said));
            CrashMoment {
                before: (last - at) as f64 * f64::from(before.apart_ms) / 1000.0,
                speed: within(&before.speed, *place, SPEED_AT_MOST),
                pedal: within(&before.pedal, *place, 100.0),
                brake: match is_one_of(&before.brake.pressed) {
                    true => Some(true),
                    false => is_one_of(&before.brake.released).then_some(false),
                },
            }
        };
        places.iter().enumerate().map(moment).collect()
    }

    /// What was fired and when, each thing once and by its first stage. None
    /// where the lines with nothing on them say that they were fired too.
    fn fired(&self) -> Option<Vec<CrashFired>> {
        let times = &self.layout.times;
        let after = |at: u16| {
            let number = CrashNumber {
                at,
                length: times.length,
                low_first: times.low_first,
                signed: times.signed,
                scale: times.scale,
                offset: 0.0,
            };
            self.number(&number)
                .filter(|after| *after > 0.0 && *after <= FIRED_WITHIN_MS)
        };
        if times.idle.iter().any(|at| after(*at).is_some()) {
            return None;
        }
        let mut fired: Vec<CrashFired> = Vec::new();
        for line in &times.lines {
            let Some(after) = after(line.at).filter(|_| self.is_for_a_hit(line)) else {
                continue;
            };
            let part = part(line.part);
            match fired.iter_mut().find(|one| one.part == part) {
                Some(one) => one.after = one.after.min(after),
                None => fired.push(CrashFired { part, after }),
            }
        }
        fired.sort_by(|one, other| one.after.total_cmp(&other.after));
        Some(fired)
    }

    /// Where the record says what kind of hit a line was fired for, it is one
    /// there is.
    fn is_for_a_hit(&self, line: &data::CrashLine) -> bool {
        let Some((kinds, at)) = self.layout.kinds.zip(line.kind) else {
            return true;
        };
        let known = [
            kinds.front,
            kinds.rear,
            kinds.side,
            kinds.over,
            kinds.people,
            kinds.others,
        ];
        self.byte(at).is_some_and(|kind| known.contains(&kind))
    }

    /// From where the record's own sensors have the hit, apart from its
    /// numbers.
    fn witness(&self, fired: &[CrashFired]) -> Witness {
        let has = |these: &[CrashPart]| fired.iter().any(|one| these.contains(&one.part));
        let left = has(&[CrashPart::LeftSideAirbag, CrashPart::LeftCurtain]);
        let right = has(&[CrashPart::RightSideAirbag, CrashPart::RightCurtain]);
        let sides = Witness {
            left: left && !right,
            right: right && !left,
            ..Witness::default()
        };
        if let Some(sensors) = &self.layout.sensors {
            let said = sensors.at.iter().fold(0, |said, at| {
                let bytes = self.some(*at, 2).map_or([0, 0], |two| [two[0], two[1]]);
                said | match sensors.low_first {
                    true => u16::from_le_bytes(bytes),
                    false => u16::from_be_bytes(bytes),
                }
            });
            return Witness {
                front: said & sensors.front != 0,
                rear: said & sensors.rear != 0,
                left: said & sensors.left != 0,
                right: said & sensors.right != 0,
                over: said & sensors.over != 0,
            };
        }
        if let Some(kinds) = self.layout.kinds {
            let lines = self.layout.times.lines.iter();
            let is_fired = |line: &&data::CrashLine| {
                let part = part(line.part);
                fired.iter().any(|one| one.part == part)
            };
            let said: Vec<u8> = lines
                .filter(is_fired)
                .filter_map(|line| self.byte(line.kind?))
                .collect();
            let is_said = |kind: u8| said.contains(&kind);
            return Witness {
                front: is_said(kinds.front) || is_said(kinds.people),
                rear: is_said(kinds.rear),
                over: is_said(kinds.over),
                ..sides
            };
        }
        Witness {
            front: has(&[
                CrashPart::DriverAirbag,
                CrashPart::PassengerAirbag,
                CrashPart::DriverKneeAirbag,
            ]),
            ..sides
        }
    }

    fn belts(&self) -> Vec<CrashBelt> {
        let belt = |belt: &data::CrashBelt| {
            let said = self.byte(belt.at).map(|said| said & belt.mask);
            let is_one_of = |words: &[u8]| said.is_some_and(|said| words.contains(&said));
            CrashBelt {
                seat: seat(belt.seat),
                is_on: match is_one_of(&belt.on) {
                    true => Some(true),
                    false => is_one_of(&belt.off).then_some(false),
                },
            }
        };
        self.layout.belts.iter().map(belt).collect()
    }
}

/// What came of the hit by the record's own word and by the times of its
/// lines. Where they differ, what was fired is not told; and where the word
/// is the lesser of the two, nothing is.
fn agreed(
    by_word: Option<CrashOutcome>,
    fired: Option<Vec<CrashFired>>,
) -> (CrashOutcome, Option<Vec<CrashFired>>) {
    let is_airbag = |one: &CrashFired| {
        !matches!(
            one.part,
            CrashPart::DriverBelt
                | CrashPart::PassengerBelt
                | CrashPart::RearLeftBelt
                | CrashPart::RearRightBelt
                | CrashPart::SteeringColumn
                | CrashPart::Bonnet
        )
    };
    let by_times = fired.as_ref().map(|fired| match fired.as_slice() {
        [] => CrashOutcome::Nothing,
        fired if fired.iter().any(is_airbag) => CrashOutcome::Airbags,
        _ => CrashOutcome::Others,
    });
    let weighs = |outcome: CrashOutcome| match outcome {
        CrashOutcome::Airbags => 3,
        CrashOutcome::Others => 2,
        CrashOutcome::Nothing => 1,
        CrashOutcome::Untold => 0,
    };
    match (by_word, by_times) {
        (None, Some(times)) => (times, fired),
        (Some(word), Some(times)) if word == times => (word, fired),
        (Some(word), Some(times)) if weighs(word) < weighs(times) => (CrashOutcome::Untold, None),
        (Some(word), _) => (word, None),
        (None, None) => (CrashOutcome::Untold, None),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Witness {
    front: bool,
    rear: bool,
    left: bool,
    right: bool,
    over: bool,
}

/// The side the hit came from: a car hit from the front is slowed down, and one
/// hit from the left is pushed to the right. It is named only where the
/// sensors name it too, and a corner only where they do not name the side
/// opposite.
fn came_from(lengthways: f64, sideways: f64, witness: &Witness) -> Option<CrashFrom> {
    let (along, across) = (lengthways.abs(), sideways.abs());
    if along.max(across) == 0.0 {
        return None;
    }
    let (is_front, is_left) = (lengthways < 0.0, sideways > 0.0);
    let (end, other_end) = match is_front {
        true => (witness.front, witness.rear),
        false => (witness.rear, witness.front),
    };
    let (side, other_side) = match is_left {
        true => (witness.left, witness.right),
        false => (witness.right, witness.left),
    };
    let is_corner = along.min(across) >= A_CORNER_FROM * along.max(across);
    let is_along = along >= across;
    if is_corner && (end || side) && !other_end && !other_side {
        return Some(match (is_front, is_left) {
            (true, true) => CrashFrom::FrontLeft,
            (true, false) => CrashFrom::FrontRight,
            (false, true) => CrashFrom::RearLeft,
            (false, false) => CrashFrom::RearRight,
        });
    }
    match (is_along, end, side) {
        (true, true, _) if is_front => Some(CrashFrom::Front),
        (true, true, _) => Some(CrashFrom::Rear),
        (false, _, true) if is_left => Some(CrashFrom::Left),
        (false, _, true) => Some(CrashFrom::Right),
        _ => None,
    }
}

/// A part and a seat of the library's, as they are told.
pub fn part(part: data::CrashPart) -> CrashPart {
    match part {
        data::CrashPart::DriverBelt => CrashPart::DriverBelt,
        data::CrashPart::PassengerBelt => CrashPart::PassengerBelt,
        data::CrashPart::RearLeftBelt => CrashPart::RearLeftBelt,
        data::CrashPart::RearRightBelt => CrashPart::RearRightBelt,
        data::CrashPart::DriverAirbag => CrashPart::DriverAirbag,
        data::CrashPart::PassengerAirbag => CrashPart::PassengerAirbag,
        data::CrashPart::DriverKneeAirbag => CrashPart::DriverKneeAirbag,
        data::CrashPart::LeftSideAirbag => CrashPart::LeftSideAirbag,
        data::CrashPart::RightSideAirbag => CrashPart::RightSideAirbag,
        data::CrashPart::LeftCurtain => CrashPart::LeftCurtain,
        data::CrashPart::RightCurtain => CrashPart::RightCurtain,
        data::CrashPart::SteeringColumn => CrashPart::SteeringColumn,
        data::CrashPart::Bonnet => CrashPart::Bonnet,
    }
}

pub fn seat(seat: data::CrashSeat) -> CrashSeat {
    match seat {
        data::CrashSeat::Driver => CrashSeat::Driver,
        data::CrashSeat::Passenger => CrashSeat::Passenger,
        data::CrashSeat::RearLeft => CrashSeat::RearLeft,
        data::CrashSeat::RearMiddle => CrashSeat::RearMiddle,
        data::CrashSeat::RearRight => CrashSeat::RearRight,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_contracts::DecodedAttribute;

    #[test]
    fn the_driver_sits_where_the_cars_number_says_and_is_not_placed_by_a_guess() {
        let says = |name: &str, value: &str| {
            sits(Some(&VinDecodeSnapshot {
                attributes: vec![DecodedAttribute {
                    name: name.into(),
                    value: value.into(),
                }],
                ..VinDecodeSnapshot::default()
            }))
        };
        assert_eq!(says("Driver", "LHD"), Some(CrashSide::Left));
        assert_eq!(says("Driver", "RHD"), Some(CrashSide::Right));
        assert_eq!(says("Driver", "Unknown"), None);
        assert_eq!(says("Body", "LHD"), None);
        assert_eq!(sits(None), None);
    }
}
