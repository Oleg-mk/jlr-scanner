//! Decoding identifier payloads with the catalogue's own formatting.
//!
//! The DID catalogue records, per parameter, which bytes of the response it
//! occupies, a mask, and the converter SDD applies — a linear multiplier and
//! offset or a piecewise-linear map — together with the output unit. This
//! module applies exactly that and nothing more: a parameter whose bytes the
//! response does not contain, or whose scaling the catalogue never recorded,
//! is shown with the reason instead of a guessed value.
//!
//! Byte ranges are read as big-endian integers and linear converters are
//! applied as recorded: the engine-speed identifier `0xF40C` (`bytes=0..1`,
//! multiplier 0.25, `rpm`) then agrees with SAE J1979's 0.25 rpm per count.
//! Map converters are recorded verbatim but not applied: their breakpoint
//! values are not consistently in the declared unit (the signed engine-speed
//! map lists y = 8 191 750 for x = 32 767, three orders beyond rpm), and what
//! SDD does with them is not established.
//!
//! Values that share a byte are read as SDD's own program reads them
//! (2026-12-25): the bytes as one number, shifted down by the parameter's
//! `shift`, then masked. A value of a byte or less whose byte the catalogue
//! does not name is the first of the answer. A copy of the library cut before
//! the shift was written down gives no place for such a value, and none is
//! shown from it.

use diagnostic_environment::ReadableParameter;
use std::collections::BTreeMap;

/// Said of a value whose place the loaded copy of the library does not give.
pub const OLDER_COPY: &str =
    "Your copy of the library is older and does not hold SDD's data for this. Ask for a new copy.";

#[derive(Clone, Debug, PartialEq)]
pub struct DecodedParameter {
    pub name: String,
    /// The name in SDD's other languages, by SDD's code (`rus`), as the
    /// catalogue carries it (ADR-0034, amended 2026-10-03).
    pub name_texts: BTreeMap<String, String>,
    /// The masked integer read from the response, when its bytes were there.
    pub raw: Option<u64>,
    /// The scaled value as text, when the catalogue recorded how to scale it.
    pub value: Option<String>,
    pub unit: Option<String>,
    /// The name SDD shows for the raw counts, when the catalogue names the
    /// range they fall in ("Variant not programmed", "UK", …).
    pub state: Option<String>,
    /// The same state named in SDD's other languages, from that pack's own
    /// states under the same range (ADR-0034, amended 2026-10-03).
    pub state_texts: BTreeMap<String, String>,
    /// Why there is no value, or a caveat about the one shown.
    pub note: Option<String>,
}

/// A parameter's layout as the catalogue records it: where its bytes are,
/// the mask, the linear converter, the named states. Public so the bench
/// can write a reading the way this module reads one (ADR-0020).
#[derive(Debug, Default)]
pub struct Encoding {
    pub bytes: Option<(usize, usize)>,
    /// How many bytes the parameter occupies, where the data says so
    /// without saying where they start. A one-parameter identifier whose
    /// answer is exactly that long has only one reading (ADR-0030).
    pub size: Option<usize>,
    pub mask: Option<u64>,
    /// How far above bit 0 of its bytes the value sits. None where the data
    /// say nothing of it: the value fills its bytes, or the copy is older.
    pub shift: Option<u32>,
    pub scale: Option<f64>,
    pub offset: Option<f64>,
    pub offset_first: bool,
    /// How many bits a number that can be below nought is counted with, the
    /// sign among them (ADR-0061).
    pub signed: Option<u32>,
    pub has_map: bool,
    pub states: Vec<(u64, u64, String)>,
    /// The whole payload is a text — a part number, a serial, a VIN
    /// (ADR-0027, `text=ascii`).
    pub text: bool,
    /// The payload carries a block of the car configuration file
    /// (ADR-0028, `ccf=<BLOCK>;offset=<n>;length=<n>`): decoded by the
    /// configuration read, not here.
    pub ccf: Option<String>,
}

