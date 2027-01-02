//! From what a driver complains of to what to look at first (`ADR-0053`).
//!
//! SDD's rules say which complaints and which fault codes go together, what
//! to look at because of them and on which cars (`knowledge::complaint`).
//! Here they are held against one car: its description, what its number says
//! beyond that, its configuration once read, and the codes its check found.
//! What comes of it is something to read. Nothing is asked of the car, and an
//! advice that opens one of the application's pages only names its place
//! there.

use crate::conditions::{offer_by, CarQualifiers, Offer, ENGINE_SUB_TYPE_QUALIFIER};
use crate::service_procedures::Gathered;
use crate::{engine_suggestion, vin};
use app_contracts::{
    CauseAdvice, CauseKind, CauseList, CauseNotDone, CauseSelfTest, CauseTurn, CheckPage,
    ComplaintChoice, ComplaintGroup, ComplaintSummary, HeldFaultCode, ProcedureStepSummary,
    ProcedureWording, VinDecodeSnapshot,
};
use knowledge::{
    AdviceKind, AdviceWay, ApplicabilityResolution, ClaimKey, Complaint, ComplaintList,
    DiagnosticAdvice, EntityKind, KnowledgeEntity, KnowledgeRecord, KnowledgeStore, KnowledgeValue,
    VehicleContext, Wording, CODE_STATE_QUALIFIER, COMPLAINT_LIST_CLAIM, COMPLAINT_LIST_ID,
    DIAGNOSTIC_ADVICE_CLAIM, FULL_NUMBER_QUALIFIER, PART_NUMBER_QUALIFIER,
};
use serde::de::DeserializeOwned;
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The lightest rule of SDD's first group, and what it weighs a code at.
const FIRST_FROM: u8 = 76;
/// The lightest of its second.
const NEXT_FROM: u8 = 51;

/// How SDD numbers the self tests: `ODST_ABS_0202`.
const SELF_TEST: &str = "ODST_";
/// The checks of SDD's this product makes on pages of its own, by their
/// numbers in the rules.
const CHECK_PAGES: [(&str, CheckPage); 7] = [
    ("74310", CheckPage::StopStart),
    ("74280", CheckPage::Misfire),
    ("73665", CheckPage::Gearbox),
    ("74040", CheckPage::Gearbox),
    ("74110", CheckPage::Gearbox),
    ("73580", CheckPage::FuelTrim),
    ("74120", CheckPage::AdBlue),
];

/// What an advice of SDD's own programs is here, by the module's name in the
/// rules and the routine: nothing where the car's list has no such self test.
pub(crate) type FindSelfTest<'a> = dyn Fn(&str, &str) -> Option<CauseSelfTest> + 'a;

/// What this product has of its own to open for an advice on this car.
pub(crate) struct Own<'a> {
    pub procedures: &'a Gathered,
    pub self_test: &'a FindSelfTest<'a>,
    /// Whether this car has that check.
    pub has: &'a dyn Fn(CheckPage) -> bool,
}

// ----------------------------------------------------------------- the car

/// What is known of the car, in the words the rules ask by.
pub(crate) struct Case<'a> {
    store: &'a KnowledgeStore,
    context: &'a VehicleContext,
    car: CarQualifiers,
    /// Its whole number, where it is known.
    number: Option<String>,
    codes: Vec<Held>,
    /// The complaints a page of this product answers on this car, whatever
    /// SDD's rules say to them.
    ours: Vec<(String, CheckPage)>,
}

/// One of its codes. The rules name a module by the second of its names
/// where it has two.
struct Held {
    modules: Vec<String>,
    code: String,
    status: Option<u8>,
}

impl<'a> Case<'a> {
    pub fn new(
        store: &'a KnowledgeStore,
        context: &'a VehicleContext,
        mut car: CarQualifiers,
        number: Option<&VinDecodeSnapshot>,
        codes: &[HeldFaultCode],
    ) -> Self {
        let number = number.filter(|decoded| decoded.valid);
        say_by_number(&mut car, context, number);
        Self {
            store,
            context,
            car,
            number: number.map(|decoded| decoded.vin.clone()),
            codes: codes
                .iter()
                .map(|held| Held {
                    modules: store.names_of_module(&held.ecu_family),
                    code: held.code.trim().to_string(),
                    status: held.status,
                })
                .collect(),
            ours: Vec::new(),
        }
    }

