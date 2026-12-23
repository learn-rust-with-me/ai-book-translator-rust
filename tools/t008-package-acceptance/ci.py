"""T008A.2b CI-only orchestration of real frozen development packages.

No application Python runtime, no release/upload, no arbitrary input archives.
The separately pinned Rust verifier remains read-only; only a locally built,
hash-checked candidate installer is executed on a disposable hosted VM.
"""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import time

REPO = "learn-rust-with-me/ai-book-translator-rust"
BRANCH = "refs/heads/integration/t007-permanent-icon-vendor"
CANDIDATE = "904fe94cbcd6cdc07852601a943e3ad8c55b496e"
TREE = "b2157293aae2eee023c58316d17a7e4082747bd6"
LOCK = "982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3"
VERIFIER = "8ed787260774975d0de6f1e261f852d63546778f"
VERIFIER_TREE = "f2b3094cf17a8a293f9a25b2e7406169fc504c43"
VERIFIER_LOCK = "e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858"
MAX_FILE = 512 * 1024 * 1024
COUNTS = {"windows-portable": 30, "linux-headless": 30, "linux-desktop": 31,
          "installer-hash": 0, "installed-payload": 32}
STATUSES = {"installer-hash": "INSTALLER_HASH_ONLY",
            "installed-payload": "STATIC_INSTALLED_PAYLOAD_ONLY"}
CONTROL_NOTICE = "third-party-notices/abt-ui-icons/LUCIDE-ISC.txt"


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def command(args, cwd=None, env=None, timeout=60, capture=False):
    # All commands are fixed repository/runner tools and explicit argv.
    return subprocess.run([str(a) for a in args], cwd=cwd, env=env, timeout=timeout,
                          capture_output=capture, check=True)


def git(root, *args):
    return command(["git", "-C", root, *args], capture=True).stdout.decode().strip()


def regular_metadata(path, limit=MAX_FILE):
    s = path.lstat()
    require(stat.S_ISREG(s.st_mode) and not path.is_symlink()
            and not (getattr(s, "st_file_attributes", 0) & 0x400),
            "unsafe file type")
    require(0 < s.st_size <= limit, "unsafe file size")
    return s


def safe_file(path, limit=MAX_FILE):
    s = regular_metadata(path, limit)
    require(s.st_nlink == 1, "unsafe file link count")
    return s.st_size


def file_sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def digest(path):
    safe_file(path)
    return file_sha(path)


def native_hash(path):
    if os.name == "nt":
        env = os.environ.copy()
        env["ABT_HASH_INPUT"] = str(path)
        output = command(
            ["pwsh", "-NoProfile", "-NonInteractive", "-Command",
             "$ErrorActionPreference='Stop'; (Get-FileHash -LiteralPath $env:ABT_HASH_INPUT -Algorithm SHA256).Hash"],
            env=env, capture=True).stdout.decode().strip().lower()
    else:
        output = command(["sha256sum", "--", path], capture=True).stdout.decode().split()[0]
    require(re.fullmatch(r"[0-9a-f]{64}", output), "invalid native hash")
    return output


def cross_hash(path):
    expected = digest(path)
    require(native_hash(path) == expected, "independent platform hash disagreement")
    return expected


# Cargo may hardlink a final executable to its internal deps output.
# This is not permission to accept a hardlinked archive, notice or installed file.
CARGO_OUTPUTS = frozenset({
    "tools/t008-package-verifier/target/debug/abt-package-verifier",
    "tools/t008-package-verifier/target/debug/abt-package-verifier.exe",
    "target/release/ai-book-translator",
    "target/release/translator-desktop",
    "target/x86_64-pc-windows-msvc/release/ai-book-translator.exe",
    "target/x86_64-pc-windows-msvc/release/translator-desktop.exe",
})


def directory_metadata(path):
    s = path.lstat()
    require(stat.S_ISDIR(s.st_mode) and not path.is_symlink()
            and not (getattr(s, "st_file_attributes", 0) & 0x400),
            "unsafe build directory")


def identity(s):
    return (s.st_dev, s.st_ino, s.st_size, s.st_mtime_ns, s.st_ctime_ns, s.st_nlink)


