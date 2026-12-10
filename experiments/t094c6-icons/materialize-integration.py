"""T007A source-only handoff. Invoked by the already accepted candidate CI
after actual Cargo resolution/metadata comparison, before any full build.
No repository writes outside the disposable worktree and RUNNER_TEMP.
"""
import json
import pathlib
import runpy
import subprocess
import sys
import zipfile

def materialize(root, candidate, tmp, inventory, inventory_bytes, lock, manifest, prov, export, sha, blob):
    root, candidate, tmp = map(pathlib.Path,(root,candidate,tmp))
    assert sha(lock) == "982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3"
    assert sha(manifest) == "4cfbd68d2f94fc2b4d90a36e172e5ddabd9aed0a1c55e6e683323e8574cf94b9"
    assert sha(inventory_bytes) == "4ad10ca095dfeaf9c9ea135c54f567d1f0b30b8b804c56141ac2f059a9abd777"
    approval = json.loads((root/"security/evidence/t007-human-acceptance.json").read_bytes())
    assert approval["reviewed_technical_head"] == "3fbd4b5a8d79845f9edcfd1a14d0dc76022c2eaf" and approval["decision"] == "accepted"
    assert approval["branch"] == "integration/t007-permanent-icon-vendor" and approval["t008_gates_preserved"] is True
    assert approval["master_merge_authorized"] is False and approval["release_authorized"] is False
    exp = root/"experiments/t094c6-icons"
    notice = candidate/"third-party-notices/abt-ui-icons"
    assert not notice.exists()
    notice.mkdir(parents=True)
    for i in prov["licenses"]:
        raw = (exp/"licenses"/i["name"]).read_bytes()
        assert blob(raw) == i["blob"]
        (notice/i["name"]).write_bytes(raw)
    (notice/"provenance.json").write_bytes((exp/"provenance.json").read_bytes())
    (notice/"README.md").write_text(
        "# ABT UI Icons — T007 integration candidate\n\n"
        "Derived from Lucide 0.468.0 and Feather artwork. Six verbatim notices retained, "
        "including exact 2017 Feather MIT and 2020 ISC notices. "
        "See provenance.json for pinned SVG/metadata and the exact shared Feather/Lucide tree. "
        "The deterministic converter is in experiments/t094c6-icons/generate-icons.rs. "
        "U+E801 is a neutral book symbol, not the Iced logo. "
        "Iced MIT code notice covers the three reviewed path vendors. "
        "Tiny-Skia source-content equivalence accepted for isolated T007 staging; "
        "exact archive publisher revision remains unverified. No release approval.\n",
        encoding="utf-8",newline="\n")
    g = runpy.run_path(str(root/"scripts/verify-committed-icon-vendor.py"))
    original_manifest, original_lock = g["verify"](candidate)
    assert original_manifest == (root/"Cargo.toml").read_bytes()
    assert original_lock == (root/"Cargo.lock").read_bytes()
    files = {"Cargo.toml":manifest,"Cargo.lock":lock,"vendor/icon-probe-provenance.json":inventory_bytes}
    for name, info in sorted(inventory.items()):
        for rel, pin in sorted(info["files"].items()):
            path = f"vendor/{name}-icon-probe/{rel}"
            raw = (candidate/path).read_bytes()
            assert len(raw)==pin["bytes"] and sha(raw)==pin["sha256"]
            files[path] = raw
    for p in sorted(notice.iterdir()):
        files[p.relative_to(candidate).as_posix()] = p.read_bytes()
    # Stage the exact installer and package verifier wiring that previously
    # passed in the disposable candidate; leave other legacy guard migration
    # as a separately reviewed atomic import step.
    names = ["README.md","provenance.json"] + [i["name"] for i in prov["licenses"]]
    def tracked_bytes(path):
        # Git checkout may introduce CRLF on Windows. Transform canonical
        # tracked blob bytes, not OS-dependent working-tree text. Reject any
        # checkout drift beyond the precise CRLF conversion observed in CI.
        raw = subprocess.check_output(["git","show","HEAD:"+path],cwd=root)
        working = (root/path).read_bytes()
        assert working == raw or working.replace(b"\r\n",b"\n") == raw, path
        return raw
    iss = tracked_bytes("deploy/windows/installer.iss")
    assert iss.count(b"[Icons]")==1
    sep = chr(92)
    entries = "".join('Source: "'+sep.join(["..","..","dist","windows-staging","third-party-notices","abt-ui-icons",name])+
                      '"; DestDir: "'+sep.join(["{app}","third-party-notices","abt-ui-icons"])+'"; Flags: ignoreversion\n' for name in names).encode()
    files["deploy/windows/installer.iss"] = iss.replace(b"[Icons]",entries+b"[Icons]",1)
    verifier = tracked_bytes("scripts/verify-development-packages.py")
    old = g["BASE_LOCK"].encode()
    assert verifier.count(old)==1
    verifier = verifier.replace(old,g["LOCK"].encode())
    marker = b"expected = {p: filehash(root / p) for p in docs}"
    assert verifier.count(marker)==1
    extra = ("docs += "+repr(["third-party-notices/abt-ui-icons/"+n for n in names])+"\n").encode()
    files["scripts/verify-development-packages.py"] = verifier.replace(marker,extra+marker,1)
    attrs = tracked_bytes(".gitattributes")
    assert not any(f"/vendor/{name}-icon-probe/**".encode() in attrs for name in inventory)
    attrs += b"\n# T007 exact reviewed icon vendor bytes.\n"+b"".join(f"/vendor/{name}-icon-probe/** -text\n".encode() for name in sorted(inventory))
    attrs += b"/vendor/icon-probe-provenance.json -text\n"
    files[".gitattributes"] = attrs
    assert len(files)<256 and sum(len(raw) for raw in files.values())<=4*1024*1024
    index = {"schema":1,"scope":"source materialization only; atomic import and legacy guard migration pending",
             "technical_head":"3fbd4b5a8d79845f9edcfd1a14d0dc76022c2eaf","approval":"security/evidence/t007-human-acceptance.json",
             "source_head":subprocess.check_output(["git","rev-parse","HEAD"],cwd=root,text=True).strip(),
             "files":{p:{"bytes":len(raw),"sha256":sha(raw),"git_blob":blob(raw)} for p,raw in sorted(files.items())}}
    index_raw = (json.dumps(index,sort_keys=True,indent=2)+"\n").encode()
    # Fixed order, timestamps and stored entries: byte-identical ZIP on both OS.
    bundle = tmp/"abt-t007-materialization.zip"
    assert not bundle.exists()
    with zipfile.ZipFile(bundle,"x",compression=zipfile.ZIP_STORED) as z:
        for path, raw in sorted({**files,"T007-MATERIALIZATION.json":index_raw}.items()):
            p = pathlib.PurePosixPath(path)
            assert not p.is_absolute() and ".." not in p.parts and "\\" not in path
            entry = zipfile.ZipInfo(path,(1980,1,1,0,0,0))
            entry.create_system=3
            entry.external_attr=0o100644<<16
            z.writestr(entry,raw)
    with zipfile.ZipFile(bundle) as z:
        assert z.testzip() is None
        assert set(z.namelist()) == set(files)|{"T007-MATERIALIZATION.json"}
        assert all(z.read(p)==raw for p,raw in files.items())
    print("ABT-T007-MATERIALIZATION-PASS",len(files),bundle.stat().st_size,sha(bundle.read_bytes()),flush=True)
    export("T007-MATERIALIZATION.json",index_raw)
    # Connector-readable fallback with bounded source-only content; do not
    # include original icon bytes, runner environment, credentials, binaries
    # or unrelated workspace files. Verify the whole manifest before import.
    for p,raw in sorted(files.items()):
        export("T007/"+p,raw)
    print("ABT-T007-SOURCE-EXPORT-COMPLETE",len(files),sha(index_raw),flush=True)
