use app_contracts::{
    AdapterErrorCode, AdapterInfo, AdapterSnapshot, AdapterState, AdapterSummary,
    BoardCommunicationState, BoardInfoEvidence, InterfaceImplementationState, UserFacingError,
    VehicleInterfaceCapability, VehicleValidationState,
};
use diagnostic_execution::PreparedDiagnosticTransaction;
use kline_execution::{PreparedKlineService, PreparedKlineTransaction};
use mongoose_jlr::bench::{BenchTransport, SharedBenchBus};
use mongoose_jlr::MongooseJ1979ReadResult;
use mongoose_jlr::MongooseKlineReadResult;
use mongoose_jlr::{list_vehicle_routes, ConnectorVoltage, MongooseJlrDevice, VehicleRouteId};

/// The status the vendor library words as "Parameter not supported by this
/// device" (`docs/evidence/MONGOOSE_VBATT_2026-11-15.md`).
pub const CONNECTOR_VOLTAGE_UNSUPPORTED: u32 = 1;

/// Below this the connector carries no car's battery (ADR-0030, amended
/// 2026-12-22). A real cable in no car read between 0 and 7.9 V, 130 times;
/// a car's battery reads about 12 V, 11.7 V with its engine off on a
/// tester's car. A reading under it is not handed on as the battery's.
pub const NO_BATTERY_BELOW_MILLIVOLTS: u32 = 9_000;
use mongoose_jlr::{
    ExchangeTrace, MongooseMemoryResult, MongooseSubNetworkResult, MongooseUdsReadResult,
    MongooseUdsServiceResult, ProtocolError, RouteCapture, CAPTURE_IDLE_TIMEOUT,
    CAPTURE_MAX_FRAMES,
};
use mongoose_jlr::{MongooseCalibrationIdentificationResult, MongooseDiagnosticError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use transport_api::{ByteTransport, TransportError};
use transport_dtmonpro::{DtmonproTransport, PassThruDevice, SystemPassThruEnumerator};
use transport_serial::{
    matching_devices, vendor_devices, SerialDevice, SerialTransport, SystemSerialDeviceEnumerator,
    MONGOOSE_JLR_USB_PID, MONGOOSE_JLR_USB_VID,
};
use uds_execution::{
    PreparedMemoryRead, PreparedSubNetworkRead, PreparedUdsService, PreparedUdsTransaction,
};

const ADAPTER_NAME: &str = "MongoosePro JLR";
const TRANSPORT_NAME: &str = "USB CDC / Serial";
/// The cable on SDD's own driver (ADR-0041): the same bytes through the
/// device interface the MongoosePro package's kernel driver exposes.
const PASS_THRU_TRANSPORT_NAME: &str = "USB via the MongoosePro driver (dtmonpro)";
const BACKEND_NAME: &str = "mongoose-jlr";
const VEHICLE_MESSAGE: &str = "No vehicle connected";
/// The bench (ADR-0020) as the adapter panel knows it: a port name no serial
/// device can have, and a transport name the whole interface keys on.
pub const BENCH_PORT: &str = "bench";
pub const BENCH_TRANSPORT: &str = "bench";
const BENCH_NAME: &str = "Virtual vehicle (bench)";
const BENCH_BACKEND: &str = "bench-vehicle";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackendFailure {
    Discovery(String),
    AlreadyInUse(String),
    Open(String),
    Disconnected(String),
    BoardCommunication(String),
    Disconnect(String),
    /// The session holds records of the other kind; a new session comes first.
    SessionMode(String),
    /// The session is busy with the survey the bench is built from.
    SessionBusy(String),
}

pub trait AdapterBackend {
    type Connection;

    fn discover(&self) -> Result<Vec<AdapterSummary>, BackendFailure>;
    /// Devices of the adapter's own vendor that `discover` did not return.
    /// The default is none: only the system backend enumerates hardware.
    fn other_vendor_devices(&self) -> Result<Vec<AdapterSummary>, BackendFailure> {
        Ok(Vec::new())
    }
    fn connect(
        &self,
        adapter: &AdapterSummary,
    ) -> Result<(Self::Connection, BoardInfoEvidence), BackendFailure>;
    fn disconnect(&self, connection: &mut Self::Connection) -> Result<(), BackendFailure>;
}

/// The system's adapters: the serial MongoosePro JLR, and the bench, whose
/// vehicle is shared with the session that describes it (ADR-0020).
#[derive(Clone)]
pub struct SystemAdapterBackend {
    bench: SharedBenchBus,
    /// Faults the next bench connection shows, once (ADR-0043, amended
    /// 2026-11-30): for the fallback and the recovery to run through the
    /// whole stack in a test. Taken at the connect, so a reconnect gets a
    /// bench without them.
    bench_faults: Arc<Mutex<mongoose_jlr::bench::BenchFaults>>,
}

impl SystemAdapterBackend {
    pub fn new(bench: SharedBenchBus) -> Self {
        Self {
            bench,
            bench_faults: Arc::new(Mutex::new(mongoose_jlr::bench::BenchFaults::default())),
        }
    }

    /// The same backend, its next bench connection showing these faults:
    /// a test's way of choking the bench, never the interface's.
    #[cfg(test)]
    pub fn with_bench_faults(self, faults: mongoose_jlr::bench::BenchFaults) -> Self {
        *self
            .bench_faults
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = faults;
        self
    }
}

impl Default for SystemAdapterBackend {
    fn default() -> Self {
        Self::new(mongoose_jlr::bench::share_bus(Box::new(
            transport_api::EmptyBench,
        )))
    }
}

/// One connection — to the adapter on Windows's serial driver, to the adapter
/// on SDD's own driver (ADR-0041), or to the bench; the device code above the
/// transport is the same on all three.
pub enum Link {
    Serial(MongooseJlrDevice<SerialTransport>),
    PassThru(MongooseJlrDevice<DtmonproTransport>),
    Bench(MongooseJlrDevice<BenchTransport>),
}

/// The same call on whichever link is open.
macro_rules! on_link {
    ($link:expr, $device:ident => $call:expr) => {
        match $link {
            Link::Serial($device) => $call,
            Link::PassThru($device) => $call,
            Link::Bench($device) => $call,
        }
    };
}

impl Link {
    fn close(&mut self) -> Result<(), ProtocolError> {
        on_link!(self, device => device.close())
    }

    /// What the adapter did around the last operation (`ADR-0042`).
    fn exchange_trace(&self) -> ExchangeTrace {
        on_link!(self, device => device.exchange_trace().clone())
    }

    /// The voltage at the connector (ADR-0030, amended 2026-11-15).
    fn read_connector_voltage(&mut self) -> Result<ConnectorVoltage, ProtocolError> {
        on_link!(self, device => device.read_connector_voltage())
    }

    fn execute_prepared_calibration_identification(
        &mut self,
        transaction: &PreparedDiagnosticTransaction,
        timeout: Duration,
    ) -> Result<MongooseCalibrationIdentificationResult, MongooseDiagnosticError> {
        on_link!(self, device => device.execute_prepared_calibration_identification(transaction, timeout))
    }

    fn capture_route(
        &mut self,
        route_id: VehicleRouteId,
        duration: Duration,
    ) -> Result<RouteCapture, ProtocolError> {
        on_link!(self, device => device.capture_route(route_id, duration, CAPTURE_IDLE_TIMEOUT, CAPTURE_MAX_FRAMES))
    }

    fn execute_prepared_uds_read(
        &mut self,
        transaction: &PreparedUdsTransaction,
        timeout: Duration,
    ) -> Result<MongooseUdsReadResult, MongooseDiagnosticError> {
        on_link!(self, device => device.execute_prepared_uds_read(transaction, timeout))
    }

    /// One read on a serial line (`ADR-0029` slice B), on any link.
    fn execute_prepared_kline_read(
        &mut self,
        transaction: &PreparedKlineTransaction,
        timeout: Duration,
    ) -> Result<MongooseKlineReadResult, MongooseDiagnosticError> {
        on_link!(self, device => device.execute_prepared_kline_read(transaction, timeout))
    }

    /// One service operation over UDS (`ADR-0036`), on any link.
    fn execute_prepared_uds_service(
        &mut self,
        service: &PreparedUdsService,
        timeout: Duration,
    ) -> Result<MongooseUdsServiceResult, MongooseDiagnosticError> {
        on_link!(self, device => device.execute_prepared_uds_service(service, timeout))
    }

    /// One keep-alive on a routine's route (`ADR-0036`, step 2), on any link.
    fn execute_prepared_uds_keep_alive(
        &mut self,
        service: &PreparedUdsService,
        timeout: Duration,
    ) -> Result<MongooseUdsServiceResult, MongooseDiagnosticError> {
        on_link!(self, device => device.execute_prepared_uds_keep_alive(service, timeout))
    }

    /// The way back on a routine's route (`ADR-0036`, decision 4), on any link.
    fn execute_prepared_uds_leave(
        &mut self,
        service: &PreparedUdsService,
        timeout: Duration,
    ) -> Result<MongooseUdsServiceResult, MongooseDiagnosticError> {
        on_link!(self, device => device.execute_prepared_uds_leave(service, timeout))
    }

    /// One module behind a gateway (`ADR-0036`, amendment of 2026-12-17), on
    /// any link.
    fn execute_prepared_sub_network_read(
        &mut self,
        read: &PreparedSubNetworkRead,
        timeout: Duration,
    ) -> Result<MongooseSubNetworkResult, MongooseDiagnosticError> {
        on_link!(self, device => device.execute_prepared_sub_network_read(read, timeout))
    }

    /// The declared places of a module's memory (`ADR-0067`), on any link.
    fn execute_prepared_memory_read(
        &mut self,
        read: &PreparedMemoryRead,
        timeout: Duration,
    ) -> Result<MongooseMemoryResult, MongooseDiagnosticError> {
        on_link!(self, device => device.execute_prepared_memory_read(read, timeout))
    }

    /// One service operation on a serial line (`ADR-0036`), on any link.
    fn execute_prepared_kline_service(
        &mut self,
        service: &PreparedKlineService,
        timeout: Duration,
    ) -> Result<MongooseKlineReadResult, MongooseDiagnosticError> {
        on_link!(self, device => device.execute_prepared_kline_service(service, timeout))
    }

    fn execute_prepared_j1979_read(
        &mut self,
        transaction: &PreparedDiagnosticTransaction,
        timeout: Duration,
    ) -> Result<MongooseJ1979ReadResult, MongooseDiagnosticError> {
        on_link!(self, device => device.execute_prepared_j1979_read(transaction, timeout))
    }
}

pub struct SystemConnection {
    device: Link,
    /// The firmware said the voltage at the connector is not supported:
    /// not asked again on this connection (ADR-0030, amended 2026-11-15).
    connector_voltage_unsupported: bool,
    /// What the service did to bring the adapter back during the last
    /// operation (ADR-0043, amended 2026-11-30, decision 12), in front of
    /// the device's own trace of it.
    recovery_notes: Vec<String>,
}

fn bench_summary() -> AdapterSummary {
    AdapterSummary {
        name: BENCH_NAME.to_owned(),
        port: BENCH_PORT.to_owned(),
        usb_vid: 0,
        usb_pid: 0,
        serial_number: None,
        driver: None,
    }
}

impl AdapterBackend for SystemAdapterBackend {
    type Connection = SystemConnection;

    /// The cable wherever it is: on Windows's serial driver, or on SDD's own
    /// (ADR-0041). A cable is on one driver at a time, so one adapter appears
    /// once.
    fn discover(&self) -> Result<Vec<AdapterSummary>, BackendFailure> {
        let serial = matching_devices(
            &SystemSerialDeviceEnumerator,
            MONGOOSE_JLR_USB_VID,
            MONGOOSE_JLR_USB_PID,
        );
        let pass_thru = transport_dtmonpro::matching_devices(
            &SystemPassThruEnumerator,
            MONGOOSE_JLR_USB_VID,
            MONGOOSE_JLR_USB_PID,
        );
        found_by_either(
            serial.map_err(|error| error.to_string()),
            pass_thru.map_err(|error| error.to_string()),
        )
    }

    fn other_vendor_devices(&self) -> Result<Vec<AdapterSummary>, BackendFailure> {
        let serial = vendor_devices(&SystemSerialDeviceEnumerator, MONGOOSE_JLR_USB_VID)
            .map_err(|error| BackendFailure::Discovery(error.to_string()))?;
        let pass_thru =
            transport_dtmonpro::vendor_devices(&SystemPassThruEnumerator, MONGOOSE_JLR_USB_VID)
                .unwrap_or_default();
        Ok(merge_summaries(serial, pass_thru)
            .into_iter()
            .filter(|device| device.usb_pid != MONGOOSE_JLR_USB_PID)
            .collect())
    }

    fn connect(
        &self,
        adapter: &AdapterSummary,
    ) -> Result<(Self::Connection, BoardInfoEvidence), BackendFailure> {
        if adapter.port == BENCH_PORT {
            let faults = std::mem::take(
                &mut *self
                    .bench_faults
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()),
            );
            let mut mongoose = MongooseJlrDevice::open(
                BenchTransport::new(self.bench.clone()).with_faults(faults),
            );
            let response = mongoose
                .get_board_info()
                .map_err(|error| BackendFailure::BoardCommunication(error.to_string()))?;
            let evidence = BoardInfoEvidence {
                response_command: format!("0x{:04X}", response.response_command),
                raw_response_hex: encode_hex(&response.raw_board_info),
            };
            return Ok((
                SystemConnection {
                    device: Link::Bench(mongoose),
                    connector_voltage_unsupported: false,
                    recovery_notes: Vec::new(),
                },
                evidence,
            ));
        }
        if on_pass_thru_driver(adapter) {
            let device = PassThruDevice {
                device_path: adapter.port.clone(),
                usb_vid: adapter.usb_vid,
                usb_pid: adapter.usb_pid,
                usb_serial_number: adapter.serial_number.clone(),
            };
            let transport = DtmonproTransport::open(&device).map_err(open_failure)?;
            let (mongoose, evidence) = verify_board(MongooseJlrDevice::open(transport))?;
            return Ok((
                SystemConnection {
                    device: Link::PassThru(mongoose),
                    connector_voltage_unsupported: false,
                    recovery_notes: Vec::new(),
                },
                evidence,
            ));
        }
        let device = SerialDevice {
            port_name: adapter.port.clone(),
            usb_vid: adapter.usb_vid,
            usb_pid: adapter.usb_pid,
            usb_serial_number: adapter.serial_number.clone(),
            driver_service: adapter.driver.clone(),
        };
        let transport = SerialTransport::open(&device).map_err(open_failure)?;
        let (mongoose, evidence) = verify_board(MongooseJlrDevice::open(transport))?;
        Ok((
            SystemConnection {
                device: Link::Serial(mongoose),
                connector_voltage_unsupported: false,
                recovery_notes: Vec::new(),
            },
            evidence,
        ))
    }

    fn disconnect(&self, connection: &mut Self::Connection) -> Result<(), BackendFailure> {
        connection
            .device
            .close()
            .map_err(|error| BackendFailure::Disconnect(error.to_string()))
    }
}

