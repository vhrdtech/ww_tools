"""Levels that Python programs arm (SRV-122) and APIs mounted in a slot (TOOL-49), from the package as it is installed.

wire_weaver tests the module itself; here the wheel arms a level of a simulated bench in another process, straight and
through the ww hub that the wheel serves. The bench waits an hour for a ping: an arming that ends here was ended by
somebody, never by the time.
"""

import os
import subprocess
import sys
import time

import pytest
import wire_weaver as ww
import wire_weaver_checkout
from wire_weaver import _wire_weaver

HANG = 20.0


class Device:
    """A simulated device of wire_weaver's tests on a local socket."""

    def __init__(self, exe, socket):
        self.socket = socket
        self.process = subprocess.Popen([exe, socket], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        assert self.process.stdout.readline().strip() == b"listening"

    def tell(self, command):
        """Has the device do `command`."""
        self.process.stdin.write(f"{command}\n".encode())
        self.process.stdin.flush()
        assert self.process.stdout.readline().strip() == b"done", command

    def kill(self):
        self.process.kill()
        self.process.wait()
        self.process.stdin.close()
        self.process.stdout.close()


@pytest.fixture
def bench(tmp_path):
    exe = wire_weaver_checkout.binary("python_module", "arming_pytest_device", kind="example")
    device = Device(exe, tmp_path / "bench.sock")
    yield device
    device.kill()


@pytest.fixture
def tv(tmp_path):
    exe = wire_weaver_checkout.binary("mount_module", "mount_pytest_device")
    device = Device(exe, tmp_path / "tv.sock")
    yield device
    device.kill()


@pytest.fixture
def hub(tmp_path, monkeypatch):
    """The hub that the wheel serves, in a runtime directory of its own."""
    monkeypatch.setenv("WW_RUNTIME_DIR", str(tmp_path))
    env = dict(os.environ, **{_wire_weaver.SERVE_ENV: "1"})
    process = subprocess.Popen([sys.executable, "-m", "wire_weaver.hub"], env=env)
    start = time.monotonic()
    while True:
        try:
            api = ww.hub()
            break
        except ww.WireWeaverError:
            assert process.poll() is None and time.monotonic() - start < HANG, "the hub came up"
    yield api
    api.disconnect()
    process.kill()
    process.wait()


def end_of(level):
    """How the last arming of `level` ended and the program that had it, once it ended."""
    start = time.monotonic()
    while True:
        state = level.arming.state.read()
        if "Ended" in state:
            return state["Ended"]["end"]["why"], state["Ended"]["by"]
        assert time.monotonic() - start < HANG, state


def test_the_package_has_every_public_name_of_the_module():
    # what `wire_weaver.hub` and `wire_weaver.logring` use themselves
    internal = {"SERVE_ENV", "VERSION_ARG", "run_hub", "logring"}
    public = {name for name in dir(_wire_weaver) if not name.startswith("_")} - internal
    assert public <= set(ww.__all__), sorted(public - set(ww.__all__))
    assert all(hasattr(ww, name) for name in ww.__all__)


def test_a_block_closes_its_level_and_an_exception_loses_it(bench):
    with ww.connect(local_socket=bench.socket, timeout=HANG) as dev:
        with dev.motor.arm("sweep") as armed:
            assert isinstance(armed, ww.Armed)
            dev.motor.enabled.write(True)
        assert end_of(dev.motor) == ("Closed", "sweep")
        with pytest.raises(ZeroDivisionError):
            with dev.motor.arm("sweep"):
                1 / 0
        assert end_of(dev.motor) == ("Lost", "sweep")


def test_the_hub_tells_the_device_of_a_killed_program(bench, hub):
    key = f"ipc:{bench.socket}"
    script = f"""
import sys, wire_weaver as ww
dev = ww.connect(hub_device={key!r}, timeout={HANG})
armed = dev.motor.arm("sweep")
print("armed", flush=True)
sys.stdin.read()
"""
    program = subprocess.Popen([sys.executable, "-c", script], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    try:
        assert program.stdout.readline().strip() == b"armed"
        (level,) = hub.armed.list(key)
        assert level["who"] == "sweep"
    finally:
        program.kill()
        program.wait()
        program.stdin.close()
        program.stdout.close()
    with ww.connect(hub_device=key, timeout=HANG) as dev:
        assert end_of(dev.motor) == ("Lost", "sweep")


def test_a_program_hears_that_a_person_stopped_it(bench, hub):
    key = f"ipc:{bench.socket}"
    with ww.connect(hub_device=key, timeout=HANG) as dev:
        armed = dev.motor.arm("sweep")
        (level,) = hub.armed.list(key)
        hub.armed.disarm(key, level["id"])
        assert end_of(dev.motor) == ("Stopped", "sweep")
        with pytest.raises(ww.ArmingLost):
            armed.ping()


def load_of(slot):
    """The count of the slot's loads: a slot that has one refuses a request that names no API with `MountChanged`."""
    load = slot.presence.read()["Up"]["load"]
    assert load is not None, "the slot counts its loads"
    return load


def use_the_slot(dev, tv):
    with pytest.raises(ww.SlotEmpty):
        dev.hub.lamp
    tv.tell("load hub")
    first = load_of(dev.hub)
    lamp = dev.hub.lamp
    assert dev.hub.add(2, b=3) == 5
    assert lamp.toggle() is True
    assert lamp.on.read() is True
    with dev.hub.ticks as ticks:
        tv.tell("tick 7")
        assert ticks.recv(timeout=HANG) == b"\x07"
    # the same API in a later load: a lamp of its own, off again, and what the script holds works on
    tv.tell("load hub")
    assert load_of(dev.hub) != first
    assert lamp.on.read() is False
    # another API while a call is on its way: nothing runs, and what the script holds is refused from then on
    tv.tell("overtake settings")
    for _ in range(2):
        with pytest.raises(ww.SlotChanged) as e:
            lamp.toggle()
        assert isinstance(e.value, ww.WireWeaverError)
    dev.hub.duty.write(ww.Quantity("42 %"))
    assert dev.hub.duty.read() == ww.Quantity("42 %")


def test_an_api_in_a_slot(tv):
    with ww.connect(local_socket=tv.socket, timeout=HANG) as dev:
        use_the_slot(dev, tv)


def test_an_api_in_a_slot_through_the_hub(tv, hub):
    with ww.connect(hub_device=f"ipc:{tv.socket}", timeout=HANG) as dev:
        use_the_slot(dev, tv)
