//! What the numbers on SDD's scales are told in (`ADR-0061`).
//!
//! A scale's file gives its step, what is added and a unit. Four things are
//! set right on the way into the library.
//!
//! The unit, where the file calls a kilopascal a pascal and a milliampere a
//! microampere: SAE J1979 gives the same scales to the numbers both have, and
//! no intake holds a hundred pascals.
//!
//! The size of it, where a step is too fine or too coarse to be read by a
//! person: a rail's pressure is told in bar and an injection in milliseconds.
//!
//! And the sign. A number that can be below nought has a scale by points
//! there, the upper half of the counts going back to the lowest number. In
//! what the points are is not the same everywhere, so nothing is made of
//! them alone: the step stands in the scale's name, and is taken where the
//! points say the same digits.
//!
//! The fourth is one identifier's alone, the state of the fuel system: the
//! file has its yes and its no the wrong way round, and most of its bits
//! under the names of other numbers.

use crate::did::escape_state_name;
use crate::ConverterInfo;
use std::borrow::Cow;

/// The state of the fuel system: PID 03 of SAE J1979, asked for as an
/// identifier.
const FUEL_SYSTEM_STATE: u16 = 0xF403;

/// The scale of a value of this identifier. The standard sets a bit of the
/// fuel system's state where it is so, and the files have them on the scale
/// that calls nought a yes. That one is right for a monitor's readiness
/// (`0xF401`, `0xF441`), where nought is "completed", and is left to it.
pub(crate) fn of_this_identifier(identifier: u16, scale: &ConverterInfo) -> Cow<'_, ConverterInfo> {
    if identifier != FUEL_SYSTEM_STATE || scale.id != "CVT_S_YES_NO" {
        return Cow::Borrowed(scale);
    }
    let mut right = scale.clone();
    if let [nought, one] = right.states.as_mut_slice() {
        std::mem::swap(&mut nought.name, &mut one.name);
    }
    Cow::Owned(right)
}

/// The name of a value of this identifier. Most bits of the fuel system's
/// state are called after a number that follows it ("Short term fuel trim -
/// bank 1  -  (Parameter 2)  Closed loop ..."); which of its two bytes a bit
/// is in, and what it says, is right.
pub(crate) fn its_own_name(identifier: u16, name: &str) -> Cow<'_, str> {
    if identifier == FUEL_SYSTEM_STATE {
        for (byte, own) in [
            ("(Parameter ", "Fuel system status"),
            ("(Параметр ", "Состояние топливной системы"),
        ] {
            if let Some(at) = name.find(byte) {
                return Cow::Owned(format!("{own}  -  {}", &name[at..]));
            }
        }
    }
    Cow::Borrowed(name)
}

/// How a value's counts become what a person is told.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// In the words of a value's descriptor: the points where the scale has
    /// them, the step, what is added, the sign, the states by name. Empty
    /// where the scale says none of it.
    pub encoding: String,
    pub unit: Option<String>,
}

/// A value whose bits count to `largest`, on this scale.
pub fn told(scale: &ConverterInfo, largest: f64) -> Told {
    let declared = scale.out_unit.as_deref();
    let mut unit = declared.map(str::to_string);
    let mut parts = Vec::new();
    if !scale.map_points.is_empty() {
        let points: Vec<String> = scale
            .map_points
            .iter()
            .map(|(x, y)| format!("{x}:{y}"))
            .collect();
        parts.push(format!("map={}", points.join("|")));
        if let Some(line) = line_of(scale) {
            let (told_in, times) = in_a_persons_unit(line.unit, line.step, line.reach(largest));
            unit = told_in;
            parts.push(format!("scale={}", number(line.step * times)));
            parts.push(format!("offset={}", number(line.offset * times)));
            parts.push("offset_first=false".into());
            if let Some(bits) = line.signed {
                parts.push(format!("signed={bits}"));
            }
        }
    } else if let Some(multiplier) = &scale.multiplier {
        // As the file writes them, unless the unit is another.
        let step: Option<f64> = multiplier.parse().ok();
        let (told_in, times) = match step {
            Some(step) => in_a_persons_unit(declared, step, (largest * step).abs()),
            None => (unit.clone(), 1.0),
        };
        unit = told_in;
        let written = |text: &String, times: f64| match text.parse::<f64>() {
            Ok(value) if times != 1.0 => number(value * times),
            _ => text.clone(),
        };
        parts.push(format!("scale={}", written(multiplier, times)));
        let offset_first = scale.offset_first;
        if let Some(offset) = &scale.offset {
            // Added to the counts it is in counts, whatever the unit.
            let times = if offset_first == Some(true) {
                1.0
            } else {
                times
            };
            parts.push(format!("offset={}", written(offset, times)));
        }
        if let Some(offset_first) = offset_first {
            parts.push(format!("offset_first={offset_first}"));
        }
    }
    if !scale.states.is_empty() {
        let states: Vec<String> = scale
            .states
            .iter()
            .map(|state| {
                let name = escape_state_name(&state.name);
                format!("{}..{}={name}", state.low, state.high)
            })
            .collect();
        parts.push(format!("states={}", states.join("|")));
    }
    Told {
        encoding: parts.join(";"),
        unit,
    }
}

