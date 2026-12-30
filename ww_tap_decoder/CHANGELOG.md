# ww_tap_decoder changelog

## Unreleased

### Breaking

- Tapes are written with ww_tape 0.34.1; each track states ww_tap's wire line. Tapes of ww_tape 0.4 may not open.
- Data2 messages read as answers and Data1 is no API call: Chorus has it (EVO-113).

### Features

- A request into a mount slot is titled by what it does there, and its reply is explained as that (SRV-129).
- A commit that names the load of its mount slot is titled a commit (SRV-129).
- `MessageInfo::sender`: the host or the device; answers on Data0 of older captures still read (EVO-113).
- `with_local_cache` looks up bundles through the resolver (`wire_weaver_client::load_by_hash`), embedded sets included.
- `define_link_tracks` defines a `#[track(state)]` stream as a state track; `TapLayouts::is_state` (API-74).
- `define_link_tracks` lays tap tracks out by `LinkTap`'s `#[track]` (`TapLayouts`) and refuses undeclared dimensions; it returns a `Result` (API-71).
- Tests take `ww_quantity`, where wire_weaver moved the dynamic quantities.
- First version: `wire_weaver_client::tap`'s decoder and `ww_tap::tape`, moved from vhrdtech/wire_weaver (TR-14).
