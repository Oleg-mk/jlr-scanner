//! Whom a car nobody has named yet is asked for its number (ADR-0049).
//!
//! Every other read of this product begins with a car a person described:
//! its programme and year say which module sits where. This one has to come
//! before that. SDD asks one module after another until one gives a VIN -
//! the parking brake, the body module, the engine's - at addresses that are
//! the same on most of JLR's cars, and the order is knowledge like any
//! other: the records of `car_number_addresses.json`, under a programme that
//! is no car (`CAR_NOT_NAMED`) and a dimension that counts the steps. They
//! resolve into a route the way a module's records do, so nothing is sent by
//! any other way than an ordinary read is.
//!
//! What a number says of the car is the VIN tables' business
//! (`crate::vin`); which car of the list that is, is said here.

use app_contracts::{
    ProgrammeEntry, VehicleCatalogueSnapshot, VehicleContextInput, VinDecodeSnapshot,
};
use knowledge::{
    ClaimKey, DimensionConstraint, EntityKind, KnowledgeQuery, KnowledgeStore, VehicleContext,
};
use std::collections::BTreeMap;

/// The programme the records stand under. It is none of JLR's: a car that is
/// described never meets these records, and the list of cars never shows it.
pub const CAR_NOT_NAMED: &str = "CAR_NOT_NAMED";
/// Which step of the search a record belongs to.
pub const CAR_NUMBER_STEP_DIMENSION: &str = "car_number_step";
/// The identifier ISO 14229-1 gives the vehicle identification number.
pub const CAR_NUMBER_IDENTIFIER: u16 = 0xF190;

/// SDD's VIN tables call the S-Type X200; its platform data, and so the list
/// of cars, X202.
const NAMED_OTHERWISE: [(&str, &str); 1] = [("X200", "X202")];

/// One step of the search: a module, and the context its route is resolved in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarNumberStep {
    pub ecu_family: String,
    pub context: VehicleContext,
}

/// The steps in SDD's order.
pub fn steps(store: &KnowledgeStore) -> Vec<CarNumberStep> {
    let no_car = VehicleContext {
        vehicle_program: Some(CAR_NOT_NAMED.to_string()),
        ..VehicleContext::default()
    };
    let result =
        store.query(&KnowledgeQuery::for_vehicle(no_car.clone()).include_indeterminate(true));
    let mut found: BTreeMap<String, CarNumberStep> = BTreeMap::new();
    for entry in &result.records {
        let record = &entry.record;
        if record.entity.kind != EntityKind::EcuFamily
            || record.key != ClaimKey::DiagnosticAddressing
        {
            continue;
        }
        let Some(DimensionConstraint::OneOf { values }) =
            record.applicability.other.get(CAR_NUMBER_STEP_DIMENSION)
        else {
            continue;
        };
        for step in values {
            let mut context = no_car.clone();
            context
                .other
                .insert(CAR_NUMBER_STEP_DIMENSION.to_string(), step.clone());
            found.entry(step.clone()).or_insert_with(|| CarNumberStep {
                ecu_family: record.entity.id.clone(),
                context,
            });
        }
    }
    found.into_values().collect()
}

/// The VIN in a positive answer to `22 F1 90`, or `None` where what the
/// module holds is no VIN: never written, or written with something else.
/// Some modules answer with more than seventeen bytes; the rest is padding.
pub fn number_in(answer: &[u8]) -> Option<String> {
    let [0x62, high, low, rest @ ..] = answer else {
        return None;
    };
    if u16::from_be_bytes([*high, *low]) != CAR_NUMBER_IDENTIFIER {
        return None;
    }
    let text: String = rest
        .iter()
        .skip_while(|byte| matches!(byte, 0x00 | 0x20 | 0xFF))
        .take(17)
        .map(|byte| char::from(*byte))
        .collect();
    crate::vin::format_issue(&text).is_none().then_some(text)
}

/// The name the list of cars has for a programme of the VIN tables.
pub fn listed_programme<'a>(
    catalogue: &'a VehicleCatalogueSnapshot,
    program: &str,
) -> Option<&'a ProgrammeEntry> {
    let on_the_list = |name: &str| {
        catalogue
            .programmes
            .iter()
            .find(|entry| entry.program == name)
    };
    on_the_list(program).or_else(|| {
        NAMED_OTHERWISE
            .iter()
            .find(|(tables, _)| *tables == program)
            .and_then(|(_, list)| on_the_list(list))
    })
}

/// The VIN tables' name for a programme of the list.
pub fn name_in_the_tables(listed: &str) -> &str {
    NAMED_OTHERWISE
        .iter()
        .find(|(_, list)| *list == listed)
        .map_or(listed, |(tables, _)| *tables)
}