    /// These complaints are answered by a page of this product's own.
    pub fn answered(mut self, complaints: Vec<String>, page: CheckPage) -> Self {
        self.ours
            .extend(complaints.into_iter().map(|line| (line, page)));
        self
    }

    /// The lines of the list our own pages answer, and by which.
    fn our_lines<'t>(&'t self, tree: &'t Tree) -> impl Iterator<Item = (usize, CheckPage)> + 't {
        let ours = self.ours.iter();
        ours.filter_map(|(line, page)| Some((*tree.places.get(line)?, *page)))
    }

    /// The places of the car's codes that a rule's `PCM P0235-94` names;
    /// without the last part, the code of any failure type.
    fn places<'c>(&'c self, named: &'c str) -> impl Iterator<Item = usize> + 'c {
        let (module, code) = named.split_once(' ').unwrap_or((named, ""));
        self.codes
            .iter()
            .enumerate()
            .filter(move |(_, held)| {
                let whole = match code.contains('-') {
                    true => held.code.as_str(),
                    false => held.code.split('-').next().unwrap_or_default(),
                };
                whole.eq_ignore_ascii_case(code) && held.modules.iter().any(|name| name == module)
            })
            .map(|(place, _)| place)
    }

    /// The conditions of a rule, every line of them ways of its own.
    fn offer(&self, when: &[String]) -> Offer {
        let mut hangs_on = BTreeSet::new();
        for line in when {
            let ways: Vec<Vec<Term>> = line.split('|').filter_map(Term::all).collect();
            // A line nobody can read is one nothing can say holds.
            if ways.is_empty() {
                return Offer::Fails;
            }
            match offer_by(&ways, |term| self.holds(term)) {
                Offer::Fails => return Offer::Fails,
                Offer::Open(open) => hangs_on.extend(open),
                Offer::Holds => {}
            }
        }
        match hangs_on.is_empty() {
            true => Offer::Holds,
            false => Offer::Open(hangs_on),
        }
    }

    /// Whether one condition holds, or what it hangs on.
    fn holds(&self, term: &Term) -> Result<bool, String> {
        let unknown = || term.of.clone();
        if term.of == FULL_NUMBER_QUALIFIER {
            return self
                .number
                .as_ref()
                .map(|number| term.passes(number))
                .ok_or_else(unknown);
        }
        if let Some(code) = term.of.strip_prefix(CODE_STATE_QUALIFIER) {
            // A code the car has not got is in no state.
            let mut is = false;
            for place in self.places(code) {
                is |= state_of(self.codes[place].status.ok_or_else(unknown)?) == term.value;
            }
            return Ok(is == (term.test == Test::Is));
        }
        if term.of.starts_with(PART_NUMBER_QUALIFIER) {
            return Err(unknown());
        }
        self.car
            .passes(&term.of, |value| term.passes(value))
            .ok_or_else(unknown)
    }

    /// Stating the engine, or which of its two capacities it has, would
    /// settle it.
    fn waits_for_the_engine(&self, hangs_on: &BTreeSet<String>) -> bool {
        let can_be_stated = self.context.powertrain.is_none()
            || self.car.values(ENGINE_SUB_TYPE_QUALIFIER).len() > 1;
        can_be_stated && self.car.waits_for_the_engine(hangs_on)
    }

    /// Every advice there is for a car of this model and year, one at a time.
    fn each_advice(&self, mut take: impl FnMut(DiagnosticAdvice)) {
        let Some(programme) = &self.context.vehicle_program else {
            return;
        };
        let programme = KnowledgeEntity {
            kind: EntityKind::VehicleProgram,
            id: programme.clone(),
        };
        for record in self.store.records_about(&programme) {
            if record.applicability.resolve(self.context) == ApplicabilityResolution::NotApplicable
            {
                continue;
            }
            // An edition newer than this program may have a kind of advice
            // it has no words for: that one is passed by.
            if let Some(advice) = stated::<DiagnosticAdvice>(record, DIAGNOSTIC_ADVICE_CLAIM) {
                take(advice);
            }
        }
    }

    /// The rules of this car: those with a condition it fails are other
    /// cars'.
    fn rules(&self, tree: &Tree) -> Rules {
        let mut found = Rules::default();
        self.each_advice(|mut advice| {
            let place = found.advice.len();
            for way in std::mem::take(&mut advice.ways) {
                let hangs_on = match self.offer(&way.when) {
                    Offer::Fails => continue,
                    Offer::Open(hangs_on) => hangs_on,
                    Offer::Holds => BTreeSet::new(),
                };
                let lists = codes_asked_for(&way);
                found.rules.push(Rule {
                    advice: place,
                    weight: way.weight,
                    complaints: way
                        .complaints
                        .iter()
                        .map(|list| list.iter().filter_map(|line| tree.named(line)).collect())
                        .collect(),
                    names_a_code: lists.iter().flatten().any(|code| !code.starts_with('!')),
                    codes: self.codes_of(&lists),
                    hangs_on,
                });
            }
            found.advice.push(advice);
        });
        found
    }

