//! Reading the modules behind a gateway (`ADR-0036`, amendment of
//! 2026-12-17): the multimedia ring of most cars SDD serves, and the second
//! CAN of a few. Such a module has an address of its own and no identifiers
//! on a bus the adapter reaches; the gateway in front of it passes requests
//! on once it is told to, by one routine, to one module at a time.
//!
//! The shell's side of it, beside `routine_run_service`: the run is planned
//! from the survey and from the route the gateway's own reads use, sent only
//! as a prepared reading, and each module is one step - the gateway told to
//! pass requests on, the module's part number and fault codes read, the
//! gateway told to stop - taken and finished under the adapter's lock, so a
//! stop gets through between two modules and never leaves a gateway open.
//! Between two modules the gateway is given the time SDD gives it.
//!
//! What answers from behind a gateway answers with the gateway's own
//! identifiers. So the part number is asked twice, of the gateway before and
//! of the module after: where the two are the same the gateway answered for
//! itself, and its fault codes are told as nobody's. And where the number in
//! the gateway's place is not the one it gave at the first module, it is
//! still passing requests on: it is told to stop, and the run ends there.

use crate::module_read_service::{dtc_summaries, hex, idle, preparation_error};
use app_contracts::{
    AdapterInfo, DiagnosticError, DiagnosticErrorCategory, DiagnosticExecutionStage,
    ModuleReadSnapshot, ModuleReadState, ModuleSurveyEntry, SubNetworkModuleRead,
    SubNetworkOutcome, SubNetworkReadRequest, SubNetworkReadSnapshot, SubNetworkReadState,
    VehicleContextInput, VehicleSurveySnapshot,
};
use diagnostic_environment::{DiagnosticEnvironmentResolution, DiagnosticEnvironmentResolver};
use diagnostic_session::{validation_label, vehicle_context, KnowledgeLibrary};
use mongoose_jlr::{ExchangeTrace, MongooseSubNetworkResult, SubNetworkExchange};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uds_execution::{
    decode_sub_network_answer, prepare_sub_network_read, GatewaysWord, NegativeResponseCode,
    PreparedSubNetworkRead, SubNetworkAnswer, SubNetworkNode, SubNetworkStep,
    GATEWAY_OPENED_BY_ROUTINE, READ_DTC_INFORMATION_CAPABILITY, SUB_NETWORK_READ_OPERATION,
};

/// How long one request of the sequence is given. SDD gives a module of the
/// ring one second.
pub const SUB_NETWORK_STEP_TIMEOUT: Duration = Duration::from_secs(2);
/// How long a gateway is left alone after it was told to stop, as SDD does.
pub const GATEWAY_REST: Duration = Duration::from_millis(2000);
/// And after one that confirmed neither the stop nor the default session: a
/// session without requests is over in five seconds, and the mode with it.
pub const GATEWAY_SESSION_OVER: Duration = Duration::from_millis(6000);
pub const SUB_NETWORK_SCHEMA: &str = "prowlone.sub-network-read";
pub const SUB_NETWORK_SCHEMA_VERSION: u16 = 1;
pub const SUB_NETWORK_SAFETY_CLASS: &str = "SERVICE_ROUTINE";

/// The identifiers a part number is read from, the first the data lists for
/// the module behind the gateway: the assembly as delivered, the core
/// assembly, the software.
const PART_NUMBER_IDENTIFIERS: &[u16] = &[0xF113, 0xF111, 0xF188];
/// How SDD names the record in which a gateway lists the modules on its
/// network, node after node by its address. An X152 of MY14 named itself and
/// the two modules that then answered, and none of the four it then refused
/// to pass requests on to (2026-12-20).
const NETWORK_SNAPSHOT: &str = "Snapshot of the sub-network";
/// How SDD names the values in which a gateway tells of the network behind
/// it. They are ordinary reads of the gateway, kept in the session's file.
const RING_PARAMETERS: &[&str] = &[NETWORK_SNAPSHOT, "Number of nodes following ring break"];

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

/// What the run owes next.
pub enum SubNetworkDue {
    /// An ordinary read of the gateway itself, before anything is opened.
    Gateway { ecu_family: String, identifier: u16 },
    /// One module behind it, over the link the run goes over and no other
    /// (the re-audit of 2026-12-22): what the cable is in after the link
    /// moved is not known to be this car.
    Module {
        index: usize,
        read: Box<PreparedSubNetworkRead>,
    },
    /// Nothing yet: a gateway is being given its time.
    Rest,
}

