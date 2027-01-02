//! Decoding a VIN with SDD's own tables.
//!
//! The rules and attributes arrive as the text claims `sdd-ingest` recorded
//! verbatim from `VINDecode.xml`: a rule `1..3=SAJ;12!=B` places a VIN in a
//! decode model when every test passes; an attribute is `const=Jaguar` or
//! `chars=6..7;01=X200|02=X200`. Positions are one-based and inclusive, as
//! SDD counts them. Nothing is inferred beyond the tables: a VIN no rule
//! claims is reported as such, and an attribute whose characters the table
//! does not list stays absent.
//!
//! A few rows serve two programmes in one line, each part labelled with
//! its programme: SDD's Jaguar tables write engine `J` as "X200(2.5L AJ-V6)
//! or X351(5.0L SC AJ-133)" and plant `B` as "X400(Hw) or X300(BL)". Read
//! whole, such a row mixes two cars - an XJ of 2013 with the 5.0 V8 would
//! have been offered a V6 - so the part labelled with the decoded
//! programme is the value; where no part names it, the row stays as SDD
//! wrote it and says nothing about this car (`programme_parts`).
//!
//! The format check — seventeen characters, digits and capital letters
//! without I, O and Q — is ISO 3779's, not JLR's, and is applied before the
//! tables so a mistyped VIN is named as one rather than "not in the tables".

