//! What the numbers of an engine's mixture say (`ADR-0058`).
//!
//! A number is held against SDD's limits, and beyond them the engine adds fuel
//! or takes it away. Which row of cylinders that is, and at which end of the
//! engine's work - at idle, or under load and at speed - is this product's
//! own reading: SDD leaves it to the person who looks at the numbers.

use app_contracts::{
    FuelTrimFigure, FuelTrimFinding, FuelTrimMark, FuelTrimOff, FuelTrimPlace, FuelTrimRow,
    FuelTrimValue,
};
use diagnostic_session::fuel_trim::{tenths, FuelTrimLimit, FuelTrimRange, FuelTrimSide};
use std::cmp::Ordering;
use std::collections::BTreeSet;

/// What the numbers of a row are held against.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limits {
    pub learned: FuelTrimRange,
    /// Of what is done beside it at the moment.
    pub now: Option<FuelTrimRange>,
    /// As far from nought as this it is to be mended; none where anything
    /// beyond the limits is.
    pub repair: Option<f64>,
}

/// A number beyond its limits.
#[derive(Clone, Copy)]
struct Beyond {
    value: f64,
    limit: f64,
    is_of_now: bool,
}

impl Limits {
    fn beyond(&self, learned: Option<f64>, now: Option<f64>) -> Option<Beyond> {
        let beyond = |value: Option<f64>, range: Option<FuelTrimRange>, is_of_now: bool| {
            let (value, range) = (value?, range?);
            (!range.has(value)).then_some(Beyond {
                value,
                limit: match value < 0.0 {
                    true => range.min,
                    false => range.max,
                },
                is_of_now,
            })
        };
        beyond(learned, Some(self.learned), false).or_else(|| beyond(now, self.now, true))
    }

    /// The mark of a number that can be gone by.
    pub fn mark(&self, learned: Option<f64>, now: Option<f64>) -> FuelTrimMark {
        match (self.beyond(learned, now), self.repair) {
            (None, _) => FuelTrimMark::Good,
            (Some(its), Some(repair)) if its.value.abs() < repair => FuelTrimMark::Attention,
            (Some(_), _) => FuelTrimMark::Bad,
        }
    }
}

pub(crate) fn mark_of(limit: &FuelTrimLimit, value: f64) -> FuelTrimMark {
    match value.abs() {
        far if far < limit.usual => FuelTrimMark::Good,
        far if far < limit.repair => FuelTrimMark::Attention,
        _ => FuelTrimMark::Bad,
    }
}

/// The numbers of an engine, and by how much they are parted.
pub(crate) struct Numbers<'a> {
    pub rows: &'a [FuelTrimRow],
    pub loads: usize,
    pub speeds: usize,
    pub limits: Limits,
    /// How far the rows are from each other, and what is corrected after the
    /// catalyst.
    pub apart: Option<&'a FuelTrimFigure>,
    pub after: Option<&'a FuelTrimFigure>,
}

pub(crate) struct Said {
    pub finding: Option<FuelTrimFinding>,
    pub off: Option<FuelTrimOff>,
    /// Where to look for the cause: which way the mixture is off, in which
    /// rows, and in which place.
    pub sides: Vec<FuelTrimSide>,
    pub rows: Vec<usize>,
    pub place: FuelTrimPlace,
}

fn is_off(mark: FuelTrimMark) -> bool {
    matches!(mark, FuelTrimMark::Attention | FuelTrimMark::Bad)
}

fn is_judged(mark: FuelTrimMark) -> bool {
    is_off(mark) || mark == FuelTrimMark::Good
}

fn side_of(value: f64) -> FuelTrimSide {
    match value < 0.0 {
        true => FuelTrimSide::Rich,
        false => FuelTrimSide::Lean,
    }
}