struct Entry {
    prepared: PreparedSubNetworkRead,
    route_validation: String,
    /// Its gateway does not name it on its network, so it is not asked.
    left_out: bool,
}

struct Run {
    id: u64,
    sub_network: String,
    state: SubNetworkReadState,
    stopping: bool,
    started_unix_ms: u128,
    context: VehicleContextInput,
    adapter: Option<AdapterInfo>,
    gateway_reads: VecDeque<(String, u16)>,
    /// The record each gateway lists its network in, where the data has one.
    snapshots: BTreeMap<String, u16>,
    /// What each gateway named there, by address.
    named: BTreeMap<String, BTreeSet<u16>>,
    entries: Vec<Entry>,
    next: usize,
    current: Option<usize>,
    rest_until: Option<Instant>,
    /// What each gateway calls itself.
    gateways: BTreeMap<String, Vec<GatewaysWord>>,
    /// Why the run ended before its time.
    ended: Option<DiagnosticError>,
    rows: Vec<SubNetworkModuleRead>,
    /// One record per module asked, with every exchange as it went.
    records: Vec<Value>,
    /// Modules the data puts behind a gateway and gives too little of.
    not_planned: Vec<(String, String)>,
    synthetic: bool,
    /// The link to the car the run goes over (the re-audit of 2026-12-22):
    /// every module is asked over this one, or not at all.
    link: u64,
}

pub struct SubNetworkService {
    run: Option<Run>,
    /// What was refused before anything was sent, and for which sub-network.
    refused: Option<(String, DiagnosticError)>,
    /// The record of a run that ended, and whether it was the bench's.
    last_report: Option<(Value, bool)>,
    /// Whether the gateway is given its time: not in a test.
    resting: bool,
    /// A test's hold on the start (2026-12-22); never set outside a test.
    #[cfg(test)]
    pub(crate) pause: Option<crate::Pause>,
}

impl Default for SubNetworkService {
    fn default() -> Self {
        Self {
            run: None,
            refused: None,
            last_report: None,
            resting: true,
            #[cfg(test)]
            pause: None,
        }
    }
}

/// Whether the data puts this module on that sub-network, behind a gateway
/// the operation opens.
fn is_behind(module: &ModuleSurveyEntry, sub_network: &str) -> bool {
    module.logical_network.as_deref() == Some(sub_network)
        && module
            .gateway
            .as_ref()
            .is_some_and(|gateway| gateway.access_method == GATEWAY_OPENED_BY_ROUTINE)
}

impl SubNetworkService {
    pub fn new() -> Self {
        Self::default()
    }

    /// No pauses, for a test that has no gateway to spare.
    #[cfg(test)]
    pub fn without_rest(&mut self) {
        self.resting = false;
    }

    /// How long the gateway is still to be left alone.
    #[cfg(test)]
    pub fn rest_left(&self) -> Duration {
        self.run
            .as_ref()
            .and_then(|run| run.rest_until)
            .map_or(Duration::ZERO, |until| {
                until.saturating_duration_since(Instant::now())
            })
    }

    pub fn is_running(&self) -> bool {
        self.run
            .as_ref()
            .is_some_and(|run| run.state == SubNetworkReadState::Running)
    }

    pub fn snapshot(&self) -> SubNetworkReadSnapshot {
        let mut snapshot = SubNetworkReadSnapshot {
            state: SubNetworkReadState::Idle,
            sub_network: self
                .refused
                .as_ref()
                .map(|(sub_network, _)| sub_network.clone())
                .unwrap_or_default(),
            operation: SUB_NETWORK_READ_OPERATION.into(),
            safety_class: SUB_NETWORK_SAFETY_CLASS.into(),
            route_validation: String::new(),
            planned: 0,
            asked: 0,
            answered: 0,
            current: None,
            modules: Vec::new(),
            error: self.refused.as_ref().map(|(_, error)| error.clone()),
            report_available: self.last_report.is_some(),
        };
        if let Some(run) = &self.run {
            snapshot.state = run.state;
            snapshot.sub_network = run.sub_network.clone();
            snapshot.route_validation = run.route_validation();
            snapshot.planned = run
                .entries
                .iter()
                .filter(|entry| !entry.left_out)
                .count()
                .try_into()
                .unwrap_or(u32::MAX);
            snapshot.asked = run.asked().count().try_into().unwrap_or(u32::MAX);
            snapshot.answered = run
                .rows
                .iter()
                .filter(|row| row.outcome == SubNetworkOutcome::Answered)
                .count()
                .try_into()
                .unwrap_or(u32::MAX);
            snapshot.current = run
                .current
                .and_then(|index| run.entries.get(index))
                .map(|entry| entry.prepared.node().ecu_family().to_string());
            snapshot.modules = run.rows.clone();
            snapshot.error = run.ended.clone();
        }
        snapshot
    }

