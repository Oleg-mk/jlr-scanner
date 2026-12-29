//! The engine of the bench's car for SDD's check of its misfires
//! (`ADR-0056`), and what its module's monitors say (SAE J1979, service 06).
//!
//! A sound engine has missed nothing. One that misfires has a cylinder that
//! drops a spark every second or so for as long as it is asked, a neighbour
//! that dropped one, and a history of it over its last drives.

use app_contracts::VehicleContextInput;
use diagnostic_session::misfire::CylinderOffer;
use diagnostic_session::KnowledgeLibrary;
use obd_j1979::bench::{monitor_result_response, negative_response, support_response};
use obd_j1979::monitor::{
    FIRST_CYLINDER_MONITOR, LAST_CYLINDER_MONITOR, MISFIRES_NOW, MISFIRES_ON_AVERAGE,
};
use obd_j1979::support::is_support_item;
use std::time::Instant;

const SERVICE: u8 = 0x06;
/// Raw counts, one to a bit.
const COUNTS: u8 = 0x24;
/// An oxygen sensor's monitor and a catalyst's, as every module has them.
type Monitor = (u8, u8, u8, u16, u16, u16);
const OTHERS: [Monitor; 2] = [
    (0x01, 0x80, 0x0B, 0x01F4, 0x0000, 0x03E8),
    (0x21, 0x80, 0x0B, 0x02BC, 0x0000, 0x03E8),
];

/// The cylinder that misfires, the first of these the engine has.
const MISFIRING: [usize; 2] = [6, 3];
/// Its count when it is first asked for, how many it adds in a second, and
/// what it had on its last ten drives on average.
const BEFORE: f64 = 176.0;
const EVERY_SECOND: f64 = 1.3;
const ON_AVERAGE: u16 = 96;

pub(crate) struct Engine {
    /// The monitor of each cylinder.
    monitors: Vec<u8>,
    misfiring: Option<usize>,
    began: Option<Instant>,
}

impl Engine {
    /// The engine as SDD's list of cars has it. One the list has no cylinders
    /// for counts as many as the same engine of another year has, or as its
    /// name says: `V8NA`. None where the car's is not a petrol engine.
    pub fn of(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        misfires: bool,
    ) -> Option<Self> {
        let monitors = match library.cylinders(input) {
            CylinderOffer::Ready(cylinders) => cylinders.monitors,
            CylinderOffer::AskTheEngine(its) => its.elsewhere.map_or_else(
                || {
                    let mut name = input.powertrain.iter().flat_map(|name| name.chars());
                    let cylinders = name.find_map(|one| one.to_digit(10)).unwrap_or(8);
                    let every = FIRST_CYLINDER_MONITOR..=LAST_CYLINDER_MONITOR;
                    every.take(cylinders as usize).collect()
                },
                |cylinders| cylinders.monitors,
            ),
            _ => return None,
        };
        let misfiring = MISFIRING.into_iter().find(|one| *one <= monitors.len());
        Some(Self {
            misfiring: misfiring.filter(|_| misfires),
            monitors,
            began: None,
        })
    }

    /// The code its module keeps for the cylinder that misfires: P0301 to
    /// P0312.
    pub fn code(&self) -> Option<[u8; 3]> {
        let number = self.misfiring?;
        let tens = (number / 10 * 16 + number % 10) as u8;
        Some([0x03, tens, 0x00])
    }

    /// What its module says of the monitors asked for.
    pub fn answer(&mut self, asked: &[u8], now: Instant) -> Vec<u8> {
        let began = *self.began.get_or_insert(now);
        let since = now.duration_since(began).as_secs_f64();
        let counts = |number: usize| match self.misfiring {
            Some(one) if one == number => (ON_AVERAGE, (BEFORE + since * EVERY_SECOND) as u16),
            Some(one) if one == number + 1 => (0, 1),
            _ => (0, 0),
        };
        let cylinders: Vec<Monitor> = self
            .monitors
            .iter()
            .enumerate()
            .flat_map(|(place, monitor)| {
                let (average, count) = counts(place + 1);
                [(MISFIRES_ON_AVERAGE, average), (MISFIRES_NOW, count)]
                    .map(|(test, value)| (*monitor, test, COUNTS, value, 0, u16::MAX))
            })
            .collect();
        results(asked, &cylinders)
    }
}

/// Service 06 of a module with these monitors beside those every one has.
pub(crate) fn results(asked: &[u8], cylinders: &[Monitor]) -> Vec<u8> {
    let every = || OTHERS.iter().chain(cylinders);
    let mut payload = vec![SERVICE + 0x40];
    for one in asked {
        if is_support_item(*one) {
            // Each map says whether the next one exists.
            let next = one.checked_add(0x20);
            let has_more = |next: &u8| every().any(|(monitor, ..)| monitor > next);
            let mut supported: Vec<u8> = every()
                .map(|(monitor, ..)| *monitor)
                .filter(|monitor| monitor > one && next.map_or(true, |next| *monitor < next))
                .chain(next.filter(has_more))
                .collect();
            supported.dedup();
            payload.extend_from_slice(&support_response(SERVICE, *one, &supported)[1..]);
        } else {
            let its: Vec<Monitor> = every().filter(|(id, ..)| id == one).copied().collect();
            payload.extend_from_slice(&monitor_result_response(&its)[1..]);
        }
    }
    match payload.len() {
        1 => negative_response(SERVICE, 0x31),
        _ => payload,
    }
}
