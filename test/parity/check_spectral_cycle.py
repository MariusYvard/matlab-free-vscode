"""Recompute the four alternating spectra, mutation and new norm orders."""
from pathlib import Path
import os
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.linalg import svdvals

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
k = np.arange(1, 145)**2
a = np.cos(k).reshape((12, 12), order="F")
b = a + 0.5 * np.eye(12)
c = a - 0.25 * np.eye(12)
d = np.sin(k).reshape((12, 12), order="F")
edited = a.copy()
edited[10, 6] += 0.4
system = np.array([[3+1j, 2, 0], [1, 4-2j, -1], [0, 2, 5]])
signal = np.array([1+2j, -3j, 0.125, 4])
expected = {
    "firstA": svdvals(a)[:, None],
    "firstB": svdvals(b)[:, None],
    "firstC": svdvals(c)[:, None],
    "firstD": svdvals(d)[:, None],
    "revisited": [[np.linalg.norm(a, 2), np.linalg.matrix_rank(b, 1),
                   np.linalg.norm(c, 2), np.linalg.matrix_rank(d, 1)]],
    "edited": svdvals(edited)[:, None],
    "original": svdvals(a)[:, None],
    "conditions": [[np.linalg.cond(system, p).real for p in (1, np.inf, "fro")]],
    "orders": [[np.linalg.norm(signal, p) for p in (0.5, 3, 8, -np.inf)]],
    "scaledOrder": [[np.linalg.norm([1., -2., 3.], 4)]],
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "spectral_cycle.mat"
    subprocess.run([cli, "run", here / "spectral_cycle.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_allclose(actual[key], values, rtol=1e-11, atol=1e-13, err_msg=key)
    print(f"{len(expected)} outputs, {sum(np.size(v) for v in expected.values())} values checked")