    /// Nothing was sent: refused before the plan, or nothing to plan. A run
    /// in progress is not the refusal's to end.
    pub fn refuse(&mut self, sub_network: &str, error: DiagnosticError) -> SubNetworkReadSnapshot {
        if self.is_running() {
            let mut snapshot = self.snapshot();
            snapshot.error = Some(error);
            return snapshot;
        }
        self.run = None;
        self.refused = Some((sub_network.to_string(), error));
        self.snapshot()
    }

    /// Plan a run: every module of the survey on that sub-network, where the
    /// routine opens it, the ones every such car has first. A module the data
    /// gives no address, or whose gateway has no route, is recorded with the
    /// reason.
    pub fn start(
        &mut self,
        library: &KnowledgeLibrary,
        survey: &VehicleSurveySnapshot,
        adapter: Option<&AdapterInfo>,
        link: u64,
        request: &SubNetworkReadRequest,
        synthetic: bool,
    ) -> Result<SubNetworkReadSnapshot, DiagnosticError> {
        let car = vehicle_context(&request.context);
        let mut behind: Vec<&ModuleSurveyEntry> = survey
            .modules
            .iter()
            .filter(|module| is_behind(module, &request.sub_network))
            .collect();
        behind.sort_by_key(|module| {
            (
                module.fitment.as_deref() == Some("optional"),
                module.ecu_family.clone(),
            )
        });
        if behind.is_empty() {
            return Err(not_offered(
                "the loaded data puts no module of this car on that sub-network behind a gateway opened by a routine command",
            ));
        }

        let mut entries: Vec<Entry> = Vec::new();
        let mut not_planned = Vec::new();
        for module in behind {
            match plan(library, &car, module) {
                Ok(entry) => entries.push(entry),
                Err(reason) => not_planned.push((module.ecu_family.clone(), reason)),
            }
        }
        if entries.is_empty() {
            let reasons: Vec<String> = not_planned
                .iter()
                .map(|(family, reason)| format!("{family}: {reason}"))
                .collect();
            return Err(not_offered(&reasons.join("; ")));
        }

        let gateways: BTreeSet<&str> = entries
            .iter()
            .map(|entry| entry.prepared.node().gateway_family())
            .collect();
        let mut gateway_reads = VecDeque::new();
        let mut snapshots = BTreeMap::new();
        for family in gateways {
            for identifier in
                DiagnosticEnvironmentResolver::readable_identifiers(library.store(), &car, family)
            {
                let tells = |name: &str| {
                    identifier
                        .parameters
                        .iter()
                        .any(|parameter| parameter.name.starts_with(name))
                };
                if RING_PARAMETERS.iter().any(|name| tells(name)) {
                    gateway_reads.push_back((family.to_string(), identifier.identifier));
                }
                if tells(NETWORK_SNAPSHOT) {
                    snapshots.insert(family.to_string(), identifier.identifier);
                }
            }
        }

        self.refused = None;
        self.last_report = None;
        self.run = Some(Run {
            id: RUN_COUNTER.fetch_add(1, Ordering::Relaxed),
            sub_network: request.sub_network.clone(),
            state: SubNetworkReadState::Running,
            stopping: false,
            started_unix_ms: unix_ms(),
            context: request.context.clone(),
            adapter: adapter.cloned(),
            gateway_reads,
            snapshots,
            named: BTreeMap::new(),
            entries,
            next: 0,
            current: None,
            rest_until: None,
            gateways: BTreeMap::new(),
            ended: None,
            rows: Vec::new(),
            records: Vec::new(),
            not_planned,
            synthetic,
            link,
        });
        Ok(self.snapshot())
    }

