"""CI-only fontdb 0.24 TTC bounds candidate. No production vendor import."""
import copy
import hashlib
import os
import pathlib
import re
import subprocess
import tarfile
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
assert os.environ.get("ABT_GUI_FONT_MODE") == "fontdb"
lock = root / "Cargo.lock"
before = tomllib.loads(lock.read_text(encoding="utf-8"))
entries = [p for p in before["package"] if p["name"] == "fontdb"]
digest = "2660c5e9157bf76d2db1294e4a9feba604ef610819a3b591088d0d8392a3290f"
assert len(entries) == 1 and entries[0]["version"] == "0.24.0"
assert entries[0]["source"] == "registry+https://github.com/rust-lang/crates.io-index"
assert entries[0]["checksum"] == digest

# Pin to the actual resolved registry archive and independently reviewed
# upstream source blobs. Keep the source, notices and original manifest.
subprocess.run(["cargo", "fetch", "--locked"], check=True, timeout=300)
cargo = pathlib.Path(os.environ.get("CARGO_HOME", pathlib.Path.home() / ".cargo"))
archives = list((cargo / "registry" / "cache").glob("*/fontdb-0.24.0.crate"))
assert len(archives) == 1
archive = archives[0]
assert archive.stat().st_size <= 16 * 1024 * 1024
assert hashlib.sha256(archive.read_bytes()).hexdigest() == digest
prefix = "vendor/fontdb-ttc-probe"
dest = root / prefix
assert not dest.exists()
dest.mkdir(parents=True)
seen = set()
with tarfile.open(archive, "r:gz") as tar:
    members = tar.getmembers()
    assert len(members) <= 2048
    assert sum(m.size for m in members if m.isfile()) <= 32 * 1024 * 1024
    for m in members:
        path = pathlib.PurePosixPath(m.name)
        assert not path.is_absolute() and path.parts[0] == "fontdb-0.24.0"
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
        print("ABT-FONTDB-TTC-UPSTREAM", rel.as_posix(), len(data), hashlib.sha256(data).hexdigest())

license_file = dest / "LICENSE"
assert hashlib.sha256(license_file.read_bytes()).hexdigest() == "59a1fdac3bd550043599bd159fd70f09a1108c2b09e3751d39b11e1ff8e51f00"
manifest = tomllib.loads((dest / "Cargo.toml").read_text(encoding="utf-8"))
assert manifest["package"]["name"] == "fontdb" and manifest["package"]["version"] == "0.24.0"
assert manifest["package"]["license"] == "MIT"
assert "ttf-parser" not in manifest["dependencies"]

def reviewed(path, blob):
    data = path.read_bytes()
    assert hashlib.sha1(f"blob {len(data)}\0".encode("ascii") + data).hexdigest() == blob
    return data.decode("utf-8")

lib = dest / "src/lib.rs"
parser = dest / "src/ttf_parser/mod.rs"
old_lib = reviewed(lib, "ea5598944ab6fd7f3abe8974a08faf30b32fbf2c")
old_parser = reviewed(parser, "5c132ba0233cb54fac9672079232250e8634f37a")
assert old_lib.count("ttf_parser::fonts_in_collection(data).unwrap_or(1)") == 2
old_call = "let n = ttf_parser::fonts_in_collection(data).unwrap_or(1);"
new_lib = old_lib.replace(
    "\n            " + old_call,
    "\n            let Some(n) = ttf_parser::bounded_face_count(data) else {\n"
    "                log::warn!(\"Rejected malformed or oversized font collection.\");\n"
    "                return TinyVec::default();\n"
    "            };",
)
new_lib = new_lib.replace(
    "\n        " + old_call,
    "\n        let Some(n) = ttf_parser::bounded_face_count(data) else {\n"
    "            log::warn!(\"Rejected malformed or oversized font collection.\");\n"
    "            return;\n"
    "        };",
)
assert new_lib.count("ttf_parser::bounded_face_count(data)") == 2
assert old_call not in new_lib
guard = '''
/// Bound collection work before allocating IDs, iterating or inserting faces.
/// Non-collections retain the original single-face parser path.
pub(super) fn bounded_face_count(data: &[u8]) -> Option<u32> {
    use core::convert::TryFrom;

    const MAX_COLLECTION_FACES: u32 = 256;
    if !data.starts_with(b"ttcf") {
        return Some(1);
    }
    let extra_header = match data.get(4..8)? {
        [0, 1, 0, 0] => 0usize,
        [0, 2, 0, 0] => 12usize,
        _ => return None,
    };
    let count = fonts_in_collection(data)?;
    if count == 0 || count > MAX_COLLECTION_FACES {
        return None;
    }
    let offsets_end = 12usize.checked_add(usize::try_from(count).ok()?.checked_mul(4)?)?;
    let header_end = offsets_end.checked_add(extra_header)?;
    data.get(..header_end)?;
    for chunk in data.get(12..offsets_end)?.chunks_exact(4) {
        let offset = usize::try_from(u32::from_be_bytes([
            chunk[0], chunk[1], chunk[2], chunk[3],
        ])).ok()?;
        if offset < header_end {
            return None;
        }
        data.get(offset..offset.checked_add(12)?)?;
    }
    Some(count)
}
'''
assert "bounded_face_count" not in old_parser
lib.write_bytes(new_lib.encode("utf-8"))
parser.write_bytes((old_parser + guard).encode("utf-8"))
for p in (lib, parser):
    print("ABT-FONTDB-TTC-PATCHED", p.relative_to(dest).as_posix(), hashlib.sha256(p.read_bytes()).hexdigest())

# Resolve the actual path dependency, not an invented lockfile. The
# already resolved package graph must differ only in fontdb's source identity.
workspace = root / "Cargo.toml"
old_root = workspace.read_text(encoding="utf-8")
expected_root = tomllib.loads(old_root)
old_exclude = 'exclude = ["vendor/cryoglyph", "vendor/gpu-allocator", "vendor/mundy", "vendor/cosmic-text-font-probe"]'
assert old_root.count(old_exclude) == 1
assert set(expected_root["patch"]["crates-io"]) == {"cryoglyph", "gpu-allocator", "mundy", "cosmic-text"}
new_root = old_root.replace(old_exclude, old_exclude[:-1] + f', "{prefix}"]') + f'\nfontdb = {{ path = "{prefix}" }}\n'
expected_root["workspace"]["exclude"].append(prefix)
expected_root["patch"]["crates-io"]["fontdb"] = {"path": prefix}
assert tomllib.loads(new_root) == expected_root
workspace.write_text(new_root, encoding="utf-8", newline="\n")
subprocess.run(["cargo", "update", "-p", "fontdb", "--offline"], check=True, timeout=180)
expected = copy.deepcopy(before)
entry = next(p for p in expected["package"] if p["name"] == "fontdb")
del entry["source"]
del entry["checksum"]
assert tomllib.loads(lock.read_text(encoding="utf-8")) == expected
print("ABT-FONTDB-TTC-LOCK-PASS", len(expected["package"]), hashlib.sha256(lock.read_bytes()).hexdigest())
print("ABT-FONTDB-TTC-RESOURCE-BOUND", 256)
