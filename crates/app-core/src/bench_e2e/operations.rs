//! The re-audit of 2026-12-22, its findings 01 and 03, and the self test of a
//! car the link has moved from: what changes a car's state goes over the link
//! to the car the person confirmed it on, once, one operation at a time, and
//! into the session it was confirmed in. Each test here failed on the code as
//! it stood that day, before the change it proves.

use super::*;
use crate::{lock_dtc_clear, lock_routine_run, lock_service, Pause};
use app_contracts::{DiagnosticError, DtcClearSnapshot, ModuleReadSnapshot, RoutineRunSnapshot};
use mongoose_jlr::bench::BenchFaults;
use sdd_ingest::DtcDescriptionAdapter;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Barrier;

/// The bench car, and what reached it: the service byte of every request
/// frame, counted, and the services it is told to leave unanswered. It may
/// hold back the first codes it is asked for until the test lets go.
struct Tally {
    inner: Box<dyn BenchBus>,
    counts: Counts,
    mute: Muted,
    hold: Option<(Arc<Barrier>, Arc<Barrier>)>,
}

impl BenchBus for Tally {
    fn on_frame(&mut self, route: BenchRoute, frame: &CanFrame) -> Vec<CanFrame> {
        if let Some(service) = service_of(route, &frame.data) {
            *self.counts.lock().unwrap().entry(service).or_default() += 1;
            if service == 0x19 {
                if let Some((reached, go)) = self.hold.take() {
                    reached.wait();
                    go.wait();
                }
            }
            if self.mute.lock().unwrap().contains(&service) {
                return Vec::new();
            }
        }
        self.inner.on_frame(route, frame)
    }

    fn tick(&mut self, route: BenchRoute) -> Vec<CanFrame> {
        self.inner.tick(route)
    }

    fn answer_is_coming(&self) -> bool {
        self.inner.answer_is_coming()
    }

    fn on_line_bytes(&mut self, route: BenchRoute, bytes: &[u8]) -> Vec<u8> {
        self.inner.on_line_bytes(route, bytes)
    }

    fn has_serial_modules(&self, route: BenchRoute) -> bool {
        self.inner.has_serial_modules(route)
    }

    fn connector_millivolts(&self) -> Option<u32> {
        self.inner.connector_millivolts()
    }

    fn describe(&self) -> String {
        self.inner.describe()
    }
}

type Counts = Arc<Mutex<BTreeMap<u8, usize>>>;
type Muted = Arc<Mutex<BTreeSet<u8>>>;

/// From here the car counts what it is asked, and leaves `mute` unanswered.
fn tally(core: &AppCore, mute: &[u8]) -> Counts {
    tally_of(core, mute, None).0
}

/// The same, with the list of what it leaves unanswered in the test's hands.
fn tally_of(
    core: &AppCore,
    mute: &[u8],
    hold: Option<(Arc<Barrier>, Arc<Barrier>)>,
) -> (Counts, Muted) {
    let counts = Counts::default();
    let mute: Muted = Arc::new(Mutex::new(mute.iter().copied().collect()));
    let mut guard = core.bench.lock().unwrap();
    let inner = std::mem::replace(&mut *guard, Box::new(EmptyBench) as Box<dyn BenchBus>);
    *guard = Box::new(Tally {
        inner,
        counts: counts.clone(),
        mute: mute.clone(),
        hold,
    });
    (counts, mute)
}

fn sent(counts: &Counts, service: u8) -> usize {
    counts.lock().unwrap().get(&service).copied().unwrap_or(0)
}

/// How many clear requests one clear of the bench module puts on the bus:
/// it refuses the clear in the default session and takes it in the extended
/// one, so one clear is two requests. Measured, not assumed.
fn requests_of_one_clear() -> usize {
    let core = bench_core();
    let read = read_codes(&core);
    let counts = tally(&core, &[]);
    let cleared = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(cleared.state, DtcClearState::Cleared, "{cleared:?}");
    let requests = sent(&counts, 0x14);
    assert!(requests >= 1, "{counts:?}");
    requests
}

fn clears_kept(core: &AppCore) -> u32 {
    lock_session_report(&core.session_report)
        .snapshot()
        .dtc_clears
}

/// The bench car on a cable whose link dies once `closes` channels were closed
/// on it, as it does when the cable is moved to another car.
fn core_whose_link_dies_after(closes: u32) -> Arc<AppCore> {
    let base = AppCore {
        session: Mutex::new(SessionService::with_library(library())),
        ..AppCore::new()
    };
    let adapter = Mutex::new(AdapterService::new(
        SystemAdapterBackend::new(base.bench.clone()).with_bench_faults(BenchFaults {
            link_dies_after_closes: closes,
            ..Default::default()
        }),
    ));
    let core = AppCore { adapter, ..base };
    core.survey_vehicle(vehicle()).unwrap();
    core.connect_bench(None).unwrap();
    Arc::new(core)
}

fn bench_core() -> Arc<AppCore> {
    let core = Arc::new(core_at(library(), vehicle()));
    core.set_service_mode(true).unwrap();
    core
}

fn read_codes(core: &AppCore) -> ModuleReadSnapshot {
    let read = core
        .read_module(ModuleReadRequest {
            ecu_family: "SYNTHMOD".into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: vehicle(),
        })
        .unwrap();
    assert_eq!(read.state, ModuleReadState::Succeeded, "{read:?}");
    assert!(read.negative_response.is_none(), "{read:?}");
    read
}

