"""Add only a temporary direct dev edge for the protocol fixture; restore before export."""
import os
import pathlib
import tomllib
import shutil

assert os.environ.get("GITHUB_ACTIONS") == "true"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
manifest = root / "desktop/Cargo.toml"
before = tomllib.loads(manifest.read_text())
assert "dev-dependencies" not in before
temp = pathlib.Path(os.environ["RUNNER_TEMP"])
shutil.copyfile(manifest, temp / "abt-portal-runtime.toml")
shutil.copyfile(root / "Cargo.lock", temp / "abt-portal-runtime.lock")
with manifest.open("a", encoding="utf-8", newline="\n") as f:
    f.write('\n[dev-dependencies]\nmundy = { version = "=0.2.3", default-features = false, features = ["async-io", "color-scheme"] }\n')
dest = root / "desktop/examples/abt_portal_runtime.rs"
assert not dest.exists()
dest.parent.mkdir(exist_ok=True)
shutil.copyfile(root / "scripts/fixtures/portal_runtime_probe.rs", dest)
