//! What a module keeps with a fault code it has set (`ADR-0052`).
//!
//! When a module sets a code it writes down what it read at that moment - its
//! clock, the distance travelled, the supply voltage, the temperatures and
//! whatever else its maker chose - for the first time and for the last, and
//! it counts how often the fault has come and how many operation cycles have
//! gone since. SDD asks for both after every reading of the codes, shows them
//! with each code and puts together the codes that came at one distance; this
//! is how their bytes are told, by SDD's rules.
//!
//! The readings are SDD's own identifiers, described by the catalogue a live
//! read uses. Nothing here is sent; the asking is `uds-execution`'s.

use crate::decode::{decode_parameters, parse_encoding, DecodedParameter};
use diagnostic_environment::ReadableIdentifier;
use std::collections::{BTreeMap, BTreeSet};
use uds_execution::snapshot_records;

/// A module's clock and its distance: every snapshot of SDD's begins with the
/// two, and both can be read of the module now.
pub const CLOCK: u16 = 0xDD00;
pub const DISTANCE: u16 = 0xDD01;
/// How many bytes they take where a module's own list says nothing of them.
const CLOCK_BYTES: usize = 4;
const DISTANCE_BYTES: usize = 3;
/// The temperatures inside the car and outside it: a byte of all zeros or all
/// ones, -40 and 215 degrees, is no reading of theirs, and SDD shows none.
const TEMPERATURES: [u16; 2] = [0xDD04, 0xDD05];

/// The records' numbers as SDD explains them: the first time since the codes
/// were cleared that a possible fault was seen, and the last; the first and
/// the last time it was confirmed.
const FIRST_SEEN: [u8; 2] = [0x00, 0x10];
const LAST_SEEN: [u8; 2] = [0x01, 0x11];

/// No car has gone further, where the car itself does not say how far it has.
const FURTHEST_KILOMETRES: f64 = 500_000.0;
/// Codes whose distances are no further apart than this came together.
const ONE_EVENT_KILOMETRES: f64 = 1.0;

/// One moment a module wrote down with a code.
#[derive(Clone, Debug, PartialEq)]
pub struct KeptRecord {
    pub number: u8,
    /// The module's clock and its distance then, as it counts them.
    pub clock: Option<u64>,
    pub distance: Option<u64>,
    /// Everything else it wrote down, decoded.
    pub readings: Vec<DecodedParameter>,
}

/// The first record with one of `numbers`, in their order.
fn by_number(records: &[KeptRecord], numbers: [u8; 2]) -> Option<&KeptRecord> {
    numbers
        .iter()
        .find_map(|number| records.iter().find(|record| record.number == *number))
}

/// The first time the module saw the fault.
pub fn first_seen(records: &[KeptRecord]) -> Option<&KeptRecord> {
    by_number(records, FIRST_SEEN)
}

/// The last time it saw it.
pub fn last_seen(records: &[KeptRecord]) -> Option<&KeptRecord> {
    by_number(records, LAST_SEEN)
}

/// How many bytes a described identifier's reading takes: the whole length
/// the catalogue gives it, not the last byte a parameter uses.
pub fn length_of(definition: &ReadableIdentifier) -> Option<usize> {
    definition
        .parameters
        .iter()
        .filter_map(|parameter| parameter.encoding.as_deref())
        .map(parse_encoding)
        .filter_map(|encoding| encoding.size.or(encoding.bytes.map(|(_, to)| to + 1)))
        .max()
}

/// How many bytes of a snapshot a reading takes; none where nothing says.
fn written_in(identifier: u16, described: Option<&ReadableIdentifier>) -> Option<usize> {
    described.and_then(length_of).or(match identifier {
        CLOCK => Some(CLOCK_BYTES),
        DISTANCE => Some(DISTANCE_BYTES),
        _ => None,
    })
}