/// The clear the person confirmed on this read.
fn clear_of(read: &ModuleReadSnapshot) -> DtcClearRequest {
    DtcClearRequest {
        ecu_family: "SYNTHMOD".into(),
        context: vehicle(),
        link: read.link,
    }
}

/// A routine the person confirmed on `link`: the self test, or a reset.
fn routine_of(link: u64, reset: bool) -> RoutineRunRequest {
    RoutineRunRequest {
        ecu_family: "SYNTHMOD".into(),
        test_id: if reset { String::new() } else { "202".into() },
        routine: reset.then(|| "0x0406".into()),
        context: vehicle(),
        link,
    }
}

/// The link the cable is on now.
fn link_in_hand(core: &AppCore) -> u64 {
    lock_service(&core.adapter).car_link()
}

fn why(error: &Option<DiagnosticError>) -> String {
    error
        .as_ref()
        .map(|error| {
            format!(
                "{} {}",
                error.message,
                error.technical_details.clone().unwrap_or_default()
            )
        })
        .unwrap_or_default()
}

fn clear_why(snapshot: &DtcClearSnapshot) -> String {
    why(&snapshot.error)
}

fn routine_why(snapshot: &RoutineRunSnapshot) -> String {
    why(&snapshot.error)
}

/// The first operation to reach `point` is held there until the test lets it
/// go; every other passes. The test waits on the first barrier for it to be
/// held, and on the second lets it go.
fn hold_first_at(point: &'static str) -> (Pause, Arc<Barrier>, Arc<Barrier>) {
    let reached = Arc::new(Barrier::new(2));
    let go = Arc::new(Barrier::new(2));
    let first = Arc::new(AtomicBool::new(true));
    let (held, freed) = (reached.clone(), go.clone());
    let pause: Pause = Arc::new(move |at| {
        if at == point && first.swap(false, Ordering::SeqCst) {
            held.wait();
            freed.wait();
        }
    });
    (pause, reached, go)
}

/// Finding 01: the link died under the clear - the cable moved to another
/// car - and the service took the cable up again. The clear is not sent over
/// the link it was not confirmed on, and the cable is there for the next read.
#[test]
fn a_clear_is_not_sent_again_over_a_link_taken_up_under_it() {
    let core = core_whose_link_dies_after(1);
    core.set_service_mode(true).unwrap();
    let read = read_codes(&core);
    let link = lock_service(&core.adapter).car_link();
    let counts = tally(&core, &[]);

    let cleared = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(sent(&counts, 0x14), 0, "no clear went out: {cleared:?}");
    assert_eq!(cleared.state, DtcClearState::Failed, "{cleared:?}");
    assert_ne!(lock_service(&core.adapter).car_link(), link);
    assert_eq!(
        core.get_adapter_state().unwrap().state,
        AdapterState::Connected
    );

    // On the link the cable has now, the person reads and confirms again.
    let read = read_codes(&core);
    let cleared = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(cleared.state, DtcClearState::Cleared, "{cleared:?}");
    assert_eq!(sent(&counts, 0x14), requests_of_one_clear());
    // Both are on the session's record: the one that did not leave the
    // adapter, with its state, and the one that went out.
    let session: serde_json::Value =
        serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let states: Vec<&str> = session["dtc_clears"]
        .as_array()
        .unwrap()
        .iter()
        .map(|clear| clear["state"].as_str().unwrap())
        .collect();
    assert_eq!(states, ["FAILED", "CLEARED"]);
}

/// Finding 01: the link moved between the clear's gate and its send.
#[test]
fn a_clear_whose_link_moved_before_the_send_is_not_sent() {
    let core = bench_core();
    let read = read_codes(&core);
    let counts = tally(&core, &[]);
    let moved = Arc::clone(&core);
    let pause: Pause = Arc::new(move |at| {
        if at == "clear: before the send" {
            lock_service(&moved.adapter).car_link_ended();
        }
    });
    lock_dtc_clear(&core.dtc_clear).pause = Some(pause);

    let cleared = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(sent(&counts, 0x14), 0, "{cleared:?}");
    assert_eq!(cleared.state, DtcClearState::Failed, "{cleared:?}");
}

/// Finding 01: the link moved between the routine's gate and its send.
#[test]
fn a_routine_whose_link_moved_before_the_send_is_not_sent() {
    let core = bench_core();
    let read = read_codes(&core);
    let counts = tally(&core, &[]);
    let moved = Arc::clone(&core);
    let pause: Pause = Arc::new(move |at| {
        if at == "routine: before the send" {
            lock_service(&moved.adapter).car_link_ended();
        }
    });
    lock_routine_run(&core.routine_run).pause = Some(pause);

    let started = core.start_routine_run(routine_of(read.link, true)).unwrap();
    assert_eq!(sent(&counts, 0x31), 0, "{started:?}");
    assert_eq!(started.state, RoutineRunState::Failed, "{started:?}");
}

