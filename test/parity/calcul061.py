"""Verify block updates, spectra and cosine transforms against MATLAB and SciPy."""
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from scipy import fft, signal
from scipy.io import loadmat

from multirate057 import command


HERE = Path(__file__).resolve().parent


def references():
    plane = np.arange(1., 121.).reshape(10, 12, order="F")
    edited = plane.copy()
    edited[2:10, 1:11] = plane[:8, :10]
    edited[:, 4] = np.arange(211., 221.)
    cube = np.arange(1., 361.).reshape(6, 5, 4, 3, order="F")
    changed = cube.copy()
    changed[:, :, 1:, 0] = cube[:, :, :3, 0]
    changed[1, :, 1, 2] = np.arange(101., 106.)
    changed[1, :, 3, 2] = np.arange(106., 111.)
    changed[-1, -1, -1, -1] = 2.
    mask = np.zeros((5, 9, 3), dtype=bool)
    mask[:, 1:7, :] = True
    wave = np.array([[3., -2., 1., 4., 0., -7., 2.]])
    k = np.arange(1., 61.)
    z = (k + 1j*k[::-1]).reshape(4, 5, 3, order="F")
    image = fft.dctn(plane, s=(7, 13), norm="ortho")
    units = np.arange(1., 25.).reshape(3, 4, 2, order="F") / 10
    win = signal.windows
    return {
        "oldPlane061": plane,
        "plane061": edited,
        "oldCube061": cube,
        "cube061": changed,
        "pages061": changed[[5, 1, 3], :, :, 2][:, :, [2, 0]],
        "mask061": mask,
        "shift061": fft.fftshift(mask),
        "unshift061": fft.ifftshift(changed, axes=2),
        "typeOne061": fft.dct(wave, type=1, norm="ortho"),
        "typeTwo061": fft.dct(wave, type=2, norm="ortho"),
        "typeThree061": fft.dct(wave, type=3, norm="ortho"),
        "typeFour061": fft.dct(wave, type=4, norm="ortho"),
        "back061": wave,
        "along061": fft.dct(z, n=7, axis=1, norm="ortho"),
        "third061": fft.idct(z, axis=2, norm="ortho"),
        "image061": image,
        "imageBack061": fft.idctn(image, s=(9, 11), norm="ortho"),
        "basis061": fft.dct(np.eye(8), axis=0, norm="ortho"),
        "fourier061": fft.fft(np.eye(7), axis=0),
        "nyquist061": np.cos(2*np.pi*3*np.arange(15)/15)[None, :],
        "interpolated061": signal.resample(z, 8, axis=1),
        "kaiser061": win.kaiser(23, 7.5)[:, None],
        "flat061": win.flattop(20, sym=False)[:, None],
        "nuttall061": win.nuttall(13)[:, None],
        "bartlettHann061": win.barthann(11)[:, None],
        "bohman061": win.bohman(14)[:, None],
        "parzen061": win.parzen(15)[:, None],
        "triang061": win.triang(14)[:, None],
        "amplitude061": 20*np.log10(units),
        "power061": 10*np.log10(units),
        "magBack061": units,
        "powBack061": units,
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
        if key in ("mask061", "shift061"):
            np.testing.assert_array_equal(got, ref, err_msg=key)
        else:
            np.testing.assert_allclose(got, ref, rtol=2e-11, atol=2e-11, err_msg=key)
            worst = max(worst, np.max(np.abs(got-ref)))
        count += got.size
    print(f"{label} | {len(expected)} arrays, {count} values, maximum absolute error {worst:.6g}")


def main():
    expected = references()
    if sys.argv[1:] != ["--numpy"]:
        directory = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
        matlab = loadmat(directory / "calcul061.mat")
        verify("MATLAB vs NumPy/SciPy", matlab, expected)
        expected = {key: matlab[key] for key in expected}
        label = "engine vs MATLAB"
    else:
        label = "engine vs NumPy/SciPy"
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        dest = tmp / "observed.mat"
        subprocess.check_output(
            [*command(tmp), "run", HERE / "calcul061_cases.m", "--save", dest], timeout=30
        )
        verify(label, loadmat(dest), expected)


if __name__ == "__main__":
    main()