/// Whether an operation's failure is the adapter not answering before
/// anything reached the car (ADR-0043, amended 2026-11-30, decision 12):
/// the open timed out, a stale close timed out again, or the firmware holds
/// a channel it will not free. Since 2026-12-16 also the link itself failing
/// at the open: a cable moved from one car to another restarts on USB, its
/// path stays in the system's list, and the handle held before is dead - the
/// first tester's F-Type was not read for it (decision 17). Any other failure
/// is its own.
fn reconnect_reason<T>(result: &Result<T, MongooseDiagnosticError>) -> Option<String> {
    match result {
        Err(MongooseDiagnosticError::CanConnection(error)) => match error {
            ProtocolError::AdapterUnresponsive { .. }
            | ProtocolError::AdapterStuck { .. }
            | ProtocolError::Transport(transport_api::TransportError::Timeout) => {
                Some(error.to_string())
            }
            error if link_is_dead(error) => Some(error.to_string()),
            _ => None,
        },
        _ => None,
    }
}

/// Why a request that changes the car's state was not sent (the re-audit of
/// 2026-12-22, finding 01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotSent {
    /// No adapter is connected.
    NoAdapter,
    /// The link to the car is not the one the operation was confirmed on: the
    /// cable was taken off or taken up again, or no battery stood behind it.
    LinkMoved,
}

/// Whether a request may have reached the car: everything but a request that
/// was never prepared for the adapter, or whose channel did not open - the
/// two failures that come before anything of it is sent (`uds_live`, the
/// serial line and the gateway's route all open their channel first).
pub fn may_have_reached_the_car(error: &MongooseDiagnosticError) -> bool {
    !matches!(
        error,
        MongooseDiagnosticError::UnsupportedTransaction(_)
            | MongooseDiagnosticError::CanConnection(_)
    )
}

/// The link to the adapter failed, not the adapter's answer: what was opened
/// is not there any more, or the system refuses every call on it.
fn link_is_dead(error: &ProtocolError) -> bool {
    matches!(
        error,
        ProtocolError::Transport(
            transport_api::TransportError::Io(_) | transport_api::TransportError::Closed
        )
    )
}

