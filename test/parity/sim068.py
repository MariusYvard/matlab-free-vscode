"""Compare SLX and MDL with Simulink and independent analytical recurrences."""
import argparse
from pathlib import Path
import tempfile

import numpy as np
from scipy.io import loadmat

from sim066 import run
from multirate057 import command, HERE, EXAMPLES


def reference(tag):
    t = np.arange(65) / 8.
    u = np.where(t < 1., -2., 4.)
    if tag == 'loop':
        return np.column_stack((t, 2*(u-1)/3, (u-1)/3))
    state = np.array([1., -1.])
    y = []
    for pair in zip(u, np.where(t < 2., 1., -3.)):
        state = state*.5 + .5 + pair
        y.append(state)
    return np.column_stack((t, y))


def compare(cmd, refs, local):
    for tag in ('bus', 'loop'):
        name = f'mfv_{tag}068'
        target = reference(tag)
        paths = [EXAMPLES/f'{tag}068.mdl']
        if not local:
            expected = loadmat(refs/f'{name}.mat')['values']
            np.testing.assert_allclose(expected, target, atol=1e-8, rtol=0.)
            paths.append(refs/f'{name}.slx')
            target = expected
        for path in paths:
            actual, _ = run(cmd, path, '8', '0.125', ['Y1', 'Y2'])
            np.testing.assert_allclose(actual, target, atol=1e-8, rtol=0.)
            print(path.name, actual.size, 'values, max abs', abs(actual-target).max())


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        compare(command(Path(folder)), args.refs, args.local)
