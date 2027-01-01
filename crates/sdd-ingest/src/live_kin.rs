//! What the nearest kin of a module know beyond its own list (`ADR-0064`).
//!
//! SDD lists what it draws live of a module car by car, and says nothing of
//! what else the module would answer. The same module in another car is its
//! kin where most of the two lists is the same: what the kin's list has and
//! this one has not is worth asking the module once. A number is taken only
//! where it has one length, and each of its values one place and one name, in
//! every car that lists it, so that what comes back is read as SDD reads it
//! everywhere. What it holds is the word of a car with the same engine, where
//! one has it, kin or not: an eight is not told of by a six.

use crate::live_list::{identifier, Gathered, GatheredModule, GatheredPlace, GatheredValue};
use crate::routine_profile::{ENGINE_QUALIFIER, ENGINE_SUB_TYPE_QUALIFIER};
use knowledge::KnowledgeError;
use std::collections::{BTreeMap, BTreeSet};

const YEAR_QUALIFIER: &str = "CM_YEAR_BREAKPOINT";
/// What the cars of a module are told apart by here, the widest first. What a
/// car is fitted with is the module's own to say.
const TOLD_APART_BY: [&str; 3] = [YEAR_QUALIFIER, ENGINE_QUALIFIER, ENGINE_SUB_TYPE_QUALIFIER];
/// A car by these: each where it is named.
type Car<'a> = [Option<&'a str>; 3];

/// Two lists are of kin where more than so many of a hundred numbers of each
/// stand in the other.
const IN_COMMON: usize = 60;

/// What the kin of each module know beyond its list, by the programme and the
/// module.
#[derive(Clone, Debug, Default)]
pub struct LiveKin {
    known: BTreeMap<(String, String), Vec<Beyond>>,
}

/// One value the kin know, in the one place it has, and the cars it is for.
#[derive(Clone, Debug)]
pub(crate) struct Beyond {
    pub(crate) whose: String,
    pub(crate) value: GatheredValue,
    pub(crate) place: GatheredPlace,
}

impl LiveKin {
    /// Out of the lists of every programme, as they were gathered: the kin of
    /// one are sought among all.
    pub fn of<'a>(gathered: impl IntoIterator<Item = &'a str>) -> Result<Self, KnowledgeError> {
        let read = |text: &str| {
            serde_json::from_str(text).map_err(|error| KnowledgeError::Parse(error.to_string()))
        };
        let programmes: Vec<Gathered> = gathered.into_iter().map(read).collect::<Result<_, _>>()?;
        let mut modules: BTreeMap<&str, Vec<List>> = BTreeMap::new();
        let mut told: BTreeMap<(&str, u16), Told> = BTreeMap::new();
        for programme in &programmes {
            for (name, module) in &programme.modules {
                let lists = lists_of(programme, module)?;
                modules.entry(name).or_default().extend(lists);
                for value in &module.values {
                    for place in &value.at {
                        let number = identifier(&place.id)?;
                        told.entry((name, number)).or_default().hear(value, place);
                    }
                }
            }
        }
        let mut known = BTreeMap::new();
        for (module, lists) in &modules {
            let is_one = |number: &u16| told.get(&(*module, *number)).is_some_and(Told::is_one);
            let mut of_programmes: BTreeMap<&str, BTreeMap<Order, (Vec<String>, Stands)>> =
                BTreeMap::new();
            for list in lists {
                let of_programme = of_programmes.entry(list.programme).or_default();
                for (number, values) in list.beyond(lists, is_one) {
                    for stands in values {
                        let found = of_programme.entry(order_of(number, stands));
                        let (whose, _) = found.or_insert_with(|| (Vec::new(), stands));
                        whose.push(list.whose());
                    }
                }
            }
            for (programme, found) in of_programmes {
                let found = found.into_values().map(|(whose, (value, place))| Beyond {
                    whose: whose.join("|"),
                    value: value.clone(),
                    place: place.clone(),
                });
                known.insert((programme.into(), (*module).into()), found.collect());
            }
        }
        Ok(Self { known })
    }

    /// In the order of the answers.
    pub(crate) fn beyond(&self, programme: &str, module: &str) -> &[Beyond] {
        let of = (programme.to_string(), module.to_string());
        self.known.get(&of).map_or(&[], Vec::as_slice)
    }
}

