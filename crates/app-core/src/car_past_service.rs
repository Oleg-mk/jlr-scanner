//! What the car remembers of its past, asked of its modules (`ADR-0062`).
//!
//! One run for the report a person takes along before buying a car: the car's
//! number of every module that answers, and the few numbers whose names say
//! that they tell of the past (`diagnostic_session::past`). A module that has
//! kept silent is passed over. Where no module has told how long ago the fault
//! codes were erased, the engine is asked for it once by the standard, and
//! with it whether it has finished the tests it makes of itself.
//!
//! The shape is that of the other runs: this owns the plan and what was
//! brought, the core's loop asks for one step at a time.

use crate::both_ways::{EitherRequest, EitherResult};
use crate::gearbox_service::{compared, number_in};
use crate::misfire_service::exchange;
use crate::read_record::{read_record, ReadIdentity, ReadOutcome};
use crate::stop_start_service::prepare;
use app_contracts::{
    AdapterInfo, CarNumberReading, CarPastKind, CarPastRead, CarPastReading, CarPastRequest,
    CarPastSnapshot, CarPastState, DiagnosticError, DiagnosticErrorCategory,
    DiagnosticExecutionStage, EngineOwnTests, ModuleCarNumber, VehicleContextInput,
};
use diagnostic_execution::{prepare_standard_obd_transaction, StandardObdResponder};
use diagnostic_session::car_number::CAR_NUMBER_IDENTIFIER;
use diagnostic_session::past::PastNumber;
use diagnostic_session::{vehicle_context, KnowledgeLibrary};
use mongoose_jlr::ExchangeTrace;
use obd_j1979::{decode_response as decode_standard, J1979Request, J1979Response, ParameterValue};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uds_execution::{decode_response, UdsReadOutcome};

pub const CAR_PAST_SCHEMA: &str = "prowlone.car-past";
pub const CAR_PAST_OPERATION: &str = "CAR_PAST";
pub const CAR_PAST_SAFETY_CLASS: &str = "READ_ONLY";
pub const CAR_PAST_TIMEOUT: Duration = Duration::from_secs(2);

/// The standard's own names for the same: the engine's tests since the codes
/// were erased, and the three counters.
const OWN_TESTS: u8 = 0x01;
const COUNTERS: [(u8, CarPastKind); 3] = [
    (0x21, CarPastKind::LampKilometres),
    (0x30, CarPastKind::ErasedWarmUps),
    (0x31, CarPastKind::ErasedKilometres),
];

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

/// One request the run owes.
pub struct CarPastDue {
    pub index: usize,
    pub ecu_family: String,
    pub request: EitherRequest,
}

/// What a request is for.
enum Asks {
    /// Whose car the module is of, by its place among the numbers.
    CarNumber(usize),
    /// What it counts, each by its place among the readings.
    Numbers(Vec<(usize, PastNumber)>),
    /// The engine, by the standard.
    Engine(J1979Request),
}

struct Entry {
    ecu_family: String,
    asks: Asks,
    request: EitherRequest,
    route_validation: String,
    is_done: bool,
    record: Option<Value>,
}

/// A module, and the car's number it holds.
struct Holder {
    ecu_family: String,
    number: Option<String>,
    is_asked: bool,
}

struct Run {
    id: u64,
    state: CarPastState,
    started_unix_ms: u64,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    /// The car's own number, where it has given one.
    own_number: Option<String>,
    entries: Vec<Entry>,
    readings: Vec<CarPastReading>,
    holders: Vec<Holder>,
    own_tests: Option<EngineOwnTests>,
    synthetic: bool,
}

/// A finished run as it goes into the session's file: whole, and without what
/// a module says of a crash, for the file that is sent.
pub struct CarPastReport {
    pub whole: String,
    pub without_crashes: String,
    pub synthetic: bool,
}

#[derive(Default)]
pub struct CarPastService {
    run: Option<Run>,
    is_reported: bool,
    refusal: Option<DiagnosticError>,
}

