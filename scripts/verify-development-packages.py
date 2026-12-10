"""CI-only checks of actual development packagers and their archive contents."""
import argparse
import hashlib
import os
import pathlib
import platform
import stat
import subprocess
import tarfile
import tempfile
import zipfile

assert __debug__
assert os.environ.get("GITHUB_ACTIONS") == "true"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
parser = argparse.ArgumentParser()
parser.add_argument("kind", choices=["linux-desktop", "linux-headless", "windows"])
args = parser.parse_args()
dist = root / "dist"
notice = "third-party-notices/webpki-roots-1.0.12/CDLA-Permissive-2.0.txt"
notice_hash = "e271993808fec50ab29350b39539cdec611a9103f827e0aa26d61da70e2d33f8"
lock_hash = "982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3"
vendor_notices = [
    "cosmic-text-font-probe/LICENSE-APACHE",
    "cosmic-text-font-probe/LICENSE-MIT",
    "cryoglyph/LICENSE-APACHE",
    "cryoglyph/LICENSE-MIT",
    "cryoglyph/LICENSE-ZLIB",
    "fontdb-ttc-probe/LICENSE",
    "fontdb-ttc-probe/TTF-PARSER-LICENSE-MIT",
    "fontdb-ttc-probe/TTF-PARSER-LICENSE-APACHE",
    "gpu-allocator/LICENSE-APACHE",
    "gpu-allocator/LICENSE-MIT",
    "iced_winit-font-probe/LICENSE",
    "mundy/license.txt",
]
def filehash(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()
def streamhash(stream):
    with stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()
assert filehash(root / "Cargo.lock") == lock_hash
assert filehash(root / notice) == notice_hash
fira = "third-party-notices/fira-sans-4.203/"
ofl = (root / (fira + "OFL-1.1.txt")).read_bytes()
assert hashlib.sha1(f"blob {len(ofl)}\0".encode("ascii") + ofl).hexdigest() == "b82722716de236b6d2c771e89a1c907006a677d5"
assert "Digitized data copyright 2012-2016, The Mozilla Foundation and Telefonica S.A." in (root / (fira + "README.md")).read_text(encoding="utf-8")
docs = ["README.md", "DEPLOYMENT.md", "SECURITY.md", "third-party-notices/README.md", notice,
        fira + "README.md", fira + "OFL-1.1.txt"]
docs += ['third-party-notices/abt-ui-icons/README.md', 'third-party-notices/abt-ui-icons/provenance.json', 'third-party-notices/abt-ui-icons/LUCIDE-ISC.txt', 'third-party-notices/abt-ui-icons/FEATHER-MIT.txt', 'third-party-notices/abt-ui-icons/ICED-MIT.txt', 'third-party-notices/abt-ui-icons/FEATHER-FORK-MIT-2017.txt', 'third-party-notices/abt-ui-icons/FEATHERITY-ISC-2020.txt', 'third-party-notices/abt-ui-icons/LUCIDE-ISC-2020.txt']
expected = {p: filehash(root / p) for p in docs}
expected.update({"third-party-notices/vendor/" + p: filehash(root / "vendor" / p) for p in vendor_notices})
windows = args.kind == "windows"
assert os.environ["RUNNER_OS"] == ("Windows" if windows else "Linux")
kind = args.kind.removeprefix("linux-")
stage = dist / ("windows-staging" if windows else f"linux-{kind}-staging")
binaries = ["ai-book-translator"] + ([] if kind == "headless" else ["translator-desktop"])
if windows:
    binaries = [p + ".exe" for p in binaries]
    target = root / "target/x86_64-pc-windows-msvc/release"
else:
    target = root / "target/release"
    expected["ai-book-translator.service"] = filehash(root / "deploy/linux/ai-book-translator.service")
for p in binaries:
    source = target / p
    assert 0 < source.stat().st_size <= 256 * 1024 * 1024
    expected[p] = filehash(source)
# The exact file allowlist excludes user data, native binaries, credentials
# and arbitrary unexpected files. No archive extraction is needed.
def check_entries(entries, marker):
    assert len(entries) <= 128
    observed = {}
    for name, size, open_stream in entries:
        if name.startswith("./"):
            name = name[2:]
        p = pathlib.PurePosixPath(name)
        assert name and p.as_posix() == name and not p.is_absolute()
        assert "\\" not in name and ":" not in name and ".." not in p.parts
        assert name not in observed and 0 < size <= 256 * 1024 * 1024
        if name == marker:
            with open_stream() as f:
                assert f.read(32).strip() == marker.removesuffix(".marker").encode("ascii")
            observed[name] = None
        else:
            assert name in expected, f"unexpected package entry: {name}"
            observed[name] = streamhash(open_stream())
    assert observed == {**expected, marker: None}, "package inventory or bytes mismatch"
    print("ABT-PACKAGE-INVENTORY-PASS", args.kind, marker, len(observed))

def directory_entries(directory):
    assert directory.is_dir() and not directory.is_symlink()
    result = []
    for p in directory.rglob("*"):
        assert not p.is_symlink()
        if p.is_dir():
            continue
        assert p.is_file()
        result.append((p.relative_to(directory).as_posix(), p.stat().st_size, lambda p=p: p.open("rb")))
    return result

if windows:
    archive = dist / "AI-Book-Translator-0.9.5-win-x64-portable.zip"
    assert 0 < archive.stat().st_size <= 512 * 1024 * 1024
    with zipfile.ZipFile(archive) as z:
        entries = []
        for p in z.infolist():
            assert not stat.S_ISLNK(p.external_attr >> 16)
            if p.is_dir():
                continue
            entries.append((p.filename, p.file_size, lambda p=p: z.open(p)))
        check_entries(entries, "portable.marker")
    check_entries(directory_entries(stage), "installed.marker")
else:
    archive = dist / f"AI-Book-Translator-0.9.5-linux-{kind}-{platform.machine()}.tar.gz"
    assert 0 < archive.stat().st_size <= 512 * 1024 * 1024
    with tarfile.open(archive, "r:gz") as t:
        entries = []
        for p in t.getmembers():
            if p.isdir():
                continue
            assert p.isfile(), p.name
            if pathlib.PurePosixPath(p.name).name in binaries:
                assert p.mode & 0o111
            entries.append((p.name, p.size, lambda p=p: t.extractfile(p)))
        check_entries(entries, "portable.marker")
    check_entries(directory_entries(stage), "portable.marker")
    assert pathlib.Path(str(archive) + ".sha256").read_text().split()[0] == filehash(archive)
print("ABT-PACKAGE-SHA256", archive.name, filehash(archive))
# Negative controls exercise the same inventory verifier, not only a
# separate hash comparison. Do not read any real book or user settings.
bad = directory_entries(stage)
for changed in (bad + [bad[0]], [entry for entry in bad if entry[0] != notice]):
    try:
        check_entries(changed, "installed.marker" if windows else "portable.marker")
    except AssertionError:
        pass
    else:
        raise AssertionError("invalid inventory accepted")
print("ABT-PACKAGE-NEGATIVE-CONTROLS-PASS")

# Execute the built CLI help in an empty private directory. No provider or
# service is started. The installer is compiled by the actual packager.
with tempfile.TemporaryDirectory(prefix="abt-package-") as tmp:
    private = pathlib.Path(tmp)
    env = {k: os.environ[k] for k in ("PATH", "SystemRoot", "WINDIR", "SYSTEMDRIVE",
           "TEMP", "TMP", "TMPDIR", "LANG", "LC_ALL") if k in os.environ}
    env["BOOK_TRANSLATOR_ROOT"] = str(private)
    def help_check(binary):
        result = subprocess.run([str(binary), "--help"], cwd=private, env=env,
                                check=True, capture_output=True, timeout=30)
        assert b"Usage:" in result.stdout
    help_check(stage / binaries[0])
    if windows:
        setup = dist / "AI-Book-Translator-0.9.5-win-x64-setup.exe"
        assert 0 < setup.stat().st_size <= 512 * 1024 * 1024
        installed = private / "installed"
        # Inno per-user setup, disposable runner, private destination and
        # silent mode prevent postinstall GUI launch; no native bundle.
        common = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]
        try:
            subprocess.run([str(setup), "/SP-", "/NOICONS",
                            f"/DIR={installed}", *common],
                           cwd=private, check=True, timeout=180)
            entries = directory_entries(installed)
            extras = {p for p, _, _ in entries if p not in expected and p != "installed.marker"}
            assert extras == {"unins000.exe", "unins000.dat"}, extras
            check_entries([e for e in entries if e[0] not in extras], "installed.marker")
            help_check(installed / binaries[0])
            print("ABT-INSTALLER-PAYLOAD-PASS", filehash(setup))
        finally:
            uninstaller = installed / "unins000.exe"
            if uninstaller.is_file():
                subprocess.run([str(uninstaller), *common], cwd=private, check=True, timeout=180)
    print("ABT-PACKAGE-CLI-HELP-PASS")
assert filehash(root / "Cargo.lock") == lock_hash
print("ABT-PACKAGE-LOCK-UNCHANGED-PASS")
