# Changelog

## Unreleased

### Features

- `level.arm(who)`, `Armed` and `ArmingLost`: a program arms a level, also through the hub (SRV-122).
- Resources of an API mounted in a slot are attributes; `SlotEmpty` is raised for an empty slot (TOOL-49).
- `SlotChanged` is raised when the slot of a resource holds another API now; nothing ran (SRV-129).

### Fixes

- The package exports `Hold`, `HoldLost` and `Disconnected`; a test compares its names with the module's.

### Changed

- `RemoteError.common` holds a typed detail as a value of the device's detail type, and the message prints its doc line (CLT-93); `tests/test_detail.py` runs it against wire_weaver's `common_detail` device.
- The wheel embeds the API snapshots of the lock and the standard library with `ww_api::snapshot_set!`, read in rustc (EVO-90).

### Breaking

- `float()` of a `Quantity` with a unit raises `TypeError`: write `q.number` (wire_weaver TOOL-46).
- Repository: the wheel lives in [vhrdtech/ww_tools](https://github.com/vhrdtech/ww_tools) with its history; `just wheel` there builds it.

### Fixes

- The embedded API snapshots hold every standard library crate, not only those a linked crate depends on (TOOL-39).

### Features

- `wire_weaver.logring`: logring's Python API (`open()`, tracks, `to_pandas()`) in the wheel (TOOL-39).
- New crate (CLT-74): the `wire_weaver` wheel, with its `pyproject.toml`, Python package and tests, moved from `wire_weaver_py`.
