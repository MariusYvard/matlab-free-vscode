"""Verify matrix pages, rate conversion, spectra and test waveforms against MATLAB and SciPy."""
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from scipy import signal, linalg
from scipy.io import loadmat

from multirate057 import command


HERE = Path(__file__).resolve().parent


def references():
    aa = np.sin(np.arange(1., 24577.)).reshape(384, 64, order="F")
    bb = np.cos(np.arange(1., 2049.)).reshape(64, 32, order="F")
    before = aa @ bb
    aa[0, 0], aa[192, 31] = 3., -7.
    bb[63, 31], bb[18, 0] = 6., -4.
    paired = aa @ bb
    bb[16, 16] = 8.
    right = aa @ bb
    aa[-1, -1] = 10.
    k = np.arange(1., 13.)
    x = (k + 1j*k[::-1]).reshape(2, 3, 2, order="F")
    y = np.arange(1., 37.).reshape(3, 4, 3, order="F")
    j = np.arange(1., 23.)
    samples = (j + 1j*j[::-1]).reshape(11, 2, order="F")
    h = np.array([1., .25, -.5, 2., -1., .125])
    filters = np.array([[1., 2.], [3., 4.], [-1., .5]])
    up = np.zeros((33, 2), dtype=complex)
    up[2::3] = samples
    t = np.arange(-7., 10.)[None, :] / 8.
    tri = np.interp(t, [-.75, -.1875, .75], [0., 1., 0.])

    def harmonics(n, indices):
        w = (np.array(indices)[:, None] - 1.) / n
        return np.exp(-2j*np.pi*w*np.arange(n))

    return {
        "before062": before,
        "paired062": paired,
        "right062": right,
        "left062": aa @ bb,
        "trans062": x.swapaxes(0, 1),
        "adj062": x.conj().swapaxes(0, 1),
        "pages062": np.einsum("ijk,jlt->ilkt", x, y),
        "gram062": np.einsum("ijk,ilk->jlk", x.conj(), x),
        "rev062": np.einsum("jlt,ijk->likt", y, x.conj()),
        "colConv062": linalg.convolution_matrix(h, 4),
        "rowConv062": linalg.convolution_matrix([1., 2j, -4.], 6).T,
        "up062": up,
        "down062": samples[1::4],
        "upRow062": np.array([[0., 1., 0., 0., 0., 2., 0., 0., 0., 3., 0., 0.]]),
        "back062": np.array([[1., 2., 3.]]),
        "resamp062": signal.upfirdn(h, samples, 3, 2, axis=0),
        "split062": np.column_stack([signal.upfirdn(b, samples[:, 0], 2, 3)
                                     for b in filters.T]),
        "pairs062": np.column_stack([signal.upfirdn(b, a)
                                     for b, a in zip(filters.T, samples.T)]),
        "fir062": signal.lfilter(h, [1.], samples, axis=0),
        "firPairs062": np.column_stack([signal.lfilter(b, [1.], a)
                                        for b, a in zip(filters.T, samples.T)]),
        "firReal062": signal.lfilter(h, [1.], np.arange(1., 16.))[:, None],
        "full062": np.fft.fft(samples, axis=0),
        "bins062": harmonics(11, [1, 4.25, 8, 10.1]) @ samples,
        "axis062": np.einsum("ijk,mj->imk", x, harmonics(3, [1.3, 2.])),
        "allCzt062": signal.czt(samples, axis=0),
        "fold062": signal.czt(samples, m=5, axis=0),
        "long062": signal.czt(samples, m=15, axis=0),
        "spiral062": signal.czt(samples, m=7, w=.94-.21j, a=1.1+.12j, axis=0),
        "rect062": ((t >= -.5) & (t < .5)).astype(float),
        "tri062": tri,
        "square062": signal.square(5*t, .32),
        "saw062": signal.sawtooth(4*t, .4),
        "linear062": signal.chirp(t, 3., 1., 9.),
        "quad062": signal.chirp(t, 6., 2., 13., "quadratic", 30.),
        "log062": signal.chirp(t, 5., 1., 45., "logarithmic", 45.),
        "complex062": np.exp(1j*(2*np.pi*(2*t+2.5*t*t)+np.pi/12)),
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
        np.testing.assert_allclose(got, ref, rtol=2e-11, atol=2e-11, err_msg=key)
        worst = max(worst, np.max(np.abs(got-ref)))
        count += got.size
    print(f"{label} | {len(expected)} arrays, {count} values, maximum absolute error {worst:.6g}")


def main():
    expected = references()
    if sys.argv[1:] != ["--numpy"]:
        directory = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
        matlab = loadmat(directory / "calcul062.mat")
        verify("MATLAB vs NumPy/SciPy", matlab, expected)
        expected = {key: matlab[key] for key in expected}
        label = "engine vs MATLAB"
    else:
        label = "engine vs NumPy/SciPy"
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        dest = tmp / "observed.mat"
        subprocess.check_output(
            [*command(tmp), "run", HERE / "calcul062_cases.m", "--save", dest], timeout=30
        )
        verify(label, loadmat(dest), expected)


if __name__ == "__main__":
    main()