impl CarPastService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> CarPastSnapshot {
        let Some(run) = &self.run else {
            return idle_with(self.refusal.clone());
        };
        CarPastSnapshot {
            state: run.state,
            asked: run.entries.iter().filter(|entry| entry.is_done).count() as u32,
            planned: run.entries.len() as u32,
            readings: run.readings.clone(),
            numbers: run.numbers(),
            own_tests: run.own_tests,
            route_validation: run.route_validation(&run.entries[0]).into(),
            error: None,
            report_available: run.has_brought() && !self.is_reported,
        }
    }

    /// Nothing is asked, and the reason is the real one.
    pub fn refuse(&mut self, error: DiagnosticError) -> CarPastSnapshot {
        self.run = None;
        self.refusal = Some(error);
        self.snapshot()
    }

    /// Plan the run over these modules.
    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        request: &CarPastRequest,
        families: &[String],
    ) -> CarPastSnapshot {
        let run = Run::plan(library, adapter, request, families);
        if run.entries.is_empty() {
            return self.refuse(nothing_to_ask());
        }
        self.refusal = None;
        self.is_reported = false;
        self.run = Some(run);
        self.snapshot()
    }

    /// The modules that kept silent are not asked for what is left of them.
    pub fn pass_over(&mut self, silent: &BTreeSet<String>) {
        if let Some(run) = self.running() {
            for index in 0..run.entries.len() {
                let entry = &run.entries[index];
                if !entry.is_done && silent.contains(&entry.ecu_family) {
                    run.settle(index, CarPastRead::NoAnswer);
                }
            }
        }
    }

    /// The next request, and the end of the run where it owes none.
    pub fn next_due(&mut self) -> Option<CarPastDue> {
        let run = self.running()?;
        // Told by a module's own data already: the standard has nothing to add.
        let is_told = run.tells(CarPastKind::ErasedKilometres);
        for entry in &mut run.entries {
            entry.is_done |= is_told && matches!(entry.asks, Asks::Engine(_));
        }
        let Some(index) = run.entries.iter().position(|entry| !entry.is_done) else {
            self.finish();
            return None;
        };
        let entry = &run.entries[index];
        Some(CarPastDue {
            index,
            ecu_family: entry.ecu_family.clone(),
            request: entry.request.clone(),
        })
    }

    /// What one request brought, or that it brought nothing.
    pub fn record(
        &mut self,
        index: usize,
        result: EitherResult,
        trace: Option<&ExchangeTrace>,
        synthetic: bool,
    ) {
        if let Some(run) = self.running() {
            run.synthetic |= synthetic;
            run.record(index, result, trace);
        }
    }

    /// The run is over; what was not read by now was not answered.
    pub fn finish(&mut self) {
        if let Some(run) = self.running() {
            for index in 0..run.entries.len() {
                if !run.entries[index].is_done {
                    run.settle(index, CarPastRead::NoAnswer);
                }
            }
            run.state = CarPastState::Finished;
        }
    }

    /// Handed to the session bundle once.
    pub fn take_report(&mut self) -> Option<CarPastReport> {
        let run = self.run.as_ref()?;
        if run.state != CarPastState::Finished || self.is_reported || !run.has_brought() {
            return None;
        }
        self.is_reported = true;
        let written = |with_crashes: bool| serde_json::to_string(&run.report(with_crashes)).ok();
        Some(CarPastReport {
            whole: written(true)?,
            without_crashes: written(false)?,
            synthetic: run.synthetic,
        })
    }

    fn running(&mut self) -> Option<&mut Run> {
        self.run
            .as_mut()
            .filter(|run| run.state == CarPastState::Running)
    }
}

