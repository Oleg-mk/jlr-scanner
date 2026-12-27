//! A rule of SDD's diagnosis as its files write it, and the plain ways it
//! comes to.
//!
//! A map is a file of rules. A rule leads to one candidate, has a weight and
//! holds when every one of its terms does; a term asks for a complaint, for a
//! fault code, for a condition of the car, or names a list the rules of a
//! model-year share. Such a list holds when one of its rows does, a row when
//! all in it does.

use super::condition::{settled, Test};
use crate::xml::child_element;
use knowledge::KnowledgeError;
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};

const XLINK: &str = "http://www.w3.org/1999/xlink";
/// More rows than this in one term is no list anybody wrote: two lists have
/// been multiplied.
const MOST_ROWS: usize = 4096;
/// A list may name another; none does so deeper than this.
const DEEPEST_LIST: usize = 4;

/// What one part of a rule asks, `not` turned in already: a complaint or a
/// code that begins with `!` is one the car must not have.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Atom {
    Complaint(String),
    Code(String),
    Condition(String),
}

/// Alternatives, each a set that holds together.
pub(super) type Rows = Vec<BTreeSet<Atom>>;

#[derive(Clone, Debug)]
enum Asks {
    /// Settled before any car is looked at.
    Always(bool),
    /// One of these; almost always there is one.
    Any(Vec<Atom>),
    /// Another list, or one part of it: the folder it is in, its name, and
    /// the row and the part.
    Named {
        folder: Option<String>,
        path: Vec<String>,
    },
    Unknown(String),
}

#[derive(Clone, Debug)]
pub(super) struct Term {
    asks: Asks,
    not: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Rule {
    /// The candidate's element without its ending: `SPA-PINPOINT`.
    pub candidate: String,
    pub number: String,
    pub title: String,
    pub weight: u8,
    pub terms: Vec<Term>,
}

type List = Vec<(String, Vec<(String, Term)>)>;

/// The maps and the shared lists, by the names the model-years call them by.
#[derive(Clone, Debug, Default)]
pub struct RuleShelf {
    maps: BTreeMap<String, Vec<Rule>>,
    lists: BTreeMap<String, BTreeMap<String, List>>,
    /// The complaints whose number an earlier line of the list has already,
    /// each by the line above it and its own.
    twice: BTreeSet<String>,
}

/// Why a rule comes to nothing.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Dead {
    /// A condition of it holds in no session of ours, or on no car.
    Never,
    /// Something in it is not understood: named, so that it is seen.
    NotRead(String),
}

impl RuleShelf {
    /// One map, by its path from the folder of the rules.
    pub fn insert_map(&mut self, path: &str, input: &str) -> Result<(), KnowledgeError> {
        let document = parse(input)?;
        let mut rules = Vec::new();
        for node in elements(document.root_element()) {
            if !node.tag_name().name().ends_with("SYMPTOM-MAP-RULE") {
                continue;
            }
            rules.extend(rule(node));
        }
        self.maps.insert(map_key(path), rules);
        Ok(())
    }

    /// The lists one model-year's rules share, by the name of their folder.
    pub fn insert_lists(&mut self, folder: &str, input: &str) -> Result<(), KnowledgeError> {
        let document = parse(input)?;
        let lists = self.lists.entry(folder.to_ascii_uppercase()).or_default();
        for node in document
            .descendants()
            .filter(|node| node.has_tag_name("EXPRESSION"))
        {
            let rows = elements(node)
                .map(|row| {
                    let parts = elements(row)
                        .flat_map(|part| terms_of(part, false))
                        .collect();
                    (name_of(row), parts)
                })
                .collect();
            lists.insert(name_of(node), rows);
        }
        Ok(())
    }

    /// The list of complaints the rules name theirs from.
    pub fn insert_complaints(&mut self, input: &str) -> Result<(), KnowledgeError> {
        let document = parse(input)?;
        self.twice = complaint_numbers(document.root_element())
            .into_iter()
            .map(|(_, number)| number)
            .filter(|number| number.contains('/'))
            .collect();
        Ok(())
    }

    pub(super) fn map(&self, path: &str) -> Option<&[Rule]> {
        self.maps.get(&map_key(path)).map(Vec::as_slice)
    }

    /// The terms of a rule, each as its rows. A term that holds for every car
    /// is left out; a rule with one that holds for none is dead.
    pub(super) fn rows_of(&self, rule: &Rule) -> Result<Vec<Rows>, Dead> {
        let mut all = Vec::new();
        for term in &rule.terms {
            match self.rows(term, None, 0)? {
                Outcome::Always => {}
                Outcome::Never => return Err(Dead::Never),
                Outcome::Rows(rows) => all.push(rows),
            }
        }
        Ok(all)
    }

