//! The way a person goes through an item's jobs.
//!
//! An item is a list of jobs with branches between them: by the answer a
//! screen gave, by how a routine went, by a value kept earlier. The way told
//! is the one where all goes well. Where a person chooses, every way is
//! told. Where the car's answer chooses, the way that does the most work is
//! told, because the others leave some of it out; and what SDD says where
//! something fails is gathered beside the way.

use super::document::{ExitWhen, Job, Runs, Screen, Work};
use crate::ccf::TextLookup;
use std::collections::{BTreeMap, BTreeSet};

/// An item larger than this is not one a person could read.
const MOST_JOBS_WALKED: usize = 4000;
/// How often a way may come round to one job before it is ended there.
const ROUNDS: usize = 3;

/// One step of the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    State(String),
    Voltage(String),
    ClearCodes(String),
    ReadCodes(String),
    Screen(String),
    /// An entry of the run profile, by its name.
    Run(String),
    /// One of these screens is shown, by what the module answered.
    OneOf(Vec<String>),
    /// The answers the screen before it can be given.
    Choice(Choice),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    /// A question of its own, whose every answer is a way on.
    pub question: bool,
    pub ways: Vec<Way>,
}

/// One answer: its value, which line of the list it is where there is a list
/// - two tyres can have one speed limit - and the steps it leads through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Way {
    pub answer: String,
    pub pick: Option<usize>,
    pub steps: Vec<Step>,
}

/// What the documents of a programme-year hold for its items, with the marks
/// the reviewed words put on the screens.
#[derive(Clone, Copy)]
pub(crate) struct Shelf<'a> {
    pub runs: &'a Runs,
    pub screens: &'a BTreeMap<String, Screen>,
    pub texts: &'a TextLookup,
    /// Screens that say it did not go well.
    pub failing: &'a BTreeSet<String>,
    /// Screens that put a question of their own.
    pub asking: &'a BTreeSet<String>,
}

impl Shelf<'_> {
    fn is_work(&self, step: &Step) -> bool {
        matches!(step, Step::Run(run) if self.runs[run].kind.is_work())
    }

    /// What a person is told of a step. Two steps of one saying are one to
    /// them.
    fn said(&self, step: &Step) -> String {
        match step {
            Step::Run(run) => {
                let run = &self.runs[run];
                format!(
                    "{}|{}|{}",
                    run.kind.word(),
                    run.title.key(self.texts),
                    run.description.key(self.texts)
                )
            }
            Step::Choice(choice) => {
                let ways: Vec<String> = choice
                    .ways
                    .iter()
                    .map(|way| {
                        let steps: Vec<String> =
                            way.steps.iter().map(|step| self.said(step)).collect();
                        format!("{}{:?}:{}", way.answer, way.pick, steps.join(">"))
                    })
                    .collect();
                format!("choice {}", ways.join("/"))
            }
            other => format!("{other:?}"),
        }
    }
}

/// Every step, those of every answer among them.
pub(crate) fn every(steps: &[Step]) -> Vec<&Step> {
    let mut found = Vec::new();
    for step in steps {
        found.push(step);
        if let Step::Choice(choice) = step {
            for way in &choice.ways {
                found.extend(every(&way.steps));
            }
        }
    }
    found
}

/// What led to a way on.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Label {
    Answered(String),
    Kept {
        name: String,
        operator: String,
        value: String,
    },
    Otherwise,
}

type Held = BTreeMap<String, String>;
/// A job and the kept values the item branches by.
type Place = (usize, Held);
/// The ways on from a job: each target with every label that leads there.
type Targets = Vec<(usize, Vec<Label>)>;

pub(crate) struct Walk<'a> {
    shelf: Shelf<'a>,
    jobs: &'a [Job],
    /// The kept values some branch looks at.
    asked: BTreeSet<&'a str>,
    known: BTreeMap<Place, Vec<Step>>,
    /// Where the walk stands: each place, and whether it was come to again.
    open: Vec<(Place, bool)>,
    /// A way was ended for having come round, so what was found is true of
    /// this walk alone.
    ended: bool,
    walked: usize,
    failed: Vec<String>,
}

