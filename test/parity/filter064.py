"""Compare a directly imported SLX with the Simulink response including reset."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.signal import lfilter

from multirate057 import command, EXAMPLES, HERE


HITS = np.array([4, 12, 19, 31, 50, 56, 73, 85, 102, 126, 139, 152, 181, 194])


def local():
    grid = np.arange(201)
    u = np.where(HITS < 28, -.5, 1.75)
    # Convert the DF-II delay w(n-1) to SciPy's transposed state. Only
    # actual trigger executions sample u and the rising reset input.
    filtered = []
    for start, stop, state in [(0, 6, 1.), (6, 11, -2.), (11, 14, .75)]:
        y, _ = lfilter([.5, .25], [1., -.5], u[start:stop], zi=[.5*state])
        filtered.extend(y)
    index = np.searchsorted(HITS, grid, side='right')
    strobe = np.where(index == 0, 0., np.where(index % 2, 1., -1.))
    return np.column_stack((grid/100., np.r_[0., filtered][index], strobe))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--scipy', action='store_true', help='Use the local MDL and scipy.signal')
    args = parser.parse_args()
    if args.scipy:
        source = EXAMPLES / 'filter064.mdl'
        expected = local()
        print('Local MDL and SciPy only')
    else:
        source = args.refs / 'mfv_filter064.slx'
        expected = loadmat(args.refs / 'filter064.mat')['FILTER064']
        print('Simulink reference and SLX:', source)
    with tempfile.TemporaryDirectory() as folder:
        cmd = command(Path(folder))
        out = json.loads(subprocess.check_output([*cmd, 'simulate', source, '2', '0.01'], timeout=60))
    traces = {c['scope']: c['values'] for c in out['traces']}
    if set(traces) != {'Filtered', 'Strobe'} or len(out['traces']) != 2:
        raise ValueError(f'Unexpected filter outputs in {source}')
    actual = np.column_stack([out['time'], traces['Filtered'], traces['Strobe']])
    for data in (actual, expected):
        if data.shape != (201, 3) or not np.isfinite(data).all():
            raise ValueError('Bad shape or nonfinite filter data')
        np.testing.assert_array_equal(np.flatnonzero(np.diff(data[:, 2]))+1, HITS)
        np.testing.assert_allclose(data[[73, 152], 1], [-.125, 1.25], rtol=0., atol=2e-12)
    np.testing.assert_allclose(actual, expected, rtol=0., atol=2e-12)
    print(f'Triggered filter, 14 irregular hits and 2 live-state resets: {actual.size} compared values, '
          f'max error {abs(actual-expected).max():.7g}')


if __name__ == '__main__':
    main()
