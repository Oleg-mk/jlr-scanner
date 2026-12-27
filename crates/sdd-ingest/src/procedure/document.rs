//! What an item of SDD's menu is made of, read out of its documents: the
//! jobs of the item, the screens they show and the entries of the run
//! profile they talk to a module by.

use crate::ccf::TextLookup;
use crate::menu_item::attribute;
use crate::xml::{child_element, child_text};
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};

/// A sentence of SDD's: its number in the text database, and the English
/// that stands beside the number in the document itself. Where the database
/// has no words for a number, one number can stand beside two sentences -
/// the brake is applied, the brake is released - so both are kept.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Line {
    pub id: String,
    pub own: String,
}

impl Line {
    fn of(node: Option<Node<'_, '_>>) -> Self {
        node.map(|node| Self {
            id: attribute(node, "id").to_string(),
            own: one_spaced(node.text().unwrap_or_default()),
        })
        .unwrap_or_default()
    }

    /// The sentence inside an element, `<text><tm id="…">…</tm></text>`.
    pub fn within(node: Node<'_, '_>) -> Self {
        Self::of(child_element(node, "tm"))
    }

    /// The sentence of an element's child of this name.
    fn child(node: Node<'_, '_>, name: &str) -> Self {
        child_element(node, name)
            .map(Self::within)
            .unwrap_or_default()
    }

    pub fn is_empty(&self) -> bool {
        self.id.is_empty() && self.own.is_empty()
    }

    /// The key the reviewed words file this sentence under: its number, and
    /// SDD's English beside it where the number has no words of its own.
    pub fn key(&self, texts: &TextLookup) -> String {
        let known = !self.id.is_empty() && !words(texts.english(&self.id)).is_empty();
        if known || self.own.is_empty() {
            self.id.clone()
        } else {
            format!("{}|{}", self.id, self.own)
        }
    }

    pub fn english(&self, texts: &TextLookup) -> String {
        let known = words(texts.english(&self.id));
        if known.is_empty() {
            self.own.clone()
        } else {
            known
        }
    }

    pub fn russian(&self, texts: &TextLookup) -> String {
        words(texts.russian(&self.id))
    }
}

fn words(text: Option<&str>) -> String {
    text.map(one_spaced).unwrap_or_default()
}

pub(crate) fn one_spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn named<'a, 'input>(
    node: Node<'a, 'input>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children()
        .filter(move |child| child.is_element() && child.tag_name().name() == name)
}

fn deep<'a, 'input>(
    node: Node<'a, 'input>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    node.descendants()
        .filter(move |found| found.is_element() && found.tag_name().name() == name)
}

fn first_text(node: Node<'_, '_>, name: &'static str) -> String {
    deep(node, name)
        .next()
        .and_then(|found| found.text())
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// One screen: what it says, what it asks, and what it can answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Screen {
    pub title: Line,
    pub lines: Vec<Line>,
    pub asked: Vec<Line>,
    /// The list a person picks from: the words and the value of each.
    pub picks: Vec<(Line, String)>,
    pub answers: Vec<String>,
    /// The name the answer is kept under.
    pub kept: Option<String>,
    /// How long it is shown, in seconds, where it only waits.
    pub delay: Option<u32>,
}

impl Screen {
    pub fn read(input: &str) -> Result<Self, roxmltree::Error> {
        let document = Document::parse(input)?;
        let root = document.root_element();
        let lines_of = |node: Node<'_, '_>| named(node, "text").map(Line::within).collect();
        let values_of = |node: Node<'_, '_>| -> Vec<String> {
            named(node, "return")
                .map(|answer| attribute(answer, "value").to_string())
                .collect()
        };
        let mut screen = Self {
            title: Line::child(root, "title"),
            kept: child_text(root, "location").map(str::to_string),
            ..Self::default()
        };
        let messages: Vec<Node<'_, '_>> = if root.tag_name().name() == "message" {
            vec![root]
        } else {
            named(root, "message").collect()
        };
        for message in messages {
            let lines: Vec<Line> = lines_of(message);
            screen.lines.extend(lines);
        }
        for question in named(root, "question") {
            let lines: Vec<Line> = lines_of(question);
            screen.asked.extend(lines);
            screen.answers.extend(values_of(question));
        }
        for list in named(root, "menu_select_single") {
            // The texts before the first that has a value are the question.
            let mut lines: Vec<Line> = lines_of(list);
            let values = values_of(list);
            let picks = lines.split_off(lines.len().saturating_sub(values.len()));
            screen.asked.extend(lines);
            screen.picks.extend(picks.into_iter().zip(values));
        }
        for delay in named(root, "timed_delay") {
            let lines: Vec<Line> = lines_of(delay);
            screen.lines.extend(lines);
            screen.delay = screen.delay.or_else(|| {
                child_text(delay, "duration")
                    .and_then(|text| text.parse::<u32>().ok())
                    .map(|milliseconds| milliseconds / 1000)
            });
        }
        Ok(screen)
    }