/// Finding 01, and the self test of the re-audit: a routine confirmed on the
/// car before the link moved does not start on what is on the link now.
#[test]
fn a_routine_confirmed_before_the_link_moved_does_not_start() {
    let core = bench_core();
    let read = read_codes(&core);
    lock_service(&core.adapter).car_link_ended();
    let counts = tally(&core, &[]);

    let started = core
        .start_routine_run(routine_of(read.link, false))
        .unwrap();
    assert_eq!(sent(&counts, 0x31), 0, "{started:?}");
    assert_eq!(started.state, RoutineRunState::Failed, "{started:?}");
}

/// Finding 01: after the cable was taken off and put back, the read before
/// does not count, whatever car it is.
#[test]
fn a_read_before_the_cable_was_put_back_does_not_ground_a_clear() {
    let core = bench_core();
    let read = read_codes(&core);
    core.disconnect_adapter().unwrap();
    core.connect_bench(None).unwrap();
    core.set_service_mode(true).unwrap();
    let counts = tally(&core, &[]);

    let refused = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(refused.state, DtcClearState::Failed, "{refused:?}");
    assert_eq!(sent(&counts, 0x14), 0);
}

/// Finding 01: a clear that went out and was not answered may have cleared:
/// it is not called a failure, and the module is read again to see.
#[test]
fn a_clear_that_went_out_unanswered_is_not_known_and_is_read_again() {
    let core = bench_core();
    let read = read_codes(&core);
    let counts = tally(&core, &[0x14]);

    let cleared = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(sent(&counts, 0x14), 1, "{cleared:?}");
    assert_ne!(
        cleared.state,
        DtcClearState::Failed,
        "a request that went out is not said to have cleared nothing: {cleared:?}"
    );
    assert!(cleared.codes_after.is_some(), "read again: {cleared:?}");
}

/// Finding 01: the same for a routine's start.
#[test]
fn a_routine_start_that_went_out_unanswered_is_not_known() {
    let core = bench_core();
    let read = read_codes(&core);
    let counts = tally(&core, &[0x31]);

    let started = core
        .start_routine_run(routine_of(read.link, false))
        .unwrap();
    assert_eq!(sent(&counts, 0x31), 1, "{started:?}");
    assert_ne!(
        started.state,
        RoutineRunState::Failed,
        "a start that went out is not said to have been sent nowhere: {started:?}"
    );
}

/// Finding 01: a run whose link moved under it sends nothing more over the new
/// one - no keep-alive, no results, no way back - and does not say it is still
/// running.
#[test]
fn a_run_whose_link_moved_sends_nothing_more() {
    let core = bench_core();
    let read = read_codes(&core);
    let started = core.start_routine_run(routine_of(read.link, true)).unwrap();
    assert_eq!(started.state, RoutineRunState::Running, "{started:?}");
    lock_service(&core.adapter).car_link_ended();
    let counts = tally(&core, &[]);

    std::thread::sleep(Duration::from_millis(3_200));
    let seen = core.get_routine_run_state().unwrap();
    let after: usize = counts.lock().unwrap().values().sum();
    assert_eq!(
        after,
        0,
        "nothing more went out: {:?}",
        counts.lock().unwrap()
    );
    assert_ne!(seen.state, RoutineRunState::Running, "{seen:?}");
}

/// The self test of the re-audit: with nothing read of the module on this
/// link, what it holds after the test is not called new.
#[test]
fn a_self_test_with_nothing_read_before_does_not_call_every_code_new() {
    let core = bench_core();
    let started = core
        .start_routine_run(routine_of(link_in_hand(&core), false))
        .unwrap();
    assert_eq!(started.state, RoutineRunState::Running, "{started:?}");
    let stopped = core.stop_routine_run().unwrap();
    let after = stopped
        .codes_after
        .clone()
        .expect("read again after the run");
    assert!(
        !after.is_empty(),
        "the bench module holds codes: {stopped:?}"
    );
    assert!(
        stopped.codes_found.is_empty(),
        "nothing is new to a test that knows nothing of before: {stopped:?}"
    );
}

/// The same with the module read on the link: what it held is not new, and
/// nothing else is.
#[test]
fn a_self_test_after_a_read_finds_what_was_not_there() {
    let core = bench_core();
    let read = read_codes(&core);
    let started = core
        .start_routine_run(routine_of(read.link, false))
        .unwrap();
    assert_eq!(started.state, RoutineRunState::Running, "{started:?}");
    assert_eq!(started.codes_before, Some(read.dtcs.clone()));
    let stopped = core.stop_routine_run().unwrap();
    assert!(stopped.codes_after.is_some(), "{stopped:?}");
    assert!(stopped.codes_found.is_empty(), "{stopped:?}");
}

/// Finding 03: two clears at once - one goes out, the other is refused.
#[test]
fn two_clears_at_once_send_one() {
    let core = bench_core();
    let read = read_codes(&core);
    let counts = tally(&core, &[]);
    let (pause, reached, go) = hold_first_at("clear: before the send");
    lock_dtc_clear(&core.dtc_clear).pause = Some(pause);

    let first = {
        let core = Arc::clone(&core);
        let request = clear_of(&read);
        std::thread::spawn(move || core.clear_dtcs(request).unwrap())
    };
    reached.wait();
    let second = core.clear_dtcs(clear_of(&read)).unwrap();
    go.wait();
    let first = first.join().unwrap();

    assert_eq!(first.state, DtcClearState::Cleared, "{first:?}");
    assert_eq!(second.state, DtcClearState::Failed, "{second:?}");
    assert!(clear_why(&second).contains("under way"), "{second:?}");
    assert_eq!(sent(&counts, 0x14), requests_of_one_clear());
    assert_eq!(clears_kept(&core), 1);
}

