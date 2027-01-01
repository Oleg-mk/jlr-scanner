//! What the car says of its own ignition (`ADR-0063`), from the data that
//! know which module tells it to the word itself: the bench's car, with the
//! answers of two of its modules made up.

use super::*;
use crate::adapter_service::lock_service;
use app_contracts::{IgnitionPosition, IgnitionSnapshot, IgnitionState};
use std::collections::BTreeMap;

const ENGINE: u32 = 0x7E0;
const BODY: u32 = 0x726;

/// The bench's car whose modules say of the ignition what they are told to,
/// and where nothing is told, what the bench says.
struct Saying {
    inner: Box<dyn BenchBus>,
    words: Words,
}

#[derive(Clone, Default)]
struct Words {
    told: Arc<Mutex<BTreeMap<u32, Vec<u8>>>>,
    asked: Arc<Mutex<Vec<u32>>>,
}

impl Words {
    fn on(core: &AppCore) -> Self {
        let words = Self::default();
        let mut bench = core.bench.lock().unwrap();
        let inner = std::mem::replace(&mut *bench, Box::new(EmptyBench) as Box<dyn BenchBus>);
        *bench = Box::new(Saying {
            inner,
            words: words.clone(),
        });
        words
    }

    fn say(&self, module: u32, answer: &[u8]) {
        self.told.lock().unwrap().insert(module, answer.to_vec());
    }

    /// Who has been asked since this was last looked at.
    fn asked(&self) -> Vec<u32> {
        std::mem::take(&mut *self.asked.lock().unwrap())
    }
}

impl BenchBus for Saying {
    fn on_frame(&mut self, route: BenchRoute, frame: &CanFrame) -> Vec<CanFrame> {
        if route != BenchRoute::HsCan || frame.data[..4] != [0x03, 0x22, 0xDD, 0x06] {
            return self.inner.on_frame(route, frame);
        }
        let module = frame.id.value();
        self.words.asked.lock().unwrap().push(module);
        let Some(answer) = self.words.told.lock().unwrap().get(&module).cloned() else {
            return self.inner.on_frame(route, frame);
        };
        let mut data = [0u8; 8];
        data[0] = answer.len() as u8;
        data[1..=answer.len()].copy_from_slice(&answer);
        let id = transport_api::CanId::standard(module as u16 + 8).unwrap();
        vec![CanFrame::new(0, route.as_str(), id, data).unwrap()]
    }

    fn tick(&mut self, route: BenchRoute) -> Vec<CanFrame> {
        self.inner.tick(route)
    }

    fn describe(&self) -> String {
        self.inner.describe()
    }
}

/// The made-up car with an engine's module and a body's, both of which have
/// the number in the data.
fn car() -> AppCore {
    let body = "<module_fitment><module><module_code_name acronym=\"BCM\" ISOName=\"BCM\">\
        BCM_SYSTEM_A</module_code_name><address type=\"can_tx\" session=\"diag\">0x726</address>\
        <address type=\"can_rx\" session=\"diag\">0x72E</address><network>CAN_HS</network>\
        <fitment>mandatory</fitment></module>";
    let platform = PLATFORM
        .replace("SYNTHMOD", "PCM")
        .replacen("<module_fitment>", body, 1);
    let number = |module: &str| {
        format!(
            "<KeyedData id=\"DID 0xDD06 {module}\"><Properties><enable><STRING-TEST-TACTIC \
             id=\"module\"><Properties><string2>{module}</string2></Properties></STRING-TEST-TACTIC>\
             </enable><keySize>56582</keySize><dataSize>1</dataSize></Properties><ReadParameter \
             id=\"1\" mask=\"31\"><Properties><name>Power mode</name></Properties></ReadParameter>\
             </KeyedData></KeyedDataRecordContainer>"
        )
    };
    let end = "</KeyedDataRecordContainer>";
    let dids = DIDS
        .replacen(end, &number("PCM"), 1)
        .replacen(end, &number("BCM"), 1);
    let all = manifests(&platform, RUN_PROFILE, "", CCF, &dids);
    core_at(library_from(&all), vehicle())
}

#[test]
fn the_ignition_is_what_the_cars_own_modules_say_it_is() {
    let core = car();
    let words = Words::on(&core);
    let ask = || core.read_ignition(vehicle()).unwrap();
    let said = |one: &IgnitionSnapshot| (one.position, one.ecu_family.clone().unwrap_or_default());

    // The engine's module first, as SDD asks it, and no other where it tells.
    assert_eq!(
        said(&ask()),
        (Some(IgnitionPosition::Running), "PCM".into())
    );
    words.say(ENGINE, &[0x62, 0xDD, 0x06, 0x64]);
    let accessory = ask();
    assert_eq!(
        said(&accessory),
        (Some(IgnitionPosition::Accessory), "PCM".into())
    );
    assert_eq!(said(&ask()), said(&accessory));
    assert_eq!(words.asked(), [ENGINE; 3]);

    // It does not tell for now: the body's does, and is then the first asked.
    words.say(ENGINE, &[0x7F, 0x22, 0x22]);
    words.say(BODY, &[0x62, 0xDD, 0x06, 0x60]);
    assert_eq!(said(&ask()), (Some(IgnitionPosition::Off), "BCM".into()));
    words.say(BODY, &[0x62, 0xDD, 0x06, 0x66]);
    assert_eq!(said(&ask()), (Some(IgnitionPosition::On), "BCM".into()));
    assert_eq!(words.asked(), [ENGINE, BODY, BODY]);

    // Neither has such a number, and neither is asked for it again.
    words.say(ENGINE, &[0x7F, 0x22, 0x31]);
    words.say(BODY, &[0x7F, 0x22, 0x31]);
    assert_eq!(ask().state, IgnitionState::NotTold);
    assert_eq!(words.asked(), [BODY, ENGINE]);
    assert_eq!(ask().state, IgnitionState::NotTold);
    assert!(words.asked().is_empty());

    // It waits for nobody.
    let held = lock_service(&core.adapter);
    assert_eq!(ask().state, IgnitionState::Busy);
    drop(held);

    // The session keeps every word that was another than the one before it.
    core.identify_vehicle().unwrap();
    let file: serde_json::Value =
        serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let kept: Vec<&str> = file["ignition_reads"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["position"].as_str().unwrap())
        .collect();
    assert_eq!(kept, ["RUNNING", "ACCESSORY", "OFF", "ON"]);
}
