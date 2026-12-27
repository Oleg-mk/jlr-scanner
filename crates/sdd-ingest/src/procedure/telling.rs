//! A procedure in the words a person reads: who does each step, what it is
//! for, and what to do where it does not go well.
//!
//! SDD's screens and profile entries carry English and Russian of their own.
//! The Ukrainian, and what each sentence is to a person - something to do,
//! something the program says, a reason, a failure - come from the reviewed
//! words. A sentence nobody has reviewed stops the whole procedure: it is
//! not told in part.

use super::document::{Line, Run, RunKind, Screen};
use super::walk::{Choice, Shelf, Step, Told};
use super::ProcedureWords;
use knowledge::{
    Answer, ProcedureOption, ProcedureStep, ServiceProcedure, StepBy, StepKind, Wording,
};

/// The screens SDD shows after any procedure that failed: retry, or look for
/// the cause.
const RETRY: &str = "ProcedureFailRetry.xml";
const COMMON_FAILURES: [&str; 5] = [
    RETRY,
    "ProcedureFail.xml",
    "PostRoutineFailContinue.xml",
    "TCCMGeneralFailure.xml",
    "ProcedureFailExit.xml",
];
/// With more screens of failure than this the procedure is not a list of
/// what can go wrong but a diagnosis.
const MOST_FAILURES_LISTED: usize = 2;

/// What a sentence is to a person, by the mark the reviewed words give it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    /// Something for the person to do.
    Do,
    /// Something the program says.
    Says,
    /// What the procedure is for.
    Why,
    /// What is said of a failure; the second is said last.
    Fails,
    FailsAgain,
    /// The words over a list to pick from, or of one pick.
    Heading,
    Pick,
    /// A question whose every answer is a way on.
    Question,
    /// It asks for a state of the car the interface has its own words for.
    State(StepKind),
    /// Nothing a reader needs.
    Silent,
}

/// Why a procedure is not told: the sentence or the name nobody reviewed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unreviewed(pub String);

pub(crate) struct Teller<'a> {
    pub shelf: Shelf<'a>,
    pub words: &'a ProcedureWords,
}

/// A step, and whether a screen's sentence asked for it and not a state of
/// SDD's own.
struct Placed {
    step: ProcedureStep,
    asked: bool,
}

impl From<ProcedureStep> for Placed {
    fn from(step: ProcedureStep) -> Self {
        Self { step, asked: false }
    }
}

fn step(who: StepBy, kind: StepKind) -> ProcedureStep {
    ProcedureStep::new(who, kind)
}

