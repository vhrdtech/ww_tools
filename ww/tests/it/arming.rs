//! Levels that programs arm (SRV-122), with the built `ww`: `ww arm` and `ww lifecycle` straight on a device, and what
//! `ww hub serve` does for a program that is lost or that a person stops.
#![cfg(unix)]

use crate::bench;
use crate::hub::{serve, stdout, temp_dir, ww};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output};
use wire_weaver_client::{ClientConfig, ClientMeta, DynClient, DynResource};
use ww_arming::{ArmState, Ended};

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// Runs `test` with the bench on a WebSocket. `test` gets a function that runs `ww --websocket BENCH ARGS..`, without a
/// hub and a ww.toml.
fn with_bench(test: impl FnOnce(bench::Table, &dyn Fn(&[&str]) -> Output) + Send + 'static) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let served = async {
        let (_device, table, url) = bench::on_websocket();
        let tested = tokio::task::spawn_blocking(move || {
            test(table, &|args| {
                let mut command = Command::new(env!("CARGO_BIN_EXE_ww"));
                command
                    .args(["--no-config", "--websocket", &url])
                    .args(args);
                command.env("WW_HUB", "off").output().expect("run ww")
            });
        });
        tested.await.expect("the test passes");
    };
    tokio::task::LocalSet::new().block_on(&runtime, served);
}

#[test]
fn arm_closes_the_level_of_a_program_that_succeeds() {
    with_bench(|table, ww| {
        let out = ww(&["arm", "motor", "--", "sh", "-c", "echo runs"]);
        assert!(out.status.success(), "{}", stderr(&out));
        assert_eq!(stdout(&out), "runs\n", "the output is the program's");
        assert!(stderr(&out).contains("armed motor (3600000 ms)"));
        assert_eq!(table.motor_end(), ("sh".into(), Ended::Closed));
    });
}

#[test]
fn arm_tells_the_device_of_a_program_that_fails_or_dies() {
    with_bench(|table, ww| {
        let out = ww(&["arm", "motor", "--", "sh", "-c", "exit 3"]);
        assert_eq!(out.status.code(), Some(3), "{}", stderr(&out));
        assert_eq!(table.motor_end(), ("sh".into(), Ended::Lost));

        let out = ww(&["arm", "motor", "--", "sh", "-c", "kill -KILL $$"]);
        assert_eq!(out.status.code(), Some(128 + 9), "{}", stderr(&out));
        assert_eq!(table.motor_end(), ("sh".into(), Ended::Lost));
    });
}

/// `ww` reads the trait `ww_arming::Arming` from its embedded snapshots: nothing else here has it.
#[test]
fn lifecycle_show_tells_who_armed_a_level() {
    with_bench(|_, ww| {
        let before = stdout(&ww(&["lifecycle", "show"]));
        for expected in [
            "arming required, 3600000 ms",
            "arming optional, 2000 ms",
            "on lost: enabled = false",
            "not armed",
        ] {
            assert!(before.contains(expected), "{expected}: {before}");
        }
        let out = ww(&["arm", "motor", "--", "sh", "-c", "exit 0"]);
        assert!(out.status.success(), "{}", stderr(&out));
        let after = stdout(&ww(&["lifecycle", "show", "motor"]));
        assert!(after.contains("last: closed"), "{after}");
        assert!(after.contains("armed by sh"), "{after}");
    });
}

/// A device that is only connected is printed as the crate of its API.
#[test]
fn api_trait_prints_the_api_of_a_device() {
    with_bench(|_, ww| {
        let out = ww(&["api", "trait"]);
        assert!(out.status.success(), "{}", stderr(&out));
        let api = stdout(&out);
        assert!(api.contains("trait Bench"), "{api}");
        assert!(api.contains("ww_arming::Arming"), "{api}");
    });
}

/// It drives the oven, sends no more pings and reads what the device did once its time was over.
#[test]
fn lifecycle_test_proves_that_a_level_goes_safe() {
    with_bench(|_, ww| {
        let asked = ww(&["lifecycle", "test", "oven"]);
        assert!(!asked.status.success(), "it drives nothing without a yes");
        let out = ww(&["lifecycle", "test", "oven", "--yes"]);
        let report = format!("{}{}", stdout(&out), stderr(&out));
        assert!(out.status.success(), "{report}");
        assert!(report.contains("oven.heating"), "{report}");
        assert!(report.contains("passed"), "{report}");
    });
}