    /// The car's codes that a rule names; nothing where the car has none of
    /// one of its lists.
    fn codes_of(&self, lists: &[Vec<String>]) -> Option<BTreeSet<usize>> {
        let mut found = BTreeSet::new();
        for list in lists {
            let mut holds = false;
            for code in list {
                match code.strip_prefix('!') {
                    Some(code) => holds |= self.places(code).next().is_none(),
                    None => {
                        for place in self.places(code) {
                            holds = true;
                            found.insert(place);
                        }
                    }
                }
            }
            if !holds {
                return None;
            }
        }
        Some(found)
    }
}

/// The lists of codes a rule asks for. One that asks for the state of a code
/// asks for the code: `CODE:IPC P060A-08=PERMANENT`.
fn codes_asked_for(way: &AdviceWay) -> Vec<Vec<String>> {
    let by_state = way.when.iter().filter_map(|line| {
        let (code, _) = line.strip_prefix(CODE_STATE_QUALIFIER)?.split_once('=')?;
        (!code.ends_with('!') && !line.contains(['|', '&'])).then(|| vec![code.to_string()])
    });
    way.codes.iter().cloned().chain(by_state).collect()
}

/// The codes by which this car's rules lead from a complaint to something to
/// look at, under the module's name in the rules: `P0235-94`, or without the
/// last part where any failure type will do.
pub(crate) fn codes_of_the_rules(case: &Case) -> BTreeMap<String, BTreeSet<String>> {
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    case.each_advice(|advice| {
        if advice.kind == AdviceKind::Codes {
            return;
        }
        for way in &advice.ways {
            if way.complaints.is_empty() || matches!(case.offer(&way.when), Offer::Fails) {
                continue;
            }
            let named = way.codes.iter().flatten();
            for (module, code) in named.filter_map(|code| code.split_once(' ')) {
                if !module.starts_with('!') {
                    let its = found.entry(module.to_string()).or_default();
                    its.insert(code.to_string());
                }
            }
        }
    });
    found
}

/// The state SDD calls a code's, by its status byte: confirmed and failing
/// now, confirmed, seen this time or the last, or none of them any more.
fn state_of(status: u8) -> &'static str {
    match (status & 0x08 != 0, status & 0x01 != 0, status & 0x04 != 0) {
        (true, true, _) => "PERMANENT",
        (true, false, _) => "INTERMITTENT",
        (false, _, true) => "TEMPORARY",
        (false, _, false) => "HISTORIC",
    }
}

