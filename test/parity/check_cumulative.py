"""Reproduce the 24 cumulative outputs independently from the MATLAB run."""
from pathlib import Path
import os
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))


def reverse(values, operation, axis):
    return np.flip(operation(np.flip(values, axis), axis=axis), axis)


def complex_extrema(values, maximum):
    # NumPy's complex min/max use a different order. Rank the original
    # coefficients by magnitude then phase and accumulate their ranks.
    flat = values.ravel()
    order = np.lexsort((np.angle(flat), np.abs(flat)))
    ranks = np.argsort(order).reshape(values.shape)
    if maximum:
        selected = np.maximum.accumulate(ranks, axis=1)
    else:
        selected = reverse(ranks, np.minimum.accumulate, 0)
    return flat[order[selected]]


a = np.array([[3, 5, 1, 4], [4, 2, 6, 1], [0, 7, 3, 8]])
p = a.reshape((2, 2, 3), order="F")
z = a + 1j * (5 - a)
d = np.array([[1, np.nan, 3, 7], [6, 5, np.nan, 8], [2, 3, np.nan, 4]])
high = np.maximum.accumulate
low = np.minimum.accumulate
expected = {
    "highColumns": high(a, axis=0),
    "lowColumns": low(a, axis=0),
    "highRows": high(a, axis=1),
    "lowRows": low(a, axis=1),
    "backHigh": reverse(a, high, 0),
    "backLow": reverse(a, low, 1),
    "backSum": reverse(a, np.cumsum, 1),
    "backProduct": reverse(a, np.cumprod, 0),
    "pageHigh": high(p, axis=2),
    "pageLow": reverse(p, low, 2),
    "pageSum": np.cumsum(p, axis=2),
    "pageProduct": reverse(p, np.cumprod, 2),
    "middleHigh": reverse(p, high, 1),
    "autoSum": np.cumsum(a[None, None, :, :], axis=2),
    "complexHigh": complex_extrema(z, True),
    "complexLow": complex_extrema(z, False),
    "logicalHigh": high(a > 4, axis=0),
    "logicalLow": low(a > 2, axis=1),
    "lineHigh": reverse(a.reshape((1, 12), order="F"), high, 1),
    "unchanged": a,
    "missingHigh": np.fmax.accumulate(d, axis=1),
    "missingLow": reverse(d, np.fmin.accumulate, 1),
    "missingSum": np.nancumsum(d, axis=0),
    "missingProduct": reverse(d, np.nancumprod, 1),
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "cumulative.mat"
    subprocess.run([cli, "run", here / "cumulative.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_array_equal(actual[key], values, err_msg=key)
    print(f"{len(expected)} outputs, {sum(v.size for v in expected.values())} values checked")

# Exercise every axis independently on non-square volumes. Small integral
# operands keep all expected products exactly representable in binary64.
rng = np.random.default_rng(44)
count = 0
operations = {"cummax": high, "cummin": low, "cumsum": np.cumsum, "cumprod": np.cumprod}
with tempfile.TemporaryDirectory() as tmp:
    source = Path(tmp) / "scans.m"
    for shape in [(2, 19), (5, 1, 7), (1, 1, 1, 23), (2, 3, 4, 5), (16, 8, 2)]:
        dest = Path(tmp) / f"scans-{count}.mat"
        x = rng.integers(-2, 3, size=shape)
        digits = " ".join(map(str, x.ravel(order="F")))
        lines = [f"A=reshape([{digits}],{','.join(map(str, shape))});"]
        refs = {}
        for axis in range(len(shape)):
            for fn, op in operations.items():
                for direction in ("forward", "reverse"):
                    key = f"result{len(refs)}"
                    lines.append(f"{key}={fn}(A,{axis + 1},'{direction}');")
                    refs[key] = op(x, axis=axis) if direction == "forward" else reverse(x, op, axis)
        source.write_text("\n".join(lines), encoding="utf-8")
        subprocess.run([cli, "run", source, "--save", dest], check=True, timeout=30)
        actual = loadmat(dest)
        for key, values in refs.items():
            np.testing.assert_array_equal(actual[key], values, err_msg=key)
            count += values.size
    print(f"{count} additional NumPy values checked")