/// The widest of the other pressures, a high-resolution intake's, ends at
/// 16,384 kPa; what goes beyond this is a fuel rail's or a brake line's.
const A_RAILS_KPA: f64 = 17_000.0;

/// The unit a person is told a number in, and how many of it make one of the
/// file's: none where it is no unit.
fn in_a_persons_unit(declared: Option<&str>, step: f64, reach: f64) -> (Option<String>, f64) {
    let step = step.abs();
    let (unit, times) = match declared {
        Some("Pa") if reach > A_RAILS_KPA => ("bar", 0.01),
        Some("Pa") => ("kPa", 1.0),
        Some("uA") => ("mA", 1.0),
        Some("s") if step < 0.001 => ("ms", 1000.0),
        Some("m") if step <= 0.001 => ("mm", 1000.0),
        Some("m") if step >= 100.0 => ("km", 0.001),
        Some("noUnits") | None => return (None, 1.0),
        Some(unit) => (unit, 1.0),
    };
    (Some(unit.to_string()), times)
}

/// A scale by points that is a line through the counts.
struct Line<'a> {
    step: f64,
    offset: f64,
    /// How many bits the count has with its sign.
    signed: Option<u32>,
    unit: Option<&'a str>,
}

impl Line<'_> {
    fn reach(&self, largest: f64) -> f64 {
        let largest = match self.signed {
            Some(bits) => 2f64.powi(bits as i32 - 1),
            None => largest,
        };
        (largest * self.step).abs()
    }
}

/// Signed scales looked at one by one: their points or their names are
/// miswritten, and what they are is plain from the rest of them and from what
/// is read on them. The bits and the step, in the unit the file means.
const LOOKED_AT: [(&str, u32, f64); 12] = [
    ("CVT_ANG_OFF_0_RES_0PT6219726_SGN", 16, 45.0 / 2048.0),
    ("CVT_HPA_OFF_0_RES_1_SGN", 16, 0.1),
    ("CVT_KPA_OFF_0_RES_1000_SGN", 8, 1.0),
    ("CVT_KPH_OFF_0_RES_0PT01_SGN", 16, 0.01),
    ("CVT_MVOLT_OFF_0_RES_4PT88759_SGN", 16, 0.004_887_59),
    ("CVT_N_CEL_OFF_0_RES_0PT625_SGN", 16, 1.0 / 16.0),
    ("CVT_N_DEG_OFF_0_RES_0P2_SGN", 16, 0.2),
    ("CVT_N_DEG_OFF_0_RES_0PT01563_SGN", 16, 1.0 / 64.0),
    ("CVT_N_MASS_OFF_0_RES_0PT01_SGN", 16, 0.01),
    ("CVT_N_VEL_0FF_0_RES_0PT0156_SGN", 8, 1000.0 / 64.0),
    ("CVT_N_VOLT_0FF_0_RES_1_SIG", 16, 1.0 / 1024.0),
    ("CVT_PCT_OFF_0_RES_0PT003051_SGN", 16, 0.003_051),
];

