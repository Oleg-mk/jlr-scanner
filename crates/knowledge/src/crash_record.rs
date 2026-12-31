//! What the airbags' module remembers of a crash (`ADR-0060`).
//!
//! When it has measured a hit it writes down how hard it was and from where,
//! what it fired and when, who was buckled, and what the driver did in the
//! five seconds before. SDD reads the record out for the maker and shows the
//! person nothing of it; where in the answer each thing stands its data say.
//! There are a few kinds of record. The library keeps them once for all cars,
//! and by the programme and its model-years which of them a car has.
//!
//! All of it is read out of the car and nothing is written.

use serde::{Deserialize, Serialize};

/// The claim the kinds of record are stated under, once for all cars. The
/// value is a [`CrashRecordParts`] in JSON.
pub const CRASH_RECORD_PARTS_CLAIM: &str = "sdd_crash_record_parts";

/// What that record of the library's is about: the kinds are no one car's.
pub const CRASH_RECORD_PARTS_ID: &str = "CRASH_RECORD";

/// The claim the model-years of a programme state which kind is theirs under.
/// The value is a [`CrashRecordCheck`] in JSON.
pub const CRASH_RECORD_CLAIM: &str = "sdd_crash_record";

/// That the cars of one model-year have the record, and which kind of it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashRecordCheck {
    /// Which of them, by the qualifiers of SDD's menus; none where all do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// The place of its kind among [`CrashRecordParts::layouts`].
    pub layout: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrashRecordParts {
    /// The airbags' own.
    pub module: String,
    /// It remembers as many hits as there are identifiers here.
    pub records: Vec<u16>,
    /// To hand one of them over may take it so many seconds.
    pub waits_s: u16,
    pub layouts: Vec<CrashLayout>,
}

/// Where in the answer each thing stands, counted from the first byte behind
/// the identifier.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrashLayout {
    pub length: u16,
    /// Every place may be so many bytes nearer to the beginning: one of the
    /// descriptions leaves three bytes before its first field unsaid, and may
    /// have counted the answer's own head. The record shows which it is.
    pub earlier: Vec<u16>,
    /// Bytes that only ever have these values. In a wrong place others stand.
    pub words: Vec<CrashWords>,
    pub state: CrashState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<CrashOutcomeBits>,
    /// The change of speed the hit brought, in km/h: lengthways a plus is
    /// forward, sideways a plus is from the left to the right.
    pub lengthways: CrashForce,
    pub sideways: CrashForce,
    pub before: CrashBefore,
    pub times: CrashTimes,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sensors: Option<CrashSensors>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kinds: Option<CrashKinds>,
    pub belts: Vec<CrashBelt>,
    /// How often the ignition had been switched on: then, and by now.
    pub cycle: CrashNumber,
    pub cycle_now: CrashNumber,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub odometer: Option<CrashNumber>,
}

/// A number of one byte or of several.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrashNumber {
    pub at: u16,
    pub length: u8,
    /// The lowest of its bytes stands first, not the highest.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub low_first: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub signed: bool,
    pub scale: f64,
    #[serde(default, skip_serializing_if = "is_nought")]
    pub offset: f64,
}

fn is_nought(offset: &f64) -> bool {
    *offset == 0.0
}

/// The same number again and again, each so many bytes after the last.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrashSeries {
    #[serde(flatten)]
    pub first: CrashNumber,
    pub every: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashWords {
    pub at: u16,
    pub is: Vec<u8>,
}

/// Whether the module got to write the whole of it down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashState {
    pub at: u16,
    pub complete: u8,
    pub incomplete: u8,
    /// Nothing has ever been written here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty: Option<u8>,
}

/// What came of the hit, a bit for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashOutcomeBits {
    pub at: u16,
    pub airbags: u8,
    /// Something was fired, and no airbag.
    pub others: u8,
    pub nothing: u8,
}

