//! What an item of SDD's configuration menu does around the procedure it
//! runs (`ADR-0036`, the third amendment of 2026-12-19).
//!
//! An item is a list of jobs, and the job that runs a module's routine is
//! seldom all of it. Before it SDD shows the screen that says when the reset
//! is needed, has the ignition switched on or the gear put in Park, and
//! waits for the module to start; after it the ignition goes off and the
//! module's codes are cleared. That list is read here, for an item that runs
//! one procedure and does nothing else to the car.
//!
//! An item that does more - calibrates the seat it has just reset, writes a
//! value, starts a program of SDD's own - is a larger procedure, and the
//! reset is one step of it. It is not an item of that reset's own, and the
//! library says so: a seat that was reset and not calibrated after it is
//! left worse than it was found.

use roxmltree::Node;
use std::collections::BTreeSet;

/// The service of SDD's menus that talks to a module by its documents, the
/// function of it that runs a routine, and the one that sends a message.
const MODULE_SERVICE: &str = "GA_MDXServices";
const ROUTINE_FUNCTION: &str = "ControlRoutine";
const MESSAGE_FUNCTION: &str = "Message";
const CLEAR_MESSAGE: &str = "DTC_CLEAR";

/// A program of SDD's own that runs a module's procedures by that same
/// service: the service reset of the newer cars, which runs one of three. An
/// item that starts it offers those procedures as an item that names them
/// does.
const PROGRAMS: [(&str, [&str; 3]); 1] = [(
    "SA_ServiceIntervalReset",
    ["PCM_4024", "IPC_4024", "IPC_4024_3"],
)];

/// The steps an item asks for around its procedure, in SDD's order and in
/// one word each, and the screens it shows before it.
///
/// The words are SDD's states in small letters - `ignition_on`,
/// `ignition_off`, `gear_park`, `engine_run` - and four more: `wait_10s`
/// for its screen that waits for the module to start, `clear_codes` for the
/// clearing of one module's codes, `clear_all_codes` for that of them all,
/// and `read_codes` where the codes are only read. The checks of the car's
/// voltage and of the computer's own battery are not steps: they stand
/// before nearly every item alike.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Around {
    pub before: Vec<String>,
    pub after: Vec<String>,
    pub screens: Vec<String>,
}

impl Around {
    /// Two items of one procedure: the steps of the one that asks for more,
    /// and the screens of both.
    pub(crate) fn join(&mut self, other: Around) {
        if other.before.len() + other.after.len() > self.before.len() + self.after.len() {
            self.before = other.before;
            self.after = other.after;
        }
        for screen in other.screens {
            if !self.screens.contains(&screen) {
                self.screens.push(screen);
            }
        }
    }
}

/// What one job of an item does, as far as this reading tells the kinds
/// apart.
enum Work<'a> {
    /// Runs a module's procedure, or a program that runs one of several.
    Runs(Vec<&'a str>),
    /// Asks something of the car or of the person at it.
    Asks(String),
    /// Shows a screen.
    Shows(String),
    /// Looks at a battery, or works out which way to go on.
    Looks,
}

pub(crate) fn attribute<'a>(node: Node<'a, '_>, name: &str) -> &'a str {
    node.attribute(name).unwrap_or_default().trim()
}

fn jobs_of<'a, 'input>(item: Node<'a, 'input>) -> Vec<Node<'a, 'input>> {
    item.descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "job")
        .collect()
}

/// The procedure a job runs by the service of the documents.
fn routine_of<'a>(job: Node<'a, '_>) -> Option<&'a str> {
    (attribute(job, "type").starts_with(MODULE_SERVICE)
        && attribute(job, "funcName") == ROUTINE_FUNCTION)
        .then(|| attribute(job, "target"))
        .filter(|target| !target.is_empty())
}

/// The procedures a job runs: the one it names, or those of the program it
/// starts.
fn run_by<'a>(job: Node<'a, '_>) -> Vec<&'a str> {
    let kind = attribute(job, "type");
    PROGRAMS
        .iter()
        .find(|(program, _)| kind.starts_with(program))
        .map(|(_, procedures)| procedures.to_vec())
        .unwrap_or_else(|| routine_of(job).into_iter().collect())
}

/// The procedures an item runs.
pub(crate) fn routines_of<'a>(item: Node<'a, '_>) -> BTreeSet<&'a str> {
    jobs_of(item).into_iter().flat_map(run_by).collect()
}

