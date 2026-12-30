//! `ww call` into a mount slot that counts its loads (SRV-129): it answers `MountChanged` to a request that doesn't name
//! the API it was built for, so these pass only while the built `ww` names it.

use crate::hub::stdout;
use mount_module::modules::{HubControl, HubModule, Loaded, TvModule};
use mount_module::tv::{Control, start_ws};
use std::net::TcpListener;
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};

/// A simulated TV on a WebSocket, whose slot `hub` takes modules at run time.
struct Slot {
    control: Arc<Mutex<Control>>,
    url: String,
}

impl Slot {
    /// Mounts `module` in place of the one there, `None` for an empty slot.
    fn load(&self, module: Option<Loaded>) {
        self.control.lock().unwrap().next = Some(module);
        // the TV takes it in a turn of its own, and has turns only while a program is connected
        while self.control.lock().unwrap().next.is_some() {
            self.answer("mute()");
        }
    }

    fn call(&self, what: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ww"))
            .args(["--no-config", "--websocket", &self.url, "call", what])
            .env("WW_HUB", "off")
            .output()
            .expect("run ww")
    }

    /// What `ww call WHAT` prints once it succeeds.
    fn answer(&self, what: &str) -> String {
        let out = self.call(what);
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{what}: {error}");
        stdout(&out).trim().to_owned()
    }
}

/// Runs `test` with the TV, `module` in its slot.
fn with_tv(module: Loaded, test: impl FnOnce(&Slot) + Send + 'static) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let served = async {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let address = listener.local_addr().expect("bound");
        let control = Arc::new(Mutex::new(Control::default()));
        let _device = start_ws(listener, control.clone(), module);
        let url = format!("ws://{address}/ww");
        let tested = tokio::task::spawn_blocking(move || test(&Slot { control, url }));
        tested.await.expect("the test passes");
    };
    tokio::task::LocalSet::new().block_on(&runtime, served);
}

fn hub() -> Loaded {
    Loaded::Hub(HubModule::new(Arc::new(Mutex::new(HubControl::default()))))
}

#[test]
fn call_uses_the_module_in_a_slot() {
    with_tv(hub(), |tv| {
        let first = tv.answer("hub.presence");
        assert!(first.contains("load: Some("), "the slot counts: {first}");
        assert_eq!(tv.answer("hub.add(2, 3)"), "5");
        assert_eq!(tv.answer("hub.lamp.toggle()"), "true");
        assert_eq!(tv.answer("hub.lamp.on"), "true");

        // the same API in a later load: a lamp of its own, off again
        tv.load(Some(hub()));
        assert_ne!(tv.answer("hub.presence"), first, "another load");
        assert_eq!(tv.answer("hub.lamp.on"), "false");
        assert_eq!(tv.answer("hub.lamp.toggle()"), "true");
    });
}

fn another_tv() -> Loaded {
    Loaded::Tv(Box::new(TvModule::linked()))
}

#[test]
fn call_follows_a_slot_to_another_api() {
    with_tv(hub(), |tv| {
        assert_eq!(tv.answer("hub.lamp.toggle()"), "true");
        tv.load(None);
        let empty = tv.call("hub.lamp.toggle()");
        assert!(!empty.status.success(), "{}", stdout(&empty));
        tv.load(Some(another_tv()));
        tv.answer("hub.mute()");
        // a slot in the mounted API, itself empty
        assert!(tv.answer("hub.hub.presence").contains("Absent"));
    });
}

/// The module is replaced while the call is on its way.
#[test]
fn call_says_that_the_module_was_replaced() {
    with_tv(hub(), |tv| {
        tv.control.lock().unwrap().overtake = Some(another_tv());
        let out = tv.call("hub.add(2, 3)");
        assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(
            error.contains("the module in `hub` was replaced"),
            "{error}"
        );
    });
}