    /// The link to the car the run goes over, while one is on.
    pub fn link(&self) -> Option<u64> {
        self.run
            .as_ref()
            .filter(|run| run.state == SubNetworkReadState::Running)
            .map(|run| run.link)
    }

    /// The run stops before the next module, and says why (the re-audit of
    /// 2026-12-22): the link to the car moved under it.
    pub fn interrupt(&mut self, error: DiagnosticError) -> SubNetworkReadSnapshot {
        if let Some(run) = self.run.as_mut() {
            if run.state == SubNetworkReadState::Running {
                run.stopping = true;
                run.ended = Some(error);
            }
        }
        self.snapshot()
    }

    /// The run ends now, between two modules, with the gateway left as after
    /// any and its record ready for the session it was confirmed in: a new
    /// session does not wait for the gateway's rest (the re-audit of
    /// 2026-12-22, finding 03).
    pub fn end_now(&mut self) {
        if let Some(run) = self.run.as_mut() {
            if run.state == SubNetworkReadState::Running {
                run.stopping = true;
                run.state = SubNetworkReadState::Finished;
                self.last_report = Some((run.report(), run.synthetic));
            }
        }
    }

    /// The vehicle of the run, for the gateway's own reads.
    pub fn context(&self) -> Option<VehicleContextInput> {
        self.run.as_ref().map(|run| run.context.clone())
    }

    /// What a gateway answered about itself, as a read of it left it. Where
    /// it names the modules on its network, those it does not name are left
    /// out of the run, and said to be.
    pub fn hear_the_gateway(&mut self, ecu_family: &str, identifier: u16, data_hex: Option<&str>) {
        if let (Some(run), Some(data)) = (self.run.as_mut(), data_hex) {
            run.leave_out_the_unnamed(ecu_family, identifier, data);
        }
    }

    /// The next thing the run owes; `None` when it has ended, and it ends
    /// here, once the last gateway has had its time.
    pub fn next_due(&mut self) -> Option<SubNetworkDue> {
        let run = self.run.as_mut()?;
        if run.state != SubNetworkReadState::Running {
            return None;
        }
        if run.rest_until.is_some_and(|until| Instant::now() < until) {
            return Some(SubNetworkDue::Rest);
        }
        if !run.stopping {
            if let Some((ecu_family, identifier)) = run.gateway_reads.pop_front() {
                return Some(SubNetworkDue::Gateway {
                    ecu_family,
                    identifier,
                });
            }
            while run.entries.get(run.next).is_some_and(|one| one.left_out) {
                run.next += 1;
            }
            if let Some(entry) = run.entries.get(run.next) {
                let index = run.next;
                let said = run
                    .gateways
                    .get(entry.prepared.node().gateway_family())
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                let read = Box::new(entry.prepared.clone().knowing_the_gateway(said));
                run.next += 1;
                run.current = Some(index);
                return Some(SubNetworkDue::Module { index, read });
            }
        }
        run.state = SubNetworkReadState::Finished;
        self.last_report = Some((run.report(), run.synthetic));
        None
    }

    /// What one module's reading brought back.
    pub fn record(
        &mut self,
        library: &KnowledgeLibrary,
        index: usize,
        result: Result<MongooseSubNetworkResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
    ) -> SubNetworkReadSnapshot {
        let resting = self.resting;
        if let Some(run) = self.run.as_mut() {
            let rest = run.record(library, index, result, trace);
            run.rest_until = resting.then(|| Instant::now() + rest);
        }
        self.snapshot()
    }

    /// Stop after the module in flight; the gateway is left as after any.
    pub fn finish(&mut self) -> SubNetworkReadSnapshot {
        if let Some(run) = self.run.as_mut() {
            run.stopping = true;
        }
        self.snapshot()
    }

    /// Handed to the session bundle once, with whether the bench answered.
    pub fn take_report_json(&mut self) -> Option<(String, bool)> {
        self.last_report
            .take()
            .map(|(report, synthetic)| (report.to_string(), synthetic))
    }
}