/// Whether an identifier's parameters say its payload is a text (ADR-0027).
pub fn is_text(parameters: &[ReadableParameter]) -> bool {
    parameters
        .iter()
        .filter_map(|parameter| parameter.encoding.as_deref())
        .any(|text| parse_encoding(text).text)
}

/// Bytes that pad a text at either end: NUL, `0xFF`, space.
fn is_padding(byte: u8) -> bool {
    byte == 0x00 || byte == 0xFF || byte == b' '
}

/// The catalogue's encoding descriptor, parsed; unknown keys are ignored.
pub fn parse_encoding(text: &str) -> Encoding {
    let mut encoding = Encoding::default();
    for part in text.split(';') {
        let Some((key, value)) = part.split_once('=') else {
            continue;
        };
        match key.trim() {
            "text" => encoding.text = value.trim().eq_ignore_ascii_case("ascii"),
            "ccf" => encoding.ccf = Some(value.trim().to_string()),
            "bytes" => {
                if let Some((from, to)) = value.split_once("..") {
                    if let (Ok(from), Ok(to)) = (from.trim().parse(), to.trim().parse()) {
                        encoding.bytes = Some((from, to));
                    }
                }
            }
            "mask" => {
                let value = value.trim();
                if value != "all" {
                    encoding.mask = value
                        .strip_prefix("0x")
                        .and_then(|hex| u64::from_str_radix(hex, 16).ok());
                }
            }
            "shift" => encoding.shift = value.trim().parse().ok(),
            "size" => encoding.size = value.trim().parse().ok(),
            "scale" => encoding.scale = value.trim().parse().ok(),
            "offset" => encoding.offset = value.trim().parse().ok(),
            "offset_first" => encoding.offset_first = value.trim() == "true",
            "signed" => encoding.signed = value.trim().parse().ok(),
            "map" => encoding.has_map = !value.trim().is_empty(),
            "states" => {
                encoding.states = value
                    .split('|')
                    .filter_map(|state| {
                        let (range, name) = state.split_once('=')?;
                        let (low, high) = range.split_once("..")?;
                        Some((
                            low.trim().parse().ok()?,
                            high.trim().parse().ok()?,
                            unescape_state_name(name.trim()),
                        ))
                    })
                    .collect();
            }
            _ => {}
        }
    }
    encoding
}

/// Where a parameter sits in an answer of the given length: its byte range,
/// or - where the data gives a size and no range and the answer is exactly
/// that long - the whole answer (ADR-0030), and for a value of a byte or less
/// its first byte: SDD's lists leave that one unnamed and number the others
/// from the second on. None when it cannot be placed.
pub fn placed_span(encoding: &Encoding, length: usize) -> Option<(usize, usize)> {
    encoding.bytes.or(match encoding.size {
        Some(size) if size > 0 && size == length => match encoding.mask {
            Some(mask) if mask <= 0xFF => Some((0, 0)),
            _ => Some((0, size - 1)),
        },
        _ => None,
    })
}

/// The largest number so many bytes hold, eight at most.
pub fn full_width(bytes: usize) -> u64 {
    match bytes {
        0 => 0,
        1..=7 => (1 << (8 * bytes)) - 1,
        _ => u64::MAX,
    }
}

/// How many data bytes an identifier's parameters span, by the catalogue's
/// byte ranges; `None` when no parameter records a range. The bench answers
/// an identifier with exactly this many bytes (ADR-0020).
pub fn parameters_span(parameters: &[ReadableParameter]) -> Option<usize> {
    parameters
        .iter()
        .filter_map(|parameter| parameter.encoding.as_deref())
        .filter_map(|text| {
            // A configuration block spans its offset and length (ADR-0028).
            if let Some(block) = crate::ccf::parse_block_encoding(text) {
                return Some(block.offset + block.length);
            }
            // A parameter the data places explicitly spans to its last
            // byte; one it only sizes spans that many bytes from the start
            // (ADR-0030).
            let encoding = parse_encoding(text);
            encoding.bytes.map(|(_, to)| to + 1).or(encoding.size)
        })
        .max()
}

