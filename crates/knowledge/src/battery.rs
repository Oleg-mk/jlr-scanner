//! Which identifiers are the car's battery, and what each one is for
//! (ADR-0030).
//!
//! SDD's platform documents name, per module and per car, the identifiers
//! the battery monitor answers: how full the battery is, what it is doing
//! now, what it leaks while the car is parked, how it has aged, and what the
//! car remembers about it. They are ordinary `0x22` identifiers among
//! hundreds of others, so something has to say which of them are the
//! battery — and that something is a rule, not a word match: `Turbocharger
//! valve offset values` contains "charge" and is not a battery parameter.
//!
//! The rule is therefore a curated table of identifiers with the role each
//! plays, and a name check on top of it: an identifier is a battery
//! parameter only when the table holds it **and** the name the document
//! gives it on that module names the battery or the charging system. Neither
//! test alone is enough — the table alone would trust a number that means
//! something else on another module, and the name alone would let the
//! turbocharger in.
//!
//! The rule lives here, beside the records it classifies, and not in the
//! shell that draws the card. The precedent is `ADR-0024`'s mileage rule.
//!
//! SDD's name for a value is not always what the value is. JLR describes
//! most of them a second time, in the module's own document, and where the
//! two differ the description decides what the value is for and what it
//! counts in (ADR-0030, amended 2026-12-15). SDD's name stays the row's name
//! in every record.

use std::collections::BTreeMap;

/// What a battery parameter is for — the group it belongs to on the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BatteryRole {
    /// How full it is: state of charge, now and at its lowest.
    Charge,
    /// A voltage: the battery's own, or the generator's set point.
    Voltage,
    /// Current flowing in or out right now.
    Current,
    /// The battery's own temperature, as the monitor estimates it.
    Temperature,
    /// What the car draws while it is parked, and the relay box that
    /// governs it.
    Drain,
    /// How it has aged: cold cranking voltage and fault counters. Never a
    /// health percentage — SDD keeps none — and never ampere-hours: none of
    /// those the monitor counts is a measure of lost capacity.
    Health,
    /// What the car remembers: time in service, resets, cumulative charge
    /// and discharge, the two ampere-hour values, statistics, the odometer
    /// at the last shutdowns.
    History,
    /// What the battery is declared to be: type, and the settings that
    /// depend on it.
    Configuration,
    /// The traction battery of a hybrid, from its own module.
    Hybrid,
}

impl BatteryRole {
    /// A stable machine name; the interface words it in the user's language.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Charge => "CHARGE",
            Self::Voltage => "VOLTAGE",
            Self::Current => "CURRENT",
            Self::Temperature => "TEMPERATURE",
            Self::Drain => "DRAIN",
            Self::Health => "HEALTH",
            Self::History => "HISTORY",
            Self::Configuration => "CONFIGURATION",
            Self::Hybrid => "HYBRID",
        }
    }

    /// The order the groups are shown in: what a person asks first, first.
    pub const fn order(self) -> u8 {
        match self {
            Self::Charge => 0,
            Self::Voltage => 1,
            Self::Current => 2,
            Self::Temperature => 3,
            Self::Drain => 4,
            Self::Health => 5,
            Self::History => 6,
            Self::Configuration => 7,
            Self::Hybrid => 8,
        }
    }
}