/// The adapter this service was connected to when the link to it failed
/// (ADR-0043, decision 17): looked for at every discovery, and connected again
/// by itself once the system lists it. The serial number names the cable, the
/// port only the place it was plugged into.
#[derive(Clone, Debug, PartialEq, Eq)]
struct LostAdapter {
    port: String,
    serial_number: Option<String>,
}

impl LostAdapter {
    fn of(adapter: &AdapterInfo) -> Self {
        Self {
            port: adapter.port.clone(),
            serial_number: adapter.serial_number.clone(),
        }
    }

    /// The same cable among these: by its serial number where it has one, on
    /// whatever port; else on the port it was on.
    fn found_among<'a>(&self, adapters: &'a [AdapterSummary]) -> Option<&'a AdapterSummary> {
        adapters.iter().find(
            |adapter| match (&self.serial_number, &adapter.serial_number) {
                (Some(lost), Some(here)) => lost == here,
                _ => adapter.port == self.port,
            },
        )
    }
}

pub struct AdapterService<B: AdapterBackend> {
    backend: B,
    state: AdapterState,
    adapters: Vec<AdapterSummary>,
    selected_adapter_port: Option<String>,
    adapter: Option<AdapterInfo>,
    board_communication: BoardCommunicationState,
    error: Option<UserFacingError>,
    connection: Option<B::Connection>,
    /// The scenario the bench was connected on, while it is the bench.
    bench_scenario: Option<u32>,
    /// Same-vendor devices seen while no adapter of ours was found.
    other_vendor_devices: Vec<AdapterSummary>,
    /// The cable whose link failed while nobody asked for a disconnect.
    lost: Option<LostAdapter>,
    /// Counted on whenever the car at the other end may have changed
    /// (ADR-0036, amended 2026-12-22): a connect, a disconnect, a lost cable,
    /// the bench, a connector with no car's battery on it. Fault codes count
    /// for a clear only on the link they were read on.
    car_link: u64,
}

impl<B: AdapterBackend> AdapterService<B> {
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            state: AdapterState::NoAdapter,
            adapters: Vec::new(),
            selected_adapter_port: None,
            adapter: None,
            board_communication: BoardCommunicationState::Unavailable,
            error: None,
            connection: None,
            bench_scenario: None,
            other_vendor_devices: Vec::new(),
            lost: None,
            car_link: 0,
        }
    }

    /// The link to the car the adapter is on now: see `car_link`.
    pub fn car_link(&self) -> u64 {
        self.car_link
    }

    /// Whatever car was at the other end may not be there any more.
    pub fn car_link_ended(&mut self) {
        self.car_link = self.car_link.wrapping_add(1);
    }

    pub fn snapshot(&self) -> AdapterSnapshot {
        AdapterSnapshot {
            state: self.state,
            adapters: self.adapters.clone(),
            selected_adapter_port: self.selected_adapter_port.clone(),
            adapter: self.adapter.clone(),
            board_communication: self.board_communication,
            capabilities: interface_capabilities(),
            selection_required: self.adapters.len() > 1
                && self.selected_adapter_port.is_none()
                && self.connection.is_none(),
            error: self.error.clone(),
            vehicle_message: VEHICLE_MESSAGE.to_owned(),
            other_vendor_devices: self.other_vendor_devices.clone(),
            // Only while the bench is what is connected: a number left from an
            // earlier bench must not travel with a real adapter.
            bench_scenario: self.is_bench().then_some(self.bench_scenario).flatten(),
        }
    }

    pub fn discover(&mut self) -> AdapterSnapshot {
        // The bench is not on any port: while it is connected, the serial
        // enumeration has nothing to say about it.
        if self.is_bench() {
            return self.snapshot();
        }
        let discovered = match self.backend.discover() {
            Ok(adapters) => adapters,
            Err(error) => {
                self.set_error(error);
                return self.snapshot();
            }
        };

        // Nothing this application can open. Before saying so, ask what else
        // of this vendor is on the machine: an adapter of the right family
        // under the wrong product is the difference between "there is nothing
        // here" and "what you have is not the one". Failing to enumerate them
        // is not a failure to discover, and is passed over in silence.
        self.other_vendor_devices = if discovered.is_empty() {
            self.backend.other_vendor_devices().unwrap_or_default()
        } else {
            Vec::new()
        };

        if self.connection.is_some() {
            let connected_port = self
                .adapter
                .as_ref()
                .map(|adapter| adapter.port.as_str())
                .unwrap_or_default();
            if discovered
                .iter()
                .any(|adapter| adapter.port == connected_port)
            {
                self.adapters = discovered;
                return self.snapshot();
            }

            if let Some(mut connection) = self.connection.take() {
                let _ = self.backend.disconnect(&mut connection);
            }
            self.lost = self.adapter.as_ref().map(LostAdapter::of);
            self.adapters = discovered;
            self.adapter = None;
            self.selected_adapter_port = None;
            self.board_communication = BoardCommunicationState::Unavailable;
            self.state = AdapterState::Error;
            self.error = Some(user_error(BackendFailure::Disconnected(
                "connected adapter is no longer present".to_owned(),
            )));
            return self.snapshot();
        }

        // The cable that was lost is back: it is connected again, as it was
        // before anybody pulled it out.
        if let Some(port) = self
            .lost
            .as_ref()
            .and_then(|lost| lost.found_among(&discovered))
            .map(|adapter| adapter.port.clone())
        {
            return self.take_up_again(port);
        }

        if self.state == AdapterState::Error
            && self
                .error
                .as_ref()
                .is_some_and(|error| error.code == AdapterErrorCode::AdapterDisconnected)
            && discovered.is_empty()
        {
            self.adapters = discovered;
            return self.snapshot();
        }

        self.apply_discovery(discovered);
        self.snapshot()
    }

    /// Connect the lost cable on the port it is on now. What fails while it is
    /// still starting up is not the person's to solve: it stays lost and is
    /// tried again at the next discovery. Another application holding it is.
    fn take_up_again(&mut self, port: String) -> AdapterSnapshot {
        let lost = self.lost.clone();
        let snapshot = self.connect(Some(port));
        if snapshot.state == AdapterState::Connected
            || self
                .error
                .as_ref()
                .is_some_and(|error| error.code == AdapterErrorCode::AdapterAlreadyInUse)
        {
            return snapshot;
        }
        self.mark_lost(lost, snapshot.error);
        self.snapshot()
    }

    /// The panel says the cable is not there, with what the system said of it.
    fn mark_lost(&mut self, lost: Option<LostAdapter>, why: Option<UserFacingError>) {
        let details = why
            .map(|error| error.technical_details.unwrap_or(error.message))
            .unwrap_or_else(|| "the link to the adapter failed".to_owned());
        self.set_error(BackendFailure::Disconnected(details));
        self.lost = lost;
        self.car_link_ended();
    }

    pub fn connect(&mut self, requested_port: Option<String>) -> AdapterSnapshot {
        self.lost = None;
        self.car_link_ended();
        // Leaving the bench for a real adapter: the bench link goes first,
        // so that no state of it survives whatever the enumeration finds.
        if self.is_bench() {
            if let Some(mut connection) = self.connection.take() {
                let _ = self.backend.disconnect(&mut connection);
            }
            self.adapter = None;
            self.board_communication = BoardCommunicationState::Unavailable;
        }
        let discovered = match self.backend.discover() {
            Ok(adapters) => adapters,
            Err(error) => {
                self.set_error(error);
                return self.snapshot();
            }
        };
        self.adapters = discovered;

        let selected = match select_adapter(&self.adapters, requested_port.as_deref()) {
            Ok(Some(adapter)) => adapter,
            Ok(None) => {
                self.state = if self.adapters.is_empty() {
                    AdapterState::NoAdapter
                } else {
                    AdapterState::AdapterDetected
                };
                self.selected_adapter_port = None;
                self.error = None;
                return self.snapshot();
            }
            Err(error) => {
                self.set_error(error);
                return self.snapshot();
            }
        };

        self.state = AdapterState::Connecting;
        self.selected_adapter_port = Some(selected.port.clone());
        self.board_communication = BoardCommunicationState::Pending;
        self.error = None;

        match self.backend.connect(&selected) {
            Ok((connection, board_info)) => {
                self.connection = Some(connection);
                self.adapter = Some(AdapterInfo {
                    name: selected.name.clone(),
                    connection_status: "Connected".to_owned(),
                    port: selected.port.clone(),
                    usb_vid: selected.usb_vid,
                    usb_pid: selected.usb_pid,
                    serial_number: selected.serial_number.clone(),
                    transport: transport_name(&selected).to_owned(),
                    driver: selected.driver.clone(),
                    backend: BACKEND_NAME.to_owned(),
                    board_info,
                });
                self.board_communication = BoardCommunicationState::Verified;
                self.state = AdapterState::Connected;
            }
            Err(error) => {
                self.board_communication = if matches!(error, BackendFailure::BoardCommunication(_))
                {
                    BoardCommunicationState::Failed
                } else {
                    BoardCommunicationState::Unavailable
                };
                self.set_error(error);
            }
        }

        self.snapshot()
    }

    pub fn disconnect(&mut self) -> AdapterSnapshot {
        self.lost = None;
        self.car_link_ended();
        if let Some(mut connection) = self.connection.take() {
            if let Err(error) = self.backend.disconnect(&mut connection) {
                self.set_error(error);
                return self.snapshot();
            }
        }

        self.adapter = None;
        self.board_communication = BoardCommunicationState::Unavailable;
        self.error = None;
        let discovered = self
            .backend
            .discover()
            .unwrap_or_else(|_| self.adapters.clone());
        self.apply_discovery(discovered);
        self.snapshot()
    }

    fn apply_discovery(&mut self, adapters: Vec<AdapterSummary>) {
        self.adapters = adapters;
        self.adapter = None;
        self.board_communication = BoardCommunicationState::Unavailable;
        self.error = None;
        match self.adapters.as_slice() {
            [] => {
                self.state = AdapterState::NoAdapter;
                self.selected_adapter_port = None;
            }
            [adapter] => {
                self.state = AdapterState::AdapterDetected;
                self.selected_adapter_port = Some(adapter.port.clone());
            }
            _ => {
                self.state = AdapterState::AdapterDetected;
                self.selected_adapter_port = None;
            }
        }
    }

    fn set_error(&mut self, failure: BackendFailure) {
        self.state = AdapterState::Error;
        self.error = Some(user_error(failure));
        self.adapter = None;
        self.connection = None;
    }
}