/// Finding 03: a routine on its way to the car keeps a clear from going out.
#[test]
fn a_clear_does_not_go_out_while_a_routine_starts() {
    let core = bench_core();
    let read = read_codes(&core);
    let counts = tally(&core, &[]);
    let (pause, reached, go) = hold_first_at("routine: before the send");
    lock_routine_run(&core.routine_run).pause = Some(pause);

    let routine = {
        let core = Arc::clone(&core);
        let request = routine_of(read.link, true);
        std::thread::spawn(move || core.start_routine_run(request).unwrap())
    };
    reached.wait();
    let clear = core.clear_dtcs(clear_of(&read)).unwrap();
    go.wait();
    let routine = routine.join().unwrap();

    assert_eq!(routine.state, RoutineRunState::Running, "{routine:?}");
    assert_eq!(clear.state, DtcClearState::Failed, "{clear:?}");
    assert_eq!(sent(&counts, 0x14), 0);
    core.stop_routine_run().unwrap();
}

/// Finding 03: a clear on its way to the car keeps a routine from starting.
#[test]
fn a_routine_does_not_start_while_a_clear_goes() {
    let core = bench_core();
    let read = read_codes(&core);
    let counts = tally(&core, &[]);
    let (pause, reached, go) = hold_first_at("clear: before the send");
    lock_dtc_clear(&core.dtc_clear).pause = Some(pause);

    let clear = {
        let core = Arc::clone(&core);
        let request = clear_of(&read);
        std::thread::spawn(move || core.clear_dtcs(request).unwrap())
    };
    reached.wait();
    let routine = core.start_routine_run(routine_of(read.link, true)).unwrap();
    go.wait();
    let clear = clear.join().unwrap();

    assert_eq!(clear.state, DtcClearState::Cleared, "{clear:?}");
    assert_eq!(routine.state, RoutineRunState::Failed, "{routine:?}");
    assert_eq!(sent(&counts, 0x31), 0);
}

/// Finding 03: a new session asked for while a clear is on its way waits for
/// it, and nothing of the clear lands in the new session.
fn a_new_session_waits_for_the_clear_held_at(point: &'static str) {
    let core = bench_core();
    let read = read_codes(&core);
    let (pause, reached, go) = hold_first_at(point);
    lock_dtc_clear(&core.dtc_clear).pause = Some(pause);

    let clear = {
        let core = Arc::clone(&core);
        let request = clear_of(&read);
        std::thread::spawn(move || core.clear_dtcs(request).unwrap())
    };
    reached.wait();
    let renewed = Arc::new(AtomicBool::new(false));
    let renewal = {
        let core = Arc::clone(&core);
        let renewed = Arc::clone(&renewed);
        std::thread::spawn(move || {
            core.start_new_session();
            renewed.store(true, Ordering::SeqCst);
        })
    };
    std::thread::sleep(Duration::from_millis(400));
    let renewed_while_held = renewed.load(Ordering::SeqCst);
    go.wait();
    let clear = clear.join().unwrap();
    renewal.join().unwrap();

    assert!(
        !renewed_while_held,
        "the new session waited for the clear under way"
    );
    assert_eq!(clear.state, DtcClearState::Cleared, "{clear:?}");
    let report = lock_session_report(&core.session_report).snapshot();
    assert_eq!(report.dtc_clears, 0, "{report:?}");
    assert_eq!(report.module_reads, 0, "{report:?}");
    assert!(!report.service_mode, "{report:?}");
}

#[test]
fn a_new_session_waits_for_a_clear_not_yet_sent() {
    a_new_session_waits_for_the_clear_held_at("clear: before the send");
}

#[test]
fn a_new_session_waits_for_a_clear_already_sent() {
    a_new_session_waits_for_the_clear_held_at("clear: after the send");
}

/// The third review, finding 02: a read under way ends in the session it was
/// begun in. A new session asked for meanwhile waits for it, and what it
/// brought neither lands in the new one nor grounds a clear there.
#[test]
fn a_new_session_waits_for_a_read_under_way_and_holds_nothing_of_it() {
    let core = bench_core();
    let (reached, go) = (Arc::new(Barrier::new(2)), Arc::new(Barrier::new(2)));
    tally_of(&core, &[], Some((reached.clone(), go.clone())));
    let read = {
        let core = Arc::clone(&core);
        std::thread::spawn(move || read_codes(&core))
    };
    reached.wait();
    let renewal = {
        let core = Arc::clone(&core);
        std::thread::spawn(move || core.start_new_session())
    };
    // Long enough for a new session that waits for nothing to take its place.
    std::thread::sleep(Duration::from_millis(400));
    go.wait();
    let read = read.join().unwrap();
    renewal.join().unwrap();

    let report = lock_session_report(&core.session_report).snapshot();
    assert_eq!(report.module_reads, 0, "{report:?}");
    core.survey_vehicle(vehicle()).unwrap();
    core.set_service_mode(true).unwrap();
    let counts = tally(&core, &[]);
    let refused = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(sent(&counts, 0x14), 0, "{refused:?}");
    assert_eq!(refused.state, DtcClearState::Failed, "{refused:?}");
}

