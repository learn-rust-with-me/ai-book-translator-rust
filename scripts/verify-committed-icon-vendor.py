"""T007 fail-closed guard for the exact reviewed permanent icon candidate.

No writes or network calls. verify(root) returns the original manifest/lock
byte projection for older guards; current bytes and all vendor files must
first satisfy the independently reviewed candidate pins.
"""
import hashlib
import json
import pathlib
import re
import sys
import tomllib

BASE_LOCK = "b6f270566568e866aa86747dc1be260cdcec2755a5497e7748fee29dedeb548b"
LOCK = "982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3"
BASE_MANIFEST_BLOB = "18a5700bb92c2fcdcc6432db709a63f7c8573a14"
MANIFEST = "4cfbd68d2f94fc2b4d90a36e172e5ddabd9aed0a1c55e6e683323e8574cf94b9"
INVENTORY = "4ad10ca095dfeaf9c9ea135c54f567d1f0b30b8b804c56141ac2f059a9abd777"
POLICY_BLOB = "83392a98b08dd7dfde895bea330c40988fdbb012"
PINS = {
    "iced_graphics": ("0.14.0", "234ca1c2cec4155055f68fa5fad1b5242c496ac8238d80a259bca382fb44a102"),
    "iced_tiny_skia": ("0.14.1", "c267596d742714b1853cc10c3983a367762816fc4836bd3b79f76ce76787d6f8"),
    "iced_wgpu": ("0.14.0", "ff144a999b0ca0f8a10257934500060240825c42e950ec0ebee9c8ae30561c13"),
}
NOTICES = {
    "LUCIDE-ISC.txt": "325e8ff0aae2dde3134c1ceed780a11d7bd8f544",
    "FEATHER-MIT.txt": "1f4f4336baff1185dc78ae9e78cac46628dcc869",
    "ICED-MIT.txt": "f1148e26eac8202a1c2a170b41aa766d7dbb0c8d",
    "FEATHER-FORK-MIT-2017.txt": "b869713b76ff3102aec0fb570d694e60ee82ff30",
    "FEATHERITY-ISC-2020.txt": "d9d31bd1ade74bc79ad332c38bbcf35687298df9",
    "LUCIDE-ISC-2020.txt": "66cc022075c703876c0506bc40290cf4015e3a29",
}
FONT_SHA = "ac2231ef8e7cf59cf511418935bbeb232f073eaff583479aa2d493723c5735e4"
FIRA_SHA = "3dabf3d48bf4599f95cffd92f99ea426a014d5311f52a5eb5ec3af265e97cd97"
OLD_SHA = "2289860dbd2201295bf451deb155561abf4b1fb06899d6f1f81eb294bfebb7ec"
def sha(raw):
    return hashlib.sha256(raw).hexdigest()
def blob(raw):
    return hashlib.sha1(f"blob {len(raw)}\0".encode("ascii") + raw).hexdigest()
def read(p, maximum=4*1024*1024):
    assert p.is_file() and not p.is_symlink() and 0 < p.stat().st_size <= maximum, str(p)
    return p.read_bytes()
def replace_once(raw, old, new):
    assert raw.count(old) == 1, old
    return raw.replace(old, new, 1)
def projections(manifest, lock):
    assert len(manifest) == 1877 and sha(manifest) == MANIFEST
    assert len(lock) == 146828 and sha(lock) == LOCK
    marker = b'"vendor/iced_winit-font-probe"]'
    added = b', ' + b', '.join(f'"vendor/{name}-icon-probe"'.encode() for name in PINS)
    suffix = b"\n" + b"".join(f'{name} = {{ path = "vendor/{name}-icon-probe" }}\n'.encode() for name in PINS)
    assert manifest.endswith(suffix)
    original_manifest = replace_once(manifest[:-len(suffix)], marker[:-1]+added+b"]", marker)
    assert blob(original_manifest) == BASE_MANIFEST_BLOB
    blocks = lock.split(b"[[package]]\n")
    restored = set()
    for i in range(1, len(blocks)):
        for name, (version, digest) in PINS.items():
            prefix = f'name = "{name}"\nversion = "{version}"\n'.encode()
            if blocks[i].startswith(prefix):
                assert name not in restored
                assert b'\nsource = ' not in blocks[i] and b'\nchecksum = ' not in blocks[i]
                blocks[i] = prefix + b'source = "registry+https://github.com/rust-lang/crates.io-index"\n' + f'checksum = "{digest}"\n'.encode() + blocks[i][len(prefix):]
                restored.add(name)
    assert restored == set(PINS)
    original_lock = b"[[package]]\n".join(blocks)
    assert len(original_lock) == 147257 and sha(original_lock) == BASE_LOCK
    baseline = tomllib.loads(original_lock.decode())["package"]
    actual = tomllib.loads(lock.decode())["package"]
    for p in baseline:
        if p["name"] in PINS:
            version, digest = PINS[p["name"]]
            assert p["version"] == version and p["checksum"] == digest
            del p["source"]; del p["checksum"]
    assert len(actual) == len(baseline) == 579 and actual == baseline
    before = tomllib.loads(original_manifest.decode())
    after = tomllib.loads(manifest.decode())
    for name in PINS:
        path = f"vendor/{name}-icon-probe"
        before["workspace"]["exclude"].append(path)
        before["patch"]["crates-io"][name] = {"path": path}
    assert before == after
    return original_manifest, original_lock