def handle_identity(file):
    # Windows CRT fstat and path lstat need not expose the same identifiers.
    # Do not discard identity fields: query the native open handle instead.
    s = os.fstat(file.fileno())
    require(stat.S_ISREG(s.st_mode), "unsafe open file type")
    if os.name != "nt":
        return identity(s), s.st_size, s.st_nlink
    import ctypes
    from ctypes import wintypes
    import msvcrt

    class FileInformation(ctypes.Structure):
        _fields_ = [
            ("attributes", wintypes.DWORD),
            ("creation", wintypes.FILETIME),
            ("access", wintypes.FILETIME),
            ("write", wintypes.FILETIME),
            ("volume", wintypes.DWORD),
            ("size_high", wintypes.DWORD),
            ("size_low", wintypes.DWORD),
            ("links", wintypes.DWORD),
            ("index_high", wintypes.DWORD),
            ("index_low", wintypes.DWORD),
        ]

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    query = kernel.GetFileInformationByHandle
    query.argtypes = [wintypes.HANDLE, ctypes.POINTER(FileInformation)]
    query.restype = wintypes.BOOL
    info = FileInformation()
    require(bool(query(msvcrt.get_osfhandle(file.fileno()), ctypes.byref(info))),
            "Windows handle identity unavailable")
    require(not (info.attributes & (0x10 | 0x400)), "unsafe open file type")
    index = (info.index_high << 32) | info.index_low
    size = (info.size_high << 32) | info.size_low
    require(index != 0 and info.links >= 1 and 0 < size <= MAX_FILE,
            "invalid Windows handle metadata")
    stamp = (info.volume, index, size, info.links,
             info.write.dwHighDateTime, info.write.dwLowDateTime,
             info.creation.dwHighDateTime, info.creation.dwLowDateTime,
             info.attributes)
    return stamp, size, info.links


def checked_open_identity(path, file, before):
    opened = handle_identity(file)
    require(opened[1:] == (before.st_size, before.st_nlink),
            "Cargo output handle size or link count mismatch")
    require(identity(regular_metadata(path)) == identity(before),
            "Cargo output path metadata changed")
    if os.name != "nt":
        require(opened[0] == identity(before), "Cargo output path/handle mismatch")
    # Reopened path and held handle use the same native identity API.
    with path.open("rb") as check:
        require(handle_identity(check) == opened, "Cargo output handle identity mismatch")
    require(identity(regular_metadata(path)) == identity(before),
            "Cargo output path metadata changed")
    return opened


def snapshot_cargo_output(checkout, relative, folder, emit=True):
    # Only fixed output paths below a freshly verified, trusted checkout.
    # Do not use for archive members, installer compiler or operator input.
    require(relative in CARGO_OUTPUTS, "unapproved Cargo output path")
    source = checkout / relative
    directory_metadata(checkout)
    for parent in source.relative_to(checkout).parents:
        if parent != Path("."):
            directory_metadata(checkout / parent)
    before = regular_metadata(source)
    require(before.st_nlink >= 1, "invalid Cargo output link count")
    directory_metadata(folder)
    dest = folder / source.name
    # Exclusive creation and bounded copy; never link or execute the original.
    with source.open("rb") as src, dest.open("xb") as dst:
        opened = checked_open_identity(source, src, before)
        source_hash = hashlib.sha256()
        remaining = before.st_size
        while remaining:
            chunk = src.read(min(remaining, 1024 * 1024))
            require(bool(chunk), "truncated Cargo output")
            source_hash.update(chunk)
            dst.write(chunk)
            remaining -= len(chunk)
        require(src.read(1) == b"", "Cargo output grew")
        expected = source_hash.hexdigest()
        require(checked_open_identity(source, src, before) == opened,
                "Cargo output changed during copy")
        require(native_hash(source) == expected, "independent Cargo output hash disagreement")
        require(checked_open_identity(source, src, before) == opened,
                "Cargo output changed during hash")
    if os.name != "nt":
        dest.chmod(0o700)
    require(identity(regular_metadata(source)) == identity(before)
            and safe_file(dest) == before.st_size
            and cross_hash(dest) == expected, "Cargo snapshot integrity mismatch")
    with source.open("rb") as src, dest.open("rb") as copy:
        require(checked_open_identity(source, src, before) == opened
                and handle_identity(copy)[0][:2] != opened[0][:2],
                "Cargo snapshot final identity mismatch")
    if emit:
        print("ABT-T008-TRUSTED-CARGO-SNAPSHOT-PASS", source.name,
              before.st_nlink, before.st_size, expected, flush=True)
    return dest, expected


