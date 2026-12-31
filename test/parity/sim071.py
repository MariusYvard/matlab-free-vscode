"""Reconstruct the held output between the slower channel's actual sample hits."""
import argparse
from pathlib import Path
import tempfile

import numpy as np
from scipy.io import loadmat

from multirate057 import command, HERE, EXAMPLES
from sim066 import run


def reference():
    k = np.arange(65)
    enabled = (k < 10) | ((k >= 22) & (k < 41)) | (k >= 50)
    y = []
    for stride, initial, delta in [(1, 2, 1), (4, -3, 3)]:
        hits = np.cumsum(enabled & (k % stride == 0))
        y.append(initial + delta * (hits - 1))
    return np.column_stack((k / 8., *y, enabled))


def compare(cmd, refs, local):
    oracle = reference()
    paths = [EXAMPLES / 'rates071.mdl']
    if not local:
        dataset = loadmat(refs / 'mfv_rates071.mat')
        target = dataset['values']
        np.testing.assert_array_equal(target, oracle)
        for i, series in enumerate(dataset['raw'].ravel()):
            ticks = series[:, 0] * 8
            np.testing.assert_array_equal(ticks, ticks.astype(int))
            np.testing.assert_array_equal(series[:, 1], oracle[ticks.astype(int), i+1])
        paths.append(refs / 'mfv_rates071.slx')
    for path in paths:
        actual, _ = run(cmd, path, '8', '0.125', ['Fast', 'Slow', 'Enabled'])
        np.testing.assert_array_equal(actual, oracle)
        print(path.name, actual.size, 'values, max abs', abs(actual-oracle).max())


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        compare(command(Path(folder)), args.refs, args.local)
