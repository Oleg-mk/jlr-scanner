//! What the airbags' module of the bench's car remembers of a crash
//! (`ADR-0060`), written down as its own kind of record is.
//!
//! The hits are made up. Where in the record each thing stands is taken from
//! the library, so the model shows every kind there is; whether the library
//! has them where a car does, only a car can say.

use crate::BenchCrashes;
use app_contracts::{CrashPart, CrashSeat, VehicleContextInput};
use diagnostic_session::crash_record::{part, seat, CarCrashRecord, CrashRecordOffer};
use diagnostic_session::KnowledgeLibrary;
use knowledge::{CrashForce, CrashLayout, CrashNumber, CrashSeries};
use std::collections::BTreeMap;

/// How far the car goes from one switching on of its ignition to the next.
const GOES_IN_BETWEEN: f64 = 12.0;
/// How often it has been switched on by now.
const SWITCHED_ON: u32 = 6_140;
/// What the car's clock says at the first of the moments, and how far it goes
/// on from one to the next.
const CLOCK: (f64, f64) = (84_200.0, 500.0);
/// SDD says of this code that the module has two crashes stored, and takes no
/// more.
const FULL: [u8; 3] = [0x91, 0x93, 0x00];

/// One moment before the hit: how fast, how far the accelerator was pressed,
/// and whether the brake was.
type Moment = (f64, f64, bool);

struct Hit {
    /// The greatest change of speed lengthways and sideways, in km/h, each
    /// with the moment it was reached, in milliseconds.
    lengthways: (f64, f64),
    sideways: (f64, f64),
    /// Every half second, the last of them the hit.
    before: [Moment; 11],
    fired: &'static [(CrashPart, f64)],
    buckled: &'static [CrashSeat],
    is_from_the_front: bool,
    /// The ignition has been switched on so many times since.
    since: u32,
}

/// From the front and the left, and the airbags went off.
const FRONT: Hit = Hit {
    lengthways: (-31.0, 120.0),
    sideways: (13.0, 90.0),
    before: [
        (72.0, 18.0, false),
        (72.0, 18.0, false),
        (73.0, 20.0, false),
        (72.0, 18.0, false),
        (72.0, 16.0, false),
        (71.0, 14.0, false),
        (71.0, 10.0, false),
        (70.0, 0.0, false),
        (66.0, 0.0, true),
        (60.0, 0.0, true),
        (54.0, 0.0, true),
    ],
    fired: &[
        (CrashPart::DriverBelt, 14.0),
        (CrashPart::PassengerBelt, 14.0),
        (CrashPart::DriverAirbag, 18.0),
        (CrashPart::DriverKneeAirbag, 22.0),
        (CrashPart::LeftCurtain, 26.0),
    ],
    buckled: &[CrashSeat::Driver, CrashSeat::Passenger],
    is_from_the_front: true,
    since: 412,
};

/// Driven into from behind while it stood with the brake held: too light a hit
/// for the airbags.
const REAR: Hit = Hit {
    lengthways: (11.0, 90.0),
    sideways: (-1.0, 60.0),
    before: [
        (14.0, 0.0, true),
        (11.0, 0.0, true),
        (7.0, 0.0, true),
        (3.0, 0.0, true),
        (0.0, 0.0, true),
        (0.0, 0.0, true),
        (0.0, 0.0, true),
        (0.0, 0.0, true),
        (0.0, 0.0, true),
        (0.0, 0.0, true),
        (0.0, 0.0, true),
    ],
    fired: &[],
    buckled: &[CrashSeat::Driver],
    is_from_the_front: false,
    since: 1_206,
};

/// What the airbags' module says for itself, whatever else it does.
pub(crate) struct Airbags {
    pub family: String,
    /// By the identifier; nothing where it refuses, having nothing to give.
    pub answers: BTreeMap<u16, Option<Vec<u8>>>,
    pub codes: Vec<[u8; 3]>,
}

impl Airbags {
    /// None where SDD reads no such record of the car.
    pub fn of(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        vin: &str,
        configuration: Option<&BTreeMap<String, String>>,
        crashes: BenchCrashes,
        kilometres: f64,
    ) -> Option<Self> {
        let CrashRecordOffer::Ready(its) = library.crash_record(input, Some(vin), configuration)
        else {
            return None;
        };
        let CarCrashRecord {
            ecu_family: family,
            records,
            layout,
            ..
        } = *its;
        // One without airbags goes into the first of its records, one with
        // them into the second.
        let hits = match crashes {
            BenchCrashes::None | BenchCrashes::AnotherCars => [None, None],
            BenchCrashes::Fired => [None, Some(FRONT)],
            BenchCrashes::Struck => [Some(REAR), None],
            BenchCrashes::Both => [
                Some(Hit {
                    since: 2_310,
                    ..REAR
                }),
                Some(FRONT),
            ],
        };
        let hits = hits.into_iter().chain(std::iter::repeat_with(|| None));
        let mut answers: BTreeMap<u16, Option<Vec<u8>>> = records
            .into_iter()
            .zip(hits)
            .enumerate()
            .map(|(place, (record, hit))| {
                let written = hit.map(|hit| written(&layout, place, &hit, kilometres));
                (record, written)
            })
            .collect();
        if crashes == BenchCrashes::AnotherCars {
            answers.insert(crate::VIN_IDENTIFIER, Some(anothers(vin)));
        }
        let is_full = crashes == BenchCrashes::Both;
        Some(Self {
            family,
            answers,
            codes: is_full.then_some(FULL).into_iter().collect(),
        })
    }
}

