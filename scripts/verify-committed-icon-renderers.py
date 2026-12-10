"""Exercise actual committed T007 CPU/GPU renderer builds (CI, no release)."""
import json
import os
import pathlib
import runpy
import subprocess
import sys
import tempfile

assert __debug__ and os.environ.get("GITHUB_ACTIONS") == "true"
root = pathlib.Path.cwd().resolve()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
tmp = pathlib.Path(os.environ["RUNNER_TEMP"]).resolve()
os_name = os.environ["RUNNER_OS"]
assert os_name in ("Windows","Linux")
win = os_name=="Windows"
exe = ".exe" if win else ""
env = {**os.environ,"ABT_GUI_FONT_MODE":"combined"}
env.pop("CARGO_TARGET_DIR",None)
def run(args,cwd=root,capture=False,timeout=2400):
    try:
        return subprocess.run([str(a) for a in args],cwd=cwd,env=env,check=True,capture_output=capture,timeout=timeout)
    except subprocess.CalledProcessError as e:
        if capture and e.stderr:
            print(e.stderr.decode("utf-8",errors="replace")[-24000:],file=sys.stderr,flush=True)
        raise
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

icon = runpy.run_path(str(root/"scripts/verify-committed-icon-vendor.py"))
icon["verify"](root)
test_renderer_link_layout()
run(["cargo","fetch","--locked"])
for label in icon["METADATA_PINS"]:
    args=["cargo","metadata","--locked","--offline","--all-features","--format-version","1"]
    if label!="all-targets":
        args.extend(["--filter-platform",label])
    icon["verify_metadata"](root,json.loads(run(args,capture=True).stdout),label)
font_path=root/"vendor/iced_graphics-icon-probe/fonts/ABT-UI-Icons.ttf"
target_args=["--target","x86_64-pc-windows-msvc"] if win else []
for gpu in (False,True):
    args=["cargo","build","-p","translator-desktop","--release","--locked",*target_args,
          *(["--features","gpu-native"] if gpu else []),"--message-format=json"]
    result=run(args,capture=True)
    if result.stderr:
        print(result.stderr.decode("utf-8",errors="replace"),flush=True)
    records=[]
    for line in result.stdout.splitlines():
        try: records.append(json.loads(line))
        except ValueError: continue
    artifacts,dirs=renderer_link_inputs(records,root/"target")
    native=[p for r in records if r.get("reason")=="build-script-executed" for p in r.get("linked_paths",[])]
    assert {"iced_core","iced_graphics","iced_tiny_skia"}<=set(artifacts)
    assert ("iced_wgpu" in artifacts)==gpu and ("wgpu" in artifacts)==gpu
    if win and gpu:
        assert "gpu_allocator" in artifacts
    assert not ({"ttf_parser","owned_ttf_parser","ab_glyph","paste","ravif","rav1e","metal"}&set(artifacts))
    target=root/"target"/("x86_64-pc-windows-msvc/release" if win else "release")
    icon["verify_binary"](root,target/("translator-desktop"+exe))
    probe=tmp/("abt-t007-render-"+("gpu" if gpu else "cpu")+exe)
    names=["iced_core","iced_graphics","iced_tiny_skia"]+(["iced_wgpu"] if gpu else [])
    response=renderer_link_response(tmp/("abt-t007-link-"+("gpu" if gpu else "cpu")+".args"),dirs,native)
    compiler=["rustc","--edition=2021",*target_args,response,
              *(["--cfg","abt_gpu"] if gpu else []),root/"experiments/t094c6-icons/renderer-probe.rs","-o",probe]
    for name in names: compiler.extend(["--extern",f"{name}={renderer_rlib(artifacts,name)}"])
    run(compiler)
    run([probe,font_path],timeout=120)
    print("ABT-T007-COMMITTED-RENDERER-PASS",os_name,"gpu" if gpu else "cpu",flush=True)
    icon["verify"](root)
run(["git","diff","--exit-code"])
