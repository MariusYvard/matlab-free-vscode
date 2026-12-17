"""Independent NumPy reference for all 22 MATLAB array layout outputs."""
from pathlib import Path
import os
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
a = np.arange(1, 13).reshape((3, 4), order="F")
volume = np.arange(1, 25).reshape((2, 3, 4), order="F")
row = np.arange(1, 6)[None, :]
plane = a + 1j * (13 - a)
expected = {
    "mirrorLR": np.fliplr(a),
    "mirrorUD": np.flipud(a),
    "flipDefault": np.flip(a, axis=0),
    "rowAuto": np.fliplr(row),
    "rowNoop": row,
    "columnNoop": row.T,
    "pageReverse": volume[:, :, ::-1],
    "singletonReverse": np.flip(volume.reshape((1, 1, 4, 6), order="F"), axis=2),
    "secondAxis": np.flip(a, axis=1),
    "complexReverse": np.flipud(plane),
    "rotatedComplex": np.rot90(plane, -5),
    "rollRows": np.roll(a, 7, axis=0),
    "rollBoth": np.roll(a, (-2, 5), axis=(0, 1)),
    "rollVector": np.roll(row, -1, axis=1),
    "rollPage": np.roll(volume, (1, -1, 3), axis=(0, 1, 2)),
    "rollThird": np.roll(volume, -5, axis=2),
    "permutedPages": volume.transpose(2, 0, 1),
    "restoredPages": volume,
    "expandedAxes": a[:, None, :],
    "permuteComplex": plane.T,
    "logicalMirror": np.fliplr(a > 6),
    "logicalOrder": (volume > 15).transpose(1, 2, 0),
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "orientations.mat"
    subprocess.run([cli, "run", here / "orientations.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_array_equal(actual[key], values, err_msg=key)
    print(f"{len(expected)} outputs, {sum(v.size for v in expected.values())} values checked")
