//! What a car remembers of its past (`ADR-0062`): how far it has gone since
//! somebody erased its fault codes, whether a module says there was a crash,
//! how long ago the oil was changed, how often it ran too hot.
//!
//! SDD lists these numbers one by one among the hundreds of the engine's, the
//! gearbox's and the airbags' modules, and gathers them nowhere. The rule is
//! by SDD's own name for the number, as the mileage's is (`mileage`): the
//! names are few, and the same from one model to the next but for a hyphen
//! and a word.

use crate::decode::{decode_parameters, full_width, parse_encoding, placed_span};
use crate::live_list::ReadBy;
use app_contracts::CarPastKind;
use diagnostic_environment::ReadableParameter;

/// The longest way to a service that is believed, in km. The number has two
/// bytes and no sign, and the data do not say what a car that is past its
/// service puts there.
const MOST_TO_A_SERVICE: f64 = 50_000.0;

/// A number of the car's past, and where its module keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastNumber {
    pub identifier: u16,
    pub kind: CarPastKind,
    parameter: ReadableParameter,
}

/// What SDD's name for a number says of the car's past; most say nothing.
pub fn past_kind(parameter: &str) -> Option<CarPastKind> {
    let name = parameter.to_ascii_lowercase().replace('-', " ");
    let words: Vec<&str> = name.split_whitespace().collect();
    Some(match words.join(" ").as_str() {
        "distance since diagnostic trouble codes cleared" => CarPastKind::ErasedKilometres,
        "number of warm ups since last diagnostic trouble code cleared"
        | "number of warm ups since last diagnostic trouble code was clear" => {
            CarPastKind::ErasedWarmUps
        }
        "distance travelled since the malfunction indicator lamp was activated"
        | "distance travelled while malfunction indicator activated" => CarPastKind::LampKilometres,
        "crash status crash has occurred" => CarPastKind::Crash,
        "crash counter" => CarPastKind::Crashes,
        "accumulated distance since the last oil change" => CarPastKind::OilKilometres,
        "distance to next service" => CarPastKind::ServiceKilometres,
        "engine coolant over temperature counter" => CarPastKind::HotCoolant,
        "engine oil over temperature counter" => CarPastKind::HotOil,
        "transmission fluid over temperature counter"
        | "automatic transmission fluid over temperature counter" => CarPastKind::HotGearbox,
        "distance since diesel particulate filter regeneration" => CarPastKind::FilterKilometres,
        _ => return None,
    })
}

/// The numbers of its past among all a module may be read by, each once.
pub(crate) fn of_module(read_by: &ReadBy) -> Vec<PastNumber> {
    let mut found: Vec<PastNumber> = Vec::new();
    for read in &read_by.identifiers {
        for parameter in &read.parameters {
            let kind = past_kind(&parameter.name);
            if let Some(kind) = kind.filter(|kind| found.iter().all(|one| one.kind != *kind)) {
                found.push(PastNumber {
                    identifier: read.identifier,
                    kind,
                    parameter: parameter.clone(),
                });
            }
        }
    }
    found
}

impl PastNumber {
    /// The number in what the module gave: kilometres or a count, and of a
    /// crash one where it says there was one. Nothing where the answer holds
    /// none: all ones is what is left where nothing has been counted, and
    /// only of the standard's own counters is it the most they can tell.
    pub fn told(&self, data: &[u8]) -> Option<f64> {
        let read = decode_parameters(std::slice::from_ref(&self.parameter), data).pop()?;
        let raw = read.raw?;
        if self.kind == CarPastKind::Crash {
            let is_blank = data.iter().all(|byte| *byte == 0xFF);
            return (!is_blank).then_some(if raw == 0 { 0.0 } else { 1.0 });
        }
        let number: f64 = read.value?.parse().ok()?;
        let counts_to_the_end = matches!(
            self.kind,
            CarPastKind::ErasedKilometres
                | CarPastKind::ErasedWarmUps
                | CarPastKind::LampKilometres
        );
        let is_believed = match self.kind {
            CarPastKind::ServiceKilometres => number <= MOST_TO_A_SERVICE,
            _ => true,
        };
        let is_told = counts_to_the_end || raw != self.most(data.len());
        (is_told && is_believed).then_some(number)
    }

    /// All ones in the bytes the number has.
    fn most(&self, length: usize) -> u64 {
        let encoding = self.parameter.encoding.as_deref().map(parse_encoding);
        let span = encoding.and_then(|encoding| placed_span(&encoding, length));
        span.map_or(u64::MAX, |(from, to)| full_width(to - from + 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn number(kind: CarPastKind, encoding: &str) -> PastNumber {
        PastNumber {
            identifier: 0xF431,
            kind,
            parameter: ReadableParameter {
                name: "a number".into(),
                encoding: Some(encoding.into()),
                unit: Some("km".into()),
                name_texts: BTreeMap::new(),
                encoding_texts: BTreeMap::new(),
            },
        }
    }

    const TWO_BYTES: &str = "bytes=0..1;size=2;mask=0xffff;scale=1;offset=0;offset_first=true";

    #[test]
    fn the_same_number_is_known_by_each_of_its_names() {
        for (name, kind) in [
            (
                "Distance since diagnostic trouble codes cleared",
                CarPastKind::ErasedKilometres,
            ),
            (
                "Number of warm-ups since last diagnostic trouble code was clear",
                CarPastKind::ErasedWarmUps,
            ),
            ("Crash status  -  crash has occurred", CarPastKind::Crash),
            (
                "Transmission fluid over-temperature counter",
                CarPastKind::HotGearbox,
            ),
            (
                "Automatic transmission fluid over temperature counter",
                CarPastKind::HotGearbox,
            ),
        ] {
            assert_eq!(past_kind(name), Some(kind), "{name}");
        }
        // Told of the engine as it is now, or of something else.
        for name in [
            "Engine coolant temperature",
            "Crash status",
            "Total distance",
        ] {
            assert_eq!(past_kind(name), None, "{name}");
        }
    }

    #[test]
    fn all_ones_is_no_number_but_of_the_standards_counters() {
        let erased = number(CarPastKind::ErasedKilometres, TWO_BYTES);
        assert_eq!(erased.told(&[0x00, 0x0E]), Some(14.0));
        assert_eq!(erased.told(&[0xFF, 0xFF]), Some(65_535.0));
        let oil = number(CarPastKind::OilKilometres, TWO_BYTES);
        assert_eq!(oil.told(&[0x20, 0xE4]), Some(8_420.0));
        assert_eq!(oil.told(&[0xFF, 0xFF]), None);
        // An answer too short holds none.
        assert_eq!(oil.told(&[0x20]), None);
    }

    #[test]
    fn a_way_to_the_service_longer_than_any_is_not_believed() {
        let service = number(CarPastKind::ServiceKilometres, TWO_BYTES);
        assert_eq!(service.told(&[0x44, 0xAC]), Some(17_580.0));
        assert_eq!(service.told(&[0x00, 0x00]), Some(0.0));
        assert_eq!(service.told(&[0xFE, 0x0C]), None);
    }

    #[test]
    fn a_crash_is_one_bit_of_a_word() {
        let crash = number(
            CarPastKind::Crash,
            "bytes=0..3;size=4;mask=0x1;shift=0;scale=1;offset=0;offset_first=true;states=0..0=No|1..1=Yes",
        );
        assert_eq!(crash.told(&[0, 0, 0, 0b10]), Some(0.0));
        assert_eq!(crash.told(&[0, 0, 0, 0b11]), Some(1.0));
        assert_eq!(crash.told(&[0xFF; 4]), None);
    }
}
