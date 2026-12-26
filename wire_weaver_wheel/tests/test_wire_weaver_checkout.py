"""The build folder of the simulated devices follows the locked wire_weaver commit."""

from pathlib import Path

from wire_weaver_checkout import target_dir


def test_each_commit_has_its_own_build_folder(tmp_path: Path) -> None:
    before = target_dir(Path("checkouts/efb0162"), tmp_path)
    before.mkdir()
    (before / "libww_self.rlib").touch()
    (tmp_path / ".rustc_info.json").touch()

    assert target_dir(Path("checkouts/efb0162"), tmp_path) == before
    assert (before / "libww_self.rlib").exists(), "the same commit keeps its build"

    after = target_dir(Path("checkouts/d27ca33"), tmp_path)
    assert after != before
    assert list(tmp_path.iterdir()) == [], "the build of the commit before is gone"
