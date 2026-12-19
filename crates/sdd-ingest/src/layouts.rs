//! How a module's own index describes the bytes of an identifier.
//!
//! SDD describes a parameter's bytes in two places. The DID formatting
//! documents hold most of them; the per-module index (`MDX_BCM.xml`) holds
//! the bytes of the identifiers that module answers, for that programme and
//! model year. The battery monitor is described in the second place alone:
//! until 2026-12-15 twelve of the fourteen battery values of a 2012 Range
//! Rover were shown as bytes with the note that no layout is recorded, and
//! eleven of the twelve stand in the car's own `MDX_BCM.xml`.
//!
//! The scaling rule is the documents' own: a field's lowest value is its
//! `OFFSET` and its highest is the largest count times `RESOLUTION` plus
//! `OFFSET`, which is what `RANGE_LOW` and `RANGE_HIGH` beside them say. The
//! offset differs between cars (the quiescent current starts at -250 mA on
//! one and at -1000 mA on another), so a layout is taken from the same
//! programme, model-year marker and module, and from nowhere else.
//!
//! Only a layout that can be read in one way is taken: one field, covering
//! the whole answer. Where a field begins in an answer that holds several is
//! not established - SDD counts bits, and from which end is not stated - so
//! such an identifier keeps no layout and its value is shown as bytes.

use crate::did::escape_state_name;
use crate::platform::parse_hex;
use crate::{child_element, child_text};
use knowledge::KnowledgeError;
use roxmltree::Node;
use std::collections::BTreeMap;

/// The bytes of one identifier as a module's index describes them, in the
/// encoding the DID formatting adapter writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentifierLayout {
    pub encoding: String,
    pub unit: Option<String>,
}

/// The layouts of many modules, by programme, model-year marker, module and
/// identifier. Built by the exporter from the module indexes and handed to
/// the platform adapter, which names the parameters.
#[derive(Clone, Debug, Default)]
pub struct ModuleLayouts {
    /// `None` where two documents of one module describe an identifier
    /// differently: neither is believed over the other.
    rows: BTreeMap<(String, String, String), BTreeMap<u16, Option<IdentifierLayout>>>,
}

impl ModuleLayouts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Every layout one module index gives. The programme, the marker and
    /// the module come from where the file sits and what it is called: the
    /// document names no car, and its header sometimes names another module.
    /// Answers how many identifiers of it have a layout.
    pub fn read(
        &mut self,
        program: &str,
        marker: &str,
        module: &str,
        input: &str,
    ) -> Result<usize, KnowledgeError> {
        let document = roxmltree::Document::parse(input)
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let rows = self
            .rows
            .entry((program.to_string(), marker.to_string(), module.to_string()))
            .or_default();
        let mut found = 0;
        for did in document
            .descendants()
            .filter(|node| node.has_tag_name("DID"))
        {
            let Some((identifier, layout)) = layout_of(did) else {
                continue;
            };
            found += 1;
            rows.entry(identifier)
                .and_modify(|known| {
                    if known.as_ref() != Some(&layout) {
                        *known = None;
                    }
                })
                .or_insert(Some(layout));
        }
        Ok(found)
    }

    pub fn get(
        &self,
        program: &str,
        marker: &str,
        module: &str,
        identifier: u16,
    ) -> Option<&IdentifierLayout> {
        self.rows
            .get(&(program.to_string(), marker.to_string(), module.to_string()))?
            .get(&identifier)?
            .as_ref()
    }
}

