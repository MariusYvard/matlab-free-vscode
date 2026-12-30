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
    # At both levels only the second limiter is active. The first is linear.
    y = np.where(t < 1., -5./6., 11./6.)
    return np.column_stack((t, y, .5*y))


def compare(cmd, refs, local):
    for tag in ('loop',):
        name = f'mfv_{tag}070'
        target = reference(tag)
        paths = [EXAMPLES/f'{tag}070.mdl']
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
