//! What SDD asks of the person around a reset, and when it says the reset is
//! needed (`ADR-0036`, the third amendment of 2026-12-19).
//!
//! The library keeps SDD's own list, in its order and one word a step, with
//! the names of the screens SDD shows before the routine (`sdd-ingest`'s
//! `menu_item`). Here the words become the steps the interface has sentences
//! for, and the screens the occasions they speak of. A step with no sentence
//! here is not left out in silence: the reset that asks for it is not run.

use app_contracts::{RoutineOccasion, RoutineStep};

/// The steps of one reset and what it is needed after.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Around {
    pub(crate) before: Vec<RoutineStep>,
    pub(crate) after: Vec<RoutineStep>,
    pub(crate) occasions: Vec<RoutineOccasion>,
}

/// The steps as the library writes them.
const STEPS: [(&str, RoutineStep); 6] = [
    ("ignition_on", RoutineStep::IgnitionOn),
    ("ignition_off", RoutineStep::IgnitionOff),
    ("gear_park", RoutineStep::GearPark),
    ("wait_10s", RoutineStep::WaitTenSeconds),
    ("clear_codes", RoutineStep::ClearCodes),
    ("read_codes", RoutineStep::ReadCodes),
];

/// The screens that say when a reset is needed, by SDD's names of them. The
/// others say what the reset does, or only ask to go on.
const OCCASIONS: [(&str, RoutineOccasion); 14] = [
    ("DPFCounterReset", RoutineOccasion::OilChanged),
    ("L538PCMOilCounterReset", RoutineOccasion::OilChanged),
    ("L538TCMOilCounterReset", RoutineOccasion::GearboxOilChanged),
    (
        "DPFResetStoredValues",
        RoutineOccasion::ParticulateFilterReplaced,
    ),
    (
        "PCMDDiffPressureSensorReplace",
        RoutineOccasion::FilterPressureSensorReplaced,
    ),
    (
        "DecmFuellingAdaptionReinitialization",
        RoutineOccasion::InjectionPartsReplaced,
    ),
    ("PCMDResetWaterFuel", RoutineOccasion::WaterDrained),
    ("ICCcounterReset", RoutineOccasion::ShortCircuitMended),
    ("AFLSPowerModuleReset", RoutineOccasion::HeadlampWarningLit),
    ("Discwearprotectreset", RoutineOccasion::BrakeDiscsReplaced),
    ("BatteryReplacement", RoutineOccasion::BatteryReplaced),
    (
        "HVACCounterReset",
        RoutineOccasion::RefrigerantCircuitOpened,
    ),
    (
        "DECMAirConReplaceConfirmation",
        RoutineOccasion::AirConditioningServiced,
    ),
    (
        "DECMPumpReplaceConfirmation",
        RoutineOccasion::HighPressurePumpReplaced,
    ),
];

/// A list of the library as steps; `None` where one of them is a step this
/// product has no sentence for.
fn steps(list: &str) -> Option<Vec<RoutineStep>> {
    list.split(',')
        .filter(|word| !word.is_empty())
        .map(|word| {
            STEPS
                .iter()
                .find(|(written, _)| *written == word)
                .map(|(_, step)| *step)
        })
        .collect()
}

fn occasions(screens: &str) -> Vec<RoutineOccasion> {
    let mut found = Vec::new();
    for screen in screens.split(',') {
        let occasion = OCCASIONS
            .iter()
            .find(|(name, _)| *name == screen)
            .map(|(_, occasion)| *occasion);
        if let Some(occasion) = occasion.filter(|occasion| !found.contains(occasion)) {
            found.push(occasion);
        }
    }
    found
}

/// What one record of the library says is asked for around its procedure.
pub(crate) fn around(before: &str, after: &str, screens: &str) -> Option<Around> {
    Some(Around {
        before: steps(before)?,
        after: steps(after)?,
        occasions: occasions(screens),
    })
}

impl Around {
    /// Two procedures of one command on one car: the steps of the one that
    /// asks for more, and the occasions of both.
    pub(crate) fn join(&mut self, other: &Around) {
        if other.before.len() + other.after.len() > self.before.len() + self.after.len() {
            self.before.clone_from(&other.before);
            self.after.clone_from(&other.after);
        }
        for occasion in &other.occasions {
            if !self.occasions.contains(occasion) {
                self.occasions.push(*occasion);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_librarys_words_are_steps_in_their_order() {
        let found = around(
            "gear_park,ignition_on",
            "ignition_off,clear_codes",
            "TCMAdaptionClear",
        )
        .unwrap();
        assert_eq!(
            found.before,
            [RoutineStep::GearPark, RoutineStep::IgnitionOn]
        );
        assert_eq!(
            found.after,
            [RoutineStep::IgnitionOff, RoutineStep::ClearCodes]
        );
        // That screen says what the reset does, and not when it is needed.
        assert!(found.occasions.is_empty());
        assert_eq!(around("", "", ""), Some(Around::default()));
    }

    /// The engine run up, the codes of every module cleared: steps of other
    /// procedures, and this product has no sentence for them.
    #[test]
    fn a_step_with_no_sentence_here_is_not_left_out_in_silence() {
        assert_eq!(around("engine_run", "", ""), None);
        assert_eq!(around("ignition_on", "clear_all_codes", ""), None);
    }

    #[test]
    fn a_screen_says_when_the_reset_is_needed_once() {
        let found = around("", "", "DPFCounterReset,L538PCMOilCounterReset").unwrap();
        assert_eq!(found.occasions, [RoutineOccasion::OilChanged]);
    }

    #[test]
    fn two_procedures_of_one_command_ask_for_the_most_either_does() {
        let mut one = around("ignition_on", "", "DPFResetStoredValues").unwrap();
        let other = around(
            "ignition_on",
            "ignition_off,clear_codes",
            "PCMDDiffPressureSensorReplace",
        )
        .unwrap();
        one.join(&other);
        assert_eq!(one.after, other.after);
        assert_eq!(
            one.occasions,
            [
                RoutineOccasion::ParticulateFilterReplaced,
                RoutineOccasion::FilterPressureSensorReplaced
            ]
        );
    }
}