/// What the car's number says in the words the rules ask by, wherever its
/// configuration and SDD's list of cars leave more than one answer or none.
pub(crate) fn say_by_number(
    car: &mut CarQualifiers,
    context: &VehicleContext,
    decoded: Option<&VinDecodeSnapshot>,
) {
    let mut say = |qualifier: &str, values: &[&str]| {
        if !values.is_empty() && car.values(qualifier).len() != 1 {
            car.forget(qualifier);
            for value in values {
                car.hold(qualifier, value);
            }
        }
    };
    let attribute = |name: &str| {
        let attributes = decoded.into_iter().flat_map(|decoded| &decoded.attributes);
        attributes
            .filter(|attribute| attribute.name == name)
            .map(|attribute| attribute.value.as_str())
            .find(|value| vin::programme_parts(value).is_none())
            .unwrap_or_default()
    };

    const AMERICA: &[&str] = &["VAL_NAS"];
    const ELSEWHERE: &[&str] = &["VAL_EUROPE", "VAL_ROW"];
    // SDD asks for a country only where a document is for that country alone,
    // and unless the workshop has told it otherwise it is in none of them.
    let (market, country): (&[&str], &[&str]) = match attribute("Market") {
        "USA" => (AMERICA, &["VAL_USA"]),
        "Canada" => (AMERICA, &["VAL_CANADA"]),
        "NAS" | "USA and Canada" => (AMERICA, &["VAL_USA", "VAL_CANADA"]),
        "Japan" => (ELSEWHERE, &["VAL_JAPAN"]),
        "Brazil" => (ELSEWHERE, &["VAL_BRAZIL"]),
        "NonNAS" | "ROW" | "EU and ROW" => (ELSEWHERE, &["VAL_OTHER"]),
        _ => (&[], &["VAL_OTHER"]),
    };
    say("CM_QUAL_REGIONS", market);
    say("CM_QUAL_REGION", country);
    let side = attribute("Driver");
    for wheel in ["LHD", "RHD"] {
        if side.starts_with(wheel) {
            say("CM_RHD", &[wheel]);
        }
    }
    let gearbox = attribute("Transmission");
    for (word, value) in [("Automatic", "VAL_AUTO"), ("Manual", "VAL_MANUAL")] {
        if gearbox.contains(word) {
            say("CM_QUAL_TRANS_TYPE", &[value]);
        }
    }
    let year = decoded
        .and_then(|decoded| decoded.model_year)
        .or(context.model_year);
    if let Some(year) = year {
        say("VIN_ModelYear", &[year.to_string().as_str()]);
    }

    // SDD's list of cars gives an engine's capacity only where the engine
    // comes in two. The rules ask for it of every engine: until the engine is
    // stated it is not known, and where the list says none the number may.
    if context.powertrain.is_none() || car.values(ENGINE_SUB_TYPE_QUALIFIER).is_empty() {
        car.forget(ENGINE_SUB_TYPE_QUALIFIER);
        let of_this_engine = decoded.is_some_and(|decoded| {
            context.powertrain.is_none() || decoded.suggested_powertrain == context.powertrain
        });
        if let Some(litres) = of_this_engine
            .then(|| engine_suggestion::displacement(attribute("Engine")))
            .flatten()
        {
            car.hold(ENGINE_SUB_TYPE_QUALIFIER, &litres);
        }
    }
}

// ---------------------------------------------------------- the conditions

#[derive(Clone, Copy, PartialEq, Eq)]
enum Test {
    Is,
    IsNot,
    Under,
    UpTo,
    Over,
    From,
}

/// One condition: `CM_QUAL_REGIONS!=VAL_NAS`, `CM_THEFULLVIN<=SAL??????9?779287`.
struct Term {
    of: String,
    test: Test,
    value: String,
}

impl Term {
    /// The conditions of one way; nothing where one of them cannot be read.
    fn all(way: &str) -> Option<Vec<Self>> {
        way.split('&').map(Self::read).collect()
    }

    fn read(text: &str) -> Option<Self> {
        const SIGNS: [(&str, Test); 6] = [
            ("!=", Test::IsNot),
            ("<=", Test::UpTo),
            (">=", Test::From),
            ("=", Test::Is),
            ("<", Test::Under),
            (">", Test::Over),
        ];
        let (of, rest) = text.split_at(text.find(['!', '<', '>', '='])?);
        let (test, value) = SIGNS
            .iter()
            .find_map(|(sign, test)| Some((*test, rest.strip_prefix(sign)?)))?;
        let (of, value) = (of.trim(), value.trim());
        (!of.is_empty() && !value.is_empty()).then(|| Self {
            of: of.to_string(),
            test,
            value: value.to_ascii_uppercase(),
        })
    }

    fn passes(&self, value: &str) -> bool {
        let order = by_places(value, &self.value);
        match self.test {
            Test::Is => fits(value.as_bytes(), self.value.as_bytes()),
            Test::IsNot => !fits(value.as_bytes(), self.value.as_bytes()),
            Test::Under => order.is_lt(),
            Test::UpTo => order.is_le(),
            Test::Over => order.is_gt(),
            Test::From => order.is_ge(),
        }
    }
}

/// `SALM*`, `SAJ??????E???????`: `*` is any text, `?` any one character.
fn fits(value: &[u8], pattern: &[u8]) -> bool {
    match pattern.split_first() {
        None => value.is_empty(),
        Some((b'*', rest)) => (0..=value.len()).any(|from| fits(&value[from..], rest)),
        Some((wanted, rest)) => value
            .split_first()
            .is_some_and(|(has, left)| (*wanted == b'?' || wanted == has) && fits(left, rest)),
    }
}

/// How the car's number stands to a limit of SDD's: what the limit has `?`
/// for is left out of both, and the rest is compared as text.
fn by_places(value: &str, limit: &str) -> Ordering {
    let mut rest = value.chars();
    let (mut has, mut asked) = (String::new(), String::new());
    for wanted in limit.chars() {
        let place = rest.next();
        if wanted != '?' {
            asked.push(wanted);
            has.extend(place);
        }
    }
    has.extend(rest);
    has.cmp(&asked)
}

