# ww_tools changelog

The `ww` binary and the `wire_weaver` wheel were developed in the wire_weaver repository (`wire_weaver_cli/`,
`wire_weaver_py/`, then `ww_tools/`) and moved here in November 2026 with their history and feature item. Each crate
keeps its own detailed changelog (`<crate>/CHANGELOG.md`); this file has one summary line per change.

## [Unreleased]

## [0.27.1] - 2027-01-02

### Fixed

- `ww chunky flash` goes on after a power cut in an update in place, before the bootloader runs (BOOT-6).
- JSON and TOML read back a ratio in tenths or thousands as they wrote it, `35e-1` (INT-14).

## [0.27.0] - 2027-01-01

### Added

- `ww chunky flash` knows the preset `stm32g0b1ce`: two slots behind a 16 KB bootloader (GEO-2).

### Fixed

- A request lost between the hub and a CAN node holds others back for 2 s, not 10 minutes (TR-37).
- `ww chunky flash` goes on by itself when a device with two slots resets during the download (NET-2).

## [0.26.0] - 2027-01-01

### Added

- `ww chunky flash` updates a board with one image slot in place, such as `stm32g0b1ce-in-place` (BOOT-6).

### Changed

- `ww chunky flash` over CAN waits for the application to start before it connects (BOOT-6).

### Fixed

- Takes `serde_json` and `curve25519-dalek` without their known vulnerabilities (RUSTSEC-2026-0620, 0649, 0650, 0659).
- A hub that a program started logs to `hub.log`, at most 1 MiB; the file stayed empty (SRV-13).
- A program that quits before its claim is granted no longer keeps the device claimed (SRV-34).

## [0.25.0] - 2027-01-01

### Changed

- `ww` writes its log lines to stderr, not into the answer on stdout (SRV-13).

### Fixed

- `ww hub` commands no longer fail on a busy PC when `ww` itself starts slowly (SRV-13).
- `ww` and Python find a renamed resource by its oldest name (CLT-137).
- `ww api check` no longer takes a transparent generic of a third crate for a wire break (EVO-67).

## [0.24.0] - 2026-12-31

### Added

- `ww list --can` and `ww bus watch` tell of other hosts on a CAN bus and of shared node ids (CBUS-27).
- `ww bus assign` tells why a board refuses, for example that it is locked (CBUS-27).
- `ww api scaffold --lock` prints a server with the lock of the device (CBUS-26).

### Changed

- Built on wire_weaver 0.33.0, ww_stdlib 0.36.0 and exact_units 0.3.4.

## [0.23.0] - 2026-12-31

### Changed

- **Breaking:** `ww hold`, `ww hub holds` and `ww hub end-hold` are gone: use `ww arm`, `ww hub armed`, `ww hub disarm` (SRV-118).
- **Breaking:** Python has no `Hold`, `hold()` and `HoldLost` any more: use `Armed`, `arm()` and `ArmingLost` (SRV-118).
- Built on wire_weaver 0.31.0 and ww_stdlib 0.34.0.

## [0.22.1] - 2026-12-31

### Changed

- Built on wire_weaver 0.30.1 and ww_stdlib 0.33.0.

### Fixed

- A board can be used over USB while the hub has its CAN bus open, also during `ww dfu` (CBUS-22).
- `ww hub` commands print no log lines before their answer; `-v` shows them.
- A Python client keeps its streams when the link goes again right after a reconnect (CLT-23).

## [0.22.0] - 2026-12-31

### Added

- `ww` takes every key that `ww list` shows as a device (TOOL-50).
- `ww hub replace` hands the devices over to a newer hub; other commands only warn of an older one (SRV-30).
- `ww observe` and Python name the properties a device refuses to observe, instead of waiting forever (EVO-118).
- A CAN bus's status, load and transceiver faults can be observed (STD-152).
- `ww api scaffold --not-observed` prints a server that leaves observable properties out (SRV-132).

### Changed

- `ww api check` counts a property that gains `+observe` as a compatible addition (EVO-118).
- Built on wire_weaver 0.30.0 and ww_stdlib 0.32.0.