fn plan(
    library: &KnowledgeLibrary,
    car: &diagnostic_session::VehicleContext,
    module: &ModuleSurveyEntry,
) -> Result<Entry, String> {
    let gateway = module.gateway.as_ref().ok_or("no gateway is recorded")?;
    let family = gateway
        .gateway_family
        .as_deref()
        .ok_or_else(|| format!("{} is not a module of this car's data", gateway.module))?;
    let node = SubNetworkNode::declared(
        &module.ecu_family,
        family,
        &gateway.access_method,
        gateway.node_address.as_deref().unwrap_or_default(),
    )
    .map_err(|error| error.to_string())?;
    let route = library
        .route(car, family, READ_DTC_INFORMATION_CAPABILITY)
        .map_err(|error| error.to_string())?;
    let route_validation = match route.as_ref() {
        DiagnosticEnvironmentResolution::Resolved(plan) => {
            validation_label(plan.validation_state).to_string()
        }
        _ => String::new(),
    };
    let listed = DiagnosticEnvironmentResolver::readable_identifiers(
        library.store(),
        car,
        &module.ecu_family,
    );
    let part_number = PART_NUMBER_IDENTIFIERS
        .iter()
        .find_map(|wanted| listed.iter().find(|entry| entry.identifier == *wanted));
    let prepared =
        prepare_sub_network_read(&route, node, part_number).map_err(|error| error.to_string())?;
    Ok(Entry {
        prepared,
        route_validation,
        left_out: false,
    })
}

impl Run {
    fn route_validation(&self) -> String {
        if self.synthetic {
            "SYNTHETIC".into()
        } else {
            self.entries
                .first()
                .map(|entry| entry.route_validation.clone())
                .unwrap_or_default()
        }
    }

    /// The modules a request was sent for, as far as the run has come.
    fn asked(&self) -> impl Iterator<Item = &SubNetworkModuleRead> {
        self.rows
            .iter()
            .filter(|row| row.outcome != SubNetworkOutcome::NotListed)
    }

    /// The modules a gateway's own list of its network does not name are not
    /// asked: it would refuse to pass the requests on. A list that names none
    /// of the car's decides nothing - the ring may be asleep - and all of
    /// them are asked, as before there was a list.
    fn leave_out_the_unnamed(&mut self, gateway: &str, identifier: u16, data: &str) {
        if self.snapshots.get(gateway) != Some(&identifier) {
            return;
        }
        let named: BTreeSet<u16> = data
            .split_whitespace()
            .filter_map(|byte| u8::from_str_radix(byte, 16).ok())
            .filter(|address| !matches!(address, 0x00 | 0xFF))
            .map(u16::from)
            .collect();
        let behind = |entry: &Entry| entry.prepared.node().gateway_family() == gateway;
        let listed = |entry: &Entry| named.contains(&entry.prepared.node().address());
        if !self
            .entries
            .iter()
            .any(|entry| behind(entry) && listed(entry))
        {
            return;
        }
        for entry in self
            .entries
            .iter_mut()
            .filter(|entry| behind(entry) && !listed(entry))
        {
            entry.left_out = true;
            let row = row_of(&entry.prepared, SubNetworkOutcome::NotListed);
            self.records.push(json!({
                "ecu_family": row.ecu_family,
                "gateway": row.gateway,
                "node_address": row.node_address,
                "outcome": row.outcome,
                "exchanges": [],
                "recorded_unix_ms": unix_ms(),
            }));
            self.rows.push(row);
        }
        self.named.insert(gateway.to_string(), named);
    }