impl Teller<'_> {
    pub fn tell(
        &self,
        title: &Line,
        group: &Line,
        told: &Told,
    ) -> Result<ServiceProcedure, Unreviewed> {
        let key = title.key(self.shelf.texts);
        let named = self
            .words
            .titles
            .get(&key)
            .ok_or_else(|| Unreviewed(format!("title {key}")))?;
        let key = group.key(self.shelf.texts);
        let group = self
            .words
            .groups
            .get(&key)
            .ok_or_else(|| Unreviewed(format!("heading {key}")))?;
        let mut why = Vec::new();
        let steps = self.steps(&told.steps, &mut why)?;
        let (fails, many_fails) = self.failures(&told.failed)?;
        Ok(ServiceProcedure {
            title: self.wording(title, named, label),
            group: group.clone(),
            when: None,
            why,
            steps,
            fails,
            many_fails,
            items: Vec::new(),
        })
    }

    fn role(&self, line: &Line) -> Result<(Role, &str), Unreviewed> {
        if line.is_empty() {
            return Ok((Role::Silent, ""));
        }
        let key = line.key(self.shelf.texts);
        let (mark, words) = self
            .words
            .lines
            .get(&key)
            .ok_or_else(|| Unreviewed(format!("sentence {key}")))?;
        let role = match (mark.as_str(), words.as_str()) {
            ("y", _) => Role::Do,
            ("r", _) => Role::Says,
            ("w", _) => Role::Why,
            ("f", _) => Role::Fails,
            ("F", _) => Role::FailsAgain,
            ("T", _) => Role::Heading,
            ("P", _) => Role::Pick,
            ("q", _) => Role::Question,
            ("-", _) => Role::Silent,
            // The screen asks for a state the car is put in, as a step does.
            ("s", state) => Role::State(
                state_kind(state).ok_or_else(|| Unreviewed(format!("state {state} of {key}")))?,
            ),
            _ => return Err(Unreviewed(format!("mark {mark} of {key}"))),
        };
        Ok((role, words))
    }

    /// SDD's own English and Russian beside the reviewed Ukrainian. Where
    /// there is no Russian the English stands for it.
    fn wording(&self, line: &Line, ukrainian: &str, finish: fn(&str) -> String) -> Wording {
        let (eng, rus) = self.own(line);
        let eng = finish(&eng);
        let rus = Some(finish(&rus)).filter(|text| !text.is_empty());
        Wording {
            rus: rus.unwrap_or_else(|| eng.clone()),
            eng,
            ukr: finish(ukrainian),
        }
    }

    fn own(&self, line: &Line) -> (String, String) {
        match self.words.own.get(&line.key(self.shelf.texts)) {
            Some(own) => (own.eng.clone(), own.rus.clone()),
            None => (
                line.english(self.shelf.texts),
                line.russian(self.shelf.texts),
            ),
        }
    }

    fn steps(
        &self,
        steps: &[Step],
        why: &mut Vec<Wording>,
    ) -> Result<Vec<ProcedureStep>, Unreviewed> {
        let mut placed: Vec<Placed> = Vec::new();
        let mut shown = "";
        for told in steps {
            match told {
                Step::State(state) => {
                    let kind =
                        state_kind(state).ok_or_else(|| Unreviewed(format!("state {state}")))?;
                    placed.push(step(StepBy::You, kind).into());
                }
                Step::Voltage(volts) => placed.push(
                    ProcedureStep {
                        volts: Some(volts.clone()),
                        ..step(StepBy::Program, StepKind::Voltage)
                    }
                    .into(),
                ),
                Step::ClearCodes(block) => {
                    placed.push(of_codes(StepKind::ClearCodes, block).into())
                }
                Step::ReadCodes(block) => placed.push(of_codes(StepKind::ReadCodes, block).into()),
                Step::Screen(name) => {
                    placed.extend(self.of_screen(name, why)?);
                    shown = name;
                }
                Step::OneOf(names) => {
                    let mut text = Vec::new();
                    for name in names {
                        for said in self.of_screen(name, why)? {
                            text.extend(said.step.text);
                        }
                    }
                    placed.push(
                        ProcedureStep {
                            text,
                            ..step(StepBy::Program, StepKind::OneOf)
                        }
                        .into(),
                    );
                }
                Step::Choice(choice) => placed.push(self.of_choice(shown, choice, why)?.into()),
                Step::Run(run) => {
                    if let Some(run) = self.of_run(&self.shelf.runs[run])? {
                        placed.push(run.into());
                    }
                }
            }
        }
        Ok(in_order(placed))
    }

    /// What a screen says, parted by who acts. What the procedure is for
    /// goes to its head.
    fn of_screen(&self, name: &str, why: &mut Vec<Wording>) -> Result<Vec<Placed>, Unreviewed> {
        let Some(screen) = self.shelf.screens.get(name) else {
            return Ok(Vec::new());
        };
        let mut said: Vec<Placed> = Vec::new();
        for line in screen.said() {
            let (role, words) = self.role(line)?;
            let who = match role {
                Role::Do => StepBy::You,
                Role::Says => StepBy::Program,
                Role::State(kind) => {
                    said.push(Placed {
                        step: step(StepBy::You, kind),
                        asked: true,
                    });
                    continue;
                }
                Role::Why => {
                    let reason = self.wording(line, words, sentence);
                    if !why.contains(&reason) {
                        why.push(reason);
                    }
                    continue;
                }
                _ => continue,
            };
            let words = self.wording(line, words, sentence);
            match said.last_mut() {
                Some(last) if last.step.who == who && last.step.kind == StepKind::Text => {
                    last.step.text.push(words)
                }
                _ => said.push(
                    ProcedureStep {
                        text: vec![words],
                        ..step(who, StepKind::Text)
                    }
                    .into(),
                ),
            }
        }
        if let Some(seconds) = screen.delay {
            match said
                .iter_mut()
                .find(|placed| placed.step.who == StepBy::Program)
            {
                Some(placed) => {
                    placed.step.kind = StepKind::Wait;
                    placed.step.seconds = Some(seconds);
                }
                None => said.push(
                    ProcedureStep {
                        seconds: Some(seconds),
                        ..step(StepBy::Program, StepKind::Wait)
                    }
                    .into(),
                ),
            }
        }
        Ok(said)
    }

    /// What a module does. A reading the reviewed words pass over in silence
    /// is none of the person's business; work never is.
    fn of_run(&self, run: &Run) -> Result<Option<ProcedureStep>, Unreviewed> {
        let texts = self.shelf.texts;
        let key = format!(
            "{}|{}|{}",
            run.kind.word(),
            run.title.key(texts),
            run.description.key(texts)
        );
        let words = self
            .words
            .steps
            .get(&key)
            .ok_or_else(|| Unreviewed(format!("step {key}")))?;
        let silent = words == "-";
        let kind = match run.kind {
            RunKind::Routine => StepKind::Routine,
            RunKind::Output => StepKind::Output,
            RunKind::Write => StepKind::Write,
            RunKind::Read if silent => return Ok(None),
            RunKind::Read => StepKind::Read,
            RunKind::Watch => StepKind::Watch,
            RunKind::Restart => StepKind::Restart,
            RunKind::Message | RunKind::ClearCodes | RunKind::Quiet => StepKind::Message,
        };
        Ok(Some(ProcedureStep {
            block: Some(knowledge::system_family(&run.module).to_string())
                .filter(|block| !block.is_empty()),
            seconds: run.seconds,
            protected: run.protected,
            routine: run.routine.clone(),
            text: if silent {
                Vec::new()
            } else {
                vec![self.of_two(&run.title, &run.description, words)]
            },
            ..step(StepBy::Block, kind)
        }))
    }

    /// An entry has a name and a description. A description of a few words
    /// says little without the name.
    fn of_two(&self, title: &Line, description: &Line, ukrainian: &str) -> Wording {
        let (titles, descriptions) = (self.own(title), self.own(description));
        let joined = |title: &str, description: &str| {
            let (title, description) = (label(title), sentence(description));
            if description.split_whitespace().count() >= 5 {
                description
            } else if title.is_empty() || description.is_empty() {
                Some(sentence(&title))
                    .filter(|title| !title.is_empty())
                    .unwrap_or(description)
            } else {
                let mut letters = description.chars();
                let first = letters.next().map(|first| first.to_lowercase().to_string());
                format!("{title}: {}{}", first.unwrap_or_default(), letters.as_str())
            }
        };
        let eng = joined(&titles.0, &descriptions.0);
        let rus = joined(&titles.1, &descriptions.1);
        Wording {
            rus: if rus.is_empty() { eng.clone() } else { rus },
            eng,
            ukr: sentence(ukrainian),
        }
    }

    fn of_choice(
        &self,
        shown: &str,
        choice: &Choice,
        why: &mut Vec<Wording>,
    ) -> Result<ProcedureStep, Unreviewed> {
        let screen = self
            .shelf
            .screens
            .get(shown)
            .ok_or_else(|| Unreviewed(format!("a choice without its screen {shown}")))?;
        let mut text = Vec::new();
        for line in std::iter::once(&screen.title).chain(screen.said()) {
            // A title nobody reviewed is not over the list.
            if let Ok((Role::Heading | Role::Question, words)) = self.role(line) {
                text.push(self.wording(line, words, sentence));
            }
        }
        let mut options = Vec::new();
        for way in &choice.ways {
            let steps = self.steps(&way.steps, why)?;
            options.push(match way.pick.and_then(|n| screen.picks.get(n)) {
                Some((line, _)) => {
                    let (_, words) = self.role(line)?;
                    ProcedureOption {
                        label: Some(self.wording(line, words, label)),
                        answer: None,
                        steps,
                    }
                }
                None => ProcedureOption {
                    label: None,
                    answer: Some(if refuses(&way.answer) {
                        Answer::No
                    } else {
                        Answer::Yes
                    }),
                    steps,
                },
            });
        }
        Ok(ProcedureStep {
            text,
            options,
            ..step(StepBy::You, StepKind::Choice)
        })
    }

    /// What is said where it does not go well: by the screens of this
    /// procedure alone or, where it has none, by the common one.
    fn failures(&self, failed: &[String]) -> Result<(Vec<Wording>, bool), Unreviewed> {
        let own: Vec<&str> = failed
            .iter()
            .map(String::as_str)
            .filter(|name| !COMMON_FAILURES.contains(name))
            .collect();
        if own.len() > MOST_FAILURES_LISTED {
            return Ok((Vec::new(), true));
        }
        let mut said = self.failures_of(&own)?;
        if said.is_empty() && failed.iter().any(|name| name == RETRY) {
            said = self.failures_of(&[RETRY])?;
        }
        Ok((said, false))
    }

    fn failures_of(&self, screens: &[&str]) -> Result<Vec<Wording>, Unreviewed> {
        let (mut first, mut last) = (Vec::new(), Vec::new());
        for screen in screens
            .iter()
            .filter_map(|name| self.shelf.screens.get(*name))
        {
            for line in screen.said() {
                let (role, words) = self.role(line)?;
                let list = match role {
                    Role::Fails => &mut first,
                    Role::FailsAgain => &mut last,
                    _ => continue,
                };
                let words = self.wording(line, words, sentence);
                if !list.contains(&words) {
                    list.push(words);
                }
            }
        }
        first.extend(last);
        Ok(first)
    }
}