/// Decode every parameter of an identifier from the data bytes a module
/// returned for it.
pub fn decode_parameters(parameters: &[ReadableParameter], data: &[u8]) -> Vec<DecodedParameter> {
    parameters
        .iter()
        .map(|parameter| decode_one(parameter, data))
        .collect()
}

fn decode_one(parameter: &ReadableParameter, data: &[u8]) -> DecodedParameter {
    let mut decoded = DecodedParameter {
        name: parameter.name.clone(),
        name_texts: parameter.name_texts.clone(),
        raw: None,
        value: None,
        unit: parameter.unit.clone(),
        state: None,
        state_texts: BTreeMap::new(),
        note: None,
    };
    let Some(text) = parameter.encoding.as_deref() else {
        decoded.note = Some("the catalogue records no byte layout for this parameter".into());
        return decoded;
    };
    let encoding = parse_encoding(text);
    if let Some(block) = &encoding.ccf {
        // A block of the configuration file: the configuration read decodes
        // it with SDD's layout; a plain module read only says what it is.
        decoded.note = Some(format!(
            "configuration block {block}, {} byte(s) answered; decoded by the configuration read",
            data.len()
        ));
        return decoded;
    }
    if encoding.text {
        // The text it is, padding trimmed; not text, then the bytes and the
        // reason. Nothing is parsed out of it and nothing compared.
        let start = data.iter().position(|byte| !is_padding(*byte));
        let end = data.iter().rposition(|byte| !is_padding(*byte));
        let content = match (start, end) {
            (Some(start), Some(end)) if start <= end => &data[start..=end],
            _ => &data[..0],
        };
        if content.is_empty() {
            decoded.note = Some(if data.is_empty() {
                "the module answered with no bytes".into()
            } else {
                "the module answered with padding only".into()
            });
        } else if content.iter().all(|byte| (0x20..=0x7E).contains(byte)) {
            decoded.value = Some(String::from_utf8_lossy(content).into_owned());
        } else {
            decoded.value = Some(hex(data));
            decoded.note = Some("not printable text; shown as bytes".into());
        }
        return decoded;
    }
    // Where the data states a size and no byte range — which is how it
    // describes most single-byte parameters, the battery's state of charge
    // among them (ADR-0030) — and the module answered exactly that many
    // bytes, the parameter is the whole answer. That is a reading, not a
    // guess: there is nowhere else for it to be. An answer of any other
    // length is left unplaced, with the reason.
    let span = placed_span(&encoding, data.len());
    let Some((from, to)) = span else {
        decoded.note = Some(match encoding.size {
            Some(size) => format!(
                "the catalogue places this parameter nowhere and gives it {size} byte(s); the module answered {}",
                data.len()
            ),
            None => "the catalogue records no byte range for this parameter".into(),
        });
        return decoded;
    };
    if from > to || to >= data.len() {
        decoded.note = Some(format!(
            "the response holds {} byte(s); the catalogue places this parameter at bytes {from}..{to}",
            data.len()
        ));
        return decoded;
    }
    let slice = &data[from..=to];
    if slice.len() > 8 {
        decoded.value = Some(hex(slice));
        decoded.note = Some("wider than 64 bits; shown as bytes".into());
        return decoded;
    }
    let mut raw = slice
        .iter()
        .fold(0u64, |acc, byte| (acc << 8) | u64::from(*byte));
    if let Some(mask) = encoding.mask {
        let full = full_width(slice.len());
        if encoding.shift.is_none() && mask & full != full {
            decoded.note = Some(OLDER_COPY.into());
            return decoded;
        }
        raw = raw.checked_shr(encoding.shift.unwrap_or(0)).unwrap_or(0) & mask;
    }
    decoded.raw = Some(raw);
    decoded.state = encoding
        .states
        .iter()
        .find(|(low, high, _)| raw >= *low && raw <= *high)
        .map(|(_, _, name)| name.clone());
    // The same state named in another language, from that pack's own
    // states, by the raw count (ADR-0034, amended 2026-10-03).
    for (language, text) in &parameter.encoding_texts {
        if let Some((_, _, name)) = parse_encoding(text)
            .states
            .iter()
            .find(|(low, high, _)| raw >= *low && raw <= *high)
        {
            decoded.state_texts.insert(language.clone(), name.clone());
        }
    }

    let count = match encoding.signed {
        Some(bits) => signed_count(raw, bits),
        None => Some(raw as f64),
    };
    // Points say how the counts are read only where a step is told beside
    // them (ADR-0061); a count its bits cannot make is on no scale.
    let established = !encoding.has_map || encoding.scale.is_some();
    let Some(count) = count.filter(|_| established) else {
        decoded.value = Some(raw.to_string());
        decoded.unit = None;
        decoded.note = Some(
            "raw counts; the catalogue's map converter is recorded but its scale is not established"
                .into(),
        );
        return decoded;
    };
    let scaled = if let Some(scale) = encoding.scale {
        let offset = encoding.offset.unwrap_or(0.0);
        Some(if encoding.offset_first {
            (count + offset) * scale
        } else {
            count * scale + offset
        })
    } else {
        None
    };
    match scaled {
        Some(value) => {
            let decimals = decimals_for(
                encoding.scale.unwrap_or(1.0),
                encoding.offset.unwrap_or(0.0),
            );
            decoded.value = Some(format_number(value, decimals));
        }
        None => {
            decoded.value = Some(raw.to_string());
            decoded.note = Some("raw counts; the catalogue records no scaling".into());
        }
    }
    decoded
}