/// The way through an item: its steps, and the screens it shows where
/// something fails.
#[derive(Debug)]
pub(crate) struct Told {
    pub steps: Vec<Step>,
    pub failed: Vec<String>,
}

/// Why an item is not told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotTold {
    TooLarge,
    /// It does something to the car that no told step speaks of.
    WorkUntold,
}

/// The way through an item. An item is told whole or not at all: where work
/// of it is on a way nobody would read of, the item is left out.
pub(crate) fn told(shelf: Shelf<'_>, jobs: &[Job]) -> Result<Told, NotTold> {
    let mut walk = Walk {
        shelf,
        jobs,
        asked: jobs
            .iter()
            .flat_map(|job| &job.exits)
            .filter_map(|exit| match &exit.when {
                ExitWhen::Kept { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect(),
        known: BTreeMap::new(),
        open: Vec::new(),
        ended: false,
        walked: 0,
        failed: Vec::new(),
    };
    let steps = tidy(walk.from(0, &Held::new())?, None);
    if walk.leaves_work_untold(&steps) {
        return Err(NotTold::WorkUntold);
    }
    Ok(Told {
        steps,
        failed: walk.failed,
    })
}

impl Walk<'_> {
    fn end(&self) -> usize {
        self.jobs.len()
    }

    fn screen(&self, at: usize) -> Option<&str> {
        match &self.jobs[at].work {
            Work::Screen(name) => Some(name),
            _ => None,
        }
    }

    fn does_work(&self, at: usize) -> bool {
        matches!(&self.jobs[at].work, Work::Run(run) if self.shelf.runs[run].kind.is_work())
    }

    /// Whether the job shows a list to pick from.
    fn lists(&self, at: usize) -> bool {
        self.screen(at)
            .and_then(|name| self.shelf.screens.get(name))
            .is_some_and(|screen| !screen.picks.is_empty())
    }

    /// The ways on still possible here: by the answer where one was given,
    /// by a kept value where it is known.
    fn exits(&self, at: usize, held: &Held, answer: Option<&str>) -> Vec<(Label, usize)> {
        let mut found = Vec::new();
        for exit in &self.jobs[at].exits {
            match &exit.when {
                ExitWhen::Answered(result) => match answer {
                    None => found.push((Label::Answered(result.clone()), exit.to)),
                    Some(answer) if answer == result => {
                        return vec![(Label::Answered(result.clone()), exit.to)]
                    }
                    Some(_) => {}
                },
                ExitWhen::Kept {
                    name,
                    operator,
                    value,
                } => {
                    let holds = held.get(name).map(|kept| holds(operator, kept, value));
                    if holds == Some(Some(false)) {
                        continue;
                    }
                    let label = Label::Kept {
                        name: name.clone(),
                        operator: operator.clone(),
                        value: value.clone(),
                    };
                    found.push((label, exit.to));
                    if holds == Some(Some(true)) {
                        return found;
                    }
                }
                ExitWhen::Otherwise => {
                    found.push((Label::Otherwise, exit.to));
                    return found;
                }
            }
        }
        found.push((Label::Otherwise, at + 1));
        found
    }

    /// Where a job leads when none of its conditions is met.
    fn last(&self, at: usize) -> usize {
        match self.jobs[at].exits.last() {
            Some(exit) if exit.when == ExitWhen::Otherwise => exit.to,
            _ => at + 1,
        }
    }

    /// The jobs met one after another where no condition is met.
    fn straight(&self, from: usize) -> Vec<usize> {
        let mut met = Vec::new();
        let mut at = from;
        while at < self.end() && !met.contains(&at) {
            met.push(at);
            at = self.last(at);
        }
        met
    }

    /// Whether this way says next that it did not go well.
    fn fails(&self, from: usize) -> bool {
        for at in self.straight(from) {
            if self.does_work(at) {
                return false;
            }
            let Some(name) = self.screen(at) else {
                continue;
            };
            if self.shelf.failing.contains(name) {
                return true;
            }
            let speaks =
                self.shelf.screens.get(name).is_some_and(|screen| {
                    screen.said().next().is_some() || !screen.picks.is_empty()
                });
            if speaks {
                return false;
            }
        }
        false
    }

    /// Whether nothing is left on this way but the ignition and the codes.
    fn ends(&self, from: usize) -> bool {
        let met = self.straight(from);
        met.iter().all(|at| {
            matches!(
                self.jobs[*at].work,
                Work::Quiet | Work::Think(_) | Work::State(_) | Work::ClearCodes(_)
            )
        }) && met.last().map_or(true, |at| self.last(*at) >= self.end())
    }

    /// The first work on every way from here.
    fn nearest(&self, from: usize) -> BTreeSet<usize> {
        let mut seen = BTreeSet::new();
        let mut work = BTreeSet::new();
        let mut ahead = vec![from];
        while let Some(at) = ahead.pop() {
            if at >= self.end() || !seen.insert(at) {
                continue;
            }
            if self.does_work(at) {
                work.insert(at);
                continue;
            }
            ahead.extend(self.jobs[at].exits.iter().map(|exit| exit.to));
            ahead.push(self.last(at));
        }
        work
    }

    /// Notes what is said on a way that did not go well.
    fn note_failing(&mut self, from: usize) {
        let mut met = BTreeSet::new();
        let mut at = from;
        while at < self.end() && met.insert(at) {
            if self.does_work(at) {
                return;
            }
            if let Some(name) = self.screen(at) {
                if self.shelf.failing.contains(name) && !self.failed.iter().any(|met| met == name) {
                    let name = name.to_string();
                    self.failed.push(name);
                }
            }
            let refused = self.jobs[at].exits.iter().find(|exit| {
                matches!(&exit.when, ExitWhen::Answered(answer)
                    if begins(answer, &["NO", "FAIL", "ABORT", "EXIT"]))
            });
            at = match refused {
                Some(exit) => exit.to,
                None => self.last(at),
            };
        }
    }

    fn from(&mut self, at: usize, held: &Held) -> Result<Vec<Step>, NotTold> {
        if at >= self.end() {
            return Ok(Vec::new());
        }
        let place: Place = (
            at,
            held.iter()
                .filter(|(name, _)| self.asked.contains(name.as_str()))
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect(),
        );
        if let Some(known) = self.known.get(&place) {
            return Ok(known.clone());
        }
        if let Some((_, again)) = self.open.iter_mut().find(|(open, _)| *open == place) {
            *again = true;
            return Ok(Vec::new());
        }
        let rounds = self.open.iter().filter(|((job, _), _)| *job == at).count();
        if rounds > ROUNDS || (rounds > 0 && self.lists(at)) {
            self.ended = true;
            return Ok(Vec::new());
        }
        self.walked += 1;
        if self.walked > MOST_JOBS_WALKED {
            return Err(NotTold::TooLarge);
        }
        self.open.push((place.clone(), false));
        let ended = std::mem::replace(&mut self.ended, false);
        let steps = self.step(at, held.clone())?;
        self.open.pop();
        if !self.ended && !self.open.iter().any(|(_, again)| *again) {
            self.known.insert(place, steps.clone());
        }
        self.ended |= ended;
        Ok(steps)
    }

    fn step(&mut self, at: usize, mut held: Held) -> Result<Vec<Step>, NotTold> {
        let job = &self.jobs[at];
        let mut steps = Vec::new();
        match &job.work {
            Work::Quiet => {}
            Work::Think(sum) => {
                if let Some(sum) = sum {
                    let value = worked_out(&sum.value, &held).or_else(|| {
                        (sum.operator == "ASSIGN").then(|| sum.value.trim().to_string())
                    });
                    match value {
                        Some(value) => held.insert(sum.name.clone(), value),
                        None => held.remove(&sum.name),
                    };
                }
            }
            Work::State(state) => steps.push(Step::State(state.clone())),
            Work::Voltage(volts) => steps.push(Step::Voltage(volts.clone())),
            Work::ClearCodes(block) => steps.push(Step::ClearCodes(block.clone())),
            Work::ReadCodes(block) => steps.push(Step::ReadCodes(block.clone())),
            Work::Run(run) => {
                steps.push(Step::Run(run.clone()));
                // What a module answers is not what was kept before it was
                // asked.
                let keeps = &self.shelf.runs[run].keeps;
                held.retain(|name, _| {
                    !keeps.contains(name) && !name.starts_with("MDX_") && !name.starts_with(run)
                });
            }
            Work::Screen(name) => {
                steps.push(Step::Screen(name.clone()));
                if let Some(answered) = self.answered(at, name, &mut held)? {
                    steps.extend(answered);
                    return Ok(steps);
                }
            }
        }
        steps.extend(self.on_from(at, &held)?);
        Ok(steps)
    }

    /// The ways on from a screen that asks for an answer; `None` where it
    /// asks for none.
    fn answered(
        &mut self,
        at: usize,
        name: &str,
        held: &mut Held,
    ) -> Result<Option<Vec<Step>>, NotTold> {
        let Some(screen) = self.shelf.screens.get(name) else {
            return Ok(None);
        };
        let kept = screen.kept.as_deref();
        if let Some(kept) = kept {
            held.remove(kept);
        }
        if screen.picks.is_empty() && screen.answers.is_empty() {
            return Ok(None);
        }
        struct Answered<'a> {
            answer: &'a str,
            pick: Option<usize>,
            to: usize,
            held: Held,
        }
        let answers: Vec<(Option<usize>, &String)> = if screen.picks.is_empty() {
            screen.answers.iter().map(|answer| (None, answer)).collect()
        } else {
            let values = screen.picks.iter().map(|(_, value)| value);
            values
                .enumerate()
                .map(|(n, value)| (Some(n), value))
                .collect()
        };
        let ways: Vec<Answered<'_>> = answers
            .into_iter()
            .map(|(pick, answer)| {
                let mut held = held.clone();
                if let Some(kept) = kept {
                    held.insert(kept.to_string(), answer.clone());
                }
                Answered {
                    answer,
                    pick,
                    to: self.exits(at, &held, Some(answer))[0].1,
                    held,
                }
            })
            .collect();
        // An answer that leaves the procedure is not a way through it.
        let refuses = |way: &Answered<'_>| {
            !screen.answers.is_empty()
                && begins(way.answer, &["NO"])
                && (self.ends(way.to) || self.fails(way.to))
        };
        let mut live: Vec<bool> = ways
            .iter()
            .map(|way| !leaves(way.answer) && !refuses(way))
            .collect();
        let many = live.iter().filter(|live| **live).count() > 1;
        for (way, live) in ways.iter().zip(&mut live) {
            let called_exit = way.pick.is_some_and(|n| {
                let words = screen.picks[n].0.english(self.shelf.texts);
                begins(&words, &["EXIT", "ABORT", "CANCEL"])
            });
            *live &= !(many && called_exit && self.ends(way.to));
        }
        let mut failing: Vec<usize> = Vec::new();
        let mut set_aside = |live: &mut Vec<bool>, bad: &dyn Fn(&Answered<'_>, bool) -> bool| {
            for (way, live) in ways.iter().zip(live) {
                if bad(way, *live) {
                    failing.push(way.to);
                    *live = false;
                }
            }
        };
        let fails = |way: &Answered<'_>| self.fails(way.to);
        set_aside(&mut live, &|way, live| {
            !live && !leaves(way.answer) && fails(way)
        });
        let going: Vec<&Answered<'_>> = ways
            .iter()
            .zip(&live)
            .filter_map(|(way, live)| live.then_some(way))
            .collect();
        if going.iter().any(|way| !fails(way)) {
            set_aside(&mut live, &|way, live| live && fails(way));
        }
        if let (false, Some(first)) = (live.contains(&true), live.first_mut()) {
            *first = true;
        }
        for to in failing {
            self.note_failing(to);
        }
        let mut told = Vec::new();
        for (way, live) in ways.iter().zip(live) {
            if live {
                told.push(Way {
                    answer: way.answer.to_string(),
                    pick: way.pick,
                    steps: self.from(way.to, &way.held)?,
                });
            }
        }
        let question = self.shelf.asking.contains(name);
        Ok(Some(chosen_by_a_person(told, question)))
    }

    /// The way on from a job nobody answers at.
    fn on_from(&mut self, at: usize, held: &Held) -> Result<Vec<Step>, NotTold> {
        let exits = self.exits(at, held, None);
        let last = exits.last().map(|(_, to)| *to).unwrap_or(self.end());
        let mut targets: Targets = Vec::new();
        for (label, to) in &exits {
            match targets.iter_mut().find(|(target, _)| target == to) {
                Some((_, labels)) => labels.push(label.clone()),
                None => targets.push((*to, vec![label.clone()])),
            }
        }
        if let [(to, _)] = targets[..] {
            return self.from(to, held);
        }
        let (mut good, mut bad): (Targets, Targets) = targets
            .iter()
            .cloned()
            .partition(|(to, labels)| !self.is_bad(*to, labels, &targets));
        if good.is_empty() {
            good = vec![(last, vec![Label::Otherwise])];
            bad.retain(|(to, _)| *to != last);
        }
        for (to, _) in bad {
            self.note_failing(to);
        }
        let asks = match &self.jobs[at].work {
            Work::Screen(_) | Work::Think(_) => true,
            Work::Run(run) => !self.shelf.runs[run].kind.is_work(),
            _ => false,
        };
        if asks && good.len() > 1 && good.iter().any(|(to, _)| !self.ends(*to)) {
            good.retain(|(to, _)| !self.ends(*to));
        }
        if good.len() > 1 {
            // A way back to work already done is the program trying again,
            // where another way goes on.
            let done: BTreeSet<usize> = self.open.iter().map(|((job, _), _)| *job).collect();
            let again: Vec<bool> = good
                .iter()
                .map(|(to, _)| {
                    let nearest = self.nearest(*to);
                    !nearest.is_empty() && nearest.is_subset(&done)
                })
                .collect();
            if again.contains(&true) {
                self.ended = true;
                if again.contains(&false) {
                    let mut again = again.iter();
                    good.retain(|_| again.next() == Some(&false));
                }
            }
        }
        let mut ways = Vec::new();
        for (to, labels) in good {
            let mut held = held.clone();
            if let [Label::Kept {
                name,
                operator,
                value,
            }] = &labels[..]
            {
                if operator == "EQ" {
                    held.insert(name.clone(), value.clone());
                }
            }
            let steps = self.from(to, &held)?;
            ways.push((labels, steps));
        }
        Ok(self.chosen_by_the_car(ways))
    }

    /// Whether this target is where a job leads that did not go well.
    fn is_bad(&self, to: usize, labels: &[Label], targets: &Targets) -> bool {
        let failed = |labels: &[Label]| {
            labels
                .iter()
                .any(|label| matches!(label, Label::Answered(answer) if begins(answer, &["FAIL"])))
        };
        let mut answers = targets
            .iter()
            .flat_map(|(_, labels)| labels)
            .filter_map(|label| match label {
                Label::Answered(answer) => Some(answer),
                _ => None,
            })
            .peekable();
        let only_passes =
            answers.peek().is_some() && answers.all(|answer| begins(answer, &["PASS"]));
        (failed(labels)
            && targets
                .iter()
                .any(|(other, labels)| *other != to && !failed(labels)))
            || (labels == [Label::Otherwise] && only_passes)
            || labels.iter().any(|label| {
                matches!(label, Label::Kept { operator, value, .. }
                    if operator == "EQ" && begins(value, &["BAD"]))
            })
            || self.fails(to)
    }

    /// Ways the car's answer parts: what they do alike is told once, and of
    /// what they do apart the way that does it all.
    fn chosen_by_the_car(&self, ways: Vec<(Vec<Label>, Vec<Step>)>) -> Vec<Step> {
        let (labels, mut tails): (Vec<_>, Vec<_>) = ways.into_iter().unzip();
        if tails.len() == 1 {
            return tails.remove(0);
        }
        let common = common_end(&mut tails);
        let full: Vec<usize> = (0..tails.len()).filter(|n| !tails[*n].is_empty()).collect();
        let Some(first) = full.first().copied() else {
            return common;
        };
        let said = |steps: &[Step]| -> Vec<String> {
            steps.iter().map(|step| self.shelf.said(step)).collect()
        };
        let alike = tails.iter().all(|tail| said(tail) == said(&tails[0]));
        let work: Vec<BTreeSet<&String>> = tails
            .iter()
            .map(|tail| {
                every(tail)
                    .into_iter()
                    .filter(|step| self.shelf.is_work(step))
                    .filter_map(|step| match step {
                        Step::Run(run) => Some(run),
                        _ => None,
                    })
                    .collect()
            })
            .collect();
        let taken = if alike {
            0
        } else if work.iter().all(BTreeSet::is_empty) {
            if let Some(shown) = shown_by_value(&full, &labels, &tails) {
                return [vec![Step::OneOf(shown)], common].concat();
            }
            first
        } else {
            let whole = (0..tails.len())
                .filter(|n| {
                    !work[*n].is_empty() && work.iter().all(|other| other.is_subset(&work[*n]))
                })
                .min_by_key(|n| every(&tails[*n]).len());
            whole.unwrap_or_else(|| {
                (0..tails.len())
                    .min_by_key(|n| std::cmp::Reverse(work[*n].len()))
                    .unwrap_or(first)
            })
        };
        [tails.swap_remove(taken), common].concat()
    }

    /// Whether the item does something to the car that nobody would read of:
    /// it is come to with nothing said to have failed, and no told step says
    /// the same; or it stands behind such a screen and nothing is told at
    /// all.
    fn leaves_work_untold(&self, steps: &[Step]) -> bool {
        let told: BTreeSet<String> = every(steps)
            .into_iter()
            .filter(|step| self.shelf.is_work(step))
            .map(|step| self.shelf.said(step))
            .collect();
        let mut seen = BTreeSet::new();
        let mut ahead = vec![0];
        while let Some(at) = ahead.pop() {
            if at >= self.end() || !seen.insert(at) {
                continue;
            }
            if self
                .screen(at)
                .is_some_and(|name| self.shelf.failing.contains(name))
            {
                continue;
            }
            let exits = self.exits(at, &Held::new(), None);
            ahead.extend(exits.into_iter().map(|(_, to)| to));
        }
        let untold = |at: usize| match &self.jobs[at].work {
            Work::Run(run) => !told.contains(&self.shelf.said(&Step::Run(run.clone()))),
            _ => false,
        };
        seen.into_iter().any(|at| self.does_work(at) && untold(at))
            || (told.is_empty() && (0..self.end()).any(|at| self.does_work(at)))
    }
}