// ----------------------------------------------------------- the complaints

/// SDD's list of complaints, each line with the one it stands under and
/// those that stand under it.
struct Tree {
    lines: Vec<Complaint>,
    places: HashMap<String, usize>,
    up: Vec<Option<usize>>,
    under: Vec<Vec<usize>>,
}

impl Tree {
    /// The loaded data's; nothing where it is of an edition without one.
    fn of(store: &KnowledgeStore) -> Option<Self> {
        let list = KnowledgeEntity {
            kind: EntityKind::DiagnosticCapability,
            id: COMPLAINT_LIST_ID.into(),
        };
        let lines = store
            .records_about(&list)
            .find_map(|record| stated::<ComplaintList>(record, COMPLAINT_LIST_CLAIM))?
            .items;
        let places: HashMap<String, usize> = lines
            .iter()
            .enumerate()
            .map(|(place, line)| (line.id.clone(), place))
            .collect();
        let up: Vec<Option<usize>> = lines
            .iter()
            .map(|line| places.get(line.up.as_ref()?).copied())
            .collect();
        let mut under = vec![Vec::new(); lines.len()];
        for (place, above) in up.iter().enumerate() {
            if let Some(above) = above {
                under[*above].push(place);
            }
        }
        Some(Self {
            lines,
            places,
            up,
            under,
        })
    }

    /// The line a rule names, and whether it asks that it be not chosen.
    fn named(&self, line: &str) -> Option<(usize, bool)> {
        let (line, turned) = match line.strip_prefix('!') {
            Some(line) => (line, true),
            None => (line, false),
        };
        Some((*self.places.get(line)?, turned))
    }

    /// The line a person chooses for this one: "not in the list" is the one
    /// above it.
    fn said_for(&self, place: usize) -> usize {
        match self.lines[place].rest {
            true => self.up[place].unwrap_or(place),
            false => place,
        }
    }

    /// What choosing a line chooses in SDD: all it stands under, and all
    /// that stands under it.
    fn mark(&self, place: usize, marked: &mut BTreeSet<usize>) {
        let mut above = self.up[place];
        while let Some(line) = above {
            marked.insert(line);
            above = self.up[line];
        }
        let mut left = vec![place];
        while let Some(line) = left.pop() {
            marked.insert(line);
            left.extend(&self.under[line]);
        }
    }

    fn marked(&self, place: usize) -> BTreeSet<usize> {
        let mut marked = BTreeSet::new();
        self.mark(place, &mut marked);
        marked
    }

    /// The heading of the screen's list a line belongs under.
    fn group(&self, place: usize) -> Option<usize> {
        let mut line = Some(place);
        while let Some(place) = line {
            if self.lines[place].group.is_some() {
                return Some(place);
            }
            line = self.up[place];
        }
        None
    }

    /// The general line of a heading: it speaks of all that stands under it.
    fn is_general(&self, place: usize) -> bool {
        self.lines[place].group.is_some() && !self.under[place].is_empty()
    }
}

// ---------------------------------------------------------------- the rules

#[derive(Default)]
struct Rules {
    advice: Vec<DiagnosticAdvice>,
    rules: Vec<Rule>,
}

/// A rule that this car does not fail.
struct Rule {
    advice: usize,
    weight: u8,
    /// Of each of its lists, the lines and whether they are to be not chosen.
    complaints: Vec<Vec<(usize, bool)>>,
    /// The car's codes it names; nothing where the car has not got them.
    codes: Option<BTreeSet<usize>>,
    names_a_code: bool,
    /// The qualifiers it hangs on, of which nothing is known.
    hangs_on: BTreeSet<String>,
}

impl Rule {
    /// The complaints chosen are ones it answers.
    fn answers(&self, marked: &BTreeSet<usize>) -> bool {
        self.complaints.iter().all(|list| {
            list.iter()
                .any(|(line, turned)| marked.contains(line) != *turned)
        })
    }

    /// The car's codes, of a rule that ties a code to a complaint.
    fn tied(&self) -> Option<&BTreeSet<usize>> {
        self.codes
            .as_ref()
            .filter(|_| self.names_a_code && !self.complaints.is_empty())
    }

    fn lines(&self) -> impl Iterator<Item = usize> + '_ {
        let lists = self.complaints.iter().flatten();
        lists.filter(|(_, turned)| !turned).map(|(line, _)| *line)
    }
}

