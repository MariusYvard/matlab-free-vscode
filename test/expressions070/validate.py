"""Recheck both output names after the timed samples against original MAT data."""
import json
import platform
from pathlib import Path
from collections import Counter
import numpy as np
from scipy.io import loadmat, whosmat

def read(f):
    return loadmat(f), {k:c for k,_,c in whosmat(f)}

def compare(x, a, y, b):
    if x.shape != y.shape:
        return "shape"
    if a != b or np.iscomplexobj(x) != np.iscomplexobj(y):
        return "type"
    if a not in ("single","double"):
        ok = np.array_equal(x,y)
    else:
        tol = 3e-6 if a == "single" else 2e-11
        ok = all(np.allclose(u,v,rtol=tol,atol=tol/10,equal_nan=True)
                 for u,v in [(x.real,y.real),(x.imag,y.imag)])
    return "match" if ok else "value"

root = Path("measure")
cases = json.loads((root/"cases.json").read_bytes())
refs = Path((root/"refs.txt").read_text())
m = np.loadtxt(root/"matlab.csv",delimiter=",")
assert m.shape == (len(cases),31) and np.isfinite(m).all() and (m>=0).all()
report = dict(platform=platform.platform(),cpu=next(l for l in Path("/proc/cpuinfo").read_text().splitlines() if l.startswith("model name")))
repeat = np.loadtxt(root/"repeat.csv", delimiter=",")
assert repeat.shape == (len(cases),) and np.isin(repeat,[0,1]).all()
report["matlab"] = ["match" if x else "referenceDrift" for x in repeat]
print("MATLAB",Counter(report["matlab"]))
for mode in ("native","wasm"):
    last, results = 0, []
    rows = json.loads((root/(mode+".json")).read_bytes())
    assert len(rows)==len(cases)
    for (idx,_,_,_,decision),times in zip(cases,rows):
        if not times:
            assert decision == "unsupported"
            results.append("unsupported")
            continue
        assert len(times)==31 and min(times)>=0 and np.isfinite(times).all()
        first = idx-(idx-1)%128
        if first!=last:
            expected, types = read(refs/f"sweep066_{first}.mat")
            last=first
        observed, kinds = read(Path("outputs-"+mode,f"{idx}.mat"))
        key = f"r{idx}"
        status = {compare(expected[key],types[key],observed[n],kinds[n]) for n in ("a070","b070")}
        assert len(status)==1
        results.append(status.pop())
    print(mode,Counter(results))
    report[mode]=results
(root/"checks.json").write_text(json.dumps(report))
