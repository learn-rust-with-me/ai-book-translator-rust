"""Verify committed GUI vendor bytes and exact accepted lock (CI only)."""
import copy
import hashlib
import json
import pathlib
import runpy
import shutil
import sys
import tempfile
import tomllib

root = pathlib.Path(__file__).resolve().parents[1]
icon_guard = runpy.run_path(str(root / "scripts/verify-committed-icon-vendor.py"))
base_manifest_bytes, base_lock_bytes = icon_guard["verify"](root)
data = json.loads((root / "vendor/gui-font-provenance.json").read_text(encoding="utf-8"))
assert data["schema"] == 1 and data["acceptance_run"] == 48271524797
assert data["lock_sha256"] == "b6f270566568e866aa86747dc1be260cdcec2755a5497e7748fee29dedeb548b"
assert data["root_manifest_sha256"] == "0661024fd67de266d433931392a5d486e2a7f3af8fded303f3ad823e6901c8fe"
expected_packages = {
    "cosmic-text": ("0.15.0", "vendor/cosmic-text-font-probe", "173852283a9a57a3cbe365d86e74dc428a09c50421477d5ad6fe9d9509e37737"),
    "fontdb": ("0.24.0", "vendor/fontdb-ttc-probe", "2660c5e9157bf76d2db1294e4a9feba604ef610819a3b591088d0d8392a3290f"),
    "iced_winit": ("0.14.1", "vendor/iced_winit-font-probe", "7589888c8e951899cc688247a69933bb7a0511f0b4b2e122ac3fcd5dacb37f72"),
}
assert {p["name"]: (p["version"], p["path"], p["archive_sha256"]) for p in data["packages"]} == expected_packages

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def verify(directory, prefix):
    assert not directory.is_symlink()
    paths = list(directory.rglob("*"))
    assert not any(p.is_symlink() for p in paths)
    expected = {k[len(prefix)+1:]: v for k,v in data["files"].items() if k.startswith(prefix+"/")}
    pruned = prefix != "vendor/iced_winit-font-probe"
    actual = {p.relative_to(directory).as_posix() for p in paths if p.is_file()}
    assert actual == set(expected) | ({"Cargo.toml"} if pruned else set()), (prefix, sorted(actual ^ set(expected)))
    for rel, info in expected.items():
        p = directory / rel
        assert p.stat().st_size == info["bytes"] and digest(p) == info["sha256"], (prefix, rel)
    manifest = tomllib.loads((directory / "Cargo.toml").read_text(encoding="utf-8"))
    if pruned:
        original = tomllib.loads((directory / "Cargo.toml.candidate").read_text(encoding="utf-8"))
        for key in ("test", "bench", "example", "dev-dependencies", "profile"):
            original.pop(key, None)
        assert manifest == original, f"unexpected active manifest delta: {prefix}"
        assert not any(k in manifest for k in ("test", "bench", "example", "dev-dependencies", "profile"))
    return manifest

workspace = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
# Keep the original accepted dependency manifest identity. The only authorized
# post-acceptance byte delta is first-party publication metadata (T092).
root_manifest = (root / "Cargo.toml").read_bytes()
publication_marker = b"[package]\npublish = false\n"
assert root_manifest.count(publication_marker) == 1
assert workspace["package"]["publish"] is False
original_manifest = base_manifest_bytes.replace(publication_marker, b"[package]\n", 1)
assert hashlib.sha256(original_manifest).hexdigest() == data["root_manifest_sha256"]
lock = root / "Cargo.lock"
assert len(base_lock_bytes) == data["lock_bytes"] == 147257
assert hashlib.sha256(base_lock_bytes).hexdigest() == data["lock_sha256"]
assert lock.stat().st_size == 146828 and digest(lock) == icon_guard["LOCK"]
packages = tomllib.loads(lock.read_text(encoding="utf-8"))["package"]
assert len(packages) == 579
banned = {"ttf-parser", "owned_ttf_parser", "ab_glyph", "ab_glyph_rasterizer", "paste", "ravif", "rav1e", "metal", "secret-service", "chrono", "ashpd", "zbus_names", "zvariant", "zvariant_derive"}
assert not any(p["name"] in banned for p in packages)
assert len(data["files"]) == 52
for name,(version,prefix,archive) in expected_packages.items():
    manifest = verify(root / prefix,prefix)
    assert manifest["package"]["name"] == name and manifest["package"]["version"] == version
    assert workspace["patch"]["crates-io"][name] == {"path": prefix}
    assert prefix in workspace["workspace"]["exclude"]
    entries = [p for p in packages if p["name"] == name]
    assert len(entries) == 1 and entries[0]["version"] == version and "source" not in entries[0] and "checksum" not in entries[0]
    if name == "cosmic-text":
        assert manifest["dependencies"]["fontdb"]["version"] == "=0.24.0"
    if name == "fontdb":
        assert "ttf-parser" not in manifest["dependencies"]
        assert digest(root / prefix / "src/lib.rs") == "70a343c8c478ce05789d07745fbdb942520901b896e6d621e8046e73e0e6e907"
        assert digest(root / prefix / "src/ttf_parser/mod.rs") == "2a173e63e8e0e56ebd49b71243a63f1d0bb075c8edfb6352acfb929aaf33e7b0"
    if name == "iced_winit":
        assert "winit/wayland-csd-adwaita-crossfont" in manifest["features"]["wayland"]
        assert "winit/wayland-csd-adwaita" not in manifest["features"]["wayland"]
    with tempfile.TemporaryDirectory() as tmp:
        fixture = pathlib.Path(tmp) / "copy"
        shutil.copytree(root / prefix,fixture)
        (fixture / "src/lib.rs").write_bytes(b"tampered")
        try:
            verify(fixture,prefix)
        except AssertionError:
            pass
        else:
            raise AssertionError("tampered source accepted")
