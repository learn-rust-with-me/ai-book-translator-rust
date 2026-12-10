"""Inspect entire lock and exact feature graph, not just host-activated packages."""
import hashlib
import json
import os
import pathlib
import sys
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true"
mode = sys.argv[1]
assert mode in ("fontdb", "wayland", "combined")
temp = pathlib.Path(os.environ["RUNNER_TEMP"])
before = tomllib.loads((temp / "abt-gui-font-before.lock").read_text(encoding="utf-8"))["package"]
after = tomllib.loads(pathlib.Path("Cargo.lock").read_text(encoding="utf-8"))["package"]
def key(p):
    return (p["name"], p["version"], p.get("source"), p.get("checksum"))
for row in sorted(set(map(key, before)) - set(map(key, after)), key=str):
    print("ABT-GUI-FONT-REMOVED", mode, row)
for row in sorted(set(map(key, after)) - set(map(key, before)), key=str):
    print("ABT-GUI-FONT-ADDED", mode, row)
for name, version in [
    ("rfd", "0.18.0"), ("zbus", "6.6.0"),
    ("mundy", "0.2.3"), ("winit", "0.30.13"), ("iced_winit", "0.14.1"),
    ("cosmic-text", "0.15.0"), ("sctk-adwaita", "0.10.1"),
    ("pdfium-render", "0.9.7"), ("lru", "0.18.5"), ("libsqlite3-sys", "0.40.0"),
    ("lopdf", "0.45.0"), ("keyring-core", "1.0.1"),
    ("dbus-secret-service-keyring-store", "1.0.1"),
    ("gpu-allocator", "0.27.0"), ("wgpu", "27.0.1"), ("serde", "1.0.228"),
    ("serde_core", "1.0.228"), ("serde_derive", "1.0.228"),
]:
    assert [p["version"] for p in after if p["name"] == name] == [version], name
banned = {"paste", "ravif", "rav1e", "metal", "secret-service", "chrono", "ashpd", "zbus_names", "zvariant", "zvariant_derive"}
if mode == "combined":
    banned |= {"ttf-parser", "ab_glyph", "owned_ttf_parser", "ab_glyph_rasterizer"}
else:
    assert [p["version"] for p in after if p["name"] == "ttf-parser"] == ["0.25.1"]
assert not any(p["name"] in banned for p in after)
if mode == "combined":
    # Require the exact identity union of the two reviewed independent runs,
    # with ttf-parser removed. This permits no unrelated retained pin update.
    removed = {("cosmic-text","0.15.0"),("fontdb","0.23.0"),("iced_winit","0.14.1"),
               ("ab_glyph","0.2.32"),("ab_glyph_rasterizer","0.1.10"),
               ("owned_ttf_parser","0.25.1"),("ttf-parser","0.25.1")}
    added = {
        ("cosmic-text","0.15.0",None,None), ("fontdb","0.24.0",None,None),
        ("iced_winit","0.14.1",None,None),
    }
    registry = "registry+https://github.com/rust-lang/crates.io-index"
    pins = {
        ("core-text","20.1.0"): "c9d2790b5c08465d49f8dc05c8bcae9fea467855947db39b0f8145c091aaced5",
        ("crossfont","0.8.1"): "a650099c323679b4d6fb6858c2c512660ff5118f6b0ffb1bfc6cadcd54002b14",
        ("cstr","0.2.12"): "68523903c8ae5aacfa32a0d9ae60cadeb764e1da14ee0d26b1f3089f13a54636",
        ("dwrote","0.11.5"): "9e1b35532432acc8b19ceed096e35dfa088d3ea037fe4f3c085f1f97f33b4d02",
        ("freetype-rs","0.36.0"): "5442dee36ca09604133580dc0553780e867936bb3cbef3275859e889026d2b17",
        ("freetype-sys","0.20.1"): "0e7edc5b9669349acfda99533e9e0bcf26a51862ab43b08ee7745c55d28eb134",
        ("lazy_static","1.5.1"): "20870f649af7073d53e38067b2a84312175d56ea15217e1b15bc83506ec50afb",
        ("wio","0.2.2"): "5d129932f4644ac2396cb456385cbf9e63b5b30c6e8dc4820bdca4eb082037a5",
        ("yeslogic-fontconfig-sys","5.0.0"): "ffb6b23999a8b1a997bf47c7bb4d19ad4029c3327bb3386ebe0a5ff584b33c7a",
    }
    added |= {(name,version,registry,digest) for (name,version),digest in pins.items()}
    before_keys, after_keys = set(map(key,before)), set(map(key,after))
    actual_removed = before_keys - after_keys
    assert len(actual_removed) == len(removed) and {x[:2] for x in actual_removed} == removed
    assert after_keys - before_keys == added
    assert len(after) == 579
    for k in sorted(before_keys & after_keys, key=str):
        old = next(p for p in before if key(p) == k)
        new = next(p for p in after if key(p) == k)
        if old != new:
            print("ABT-GUI-COMBINED-EDGE-DELTA", k[:2], old.get("dependencies", []), new.get("dependencies", []))