/// The number of another car of the same make.
fn anothers(vin: &str) -> Vec<u8> {
    let mut number = vin.as_bytes().to_vec();
    for digit in number.iter_mut().rev().take(6) {
        if digit.is_ascii_digit() {
            *digit = b'0' + (*digit - b'0' + 3) % 10;
        }
    }
    number
}

/// The hit as this kind of record has it.
fn written(layout: &CrashLayout, place: usize, hit: &Hit, kilometres: f64) -> Vec<u8> {
    let mut record = Record {
        bytes: vec![0; layout.length.into()],
    };
    for words in &layout.words {
        record.put(words.at, words.is[0]);
    }
    record.put(layout.state.at, layout.state.complete);
    let is_airbag = |(part, _): &(CrashPart, f64)| {
        !matches!(part, CrashPart::DriverBelt | CrashPart::PassengerBelt)
    };
    if let Some(bits) = &layout.outcome {
        let came = match hit.fired {
            [] => bits.nothing,
            fired if fired.iter().any(is_airbag) => bits.airbags,
            _ => bits.others,
        };
        record.put(bits.at, came);
    }
    record.force(&layout.lengthways, hit.lengthways);
    record.force(&layout.sideways, hit.sideways);

    let before = &layout.before;
    let count = usize::from(before.count);
    // Round and round, from somewhere in the middle.
    let start = before.ring.map_or(0, |_| count * 2 / 3);
    if let Some(ring) = before.ring {
        record.put(ring.start, start as u8);
        record.put(ring.filled, before.count);
    }
    for moment in 0..count {
        let at = ((start + moment) % count) as u16;
        let ago = (count - 1 - moment).min(hit.before.len() - 1);
        let (speed, pedal, brake) = hit.before[hit.before.len() - 1 - ago];
        record.nth(&before.speed, at, speed);
        record.nth(&before.pedal, at, pedal);
        if let Some(clock) = &before.clock {
            record.nth(clock, at, CLOCK.0 + CLOCK.1 * moment as f64);
        }
        let words = match brake {
            true => &before.brake.pressed,
            false => &before.brake.released,
        };
        record.put(before.brake.at + at * before.brake.every, words[0]);
    }

    let times = &layout.times;
    let mut written = Vec::new();
    for line in &times.lines {
        let mut fired = hit.fired.iter();
        let its = fired.find(|(which, _)| *which == part(line.part));
        // The second stage of an airbag is the same airbag, a little later.
        let is_second = written.contains(&line.part);
        written.push(line.part);
        let after = its.map_or(0.0, |(_, after)| after + if is_second { 10.0 } else { 0.0 });
        record.number(
            &CrashNumber {
                at: line.at,
                length: times.length,
                low_first: times.low_first,
                signed: times.signed,
                scale: times.scale,
                offset: 0.0,
            },
            after,
        );
        if let (Some(at), Some(kinds)) = (line.kind, layout.kinds) {
            let kind = match hit.is_from_the_front {
                true => kinds.front,
                false => kinds.rear,
            };
            record.put(at, if its.is_some() { kind } else { 0xFF });
        }
    }
    if let Some(sensors) = &layout.sensors {
        let its = match hit.is_from_the_front {
            true => sensors.front,
            false => sensors.rear,
        };
        // One of those that look that way.
        let one = its & its.wrapping_neg();
        let bytes = match sensors.low_first {
            true => one.to_le_bytes(),
            false => one.to_be_bytes(),
        };
        for (step, byte) in (0..).zip(bytes) {
            record.put(sensors.at[0] + step, byte);
        }
    }
    for belt in &layout.belts {
        let words = match hit.buckled.contains(&seat(belt.seat)) {
            true => &belt.on,
            false => &belt.off,
        };
        let others = record.bytes[usize::from(belt.at)] & !belt.mask;
        record.put(belt.at, others | words[0]);
    }
    record.number(&layout.cycle, f64::from(SWITCHED_ON - hit.since));
    record.number(&layout.cycle_now, f64::from(SWITCHED_ON));
    if let Some(odometer) = &layout.odometer {
        let gone = f64::from(hit.since) * GOES_IN_BETWEEN;
        record.number(odometer, (kilometres - gone).max(0.0));
    }
    // It may begin a few bytes nearer: one of them does, and is as long.
    let earlier = layout.earlier[place % layout.earlier.len()];
    record.bytes.rotate_left(earlier.into());
    record.bytes
}

struct Record {
    bytes: Vec<u8>,
}

impl Record {
    fn put(&mut self, at: u16, byte: u8) {
        self.bytes[usize::from(at)] = byte;
    }

    fn number(&mut self, of: &CrashNumber, value: f64) {
        let raw = ((value - of.offset) / of.scale).round() as i64;
        let length = usize::from(of.length);
        let mut bytes = raw.to_be_bytes()[8 - length..].to_vec();
        if of.low_first {
            bytes.reverse();
        }
        let at = usize::from(of.at);
        self.bytes[at..at + length].copy_from_slice(&bytes);
    }

    fn nth(&mut self, of: &CrashSeries, place: u16, value: f64) {
        let at = of.first.at + place * of.every;
        self.number(&CrashNumber { at, ..of.first }, value);
    }

    /// The change of speed: the greatest and its moment, or as it grew.
    fn force(&mut self, of: &CrashForce, (change, within): (f64, f64)) {
        match of {
            CrashForce::Greatest { greatest, when } => {
                self.number(greatest, change);
                self.number(when, within);
            }
            CrashForce::Each { each } => {
                for place in 0..u16::from(each.count) {
                    let after = f64::from(place) * f64::from(each.apart_ms);
                    let grown = change * (after / within).min(1.0);
                    self.nth(&each.series, place, grown);
                }
            }
        }
    }
}