    /// One module's reading on the record. Returns how long its gateway is
    /// to be left alone.
    fn record(
        &mut self,
        library: &KnowledgeLibrary,
        index: usize,
        result: Result<MongooseSubNetworkResult, DiagnosticError>,
        trace: Option<ExchangeTrace>,
    ) -> Duration {
        self.current = None;
        let route_validation = self.route_validation();
        let Some(entry) = self.entries.get(index) else {
            return Duration::ZERO;
        };
        let read = &entry.prepared;
        let mut row = row_of(read, SubNetworkOutcome::Failed);
        row.read.route_validation = route_validation;
        row.read.request_hex = read
            .payload(SubNetworkStep::FaultCodes)
            .map(hex)
            .unwrap_or_default();

        let mut exchanges = Vec::new();
        let mut gateway_left = true;
        let mut ended = None;
        match result {
            Ok(result) => {
                exchanges = result.exchanges.iter().map(exchange_record).collect();
                gateway_left = result.gateway_left;
                row.read.request_reached_bus = result.trace.reached_the_bus();
                tell(&mut row, read, &result, library, &self.context);
                if result.link_lost {
                    ended = Some(end(
                        DiagnosticErrorCategory::AdapterCommunicationFailed,
                        "The link to the adapter was lost and the reading stopped",
                    ));
                } else if result.still_passing_on {
                    ended = Some(end(
                        DiagnosticErrorCategory::UnexpectedResponder,
                        "The gateway was still passing requests on and the reading stopped",
                    ));
                } else if let Some(word) = gateways_own_word(&result) {
                    let known = self.gateways.entry(row.gateway.clone()).or_default();
                    if !known.iter().any(|before| before.question == word.question) {
                        known.push(word);
                    }
                }
            }
            // The route to the gateway did not open: the modules after this
            // one would say the same, and none of it would be about the car.
            Err(error) => {
                row.read.state = ModuleReadState::Failed;
                row.read.error = Some(error.clone());
                ended = Some(error);
            }
        }
        if ended.is_some() {
            self.stopping = true;
            self.ended = ended;
        }

        self.records.push(json!({
            "ecu_family": row.ecu_family,
            "gateway": row.gateway,
            "node_address": row.node_address,
            "outcome": row.outcome,
            "refusal": row.refusal,
            "part_number": row.part_number,
            "gateway_part_number": row.gateway_part_number,
            "told_apart": row.told_apart,
            "fault_codes": row.read.dtcs.iter().map(|dtc| json!({
                "code": dtc.code,
                "failure_type": dtc.failure_type,
                "status": dtc.status,
                "description": dtc.description,
            })).collect::<Vec<_>>(),
            "negative_response": row.read.negative_response,
            "error": row.read.error,
            "exchanges": exchanges,
            "gateway_left": gateway_left,
            "adapter_trace": trace.map(|trace| crate::read_record::adapter_trace(&trace)),
            "recorded_unix_ms": unix_ms(),
        }));
        self.rows.push(row);
        if gateway_left {
            GATEWAY_REST
        } else {
            GATEWAY_SESSION_OVER
        }
    }

    fn report(&self) -> Value {
        json!({
            "schema": SUB_NETWORK_SCHEMA,
            "schema_version": SUB_NETWORK_SCHEMA_VERSION,
            "sub_network_read_id": format!("sub-network-{}", self.id),
            "application_version": env!("CARGO_PKG_VERSION"),
            "operation": SUB_NETWORK_READ_OPERATION,
            "safety_class": SUB_NETWORK_SAFETY_CLASS,
            "sub_network": self.sub_network,
            "route_validation": self.route_validation(),
            "validation": "the fault codes of modules behind a gateway, read through it; an answer comes back with the gateway's identifiers, and told_apart says whether the part number tells the module from its gateway",
            "started_unix_ms": self.started_unix_ms,
            "ended_unix_ms": unix_ms(),
            "vehicle_context": self.context,
            "adapter": self.adapter,
            "planned": self.entries.len(),
            "stopped": self.stopping,
            "ended_early": self.ended,
            "named_by_the_gateway": self.named.iter().map(|(gateway, nodes)| {
                let nodes: Vec<String> = nodes.iter().map(|node| format!("0x{node:02X}")).collect();
                (gateway.clone(), json!(nodes))
            }).collect::<serde_json::Map<_, _>>(),
            "modules": self.records,
            "not_planned": self.not_planned.iter().map(|(family, reason)| json!({
                "ecu_family": family,
                "reason": reason,
            })).collect::<Vec<_>>(),
        })
    }
}

/// The row of one module behind its gateway, with nothing read yet.
fn row_of(read: &PreparedSubNetworkRead, outcome: SubNetworkOutcome) -> SubNetworkModuleRead {
    let mut row = SubNetworkModuleRead {
        ecu_family: read.node().ecu_family().to_string(),
        gateway: read.node().gateway_family().to_string(),
        node_address: format!("0x{:02X}", read.node().address()),
        outcome,
        refusal: None,
        part_number: None,
        gateway_part_number: None,
        told_apart: false,
        read: idle(),
    };
    row.read.ecu_family = row.ecu_family.clone();
    row.read.operation = "Read fault codes".into();
    row.read.route_id = read.transaction().backend_route().to_string();
    row
}

