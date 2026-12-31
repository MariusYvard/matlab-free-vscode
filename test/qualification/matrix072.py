"""Replay the three MATLAB grids and new models on an immutable release pair."""
import hashlib
import json
import os
from pathlib import Path
import subprocess as sp
import sys
import zipfile


HERE = Path(__file__).resolve().parent
pins = json.loads((HERE / "reference072.json").read_bytes())
target = sys.argv[1]
mode = "wasm" if target == "wasm" else "native"
output = Path("results")
output.mkdir()
parity = Path("test/parity")


def download(key):
    artifact, *rest = pins["items"][key]
    path = Path(key + ".zip")
    with path.open("wb") as file:
        sp.run(["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/actions/artifacts/{artifact}/zip"],
               check=True, stdout=file)
    return path


def verify(data, expected):
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f"Digest mismatch for {expected}")


with zipfile.ZipFile(download(target)) as artifact:
    _, digest, name = pins["items"][target]
    package = artifact.read(name)
    verify(package, digest)
    Path(name).write_bytes(package)
oracle = download("oracle")
verify(oracle.read_bytes(), pins["items"]["oracle"][1])
with zipfile.ZipFile(oracle) as z:
    for name in ("mfv_sim072.mat", "mfv_sim072.slx", "joule072.mat",
                 "mfv_joule072.slx", "mfv_joule072_cold.slx"):
        (parity / name).write_bytes(z.read("test/parity/" + name))

env = dict(os.environ, MFV_EXPECT=mode, MFV_VSIX=pins["items"][target][2])
env.pop("GH_TOKEN", None)
for model in ("sim072", "joule072"):
    report = sp.check_output([sys.executable, parity / (model + ".py")], env=env)
    print(report.decode())
    (output / (model + ".txt")).write_bytes(report)

with zipfile.ZipFile(env["MFV_VSIX"]) as vsix:
    names = ["worker.js", "mfv_core.wasm"]
    if mode == "native":
        names.append("mfv-worker.exe" if os.name == "nt" else "mfv-worker")
    for item in names:
        Path(item).write_bytes(vsix.read("extension/out/" + item))
        if item.startswith("mfv-worker"):
            Path(item).chmod(0o700)

for stem in ("sweep066", "sweep071", "sweep072"):
    folder = output / stem
    folder.mkdir()
    sp.run([sys.executable, parity / (stem + ".py")], check=True, env=env)
    cases = parity / (stem + ".json")
    sp.run(["node", HERE / "worker072.cjs", "worker.js", cases, folder, mode], check=True, env=env)
    (folder / "cases.json").write_bytes(cases.read_bytes())

details = dict(target=target, engine=mode, vsix=digest, commit=pins["commit"],
               node=sp.check_output(["node", "-p", "process.platform+' '+process.arch+' '+process.version"]).decode().strip())
(output / "receipt.json").write_text(json.dumps(details, indent=2))
