"""Validate the committed scoped license policy and its negative controls (CI only)."""
import argparse
import copy
import hashlib
import json
import os
import pathlib
import runpy
import re
import subprocess
import tarfile
import tempfile
import tomllib

assert __debug__, "do not run verification with optimization"
assert os.environ.get("GITHUB_ACTIONS") == "true"
assert os.environ.get("RUNNER_OS") == "Linux"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
parser = argparse.ArgumentParser()
parser.add_argument("--guard", action="store_true", help="verify scope, metadata and notice without running policy controls")
args = parser.parse_args()

def git_blob(raw):
    return hashlib.sha1(f"blob {len(raw)}\0".encode("ascii") + raw).hexdigest()

lock = root / "Cargo.lock"
lock_bytes = lock.read_bytes()
icon_guard = runpy.run_path(str(root / "scripts/verify-committed-icon-vendor.py"))
base_manifest_bytes, base_lock_bytes = icon_guard["verify"](root)
assert hashlib.sha256(base_lock_bytes).hexdigest() == "b6f270566568e866aa86747dc1be260cdcec2755a5497e7748fee29dedeb548b"
assert hashlib.sha256(lock_bytes).hexdigest() == icon_guard["LOCK"]
assert len(tomllib.loads(lock_bytes.decode("utf-8"))["package"]) == 579
policy = root / "deny.toml"
policy_bytes = policy.read_bytes()
private = b"\n[licenses.private]\nignore = true\n"
exception = b'\n[[licenses.exceptions]]\ncrate = "webpki-roots@1.0.12"\nallow = ["CDLA-Permissive-2.0"]\n'

# Prove that only the reviewed narrow suffix was added. No advisory ignore,
# global license allowlist, ignored sources, or source/bans changes are allowed.
def verify_policy(raw):
    suffix = private + exception
    assert raw.endswith(suffix)
    original = raw[:-len(suffix)]
    assert git_blob(original) == "8d48b5b32276af42dd3b4a378cacc33eb462fe50"
    base = tomllib.loads(original.decode("utf-8"))
    expected = copy.deepcopy(base)
    assert base["advisories"]["ignore"] == []
    assert "private" not in base["licenses"] and "exceptions" not in base["licenses"]
    assert "CDLA-Permissive-2.0" not in base["licenses"]["allow"]
    expected["licenses"]["private"] = {"ignore": True}
    expected["licenses"]["exceptions"] = [
        {"crate": "webpki-roots@1.0.12", "allow": ["CDLA-Permissive-2.0"]}
    ]
    assert tomllib.loads(raw.decode("utf-8")) == expected
    return original

base_policy_bytes = verify_policy(policy_bytes)
for bad in (
    policy_bytes.replace(b"webpki-roots@1.0.12", b"webpki-roots"),
    policy_bytes.replace(b"webpki-roots@1.0.12", b"webpki-roots@1.0.11"),
    policy_bytes.replace(b"ignore = []", b'ignore = ["RUSTSEC-2026-0192"]'),
    policy_bytes.replace(b'allow = ["MIT",', b'allow = ["CDLA-Permissive-2.0", "MIT",'),
    policy_bytes.replace(b"[licenses.private]\nignore = true\n", b'[licenses.private]\nignore = true\nignore-sources = ["https://github.com/rust-lang/crates.io-index"]\n'),
):
    assert bad != policy_bytes
    try:
        verify_policy(bad)
    except AssertionError:
        pass
    else:
        raise AssertionError("broadened or changed license policy accepted")
# cargo-deny also accepts auxiliary exception files; do not silently allow them.
for rel in ("deny.exceptions.toml", ".deny.exceptions.toml", ".cargo/deny.exceptions.toml"):
    p = root / rel
    assert not p.exists() and not p.is_symlink(), rel

# Constrain private.ignore to exactly these five existing unpublished workspace
# members. All other packages, including path-vendored dependencies, remain in
# the ordinary third-party checks. Preserve all pre-approval manifest bytes
# apart from the one reviewed publish=false insertion.
manifests = {
    "ai-book-translator": ("Cargo.toml", "c187f37bb68344f51beeaa71113df162fe2fa757"),
    "translator-desktop": ("desktop/Cargo.toml", "79521824edce352e0bec39281a79023a0f25dbab"),
    "iced-design-framework": ("crates/iced-design-framework/Cargo.toml", "06b7a1b7a498b0bf6fdfa887d52e947ed6dfa04e"),
    "security-core": ("crates/security-core/Cargo.toml", "b130fbbf38c79f8c4d80a0e7d75c4359adfd552e"),
    "task-scheduler": ("crates/task-scheduler/Cargo.toml", "de219e50bbbd1d4ba5ccd3bccdac60cadb7ca04b"),
}
marker = b"[package]\npublish = false\n"
def verify_manifest(raw, name, original_blob):
    if name == "ai-book-translator":
        raw, _ = icon_guard["projections"](raw, lock_bytes)
    assert raw.count(marker) == 1
    original = raw.replace(marker, b"[package]\n", 1)
    assert git_blob(original) == original_blob, name
    previous = tomllib.loads(original.decode("utf-8"))
    assert "publish" not in previous["package"]
    previous["package"]["publish"] = False
    actual = tomllib.loads(raw.decode("utf-8"))
    assert actual == previous
    p = actual["package"]
    assert p["name"] == name and p["version"] == "0.9.5"
    assert p["publish"] is False and "license" not in p and "license-file" not in p

