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


def local():
    grid = np.arange(201)*.01
    u = np.where(grid < .25, -.5, 1.75)
    # This two-sample history produces w(-2)=-2 and w(-1)=1.
    def stage(signal):
        return lfilter([.5, .25], [1., -.5, .125], np.r_[-2., 2., signal])[2:]
    return np.column_stack((grid, np.r_[stage(u[:42]), stage(u[42:])]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--scipy', action='store_true', help='Use the local MDL and scipy.signal')
    args = parser.parse_args()
    if args.scipy:
        source = EXAMPLES / 'filter061.mdl'
        expected = local()
        print('Local MDL and SciPy only')
    else:
        source = args.refs / 'mfv_filter061.slx'
        expected = loadmat(args.refs / 'filter061.mat')['FILTER061']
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
    print(f'Discrete Filter with ports and reset: {actual.size} compared values, '
          f'max error {abs(actual-expected).max():.7g}')


if __name__ == '__main__':
    main()
