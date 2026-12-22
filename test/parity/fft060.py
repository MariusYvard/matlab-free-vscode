"""Check inverse real and complex transforms with MATLAB or NumPy."""
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from scipy.io import loadmat

from multirate057 import command


HERE = Path(__file__).resolve().parent


def numpy_reference():
    k = np.arange(1., 61.)
    cube = np.cos(k).reshape((5, 4, 3), order="F")
    resized = np.zeros((4, 3, 6))
    resized[:, :, :3] = cube[:4, :3, :]
    mixed = (k + 1j*k[::-1]).reshape(cube.shape, order="F")
    return {
        "row060": k[None, :11],
        "image060": np.sin(k[:20]).reshape((5, 4), order="F"),
        "padded060": np.ones((3, 4)),
        "pages060": cube,
        "volume060": cube,
        "resized060": resized,
        "singleton060": k[:15].reshape((1, 5, 3), order="F"),
        "rawPages060": np.fft.ifft2(mixed, s=(4, 7), axes=(0, 1)),
        "rawVolume060": np.fft.ifftn(mixed, s=(3, 6, 4), axes=(0, 1, 2)),
    }


def verify(label, observed, expected):
    count = 0
    worst = 0.
    for key, ref in expected.items():
        got = observed[key]
        if got.shape != ref.shape or np.iscomplexobj(got) != np.iscomplexobj(ref):
            raise ValueError(f"{key} expected {ref.shape} {ref.dtype}, got {got.shape} {got.dtype}")
        if not np.isfinite(got).all() or not np.isfinite(ref).all():
            raise ValueError(f"{key} contains nonfinite values")
        np.testing.assert_allclose(got, ref, rtol=2e-11, atol=2e-12, err_msg=key)
        count += got.size
        worst = max(worst, np.max(np.abs(got-ref)))
    print(f"{label} | {len(expected)} arrays, {count} values, maximum absolute error {worst:.6g}")


def main():
    expected = numpy_reference()
    if sys.argv[1:] != ["--numpy"]:
        directory = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
        matlab = loadmat(directory / "fft060.mat")
        verify("MATLAB vs NumPy", matlab, expected)
        expected = {key: matlab[key] for key in expected}
        label = "engine vs MATLAB"
    else:
        label = "engine vs NumPy"
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        dest = tmp / "observed.mat"
        subprocess.check_output(
            [*command(tmp), "run", HERE / "fft060_cases.m", "--save", dest], timeout=30
        )
        verify(label, loadmat(dest), expected)


if __name__ == "__main__":
    main()