/// What a count of this many bits is with its sign: its upper half goes back
/// to the lowest number. None for one they cannot make.
pub fn signed_count(raw: u64, bits: u32) -> Option<f64> {
    let whole = 1u64.checked_shl(bits)?;
    let count = raw as f64;
    match raw {
        raw if raw >= whole => None,
        raw if raw >= whole / 2 => Some(count - whole as f64),
        _ => Some(count),
    }
}

/// Reverse the four replacements the catalogue export applies to a state
/// name so it cannot break the descriptor's separators.
fn unescape_state_name(name: &str) -> String {
    name.replace("%3D", "=")
        .replace("%7C", "|")
        .replace("%3B", ";")
        .replace("%25", "%")
}

/// How many decimals the converter's step and offset call for, three at
/// most: a step of 0.25 needs two, 0.1 one, 1 none, and a step finer than a
/// thousandth is shown to the thousandth. A reading is written with exactly
/// these, so 21.0 and 21.5 at a half-degree step are the same width and the
/// last digit is the converter's own, never a rounding artefact
/// (2026-09-17).
fn decimals_for(scale: f64, offset: f64) -> usize {
    (0..=3)
        .find(|decimals| {
            let factor = 10f64.powi(*decimals as i32);
            let whole = |number: f64| ((number * factor).round() - number * factor).abs() < 1e-9;
            whole(scale) && whole(offset)
        })
        .unwrap_or(3)
}

