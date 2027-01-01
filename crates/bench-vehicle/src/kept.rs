//! What the model's modules keep with their fault codes (`ADR-0052`), and
//! their clock.
//!
//! A car's faults come at moments of its life, several modules' at once: the
//! model has two behind it, drawn from its scenario's number, and every code
//! came at one of them. What a module says of that moment is written through
//! the catalogue's own descriptions, as the rest of the bench writes; the
//! numbers are made up, and marked so wherever they are shown.

use super::{battery_bytes, mixed, synthetic_reading};
use diagnostic_environment::{ReadableIdentifier, ReadableParameter};
use diagnostic_session::fault_records::{length_of, CLOCK, DISTANCE};
use std::collections::BTreeMap;
use std::time::Instant;

/// The supply voltage, the temperatures inside the car and outside it, and
/// the road speed, as SDD's snapshots name them.
const VOLTAGE: u16 = 0xDD02;
const INSIDE: u16 = 0xDD04;
const OUTSIDE: u16 = 0xDD05;
const ROAD_SPEED: u16 = 0xDD09;

/// The model's modules count tenths of a second, and have since their battery
/// was connected.
const TICKS_A_SECOND: u64 = 10;
const RUNNING_FOR_SECONDS: u64 = 400 * 86_400;
/// How far a test piece has gone: its running totals wander, and what its
/// modules wrote down is behind the least of them.
const TEST_PIECE_KILOMETRES: f64 = 108_000.0;

/// UDS status bytes: failing now and confirmed; confirmed since the codes were
/// cleared and not failing now.
const FAILING: u8 = 0x09;
const STORED: u8 = 0x28;

/// A moment of the model's past.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Moment {
    kilometres_ago: f64,
    minutes_ago: f64,
    volts: f64,
    inside: f64,
    outside: f64,
    kph: f64,
}

/// What one module can say of the moments its codes came at.
pub(super) struct Kept {
    /// The readings it writes down, in SDD's order: each with its parameters
    /// and how many bytes it takes.
    readings: Vec<(u16, Vec<ReadableParameter>, usize)>,
    clock_from: Instant,
    past: [Moment; 2],
    /// An ordinary car's faults are not all there now.
    ordinary: bool,
    kilometres: f64,
    /// Codes whose state something of the car says, and the draw does not.
    known: BTreeMap<[u8; 3], u8>,
}

/// The two moments of a scenario: one of a tired battery some time ago, and
/// one on the road not long ago; both since the codes were last erased, so
/// many kilometres ago.
fn past_of(scenario: u32, erased: f64) -> [Moment; 2] {
    let draw = |what: &str, span: u32| f64::from(mixed(&format!("{scenario}|past|{what}")) % span);
    let long_ago = (300.0 + draw("long ago", 5_000)).min(erased - 1.0);
    let lately = (2.0 + draw("lately", 150)).min(erased - 5.0);
    [
        Moment {
            kilometres_ago: long_ago,
            minutes_ago: long_ago / (15.0 + draw("a day", 45)) * 1_440.0,
            volts: 9.5 + draw("tired", 8) * 0.25,
            inside: 6.0 + draw("inside", 18),
            outside: draw("outside", 22) - 4.0,
            kph: 0.0,
        },
        Moment {
            kilometres_ago: lately,
            minutes_ago: 60.0 + lately * 20.0,
            volts: 13.5 + draw("charging", 4) * 0.25,
            inside: 18.0 + draw("inside lately", 8),
            outside: 4.0 + draw("outside lately", 20),
            kph: 30.0 + draw("speed", 80),
        },
    ]
}

impl Kept {
    /// The module's own descriptions first, then SDD's general ones.
    pub(super) fn of(
        own: &[ReadableIdentifier],
        generic: &[ReadableIdentifier],
        scenario: u32,
        kilometres: Option<f64>,
        erased: f64,
    ) -> Self {
        let described = |identifier: u16| {
            own.iter()
                .chain(generic)
                .find(|definition| definition.identifier == identifier)
        };
        Self {
            readings: [CLOCK, DISTANCE, VOLTAGE, INSIDE, OUTSIDE, ROAD_SPEED]
                .into_iter()
                .filter_map(|identifier| {
                    let definition = described(identifier)?;
                    let length = length_of(definition)?;
                    Some((identifier, definition.parameters.clone(), length))
                })
                .collect(),
            clock_from: Instant::now(),
            past: past_of(scenario, erased),
            ordinary: kilometres.is_some(),
            kilometres: kilometres.unwrap_or(TEST_PIECE_KILOMETRES),
            known: BTreeMap::new(),
        }
    }