root_before = next(p for p in before if p["name"] == "ai-book-translator")
root_after = next(p for p in after if p["name"] == "ai-book-translator")
assert root_before == root_after
assert "skrifa 0.44.0" in root_after["dependencies"] and "ttf-parser" not in root_after["dependencies"]
assert "0.44.0" in [p["version"] for p in after if p["name"] == "skrifa"]
m = json.loads((temp / "abt-gui-font-meta.json").read_text(encoding="utf-8"))
packages = {p["id"]: p for p in m["packages"]}
nodes = {n["id"]: n for n in m["resolve"]["nodes"]}
def one(name):
    ps = [p for p in packages.values() if p["name"] == name]
    assert len(ps) == 1, name
    return ps[0]
def features(name):
    return set(nodes[one(name)["id"]]["features"])
if mode == "combined":
    assert not any(p["name"] in banned for p in packages.values())
    parents = set()
else:
    target = one("ttf-parser")["id"]
    parents = {packages[n["id"]]["name"] for n in nodes.values() if any(d["pkg"] == target for d in n["deps"])}
assert {"wayland", "x11", "linux-theme-detection"} <= features("iced_winit")
assert {"wayland", "x11", "wayland-dlopen"} <= features("winit")
assert "sctk-adwaita" in features("winit")
if mode == "fontdb":
    assert one("fontdb")["version"] == "0.24.0"
    assert one("cosmic-text")["source"] is None
    assert parents == {"owned_ttf_parser"}, parents
    assert "wayland-csd-adwaita" in features("winit")
    # Upstream fontdb 0.24 vendors a minimal ttf-parser subset. Removing
    # its registry edge is not proof that this code is maintained or secure.
    print("ABT-FONTDB-REVIEW-REQUIRED", one("fontdb")["manifest_path"])
else:
    assert one("iced_winit")["source"] is None
    assert parents == (set() if mode == "combined" else {"fontdb"}), parents
    if mode == "combined":
        assert one("fontdb")["version"] == "0.24.0" and one("fontdb")["source"] is None
        assert one("cosmic-text")["source"] is None
        for name, rel in (("fontdb","vendor/fontdb-ttc-probe"), ("cosmic-text","vendor/cosmic-text-font-probe"), ("iced_winit","vendor/iced_winit-font-probe")):
            assert pathlib.Path(one(name)["manifest_path"]).resolve() == (pathlib.Path(rel) / "Cargo.toml").resolve()
    assert "wayland-csd-adwaita-crossfont" in features("winit")
    assert "wayland-csd-adwaita" not in features("winit")
    assert "crossfont" in features("sctk-adwaita") and "ab_glyph" not in features("sctk-adwaita")
    assert not any(p["name"] in ("ab_glyph", "owned_ttf_parser", "ab_glyph_rasterizer") for p in after)
    print("ABT-WAYLAND-CROSSFONT-FEATURES", sorted(features("sctk-adwaita")))
    print("ABT-WAYLAND-CROSSFONT-PACKAGE", one("crossfont")["version"], one("crossfont")["license"])
raw = pathlib.Path("Cargo.lock").read_bytes()
print("ABT-GUI-FONT-GRAPH-PASS", mode, sorted(parents), len(after), hashlib.sha256(raw).hexdigest())