// -------------------------------------------------------------- the answers

/// The complaints to choose from: those a rule of this car says something
/// to, or a page of ours, by the systems of the car, in SDD's order. SDD's list has a system in
/// several parts: here it is one group, where the first of them stands.
pub(crate) fn complaints(case: &Case) -> ComplaintChoice {
    let Some(tree) = Tree::of(case.store) else {
        return ComplaintChoice::default();
    };
    let Rules { rules, .. } = case.rules(&tree);
    let named: BTreeSet<usize> = rules
        .iter()
        .flat_map(Rule::lines)
        .chain(case.our_lines(&tree).map(|(line, _)| line))
        .map(|line| tree.said_for(line))
        .collect();
    let mut by_code: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for rule in &rules {
        if let Some(codes) = rule.tied() {
            for line in rule.lines() {
                by_code
                    .entry(tree.said_for(line))
                    .or_default()
                    .extend(codes);
            }
        }
    }
    // A general line says less than the lines under it: a code speaks of it
    // only where it speaks of nothing nearer.
    let nearer: BTreeSet<usize> = by_code
        .iter()
        .filter(|(line, _)| !tree.is_general(**line))
        .flat_map(|(_, codes)| codes)
        .copied()
        .collect();
    by_code.retain(|line, codes| !tree.is_general(*line) || !codes.is_subset(&nearer));

    let mut choice = ComplaintChoice::default();
    for (place, line) in tree.lines.iter().enumerate() {
        if line.phrase == Wording::default() || line.heading {
            continue;
        }
        let marked = tree.marked(place);
        // Its own rules, those of the general line it stands under, and those
        // of the lines under it: whichever of them there is answers it.
        let is_answered = named.contains(&place)
            || tree.up[place].is_some_and(|up| tree.is_general(up) && named.contains(&up))
            || tree.under[place].iter().any(|line| named.contains(line));
        let is_offered = is_answered
            && line.when.as_ref().map_or(true, |when| {
                case.offer(std::slice::from_ref(when)) != Offer::Fails
            });
        let Some(group) = tree.group(place).filter(|_| is_offered) else {
            continue;
        };
        let title = wording(tree.lines[group].group.as_ref());
        let there = choice.groups.iter().position(|one| one.title == title);
        let at = there.unwrap_or_else(|| {
            choice.groups.push(ComplaintGroup {
                title,
                complaints: Vec::new(),
            });
            choice.groups.len() - 1
        });
        let codes: BTreeSet<usize> = rules
            .iter()
            .filter(|rule| rule.answers(&marked))
            .flat_map(|rule| rule.tied().into_iter().flatten())
            .copied()
            .collect();
        choice.groups[at].complaints.push(ComplaintSummary {
            id: line.id.clone(),
            phrase: wording(Some(&line.phrase)),
            codes: numbers(&codes),
            by_code: by_code.contains_key(&place),
        });
    }
    choice
}

/// One thing to look at, while the rules that lead to it are gathered.
struct Row {
    advice: CauseAdvice,
    /// Known to be this car's, and then how heavy: a rule that hangs on what
    /// nobody has said does not outweigh one that holds.
    weight: (bool, u8),
    codes: BTreeSet<usize>,
    hangs_on: BTreeSet<String>,
}

