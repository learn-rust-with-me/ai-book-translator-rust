"""Read-only CI orchestration for T094C.6. All font generation/runtime code Rust.

Candidate root is a disposable detached Git worktree. No committed lock,
manifest, guard, policy, application source or existing PR is changed.
"""
import base64
import copy
import hashlib
import json
import os
import pathlib
import re
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import tomllib

assert __debug__ and os.environ.get("GITHUB_ACTIONS") == "true"
root = pathlib.Path.cwd().resolve()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
tmp = pathlib.Path(os.environ["RUNNER_TEMP"]).resolve()
exp = root / "experiments/t094c6-icons"
os_name = os.environ["RUNNER_OS"]
assert os_name in ("Windows", "Linux")
assert sys.argv[1:] in ([], ["--prepare-only"], ["--export-integration"])
export_integration = sys.argv[1:] == ["--export-integration"]
prepare_only = sys.argv[1:] == ["--prepare-only"] or export_integration
if export_integration:
    assert os.environ.get("GITHUB_REF") == "refs/heads/integration/t007-permanent-icon-vendor"
win = os_name == "Windows"
exe = ".exe" if win else ""
base_lock = "b6f270566568e866aa86747dc1be260cdcec2755a5497e7748fee29dedeb548b"
pins = {
    "iced_graphics": ("0.14.0", "234ca1c2cec4155055f68fa5fad1b5242c496ac8238d80a259bca382fb44a102", "src/text.rs"),
    "iced_tiny_skia": ("0.14.1", "c267596d742714b1853cc10c3983a367762816fc4836bd3b79f76ce76787d6f8", "src/lib.rs"),
    "iced_wgpu": ("0.14.0", "ff144a999b0ca0f8a10257934500060240825c42e950ec0ebee9c8ae30561c13", "src/lib.rs"),
}
def sha(raw):
    return hashlib.sha256(raw).hexdigest()
def blob(raw):
    return hashlib.sha1(f"blob {len(raw)}\0".encode("ascii")+raw).hexdigest()
def read(p, maximum=16*1024*1024):
    assert p.is_file() and not p.is_symlink() and 0 < p.stat().st_size <= maximum, p.name
    return p.read_bytes()
def run(args, cwd=root, env=None, capture=False, timeout=1800):
    try:
        return subprocess.run([str(a) for a in args], cwd=cwd, env=env,
                              check=True, timeout=timeout, capture_output=capture)
    except subprocess.CalledProcessError as error:
        if capture and error.stderr:
            print(error.stderr.decode("utf-8",errors="replace")[-24000:],file=sys.stderr,flush=True)
        raise
def replace_once(raw, old, new):
    assert raw.count(old)==1, old[:80]
    return raw.replace(old,new,1)
