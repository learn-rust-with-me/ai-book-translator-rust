"""Export reviewed candidate source and Cargo files only after native tests."""
import base64
import hashlib
import os
import pathlib
import subprocess

assert os.environ.get("GITHUB_ACTIONS") == "true"
for name in ("Cargo.toml", "Cargo.lock", "src/pdf.rs"):
    data = pathlib.Path(name).read_bytes()
    blob = subprocess.check_output(["git", "hash-object", name], text=True).strip()
    print(f"ABT-BEGIN:{name}:{blob}:{len(data)}")
    print(hashlib.sha256(data).hexdigest() + "  " + name)
    encoded = base64.b64encode(data).decode("ascii")
    for i in range(0, len(encoded), 120):
        print("ABT-DATA:" + encoded[i:i+120])
    print("ABT-END")