/// The reading as text, with the decimals its converter calls for.
fn format_number(value: f64, decimals: usize) -> String {
    let factor = 10f64.powi(decimals as i32);
    let rounded = (value * factor).round() / factor;
    // A rounding that lands on zero is zero, not "-0.0".
    let value = if rounded == 0.0 { 0.0 } else { rounded };
    format!("{value:.decimals$}")
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parameter(name: &str, encoding: &str, unit: Option<&str>) -> ReadableParameter {
        ReadableParameter {
            name: name.into(),
            encoding: Some(encoding.into()),
            unit: unit.map(str::to_string),
            name_texts: BTreeMap::new(),
            encoding_texts: BTreeMap::new(),
        }
    }

    #[test]
    fn a_state_is_named_in_the_other_pack_language_too() {
        let mut switch = parameter(
            "Switch",
            "bytes=0..0;mask=all;scale=1;offset=0;offset_first=true;states=0..0=Off|1..1=On",
            None,
        );
        switch
            .name_texts
            .insert("rus".into(), "Переключатель".into());
        switch.encoding_texts.insert(
            "rus".into(),
            "name=Переключатель;bytes=0..0;states=0..0=Выкл|1..1=Вкл".into(),
        );
        let decoded = decode_parameters(&[switch], &[1]);
        assert_eq!(decoded[0].state.as_deref(), Some("On"));
        assert_eq!(
            decoded[0].state_texts.get("rus").map(String::as_str),
            Some("Вкл")
        );
        assert_eq!(
            decoded[0].name_texts.get("rus").map(String::as_str),
            Some("Переключатель")
        );
    }

    #[test]
    fn engine_speed_scales_a_big_endian_pair_by_a_quarter() {
        let decoded = decode_parameters(
            &[parameter(
                "Engine speed",
                "bytes=0..1;size=2;mask=0xffff;converter=CVT_N_RPM_OFF_0_RES_0PT25;scale=0.25;offset=0;offset_first=true",
                Some("rpm"),
            )],
            &[0x1A, 0xF8],
        );
        assert_eq!(decoded[0].raw, Some(0x1AF8));
        assert_eq!(decoded[0].value.as_deref(), Some("1726.00"));
        assert_eq!(decoded[0].unit.as_deref(), Some("rpm"));
        assert_eq!(decoded[0].note, None);
    }

    /// A battery value as the module's own index describes it (ADR-0030,
    /// amended 2026-12-15): a size and no byte range, the offset added after
    /// the step, the range's ends where SDD's own document puts them.
    #[test]
    fn a_value_the_modules_index_describes_is_read_with_the_offset_after_the_step() {
        let drain = parameter(
            "Average quiescent current",
            "size=2;mask=0xffff;scale=0.5;offset=-250;offset_first=false",
            Some("mA"),
        );
        let read = |bytes: &[u8]| {
            decode_parameters(std::slice::from_ref(&drain), bytes)
                .remove(0)
                .value
        };
        assert_eq!(read(&[0x00, 0x00]).as_deref(), Some("-250.0"));
        assert_eq!(read(&[0x02, 0x20]).as_deref(), Some("22.0"));
        assert_eq!(read(&[0xFF, 0xFF]).as_deref(), Some("32517.5"));
        // An answer of another length is not placed.
        assert_eq!(read(&[0x02]), None);
    }

    /// A number that can be below nought is counted with its sign: the upper
    /// half of what its bits hold goes back to the lowest number
    /// (`ADR-0061`). The state is by the count itself, as SDD names it, and a
    /// count its bits cannot make is shown as it is.
    #[test]
    fn a_number_below_nought_has_its_sign() {
        let angle = "bytes=0..1;size=2;mask=0xffff;converter=X;\
                     map=0:0|32767:3276700|32768:-3276800|65535:-100;\
                     scale=0.1;offset=0;offset_first=false;signed=16;states=32768..32768=No value";
        let read = |encoding: &str, unit: &str, data: &[u8]| {
            let parameter = parameter("p", encoding, Some(unit));
            decode_parameters(&[parameter], data).remove(0)
        };
        let told = |data: [u8; 2]| read(angle, "deg", &data).value;
        assert_eq!(told([0xFF, 0x9C]).as_deref(), Some("-10.0"));
        assert_eq!(told([0x00, 0x64]).as_deref(), Some("10.0"));
        assert_eq!(told([0x80, 0x00]).as_deref(), Some("-3276.8"));
        assert_eq!(
            read(angle, "deg", &[0xFF, 0x9C]).unit.as_deref(),
            Some("deg")
        );
        assert_eq!(
            read(angle, "deg", &[0x80, 0x00]).state.as_deref(),
            Some("No value")
        );
        assert_eq!(read(angle, "deg", &[0xFF, 0x9C]).raw, Some(0xFF9C));

        let of_a_byte = "bytes=0..1;size=2;mask=0xfff;shift=0;map=0:0|127:127|128:-128|255:-1;\
                         scale=1;offset=0;offset_first=false;signed=8";
        assert_eq!(
            read(of_a_byte, "degC", &[0x00, 0xF6]).value.as_deref(),
            Some("-10")
        );
        let beyond = read(of_a_byte, "degC", &[0x01, 0x00]);
        assert_eq!((beyond.value.as_deref(), beyond.unit), (Some("256"), None));
        assert!(beyond.note.is_some());
    }

    #[test]
    fn offset_first_and_fractions_are_applied_as_recorded() {
        let decoded = decode_parameters(
            &[parameter(
                "Coolant",
                "bytes=0..0;size=1;mask=all;converter=X;scale=0.75;offset=-48;offset_first=true",
                Some("degC"),
            )],
            &[0x80],
        );
        // (128 - 48) * 0.75 = 60, written with the two decimals of 0.75
        assert_eq!(decoded[0].value.as_deref(), Some("60.00"));
        let decoded = decode_parameters(
            &[parameter(
                "Voltage",
                "bytes=0..0;mask=all;scale=0.1;offset=0;offset_first=true",
                Some("V"),
            )],
            &[123],
        );
        assert_eq!(decoded[0].value.as_deref(), Some("12.3"));
    }

    /// The decimals are the converter's own: 0.25 needs two, 0.5 one, 1
    /// none; finer than a thousandth is shown to the thousandth; and a
    /// reading keeps them when it lands on a whole number, so 21.0 and 21.5
    /// are the same width (2026-09-17).
    #[test]
    fn a_reading_carries_its_converter_decimals() {
        assert_eq!(decimals_for(0.25, 0.0), 2);
        assert_eq!(decimals_for(0.5, -80.0), 1);
        assert_eq!(decimals_for(1.0, -40.0), 0);
        assert_eq!(decimals_for(0.0048828125, 0.0), 3);
        assert_eq!(decimals_for(0.000030518, 0.0), 3);
        let half = [parameter(
            "Ambient",
            "bytes=0..0;size=1;mask=all;scale=0.5;offset=-80;offset_first=true",
            Some("degC"),
        )];
        assert_eq!(
            decode_parameters(&half, &[122])[0].value.as_deref(),
            Some("21.0")
        );
        assert_eq!(
            decode_parameters(&half, &[123])[0].value.as_deref(),
            Some("21.5")
        );
        assert_eq!(
            decode_parameters(&half, &[160])[0].value.as_deref(),
            Some("40.0")
        );
        let channel = [parameter(
            "Channel",
            "bytes=0..1;size=2;mask=0xffff;scale=0.0048828125;offset=0;offset_first=true",
            Some("V"),
        )];
        assert_eq!(
            decode_parameters(&channel, &[0x02, 0x00])[0]
                .value
                .as_deref(),
            Some("2.500")
        );
    }

    #[test]
    fn a_map_converter_is_recorded_but_not_applied() {
        let encoding =
            "bytes=0..1;mask=all;converter=M;map=0:0|32767:8191750|32768:-8192000|65535:-250";
        let decoded = decode_parameters(&[parameter("Slip", encoding, Some("rpm"))], &[0x40, 0x00]);
        assert_eq!(decoded[0].raw, Some(0x4000));
        assert_eq!(decoded[0].value.as_deref(), Some("16384"));
        // The unit is withheld: raw counts are not rpm.
        assert_eq!(decoded[0].unit, None);
        assert!(decoded[0]
            .note
            .as_deref()
            .unwrap()
            .contains("map converter"));
    }

    #[test]
    fn a_mask_selects_the_packed_field_and_missing_scaling_is_named() {
        let decoded = decode_parameters(
            &[parameter(
                "Flag",
                "bytes=0..0;size=1;mask=0x0f;shift=0",
                None,
            )],
            &[0xA5],
        );
        assert_eq!(decoded[0].raw, Some(0x05));
        assert_eq!(decoded[0].value.as_deref(), Some("5"));
        assert!(decoded[0].note.as_deref().unwrap().contains("no scaling"));
    }

    /// Several values of one byte, each from its own bits: the byte is
    /// shifted down, then masked.
    #[test]
    fn values_that_share_a_byte_are_read_each_from_its_own_bits() {
        let flag = |name: &str, shift: u32| {
            parameter(
                name,
                &format!("bytes=1..1;size=2;mask=0x1;shift={shift};scale=1;offset=0;offset_first=true;states=0..0=Inactive|1..1=Active"),
                Some("int"),
            )
        };
        let flags = [flag("a", 0), flag("b", 1), flag("c", 3), flag("d", 7)];
        let read = |byte: u8| -> Vec<String> {
            decode_parameters(&flags, &[0xFF, byte])
                .into_iter()
                .map(|value| value.state.unwrap())
                .collect()
        };
        assert_eq!(
            read(0b0000_1000),
            ["Inactive", "Inactive", "Active", "Inactive"]
        );
        assert_eq!(
            read(0b1000_0010),
            ["Inactive", "Active", "Inactive", "Active"]
        );
        assert_eq!(
            read(0b0000_0001),
            ["Active", "Inactive", "Inactive", "Inactive"]
        );
        // Three bits at the top of a word, the thirteen below them another
        // value's, as SDD lays out the suspension's list of invalid signals.
        let word = [
            parameter(
                "Reaction",
                "bytes=2..3;size=4;mask=0x1fff;shift=0;scale=1;offset=0",
                None,
            ),
            parameter(
                "Application",
                "bytes=2..2;size=4;mask=0x7;shift=5;scale=1;offset=0",
                None,
            ),
        ];
        let decoded = decode_parameters(&word, &[0x00, 0x00, 0xA1, 0x23]);
        assert_eq!((decoded[0].raw, decoded[1].raw), (Some(0x0123), Some(5)));
    }

    /// Where the data name no byte for a value of a byte or less, it is the
    /// first of the answer: SDD's lists number the others from the second on.
    /// The case is SAE J1979's `0x15`: the sensor's voltage is byte A, the
    /// trim byte B.
    #[test]
    fn a_byte_nobody_names_is_the_first_of_the_answer() {
        let sensor = [
            parameter(
                "Voltage",
                "size=2;mask=0xff;shift=0;scale=0.005;offset=0;offset_first=true",
                Some("V"),
            ),
            parameter(
                "Trim",
                "bytes=1..1;size=2;mask=0xff;shift=0;scale=1;offset=0;offset_first=true",
                None,
            ),
        ];
        let decoded = decode_parameters(&sensor, &[0x5A, 0xFF]);
        assert_eq!(decoded[0].value.as_deref(), Some("0.450"));
        assert_eq!(decoded[1].value.as_deref(), Some("255"));
        let flag = [parameter(
            "Flag",
            "size=4;mask=0x1;shift=2;scale=1;offset=0",
            None,
        )];
        assert_eq!(decode_parameters(&flag, &[0x04, 0, 0, 0])[0].raw, Some(1));
        assert_eq!(decode_parameters(&flag, &[0, 0, 0, 0x04])[0].raw, Some(0));
        // A value as wide as the answer is still the whole of it, and an
        // answer of another length is still not placed.
        let whole = [parameter(
            "Whole",
            "size=2;mask=0xffff;shift=0;scale=1;offset=0",
            None,
        )];
        assert_eq!(
            decode_parameters(&whole, &[0x12, 0x34])[0].raw,
            Some(0x1234)
        );
        assert_eq!(decode_parameters(&flag, &[0x04])[0].raw, None);
    }

    /// A copy of the library cut before the place was written down says that
    /// a value is narrower than its byte and not where in it. It is not
    /// guessed; what fills its bytes is read as ever.
    #[test]
    fn a_copy_that_does_not_say_which_bits_shows_no_value_and_says_so() {
        let older = [parameter(
            "Flag",
            "bytes=0..0;size=1;mask=0x1;scale=1;offset=0;offset_first=true;states=0..0=Off|1..1=On",
            None,
        )];
        let decoded = decode_parameters(&older, &[0x01]);
        assert_eq!(
            (decoded[0].raw, &decoded[0].value, &decoded[0].state),
            (None, &None, &None)
        );
        assert_eq!(decoded[0].note.as_deref(), Some(OLDER_COPY));
        for full in [
            "bytes=0..0;size=1;mask=0xff;scale=1;offset=0",
            "bytes=0..0;size=1;mask=all;scale=1;offset=0",
            "size=1;mask=0xff;scale=1;offset=0",
        ] {
            assert_eq!(
                decode_parameters(&[parameter("Full", full, None)], &[0x7B])[0].raw,
                Some(0x7B),
                "{full}"
            );
        }
    }

    #[test]
    fn a_short_response_is_named_not_padded() {
        let decoded = decode_parameters(
            &[parameter(
                "Wide",
                "bytes=0..3;size=4;mask=all;scale=1;offset=0;offset_first=true",
                None,
            )],
            &[0x01, 0x02],
        );
        assert_eq!(decoded[0].raw, None);
        assert!(decoded[0]
            .note
            .as_deref()
            .unwrap()
            .contains("holds 2 byte(s)"));
    }

    #[test]
    fn a_named_range_is_shown_beside_the_value() {
        let encoding = "bytes=0..0;size=1;mask=all;converter=C;scale=1;offset=0;offset_first=true;states=0..0=Variant not programmed.|1..1=UK|2..2=Ireland%3B Eire|3..255=Other%3Dunknown";
        let decoded = decode_parameters(&[parameter("Market", encoding, Some("int"))], &[2]);
        assert_eq!(decoded[0].value.as_deref(), Some("2"));
        assert_eq!(decoded[0].state.as_deref(), Some("Ireland; Eire"));
        let decoded = decode_parameters(&[parameter("Market", encoding, Some("int"))], &[7]);
        assert_eq!(decoded[0].state.as_deref(), Some("Other=unknown"));
        // Outside every named range there is no state, and no guess.
        let decoded = decode_parameters(
            &[parameter(
                "Market",
                "bytes=0..0;mask=all;scale=1;offset=0;offset_first=true;states=0..0=Off",
                Some("int"),
            )],
            &[1],
        );
        assert_eq!(decoded[0].state, None);
    }

    #[test]
    fn a_parameter_without_a_layout_says_so() {
        let decoded = decode_parameters(
            &[ReadableParameter {
                name: "Opaque".into(),
                encoding: None,
                unit: None,
                name_texts: BTreeMap::new(),
                encoding_texts: BTreeMap::new(),
            }],
            &[1, 2, 3],
        );
        assert_eq!(decoded[0].value, None);
        assert!(decoded[0]
            .note
            .as_deref()
            .unwrap()
            .contains("no byte layout"));
    }

    /// ADR-0027: an identification identifier is the text it holds, padding
    /// trimmed; what is not text is shown as bytes with the reason; and the
    /// text encoding names no byte range, so the bench asks the encoding
    /// rather than the span.
    #[test]
    fn a_text_identifier_is_the_string_it_holds() {
        let parameters = [parameter("ECU Core Assembly Number", "text=ascii", None)];
        assert!(is_text(&parameters));
        assert_eq!(parameters_span(&parameters), None);

        let decoded = decode_parameters(&parameters, b"8X23-14C088-AB\0\0\xFF");
        assert_eq!(decoded[0].value.as_deref(), Some("8X23-14C088-AB"));
        assert_eq!(decoded[0].raw, None);
        assert_eq!(decoded[0].note, None);

        let padded = decode_parameters(&parameters, b"  DPLA-12A650-BC  ");
        assert_eq!(padded[0].value.as_deref(), Some("DPLA-12A650-BC"));

        let binary = decode_parameters(&parameters, &[0x01, 0x02, 0x80]);
        assert_eq!(binary[0].value.as_deref(), Some("01 02 80"));
        assert!(binary[0].note.as_deref().unwrap().contains("not printable"));

        let empty = decode_parameters(&parameters, &[0x00, 0x00]);
        assert_eq!(empty[0].value, None);
        assert!(empty[0].note.as_deref().unwrap().contains("padding only"));
        assert!(!is_text(&[parameter(
            "Engine speed",
            "bytes=0..1;scale=0.25",
            Some("rpm")
        )]));
    }
}
