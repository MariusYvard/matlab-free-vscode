"""Reproduce the numeric normalization scenarios independently with NumPy and SciPy."""
from pathlib import Path
import os
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.stats import zscore

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
data = np.array([[1, 8, 2], [3, -5, 9], [4, 13, -7], [8, 2, 3]])
center = data.mean(axis=0, keepdims=True)
scale = data.std(axis=0, ddof=1, keepdims=True)
signal = np.array([[1+2j, 2-2j, 3+7j, 4-7j]])
pages = np.arange(1, 25).reshape((2, 3, 4), order="F")
expected = {
    "standardized": zscore(data, ddof=1),
    "meanValues": center,
    "stdValues": scale,
    "rowScores": zscore(data, axis=1, ddof=1),
    "centeredValues": data - center,
    "scaledValues": data / scale,
    "unitRows": data / np.linalg.norm(data, 1, axis=1, keepdims=True),
    "phasePreserved": signal / np.abs(signal).max(),
    "unitRange": (data - data.min(axis=0)) / np.ptp(data, axis=0),
    "unitPages": pages / np.linalg.norm(pages, axis=2, keepdims=True),
    "rowVector": zscore([[1, -2, 5, 4]], axis=1, ddof=1),
    "newBatch": (data + 3 - center) / scale,
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "norm_scale.mat"
    subprocess.run([cli, "run", here / "norm_scale.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_allclose(actual[key], values, rtol=1e-11, atol=1e-13, err_msg=key)
    print(f"{len(expected)} outputs, {sum(np.size(v) for v in expected.values())} values checked")