def verify(root):
    assert __debug__
    root = pathlib.Path(root).resolve()
    approval = json.loads(read(root/"security/evidence/t007-human-acceptance.json"))
    assert approval["decision"] == "accepted" and approval["reviewed_technical_head"] == "3fbd4b5a8d79845f9edcfd1a14d0dc76022c2eaf"
    assert approval["source_content_equivalence_accepted"] is True and approval["historical_attribution_accepted"] is True
    assert approval["exact_publisher_revision_proven"] is False
    assert approval["master_merge_authorized"] is False and approval["release_authorized"] is False and approval["t008_gates_preserved"] is True
    assert blob(read(root/"deny.toml")) == POLICY_BLOB
    manifest, lock = read(root/"Cargo.toml"), read(root/"Cargo.lock")
    original_manifest, original_lock = projections(manifest,lock)
    for a,b in ((manifest+b"\n",lock),(manifest,lock+b"\n")):
        try: projections(a,b)
        except AssertionError: pass
        else: raise AssertionError("tampered manifest/lock accepted")
    data = read(root/"vendor/icon-probe-provenance.json")
    assert sha(data) == INVENTORY
    inventory = json.loads(data)
    assert set(inventory) == set(PINS)
    count = 0
    for name,(version,digest) in PINS.items():
        prefix = root/f"vendor/{name}-icon-probe"
        assert prefix.is_dir() and not prefix.is_symlink()
        info = inventory[name]
        assert info["version"] == version and info["archive_sha256"] == digest
        entries = list(prefix.rglob("*"))
        assert not any(p.is_symlink() for p in entries)
        expected = info["files"]
        actual = {p.relative_to(prefix).as_posix() for p in entries if p.is_file()}
        assert actual == set(expected), (name, sorted(actual ^ set(expected)))
        for rel, h in expected.items():
            p = pathlib.PurePosixPath(rel)
            assert not p.is_absolute() and ".." not in p.parts and "\\" not in rel
            raw = read(prefix/rel)
            assert len(raw) == h["bytes"] and sha(raw) == h["sha256"], (name, rel)
            assert sha(raw+b"!") != h["sha256"]
            assert sha(raw) != OLD_SHA and p.name != "Iced-Icons.ttf"
            count += 1
        pkg = tomllib.loads(read(prefix/"Cargo.toml").decode())["package"]
        assert pkg["name"] == name and pkg["version"] == version and pkg["license"] == "MIT"
    tiny = inventory["iced_tiny_skia"]
    assert tiny["revision"] == "0ecf60664df7b8ac7d7aef5f7279d5323027f693"
    assert tiny["verified_release_content_revision"] == "df71aa93b9750b20f45dcc4b2137c6c15488e3ee"
    assert tiny["exact_publisher_revision_proven"] is False and tiny["human_approval"] is False
    # Historical inventory is immutable; the separate approval record is the
    # authorization overlay, not a fabricated upstream SHA or edited CI result.
    fonts = root/"vendor/iced_graphics-icon-probe/fonts"
    assert sha(read(fonts/"FiraSans-Regular.ttf")) == FIRA_SHA
    assert sha(read(fonts/"ABT-UI-Icons.ttf")) == FONT_SHA
    assert {p.name for p in fonts.iterdir()} == {"FiraSans-Regular.ttf","ABT-UI-Icons.ttf"}
    notice = root/"third-party-notices/abt-ui-icons"
    assert {p.name for p in notice.iterdir()} == set(NOTICES)|{"README.md","provenance.json"}
    assert blob(read(notice/"provenance.json")) == "f6cd39d89b168b0308b43d0abeec2fbe9cf7af2d"
    for name, expected in NOTICES.items():
        assert blob(read(notice/name)) == expected
    assert count == 92
    assert sha(read(notice/"README.md")) == "3212fdecf7665aa27238c8c8f56d4af15fc5b18d0b929a58e5a9b22f2406292e"
    print("ABT-T007-COMMITTED-ICON-VENDOR-PASS",count,LOCK,FONT_SHA,len(NOTICES),flush=True)
    return original_manifest, original_lock