pub type SharedAdapterService = Mutex<AdapterService<SystemAdapterBackend>>;

impl<B: AdapterBackend> AdapterService<B> {
    /// Whether the connection, if any, is the bench rather than an adapter.
    pub fn is_bench(&self) -> bool {
        self.connection.is_some()
            && self
                .adapter
                .as_ref()
                .is_some_and(|adapter| adapter.transport == BENCH_TRANSPORT)
    }

    /// The bench, taken for a cable by whoever asks which of the two is in.
    #[cfg(test)]
    pub fn pass_for_a_cable(&mut self) {
        if let Some(adapter) = &mut self.adapter {
            adapter.transport = "serial".to_owned();
        }
    }

    /// Refuse a switch between the bench and an adapter while the session
    /// holds records of the other kind (ADR-0020).
    pub fn refuse_session_switch(&mut self, wanted: &str) -> AdapterSnapshot {
        // Whatever is connected stays connected: refusing a switch is not a
        // failure of the connection.
        self.error = Some(user_error(BackendFailure::SessionMode(format!(
            "this session already holds {} records; start a new session before connecting the {wanted}",
            if wanted == BENCH_TRANSPORT { "adapter" } else { "bench" }
        ))));
        self.snapshot()
    }

    /// Refuse a bench connection while the session is busy with the survey
    /// the bench would be built from. Answered at once and with a reason:
    /// waiting for that survey held the adapter service with it, so the
    /// panel showed nothing but its empty state for as long as the survey
    /// ran (the owner, 2026-09-18).
    pub fn refuse_bench_while_busy(&mut self) -> AdapterSnapshot {
        self.error = Some(user_error(BackendFailure::SessionBusy(
            "the module survey is still running; it is what the bench answers for".to_owned(),
        )));
        self.snapshot()
    }

    /// Forget a refused switch once a new session has made it moot.
    pub fn clear_session_error(&mut self) {
        if self
            .error
            .as_ref()
            .is_some_and(|error| error.code == AdapterErrorCode::SessionModeMismatch)
        {
            self.error = None;
        }
    }

    /// Connect the bench (ADR-0020): no port, no discovery, the vehicle the
    /// session describes behind a stand-in adapter that answers with the
    /// firmware's own frames. Whatever was connected is closed first.
    pub fn connect_bench(&mut self, scenario: u32) -> AdapterSnapshot {
        if let Some(mut connection) = self.connection.take() {
            let _ = self.backend.disconnect(&mut connection);
        }
        self.lost = None;
        self.car_link_ended();
        self.bench_scenario = Some(scenario);
        let summary = bench_summary();
        self.state = AdapterState::Connecting;
        self.selected_adapter_port = Some(summary.port.clone());
        self.board_communication = BoardCommunicationState::Pending;
        self.error = None;
        match self.backend.connect(&summary) {
            Ok((connection, board_info)) => {
                self.connection = Some(connection);
                self.adapter = Some(AdapterInfo {
                    name: summary.name.clone(),
                    connection_status: "Connected".to_owned(),
                    port: summary.port.clone(),
                    usb_vid: 0,
                    usb_pid: 0,
                    serial_number: None,
                    transport: BENCH_TRANSPORT.to_owned(),
                    driver: None,
                    backend: BENCH_BACKEND.to_owned(),
                    board_info,
                });
                self.board_communication = BoardCommunicationState::Verified;
                self.state = AdapterState::Connected;
            }
            Err(error) => {
                self.board_communication = BoardCommunicationState::Failed;
                self.bench_scenario = None;
                self.set_error(error);
            }
        }
        self.snapshot()
    }
}

impl AdapterService<SystemAdapterBackend> {
    pub fn connected_adapter(&self) -> Option<AdapterInfo> {
        (self.state == AdapterState::Connected)
            .then(|| self.adapter.clone())
            .flatten()
    }

    /// What the adapter did around the operation just executed on this
    /// connection (`ADR-0042`): read right after the call, whatever it
    /// returned, for the read's record.
    pub fn last_exchange_trace(&self) -> Option<ExchangeTrace> {
        self.connection.as_ref().map(|connection| {
            let mut trace = connection.device.exchange_trace();
            let mut recovery = connection.recovery_notes.clone();
            recovery.append(&mut trace.recovery);
            trace.recovery = recovery;
            trace
        })
    }

    pub fn execute_calibration_identification(
        &mut self,
        transaction: &PreparedDiagnosticTransaction,
        timeout: Duration,
    ) -> Option<Result<MongooseCalibrationIdentificationResult, MongooseDiagnosticError>> {
        self.connection.as_mut().map(|connection| {
            connection
                .device
                .execute_prepared_calibration_identification(transaction, timeout)
        })
    }
}

impl AdapterService<SystemAdapterBackend> {
    /// The battery voltage at the connector, as the adapter measures it
    /// (ADR-0030, amended 2026-11-15): `None` without a connection, and
    /// `Some(None)` once the firmware has said the value is not supported on
    /// this connection, so it is not asked again.
    pub fn read_connector_voltage(
        &mut self,
    ) -> Option<Option<Result<ConnectorVoltage, ProtocolError>>> {
        let first = self.ask_connector_voltage()?;
        // The voltage is asked every few seconds, so it is what meets a dead
        // link first: the cable is taken up again here, before the person
        // asks the car anything (ADR-0043, decision 17).
        match &first {
            Some(Err(error)) if link_is_dead(error) => {
                if self.reconnect() {
                    self.ask_connector_voltage()
                } else {
                    Some(first)
                }
            }
            _ => Some(first),
        }
    }

    fn ask_connector_voltage(&mut self) -> Option<Option<Result<ConnectorVoltage, ProtocolError>>> {
        self.connection.as_mut().map(|connection| {
            if connection.connector_voltage_unsupported {
                return None;
            }
            let reading = connection.device.read_connector_voltage();
            if matches!(&reading, Ok(voltage) if voltage.status == CONNECTOR_VOLTAGE_UNSUPPORTED) {
                connection.connector_voltage_unsupported = true;
            }
            Some(reading)
        })
    }

    /// Listen-only capture on one route. Receive-only by construction: the
    /// device method opens the route with the listen-only flag and never
    /// exposes a transmit primitive.
    pub fn capture_route(
        &mut self,
        route_id: VehicleRouteId,
        duration: Duration,
    ) -> Option<Result<RouteCapture, ProtocolError>> {
        self.connection
            .as_mut()
            .map(|connection| connection.device.capture_route(route_id, duration))
    }
}

