"""Inventory exact already-verified native CI artifacts. No download or release approval."""
import base64
import hashlib
import json
import os
import pathlib
import platform
import re
import stat
import subprocess
import tarfile

assert __debug__
assert os.environ.get("GITHUB_ACTIONS") == "true"
os_name = os.environ["RUNNER_OS"]
assert os_name in ("Linux", "Windows")
root = pathlib.Path(os.environ["RUNNER_TEMP"])
repo = pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
accepted = json.loads((repo / "security/evidence/t094c-ef904a3-inventory.json").read_text(encoding="utf-8"))
assert accepted["merge_sha"] == "ef904a3ba11fa13dd570c58df6a465441f76ddc4"
prior = {(x['kind'], x['path']): x for x in accepted['native'][os_name]['records']}
assert sum(k[0] == 'pdfium-archive' for k in prior) == 15
pins = {
    "Linux": ("abt-native/pdfium-linux-x64.tgz", 2948065,
              "5a53c802a970d7d1414c0d2fdd8a0900e239b3e7e4eff7a5ddcbd433322606f2"),
    "Windows": ("abt-win-native/pdfium-win-x64.tgz", 3068321,
                "0289ee5f6beaa001c1fa0fc96dfdbc2f0238cd4b1cfc72a75ac473fa191dfbe6"),
}
def digest_file(p, maximum):
    assert p.is_file() and not p.is_symlink()
    assert 0 < p.stat().st_size <= maximum
    with p.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()
def notice_name(name):
    return any(re.match(r"(?i)^(licen[cs]es?|copying|copyright|notices?|third[-_ ]party)(?:$|[._ -])", part)
               for part in pathlib.PurePosixPath(name).parts)
def emit(kind, name, size, digest):
    print("ABT-NATIVE-NOTICE", json.dumps(
        {"kind": kind, "path": name, "bytes": size, "sha256": digest}, sort_keys=True))
# Export only verified notice text bytes; not PDFs, fonts, executables,
# environment variables or arbitrary user paths. Bound total output.
exported = 0
def export_notice(kind, name, data, pinned):
    global exported
    assert 0 < len(data) <= 64 * 1024
    sha = hashlib.sha256(data).hexdigest()
    if pinned:
        assert prior[(kind, name)] == {"kind": kind, "path": name, "bytes": len(data), "sha256": sha}
    exported += len(data)
    assert exported <= 256 * 1024
    for index, start in enumerate(range(0, len(data), 1024)):
        print("ABT-NATIVE-NOTICE-DATA", json.dumps({
            "kind": kind, "path": name, "index": index,
            "data": base64.b64encode(data[start:start+1024]).decode("ascii")}, sort_keys=True))
    print("ABT-NATIVE-NOTICE-EXPORT", json.dumps({
        "kind": kind, "path": name, "bytes": len(data), "sha256": sha,
        "chunks": (len(data)+1023)//1024}, sort_keys=True))

rel, size, digest = pins[os_name]
archive = root / rel
assert archive.stat().st_size == size and digest_file(archive, 8 * 1024 * 1024) == digest
pdfium = []
with tarfile.open(archive, "r:gz") as t:
    seen = set()
    for i, m in enumerate(t):
        assert i < 1024, "unexpected archive member count"
        name = m.name.removeprefix("./")
        p = pathlib.PurePosixPath(name)
        assert not p.is_absolute() and ".." not in p.parts and "\\" not in name
        if not m.isfile() or not notice_name(name):
            continue
        assert name not in seen and len(pdfium) < 128
        seen.add(name)
        assert 0 < m.size <= 8 * 1024 * 1024
        with t.extractfile(m) as f:
            data = f.read(m.size + 1)
        assert len(data) == m.size
        emit("pdfium-archive", name, m.size, hashlib.sha256(data).hexdigest())
        export_notice("pdfium-archive", name, data, pinned=True)
        pdfium.append(name)
assert set(pdfium) == {name for kind, name in prior if kind == "pdfium-archive"}
print("ABT-PDFIUM-NOTICE-INVENTORY", len(pdfium))
if not pdfium:
    print("ABT-NATIVE-NOTICE-BLOCKER PDFium archive has no matching notice; obtain exact release notices before distribution")

if os_name == "Linux":
    for package in ("tesseract-ocr", "tesseract-ocr-eng", "fonts-dejavu-core"):
        version = subprocess.run(
            ["dpkg-query", "-W", "-f=${Version}", package],
            check=True, capture_output=True, text=True, timeout=15).stdout.strip()
        assert version and len(version) <= 128
        print("ABT-NATIVE-OS-PACKAGE", package, version)
        p = pathlib.Path("/usr/share/doc") / package / "copyright"
        # Distro packages may use a symlink to another package's notice.
        if p.is_file():
            resolved = p.resolve()
            assert resolved.is_relative_to(pathlib.Path("/usr/share/doc"))
            emit("ubuntu-package", package + "/copyright", resolved.stat().st_size,
                 digest_file(resolved, 8 * 1024 * 1024))
            assert resolved.stat().st_size <= 64 * 1024
            export_notice("ubuntu-package", package + "/copyright", resolved.read_bytes(), pinned=False)
        else:
            print("ABT-NATIVE-NOTICE-BLOCKER missing Ubuntu copyright", package)
else:
    install = pathlib.Path(os.environ["ProgramFiles"]) / "Tesseract-OCR"
    installer = root / "abt-tesseract-setup.exe"
    assert digest_file(installer, 256 * 1024 * 1024) == \
        "bee9e3434bd94fd65387d9be28cd467a41f61b1275383b55b0f59a1331270ae4"
    assert install.is_dir() and not install.is_symlink()
    count = 0
    scanned = 0
    for directory, dirs, files in os.walk(install, followlinks=False):
        parent = pathlib.Path(directory)
        dirs[:] = [d for d in dirs
                   if not (parent / d).is_symlink()
                   and not (getattr((parent / d).lstat(), "st_file_attributes", 0) & 0x400)]
        for filename in files:
            scanned += 1
            assert scanned <= 4096
            p = parent / filename
            name = p.relative_to(install).as_posix()
            if not notice_name(name):
                continue
            assert not p.is_symlink() and not (getattr(p.lstat(), "st_file_attributes", 0) & 0x400)
            count += 1
            assert count <= 128
            emit("tesseract-installed", name, p.stat().st_size,
                 digest_file(p, 8 * 1024 * 1024))
            assert p.stat().st_size <= 64 * 1024
            export_notice("tesseract-installed", name, p.read_bytes(), pinned=True)
    assert count == sum(kind == "tesseract-installed" for kind, name in prior)
    print("ABT-TESSERACT-NOTICE-INVENTORY", count)
    if not count:
        print("ABT-NATIVE-NOTICE-BLOCKER obtain exact Windows installer dependency notices")
    data = install / "tessdata" / "eng.traineddata"
    emit("ocr-data-identity", "tessdata/eng.traineddata", data.stat().st_size,
         digest_file(data, 128 * 1024 * 1024))
print("ABT-NATIVE-NOTICE-EVIDENCE-COLLECTED", os_name)
print("ABT-NATIVE-DISTRIBUTION-REVIEW-PENDING: inventory is not a complete SBOM/license approval")