impl Numbers<'_> {
    pub fn say(&self) -> Said {
        let has_off = |row: &FuelTrimRow| row.values.iter().any(|one| is_off(one.mark));
        let rows: Vec<usize> = (0..self.rows.len())
            .filter(|at| has_off(&self.rows[*at]))
            .collect();
        if !rows.is_empty() {
            return self.off(rows);
        }
        let all = || self.rows.iter().flat_map(|row| &row.values);
        let has = |mark: FuelTrimMark| all().any(|one| one.mark == mark);
        let is_told = all().any(|one| is_judged(one.mark));
        let is_off = |one: Option<&FuelTrimFigure>| one.is_some_and(|one| is_off(one.mark));
        let finding = if has(FuelTrimMark::Learning) || has(FuelTrimMark::NotLearned) || is_told {
            Some(match () {
                () if self.learns() => FuelTrimFinding::Learning,
                () if is_off(self.apart) => FuelTrimFinding::RowsApart,
                () if is_off(self.after) => FuelTrimFinding::AfterCatalyst,
                () => FuelTrimFinding::Good,
            })
        } else {
            has(FuelTrimMark::Silent).then_some(FuelTrimFinding::NotTold)
        };
        let mut said = Said {
            finding,
            off: None,
            sides: Vec::new(),
            rows: Vec::new(),
            place: FuelTrimPlace::Everywhere,
        };
        if finding == Some(FuelTrimFinding::RowsApart) {
            let row = self
                .apart
                .and_then(|one| one.row)
                .map(|row| usize::from(row) - 1);
            let farthest = row.and_then(|row| farthest_apart(self.rows).map(|at| (row, at)));
            if let Some((row, (_, at))) = farthest {
                let value = self.rows[row].values[at].learned.unwrap_or_default();
                said.sides.push(side_of(value));
                said.rows.push(row);
            }
        }
        said
    }

    /// The mixture of these rows is off.
    fn off(&self, rows: Vec<usize>) -> Said {
        let values = || rows.iter().flat_map(|at| &self.rows[*at].values);
        let beyond: Vec<(Beyond, FuelTrimMark)> = values()
            .filter(|one| is_off(one.mark))
            .filter_map(|one| Some((self.limits.beyond(one.learned, one.now)?, one.mark)))
            .collect();
        let sides: BTreeSet<_> = beyond.iter().map(|(one, _)| side_of(one.value)).collect();
        let farther = |one: &&(Beyond, _), other: &&(Beyond, _)| {
            let far = |one: &Beyond| one.value / one.limit;
            far(&one.0).total_cmp(&far(&other.0))
        };
        let (place, is_good_elsewhere) = self.place(&rows);
        let worst = beyond
            .iter()
            .max_by(farther)
            .map(|(worst, mark)| FuelTrimOff {
                mark: *mark,
                rows: rows.iter().map(|at| *at as u8 + 1).collect(),
                place,
                is_good_elsewhere,
                value: worst.value,
                limit: worst.limit,
                is_of_now: worst.is_of_now,
            });
        Said {
            finding: Some(match (sides.first(), sides.len()) {
                (Some(FuelTrimSide::Lean), 1) => FuelTrimFinding::Lean,
                (Some(FuelTrimSide::Rich), 1) => FuelTrimFinding::Rich,
                _ => FuelTrimFinding::LeanAndRich,
            }),
            off: worst,
            sides: sides.into_iter().collect(),
            rows,
            place,
        }
    }

    /// At which end of its work the engine is off in these rows, and whether
    /// it is as it should be at the other.
    fn place(&self, rows: &[usize]) -> (FuelTrimPlace, bool) {
        let ends = |is_it: fn(FuelTrimMark) -> bool| -> BTreeSet<Ordering> {
            let values = rows
                .iter()
                .flat_map(|at| self.rows[*at].values.iter().enumerate());
            let its = values.filter(|(_, one)| is_it(one.mark));
            its.map(|(at, _)| self.end_of(at)).collect()
        };
        let (off, good) = (ends(is_off), ends(|mark| mark == FuelTrimMark::Good));
        match (
            off.contains(&Ordering::Less),
            off.contains(&Ordering::Greater),
        ) {
            (true, false) => (FuelTrimPlace::Idle, good.contains(&Ordering::Greater)),
            (false, true) => (FuelTrimPlace::Load, good.contains(&Ordering::Less)),
            (true, true) if good.is_empty() => (FuelTrimPlace::Everywhere, false),
            _ => (FuelTrimPlace::Part, false),
        }
    }

    /// `Less` for a number of the lower loads and speeds, `Greater` where the
    /// load or the speed is of the higher ones, `Equal` in the very middle.
    fn end_of(&self, at: usize) -> Ordering {
        let end = |at: usize, count: usize| (2 * at).cmp(&(count - 1));
        let ends = [
            end(at / self.speeds, self.loads),
            end(at % self.speeds, self.speeds),
        ];
        let has = |end: Ordering| ends.contains(&end);
        match (has(Ordering::Greater), has(Ordering::Less)) {
            (true, _) => Ordering::Greater,
            (_, true) => Ordering::Less,
            _ => Ordering::Equal,
        }
    }

    /// A row has learned less than a quarter of its numbers; or nothing was
    /// ever added or taken away, as in a memory that has just been cleared.
    fn learns(&self) -> bool {
        let waits = |mark| matches!(mark, FuelTrimMark::Learning | FuelTrimMark::NotLearned);
        let too_few = |row: &FuelTrimRow| {
            let of = |is_it: &dyn Fn(FuelTrimMark) -> bool| {
                row.values.iter().filter(|one| is_it(one.mark)).count()
            };
            of(&waits) > 0 && of(&is_judged) * 4 < row.values.len()
        };
        let learned = || {
            let all = self.rows.iter().flat_map(|row| &row.values);
            all.filter_map(|one| one.learned)
        };
        let is_kept = self.limits.now.is_none();
        let is_blank = is_kept && learned().count() > 0 && learned().all(|one| one == 0.0);
        self.rows.iter().any(too_few) || is_blank
    }
}

