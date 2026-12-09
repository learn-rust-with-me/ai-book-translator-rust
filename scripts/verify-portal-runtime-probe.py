"""Compare the fixture-only resolved lock to the actual candidate."""
import os
import pathlib
import tomllib
import copy

assert os.environ.get("GITHUB_ACTIONS") == "true"
temp = pathlib.Path(os.environ["RUNNER_TEMP"])
before = tomllib.loads((temp / "abt-portal-runtime.lock").read_text())
after = tomllib.loads(pathlib.Path("Cargo.lock").read_text())
expected = copy.deepcopy(before)
matches = [p for p in expected["package"] if p["name"] == "translator-desktop"]
assert len(matches) == 1 and "mundy" not in matches[0]["dependencies"]
matches[0]["dependencies"] = sorted(matches[0]["dependencies"] + ["mundy"])
assert after == expected, "fixture changed more than the direct desktop dev edge"
print("ABT-PORTAL-FIXTURE-LOCK-PASS")