/// Whether a screen puts a question of its own.
pub(crate) fn asks(screen: &Screen, words: &ProcedureWords, texts: &crate::TextLookup) -> bool {
    screen.said().any(|line| {
        words
            .lines
            .get(&line.key(texts))
            .is_some_and(|(mark, _)| mark == "q")
    })
}

fn state_kind(state: &str) -> Option<StepKind> {
    Some(match state {
        "IGNITION_ON" => StepKind::IgnitionOn,
        "IGNITION_OFF" => StepKind::IgnitionOff,
        "ENGINE_RUN" => StepKind::EngineRun,
        "ENGINE_OFF" => StepKind::EngineOff,
        "GEAR_PARK" => StepKind::GearPark,
        _ => return None,
    })
}

fn is_state(kind: StepKind) -> bool {
    matches!(
        kind,
        StepKind::IgnitionOn
            | StepKind::IgnitionOff
            | StepKind::EngineRun
            | StepKind::EngineOff
            | StepKind::GearPark
    )
}

fn of_codes(kind: StepKind, block: &str) -> ProcedureStep {
    ProcedureStep {
        block: Some(block.to_string()).filter(|block| !block.is_empty()),
        ..step(StepBy::Program, kind)
    }
}

/// `NOT_FITTED` and `NO`, and not `NORMAL`.
fn refuses(answer: &str) -> bool {
    answer
        .to_ascii_uppercase()
        .split('_')
        .any(|part| part == "NO" || part == "NOT")
}

