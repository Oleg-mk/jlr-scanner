//! The engine of the bench's car, as its own configuration names it.
//!
//! SDD lists the engines a configuration may hold in three ways: by their kind
//! (`V6SC`), by a name of its own (`LIONV6`), and by a name with the litres
//! (`AJ126_30`). The kind alone does not tell which of them is the car's: a 2.7
//! diesel and a 3.0 are both `V6DIESEL`, a 4.4 V8 and a 5.0 both `V8NA`, and
//! the car's number keeps one engine whichever is chosen. So the digital model
//! is told its engine by JLR's code for it, as the catalogue it was chosen from
//! has it, and its names are looked up here. Real cars read so far name theirs
//! so: the 5.0 V8 of a Discovery 4 is `AJ133_50`, the V6 of an XE `V6SC`.

use diagnostic_session::ccf::CcfParameter;

/// An engine by JLR's code: what it burns, how it breathes, and what SDD's
/// lists call it. The first of its names that a car's own list has is the one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchEngine {
    code: &'static str,
    fuel: &'static str,
    breath: &'static str,
    names: &'static [&'static str],
}

const fn engine(
    code: &'static str,
    fuel: &'static str,
    breath: &'static str,
    names: &'static [&'static str],
) -> BenchEngine {
    BenchEngine {
        code,
        fuel,
        breath,
        names,
    }
}

const PETROL: &str = "PETROL";
const DIESEL: &str = "DIESEL";

/// Every engine of the catalogue. One without a name is in none of SDD's
/// lists: most of them were built after its data.
const ENGINES: [BenchEngine; 32] = [
    engine("204PT", PETROL, "TURBO", &["GTDI", "GTDI_2L"]),
    engine("276DT", DIESEL, "TURBO", &["LIONV6", "V6"]),
    engine("306DT", DIESEL, "TURBO", &["V6DIESEL", "LIONV6_30", "V6"]),
    engine("368DT", DIESEL, "TURBO", &["LIONV8_36", "LIONV8"]),
    engine("406PN", PETROL, "NA", &["COLOGNEV6"]),
    engine("428PS", PETROL, "SC", &["AJ33_42", "AJV8"]),
    engine("448DT", DIESEL, "TURBO", &["LIONV8_44"]),
    engine("448PN", PETROL, "NA", &["AJV8"]),
    engine("AJ20", PETROL, "NA", &["V6"]),
    engine("AJ25", PETROL, "NA", &["V6"]),
    engine("AJ27", PETROL, "NA", &["V8"]),
    engine("AJ27SC", PETROL, "SC", &["V8"]),
    engine("AJ30", PETROL, "NA", &["CLEVELANDV6_30", "V6"]),
    engine("AJ126", PETROL, "SC", &["V6SC", "AJ126_30", "AJ126", "V6"]),
    engine("AJ133", PETROL, "NA", &["AJ133_50", "V8"]),
    engine(
        "AJ133SC",
        PETROL,
        "SC",
        &["V8SC", "AJ133_50", "AJ133", "V8"],
    ),
    engine("AJ150P", PETROL, "TURBO", &[]),
    engine("AJ200D", DIESEL, "TURBO", &["200D", "AJ200D_2L"]),
    engine("AJ200P", PETROL, "TURBO", &["200P", "AJ200P_2L"]),
    engine("AJ300D", DIESEL, "TURBO", &[]),
    engine("AJ300P", PETROL, "TURBO", &[]),
    engine("AJV8-35", PETROL, "NA", &["X150_35", "AJ33_35", "V8"]),
    engine("AJV8-42", PETROL, "NA", &["AJ33_42", "V8"]),
    engine("AJV8-42SC", PETROL, "SC", &["AJ33_42", "V8"]),
    engine(
        "DW12",
        DIESEL,
        "TURBO",
        &["I4DIESEL", "DW12C_22", "DW12C_2_2L", "ENG_31"],
    ),
    engine("M57", DIESEL, "TURBO", &["BMWM57", "M57_DIESEL"]),
    engine("M62", PETROL, "NA", &["M62_PETROL", "AJV8"]),
    engine("PUMA22", DIESEL, "TURBO", &[]),
    engine("PUMA24", DIESEL, "TURBO", &[]),
    engine("SI6", PETROL, "NA", &["ENG_02"]),
    engine("ZSD420", DIESEL, "TURBO", &[]),
    engine("ZSD422", DIESEL, "TURBO", &[]),
];

impl BenchEngine {
    /// The engine of this code. What follows a hyphen is the car it stands in
    /// or the motor beside it (`AJ30-ST`, `306DT-HEV`), where it is no part of
    /// the code itself.
    pub fn named(code: &str) -> Option<Self> {
        let of = |code: &str| ENGINES.into_iter().find(|one| one.code == code);
        of(code).or_else(|| of(code.split_once('-')?.0))
    }

    pub(crate) fn is_diesel(self) -> bool {
        self.fuel == DIESEL
    }

    /// The value this engine gives a parameter that speaks of an engine, of
    /// its fuel or of its breath; nothing for any other. A list of engines
    /// that has not got this one is left undefined: no other one is named.
    pub(crate) fn value_in(self, parameter: &CcfParameter) -> Option<u64> {
        let value = |name: &str| {
            let mut options = parameter.options.iter();
            options
                .find(|option| option.name.eq_ignore_ascii_case(name))
                .map(|option| option.value)
        };
        let lists_engines = || {
            let mut names = ENGINES.iter().flat_map(|one| one.names);
            names.any(|name| value(name).is_some())
        };
        self.names
            .iter()
            .find_map(|name| value(name))
            .or_else(|| value(self.fuel))
            .or_else(|| value("NA").and(value("TURBO")).and(value(self.breath)))
            .or_else(|| lists_engines().then(|| value("UNDEF")).flatten())
    }
}