impl AdapterService<SystemAdapterBackend> {
    /// The operation, and once more after a reconnect when the adapter
    /// stopped answering before anything was sent to the car (ADR-0043,
    /// amended 2026-11-30, decision 12): the channel could not be opened
    /// because a close before it went unanswered, or the firmware holds a
    /// channel it will not free. The transport is closed and opened again,
    /// the board asked, and the operation sent once more; what was done is
    /// in the trace. Nothing is sent twice: the reconnect follows only a
    /// failure of the open.
    fn with_reconnect<T>(
        &mut self,
        run: impl Fn(&mut SystemConnection) -> Result<T, MongooseDiagnosticError>,
    ) -> Option<Result<T, MongooseDiagnosticError>> {
        let connection = self.connection.as_mut()?;
        connection.recovery_notes.clear();
        let first = run(connection);
        let Some(why) = reconnect_reason(&first) else {
            return Some(first);
        };
        let notes = vec![format!(
            "the adapter stopped answering ({why}): the transport closed and opened again, the board asked"
        )];
        self.reconnect();
        let Some(connection) = self.connection.as_mut() else {
            // The reconnect failed: the first error stands, the panel says
            // the cable is not there, and the next discovery that sees it
            // connects it (decision 17).
            return Some(first);
        };
        connection.recovery_notes = notes;
        connection
            .recovery_notes
            .push("reconnected; the operation sent once more".to_string());
        let second = run(connection);
        Some(second)
    }

    /// A request that belongs to one link to the car, over that link, once:
    /// what changes the car's state, over the link it was confirmed on (the
    /// re-audit of 2026-12-22, finding 01), and the look at what it left. Never
    /// on another link and never again after a reconnect. The link is compared
    /// here, under the lock the request is sent under. A channel that did not
    /// open is a request that was not sent; the cable is taken up again for
    /// what follows, the request is not sent again, and the link that comes
    /// back is another one.
    fn once_over<T>(
        &mut self,
        link: u64,
        run: impl FnOnce(&mut SystemConnection) -> Result<T, MongooseDiagnosticError>,
    ) -> Result<Result<T, MongooseDiagnosticError>, NotSent> {
        if self.car_link != link {
            return Err(NotSent::LinkMoved);
        }
        let connection = self.connection.as_mut().ok_or(NotSent::NoAdapter)?;
        connection.recovery_notes.clear();
        let result = run(connection);
        if let Some(why) = reconnect_reason(&result) {
            self.reconnect();
            if let Some(connection) = self.connection.as_mut() {
                connection.recovery_notes = vec![format!(
                    "the adapter stopped answering ({why}): the transport closed and opened again, the board asked; the request was for the link before and was not sent again"
                )];
            }
        }
        Ok(result)
    }

    /// Close what is open and connect the same cable again, wherever the
    /// system lists it now: `false` when it is not there or does not answer
    /// yet, and then it is kept as lost.
    fn reconnect(&mut self) -> bool {
        if self.is_bench() {
            self.connect_bench(
                self.bench_scenario
                    .unwrap_or(bench_vehicle::SCENARIO_DEFAULT),
            );
            return self.connection.is_some();
        }
        let Some(cable) = self.adapter.as_ref().map(LostAdapter::of) else {
            return false;
        };
        // A dead link refuses its close as well: what it says is no news.
        let _ = self.disconnect();
        let port = self
            .backend
            .discover()
            .ok()
            .and_then(|adapters| cable.found_among(&adapters).map(|found| found.port.clone()));
        self.lost = Some(cable);
        match port {
            Some(port) => {
                self.take_up_again(port);
            }
            None => self.mark_lost(self.lost.clone(), None),
        }
        self.connection.is_some()
    }

    /// One prepared read-only UDS request, live (ADR-0015). The device method
    /// accepts nothing but a prepared transaction.
    pub fn execute_uds_read(
        &mut self,
        transaction: &PreparedUdsTransaction,
        timeout: Duration,
    ) -> Option<Result<MongooseUdsReadResult, MongooseDiagnosticError>> {
        self.with_reconnect(|connection| {
            connection
                .device
                .execute_prepared_uds_read(transaction, timeout)
        })
    }

    /// The same read over `link` alone, once: the look at a module after what
    /// changed it says something of this car only over the link the change
    /// went over (the third review, finding 02).
    pub fn execute_uds_read_over(
        &mut self,
        link: u64,
        transaction: &PreparedUdsTransaction,
        timeout: Duration,
    ) -> Result<Result<MongooseUdsReadResult, MongooseDiagnosticError>, NotSent> {
        self.once_over(link, |connection| {
            connection
                .device
                .execute_prepared_uds_read(transaction, timeout)
        })
    }

    /// One prepared read on a serial line, live (`ADR-0029` slice B). The
    /// device method accepts nothing but a transaction `kline-execution`
    /// prepared from a resolved plan.
    pub fn execute_kline_read(
        &mut self,
        transaction: &PreparedKlineTransaction,
        timeout: Duration,
    ) -> Option<Result<MongooseKlineReadResult, MongooseDiagnosticError>> {
        self.connection.as_mut().map(|connection| {
            connection
                .device
                .execute_prepared_kline_read(transaction, timeout)
        })
    }

    /// The same read on a serial line over `link` alone, once.
    pub fn execute_kline_read_over(
        &mut self,
        link: u64,
        transaction: &PreparedKlineTransaction,
        timeout: Duration,
    ) -> Result<Result<MongooseKlineReadResult, MongooseDiagnosticError>, NotSent> {
        self.once_over(link, |connection| {
            connection
                .device
                .execute_prepared_kline_read(transaction, timeout)
        })
    }

    /// One prepared service operation over UDS, live (`ADR-0036`): the
    /// device method accepts nothing but a service `uds-execution` prepared
    /// from a resolved plan. Over `link`, once.
    pub fn execute_uds_command(
        &mut self,
        link: u64,
        service: &PreparedUdsService,
        timeout: Duration,
    ) -> Result<Result<MongooseUdsServiceResult, MongooseDiagnosticError>, NotSent> {
        self.once_over(link, |connection| {
            connection
                .device
                .execute_prepared_uds_service(service, timeout)
        })
    }

    /// One keep-alive on a routine's route, live (`ADR-0036`, step 2): the
    /// extended session a start left open is held by these between steps.
    pub fn execute_uds_keep_alive(
        &mut self,
        link: u64,
        service: &PreparedUdsService,
        timeout: Duration,
    ) -> Result<Result<MongooseUdsServiceResult, MongooseDiagnosticError>, NotSent> {
        self.once_over(link, |connection| {
            connection
                .device
                .execute_prepared_uds_keep_alive(service, timeout)
        })
    }

    /// The way back to the default session once a routine's run has ended
    /// (`ADR-0036`, decision 4), live.
    pub fn execute_uds_leave(
        &mut self,
        link: u64,
        service: &PreparedUdsService,
        timeout: Duration,
    ) -> Result<Result<MongooseUdsServiceResult, MongooseDiagnosticError>, NotSent> {
        self.once_over(link, |connection| {
            connection
                .device
                .execute_prepared_uds_leave(service, timeout)
        })
    }

    /// One module behind a gateway, live (`ADR-0036`, amendment of
    /// 2026-12-17): the gateway told to pass requests on, the module's two
    /// reads, the gateway told to stop - one call, and the gateway is left
    /// before it returns. Over the link the run was confirmed on, once: this
    /// is a command and not a question, and it is never sent again over a
    /// link taken up under it (the re-audit of 2026-12-22, finding 01).
    pub fn execute_sub_network_read(
        &mut self,
        link: u64,
        read: &PreparedSubNetworkRead,
        timeout: Duration,
    ) -> Result<Result<MongooseSubNetworkResult, MongooseDiagnosticError>, NotSent> {
        self.once_over(link, |connection| {
            connection
                .device
                .execute_prepared_sub_network_read(read, timeout)
        })
    }

    /// The declared places of one module's memory, live (`ADR-0067`): the
    /// device method accepts nothing but a reading `uds-execution` prepared,
    /// and the extended session it opens for it is left before it returns.
    /// Over `link`, once: the places are those of the software named over it,
    /// and at the end of another link there may be another car.
    pub fn execute_memory_read(
        &mut self,
        link: u64,
        read: &PreparedMemoryRead,
        timeout: Duration,
    ) -> Result<Result<MongooseMemoryResult, MongooseDiagnosticError>, NotSent> {
        self.once_over(link, |connection| {
            connection
                .device
                .execute_prepared_memory_read(read, timeout)
        })
    }

    /// One prepared service operation on a serial line, live (`ADR-0036`).
    /// Over `link`, once.
    pub fn execute_kline_command(
        &mut self,
        link: u64,
        service: &PreparedKlineService,
        timeout: Duration,
    ) -> Result<Result<MongooseKlineReadResult, MongooseDiagnosticError>, NotSent> {
        self.once_over(link, |connection| {
            connection
                .device
                .execute_prepared_kline_service(service, timeout)
        })
    }

    /// One prepared legislated OBD-II read, live (ADR-0022, decision 7).
    /// The device method accepts nothing but a transaction prepared from the
    /// standard.
    pub fn execute_j1979_read(
        &mut self,
        transaction: &PreparedDiagnosticTransaction,
        timeout: Duration,
    ) -> Option<Result<MongooseJ1979ReadResult, MongooseDiagnosticError>> {
        self.with_reconnect(|connection| {
            connection
                .device
                .execute_prepared_j1979_read(transaction, timeout)
        })
    }
}