/// The curated table: every identifier this product treats as the battery,
/// with the role it plays and whether it belongs on the card's face.
/// Measured from the 45 platform documents on 2026-09-12 (ADR-0030).
const BATTERY_IDENTIFIERS: &[(u16, BatteryRole, bool)] = &[
    // How full it is.
    (0x4028, BatteryRole::Charge, true), // estimated state of charge
    (0x4035, BatteryRole::Charge, false), // lowest estimated state of charge
    (0x41C3, BatteryRole::Charge, false), // lowest state of charge
    (0x41CD, BatteryRole::Charge, false), // state of charge, battery 2
    // Voltage and current.
    (0x402A, BatteryRole::Voltage, true), // vehicle battery voltage
    (0x0304, BatteryRole::Voltage, false), // generator/alternator set point
    (0x4090, BatteryRole::Current, true), // battery current
    (0x402B, BatteryRole::Current, true), // battery current, earlier cars
    (0x4029, BatteryRole::Temperature, true), // estimated temperature
    // What it leaks while parked.
    (0x4025, BatteryRole::Drain, true), // quiescent current, low range / 24 h
    (0x401D, BatteryRole::Drain, false), // quiescent current, previous 15 min
    (0x41D0, BatteryRole::Drain, false), // quiescent current, high range
    (0x40D7, BatteryRole::Drain, false), // quiescent current statistics
    (0x41E6, BatteryRole::Drain, false), // quiescent current statistics
    (0xEEBB, BatteryRole::Drain, false), // quiescent current statistics
    (0x41EF, BatteryRole::Drain, false), // relay box, relay 1 open events
    (0x41F3, BatteryRole::Drain, false), // relay box, relay 2 open events
    (0x41F4, BatteryRole::Drain, false), // relay box, relay 3 open events
    (0x41F5, BatteryRole::Drain, false), // relay box, relay 4 open events
    (0x41F6, BatteryRole::Drain, false), // relay box fault status
    (0x41F7, BatteryRole::Drain, false), // relay box recent events store
    (0x41F8, BatteryRole::Drain, false), // relay box status measured
    (0x41FB, BatteryRole::Drain, false), // relay box relay target status
    // How it has aged.
    (0x41EA, BatteryRole::Health, true), // cold cranking voltage at present SoC
    (0x40FC, BatteryRole::Health, false), // monitor sensor fault statistics
    (0x414D, BatteryRole::Health, false), // alternator fault counters
    (0x41DA, BatteryRole::Health, false), // dual battery system fault information
    // What the car remembers.
    (0x4027, BatteryRole::History, true), // time in service, days
    (0x4020, BatteryRole::History, true), // battery replacement / monitor resets
    (0x401E, BatteryRole::History, false), // cumulative charge, ignition on
    (0x4021, BatteryRole::History, false), // cumulative discharge, ignition on
    (0x4026, BatteryRole::History, false), // cumulative discharge, ignition off
    (0x401C, BatteryRole::History, false), // cumulative discharge after shutdown
    (0x409E, BatteryRole::History, false), // normalised cumulative discharge, total
    // SDD's name for the first is "Amp Hour Charge Loss", and it was taken
    // for wear until 2026-12-15; JLR describes it as "Battery Charge Input -
    // Pre PDI", the charge taken before the pre-delivery inspection. Of the
    // second the documents only repeat the name: what it is the lowest of is
    // not known, and it is not called wear.
    (0x402E, BatteryRole::History, false), // charge input before the inspection
    (0x4047, BatteryRole::History, false), // lowest calculated amp-hour value
    (0x422C, BatteryRole::History, false), // odometer at last five shutdowns
    (0x41E4, BatteryRole::History, false), // charge balance statistics
    (0x40A2, BatteryRole::History, false), // charge balance statistics counter
    (0x41E5, BatteryRole::History, false), // state of charge statistics
    (0x4094, BatteryRole::History, false), // state of charge statistics counter
    (0xEEB0, BatteryRole::History, false), // state of charge statistics
    (0xEEB1, BatteryRole::History, false), // charge statistics
    (0x414B, BatteryRole::History, false), // battery temperature time
    (0x414C, BatteryRole::History, false), // battery voltage statistics
    // What it is declared to be.
    (0x4058, BatteryRole::Configuration, false), // battery type
    (0xEF19, BatteryRole::Configuration, false), // battery type
    (0xEF14, BatteryRole::Configuration, false), // stop/start at charge mode
    (0xEF16, BatteryRole::Configuration, false), // monitor warning at engine off
    // The traction battery of a hybrid, on its own module.
    (0x4801, BatteryRole::Hybrid, true), // hybrid battery state of charge
    (0x4800, BatteryRole::Hybrid, true), // hybrid battery temperature
    (0x480D, BatteryRole::Hybrid, true), // hybrid battery pack voltage
    (0x4814, BatteryRole::Hybrid, false), // leakage resistance, contacts open
    (0x4815, BatteryRole::Hybrid, false), // charge power limits
    (0x4816, BatteryRole::Hybrid, false), // discharge power limits
    (0x4818, BatteryRole::Hybrid, false), // maintenance mode status
    (0x483E, BatteryRole::Hybrid, false), // variation in state of charge
    (0x483F, BatteryRole::Hybrid, false), // variation in voltage measurement
    (0x4840, BatteryRole::Hybrid, false), // minimum module voltage
    (0x4841, BatteryRole::Hybrid, false), // average module voltage
];

