"""Replay the spectrogram scenarios with independent SciPy and NumPy calculations."""
import os
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.signal import windows

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
idx = np.arange(73)
tone = np.exp(1j * (0.01 * idx**2 + 0.2 * idx))
expected = {
    "taper": windows.tukey(16, 0.6)[:, None],
    "bell": windows.gaussian(15, std=7 / 2.5)[:, None],
    "flat": windows.blackmanharris(16, sym=False)[:, None],
}
for key, data, win, step, n in (
    ("real", tone.real, expected["taper"][:, 0], 8, 32),
    ("complex", tone, expected["bell"][:, 0], 10, 21),
    ("center", tone, expected["flat"][:, 0], 12, 16),
    ("odd", tone.real, windows.hamming(16), 10, 25),
):
    frames = np.lib.stride_tricks.sliding_window_view(data, len(win))[::step] * win
    if np.isrealobj(data):
        coeff = np.fft.rfft(frames, n).T
        hz = np.fft.rfftfreq(n, 1 / 128)
    else:
        coeff = np.fft.fft(frames, n).T
        hz = np.arange(n) * 128 / n
        if key == "center":
            coeff = np.roll(np.fft.fftshift(coeff, axes=0), -1, axis=0)
            hz = np.arange(1 - n // 2, n // 2 + 1) * 128 / n
    density = np.abs(coeff)**2 / (128 * np.dot(win, win))
    if np.isrealobj(data):
        density[1:(n + 1) // 2] *= 2
    expected["short" + key.capitalize()] = coeff
    expected[key + "Hz"] = hz[:, None]
    expected[key + "Times"] = (np.arange(len(frames))[None, :] * step + len(win) / 2) / 128
    expected[key + "Density"] = density

with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "timefreq.mat"
    subprocess.run([cli, "run", here / "timefreq.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_allclose(actual[key], values, rtol=1e-11, atol=1e-11, err_msg=key)
    print(f"{len(expected)} outputs, {sum(x.size for x in expected.values())} values checked")
