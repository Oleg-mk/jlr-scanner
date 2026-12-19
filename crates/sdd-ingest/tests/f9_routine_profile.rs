//! F9 golden tests for how SDD runs a module's routines (`ADR-0036`,
//! amendments of 2026-12-19): the run profile of a programme-year, joined to
//! the conditions its configuration menu offers each procedure under.

use knowledge::{
    sha256_bytes, ClaimKey, ContentFingerprint, DimensionConstraint, IngestionAdapter,
    KnowledgeStore, KnowledgeValue, RedistributionStatus, SourceId, SourceRecord, SourceType,
};
use sdd_ingest::{
    Around, Engines, MenuCondition, ProcedureOffers, RoutineProfileAdapter, ROUTINE_RUN_NAMESPACE,
};
use std::collections::BTreeSet;

const PROFILE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_routine_profile.xml");
const MENU: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_routine_menu.xml");

fn source() -> SourceRecord {
    SourceRecord {
        id: SourceId::new("f9-runs").unwrap(),
        title: "F9 run profile fixture".into(),
        source_type: SourceType::Synthetic,
        origin: "F9 golden test".into(),
        source_locator: "fixtures/knowledge/synthetic".into(),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(PROFILE.as_bytes())).unwrap(),
        ),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

fn engines(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn store(adapter: RoutineProfileAdapter) -> KnowledgeStore {
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter, PROFILE).unwrap();
    store
}

fn read() -> KnowledgeStore {
    store(
        RoutineProfileAdapter::new(source(), "SYNTHA", "MY10")
            .unwrap()
            .with_offers(ProcedureOffers::read(MENU).unwrap()),
    )
}

fn encoding(store: &KnowledgeStore, id: &str) -> String {
    match &store.get_record(id).expect("record").value {
        KnowledgeValue::IdentifierDefinition { encoding, .. } => {
            encoding.clone().expect("an encoding")
        }
        other => panic!("expected an identifier definition, found {other:?}"),
    }
}

#[test]
fn a_procedure_says_its_session_its_time_its_bytes_and_whether_its_results_are_asked_for() {
    let store = read();
    let record = store
        .get_record("f9-runs.run.synthmod.0406.synthmod_0406")
        .expect("the reset");
    assert_eq!(
        record.key,
        ClaimKey::IdentifierDefinition {
            namespace: ROUTINE_RUN_NAMESPACE.into(),
        }
    );
    assert_eq!(record.entity.id, "ROUTINE-0x0406");
    assert_eq!(
        record.applicability.ecu_family,
        DimensionConstraint::one_of(["SYNTHMOD".to_string()]).unwrap()
    );
    assert_eq!(
        record.applicability.vehicle_program,
        DimensionConstraint::one_of(["SYNTHA".to_string()]).unwrap()
    );
    // No results asked for, so nothing is said of how they are judged; and
    // the menu does not offer it, so nothing says it does.
    assert_eq!(
        encoding(&store, "f9-runs.run.synthmod.0406.synthmod_0406"),
        "procedure=SYNTHMOD_0406;access=open;session=03;time_ms=1000;start=00;offered=no;conditions=read;own=no"
    );
}

#[test]
fn a_name_written_twice_is_the_first_of_the_two() {
    assert_eq!(
        encoding(&read(), "f9-runs.run.synthmod.0202.synthmod_0202"),
        "procedure=SYNTHMOD_0202;access=open;session=03;time_ms=2500;results=yes;stop=yes;answer=completion;offered=yes;conditions=read;own=yes"
    );
}

#[test]
fn the_default_session_two_bytes_and_the_judged_half_byte_are_kept() {
    assert_eq!(
        encoding(&read(), "f9-runs.run.synthmod.0410.synthmod_0410_d"),
        "procedure=SYNTHMOD_0410_D;access=open;session=01;time_ms=5000;start=0B01;results=yes;answer=state;offered=yes;conditions=read;when=CM_ENGINE_TYPE=V6SYNTH;own=yes;own_when=CM_ENGINE_TYPE=V6SYNTH"
    );
}

/// The level and the bytes of a procedure behind a module's security stay in
/// SDD's document: this product does not open a module's security.
#[test]
fn a_procedure_behind_security_is_recorded_as_that_and_no_more() {
    let store = read();
    let encoding = encoding(&store, "f9-runs.run.synthmod.0420.synthmod_0420");
    assert_eq!(
        encoding,
        "procedure=SYNTHMOD_0420;access=protected;offered=yes;conditions=read;when=CM_ENGINE_TYPE=V8SYNTH&CM_QUAL_SYNTH_GEARBOX=VAL_SYNTH_AUTO;own=no"
    );
}

