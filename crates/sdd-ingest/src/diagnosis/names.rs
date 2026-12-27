//! The name an advice is shown by.

/// What stands in capitals in a sentence too.
const ABBREVIATIONS: &[&str] = &[
    "AAM", "ABS", "AC", "ACC", "ACM", "ADCM", "ADHLS", "ADRC", "AFS", "AHCM", "AJ", "AM", "ASU",
    "ATC", "AUX", "AWD", "BCM", "BCMB", "BMS", "CAN", "CCF", "CCM", "CD", "CDDJ", "CJB", "CPM",
    "DAB", "DABM", "DC", "DCSM", "DPF", "DSC", "DSM", "DTC", "DVD", "EATC", "ECM", "ECU", "EDCM",
    "EEGR", "EGR", "EPB", "EPBCM", "EVAP", "FCDIM", "FCIM", "FCIMB", "FEM", "FETM", "FFH", "FLM",
    "FM", "FSC", "FSJB", "GEM", "GPS", "GSM", "HC", "HCM", "HCMB", "HEGO", "HID", "HLDF", "HO2S",
    "HS", "HVAC", "IAT", "ICM", "ICS", "IP", "IPC", "JDM", "JLR", "LED", "LH", "LIN", "MAF", "MAP",
    "MIL", "MOST", "MS", "NAV", "NCM", "NOX", "NVH", "OBD", "OCS", "ODST", "PAM", "PAS", "PATS",
    "PBM", "PCM", "PCMD", "PCMP", "PDM", "PWM", "RCM", "RDCM", "RDUM", "REM", "RF", "RFA", "RH",
    "RJB", "RKE", "RLM", "RSJB", "SASM", "SCLM", "SCP", "SCR", "SDARS", "SRM", "SRS", "SUMB",
    "TCCM", "TCM", "TDV", "TEL", "TMC", "TPM", "TPMS", "TV", "TVM", "UHEGO", "UK", "USB", "VACM",
    "VCM", "VCT", "VDM", "VICS", "VIM", "VIN", "VVT", "XE", "XF", "XJ", "XK", "ZF",
];

/// What a document's title begins with: its kind and its number, each known
/// by its letters.
const DOCUMENT_KINDS: [&str; 5] = ["TSB", "SSM", "SMM", "HELP", "NA_SSM"];
const DOCUMENT_NUMBERS: [&str; 7] = ["SSM", "JTB", "LTB", "TSB", "JL", "LA", "LS"];

/// SDD's name without what the screen says beside it - a document's kind and
/// number - and without the marks of its own typesetting: `%H(TCM)` for an
/// abbreviation, two blanks in a row, a full stop at the end. What is written
/// all in capitals is read as a sentence.
pub(super) fn tidy(number: &str, written: &str) -> String {
    let mut kept: Vec<String> = ABBREVIATIONS.iter().map(|word| word.to_string()).collect();
    let plain = without_marks(written, &mut kept);
    let mut parts: Vec<&str> = plain.split(" – ").collect();
    let begins_with_a_number = |part: &str| {
        part.split(' ').all(|word| {
            word == number
                || DOCUMENT_KINDS.contains(&word)
                || DOCUMENT_NUMBERS.iter().any(|letters| {
                    word.trim_start_matches("NA_")
                        .strip_prefix(letters)
                        .is_some_and(|rest| rest.starts_with(|first: char| first.is_ascii_digit()))
                })
        })
    };
    while parts.len() > 1 && begins_with_a_number(parts[0]) {
        parts.remove(0);
    }
    parts
        .iter()
        .map(|part| sentence(part, &kept))
        .collect::<Vec<_>>()
        .join(" – ")
}

/// A sentence of SDD's without those marks, begun with a capital.
pub(crate) fn plain_sentence(written: &str) -> String {
    let plain = tidy("", written);
    let mut letters = plain.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => plain,
    }
}

fn without_marks(written: &str, kept: &mut Vec<String>) -> String {
    let mut text = String::with_capacity(written.len());
    let mut rest = written;
    while let Some(at) = rest.find("%H(").or_else(|| rest.find("%h(")) {
        let (before, marked) = rest.split_at(at);
        let marked = &marked[3..];
        let end = marked.find(')').unwrap_or(marked.len());
        text.push_str(before);
        text.push_str(&marked[..end]);
        kept.push(marked[..end].to_string());
        rest = marked.get(end + 1..).unwrap_or_default();
    }
    text.push_str(rest);
    let text = text.replace('`', "'").replace("'S ", "'s ");
    let words: Vec<&str> = text
        .split_whitespace()
        .map(|word| match word {
            "-" | "–" | "—" => "–",
            word => word,
        })
        .collect();
    words
        .join(" ")
        .trim_matches([' ', '*', '–', '.'])
        .to_string()
}

fn sentence(part: &str, kept: &[String]) -> String {
    let letters = part.replace("'s ", " ");
    if letters.chars().any(char::is_lowercase) || !part.contains(' ') {
        return part.to_string();
    }
    let mut out = String::with_capacity(part.len());
    let mut word = String::new();
    for character in part.chars().chain([' ']) {
        if character.is_alphanumeric() {
            word.push(character);
            continue;
        }
        push_word(&mut out, &word, kept);
        word.clear();
        out.push(character);
    }
    out.truncate(out.trim_end().len());
    out
}

fn push_word(out: &mut String, word: &str, kept: &[String]) {
    let is_kept = word.chars().any(|character| character.is_ascii_digit())
        || kept.iter().any(|known| known == word)
        || word.len() == 1 && !out.is_empty() && word != "A" && !out.ends_with('\'');
    let first = !out.chars().any(char::is_alphanumeric);
    if is_kept {
        out.push_str(word);
    } else if first {
        let mut letters = word.chars();
        out.extend(letters.next());
        out.push_str(&letters.as_str().to_lowercase());
    } else {
        out.push_str(&word.to_lowercase());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_said_without_the_documents_number_and_its_marks() {
        for (number, written, name) in [
            (
                "JTB00195v2",
                "TSB JTB00195v2 - Vehicle in Restricted Performance",
                "Vehicle in Restricted Performance",
            ),
            (
                "SSM51357",
                "SSM SSM51357 – Fuel Sender  Fault",
                "Fuel Sender Fault",
            ),
            ("SSM65437", "NA_SSM SSM65437 - DTC P026A", "DTC P026A"),
            (
                "X",
                "HELP – STARTER MOTOR TEST – Help Guide",
                "Starter motor test – Help Guide",
            ),
            ("X", "AJ133 - Water Pump", "AJ133 – Water Pump"),
            (
                "T1",
                "ACCELERATOR PEDAL POSITION SENSOR 1 FAILURE",
                "Accelerator pedal position sensor 1 failure",
            ),
            (
                "T2",
                "ABS MODULE FAULT - LH SIDE",
                "ABS module fault – LH side",
            ),
            (
                "T3",
                "Crankshaft position sensor failure.",
                "Crankshaft position sensor failure",
            ),
            (
                "T4",
                "Front left tweeter  -  Fault",
                "Front left tweeter – Fault",
            ),
            ("T5", "%H(QXM) SUPPLY VOLTAGE", "QXM supply voltage"),
            ("T6", "DRIVER'S SEAT MOTOR", "Driver's seat motor"),
            ("T7", "Driver'S seat motor", "Driver's seat motor"),
            ("T8", " * XF Limited `Seat Rock` ", "XF Limited 'Seat Rock'"),
        ] {
            assert_eq!(tidy(number, written), name);
        }
    }
}
