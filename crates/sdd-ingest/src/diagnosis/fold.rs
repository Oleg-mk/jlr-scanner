//! The rules of one advice drawn together.
//!
//! SDD writes a rule for every complaint and every code: one advice of a car
//! may have a hundred, alike in all but that. They are one way, with the
//! complaints and the codes it takes any of. Nothing is dropped on the way:
//! a rule that asks for a complaint alone does not swallow the one that asks
//! for the same complaint and a code, for the second also says that the code
//! has to do with the complaint.

use super::rules::{shortest, Atom, Rows};
use knowledge::AdviceWay;
use std::collections::{BTreeMap, BTreeSet};

/// More ways than this out of one rule is no rule anybody wrote.
const MOST_WAYS: usize = 512;

/// A rule with every list of it of one kind.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Plain {
    pub complaints: BTreeSet<BTreeSet<String>>,
    pub codes: BTreeSet<BTreeSet<String>>,
    pub when: BTreeSet<String>,
}

impl Plain {
    /// The complaint or the code of the car it is tied to.
    pub fn is_tied(&self) -> bool {
        !self.complaints.is_empty() || !self.codes.is_empty()
    }
}

/// A list that takes a complaint or a code is two rules, and one whose rows
/// ask for both together is a rule for each row.
pub(super) fn plain(terms: Vec<Rows>) -> Option<Vec<Plain>> {
    let mut ways = vec![Plain::default()];
    for rows in terms {
        let mut next = Vec::new();
        for choice in choices(shortest(rows)) {
            for way in &ways {
                let mut way = way.clone();
                way.complaints.extend(choice.complaints.iter().cloned());
                way.codes.extend(choice.codes.iter().cloned());
                way.when.extend(choice.when.iter().cloned());
                next.push(way);
            }
        }
        if next.len() > MOST_WAYS {
            return None;
        }
        ways = next;
    }
    for way in &mut ways {
        way.complaints = without_needless(std::mem::take(&mut way.complaints));
        way.codes = without_needless(std::mem::take(&mut way.codes));
    }
    ways.sort();
    ways.dedup();
    Some(ways)
}

