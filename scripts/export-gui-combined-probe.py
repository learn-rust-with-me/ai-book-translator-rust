"""CI-only combined candidate evidence; no credentials or user content."""
import base64
import hashlib
import json
import os
import pathlib
import urllib.request

assert os.environ.get("GITHUB_ACTIONS") == "true"
assert os.environ.get("ABT_GUI_FONT_MODE") == "combined"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
temp = pathlib.Path(os.environ["RUNNER_TEMP"])
fontdb = root / "vendor/fontdb-ttc-probe"
# The inlined parser identifies ttf-parser 0.25.1 MIT/Apache provenance.
# Keep both original license notices from the exact reviewed tag commit.
rev = "56c33b910b03ca152f78363ec471c5dfd97c3069"
class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None
for name, blob in (
    ("LICENSE-MIT", "30d095e047127291058764d9d90c1f629c482fef"),
    ("LICENSE-APACHE", "16fe87b06e802f094b3fbb0894b137bca2b16ef1"),
):
    url = f"https://raw.githubusercontent.com/harfbuzz/ttf-parser/{rev}/{name}"
    req = urllib.request.Request(url, headers={"User-Agent": "abt-font-provenance"})
    with urllib.request.build_opener(NoRedirect()).open(req, timeout=30) as response:
        assert response.geturl() == url
        data = response.read(16385)
    assert 0 < len(data) <= 16384
    assert hashlib.sha1(f"blob {len(data)}\0".encode("ascii") + data).hexdigest() == blob
    dest = fontdb / f"TTF-PARSER-{name}"
    assert not dest.exists()
    dest.write_bytes(data)
    print("ABT-COPIED-PARSER-LICENSE", rev, name, blob, hashlib.sha256(data).hexdigest())

assert (root / "Cargo.lock").read_bytes() == (temp / "abt-gui-font-candidate.lock").read_bytes()
expected_patches = {
    "vendor/fontdb-ttc-probe/src/lib.rs": "70a343c8c478ce05789d07745fbdb942520901b896e6d621e8046e73e0e6e907",
    "vendor/fontdb-ttc-probe/src/ttf_parser/mod.rs": "2a173e63e8e0e56ebd49b71243a63f1d0bb075c8edfb6352acfb929aaf33e7b0",
}
for rel, digest in expected_patches.items():
    assert hashlib.sha256((root / rel).read_bytes()).hexdigest() == digest

# Full inventory for later independent review; do not blindly import a runner tree.
inventory = {}
dirs = ["vendor/cosmic-text-font-probe", "vendor/fontdb-ttc-probe", "vendor/iced_winit-font-probe"]
for rel in dirs:
    for p in sorted((root / rel).rglob("*")):
        assert not p.is_symlink()
        if p.is_file():
            raw = p.read_bytes()
            inventory[p.relative_to(root).as_posix()] = {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}
assert len(inventory) <= 2048
for rel, meta in inventory.items():
    print("ABT-GUI-COMBINED-INVENTORY", rel, meta["bytes"], meta["sha256"])
# Export actual lock, manifests, modified Rust files and supplemental license bytes.
# Unchanged upstream assets remain covered by archive and file hashes above.
# This bounded text export is used because connector artifact ZIP access may be unavailable.
exports = ["Cargo.lock", "Cargo.toml", *[f"{d}/Cargo.toml" for d in dirs],
           *expected_patches, "vendor/iced_winit-font-probe/LICENSE",
           "vendor/fontdb-ttc-probe/TTF-PARSER-LICENSE-MIT",
           "vendor/fontdb-ttc-probe/TTF-PARSER-LICENSE-APACHE"]
total = 0
for rel in exports:
    raw = (root / rel).read_bytes()
    total += len(raw)
    assert total <= 1024 * 1024
    sha = hashlib.sha256(raw).hexdigest()
    blob = hashlib.sha1(f"blob {len(raw)}\0".encode("ascii") + raw).hexdigest()
    chunks = [raw[i:i+6000] for i in range(0, len(raw), 6000)]
    print("ABT-GUI-COMBINED-EXPORT", rel, len(raw), sha, blob, len(chunks))
    for i, chunk in enumerate(chunks):
        print("ABT-GUI-COMBINED-DATA", rel, i, base64.b64encode(chunk).decode("ascii"))
print("ABT-GUI-COMBINED-EXPORT-PASS", len(exports), total)