print("ABT-COMMITTED-GUI-VENDOR-PASS", len(data["files"]), digest(lock))

# Keep the original default-feature GUI assertions separate from the
# all-features fingerprint. A caller must provide both scopes or neither
# (the latter is reserved for the source-only integrity job).
assert len(sys.argv) in (1, 3), "expected default and all-features metadata paths"
if len(sys.argv) == 3:
    default_path, full_path = map(pathlib.Path, sys.argv[1:])
    assert default_path.resolve() != full_path.resolve(), "metadata scopes must be distinct"
    meta = json.loads(default_path.read_text(encoding="utf-8"))
    full_meta = json.loads(full_path.read_text(encoding="utf-8"))
    icon_guard["verify_metadata"](root, full_meta)
    # Regression for T007B.2: real default metadata must fail the exact
    # full-scope predicate. Never accept a default fingerprint as a substitute.
    try:
        icon_guard["verify_metadata"](root, meta)
    except AssertionError as error:
        assert error.args and isinstance(error.args[0], tuple) and error.args[0][0] == "all-targets", error
        print("ABT-T007-DEFAULT-METADATA-REJECTED-AS-ALL-FEATURES", error.args[0], flush=True)
    else:
        raise AssertionError("default-feature metadata unexpectedly accepted as all-features")

    assert meta["resolve"] is not None
    pkgs = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    assert not any(p["name"] in banned for p in pkgs.values())
    def one(name):
        matches = [p for p in pkgs.values() if p["name"] == name]
        assert len(matches) == 1, name
        return matches[0]
    for name,(version,prefix,_) in expected_packages.items():
        p = one(name)
        assert p["version"] == version and p["source"] is None
        assert pathlib.Path(p["manifest_path"]).resolve() == (root / prefix / "Cargo.toml").resolve()
    def features(name):
        return set(nodes[one(name)["id"]]["features"])
    assert {"wayland","x11","linux-theme-detection"} <= features("iced_winit")
    assert {"wayland","x11","wayland-dlopen","wayland-csd-adwaita-crossfont"} <= features("winit")
    assert "wayland-csd-adwaita" not in features("winit")
    assert "crossfont" in features("sctk-adwaita") and "ab_glyph" not in features("sctk-adwaita")
    assert one("crossfont")["version"] == "0.8.1"
    assert "gpu-native" not in features("translator-desktop"), "default desktop unexpectedly enables GPU"
    full_desktop = [p for p in full_meta["packages"] if p["name"] == "translator-desktop"]
    assert len(full_desktop) == 1
    full_nodes = [n for n in full_meta["resolve"]["nodes"] if n["id"] == full_desktop[0]["id"]]
    assert len(full_nodes) == 1 and "gpu-native" in full_nodes[0]["features"]
    print("ABT-T007-METADATA-SCOPE-SEPARATION-PASS",len(nodes),len(full_meta["resolve"]["nodes"]),flush=True)
    print("ABT-COMMITTED-GUI-GRAPH-PASS")
