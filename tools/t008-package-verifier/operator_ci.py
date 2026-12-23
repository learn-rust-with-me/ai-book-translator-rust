"""CI-only synthetic custody regression. Never run the fixture executables."""
import hashlib
import io
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile

TOOL = Path(__file__).resolve().parent
PIN = "8ed787260774975d0de6f1e261f852d63546778f"
TREE = "f2b3094cf17a8a293f9a25b2e7406169fc504c43"
CANDIDATE = "904fe94cbcd6cdc07852601a943e3ad8c55b496e"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def run(binary, args, ok=True):
    r = subprocess.run([str(binary), *map(str, args)], capture_output=True, timeout=60)
    if not ok:
        require(r.returncode == 1 and not r.stdout
                and r.stderr.startswith(b"ABT operator package blocked: "),
                "negative custody fixture accepted")
        return None
    require(r.returncode == 0 and not r.stderr,
            "positive custody fixture failed: " + r.stderr.decode(errors="replace"))
    report = json.loads(r.stdout)
    require(report["candidate"] == CANDIDATE and report["operator_uat_executed"] == 0
            and report["merge_authorized"] is False and report["release_authorized"] is False,
            "unexpected observation authorization")
    return report


def main(root, accepted):
    git = lambda *args: subprocess.check_output(["git", "-C", str(accepted), *args]).decode().strip()
    require(git("rev-parse", "HEAD") == PIN and git("rev-parse", "HEAD^{tree}") == TREE,
            "accepted verifier checkout mismatch")
    for path in ("src/main.rs", "src/archive.rs", "src/inventory.rs", "pins.tsv", "Cargo.lock"):
        require((TOOL / path).read_bytes() ==
                (accepted / "tools/t008-package-verifier" / path).read_bytes(),
                "accepted verifier core or lock changed")
    namespace = runpy.run_path(str(TOOL / "ci.py"))
    namespace["checked_candidate"](root)
    original = namespace["pinned"](root)
    binary = TOOL / "target/debug" / ("abt-operator-packages.exe" if os.name == "nt" else "abt-operator-packages")
    run(binary, ["preflight", root])
    run(binary, ["preflight", TOOL], False)
    target, dist = root / "target", root / "dist"
    require(not target.exists() and not dist.exists(), "fixture requires fresh checkout")
    try:
        target.mkdir()
        dist.mkdir()
        if os.name == "nt":
            rel = target / "x86_64-pc-windows-msvc/release"
            cli, gui = b"MZsynthetic-cli", b"MZsynthetic-gui"
            names = ("ai-book-translator.exe", "translator-desktop.exe")
            kinds = ("windows-portable", "windows-installer")
        else:
            rel = target / "release"
            cli, gui = b"\x7fELFsynthetic-cli", b"\x7fELFsynthetic-gui"
            names = ("ai-book-translator", "translator-desktop")
            kinds = ("linux-headless", "linux-desktop")
        rel.mkdir(parents=True)
        for name, content in zip(names, (cli, gui)):
            (rel / name).write_bytes(content)
            os.link(rel / name, rel / (name + ".cargo-alias"))
        with tempfile.TemporaryDirectory(prefix="abt-operator-fixture-") as tmp:
            temp = Path(tmp)
            for kind in kinds:
                if kind == "windows-portable":
                    filename = "AI-Book-Translator-0.9.5-win-x64-portable.zip"
                    values = {k: v for k, v in original.items() if k != "ai-book-translator.service"}
                    values.update({names[0]: cli, names[1]: gui, "portable.marker": b"portable\r\n"})
                    with zipfile.ZipFile(dist / filename, "w", compression=zipfile.ZIP_DEFLATED) as z:
                        for k, v in values.items():
                            z.writestr(k, v)
                    count, controls = 30, 2
                elif kind == "windows-installer":
                    filename = "AI-Book-Translator-0.9.5-win-x64-setup.exe"
                    (dist / filename).write_bytes(b"MZsynthetic-not-an-installer")
                    count, controls = 0, 1
                else:
                    filename = f"AI-Book-Translator-0.9.5-{kind}-x86_64.tar.gz"
                    values = dict(original, **{names[0]: cli, "portable.marker": b"portable\n"})
                    if kind == "linux-desktop":
                        values[names[1]] = gui
                    with tarfile.open(dist / filename, "w:gz", format=tarfile.GNU_FORMAT) as t:
                        for k, v in values.items():
                            entry = tarfile.TarInfo("./" + k)
                            entry.size = len(v)
                            entry.mode = 0o755 if k in names else 0o644
                            t.addfile(entry, io.BytesIO(v))
                    (dist / (filename + ".sha256")).write_bytes(
                        f"{sha((dist / filename).read_bytes())}  dist/{filename}\n".encode())
                    count, controls = len(values), 2
                record = temp / (kind + ".abt-record")
                captured = run(binary, ["capture", kind, root, record])
                raw = record.read_bytes()
                record_hash = sha(raw)
                require(captured["status"] == "BUILD_DIGESTS_CAPTURED_ONLY"
                        and captured["record_sha256"] == record_hash
                        and captured["cli_sha256"] == sha(cli)
                        and captured["operator_package_status"] == "NOT_RUN",
                        "invalid captured digest record")
                run(binary, ["capture", kind, root, record], False)
                require(record.read_bytes() == raw, "record overwritten")
                copy = temp / filename
                shutil.copyfile(dist / filename, copy)
                result = run(binary, ["inspect", record, record_hash, copy])
                require(result["status"] == ("INSTALLER_HASH_ONLY" if controls == 1 else "STATIC_ARCHIVE_VERIFIED_ONLY")
                        and result["file_count"] == count and result["negative_controls"] == controls
                        and result["record_sha256"] == record_hash
                        and result["package_sha256"] == sha(copy.read_bytes())
                        and result["operator_package_status"] == "NOT_RUN",
                        "invalid static observation")
                run(binary, ["inspect", record, "0" * 64, copy], False)
                wrong = temp / "wrong.abt-record"
                wrong.write_bytes(raw + b"extra=invalid\n")
                run(binary, ["inspect", wrong, sha(wrong.read_bytes()), copy], False)
                wrong.write_bytes(raw.replace(sha(cli).encode(), b"0" * 64))
                if controls == 2:
                    run(binary, ["inspect", wrong, sha(wrong.read_bytes()), copy], False)
                copy.write_bytes(copy.read_bytes() + b"tampered")
                run(binary, ["inspect", record, record_hash, copy], False)
                if os.name != "nt":
                    copy.unlink()
                    copy.symlink_to(dist / filename)
                    run(binary, ["inspect", record, record_hash, copy], False)
                    copy.unlink()
                    os.link(dist / filename, copy)
                    run(binary, ["inspect", record, record_hash, copy], False)
                    copy.unlink()
                print("ABT-T008-OPERATOR-CUSTODY-SYNTHETIC-PASS", kind, flush=True)
    finally:
        shutil.rmtree(target)
        shutil.rmtree(dist)
    namespace["checked_candidate"](root)
    require(subprocess.check_output(["git", "-C", str(root), "status", "--porcelain",
                                     "--untracked-files=no"]) == b"", "tracked checkout changed")
    print("ABT-T008-OPERATOR-TOOL-SYNTHETIC-REGRESSION-PASS", flush=True)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("usage: operator_ci.py FROZEN_CHECKOUT ACCEPTED_VERIFIER")
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
