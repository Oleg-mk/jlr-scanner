//! How the bench's car is equipped: as one car, sold in one country.
//!
//! Drawn one by one from the lists SDD has for them, a car's settings made a
//! mixture that nobody sold: a Discovery with two driven wheels, maps of South
//! America, a radio for Australia and French on its screen. Those that speak of
//! one thing agree here. Its number says the side of the wheel, and that the
//! country: Britain or Germany. Its number and its make say the driven wheels.
//! What another page of the model speaks of is fitted: the sensors that set
//! its alarm off, the maps behind its screen. And what a buyer may have either
//! way is drawn as before (`configuration_as_fixed`).

use super::is_a_choice;
use diagnostic_session::ccf::{CcfOption, CcfParameter};
use std::collections::BTreeMap;

/// What a setting of the car is to hold.
#[derive(Clone, Copy)]
enum Wish {
    /// Of a plain yes or no; the no is the nought.
    Yes,
    No,
    /// The first of these its list has, by the option's name or its words.
    One(&'static [&'static str]),
}
use Wish::{No, One, Yes};

/// A setting, by the end of its name.
type Setting = (&'static str, Wish);

/// What any of them holds.
const OF_EVERY_CAR: &[Setting] = &[
    // It was delivered long ago, and to nobody in particular.
    ("DELIVERY_MODE_BATTERY", No),
    ("DELIVERY_MODE_LOCKING", No),
    ("DELIVERY_MODE_SUSPENSION", No),
    ("BODY_ARMOUR", One(&["N_ARMOUR"])),
    ("SPARES_ARMOURED", No),
    ("EXT_LIGHT_POLICE", No),
    ("MISC_POLICE", No),
    ("I_POLICE_1", No),
    ("I_POLICE_2", No),
    ("I_POLICE_3", No),
    ("I_POLICE_4", No),
    ("I_POLICE_5", No),
    ("SPEED_LIMITATION", One(&["LIMIT_NONE"])),
    // Only the Freelander's list is shown, and this is a Freelander's.
    ("TYRE_DIMENSION", One(&["235_60_R18"])),
    // It was sold in Europe, and not in Scandinavia.
    ("DRL_OPTION_2", No),
    ("DRL_OPTION_3", No),
    ("DAYRUNNING_LIGHT", One(&["DTRL_STANDARD"])),
    ("NAS_TRAILER_LIGHTING", No),
    ("TRAILER_MODULE", One(&["TRAILER_13_12N_12S"])),
    ("SAUDI_OVERSPEED", No),
    ("COLD_COUNTRY", No),
    ("HOT_CLIMATE", No),
    ("PASS_WEIGHT_SENSOR", One(&["NOT_FITTED"])),
    ("DIGITAL_RADIO_RECEIVER", One(&["DIG_RADIO_DAB"])),
    ("SDARS_FIT", No),
    ("SDARS_NO_FIT", Yes),
    ("SDARS_RECEIVER", One(&["NOT_FITTED"])),
    ("CCF_TMC", One(&["TMC_YES"])),
    ("TRAFFIC_INFORMATION", One(&["TMC"])),
    // Maps, and the screen they are on.
    ("CCF_NAV", One(&["NAV"])),
    ("MMM_1_NAV", One(&["NAV"])),
    ("TRAVELLER_ASSISTANCE", One(&["NAV_HI"])),
    // The alarm's memory tells of every one of these.
    ("CCF_ALARM", One(&["TRUE", "ALARM"])),
    ("ALARM_VOLUMETRIC", Yes),
    ("ALARM_TILT", Yes),
    ("CCF_TILT", Yes),
    ("NO_TILT_VOL", One(&["Tilt/volumetric sensor"])),
    // Asked twice, and answered alike.
    ("CDL_AUTO_RELOCK", Yes),
    ("EUCD_AUTO_RELOCKING", One(&["AUTO_LOCKING"])),
    // It does not sound when it is locked: that is for North America.
    ("ALARM_PANIC", No),
    ("ALARM_SECOND_PRESS_CHIRP", No),
    ("ALARM_PASSIVE_ARMING", No),
    ("ALARM_ARM_DISARM_CHIRP", No),
    ("ALARMS_PER_PERIMETER", One(&["NUM_10"])),
    // It tells of its service, and the two bytes of a number are of one
    // number: 26 000 km and 365 days.
    ("4_SERVICE_DISPLAY", Yes),
    ("SERV_INT_KM_MSB", One(&["26K"])),
    ("SERV_INT_KM_LSB", One(&["26K"])),
    ("SERV_INTERVAL_MSB", One(&["26K"])),
    ("SERV_INTERVAL_LSB", One(&["26K"])),
    ("REC_SERV_FUEL_1", One(&["365"])),
    ("REC_SERV_FUEL_2", One(&["365"])),
    // A good car of its kind: each of these has a module of its own.
    ("JAGUAR_CRUISE_FITMENT", One(&["JAG_CRUISE_NORMAL"])),
    ("POWERTRAIN_CRUISE_CONTROL", One(&["CC"])),
    ("CCF_CRUISE_CONTROL", One(&["CC"])),
    ("STEERING_CRUISE_CONTROL", Yes),
    (
        "RADIO_AMP_AND_SPEAKER_SYSTEM",
        One(&["PREMIUM_5X130_12_SPKR", "AUDIO_PREM", "AUDIO_HIGH"]),
    ),
    (
        "BLUETOOTH_HANDSFREE",
        One(&[
            "BLUETOOTH_HANDSFREE_AUTOSTREAM",
            "BLUETOOTH_HANDSFREE",
            "BLUETOOTH_ENABLE",
        ]),
    ),
    (
        "AUDIO_PLAYER",
        One(&["AUDIO_PLAYER_DVDX1_MP3", "AUDIO_PLAYER_CDX6_MP3"]),
    ),
    ("REAR_VIEW_MIRRORS_OUTER", One(&["RETRACTABLE"])),
    ("MEMORY_FUNCTION", One(&["MEMORY"])),
    ("EXT_LIGHT_4_XENON", Yes),
    ("EXT_LIGHT_4_AFS", Yes),
    (
        "HEADLIGHTS_TYPE",
        One(&["ADVANCED_ADJUST", "GAS_DISCHARGE_ADJUST"]),
    ),
    (
        "TYRE_PRESSURE_MODE_SYSTEM",
        One(&["WBL_DLS", "TPMS_4WHL", "TPMS_NO_WBL"]),
    ),
    ("CCF_PDC", One(&["8CH"])),
    ("PARKING_ASSISTANCE", One(&["PARKAID_REAR_FRONT"])),
    ("I_PDC_REAR_FRONT", One(&["N_I_PDC_REAR_FRONT"])),
    ("PARK_CAMERA_FIT", One(&["CAMERA_REAR"])),
];

/// A setting that speaks of the country the car was sold in, by a part of its
/// name.
const OF_THE_COUNTRY: [&str; 12] = [
    "LANGUAGE",
    "COUNTRY",
    "REGION",
    "MARKET",
    "_MKT",
    "UNITS",
    "SPEEDOMETER",
    "CALIBRATION",
    "FREQUENCY_BAND",
    "NAVIGATION_SYSTEM",
    "CCF_MMM_2",
    "DRL_BEHAVIOUR",
];

/// What SDD's lists call a country, its tongue and its measures, and Europe
/// where a list has nothing nearer.
const BRITAIN: &[&str] = &[
    "UK",
    "ENGLAND",
    "ENG",
    "EN",
    "ENGLISH",
    "ENGLISH_UK",
    "MPG_UK",
    "MPH",
    "MI",
    "MILE",
    "DEG_C",
    "L_100KM",
    "FREQ_EU",
    "NAV_EUROPE",
    "DVD_EUROPE_S_AFRICA",
    "EUROPE",
    "EURO",
    "EU",
    "ECE",
    "ROW",
    "MMM_ROW",
];
const GERMANY: &[&str] = &[
    "GER",
    "DE",
    "GERMAN",
    "L_100KM",
    "KPH",
    "KM",
    "DEG_C",
    "FREQ_EU",
    "NAV_EUROPE",
    "DVD_EUROPE_S_AFRICA",
    "EUROPE",
    "EURO",
    "EU",
    "ECE",
    "ROW",
    "MMM_ROW",
    // A list that has no German, and one that has no rest of the world.
    "ENG",
    "UK",
];

/// The car, as far as it decides about its equipment.
pub(crate) struct Kind {
    in_britain: bool,
    is_land_rover: bool,
    /// One of the large ones, whose engine lies lengthwise.
    is_large: bool,
    /// The one that was never sold with an automatic gearbox in these years.
    is_defender: bool,
    has_all_driven: bool,
    has_two_doors: bool,
    is_diesel: bool,
    /// "06" of 2006.
    year: Option<String>,
}

impl Kind {
    /// By what its number says, in capitals, and by the make and the engine.
    pub fn of(words: &str, programme: &str, year: Option<u16>, is_diesel: bool) -> Self {
        let says = |word: &str| words.contains(word);
        let is_land_rover = !programme.starts_with('X');
        Self {
            in_britain: says("RHD") || says("RIGHT HAND"),
            is_land_rover,
            is_large: ["L319", "L320", "L322", "L405", "L494"].contains(&programme),
            is_defender: programme == "L316",
            // Land Rover sold none of the others with two, and the number of
            // the three it did says which it is.
            has_all_driven: is_land_rover || says("AWD") || says("4WD"),
            has_two_doors: says("2 DOOR"),
            is_diesel,
            year: year.map(|year| format!("{:02}", year % 100)),
        }
    }

    /// What this one holds and another may not.
    fn of_this_car(&self) -> Vec<Setting> {
        let plain = |is: bool| if is { Yes } else { No };
        let either = |is: bool, yes, no| One(if is { yes } else { no });
        // Land Rovers had it for the sake of warmth, the others to warm a
        // diesel; and it is asked for in two places.
        let is_heated = self.is_land_rover || self.is_diesel;
        let all = self.has_all_driven;
        let mut its = vec![
            ("HAND_OF_DRIVE", either(self.in_britain, &["RHD"], &["LHD"])),
            (
                "WHEEL_DRIVE",
                either(all, &["4WD", "ENJAC", "ENJAD"], &["2WD", "ENJAA"]),
            ),
            ("DRIVEN_AXLE", either(all, &["AWD"], &["RWD"])),
            (
                "ENG_COOLING_FAN",
                either(self.is_large, &["VISC_ELEC", "ELEC_VISC"], &["1_FAN"]),
            ),
            (
                "CCF_GEARBOX",
                either(self.is_defender, &["TR_AX"], &["TR_A9"]),
            ),
            (
                "ADDITIONAL_HEATER",
                either(is_heated, &["FFPH"], &["N_FFH"]),
            ),
            ("CLIMATE_PARK_HEAT", plain(is_heated)),
            ("HVAC_PARK_HEAT", plain(is_heated)),
            ("HVAC_AUX_HEAT", plain(is_heated)),
            ("PTC_HEATER", plain(self.is_diesel)),
            ("PARTICULATE_FILTER_SIA", plain(self.is_diesel)),
            (
                "AIR_CONDITION_REAR",
                either(
                    self.has_two_doors,
                    &["N_REAR_AIRCON"],
                    &["REAR_AIRCON", "N_REAR_AIRCON"],
                ),
            ),
            ("TOWING_TOW_BALL", plain(self.is_land_rover)),
            ("MISC_TOWBALL", plain(self.is_land_rover)),
            ("TPMS_SPARE_WHEEL", plain(self.is_land_rover)),
        ];
        if self.is_land_rover {
            // The large ones were sold on air, and there SDD has the module of
            // Terrain Response for a Discovery on air alone.
            let on_air = self.is_large;
            let springs = either(on_air, &["ASUS_4_CORNER"], &["STD"]);
            its.extend([
                ("CHASSIS_4CAS", plain(on_air)),
                ("CHASSIS_2CAS", No),
                ("CHASSIS_2CAL", No),
                ("CHASSIS_COIL_COIL", plain(!on_air)),
                ("CHASSIS_TO", Yes),
                ("EUCD_SUSPENSION", springs),
                ("CCF_SUSPENSION", springs),
            ]);
        }
        its
    }

    /// Every setting that is not the car's own already.
    pub fn settle(&self, layout: &[CcfParameter], fixed: &mut BTreeMap<String, u64>) {
        let own = self.of_this_car();
        let country = if self.in_britain { BRITAIN } else { GERMANY };
        let wish_for = |name: &str| {
            let mut settings = own.iter().chain(OF_EVERY_CAR);
            if let Some((_, wish)) = settings.find(|(end, _)| name.ends_with(end)) {
                return Some(*wish);
            }
            // "Not a diesel of 2006": each year has a setting of its own.
            if name.contains("MISC_MY") && name.ends_with("DIESEL") {
                let is_its = self.year.as_ref().is_some_and(|year| name.contains(year));
                return Some(if is_its && self.is_diesel { Yes } else { No });
            }
            // The second of two scales is there for the other measure.
            let is_of_the_country = OF_THE_COUNTRY.iter().any(|part| name.contains(part));
            (is_of_the_country && !name.contains("SECOND")).then_some(One(country))
        };
        for parameter in layout {
            let wish = wish_for(&parameter.name.to_uppercase());
            if let Some(value) = wish.and_then(|wish| wish.in_the_list_of(parameter)) {
                fixed.entry(parameter.name.clone()).or_insert(value);
            }
        }
    }
}

impl Wish {
    /// The value that says it in this setting's own list, if the list can.
    fn in_the_list_of(self, parameter: &CcfParameter) -> Option<u64> {
        let options = parameter.options.iter();
        let options: Vec<&CcfOption> = options.filter(|one| is_a_choice(one)).collect();
        let names = match (self, options.as_slice()) {
            (One(names), _) => names,
            (_, [one, other]) => {
                let is_no = |option: &CcfOption| option.value == 0 || option.name.starts_with("N_");
                let found = if is_no(one) == matches!(self, No) {
                    one
                } else {
                    other
                };
                return Some(found.value);
            }
            _ => return None,
        };
        // One of which SDD says something, in words or of the car's modules,
        // goes before one it only lists; and the later of two called the same.
        let is_told =
            |option: &CcfOption| !option.text_en.is_empty() || !option.qualifiers.is_empty();
        let first = |told: bool| {
            names.iter().find_map(|name| {
                let mut those = options.iter().rev();
                those.find(|one| {
                    (one.name == *name || one.text_en == *name) && (!told || is_told(one))
                })
            })
        };
        first(true).or_else(|| first(false)).map(|one| one.value)
    }
}

/// A battery by what is printed on it: how much it holds, and the current it
/// gives in the cold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Battery {
    pub ampere_hours: u32,
    cold_amperes: u32,
}

