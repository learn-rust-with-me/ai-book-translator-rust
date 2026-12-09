"""Check candidate lock and PDFium features before any native tests or export."""
import json
import os
import pathlib
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true"
temp = pathlib.Path(os.environ["RUNNER_TEMP"])
before = tomllib.loads((temp / "abt-pdfium-before.lock").read_text(encoding="utf-8"))["package"]
after = tomllib.loads(pathlib.Path("Cargo.lock").read_text(encoding="utf-8"))["package"]
def key(p):
    return (p["name"], p["version"], p.get("source"), p.get("checksum"))
for row in sorted(set(map(key, before)) - set(map(key, after)), key=str):
    print("ABT-PDFIUM-REMOVED", row)
for row in sorted(set(map(key, after)) - set(map(key, before)), key=str):
    print("ABT-PDFIUM-ADDED", row)
assert any(p["name"] == "chrono" for p in before)
assert not any(p["name"] in ("chrono", "paste", "ravif", "rav1e", "metal", "secret-service") for p in after)
for name, version in [
    ("pdfium-render", "0.9.7"), ("lopdf", "0.45.0"), ("libsqlite3-sys", "0.40.0"),
    ("lru", "0.18.5"), ("serde", "1.0.228"), ("serde_core", "1.0.228"),
    ("serde_derive", "1.0.228"), ("keyring-core", "1.0.1"),
    ("dbus-secret-service-keyring-store", "1.0.1"), ("gpu-allocator", "0.27.0"),
    ("wgpu", "27.0.1"), ("ttf-parser", "0.25.1"),
]:
    assert [p["version"] for p in after if p["name"] == name] == [version], name
meta = json.loads((temp / "abt-pdfium-meta.json").read_text(encoding="utf-8"))
pkgs = {p["id"]: p for p in meta["packages"]}
nodes = [n for n in meta["resolve"]["nodes"] if pkgs[n["id"]]["name"] == "pdfium-render"]
assert len(nodes) == 1
features = set(nodes[0]["features"])
assert {"pdfium_7350", "image_025", "thread_safe"} <= features
assert not features & {"dates", "default", "pdfium_latest", "pdfium_future", "pdfium_8179", "static"}
assert all(f == "pdfium_7350" for f in features if f.startswith("pdfium_") and f[7:].isdigit())
print("ABT-PDFIUM-FEATURES", sorted(features))
print("ABT-PDFIUM-LOCK-COUNTS", len(before), len(after))