/// What to look at because of the complaints chosen, the likeliest first.
pub(crate) fn causes(case: &Case, chosen: &[String], own: &Own) -> CauseList {
    let mut list = CauseList::default();
    let Some(tree) = Tree::of(case.store) else {
        return list;
    };
    let mut marked = BTreeSet::new();
    for line in chosen.iter().filter_map(|line| tree.places.get(line)) {
        tree.mark(tree.said_for(*line), &mut marked);
    }
    if marked.is_empty() {
        return list;
    }
    let Rules { advice, rules } = case.rules(&tree);
    let concerned: BTreeSet<usize> = rules
        .iter()
        .filter(|rule| rule.answers(&marked))
        .flat_map(|rule| rule.tied().into_iter().flatten())
        .copied()
        .collect();

    let mut places: HashMap<usize, Place> = HashMap::new();
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    let mut waiting: BTreeSet<String> = BTreeSet::new();
    let mut not_done: BTreeMap<String, (u8, CauseNotDone)> = BTreeMap::new();
    for rule in &rules {
        let Some(codes) = &rule.codes else {
            continue;
        };
        // A rule of codes alone is SDD's word on the codes, whatever the
        // complaint: it is said with the complaints they concern.
        let codes: BTreeSet<usize> = match rule.complaints.is_empty() {
            true => codes & &concerned,
            false if rule.answers(&marked) => codes.clone(),
            false => continue,
        };
        if rule.complaints.is_empty() && codes.is_empty() {
            continue;
        }
        let place = places
            .entry(rule.advice)
            .or_insert_with(|| place_of(&advice[rule.advice], own));
        let (key, said) = match place {
            Place::Nowhere => continue,
            Place::Waits(key) => {
                waiting.insert(key.clone());
                continue;
            }
            Place::NotHere(one) => {
                // Of another engine's nothing is said until the engine is.
                if !case.waits_for_the_engine(&rule.hangs_on) {
                    let known = not_done
                        .entry(format!("{:?} {}", one.kind, one.title.ukr))
                        .or_insert_with(|| (rule.weight, one.clone()));
                    known.0 = known.0.max(rule.weight);
                }
                continue;
            }
            Place::Here(key, said) => (key, said),
        };
        if case.waits_for_the_engine(&rule.hangs_on) {
            waiting.insert(key.clone());
            continue;
        }
        let weight = (rule.hangs_on.is_empty(), rule.weight);
        let row = rows.entry(key.clone()).or_insert_with(|| Row {
            advice: said.as_ref().clone(),
            weight,
            codes: BTreeSet::new(),
            hangs_on: rule.hangs_on.clone(),
        });
        row.codes.extend(codes);
        if weight > row.weight {
            row.weight = weight;
            row.hangs_on = rule.hangs_on.clone();
        }
    }
    waiting.retain(|key| !rows.contains_key(key));

    let mut rows: Vec<Row> = rows.into_values().collect();
    rows.sort_by_key(|row| Reverse(row.weight.1));
    for row in rows {
        list.by_configuration |= case.car.waits_for_configuration(&row.hangs_on);
        list.advice.push(CauseAdvice {
            turn: turn_of(row.weight.1),
            codes: numbers(&row.codes),
            ..row.advice
        });
    }
    // SDD gives every code of the complaint a row of its own. Here a code has
    // one where it brought nothing else to look at first: what it means is
    // then what there is to go by.
    let first = list
        .advice
        .iter()
        .take_while(|advice| advice.turn == CauseTurn::First)
        .count();
    let brought: BTreeSet<u32> = list.advice[..first]
        .iter()
        .flat_map(|advice| advice.codes.iter().copied())
        .collect();
    list.codes = numbers(&concerned);
    let alone = list.codes.iter().filter(|code| !brought.contains(code));
    let alone: Vec<CauseAdvice> = alone
        .map(|code| CauseAdvice {
            codes: vec![*code],
            ..plain(CauseKind::Code)
        })
        .collect();
    list.advice.splice(first..first, alone);
    // What the car itself can say to it comes before all of them.
    let mut ours: Vec<CheckPage> = Vec::new();
    for (line, page) in case.our_lines(&tree) {
        if marked.contains(&line) && !ours.contains(&page) {
            ours.push(page);
        }
    }
    let ours = ours.into_iter().map(|page| CauseAdvice {
        page: Some(page),
        ..plain(CauseKind::Check)
    });
    list.advice.splice(0..0, ours);

    let mut not_done: Vec<(u8, CauseNotDone)> = not_done.into_values().collect();
    not_done.sort_by_key(|(weight, _)| Reverse(*weight));
    list.not_done = not_done.into_iter().map(|(_, one)| one).collect();
    list.waiting_for_engine = u32::try_from(waiting.len()).unwrap_or(u32::MAX);
    list
}

/// Where an advice of SDD's stands in this product.
enum Place {
    /// A row of the list, and what it is one with where two advices are.
    Here(String, Box<CauseAdvice>),
    /// A procedure the engine decides, which is not stated.
    Waits(String),
    /// Something SDD would do, and this product does not.
    NotHere(CauseNotDone),
    /// It ties codes to complaints, and says nothing to look at.
    Nowhere,
}