/// Words that make a name a battery or charging-system name. The check is
/// deliberately on the name SDD gives the identifier **on that module**, so
/// the same number meaning something else elsewhere is not admitted.
const BATTERY_WORDS: &[&str] = &[
    "batt",
    "charge",
    "charging",
    "discharg",
    "quies",
    "crank",
    "alternator",
    "generator",
    "amp hour",
    "amp_hr",
    "amp-hour",
    "contactor",
    "leakage",
    "relay box",
    "bms",
    "soc",
];

/// The role this identifier plays for the battery, or `None` when it is not
/// a battery parameter at all. Both tests must pass: the table holds the
/// identifier, and the name names the battery or the charging system.
pub fn battery_role(identifier: u16, parameter: &str) -> Option<BatteryRole> {
    let (_, role, _) = BATTERY_IDENTIFIERS
        .iter()
        .find(|(candidate, _, _)| *candidate == identifier)?;
    names_the_battery(parameter).then_some(*role)
}

/// Whether a reading belongs on the card's face rather than in its groups.
pub fn is_headline(identifier: u16) -> bool {
    BATTERY_IDENTIFIERS
        .iter()
        .any(|(candidate, _, headline)| *candidate == identifier && *headline)
}

/// How a car's own configuration says whether it has the sensor its battery
/// monitor measures with (ADR-0030, amended 2026-12-26): the parameter, by the
/// end of its name, for the documents that write it differ in the beginning,
/// and the option of each answer.
const SENSOR_PARAMETER: &str = "_BATTERY_MONITOR_SENSOR";
const WITH_SENSOR: &str = "BATTERY_MONITOR_SENSOR";
const WITHOUT_SENSOR: &str = "N_BATTERY_MONITOR_SENSOR";

/// Whether the car has the sensor its battery monitor measures with, by the
/// option each parameter of its own configuration holds. `None` where the
/// configuration does not say: 40 of the 47 programme-years whose
/// configuration SDD describes have the parameter.
pub fn has_battery_sensor(options: &BTreeMap<String, String>) -> Option<bool> {
    options
        .iter()
        .filter(|(parameter, _)| parameter.ends_with(SENSOR_PARAMETER))
        .find_map(|(_, option)| match option.as_str() {
            WITH_SENSOR => Some(true),
            WITHOUT_SENSOR => Some(false),
            _ => None,
        })
}

/// What the table holds beside the monitor's own values: the generator's set
/// point and its faults, the faults of a second battery, what the relay box
/// counts of itself, and the odometer at the last shutdowns.
const NOT_OF_THE_SENSOR: &[u16] = &[
    0x0304, 0x414D, 0x41DA, 0x41EF, 0x41F3, 0x41F4, 0x41F5, 0x41F6, 0x41F7, 0x41F8, 0x41FB, 0x422C,
];

/// Whether a battery value is one the monitor's sensor measures, or is counted
/// from what it measures. A car without the sensor may answer it all the
/// same: a Discovery 4 of 2010 gave a charge of 90 %, no current and a drain
/// of a raw zero, twelve minutes apart and the engine running (2026-12-24).
pub fn is_of_the_battery_sensor(identifier: u16) -> bool {
    !NOT_OF_THE_SENSOR.contains(&identifier)
        && BATTERY_IDENTIFIERS.iter().any(|(candidate, role, _)| {
            *candidate == identifier
                && !matches!(role, BatteryRole::Configuration | BatteryRole::Hybrid)
        })
}

/// Whether SDD's own name for a parameter names the battery or the charging
/// system.
pub fn names_the_battery(parameter: &str) -> bool {
    let name = parameter.to_ascii_lowercase();
    BATTERY_WORDS.iter().any(|word| name.contains(word))
}

