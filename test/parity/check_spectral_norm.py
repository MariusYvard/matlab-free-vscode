"""Verify changing real spectra and complex norms against SciPy and NumPy."""
import os
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.linalg import svdvals

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
a = np.cos(np.arange(1, 601)**2 / 7).reshape((25, 24), order="F")
updated = a.copy()
updated[6, 2] -= 0.125
b = np.array([[1, 2j, -3], [2+1j, 3, 4]])
v = np.array([3+4j, -12j])
stiff = np.eye(16)
stiff[1, 0] = 0.1
stiff[15, 15] = 1e-13
expected = {
    "initialSpectrum": svdvals(a)[:, None],
    "spectralNorm": [[np.linalg.norm(a, 2)]],
    "explicitNorm": [[np.linalg.norm(a, 2)]],
    "columnNorm": [[np.linalg.norm(a, 1)]],
    "rowNorm": [[np.linalg.norm(a, np.inf)]],
    "changedSpectrum": svdvals(updated)[:, None],
    "wideSpectrum": svdvals(updated.T)[:, None],
    "changedNorm": [[np.linalg.norm(updated, 2)]],
    "complexNorms": [[np.linalg.norm(b, p) for p in (2, 1, np.inf, "fro")]],
    "signalNorms": [[np.linalg.norm(v, p) for p in (2, 1, np.inf)]],
    "smallestValues": svdvals(stiff)[:, None],
    "resolvedRanks": [[np.linalg.matrix_rank(stiff), np.linalg.matrix_rank(stiff, 1e-12)]],
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "spectral_norm.mat"
    subprocess.run([cli, "run", here / "spectral_norm.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_allclose(actual[key], values, rtol=1e-11, atol=1e-14, err_msg=key)
    print(f"{len(expected)} outputs, {sum(np.size(v) for v in expected.values())} values checked")