    /// A code is failing now, or is not any more: so it is reported from here
    /// on.
    pub(super) fn is_known_to(&mut self, fault: [u8; 3], fails: bool) {
        self.known
            .insert(fault, if fails { FAILING } else { STORED });
    }

    /// The module's clock so many minutes ago; none where it is not described.
    pub(super) fn clock(&self, minutes_ago: f64) -> Option<[u8; 4]> {
        self.readings
            .iter()
            .any(|(identifier, _, length)| *identifier == CLOCK && *length == 4)
            .then(|| {
                let now = RUNNING_FOR_SECONDS * TICKS_A_SECOND
                    + self.clock_from.elapsed().as_millis() as u64 * TICKS_A_SECOND / 1_000;
                let ago = (minutes_ago * 60.0) as u64 * TICKS_A_SECOND;
                (now.saturating_sub(ago) as u32).to_be_bytes()
            })
    }

    /// The status a code is reported with.
    pub(super) fn status(&self, family: &str, fault: [u8; 3]) -> u8 {
        if let Some(known) = self.known.get(&fault) {
            return *known;
        }
        if self.ordinary && draw(family, fault, "stored") % 2 == 0 {
            STORED
        } else {
            FAILING
        }
    }

    /// When a code came first and when it was there last.
    fn moments(&self, family: &str, fault: [u8; 3]) -> [Moment; 2] {
        let first = self.past[draw(family, fault, "moment") as usize % self.past.len()];
        if self.status(family, fault) == FAILING {
            let now = Moment {
                kilometres_ago: 0.0,
                minutes_ago: 3.0,
                volts: 12.25,
                kph: 0.0,
                ..first
            };
            return [first, now];
        }
        let again = Moment {
            kilometres_ago: (first.kilometres_ago / 4.0).round(),
            minutes_ago: first.minutes_ago / 4.0,
            ..first
        };
        match draw(family, fault, "again") % 2 {
            0 => [first, first],
            _ => [first, again],
        }
    }

    /// The answer to `19 04` for a code the module holds: the first time and
    /// the last, each with its readings.
    pub(super) fn snapshot(&self, family: &str, fault: [u8; 3]) -> Vec<u8> {
        let mut answer = self.head(0x04, family, fault);
        for (number, moment) in (0u8..).zip(self.moments(family, fault)) {
            answer.extend([number, self.readings.len() as u8]);
            for (identifier, parameters, length) in &self.readings {
                answer.extend(identifier.to_be_bytes());
                let value = match *identifier {
                    CLOCK => {
                        answer.extend(self.clock(moment.minutes_ago).unwrap_or_default());
                        continue;
                    }
                    DISTANCE => {
                        let then = self.kilometres - moment.kilometres_ago;
                        let bytes =
                            synthetic_reading(family, parameters, *length, 0, false, Some(then));
                        answer.extend(bytes.unwrap_or_else(|| vec![0xFF; *length]));
                        continue;
                    }
                    VOLTAGE => moment.volts,
                    INSIDE => moment.inside,
                    OUTSIDE => moment.outside,
                    _ => moment.kph,
                };
                answer.extend(battery_bytes(value, parameters, *length));
            }
        }
        answer
    }

    /// The answer to `19 06`: the counters, pairs of a number and a value.
    pub(super) fn counters(&self, family: &str, fault: [u8; 3]) -> Vec<u8> {
        let [first, last] = self.moments(family, fault);
        let failing = self.status(family, fault) == FAILING;
        // Three times a day the ignition is switched on.
        let cycles = |moment: Moment| (moment.minutes_ago / 480.0).clamp(0.0, 250.0) as u8;
        let since_last = if failing { 0 } else { cycles(last).max(1) };
        let since_first = cycles(first).max(since_last);
        let times = if first == last {
            1
        } else {
            2 + (draw(family, fault, "times") % 6) as u8
        };
        let mut answer = self.head(0x06, family, fault);
        answer.extend([0x01, since_last, 0x02, since_last, 0x03, since_first]);
        answer.extend([0x04, times.min(since_first - since_last + 1)]);
        answer.extend([0x10, if failing { 0x7F } else { 0x80 }]);
        answer
    }