/// The module's clock or its distance as it counts now, read of it live: the
/// count is where a snapshot has it, and what an answer may hold after it is
/// another value.
pub fn counted_now(
    identifier: u16,
    data: &[u8],
    definitions: &[ReadableIdentifier],
) -> Option<u64> {
    let described = definitions
        .iter()
        .find(|definition| definition.identifier == identifier);
    let bytes = written_in(identifier, described)?.min(data.len());
    count_of(&data[..bytes])
}

/// The records of a snapshot, told by the module's own definitions. Whether
/// every byte could be told comes with them.
///
/// SDD's viewer ends at a reading its lists do not describe. Its list of codes
/// does not: it finds a code's time and distance by their two identifiers
/// standing one after the other, wherever they stand. So does this: the
/// records after such a reading are taken up again where the two stand behind
/// a record's head.
pub fn kept_records(data: &[u8], definitions: &[ReadableIdentifier]) -> (Vec<KeptRecord>, bool) {
    let by_identifier: BTreeMap<u16, &ReadableIdentifier> = definitions
        .iter()
        .map(|definition| (definition.identifier, definition))
        .collect();
    let bytes_of = |identifier: u16| {
        let described = by_identifier.get(&identifier);
        written_in(identifier, described.copied())
    };
    let mut records = Vec::new();
    let mut whole = true;
    let mut rest = data.to_vec();
    loop {
        let told = snapshot_records(&rest, bytes_of);
        for record in told.records {
            let mut kept = KeptRecord {
                number: record.number,
                clock: None,
                distance: None,
                readings: Vec::new(),
            };
            // An identifier met again begins the record's next sample; the
            // first is the moment itself.
            let mut met = BTreeSet::new();
            for reading in record.readings {
                if !met.insert(reading.identifier) {
                    continue;
                }
                match reading.identifier {
                    CLOCK => kept.clock = count_of(&reading.data),
                    DISTANCE => kept.distance = count_of(&reading.data),
                    identifier => {
                        if TEMPERATURES.contains(&identifier) && no_reading(&reading.data) {
                            continue;
                        }
                        let parameters = by_identifier
                            .get(&identifier)
                            .map(|definition| definition.parameters.as_slice())
                            .unwrap_or_default();
                        kept.readings.extend(
                            decode_parameters(parameters, &reading.data)
                                .into_iter()
                                .filter(|value| value.value.is_some() || value.state.is_some()),
                        );
                    }
                }
            }
            records.push(kept);
        }
        if told.unread.is_empty() {
            return (records, whole);
        }
        whole = false;
        match next_record(&told.unread) {
            Some(at) => rest = told.unread[at..].to_vec(),
            None => return (records, whole),
        }
    }
}

/// Where the next record begins in bytes that could not be told: its number
/// and its count of readings, then the clock and the distance side by side.
fn next_record(unread: &[u8]) -> Option<usize> {
    let [clock, distance] = [CLOCK.to_be_bytes(), DISTANCE.to_be_bytes()];
    let head = 2;
    let beside = head + clock.len() + CLOCK_BYTES;
    (1..unread.len()).find(|&at| {
        let record = &unread[at..];
        FIRST_SEEN
            .iter()
            .chain(&LAST_SEEN)
            .any(|number| record.first() == Some(number))
            && record.get(1).is_some_and(|count| *count >= 2)
            && record.get(head..head + clock.len()) == Some(&clock[..])
            && record.get(beside..beside + distance.len()) == Some(&distance[..])
    })
}

/// The scale the catalogue gives a module's distance, in kilometres to one
/// count; none where its list has no distance.
pub fn distance_scale(definitions: &[ReadableIdentifier]) -> Option<f64> {
    definitions
        .iter()
        .find(|definition| definition.identifier == DISTANCE)?
        .parameters
        .iter()
        .find_map(|parameter| parse_encoding(parameter.encoding.as_deref()?).scale)
}