/// Days, in the word of the modules' own documents.
pub const UNIT_DAY: &str = "Day";

/// Multiples of 90 ampere-hours: 12.3 in it is 12.3 times 90 A·h. The code is
/// ours, because the documents have none: they write one and the same count
/// under a per cent sign, under `Cn` and under nothing.
pub const UNIT_TIMES_90_AH: &str = "x90Ah";

/// The battery values whose unit the library's record leaves out, or gives
/// otherwise than JLR describes the value (ADR-0030, amended 2026-12-15): the
/// identifier, the unit as described, and the recorded units it replaces. A
/// unit recorded as anything else stands: a document read later is not
/// overruled by a table written before it.
///
/// - `0x4027` is in days in the unit field of all 58 module documents that
///   hold it. The library's record is the DID formatting document's, which
///   gives it `int`, SDD's word for no unit.
/// - The four counters are `(AH/90)` in the words of all 57 that hold them.
///   Their unit field says `%` in 34 of those, `Cn` in 22 and nothing in one,
///   at the same step in all three; a per cent of 90 A·h would be a hundredth
///   of what the words say. `Cn`, the nominal capacity, agrees with the
///   words: JLR's only other use of it runs from 0 to 1. No car has decided
///   between the two yet.
const DESCRIBED_UNITS: &[(u16, &str, &[&str])] = &[
    (0x4027, UNIT_DAY, &["int"]),
    (0x401C, UNIT_TIMES_90_AH, &["pct", "Cn"]),
    (0x401E, UNIT_TIMES_90_AH, &["pct", "Cn"]),
    (0x4021, UNIT_TIMES_90_AH, &["pct", "Cn"]),
    (0x4026, UNIT_TIMES_90_AH, &["pct", "Cn"]),
];

/// The unit a battery value counts in: the one JLR describes it in where the
/// record states none or one the table above replaces, the recorded one
/// otherwise. A parameter that is not the battery's keeps its record's unit,
/// whatever its number.
pub fn battery_unit<'a>(
    identifier: u16,
    parameter: &str,
    recorded: Option<&'a str>,
) -> Option<&'a str> {
    let described = DESCRIBED_UNITS
        .iter()
        .find(|(candidate, _, _)| *candidate == identifier)
        .filter(|_| battery_role(identifier, parameter).is_some());
    match (described, recorded) {
        (Some((_, unit, _)), None) => Some(unit),
        (Some((_, unit, replaced)), Some(recorded)) if replaced.contains(&recorded) => Some(unit),
        _ => recorded,
    }
}