/// Says a hundredth of a metre of a brake pedal; of what it is the hundredth
/// nothing of it tells.
const NOT_KNOWN: [&str; 1] = ["CVT_DIS_OFF_0_RES_0PT01_SGN"];

/// The metres per second squared in one g.
const GRAVITY: f64 = 9.81;

fn line_of(scale: &ConverterInfo) -> Option<Line<'_>> {
    let id = scale.id.as_str();
    let unit = scale.out_unit.as_deref();
    if NOT_KNOWN.contains(&id) {
        return None;
    }
    if let Some((_, bits, step)) = LOOKED_AT.iter().find(|(looked_at, ..)| *looked_at == id) {
        return Some(Line {
            step: *step,
            offset: 0.0,
            signed: Some(*bits),
            unit,
        });
    }
    let named = step_in(id)?;
    let points: Vec<(f64, f64)> = scale
        .map_points
        .iter()
        .map(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))
        .collect::<Option<_>>()?;
    match points[..] {
        [(0.0, 0.0), (last, top), (half, bottom), (all, end)] => {
            // The lower half climbs from nought, the upper comes back to it.
            let slope = -bottom / half;
            let whole_bits = half.log2().fract() == 0.0 && half >= 128.0;
            // The last count is a step below nought: written so, as one
            // count below, or as nought.
            let comes_back = near(end, -slope)
                || end == -1.0
                || (end <= 0.0 && end.abs() <= bottom.abs() * 0.005);
            let shape = last == half - 1.0
                && all == 2.0 * half - 1.0
                && slope > 0.0
                && near(top, slope * last)
                && comes_back;
            if !(whole_bits && shape) {
                return None;
            }
            // Thousandths, whole ones, or the step a second time.
            let same = |times: f64| near(slope, named * times);
            let step = match unit {
                Some("m/s^2") if named >= 0.0001 && same(GRAVITY * 1e6) => named * GRAVITY,
                Some("m/s^2") => return None,
                _ if [1000.0, 1.0, named, named * 1000.0].into_iter().any(same) => named,
                _ => return None,
            };
            Some(Line {
                step,
                offset: 0.0,
                signed: Some(half.log2() as u32 + 1),
                unit,
            })
        }
        [(0.0, first), ref rest @ ..] if (1..=2).contains(&rest.len()) => {
            let (x, y) = rest[0];
            let slope = (y - first) / x;
            let straight = rest.iter().all(|(x, y)| near((y - first) / x, slope));
            if !straight || slope <= 0.0 {
                return None;
            }
            // Thousandths of the unit; a height's file has its millimetres
            // whole, and calls them metres.
            let in_thousandths = near(slope, named * 1000.0);
            if !in_thousandths && !(unit == Some("m") && id.contains("_MM_") && near(slope, named))
            {
                return None;
            }
            Some(Line {
                step: slope / 1000.0,
                offset: first / 1000.0,
                signed: None,
                unit,
            })
        }
        _ => None,
    }
}

fn near(one: f64, other: f64) -> bool {
    (one - other).abs() <= other.abs() * 0.01
}

/// The step a scale's name has in it: `_RES_0PT25_`, `_RES_0P2_`, `_RES_P05_`
/// and `_RES1` are 0.25, 0.2, 0.05 and 1.
fn step_in(id: &str) -> Option<f64> {
    let (_, after) = id.split_once("_RES")?;
    let after = after.strip_prefix('_').unwrap_or(after);
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let (whole, after) = after.split_at(digits(after));
    let mut part = "";
    if let Some(after) = after.strip_prefix('P') {
        let after = ["NT", "T"]
            .iter()
            .find_map(|point| after.strip_prefix(point))
            .unwrap_or(after);
        part = &after[..digits(after)];
    }
    if whole.is_empty() && part.is_empty() {
        return None;
    }
    let step: f64 = format!("{}.{}", if whole.is_empty() { "0" } else { whole }, part)
        .parse()
        .ok()?;
    (step > 0.0).then_some(step)
}

/// A number as it is written, without what the arithmetic left at its end.
fn number(value: f64) -> String {
    let rounded: f64 = format!("{value:.11e}").parse().unwrap_or(value);
    // Nought has no sign.
    (rounded + 0.0).to_string()
}
