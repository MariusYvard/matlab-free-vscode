"""Replay the four MATLAB grids and new models on an immutable release pair."""
import hashlib
import json
import os
from pathlib import Path
import subprocess as sp
import sys
import zipfile


HERE = Path(__file__).resolve().parent
target = sys.argv[1]
mode = "wasm" if target == "wasm" else "native"
output = Path("results")
output.mkdir()
parity = Path("test/parity")


commit = os.environ["GITHUB_SHA"]
repo = "repos/" + os.environ["GITHUB_REPOSITORY"] + "/actions/runs/"


def download(key, workflow, name):
    run_id = str(int(os.environ[key]))
    run = json.loads(sp.check_output(["gh", "api", repo + run_id]))
    if (run["path"] != f".github/workflows/{workflow}.yml"
            or run["head_sha"] != commit or run["head_branch"] != "main"
            or run["conclusion"] != "success" or run["event"] not in ("push", "workflow_dispatch")):
        raise ValueError(f"Unqualified run {run_id}")
    items = json.loads(sp.check_output(["gh", "api", repo + run_id + "/artifacts"]))
    item, = [a for a in items["artifacts"] if a["name"] == name and not a["expired"]]
    path = Path(key + ".zip")
    with path.open("wb") as file:
        sp.run(["gh", "api", "repos/" + os.environ["GITHUB_REPOSITORY"] +
                "/actions/artifacts/" + str(int(item["id"])) + "/zip"], check=True, stdout=file)
    if "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest() != item["digest"]:
        raise ValueError(f"Digest mismatch for {name}")
    return path


suffix = "" if mode == "wasm" else "-" + target
group = "" if target in ("wasm", "linux-x64") else suffix
name = f"matlab-free-vscode{suffix}-0.73.0.vsix"
with zipfile.ZipFile(download("BUILD", "build-vsix", f"matlab-free-vscode{group}-{commit}")) as artifact:
    package = artifact.read(name)
    digest = hashlib.sha256(package).hexdigest()
    Path(name).write_bytes(package)
oracle = download("ORACLE", "numerical", "reference-" + commit)
with zipfile.ZipFile(oracle) as z:
    for source in ("mfv_sim073.mat", "mfv_sim073.slx", "mfv_mechanical073.mat", "mfv_mechanical073.slx", "index073.mat"):
        (parity / source).write_bytes(z.read("test/parity/" + source))

env = dict(os.environ, MFV_EXPECT=mode, MFV_VSIX=name)
env.pop("GH_TOKEN", None)
# Keep the two simulation receipts unchanged. Array and stream results go to the CI log.
sp.run([sys.executable, parity / "index073.py"], check=True, env=env)
for model in ("sim073", "mechanical073"):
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

for stem in ("sweep066", "sweep071", "sweep072", "sweep073", "filters073"):
    folder = output / stem
    folder.mkdir()
    sp.run([sys.executable, parity / (stem + ".py")], check=True, env=env)
    cases = parity / (stem + ".json")
    sp.run(["node", HERE / "worker072.cjs", "worker.js", cases, folder, mode], check=True, env=env)
    (folder / "cases.json").write_bytes(cases.read_bytes())

details = dict(target=target, engine=mode, vsix=digest, commit=commit,
               node=sp.check_output(["node", "-p", "process.platform+' '+process.arch+' '+process.version"]).decode().strip())
(output / "receipt.json").write_text(json.dumps(details, indent=2))
