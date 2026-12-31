"""Use independent LAPACK singular values and exact geometric invariants."""
import os
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.linalg import svdvals

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
a = np.sin(np.arange(1, 73)**2).reshape((9, 8), order="F")
updated = a.copy()
updated[-1, -1] += 0.25
b = np.array([[3, 1+1j, -2], [2, -1+2j, 4+1j], [1, 1, 5], [2+1j, 1j, 1+1j]])
sa, sb = svdvals(a), svdvals(b)
expected = {
    "spectrumA": sa[:, None],
    "conditionA": [[np.linalg.cond(a)]],
    "absoluteRank": [[np.count_nonzero(sa > 0.5)]],
    "diagonalA": np.pad(np.diag(sa), ((0, 1), (0, 0))),
    "updatedA": svdvals(updated)[:, None],
    "updatedCondition": [[np.linalg.cond(updated)]],
    "s": sb[:, None],
    "restoredComplex": b,
    "columnGram": np.eye(3),
    "rightGram": np.eye(3),
    "wideLegacy": np.pad(np.diag(sb), ((0, 0), (0, 1))),
    "wideEcon": np.diag(sb),
    "complexCondition": [[np.linalg.cond(b)]],
    "diagonalSpectrum": [[5], [2]],
    "thresholdRank": [[np.count_nonzero(np.array([1.9, 6e-16]) > 2 * np.spacing(1.9))]],
    "nonfiniteSvd": np.full((2, 1), np.nan),
    "nonfiniteSingle": np.full((2, 1), np.nan, dtype=np.float32),
    "afterNonfinite": svdvals(updated)[:, None],
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "svd_forms.mat"
    subprocess.run([cli, "run", here / "svd_forms.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        if key in ("nonfiniteSvd", "nonfiniteSingle"):
            assert actual[key].dtype == values.dtype, (key, actual[key].dtype)
            assert actual[key].shape == values.shape, (key, actual[key].shape)
        np.testing.assert_allclose(actual[key], values, rtol=1e-11, atol=1e-11, equal_nan=True, err_msg=key)
    print(f"{len(expected)} outputs, {sum(np.size(v) for v in expected.values())} values checked")