### Fixed

- With `WW_HUB=off`, `ww dfu` and the rework commands leave the hub alone (SRV-32).
- A first connect no longer searches all of Cargo's folders for the device's API (INT-22).
- A local socket or a hub that never answers ends the connect in time (CLT-30).

## [0.21.0] - 2026-12-31

### Added

- `ww arm LEVEL -- PROGRAM` runs a program with a level armed; the level goes safe when the program dies (SRV-122).
- `ww hub armed` lists the armed levels; `ww hub disarm` stops the program on one after a yes (SRV-122).
- `ww lifecycle show` and `ww lifecycle test` work on levels that programs arm (SRV-122).
- `ww api trait` prints the API of a connected device or a saved bundle as a crate (SRV-128).
- `ww call 'setpoint = "25 °C"'` writes a temperature or a timestamp as `ww` prints it (CLT-134).
- In Python `with level.arm(who)` arms a level, and `ArmingLost` tells of its loss (SRV-122).
- Python uses an API mounted in a slot: `dev.hub.lamp.toggle()`; `SlotEmpty` is raised without one (TOOL-49).
- When a slot's module was replaced, `ww` says so in one line and Python raises `SlotChanged` (SRV-129).
- Programs built for different modules of a mount slot are kept apart by the hub and refused after a change (SRV-129).

### Changed

- **Breaking:** Take wire_weaver 0.29.0 and ww_stdlib 0.31.0: rebuild tools that link these crates.
- The hub tells the device when a program that armed a level is lost; the level goes safe then (SRV-122).

### Fixed

- The `wire_weaver` package exports `Hold`, `HoldLost` and `Disconnected`; before, only its inner module had them.

## [0.20.0] - 2026-12-29

### Added

- `ww bus schedule` draws a bus's time-triggered cycle and compares each node's table and slot counts (CBUS-23).

### Changed

- **Breaking:** Take wire_weaver 0.28.0 and ww_stdlib 0.30.0: rebuild tools that link these crates.

## [0.19.1] - 2026-12-28

### Changed

- Take wire_weaver 0.27.3 and ww_stdlib 0.29.1: `ww` and the wheel read model format 0.19 of new firmware.

## [0.19.0] - 2026-12-27

### Changed

- **Breaking:** Take wire_weaver 0.27.0, ww_stdlib 0.29.0 and ww_tape 0.35.0: rebuild tools that link these crates.

## [0.18.0] - 2026-12-27

### Changed

- **Breaking:** Take wire_weaver 0.26.0 and ww_stdlib 0.28.0: rebuild tools that link these crates.

## [0.17.0] - 2026-12-27

### Changed

- **Breaking:** Take wire_weaver 0.25.0 and ww_stdlib 0.27.0: rebuild tools that link these crates.
- `ww lifecycle` tells when a device does not describe its safe values or takes no holds.

## [0.16.0] - 2026-12-27

### Added

- `ww lifecycle` shows and tests what a device does when its host is gone; `ww hold` runs a program under a hold.

### Changed

- **Breaking:** Take wire_weaver 0.24.0 and ww_stdlib 0.26.0: rebuild tools that link these crates.

## [0.15.1] - 2026-12-25

- Take ww_tape 0.34.1: tapes from ww_tape 0.34 open here. Older programs may not open new tapes.

## [0.15.0] - 2026-12-25

- **Breaking:** Take wire_weaver 0.22.0 and ww_stdlib 0.24.0: rebuild tools that link these crates.

## [0.14.0] - 2026-12-25

- **Breaking:** Take wire_weaver 0.21.0 and ww_stdlib 0.23.0: rebuild tools that link these crates. `ww list` names boards.

## [0.13.0] - 2026-12-24

- **Breaking:** Take wire_weaver 0.20.0 and ww_stdlib 0.22.0: `ww` no longer talks to older firmware; update both (EVO-113).
- `ww_tap_decoder` reads answers on Data2 and tells who sent each message; older captures still decode (EVO-113).
- **Breaking:** `float()` of a quantity with a unit raises in Python: write `q.number`. See `wire_weaver_wheel`.

