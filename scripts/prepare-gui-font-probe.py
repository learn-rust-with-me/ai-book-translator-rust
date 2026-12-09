"""CI-only isolated GUI font dependency experiments; never import a runner tree wholesale."""
import copy
import hashlib
import os
import pathlib
import re
import sys
import tarfile
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
temp = pathlib.Path(os.environ["RUNNER_TEMP"])
mode = sys.argv[1]
assert mode in ("fontdb", "wayland")
baseline = root / "Cargo.lock"
before = tomllib.loads(baseline.read_text(encoding="utf-8"))
assert not (temp / "abt-gui-font-before.lock").exists()
(temp / "abt-gui-font-before.lock").write_bytes(baseline.read_bytes())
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
assert expected_root["workspace"]["exclude"] == ["vendor/cryoglyph", "vendor/gpu-allocator", "vendor/mundy"]
assert set(expected_root["patch"]["crates-io"]) == {"cryoglyph", "gpu-allocator", "mundy"}
new_root = old_root.replace(
    'exclude = ["vendor/cryoglyph", "vendor/gpu-allocator", "vendor/mundy"]',
    f'exclude = ["vendor/cryoglyph", "vendor/gpu-allocator", "vendor/mundy", "{prefix}"]',
) + f'\n{name} = {{ path = "{prefix}" }}\n'
expected_root["workspace"]["exclude"].append(prefix)
expected_root["patch"]["crates-io"][name] = {"path": prefix}
assert tomllib.loads(new_root) == expected_root
workspace.write_text(new_root, encoding="utf-8", newline="\n")
print("ABT-GUI-FONT-MANIFEST-PATCH", mode, name, digest, hashlib.sha256(new.encode()).hexdigest())
