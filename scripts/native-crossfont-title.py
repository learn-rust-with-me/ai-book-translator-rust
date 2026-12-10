"""CI-only native title rasterization with exact sctk-adwaita source bytes."""
import copy
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

assert os.environ.get("GITHUB_ACTIONS") == "true"
assert os.environ.get("RUNNER_OS") == "Linux"
assert os.environ.get("ABT_GUI_FONT_MODE") == "combined"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
lock = root / "Cargo.lock"
manifest = root / "desktop/Cargo.toml"
old_lock, old_manifest = lock.read_bytes(), manifest.read_bytes()
expected = tomllib.loads(old_lock.decode("utf-8"))
packages = expected["package"]
assert len(packages) == 579
assert not any(p["name"] in {"ttf-parser", "ab_glyph", "owned_ttf_parser"} for p in packages)
pins = {
    "sctk-adwaita": ("0.10.1", "b6277f0217056f77f1d8f49f2950ac6c278c0d607c45f5ee99328d792ede24ec"),
    "crossfont": ("0.8.1", "a650099c323679b4d6fb6858c2c512660ff5118f6b0ffb1bfc6cadcd54002b14"),
    "tiny-skia": ("0.11.4", "83d13394d44dae3207b52a326c0c85a8bf87f1541f23b0d143811088497b09ab"),
}
for name, (version, checksum) in pins.items():
    entries = [p for p in packages if p["name"] == name]
    assert len(entries) == 1
    assert entries[0]["version"] == version and entries[0]["checksum"] == checksum

# Use the exact renderer/configuration/font-preference files from the locked
# registry archive, verified against independently reviewed upstream Git blobs.
meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"], timeout=180))
sctk = next(p for p in meta["packages"] if p["name"] == "sctk-adwaita")
sctk_root = pathlib.Path(sctk["manifest_path"]).parent
cargo_home = pathlib.Path(os.environ.get("CARGO_HOME", pathlib.Path.home() / ".cargo"))
archives = list((cargo_home / "registry/cache").glob("*/sctk-adwaita-0.10.1.crate"))
assert len(archives) == 1
archive = archives[0]
assert archive.stat().st_size <= 16 * 1024 * 1024
assert hashlib.sha256(archive.read_bytes()).hexdigest() == pins["sctk-adwaita"][1]
source_blobs = {
    "crossfont_renderer.rs": "18ce6b5f73ab489508a6a2539a52d187456108c5",
    "config.rs": "70541d33d82d096a355e7da30f4ccd1e3ea0556c",
    "font_preference.rs": "beb6df72ed33979d4ae70ce5065bf08513fbd972",
}
sources = {}
with tarfile.open(archive, "r:gz") as tar:
    for name, blob in source_blobs.items():
        member = tar.getmember("sctk-adwaita-0.10.1/src/title/" + name)
        assert member.isfile() and 0 < member.size <= 65536
        with tar.extractfile(member) as f:
            data = f.read(member.size + 1)
        assert len(data) == member.size
        assert hashlib.sha1(f"blob {len(data)}\0".encode("ascii") + data).hexdigest() == blob
        assert (sctk_root / "src/title" / name).read_bytes() == data
        sources[name] = data
        print("ABT-CSD-SOURCE", name, blob, hashlib.sha256(data).hexdigest())

