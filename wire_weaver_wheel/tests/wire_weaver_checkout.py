"""The wire_weaver checkout that this workspace's `Cargo.lock` pins, for the tests that use its fixtures.

The API crates (`tests/*_api`), the conformance corpus and the simulated devices (`hub_pytest_device`,
`thermo_devices`) live in the wire_weaver repository. Cargo's checkout of the locked commit holds them, so the
tests read the fixtures of the exact framework the wheel is built with. The devices are built from that checkout
with its own `Cargo.lock`, into this workspace's `target/`, a folder per commit.
"""

import functools
import json
import shutil
import subprocess
import sys
from pathlib import Path

WW_TOOLS = Path(__file__).resolve().parents[2]
TARGET_DIR = WW_TOOLS / "target" / "wire_weaver_fixtures"


@functools.cache
def root() -> Path:
    """The top of the locked wire_weaver checkout, fetched with all it pins itself.

    `load_api` reads a fixture's dependencies as the checkout's own `Cargo.lock` has them, which may be other commits
    than this workspace's.
    """
    out = subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1"],
        cwd=WW_TOOLS,
        check=True,
        capture_output=True,
        text=True,
    )
    for package in json.loads(out.stdout)["packages"]:
        if package["name"] == "wire_weaver" and (package.get("source") or "").startswith("git+"):
            # how deep a crate sits is the checkout's own business: the lock is at its top
            above = Path(package["manifest_path"]).parents
            top = next(folder for folder in above if (folder / "Cargo.lock").is_file())
            fetch = ["cargo", "fetch", "-q", "--locked", "--manifest-path", str(top / "Cargo.toml")]
            subprocess.run(fetch, cwd=WW_TOOLS, check=True)
            return top
    raise LookupError("Cargo.lock pins no wire_weaver from git")


def target_dir(checkout: Path, base: Path = TARGET_DIR) -> Path:
    """The build folder of `checkout` in `base`. Those of other commits are deleted.

    Cargo takes sources under its home for unchanging, and a crate of two checkouts has one name in a build folder:
    in a shared one, the crates of the commit before count as fresh and are linked with the new ones.
    """
    own = base / checkout.name
    if base.is_dir():
        for other in base.iterdir():
            if other != own:
                shutil.rmtree(other) if other.is_dir() else other.unlink()
    return own


def binary(package: str, name: str, kind: str = "bin") -> Path:
    """Builds the binary `name` of the wire_weaver test crate `package`, or its example for the kind `example`, and
    returns its path.
    """
    target = target_dir(root())
    subprocess.run(
        [
            "cargo",
            "build",
            "-q",
            "--locked",
            "--manifest-path",
            str(root() / "Cargo.toml"),
            "--target-dir",
            str(target),
            "-p",
            package,
            f"--{kind}",
            name,
        ],
        cwd=WW_TOOLS,
        check=True,
    )
    folder = target / "debug" / ("examples" if kind == "example" else "")
    exe = folder / (name + ".exe" if sys.platform == "win32" else name)
    assert exe.exists(), f"{exe} missing after cargo build"
    return exe