/// What a job does; `None` where it is none of the kinds an item of one
/// procedure is made of, and so does something else to the car.
fn work_of<'a>(job: Node<'a, '_>) -> Option<Work<'a>> {
    let kind = attribute(job, "type");
    let target = attribute(job, "target");
    let runs = run_by(job);
    if !runs.is_empty() {
        return Some(Work::Runs(runs));
    }
    if kind.starts_with(MODULE_SERVICE) {
        let clears =
            attribute(job, "funcName") == MESSAGE_FUNCTION && target.ends_with(CLEAR_MESSAGE);
        return clears.then(|| Work::Asks("clear_codes".into()));
    }
    if kind.starts_with("GA_StateModelServices") {
        return target
            .strip_prefix("STATE_VALUE_")
            .filter(|state| !state.is_empty())
            .map(|state| Work::Asks(state.to_ascii_lowercase()));
    }
    if kind.starts_with("GA_GUIServices") || kind.starts_with("GA_DisplayUserMessage") {
        return Some(shown(target));
    }
    if kind.starts_with("SA_DTCClear") {
        // The same program clears the codes and reads them again, or, by
        // the functions that "determine" them, only reads.
        let step = if attribute(job, "funcName").starts_with("Determine") {
            "read_codes"
        } else if attribute(job, "module_type").is_empty() {
            "clear_all_codes"
        } else {
            "clear_codes"
        };
        return Some(Work::Asks(step.into()));
    }
    [
        "GA_BatteryVoltageCheck",
        "PC_BATTERY_CHECK",
        "EVALUATE_EXPRESSION",
    ]
    .iter()
    .any(|quiet| kind.starts_with(quiet))
    .then_some(Work::Looks)
}

/// A screen, or the step it stands for: some items ask for the ignition, for
/// Park and for a wait by a screen and not by a state.
fn shown<'a>(target: &str) -> Work<'a> {
    let name = target.strip_suffix(".xml").unwrap_or(target);
    match name {
        "MakeSureParkSelected" => Work::Asks("gear_park".into()),
        "StateIgnitionOn" => Work::Asks("ignition_on".into()),
        "StateIgnitionOff" => Work::Asks("ignition_off".into()),
        _ => match name.strip_prefix("TimedDelayModuleInitialisation") {
            Some(seconds) => Work::Asks(format!("wait_{seconds}")),
            None => Work::Shows(name.to_string()),
        },
    }
}

/// The jobs in the order they run when every question is answered yes and
/// every step goes well: a branch of a good result is taken, else the one of
/// no result, else the next job of the list.
fn way_through<'a, 'input>(jobs: &[Node<'a, 'input>]) -> Vec<Node<'a, 'input>> {
    let good = |result: &str| {
        ["YES", "PASS", "TRUE", "OK"]
            .iter()
            .any(|word| result.to_ascii_uppercase().starts_with(word))
    };
    let mut way = Vec::new();
    let mut met = BTreeSet::new();
    let mut at = 0;
    while at < jobs.len() && met.insert(at) {
        way.push(jobs[at]);
        let branches: Vec<(&str, &str)> = jobs[at]
            .descendants()
            .filter(|node| node.is_element() && node.tag_name().name() == "branch")
            .map(|branch| (attribute(branch, "result"), attribute(branch, "goto")))
            .collect();
        let taken = branches
            .iter()
            .find(|(result, _)| good(result))
            .or_else(|| branches.iter().find(|(result, _)| result.is_empty()));
        at = match taken {
            None => at + 1,
            Some((_, goto)) => match jobs.iter().position(|job| attribute(*job, "id") == *goto) {
                Some(next) => next,
                None => break,
            },
        };
    }
    way
}

/// The one procedure an item runs - or the several of the one program it
/// starts - with what it asks for around it; `None` where the item runs more
/// than that, does anything else to the car, or does not come to its
/// procedure when all goes well.
pub(crate) fn alone<'a>(item: Node<'a, '_>) -> Option<(Vec<&'a str>, Around)> {
    let jobs = jobs_of(item);
    let mut runs = BTreeSet::new();
    for job in &jobs {
        if let Work::Runs(procedures) = work_of(*job)? {
            runs.insert(procedures);
        }
    }
    if runs.len() != 1 {
        return None;
    }
    let procedures = runs.pop_first()?;
    let mut around = Around::default();
    let mut ran = false;
    for job in way_through(&jobs) {
        match work_of(job)? {
            Work::Runs(_) => ran = true,
            // A state asked for twice before the routine is one thing for
            // the person to do: SDD shows the screen and then checks it.
            Work::Asks(step) if !ran => {
                if !around.before.contains(&step) {
                    around.before.push(step);
                }
            }
            Work::Asks(step) => {
                if around.after.last() != Some(&step) {
                    around.after.push(step);
                }
            }
            Work::Shows(screen) if !ran => around.screens.push(screen),
            Work::Shows(_) | Work::Looks => {}
        }
    }
    ran.then_some((procedures, around))
}
