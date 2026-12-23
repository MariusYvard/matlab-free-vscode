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
    grid = np.arange(201)
    channels = [grid/100.]
    for stride, edge, reset, b, a, initial in [
        (2, 24, 42, [.5, .25], [1., -.5, .125], [1., -2.]),
        (5, 50, 120, [.25, .5, .125], [1., -.25], None),
    ]:
        hits = grid[::stride]
        u = np.where(hits < edge, -.5, 1.75) if stride == 2 else np.where(hits < edge, .5, -1.)
        if initial is None:
            initial = lfiltic(b, a, [.5], [.125, -.25])
        y = np.concatenate([lfilter(b, a, segment, zi=initial)[0]
                            for segment in np.split(u, [reset//stride])])
        channels.append(y[grid//stride])
    return np.column_stack(channels)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--scipy', action='store_true', help='Use the local MDL and scipy.signal')
    args = parser.parse_args()
    if args.scipy:
        source = EXAMPLES / 'filter063.mdl'
        expected = local()
        print('Local MDL and SciPy only')
    else:
        source = args.refs / 'mfv_filter063.slx'
        expected = loadmat(args.refs / 'filter063.mat')['FILTER063']
        print('Simulink reference and SLX:', source)
    with tempfile.TemporaryDirectory() as folder:
        cmd = command(Path(folder))
        out = json.loads(subprocess.check_output([*cmd, 'simulate', source, '2', '0.01'], timeout=60))
    if [c['scope'] for c in out['traces']] != ['Transposed', 'Separate']:
        raise ValueError(f'Unexpected filter outputs in {source}')
    actual = np.column_stack([out['time']] + [c['values'] for c in out['traces']])
    for data in (actual, expected):
        if data.shape != (201, 3) or not np.isfinite(data).all():
            raise ValueError('Bad shape or nonfinite filter data')
    np.testing.assert_allclose(actual, expected, rtol=0., atol=2e-12)
    print(f'Direct forms II transposed and I at 50 and 20 Hz: {actual.size} compared values, '
          f'max error {abs(actual-expected).max():.7g}')


if __name__ == '__main__':
    main()
