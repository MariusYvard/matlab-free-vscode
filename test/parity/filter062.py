"""Compare a directly imported SLX with the Simulink response including reset."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.signal import lfilter, lfiltic

from multirate057 import command, EXAMPLES, HERE


def local():
    grid = np.arange(201)*.01
    u = np.where(grid < .25, -.5, 1.75)
    # Obtain w with an all-pole filter, carrying w[-1],w[-2] across
    # coefficient changes. Only the rising reset reinitializes this history.
    y = np.empty_like(u)
    history = [1., -2.]
    for start, stop, a1, b0 in [(0, 32, -.5, .5), (32, 42, -.5, .75),
                                (42, 75, -.5, .75), (75, 201, .25, .75)]:
        if start == 42:
            history = [1., -2.]
        a = [1., a1, .125]
        w, _ = lfilter([1.], a, u[start:stop], zi=lfiltic([1.], a, history))
        y[start:stop] = b0*w + .25*np.r_[history[0], w[:-1]]
        history = w[-1:-3:-1]
    return np.column_stack((grid, y))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--scipy', action='store_true', help='Use the local MDL and scipy.signal')
    args = parser.parse_args()
    if args.scipy:
        source = EXAMPLES / 'filter062.mdl'
        expected = local()
        print('Local MDL and SciPy only')
    else:
        source = args.refs / 'mfv_filter062.slx'
        expected = loadmat(args.refs / 'filter062.mat')['FILTER062']
        print('Simulink reference and SLX:', source)
    with tempfile.TemporaryDirectory() as folder:
        cmd = command(Path(folder))
        out = json.loads(subprocess.check_output([*cmd, 'simulate', source, '2', '0.01'], timeout=60))
    if len(out['traces']) != 1 or out['traces'][0]['scope'] != 'Filtered':
        raise ValueError(f'Unexpected filter outputs in {source}')
    actual = np.column_stack((out['time'], out['traces'][0]['values']))
    for data in (actual, expected):
        if data.shape != (201, 2) or not np.isfinite(data).all():
            raise ValueError('Bad shape or nonfinite filter data')
    np.testing.assert_allclose(actual, expected, rtol=0., atol=2e-12)
    print(f'Discrete Filter with changing coefficients and reset: {actual.size} compared values, '
          f'max error {abs(actual-expected).max():.7g}')


if __name__ == '__main__':
    main()