/// The third review, finding 02: the link moved between a clear and the look
/// at what it left. The module on the new link is not asked in its place.
#[test]
fn after_a_clear_the_codes_are_not_read_over_another_link() {
    let core = bench_core();
    let read = read_codes(&core);
    let counts = tally(&core, &[]);
    let moved = Arc::clone(&core);
    let pause: Pause = Arc::new(move |at| {
        if at == "clear: after the send" {
            lock_service(&moved.adapter).car_link_ended();
        }
    });
    lock_dtc_clear(&core.dtc_clear).pause = Some(pause);

    let cleared = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(cleared.state, DtcClearState::Cleared, "{cleared:?}");
    assert!(cleared.codes_after.is_none(), "{cleared:?}");
    assert_eq!(sent(&counts, 0x19), 0, "{counts:?}");
    let report = lock_session_report(&core.session_report).snapshot();
    assert_eq!(report.module_reads, 1, "{report:?}");
}

/// The third review, finding 03: after a clear or a routine a module holds
/// what it is read to hold, and not what it held before. Where the look
/// afterwards brought no codes, the read from before grounds no other clear;
/// a new read of the module does.
fn a_read_from_before_grounds_no_clear_after(mute: &[u8], routine: bool) {
    let core = bench_core();
    let read = read_codes(&core);
    let (counts, muted) = tally_of(&core, mute, None);
    if routine {
        let run = core
            .start_routine_run(routine_of(read.link, false))
            .unwrap();
        assert_eq!(run.state, RoutineRunState::Unknown, "{run:?}");
        assert!(run.codes_after.is_none(), "{run:?}");
    } else {
        let cleared = core.clear_dtcs(clear_of(&read)).unwrap();
        assert!(cleared.codes_after.is_none(), "{cleared:?}");
    }
    // The module answers again from here.
    muted.lock().unwrap().clear();
    let before = sent(&counts, 0x14);
    let refused = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(sent(&counts, 0x14), before, "{refused:?}");
    assert_eq!(refused.state, DtcClearState::Failed, "{refused:?}");

    let read = read_codes(&core);
    let cleared = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(cleared.state, DtcClearState::Cleared, "{cleared:?}");
}

#[test]
fn after_a_clear_not_looked_at_another_waits_for_a_new_read() {
    a_read_from_before_grounds_no_clear_after(&[0x19], false);
}

#[test]
fn after_an_unanswered_clear_another_waits_for_a_new_read() {
    a_read_from_before_grounds_no_clear_after(&[0x14, 0x19], false);
}

#[test]
fn after_an_unanswered_self_test_a_clear_waits_for_a_new_read() {
    a_read_from_before_grounds_no_clear_after(&[0x31, 0x19], true);
}

/// Finding 03: two starts of the reading behind a gateway at once - one run.
#[test]
fn two_starts_behind_a_gateway_at_once_start_one_run() {
    let core = core_with_a_ring(bench_vehicle::SCENARIO_DEFAULT);
    core.set_service_mode(true).unwrap();
    let (pause, reached, go) = hold_first_at("gateway: before the start");
    lock_sub_network(&core.sub_network).pause = Some(pause);

    let first = {
        let core = Arc::clone(&core);
        std::thread::spawn(move || {
            core.start_sub_network_read(the_ring(car_with_a_ring()))
                .unwrap()
        })
    };
    reached.wait();
    let second = core
        .start_sub_network_read(the_ring(car_with_a_ring()))
        .unwrap();
    go.wait();
    let first = first.join().unwrap();

    assert_eq!(first.state, SubNetworkReadState::Running, "{first:?}");
    assert!(second.error.is_some(), "refused: {second:?}");
    let ended = run_to_its_end(&core);
    assert_eq!((ended.asked, ended.answered), (2, 2), "{ended:?}");
    let report = lock_session_report(&core.session_report).snapshot();
    assert_eq!(report.sub_network_reads, 1, "{report:?}");
}

/// Finding 03: a clear on its way keeps the reading behind a gateway from
/// starting.
#[test]
fn the_reading_behind_a_gateway_does_not_start_while_a_clear_goes() {
    let core = core_with_a_ring(bench_vehicle::SCENARIO_DEFAULT);
    core.set_service_mode(true).unwrap();
    let read = core
        .read_module(ModuleReadRequest {
            ecu_family: "GATEMOD".into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: car_with_a_ring(),
        })
        .unwrap();
    assert_eq!(read.state, ModuleReadState::Succeeded, "{read:?}");
    let (pause, reached, go) = hold_first_at("clear: before the send");
    lock_dtc_clear(&core.dtc_clear).pause = Some(pause);

    let clear = {
        let core = Arc::clone(&core);
        let request = DtcClearRequest {
            ecu_family: "GATEMOD".into(),
            context: car_with_a_ring(),
            link: read.link,
        };
        std::thread::spawn(move || core.clear_dtcs(request).unwrap())
    };
    reached.wait();
    let gateway = core
        .start_sub_network_read(the_ring(car_with_a_ring()))
        .unwrap();
    go.wait();
    let clear = clear.join().unwrap();

    assert_eq!(clear.state, DtcClearState::Cleared, "{clear:?}");
    assert!(gateway.error.is_some(), "refused: {gateway:?}");
    assert_ne!(gateway.state, SubNetworkReadState::Running, "{gateway:?}");
}

