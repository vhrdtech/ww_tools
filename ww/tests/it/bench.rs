//! A simulated bench whose levels programs arm (SRV-122), on a WebSocket or on a local socket. The motor
//! waits an hour for a ping, so its arming was ended by somebody when it ends in a test, never by the time.

use std::net::TcpListener;
use std::path::Path;
use std::time::{Duration, Instant};
use tests_common::{ARM_PLACES, TestDevice, TestProcessEventsAsync};
use wire_weaver::lifecycle::{Gate, Levels, Place};
use wire_weaver::prelude::*;
use ww_arming::{ArmState, Ended};
use ww_device::arming::Arms;
use ww_si::origins::Celsius;
use ww_si::prefix::One;
use ww_si::units::Kelvin;
use ww_si::{Fixed, Point};

type Setpoint = Point<Celsius, Fixed<Kelvin, One, i16>>;

/// Longer than anything here takes: only a test that hangs meets it.
pub const HANG: Duration = Duration::from_secs(20);

/// The motor, the first level of the API.
const MOTOR: Place = Place::new(0).expect("fewer places than a gate has bits");

/// The device's own table of who has which level.
#[derive(Clone, Copy)]
pub struct Table(&'static Arms<ARM_PLACES>);

impl Table {
    fn new() -> Self {
        Table(Box::leak(Box::new(Arms::new(&api_impl::ARMING))))
    }

    pub fn motor(self) -> ArmState {
        self.0.state(MOTOR)
    }

    /// The program that has the motor.
    pub fn motor_armed_by(self) -> String {
        let ArmState::Armed { by, .. } = self.motor() else {
            panic!("{:?} instead of armed", self.motor());
        };
        by.as_str().to_owned()
    }

    /// Who had the motor and how that ended, once its safe values are written.
    pub fn motor_end(self) -> (String, Ended) {
        let start = Instant::now();
        loop {
            match self.motor() {
                ArmState::Ended { by, end, .. } if end.done => {
                    return (by.as_str().to_owned(), end.why);
                }
                state => assert!(start.elapsed() < HANG, "{state:?} instead of an end"),
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

struct Server {
    table: Table,
    motor_enabled: bool,
    heating: bool,
    setpoint: Setpoint,
    observe: api_impl::ObserveState,
}

impl Server {
    fn new(table: Table) -> Self {
        Server {
            table,
            motor_enabled: false,
            heating: false,
            setpoint: Setpoint::from_raw(20),
            observe: api_impl::ObserveState::new(Default::default()),
        }
    }

    fn lifecycle_gate(&self) -> &Gate {
        self.table.0.gate()
    }

    fn arming(&self) -> &'static Arms<ARM_PLACES> {
        self.table.0
    }

    fn observe_state(&mut self) -> &mut api_impl::ObserveState {
        &mut self.observe
    }

    fn set_motor_enabled(
        &mut self,
        _cx: &mut Context<'_, impl EventOut>,
        value: bool,
    ) -> SetResult<CommonError<'_>> {
        self.motor_enabled = value;
        Set
    }

    fn get_motor_enabled(
        &mut self,
        _cx: &mut Context<'_, impl EventOut>,
    ) -> GetResult<bool, CommonError<'_>> {
        Value(self.motor_enabled)
    }

    fn set_oven_heating(
        &mut self,
        _cx: &mut Context<'_, impl EventOut>,
        value: bool,
    ) -> SetResult<CommonError<'_>> {
        self.heating = value;
        Set
    }

    fn get_oven_heating(
        &mut self,
        _cx: &mut Context<'_, impl EventOut>,
    ) -> GetResult<bool, CommonError<'_>> {
        Value(self.heating)
    }

    fn set_oven_setpoint(
        &mut self,
        _cx: &mut Context<'_, impl EventOut>,
        value: Setpoint,
    ) -> SetResult<CommonError<'_>> {
        self.setpoint = value;
        Set
    }

    fn get_oven_setpoint(
        &mut self,
        _cx: &mut Context<'_, impl EventOut>,
    ) -> GetResult<Setpoint, CommonError<'_>> {
        Value(self.setpoint)
    }
}

mod api_impl {
    wire_weaver::ww_codegen!(
        bench_api :: Bench for super::Server,
        server = true, no_alloc = true, use_async = true,
        handler_model = "_=sync",
        property_model = "_=get_set",
        introspect = "with_docs",
    );
}

impl TestProcessEventsAsync for Server {
    type Medium = ();

    async fn process_request_from<'a>(
        &mut self,
        origin: &wire_weaver::CallContext,
        bytes: &[u8],
        scratch: &'a mut [u8],
        out: &mut impl EventOut,
        medium: (),
    ) -> Result<&'a [u8], ShrinkWrapError> {
        self.process_request_from(origin, bytes, scratch, out, medium)
            .await
    }

    async fn poll(&mut self, out: &mut impl EventOut, now_ms: u64) {
        let mut buf = [0; 128];
        let sent = self.poll_properties(out, (), now_ms * 1000, &mut buf).await;
        sent.expect("room for an update");
    }

    fn arms(&self) -> Option<&'static Arms<ARM_PLACES>> {
        Some(self.table.0)
    }

    fn levels(&mut self) -> Option<&mut dyn Levels> {
        Some(self)
    }
}

/// The bench on a WebSocket of this PC, its table and its address. Call it in a `LocalSet`, where the device runs.
pub fn on_websocket() -> (TestDevice, Table, String) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let address = listener.local_addr().expect("bound");
    let table = Table::new();
    let device = tests_common::start_device_async_ws_tcp(
        listener,
        Server::new(table),
        bench_api::BENCH_FULL_GID,
        bench_api::BENCH_WIRE_VERSION,
        tests_common::api!(api_impl),
    );
    (device, table, format!("ws://{address}/ww"))
}

/// The bench on the local socket `socket`, which a hub opens as `ipc:SOCKET`, and its table.
pub fn on_local_socket(socket: &Path) -> (TestDevice, Table) {
    let table = Table::new();
    let device = tests_common::start_device_async_ipc(
        socket,
        Server::new(table),
        bench_api::BENCH_FULL_GID,
        bench_api::BENCH_WIRE_VERSION,
        tests_common::api!(api_impl),
    );
    (device, table)
}
