"""Typed common-error details (API-80) from Python. `tests/hub_pytest_device` hosts `tests/common_detail`'s server
(`inproc:detail-device`): its root declares `detail = Holder`, a mounted stand-in trait `led` and its own methods
refuse with `InUse { by: Typed(Holder::Leds) }`. Python raises `RemoteError`: `common` holds the detail as a value of
the device's type, and the message prints the variant's doc line, as `docs/generated/common_detail/refusal.txt` of
wire_weaver shows for the Rust client.
"""

import pytest

import wire_weaver as ww
from test_hub import hub_device  # noqa: F401, the fixture

DEVICE_KEY = "inproc:detail-device"


@pytest.fixture
def dev(hub_device, monkeypatch):  # noqa: F811
    monkeypatch.setenv("WW_RUNTIME_DIR", hub_device["WW_RUNTIME_DIR"])
    dev = ww.connect(hub_device=DEVICE_KEY)
    yield dev
    dev.disconnect()


def test_typed_detail_of_a_result_method(dev):
    # the mounted trait's `set(on) -> Result<(), LedError>`: the common error comes through the protocol
    dev.led.set(False)
    with pytest.raises(ww.RemoteError, match=r"^In use by the LEDs$") as e:
        dev.led.set(True)
    assert e.value.common == {"InUse": {"by": "Leds"}}
    assert e.value.value is None


def test_typed_detail_of_a_plain_method(dev):
    # `toggle()` has no error type: the common error is the only one it can return
    with pytest.raises(ww.RemoteError, match=r"^In use by the LEDs$") as e:
        dev.led.toggle()
    assert e.value.common == {"InUse": {"by": "Leds"}}


def test_typed_detail_of_the_roots_own_methods(dev):
    with pytest.raises(ww.RemoteError, match=r"^In use by the LEDs$") as e:
        dev.claim()
    assert e.value.common == {"InUse": {"by": "Leds"}}
    with pytest.raises(ww.RemoteError, match=r"^In use by the LEDs$") as e:
        dev.claim_all()
    assert e.value.common == {"InUse": {"by": "Leds"}}