METADATA_PINS = {
    "all-targets": (579, "938c7c5fcb3a10855dc730a4e80b39d3e4926984a28e9159a3a9962a69923c94"),
    "x86_64-pc-windows-msvc": (357, "f6dbad9eb7dd80ec51cd2e7a72fd5b5c2c342806854ee88e73536f6d4e95059d"),
    "x86_64-unknown-linux-gnu": (413, "aa5d424f46ab065ba5c07f0c571b21a732c775bd2c16cd6ee6932db64e7ea3d8"),
}
def verify_metadata(root, meta, label="all-targets"):
    root = pathlib.Path(root).resolve()
    ids = {}
    for p in meta["packages"]:
        source = p["source"]
        if p["name"] in PINS:
            assert p["version"] == PINS[p["name"]][0] and source is None and p["license"] == "MIT"
            assert pathlib.Path(p["manifest_path"]).resolve() == (root/f'vendor/{p["name"]}-icon-probe/Cargo.toml').resolve()
            source = "reviewed-icon-identity-transition"
        ids[p["id"]] = (p["name"],p["version"],source or "path")
    assert len(ids) == len(meta["packages"]) and len(set(ids.values())) == len(ids)
    assert meta["resolve"] is not None
    nodes = []
    for n in meta["resolve"]["nodes"]:
        deps = [{"name":d["name"],"pkg":ids[d["pkg"]],
                 "kinds":sorted(d["dep_kinds"],key=lambda v:json.dumps(v,sort_keys=True))}
                for d in n["deps"]]
        nodes.append({"id":ids[n["id"]],"features":sorted(n["features"]),
                      "dependencies":sorted(ids[x] for x in n["dependencies"]),
                      "deps":sorted(deps,key=lambda v:json.dumps(v,sort_keys=True))})
    normalized = {"workspace":sorted(ids[x] for x in meta["workspace_members"]),
                  "root":ids[meta["resolve"]["root"]] if meta["resolve"]["root"] else None,
                  "nodes":sorted(nodes,key=lambda v:v["id"])}
    count,digest = METADATA_PINS[label]
    observed = (len(nodes), sha(json.dumps(normalized,sort_keys=True,separators=(",",":")).encode()))
    # Keep the exact accepted pins; show actual count/hash when rejecting
    # a wrong feature scope or a changed dependency graph.
    assert observed == (count,digest), (label,"expected",(count,digest),"actual",observed)
    print("ABT-T007-METADATA-EXACT-PASS",label,count,digest,flush=True)

def contains_sfnt_payload(binary, size, digest):
    # The independently verified original font is a 5700-byte TrueType
    # payload starting with this header. Check every possible occurrence,
    # not just a filename or a string in the executable.
    start = 0
    while True:
        i = binary.find(b"\x00\x01\x00\x00",start)
        if i < 0:
            return False
        if i + size <= len(binary) and sha(binary[i:i+size]) == digest:
            return True
        start = i + 1

def verify_binary(root, path):
    root = pathlib.Path(root)
    data = read(pathlib.Path(path),256*1024*1024)
    font = read(root/"vendor/iced_graphics-icon-probe/fonts/ABT-UI-Icons.ttf")
    fira = read(root/"vendor/iced_graphics-icon-probe/fonts/FiraSans-Regular.ttf")
    assert sha(font) == FONT_SHA and sha(fira) == FIRA_SHA
    assert contains_sfnt_payload(b"before"+font+b"after",len(font),FONT_SHA)
    assert not contains_sfnt_payload(font[:-1]+bytes([font[-1]^1]),len(font),FONT_SHA)
    assert font in data and fira in data and not contains_sfnt_payload(data,5700,OLD_SHA)
    print("ABT-T007-BINARY-PASS",pathlib.Path(path).name,len(data),sha(data),"new and Fira present; original absent",flush=True)

if __name__ == "__main__":
    assert len(sys.argv) in (1,2)
    verify(pathlib.Path(sys.argv[1]) if len(sys.argv)==2 else pathlib.Path(__file__).resolve().parents[1])