/// SDD's own battery-voltage bands, from the battery monitor's configuration
/// (`BatteryMonitor.ini`), in millivolts. They are a fact about SDD and not
/// a measurement of any battery: this product shows them as SDD's, named as
/// SDD's, and derives no verdict of its own from them. The overlap between
/// the bands is SDD's own.
pub const SDD_VOLTAGE_LOW_MAX_MV: u32 = 11_600;
pub const SDD_VOLTAGE_MEDIUM_MIN_MV: u32 = 11_500;
pub const SDD_VOLTAGE_MEDIUM_MAX_MV: u32 = 13_000;
pub const SDD_VOLTAGE_HIGH_MIN_MV: u32 = 12_800;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_battery_monitor_dataset_is_admitted_by_identifier_and_by_name() {
        assert_eq!(
            battery_role(0x4028, "Vehicle Battery Estimated State of Charge"),
            Some(BatteryRole::Charge)
        );
        assert_eq!(
            battery_role(0x4029, "Vehicle Battery Temperature - Estimated"),
            Some(BatteryRole::Temperature)
        );
        assert_eq!(
            battery_role(
                0x4025,
                "Average Vehicle Quiesent Current - Previous 24 Hours (mA)"
            ),
            Some(BatteryRole::Drain)
        );
        assert_eq!(
            battery_role(
                0x41EA,
                "Estimated Cold Cranking Voltage At Present State Of Charge"
            ),
            Some(BatteryRole::Health)
        );
        assert_eq!(
            battery_role(0x4020, "Number of Vehicle Battery Monitor Resets"),
            Some(BatteryRole::History)
        );
        assert_eq!(
            battery_role(0x4801, "Hybrid Battery State of Charge"),
            Some(BatteryRole::Hybrid)
        );
        // SDD's own spelling of maintenance is its own; the identifier and
        // the word "battery" are what admit it.
        assert_eq!(
            battery_role(0x4818, "Battery Maintanence Mode Status"),
            Some(BatteryRole::Hybrid)
        );
    }

    /// ADR-0030, amended 2026-12-26: the car's own configuration says whether
    /// it has the sensor, under either of the names SDD gives the parameter,
    /// and nothing that only resembles it says so.
    #[test]
    fn the_configuration_says_whether_the_car_has_the_battery_sensor() {
        let said = |parameter: &str, option: &str| {
            has_battery_sensor(&BTreeMap::from([(parameter.into(), option.into())]))
        };
        for parameter in [
            "PARAM_EUCD_CCF_BATTERY_MONITOR_SENSOR",
            "PARAM_CCF_EUCD_BATTERY_MONITOR_SENSOR",
        ] {
            assert_eq!(said(parameter, "N_BATTERY_MONITOR_SENSOR"), Some(false));
            assert_eq!(said(parameter, "BATTERY_MONITOR_SENSOR"), Some(true));
            assert_eq!(said(parameter, "UNDEF"), None);
        }
        assert_eq!(
            said(
                "PARAM_CCF_BATTERY_MONITOR_SYSTEM_RESERVED",
                "N_BATTERY_MONITOR_SENSOR"
            ),
            None
        );
        for identifier in [0x4028, 0x402A, 0x4090, 0x4025, 0x4027, 0x4020] {
            assert!(is_of_the_battery_sensor(identifier), "0x{identifier:04X}");
        }
        for identifier in [0x4058, 0x0304, 0x41F5, 0x4801, 0x1945] {
            assert!(!is_of_the_battery_sensor(identifier), "0x{identifier:04X}");
        }
    }

    /// ADR-0030, amended 2026-12-15: `0x402E` is the charge taken before the
    /// car's pre-delivery inspection, whatever SDD titles it, and what
    /// `0x4047` is the lowest of is not known. Neither tells anyone that a
    /// battery is worn, so neither stands among the signs of ageing - nor
    /// does any other count of ampere-hours.
    #[test]
    fn ampere_hours_are_history_and_never_a_sign_of_ageing() {
        for (identifier, name) in [
            (0x402E, "Vehicle Battery - Amp Hour Charge Loss"),
            (0x4047, "Vehicle Battery - Lowest Calculated Amp Hour Value"),
            (0x401E, "Cumulative Battery Charge - Ignition On"),
            (0x4021, "Cumulative Battery Discharge - Ignition On"),
            (
                0x4026,
                "Cumulative Battery Discharge - Ignition Off, Vehicle Not Shut Down",
            ),
            (
                0x401C,
                "Cumulative Battery Discharge - Ignition Off, Vehicle Shut Down",
            ),
        ] {
            assert_eq!(
                battery_role(identifier, name),
                Some(BatteryRole::History),
                "0x{identifier:04X} {name}"
            );
            assert!(!is_headline(identifier), "0x{identifier:04X}");
        }
        // What is left there: the voltage it would crank with, and faults.
        let ageing: Vec<u16> = BATTERY_IDENTIFIERS
            .iter()
            .filter(|(_, role, _)| *role == BatteryRole::Health)
            .map(|(identifier, _, _)| *identifier)
            .collect();
        assert_eq!(ageing, [0x41EA, 0x40FC, 0x414D, 0x41DA]);
    }

    /// The same amendment: a value counts in what JLR describes it in, where
    /// the record the library carries says nothing or says otherwise.
    #[test]
    fn a_battery_value_counts_in_what_jlr_describes_it_in() {
        // The formatting document's `int` is SDD's word for no unit.
        let days = "Vehicle battery  -  Time in service";
        assert_eq!(battery_unit(0x4027, days, Some("int")), Some("Day"));
        assert_eq!(battery_unit(0x4027, days, None), Some("Day"));
        // One count, three ways the documents write its unit, one meaning.
        for (identifier, name) in [
            (
                0x401C,
                "Normalised Cumulative Battery Discharge When Vehicle Is Shut Down",
            ),
            (0x401E, "Cumulative Battery Charge - Ignition On"),
            (0x4021, "Cumulative Battery Discharge When Ignition Is On"),
            (0x4026, "Cumulative Battery Discharge When Ignition Is Off"),
        ] {
            for recorded in [Some("pct"), Some("Cn"), None] {
                assert_eq!(
                    battery_unit(identifier, name, recorded),
                    Some("x90Ah"),
                    "0x{identifier:04X} recorded as {recorded:?}"
                );
            }
            // A unit nobody weighed is the record's to state.
            assert_eq!(battery_unit(identifier, name, Some("Ah")), Some("Ah"));
        }
    }

    #[test]
    fn every_other_unit_is_the_records_own() {
        // A per cent that is one.
        assert_eq!(
            battery_unit(
                0x4028,
                "Vehicle battery state of charge  -  Estimated",
                Some("pct")
            ),
            Some("pct")
        );
        assert_eq!(
            battery_unit(0x402E, "Vehicle Battery - Amp Hour Charge Loss", Some("Ah")),
            Some("Ah")
        );
        assert_eq!(battery_unit(0x4058, "Battery Type", None), None);
        // The number alone does not make it the battery, here as in the role.
        assert_eq!(
            battery_unit(0x4027, "Steering angle sensor offset", Some("int")),
            Some("int")
        );
        assert_eq!(battery_unit(0x401E, "Throttle position", None), None);
    }

    #[test]
    fn a_name_that_only_contains_charge_is_not_the_battery() {
        // The one the word match would have let in.
        assert_eq!(
            battery_role(0xDE05, "Turbocharger valve offset values"),
            None
        );
        // In the table, but the module calls it something else entirely:
        // the number alone does not make it the battery.
        assert_eq!(battery_role(0x4028, "Steering angle sensor offset"), None);
        // Not in the table, however well it is named.
        assert_eq!(
            battery_role(0x1234, "Vehicle battery state of charge"),
            None
        );
    }

    #[test]
    fn the_face_of_the_card_is_the_few_readings_a_person_asks_for_first() {
        for identifier in [0x4028, 0x402A, 0x4090, 0x4029, 0x41EA, 0x4027, 0x4020] {
            assert!(
                is_headline(identifier),
                "0x{identifier:04X} belongs on the face"
            );
        }
        for identifier in [0x41F5, 0x409E, 0x4058, 0xEEB1] {
            assert!(
                !is_headline(identifier),
                "0x{identifier:04X} belongs in a group"
            );
        }
    }

    #[test]
    fn every_identifier_is_named_once_and_the_groups_are_ordered() {
        let mut seen = std::collections::BTreeSet::new();
        for (identifier, _, _) in BATTERY_IDENTIFIERS {
            assert!(
                seen.insert(*identifier),
                "0x{identifier:04X} is listed twice"
            );
        }
        assert_eq!(BatteryRole::Charge.order(), 0);
        assert!(BatteryRole::Hybrid.order() > BatteryRole::History.order());
    }

    /// SDD's bands are SDD's: recorded as they are, overlap and all, so that
    /// nothing here quietly becomes this product's own threshold.
    #[test]
    fn sdd_voltage_bands_are_recorded_as_sdd_wrote_them() {
        let bands = [
            SDD_VOLTAGE_LOW_MAX_MV,
            SDD_VOLTAGE_MEDIUM_MIN_MV,
            SDD_VOLTAGE_MEDIUM_MAX_MV,
            SDD_VOLTAGE_HIGH_MIN_MV,
        ];
        assert_eq!(bands, [11_600, 11_500, 13_000, 12_800]);
        // The bands overlap, and that overlap is SDD's own: a value of
        // 11,550 mV is both low and medium by its own configuration. Kept
        // as written rather than tidied into something SDD never said.
        assert!(bands[1] < bands[0], "the low and medium bands overlap");
        assert!(bands[3] < bands[2], "the medium and high bands overlap");
    }
}
