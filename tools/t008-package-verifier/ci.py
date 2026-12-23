"""CI-only frozen-pin verification, real Cargo resolution and synthetic archive fixtures."""
import base64
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile

TOOL = Path(__file__).resolve().parent
CANDIDATE = "904fe94cbcd6cdc07852601a943e3ad8c55b496e"
TREE = "b2157293aae2eee023c58316d17a7e4082747bd6"
LOCK = "982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args])


def checked_candidate(root):
    if git(root, "rev-parse", "HEAD").strip().decode() != CANDIDATE:
        raise SystemExit("wrong frozen head")
    if git(root, "rev-parse", "HEAD^{tree}").strip().decode() != TREE:
        raise SystemExit("wrong frozen tree")
    if sha((root / "Cargo.lock").read_bytes()) != LOCK:
        raise SystemExit("wrong frozen lock")


def pinned(root):
    result = {}
    for line in (TOOL / "pins.tsv").read_text(encoding="utf-8").splitlines():
        path, digest, windows, blob = line.split("\t")
        source = path
        if path.startswith("third-party-notices/vendor/"):
            source = path.removeprefix("third-party-notices/")
        elif path == "ai-book-translator.service":
            source = "deploy/linux/" + path
        raw = git(root, "cat-file", "blob", "HEAD:" + source)
        if git(root, "rev-parse", "HEAD:" + source).strip().decode() != blob:
            raise SystemExit("source blob mismatch")
        if sha(raw) != digest or path in result:
            raise SystemExit("source SHA-256 mismatch")
        if windows != "-" and sha(raw.replace(b"\r\n", b"\n").replace(b"\n", b"\r\n")) != windows:
            raise SystemExit("Windows checkout digest mismatch")
        result[path] = raw
    if len(result) != 28:
        raise SystemExit("wrong pinned inventory")
    print("ABT-T008-PINNED-SOURCE-PASS 28", flush=True)
    return result


def resolve(root):
    lock = TOOL / "Cargo.lock"
    manifest = TOOL / "Cargo.toml"
    args = ["cargo", "metadata", "--manifest-path", str(manifest), "--format-version", "1"]
    if not lock.is_file() or sha(lock.read_bytes()) != "e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858":
        raise SystemExit("committed verifier lock missing or hash mismatch")
    args.append("--locked")
    subprocess.run(args, check=True, stdout=subprocess.DEVNULL)
    if sha(lock.read_bytes()) != "e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858":
        raise SystemExit("verifier lock changed during locked metadata")
    baseline = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))
    actual = tomllib.loads(lock.read_text(encoding="utf-8"))
    allowed = {
        (p["name"], p["version"], p.get("source"), p.get("checksum"))
        for p in baseline["package"]
        if p.get("source") == "registry+https://github.com/rust-lang/crates.io-index"
    }
    own = []
    registry = []
    for p in actual["package"]:
        if "source" not in p:
            own.append((p["name"], p["version"]))
        else:
            key = (p["name"], p["version"], p["source"], p.get("checksum"))
            if key not in allowed or not key[3]:
                raise SystemExit("unapproved verifier dependency identity")
            registry.append(key)
    if own != [("abt-package-verifier", "0.1.0")] or not registry or len(registry) != len(set(registry)):
        raise SystemExit("unexpected verifier lock scope")
    print("ABT-T008-VERIFIER-LOCK-SUBSET-PASS", len(registry), sha(lock.read_bytes()), flush=True)
    print("ABT-T008-VERIFIER-LOCK-BASE64", base64.b64encode(lock.read_bytes()).decode(), flush=True)


