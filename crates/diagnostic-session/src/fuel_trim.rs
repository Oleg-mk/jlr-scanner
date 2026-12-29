//! SDD's check of the mixture an engine burns, for the car in hand
//! (`ADR-0058`), and what may be wrong where it is off.
//!
//! Which cars have the check the menus of their model-years say, by the
//! engine and its capacity. What may be wrong SDD has under the four fault
//! codes of the mixture, for most of its engines; it says it of the code, and
//! not of where the mixture is off. A leak lets in as much air at idle as at
//! any speed, and weighs the most there; an engine short of fuel is short of
//! it where it burns the most. So the causes that fit the place go first.

use crate::check_records::{module_named, of_the_programme, parts};
use crate::conditions::{parse_ways, CarQualifiers, Offer};
use crate::{causes::wording, fault_causes};
use app_contracts::{HeldFaultCode, ProcedureWording};
use knowledge::{
    FuelTrimCheck, FuelTrimParts, KnowledgeStore, VehicleContext, FUEL_TRIM_CLAIM,
    FUEL_TRIM_PARTS_CLAIM, FUEL_TRIM_PARTS_ID,
};
pub use knowledge::{
    FuelTrimCode, FuelTrimGrid, FuelTrimKept, FuelTrimKind, FuelTrimLimit, FuelTrimMap,
    FuelTrimRange, FuelTrimReading, FuelTrimRevs, FuelTrimRole, FuelTrimRow, FuelTrimRunning,
    FuelTrimSide, FuelTrimTold, FuelTrimWhere,
};

/// The codes an engine keeps for a mixture that is off, by the row of
/// cylinders.
const CODES: [(FuelTrimSide, [&str; 2]); 2] = [
    (FuelTrimSide::Lean, ["P0171", "P0174"]),
    (FuelTrimSide::Rich, ["P0172", "P0175"]),
];

/// The check of one car, with the module that answers for it.
#[derive(Clone, Debug, PartialEq)]
pub struct CarFuelTrim {
    pub ecu_family: String,
    pub kind: FuelTrimKind,
    causes: Vec<knowledge::FuelTrimCauses>,
    /// What SDD says of each of the [`CODES`].
    of_the_codes: Vec<Vec<Vec<ProcedureWording>>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FuelTrimOffer {
    /// SDD has none for this engine.
    NoCheck,
    /// The library is of an edition from before the check: whether the car has
    /// one is not known.
    NotInData,
    /// Some of its engines have one: which it is, or its capacity, has to be
    /// said.
    EngineNotStated,
    Ready(Box<CarFuelTrim>),
}

pub(crate) fn of_car(
    store: &KnowledgeStore,
    context: &VehicleContext,
    car: &CarQualifiers,
) -> FuelTrimOffer {
    let its = parts(store, FUEL_TRIM_PARTS_ID, FUEL_TRIM_PARTS_CLAIM);
    let Some(FuelTrimParts { kinds, causes }) = its else {
        return FuelTrimOffer::NotInData;
    };
    let checks: Vec<FuelTrimCheck> = of_the_programme(store, context, FUEL_TRIM_CLAIM);
    let (mut its, mut waits) = (None, false);
    for check in checks {
        let ways = check.when.as_deref().map(parse_ways);
        // One whose conditions cannot be read holds for nobody.
        if ways.as_ref().is_some_and(Vec::is_empty) {
            continue;
        }
        match car.offer(&ways.unwrap_or_default()) {
            Offer::Holds => its = Some(check.kind),
            Offer::Open(on) => waits |= car.waits_for_the_engine(&on),
            Offer::Fails => {}
        }
    }
    let kind = its.and_then(|kind| kinds.into_iter().find(|one| one.id == kind));
    let Some(kind) = kind else {
        return match waits {
            true => FuelTrimOffer::EngineNotStated,
            false => FuelTrimOffer::NoCheck,
        };
    };
    let Some(ecu_family) = module_named(store, context, &kind.module) else {
        return FuelTrimOffer::NoCheck;
    };
    let of_the_codes = CODES.iter().map(|(_, codes)| {
        let held = codes.map(|code| HeldFaultCode {
            ecu_family: ecu_family.clone(),
            code: code.into(),
            status: None,
        });
        fault_causes::of_codes(store, context, &held)
    });
    FuelTrimOffer::Ready(Box::new(CarFuelTrim {
        of_the_codes: of_the_codes.collect(),
        ecu_family,
        kind,
        causes,
    }))
}

impl CarFuelTrim {
    /// What may be wrong where the mixture of these rows is off in this way
    /// and this place, the likeliest first; the rows from nought.
    ///
    /// Off both ways, or in both rows, it is what stands under all of their
    /// codes: a cause of one row alone does not explain the other. Where SDD
    /// names nothing of the kind this product's own list is said.
    pub fn causes(
        &self,
        sides: &[FuelTrimSide],
        rows: &[usize],
        place: FuelTrimWhere,
    ) -> Vec<ProcedureWording> {
        let of_this_place = |side: &FuelTrimSide| {
            let mut its = self.causes.iter();
            its.find(|one| (one.side, one.place) == (*side, place))
        };
        let own: Vec<_> = sides.iter().filter_map(of_this_place).collect();
        let codes = sides
            .iter()
            .flat_map(|side| rows.iter().map(|row| self.of_the_code(*side, *row)));
        let mut causes = common(&codes.collect::<Vec<_>>());
        if causes.is_empty() {
            let said = own.iter().map(|one| one.said.iter());
            let said: Vec<Vec<_>> = said
                .map(|its| its.map(|one| wording(Some(one))).collect())
                .collect();
            return common(&said.iter().map(Vec::as_slice).collect::<Vec<_>>());
        }
        let signs: Vec<&String> = own.iter().flat_map(|one| &one.signs).collect();
        causes.sort_by_key(|cause| {
            let said = cause.eng.to_lowercase();
            let sign = signs.iter().position(|sign| said.starts_with(*sign));
            sign.unwrap_or(signs.len())
        });
        causes
    }

