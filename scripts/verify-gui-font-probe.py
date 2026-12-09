"""Inspect entire lock and exact feature graph, not just host-activated packages."""
import hashlib
import json
import os
import pathlib
import sys
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true"
mode = sys.argv[1]
assert mode in ("fontdb", "wayland")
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
    ("ttf-parser", "0.25.1"), ("rfd", "0.18.0"), ("zbus", "6.6.0"),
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
assert not any(p["name"] in banned for p in after)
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
    assert parents == {"fontdb"}, parents
    assert "wayland-csd-adwaita-crossfont" in features("winit")
    assert "wayland-csd-adwaita" not in features("winit")
    assert "crossfont" in features("sctk-adwaita") and "ab_glyph" not in features("sctk-adwaita")
    assert not any(p["name"] in ("ab_glyph", "owned_ttf_parser", "ab_glyph_rasterizer") for p in after)
    print("ABT-WAYLAND-CROSSFONT-FEATURES", sorted(features("sctk-adwaita")))
    print("ABT-WAYLAND-CROSSFONT-PACKAGE", one("crossfont")["version"], one("crossfont")["license"])
raw = pathlib.Path("Cargo.lock").read_bytes()
print("ABT-GUI-FONT-GRAPH-PASS", mode, sorted(parents), len(after), hashlib.sha256(raw).hexdigest())