    fn rows(&self, term: &Term, folder: Option<&str>, depth: usize) -> Result<Outcome, Dead> {
        let outcome = match &term.asks {
            Asks::Always(holds) => return Ok(Outcome::settled(*holds != term.not)),
            Asks::Any(atoms) => Outcome::Rows(
                atoms
                    .iter()
                    .map(|atom| BTreeSet::from([self.told(atom)]))
                    .collect(),
            ),
            Asks::Unknown(what) => return Err(Dead::NotRead(what.clone())),
            Asks::Named { folder: own, path } => {
                self.named(own.as_deref().or(folder), path, depth)?
            }
        };
        if term.not {
            turned_round(outcome)
        } else {
            Ok(outcome)
        }
    }

    /// A complaint by its own number; the few that share one with another
    /// keep the line above beside it.
    fn told(&self, atom: &Atom) -> Atom {
        match atom {
            Atom::Complaint(named) if !self.twice.contains(named) => {
                let own = named.rsplit('/').next().unwrap_or(named);
                Atom::Complaint(own.to_string())
            }
            other => other.clone(),
        }
    }

    fn named(&self, folder: Option<&str>, path: &[String], depth: usize) -> Result<Outcome, Dead> {
        // SDD's own switches: a rule that names the first is on, the second
        // off.
        match path.first().map(String::as_str) {
            Some("EnabledCandidate") => return Ok(Outcome::Always),
            Some("DisabledCandidate") => return Ok(Outcome::Never),
            _ => {}
        }
        let lost = || Dead::NotRead(format!("no such list: {:?}", path.join("/")));
        if depth > DEEPEST_LIST {
            return Err(lost());
        }
        let list = folder
            .and_then(|folder| self.lists.get(&folder.to_ascii_uppercase()))
            .zip(path.first())
            .and_then(|(lists, name)| lists.get(name))
            .ok_or_else(lost)?;
        if let [_, row, part] = path {
            let term = list
                .iter()
                .find(|(id, _)| id == row)
                .and_then(|(_, parts)| parts.iter().find(|(id, _)| id == part))
                .map(|(_, term)| term)
                .ok_or_else(lost)?;
            return self.rows(term, folder, depth + 1);
        }
        let mut alternatives: Rows = Vec::new();
        for (_, parts) in list {
            let mut product: Rows = vec![BTreeSet::new()];
            let mut never = false;
            for (_, term) in parts {
                match self.rows(term, folder, depth + 1)? {
                    Outcome::Always => {}
                    Outcome::Never => {
                        never = true;
                        break;
                    }
                    Outcome::Rows(rows) => product = times(&product, &rows)?,
                }
            }
            if never {
                continue;
            }
            if product.iter().any(BTreeSet::is_empty) {
                return Ok(Outcome::Always);
            }
            alternatives.extend(product);
        }
        if alternatives.is_empty() {
            return Ok(Outcome::Never);
        }
        Ok(Outcome::Rows(shortest(alternatives)))
    }
}

enum Outcome {
    Always,
    Never,
    Rows(Rows),
}

impl Outcome {
    fn settled(holds: bool) -> Self {
        if holds {
            Self::Always
        } else {
            Self::Never
        }
    }
}

/// Both of two sets of rows at once.
fn times(left: &Rows, right: &Rows) -> Result<Rows, Dead> {
    if left.len() * right.len() > MOST_ROWS {
        return Err(Dead::NotRead("too many rows".into()));
    }
    Ok(left
        .iter()
        .flat_map(|one| {
            right
                .iter()
                .map(move |other| one.union(other).cloned().collect())
        })
        .collect())
}

/// None of the rows: of each, one part fails.
fn turned_round(outcome: Outcome) -> Result<Outcome, Dead> {
    let rows = match outcome {
        Outcome::Always => return Ok(Outcome::Never),
        Outcome::Never => return Ok(Outcome::Always),
        Outcome::Rows(rows) => rows,
    };
    let mut product: Rows = vec![BTreeSet::new()];
    for row in &rows {
        let failing: Rows = row
            .iter()
            .map(|atom| BTreeSet::from([turned(atom)]))
            .collect();
        product = times(&product, &failing)?;
    }
    Ok(Outcome::Rows(shortest(product)))
}