    /// Whatever it says, in order: the messages, then the question.
    pub fn said(&self) -> impl Iterator<Item = &Line> {
        self.lines.iter().chain(&self.asked)
    }
}

/// What an entry of the run profile does with a module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum RunKind {
    Routine,
    Output,
    Write,
    Read,
    Watch,
    Restart,
    Message,
    ClearCodes,
    /// The session with the module is kept, or the bus is quietened: nothing
    /// a person at the car would notice.
    Quiet,
}

impl RunKind {
    /// The name the reviewed words file a step of this kind under.
    pub fn word(self) -> &'static str {
        match self {
            Self::Routine => "routine",
            Self::Output => "output",
            Self::Write => "write",
            Self::Read => "read",
            Self::Watch => "watch",
            Self::Restart => "restart",
            Self::Message => "message",
            Self::ClearCodes => "clear",
            Self::Quiet => "session",
        }
    }

    /// Whether the step does something to the car, and does not only read.
    pub fn is_work(self) -> bool {
        !matches!(self, Self::Read | Self::ClearCodes | Self::Quiet)
    }

    fn of_service(service: &str) -> Self {
        match service {
            "2F" => Self::Output,
            "31" => Self::Routine,
            "14" | "04" => Self::ClearCodes,
            "11" => Self::Restart,
            "19" | "22" => Self::Read,
            "2E" => Self::Write,
            "10" | "3E" | "28" | "85" => Self::Quiet,
            _ => Self::Message,
        }
    }
}

/// One entry of the run profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub kind: RunKind,
    /// The module is unlocked first. How is left in the document.
    pub protected: bool,
    pub module: String,
    pub title: Line,
    pub description: Line,
    pub seconds: Option<u32>,
    pub routine: Option<String>,
    /// The names its answer is kept under.
    pub keeps: BTreeSet<String>,
}

pub(crate) type Runs = BTreeMap<String, Run>;

/// The entries of one run profile. SDD takes the first of a name.
pub(crate) fn runs_of(profile: &Document<'_>) -> Runs {
    let mut runs = Runs::new();
    for entry in profile.root_element().children().filter(Node::is_element) {
        let id = attribute(entry, "id");
        if id.is_empty() || runs.contains_key(id) {
            continue;
        }
        runs.insert(id.to_string(), run_of(entry));
    }
    runs
}

fn run_of(entry: Node<'_, '_>) -> Run {
    let kind = match entry.tag_name().name() {
        "run_routine" => RunKind::Routine,
        "polled_identifier" => RunKind::Watch,
        "rw_identifier" => {
            let writes = deep(entry, "operation").any(|node| attribute(node, "type") == "write");
            if writes {
                RunKind::Write
            } else {
                RunKind::Read
            }
        }
        _ => RunKind::of_service(&first_byte(entry).unwrap_or_default()),
    };
    let located = |kind: &'static str| {
        deep(entry, "location").filter(move |node| attribute(*node, "type") == kind)
    };
    let milliseconds = first_text(entry, "time").parse::<u32>().ok();
    Run {
        kind,
        protected: deep(entry, "session")
            .any(|node| node.text().unwrap_or_default().contains("UNLOCKED"))
            || deep(entry, "sec_level").next().is_some(),
        module: first_text(entry, "module"),
        title: Line::child(entry, "title"),
        description: Line::child(entry, "description"),
        seconds: milliseconds
            .filter(|time| kind == RunKind::Routine && *time >= 1000)
            .map(|time| time.div_ceil(1000)),
        routine: (kind == RunKind::Routine)
            .then(|| number_in(&first_text(entry, "routine")))
            .flatten(),
        keeps: located("stored")
            .filter_map(|node| node.text())
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
            .collect(),
    }
}

/// The first byte a message sends, `2F`; `None` where none is written out.
fn first_byte(entry: Node<'_, '_>) -> Option<String> {
    deep(entry, "location")
        .filter(|node| attribute(*node, "type") == "literal")
        .find_map(|node| {
            let text: String = node
                .text()
                .unwrap_or_default()
                .split_whitespace()
                .collect::<String>()
                .to_ascii_uppercase();
            let digits = text.split_once("0X")?.1.get(..2)?;
            digits
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
                .then(|| digits.to_string())
        })
}

/// `0x0406` out of `routine_0406`.
fn number_in(text: &str) -> Option<String> {
    let digits = text.rsplit('_').next()?.trim();
    (digits.len() == 4 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| format!("0x{}", digits.to_ascii_uppercase()))
}