/// Finding 03: nothing is left held - after every one of the above, the next
/// clear goes out.
#[test]
fn after_a_refusal_the_next_clear_goes_out() {
    let core = bench_core();
    let read = read_codes(&core);
    let (pause, reached, go) = hold_first_at("clear: before the send");
    lock_dtc_clear(&core.dtc_clear).pause = Some(pause);
    let clear = {
        let core = Arc::clone(&core);
        let request = clear_of(&read);
        std::thread::spawn(move || core.clear_dtcs(request).unwrap())
    };
    reached.wait();
    let refused = core.clear_dtcs(clear_of(&read)).unwrap();
    go.wait();
    assert_eq!(clear.join().unwrap().state, DtcClearState::Cleared);
    assert_eq!(refused.state, DtcClearState::Failed, "{refused:?}");

    let read = read_codes(&core);
    let again = core.clear_dtcs(clear_of(&read)).unwrap();
    assert_eq!(again.state, DtcClearState::Cleared, "{again:?}");
    let _ = routine_why;
}

/// Finding 12: the window is told the link the core holds, after every reading
/// of the connector - also the one that ended it, under a battery's voltage.
#[test]
fn the_voltage_says_the_link_the_core_holds_after_it() {
    let core = bench_core();
    let link = lock_service(&core.adapter).car_link();
    let read = core.read_adapter_voltage().unwrap();
    assert_eq!(read.link, link, "{read:?}");
    lock_service(&core.adapter).car_link_ended();
    let read = core.read_adapter_voltage().unwrap();
    assert_eq!(read.link, link + 1, "{read:?}");
}

/// Steps a configuration read the way its driver would, without one: the test
/// says when the link moves.
fn step_the_configuration(core: &AppCore) -> app_contracts::CcfReadSnapshot {
    crate::ccf_read_step_now(
        &core.adapter,
        &core.session,
        &core.ccf,
        &core.battery,
        &core.session_report,
    )
}

fn configuration_read_to_its_end(
    core: &AppCore,
    move_after_first: bool,
) -> app_contracts::CcfReadSnapshot {
    let started = crate::start_ccf_read_now(
        &core.adapter,
        &core.session,
        &core.ccf,
        app_contracts::CcfReadRequest { context: vehicle() },
    );
    assert_eq!(
        started.state,
        app_contracts::CcfReadState::Running,
        "{started:?}"
    );
    let mut seen = step_the_configuration(core);
    if move_after_first {
        lock_service(&core.adapter).car_link_ended();
    }
    for _ in 0..64 {
        if seen.state != app_contracts::CcfReadState::Running {
            break;
        }
        seen = step_the_configuration(core);
    }
    seen
}

/// Finding 06: a configuration read that began on one link and went on over
/// another settles nothing of the car, and says why; read on one link it
/// settles what it read.
#[test]
fn a_configuration_read_across_two_links_settles_nothing() {
    let core = bench_core();
    let whole = configuration_read_to_its_end(&core, false);
    assert_ne!(
        whole.state,
        app_contracts::CcfReadState::Running,
        "{whole:?}"
    );
    assert!(
        crate::lock_session(&core.session).holds_configuration(),
        "read on one link, it is the car's: {whole:?}"
    );

    let core = bench_core();
    let across = configuration_read_to_its_end(&core, true);
    assert_ne!(
        across.state,
        app_contracts::CcfReadState::Running,
        "{across:?}"
    );
    assert!(
        !crate::lock_session(&core.session).holds_configuration(),
        "read over two links, it is nobody's: {across:?}"
    );
    assert!(across.error.is_some(), "{across:?}");
}

/// Finding 06, its other end: the link moved right before the read was
/// finished from the window - nothing of it is settled either.
#[test]
fn a_configuration_read_finished_after_the_link_moved_settles_nothing() {
    let core = bench_core();
    let started = crate::start_ccf_read_now(
        &core.adapter,
        &core.session,
        &core.ccf,
        app_contracts::CcfReadRequest { context: vehicle() },
    );
    assert_eq!(
        started.state,
        app_contracts::CcfReadState::Running,
        "{started:?}"
    );
    let _ = step_the_configuration(&core);
    lock_service(&core.adapter).car_link_ended();
    let finished = core.finish_ccf_read().unwrap();
    assert_ne!(
        finished.state,
        app_contracts::CcfReadState::Running,
        "{finished:?}"
    );
    assert!(finished.error.is_some(), "{finished:?}");
    assert!(!crate::lock_session(&core.session).holds_configuration());
}

/// A core on the bench whose car has `block` on a serial line, in a scenario
/// in which it holds a fault; and that read.
fn kline_core_with_a_fault(platform: &str, block: &str) -> (AppCore, ModuleReadSnapshot) {
    (1..60)
        .find_map(|scenario| {
            let core = AppCore {
                session: Mutex::new(SessionService::with_library(library_of(
                    platform,
                    RUN_PROFILE,
                ))),
                ..AppCore::new()
            };
            core.survey_vehicle(vehicle()).unwrap();
            core.connect_bench(Some(scenario)).unwrap();
            let read = core
                .read_module(ModuleReadRequest {
                    ecu_family: block.into(),
                    kind: ModuleReadKind::FaultCodes,
                    identifier: None,
                    context: vehicle(),
                })
                .unwrap();
            assert_eq!(read.state, ModuleReadState::Succeeded, "{read:?}");
            (!read.dtcs.is_empty()).then_some((core, read))
        })
        .unwrap_or_else(|| panic!("some scenario has a fault in {block}"))
}

