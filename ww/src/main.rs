// the commands register themselves when their crate is linked: the standard library's, logring's and chunky's
use chunky_ww_cli as _;
use logring_ww_cli as _;
use ww_std_cli as _;

/// The API snapshots of every crate in the build's lock and of every crate beside the locked `ww_std_cli`, the whole
/// standard library, read in rustc: a device built with them is understood with nothing on disk and no network
/// (EVO-80, EVO-90).
static STDLIB: ww_snapshots::Set = ww_api::snapshot_set!(siblings_of = "ww_std_cli");

fn main() -> anyhow::Result<()> {
    ww_snapshots::embed(&STDLIB);
    wire_weaver_cli::main(wire_weaver_cli::Program {
        name: "ww",
        version: env!("WW_VERSION"),
        // no recorder yet; P2401#17nov-2211b will set it to eventfull_tap
        hub: ww_hub::HubHost::default(),
    })
}
