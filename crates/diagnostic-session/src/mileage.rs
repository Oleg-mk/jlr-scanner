//! Which parameters are a car's mileage, and which only look like it
//! (ADR-0024).
//!
//! A car keeps its distance in dozens of modules, each counting for its own
//! reasons, and SDD names those parameters. Two kinds matter and one must be
//! kept out:
//!
//! * **Current** — the module's own running total. `Total distance` is
//!   declared for ninety-two module families; the instrument cluster adds
//!   `Odometer store`.
//! * **Event** — the odometer as it stood when something was recorded: a
//!   gearbox stall, a failed gear selection, a delayed park engagement, a
//!   CAN-signal timeout, the flight recorder. An incident stamped at a
//!   mileage the car has not reached is the sharpest reading of all.
//! * **Neither** — `Distance travelled since the malfunction indicator lamp
//!   was activated` and its kin. Those are legislated counters that reset
//!   with the codes; they say nothing about a car's life, and showing one as
//!   an odometer would earn every doubt that followed.
//!
//! The rule lives here, beside the catalogue that names the parameters, and
//! not in the shell that draws the table.

/// What a mileage-shaped parameter actually is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MileageKind {
    /// The module's own running total.
    Current,
    /// The odometer as it stood when something was recorded.
    Event,
}

/// The identifier an instrument cluster keeps its own odometer under.
pub const CLUSTER_ODOMETER: u16 = 0x61BB;

/// Whether a running total's count says that nothing is stored there.
///
/// SDD takes the cluster's odometer for empty when it reads all zeros or all
/// ones, and so does this (`ADR-0024`, amended 2026-12-19). All ones is the
/// largest count the three bytes of a running total hold, 16,777,215 km, and
/// no car's in any other module either; a zero there is left as it is, for a
/// module replaced by a new one counts from nothing.
pub fn nothing_stored(identifier: u16, count: u64) -> bool {
    count == 0xFF_FFFF || (identifier == CLUSTER_ODOMETER && count == 0)
}

/// The cluster's count with its three bytes taken from the other end.
///
/// SDD's index gives the record no order. But when SDD fills the store of a
/// newly fitted cluster from the count another module keeps, it turns the
/// first byte and the third round, on the 29 programme-years of 2010 and
/// later; with the older ones it reckons with the count as it stands. An
/// X152 of MY14 answered `DD 9D 00` where 26 modules answered `00 9D DD`
/// (`ADR-0024`, amended 2026-12-20).
pub fn turned_round(count: u64) -> u64 {
    ((count & 0xFF) << 16) | (count & 0xFF00) | ((count >> 16) & 0xFF)
}

/// Whether SDD's name for a parameter is a mileage, and of which kind.
pub fn mileage_kind(parameter: &str) -> Option<MileageKind> {
    let name = parameter.to_ascii_lowercase();
    // Excluded by name rather than by pattern: these are the legislated
    // counters, and they reset.
    if name.contains("since")
        || name.contains("trip")
        || name.contains("malfunction indicator")
        || name.contains("mil ")
    {
        return None;
    }
    let trimmed = name.trim();
    if trimmed == "total distance" || trimmed == "odometer store" || trimmed == "odometer" {
        return Some(MileageKind::Current);
    }
    // Anything else that names an odometer, or carries a total distance
    // inside a larger record, is a stamp from a moment in the car's life.
    if name.contains("odomet") || name.contains("total distance") {
        return Some(MileageKind::Event);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_store_is_not_a_mileage() {
        assert!(nothing_stored(CLUSTER_ODOMETER, 0));
        assert!(nothing_stored(CLUSTER_ODOMETER, 0xFF_FFFF));
        assert!(!nothing_stored(CLUSTER_ODOMETER, 150_134));
    }

    #[test]
    fn the_clusters_bytes_are_turned_round_and_back() {
        assert_eq!(turned_round(0xDD_9D00), 0x00_9DDD);
        assert_eq!(turned_round(0x00_9DDD), 0xDD_9D00);
        assert_eq!(turned_round(0x01_0001), 0x01_0001);
        // Another module's: all ones is nothing, a zero is a new module's.
        assert!(nothing_stored(0xDD01, 0xFF_FFFF));
        assert!(!nothing_stored(0xDD01, 0));
    }

    #[test]
    fn the_running_total_is_told_apart_from_a_stamp_and_from_a_counter() {
        // What ninety-two modules carry, and what the cluster adds.
        assert_eq!(mileage_kind("Total distance"), Some(MileageKind::Current));
        assert_eq!(mileage_kind("Odometer store"), Some(MileageKind::Current));

        // The odometer as it stood when something happened.
        assert_eq!(
            mileage_kind(
                "Gearbox stall event history  -  Odometer reading of last near stall event"
            ),
            Some(MileageKind::Event)
        );
        assert_eq!(
            mileage_kind("First CAN signal timeout event log  -  Total distance"),
            Some(MileageKind::Event)
        );
        assert_eq!(
            mileage_kind("Revised Jaguar flight recorder data  -  Odometer"),
            Some(MileageKind::Event)
        );
        assert_eq!(
            mileage_kind("Odometer reading of last failed drive gear selection"),
            Some(MileageKind::Event)
        );

        // The legislated counters, which reset with the codes.
        assert_eq!(
            mileage_kind("Distance travelled since the malfunction indicator lamp was activated"),
            None
        );
        assert_eq!(
            mileage_kind("Distance travelled while malfunction indicator activated"),
            None
        );
        assert_eq!(mileage_kind("Distance since codes cleared"), None);
        assert_eq!(mileage_kind("Trip distance"), None);

        // Everything else a module reads.
        assert_eq!(mileage_kind("Engine coolant temperature"), None);
        assert_eq!(mileage_kind("Vehicle speed"), None);
        assert_eq!(mileage_kind("Distance to empty"), None);
    }
}