originals = {}
for name, (rel, blob) in manifests.items():
    path = root / rel
    assert not path.is_symlink()
    raw = path.read_bytes()
    verify_manifest(raw, name, blob)
    originals[path] = raw
    try:
        verify_manifest(raw.replace(marker, b"[package]\npublish = true\n"), name, blob)
    except AssertionError:
        pass
    else:
        raise AssertionError("publishable workspace member accepted")

metadata = json.loads(subprocess.run(
    ["cargo", "metadata", "--locked", "--all-features", "--format-version", "1"],
    check=True, capture_output=True, text=True, timeout=300).stdout)
icon_guard["verify_metadata"](root, metadata)
members = set(metadata["workspace_members"])
workspace = {p["name"]: p for p in metadata["packages"] if p["id"] in members}
assert len(members) == len(workspace) == 5 and set(workspace) == set(manifests)
assert metadata["resolve"] is not None
for name, p in workspace.items():
    assert p["source"] is None and p["version"] == "0.9.5"
    assert pathlib.Path(p["manifest_path"]).resolve() == root / manifests[name][0]
    assert p["license"] is None and p["license_file"] is None and p["publish"] == []
print("ABT-LICENSE-SCOPE-PASS", sorted(workspace), "CDLA only webpki-roots@1.0.12")
# Verify actual registry data archive and its license against the retained bytes,
# not an inferred license copied from a generic website.
digest = "7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297"
entries = [p for p in tomllib.loads(lock_bytes.decode("utf-8"))["package"] if p["name"] == "webpki-roots"]
assert len(entries) == 1
assert entries[0]["version"] == "1.0.12" and entries[0]["checksum"] == digest
assert entries[0]["source"] == "registry+https://github.com/rust-lang/crates.io-index"
pkg = [p for p in metadata["packages"] if p["name"] == "webpki-roots"]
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

def deny(config, label, expected_unlicensed, rejected):
    # In cargo-deny 0.22.3 -c is --color, NOT --config.
    command = ["cargo", "deny", "--locked", "--color", "never",
               "--config", str(config), "check", "licenses"]
    result = subprocess.run(command, capture_output=True, text=True, timeout=300,
                            env={**os.environ, "CARGO_TERM_COLOR": "never", "NO_COLOR": "1"})
    output = result.stdout + result.stderr
    found = re.findall(r"^error\[([^\]]+)\]: ([^\r\n]+)", output, flags=re.M)
    expected = [("unlicensed", name + " = 0.9.5 is unlicensed") for name in expected_unlicensed]
    if rejected:
        expected.append(("rejected", "failed to satisfy license requirements"))
    assert sorted(found) == sorted(expected), (label, found, output[-8000:])
    assert (result.returncode == 0) == (not expected), (label, result.returncode, output[-8000:])
    if rejected:
        assert "webpki-roots" in output and "CDLA-Permissive-2.0" in output
    if not expected:
        assert "licenses ok" in output, output[-8000:]
    print("ABT-LICENSE-PROBE", label, "exit", result.returncode, "errors", found)

if not args.guard:
    # Use disposable config files only. The five manifests, source, active
    # policy and actual lock are never edited by this test.
    with tempfile.TemporaryDirectory(prefix="abt-license-controls-") as tmp:
        def config(name, content):
            path = pathlib.Path(tmp) / (name + ".toml")
            path.write_bytes(content)
            return path
        deny(config("original", base_policy_bytes), "original",
             {"ai-book-translator", "security-core", "task-scheduler"}, True)
        deny(config("unpublished", base_policy_bytes + private), "unpublished-only", set(), True)
        deny(config("wrong-version", base_policy_bytes + private + exception.replace(
            b"webpki-roots@1.0.12", b"webpki-roots@1.0.11")), "wrong-version", set(), True)
        deny(policy, "exact-version", set(), False)
    # Check all workspace roots, including the opt-in GPU graph. A real
    # additional license rejection here is a new blocker, not an exemption.
    subprocess.run(["cargo", "deny", "--locked", "--workspace", "--all-features",
                    "--color", "never", "--config", str(policy), "check", "licenses"],
                   check=True, timeout=300)
    print("ABT-LICENSE-WORKSPACE-ALL-FEATURES-PASS")

assert all(p.read_bytes() == raw for p, raw in originals.items())
assert lock.read_bytes() == lock_bytes and policy.read_bytes() == policy_bytes
print("ABT-LICENSE-POLICY-UNCHANGED-PASS")
