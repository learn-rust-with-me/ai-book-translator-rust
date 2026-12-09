"""Verify exact remaining ttf-parser consumers in the full workspace."""
import json
import os
import pathlib

assert os.environ.get("GITHUB_ACTIONS") == "true"
m = json.loads((pathlib.Path(os.environ["RUNNER_TEMP"]) / "abt-font-workspace-meta.json").read_text(encoding="utf-8"))
packages = {p["id"]: p for p in m["packages"]}
targets = [p for p in packages.values() if p["name"] == "ttf-parser"]
assert len(targets) == 1 and targets[0]["version"] == "0.25.1"
target = targets[0]["id"]
parents = {
    packages[n["id"]]["name"]
    for n in m["resolve"]["nodes"]
    if any(d["pkg"] == target for d in n["deps"])
}
assert parents == {"fontdb", "owned_ttf_parser"}, parents
root = next(n for n in m["resolve"]["nodes"] if packages[n["id"]]["name"] == "ai-book-translator")
assert any(packages[d["pkg"]]["name"] == "skrifa" and packages[d["pkg"]]["version"] == "0.44.0" for d in root["deps"])
assert all(d["pkg"] != target for d in root["deps"])
print("ABT-FONT-WORKSPACE-PARENTS-PASS", sorted(parents))