/// What one term may come to.
fn choices(rows: Rows) -> Vec<Plain> {
    let (mut complaints, mut codes, mut conditions) =
        (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut out = Vec::new();
    for row in rows {
        let mut atoms = row.iter();
        match (atoms.next(), atoms.next()) {
            (Some(Atom::Complaint(id)), None) => {
                complaints.insert(id.clone());
            }
            (Some(Atom::Code(code)), None) => {
                codes.insert(code.clone());
            }
            _ => match only_conditions(&row) {
                Some(way) => {
                    conditions.insert(way);
                }
                None => {
                    let mut way = Plain::default();
                    for atom in row {
                        match atom {
                            Atom::Complaint(id) => {
                                way.complaints.insert(BTreeSet::from([id]));
                            }
                            Atom::Code(code) => {
                                way.codes.insert(BTreeSet::from([code]));
                            }
                            Atom::Condition(text) => {
                                way.when.insert(text);
                            }
                        }
                    }
                    out.push(way);
                }
            },
        }
    }
    if !complaints.is_empty() {
        out.push(Plain {
            complaints: BTreeSet::from([complaints]),
            ..Plain::default()
        });
    }
    if !codes.is_empty() {
        out.push(Plain {
            codes: BTreeSet::from([codes]),
            ..Plain::default()
        });
    }
    if !conditions.is_empty() {
        out.push(Plain {
            when: BTreeSet::from([conditions.into_iter().collect::<Vec<_>>().join("|")]),
            ..Plain::default()
        });
    }
    out
}

fn only_conditions(row: &BTreeSet<Atom>) -> Option<String> {
    row.iter()
        .map(|atom| match atom {
            Atom::Condition(text) => Some(text.as_str()),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
        .map(|texts| texts.join("&"))
}

/// Where a complaint of a shorter list is asked for, a longer one that holds
/// all of it adds nothing.
fn without_needless(lists: BTreeSet<BTreeSet<String>>) -> BTreeSet<BTreeSet<String>> {
    lists
        .iter()
        .filter(|list| {
            !lists
                .iter()
                .any(|other| other.len() < list.len() && other.is_subset(list))
        })
        .cloned()
        .collect()
}

/// The rules of one advice as few ways as they come to, the heaviest first.
pub(super) fn folded(rules: BTreeSet<(u8, Plain)>) -> Vec<AdviceWay> {
    type Pairs = BTreeMap<Option<String>, BTreeSet<Option<String>>>;
    let mut alike: BTreeMap<(u8, BTreeSet<String>), Pairs> = BTreeMap::new();
    let mut ways = Vec::new();
    for (weight, rule) in rules {
        if rule.complaints.len() > 1 || rule.codes.len() > 1 {
            ways.push(written(weight, &rule));
            continue;
        }
        let one = |lists: &BTreeSet<BTreeSet<String>>| -> Vec<Option<String>> {
            match lists.first() {
                Some(list) => list.iter().cloned().map(Some).collect(),
                None => vec![None],
            }
        };
        let codes = one(&rule.codes);
        let pairs = alike.entry((weight, rule.when.clone())).or_default();
        for complaint in one(&rule.complaints) {
            pairs
                .entry(complaint)
                .or_default()
                .extend(codes.iter().cloned());
        }
    }
    for ((weight, when), pairs) in alike {
        // Complaints that take the same codes are one list; no complaint and
        // no code are kinds of their own.
        let mut by_codes: BTreeMap<(bool, BTreeSet<String>), BTreeSet<String>> = BTreeMap::new();
        for (complaint, codes) in pairs {
            let stated: BTreeSet<String> = codes.iter().flatten().cloned().collect();
            let bare = codes.contains(&None);
            let mut add = |codes: BTreeSet<String>| {
                let list = by_codes.entry((complaint.is_some(), codes)).or_default();
                list.extend(complaint.clone());
            };
            if !stated.is_empty() {
                add(stated);
            }
            if bare {
                add(BTreeSet::new());
            }
        }
        for ((_, codes), complaints) in by_codes {
            let list = |set: BTreeSet<String>| {
                if set.is_empty() {
                    BTreeSet::new()
                } else {
                    BTreeSet::from([set])
                }
            };
            ways.push(written(
                weight,
                &Plain {
                    complaints: list(complaints),
                    codes: list(codes),
                    when: when.clone(),
                },
            ));
        }
    }
    ways.sort_by(|left, right| right.weight.cmp(&left.weight).then_with(|| left.cmp(right)));
    ways
}

fn written(weight: u8, rule: &Plain) -> AdviceWay {
    let lists = |lists: &BTreeSet<BTreeSet<String>>| {
        lists
            .iter()
            .map(|list| list.iter().cloned().collect())
            .collect()
    };
    AdviceWay {
        weight,
        complaints: lists(&rule.complaints),
        codes: lists(&rule.codes),
        when: rule.when.iter().cloned().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    fn rule(complaint: Option<&str>, code: Option<&str>) -> (u8, Plain) {
        let list = |item: Option<&str>| item.map(|item| set(&[item])).into_iter().collect();
        (
            80,
            Plain {
                complaints: list(complaint),
                codes: list(code),
                when: set(&["A=B"]),
            },
        )
    }

    #[test]
    fn rules_that_differ_in_the_complaint_or_the_code_are_one_way() {
        let ways = folded(BTreeSet::from([
            rule(Some("1"), Some("PCM P0001")),
            rule(Some("1"), Some("PCM P0002")),
            rule(Some("2"), Some("PCM P0001")),
            rule(Some("2"), Some("PCM P0002")),
            rule(Some("3"), Some("PCM P0001")),
        ]));
        assert_eq!(ways.len(), 2);
        assert_eq!(ways[0].complaints, [["1", "2"]]);
        assert_eq!(ways[0].codes, [["PCM P0001", "PCM P0002"]]);
        assert_eq!(ways[1].complaints, [["3"]]);
        assert_eq!(ways[1].codes, [["PCM P0001"]]);
    }

    #[test]
    fn a_rule_of_the_complaint_alone_stands_beside_the_one_with_a_code() {
        let ways = folded(BTreeSet::from([
            rule(Some("1"), None),
            rule(Some("1"), Some("PCM P0001")),
            rule(None, Some("PCM P0001")),
        ]));
        assert_eq!(ways.len(), 3);
        assert!(ways.iter().any(|way| way.codes.is_empty()));
        assert!(ways.iter().any(|way| way.complaints.is_empty()));
    }

    #[test]
    fn a_list_of_complaints_and_codes_is_a_rule_of_each() {
        let row = |atoms: &[Atom]| atoms.iter().cloned().collect::<BTreeSet<_>>();
        let complaint = |id: &str| Atom::Complaint(id.into());
        let code = |code: &str| Atom::Code(code.into());
        let ways = plain(vec![vec![
            row(&[complaint("1")]),
            row(&[complaint("2")]),
            row(&[code("PCM P0001")]),
            // Needless: the first row is enough.
            row(&[complaint("1"), code("PCM P0002")]),
            row(&[complaint("3"), code("PCM P0002")]),
        ]])
        .unwrap();
        assert_eq!(ways.len(), 3);
        assert!(ways.iter().any(
            |way| way.complaints == BTreeSet::from([set(&["1", "2"])]) && way.codes.is_empty()
        ));
        assert!(ways
            .iter()
            .any(|way| way.codes == BTreeSet::from([set(&["PCM P0001"])])
                && way.complaints.is_empty()));
        assert!(ways
            .iter()
            .any(|way| way.codes == BTreeSet::from([set(&["PCM P0002"])])
                && way.complaints == BTreeSet::from([set(&["3"])])));
    }
}