/// The count some bytes hold; none where they are all zeros or all ones, which
/// is what a module writes that had no reading then.
fn count_of(bytes: &[u8]) -> Option<u64> {
    if no_reading(bytes) || bytes.len() > 8 {
        return None;
    }
    Some(
        bytes
            .iter()
            .fold(0, |count, byte| (count << 8) | u64::from(*byte)),
    )
}

fn no_reading(bytes: &[u8]) -> bool {
    bytes.iter().all(|byte| *byte == 0x00) || bytes.iter().all(|byte| *byte == 0xFF)
}

/// The counters a module keeps of one code, each a byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeptCounters {
    /// Operation cycles since the fault was there last, those of them in
    /// which the test ran and passed, and the cycles since it was there first.
    pub cycles_since_last: Option<u8>,
    pub passed_since_last: Option<u8>,
    pub cycles_since_first: Option<u8>,
    /// How many times it has been there.
    pub occurrences: Option<u8>,
    /// The state of the module's own test now: above nothing it is failing,
    /// at 127 it has failed; below nothing it passes; at nothing it has not run.
    pub test_now: Option<i8>,
}

/// A code's counters: pairs of a number and a value, as SDD reads them. None
/// where there are none, or where the bytes do not make pairs.
pub fn kept_counters(data: &[u8]) -> Option<KeptCounters> {
    if data.is_empty() || data.len() % 2 != 0 {
        return None;
    }
    let mut counters = KeptCounters::default();
    for pair in data.chunks_exact(2) {
        let value = pair[1];
        match pair[0] {
            0x01 => counters.cycles_since_last = Some(value),
            0x02 => counters.passed_since_last = Some(value),
            0x03 => counters.cycles_since_first = Some(value),
            0x04 => counters.occurrences = Some(value),
            0x10 => counters.test_now = Some(i8::from_be_bytes([value])),
            _ => {}
        }
    }
    Some(counters)
}

/// A module's clock as it answered, and this computer's time when it did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockReading {
    pub ticks: u64,
    pub unix_ms: u64,
}

/// The paces SDD's data gives a module's clock, in ticks a second: hundredths
/// of a second, tenths, seconds, minutes. It gives one clock more than one of
/// them, so none is taken from it.
const PACES: [f64; 4] = [100.0, 10.0, 1.0, 1.0 / 60.0];

/// How fast a module's clock goes, from two readings of it on this car. None
/// where they do not tell: it moved by a tick or not at all, or no pace of
/// SDD's explains how far it did.
pub fn clock_pace(before: ClockReading, after: ClockReading) -> Option<f64> {
    let gone = after.ticks.checked_sub(before.ticks)? as f64;
    let seconds = after.unix_ms.checked_sub(before.unix_ms)? as f64 / 1000.0;
    if gone < 2.0 {
        return None;
    }
    let mut fitting = PACES
        .into_iter()
        .filter(|pace| (gone - pace * seconds).abs() <= (0.2 * pace * seconds).max(1.0));
    match (fitting.next(), fitting.next()) {
        (Some(pace), None) => Some(pace),
        _ => None,
    }
}

/// This computer's time when a module's clock stood at `ticks`. None for a
/// time the clock has not reached: it has begun again since, as one does whose
/// battery was off.
pub fn moment_of(ticks: u64, now: ClockReading, pace: f64) -> Option<u64> {
    let gone = now.ticks.checked_sub(ticks)? as f64 / pace * 1000.0;
    now.unix_ms.checked_sub(gone as u64)
}

/// How a module counts the car's distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModuleDistance {
    /// Its count now, where it gives one.
    now: Option<u64>,
    /// Kilometres to one count, and how far its count is behind the car.
    per_count: f64,
    behind: f64,
    /// The car's own distance, where it is known.
    car: Option<f64>,
}

/// A distance a module wrote down with a code.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeptDistance {
    pub kilometres: f64,
    /// How long ago, in kilometres; none where the car's distance is not known.
    pub ago: Option<f64>,
}