/// The identifier and its layout, where the element gives one that can be
/// read in one way only.
pub(crate) fn layout_of(did: Node<'_, '_>) -> Option<(u16, IdentifierLayout)> {
    let number = u16::try_from(parse_hex(child_text(did, "NUMBER")?.trim())?).ok()?;
    let size: u32 = child_text(did, "BYTE_SIZE")?.trim().parse().ok()?;
    if !(1..=8).contains(&size) {
        return None;
    }
    let field = only_child(did, "SUB_FIELD")?;
    let bit = |name: &str| child_text(field, name)?.trim().parse::<u32>().ok();
    if bit("LEAST_SIG_BIT")? != 0 || bit("MOST_SIG_BIT")? != size * 8 - 1 {
        return None;
    }
    let definition = only_child(field, "DATA_DEFINITION")?;
    // What `DATA_REVERT` does to a value is not established.
    if child_element(definition, "DATA_REVERT").is_some() {
        return None;
    }
    let mask = u64::MAX >> (64 - size * 8);
    let placed = format!("size={size};mask=0x{mask:x}");
    let layout = match child_text(definition, "DATA_TYPE")?.trim() {
        "unsigned" => {
            let numeric = child_element(definition, "NUMERIC_PARAMETERS")?;
            let scale = decimal(child_text(numeric, "RESOLUTION")?)?;
            let offset = decimal(child_text(numeric, "OFFSET")?)?;
            IdentifierLayout {
                encoding: format!("{placed};scale={scale};offset={offset};offset_first=false"),
                unit: child_text(numeric, "UNITS").and_then(unit_code),
            }
        }
        "enumerated" => {
            let states: Vec<String> = child_element(definition, "ENUMERATED_PARAMETERS")?
                .children()
                .filter(|node| node.has_tag_name("ENUM_MEMBER"))
                .filter_map(|member| {
                    let value = parse_hex(child_text(member, "ENUM_VALUE")?.trim())?;
                    let name = child_text(member, "DESCRIPTION")?.trim();
                    (!name.is_empty())
                        .then(|| format!("{value}..{value}={}", escape_state_name(name)))
                })
                .collect();
            if states.is_empty() {
                return None;
            }
            IdentifierLayout {
                encoding: format!(
                    "{placed};scale=1;offset=0;offset_first=false;states={}",
                    states.join("|")
                ),
                unit: None,
            }
        }
        _ => return None,
    };
    Some((number, layout))
}

fn only_child<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    let mut found = node.children().filter(|child| child.has_tag_name(name));
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// A number as the document means it. Some documents hold single-precision
/// numbers written out long - `0.009999999776` is the nearest one to 0.01 -
/// and the shortest text that reads back as the same number is the one that
/// was typed.
fn decimal(text: &str) -> Option<String> {
    let value: f32 = text.trim().parse().ok()?;
    value.is_finite().then(|| value.to_string())
}

