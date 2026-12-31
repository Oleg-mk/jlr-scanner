//! What a record of the airbags' module says (`ADR-0060`), on records made up
//! for the test in two kinds made up for it: neither is a car's.

use app_contracts::{
    Crash, CrashBelt, CrashFired, CrashFrom, CrashMoment, CrashOutcome, CrashPart, CrashSeat,
};
use diagnostic_session::crash_record::{told, CrashLayout, CrashTold};
use knowledge::CrashRecordParts;

const KINDS: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_crash_record.json");

/// A kind whose numbers have their lowest byte first, whose moments go round
/// and round, and whose beginning may be three bytes earlier.
fn round_and_round() -> CrashLayout {
    kind(0)
}

/// A kind that says for what kind of hit each thing was fired, and the changes
/// of speed one by one.
fn one_by_one() -> CrashLayout {
    kind(1)
}

fn kind(place: usize) -> CrashLayout {
    let parts: CrashRecordParts = serde_json::from_str(KINDS).unwrap();
    parts.layouts.into_iter().nth(place).unwrap()
}

/// These bytes at these places, in an answer full of others.
fn written(length: usize, others: u8, bytes: &[(usize, &[u8])]) -> Vec<u8> {
    let mut answer = vec![others; length];
    for (at, bytes) in bytes {
        answer[*at..at + bytes.len()].copy_from_slice(bytes);
    }
    answer
}

/// A hit from the front and somewhat from the left, 54 to 47 km/h. The round of
/// the moments begins at the fourth of them.
fn from_the_front() -> Vec<u8> {
    let mut answer = written(
        200,
        0xFF,
        &[
            (3, &[0x10, 0x01, 0, 0]),
            (7, &[0x1A, 0x01, 0, 0]),
            // 30 km/h slower in 120 ms, and 14 km/h to the right in 90.
            (11, &(-60i16).to_le_bytes()),
            (13, &240i16.to_le_bytes()),
            (15, &28i16.to_le_bytes()),
            (17, &180i16.to_le_bytes()),
            (100, &30i16.to_le_bytes()),
            (102, &50i16.to_le_bytes()),
            (104, &24i16.to_le_bytes()),
            (106, &[0xFF, 0x7F]),
            (108, &[0xFF, 0x7F, 0xFF, 0xFF]),
            (112, &[0x02, 0, 0x10, 0]),
            (120, &[1, 1, 8, 3, 5, 1]),
        ],
    );
    // The order of time: the fourth, the fifth, the first, the second, the
    // third.
    let moments = [
        (80u32, 5400u16, 40u8, 0u8),
        (85, 5450, 40, 0),
        (90, 5500, 30, 0),
        (95, 5200, 0, 1),
        (100, 4700, 0, 1),
    ];
    for (place, (clock, speed, pedal, brake)) in [3, 4, 0, 1, 2].into_iter().zip(moments) {
        let at = 40 + 10 * place;
        answer[at..at + 4].copy_from_slice(&clock.to_le_bytes());
        answer[at + 4..at + 6].copy_from_slice(&speed.to_be_bytes());
        answer[at + 6..at + 8].copy_from_slice(&[pedal, brake]);
    }
    answer
}

/// A hit from the left while the car stood.
fn from_the_left() -> Vec<u8> {
    written(
        60,
        0,
        &[
            (0, &[90]),
            (1, &[2, 40]),
            (3, &[0, 5, 11, 19, 17]),
            (16, &[1, 1, 255]),
            // The airbag at the wheel has a time and no kind of hit.
            (20, &[0, 9, 0, 12, 0, 14]),
            (30, &[255, 2, 2]),
            (40, &[2]),
            (41, &[0, 7, 0, 7]),
            (45, &[0, 1, 0x11, 0x70]),
        ],
    )
}

fn crash(told: CrashTold) -> Crash {
    match told {
        CrashTold::Crash(crash) => *crash,
        other => panic!("{other:?}"),
    }
}

fn fired(crash: &Crash) -> Vec<(CrashPart, f64)> {
    let fired = crash.fired.iter().flatten();
    fired.map(|one| (one.part, one.after)).collect()
}

#[test]
fn a_whole_record_says_what_happened_in_the_order_of_time() {
    let its = crash(told(&round_and_round(), &from_the_front()));
    let moment = |before, speed, pedal, brake| CrashMoment {
        before,
        speed: Some(speed),
        pedal: Some(pedal),
        brake: Some(brake),
    };
    let belt = |seat, is_on| CrashBelt {
        seat,
        is_on: Some(is_on),
    };
    assert_eq!(
        its,
        Crash {
            is_complete: true,
            outcome: CrashOutcome::Airbags,
            from: Some(CrashFrom::FrontLeft),
            rolled_over: false,
            change: Some(30.0),
            within: Some(120.0),
            moments: vec![
                moment(2.0, 54.0, 20.0, false),
                moment(1.5, 54.5, 20.0, false),
                moment(1.0, 55.0, 15.0, false),
                moment(0.5, 52.0, 0.0, true),
                moment(0.0, 47.0, 0.0, true),
            ],
            // The second stage of an airbag is the same airbag.
            fired: Some(vec![
                CrashFired {
                    part: CrashPart::DriverBelt,
                    after: 12.0
                },
                CrashFired {
                    part: CrashPart::DriverAirbag,
                    after: 15.0
                },
            ]),
            belts: vec![
                belt(CrashSeat::Driver, true),
                belt(CrashSeat::Passenger, false)
            ],
            ignitions: Some(10),
            odometer: None,
        }
    );
}

