# ww_tap_decoder changelog

## Unreleased

### Features

- `with_local_cache` looks up bundles through the resolver (`wire_weaver_client::load_by_hash`), embedded sets included.
- `define_link_tracks` defines a `#[track(state)]` stream as a state track; `TapLayouts::is_state` (API-74).
- `define_link_tracks` lays tap tracks out by `LinkTap`'s `#[track]` (`TapLayouts`) and refuses undeclared dimensions; it returns a `Result` (API-71).
- Tests take `ww_quantity`, where wire_weaver moved the dynamic quantities.
- First version: `wire_weaver_client::tap`'s decoder and `ww_tap::tape`, moved from vhrdtech/wire_weaver (TR-14).
