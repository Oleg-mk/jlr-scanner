//! The loop of a stepped operation, kept in the application core (`ADR-0047`;
//! in the shell until then).
//!
//! A live read, a mileage survey, a passport, a configuration read, a
//! battery read and a routine run are each a start, then one request after
//! another until the run ends. Until 2026-12-05 the interface asked for
//! every one of those requests from a timer of its own, so the pace of a
//! read - and the keep-alive and the way back to the default session of a
//! routine (`ADR-0036`, step 2) - depended on a window that the system may
//! slow down when it is minimised, and on a script that may stop. The loop
//! is here now: the start command hands the run to a thread, the thread
//! takes the same step the interface used to ask for, at the same pace,
//! until the step says the run has ended. The interface reads the state
//! and no longer moves the run.
//!
//! Nothing about a step changes: it is the same function, taking and
//! releasing the same locks, one request over the adapter at a time, so a
//! stop still gets through between two.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// The live read's pace, as the interface kept it (`ADR-0022`, decisions 3
/// and 4): a little faster than the service's own floor, which refuses
/// anything sooner.
pub const LIVE_READ_STEP_EVERY: Duration = Duration::from_millis(60);
/// One module after another, for the reads that walk a list once.
pub const LIST_READ_STEP_EVERY: Duration = Duration::from_millis(40);
/// The reading behind a gateway (`ADR-0036`, amendment of 2026-12-17): the
/// service keeps the gateway's own pause, this is how often it is asked.
pub const SUB_NETWORK_STEP_EVERY: Duration = Duration::from_millis(100);
/// A routine's step: the service decides by its own clock whether it is a
/// keep-alive (due every 1.5 s) or the request for results.
pub const ROUTINE_STEP_EVERY: Duration = Duration::from_millis(1000);

/// The operations that run as a loop, one run of each at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    LiveRead,
    Routine,
    Mileage,
    Passport,
    Ccf,
    Battery,
    SubNetwork,
    FaultRecords,
    StopStart,
    Misfire,
    Gearbox,
    FuelTrim,
    TimingChain,
    AdBlue,
    Gears,
    CrashRecord,
    AlarmMemory,
    TerrainModes,
    CarPast,
    Beyond,
}

/// As many as there are kinds: a new one goes before the last, and is counted
/// by itself (2027-01-02, when one was not).
const KINDS: usize = RunKind::Beyond as usize + 1;

/// One counter per kind: a new run of a kind takes the next number, and a
/// thread still driving the run before it sees the number has moved and
/// leaves, so two threads never drive the same kind.
#[derive(Default)]
pub struct RunDrivers {
    generations: Arc<[AtomicU64; KINDS]>,
}

impl RunDrivers {
    /// Drive a run that has just started: `step` is called every `every`,
    /// measured from the beginning of one step to the beginning of the
    /// next, until it answers `false` - the run has ended - or a newer run
    /// of the same kind has taken over.
    pub fn drive<F>(&self, kind: RunKind, every: Duration, mut step: F) -> JoinHandle<()>
    where
        F: FnMut() -> bool + Send + 'static,
    {
        let generations = Arc::clone(&self.generations);
        let slot = kind as usize;
        let mine = generations[slot].fetch_add(1, Ordering::SeqCst) + 1;
        std::thread::spawn(move || loop {
            if generations[slot].load(Ordering::SeqCst) != mine {
                break;
            }
            let began = Instant::now();
            if !step() {
                break;
            }
            if let Some(rest) = every.checked_sub(began.elapsed()) {
                std::thread::sleep(rest);
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc;

    #[test]
    fn a_run_is_stepped_until_the_step_says_it_has_ended() {
        let drivers = RunDrivers::default();
        let steps = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&steps);
        drivers
            .drive(RunKind::Mileage, Duration::from_millis(1), move || {
                counted.fetch_add(1, Ordering::SeqCst) + 1 < 5
            })
            .join()
            .expect("the driver thread ends by itself");
        assert_eq!(steps.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn a_newer_run_of_the_same_kind_takes_over_from_the_one_before() {
        let drivers = RunDrivers::default();
        let (first_stepped, first_seen) = mpsc::channel();
        // The first run would never end by itself.
        let first = drivers.drive(RunKind::LiveRead, Duration::from_millis(1), move || {
            let _ = first_stepped.send(());
            true
        });
        first_seen
            .recv_timeout(Duration::from_secs(5))
            .expect("the first run is being driven");
        let second = drivers.drive(RunKind::LiveRead, Duration::from_millis(1), || false);
        first
            .join()
            .expect("the first driver leaves once a newer run exists");
        second.join().expect("the second run ends by itself");
    }

    #[test]
    fn runs_of_different_kinds_do_not_end_each_other() {
        let drivers = RunDrivers::default();
        let (stepped, seen) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let routine = drivers.drive(RunKind::Routine, Duration::from_millis(1), move || {
            let _ = stepped.send(());
            // Runs until the test lets it go.
            released.try_recv().is_err()
        });
        seen.recv_timeout(Duration::from_secs(5))
            .expect("the routine is being driven");
        drivers
            .drive(RunKind::Battery, Duration::from_millis(1), || false)
            .join()
            .expect("the battery read ends by itself");
        // The routine is still stepping after another kind came and went.
        seen.recv_timeout(Duration::from_secs(5))
            .expect("the routine is still being driven");
        release.send(()).expect("the routine's step is listening");
        routine
            .join()
            .expect("the routine ends when its step says so");
    }
}