def fixtures(root):
    original = pinned(root)
    binary = TOOL / "target" / "debug" / ("abt-package-verifier.exe" if os.name == "nt" else "abt-package-verifier")
    win_cli, win_gui = b"MZsynthetic-cli", b"MZsynthetic-gui"
    lin_cli, lin_gui = b"\x7fELFsynthetic-cli", b"\x7fELFsynthetic-gui"
    win = {p: b for p, b in original.items() if p != "ai-book-translator.service"}
    win.update({"ai-book-translator.exe": win_cli, "translator-desktop.exe": win_gui, "portable.marker": b"portable\r\n"})
    linux = dict(original, **{"ai-book-translator": lin_cli, "portable.marker": b"portable\n"})
    desktop = dict(linux, **{"translator-desktop": lin_gui})

    def verify(kind, path, hashes, ok, archive_hash=None):
        args = [str(binary), kind, str(path)]
        if kind != "installed-payload":
            args.append(archive_hash or sha(path.read_bytes()))
        result = subprocess.run(args + hashes, capture_output=True, check=False, timeout=30)
        if ok:
            if result.returncode != 0:
                raise SystemExit("positive fixture rejected: " + result.stderr.decode(errors="replace"))
            r = json.loads(result.stdout)
            statuses = {"installer-hash": "INSTALLER_HASH_ONLY", "installed-payload": "STATIC_INSTALLED_PAYLOAD_ONLY"}
            expected_count = {"windows-portable": 30, "linux-headless": 30, "linux-desktop": 31, "installed-payload": 32, "installer-hash": 0}
            if (r["status"] != statuses.get(kind, "STATIC_ARCHIVE_VERIFIED_ONLY")
                or r["file_count"] != expected_count[kind]
                or r["candidate"] != CANDIDATE or r["operator_uat_executed"] != 0
                or r["merge_authorized"] or r["release_authorized"]):
                raise SystemExit("invalid report")
        elif result.returncode == 0:
            raise SystemExit("negative fixture accepted")

    def write_zip(path, values, extras=()):
        with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as z:
            for p, b in list(values.items()) + list(extras):
                z.writestr(p, b)

    def write_tar(path, values, special=None):
        with tarfile.open(path, "w:gz", format=tarfile.GNU_FORMAT) as t:
            for p, b in values.items():
                e = tarfile.TarInfo("./" + p)
                e.size = len(b)
                e.mode = 0o755 if p in ("ai-book-translator", "translator-desktop") else 0o644
                t.addfile(e, io.BytesIO(b))
            if special is not None:
                t.addfile(special)

    with tempfile.TemporaryDirectory(prefix="abt-verifier-fixture-") as td:
        p = Path(td)
        zh = [sha(win_cli), sha(win_gui)]
        z = p / "portable.zip"
        write_zip(z, win)
        verify("windows-portable", z, zh, True)
        verify("windows-portable", z, zh, False, "0" * 64)
        verify("windows-portable", z, [sha(b"wrong"), sha(win_gui)], False)
        notice = "third-party-notices/abt-ui-icons/LUCIDE-ISC.txt"
        for altered in ({**win, notice: b"tampered"}, {k: v for k, v in win.items() if k != notice}):
            bad = p / "bad.zip"
            write_zip(bad, altered)
            verify("windows-portable", bad, zh, False)
        for name in ("../escape", "/absolute", "C:/drive", "README.MD", "native/pdfium.dll", "README.md"):
            bad = p / "bad.zip"
            write_zip(bad, win, [(name, b"unexpected")])
            verify("windows-portable", bad, zh, False)
        for kind, values, hashes in (("linux-headless", linux, [sha(lin_cli)]),
                                     ("linux-desktop", desktop, [sha(lin_cli), sha(lin_gui)])):
            tar = p / "package.tar.gz"
            write_tar(tar, values)
            verify(kind, tar, hashes, True)
            for ty in (tarfile.SYMTYPE, tarfile.LNKTYPE, tarfile.FIFOTYPE):
                e = tarfile.TarInfo("./untrusted")
                e.type = ty
                e.linkname = "README.md"
                write_tar(tar, values, e)
                verify(kind, tar, hashes, False)

        stage = p / "stage"
        stage.mkdir()
        native_files = win if os.name == "nt" else desktop
        for name, data in native_files.items():
            dest = stage / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
            if name in ("ai-book-translator", "translator-desktop"):
                dest.chmod(0o755)
        if os.name == "nt":
            subprocess.run(["powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
                            "$ErrorActionPreference='Stop'; Compress-Archive -Path '*' -DestinationPath ../native.zip"],
                           cwd=stage, check=True, timeout=60)
            verify("windows-portable", p / "native.zip", zh, True)
        else:
            subprocess.run(["tar", "-czf", str(p / "native.tar.gz"), "-C", str(stage), "."],
                           check=True, timeout=60)
            verify("linux-desktop", p / "native.tar.gz", [sha(lin_cli), sha(lin_gui)], True)

        installed = p / "installed"
        installed.mkdir()
        payload = {k: v for k, v in win.items() if k != "portable.marker"}
        payload.update({"installed.marker": b"installed\r\n", "unins000.exe": b"MZsynthetic-uninstaller",
                        "unins000.dat": b"synthetic-data"})
        for name, data in payload.items():
            dest = installed / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
        ih = zh + [sha(payload["unins000.exe"]), sha(payload["unins000.dat"])]
        verify("installed-payload", installed, ih, True)
        (installed / "unexpected.txt").write_bytes(b"unexpected")
        verify("installed-payload", installed, ih, False)
        setup = p / "setup.exe"
        setup.write_bytes(b"MZsynthetic-not-an-installer")
        verify("installer-hash", setup, [], True)
        verify("installer-hash", setup, [], False, "0" * 64)
    print("ABT-T008-PACKAGE-SYNTHETIC-REGRESSION-PASS", flush=True)


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in ("resolve", "fixtures"):
        raise SystemExit("usage: ci.py resolve|fixtures FROZEN_CHECKOUT")
    root = Path(sys.argv[2]).resolve()
    checked_candidate(root)
    if sys.argv[1] == "resolve":
        pinned(root)
        resolve(root)
    else:
        fixtures(root)