def snapshot_selftest():
    def rejects(action, reason):
        try:
            action()
        except SystemExit as e:
            require(str(e) == reason, "unexpected negative control result")
        else:
            raise SystemExit("unsafe file accepted")

    relative = ("tools/t008-package-verifier/target/debug/abt-package-verifier.exe"
                if os.name == "nt" else
                "tools/t008-package-verifier/target/debug/abt-package-verifier")
    with tempfile.TemporaryDirectory(prefix="abt-snapshot-test-", dir=os.environ["RUNNER_TEMP"]) as tmp:
        root = Path(tmp)
        source = root / relative
        source.parent.mkdir(parents=True)
        folder = root / "copy"
        folder.mkdir()
        source.write_bytes(b"synthetic non-executable Cargo output")
        alias = root / "linked-input.zip"
        os.link(source, alias)
        require(source.lstat().st_nlink >= 2, "hardlink fixture not created")
        before = regular_metadata(source)
        with source.open("rb") as original, alias.open("rb") as linked:
            original_id = checked_open_identity(source, original, before)
            require(handle_identity(linked) == original_id, "hardlink handle identity mismatch")
            require(original_id[2] >= 2, "native link count mismatch")
        rejects(lambda: safe_file(alias), "unsafe file link count")
        rejects(lambda: safe_file(source), "unsafe file link count")
        rejects(lambda: snapshot_cargo_output(root, "linked-input.zip", folder, False),
                "unapproved Cargo output path")
        dest, sha = snapshot_cargo_output(root, relative, folder, False)
        require(dest.lstat().st_nlink == 1 and digest(dest) == sha,
                "fixture copy is not independent")
        require(source.lstat().st_nlink >= 2 and digest(dest) == file_sha(source),
                "fixture bytes or original links changed")
        with source.open("rb") as original, dest.open("rb") as copied:
            require(handle_identity(original)[0][:2] != handle_identity(copied)[0][:2],
                    "distinct files have identical handle identity")
        alias.unlink()
        dest.unlink()
        before = regular_metadata(source)
        with source.open("rb") as original:
            initial = checked_open_identity(source, original, before)
        with source.open("ab") as changed:
            changed.write(b" changed")
        with source.open("rb") as changed:
            require(handle_identity(changed) != initial, "size mutation not detected")
            rejects(lambda: checked_open_identity(source, changed, before),
                    "Cargo output handle size or link count mismatch")
        dest, sha = snapshot_cargo_output(root, relative, folder, False)
        require(dest.lstat().st_nlink == 1 and digest(dest) == sha,
                "ordinary build snapshot rejected")
        if os.name != "nt":
            source.unlink()
            source.symlink_to(dest)
            rejects(lambda: snapshot_cargo_output(root, relative, folder, False),
                    "unsafe file type")
    print("ABT-T008-NATIVE-HANDLE-IDENTITY-REGRESSION-PASS",
          "windows-volume-file-index" if os.name == "nt" else "posix-device-inode",
          flush=True)
    print("ABT-T008-TRUSTED-CARGO-SNAPSHOT-REGRESSION-PASS", flush=True)


def clean(root, sha, tree, lock, lock_path):
    require(git(root, "rev-parse", "HEAD") == sha, "wrong checkout SHA")
    require(git(root, "rev-parse", "HEAD^{tree}") == tree, "wrong checkout tree")
    require(git(root, "status", "--porcelain", "--untracked-files=no") == "",
            "tracked files changed")
    require(digest(root / lock_path) == lock, "lockfile changed")