pub fn shared_service(bench: SharedBenchBus) -> SharedAdapterService {
    Mutex::new(AdapterService::new(SystemAdapterBackend::new(bench)))
}

pub fn lock_service<'a>(
    state: &'a SharedAdapterService,
) -> MutexGuard<'a, AdapterService<SystemAdapterBackend>> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn select_adapter(
    adapters: &[AdapterSummary],
    requested_port: Option<&str>,
) -> Result<Option<AdapterSummary>, BackendFailure> {
    if let Some(port) = requested_port {
        return adapters
            .iter()
            .find(|adapter| adapter.port == port)
            .cloned()
            .map(Some)
            .ok_or_else(|| {
                BackendFailure::Disconnected(format!("adapter on {port} was not found"))
            });
    }

    match adapters {
        [] => Ok(None),
        [adapter] => Ok(Some(adapter.clone())),
        _ => Ok(None),
    }
}

fn summary_from_device(device: SerialDevice) -> AdapterSummary {
    AdapterSummary {
        name: ADAPTER_NAME.to_owned(),
        port: device.port_name,
        usb_vid: device.usb_vid,
        usb_pid: device.usb_pid,
        serial_number: device.usb_serial_number,
        driver: device.driver_service,
    }
}

/// A cable on SDD's driver: its `port` is the device interface path, opaque
/// above here, and its `driver` names the service that holds it.
fn summary_from_pass_thru(device: PassThruDevice) -> AdapterSummary {
    AdapterSummary {
        name: ADAPTER_NAME.to_owned(),
        port: device.device_path,
        usb_vid: device.usb_vid,
        usb_pid: device.usb_pid,
        serial_number: device.usb_serial_number,
        driver: Some(transport_dtmonpro::DRIVER_SERVICE.to_owned()),
    }
}

/// What both searches found. A search that failed hides nothing of the other's,
/// and is told of only when there is no cable to show.
fn found_by_either(
    serial: Result<Vec<SerialDevice>, String>,
    pass_thru: Result<Vec<PassThruDevice>, String>,
) -> Result<Vec<AdapterSummary>, BackendFailure> {
    let failure = serial.as_ref().err().or(pass_thru.as_ref().err()).cloned();
    let found = merge_summaries(serial.unwrap_or_default(), pass_thru.unwrap_or_default());
    match failure {
        Some(details) if found.is_empty() => Err(BackendFailure::Discovery(details)),
        _ => Ok(found),
    }
}

/// One list: the serial path first, as every build so far listed it, then
/// the cables on SDD's driver.
fn merge_summaries(
    serial: Vec<SerialDevice>,
    pass_thru: Vec<PassThruDevice>,
) -> Vec<AdapterSummary> {
    serial
        .into_iter()
        .map(summary_from_device)
        .chain(pass_thru.into_iter().map(summary_from_pass_thru))
        .collect()
}

fn on_pass_thru_driver(adapter: &AdapterSummary) -> bool {
    adapter.driver.as_deref() == Some(transport_dtmonpro::DRIVER_SERVICE)
}

/// What the panel calls the path the bytes take.
fn transport_name(adapter: &AdapterSummary) -> &'static str {
    if on_pass_thru_driver(adapter) {
        PASS_THRU_TRANSPORT_NAME
    } else {
        TRANSPORT_NAME
    }
}

fn open_failure(error: TransportError) -> BackendFailure {
    let details = error.to_string();
    if looks_like_adapter_in_use(&details) {
        BackendFailure::AlreadyInUse(details)
    } else {
        BackendFailure::Open(details)
    }
}

/// The first exchange on any link: the board asked what it is. A board that
/// does not answer leaves the transport closed behind it.
fn verify_board<T: ByteTransport>(
    mut mongoose: MongooseJlrDevice<T>,
) -> Result<(MongooseJlrDevice<T>, BoardInfoEvidence), BackendFailure> {
    let response = match mongoose.get_board_info() {
        Ok(response) => response,
        Err(error) => {
            let details = error.to_string();
            let _ = mongoose.close();
            return Err(BackendFailure::BoardCommunication(details));
        }
    };
    let evidence = BoardInfoEvidence {
        response_command: format!("0x{:04X}", response.response_command),
        raw_response_hex: encode_hex(&response.raw_board_info),
    };
    Ok((mongoose, evidence))
}

fn interface_capabilities() -> Vec<VehicleInterfaceCapability> {
    let mut capabilities = list_vehicle_routes()
        .iter()
        .map(|route| {
            // ADR-0029: the K-line is read and tested on fixtures; the
            // adapter has opened it on the bench and no module has answered.
            let k_line = matches!(route.id, VehicleRouteId::KLine7 | VehicleRouteId::KLine8);
            VehicleInterfaceCapability {
                id: route.id.as_str().to_owned(),
                name: match route.id {
                    VehicleRouteId::HsCan => "HS-CAN",
                    VehicleRouteId::MsCan => "MS-CAN",
                    VehicleRouteId::KLine7 => "K-line (pin 7)",
                    VehicleRouteId::KLine8 => "K-line (pin 8)",
                }
                .to_owned(),
                pins: route
                    .obd_pins
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join("/"),
                nominal_bitrate: route.bitrate,
                hardware_confirmed: !k_line,
                fixture_tested: true,
                implementation: InterfaceImplementationState::Available,
                vehicle_validation: VehicleValidationState::NotYetValidated,
            }
        })
        .collect::<Vec<_>>();

    capabilities.push(VehicleInterfaceCapability {
        id: "ccp-hs-can".to_owned(),
        name: "CCP HS-CAN".to_owned(),
        pins: "12/13 on X250".to_owned(),
        nominal_bitrate: None,
        hardware_confirmed: false,
        fixture_tested: false,
        implementation: InterfaceImplementationState::UnsupportedByAdapter,
        vehicle_validation: VehicleValidationState::NotApplicable,
    });
    capabilities
}

fn user_error(failure: BackendFailure) -> UserFacingError {
    match failure {
        BackendFailure::Discovery(details) => UserFacingError {
            code: AdapterErrorCode::DiscoveryFailed,
            message: "Unable to detect adapters".to_owned(),
            technical_details: Some(details),
        },
        BackendFailure::AlreadyInUse(details) => UserFacingError {
            code: AdapterErrorCode::AdapterAlreadyInUse,
            message: "Adapter is already in use by another application".to_owned(),
            technical_details: Some(details),
        },
        BackendFailure::Open(details) => UserFacingError {
            code: AdapterErrorCode::UnableToOpenAdapter,
            message: "Unable to open adapter".to_owned(),
            technical_details: Some(details),
        },
        BackendFailure::Disconnected(details) => UserFacingError {
            code: AdapterErrorCode::AdapterDisconnected,
            message: "Adapter disconnected".to_owned(),
            technical_details: Some(details),
        },
        BackendFailure::BoardCommunication(details) => UserFacingError {
            code: AdapterErrorCode::BoardCommunicationFailed,
            message: "Board communication failed".to_owned(),
            technical_details: Some(details),
        },
        BackendFailure::Disconnect(details) => UserFacingError {
            code: AdapterErrorCode::DisconnectFailed,
            message: "Unable to disconnect adapter cleanly".to_owned(),
            technical_details: Some(details),
        },
        BackendFailure::SessionMode(details) => UserFacingError {
            code: AdapterErrorCode::SessionModeMismatch,
            message: "Start a new session before switching between the bench and an adapter"
                .to_owned(),
            technical_details: Some(details),
        },
        BackendFailure::SessionBusy(details) => UserFacingError {
            code: AdapterErrorCode::SessionBusy,
            message: "The modules are being surveyed; the bench is built from what that finds"
                .to_owned(),
            technical_details: Some(details),
        },
    }
}

fn looks_like_adapter_in_use(details: &str) -> bool {
    let details = details.to_ascii_lowercase();
    details.contains("access is denied")
        || details.contains("os error 5")
        || details.contains("permission denied")
        || details.contains("in use")
}