#[test]
fn call_writes_a_temperature_as_it_shows_it() {
    with_bench(|_, ww| {
        let out = ww(&["call", "oven.setpoint = \"25 °C\""]);
        assert!(out.status.success(), "{}", stderr(&out));
        let shown = stdout(&ww(&["call", "oven.setpoint"]));
        assert!(shown.contains("25 °C"), "{shown}");
    });
}

/// `ww hub serve` in a private runtime directory and the bench it opens.
struct Hub {
    _device: tests_common::TestDevice,
    table: bench::Table,
    dir: PathBuf,
    key: String,
    process: Child,
}

impl Hub {
    fn start(name: &str) -> Self {
        let dir = temp_dir(name);
        let socket = dir.join("bench.sock");
        let (device, table) = bench::on_local_socket(&socket);
        Hub {
            _device: device,
            table,
            key: format!("ipc:{}", socket.display()),
            process: serve(&dir),
            dir,
        }
    }

    fn ww(&self, args: &[&str]) -> Output {
        ww(&self.dir, &[&["hub"], args].concat())
    }

    /// A program that has the motor through the hub.
    fn program(&self, name: &str) -> Program {
        Program::arm(&self.dir, &self.key, name)
    }

    fn stop(mut self) {
        assert!(self.ww(&["stop"]).status.success());
        self.process.wait().expect("the hub ends");
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// A program with a runtime of its own, connected through the hub, with the motor armed.
struct Program {
    runtime: tokio::runtime::Runtime,
    client: DynClient,
    armed: wire_weaver_client::Armed,
}

impl Program {
    fn arm(dir: &Path, key: &str, name: &str) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .expect("a runtime");
        let socket = dir.join("ww").join("hub.sock");
        let config = ClientConfig::new()
            .hub_device_at(socket.display().to_string(), key.to_owned())
            .resolver(tests_common::resolver())
            .client_meta(ClientMeta::new().program(name.to_owned()));
        let (client, armed) = runtime.block_on(async {
            let client = DynClient::from_config(config).connect().await;
            let client = client.expect("connect through the hub");
            let api = client
                .device_introspect()
                .expect("its API")
                .api_bundle
                .clone();
            let motor = DynResource::root(api).child("motor").expect("the motor");
            let arm = motor.prepare_arm(client.cmd(), name).expect("it is armed");
            let armed = arm.send().await.expect("arm it");
            armed.alive().await.expect("a ping");
            (client, armed)
        });
        Program {
            runtime,
            client,
            armed,
        }
    }

    /// Its connection closes and it says nothing before, as when it is killed.
    fn die(self) {
        self.runtime.shutdown_background();
        // dropping one tells the device
        std::mem::forget((self.client, self.armed));
    }
}

#[test]
fn the_hub_tells_the_device_that_a_program_is_lost() {
    let hub = Hub::start("arming-lost");
    let program = hub.program("sweep");
    assert_eq!(hub.table.motor_armed_by(), "sweep");
    program.die();
    // the device waits an hour for a ping: only the hub can have said it
    assert_eq!(hub.table.motor_end(), ("sweep".into(), Ended::Lost));
    let armed = hub.ww(&["armed"]);
    assert!(armed.status.success(), "{}", stderr(&armed));
    assert!(stderr(&armed).contains("no program has armed a level"));
    hub.stop();
}

#[test]
fn a_person_lists_and_stops_a_program_through_the_hub() {
    let hub = Hub::start("arming-person");
    let program = hub.program("sweep");

    let armed = hub.ww(&["armed"]);
    let listed = stdout(&armed);
    let row = listed.lines().find(|line| line.contains(&hub.key));
    let row = row.unwrap_or_else(|| panic!("{listed}{}", stderr(&armed)));
    let id = row.split_whitespace().nth(1).expect("the id").to_owned();
    for expected in ["motor", "sweep", "3600000 ms"] {
        assert!(row.contains(expected), "{expected}: {listed}");
    }

    // nobody to ask and no --yes: the level stays armed
    let refused = hub.ww(&["disarm", &hub.key, &id]);
    assert!(!refused.status.success(), "{}", stderr(&refused));
    assert!(matches!(hub.table.motor(), ArmState::Armed { .. }));

    let stopped = hub.ww(&["disarm", &hub.key, &id, "--yes"]);
    assert!(stopped.status.success(), "{}", stderr(&stopped));
    assert!(stderr(&stopped).contains("disarmed motor, which sweep had armed"));
    assert_eq!(hub.table.motor_end(), ("sweep".into(), Ended::Stopped));
    let lost = program.runtime.block_on(program.armed.alive());
    lost.expect_err("the program hears of it");
    hub.stop();
}
