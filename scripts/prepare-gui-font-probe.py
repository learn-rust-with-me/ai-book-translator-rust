"""CI-only isolated GUI font dependency experiments; never import a runner tree wholesale."""
import copy
import hashlib
import json
import os
import pathlib
import re
import sys
import tarfile
import tomllib
import urllib.request

assert os.environ.get("GITHUB_ACTIONS") == "true"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
temp = pathlib.Path(os.environ["RUNNER_TEMP"])
mode = sys.argv[1]
assert mode in ("fontdb", "wayland")
assert len(sys.argv) in (2, 3)
extend_fontdb = len(sys.argv) == 3
assert not extend_fontdb or (mode == "wayland" and sys.argv[2] == "--extend-fontdb")
baseline = root / "Cargo.lock"
before = tomllib.loads(baseline.read_text(encoding="utf-8"))
snapshot = temp / "abt-gui-font-before.lock"
if extend_fontdb:
    assert snapshot.is_file()
    assert hashlib.sha256(baseline.read_bytes()).hexdigest() == "06de6600a7d303b9e9074b5dc9752f8edd7eb7611274344d0cafbfda39ea0cbb", "independent hardened fontdb lock differs"
else:
    assert not snapshot.exists()
    snapshot.write_bytes(baseline.read_bytes())
pins = {
    "fontdb": ("cosmic-text", "0.15.0", "173852283a9a57a3cbe365d86e74dc428a09c50421477d5ad6fe9d9509e37737"),
    "wayland": ("iced_winit", "0.14.1", "7589888c8e951899cc688247a69933bb7a0511f0b4b2e122ac3fcd5dacb37f72"),
}
name, version, digest = pins[mode]
packages = [p for p in before["package"] if p["name"] == name]
assert len(packages) == 1 and packages[0]["version"] == version and packages[0]["checksum"] == digest
cargo = pathlib.Path(os.environ.get("CARGO_HOME", pathlib.Path.home() / ".cargo"))
archives = list((cargo / "registry" / "cache").glob(f"*/{name}-{version}.crate"))
assert len(archives) == 1
archive = archives[0]
assert hashlib.sha256(archive.read_bytes()).hexdigest() == digest
prefix = f"vendor/{name}-font-probe"
dest = root / prefix
assert not dest.exists()
dest.mkdir(parents=True)
seen = set()
with tarfile.open(archive, "r:gz") as tar:
    members = tar.getmembers()
    assert len(members) <= 2048
    assert sum(m.size for m in members if m.isfile()) <= 16 * 1024 * 1024
    for m in members:
        path = pathlib.PurePosixPath(m.name)
        assert not path.is_absolute() and path.parts[0] == f"{name}-{version}"
        assert all(part not in (".", "..", ".git", ".cargo") and re.fullmatch(r"[A-Za-z0-9_.+ -]+", part) for part in path.parts)
        assert m.isdir() or m.isfile()
        assert not (m.mode & 0o7000)
        if m.isdir():
            continue
        rel = pathlib.Path(*path.parts[1:])
        assert rel.parts and rel.as_posix().lower() not in seen
        seen.add(rel.as_posix().lower())
        out = dest / rel
        out.parent.mkdir(parents=True, exist_ok=True)
        with tar.extractfile(m) as f:
            data = f.read(m.size + 1)
        assert len(data) == m.size
        out.write_bytes(data)
        print("ABT-GUI-FONT-UPSTREAM", mode, rel.as_posix(), hashlib.sha256(data).hexdigest())
