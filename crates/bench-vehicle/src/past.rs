//! What the bench's car remembers of its past (`ADR-0062`), for the report a
//! person takes along before buying one.
//!
//! The numbers are made up, are at one with each other and stand still. A
//! clear of a module's codes begins its counters anew, as it does in a car.

use crate::{capacity_of, counts, write_count, BenchCrashes, BenchMood};
use app_contracts::CarPastKind;
use diagnostic_environment::ReadableParameter;
use diagnostic_session::decode::{parse_encoding, placed_span};
use diagnostic_session::past::past_kind;

/// How the car was treated before it was shown to a buyer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BenchPast {
    #[default]
    Honest,
    /// Its dashboard shows less than the car has gone, and its codes were
    /// erased on the way to the buyer.
    Dressed,
}

/// How much farther than its dashboard says a dressed car has gone, and the
/// modules whose count nobody thought of.
const HIDDEN_KILOMETRES: f64 = 45_240.0;
const FORGOTTEN: [&str; 3] = ["TCM", "BCM", "CJB"];

impl BenchPast {
    /// How far the car has gone, where its dashboard shows so much.
    pub(crate) fn gone(self, shown: f64) -> f64 {
        match self {
            Self::Honest => shown,
            Self::Dressed => shown + HIDDEN_KILOMETRES,
        }
    }

    /// How far it has by the count of this module.
    pub(crate) fn counted_by(self, family: &str, shown: f64) -> f64 {
        match FORGOTTEN.contains(&family) {
            true => self.gone(shown),
            false => shown,
        }
    }

    /// Its codes are no older than their last erasing.
    pub(crate) fn erased_kilometres_ago(self) -> f64 {
        match self {
            Self::Honest => 21_460.0,
            Self::Dressed => 14.0,
        }
    }
}

/// What one module has counted.
#[derive(Clone, Debug)]
pub(crate) struct Past {
    erased: f64,
    warm_ups: f64,
    has_crashed: bool,
}

impl Past {
    /// None of a test piece: what it counts wanders with the rest of it.
    pub(crate) fn of(mood: &BenchMood) -> Option<Self> {
        mood.ordinary.then(|| Self {
            erased: mood.past.erased_kilometres_ago(),
            warm_ups: match mood.past {
                BenchPast::Honest => 255.0,
                BenchPast::Dressed => 2.0,
            },
            has_crashed: matches!(mood.crashes, BenchCrashes::Fired | BenchCrashes::Both),
        })
    }

    /// The module's codes were erased.
    pub(crate) fn erase(&mut self) {
        self.erased = 0.0;
        self.warm_ups = 0.0;
    }

    fn told(&self, kind: CarPastKind) -> f64 {
        match kind {
            CarPastKind::ErasedKilometres => self.erased,
            CarPastKind::ErasedWarmUps => self.warm_ups,
            CarPastKind::Crash | CarPastKind::Crashes => f64::from(u8::from(self.has_crashed)),
            CarPastKind::OilKilometres => 8_420.0,
            CarPastKind::ServiceKilometres => 17_580.0,
            CarPastKind::FilterKilometres => 310.0,
            CarPastKind::LampKilometres
            | CarPastKind::HotCoolant
            | CarPastKind::HotOil
            | CarPastKind::HotGearbox => 0.0,
        }
    }

    /// The same by the standard's own numbers.
    pub(crate) fn by_the_standard(&self, pid: u8) -> Option<Vec<u8>> {
        let two_bytes = |number: f64| (number as u16).to_be_bytes().to_vec();
        Some(match pid {
            0x21 => two_bytes(self.told(CarPastKind::LampKilometres)),
            0x30 => vec![self.warm_ups as u8],
            0x31 => two_bytes(self.erased),
            _ => return None,
        })
    }

    /// Put into an answer what of the past it holds.
    pub(crate) fn write(&self, parameters: &[ReadableParameter], bytes: &mut [u8]) {
        for parameter in parameters {
            let (Some(kind), Some(encoding)) =
                (past_kind(&parameter.name), parameter.encoding.as_deref())
            else {
                continue;
            };
            let encoding = parse_encoding(encoding);
            let span = placed_span(&encoding, bytes.len()).filter(|(_, to)| *to < bytes.len());
            let Some((from, to)) = span else {
                continue;
            };
            let scale = encoding.scale.filter(|scale| *scale > 0.0).unwrap_or(1.0);
            let most = capacity_of(&encoding, to - from + 1) as f64;
            let count = counts(self.told(kind), scale, &encoding).round();
            write_count(
                &mut bytes[from..=to],
                &encoding,
                count.clamp(0.0, most) as u64,
            );
        }
    }
}
