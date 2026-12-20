//! Whom a car not named yet is asked for its number (ADR-0049): SDD's order,
//! each step an ordinary prepared read, and none of it a car's.

use app_contracts::VehicleContextInput;
use diagnostic_environment::DiagnosticEnvironmentResolver;
use diagnostic_session::car_number::{CAR_NOT_NAMED, CAR_NUMBER_IDENTIFIER};
use diagnostic_session::{vehicle_context, KnowledgeLibrary};
use uds_execution::{
    prepare_read_only_transaction, DiagnosticTargetIdentity, ReadOnlyUdsIntent,
    TransactionSafetyClass, READ_DATA_BY_IDENTIFIER_CAPABILITY,
};

/// Module, request, response, the adapter's route and its speed.
type Asked = (String, u32, u32, String, u32);

fn asked(library: &KnowledgeLibrary) -> Vec<Asked> {
    library
        .car_number_steps()
        .iter()
        .map(|step| {
            let route = library
                .route(
                    &step.context,
                    &step.ecu_family,
                    READ_DATA_BY_IDENTIFIER_CAPABILITY,
                )
                .expect("every step resolves to a route");
            let readable = DiagnosticEnvironmentResolver::readable_identifiers(
                library.store(),
                &step.context,
                &step.ecu_family,
            );
            let target = DiagnosticTargetIdentity::family(&step.ecu_family).unwrap();
            let transaction = prepare_read_only_transaction(
                &route,
                ReadOnlyUdsIntent::read_data_by_identifier(target, CAR_NUMBER_IDENTIFIER),
                &readable,
            )
            .unwrap_or_else(|error| panic!("{}: {error}", step.ecu_family));
            assert_eq!(transaction.encoded_payload(), [0x22, 0xF1, 0x90]);
            assert_eq!(transaction.safety_class(), TransactionSafetyClass::ReadOnly);
            (
                step.ecu_family.clone(),
                transaction.physical_request_id().value(),
                transaction.expected_response_id().value(),
                transaction.backend_route().to_string(),
                transaction.bitrate_bps(),
            )
        })
        .collect()
}

#[test]
fn a_car_not_named_yet_is_asked_in_sdds_order_before_any_library_is_loaded() {
    let step = |module: &str, request: u32, response: u32, route: &str| {
        let speed = if route == "hs-can" { 500_000 } else { 125_000 };
        (
            module.to_string(),
            request,
            response,
            route.to_string(),
            speed,
        )
    };
    assert_eq!(
        asked(&KnowledgeLibrary::built_in()),
        vec![
            step("PBM", 0x7B4, 0x7BC, "hs-can"),
            step("PBM", 0x756, 0x75E, "hs-can"),
            step("BCM", 0x726, 0x72E, "hs-can"),
            step("BCM", 0x726, 0x72E, "ms-can"),
            step("PCM", 0x7E0, 0x7E8, "hs-can"),
            step("PBM", 0x18DA_2AF1, 0x18DA_F12A, "hs-can"),
            step("BCM", 0x18DA_52F1, 0x18DA_F152, "ms-can"),
            step("PCM", 0x18DA_10F1, 0x18DA_F110, "hs-can"),
            step("ACM", 0x18DA_80F1, 0x18DA_F180, "ms-can"),
            step("GWM", 0x18DA_D8F1, 0x18DA_F1D8, "ms-can"),
        ]
    );
}

#[test]
fn the_search_is_no_car_and_no_car_meets_it() {
    let library = KnowledgeLibrary::built_in();
    assert!(
        library
            .catalogue()
            .programmes
            .iter()
            .all(|entry| entry.program != CAR_NOT_NAMED),
        "the list of cars shows a car that does not exist"
    );
    // The records name the parking brake, the body module and others; a car
    // that is described has its own, and takes nothing from these.
    let described = VehicleContextInput {
        vehicle_program: "SYNTHA".into(),
        model_year: Some(2010),
        powertrain: None,
        variant: None,
        market: None,
        year_breakpoint: Some("MY10".into()),
    };
    assert_eq!(library.survey(&described).modules.len(), 0);
    let context = vehicle_context(&described);
    for step in library.car_number_steps() {
        assert!(DiagnosticEnvironmentResolver::readable_identifiers(
            library.store(),
            &context,
            &step.ecu_family
        )
        .is_empty());
    }
}