example = root / "desktop/examples/abt_csd_title_probe.rs"
support = root / "desktop/examples/abt_csd_title_probe_support"
assert not example.exists() and not support.exists()
assert "dev-dependencies" not in tomllib.loads(old_manifest.decode("utf-8"))
try:
    example.parent.mkdir(exist_ok=True)
    support.mkdir()
    for name, data in sources.items():
        (support / name).write_bytes(data)
    (support / "mod.rs").write_text("pub mod crossfont_renderer;\nmod config;\nmod font_preference;\n", encoding="utf-8")
    example.write_bytes((root / "scripts/fixtures/crossfont_title_probe.rs").read_bytes())
    # These are already-active Linux dependencies. Add only temporary direct
    # fixture edges and require the actual lock delta to be exactly those edges.
    manifest.write_bytes(old_manifest + b'\n[dev-dependencies]\ncrossfont = "=0.8.1"\ntiny-skia = { version = "=0.11.4", default-features = false, features = ["std", "simd"] }\n')
    subprocess.run(["cargo", "metadata", "--offline", "--format-version", "1"],
                   check=True, stdout=subprocess.DEVNULL, timeout=180)
    expected = copy.deepcopy(expected)
    desktop = next(p for p in expected["package"] if p["name"] == "translator-desktop")
    assert not {"crossfont", "tiny-skia"} & set(desktop["dependencies"])
    desktop["dependencies"] = sorted(desktop["dependencies"] + ["crossfont", "tiny-skia"])
    assert tomllib.loads(lock.read_text(encoding="utf-8")) == expected
    fixture_lock = lock.read_bytes()

    subprocess.run(["cargo", "build", "-p", "translator-desktop", "--example", "abt_csd_title_probe", "--locked"], check=True, timeout=1800)
    assert lock.read_bytes() == fixture_lock
    binary = pathlib.Path(meta["target_directory"]) / "debug/examples/abt_csd_title_probe"
    assert binary.is_file()
    # ldd is used only on the executable built above from verified inputs.
    links = subprocess.check_output(["ldd", str(binary)], text=True, timeout=20)
    assert "not found" not in links
    for soname in ("libfreetype.so.6", "libfontconfig.so.1"):
        match = re.search(r"^\s*" + re.escape(soname) + r"\s+=>\s+(/\S+)\s+\(", links, re.M)
        assert match, f"native shared library not linked: {soname}"
        path = pathlib.Path(match.group(1)).resolve(strict=True)
        assert path.is_relative_to("/usr/lib") or path.is_relative_to("/lib")
        assert path.stat().st_size <= 32 * 1024 * 1024
        print("ABT-NATIVE-FONT-LINK", soname, path, hashlib.sha256(path.read_bytes()).hexdigest())
    subprocess.run(["dpkg-query", "-W", "libfreetype6", "libfontconfig1"], check=True, timeout=20)

    # A private deterministic font configuration: no real user settings,
    # font directories or provider credentials.
    with tempfile.TemporaryDirectory(prefix="abt-csd-title-") as tmp:
        sandbox = pathlib.Path(tmp)
        for name in ("home", "cache", "config", "runtime"):
            (sandbox / name).mkdir(mode=0o700)
        font_config = sandbox / "fonts.conf"
        font_config.write_text(
            '<?xml version="1.0"?>\n<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">\n'
            '<fontconfig><dir>/usr/share/fonts/truetype/dejavu</dir>'
            f'<cachedir>{sandbox / "cache"}</cachedir>'
            '<alias><family>sans-serif</family><prefer><family>DejaVu Sans</family></prefer></alias>'
            '</fontconfig>\n', encoding="utf-8",
        )
        env = {k: os.environ[k] for k in ("PATH", "LANG", "LC_ALL", "LD_LIBRARY_PATH") if k in os.environ}
        env.update(GITHUB_ACTIONS="true", HOME=str(sandbox / "home"),
                   XDG_CACHE_HOME=str(sandbox / "cache"), XDG_CONFIG_HOME=str(sandbox / "config"),
                   XDG_RUNTIME_DIR=str(sandbox / "runtime"), FONTCONFIG_FILE=str(font_config),
                   GSETTINGS_BACKEND="memory")
        selected = subprocess.check_output(["fc-match", "-f", "%{file}", "DejaVu Sans"], env=env, text=True, timeout=20)
        assert pathlib.Path(selected).resolve().is_relative_to("/usr/share/fonts/truetype/dejavu")
        print("ABT-CSD-FONT-MATCH", selected)
        result = subprocess.run([str(binary)], env=env, check=True, capture_output=True, text=True, timeout=60)
        print(result.stdout, end="")
        assert "ABT-CROSSFONT-VIETNAMESE-GLYPHS-PASS 208" in result.stdout
        assert "ABT-CROSSFONT-CSD-PIXMAP-PASS" in result.stdout
    assert lock.read_bytes() == fixture_lock
finally:
    manifest.write_bytes(old_manifest)
    lock.write_bytes(old_lock)
    example.unlink(missing_ok=True)
    if support.exists():
        shutil.rmtree(support)
assert manifest.read_bytes() == old_manifest and lock.read_bytes() == old_lock
print("ABT-CSD-FIXTURE-RESTORED")