impl ModuleDistance {
    /// SDD's list takes the count as kilometres, and its catalogue scales some
    /// modules' by a tenth, on a car wrongly (`ADR-0024`): whichever brings the
    /// module's count now nearer to the car's distance is how it counts. One
    /// that is still behind it - fitted later, or a counter that began again -
    /// is that far behind in what it wrote down as well.
    pub fn of(now: Option<u64>, by_catalogue: Option<f64>, car: Option<f64>) -> Self {
        /// Modules of one car differ by a little, and the car may have been
        /// driven since its distance was read.
        const ALIKE: f64 = 20.0;
        let mut found = Self {
            now,
            per_count: 1.0,
            behind: 0.0,
            car,
        };
        let (Some(count), Some(car)) = (now, car) else {
            return found;
        };
        let off = |per_count: f64| (count as f64 * per_count - car).abs();
        if let Some(scale) = by_catalogue.filter(|scale| *scale > 0.0) {
            if off(scale) < off(1.0) {
                found.per_count = scale;
            }
        }
        let behind = car - count as f64 * found.per_count;
        if behind > ALIKE {
            found.behind = behind;
        }
        found
    }

    /// A count the module wrote down, in the car's kilometres. None for one
    /// the module has not reached, or the car, or any car.
    pub fn at(&self, count: u64) -> Option<KeptDistance> {
        let kilometres = count as f64 * self.per_count + self.behind;
        let ago = match self.now {
            Some(now) => Some(now.checked_sub(count)? as f64 * self.per_count),
            None => self.car.map(|car| car - kilometres),
        };
        let reached = self.now.is_some() && self.car.is_some()
            || kilometres <= self.car.unwrap_or(FURTHEST_KILOMETRES);
        reached.then_some(KeptDistance { kilometres, ago })
    }
}