impl Battery {
    /// By a configuration's words, "T7 80Ah 700 cold cranking ampere", or by
    /// those of a block's list, "AGM 80Ah 700CCA T7 Case".
    pub fn named(words: &str) -> Option<Self> {
        let mut words = words.split_whitespace();
        let ampere_hours = words.find_map(|word| word.strip_suffix("Ah")?.parse().ok())?;
        let cold_amperes = words.next()?.trim_end_matches("CCA").parse().ok()?;
        Some(Self {
            ampere_hours,
            cold_amperes,
        })
    }

    /// The car's battery, and the setting that names it: one of 80 A·h or more
    /// that every block that watches the battery has in its list, so that the
    /// car says the same of it wherever it is asked; where there are several,
    /// the one most of the lists have with a glass mat, as a car that stops its
    /// engine at a light wants it. None where either side names none.
    pub fn of_the_car(
        layout: &[CcfParameter],
        lists: &[Vec<String>],
    ) -> Option<(String, u64, Self)> {
        let setting = layout.iter().find(|one| {
            let name = one.name.to_uppercase();
            name.ends_with("CCF_BATTERY") || name.ends_with("EUCD_BATTERY")
        })?;
        let lists: Vec<&Vec<String>> = lists.iter().filter(|list| !list.is_empty()).collect();
        let known = |one: Self, mat: &str| {
            let has = |name: &String| name.starts_with(mat) && Self::named(name) == Some(one);
            lists.iter().filter(|list| list.iter().any(has)).count()
        };
        let options = setting.options.iter().rev();
        let (value, battery) = options
            .filter_map(|option| Some((option.value, Self::named(&option.text_en)?)))
            .filter(|(_, one)| one.ampere_hours >= 80)
            .filter(|(_, one)| !lists.is_empty() && known(*one, "") == lists.len())
            .max_by_key(|(_, one)| known(*one, "AGM"))?;
        Some((setting.name.clone(), value, battery))
    }
}