#[test]
fn a_session_left_alone_and_a_computed_value_are_said_as_such() {
    // `SYNTHMOD_SYSTEM_A` is the same module the rest of the library names.
    // The one item that runs it hangs in a ring of two headings, which leads
    // to the top of the menu by no way: it is on no car's screen.
    assert_eq!(
        encoding(&read(), "f9-runs.run.synthmod.0430.synthmod_0430"),
        "procedure=SYNTHMOD_0430;access=open;time_ms=5000;start=stored;results=yes;answer=any;offered=no;conditions=read;own=no"
    );
}

#[test]
fn the_pattern_the_other_entries_are_written_from_is_no_module() {
    let batch = RoutineProfileAdapter::new(source(), "SYNTHA", "MY10")
        .unwrap()
        .parse(PROFILE)
        .unwrap();
    let ids: Vec<&str> = batch
        .records
        .iter()
        .map(|record| record.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            "f9-runs.run.synthmod.0202.synthmod_0202",
            "f9-runs.run.synthmod.0406.synthmod_0406",
            "f9-runs.run.synthmod.0410.synthmod_0410_d",
            "f9-runs.run.synthmod.0420.synthmod_0420",
            "f9-runs.run.synthmod.0430.synthmod_0430",
            "f9-runs.run.synthmod.0480.synthmod_0480",
        ]
    );
}

#[test]
fn the_engine_is_the_items_or_the_headings_above_it() {
    let offers = ProcedureOffers::read(MENU).unwrap();
    assert_eq!(
        offers.engines("SYNTHMOD_0410_D"),
        Some(Engines::Of(engines(&["V6SYNTH"])))
    );
    assert_eq!(
        offers.engines("SYNTHMOD_0420"),
        Some(Engines::Of(engines(&["V8SYNTH"])))
    );
    // Offered on one engine and offered on every car: every car.
    assert_eq!(offers.engines("SYNTHMOD_0202"), Some(Engines::Every));
    assert_eq!(offers.when("SYNTHMOD_0202"), None);
    // Two items that name each other as parent lead to the top by no way.
    assert_eq!(offers.engines("SYNTHMOD_0430"), None);
    assert_eq!(offers.engines("SYNTHMOD_0406"), None);

    let powertrain = |id: &str| {
        read()
            .get_record(id)
            .expect("record")
            .applicability
            .powertrain
            .clone()
    };
    assert_eq!(
        powertrain("f9-runs.run.synthmod.0410.synthmod_0410_d"),
        DimensionConstraint::one_of(["V6SYNTH".to_string()]).unwrap()
    );
}

#[test]
fn a_procedure_under_no_engine_is_its_documents_engines() {
    let by_document = |offers: ProcedureOffers| {
        let store = store(
            RoutineProfileAdapter::new(source(), "SYNTHA", "MY10")
                .unwrap()
                .with_offers(offers)
                .with_definition_engines([
                    ("MDX_SYNTHMOD_D".to_string(), engines(&["I4SYNTH"])),
                    ("MDX_SYNTHMOD".to_string(), BTreeSet::new()),
                ]),
        );
        let powertrain = |id: &str| {
            store
                .get_record(id)
                .expect("record")
                .applicability
                .powertrain
                .clone()
        };
        (
            powertrain("f9-runs.run.synthmod.0410.synthmod_0410_d"),
            powertrain("f9-runs.run.synthmod.0406.synthmod_0406"),
        )
    };
    let (diesel, every) = by_document(ProcedureOffers::default());
    assert_eq!(
        diesel,
        DimensionConstraint::one_of(["I4SYNTH".to_string()]).unwrap()
    );
    assert!(
        !matches!(every, DimensionConstraint::OneOf { .. }),
        "a document of no engine narrows nothing: {every:?}"
    );
    // The menu's own word comes before the document's.
    let (menu, _) = by_document(ProcedureOffers::read(MENU).unwrap());
    assert_eq!(
        menu,
        DimensionConstraint::one_of(["V6SYNTH".to_string()]).unwrap()
    );
}

fn condition(qualifier: &str, value: &str, negated: bool) -> MenuCondition {
    MenuCondition {
        qualifier: qualifier.into(),
        value: value.into(),
        negated,
    }
}