/// Finding 08: the codes a K-line read keeps are in the history of its
/// session, as the session's own writer wrote them - not as a test writes
/// them by hand - for a DS2 line and a KWP2000 one.
#[test]
fn a_kline_reads_codes_are_in_the_history_as_the_writer_kept_them() {
    let kwp_line = PLATFORM.replace("KW2000STAR", "KW2000").replace(
        "<wakeup type=\"bmw_kw2000_star\"/>",
        "<wakeup type=\"kw2000_fast\"/>\
         <connection><pin type=\"K_LINE\">K_LINE_PIN_7</pin></connection>",
    );
    for (platform, block) in [(PLATFORM.to_string(), "DS2MOD"), (kwp_line, "STARMOD")] {
        let (core, read) = kline_core_with_a_fault(&platform, block);
        let mut kept: serde_json::Value =
            serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
        // The history leaves the bench's sessions out: this one stands for a car's.
        kept["session_mode"] = serde_json::json!("real");
        kept["session_started_unix_ms"] = serde_json::json!(1);
        let base = std::env::temp_dir().join(format!(
            "prowlone-kline-history-{}-{block}",
            std::process::id()
        ));
        let folder = crate::session_report_service::autosave_folder(&base);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("prowlone-session-1.json"), kept.to_string()).unwrap();
        // The history is asked of a car that is not the bench's.
        let reader = AppCore {
            session: Mutex::new(SessionService::with_library(library_of(
                &platform,
                RUN_PROFILE,
            ))),
            ..AppCore::new()
        };
        reader.survey_vehicle(vehicle()).unwrap();
        let history = reader.get_session_history(None, || Ok(base.clone()));
        std::fs::remove_dir_all(&base).ok();
        let history = history.unwrap();
        assert_eq!(history.sessions.len(), 1, "{block}: {history:?}");
        let one = &history.sessions[0];
        assert!(
            one.answered.iter().any(|id| id == block),
            "{block}: {one:?}"
        );
        let codes: Vec<(&str, &str)> = one
            .codes
            .iter()
            .filter(|code| code.ecu_family == block)
            .map(|code| (code.dtc.code.as_str(), code.dtc.status.as_str()))
            .collect();
        let read: Vec<(&str, &str)> = read
            .dtcs
            .iter()
            .map(|dtc| (dtc.code.as_str(), dtc.status.as_str()))
            .collect();
        assert_eq!(codes, read, "{block}: {one:?}");
    }
}

/// Two applications stand on one computer over one core (`ADR-0047`): the
/// session's file says which of them read the car, in a new session too, and
/// the history passes it on with the version (the owner, 2026-12-26).
#[test]
fn a_sessions_file_names_its_application_and_the_history_says_which_read_the_car() {
    let core = AppCore {
        session: Mutex::new(SessionService::with_library(library())),
        ..AppCore::named("ProwlOne DX")
    };
    let read = || {
        core.survey_vehicle(vehicle()).unwrap();
        core.connect_bench(Some(1)).unwrap();
        core.read_module(ModuleReadRequest {
            ecu_family: "SYNTHMOD".into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: vehicle(),
        })
        .unwrap();
        let file = core.get_session_report_json().unwrap();
        serde_json::from_str::<serde_json::Value>(&file).unwrap()
    };
    assert_eq!(read()["application"], "ProwlOne DX");
    core.start_new_session();
    let mut kept = read();
    assert_eq!(kept["application"], "ProwlOne DX");

    let base = std::env::temp_dir().join(format!("prowlone-written-by-{}", std::process::id()));
    let folder = crate::session_report_service::autosave_folder(&base);
    std::fs::create_dir_all(&folder).unwrap();
    // The history leaves the bench's sessions out: these stand for a car's.
    kept["session_mode"] = serde_json::json!("real");
    kept["session_started_unix_ms"] = serde_json::json!(2);
    std::fs::write(folder.join("prowlone-session-2.json"), kept.to_string()).unwrap();
    // A file from before 2.2.1 has the version alone.
    kept.as_object_mut().unwrap().remove("application");
    kept["application_version"] = serde_json::json!("1.2.27");
    kept["session_started_unix_ms"] = serde_json::json!(1);
    std::fs::write(folder.join("prowlone-session-1.json"), kept.to_string()).unwrap();
    let reader = AppCore {
        session: Mutex::new(SessionService::with_library(library())),
        ..AppCore::new()
    };
    reader.survey_vehicle(vehicle()).unwrap();
    let history = reader.get_session_history(None, || Ok(base.clone()));
    std::fs::remove_dir_all(&base).ok();
    let written: Vec<Option<String>> = history
        .unwrap()
        .sessions
        .into_iter()
        .map(|session| session.written_by)
        .collect();
    let this = format!("ProwlOne DX {}", env!("CARGO_PKG_VERSION"));
    assert_eq!(written, [Some(this), Some("1.2.27".to_string())]);
}