/// A job's exit: where it leads, and the answer or the kept value that
/// leads there. With neither it is taken by whoever comes to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Exit {
    pub when: ExitWhen,
    pub to: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ExitWhen {
    Answered(String),
    Kept {
        name: String,
        operator: String,
        value: String,
    },
    Otherwise,
}

/// A value worked out from others and kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Sum {
    pub name: String,
    pub value: String,
    pub operator: String,
}

/// What one job does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Work {
    Screen(String),
    /// `IGNITION_ON`.
    State(String),
    Voltage(String),
    /// The codes of a module are cleared, or, with no name, of them all.
    ClearCodes(String),
    ReadCodes(String),
    /// An entry of the run profile.
    Run(String),
    Think(Option<Sum>),
    Quiet,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Job {
    pub work: Work,
    pub exits: Vec<Exit>,
}

/// The jobs of an item; `None` where one of them starts a program of SDD's
/// own, loads software, writes the car's configuration or names an entry the
/// profile has not got. What such an item does is not in the documents, and
/// a procedure is shown whole or not at all.
pub(crate) fn jobs_of(item: Node<'_, '_>, runs: &Runs) -> Option<Vec<Job>> {
    let nodes: Vec<Node<'_, '_>> = deep(item, "job").collect();
    let mut at: BTreeMap<&str, usize> = BTreeMap::new();
    for (index, node) in nodes.iter().enumerate() {
        at.entry(attribute(*node, "id")).or_insert(index);
    }
    let end = nodes.len();
    nodes
        .iter()
        .map(|node| {
            let exits = deep(*node, "branch")
                .map(|branch| {
                    let answer = attribute(branch, "result");
                    let name = attribute(branch, "stored_name");
                    Exit {
                        when: if !answer.is_empty() {
                            ExitWhen::Answered(answer.to_string())
                        } else if !name.is_empty() {
                            ExitWhen::Kept {
                                name: name.to_string(),
                                operator: attribute(branch, "operator").to_string(),
                                value: attribute(branch, "value").to_string(),
                            }
                        } else {
                            ExitWhen::Otherwise
                        },
                        to: at.get(attribute(branch, "goto")).copied().unwrap_or(end),
                    }
                })
                .collect();
            Some(Job {
                work: work_of(*node, runs)?,
                exits,
            })
        })
        .collect()
}

fn work_of(job: Node<'_, '_>, runs: &Runs) -> Option<Work> {
    let kind = attribute(job, "type");
    let function = attribute(job, "funcName");
    let target = attribute(job, "target");
    let is = |names: &[&str]| names.iter().any(|name| kind.starts_with(name));
    let work = if is(&["GA_MDXServices"]) {
        let run = runs.get(target)?;
        match run.kind {
            RunKind::Quiet => Work::Quiet,
            RunKind::ClearCodes => Work::ClearCodes(short_name(&run.module)),
            _ => Work::Run(target.to_string()),
        }
    } else if is(&["GA_GUIServices"]) {
        Work::Screen(target.to_string())
    } else if is(&["GA_DisplayUserMessage"]) {
        Work::Screen(if target.ends_with(".xml") {
            target.to_string()
        } else {
            format!("{target}.xml")
        })
    } else if is(&["GA_StateModelServices"]) {
        Work::State(state_of(target))
    } else if is(&["GA_BatteryVoltageCheck"]) {
        Work::Voltage(target.to_string())
    } else if is(&["EVALUATE_EXPRESSION"]) {
        Work::Think(child_element(job, "expression").map(|sum| Sum {
            name: attribute(sum, "stored_name").to_string(),
            value: attribute(sum, "value").to_string(),
            operator: attribute(sum, "operator").to_string(),
        }))
    } else if is(&["SA_DTCClearRead"]) {
        let block = short_name(attribute(job, "module_type"));
        if function.starts_with("Determine") {
            Work::ReadCodes(block)
        } else {
            Work::ClearCodes(block)
        }
    } else if is(&[
        "PC_BATTERY_CHECK",
        "SET_TESTER_PRESENTS",
        "AUTO_IGN_PREFERRED",
        "FORCE_IGN_OFF_AT_JOB_END",
        "INSTRUCTION_SEQ_RESULT_TRACE",
    ]) {
        Work::Quiet
    } else {
        return None;
    };
    Some(work)
}

/// A module's short name, `PCM`; nothing where the document writes a bus or
/// every module there.
fn short_name(module: &str) -> String {
    let short = module != "NA"
        && (2..=6).contains(&module.len())
        && module.bytes().all(|byte| byte.is_ascii_uppercase());
    if short { module } else { "" }.to_string()
}

/// `IGNITION_ON` out of `STATE_VALUE_IGNITION_ON`.
fn state_of(target: &str) -> String {
    target
        .strip_prefix("STATE_VALUE_")
        .unwrap_or(target)
        .to_string()
}