    fn head(&self, sub_function: u8, family: &str, fault: [u8; 3]) -> Vec<u8> {
        let [high, middle, low] = fault;
        let status = self.status(family, fault);
        vec![0x59, sub_function, high, middle, low, status]
    }
}

/// A draw that is the same for the same code of the same module.
fn draw(family: &str, [high, middle, low]: [u8; 3], what: &str) -> u32 {
    mixed(&format!(
        "{family}|{high:02X}{middle:02X}{low:02X}|kept|{what}"
    ))
}

/// Whether a module keeps such records at all: one family in eight does not,
/// as a module of a car may not.
pub(super) fn keeps_records(family: &str) -> bool {
    mixed(&format!("{family}|kept")) % 8 != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ORDINARY_KILOMETRES;
    use diagnostic_session::fault_records::{
        first_seen, kept_counters, kept_records, last_seen, moment_of, ClockReading,
    };
    use std::collections::BTreeMap;

    fn described(identifier: u16, encoding: &str, unit: &str) -> ReadableIdentifier {
        ReadableIdentifier {
            identifier,
            parameters: vec![ReadableParameter {
                name: format!("{identifier:04X}"),
                encoding: Some(encoding.into()),
                unit: Some(unit.into()),
                name_texts: BTreeMap::new(),
                encoding_texts: BTreeMap::new(),
            }],
            evidence: Vec::new(),
            validation_state: diagnostic_environment::ValidationState::SourceBacked,
            qualification: diagnostic_environment::ReadableQualification::Module,
        }
    }

    /// What the model writes is what SDD's rules read: a code came before it
    /// was there last, no later than now, and its counters agree with that.
    #[test]
    fn the_models_codes_have_a_past_the_rules_can_read() {
        let one = "scale=1;offset=0;offset_first=true";
        let definitions = [
            described(CLOCK, "bytes=0..3;size=4;mask=all;scale=0.01", "s"),
            described(
                DISTANCE,
                &format!("bytes=0..2;size=3;mask=0xffffff;{one}"),
                "km",
            ),
            described(
                VOLTAGE,
                "size=1;mask=0xff;scale=0.25;offset=0;offset_first=true",
                "V",
            ),
        ];
        let mut failing = 0;
        for scenario in 1..40u32 {
            let kilometres = Some(ORDINARY_KILOMETRES);
            let kept = Kept::of(&definitions, &[], scenario, kilometres, 21_460.0);
            let fault = [0xC1, scenario as u8, 0x87];
            let answer = kept.snapshot("SYNTHMOD", fault);
            assert_eq!(answer[..2], [0x59, 0x04]);
            assert_eq!(answer[2..5], fault);
            let (records, whole) = kept_records(&answer[6..], &definitions);
            assert!(whole, "{answer:02X?}");
            let first = first_seen(&records).unwrap();
            let last = last_seen(&records).unwrap();
            assert!(first.distance <= last.distance && last.distance <= Some(118_000));
            assert!(first.clock <= last.clock);
            assert_eq!(first.readings.len(), 1);
            let now = ClockReading {
                ticks: u64::from(u32::from_be_bytes(kept.clock(0.0).unwrap())),
                unix_ms: 1_766_700_000_000,
            };
            assert!(moment_of(last.clock.unwrap(), now, 10.0).is_some());

            let counters = kept_counters(&kept.counters("SYNTHMOD", fault)[6..]).unwrap();
            assert!(counters.cycles_since_last <= counters.cycles_since_first);
            assert!(counters.occurrences >= Some(1));
            let there = kept.status("SYNTHMOD", fault) & 0x01 != 0;
            assert_eq!(counters.test_now == Some(127), there);
            assert_eq!(counters.cycles_since_last == Some(0), there);
            failing += u32::from(there);
        }
        assert!((5..35).contains(&failing), "some there now, some not");
    }
}