/// Which codes came together, by the distance each came at first: SDD's rule,
/// where one belongs to the event of the code before it while it is no more
/// than a kilometre further. The number of each one's event, in the order of
/// the distance; none for a code without one.
pub fn events(kilometres: &[Option<f64>]) -> Vec<Option<u32>> {
    let mut placed: Vec<(usize, f64)> = kilometres
        .iter()
        .enumerate()
        .filter_map(|(index, distance)| distance.map(|distance| (index, distance)))
        .collect();
    placed.sort_by(|(_, a), (_, b)| a.total_cmp(b));
    let mut found = vec![None; kilometres.len()];
    let mut event = 0;
    let mut before = None;
    for (index, distance) in placed {
        if before.map_or(true, |before| distance - before > ONE_EVENT_KILOMETRES) {
            event += 1;
        }
        found[index] = Some(event);
        before = Some(distance);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use diagnostic_environment::{ReadableParameter, ReadableQualification};
    use knowledge::ValidationState;

    fn described(identifier: u16, parameters: &[(&str, &str, &str)]) -> ReadableIdentifier {
        ReadableIdentifier {
            identifier,
            parameters: parameters
                .iter()
                .map(|(name, encoding, unit)| ReadableParameter {
                    name: (*name).into(),
                    encoding: Some((*encoding).into()),
                    unit: Some((*unit).into()),
                    name_texts: BTreeMap::new(),
                    encoding_texts: BTreeMap::new(),
                })
                .collect(),
            evidence: Vec::new(),
            validation_state: ValidationState::SourceBacked,
            qualification: ReadableQualification::Module,
        }
    }

    /// The conditions as SDD's catalogue writes them; one identifier uses two
    /// of its three bytes.
    fn catalogue() -> Vec<ReadableIdentifier> {
        vec![
            described(
                0xDD02,
                &[(
                    "Supply voltage",
                    "size=1;mask=0xff;scale=0.25;offset=0;offset_first=true",
                    "V",
                )],
            ),
            described(
                0xDD04,
                &[(
                    "In-car temperature",
                    "size=1;mask=0xff;scale=1;offset=-40;offset_first=true",
                    "degC",
                )],
            ),
            described(
                0xDD05,
                &[(
                    "Outside temperature",
                    "size=1;mask=0xff;scale=1;offset=-40;offset_first=true",
                    "degC",
                )],
            ),
            described(
                0x2A01,
                &[(
                    "Pressure",
                    "bytes=0..1;size=3;mask=all;scale=1;offset=0;offset_first=true",
                    "kPa",
                )],
            ),
        ]
    }

    const FIRST: [u8; 23] = [
        0x00, 0x05, 0xDD, 0x00, 0x00, 0x10, 0x20, 0x30, 0xDD, 0x01, 0x01, 0xC8, 0xD0, 0xDD, 0x02,
        0x2F, 0xDD, 0x04, 0x3E, 0xDD, 0x05, 0x00, 0x99,
    ];

    #[test]
    fn the_first_time_and_the_last_are_told_with_their_conditions() {
        let mut data = FIRST[..22].to_vec();
        data.extend([0x01, 0x02, 0xDD, 0x01, 0x01, 0xC9, 0x34]);
        data.extend([0x2A, 0x01, 0x00, 0x64, 0x00]);
        let (records, whole) = kept_records(&data, &catalogue());
        assert!(whole);
        let first = first_seen(&records).unwrap();
        assert_eq!(first.clock, Some(0x0010_2030));
        assert_eq!(first.distance, Some(116_944));
        let conditions: Vec<_> = first
            .readings
            .iter()
            .map(|reading| (reading.name.as_str(), reading.value.as_deref().unwrap()))
            .collect();
        // Outside it was no reading at all, and none is shown.
        assert_eq!(
            conditions,
            [("Supply voltage", "11.75"), ("In-car temperature", "22")]
        );
        let last = last_seen(&records).unwrap();
        assert_eq!((last.clock, last.distance), (None, Some(117_044)));
        assert_eq!(last.readings[0].value.as_deref(), Some("100"));
    }

    #[test]
    fn a_reading_nobody_describes_does_not_cost_the_last_time() {
        let mut data = FIRST[..22].to_vec();
        data[1] = 0x06;
        // Nothing describes 0x7777, nor says how long it is.
        data.extend([0x77, 0x77, 0x01, 0x02, 0x03]);
        data.extend([
            0x01, 0x02, 0xDD, 0x00, 0x00, 0x10, 0x55, 0x55, 0xDD, 0x01, 0x01, 0xC9, 0x34,
        ]);
        let (records, whole) = kept_records(&data, &catalogue());
        assert!(!whole);
        assert_eq!(first_seen(&records).unwrap().distance, Some(116_944));
        assert_eq!(last_seen(&records).unwrap().distance, Some(117_044));
    }

    /// A module may answer a live read of its distance with more than the
    /// distance: only what a snapshot would hold is the count.
    #[test]
    fn a_count_read_now_is_as_long_as_the_one_written_down() {
        let now = |data: &[u8]| counted_now(DISTANCE, data, &catalogue());
        assert_eq!(now(&[0x01, 0xC9, 0x34]), Some(117_044));
        assert_eq!(now(&[0x01, 0xC9, 0x34, 0x00, 0x63]), Some(117_044));
        assert_eq!(now(&[0x4A, 0x76]), Some(19_062));
        assert_eq!(now(&[]), None);
        assert_eq!(counted_now(CLOCK, &[0, 0, 1, 0], &[]), Some(256));
    }

    #[test]
    fn the_counters_are_pairs_and_only_the_tests_own_state_has_a_sign() {
        let counters = kept_counters(&[0x01, 0x0C, 0x02, 0x0B, 0x03, 0xC8, 0x04, 0x02, 0x10, 0x80])
            .expect("five pairs");
        assert_eq!(counters.cycles_since_last, Some(12));
        assert_eq!(counters.passed_since_last, Some(11));
        assert_eq!(counters.cycles_since_first, Some(200));
        assert_eq!(counters.occurrences, Some(2));
        assert_eq!(counters.test_now, Some(-128));
        assert_eq!(kept_counters(&[]), None);
        assert_eq!(kept_counters(&[0x01, 0x0C, 0x04]), None);
    }

    /// SDD itself gives the clock three units; the car says which is its own.
    #[test]
    fn a_clocks_pace_is_measured_and_never_assumed() {
        let at = |ticks, unix_ms| ClockReading { ticks, unix_ms };
        let start = at(1_000_000, 1_000_000_000);
        assert_eq!(
            clock_pace(start, at(1_000_041, 1_000_004_000)),
            Some(10.0),
            "tenths"
        );
        assert_eq!(
            clock_pace(start, at(1_000_402, 1_000_004_000)),
            Some(100.0),
            "hundredths"
        );
        assert_eq!(clock_pace(start, at(1_000_004, 1_000_004_000)), Some(1.0));
        // Stood still, or moved by one: a clock of minutes and one that has
        // stopped look alike in so short a time.
        assert_eq!(clock_pace(start, at(1_000_000, 1_000_004_000)), None);
        assert_eq!(clock_pace(start, at(1_000_001, 1_000_004_000)), None);
        // No pace of SDD's.
        assert_eq!(clock_pace(start, at(1_004_000, 1_000_004_000)), None);

        let now = at(1_000_000, 1_766_700_000_000);
        // An hour ago by a clock of tenths.
        assert_eq!(moment_of(964_000, now, 10.0), Some(1_766_696_400_000));
        assert_eq!(moment_of(1_000_001, now, 10.0), None);
    }

    #[test]
    fn a_kept_distance_is_read_as_the_module_counts_it_now() {
        let at = |module: ModuleDistance, count| {
            module
                .at(count)
                .map(|kept| (kept.kilometres.round(), kept.ago.map(f64::round)))
        };
        let car = Some(150_134.0);
        // The catalogue's tenth is wrong on this car, and right on another.
        let as_it_stands = ModuleDistance::of(Some(150_134), Some(0.1), car);
        assert_eq!(at(as_it_stands, 150_100), Some((150_100.0, Some(34.0))));
        let tenths = ModuleDistance::of(Some(1_501_340), Some(0.1), car);
        assert_eq!(at(tenths, 1_500_000), Some((150_000.0, Some(134.0))));
        // Sixteen bits of the car's count, and a module fitted later: what
        // they wrote down is as far behind the car as they are.
        let short = ModuleDistance::of(Some(19_062), Some(1.0), car);
        assert_eq!(at(short, 18_900), Some((149_972.0, Some(162.0))));
        assert_eq!(at(short, 60_000), None, "not reached");
        // Driven since the car's distance was read.
        let since = ModuleDistance::of(Some(150_146), Some(1.0), car);
        assert_eq!(at(since, 150_140), Some((150_140.0, Some(6.0))));
        // A module that keeps a distance and gives none now: SDD's list.
        let silent = ModuleDistance::of(None, None, car);
        assert_eq!(at(silent, 150_000), Some((150_000.0, Some(134.0))));
        assert_eq!(at(silent, 150_200), None);
        let nothing_known = ModuleDistance::of(None, None, None);
        assert_eq!(at(nothing_known, 150_000), Some((150_000.0, None)));
        assert_eq!(at(nothing_known, 500_001), None);
    }

    #[test]
    fn codes_a_kilometre_apart_came_together() {
        assert_eq!(
            events(&[
                Some(117_044.0),
                None,
                Some(98_000.0),
                Some(117_045.0),
                Some(117_046.0),
                Some(117_047.5),
            ]),
            [Some(2), None, Some(1), Some(2), Some(2), Some(3)]
        );
        assert!(events(&[]).is_empty());
    }
}
