"""Reproduce the derivative scenarios with NumPy and a quadratic identity."""
from pathlib import Path
import os
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
field = np.array([[2, 5, 10, 17], [3, 7, 11, 19], [5, 13, 23, 37]])
pages = np.arange(1, 25).reshape((2, 3, 4), order="F")
coeff = [2, -1, 4, 3]
top, bottom = np.poly1d([1, -3, 2]), np.poly1d([1, 0, 1])
expected = {
    "rowSlope": np.gradient([[1, 3, 2, 7]], axis=1),
    # MATLAB takes centred secants even on irregular grids. NumPy's
    # three-point polynomial fit would give different interior values.
    "colSlope": [[1], [4], [7], [14], [16]],
    "complexSlope": np.gradient([[1+2j, 2+3j, 4-5j, 1-3j, 3+7j]], 0.25, axis=1),
    "surfaceX": np.gradient(field, 2, axis=1),
    "surfaceY": np.gradient(field, 0.5, axis=0),
    "volumeX": np.gradient(pages, 2, axis=1),
    "volumeY": np.gradient(pages, 0.25, axis=0),
    "volumeZ": np.gradient(pages, 3, axis=2),
    "derivative": np.polyder(coeff),
    "primitive": np.polyint(coeff, k=-2),
    "productSlope": (top * bottom).deriv().coeffs,
    "quotientTop": (top.deriv() * bottom - top * bottom.deriv()).coeffs,
    "quotientBottom": (bottom * bottom).coeffs,
    "flatSlope": [[0]],
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "derivatives.mat"
    subprocess.run([cli, "run", here / "derivatives.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_allclose(actual[key], np.atleast_2d(values), rtol=1e-11, atol=1e-13, err_msg=key)
    print(f"{len(expected)} outputs, {sum(np.size(v) for v in expected.values())} values checked")