def export(label, raw):
    print("ABT-ICON-EXPORT", label, len(raw), sha(raw), blob(raw), (len(raw)+3000-1)//3000)
    for i,start in enumerate(range(0,len(raw),3000)):
        print("ABT-ICON-DATA",label,i,base64.b64encode(raw[start:start+3000]).decode("ascii"))


# Rust/Cargo can place dependency artifacts in per-unit build directories
# rather than a single release/deps directory. Use only this build's reported
# library paths; do not glob the target tree or select stale compiled units.
def renderer_link_inputs(records,target_root):
    target_root=target_root.resolve()
    artifacts={};dependency_dirs=set()
    for record in records:
        if record.get("reason")!="compiler-artifact":
            continue
        name=record["target"]["name"]
        for filename in record["filenames"]:
            p=pathlib.Path(filename)
            if p.suffix.lower() not in (".rlib",".rmeta",".so",".dylib",".dll"):
                continue
            p=p.resolve(strict=True)
            assert p.is_file() and p.is_relative_to(target_root), ("unexpected Cargo library path",str(p))
            dependency_dirs.add(p.parent)
            if p.suffix==".rlib":
                artifacts.setdefault(name,set()).add(p)
    assert artifacts and dependency_dirs
    return artifacts,sorted(dependency_dirs,key=str)

def renderer_rlib(artifacts,name):
    matches=artifacts.get(name,set())
    assert len(matches)==1, ("expected one exact renderer rlib",name,sorted(map(str,matches)))
    return next(iter(matches))

def renderer_link_response(path,dependency_dirs,native=()):
    # rustc @response files contain one argument per line. Keep spaces in
    # paths verbatim and avoid the Windows process command-line length limit.
    args=[]
    for p in dependency_dirs:
        args.extend(("-L",f"dependency={p}"))
    for p in sorted(set(native)):
        args.extend(("-L",p))
    assert args and all("\n" not in a and "\r" not in a and "\0" not in a for a in args)
    path.write_bytes(("\n".join(args)+"\n").encode("utf-8"))
    return "@"+str(path)

def test_renderer_link_layout():
    # Exercise real rustc transitive rlib resolution, including paths with
    # spaces, both legacy deps and split Cargo compilation-unit directories.
    with tempfile.TemporaryDirectory(prefix="abt link ",dir=tmp) as scratch:
        scratch=pathlib.Path(scratch)
        leaf_src=scratch/"leaf.rs";mid_src=scratch/"mid.rs";probe_src=scratch/"probe.rs"
        leaf_src.write_text("pub fn answer() -> u32 { 42 }\n",encoding="utf-8")
        mid_src.write_text("pub fn answer() -> u32 { abt_link_leaf::answer() }\n",encoding="utf-8")
        probe_src.write_text("fn main() { assert_eq!(abt_link_mid::answer(), 42); }\n",encoding="utf-8")
        for layout in ("legacy","per-unit"):
            target_root=scratch/layout
            if layout=="legacy":
                leaf_dir=mid_dir=target_root/"release/deps"
            else:
                leaf_dir=target_root/"release/build/abt_link_leaf/leaf-hash/out"
                mid_dir=target_root/"release/build/abt_link_mid/mid-hash/out"
            leaf_dir.mkdir(parents=True,exist_ok=True)
            mid_dir.mkdir(parents=True,exist_ok=True)
            leaf=leaf_dir/"libabt_link_leaf-a11ce.rlib"
            mid=mid_dir/"libabt_link_mid-b11ce.rlib"
            run(["rustc","--edition=2021","--crate-type=rlib","--crate-name","abt_link_leaf",
                 "-C","metadata=abt_link_leaf_test",leaf_src,"-o",leaf])
            run(["rustc","--edition=2021","--crate-type=rlib","--crate-name","abt_link_mid",
                 "-C","metadata=abt_link_mid_test","--extern",f"abt_link_leaf={leaf}",mid_src,"-o",mid])
            records=[{"reason":"compiler-artifact","target":{"name":name},"filenames":[str(p)]}
                     for name,p in (("abt_link_leaf",leaf),("abt_link_mid",mid))]
            artifacts,dirs=renderer_link_inputs(records,target_root)
            assert set(dirs)=={leaf_dir.resolve(),mid_dir.resolve()}
            probe=target_root/("probe"+exe)
            command=["rustc","--edition=2021","--extern",f"abt_link_mid={renderer_rlib(artifacts,'abt_link_mid')}",
                     probe_src,"-o",probe]
            if layout=="per-unit":
                missing=subprocess.run([str(a) for a in [*command,"-L",f"dependency={mid_dir}"]],
                                       cwd=root,capture_output=True,timeout=120)
                assert missing.returncode!=0 and b"E0463" in missing.stderr and not probe.exists()
            response=renderer_link_response(target_root/"rustc args.txt",dirs)
            run([*command,response])
            run([probe])
            print("ABT-ICON-RENDERER-LINK-LAYOUT-PASS",os_name,layout,len(dirs),flush=True)

test_renderer_link_layout()

# Verify the exact previously accepted input and the full pinned artwork set.
assert sha(read(root/"Cargo.lock"))==base_lock
assert blob(read(root/"Cargo.toml"))=="18a5700bb92c2fcdcc6432db709a63f7c8573a14"
assert blob(read(root/"deny.toml"))=="83392a98b08dd7dfde895bea330c40988fdbb012", "deny.toml exact bytes changed; check Git attributes"
original_policy=read(root/"deny.toml")
prov_raw=read(exp/"provenance.json")
assert blob(prov_raw)=="f6cd39d89b168b0308b43d0abeec2fbe9cf7af2d"
prov=json.loads(prov_raw)
assert prov["source_commit"]=="f12b0de177fbc2a6795e99be065887e72b237123"
assert [i["codepoint"] for i in prov["icons"]]==["E800","E801","E802","E803","E804","E805","F00C"]
for i in prov["icons"]:
    name=i["name"]
    assert re.fullmatch(r"[a-z-]+",name)
    assert blob(read(exp/"sources"/(name+".svg"),2048))==i["svg_blob"]
    m=read(exp/"sources"/(name+".json"),4096)
    assert blob(m)==i["metadata_blob"] and json.loads(m)["contributors"]==i["contributors"]
notice_blobs={
    "LUCIDE-ISC.txt":"325e8ff0aae2dde3134c1ceed780a11d7bd8f544",
    "FEATHER-MIT.txt":"1f4f4336baff1185dc78ae9e78cac46628dcc869",
    "ICED-MIT.txt":"f1148e26eac8202a1c2a170b41aa766d7dbb0c8d",
    "FEATHER-FORK-MIT-2017.txt":"b869713b76ff3102aec0fb570d694e60ee82ff30",
    "FEATHERITY-ISC-2020.txt":"d9d31bd1ade74bc79ad332c38bbcf35687298df9",
    "LUCIDE-ISC-2020.txt":"66cc022075c703876c0506bc40290cf4015e3a29",
}
assert len(prov["licenses"])==len(notice_blobs)
assert {i["name"]:i["blob"] for i in prov["licenses"]}==notice_blobs
assert {p.name for p in (exp/"licenses").iterdir()}==set(notice_blobs)
for i in prov["licenses"]:
    assert blob(read(exp/"licenses"/i["name"],16384))==i["blob"]
ancestor=prov["feather_ancestry"]
assert ancestor["feather_commit"]=="b15b4a7535d83172d7dee408b4cf099b0550bdcb"
assert ancestor["lucide_initial_commit"]=="433bbae4f1d4abb50a26306d6679a38ace5c8b78"
assert ancestor["identical_git_tree"]=="d5c5bae1cdf4ff793e2804ecf10104b04f11af01"
assert ancestor["original_mit_blob"]==notice_blobs["FEATHER-FORK-MIT-2017.txt"]
assert set(ancestor["all_seven_original_svg_blobs"])=={i["name"] for i in prov["icons"]}
print("ABT-ICON-HISTORICAL-NOTICES-PASS",len(notice_blobs),ancestor["identical_git_tree"],flush=True)
assert {p.name for p in (exp/"sources").iterdir()}=={i["name"]+ext for i in prov["icons"] for ext in (".svg",".json")}
print("ABT-ICON-PROVENANCE-PASS",len(prov["icons"]),len(prov["licenses"]),flush=True)
run(["cargo","fetch","--locked"])
baseline_meta=tmp/"abt-i6-baseline-meta.json"
baseline_meta.write_bytes(run(["cargo","metadata","--locked","--all-features","--format-version","1"],capture=True).stdout)
run([sys.executable,"-I","scripts/verify-committed-gui-vendor.py",baseline_meta])
if not win:
    run([sys.executable,"-I","scripts/verify-license-remediation.py","--guard"])

# Generate independently twice, plus standalone Rust positive/negative tests.
gen=tmp/("abt-icon-gen"+exe);tests=tmp/("abt-icon-tests"+exe)
for p in [gen,tests,tmp/"abt-icons-a.ttf",tmp/"abt-icons-b.ttf"]:
    assert not p.exists()
run(["rustc","--edition=2021","-D","warnings","--test",exp/"generate-icons.rs","-o",tests])
run([tests])
run(["rustc","--edition=2021","-D","warnings","-O",exp/"generate-icons.rs","-o",gen])
font_path=tmp/"abt-icons-a.ttf"
run([gen,font_path]);run([gen,tmp/"abt-icons-b.ttf"])
font=read(font_path,128*1024)
assert font==read(tmp/"abt-icons-b.ttf",128*1024)
# Existing output must be rejected and preserved.
bad=subprocess.run([str(gen),str(font_path)],cwd=root,timeout=30,capture_output=True)
assert bad.returncode!=0 and read(font_path)==font

# Independent structural validator (not the generator): table checksums,
# disjoint intervals, cmap and monotone glyph boundaries.
def u16(b,o): return struct.unpack_from(">H",b,o)[0]
def u32(b,o): return struct.unpack_from(">I",b,o)[0]
def sfnt_sum(b):
    b=b+b"\0"*((-len(b))%4)
    return sum(x[0] for x in struct.iter_unpack(">I",b)) & 0xffffffff
assert font[:4]==b"\x00\x01\x00\x00" and sfnt_sum(font)==0xb1b0afba
n=u16(font,4);assert n==10
tables={};intervals=[]
for i in range(n):
    at=12+i*16
    tag=font[at:at+4];check,off,size=struct.unpack_from(">III",font,at+4)
    assert tag not in tables and off%4==0 and off>=12+16*n and 0<size<=len(font)-off
    b=font[off:off+size]
    assert sfnt_sum(b[:8]+b"\0"*4+b[12:] if tag==b"head" else b)==check
    tables[tag]=b;intervals.append((off,off+size))
for a,b in zip(sorted(intervals),sorted(intervals)[1:]):assert a[1]<=b[0]
assert set(tables)=={b"head",b"hhea",b"hmtx",b"maxp",b"OS/2",b"post",b"name",b"cmap",b"loca",b"glyf"}
assert u16(tables[b"maxp"],4)==8 and u16(tables[b"head"],18)==1024
assert u16(tables[b"head"],50)==1 and u16(tables[b"OS/2"],8)==0
loca=list(x[0] for x in struct.iter_unpack(">I",tables[b"loca"]))
assert len(loca)==9 and loca[:2]==[0,0] and loca[-1]==len(tables[b"glyf"])
assert all(a<b for a,b in zip(loca[1:],loca[2:]))
for i in range(1,8):
    g=tables[b"glyf"][loca[i]:loca[i+1]];contours=u16(g,0)
    assert 1<=contours<=64
    ends=[u16(g,10+2*j) for j in range(contours)]
    points=ends[-1]+1
    assert 4<=points<=4096 and all(a<b for a,b in zip(ends,ends[1:]))
    at=10+2*contours
    assert u16(g,at)==0 and g[at+2:at+2+points]==bytes([1])*points
    assert at+2+points*5<=len(g)<=at+2+points*5+3
cmap=tables[b"cmap"];assert u16(cmap,2)==2
def mapped(cp):
    off=u32(cmap,8);assert u16(cmap,off)==4
    count=u16(cmap,off+6)//2
    for i in range(count):
        end=u16(cmap,off+14+2*i);start=u16(cmap,off+16+2*count+2*i)
        delta=u16(cmap,off+16+4*count+2*i);ro=u16(cmap,off+16+6*count+2*i)
        if start<=cp<=end:
            assert ro==0
            return (cp+delta)&0xffff
    return 0
codes=[0xe800,0xe801,0xe802,0xe803,0xe804,0xe805,0xf00c]
assert [mapped(x) for x in codes]==list(range(1,8))
assert all(mapped(x)==0 for x in (0,65,0xe7ff,0xe806,0xf00b,0xf00d,0xffff))
print("ABT-ICON-DETERMINISM-SFNT-PASS",len(font),sha(font),blob(font))
export("ABT-UI-Icons.ttf",font)
assert len(font)==16920 and sha(font)=="ac2231ef8e7cf59cf511418935bbeb232f073eaff583479aa2d493723c5735e4"
assert blob(font)=="801516290d04eb9c88563abbcf5b1f140a529211"
print("ABT-ICON-MATCH-VERIFIED-LINUX-REFERENCE",os_name,sha(font),flush=True)

# Create disposable candidate. Extract only bounded regular production files
# from the exact registry archives already fetched by Cargo; never write old
# Iced-Icons.ttf into the candidate source tree.
candidate=tmp/"abt-i6"
assert not candidate.exists()
run(["git","worktree","add","--detach",candidate,"HEAD"])
env={**os.environ,"GITHUB_WORKSPACE":str(candidate)}
env.pop("CARGO_TARGET_DIR",None)
env["ABT_GUI_FONT_MODE"]="combined"
def c_run(args,**kw):
    return run(args,cwd=candidate,env=env,**kw)
def c_read(p,maximum=16*1024*1024):
    return read(candidate/p,maximum)
def c_write(p,data):
    q=candidate/p;q.parent.mkdir(parents=True,exist_ok=True);q.write_bytes(data)
home=pathlib.Path(os.environ.get("CARGO_HOME",pathlib.Path.home()/".cargo"))
# The upstream revision-specific raw URL returned 404 in run 48459497121.
# We already independently verified the exact 0.14.0 tag MIT notice and
# the locked registry archives. Do not silently treat a missing revision
# as license approval. For this disposable experiment only, carry the exact
# retained MIT notice if the pinned archive declares MIT and the same repo.
# Record revision, archive contents and original source identity for later
# independent revision/notice review. Never promote a provisional vendor.
iced_tag_revision="3997291f318a8bc06fa522f5579836fb3feb94df"
iced_notice=read(exp/"licenses/ICED-MIT.txt")
assert blob(iced_notice)=="f1148e26eac8202a1c2a170b41aa766d7dbb0c8d"
tag_source_blobs={
    "iced_graphics":"35ff24fb8543eaf183f38f6830f8bed358d70615",
    "iced_tiny_skia":"249e8260336de6e788b1d3514596d89839a9cd13",
    "iced_wgpu":"ec103cf358d58b9d316d6901c97def7382508169",
}

# T006.2: content-equivalent upstream release evidence, not publisher SHA proof.
tiny_release=json.loads(read(root/"security/evidence/t0062-48472047064.json"))["tiny_skia_release"]
assert tiny_release["archive_revision"]=="0ecf60664df7b8ac7d7aef5f7279d5323027f693"
assert tiny_release["upstream_release_revision"]=="df71aa93b9750b20f45dcc4b2137c6c15488e3ee"
assert tiny_release["archive_sha256"]==pins["iced_tiny_skia"][1]
assert tiny_release["upstream_workspace_license"]=="MIT"
assert tiny_release["exact_publisher_revision_proven"] is False and tiny_release["human_approval"] is False
def tiny_release_matches(files,seen):
    expected=tiny_release["files"]
    if len(expected)!=13 or len([p for p in expected if p.startswith("src/")])!=11:
        return False
    if set(files)!=(set(expected)|{"Cargo.toml",".cargo_vcs_info.json"}):
        return False
    if set(seen)!=((set(expected)-{"LICENSE"})|{"Cargo.toml","Cargo.lock",".cargo_vcs_info.json"}):
        return False
    return all(len(files[p])==v["bytes"] and sha(files[p])==v["sha256"] and blob(files[p])==v["git_blob"]
               for p,v in expected.items())

old_icon=None;fira=None
inventory={}
base=tomllib.loads(c_read("Cargo.toml").decode("utf-8"))
base_packages=tomllib.loads(c_read("Cargo.lock").decode("utf-8"))["package"]
assert len(base_packages)==579
try:
    for name,(version,digest,change) in pins.items():
        archive=list((home/"registry/cache").glob(f"*/{name}-{version}.crate"))
        assert len(archive)==1 and sha(read(archive[0]))==digest
        prefix=f"{name}-{version}/";dest=f"vendor/{name}-icon-probe"
        files={};seen=set();total=0;archive_notices=[]
        with tarfile.open(archive[0],"r:gz") as t:
            for i,m in enumerate(t):
                assert i<1024 and m.name.startswith(prefix),m.name
                rel=m.name[len(prefix):]
                p=pathlib.PurePosixPath(rel)
                assert not p.is_absolute() and not any(x in (".","..") for x in p.parts) and "\\" not in rel and ":" not in rel
                if m.isdir(): continue
                assert m.isfile() and rel not in seen and 0<=m.size<=4*1024*1024
                seen.add(rel);total+=m.size;assert total<=16*1024*1024
                is_notice=any(re.match(r"(?i)^(license|licence|copying|copyright|notice)(?:$|[._ -])",part) for part in p.parts)
                if is_notice:
                    archive_notices.append(rel)
                    assert rel in ("LICENSE","LICENSE-MIT"), ("unreviewed additional archive notice",name,rel)
                allowed=(rel in ("Cargo.toml","Cargo.toml.orig",".cargo_vcs_info.json","README.md","LICENSE","LICENSE-MIT")
                         or rel.startswith("src/") or rel in ("fonts/FiraSans-Regular.ttf","fonts/Iced-Icons.ttf"))
                if not allowed: continue
                with t.extractfile(m) as stream: raw=stream.read(m.size+1)
                assert len(raw)==m.size
                if rel=="fonts/Iced-Icons.ttf":
                    assert name=="iced_graphics" and sha(raw)=="2289860dbd2201295bf451deb155561abf4b1fb06899d6f1f81eb294bfebb7ec"
                    old_icon=raw;continue
                if rel=="fonts/FiraSans-Regular.ttf":
                    assert name=="iced_graphics" and sha(raw)=="3dabf3d48bf4599f95cffd92f99ea426a014d5311f52a5eb5ec3af265e97cd97"
                    fira=raw
                files[rel]=raw
        manifest=tomllib.loads(files["Cargo.toml"].decode("utf-8"))
        assert manifest["package"]["name"]==name and manifest["package"]["version"]==version
        assert manifest["package"]["license"]=="MIT" and "license-file" not in manifest["package"]
        assert not any(k in manifest for k in ("test","bench","example","dev-dependencies"))
        vcs=json.loads(files[".cargo_vcs_info.json"]);rev=vcs["git"]["sha1"]
        assert re.fullmatch(r"[0-9a-f]{40}",rev)
        assert manifest["package"]["repository"]=="https://github.com/iced-rs/iced"
        for lic in archive_notices:
            assert files[lic]==iced_notice, ("archive MIT notice differs",name,lic)
        files["LICENSE"]=iced_notice
        before=files[change]
        tag_match=blob(before)==tag_source_blobs[name]
        # Verified from both preflight logs and independently retrieved tag
        # LICENSE/source. The 0.14.1 tiny-skia VCS revision is unavailable.
        expected_revisions={
            "iced_graphics":iced_tag_revision,
            "iced_tiny_skia":"0ecf60664df7b8ac7d7aef5f7279d5323027f693",
            "iced_wgpu":iced_tag_revision,
        }
        assert rev==expected_revisions[name], (name,"archive revision drift")
        if name=="iced_tiny_skia":
            assert blob(before)=="453fc3421ca07521bf79b23f3d507035a31dae57"
            assert not archive_notices and tiny_release_matches(files,seen), "tiny-skia release content or MIT notice mismatch"
            for changed in ("src/lib.rs","LICENSE","Cargo.toml.orig"):
                altered=dict(files);altered[changed]+=b"!"
                assert not tiny_release_matches(altered,seen)
            assert not tiny_release_matches(files,set(seen)|{"src/unreviewed.rs"})
            print("ABT-TINY-SKIA-RELEASE-CONTENT-MATCH-PASS",rev,tiny_release["upstream_release_revision"],
                  "11 sources, original manifest, MIT notice and negative controls; human acceptance pending",
                  flush=True)
        else:
            assert tag_match, (name,"exact upstream source mismatch")
        notice_status=("archive-exact" if archive_notices else
                       "exact-revision-tag-notice" if rev==iced_tag_revision and tag_match else
                       "tag-notice-provisional")
        print("ABT-ICON-ARCHIVE-PROVENANCE",json.dumps({
            "name":name,"version":version,"archive_sha256":digest,"archive_revision":rev,
            "path_in_vcs":vcs.get("path_in_vcs"),"archive_notice_paths":sorted(archive_notices),
            "notice_status":notice_status,"retained_notice_revision":iced_tag_revision,
            "original_source_blob":blob(before),"tag_source_blob":tag_source_blobs[name],
            "tag_source_match":tag_match,"archive_file_inventory":sorted(seen)
        },sort_keys=True),flush=True)
        export(name+"-vcs.json",files[".cargo_vcs_info.json"])
        export(name+"-original-manifest.toml",files["Cargo.toml"])
        export(name+"-original-source.rs",before)
        if name=="iced_graphics":
            after=replace_once(before,b'../fonts/Iced-Icons.ttf',b'../fonts/ABT-UI-Icons.ttf')
            files["fonts/ABT-UI-Icons.ttf"]=font
        else:
            after=replace_once(before,b'Font::with_name("Iced-Icons")',b'Font::with_name("ABT UI Icons")')
        files[change]=after
        assert all(b"Iced-Icons.ttf" not in b for p,b in files.items() if p.startswith("src/"))
        for p,b in sorted(files.items()):
            c_write(f"{dest}/{p}",b)
        inventory[name]={"version":version,"archive_sha256":digest,"revision":rev,
                         "license_notice_status":notice_status,"retained_notice_revision":iced_tag_revision,
                         "archive_notice_paths":sorted(archive_notices),"tag_source_match":tag_match,
                         "original_source_git_blob":blob(before),"tag_source_git_blob":tag_source_blobs[name],
                         "archive_file_inventory":sorted(seen),
                         "patched_file":change,"original_sha256":sha(before),"patched_sha256":sha(after),
                         "files":{p:{"bytes":len(b),"sha256":sha(b)} for p,b in sorted(files.items())}}
        if name=="iced_tiny_skia":
            inventory[name]["verified_release_content_revision"]=tiny_release["upstream_release_revision"]
            inventory[name]["verified_release_content_files"]=tiny_release["files"]
            inventory[name]["exact_publisher_revision_proven"]=False
            inventory[name]["human_approval"]=False
    assert old_icon is not None and fira is not None
    assert not list((candidate/"vendor").glob("*-icon-probe/fonts/Iced-Icons.ttf"))
    assert all(old_icon not in b.read_bytes() for b in (candidate/"vendor/iced_graphics-icon-probe").rglob("*") if b.is_file())
    inventory_bytes=(json.dumps(inventory,sort_keys=True,indent=2)+"\n").encode()
    c_write("vendor/icon-probe-provenance.json",inventory_bytes)
    export("vendor-icon-provenance.json",inventory_bytes)
    root_manifest=c_read("Cargo.toml")
    marker=b'"vendor/iced_winit-font-probe"]'
    added=b', '+b', '.join(f'"vendor/{name}-icon-probe"'.encode() for name in pins)
    candidate_manifest=replace_once(root_manifest,marker,marker[:-1]+added+b"]")
    candidate_manifest+=b"\n"+b"".join(f'{name} = {{ path = "vendor/{name}-icon-probe" }}\n'.encode() for name in pins)
    expected=copy.deepcopy(base)
    for name in pins:
        path=f"vendor/{name}-icon-probe"
        expected["workspace"]["exclude"].append(path)
        expected["patch"]["crates-io"][name]={"path":path}
    assert tomllib.loads(candidate_manifest.decode())==expected
    c_write("Cargo.toml",candidate_manifest)
    # A targeted update unlocked seven unrelated windows-sys edges in
    # both runners (48461910393). Prefer Cargo's conservative workspace
    # update. Never accept unrelated dependency downgrades.
    old=copy.deepcopy(base_packages)
    for p in old:
        if p["name"] in pins:
            version,digest,_=pins[p["name"]]
            assert p["version"]==version and p["checksum"]==digest
            del p["source"];del p["checksum"]
    key=lambda p: (p["name"],p["version"],p.get("source",""))
    def same_graph(raw, expected_packages):
        entries=tomllib.loads(raw.decode())["package"]
        return len(entries)==579 and sorted(entries,key=key)==sorted(expected_packages,key=key)
    # A seed is a resolver input, not a claimed Cargo-generated result.
    # Derive only three source/checksum identity transitions from the
    # already accepted lock; preserve every original dependency edge.
    base_raw=read(root/"Cargo.lock")
    assert sha(base_raw)==base_lock and c_read("Cargo.lock")==base_raw
    blocks=base_raw.split(b"[[package]]\n")
    migrated=set()
    for i in range(1,len(blocks)):
        for name,(version,digest,_) in pins.items():
            if blocks[i].startswith(f'name = "{name}"\nversion = "{version}"\n'.encode()):
                assert name not in migrated
                blocks[i]=replace_once(blocks[i],b'source = "registry+https://github.com/rust-lang/crates.io-index"\n',b"")
                blocks[i]=replace_once(blocks[i],f'checksum = "{digest}"\n'.encode(),b"")
                migrated.add(name)
    assert migrated==set(pins)
    seed=b"[[package]]\n".join(blocks)
    assert same_graph(seed,old) and len(seed)==146828
    # Negative control: exact graph predicate must reject the observed
    # seven downgrades, as well as a single altered edge.
    drift={
        ("errno","0.3.15"):"0.52.0",
        ("quinn-udp","0.5.16"):"0.52.0",
        ("rustix","1.1.6"):"0.52.0",
        ("socket2","0.6.5"):"0.60.2",
        ("tempfile","3.27.0"):"0.52.0",
        ("uds_windows","1.2.1"):"0.60.2",
        ("winapi-util","0.1.11"):"0.52.0",
    }
    def observed_drift(only_first=False):
        result=copy.deepcopy(old)
        touched=set()
        for p in result:
            ident=(p["name"],p["version"])
            if ident in drift and (not only_first or ident==("errno","0.3.15")):
                assert p["dependencies"].count("windows-sys 0.61.2")==1
                p["dependencies"]=["windows-sys "+drift[ident] if d=="windows-sys 0.61.2" else d for d in p["dependencies"]]
                touched.add(ident)
        assert len(touched)==(1 if only_first else 7)
        return result
    assert not same_graph(seed,observed_drift()) and not same_graph(seed,observed_drift(True))
    print("ABT-ICON-GRAPH-NEGATIVE-CONTROLS-PASS",flush=True)
    # Cargo itself resolves first; if it repeats the exact reviewed
    # seven-edge drift, re-seed from baseline and run Cargo's real
    # non-locked resolver, followed by locked fetch and metadata.
    c_run(["cargo","update","--workspace","--offline"])
    lock=c_read("Cargo.lock")
    strategy="cargo-workspace-update"
    if not same_graph(lock,old):
        export("Cargo.lock-workspace-rejected",lock)
        assert same_graph(lock,observed_drift()), "unexpected conservative resolver delta"
        print("ABT-ICON-OBSERVED-SEVEN-EDGE-DRIFT",sha(lock),flush=True)
        print("ABT-ICON-RESOLVER-SEED",len(seed),sha(seed),flush=True)
        c_write("Cargo.lock",seed)
        c_run(["cargo","metadata","--offline","--all-features","--format-version","1"],capture=True)
        lock=c_read("Cargo.lock")
        strategy="baseline-identity-seed-cargo-resolved"
    new=tomllib.loads(lock.decode())["package"]
    lock_sha=sha(lock)
    print("ABT-ICON-RESOLVER-STRATEGY",strategy,lock_sha,flush=True)
    # Retain actual Cargo-generated bytes even when the strict graph check
    # rejects them. An export is diagnostic evidence, NOT an accepted lock.
    export("Cargo.lock",lock);export("Cargo.toml",candidate_manifest)
    def keyed(packages):
        result={key(p):p for p in packages}
        assert len(result)==len(packages),"duplicate package identities"
        return result
    exp_map=keyed(old);actual_map=keyed(new)
    missing=sorted(exp_map.keys()-actual_map.keys())
    added=sorted(actual_map.keys()-exp_map.keys())
    changed=[]
    for k in sorted(exp_map.keys()&actual_map.keys()):
        a=exp_map[k];b=actual_map[k]
        if a!=b:
            fields={field:{"expected":a.get(field),"actual":b.get(field),
                           "expected_present":field in a,"actual_present":field in b}
                    for field in sorted(a.keys()|b.keys())
                    if field not in a or field not in b or a[field]!=b[field]}
            changed.append({"identity":k,"fields":fields})
    delta={"expected_count":len(old),"actual_count":len(new),
           "missing_count":len(missing),"added_count":len(added),"changed_count":len(changed),
           "missing":missing[:32],"added":added[:32],"changed":changed[:32],
           "candidate_lock_sha256":lock_sha}
    print("ABT-ICON-EXACT-GRAPH-DIFF",json.dumps(delta,sort_keys=True),flush=True)
    # Preserve the original exact equality check; do not normalize away
    # dependency edges or allow arbitrary new versions/metadata.
    assert len(new)==579 and sorted(old,key=key)==sorted(new,key=key),"unexpected resolved dependency delta"
    assert not missing and not added and not changed
    assert lock_sha!=base_lock
    # Deterministic raw lock identity, in addition to full parsed equality.
    # A changed serialization fails closed and is exported for inspection.
    assert lock==seed,"Cargo output differs from exact baseline identity-transition bytes"
    c_run(["cargo","fetch","--locked","--offline"])
    meta=json.loads(c_run(["cargo","metadata","--locked","--offline","--all-features","--format-version","1"],capture=True).stdout)
    # Compare real resolver nodes, features, dependency aliases, and kinds
    # for all targets and each explicit OS target. Only the three source
    # identities may differ. Paths and package IDs are platform-specific;
    # map them to exact name/version/source identities, not names alone.
    def normalized_resolve(m,patched):
        ids={}
        for p in m["packages"]:
            source=p["source"]
            if p["name"] in pins:
                assert p["version"]==pins[p["name"]][0]
                assert source==(None if patched else "registry+https://github.com/rust-lang/crates.io-index")
                source="reviewed-icon-identity-transition"
            ids[p["id"]]=(p["name"],p["version"],source or "path")
        assert len(ids)==len(m["packages"]) and len(set(ids.values()))==len(ids)
        def kinds(d):
            return sorted(d["dep_kinds"],key=lambda v:json.dumps(v,sort_keys=True))
        nodes=[]
        for n in m["resolve"]["nodes"]:
            deps=[{"name":d["name"],"pkg":ids[d["pkg"]],"kinds":kinds(d)} for d in n["deps"]]
            nodes.append({"id":ids[n["id"]],"features":sorted(n["features"]),
                          "dependencies":sorted(ids[x] for x in n["dependencies"]),
                          "deps":sorted(deps,key=lambda v:json.dumps(v,sort_keys=True))})
        return {"workspace":sorted(ids[x] for x in m["workspace_members"]),
                "root":ids[m["resolve"]["root"]] if m["resolve"]["root"] else None,
                "nodes":sorted(nodes,key=lambda v:v["id"])}
    def compare_resolve(a,b,label):
        left=normalized_resolve(a,False);right=normalized_resolve(b,True)
        if left!=right:
            x={tuple(n["id"]):n for n in left["nodes"]}
            y={tuple(n["id"]):n for n in right["nodes"]}
            delta={"missing":sorted(x.keys()-y.keys()),"added":sorted(y.keys()-x.keys()),
                   "changed":[{"id":k,"baseline":x[k],"candidate":y[k]}
                              for k in sorted(x.keys()&y.keys()) if x[k]!=y[k]]}
            print("ABT-ICON-METADATA-DIFF",label,json.dumps(delta,sort_keys=True)[:16000],flush=True)
        assert left==right, ("Cargo resolved metadata drift",label)
        print("ABT-ICON-METADATA-EXACT-PASS",label,len(left["nodes"]),
              sha(json.dumps(left,sort_keys=True,separators=(",",":")).encode()),flush=True)
    compare_resolve(json.loads(read(baseline_meta)),meta,"all-targets")
    for platform in ("x86_64-pc-windows-msvc","x86_64-unknown-linux-gnu"):
        cmd=["cargo","metadata","--locked","--offline","--all-features","--format-version","1","--filter-platform",platform]
        a=json.loads(run(cmd,capture=True).stdout)
        b=json.loads(c_run(cmd,capture=True).stdout)
        compare_resolve(a,b,platform)
    assert c_read("Cargo.lock")==lock and sha(read(root/"Cargo.lock"))==base_lock
    workspace=[p for p in meta["packages"] if p["id"] in meta["workspace_members"]]
    assert len(workspace)==5 and {p["name"] for p in workspace}=={"ai-book-translator","translator-desktop","iced-design-framework","security-core","task-scheduler"}
    assert all(p["publish"]==[] and p["license"] is None and p["license_file"] is None for p in workspace)
    for name,(version,_,_) in pins.items():
        p=[p for p in meta["packages"] if p["name"]==name]
        assert len(p)==1 and p[0]["version"]==version and p[0]["source"] is None and p[0]["license"]=="MIT"
        assert pathlib.Path(p[0]["manifest_path"]).resolve()==(candidate/f"vendor/{name}-icon-probe/Cargo.toml").resolve()
    print("ABT-ICON-GRAPH-PASS",len(new),lock_sha,"only three registry-to-path identities")
    assert c_read("deny.toml")==original_policy
    print("ABT-ICON-ARCHIVE-REVISION-REVIEW-PENDING: exact publisher revision unavailable; full source and MIT notice match upstream release df71aa9; human acceptance required before promotion",flush=True)
    if export_integration:
        # Preserve prior experiment evidence and verified raw Cargo output.
        # Materialize only after graph, source and policy byte guards pass.
        import runpy
        m=runpy.run_path(str(exp/"materialize-integration.py"))
        m["materialize"](root,candidate,tmp,inventory,inventory_bytes,lock,candidate_manifest,prov,export,sha,blob)
    if prepare_only:
        print("ABT-ICON-PREFLIGHT-PASS",os_name,sha(font),lock_sha,flush=True)
        sys.exit(0)
    # Run exact original strict policy, never add an advisory/license exemption.
    results=[]
    for args in (["cargo","audit","--deny","warnings"],["cargo","deny","--locked","check"],
                 ["cargo","deny","--locked","--workspace","--all-features","check"]):
        rc=subprocess.run(args,cwd=candidate,env=env,timeout=600).returncode
        results.append(rc);print("ABT-ICON-POLICY-RESULT"," ".join(args),rc)
    assert results==[0,0,0],"candidate policy rejected"
    assert c_read("Cargo.lock")==lock and c_read("deny.toml")==original_policy
    # Carry source, actual conversion/copyright attribution and exact code
    # licenses into candidate packages. No other distribution approval.
    notice="third-party-notices/abt-ui-icons"
    for i in prov["licenses"]:
        c_write(f"{notice}/{i['name']}",read(exp/"licenses"/i["name"]))
    c_write(f"{notice}/provenance.json",prov_raw)
    c_write(f"{notice}/README.md",(
        "# ABT UI Icons experimental font\n\nDerived from Lucide 0.468.0 (ISC), pinned SVGs and "
        "Feather portions (MIT). Retain exact original 2017 Feather MIT, 2020 Featherity ISC and Lucide ISC notices, "
        "current Lucide ISC, reference Feather MIT and Iced MIT notices. "
        "The initial Lucide fork and Feather source commit share the complete Git tree d5c5bae1cdf4ff793e2804ecf10104b04f11af01. "
        "See provenance.json for pinned SVG, metadata and historical notice sources. "
        "Deterministic fixed-grid conversion from the seven reviewed SVG paths. "
        "E801 is a neutral book symbol, not the Iced logo. Iced path-vendored code uses the retained MIT notice. "
        "See provenance.json and the generator in experiments/t094c6-icons. "
        "Experimental, not a release or complete distribution review.\n\n"
        f"Font SHA-256: {sha(font)}\n").encode())
    notice_names=["README.md","provenance.json"]+[i["name"] for i in prov["licenses"]]
    # Extend the actual Inno inventory in the disposable tree only.
    iss=c_read("deploy/windows/installer.iss")
    marker=b"[Icons]"
    entries=b"".join((f'Source: "..\\\\..\\\\dist\\\\windows-staging\\\\third-party-notices\\\\abt-ui-icons\\\\{name}"; DestDir: "{{app}}\\\\third-party-notices\\\\abt-ui-icons"; Flags: ignoreversion\n').encode() for name in notice_names)
    # Python literal above uses escaped Windows path separators; require one.
    entries=entries.replace(b"\\\\",b"\\")
    c_write("deploy/windows/installer.iss",replace_once(iss,marker,entries+marker))
    # Preserve original package-verifier algorithm and exact inventory; only
    # bind the new Cargo-produced lock and add exact candidate notice paths.
    verifier=c_read("scripts/verify-development-packages.py")
    verifier=replace_once(verifier,base_lock.encode(),lock_sha.encode())
    marker=b"expected = {p: filehash(root / p) for p in docs}"
    add=("docs += "+repr([notice+"/"+x for x in notice_names])+"\n").encode()
    c_write("scripts/verify-icon-candidate-packages.py",replace_once(verifier,marker,add+marker))
    # Independent real workspace fmt/check/Clippy and tests via actual packager.
    c_run(["cargo","fmt","--all","--","--check"])
    c_run(["cargo","clippy","--workspace","--all-targets","--locked","--","-D","warnings"])
    if win:
        iscc=pathlib.Path(os.environ["ProgramFiles(x86)"])/"Inno Setup 6/ISCC.exe"
        assert iscc.is_file()
        c_run(["pwsh","-NoProfile","-File","scripts/build-windows.ps1","-Installer","-InnoCompiler",iscc])
        c_run([sys.executable,"-I","scripts/verify-icon-candidate-packages.py","windows"])
        stage=candidate/"dist/windows-staging"
    else:
        for kind,args in (("linux-headless",["--headless"]),("linux-desktop",[])):
            c_run(["bash","scripts/build-linux.sh",*args])
            c_run([sys.executable,"-I","scripts/verify-icon-candidate-packages.py",kind])
        stage=candidate/"dist/linux-desktop-staging"
    def verify_binary(p):
        b=read(p,256*1024*1024)
        assert font in b and fira in b and old_icon not in b
        print("ABT-ICON-BINARY-PASS",p.name,len(b),sha(b),"new and Fira present; original absent")
    verify_binary(stage/("translator-desktop"+exe))
    for name in notice_names:
        assert read(stage/notice/name)==c_read(notice+"/"+name)
    print("ABT-ICON-PACKAGING-PASS",os_name)
    # Cargo JSON reports actual compiled unit identities/rlibs. Link a
    # standalone Rust fixture against those exact libraries: verify both
    # renderer constants, global font lookup, shaping and Swash rasterization
    # for seven glyphs at five sizes (no fallback permitted).
    target_args=["--target","x86_64-pc-windows-msvc"] if win else []
    for gpu in (False,True):
        args=["cargo","build","-p","translator-desktop","--release","--locked",*target_args,
              *(["--features","gpu-native"] if gpu else []),"--message-format=json"]
        output=c_run(args,capture=True,timeout=2400)
        if output.stderr:
            print(output.stderr.decode("utf-8",errors="replace"),flush=True)
        records=[]
        for line in output.stdout.splitlines():
            try: records.append(json.loads(line))
            except ValueError: continue
        artifacts,dependency_dirs=renderer_link_inputs(records,candidate/"target")
        native=[p for record in records if record.get("reason")=="build-script-executed"
                for p in record.get("linked_paths",[])]
        assert "iced_tiny_skia" in artifacts and "iced_graphics" in artifacts and "iced_core" in artifacts
        assert ("iced_wgpu" in artifacts)==gpu and ("wgpu" in artifacts)==gpu
        if win and gpu: assert "gpu_allocator" in artifacts
        assert not ({"ttf_parser","owned_ttf_parser","ab_glyph","paste","ravif","rav1e","metal"} & set(artifacts))
        target= candidate/"target"/("x86_64-pc-windows-msvc/release" if win else "release")
        verify_binary(target/("translator-desktop"+exe))
        probe=tmp/("abt-icon-render-"+("gpu" if gpu else "cpu")+exe)
        names=["iced_core","iced_graphics","iced_tiny_skia"]+(["iced_wgpu"] if gpu else [])
        response=renderer_link_response(tmp/("abt-icon-link-"+("gpu" if gpu else "cpu")+".args"),
                                        dependency_dirs,native)
        compiler=["rustc","--edition=2021",*target_args,response,
                  *(["--cfg","abt_gpu"] if gpu else []),exp/"renderer-probe.rs","-o",probe]
        for name in names: compiler.extend(["--extern",f"{name}={renderer_rlib(artifacts,name)}"])
        print("ABT-ICON-RENDERER-LINK-INPUTS",os_name,"gpu" if gpu else "cpu",
              len(dependency_dirs),len(set(native)),flush=True)
        c_run(compiler)
        c_run([probe,font_path],timeout=120)
        print("ABT-ICON-COMPILER-RENDERER-PASS",os_name,"gpu" if gpu else "cpu")
        assert c_read("Cargo.lock")==lock and c_read("deny.toml")==original_policy
    # Real private Wayland CPU app smoke on Linux, not hardware GPU UAT.
    if not win:
        c_run(["cargo","build","-p","translator-desktop","--locked"])
        smoke=c_read("scripts/native-wayland-smoke.py")
        assert smoke.count(base_lock.encode())==2
        c_write("scripts/native-wayland-icon-candidate.py",smoke.replace(base_lock.encode(),lock_sha.encode()))
        c_run(["dbus-run-session","--",sys.executable,"scripts/native-wayland-icon-candidate.py"],timeout=180)
    assert c_read("Cargo.lock")==lock and c_read("deny.toml")==original_policy
    assert all(c_read(p)==read(root/p) for p in ("desktop/Cargo.toml","crates/iced-design-framework/Cargo.toml",
                                                "crates/security-core/Cargo.toml","crates/task-scheduler/Cargo.toml"))
    print("ABT-ICON-CANDIDATE-TECHNICAL-CHECKS-PASS",os_name,sha(font),lock_sha)
    print("ABT-ICON-PROMOTION-BLOCKED-PENDING-ARCHIVE-REVISION-AND-HUMAN-REVIEW")
finally:
    # Only the disposable candidate worktree is discarded. No user workspace
    # deletion, branch update, release or persisted candidate lock.
    run(["git","worktree","remove","--force",candidate],timeout=180)
    run(["git","diff","--exit-code"])
    assert sha(read(root/"Cargo.lock"))==base_lock and read(root/"deny.toml")==original_policy
