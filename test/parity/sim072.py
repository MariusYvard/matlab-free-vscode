"""Inherited clocks, held detector and implicitly solved feedback."""
import argparse
from pathlib import Path
import tempfile

import numpy as np
from scipy.io import loadmat

from multirate057 import command, HERE, EXAMPLES
from sim066 import run


def analytic():
    t = np.arange(33)/8.
    u = 2*t-4
    y = (u - np.clip(u, -1, 1))/3
    return np.column_stack((t, 6*(t >= 1.5), (t >= 1.5) & (t < 2), u-2*y, y))


def compare(cmd, refs, local):
    target = analytic()
    paths = [EXAMPLES/'sim072.mdl']
    if not local:
        dataset = loadmat(refs/'mfv_sim072.mat')
        paths.append(refs/'mfv_sim072.slx')
        target = dataset['values']
        np.testing.assert_array_equal(target[:, :3], analytic()[:, :3])
        np.testing.assert_allclose(target[:, 3:], analytic()[:, 3:], rtol=0., atol=1e-5)
        for series in dataset['raw'].ravel()[:2]:
            np.testing.assert_array_equal(series[:, 0], np.arange(9)/2.)
    for path in paths:
        actual, _ = run(cmd, path, '4', '0.125', ['Delayed', 'Event', 'Residual', 'Corrected'])
        np.testing.assert_array_equal(actual[:, :3], target[:, :3])
        np.testing.assert_allclose(actual[:, 3:], analytic()[:, 3:], rtol=0., atol=1e-12)
        np.testing.assert_allclose(actual[:, 3:], target[:, 3:], rtol=0., atol=1e-5)
        print(path.name, actual.size, 'values, max abs', abs(actual-target).max())


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        compare(command(Path(folder)), args.refs, args.local)