use app_contracts::{DecodedAttribute, VinDecodeSnapshot};
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use crate::engine_suggestion::suggest_powertrain;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VinTest {
    pub from: usize,
    pub to: usize,
    pub equal: bool,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VinRule {
    pub model: u32,
    pub tests: Vec<VinTest>,
}

impl VinRule {
    fn claims(&self, vin: &str) -> bool {
        self.tests
            .iter()
            .all(|test| (slice(vin, test.from, test.to) == test.value) == test.equal)
    }

    /// Whether every VIN this rule claims is claimed by `other` too.
    fn is_within(&self, other: &Self) -> bool {
        let fixed = |position: usize| {
            self.tests
                .iter()
                .filter(|test| test.equal && (test.from..=test.to).contains(&position))
                .find_map(|test| test.value.as_bytes().get(position - test.from).copied())
        };
        other.tests.iter().all(|wanted| {
            let mut places = (wanted.from..=wanted.to).zip(wanted.value.bytes());
            self.tests.contains(wanted)
                || if wanted.equal {
                    places.all(|(position, value)| fixed(position) == Some(value))
                } else {
                    places.any(|(position, value)| fixed(position).is_some_and(|it| it != value))
                }
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VinAttribute {
    Constant(String),
    Lookup {
        from: usize,
        to: usize,
        values: Vec<(String, String)>,
    },
}

/// SDD's VIN tables as the library holds them.
#[derive(Clone, Debug, Default)]
pub struct VinTables {
    /// In document order. Where two claim one VIN, `decode` takes the first
    /// of them, unless another is wholly inside it: SDD writes the Evoque
    /// Convertible's rule so, beside the Evoque's.
    pub rules: Vec<VinRule>,
    pub attributes: BTreeMap<u32, BTreeMap<String, VinAttribute>>,
    pub versions: BTreeMap<u32, String>,
}

fn unescape(text: &str) -> String {
    text.replace("%3D", "=")
        .replace("%7C", "|")
        .replace("%3B", ";")
        .replace("%25", "%")
}

fn positions(text: &str) -> Option<(usize, usize)> {
    let (from, to) = text.split_once("..")?;
    let (from, to) = (from.trim().parse().ok()?, to.trim().parse().ok()?);
    (from >= 1 && from <= to && to <= 17).then_some((from, to))
}

/// Parse a rule claim; `None` when the text is not one this decoder reads.
pub fn parse_rule(text: &str) -> Option<Vec<VinTest>> {
    let mut tests = Vec::new();
    for part in text.split(';') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (range, equal, value) = if let Some((range, value)) = part.split_once("!=") {
            (range, false, value)
        } else if let Some((range, value)) = part.split_once('=') {
            (range, true, value)
        } else {
            return None;
        };
        let (from, to) = positions(range)?;
        let value = value.trim().to_ascii_uppercase();
        if value.len() != to - from + 1 {
            return None;
        }
        tests.push(VinTest {
            from,
            to,
            equal,
            value,
        });
    }
    (!tests.is_empty()).then_some(tests)
}

/// Parse an attribute claim; `None` when the text is not one this decoder reads.
pub fn parse_attribute(text: &str) -> Option<VinAttribute> {
    if let Some(constant) = text.strip_prefix("const=") {
        return Some(VinAttribute::Constant(unescape(constant.trim())));
    }
    let rest = text.strip_prefix("chars=")?;
    let (range, rows) = rest.split_once(';')?;
    let (from, to) = positions(range)?;
    let values: Vec<(String, String)> = rows
        .split('|')
        .filter_map(|row| {
            let (value, decoded) = row.split_once('=')?;
            Some((value.trim().to_ascii_uppercase(), unescape(decoded.trim())))
        })
        .collect();
    (!values.is_empty()).then_some(VinAttribute::Lookup { from, to, values })
}

/// Upper-case, without spaces or hyphens people type into a VIN.
pub fn normalise_vin(input: &str) -> String {
    input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .flat_map(char::to_uppercase)
        .collect()
}

/// Why a VIN cannot be a VIN, by ISO 3779's format, or `None`.
pub fn format_issue(vin: &str) -> Option<String> {
    let count = vin.chars().count();
    if count != 17 {
        return Some(format!("a VIN has 17 characters; this has {count}"));
    }
    if let Some(bad) = vin.chars().find(|c| {
        !(c.is_ascii_digit() || (c.is_ascii_uppercase() && !matches!(c, 'I' | 'O' | 'Q')))
    }) {
        return Some(format!(
            "'{bad}' cannot occur in a VIN: only digits and capital letters other than I, O and Q"
        ));
    }
    None
}

fn slice(vin: &str, from: usize, to: usize) -> &str {
    &vin[from - 1..to]
}

impl VinTables {
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Decode a VIN with the tables; the snapshot says what was and was not
    /// established.
    pub fn decode(&self, input: &str) -> VinDecodeSnapshot {
        let vin = normalise_vin(input);
        let mut snapshot = VinDecodeSnapshot {
            vin: vin.clone(),
            valid: false,
            message: String::new(),
            decode_model: None,
            candidates: Vec::new(),
            program: None,
            model_year: None,
            attributes: Vec::new(),
            table_version: None,
            suggested_powertrain: None,
            suggested_variant: None,
        };
        if let Some(issue) = format_issue(&vin) {
            snapshot.message = format!("Not a VIN: {issue}.");
            return snapshot;
        }
        snapshot.valid = true;
        if self.is_empty() {
            snapshot.message =
                "The loaded data holds no VIN tables; choose the vehicle by hand.".into();
            return snapshot;
        }

        let mut candidates: Vec<u32> = Vec::new();
        let mut chosen: Option<&VinRule> = None;
        for rule in self.rules.iter().filter(|rule| rule.claims(&vin)) {
            if !candidates.contains(&rule.model) {
                candidates.push(rule.model);
            }
            if chosen.map_or(true, |so_far| {
                rule.is_within(so_far) && !so_far.is_within(rule)
            }) {
                chosen = Some(rule);
            }
        }
        snapshot.candidates = candidates.clone();
        let Some(model) = chosen.map(|rule| rule.model) else {
            snapshot.message =
                "SDD's VIN tables do not describe this VIN; choose the vehicle by hand.".into();
            return snapshot;
        };
        snapshot.decode_model = Some(model);
        snapshot.table_version = self.versions.get(&model).cloned();

        let mut missing = Vec::new();
        for (name, attribute) in self.attributes.get(&model).into_iter().flatten() {
            let value = match attribute {
                VinAttribute::Constant(value) => Some(value.clone()),
                VinAttribute::Lookup { from, to, values } => {
                    let chars = slice(&vin, *from, *to);
                    values
                        .iter()
                        .find(|(value, _)| value == chars)
                        .map(|(_, decoded)| decoded.clone())
                }
            };
            match value {
                Some(value) => {
                    if name == "Model" {
                        snapshot.program = Some(value.clone());
                    }
                    if name == "ModelYear" {
                        snapshot.model_year = value.trim().parse().ok();
                    }
                    snapshot.attributes.push(DecodedAttribute {
                        name: name.clone(),
                        value,
                    });
                }
                None => missing.push(name.clone()),
            }
        }

        // The decoded programme picks its own part of a row SDD wrote for
        // two programmes; the attributes are read before the programme is
        // known, so this is done once all of them are.
        if let Some(program) = snapshot.program.clone() {
            for attribute in &mut snapshot.attributes {
                if let Some(part) = programme_part(&attribute.value, &program) {
                    attribute.value = part;
                }
            }
        }

        let mut message = match (&snapshot.program, snapshot.model_year) {
            (Some(program), Some(year)) => format!("SDD's VIN tables read this as {program}, model year {year}."),
            (Some(program), None) => format!("SDD's VIN tables read this as {program}; the model year letter is not in the table."),
            _ => "SDD's VIN tables place this VIN but do not name the programme; choose it by hand.".into(),
        };
        if candidates.len() > 1 {
            message.push_str(&format!(
                " More than one decode model claims it ({}); {model} is used.",
                candidates
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !missing.is_empty() {
            message.push_str(&format!(
                " Not in the table for this VIN: {}.",
                missing.join(", ")
            ));
        }
        snapshot.message = message;
        snapshot
    }
}

/// The seventeen characters of a number being made up, each still free until
/// something claims it.
#[derive(Clone, Default)]
struct Draft([Option<char>; 17]);

impl Draft {
    /// Put `text` at the one-based position `from`; nothing changes where a
    /// character is taken by another one or cannot stand in a VIN.
    fn place(&mut self, from: usize, text: &str) -> bool {
        let places = self.0.iter().skip(from - 1).zip(text.chars());
        let fits = places.clone().count() == text.chars().count()
            && places.clone().all(|(taken, character)| {
                taken.map_or(true, |taken| taken == character)
                    && (character.is_ascii_digit()
                        || (character.is_ascii_uppercase()
                            && !matches!(character, 'I' | 'O' | 'Q')))
            });
        if fits {
            for (place, character) in self.0.iter_mut().skip(from - 1).zip(text.chars()) {
                *place = Some(character);
            }
        }
        fits
    }

    /// What nothing claimed: letters in the description, zeros in the
    /// serial number.
    fn finish(self) -> String {
        self.0
            .iter()
            .enumerate()
            .map(|(index, character)| {
                character.unwrap_or(if index < 8 || index == 9 || index == 10 {
                    'A'
                } else {
                    '0'
                })
            })
            .collect()
    }
}

impl VinTables {
    /// [`Self::example`] for the year the car is described as of, where that
    /// is one of its `years` and the tables know it; else for the first they
    /// know of these years.
    pub fn example_of_year(
        &self,
        programme: &str,
        described: Option<u16>,
        years: RangeInclusive<u16>,
        engines: &[String],
    ) -> Option<String> {
        described
            .filter(|year| years.contains(year))
            .and_then(|year| self.example(programme, year..=year, engines))
            .or_else(|| self.example(programme, years, engines))
    }

    /// A number these tables read as `programme` in one of `years`: what the
    /// bench's car calls itself (ADR-0049), so that it is recognised by the
    /// very tables that recognise a real one. The serial number is zeros, and
    /// no car carries it. The engine is one SDD's words tie to this programme;
    /// where none does, the engine's place holds a character the table lacks
    /// and the number names none. What somebody says of the engine is not
    /// asked: a car does not change its number for it.
    pub fn example(
        &self,
        programme: &str,
        years: RangeInclusive<u16>,
        engines: &[String],
    ) -> Option<String> {
        for year in years {
            for rule in &self.rules {
                let Some(attributes) = self.attributes.get(&rule.model) else {
                    continue;
                };
                let mut ruled = Draft::default();
                let stands = rule
                    .tests
                    .iter()
                    .filter(|test| test.equal)
                    .all(|test| ruled.place(test.from, &test.value));
                let (Some(model), Some(VinAttribute::Lookup { from, values, .. })) =
                    (attributes.get("Model"), attributes.get("ModelYear"))
                else {
                    continue;
                };
                if !stands {
                    continue;
                }
                let models: Vec<Option<(usize, &str)>> = match model {
                    VinAttribute::Constant(name) if name == programme => vec![None],
                    VinAttribute::Constant(_) => Vec::new(),
                    VinAttribute::Lookup { from, values, .. } => values
                        .iter()
                        .filter(|(_, name)| name == programme)
                        .map(|(code, _)| Some((*from, code.as_str())))
                        .collect(),
                };
                let letters = values
                    .iter()
                    .filter(|(_, decoded)| decoded.trim().parse() == Ok(year))
                    .map(|(letter, _)| letter.as_str());
                for letter in letters {
                    for place in &models {
                        let mut draft = ruled.clone();
                        if place.is_some_and(|(at, code)| !draft.place(at, code))
                            || !draft.place(*from, letter)
                        {
                            continue;
                        }
                        for (name, attribute) in attributes {
                            let VinAttribute::Lookup { from, to, values } = attribute else {
                                continue;
                            };
                            if name == "Engine" {
                                let code = engine_code(values, programme, engines)
                                    .unwrap_or_else(|| no_engine(values, to - from + 1));
                                draft.place(*from, &code);
                            } else {
                                // The first row that agrees with what stands already.
                                let _ = values.iter().any(|(code, _)| draft.place(*from, code));
                            }
                        }
                        let number = draft.finish();
                        let decoded = self.decode(&number);
                        if decoded.program.as_deref() == Some(programme)
                            && decoded.model_year == Some(year)
                        {
                            return Some(number);
                        }
                    }
                }
            }
        }
        None
    }
}

/// The table's character for the engine an example number names: a row SDD
/// wrote for this programme; else a row whose words fit one of its engines, and
/// only where every row of that engine names one size - the codes do not tell a
/// 2.7 diesel from a 3.0.
fn engine_code(rows: &[(String, String)], programme: &str, engines: &[String]) -> Option<String> {
    let engine_of = |words: &str| suggest_powertrain(engines, words);
    let size = |words: &str| {
        words
            .split(|character: char| !(character.is_ascii_digit() || character == '.'))
            .find(|part| part.len() == 3 && part.as_bytes()[1] == b'.')
            .map(str::to_string)
    };
    let own: Vec<(&String, String)> = rows
        .iter()
        .filter_map(|(code, words)| match programme_parts(words) {
            Some(_) => programme_part(words, programme).map(|part| (code, part)),
            None => Some((code, words.clone())),
        })
        .collect();
    let its_own = rows
        .iter()
        .find(|(_, words)| programme_part(words, programme).is_some())
        .map(|(code, _)| code.clone());
    its_own.or_else(|| {
        own.iter()
            .find(|(_, words)| {
                engine_of(words).is_some_and(|engine| {
                    let mut sizes = own
                        .iter()
                        .filter(|(_, other)| engine_of(other).as_ref() == Some(&engine))
                        .map(|(_, other)| size(other));
                    let first = sizes.next();
                    sizes.all(|other| Some(&other) == first.as_ref())
                })
            })
            .map(|(code, _)| (*code).clone())
    })
}

/// A character no row of the engine table begins with.
fn no_engine(rows: &[(String, String)], length: usize) -> String {
    "0123456789ABCDEFGHJKLMNPRSTUVWXYZ"
        .chars()
        .find(|character| !rows.iter().any(|(code, _)| code.starts_with(*character)))
        .map(|character| character.to_string().repeat(length))
        .unwrap_or_default()
}

/// The parts of a row SDD labelled by programme, `X200(2.5L AJ-V6) or
/// X351(5.0L SC AJ-133)` as `[("X200", "2.5L AJ-V6"), ("X351", "5.0L SC
/// AJ-133")]`; none unless there are two parts or more and every one is
/// labelled, so a row that merely says "or" ("with cDPF or TSS") is never
/// split.
pub fn programme_parts(text: &str) -> Option<Vec<(String, String)>> {
    let parts: Vec<&str> = text.split(" or ").map(str::trim).collect();
    if parts.len() < 2 {
        return None;
    }
    parts
        .iter()
        .map(|part| {
            let (label, rest) = part.split_once('(')?;
            let inner = rest.strip_suffix(')')?;
            let label = label.trim();
            let programme = label.len() >= 4
                && label.starts_with(['L', 'X'])
                && label[1..4].bytes().all(|b| b.is_ascii_digit())
                && label[4..].bytes().all(|b| b.is_ascii_uppercase());
            programme.then(|| (label.to_string(), inner.trim().to_string()))
        })
        .collect()
}

/// This programme's part of a row labelled by programme, if it has one.
fn programme_part(text: &str, program: &str) -> Option<String> {
    programme_parts(text)?
        .into_iter()
        .find(|(label, _)| label == program)
        .map(|(_, inner)| inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> VinTables {
        let mut tables = VinTables::default();
        tables.rules.push(VinRule {
            model: 1,
            tests: parse_rule("1..3=SYN;12..12!=B").unwrap(),
        });
        tables.rules.push(VinRule {
            model: 2,
            tests: parse_rule("1..3=SYN;12..12=B").unwrap(),
        });
        let mut one = BTreeMap::new();
        one.insert(
            "Brand".to_string(),
            parse_attribute("const=Synthetic").unwrap(),
        );
        one.insert(
            "Model".to_string(),
            parse_attribute("chars=6..7;01=SYNTHA|02=SYNTHA").unwrap(),
        );
        one.insert(
            "ModelName".to_string(),
            parse_attribute("chars=6..7;02=Synth A estate%3B long").unwrap(),
        );
        one.insert(
            "ModelYear".to_string(),
            parse_attribute("chars=10..10;A=2010|B=2011").unwrap(),
        );
        tables.attributes.insert(1, one);
        tables
            .versions
            .insert(1, "SDD table version: issue 1".into());
        tables
    }

    #[test]
    fn a_vin_is_placed_by_the_rules_and_read_by_the_attributes() {
        let decoded = tables().decode("syn a1 02 v b b ac12345");
        assert_eq!(decoded.vin, "SYNA102VBBAC12345");
        assert!(decoded.valid);
        assert_eq!(decoded.decode_model, Some(1));
        assert_eq!(decoded.program.as_deref(), Some("SYNTHA"));
        assert_eq!(decoded.model_year, Some(2011));
        let names: Vec<&str> = decoded.attributes.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, vec!["Brand", "Model", "ModelName", "ModelYear"]);
        assert_eq!(decoded.attributes[2].value, "Synth A estate; long");
        assert!(decoded.message.contains("SYNTHA, model year 2011"));
        assert_eq!(
            decoded.table_version.as_deref(),
            Some("SDD table version: issue 1")
        );
    }

    #[test]
    fn a_not_equal_test_routes_to_the_other_model_and_missing_rows_are_named() {
        let decoded = tables().decode("SYNA102VBBAB12345");
        assert_eq!(decoded.decode_model, Some(2));
        // Model 2 has no attributes in this table set.
        assert_eq!(decoded.program, None);
        assert!(decoded.message.contains("do not name the programme"));

        let decoded = tables().decode("SYNA109VBCAC12345");
        assert_eq!(decoded.decode_model, Some(1));
        assert_eq!(decoded.program, None);
        assert!(decoded
            .message
            .contains("Not in the table for this VIN: Model, ModelName, ModelYear"));
        assert_eq!(decoded.model_year, None);
    }

    /// The Evoque Convertible: SDD's rule for it stands after the Evoque's
    /// and inside it, so that the first in the order would never let it speak.
    #[test]
    fn a_rule_wholly_inside_another_is_the_cars_own() {
        let mut tables = tables();
        let rule = |model: u32, text: &str| VinRule {
            model,
            tests: parse_rule(text).unwrap(),
        };
        tables.rules = vec![
            rule(1, "1..4=SYNV;10..10!=C;10..10!=D"),
            rule(2, "1..4=SYNV;6..6=5;10..10=G"),
            // Claims some of the same numbers and others besides: no exception.
            rule(3, "1..3=SYN;6..7=51"),
        ];
        let model = |vin: &str| tables.decode(vin).decode_model;
        assert_eq!(model("SYNVA1AG0GH000000"), Some(1));
        assert_eq!(model("SYNVA5AG0GH000000"), Some(2));
        assert_eq!(model("SYNVA5AG0HH000000"), Some(1), "another year of it");
        assert_eq!(model("SYNVA51G0HH000000"), Some(1), "the first of the two");
        let both = tables.decode("SYNVA5AG0GH000000");
        assert_eq!(both.candidates, [1, 2]);
        assert!(both
            .message
            .contains("More than one decode model claims it (1, 2); 2 is used."));
        // Two rules that say the same: the first.
        tables.rules.swap(0, 1);
        tables.rules.push(rule(4, "1..4=SYNV;6..6=5;10..10=G"));
        assert_eq!(tables.decode("SYNVA5AG0GH000000").decode_model, Some(2));
    }

    #[test]
    fn a_row_written_for_two_programmes_gives_each_car_its_own_part() {
        // Synthetic programme codes in SDD's shape: X998 shares a row with
        // X999, as SDD's X200 shares engine J with the X351.
        let mut tables = tables();
        let one = tables.attributes.get_mut(&1).unwrap();
        one.insert(
            "Model".to_string(),
            parse_attribute("chars=6..7;01=X999|02=X999").unwrap(),
        );
        one.insert(
            "Engine".to_string(),
            parse_attribute(
                "chars=11..11;J=X998(2.5L AJ-V6) or X999(5.0L SC AJ-133)|K=X997(2.2L AJD-I4) or X996(4.0L AJ26)|F=306DT V6 3.0 Diesel with cDPF or TSS",
            )
            .unwrap(),
        );
        let engine = |vin: &str| {
            tables
                .decode(vin)
                .attributes
                .into_iter()
                .find(|attribute| attribute.name == "Engine")
                .map(|attribute| attribute.value)
        };
        // This car's part, and only it.
        assert_eq!(
            engine("SYNA102VBBJC12345").as_deref(),
            Some("5.0L SC AJ-133")
        );
        // A row with no part for this car stays as SDD wrote it.
        assert_eq!(
            engine("SYNA102VBBKC12345").as_deref(),
            Some("X997(2.2L AJD-I4) or X996(4.0L AJ26)")
        );
        // A row that only says "or" is one engine, never split.
        assert_eq!(
            engine("SYNA102VBBFC12345").as_deref(),
            Some("306DT V6 3.0 Diesel with cDPF or TSS")
        );
        assert_eq!(
            programme_parts("X998(2.5L AJ-V6) or X999(5.0L SC AJ-133)"),
            Some(vec![
                ("X998".to_string(), "2.5L AJ-V6".to_string()),
                ("X999".to_string(), "5.0L SC AJ-133".to_string())
            ])
        );
        // A label must be a programme code.
        assert_eq!(programme_parts("SYNTHA(5.0L SC) or X998(2.5L)"), None);
        assert_eq!(programme_part("X998(2.5L) or X999(5.0L SC)", "X997"), None);
    }

    #[test]
    fn an_example_number_is_read_back_as_the_car_it_was_made_for() {
        let mut tables = tables();
        let one = tables.attributes.get_mut(&1).unwrap();
        one.insert(
            "Engine".to_string(),
            parse_attribute(
                "chars=8..8;V=508PN - V8 5.0 NA Petrol|D=306DT V6 3.0 Diesel|E=276DT V6 2.7 Diesel",
            )
            .unwrap(),
        );
        let engines = ["V8NA".to_string(), "V6DIESEL".to_string()];
        let engine = |number: &str| {
            tables
                .decode(number)
                .attributes
                .into_iter()
                .find(|attribute| attribute.name == "Engine")
                .map(|attribute| attribute.value)
        };
        // The first year of the range the tables know, the serial all zeros.
        let number = tables.example("SYNTHA", 2009..=2011, &engines).unwrap();
        assert!(number.ends_with("000000"), "{number}");
        let decoded = tables.decode(&number);
        assert_eq!(decoded.program.as_deref(), Some("SYNTHA"));
        assert_eq!(decoded.model_year, Some(2010));
        // One size of V8 and two of the diesel: only the V8 is told apart.
        assert_eq!(engine(&number).as_deref(), Some("508PN - V8 5.0 NA Petrol"));
        // Where no row can be told to be this car's, none is named.
        let diesels = ["V6DIESEL".to_string()];
        let unsaid = tables.example("SYNTHA", 2010..=2010, &diesels).unwrap();
        assert_eq!(engine(&unsaid), None);
        // A row SDD wrote for this very programme comes before any other.
        tables.attributes.get_mut(&1).unwrap().insert(
            "Model".to_string(),
            parse_attribute("chars=6..7;01=X351|02=X351").unwrap(),
        );
        tables.attributes.get_mut(&1).unwrap().insert(
            "Engine".to_string(),
            parse_attribute(
                "chars=8..8;K=4.2L SC AJ-33 V8|J=X200(2.5L AJ-V6) or X351(5.0L SC AJ-133)",
            )
            .unwrap(),
        );
        let its_own = tables
            .example("X351", 2010..=2010, &["V8SC".to_string()])
            .unwrap();
        assert_eq!(&its_own[7..8], "J");
        // No such car, or no such year of it: no number.
        assert_eq!(tables.example("SYNTHZ", 2010..=2011, &engines), None);
        assert_eq!(tables.example("SYNTHA", 1999..=2001, &engines), None);
    }

    #[test]
    fn an_example_number_says_the_year_of_the_car_described() {
        let tables = tables();
        let year_of = |described: Option<u16>| {
            let number = tables
                .example_of_year("SYNTHA", described, 2009..=2012, &[])
                .unwrap();
            tables.decode(&number).model_year
        };
        assert_eq!(year_of(Some(2011)), Some(2011));
        // No year said, one the tables do not know, one of another car: the
        // first they know of these years.
        for described in [None, Some(2012), Some(2014)] {
            assert_eq!(year_of(described), Some(2010), "{described:?}");
        }
    }

    #[test]
    fn a_malformed_vin_is_named_before_any_table_is_consulted() {
        let decoded = tables().decode("SYNA102VBBAC1234");
        assert!(!decoded.valid);
        assert!(decoded.message.contains("17 characters; this has 16"));
        let decoded = tables().decode("SYNA1O2VBBAC12345");
        assert!(decoded.message.contains("'O' cannot occur"));
        let decoded = tables().decode("SAJA102VBBAC12345");
        assert!(decoded.valid);
        assert_eq!(decoded.decode_model, None);
        assert!(decoded.message.contains("do not describe this VIN"));
    }
}