/// The car of the list a decoded number belongs to: its programme, the
/// marker whose years hold the number's, and the engine where the tables'
/// words point at one without doubt. `None` where the tables name no
/// programme of the list, or no year of it: the person chooses then, and
/// nothing is guessed.
pub fn car_on_the_list(
    catalogue: &VehicleCatalogueSnapshot,
    decoded: &VinDecodeSnapshot,
) -> Option<VehicleContextInput> {
    let entry = listed_programme(catalogue, decoded.program.as_deref()?)?;
    let year = decoded.model_year?;
    let marker = entry.markers.iter().find(|marker| {
        // The last marker's years are open above.
        marker.model_year_from.is_some_and(|from| from <= year)
            && marker.model_year_to.unwrap_or(u16::MAX) >= year
    })?;
    Some(VehicleContextInput {
        vehicle_program: entry.program.clone(),
        model_year: marker.model_year_from.or(Some(year)),
        powertrain: decoded.suggested_powertrain.clone(),
        variant: decoded.suggested_variant.clone(),
        market: None,
        year_breakpoint: Some(marker.marker.clone()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_contracts::MarkerEntry;

    fn programme(program: &str, markers: &[(&str, u16, Option<u16>)]) -> ProgrammeEntry {
        ProgrammeEntry {
            program: program.into(),
            markers: markers
                .iter()
                .map(|(marker, from, to)| MarkerEntry {
                    marker: (*marker).into(),
                    model_year_from: Some(*from),
                    model_year_to: *to,
                })
                .collect(),
            powertrains: Vec::new(),
            variants: Vec::new(),
            variants_by_powertrain: Vec::new(),
        }
    }

    fn decoded(program: Option<&str>, year: Option<u16>) -> VinDecodeSnapshot {
        VinDecodeSnapshot {
            vin: "SYNTHET1C00000000".into(),
            valid: true,
            message: String::new(),
            decode_model: Some(1),
            candidates: vec![1],
            program: program.map(str::to_string),
            model_year: year,
            attributes: Vec::new(),
            table_version: None,
            suggested_powertrain: Some("V8NA".into()),
            suggested_variant: None,
        }
    }

    fn list() -> VehicleCatalogueSnapshot {
        VehicleCatalogueSnapshot {
            programmes: vec![
                programme(
                    "X202",
                    &[
                        ("MY02.5", 2002, Some(2003)),
                        ("MY04", 2004, Some(2005)),
                        ("MY06", 2006, None),
                    ],
                ),
                programme(
                    "SYNTHA",
                    &[("MY10", 2010, Some(2011)), ("MY12", 2012, None)],
                ),
            ],
        }
    }

    #[test]
    fn a_number_finds_its_car_on_the_list_by_programme_and_year() {
        let car = car_on_the_list(&list(), &decoded(Some("SYNTHA"), Some(2011))).unwrap();
        assert_eq!(car.vehicle_program, "SYNTHA");
        assert_eq!(car.year_breakpoint.as_deref(), Some("MY10"));
        assert_eq!(car.model_year, Some(2010));
        assert_eq!(car.powertrain.as_deref(), Some("V8NA"));
        // The last marker stands for every year after it.
        let late = car_on_the_list(&list(), &decoded(Some("SYNTHA"), Some(2019))).unwrap();
        assert_eq!(late.year_breakpoint.as_deref(), Some("MY12"));
    }

    #[test]
    fn the_s_type_is_x200_in_the_tables_and_x202_on_the_list() {
        let car = car_on_the_list(&list(), &decoded(Some("X200"), Some(2005))).unwrap();
        assert_eq!(car.vehicle_program, "X202");
        assert_eq!(car.year_breakpoint.as_deref(), Some("MY04"));
    }

    #[test]
    fn a_car_the_list_does_not_hold_is_left_to_the_person() {
        for number in [
            decoded(None, Some(2010)),
            decoded(Some("SYNTHA"), None),
            decoded(Some("SYNTHA"), Some(2004)),
            decoded(Some("SYNTHZ"), Some(2010)),
        ] {
            assert_eq!(car_on_the_list(&list(), &number), None, "{number:?}");
        }
    }

    #[test]
    fn a_number_is_taken_from_an_answer_only_when_it_is_one() {
        let answer = |text: &str| {
            let mut bytes = vec![0x62, 0xF1, 0x90];
            bytes.extend_from_slice(text.as_bytes());
            bytes
        };
        assert_eq!(
            number_in(&answer("SYNTHET1C00000000")).as_deref(),
            Some("SYNTHET1C00000000")
        );
        // A module that answers with more than a number pads the rest.
        let mut padded = answer("SYNTHET1C00000000");
        padded.extend_from_slice(&[0x00; 7]);
        assert_eq!(number_in(&padded).as_deref(), Some("SYNTHET1C00000000"));
        // Never written, short, another identifier, a refusal: no number.
        assert_eq!(
            number_in(&[&[0x62, 0xF1, 0x90][..], &[0xFF; 17]].concat()),
            None
        );
        assert_eq!(
            number_in(&[&[0x62, 0xF1, 0x90][..], &[0x00; 17]].concat()),
            None
        );
        assert_eq!(number_in(&answer("SYNTHET1C")), None);
        assert_eq!(
            number_in(&answer("SYNTHETIC00000000")),
            None,
            "an I is in no VIN"
        );
        assert_eq!(
            number_in(&[&[0x62, 0xF1, 0x88][..], b"SYNTHET1C00000000"].concat()),
            None
        );
        assert_eq!(number_in(&[0x7F, 0x22, 0x31]), None);
    }
}