    /// What SDD says of the code of this row, in its own order.
    fn of_the_code(&self, side: FuelTrimSide, row: usize) -> &[ProcedureWording] {
        let its = CODES.iter().position(|(one, _)| *one == side);
        its.and_then(|at| self.of_the_codes.get(at)?.get(row))
            .map_or(&[], Vec::as_slice)
    }
}

/// A number of the engine's memory: how much fuel is added there, in per cent,
/// and how many times that was learned.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kept {
    pub per_cent: Option<f64>,
    pub times: Option<f64>,
}

/// The numbers of every row of cylinders, by the load and those of one load by
/// the speed; nothing where an answer is missing, or too short for this map.
pub fn read_map<'a>(
    map: &FuelTrimMap,
    answer: impl Fn(u16) -> Option<&'a [u8]>,
) -> Option<Vec<Vec<Kept>>> {
    let places: Vec<_> = (0..map.loads)
        .flat_map(|load| (0..map.speeds).map(move |speed| (load, speed)))
        .collect();
    let told = |grid: &FuelTrimGrid, code: FuelTrimCode| -> Option<Vec<f64>> {
        let number = |(load, speed): &(u8, u8)| {
            let (identifier, at) = place_in(grid, *load, *speed)?;
            number(answer(identifier)?, at, code)
        };
        places.iter().map(number).collect()
    };
    let mut rows = Vec::new();
    for (at, grid) in map.rows.iter().enumerate() {
        let factors = told(grid, map.code)?;
        let times = match &map.learned {
            Some(learned) => Some(told(learned.rows.get(at)?, learned.code)?),
            None => None,
        };
        let kept = |(place, factor): (usize, &f64)| Kept {
            // Nought would be no fuel at all: nothing was written there.
            per_cent: (factor.is_finite() && *factor > 0.0)
                .then(|| tenths(factor / map.nought * 100.0 - 100.0)),
            times: times.as_ref().map(|its| its[place]),
        };
        rows.push(factors.iter().enumerate().map(kept).collect());
    }
    Some(rows)
}

/// From how many revs each of the speeds is, the lowest first: nothing for one
/// that is from rest and for those the car has not told, and no speeds where
/// the numbers are not parted by them.
pub fn read_speeds<'a>(
    map: &FuelTrimMap,
    answer: impl Fn(u16) -> Option<&'a [u8]>,
) -> Vec<Option<f64>> {
    let begin: Option<Vec<f64>> = match &map.revs {
        None => return Vec::new(),
        Some(FuelTrimRevs::Known(revs)) => Some(revs.clone()),
        Some(FuelTrimRevs::Told {
            identifier,
            at,
            count,
            code,
            scale,
        }) => answer(*identifier).and_then(|bytes| {
            let one = |place| number(bytes, usize::from(*at) + place * code.length(), *code);
            let its = (0..usize::from(*count)).map(one);
            its.map(|told| Some((told? * scale).round())).collect()
        }),
    };
    let begin = begin.unwrap_or_default();
    let untold = usize::from(map.speeds).saturating_sub(begin.len());
    let mut speeds = vec![None; untold];
    speeds.extend(begin.into_iter().map(Some));
    speeds
}

/// Which answer has the number of this load and speed, and where in it.
pub fn place_in(grid: &FuelTrimGrid, load: u8, speed: u8) -> Option<(u16, usize)> {
    let of_a_load = grid.identifiers.len() > 1;
    let identifier = grid.identifiers.get(match of_a_load {
        true => usize::from(load),
        false => 0,
    })?;
    let farther = usize::from(load) * usize::from(grid.by_load)
        + usize::from(speed) * usize::from(grid.by_speed);
    Some((*identifier, usize::from(grid.at) + farther))
}

fn number(answer: &[u8], at: usize, code: FuelTrimCode) -> Option<f64> {
    let bytes = answer.get(at..at + code.length())?;
    Some(match (code, bytes) {
        (FuelTrimCode::Float, [a, b, c, d]) => f64::from(f32::from_be_bytes([*a, *b, *c, *d])),
        _ => bytes
            .iter()
            .fold(0.0, |number, byte| number * 256.0 + f64::from(*byte)),
    })
}

/// To a tenth, as a person is shown it: the number judged is the number on the
/// screen, and nothing just under nought is left with a sign of its own.
pub fn tenths(number: f64) -> f64 {
    (number * 10.0).round() / 10.0 + 0.0
}

/// What stands in every one of the lists, as the first has it.
fn common(lists: &[&[ProcedureWording]]) -> Vec<ProcedureWording> {
    let Some((first, others)) = lists.split_first() else {
        return Vec::new();
    };
    let is_common = |one: &&ProcedureWording| others.iter().all(|list| list.contains(one));
    first.iter().filter(is_common).cloned().collect()
}