def validate_report(report, kind, archive_hash):
    expected = {
        "schema": 1,
        "status": STATUSES.get(kind, "STATIC_ARCHIVE_VERIFIED_ONLY"),
        "kind": kind, "candidate": CANDIDATE, "archive_sha256": archive_hash,
        "file_count": COUNTS[kind], "operator_uat_executed": 0,
        "merge_authorized": False, "release_authorized": False,
    }
    require(type(report) is dict and report.keys() == expected.keys()
            and all(type(report[k]) is type(v) and report[k] == v for k, v in expected.items()),
            "unexpected verifier evidence")


def report_selftest():
    valid = {"schema": 1, "status": "STATIC_ARCHIVE_VERIFIED_ONLY",
             "kind": "linux-headless", "candidate": CANDIDATE,
             "archive_sha256": "a" * 64, "file_count": 30,
             "operator_uat_executed": 0, "merge_authorized": False,
             "release_authorized": False}
    validate_report(valid, "linux-headless", "a" * 64)
    for patch in ({"candidate": "wrong"}, {"file_count": 31}, {"operator_uat_executed": 14},
                  {"release_authorized": True}, {"merge_authorized": True},
                  {"archive_sha256": "b" * 64}, {"schema": True}, {"extra": 0}):
        try:
            validate_report({**valid, **patch}, "linux-headless", "a" * 64)
        except SystemExit:
            continue
        raise SystemExit("invalid verifier evidence accepted")
    print("ABT-T008-REAL-REPORT-NEGATIVE-CONTROLS-PASS 8", flush=True)


def verify(verifier, kind, path, hashes, archive_hash=None, accept=True):
    args = [str(verifier), kind, str(path)]
    if kind != "installed-payload":
        require(archive_hash is not None, "missing archive hash")
        args.append(archive_hash)
    result = subprocess.run(args + hashes, capture_output=True, timeout=180, check=False)
    if not accept:
        require(result.returncode == 1 and result.stdout == b""
                and result.stderr.startswith(b"ABT package verification rejected: "),
                "negative control did not fail closed")
        return None
    if result.returncode != 0:
        # The accepted verifier emits fixed, non-payload rejection reasons.
        reason = result.stderr.decode(errors="replace").strip()
        if re.fullmatch(r"ABT package verification rejected: [A-Za-z0-9 /_-]{1,100}", reason):
            print(reason, flush=True)
        raise SystemExit("actual Rust verifier rejected package")
    require(len(result.stdout) <= 2048 and result.stderr == b"", "unexpected verifier output")
    report = json.loads(result.stdout)
    validate_report(report, kind, archive_hash)
    return report


def wrong_hash(value):
    return ("0" if value[0] != "0" else "1") + value[1:]


def copied_package(source, folder):
    sha = cross_hash(source)
    size = safe_file(source)
    dest = folder / source.name
    require(not dest.exists(), "verification copy already exists")
    shutil.copyfile(source, dest)
    require(safe_file(dest) == size and cross_hash(dest) == sha, "copy integrity mismatch")
    return dest, sha, size


def runtime_env(private):
    # No inherited tokens, provider keys, proxy credentials, or GitHub context.
    allowed = {"PATH", "SYSTEMROOT", "WINDIR", "SYSTEMDRIVE", "USERPROFILE",
               "LOCALAPPDATA", "APPDATA", "PROGRAMFILES", "PROGRAMFILES(X86)",
               "PROGRAMW6432", "PROGRAMDATA", "COMMONPROGRAMFILES",
               "COMMONPROGRAMFILES(X86)", "COMMONPROGRAMW6432", "COMSPEC",
               "LANG", "LC_ALL", "HOME"}
    env = {k: v for k, v in os.environ.items() if k.upper() in allowed}
    tmp = private / "runtime-temp"
    tmp.mkdir(exist_ok=True)
    env.update({"TEMP": str(tmp), "TMP": str(tmp), "TMPDIR": str(tmp),
                "BOOK_TRANSLATOR_ROOT": str(private / "synthetic-library")})
    return env