fn exchange_record(exchange: &SubNetworkExchange) -> Value {
    let mut record = json!({
        "step": exchange.step.name(),
        "request": hex(&exchange.request),
        "answer": exchange.answer.as_deref().map(hex),
    });
    if !exchange.late.is_empty() {
        record["late"] = exchange.late.iter().map(|late| hex(late)).collect();
    }
    if let Some(failure) = &exchange.failure {
        record["failure"] = json!(failure);
    }
    record
}

/// What the gateway answered when it was asked for its own part number, and
/// the question: kept only where it gave one.
fn gateways_own_word(result: &MongooseSubNetworkResult) -> Option<GatewaysWord> {
    result
        .exchanges
        .iter()
        .find(|exchange| exchange.step == SubNetworkStep::GatewayPartNumber)
        .and_then(|exchange| {
            let answer = exchange.answer.clone()?;
            (answer.first() != Some(&0x7F)).then(|| GatewaysWord {
                question: exchange.request.clone(),
                answer,
            })
        })
}

/// What the exchanges say of the module, and what they do not.
fn tell(
    row: &mut SubNetworkModuleRead,
    read: &PreparedSubNetworkRead,
    result: &MongooseSubNetworkResult,
    library: &KnowledgeLibrary,
    context: &VehicleContextInput,
) {
    let exchange = |step: SubNetworkStep| {
        result
            .exchanges
            .iter()
            .find(|exchange| exchange.step == step)
    };
    let decoded = |step: SubNetworkStep| {
        exchange(step)
            .and_then(|exchange| exchange.answer.as_deref())
            .map(|bytes| decode_sub_network_answer(read, step, bytes))
    };
    let part_number = |step: SubNetworkStep| match decoded(step) {
        Some(Ok(SubNetworkAnswer::PartNumber(bytes))) => Some(part_number_text(&bytes)),
        _ => None,
    };
    let refusal = |step: SubNetworkStep| match decoded(step) {
        Some(Ok(SubNetworkAnswer::Negative(negative))) => Some(negative.code),
        _ => None,
    };
    let failure = |step: SubNetworkStep| exchange(step).and_then(|said| said.failure.clone());
    row.gateway_part_number = part_number(SubNetworkStep::GatewayPartNumber);

    // The way to the module first: how far the gateway went with it.
    if !matches!(
        decoded(SubNetworkStep::Enter),
        Some(Ok(SubNetworkAnswer::Done))
    ) {
        let asked_itself = exchange(SubNetworkStep::GatewayPartNumber);
        if asked_itself.is_some_and(|said| said.answer.is_none()) {
            row.outcome = SubNetworkOutcome::GatewaySilent;
            fail(
                &mut row.read,
                failure(SubNetworkStep::GatewayPartNumber)
                    .as_deref()
                    .unwrap_or("the gateway did not answer"),
            );
            return;
        }
        row.outcome = SubNetworkOutcome::NotPassedOn;
        row.refusal = refusal(SubNetworkStep::Enter)
            .or_else(|| refusal(SubNetworkStep::OpenSession))
            .map(|code| format!("{code:?}"));
        fail(&mut row.read, "the gateway did not pass the request on");
        return;
    }

    row.part_number = part_number(SubNetworkStep::PartNumber);
    if row.part_number.is_some() && row.part_number == row.gateway_part_number {
        row.outcome = SubNetworkOutcome::GatewayAnswered;
        row.part_number = None;
        fail(
            &mut row.read,
            "the gateway answered for itself: its own part number came back",
        );
        return;
    }
    row.told_apart = row.part_number.is_some() && row.gateway_part_number.is_some();

    row.read.raw_response_hex = exchange(SubNetworkStep::FaultCodes)
        .and_then(|said| said.answer.as_deref())
        .map(hex);
    match decoded(SubNetworkStep::FaultCodes) {
        Some(Ok(SubNetworkAnswer::FaultCodes(report))) => {
            row.outcome = SubNetworkOutcome::Answered;
            row.read.state = ModuleReadState::Succeeded;
            row.read.responder = Some(row.node_address.clone());
            row.read.dtcs = dtc_summaries(&report, Some(library), &row.ecu_family, context);
        }
        // The module has shown that it is there, so the refusal is its own.
        Some(Ok(SubNetworkAnswer::Negative(negative))) if row.told_apart => {
            row.outcome = SubNetworkOutcome::Answered;
            row.read.state = ModuleReadState::Succeeded;
            row.read.responder = Some(row.node_address.clone());
            row.read.negative_response = Some(format!("{:?}", negative.code));
        }
        // It has not, and a gateway refuses for a module that is not there.
        Some(Ok(SubNetworkAnswer::Negative(negative))) => {
            nobody_is_known(row, Some(negative.code));
        }
        Some(Ok(_)) => fail(&mut row.read, "another request's answer came back"),
        Some(Err(error)) => fail(&mut row.read, &error.to_string()),
        None => match failure(SubNetworkStep::FaultCodes) {
            // Something came and broke off, or the adapter failed: not
            // silence, and nothing is said of the module by it.
            Some(broken) => fail(&mut row.read, &broken),
            None if row.part_number.is_some() => {
                row.outcome = SubNetworkOutcome::Answered;
                fail(
                    &mut row.read,
                    "the module gave its part number and no answer about its fault codes",
                );
            }
            None => nobody_is_known(row, refusal(SubNetworkStep::PartNumber)),
        },
    }
}

