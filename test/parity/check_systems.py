"""Verify dense solves against SciPy (LAPACK) and NumPy triangular masks."""
from pathlib import Path
import os
import subprocess
import tempfile

import numpy as np
from scipy import linalg
from scipy.io import loadmat

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
coeff = np.array([[4, 2, -1], [3, 6, 1], [-2, 1, 5]])
loads = np.array([[6, 2], [3, 1], [-4, 5]])
sample = np.arange(1, 13).reshape((4, 3), order="F")
design = np.column_stack((np.ones(4), np.arange(4)))
readings = np.array([[2, 3], [4, 2], [7, 4], [8, 5]])
lower, upper = np.tril(coeff), np.triu(coeff)
tall, _, rank, _ = linalg.lstsq(design, readings)
expected = {
    "directX": linalg.solve(coeff, loads),
    "complexX": linalg.solve(np.array([[2+1j, 3], [-1j, 4-2j]]), np.array([[1, 2j], [-3, 2]])),
    "lowerX": linalg.solve_triangular(lower, loads, lower=True),
    "upperX": linalg.solve_triangular(upper, loads),
    "adjointX": linalg.solve((coeff + 1j*np.eye(3)).conj().T, loads),
    "lowOffset": np.tril(sample, -1),
    "highOffset": np.triu(sample, 1),
    "lowerA": lower,
    "upperA": upper,
    "flags": [[1, 1, 0, 0]],
    "tallMin": tall,
    "wideMin": linalg.lstsq(np.array([[1, 0, 1], [0, 1, 1]]), np.array([[1, 3], [2, 4]]))[0],
    "dependentMin": linalg.lstsq(np.array([[1, 0, 1], [0, 1, 1], [1, 1, 2]]), np.array([[1], [2], [4]]), cond=1e-13)[0],
    "complexMin": linalg.lstsq(np.array([[1, 2j, 1], [-1j, 1, 2]]), np.array([[2+1j], [-3]]))[0],
    "limitedMin": [[2], [0], [2]],
    "tallX": tall,
    "tallRank": [[rank]],
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "systems.mat"
    subprocess.run([cli, "run", here / "systems.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_allclose(actual[key], values, rtol=1e-11, atol=1e-12, err_msg=key)
    print(f"{len(expected)} outputs, {sum(np.size(v) for v in expected.values())} values checked")