fn turned(atom: &Atom) -> Atom {
    let turn = |text: &str| match text.strip_prefix('!') {
        Some(rest) => rest.to_string(),
        None => format!("!{text}"),
    };
    match atom {
        Atom::Complaint(id) => Atom::Complaint(turn(id)),
        Atom::Code(code) => Atom::Code(turn(code)),
        Atom::Condition(text) => Atom::Condition(super::condition::turned(text)),
    }
}

/// The rows without those another row makes needless: where `a` is enough,
/// `a` and `b` adds nothing.
pub(super) fn shortest(rows: Rows) -> Rows {
    let rows: BTreeSet<BTreeSet<Atom>> = rows.into_iter().collect();
    rows.iter()
        .filter(|row| {
            !rows
                .iter()
                .any(|other| other.len() < row.len() && other.is_subset(row))
        })
        .cloned()
        .collect()
}

fn rule(node: Node<'_, '_>) -> Option<Rule> {
    let candidate = node
        .descendants()
        .find(|node| node.tag_name().name().ends_with("-CANDIDATE"))?;
    let reference = candidate
        .descendants()
        .find(|node| node.has_tag_name("procref"));
    let stated = |name: &str| {
        reference
            .map(|node| attribute(node, name))
            .filter(|value| !value.is_empty())
    };
    Some(Rule {
        candidate: candidate
            .tag_name()
            .name()
            .trim_end_matches("-CANDIDATE")
            .to_string(),
        number: stated("proc-uid-ref")
            .or_else(|| stated("uid-ref"))
            .unwrap_or_else(|| attribute(candidate, "id"))
            .to_string(),
        title: stated("title").unwrap_or_default().to_string(),
        weight: attribute(node, "weight").parse().unwrap_or_default(),
        terms: elements(node)
            .filter(|node| node.tag_name().name().ends_with("SYMPTOM-MAP-TERM"))
            .flat_map(|term| {
                let not = attribute(term, "not") == "true";
                let symptom = child_element(term, "Properties")
                    .and_then(|properties| child_element(properties, "symptom"));
                let Some(symptom) = symptom else {
                    return vec![Term {
                        asks: Asks::Unknown("a term with nothing in it".into()),
                        not,
                    }];
                };
                match symptom.attribute((XLINK, "href")) {
                    Some(href) => vec![Term {
                        asks: reference_to(href),
                        not,
                    }],
                    None => elements(symptom)
                        .flat_map(|asked| terms_of(asked, not))
                        .map(|(_, term)| term)
                        .collect(),
                }
            })
            .collect(),
    })
}

/// What an element asks, by the name it stands under.
fn terms_of(node: Node<'_, '_>, not: bool) -> Vec<(String, Term)> {
    let name = name_of(node);
    let asks = match node.tag_name().name() {
        "NOT" => {
            return elements(node)
                .flat_map(|inner| terms_of(inner, !not))
                .collect()
        }
        "SHORTCUT" => reference_to(node.attribute((XLINK, "href")).unwrap_or_default()),
        "VDATA-DTC" => Asks::Any(vec![Atom::Code(code_of(node))]),
        "VDATA-DTC-STATUS-TYPE" => condition(&Test::is(
            &format!("{}{}", knowledge::CODE_STATE_QUALIFIER, code_of(node)),
            attribute(node, "type"),
        )),
        "VDATA-PART-NUMBER-CHECK" => {
            let part = format!(
                "{}{}",
                knowledge::PART_NUMBER_QUALIFIER,
                attribute(node, "moduleId")
            );
            Asks::Any(
                attribute(node, "partNumberList")
                    .split(',')
                    .map(|number| Atom::Condition(Test::is(&part, number).to_string()))
                    .collect(),
            )
        }
        "STRING-TEST-TACTIC" => condition(&Test::is(&qualifier(node), text(node, "string2"))),
        "STRING-RANGE-TACTIC" => {
            let comparator = ["Comparator", "comparator"]
                .into_iter()
                .map(|name| text(node, name))
                .find(|text| !text.is_empty())
                .unwrap_or_default();
            match Test::by(comparator, &qualifier(node), text(node, "target")) {
                Some(test) => condition(&test),
                // SDD's own comparison knows five words and takes no other
                // for true.
                None => Asks::Always(false),
            }
        }
        other => Asks::Unknown(other.to_string()),
    };
    vec![(name, Term { asks, not })]
}

fn condition(test: &Test) -> Asks {
    match settled(test) {
        Some(holds) => Asks::Always(holds),
        None if test.value.is_empty() || test.qualifier.is_empty() => {
            Asks::Unknown("a condition that names nothing".into())
        }
        None => Asks::Any(vec![Atom::Condition(test.to_string())]),
    }
}

