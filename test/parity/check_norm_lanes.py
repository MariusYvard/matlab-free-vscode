"""Reproduce the six-matrix cycle and lane norms with SciPy and NumPy."""
from pathlib import Path
import os
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.linalg import svdvals

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
channels = np.array([[3+4j, 0, -2, -1j], [0, 2j, 2, -3], [12, 1, 1, 4]])
pages = np.arange(1, 25).reshape((2, 3, 4), order="F")
k = np.arange(1, 257)**2
a = np.cos(k).reshape((16, 16), order="F")
d = np.sin(k).reshape((16, 16), order="F")
identity = np.eye(16)
matrices = (a, a+0.125*identity, a-0.125*identity, d, d+0.5*identity, d-0.5*identity)
edited = a.copy()
edited[12, 14] += 0.25
expected = {
    "columnLength": np.linalg.norm(channels, axis=0, keepdims=True),
    "rowLength": np.linalg.norm(channels, axis=1, keepdims=True),
    "columnPeak": np.linalg.norm(channels, np.inf, axis=0, keepdims=True),
    "fractionalOrder": np.linalg.norm(channels, 0.5, axis=1, keepdims=True),
    "vectorOrder": [[np.linalg.norm([1, -2, 3, -4], 3)]],
    "pageReduction": np.linalg.norm(pages, 1, axis=2),
    "rowReduction": np.linalg.norm(pages, axis=1, keepdims=True),
    "outsideAxis": np.abs(channels),
    "nanLanes": [[0, 1, 0]],
    "spectra": np.column_stack([svdvals(m) for m in matrices]),
    "returnNorms": [[np.linalg.norm(m, 2) for m in matrices]],
    "afterEdit": np.column_stack([svdvals(edited), svdvals(a)]),
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "norm_lanes.mat"
    subprocess.run([cli, "run", here / "norm_lanes.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_allclose(actual[key], values, rtol=1e-11, atol=1e-13, err_msg=key)
    print(f"{len(expected)} outputs, {sum(np.size(v) for v in expected.values())} values checked")