/// The screens of ways that only show what a value is, one for each value of
/// one name.
fn shown_by_value(
    full: &[usize],
    labels: &[Vec<Label>],
    tails: &[Vec<Step>],
) -> Option<Vec<String>> {
    let mut names = BTreeSet::new();
    let mut shown = Vec::new();
    for n in full {
        let [Label::Kept {
            name,
            operator,
            value,
        }] = &labels[*n][..]
        else {
            return None;
        };
        let [Step::Screen(screen)] = &tails[*n][..] else {
            return None;
        };
        if operator != "EQ" || value.is_empty() || value.contains(' ') {
            return None;
        }
        names.insert(name);
        shown.push(screen.clone());
    }
    (shown.len() > 1 && names.len() == 1).then_some(shown)
}

/// Ways a person's answer parts, and what they all end with once.
fn chosen_by_a_person(mut ways: Vec<Way>, question: bool) -> Vec<Step> {
    if ways.len() == 1 {
        return ways.remove(0).steps;
    }
    let mut tails: Vec<Vec<Step>> = ways
        .iter_mut()
        .map(|way| std::mem::take(&mut way.steps))
        .collect();
    let common = common_end(&mut tails);
    let yes_or_no = matches!(&ways[..], [yes, no]
        if begins(&yes.answer, &["YE"]) && begins(&no.answer, &["NO"]));
    if !question && yes_or_no && tails[1].is_empty() {
        return [tails.swap_remove(0), common].concat();
    }
    for (way, steps) in ways.iter_mut().zip(tails) {
        way.steps = steps;
    }
    [vec![Step::Choice(Choice { question, ways })], common].concat()
}

