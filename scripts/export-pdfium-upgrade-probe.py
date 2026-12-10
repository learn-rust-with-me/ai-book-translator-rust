"""Emit only reviewed public source/lock bytes, not secrets or native binaries."""
import base64
import hashlib
import os
import pathlib
import subprocess

assert os.environ.get("GITHUB_ACTIONS") == "true"
for name in ("Cargo.lock", "Cargo.toml", "src/extract.rs", "src/ocr.rs", "src/workers.rs"):
    data = pathlib.Path(name).read_bytes()
    git = subprocess.check_output(["git", "hash-object", name], text=True).strip()
    print(f"ABT-BEGIN:{name}:{git}:{len(data)}")
    print(hashlib.sha256(data).hexdigest() + "  " + name)
    encoded = base64.b64encode(data).decode("ascii")
    for i in range(0, len(encoded), 120):
        print("ABT-DATA:" + encoded[i:i+120])
    print("ABT-END")