def observe_install(verifier, setup, setup_hash, cli_hash, gui_hash, private):
    require(os.name == "nt" and cross_hash(setup) == setup_hash, "installer trust preflight failed")
    installed = private / "installed"
    library = private / "synthetic-library"
    library.mkdir()
    sentinel = library / "preserve.txt"
    sentinel.write_bytes(b"synthetic data outside install directory\n")
    before = digest(sentinel)
    env = runtime_env(private)
    common = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]
    require(not installed.exists(), "install destination exists")
    # Trusted local build, not an external or untrusted executable.
    command([setup, "/SP-", "/NOICONS", f"/DIR={installed}", *common],
            cwd=private, env=env, timeout=180)
    unins = installed / "unins000.exe"
    unins_dat = installed / "unins000.dat"
    # Generated files have no pre-install source digest: these are post-install
    # independent observations, NOT proof of uninstaller provenance.
    unins_hash, dat_hash = cross_hash(unins), cross_hash(unins_dat)
    hashes = [cli_hash, gui_hash, unins_hash, dat_hash]
    report = verify(verifier, "installed-payload", installed, hashes)
    try:
        verify(verifier, "installed-payload", installed,
               [wrong_hash(cli_hash), gui_hash, unins_hash, dat_hash], accept=False)
        notice = installed / CONTROL_NOTICE
        require(safe_file(notice) <= 65536, "notice fixture size")
        original = notice.read_bytes()
        try:
            notice.write_bytes(b"synthetic altered notice\n")
            verify(verifier, "installed-payload", installed, hashes, accept=False)
        finally:
            notice.write_bytes(original)
        verify(verifier, "installed-payload", installed, hashes)
        help_result = command([installed / "ai-book-translator.exe", "--help"],
                              cwd=private, env=env, capture=True, timeout=30)
        require(b"Usage:" in help_result.stdout, "installed CLI help mismatch")
    finally:
        # Only launch the exact already inspected uninstaller from this install.
        require(cross_hash(unins) == unins_hash, "uninstaller bytes changed")
        command([unins, *common], cwd=private, env=env, timeout=180)
    end = time.monotonic() + 30
    while installed.exists() and any(p.is_file() or p.is_symlink() for p in installed.rglob("*")):
        require(time.monotonic() < end, "installed files remain after uninstall")
        time.sleep(0.5)
    require(digest(sentinel) == before, "synthetic external data changed")
    print("ABT-T008-REAL-INSTALLER-NEGATIVE-CONTROLS-PASS 2", flush=True)
    return {"report": report, "generated_uninstaller_sha256": unins_hash,
            "generated_uninstaller_dat_sha256": dat_hash,
            "generated_hash_origin": "post-install observation, not pre-install provenance",
            "cli_help": "PASS", "uninstall": "PASS", "synthetic_external_data_preserved": True}


def legacy(root, kind):
    # The frozen check requires its checkout to be GITHUB_WORKSPACE. Adapt only
    # the subprocess's workspace location; do not modify the frozen scripts.
    env = os.environ.copy()
    env["GITHUB_WORKSPACE"] = str(root)
    command([sys.executable, "-I", "scripts/verify-development-packages.py", kind],
            cwd=root, env=env, timeout=300)
    if kind != "linux-headless":
        command([sys.executable, "-I", "scripts/verify-embedded-font-evidence.py"],
                cwd=root, env=env, timeout=180)


def build_environment():
    env = os.environ.copy()
    env.pop("CARGO_TARGET_DIR", None)
    return env


def evidence(kind, archive, size, digest_value, binaries, report, extra=None):
    data = {"schema": 1, "scope": "HOSTED_CI_REAL_PACKAGE_ONLY",
            "kind": kind, "candidate": CANDIDATE, "verifier_sha": VERIFIER,
            "harness_sha": os.environ["GITHUB_SHA"],
            "run_id": int(os.environ["GITHUB_RUN_ID"]),
            "run_attempt": int(os.environ["GITHUB_RUN_ATTEMPT"]),
            "runner_os": os.environ["RUNNER_OS"],
            "os_release": platform.release(), "os_version": platform.version(),
            "architecture": platform.machine(),
            "rustc": command(["rustc", "-V"], capture=True).stdout.decode().strip(),
            "cargo": command(["cargo", "-V"], capture=True).stdout.decode().strip(),
            "artifact_name": archive.name, "size": size, "sha256": digest_value,
            "binary_hashes_from_build_output": binaries, "rust_report": report,
            "hash_crosscheck": "hashlib and platform tool, copied package rechecked by Rust",
            "trusted_cargo_output_snapshot": "fixed build path, independent regular copy, source identity and hash checked",
            "operator_package_status": "NOT_RUN", "operator_uat_executed": 0,
            "merge_authorized": False, "release_authorized": False}
    if extra:
        data.update(extra)
    print("ABT-T008-REAL-PACKAGE-EVIDENCE", json.dumps(data, sort_keys=True), flush=True)