/// The lines of the list of complaints, each with the number it goes by:
/// SDD's own, and with the number of the line above it where an earlier line
/// has the same.
pub(super) fn complaint_numbers<'a, 'input>(
    root: Node<'a, 'input>,
) -> Vec<(Node<'a, 'input>, String)> {
    let mut seen = BTreeSet::new();
    root.descendants()
        .filter(|node| node.has_tag_name("TAXONOMY-ITEM"))
        .map(|node| {
            let own = name_of(node);
            let above = node.parent().map(name_of).unwrap_or_default();
            let number = match seen.insert(own.clone()) {
                true => own,
                false => format!("{above}/{own}"),
            };
            (node, number)
        })
        .collect()
}

/// The conditions a complaint is offered under, as a record writes them.
pub(super) fn enabled_by(complaint: Node<'_, '_>) -> Option<String> {
    let enable = child_element(child_element(complaint, "Properties")?, "enable")?;
    let conditions: Vec<String> = elements(enable)
        .flat_map(|part| terms_of(part, false))
        .filter_map(|(_, term)| match term.asks {
            Asks::Any(atoms) => atoms.into_iter().next().map(|atom| (atom, term.not)),
            _ => None,
        })
        .filter_map(|(atom, not)| match if not { turned(&atom) } else { atom } {
            Atom::Condition(text) => Some(text),
            _ => None,
        })
        .collect();
    (!conditions.is_empty()).then(|| conditions.join("&"))
}

/// `…/SymptomList.xml#SymptomList/4/16/72/1394/300` names a complaint,
/// `…/Expressions/L319_MY05_00/EXPRESSION.xml#Name` a shared list and
/// `#Name/Row1/Part` one part of a list in the same file.
fn reference_to(href: &str) -> Asks {
    let (file, path) = href.split_once('#').unwrap_or((href, ""));
    let path: Vec<String> = path.split('/').map(plain).collect();
    if path.first().is_some_and(|name| name == "SymptomList") {
        return match &path[1..] {
            [] => Asks::Unknown(format!("no such complaint: {href}")),
            [id] => Asks::Any(vec![Atom::Complaint(id.clone())]),
            [.., above, id] => Asks::Any(vec![Atom::Complaint(format!("{above}/{id}"))]),
        };
    }
    let parts: Vec<&str> = file.split('/').filter(|part| *part != "..").collect();
    let folder = match &parts[..] {
        [.., folder, _file] => Some(plain(folder)),
        _ => None,
    };
    Asks::Named { folder, path }
}

/// `PCM P0235-94`; a code of any failure type where the rule states none.
fn code_of(node: Node<'_, '_>) -> String {
    let kind = [attribute(node, "faultType"), attribute(node, "failureCode")]
        .into_iter()
        .find_map(|text| text.parse::<u8>().ok());
    let (module, code) = (attribute(node, "moduleId"), attribute(node, "id"));
    match kind {
        Some(kind) => format!("{module} {code}-{kind:02X}"),
        None => format!("{module} {code}"),
    }
}

fn qualifier(node: Node<'_, '_>) -> String {
    node.descendants()
        .find(|node| node.has_tag_name("VDATA-QUALIFIER"))
        .map(|node| attribute(node, "id").to_string())
        .unwrap_or_default()
}

/// The text of a property of a test.
fn text<'a>(node: Node<'a, 'a>, name: &str) -> &'a str {
    child_element(node, "Properties")
        .and_then(|properties| crate::child_text(properties, name))
        .unwrap_or_default()
}

/// A list, a row and a part are named to the letter, blanks at the ends too.
fn name_of(node: Node<'_, '_>) -> String {
    node.attribute("id").unwrap_or_default().to_string()
}

fn attribute<'a>(node: Node<'a, '_>, name: &str) -> &'a str {
    node.attribute(name).unwrap_or_default().trim()
}

fn elements<'a, 'input>(node: Node<'a, 'input>) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children().filter(Node::is_element)
}

fn parse(input: &str) -> Result<Document<'_>, KnowledgeError> {
    Document::parse(input.trim_start_matches('\u{feff}'))
        .map_err(|error| KnowledgeError::Parse(error.to_string()))
}

/// The files of one folder are called in two ways that differ in case.
fn map_key(path: &str) -> String {
    path.replace('\\', "/")
        .trim_matches('/')
        .to_ascii_lowercase()
}

/// `%20` and its like as the characters they stand for.
pub(super) fn plain(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let read = (bytes[at] == b'%')
            .then(|| text.get(at + 1..at + 3))
            .flatten()
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        match read {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