/// The greatest change of speed and when it was reached, in milliseconds; or
/// the changes one after another.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CrashForce {
    Greatest {
        greatest: CrashNumber,
        when: CrashNumber,
    },
    Each {
        each: CrashEach,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrashEach {
    #[serde(flatten)]
    pub series: CrashSeries,
    pub count: u8,
    pub apart_ms: u16,
}

/// The seconds before the hit, moment by moment. The last of them is the hit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrashBefore {
    pub count: u8,
    pub apart_ms: u16,
    /// Where the moments are written round and round: which is the oldest, and
    /// how many there are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring: Option<CrashRing>,
    /// The car's clock at each of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<CrashSeries>,
    /// In km/h.
    pub speed: CrashSeries,
    /// How far the accelerator was pressed, in per cent.
    pub pedal: CrashSeries,
    pub brake: CrashBrake,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashRing {
    pub start: u16,
    pub filled: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashBrake {
    pub at: u16,
    pub every: u16,
    pub pressed: Vec<u8>,
    pub released: Vec<u8>,
    /// What else it says: that it does not know.
    pub untold: Vec<u8>,
}

/// When each thing was fired, in milliseconds from the beginning of the hit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrashTimes {
    pub length: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub low_first: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub signed: bool,
    pub scale: f64,
    pub lines: Vec<CrashLine>,
    /// Lines with nothing on them: they show what stands there where nothing
    /// was fired.
    #[serde(default)]
    pub idle: Vec<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashLine {
    pub part: CrashPart,
    pub at: u16,
    /// What kind of hit it was fired for, as [`CrashKinds`] has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<u16>,
}

/// What the module can fire. The driver's side of the car is the driver's, not
/// the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CrashPart {
    DriverBelt,
    PassengerBelt,
    RearLeftBelt,
    RearRightBelt,
    DriverAirbag,
    PassengerAirbag,
    DriverKneeAirbag,
    LeftSideAirbag,
    RightSideAirbag,
    LeftCurtain,
    RightCurtain,
    SteeringColumn,
    Bonnet,
}

/// Which of the module's sensors took it for a crash, a bit for each, in one
/// or more words of two bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashSensors {
    pub at: Vec<u16>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub low_first: bool,
    pub front: u16,
    pub rear: u16,
    pub left: u16,
    pub right: u16,
    pub over: u16,
}

/// How a line's kind of hit is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashKinds {
    pub front: u8,
    pub rear: u8,
    pub side: u8,
    pub over: u8,
    /// Somebody on foot.
    pub people: u8,
    pub others: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashBelt {
    pub seat: CrashSeat,
    pub at: u16,
    /// The bits of the byte that are this belt's.
    pub mask: u8,
    pub on: Vec<u8>,
    pub off: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CrashSeat {
    Driver,
    Passenger,
    RearLeft,
    RearMiddle,
    RearRight,
}

impl CrashNumber {
    fn span(&self) -> (u16, u16) {
        (self.at, self.length.into())
    }
}

impl CrashSeries {
    /// The first and the last of so many of them.
    fn spans(&self, count: u8) -> [(u16, u16); 2] {
        let last = u16::from(count.saturating_sub(1)).saturating_mul(self.every);
        let (at, length) = self.first.span();
        [(at, length), (at.saturating_add(last), length)]
    }
}

impl CrashForce {
    fn spans(&self) -> Vec<(u16, u16)> {
        match self {
            Self::Greatest { greatest, when } => vec![greatest.span(), when.span()],
            Self::Each { each } => each.series.spans(each.count).to_vec(),
        }
    }
}

impl CrashLayout {
    /// Every place of the answer it goes by, with how many bytes it takes
    /// there: an answer that does not reach that far is not of this kind.
    pub fn spans(&self) -> Vec<(u16, u16)> {
        let before = &self.before;
        let last = u16::from(before.count.saturating_sub(1)).saturating_mul(before.brake.every);
        let mut spans = vec![(self.state.at, 1), self.cycle.span(), self.cycle_now.span()];
        spans.extend(self.outcome.iter().map(|one| (one.at, 1)));
        spans.extend(self.odometer.iter().map(CrashNumber::span));
        spans.extend(self.lengthways.spans());
        spans.extend(self.sideways.spans());
        spans.extend(self.words.iter().map(|words| (words.at, 1)));
        for its in [
            Some(&before.speed),
            Some(&before.pedal),
            before.clock.as_ref(),
        ] {
            spans.extend(its.into_iter().flat_map(|one| one.spans(before.count)));
        }
        spans.extend([
            (before.brake.at, 1),
            (before.brake.at.saturating_add(last), 1),
        ]);
        spans.extend(
            before
                .ring
                .iter()
                .flat_map(|ring| [(ring.start, 1), (ring.filled, 1)]),
        );
        let times = &self.times;
        let lines = times.lines.iter().map(|line| line.at);
        spans.extend(
            lines
                .chain(times.idle.iter().copied())
                .map(|at| (at, times.length.into())),
        );
        spans.extend(
            times
                .lines
                .iter()
                .filter_map(|line| line.kind)
                .map(|at| (at, 1)),
        );
        let sensors = self.sensors.iter().flat_map(|sensors| &sensors.at);
        spans.extend(sensors.map(|at| (*at, 2)));
        spans.extend(self.belts.iter().map(|belt| (belt.at, 1)));
        spans
    }
}