def preflight(root, accepted):
    require(os.environ.get("GITHUB_ACTIONS") == "true"
            and os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted"
            and os.environ.get("GITHUB_REPOSITORY") == REPO
            and os.environ.get("GITHUB_REF") == BRANCH
            and os.environ.get("RUNNER_OS") == ("Windows" if os.name == "nt" else "Linux"),
            "only approved disposable hosted CI")
    clean(root, CANDIDATE, TREE, LOCK, "Cargo.lock")
    clean(accepted, VERIFIER, VERIFIER_TREE, VERIFIER_LOCK,
          "tools/t008-package-verifier/Cargo.lock")
    require(git(Path(os.environ["GITHUB_WORKSPACE"]), "rev-parse", "HEAD")
            == os.environ["GITHUB_SHA"], "wrong harness checkout")
    report_selftest()
    print("ABT-T008-REAL-EXACT-REFS-PASS", CANDIDATE, VERIFIER, flush=True)


def linux(root, verifier, kind, private):
    require(os.name != "nt" and platform.machine() == "x86_64", "unexpected Linux build target")
    args = ["bash", "scripts/build-linux.sh"]
    if kind == "linux-headless":
        args.append("--headless")
    command(args, cwd=root, env=build_environment(), timeout=2700)
    names = ["ai-book-translator"] + ([] if kind == "linux-headless" else ["translator-desktop"])
    build_copy = private / "build-output"
    build_copy.mkdir()
    binary_hashes = {n: snapshot_cargo_output(root, f"target/release/{n}", build_copy)[1]
                     for n in names}
    source = root / "dist" / f"AI-Book-Translator-0.9.5-{kind}-x86_64.tar.gz"
    archive, sha, size = copied_package(source, private)
    require(Path(str(source) + ".sha256").read_text(encoding="utf-8").split()[0] == sha,
            "trusted packager digest mismatch")
    hashes = list(binary_hashes.values())
    report = verify(verifier, kind, archive, hashes, sha)
    verify(verifier, kind, archive, hashes, wrong_hash(sha), accept=False)
    verify(verifier, kind, archive, [wrong_hash(hashes[0]), *hashes[1:]], sha, accept=False)
    legacy(root, kind)
    require(cross_hash(source) == sha and cross_hash(archive) == sha, "package changed after checks")
    clean(root, CANDIDATE, TREE, LOCK, "Cargo.lock")
    print("ABT-T008-REAL-PACKAGE-NEGATIVE-CONTROLS-PASS", kind, 2, flush=True)
    evidence(kind, archive, size, sha, binary_hashes, report,
             {"legacy_package_and_cli_checks": "PASS",
              "embedded_fonts": "PASS" if kind == "linux-desktop" else "NOT_APPLICABLE"})


