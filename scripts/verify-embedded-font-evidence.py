"""Verify actual packaged embedded fonts and notices after reviewed icon migration."""
import hashlib
import json
import os
import pathlib
import runpy
import struct

assert __debug__ and os.environ.get("GITHUB_ACTIONS") == "true"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
icon = runpy.run_path(str(root/"scripts/verify-committed-icon-vendor.py"))
icon["verify"](root)
lock = (root/"Cargo.lock").read_bytes()
windows = os.environ["RUNNER_OS"] == "Windows"
stage = root/"dist"/("windows-staging" if windows else "linux-desktop-staging")
exe = stage/("translator-desktop.exe" if windows else "translator-desktop")
icon["verify_binary"](root,exe)
fonts = {
    "FiraSans-Regular.ttf":(440984,"6f806474948b2cfc5f8fb3fcea4b49e67c49031a"),
    "ABT-UI-Icons.ttf":(16920,"801516290d04eb9c88563abbcf5b1f140a529211"),
}
def blob(raw):
    return hashlib.sha1(f"blob {len(raw)}\0".encode("ascii")+raw).hexdigest()
def names(raw):
    def u16(at):
        return struct.unpack_from(">H", raw, at)[0]
    def u32(at):
        return struct.unpack_from(">I", raw, at)[0]
    assert raw[:4] == b"\x00\x01\x00\x00" and 0 < u16(4) <= 128
    tables = {}
    for i in range(u16(4)):
        at = 12 + i * 16
        tag = raw[at:at+4]
        offset, size = u32(at+8), u32(at+12)
        assert tag not in tables and offset + size <= len(raw)
        tables[tag] = (offset, size)
    off, size = tables[b"name"]
    count, storage = u16(off+2), u16(off+4)
    assert 0 < count <= 1024 and 6 + count*12 <= storage <= size
    result = {}
    for i in range(count):
        at = off+6+i*12
        platform, ident, length, start = u16(at), u16(at+6), u16(at+8), u16(at+10)
        if platform not in (0, 3) or ident not in (0,1,2,4,5,8,9,10,11,12,13,14):
            continue
        assert storage+start+length <= size and length <= 8192
        value = raw[off+storage+start:off+storage+start+length].decode("utf-16-be")
        result.setdefault(ident, set()).add(value)
    o, n = tables[b"OS/2"]
    assert n >= 10
    return {str(k): sorted(v) for k,v in result.items()}, u16(o+8)
for filename,(length,expected_blob) in fonts.items():
    raw = (root/"vendor/iced_graphics-icon-probe/fonts"/filename).read_bytes()
    assert len(raw)==length and blob(raw)==expected_blob
    fields,fs_type = names(raw)
    assert fs_type==0
    if filename.startswith("Fira"):
        assert "Digitized data copyright 2012-2016, The Mozilla Foundation and Telefonica S.A." in fields["0"]
        assert "Version 4.203" in fields["5"]
        assert "Licensed under the Open Font License, version 1.1 or later" in fields["13"]
    else:
        assert "ABT UI Icons" in fields["1"]
        assert any("Lucide (ISC) and Feather (MIT)" in v for v in fields["13"])
    print("ABT-EMBEDDED-FONT-EVIDENCE",json.dumps({
        "name":filename,"bytes":length,"git_blob":expected_blob,
        "sha256":hashlib.sha256(raw).hexdigest(),"fsType":fs_type,
        "name_records":fields,"embedded_in_packaged_desktop":True},sort_keys=True))
assert blob((stage/"third-party-notices/fira-sans-4.203/OFL-1.1.txt").read_bytes()) == "b82722716de236b6d2c771e89a1c907006a677d5"
for filename,expected in icon["NOTICES"].items():
    assert blob((stage/"third-party-notices/abt-ui-icons"/filename).read_bytes()) == expected
print("ABT-FIRA-NOTICE-AND-EMBEDDED-IDENTITY-PASS")
print("ABT-T007-EMBEDDED-ICONS-AND-SIX-NOTICES-PASS")
assert (root/"Cargo.lock").read_bytes()==lock