impl Run {
    fn plan(
        library: &KnowledgeLibrary,
        adapter: Option<&AdapterInfo>,
        request: &CarPastRequest,
        families: &[String],
    ) -> Self {
        let context = &request.context;
        let car = vehicle_context(context);
        let mut run = Self {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            state: CarPastState::Running,
            started_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64),
            context: context.clone(),
            adapter: adapter.cloned(),
            own_number: request
                .vin
                .as_deref()
                .and_then(|vin| number_in(vin.as_bytes())),
            entries: Vec::new(),
            readings: Vec::new(),
            holders: Vec::new(),
            own_tests: None,
            synthetic: false,
        };
        for family in families {
            // One with no way to it is asked nothing.
            let Ok((transaction, route)) = prepare(library, context, family, CAR_NUMBER_IDENTIFIER)
            else {
                continue;
            };
            let asks = Asks::CarNumber(run.holders.len());
            run.holders.push(Holder {
                ecu_family: family.clone(),
                number: None,
                is_asked: false,
            });
            run.owe(family, asks, EitherRequest::Module(transaction), route);
            let mut by_identifier: BTreeMap<u16, Vec<(usize, PastNumber)>> = BTreeMap::new();
            for number in library.past_numbers(&car, family) {
                let its = by_identifier.entry(number.identifier).or_default();
                its.push((run.readings.len(), number.clone()));
                run.readings.push(CarPastReading {
                    ecu_family: family.clone(),
                    kind: number.kind,
                    read: CarPastRead::Waiting,
                    number: None,
                });
            }
            for (identifier, numbers) in by_identifier {
                if let Ok((transaction, route)) = prepare(library, context, family, identifier) {
                    let request = EitherRequest::Module(transaction);
                    run.owe(family, Asks::Numbers(numbers), request, route);
                }
            }
        }
        run.plan_the_standard(library, &car);
        run
    }

    /// The engine by the standard, last of all: it is asked where nobody else
    /// has told, and only at the address the standard has for it.
    fn plan_the_standard(
        &mut self,
        library: &KnowledgeLibrary,
        car: &diagnostic_session::VehicleContext,
    ) {
        let Some((family, (request, response))) = library.engine_by_the_standard(car) else {
            return;
        };
        let pids: Vec<u8> = [OWN_TESTS]
            .into_iter()
            .chain(COUNTERS.map(|(pid, _)| pid))
            .collect();
        let responder = StandardObdResponder::at(request, response);
        let (Some(responder), Ok(request)) = (responder, J1979Request::current_data(&pids)) else {
            return;
        };
        if let Ok(transaction) = prepare_standard_obd_transaction(request, responder) {
            // The route is the module's own: the standard's identifiers are the
            // ones the data have it diagnosed by.
            let its = self.entries.iter().find(|one| one.ecu_family == family);
            let route = its.map(|one| one.route_validation.clone());
            let route = route.unwrap_or_else(|| "SOURCE_BACKED".into());
            let transaction = EitherRequest::Standard(transaction);
            self.owe(family, Asks::Engine(request), transaction, route);
        }
    }

    fn owe(&mut self, family: &str, asks: Asks, request: EitherRequest, route: String) {
        self.entries.push(Entry {
            ecu_family: family.into(),
            asks,
            request,
            route_validation: route,
            is_done: false,
            record: None,
        });
    }

    fn record(&mut self, index: usize, result: EitherResult, trace: Option<&ExchangeTrace>) {
        let request = self.entries[index].request.clone();
        let (record, read) = match (&request, result) {
            (EitherRequest::Module(transaction), EitherResult::Module(result)) => {
                let entry = &self.entries[index];
                let identity = ReadIdentity {
                    context: &self.context,
                    ecu_family: &entry.ecu_family,
                    operation: CAR_PAST_OPERATION,
                    route_validation: self.route_validation(entry),
                    adapter: self.adapter.as_ref(),
                };
                let outcome = match &result {
                    Ok(raw) => ReadOutcome::Answered(raw),
                    Err(error) => ReadOutcome::Failed(error),
                };
                let record = json!(read_record(identity, transaction, outcome, None, trace));
                let brought = result.ok().and_then(|raw| {
                    decode_response(transaction, &raw.raw_diagnostic_response)
                        .ok()
                        .flatten()
                });
                let read = match brought {
                    Some(UdsReadOutcome::DataByIdentifier { data, .. }) => {
                        self.take(index, &data);
                        CarPastRead::Nothing
                    }
                    Some(_) => CarPastRead::Refused,
                    None => CarPastRead::NoAnswer,
                };
                (record, read)
            }
            (EitherRequest::Standard(transaction), EitherResult::Standard(result)) => {
                let record = exchange(transaction, &result, trace);
                let brought = match (&self.entries[index].asks, result) {
                    (Asks::Engine(request), Ok(raw)) => {
                        decode_standard(*request, &raw.raw_diagnostic_response).ok()
                    }
                    _ => None,
                };
                if let Some(J1979Response::CurrentData(values)) = brought {
                    self.take_the_standards(index, &values);
                }
                (record, CarPastRead::NoAnswer)
            }
            _ => return,
        };
        self.entries[index].record = Some(record);
        self.settle(index, read);
    }

    /// What was asked for and is not told by now was left so by this.
    fn settle(&mut self, index: usize, read: CarPastRead) {
        let entry = &mut self.entries[index];
        entry.is_done = true;
        match &entry.asks {
            Asks::CarNumber(place) => self.holders[*place].is_asked = true,
            Asks::Numbers(numbers) => {
                for (place, _) in numbers {
                    let reading = &mut self.readings[*place];
                    if reading.read == CarPastRead::Waiting {
                        reading.read = read;
                    }
                }
            }
            Asks::Engine(_) => {}
        }
    }

    fn take(&mut self, index: usize, data: &[u8]) {
        match &self.entries[index].asks {
            Asks::CarNumber(place) => self.holders[*place].number = number_in(data),
            Asks::Numbers(numbers) => {
                for (place, number) in numbers {
                    if let Some(told) = number.told(data) {
                        let reading = &mut self.readings[*place];
                        reading.read = CarPastRead::Told;
                        reading.number = Some(told);
                    }
                }
            }
            Asks::Engine(_) => {}
        }
    }

    fn take_the_standards(&mut self, index: usize, values: &[obd_j1979::DecodedParameter]) {
        let ecu_family = self.entries[index].ecu_family.clone();
        for (pid, kind) in COUNTERS {
            let its = values.iter().find(|one| one.pid == pid);
            if let Some(ParameterValue::Number(number)) = its.map(|one| &one.value) {
                self.readings.push(CarPastReading {
                    ecu_family: ecu_family.clone(),
                    kind,
                    read: CarPastRead::Told,
                    number: Some(*number),
                });
            }
        }
        let said = |word: &str| {
            let is_so = |one: &&obd_j1979::DecodedParameter| {
                let is_said = matches!(&one.value, ParameterValue::Text(text) if text == word);
                one.pid == OWN_TESTS && is_said
            };
            values.iter().filter(is_so).count() as u32
        };
        let tests = EngineOwnTests {
            done: said("complete"),
            left: said("incomplete"),
        };
        self.own_tests = (tests.done + tests.left > 0).then_some(tests);
    }

    fn tells(&self, kind: CarPastKind) -> bool {
        let is_so = |one: &CarPastReading| one.kind == kind && one.read == CarPastRead::Told;
        self.readings.iter().any(is_so)
    }

    fn has_brought(&self) -> bool {
        self.entries.iter().any(|entry| entry.record.is_some())
    }

    /// Each module's number against the car's own, and against the one most of
    /// them hold where the car has given none.
    fn numbers(&self) -> Vec<CarNumberReading> {
        let own = self.own_number.as_ref().or_else(|| self.held_by_most());
        let its = |one: &Holder| {
            let car_number = match one.is_asked {
                true => compared(one.number.as_ref(), own),
                false => ModuleCarNumber::Waiting,
            };
            CarNumberReading {
                ecu_family: one.ecu_family.clone(),
                car_number,
                other: one.number.clone().filter(|_| {
                    matches!(
                        car_number,
                        ModuleCarNumber::Another | ModuleCarNumber::NotCompared
                    )
                }),
            }
        };
        self.holders.iter().map(its).collect()
    }

    /// The number more modules hold than any other; none where two are held by
    /// as many.
    fn held_by_most(&self) -> Option<&String> {
        let mut held: BTreeMap<&String, usize> = BTreeMap::new();
        for number in self.holders.iter().filter_map(|one| one.number.as_ref()) {
            *held.entry(number).or_default() += 1;
        }
        let most = held.values().copied().max()?;
        let mut its = held.into_iter().filter(|(_, times)| *times == most);
        let (number, _) = its.next()?;
        its.next().is_none().then_some(number)
    }

    fn route_validation<'a>(&self, entry: &'a Entry) -> &'a str {
        match self.synthetic {
            true => "SYNTHETIC",
            false => &entry.route_validation,
        }
    }

    /// The run's record. A module's word on a crash is left out of the one that
    /// is sent, as the record of a crash is (`ADR-0060`).
    fn report(&self, with_crashes: bool) -> Value {
        let is_crash = |one: &CarPastReading| {
            let is_of_one = matches!(one.kind, CarPastKind::Crash | CarPastKind::Crashes);
            is_of_one && one.number.is_some_and(|number| number > 0.0)
        };
        let is_kept = |one: &CarPastReading| with_crashes || !is_crash(one);
        let readings: Vec<_> = self.readings.iter().filter(|one| is_kept(one)).collect();
        let entries = self.entries.iter().filter(|entry| match &entry.asks {
            Asks::Numbers(numbers) => {
                let mut its = numbers.iter().map(|(place, _)| &self.readings[*place]);
                its.all(is_kept)
            }
            _ => true,
        });
        let reads: Vec<_> = entries.filter_map(|entry| entry.record.as_ref()).collect();
        json!({
            "schema": CAR_PAST_SCHEMA,
            "schema_version": 1,
            "run_id": format!("car-past-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": CAR_PAST_OPERATION,
            "safety_class": CAR_PAST_SAFETY_CLASS,
            "route_validation": self.route_validation(&self.entries[0]),
            "validation": "each number as its module gave it; what it tells of is SDD's name for it, and what is made of it is the reader's",
            "started_unix_ms": self.started_unix_ms,
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "crash_signs_left_out": self.readings.len() - readings.len(),
            "readings": readings,
            "numbers": self.numbers(),
            "own_tests": self.own_tests,
            "reads": reads,
        })
    }
}

fn nothing_to_ask() -> DiagnosticError {
    DiagnosticError {
        category: DiagnosticErrorCategory::UnsupportedVehicleProfile,
        message: "The car cannot be asked of its past".into(),
        technical_details: Some("the loaded data have a way to none of its modules".into()),
        stage: DiagnosticExecutionStage::Preparation,
    }
}

fn idle_with(error: Option<DiagnosticError>) -> CarPastSnapshot {
    CarPastSnapshot {
        state: CarPastState::Idle,
        asked: 0,
        planned: 0,
        readings: Vec::new(),
        numbers: Vec::new(),
        own_tests: None,
        route_validation: String::new(),
        error,
        report_available: false,
    }
}