def windows(root, verifier, private):
    require(os.name == "nt", "wrong Windows runner")
    compiler = Path(os.environ["ProgramFiles(x86)"]) / "Inno Setup 6" / "ISCC.exe"
    safe_file(compiler)
    version_env = os.environ.copy()
    version_env["ABT_INNO_COMPILER"] = str(compiler)
    version = command(["pwsh", "-NoProfile", "-NonInteractive", "-Command",
                       "$ErrorActionPreference='Stop'; (Get-Item -LiteralPath $env:ABT_INNO_COMPILER).VersionInfo.FileVersion"],
                      env=version_env, capture=True).stdout.decode().strip()
    require(bool(version) and len(version) <= 128, "Inno version unavailable")
    command(["pwsh", "-NoProfile", "-NonInteractive", "-File", root / "scripts/build-windows.ps1",
             "-Installer", "-InnoCompiler", compiler], cwd=root, env=build_environment(), timeout=2700)
    names = ["ai-book-translator.exe", "translator-desktop.exe"]
    build_copy = private / "build-output"
    build_copy.mkdir()
    binary_hashes = {
        n: snapshot_cargo_output(root, f"target/x86_64-pc-windows-msvc/release/{n}", build_copy)[1]
        for n in names
    }
    cli, gui = binary_hashes.values()
    zip_source = root / "dist/AI-Book-Translator-0.9.5-win-x64-portable.zip"
    setup_source = root / "dist/AI-Book-Translator-0.9.5-win-x64-setup.exe"
    archive, sha, size = copied_package(zip_source, private)
    setup, setup_sha, setup_size = copied_package(setup_source, private)
    portable = verify(verifier, "windows-portable", archive, [cli, gui], sha)
    verify(verifier, "windows-portable", archive, [cli, gui], wrong_hash(sha), accept=False)
    verify(verifier, "windows-portable", archive, [wrong_hash(cli), gui], sha, accept=False)
    setup_report = verify(verifier, "installer-hash", setup, [], setup_sha)
    verify(verifier, "installer-hash", setup, [], wrong_hash(setup_sha), accept=False)
    installed = observe_install(verifier, setup, setup_sha, cli, gui, private)
    legacy(root, "windows")
    require(cross_hash(zip_source) == sha and cross_hash(archive) == sha
            and cross_hash(setup_source) == setup_sha and cross_hash(setup) == setup_sha,
            "Windows package changed after checks")
    clean(root, CANDIDATE, TREE, LOCK, "Cargo.lock")
    print("ABT-T008-REAL-PACKAGE-NEGATIVE-CONTROLS-PASS windows-portable 2", flush=True)
    print("ABT-T008-REAL-PACKAGE-NEGATIVE-CONTROLS-PASS windows-installer 1", flush=True)
    evidence("windows-portable", archive, size, sha, binary_hashes, portable,
             {"legacy_package_and_cli_checks": "PASS", "embedded_fonts": "PASS"})
    evidence("windows-installer", setup, setup_size, setup_sha, binary_hashes, setup_report,
             {"installer_compiler_version": version, "installed_payload": installed,
              "legacy_package_and_cli_checks": "PASS", "embedded_fonts": "PASS",
              "installer_signature_verified": False, "installer_container_parsed": False})


def main():
    require(len(sys.argv) == 4 and sys.argv[1] in
            ("preflight", "linux-headless", "linux-desktop", "windows"), "invalid CI mode")
    mode, root, accepted = sys.argv[1], Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve()
    workspace = Path(os.environ["GITHUB_WORKSPACE"]).resolve()
    require(root == workspace / "frozen-candidate" and accepted == workspace / "accepted-verifier",
            "unexpected checkout locations")
    preflight(root, accepted)
    if mode == "preflight":
        require(not (root / "dist").exists() and not (root / "target").exists(),
                "frozen checkout is not a fresh build")
        snapshot_selftest()
        return
    relative = ("tools/t008-package-verifier/target/debug/abt-package-verifier.exe"
                if os.name == "nt" else
                "tools/t008-package-verifier/target/debug/abt-package-verifier")
    with tempfile.TemporaryDirectory(prefix="abt-real-package-", dir=os.environ["RUNNER_TEMP"]) as tmp:
        private = Path(tmp)
        verifier_folder = private / "verifier"
        verifier_folder.mkdir()
        verifier, _ = snapshot_cargo_output(accepted, relative, verifier_folder)
        if mode == "windows":
            windows(root, verifier, private)
        else:
            linux(root, verifier, mode, private)
    clean(accepted, VERIFIER, VERIFIER_TREE, VERIFIER_LOCK,
          "tools/t008-package-verifier/Cargo.lock")
    print("ABT-T008-REAL-PACKAGE-MODE-PASS", mode, flush=True)


if __name__ == "__main__":
    main()