# iced_winit's published crate omits the workspace-root MIT license.
# Supplement from the exact archive-recorded upstream commit, not a floating
# branch or a guessed license. Pin the reviewed upstream license blob too.
if mode == "wayland" and not any(p.name.lower().startswith(("license", "copying", "notice")) for p in dest.iterdir()):
    manifest_data = tomllib.loads((dest / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest_data["package"]["repository"] == "https://github.com/iced-rs/iced"
    assert manifest_data["package"]["license"] == "MIT"
    vcs = (dest / ".cargo_vcs_info.json").read_bytes()
    assert hashlib.sha256(vcs).hexdigest() == "782820e8487fa2dc9e40f9ad30eff8f288432be4e5f0405c929e32685630d461"
    info = json.loads(vcs)
    revision = info["git"]["sha1"]
    assert re.fullmatch(r"[0-9a-f]{40}", revision)
    assert info["path_in_vcs"] == "winit"
    assert not info["git"].get("dirty", False)
    url = f"https://raw.githubusercontent.com/iced-rs/iced/{revision}/LICENSE"

    class NoRedirect(urllib.request.HTTPRedirectHandler):
        def redirect_request(self, req, fp, code, msg, headers, newurl):
            return None

    request = urllib.request.Request(url, headers={"User-Agent": "abt-font-provenance"})
    with urllib.request.build_opener(NoRedirect()).open(request, timeout=30) as response:
        assert response.geturl() == url
        data = response.read(16385)
    assert 0 < len(data) <= 16384
    blob = hashlib.sha1(f"blob {len(data)}\0".encode("ascii") + data).hexdigest()
    assert blob == "f1148e26eac8202a1c2a170b41aa766d7dbb0c8d", "upstream license differs from reviewed MIT text"
    assert b"Permission is hereby granted, free of charge" in data
    assert b"THE SOFTWARE IS PROVIDED" in data
    assert not (dest / "LICENSE").exists()
    (dest / "LICENSE").write_bytes(data)
    print("ABT-GUI-FONT-LICENSE-SUPPLEMENT", revision, blob, hashlib.sha256(data).hexdigest(), len(data))
assert any(p.name.lower().startswith(("license", "copying", "notice")) for p in dest.iterdir())
manifest = dest / "Cargo.toml"
old = manifest.read_text(encoding="utf-8")
expected = tomllib.loads(old)
assert expected["package"]["name"] == name and expected["package"]["version"] == version
if mode == "fontdb":
    assert expected["dependencies"]["fontdb"]["version"] == "0.23"
    pattern = r'(?m)(^\[dependencies\.fontdb\]\nversion = )"0\.23"'
    new, count = re.subn(pattern, r'\g<1>"=0.24.0"', old)
    assert count == 1
    expected["dependencies"]["fontdb"]["version"] = "=0.24.0"
else:
    features = expected["features"]["wayland"]
    assert features.count("winit/wayland-csd-adwaita") == 1
    assert expected["dependencies"]["winit"]["default-features"] is False
    assert old.count('"winit/wayland-csd-adwaita"') == 1
    new = old.replace('"winit/wayland-csd-adwaita"', '"winit/wayland-csd-adwaita-crossfont"')
    expected["features"]["wayland"] = [f.replace("winit/wayland-csd-adwaita", "winit/wayland-csd-adwaita-crossfont") for f in features]
assert tomllib.loads(new) == expected
manifest.write_text(new, encoding="utf-8", newline="\n")
# Keep the original published source intact; only the above manifest changes.
workspace = root / "Cargo.toml"
old_root = workspace.read_text(encoding="utf-8")
expected_root = tomllib.loads(old_root)
excludes = ["vendor/cryoglyph", "vendor/gpu-allocator", "vendor/mundy"]
patches = {"cryoglyph", "gpu-allocator", "mundy"}
if extend_fontdb:
    excludes += ["vendor/cosmic-text-font-probe", "vendor/fontdb-ttc-probe"]
    patches |= {"cosmic-text", "fontdb"}
    assert expected_root["patch"]["crates-io"]["cosmic-text"] == {"path": excludes[-2]}
    assert expected_root["patch"]["crates-io"]["fontdb"] == {"path": excludes[-1]}
assert expected_root["workspace"]["exclude"] == excludes
assert set(expected_root["patch"]["crates-io"]) == patches
old_exclude = "exclude = " + json.dumps(excludes)
assert old_root.count(old_exclude) == 1
new_root = old_root.replace(
    old_exclude, "exclude = " + json.dumps(excludes + [prefix]),
) + f'\n{name} = {{ path = "{prefix}" }}\n'
expected_root["workspace"]["exclude"].append(prefix)
expected_root["patch"]["crates-io"][name] = {"path": prefix}
assert tomllib.loads(new_root) == expected_root
workspace.write_text(new_root, encoding="utf-8", newline="\n")
print("ABT-GUI-FONT-MANIFEST-PATCH", mode, name, digest, hashlib.sha256(new.encode()).hexdigest())
