"""Preserve original indices. Generate source locally, never evaluate artifact text."""
import hashlib
import os
import sys
import json
from pathlib import Path
import zipfile

out = Path("measure")
out.mkdir(exist_ok=True)
source = json.loads(Path("test/parity/sweep066.json").read_bytes())
reference = next(Path("oracle").rglob("sweep066-results.json"))
rows = json.loads(reference.read_bytes())
assert len(source) == len(rows) == 13827
assert all(x == y[:3] for x, y in zip(source, rows))
selected = [[i, *case, rows[i-1][3]] for i, case in enumerate(source, 1)
            if rows[i-1][4] == "ok"]
assert len(selected) == 11116
(out / "cases.json").write_text(json.dumps(selected))
(out / "cases.txt").write_text("".join(item[3]+"\n" for item in selected))
(out / "indices.txt").write_text("".join(str(item[0])+"\n" for item in selected))
(out / "refs.txt").write_text(str(next(Path("oracle").rglob("sweep066-status.txt")).resolve().parent))
for mode, suffix, digest in [
    ("wasm", "", "4330ba81840e160565fd3cdac3ecdef4107b8508d0a54515c38d9588239db3fb"),
    ("native", "-linux-x64", "9f26d5d4dbd76af8287720998838efe8bbc3e192fc0682546213594294669b2c")
]:
    package = Path("build", f"matlab-free-vscode{suffix}-0.70.0.vsix")
    if sys.argv[1:] in (["071"], ["072"], ["073"]):
        package = package.with_name(package.name.replace("0.70.0","0."+sys.argv[1][1:]+".0"))
        digest = os.environ["PORTABLE_SHA" if mode == "wasm" else "NATIVE_SHA"]
    assert hashlib.sha256(package.read_bytes()).hexdigest() == digest
    with zipfile.ZipFile(package) as z:
        for entry in ["worker.js", "mfv_core.wasm"] + (["mfv-worker"] if mode=="native" else []):
            path = Path(z.extract("extension/out/"+entry, mode))
            if entry=="mfv-worker":
                path.chmod(0o755)