/// The same engine first, its size with it, then the larger part in common.
type Nearness = (usize, f64);
/// A value, and where it stands.
type Stands<'a> = (&'a GatheredValue, &'a GatheredPlace);
/// The number, the byte, the bit and the name.
type Order<'a> = (u16, usize, u32, &'a str);

fn order_of<'a>(number: u16, (value, place): Stands<'a>) -> Order<'a> {
    let byte = place
        .bytes
        .split("..")
        .next()
        .and_then(|at| at.parse().ok());
    (number, byte.unwrap_or(0), place.shift, &value.name)
}

/// One car's list of a module.
struct List<'a> {
    programme: &'a str,
    car: Car<'a>,
    /// The narrower cars that have a list of their own beside this one, each
    /// by the first thing it is told apart by.
    others: BTreeSet<(usize, &'a str)>,
    numbers: BTreeMap<u16, BTreeMap<&'a str, Stands<'a>>>,
}

fn lists_of<'a>(
    programme: &'a Gathered,
    module: &'a GatheredModule,
) -> Result<Vec<List<'a>>, KnowledgeError> {
    let named: Vec<BTreeSet<Car>> = programme.cars.iter().map(|ways| cars_of(ways)).collect();
    let cars_at = |place: &GatheredPlace| named.get(place.cars).into_iter().flatten().copied();
    let places = || {
        let of_value = |value: &'a GatheredValue| value.at.iter().map(move |place| (value, place));
        module.values.iter().flat_map(of_value)
    };
    let cars: BTreeSet<Car> = places().flat_map(|(_, place)| cars_at(place)).collect();
    let list = |car: &Car<'a>| {
        let narrower = cars
            .iter()
            .filter(|other| *other != car && is_one_of(other, car));
        let first = |other: &Car<'a>| {
            let at = (0..car.len()).find(|at| car[*at].is_none() && other[*at].is_some())?;
            Some((at, other[at]?))
        };
        let mut numbers: BTreeMap<u16, BTreeMap<&str, Stands>> = BTreeMap::new();
        for (value, place) in places() {
            if cars_at(place).any(|wider| is_one_of(car, &wider)) {
                let number = numbers.entry(identifier(&place.id)?).or_default();
                number.insert(&value.name, (value, place));
            }
        }
        Ok(List {
            programme: &programme.programme,
            car: *car,
            others: narrower.filter_map(first).collect(),
            numbers,
        })
    };
    cars.iter().map(list).collect()
}

/// The cars a condition is for, by what they are told apart by here.
fn cars_of(ways: &str) -> BTreeSet<Car<'_>> {
    let car = |way| {
        let value = |by: &str| {
            let mut parts = str::split(way, '&').filter_map(|part| part.split_once('='));
            parts
                .find(|(asked, _)| *asked == by)
                .map(|(_, value)| value)
        };
        TOLD_APART_BY.map(value)
    };
    ways.split('|').map(car).collect()
}

fn is_one_of(car: &Car, wider: &Car) -> bool {
    let mut both = car.iter().zip(wider);
    both.all(|(its, named)| named.is_none() || its == named)
}

impl<'a> List<'a> {
    /// The cars it is for, in the words of SDD's menus.
    fn whose(&self) -> String {
        let named = TOLD_APART_BY.iter().zip(self.car);
        let named = named.filter_map(|(by, value)| Some(format!("{by}={}", value?)));
        let others = self.others.iter();
        let others = others.map(|(at, value)| format!("{}!={value}", TOLD_APART_BY[*at]));
        named.chain(others).collect::<Vec<_>>().join("&")
    }

    /// How near another list is, and whether the two are kin.
    fn nearness(&self, other: &Self) -> (Nearness, bool) {
        let [its, theirs] = [self, other].map(|list| list.numbers.len());
        let in_both = self.numbers.keys();
        let in_both = in_both
            .filter(|number| other.numbers.contains_key(number))
            .count();
        let is_most_of = |all: usize| in_both * 100 > all * IN_COMMON;
        let [_, engine, size] = self.car;
        let [_, their_engine, their_size] = other.car;
        let is_of_the_engine = engine == their_engine;
        let same =
            usize::from(is_of_the_engine) + usize::from(is_of_the_engine && size == their_size);
        let part = in_both as f64 / (its + theirs - in_both) as f64;
        ((same, part), is_most_of(its) && is_most_of(theirs))
    }