/// SDD's own rule for a menu item: every condition of the item and of the
/// headings above it holds, a condition can be turned round, and one id can
/// stand twice under conditions of its own each time.
#[test]
fn a_procedure_is_offered_in_as_many_ways_as_the_headings_above_its_item_stand() {
    let offers = ProcedureOffers::read(MENU).unwrap();
    let ways = offers.ways("SYNTHMOD_0440").expect("offered");
    assert_eq!(
        ways,
        [
            // Under the heading of the one engine: the old names `Type` and
            // `SubType` are the engine and its capacity.
            BTreeSet::from([
                condition("CM_ENGINE_SUB_TYPE", "3L", false),
                condition("CM_ENGINE_TYPE", "V6SYNTH", false),
            ]),
            // Under the heading of every other engine, which asks for the
            // seats as well.
            BTreeSet::from([
                condition("CM_ENGINE_SUB_TYPE", "3L", false),
                condition("CM_ENGINE_TYPE", "V6SYNTH", true),
                condition("CM_QUAL_SYNTH_SEATS", "VAL_SYNTH_MEMORY", false),
            ]),
        ]
    );
    assert_eq!(
        offers.when("SYNTHMOD_0440").as_deref(),
        Some("CM_ENGINE_SUB_TYPE=3L&CM_ENGINE_TYPE=V6SYNTH|CM_ENGINE_SUB_TYPE=3L&CM_ENGINE_TYPE!=V6SYNTH&CM_QUAL_SYNTH_SEATS=VAL_SYNTH_MEMORY")
    );
    // A way of every engine but one is not that one engine's: until
    // 2026-12-19 it was read as exactly that.
    assert_eq!(offers.engines("SYNTHMOD_0440"), Some(Engines::Every));
}

#[test]
fn what_no_car_can_meet_and_what_runs_no_routine_is_not_an_offer() {
    let offers = ProcedureOffers::read(MENU).unwrap();
    // Another function of the same service reads a value; it runs nothing.
    assert_eq!(offers.ways("SYNTHMOD_0450"), None);
    // Its conditions cannot hold with either heading's: another engine than
    // the first heading's, other seats than the second's.
    assert_eq!(offers.ways("SYNTHMOD_0460"), None);
    // Its heading is not in the list.
    assert_eq!(offers.ways("SYNTHMOD_0470"), None);
    let mut named: Vec<&str> = offers.procedures().collect();
    named.sort();
    assert_eq!(
        named,
        [
            "IPC_4024",
            "IPC_4024_3",
            "PCM_4024",
            "SYNTHMOD_0202",
            "SYNTHMOD_0410_D",
            "SYNTHMOD_0420",
            "SYNTHMOD_0440",
            "SYNTHMOD_0480",
            "SYNTHMOD_0490",
            "SYNTHMOD_04A0"
        ]
    );
}

/// Which variant of SDD's list of cars a procedure is offered to, by what the
/// list states of the variant and nothing else.
#[test]
fn a_procedure_is_offered_to_the_variant_its_way_asks_for() {
    let offers = ProcedureOffers::read(MENU).unwrap();
    let variant = |pairs: &[(&str, &str)]| {
        pairs
            .iter()
            .map(|(qualifier, value)| (qualifier.to_string(), value.to_string()))
            .collect::<std::collections::BTreeMap<String, String>>()
    };
    // The way of the one engine, every condition of it stated.
    let plain = variant(&[("CM_ENGINE_TYPE", "V6SYNTH"), ("CM_ENGINE_SUB_TYPE", "3L")]);
    assert!(offers.offered_to("SYNTHMOD_0440", &plain));
    // The way of every other engine asks for the seats as well, which the
    // list does not state: that is not taken for granted...
    let other = variant(&[("cm_engine_type", "v8synth"), ("CM_ENGINE_SUB_TYPE", "3L")]);
    assert!(!offers.offered_to("SYNTHMOD_0440", &other));
    // ...and holds where it is stated, whatever the case it is written in.
    let seated = variant(&[
        ("cm_engine_type", "v8synth"),
        ("CM_ENGINE_SUB_TYPE", "3L"),
        ("CM_QUAL_SYNTH_SEATS", "val_synth_memory"),
    ]);
    assert!(offers.offered_to("SYNTHMOD_0440", &seated));
    // Another capacity is neither way's.
    let small = variant(&[("CM_ENGINE_TYPE", "V6SYNTH"), ("CM_ENGINE_SUB_TYPE", "2L")]);
    assert!(!offers.offered_to("SYNTHMOD_0440", &small));
    // The self test is offered on every car, by a way that asks nothing:
    // that says nothing of which car its document is for.
    assert!(!offers.offered_to("SYNTHMOD_0202", &plain));
    // A value the list states and the menu asks under another name.
    let auto = variant(&[
        ("CM_ENGINE_TYPE", "V8SYNTH"),
        ("CM_QUAL_SYNTH_GEARBOX", "VAL_SYNTH_AUTO"),
    ]);
    assert!(offers.offered_to("SYNTHMOD_0420", &auto));
    assert!(!offers.offered_to("SYNTHMOD_0420", &plain));
    assert!(!offers.offered_to("SYNTHMOD_0406", &plain));
}