/// The index's unit in the DID formatting documents' codes, where the two
/// write the same unit differently; nothing where it says there is none.
fn unit_code(text: &str) -> Option<String> {
    match text.trim() {
        "" | "-" | "None" | "Undefined / Not Used" => None,
        "Amp" => Some("A".into()),
        "%" => Some("pct".into()),
        "KM" => Some("km".into()),
        other => Some(other.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn did(size: u32, body: &str) -> String {
        format!(
            "<MDX><ECU_DATA><DATA_IDENTIFIERS><DID ID=\"did_4025\"><NAME>Synthetic</NAME>\
             <NUMBER>0x4025</NUMBER><BYTE_SIZE>{size}</BYTE_SIZE>{body}</DID>\
             </DATA_IDENTIFIERS></ECU_DATA></MDX>"
        )
    }

    fn field(low: u32, high: u32, definition: &str) -> String {
        format!(
            "<SUB_FIELD><LEAST_SIG_BIT>{low}</LEAST_SIG_BIT><MOST_SIG_BIT>{high}</MOST_SIG_BIT>\
             <DATA_DEFINITION>{definition}</DATA_DEFINITION></SUB_FIELD>"
        )
    }

    fn numeric(kind: &str, resolution: &str, offset: &str, units: &str) -> String {
        format!(
            "<DATA_TYPE>{kind}</DATA_TYPE><NUMERIC_PARAMETERS><RESOLUTION>{resolution}</RESOLUTION>\
             <OFFSET>{offset}</OFFSET><UNITS>{units}</UNITS></NUMERIC_PARAMETERS>"
        )
    }

    fn read(document: &str) -> Option<IdentifierLayout> {
        let mut layouts = ModuleLayouts::new();
        layouts.read("SYNTHA", "MY10", "BCM", document).unwrap();
        layouts.get("SYNTHA", "MY10", "BCM", 0x4025).cloned()
    }

    #[test]
    fn a_field_that_is_the_whole_answer_gives_its_size_step_and_offset() {
        let layout = read(&did(
            2,
            &field(0, 15, &numeric("unsigned", "0.009999999776", "-20", "Amp")),
        ))
        .expect("a layout");
        assert_eq!(
            layout.encoding,
            "size=2;mask=0xffff;scale=0.01;offset=-20;offset_first=false"
        );
        assert_eq!(layout.unit.as_deref(), Some("A"));
        // No unit where the document says there is none.
        let counter = read(&did(
            1,
            &field(0, 7, &numeric("unsigned", "1", "0", "Undefined / Not Used")),
        ))
        .unwrap();
        assert_eq!(counter.unit, None);
    }

    #[test]
    fn named_values_become_states() {
        let layout = read(&did(
            1,
            &field(
                0,
                7,
                "<DATA_TYPE>enumerated</DATA_TYPE><ENUMERATED_PARAMETERS>\
                 <ENUM_MEMBER><ENUM_VALUE>0x00</ENUM_VALUE><DESCRIPTION>Type A</DESCRIPTION></ENUM_MEMBER>\
                 <ENUM_MEMBER><ENUM_VALUE>0x10</ENUM_VALUE><DESCRIPTION>Type B; 80Ah</DESCRIPTION></ENUM_MEMBER>\
                 </ENUMERATED_PARAMETERS>",
            ),
        ))
        .expect("a layout");
        assert_eq!(
            layout.encoding,
            "size=1;mask=0xff;scale=1;offset=0;offset_first=false;states=0..0=Type A|16..16=Type B%3B 80Ah"
        );
    }

    /// Everything that could be read in two ways, or in one nobody has
    /// established, is left without a layout.
    #[test]
    fn what_is_not_one_plain_field_keeps_no_layout() {
        let plain = numeric("unsigned", "1", "0", "Amp");
        for (why, document) in [
            (
                "a field inside a longer answer",
                did(4, &field(8, 23, &plain)),
            ),
            (
                "two fields",
                did(
                    2,
                    &format!("{}{}", field(0, 7, &plain), field(8, 15, &plain)),
                ),
            ),
            (
                "a signed number",
                did(2, &field(0, 15, &numeric("signed", "1", "0", "Amp"))),
            ),
            (
                "a reversal nobody has explained",
                did(
                    2,
                    &field(0, 15, &format!("{plain}<DATA_REVERT>yes</DATA_REVERT>")),
                ),
            ),
            (
                "a number without its step",
                did(2, &field(0, 15, "<DATA_TYPE>unsigned</DATA_TYPE>")),
            ),
            ("no field at all", did(2, "")),
        ] {
            assert_eq!(read(&document), None, "{why}");
        }
    }

    #[test]
    fn a_layout_belongs_to_one_car_and_module_and_a_disagreement_leaves_none() {
        let mut layouts = ModuleLayouts::new();
        let at = |offset: &str| did(2, &field(0, 15, &numeric("unsigned", "0.5", offset, "mA")));
        layouts.read("SYNTHA", "MY10", "BCM", &at("-250")).unwrap();
        layouts.read("SYNTHA", "MY14", "BCM", &at("-1000")).unwrap();
        let offset_at = |layouts: &ModuleLayouts, marker: &str| {
            layouts
                .get("SYNTHA", marker, "BCM", 0x4025)
                .map(|layout| layout.encoding.contains("offset=-250"))
        };
        assert_eq!(offset_at(&layouts, "MY10"), Some(true));
        assert_eq!(offset_at(&layouts, "MY14"), Some(false));
        assert!(layouts.get("SYNTHA", "MY12", "BCM", 0x4025).is_none());
        assert!(layouts.get("SYNTHA", "MY10", "GWM", 0x4025).is_none());
        // The same said twice stands; two documents that differ cancel out.
        layouts.read("SYNTHA", "MY10", "BCM", &at("-250")).unwrap();
        assert_eq!(offset_at(&layouts, "MY10"), Some(true));
        layouts.read("SYNTHA", "MY10", "BCM", &at("-1000")).unwrap();
        assert_eq!(offset_at(&layouts, "MY10"), None);
    }
}