/// Nobody behind the gateway has answered: silence, the gateway's word for
/// it, or a refusal that may be the gateway's own.
fn nobody_is_known(row: &mut SubNetworkModuleRead, refused: Option<NegativeResponseCode>) {
    match refused {
        None | Some(NegativeResponseCode::NoResponseFromSubnetComponent) => {
            row.outcome = SubNetworkOutcome::Silent;
            row.read.state = ModuleReadState::Failed;
            row.read.error = Some(DiagnosticError {
                category: DiagnosticErrorCategory::NoResponseFromEcu,
                message: "No response from ECU".into(),
                technical_details: Some(format!(
                    "{} passed the request on and nobody answered from {}",
                    row.gateway, row.node_address
                )),
                stage: DiagnosticExecutionStage::ResponseReception,
            });
        }
        Some(code) => {
            row.outcome = SubNetworkOutcome::NotPassedOn;
            row.refusal = Some(format!("{code:?}"));
            fail(
                &mut row.read,
                "refused, and not known to be refused by the module",
            );
        }
    }
}

fn fail(read: &mut ModuleReadSnapshot, details: &str) {
    read.state = ModuleReadState::Failed;
    read.error = Some(DiagnosticError {
        category: DiagnosticErrorCategory::MalformedDiagnosticResponse,
        message: "The module behind the gateway was not read".into(),
        technical_details: Some(details.to_string()),
        stage: DiagnosticExecutionStage::DiagnosticDecode,
    });
}

fn end(category: DiagnosticErrorCategory, message: &str) -> DiagnosticError {
    DiagnosticError {
        category,
        message: message.into(),
        technical_details: None,
        stage: DiagnosticExecutionStage::ResponseReception,
    }
}

/// A part number as text: what the module wrote, its padding taken off; the
/// bytes, where it is no text.
fn part_number_text(bytes: &[u8]) -> String {
    let end = bytes
        .iter()
        .rposition(|byte| !matches!(byte, 0x00 | 0x20 | 0xFF))
        .map_or(0, |last| last + 1);
    let kept = &bytes[..end];
    if kept.iter().all(|byte| (0x20..0x7F).contains(byte)) {
        String::from_utf8_lossy(kept).trim().to_string()
    } else {
        hex(kept)
    }
}

pub fn not_offered(details: &str) -> DiagnosticError {
    let mut error = preparation_error(details.to_string());
    error.message = "The modules behind the gateway are not read".into();
    error
}

fn unix_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_number_is_the_text_the_module_wrote() {
        assert_eq!(part_number_text(b"SYNT-00A000-AA  \0\0"), "SYNT-00A000-AA");
        assert_eq!(part_number_text(&[0x41, 0x01, 0x42, 0x00]), "41 01 42");
        assert_eq!(part_number_text(&[0xFF, 0xFF]), "");
    }
}