/// Takes off the ways what they all end with.
fn common_end(tails: &mut [Vec<Step>]) -> Vec<Step> {
    let mut common = Vec::new();
    while let Some(last) = tails.first().and_then(|tail| tail.last()).cloned() {
        if !tails.iter().all(|tail| tail.last() == Some(&last)) {
            break;
        }
        for tail in tails.iter_mut() {
            tail.pop();
        }
        common.push(last);
    }
    common.reverse();
    common
}

/// The steps with nothing asked for twice, and with an answer that does
/// nothing left out where nothing comes after it either.
fn tidy(steps: Vec<Step>, mut state: Option<String>) -> Vec<Step> {
    let mut told: Vec<Step> = Vec::new();
    let rest_is_quiet: Vec<bool> = (0..steps.len())
        .map(|n| {
            steps[n + 1..]
                .iter()
                .all(|step| matches!(step, Step::State(_) | Step::ClearCodes(_)))
        })
        .collect();
    for (n, step) in steps.into_iter().enumerate() {
        match step {
            Step::State(asked) => {
                if state.as_ref() == Some(&asked) {
                    continue;
                }
                state = Some(asked.clone());
                told.push(Step::State(asked));
            }
            Step::Choice(choice) => {
                let ways: Vec<Way> = choice
                    .ways
                    .into_iter()
                    .map(|way| Way {
                        steps: tidy(way.steps, state.clone()),
                        ..way
                    })
                    .collect();
                state = None;
                if ways.len() > 1 && !choice.question && rest_is_quiet[n] {
                    let does = |way: &Way| {
                        every(&way.steps)
                            .into_iter()
                            .any(|step| matches!(step, Step::Run(_) | Step::Screen(_)))
                    };
                    let mut doing = ways.iter().filter(|way| does(way));
                    if let (Some(only), None) = (doing.next(), doing.next()) {
                        told.extend(only.steps.iter().cloned());
                        continue;
                    }
                }
                told.push(Step::Choice(Choice {
                    question: choice.question,
                    ways,
                }));
            }
            step => {
                if told.last() != Some(&step) {
                    told.push(step);
                }
            }
        }
    }
    told
}