fn encode_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::Arc;
    use transport_serial::MONGOOSE_JLR_LEGACY_USB_PID;

    #[derive(Default)]
    struct FakeState {
        discoveries: VecDeque<Result<Vec<AdapterSummary>, BackendFailure>>,
        other_vendor_devices: Vec<AdapterSummary>,
        connect_result: Option<Result<BoardInfoEvidence, BackendFailure>>,
        disconnect_result: Option<Result<(), BackendFailure>>,
        disconnects: usize,
    }

    #[derive(Clone, Default)]
    struct FakeBackend(Arc<Mutex<FakeState>>);

    impl FakeBackend {
        fn with_discoveries(discoveries: Vec<Result<Vec<AdapterSummary>, BackendFailure>>) -> Self {
            Self(Arc::new(Mutex::new(FakeState {
                discoveries: discoveries.into(),
                ..FakeState::default()
            })))
        }

        fn set_connect_result(&self, result: Result<BoardInfoEvidence, BackendFailure>) {
            self.0.lock().unwrap().connect_result = Some(result);
        }

        fn set_other_vendor_devices(&self, devices: Vec<AdapterSummary>) {
            self.0.lock().unwrap().other_vendor_devices = devices;
        }
    }

    impl AdapterBackend for FakeBackend {
        type Connection = ();

        fn discover(&self) -> Result<Vec<AdapterSummary>, BackendFailure> {
            self.0
                .lock()
                .unwrap()
                .discoveries
                .pop_front()
                .unwrap_or_else(|| Ok(Vec::new()))
        }

        fn other_vendor_devices(&self) -> Result<Vec<AdapterSummary>, BackendFailure> {
            Ok(self.0.lock().unwrap().other_vendor_devices.clone())
        }

        fn connect(
            &self,
            _adapter: &AdapterSummary,
        ) -> Result<(Self::Connection, BoardInfoEvidence), BackendFailure> {
            self.0
                .lock()
                .unwrap()
                .connect_result
                .take()
                .unwrap_or_else(|| Ok(board_info()))
                .map(|evidence| ((), evidence))
        }

        fn disconnect(&self, _connection: &mut Self::Connection) -> Result<(), BackendFailure> {
            let mut state = self.0.lock().unwrap();
            state.disconnects += 1;
            state.disconnect_result.take().unwrap_or(Ok(()))
        }
    }

    fn adapter(port: &str) -> AdapterSummary {
        AdapterSummary {
            name: ADAPTER_NAME.to_owned(),
            port: port.to_owned(),
            usb_vid: MONGOOSE_JLR_USB_VID,
            usb_pid: MONGOOSE_JLR_USB_PID,
            serial_number: Some(format!("SERIAL-{port}")),
            driver: Some("usbser".to_owned()),
        }
    }

    fn board_info() -> BoardInfoEvidence {
        BoardInfoEvidence {
            response_command: "0x8109".to_owned(),
            raw_response_hex: "AA BB".to_owned(),
        }
    }

    /// A device of the adapter's own vendor under a different product — the
    /// older Mongoose JLR where a MongoosePro was expected — is named rather
    /// than passed over, so that the person holding it is told what they have.
    #[test]
    fn a_same_vendor_device_is_named_when_no_adapter_of_ours_is_found() {
        let backend = FakeBackend::with_discoveries(vec![Ok(Vec::new())]);
        backend.set_other_vendor_devices(vec![AdapterSummary {
            name: "Mongoose JLR".to_owned(),
            port: "COM7".to_owned(),
            usb_vid: MONGOOSE_JLR_USB_VID,
            usb_pid: MONGOOSE_JLR_LEGACY_USB_PID,
            serial_number: None,
            driver: None,
        }]);
        let mut service = AdapterService::new(backend);

        let snapshot = service.discover();

        assert_eq!(snapshot.state, AdapterState::NoAdapter);
        assert_eq!(snapshot.adapters, Vec::new());
        let named = &snapshot.other_vendor_devices;
        assert_eq!(named.len(), 1, "{named:?}");
        assert_eq!(named[0].port, "COM7");
        assert_eq!(named[0].usb_pid, MONGOOSE_JLR_LEGACY_USB_PID);
    }

    /// It is only ever a consolation for finding nothing: the moment an
    /// adapter this application can open is present, nothing else is named.
    #[test]
    fn nothing_is_named_once_an_adapter_of_ours_is_there() {
        let backend = FakeBackend::with_discoveries(vec![Ok(vec![adapter("COM3")])]);
        backend.set_other_vendor_devices(vec![AdapterSummary {
            name: "Mongoose JLR".to_owned(),
            port: "COM7".to_owned(),
            usb_vid: MONGOOSE_JLR_USB_VID,
            usb_pid: MONGOOSE_JLR_LEGACY_USB_PID,
            serial_number: None,
            driver: None,
        }]);
        let mut service = AdapterService::new(backend);

        let snapshot = service.discover();

        assert_eq!(snapshot.adapters.len(), 1);
        assert!(snapshot.other_vendor_devices.is_empty());
    }

    /// ADR-0041: a cable on SDD's own driver is listed after the serial ones,
    /// carries the service that holds it, and connects as a path of its own.
    #[test]
    fn a_cable_on_sdds_driver_is_listed_with_its_driver_and_named_as_its_own_path() {
        let serial = vec![SerialDevice {
            port_name: "COM3".to_owned(),
            usb_vid: MONGOOSE_JLR_USB_VID,
            usb_pid: MONGOOSE_JLR_USB_PID,
            usb_serial_number: Some("AOLHE0000003666A".to_owned()),
            driver_service: Some("usbser".to_owned()),
        }];
        let pass_thru = vec![PassThruDevice {
            device_path:
                r"\\?\usb#vid_18e1&pid_0104#AOLHE0000009999B#{f99f6fce-03f4-4817-8a03-8cfde4743b92}"
                    .to_owned(),
            usb_vid: MONGOOSE_JLR_USB_VID,
            usb_pid: MONGOOSE_JLR_USB_PID,
            usb_serial_number: Some("AOLHE0000009999B".to_owned()),
        }];

        let merged = merge_summaries(serial, pass_thru);

        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].port, "COM3");
        assert_eq!(merged[0].driver.as_deref(), Some("usbser"));
        assert_eq!(transport_name(&merged[0]), TRANSPORT_NAME);
        assert_eq!(merged[1].name, ADAPTER_NAME);
        assert_eq!(merged[1].driver.as_deref(), Some("dtmonpro"));
        assert_eq!(merged[1].serial_number.as_deref(), Some("AOLHE0000009999B"));
        assert!(merged[1].port.starts_with(r"\\?\usb#vid_18e1&pid_0104#"));
        assert_eq!(transport_name(&merged[1]), PASS_THRU_TRANSPORT_NAME);
        assert!(on_pass_thru_driver(&merged[1]) && !on_pass_thru_driver(&merged[0]));
    }

    /// 2026-12-31: a cable SDD's driver holds makes no serial port. On a
    /// computer without a port of its own the search for one came back as a
    /// failure, and the driver was not asked at all: such a cable was never found.
    #[test]
    fn neither_search_hides_the_cable_the_other_found() {
        let on_sdds_driver = || {
            vec![PassThruDevice {
                device_path: "the driver's own path".to_owned(),
                usb_vid: MONGOOSE_JLR_USB_VID,
                usb_pid: MONGOOSE_JLR_USB_PID,
                usb_serial_number: None,
            }]
        };
        let found = found_by_either(Err("no ports to look at".to_owned()), Ok(on_sdds_driver()));
        let found = found.unwrap_or_else(|_| panic!("the cable on SDD's driver was not looked at"));
        assert!(found.len() == 1 && on_pass_thru_driver(&found[0]));

        // With nothing found, what failed is told and not taken for "no cable".
        for (serial, pass_thru) in [
            (Err("the ports".to_owned()), Ok(Vec::new())),
            (Ok(Vec::new()), Err("the driver".to_owned())),
        ] {
            assert!(matches!(
                found_by_either(serial, pass_thru),
                Err(BackendFailure::Discovery(_))
            ));
        }
        assert!(found_by_either(Ok(Vec::new()), Ok(Vec::new())).is_ok_and(|found| found.is_empty()));
    }

    #[test]
    fn connecting_a_cable_on_sdds_driver_names_that_path_on_the_adapter() {
        let mut found =
            adapter(r"\\?\usb#vid_18e1&pid_0104#S#{f99f6fce-03f4-4817-8a03-8cfde4743b92}");
        found.driver = Some("dtmonpro".to_owned());
        let backend = FakeBackend::with_discoveries(vec![Ok(vec![found])]);
        let mut service = AdapterService::new(backend);

        let snapshot = service.connect(None);

        assert_eq!(snapshot.state, AdapterState::Connected);
        let connected = snapshot.adapter.expect("connected adapter");
        assert_eq!(connected.transport, PASS_THRU_TRANSPORT_NAME);
        assert_eq!(connected.driver.as_deref(), Some("dtmonpro"));
    }

    #[test]
    fn zero_one_and_multiple_adapter_discovery_are_explicit() {
        let backend = FakeBackend::with_discoveries(vec![
            Ok(vec![]),
            Ok(vec![adapter("COM7")]),
            Ok(vec![adapter("COM7"), adapter("COM8")]),
        ]);
        let mut service = AdapterService::new(backend);

        assert_eq!(service.discover().state, AdapterState::NoAdapter);
        let one = service.discover();
        assert_eq!(one.state, AdapterState::AdapterDetected);
        assert_eq!(one.selected_adapter_port.as_deref(), Some("COM7"));
        let multiple = service.discover();
        assert_eq!(multiple.state, AdapterState::AdapterDetected);
        assert!(multiple.selection_required);
        assert!(multiple.selected_adapter_port.is_none());
    }

    #[test]
    fn connect_success_verifies_real_board_info_evidence_shape() {
        let backend = FakeBackend::with_discoveries(vec![Ok(vec![adapter("COM7")])]);
        let mut service = AdapterService::new(backend);
        let connected = service.connect(None);

        assert_eq!(connected.state, AdapterState::Connected);
        assert_eq!(
            connected.board_communication,
            BoardCommunicationState::Verified
        );
        assert_eq!(
            connected.adapter.unwrap().board_info.response_command,
            "0x8109"
        );
    }

    #[test]
    fn connection_and_board_info_errors_are_user_facing() {
        let backend = FakeBackend::with_discoveries(vec![Ok(vec![adapter("COM7")])]);
        backend.set_connect_result(Err(BackendFailure::AlreadyInUse("os error 5".to_owned())));
        let mut service = AdapterService::new(backend);
        let busy = service.connect(None);
        assert_eq!(busy.state, AdapterState::Error);
        assert_eq!(
            busy.error.unwrap().code,
            AdapterErrorCode::AdapterAlreadyInUse
        );

        let backend = FakeBackend::with_discoveries(vec![Ok(vec![adapter("COM7")])]);
        backend.set_connect_result(Err(BackendFailure::BoardCommunication(
            "invalid response".to_owned(),
        )));
        let mut service = AdapterService::new(backend);
        let invalid = service.connect(None);
        assert_eq!(invalid.board_communication, BoardCommunicationState::Failed);
        assert_eq!(
            invalid.error.unwrap().code,
            AdapterErrorCode::BoardCommunicationFailed
        );
    }

    #[test]
    fn disconnect_returns_to_detected_without_vehicle_commands() {
        let backend = FakeBackend::with_discoveries(vec![
            Ok(vec![adapter("COM7")]),
            Ok(vec![adapter("COM7")]),
        ]);
        let state = Arc::clone(&backend.0);
        let mut service = AdapterService::new(backend);
        assert_eq!(service.connect(None).state, AdapterState::Connected);
        let disconnected = service.disconnect();

        assert_eq!(disconnected.state, AdapterState::AdapterDetected);
        assert_eq!(state.lock().unwrap().disconnects, 1);
    }

    #[test]
    fn hot_unplug_is_reported_and_replug_can_be_detected() {
        let backend = FakeBackend::with_discoveries(vec![
            Ok(vec![adapter("COM7")]),
            Ok(vec![]),
            Ok(vec![adapter("COM9")]),
        ]);
        let mut service = AdapterService::new(backend);
        assert_eq!(service.connect(None).state, AdapterState::Connected);

        let unplugged = service.discover();
        assert_eq!(unplugged.state, AdapterState::Error);
        assert_eq!(
            unplugged.error.unwrap().code,
            AdapterErrorCode::AdapterDisconnected
        );

        let replugged = service.discover();
        assert_eq!(replugged.state, AdapterState::AdapterDetected);
        assert_eq!(replugged.selected_adapter_port.as_deref(), Some("COM9"));
    }

    /// The same cable, known by its serial number, on whatever port.
    fn the_same_cable(port: &str) -> AdapterSummary {
        AdapterSummary {
            port: port.to_owned(),
            ..adapter("COM7")
        }
    }

    /// ADR-0043, decision 17: a cable pulled out and put back is connected
    /// again by itself, on the port the system gives it now.
    #[test]
    fn a_lost_cable_is_connected_again_by_itself_when_it_is_back() {
        let backend = FakeBackend::with_discoveries(vec![
            Ok(vec![adapter("COM7")]),
            Ok(vec![]),
            Ok(vec![]),
            Ok(vec![the_same_cable("COM9")]),
            Ok(vec![the_same_cable("COM9")]),
        ]);
        let mut service = AdapterService::new(backend);
        assert_eq!(service.connect(None).state, AdapterState::Connected);

        assert_eq!(service.discover().state, AdapterState::Error);
        let still_away = service.discover();
        assert_eq!(still_away.state, AdapterState::Error);
        assert_eq!(
            still_away.error.unwrap().code,
            AdapterErrorCode::AdapterDisconnected
        );

        let back = service.discover();
        assert_eq!(back.state, AdapterState::Connected, "{:?}", back.error);
        assert_eq!(back.adapter.unwrap().port, "COM9");
        assert_eq!(back.error, None);
    }

    /// One that is back but does not answer yet stays lost, and the next
    /// discovery tries it again; nothing is asked of the person.
    #[test]
    fn a_cable_still_starting_up_is_tried_again_at_the_next_discovery() {
        let backend = FakeBackend::with_discoveries(vec![
            Ok(vec![adapter("COM7")]),
            Ok(vec![]),
            Ok(vec![adapter("COM7")]),
            Ok(vec![adapter("COM7")]),
            Ok(vec![adapter("COM7")]),
            Ok(vec![adapter("COM7")]),
        ]);
        let mut service = AdapterService::new(backend.clone());
        assert_eq!(service.connect(None).state, AdapterState::Connected);
        assert_eq!(service.discover().state, AdapterState::Error);

        backend.set_connect_result(Err(BackendFailure::BoardCommunication(
            "no answer yet".to_owned(),
        )));
        let starting = service.discover();
        assert_eq!(starting.state, AdapterState::Error);
        let error = starting.error.unwrap();
        assert_eq!(error.code, AdapterErrorCode::AdapterDisconnected);
        assert_eq!(error.technical_details.as_deref(), Some("no answer yet"));

        assert_eq!(service.discover().state, AdapterState::Connected);
    }

    /// SDD taken up the cable meanwhile: that is said, as ever, and the cable
    /// is not fought over.
    #[test]
    fn a_lost_cable_another_application_holds_is_said_to_be_in_use() {
        let backend = FakeBackend::with_discoveries(vec![
            Ok(vec![adapter("COM7")]),
            Ok(vec![]),
            Ok(vec![adapter("COM7")]),
            Ok(vec![adapter("COM7")]),
            Ok(vec![adapter("COM7")]),
        ]);
        let mut service = AdapterService::new(backend.clone());
        assert_eq!(service.connect(None).state, AdapterState::Connected);
        assert_eq!(service.discover().state, AdapterState::Error);

        backend.set_connect_result(Err(BackendFailure::AlreadyInUse("in use".to_owned())));
        let held = service.discover();
        assert_eq!(
            held.error.unwrap().code,
            AdapterErrorCode::AdapterAlreadyInUse
        );
        assert_eq!(service.discover().state, AdapterState::AdapterDetected);
    }

    /// What the person disconnected stays disconnected.
    #[test]
    fn a_cable_the_person_disconnected_is_not_taken_up_again() {
        let backend = FakeBackend::with_discoveries(vec![
            Ok(vec![adapter("COM7")]),
            Ok(vec![adapter("COM7")]),
            Ok(vec![adapter("COM7")]),
        ]);
        let mut service = AdapterService::new(backend);
        assert_eq!(service.connect(None).state, AdapterState::Connected);
        assert_eq!(service.disconnect().state, AdapterState::AdapterDetected);
        assert_eq!(service.discover().state, AdapterState::AdapterDetected);
    }

    #[test]
    fn capability_statuses_do_not_claim_vehicle_validation() {
        let capabilities = interface_capabilities();
        // HS-CAN, MS-CAN, the two K-line routes (ADR-0029), CCP.
        assert_eq!(capabilities.len(), 5);
        assert!(capabilities[..2].iter().all(|capability| {
            capability.implementation == InterfaceImplementationState::Available
                && capability.hardware_confirmed
                && capability.fixture_tested
                && capability.vehicle_validation == VehicleValidationState::NotYetValidated
        }));
        // A K-line route is built and tested, with no module's answer behind
        // it and no bit rate of its own; the bus states the rate.
        for (capability, name, pins) in [
            (&capabilities[2], "K-line (pin 7)", "7"),
            (&capabilities[3], "K-line (pin 8)", "8"),
        ] {
            assert_eq!(capability.name, name);
            assert_eq!(capability.pins, pins);
            assert_eq!(capability.nominal_bitrate, None);
            assert_eq!(
                capability.implementation,
                InterfaceImplementationState::Available
            );
            assert!(!capability.hardware_confirmed);
            assert!(capability.fixture_tested);
            assert_eq!(
                capability.vehicle_validation,
                VehicleValidationState::NotYetValidated
            );
        }
        assert_eq!(
            capabilities[4].implementation,
            InterfaceImplementationState::UnsupportedByAdapter
        );
    }
}