/// What SDD asks for around a reset, from the items that run it and nothing
/// else: the steps of the one that asks for more, the screens of both, the
/// conditions of each. A state the screen asks for and the list then checks
/// is one thing to do; what stands off the way that succeeds is not read.
#[test]
fn a_resets_own_items_say_what_to_do_before_it_and_after_it() {
    assert_eq!(
        encoding(&read(), "f9-runs.run.synthmod.0480.synthmod_0480"),
        "procedure=SYNTHMOD_0480;access=open;session=03;time_ms=1000;offered=yes;conditions=read;\
         when=CM_QUAL_SYNTH_GEARBOX=VAL_SYNTH_AUTO|CM_QUAL_SYNTH_SEATS=VAL_SYNTH_MEMORY;own=yes;\
         own_when=CM_QUAL_SYNTH_GEARBOX=VAL_SYNTH_AUTO|CM_QUAL_SYNTH_SEATS=VAL_SYNTH_MEMORY;\
         before=gear_park,ignition_on;after=gear_park,ignition_off,clear_codes;\
         screens=SynthReplacedConfirmation,SynthServicedConfirmation"
    );
}

/// An item that does anything else to the car is not a reset's own: the
/// reset is one step of it. Nor is one that does not come to its procedure
/// when all goes well.
#[test]
fn a_procedure_that_is_one_step_of_an_item_is_no_item_of_its_own() {
    let offers = ProcedureOffers::read(MENU).unwrap();
    // Run beside another procedure, which SDD unlocks the module for.
    assert!(offers.ways("SYNTHMOD_0420").is_some());
    assert!(offers.own("SYNTHMOD_0420").is_none());
    // Run before a value is asked for.
    assert!(offers.ways("SYNTHMOD_0440").is_some());
    assert!(offers.own("SYNTHMOD_0440").is_none());
    // Run only where the question is answered no.
    assert!(offers.ways("SYNTHMOD_04A0").is_some());
    assert!(offers.own("SYNTHMOD_04A0").is_none());
    // The self test has an item of its own beside the larger one.
    let own = offers.own("SYNTHMOD_0202").expect("item 200");
    assert_eq!(own.ways(), [BTreeSet::new()]);
    assert_eq!(*own.around(), Around::default());
}

/// Whose codes an item clears after its routine is kept: one module's, or
/// every module's. And a program that can clear them may be asked only to
/// read them.
#[test]
fn the_codes_of_every_module_are_not_those_of_one() {
    let offers = ProcedureOffers::read(MENU).unwrap();
    let own = offers.own("SYNTHMOD_0490").expect("item 420");
    assert_eq!(own.around().before, ["ignition_on", "wait_10s"]);
    assert_eq!(own.around().after, ["clear_all_codes", "read_codes"]);
}

/// The service reset of the newer cars is a program of SDD's own, and it
/// runs the module's procedure by the same service an item does: the item
/// that starts it offers those procedures, under its conditions, and is an
/// item of theirs, because it does nothing else.
#[test]
fn an_item_that_starts_sdds_service_reset_offers_the_procedures_it_runs() {
    let offers = ProcedureOffers::read(MENU).unwrap();
    for procedure in ["PCM_4024", "IPC_4024", "IPC_4024_3"] {
        assert_eq!(
            offers.when(procedure).as_deref(),
            Some(
                "CM_ENGINE_TYPE=V6SYNTH|\
                 CM_ENGINE_TYPE!=V6SYNTH&CM_QUAL_SYNTH_SEATS=VAL_SYNTH_MEMORY"
            ),
            "{procedure}"
        );
        assert!(offers.own(procedure).is_some(), "{procedure}");
    }
}