## [0.12.0] - 2026-12-23

- **Breaking:** Take wire_weaver 0.19.0 and ww_stdlib 0.21.0: rebuild tools that link these crates.
- **Breaking:** Link captures are written with ww_tape 0.31.1; older captures may not open: capture again.

## [0.11.0] - 2026-12-23

- **Breaking:** Take wire_weaver 0.18.0 and ww_stdlib 0.19.0: rebuild tools that link these crates. `ww` gains `bus`.

## [0.10.0] - 2026-12-23

- **Breaking:** Take wire_weaver 0.17.0 and ww_stdlib 0.18.0: rebuild tools that link these crates.
- `ww --can` opens SocketCAN interfaces and gs_usb adapters by itself.

## [0.9.0] - 2026-12-22

- Take wire_weaver 0.16.0 and ww_stdlib 0.17.0: `ww` commands reach a CAN node with `--can BUS:NODE` (TR-6).

## [0.8.0] - 2026-12-22

- Take wire_weaver 0.15.0 and ww_stdlib 0.16.0: `ww` reaches CAN nodes by name (TR-38, STD-146) and links im_promise (CLT-101).

## [0.7.0] - 2026-12-15

- Take ww_stdlib 0.10.0 with picoboot_host 0.2.0: `ww dfu rp flash` writes RP2350 A/B partitions (STD-143).

## [0.6.0] - 2026-12-15

- Take wire_weaver 0.9.1 with ww_stdlib 0.9, logring and chunky_mcu_updater on it: `ww` and the wheel read model format 0.14.0 (API-81).

## [0.5.3] - 2026-12-14

- `ww_tape` is a plain git dependency (no version), so `ww_tape_bundle` resolves against any ww_tape in a consumer's lock.
- `ww dfu rp flash`: embassy RP2350 ELFs, boot-ROM-written devices, and a retried PICOBOOT open (picoboot_host 0.1.3).
- Take wire_weaver c897068 (8b68a56 and the detail test device), ww_base and ww_stdlib current: `ww` and Python print typed common-error details (STD-138, CLT-93).
- Take wire_weaver 0d03d24 and logring's lock move: `ww` and the wheel embed snapshots with `snapshot_set!`; `ww_snapshot_set` is gone (EVO-90).
- Recorders lay a `#[track(state)]` stream out as a state track: `StreamKind::State`, `TapLayouts::is_state` (API-74).
- `ww`: wire_weaver, ww_stdlib and logring current; brings `ww call` and the STM32 flash `--follow` fix (TOOL-41, TOOL-29).
- Take wire_weaver 7909726: `ww api save` keeps a preliminary snapshot on w0 and the checker is lenient there (EVO-41).
- Recorders lay streams out by wire_weaver's `#[track]`: `ww_tape_bundle::stream_layout`, `ww_tap_decoder::TapLayouts` (API-71).
- Take wire_weaver 3b59cb59: mount slots (SRV-76), model format 0.7.0; `ww_tape_bundle` names paths through a slot.
- New crates `ww_tap_decoder` and `ww_tape_bundle`, moved from wire_weaver; `ww monitor`, `ww stats`, `ww capture` are gone (TR-14).

## [0.5.2] - 2026-11-18

- `ww`: wire_weaver current past SRV-64; captures still unwired, no `CaptureHost` exists yet (TOOL-42).

## [0.5.1] - 2026-11-18

- `ww`: wire_weaver, ww_stdlib, ww_tape and shrink_wrap current; `ww api save` no longer downgrades snapshots (TOOL-41).

## [0.5.0] - 2026-11-17

### Breaking

- Repository: `ww` and the `wire_weaver` wheel live in vhrdtech/ww_tools; install with `cargo install --locked --git https://github.com/vhrdtech/ww_tools ww`.

### Features

- `just install` builds `ww` and the release wheel; `just check` imports the wheel from a fresh venv (TOOL-39).

### Fixes

- `ww` and the wheel embed every standard library API snapshot, `ww_adc` included, not only those of linked crates (TOOL-39).