/// The list of every car's sessions has a code by its number; the session that
/// is opened has it in the words of its own car's data, whatever car is in
/// hand, or none (2026-12-31).
#[test]
fn a_kept_session_of_any_car_is_worded_when_it_is_opened() {
    const WORDS: &str =
        include_str!("../../../../fixtures/knowledge/synthetic/f9_dtc_descriptions.xml");
    let adapter = DtcDescriptionAdapter::new(synthetic_source("bench-dtc", WORDS)).unwrap();
    let words = serde_json::to_string(&adapter.parse(WORDS).unwrap()).unwrap();
    let mut all = manifests(PLATFORM, RUN_PROFILE, "", CCF, DIDS);
    all.push(("dtc.json".into(), words));
    let (kept, read) = (1..60)
        .find_map(|scenario| {
            let core = AppCore {
                session: Mutex::new(SessionService::with_library(library_from(&all))),
                ..AppCore::new()
            };
            core.survey_vehicle(vehicle()).unwrap();
            core.connect_bench(Some(scenario)).unwrap();
            let read = core
                .read_module(ModuleReadRequest {
                    ecu_family: "SYNTHMOD".into(),
                    kind: ModuleReadKind::FaultCodes,
                    identifier: None,
                    context: vehicle(),
                })
                .unwrap();
            let file = core.get_session_report_json().unwrap();
            let kept: serde_json::Value = serde_json::from_str(&file).unwrap();
            let is_worded = read.dtcs.iter().any(|dtc| dtc.description.is_some());
            is_worded.then_some((kept, read))
        })
        .expect("some scenario has a fault the data have a word for");
    let base = std::env::temp_dir().join(format!("prowlone-kept-one-{}", std::process::id()));
    let folder = crate::session_report_service::autosave_folder(&base);
    std::fs::create_dir_all(&folder).unwrap();
    // The history leaves the bench's sessions out: this one stands for a car's.
    let mut kept = kept;
    kept["session_mode"] = serde_json::json!("real");
    kept["session_started_unix_ms"] = serde_json::json!(1);
    std::fs::write(folder.join("prowlone-session-1.json"), kept.to_string()).unwrap();
    // No car was described to this one.
    let reader = AppCore {
        session: Mutex::new(SessionService::with_library(library_from(&all))),
        ..AppCore::new()
    };
    let every = reader.get_every_session(|| Ok(base.clone()));
    let one = reader.get_kept_session(1, || Ok(base.clone()));
    let gone = reader.get_kept_session(2, || Ok(base.clone()));
    // The same session carried here in a file, out of the folder and by another name (2027-01-01).
    let elsewhere = base.join("from another computer.json");
    std::fs::rename(folder.join("prowlone-session-1.json"), &elsewhere).unwrap();
    let carried = reader.open_session_file(&elsewhere).unwrap();
    let missing = reader.open_session_file(&base.join("none.json")).unwrap();
    std::fs::remove_dir_all(&base).ok();
    let every = every.unwrap();
    let [bare] = every.sessions.as_slice() else {
        panic!("{every:?}");
    };
    let one = one.unwrap().expect("its file is there");
    assert_eq!(gone, Ok(None));
    assert_eq!(carried.state, app_contracts::SessionFileState::Opened);
    assert_eq!(carried.session.as_ref(), Some(&one));
    assert_eq!(
        (missing.state, missing.session),
        (app_contracts::SessionFileState::Unreadable, None)
    );
    let car = one.car.as_ref().expect("its file says whose it is");
    assert_eq!(car.vehicle, vehicle());
    let codes = |of: &app_contracts::KeptSession| -> Vec<(String, Option<String>)> {
        let its = of.codes.iter();
        its.map(|code| (code.dtc.code.clone(), code.dtc.description.clone()))
            .collect()
    };
    let said: Vec<(String, Option<String>)> = read
        .dtcs
        .iter()
        .map(|dtc| (dtc.code.clone(), dtc.description.clone()))
        .collect();
    assert_eq!(codes(&one), said);
    let numbers: Vec<(String, Option<String>)> =
        said.into_iter().map(|(code, _)| (code, None)).collect();
    assert_eq!(codes(bare), numbers);
}

/// Finding 11: a folder of sessions that cannot be read is said so, and not
/// taken for a car with no sessions; a folder that is not there yet is.
#[test]
fn a_history_folder_that_cannot_be_read_is_said_so_and_not_called_empty() {
    let core = AppCore {
        session: Mutex::new(SessionService::with_library(library())),
        ..AppCore::new()
    };
    core.survey_vehicle(vehicle()).unwrap();
    let base = std::env::temp_dir().join(format!(
        "prowlone-history-unreadable-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&base).unwrap();
    let none = core.get_session_history(None, || Ok(base.clone())).unwrap();
    assert!(none.kept && none.sessions.is_empty(), "{none:?}");
    std::fs::write(
        crate::session_report_service::autosave_folder(&base),
        "a file where the folder should be",
    )
    .unwrap();
    let failed = core.get_session_history(None, || Ok(base.clone()));
    assert!(failed.is_err(), "{failed:?}");
    // The file taken away and the folder there, empty: no session, and no fault -
    // asked again in the same run of the application.
    let folder = crate::session_report_service::autosave_folder(&base);
    std::fs::remove_file(&folder).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    let empty = core.get_session_history(None, || Ok(base.clone()));
    std::fs::remove_dir_all(&base).ok();
    let empty = empty.unwrap();
    assert!(
        empty.kept && empty.sessions.is_empty() && empty.unreadable == 0,
        "{empty:?}"
    );
}