fn place_of(found: &DiagnosticAdvice, own: &Own) -> Place {
    let Own {
        procedures: own,
        self_test,
        has,
    } = own;
    let document = |kind: CauseKind, number: Option<String>| {
        let title = wording(Some(&found.title));
        // Two rules may call one part by two names that are one in words.
        let key = match &number {
            Some(number) => format!("{kind:?} {number}"),
            None => format!("{kind:?} {}", title.ukr.to_lowercase()),
        };
        let said = CauseAdvice {
            title: Some(title),
            number,
            ..plain(kind)
        };
        Place::Here(key, Box::new(said))
    };
    match found.kind {
        AdviceKind::Codes => Place::Nowhere,
        AdviceKind::Check => document(CauseKind::Check, None),
        AdviceKind::Bulletin | AdviceKind::Message => {
            document(CauseKind::Bulletin, document_number(&found.number))
        }
        AdviceKind::Help => document(
            CauseKind::Guide,
            document_number(&found.number).filter(|number| number.starts_with("SSM")),
        ),
        AdviceKind::Service | AdviceKind::Function | AdviceKind::Tool | AdviceKind::Programming => {
            if let Some(procedure) = own
                .items
                .get(&found.number)
                .and_then(|place| own.list.procedures.get(*place))
            {
                let said = CauseAdvice {
                    title: Some(procedure.title.clone()),
                    procedure: Some(procedure.id.clone()),
                    protected: is_protected(&procedure.steps),
                    ..plain(CauseKind::Service)
                };
                return Place::Here(procedure.id.clone(), Box::new(said));
            }
            if own.waiting_items.contains(&found.number) {
                return Place::Waits(found.number.clone());
            }
            let page = CHECK_PAGES
                .iter()
                .find(|(number, page)| *number == found.number && has(*page));
            if let Some((number, page)) = page {
                let said = CauseAdvice {
                    title: Some(wording(Some(&found.title))),
                    page: Some(*page),
                    ..plain(CauseKind::Check)
                };
                return Place::Here(format!("{:?} {number}", said.kind), Box::new(said));
            }
            let number = found.number.strip_prefix(SELF_TEST);
            let test = number
                .and_then(|number| number.rsplit_once('_'))
                .and_then(|(module, routine)| self_test(module, routine));
            match test {
                Some(test) => Place::Here(
                    format!("{SELF_TEST}{} {}", test.ecu_family, test.test_id),
                    Box::new(CauseAdvice {
                        self_test: Some(test),
                        ..plain(CauseKind::SelfTest)
                    }),
                ),
                None => Place::NotHere(CauseNotDone {
                    kind: match number {
                        Some(_) => CauseKind::SelfTest,
                        None => CauseKind::Service,
                    },
                    title: wording(Some(&found.title)),
                }),
            }
        }
    }
}

/// A module is unlocked for one of the steps, or of those of a choice.
fn is_protected(steps: &[ProcedureStepSummary]) -> bool {
    steps.iter().any(|step| {
        step.protected
            || step
                .options
                .iter()
                .any(|option| is_protected(&option.steps))
    })
}

/// The number the maker's service finds a document by: SDD marks those of
/// the American market with letters of its own, and has drawings of its own
/// that nobody else numbers.
fn document_number(number: &str) -> Option<String> {
    let number = number.strip_prefix("NA_").unwrap_or(number);
    (!number.contains('_')).then(|| number.to_string())
}

fn turn_of(weight: u8) -> CauseTurn {
    match weight {
        FIRST_FROM.. => CauseTurn::First,
        NEXT_FROM.. => CauseTurn::Next,
        _ => CauseTurn::General,
    }
}

fn plain(kind: CauseKind) -> CauseAdvice {
    CauseAdvice {
        kind,
        turn: CauseTurn::First,
        title: None,
        number: None,
        codes: Vec::new(),
        procedure: None,
        self_test: None,
        page: None,
        protected: false,
    }
}

fn numbers(places: &BTreeSet<usize>) -> Vec<u32> {
    places
        .iter()
        .filter_map(|place| u32::try_from(*place).ok())
        .collect()
}

/// The words of the library; a name nobody has written in a language yet is
/// SDD's own English.
pub(crate) fn wording(words: Option<&Wording>) -> ProcedureWording {
    let words = words.cloned().unwrap_or_default();
    let or_english = |text: String| match text.is_empty() {
        true => words.eng.clone(),
        false => text,
    };
    ProcedureWording {
        rus: or_english(words.rus.clone()),
        ukr: or_english(words.ukr.clone()),
        eng: words.eng,
    }
}

/// What a record states under this claim, where it can be read.
pub(crate) fn stated<T: DeserializeOwned>(record: &KnowledgeRecord, claim: &str) -> Option<T> {
    match (&record.key, &record.value) {
        (ClaimKey::Custom { name }, KnowledgeValue::Text { value }) if name == claim => {
            serde_json::from_str(value).ok()
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
