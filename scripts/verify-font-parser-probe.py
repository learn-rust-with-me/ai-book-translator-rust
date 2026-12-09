"""Fail closed on font migration lock drift or changed font/embedding fingerprint."""
import hashlib
import os
import pathlib
import re
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true"
temp = pathlib.Path(os.environ["RUNNER_TEMP"])
before = tomllib.loads((temp / "abt-font-before.lock").read_text(encoding="utf-8"))
after = tomllib.loads(pathlib.Path("Cargo.lock").read_text(encoding="utf-8"))
expected = before
root = [p for p in expected["package"] if p["name"] == "ai-book-translator"]
assert len(root) == 1
deps = root[0]["dependencies"]
assert "ttf-parser" in deps and "skrifa 0.44.0" not in deps
deps.remove("ttf-parser")
deps.append("skrifa 0.44.0")
deps.sort()
assert expected == after, "first-party migration changed more than the direct parser dependency"
for filename in ("abt-font-baseline.log", "abt-font-candidate.log"):
    log = (temp / filename).read_text(encoding="utf-8")
    values = re.findall(r"^ABT-FONT-FINGERPRINT ([a-f0-9]{64})\s*$", log, re.M)
    assert len(values) == 1, filename
    if filename.endswith("baseline.log"):
        baseline = values[0]
    else:
        assert values[0] == baseline, "glyph/metrics/wrapping/embedded PDF object mismatch"
print("ABT-FONT-COMPATIBILITY-PASS", baseline)
raw = pathlib.Path("Cargo.lock").read_bytes()
print("ABT-FONT-LOCK", len(after["package"]), len(raw), hashlib.sha256(raw).hexdigest())