/// Whether a word begins with one of these, in whatever case.
fn begins(word: &str, starts: &[&str]) -> bool {
    let word = word.to_ascii_uppercase();
    starts.iter().any(|start| word.starts_with(start))
}

/// An answer by which a person leaves the procedure.
fn leaves(answer: &str) -> bool {
    let answer = answer.to_ascii_uppercase();
    begins(
        &answer,
        &[
            "ABORT",
            "EXIT",
            "CANCEL",
            "QUIT",
            "END",
            "NOACTION",
            "NO_ACTION",
        ],
    ) || answer.ends_with("_EXIT")
        || answer.ends_with("_NOT_REQUESTED")
}

/// Whether a kept value meets a branch's test; `None` where it cannot be
/// told.
fn holds(operator: &str, kept: &str, wanted: &str) -> Option<bool> {
    match operator {
        "" | "EQ" => return Some(kept == wanted),
        "NE" => return Some(kept != wanted),
        _ => {}
    }
    let (kept, wanted) = (number(kept)?, number(wanted)?);
    match operator {
        "GE" => Some(kept >= wanted),
        "GT" => Some(kept > wanted),
        "LE" => Some(kept <= wanted),
        "LT" => Some(kept < wanted),
        _ => None,
    }
}

fn number(text: &str) -> Option<i64> {
    match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(digits) => i64::from_str_radix(digits, 16).ok(),
        None => text.parse().ok(),
    }
}

/// A constant, a kept value, or the one with the other added to it; `None`
/// where it is not known.
fn worked_out(text: &str, held: &Held) -> Option<String> {
    let text = text.trim();
    if let Some(value) = held.get(text) {
        return Some(value.clone());
    }
    if whole(text) {
        return Some(text.to_string());
    }
    let at = text.rfind(['+', '-'])?;
    let (left, right) = (text[..at].trim(), text[at + 1..].trim());
    if left.is_empty() || left.contains(' ') || right.starts_with('-') || !whole(right) {
        return None;
    }
    let left = worked_out(left, held).filter(|value| whole(value))?;
    let (left, right): (i64, i64) = (left.parse().ok()?, right.parse().ok()?);
    let sum = if text[at..].starts_with('+') {
        left + right
    } else {
        left - right
    };
    Some(sum.to_string())
}

fn whole(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}
