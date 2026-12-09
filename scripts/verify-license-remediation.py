"""Read-only Linux CI experiment; never used as an active release policy."""
import copy
import hashlib
import json
import os
import pathlib
import re
import subprocess
import tarfile
import tempfile
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true"
assert os.environ.get("RUNNER_OS") == "Linux"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
lock = root / "Cargo.lock"
lock_bytes = lock.read_bytes()
assert hashlib.sha256(lock_bytes).hexdigest() == "b6f270566568e866aa86747dc1be260cdcec2755a5497e7748fee29dedeb548b"
policy = root / "deny.toml"
policy_bytes = policy.read_bytes()
base_policy = tomllib.loads(policy_bytes.decode("utf-8"))
assert base_policy["advisories"]["ignore"] == []
assert "private" not in base_policy["licenses"] and "exceptions" not in base_policy["licenses"]
assert "CDLA-Permissive-2.0" not in base_policy["licenses"]["allow"]

def run(args, timeout=300):
    return subprocess.run(args, check=True, capture_output=True, text=True, timeout=timeout)

def metadata():
    return json.loads(run(["cargo", "metadata", "--locked", "--format-version", "1"]).stdout)

before = metadata()
workspace = {p["name"]: p for p in before["packages"] if p["id"] in before["workspace_members"]}
manifests = {"ai-book-translator": "Cargo.toml",
             "translator-desktop": "desktop/Cargo.toml",
             "iced-design-framework": "crates/iced-design-framework/Cargo.toml",
             "security-core": "crates/security-core/Cargo.toml",
             "task-scheduler": "crates/task-scheduler/Cargo.toml"}
assert set(workspace) == set(manifests)
for name, rel in manifests.items():
    p = workspace[name]
    assert p["source"] is None and p["version"] == "0.9.5"
    assert pathlib.Path(p["manifest_path"]).resolve() == root / rel
    assert p["license"] is None and p["license_file"] is None and p["publish"] is None

# Verify actual registry data archive and its license against the retained bytes,
# not an inferred license copied from a generic website.
digest = "7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297"
entries = [p for p in tomllib.loads(lock_bytes.decode("utf-8"))["package"] if p["name"] == "webpki-roots"]
assert len(entries) == 1
assert entries[0]["version"] == "1.0.12" and entries[0]["checksum"] == digest
assert entries[0]["source"] == "registry+https://github.com/rust-lang/crates.io-index"
pkg = [p for p in before["packages"] if p["name"] == "webpki-roots"]
assert len(pkg) == 1 and pkg[0]["license"] == "CDLA-Permissive-2.0"
cargo_home = pathlib.Path(os.environ.get("CARGO_HOME", pathlib.Path.home() / ".cargo"))
archives = list((cargo_home / "registry/cache").glob("*/webpki-roots-1.0.12.crate"))
assert len(archives) == 1 and archives[0].stat().st_size <= 4 * 1024 * 1024
assert hashlib.sha256(archives[0].read_bytes()).hexdigest() == digest
with tarfile.open(archives[0], "r:gz") as tar:
    member = tar.getmember("webpki-roots-1.0.12/LICENSE")
    assert member.isfile() and 0 < member.size <= 16384
    with tar.extractfile(member) as stream:
        raw = stream.read(member.size + 1)
    assert len(raw) == member.size
notice = root / "third-party-notices/webpki-roots-1.0.12/CDLA-Permissive-2.0.txt"
assert not notice.is_symlink() and notice.read_bytes() == raw
assert hashlib.sha1(f"blob {len(raw)}\0".encode("ascii") + raw).hexdigest() == "8e84169cf7b2fa0fa8b098acb63a758fa2dc460a"
print("ABT-CDLA-NOTICE-PASS", len(raw), hashlib.sha256(raw).hexdigest())

def errors(text):
    # color is disabled to make the exact diagnostic identities unambiguous.
    return re.findall(r"^error\[([^\]]+)\]: ([^\r\n]+)", text, flags=re.M)

def deny(config, label, expected_unlicensed, rejected, full=False):
    args = ["cargo", "deny", "--locked", "-c", str(config), "check"]
    if not full:
        args.append("licenses")
    result = subprocess.run(args, capture_output=True, text=True, timeout=300,
                            env={**os.environ, "CARGO_TERM_COLOR": "never", "NO_COLOR": "1"})
    output = result.stdout + result.stderr
    found = errors(output)
    expected = sorted(("unlicensed", name + " = 0.9.5 is unlicensed") for name in expected_unlicensed)
    if rejected:
        expected.append(("rejected", "failed to satisfy license requirements"))
    assert sorted(found) == sorted(expected), (label, found, output[-5000:])
    assert (result.returncode == 0) == (not expected), (label, result.returncode, output[-5000:])
    if rejected:
        assert "webpki-roots" in output and "CDLA-Permissive-2.0" in output
    print("ABT-LICENSE-PROBE", label, "exit", result.returncode, "errors", found)
    if full:
        assert "advisories ok" in output and "bans ok" in output and "licenses ok" in output and "sources ok" in output, output[-5000:]

# Test the actual original policy before any disposable changes.
deny(policy, "original", {"ai-book-translator", "security-core", "task-scheduler"}, True)
original = {root / p: (root / p).read_bytes() for p in manifests.values()}
try:
    for path, data in original.items():
        txt = data.decode("utf-8")
        assert txt.count("[package]\n") == 1
        changed = txt.replace("[package]\n", "[package]\npublish = false\n", 1)
        parsed = tomllib.loads(changed)
        expected = tomllib.loads(txt)
        assert "publish" not in expected["package"]
        expected["package"]["publish"] = False
        assert parsed == expected
        path.write_bytes(changed.encode("utf-8"))
    after = metadata()
    expected = copy.deepcopy(before)
    for p in expected["packages"]:
        if p["id"] in expected["workspace_members"]:
            p["publish"] = []
    assert {p["id"]:p for p in after["packages"]} == {p["id"]:p for p in expected["packages"]}
    assert after["workspace_members"] == before["workspace_members"]
    assert after["resolve"] == before["resolve"]
    assert lock.read_bytes() == lock_bytes
    with tempfile.TemporaryDirectory(prefix="abt-license-probe-") as tmp:
        def candidate(name, version=None):
            cfg = policy_bytes.decode("utf-8") + "\n[licenses.private]\nignore = true\n"
            expected_policy = copy.deepcopy(base_policy)
            expected_policy["licenses"]["private"] = {"ignore": True}
            if version:
                crate = "webpki-roots@=" + version
                cfg += f'\n[[licenses.exceptions]]\ncrate = "{crate}"\nallow = ["CDLA-Permissive-2.0"]\n'
                expected_policy["licenses"]["exceptions"] = [{"crate": crate, "allow": ["CDLA-Permissive-2.0"]}]
            assert tomllib.loads(cfg) == expected_policy
            path = pathlib.Path(tmp) / (name + ".toml")
            path.write_text(cfg, encoding="utf-8")
            return path
        deny(candidate("unpublished"), "unpublished-only", set(), True)
        deny(candidate("wrong-version", "1.0.11"), "wrong-version", set(), True)
        deny(candidate("exact-version", "1.0.12"), "exact-version", set(), False, full=True)
    assert lock.read_bytes() == lock_bytes and policy.read_bytes() == policy_bytes
finally:
    for path, data in original.items():
        path.write_bytes(data)
assert all(p.read_bytes() == data for p,data in original.items())
assert lock.read_bytes() == lock_bytes and policy.read_bytes() == policy_bytes
print("ABT-LICENSE-PROBE-RESTORED")