    /// The numbers its kin have and it has not, each as the nearest list that
    /// has it tells of it, less the values it has by the same name already and
    /// those of a part this engine has not.
    fn beyond(
        &self,
        lists: &[Self],
        is_one: impl Fn(&u16) -> bool,
    ) -> BTreeMap<u16, Vec<Stands<'a>>> {
        let named = self.numbers.values().flat_map(BTreeMap::keys);
        let named: BTreeSet<String> = named.map(|name| plain(name)).collect();
        let cylinders = self.car[1].and_then(cylinders_of);
        let is_new = |name: &str| {
            let name = plain(name);
            !named.contains(&name) && !cylinders.is_some_and(|all| is_of_a_larger(&name, all))
        };
        let is_another = |other: &&Self| (self.programme, self.car) != (other.programme, other.car);
        let others = lists.iter().filter(is_another);
        let mut near: Vec<_> = others.map(|other| (self.nearness(other), other)).collect();
        near.sort_by(|(((same, part), _), _), (((other, their), _), _)| {
            other.cmp(same).then(their.total_cmp(part))
        });
        let kin = near.iter().filter(|((_, is_kin), _)| *is_kin);
        let theirs = kin.flat_map(|(_, list)| list.numbers.keys());
        let asked = theirs.filter(|number| !self.numbers.contains_key(number) && is_one(number));
        let told = |number: &u16| {
            let mut all = near.iter().filter_map(|(_, list)| list.numbers.get(number));
            let values = all.next()?.iter().filter(|(name, _)| is_new(name));
            Some((*number, values.map(|(_, stands)| *stands).collect()))
        };
        asked
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter_map(told)
            .collect()
    }
}

/// How many cylinders an engine has, by SDD's name of it: `V6SC`, `I4DIESEL`.
/// Its `GTDI` is the petrol four.
fn cylinders_of(engine: &str) -> Option<u32> {
    if engine == "GTDI" {
        return Some(4);
    }
    let number = engine.strip_prefix(['V', 'I'])?;
    let end = number.find(|letter: char| !letter.is_ascii_digit());
    number[..end.unwrap_or(number.len())].parse().ok()
}

/// Whether a value is of a part an engine of so many cylinders has not: the
/// seventh cylinder of a six, the second bank of a four, which stands in one
/// line.
fn is_of_a_larger(plain_name: &str, cylinders: u32) -> bool {
    let words: Vec<&str> = plain_name.split(' ').collect();
    words
        .windows(2)
        .any(|pair| match (pair[0], pair[1].parse()) {
            ("cylinder", Ok(at)) => cylinders < at,
            ("bank", Ok(2_u32)) => cylinders < 6,
            _ => false,
        })
}

/// How one number is told in every list of a module that has it.
#[derive(Default)]
struct Told<'a> {
    lengths: BTreeSet<usize>,
    /// By the bits, what they are called.
    names: BTreeMap<(&'a str, &'a str, u32), BTreeSet<String>>,
    /// By the name, where it stands and how it is read.
    places: BTreeMap<&'a str, BTreeSet<(&'a str, &'a str, u32, &'a str)>>,
}

impl<'a> Told<'a> {
    fn hear(&mut self, value: &'a GatheredValue, place: &'a GatheredPlace) {
        let (bytes, mask, shift) = (&*place.bytes, &*place.mask, place.shift);
        self.lengths.insert(place.size);
        let names = self.names.entry((bytes, mask, shift)).or_default();
        names.insert(plain(&value.name));
        let places = self.places.entry(&value.name).or_default();
        places.insert((bytes, mask, shift, &place.scale));
    }

    fn is_one(&self) -> bool {
        self.lengths.len() == 1
            && self.names.values().all(|names| names.len() == 1)
            && self.places.values().all(|places| places.len() == 1)
    }
}

/// A name without what SDD writes it with in one car and not in another.
fn plain(name: &str) -> String {
    let words = name.split(|letter: char| !letter.is_ascii_alphanumeric());
    let words: Vec<String> = words
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    words.join(" ")
}