/// How far two rows are from each other, and where, by the place in them:
/// where both are learned, and they are the farthest apart.
fn farthest_apart(rows: &[FuelTrimRow]) -> Option<(f64, usize)> {
    let [first, second] = rows else { return None };
    let learned = |one: &FuelTrimValue| one.learned.filter(|_| is_judged(one.mark));
    let pairs = first.values.iter().zip(&second.values).enumerate();
    pairs
        .filter_map(|(at, (one, other))| {
            let far = tenths((learned(one)? - learned(other)?).abs());
            Some((far, at))
        })
        .max_by(|(one, _), (other, _)| one.total_cmp(other))
}

pub(crate) fn apart(rows: &[FuelTrimRow], limit: &FuelTrimLimit) -> Option<FuelTrimFigure> {
    if rows.len() != 2 {
        return None;
    }
    let farthest = farthest_apart(rows);
    let far = |row: usize, at: usize| rows[row].values[at].learned.unwrap_or_default().abs();
    Some(FuelTrimFigure {
        mark: farthest.map_or(FuelTrimMark::Waiting, |(value, _)| mark_of(limit, value)),
        value: farthest.map(|(value, _)| value),
        usual: limit.usual,
        row: farthest.map(|(_, at)| 1 + u8::from(far(1, at) > far(0, at))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROM_MEMORY: Limits = Limits {
        learned: FuelTrimRange {
            min: -8.5,
            max: 8.5,
        },
        now: None,
        repair: Some(15.0),
    };
    const APART: FuelTrimLimit = FuelTrimLimit {
        usual: 3.0,
        repair: 5.0,
    };

    /// A row out of the memory: `None` for a number not learned.
    fn row(limits: &Limits, values: &[Option<f64>]) -> FuelTrimRow {
        let value = |learned: &Option<f64>| FuelTrimValue {
            mark: match learned {
                Some(_) => limits.mark(*learned, None),
                None => FuelTrimMark::NotLearned,
            },
            learned: *learned,
            now: None,
        };
        FuelTrimRow {
            cylinders: Vec::new(),
            values: values.iter().map(value).collect(),
        }
    }

    fn said(rows: &[&[Option<f64>]], speeds: usize) -> Said {
        let rows: Vec<_> = rows.iter().map(|one| row(&FROM_MEMORY, one)).collect();
        let apart = apart(&rows, &APART);
        Numbers {
            rows: &rows,
            loads: rows[0].values.len() / speeds,
            speeds,
            limits: FROM_MEMORY,
            apart: apart.as_ref(),
            after: None,
        }
        .say()
    }

    fn five(row: [f64; 5]) -> Vec<Option<f64>> {
        row.into_iter().map(Some).collect()
    }

    /// The place, whether it is good elsewhere, the number and the rows.
    type Off = (FuelTrimPlace, bool, f64, Vec<u8>);

    fn told(said: Said) -> (FuelTrimFinding, Option<Off>) {
        let off = said.off;
        let off = off.map(|one| (one.place, one.is_good_elsewhere, one.value, one.rows));
        (said.finding.unwrap(), off)
    }

    #[test]
    fn where_the_engine_is_off_says_where_to_look() {
        use FuelTrimFinding::{Lean, LeanAndRich, Rich};
        use FuelTrimPlace::{Everywhere, Idle, Load, Part};
        let good = five([1.0, 2.0, 1.0, 2.0, 1.0]);
        let one = |row: [f64; 5]| told(said(&[&good, &five(row)], 1));
        let off = |place, elsewhere, value| Some((place, elsewhere, value, vec![2]));
        assert_eq!(
            one([2.0, 3.0, 7.4, 12.5, 17.4]),
            (Lean, off(Load, true, 17.4))
        );
        assert_eq!(
            one([12.0, 9.0, 8.6, 3.0, 2.0]),
            (Lean, off(Idle, true, 12.0))
        );
        assert_eq!(
            one([-9.0, -9.1, -9.2, -9.3, -9.4]),
            (Rich, off(Everywhere, false, -9.4))
        );
        assert_eq!(
            one([9.0, 1.0, 1.0, 1.0, 9.5]),
            (Lean, off(Part, false, 9.5))
        );
        assert_eq!(
            one([1.0, 1.0, 9.0, 1.0, 1.0]),
            (Lean, off(Part, false, 9.0))
        );
        assert_eq!(
            one([9.0, 1.0, 1.0, 1.0, -9.5]),
            (LeanAndRich, off(Part, false, -9.5))
        );
        // By the speed too, and only as far as the numbers go.
        let mut field = vec![Some(1.0); 16];
        for (at, value) in [(0, 18.6), (1, 11.2), (4, 9.4)] {
            field[at] = Some(value);
        }
        let idle = |elsewhere| Some((Idle, elsewhere, 18.6, vec![1, 2]));
        assert_eq!(told(said(&[&field, &field], 4)), (Lean, idle(true)));
        for at in [2, 3, 6, 7].into_iter().chain(8..16) {
            field[at] = None;
        }
        assert_eq!(told(said(&[&field, &field], 4)), (Lean, idle(false)));
    }

    #[test]
    fn what_is_said_where_no_number_is_off() {
        let finding = |rows: &[&[Option<f64>]]| said(rows, 1).finding.unwrap();
        let good = five([1.0, 2.0, 1.0, 2.0, 1.0]);
        assert_eq!(finding(&[&good, &good]), FuelTrimFinding::Good);
        let few = [Some(1.0), None, None, None, None];
        assert_eq!(finding(&[&good, &few]), FuelTrimFinding::Learning);
        let blank = five([0.0; 5]);
        assert_eq!(finding(&[&blank, &blank]), FuelTrimFinding::Learning);
        // Off is off, however little the other row has learned.
        let lean = five([1.0, 1.0, 1.0, 9.0, 16.0]);
        assert_eq!(finding(&[&lean, &few]), FuelTrimFinding::Lean);

        let far = five([1.0, 2.0, 1.0, 6.5, 1.0]);
        let said = said(&[&good, &far], 1);
        assert_eq!(said.finding, Some(FuelTrimFinding::RowsApart));
        assert_eq!((said.sides, said.rows), (vec![FuelTrimSide::Lean], vec![1]));
    }
}