#[test]
fn a_record_that_begins_three_bytes_earlier_says_the_same() {
    let kind = round_and_round();
    let whole = from_the_front();
    assert_eq!(told(&kind, &whole[3..]), told(&kind, &whole));
}

#[test]
fn a_record_with_other_words_in_other_places_is_not_understood() {
    let kind = round_and_round();
    let spoilt = |at: usize, by: &[u8]| {
        let mut answer = from_the_front();
        answer[at..at + by.len()].copy_from_slice(by);
        told(&kind, &answer)
    };
    let what = CrashTold::NotUnderstood;
    assert_eq!(spoilt(120, &[7]), what);
    // The brake of one moment, a clock that turns back twice, more moments
    // than there is room for.
    assert_eq!(spoilt(67, &[9]), what);
    assert_eq!(spoilt(80, &[1, 0, 0, 0]), what);
    assert_eq!(spoilt(124, &[6]), what);
    assert_eq!(
        told(&kind, &from_the_front()[..150]),
        told(&kind, &from_the_front())
    );
    assert_eq!(told(&kind, &from_the_front()[..120]), what);
    // The clock says where the round begins, whatever the record's word is.
    assert_eq!(spoilt(123, &[1]), told(&kind, &from_the_front()));
}

#[test]
fn where_nothing_is_written_nothing_is_recorded() {
    let kind = round_and_round();
    for others in [0x00, 0xFF] {
        let blank = written(200, others, &[]);
        assert_eq!(told(&kind, &blank), CrashTold::Nothing);
        // How often the ignition was switched on by now is told all the same.
        let counted = written(200, others, &[(7, &[0x1A, 0x01, 0, 0])]);
        assert_eq!(told(&kind, &counted), CrashTold::Nothing);
        assert_eq!(told(&kind, &counted[3..]), CrashTold::Nothing);
    }
    let empty = written(60, 0, &[(0, &[255]), (43, &[0, 9])]);
    assert_eq!(told(&one_by_one(), &empty), CrashTold::Nothing);
}

#[test]
fn what_was_fired_is_not_told_where_the_idle_lines_say_they_were() {
    let mut answer = from_the_front();
    answer[108..110].copy_from_slice(&24i16.to_le_bytes());
    let its = crash(told(&round_and_round(), &answer));
    assert_eq!((its.outcome, its.fired), (CrashOutcome::Airbags, None));
}

#[test]
fn a_record_that_says_two_things_is_believed_in_neither() {
    let kind = round_and_round();
    let with = |word: u8, driver: i16| {
        let mut answer = from_the_front();
        answer[122] = word;
        for line in [100, 102] {
            answer[line..line + 2].copy_from_slice(&driver.to_le_bytes());
        }
        let its = crash(told(&kind, &answer));
        (its.outcome, its.fired.is_some())
    };
    // An airbag has a time, and the word is that none was fired.
    assert_eq!(with(2, 30), (CrashOutcome::Untold, false));
    // The word is that one was, and no line says which.
    assert_eq!(with(8, 0), (CrashOutcome::Airbags, false));
    assert_eq!(with(4, 0), (CrashOutcome::Others, true));
    assert_eq!(with(0, 30), (CrashOutcome::Airbags, true));
}

#[test]
fn the_side_is_named_only_where_the_sensors_name_it() {
    let kind = round_and_round();
    let with = |sensors: u8, along: i16, across: i16| {
        let mut answer = from_the_front();
        answer[112..116].copy_from_slice(&[sensors, 0, 0, 0]);
        answer[11..13].copy_from_slice(&along.to_le_bytes());
        answer[15..17].copy_from_slice(&across.to_le_bytes());
        let its = crash(told(&kind, &answer));
        (its.from, its.rolled_over)
    };
    assert_eq!(with(2, -60, 10), (Some(CrashFrom::Front), false));
    assert_eq!(with(8, 60, -10), (Some(CrashFrom::Rear), false));
    assert_eq!(with(16, -10, 60), (Some(CrashFrom::Left), false));
    assert_eq!(with(32, 30, -60), (Some(CrashFrom::RearRight), false));
    // No sensor at all, the one opposite, the other corner.
    assert_eq!(with(0, -60, 10), (None, false));
    assert_eq!(with(8, -60, 10), (None, false));
    assert_eq!(with(2 + 32, -60, 28), (Some(CrashFrom::Front), false));
    assert_eq!(with(64, 1, 3), (None, true));
}

#[test]
fn a_line_with_no_kind_of_hit_was_not_fired() {
    let its = crash(told(&one_by_one(), &from_the_left()));
    let side = [
        (CrashPart::LeftSideAirbag, 12.0),
        (CrashPart::LeftCurtain, 14.0),
    ];
    assert_eq!(fired(&its), side);
    assert_eq!(its.outcome, CrashOutcome::Airbags);
    assert_eq!(its.from, Some(CrashFrom::Left));
    assert_eq!((its.change, its.within), (Some(19.0), Some(30.0)));
    let brakes: Vec<_> = its.moments.iter().map(|one| one.brake).collect();
    assert_eq!(brakes, [Some(true), Some(true), None]);
    // A belt that is faulty is neither on nor off.
    assert_eq!(its.belts[0].is_on, None);
    assert_eq!((its.ignitions, its.odometer), (Some(0), Some(70_000.0)));
}
