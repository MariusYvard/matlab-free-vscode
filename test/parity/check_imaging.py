"""Replay imaging.m with a local CLI and independent NumPy/SciPy references."""
import os
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.signal import convolve2d, correlate2d

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
sample = np.arange(1, 21).reshape((4, 5), order="F")
stencil = np.array([[1, 0, -2], [3, 2, 1]])
pattern = np.array([[1 + 2j, 3], [4j, -2], [-1, 1j]])
plane = sample + 1j * (21 - sample)
# For even supports take the central slice explicitly. SciPy's "same"
# conventions depend on the operation as well as the number of dimensions.
expected = {
    "filteredSame": correlate2d(sample, stencil)[1:5, 1:6],
    "filteredFull": correlate2d(sample, stencil),
    "filteredValid": correlate2d(plane, pattern.conj(), mode="valid"),
    "crossComplex": correlate2d(plane, pattern),
    "autoComplex": correlate2d(pattern, pattern),
    "evenCircular": correlate2d(sample, stencil, boundary="wrap")[1:5, 1:6],
    "evenConv": convolve2d(np.pad(sample, ((0, 1), (1, 1)), mode="edge"), stencil, mode="valid"),
    "fullSymmetric": correlate2d(sample, stencil, boundary="symm"),
    "fullConv": convolve2d(sample, stencil),
    "clockwise": np.rot90(plane, -1),
    "halfTurn": np.rot90(pattern, 2),
    "rotatePages": np.rot90(np.arange(1, 25).reshape((2, 3, 4), order="F")),
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "imaging.mat"
    subprocess.run([cli, "run", here / "imaging.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_array_equal(actual[key], values, err_msg=key)
    print(f"{len(expected)} outputs, {sum(x.size for x in expected.values())} values checked")