/// The steps with what is read twice in a row told once, and what every
/// answer begins with told before the choice.
fn in_order(steps: Vec<Placed>) -> Vec<ProcedureStep> {
    let mut told: Vec<Placed> = Vec::new();
    for mut placed in steps {
        if placed.step.kind == StepKind::Choice {
            while let Some(first) = shared_first(&placed.step.options) {
                for option in &mut placed.step.options {
                    option.steps.remove(0);
                }
                add(&mut told, first.into());
            }
        }
        add(&mut told, placed);
    }
    told.into_iter().map(|placed| placed.step).collect()
}

/// The state or the measuring of the battery every answer begins with.
fn shared_first(options: &[ProcedureOption]) -> Option<ProcedureStep> {
    let first = options.first()?.steps.first()?;
    ((is_state(first.kind) || first.kind == StepKind::Voltage)
        && options
            .iter()
            .all(|option| option.steps.first() == Some(first)))
    .then(|| first.clone())
}

fn add(told: &mut Vec<Placed>, next: Placed) {
    if is_state(next.step.kind) {
        let before = told
            .iter()
            .rev()
            .take_while(|placed| placed.step.kind != StepKind::Choice)
            .find(|placed| is_state(placed.step.kind));
        if let Some(before) = before {
            // An engine a screen has asked to run has its ignition on.
            let running = before.asked
                && before.step.kind == StepKind::EngineRun
                && next.step.kind == StepKind::IgnitionOn;
            if running || before.step.kind == next.step.kind {
                return;
            }
        }
    }
    if let Some(last) = told.last_mut() {
        let waits =
            |step: &ProcedureStep| step.kind == StepKind::Wait && step.text == next.step.text;
        if next.step.kind == StepKind::Wait && waits(&last.step) {
            last.step.seconds = last
                .step
                .seconds
                .zip(next.step.seconds)
                .map(|(first, second)| first + second);
            return;
        }
        if last.step == next.step && next.step.kind != StepKind::Choice {
            return;
        }
    }
    told.push(next);
}

/// A sentence ends with a full stop where it has no mark of its own.
fn sentence(text: &str) -> String {
    let text = super::document::one_spaced(text);
    if text.is_empty() || text.ends_with(['.', '!', '?', ':', ';']) {
        text
    } else {
        text + "."
    }
}

/// A name has no full stop, nor the dash SDD writes before some.
fn label(text: &str) -> String {
    super::document::one_spaced(text)
        .trim_start_matches(['-', ' '])
        .trim_end_matches('.')
        .to_string()
}
