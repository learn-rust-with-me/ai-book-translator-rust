"""CI-only compare fontdb 0.23/0.24 on the same fonts; restore exact workspace."""
import copy
import os
import pathlib
import re
import subprocess
import sys
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
temp = pathlib.Path(os.environ["RUNNER_TEMP"])
mode = sys.argv[1]
assert mode in ("baseline", "candidate", "committed")
version = {"baseline": "0.23.0", "candidate": "0.24.0", "committed": "0.24.0"}[mode]
manifest = root / "desktop/Cargo.toml"
lock = root / "Cargo.lock"
old_manifest, old_lock = manifest.read_bytes(), lock.read_bytes()
expected = tomllib.loads(old_lock.decode("utf-8"))
assert [p["version"] for p in expected["package"] if p["name"] == "fontdb"] == [version]
assert "dev-dependencies" not in tomllib.loads(old_manifest.decode("utf-8"))
dest = root / "desktop/examples/abt_gui_fontdb.rs"
assert not dest.exists()
dest.parent.mkdir(exist_ok=True)
try:
    # The exact already-resolved fontdb version, no new feature or package.
    manifest.write_bytes(old_manifest + (
        f'\n[dev-dependencies]\nfontdb = {{ version = "={version}", default-features = false, features = ["fs"] }}\n'
    ).encode("utf-8"))
    dest.write_bytes((root / "scripts/fixtures/gui_fontdb_probe.rs").read_bytes())
    subprocess.run(
        ["cargo", "metadata", "--offline", "--format-version", "1"],
        check=True, stdout=subprocess.DEVNULL, timeout=180,
    )
    expected = copy.deepcopy(expected)
    desktop = [p for p in expected["package"] if p["name"] == "translator-desktop"]
    assert len(desktop) == 1 and "fontdb" not in desktop[0]["dependencies"]
    desktop[0]["dependencies"] = sorted(desktop[0]["dependencies"] + ["fontdb"])
    assert tomllib.loads(lock.read_text(encoding="utf-8")) == expected
    fixture_lock = lock.read_bytes()
    fixture_env = dict(os.environ)
    fixture_env["ABT_FONTDB_TTC_BOUNDS"] = "0" if mode == "baseline" else "1"
    result = subprocess.run(
        ["cargo", "run", "-p", "translator-desktop", "--example", "abt_gui_fontdb", "--locked"],
        check=True, stdout=subprocess.PIPE, encoding="utf-8", timeout=1800, env=fixture_env,
    )
    print(result.stdout, end="")
    assert lock.read_bytes() == fixture_lock
    fingerprints = re.findall(r"^ABT-GUI-FONTDB-FINGERPRINT ([a-f0-9]{64})\s*$", result.stdout, re.M)
    assert len(fingerprints) == 1
    marker = temp / "abt-gui-fontdb-fingerprint.txt"
    if mode == "baseline":
        assert not marker.exists()
        marker.write_text(fingerprints[0], encoding="ascii")
    elif mode == "candidate":
        assert marker.read_text(encoding="ascii") == fingerprints[0], "font metadata or matching drift"
        assert "ABT-FONTDB-TTC-BOUNDS-PASS" in result.stdout
        print("ABT-GUI-FONTDB-DIFFERENTIAL-PASS", fingerprints[0])
    else:
        assert "ABT-FONTDB-TTC-BOUNDS-PASS" in result.stdout
        print("ABT-COMMITTED-FONTDB-FIXTURE-PASS", fingerprints[0])
finally:
    manifest.write_bytes(old_manifest)
    lock.write_bytes(old_lock)
    dest.unlink(missing_ok=True)
assert manifest.read_bytes() == old_manifest and lock.read_bytes() == old_lock
print("ABT-GUI-FONTDB-FIXTURE-RESTORED", mode)
