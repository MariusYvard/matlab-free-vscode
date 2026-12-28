"""Simulink SLX or independent sampled waveform comparison for 13 scalar blocks."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

from multirate057 import command, EXAMPLES, HERE


def analytic():
    levels = [-2, -1, 0, 1, 2, 3, 1, 0, -2, -1, 1, -3, 0, 2, -1, 0, 1]
    t = np.arange(65)/8.
    u = np.repeat(levels, 4)[:65]
    prev = np.r_[-2, u[:-1]]
    return np.column_stack((t, u != prev, u > np.r_[-3, u[:-1]], u < np.r_[0, u[:-1]],
                            (u > 0) & (prev <= 0), (u >= 0) & (prev < 0),
                            (u < 0) & (prev >= 0), (u <= 0) & (prev > 0),
                            u >= 0, (u > -1) & (u <= 1),
                            (u >= -1) & (u < np.where(t < 4, 2, 1)),
                            np.where(u > 2, 0, u), 2*u + np.sign(u)*.5,
                            np.polyval([2, -1, 0, 4], u)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true', help='Local MDL and NumPy only')
    args = parser.parse_args()
    if args.local:
        source, expected = EXAMPLES / 'events065.mdl', analytic()
        print('Local MDL with NumPy')
    else:
        source = args.refs / 'mfv_events065.slx'
        expected = loadmat(args.refs / 'events065.mat')['EVENTS065']
        print('Simulink reference and SLX:', source)
    with tempfile.TemporaryDirectory() as folder:
        cmd = command(Path(folder))
        out = json.loads(subprocess.check_output([*cmd, 'simulate', source, '8', '0.125'], timeout=60))
    outputs = {c['scope']: c['values'] for c in out['traces']}
    if len(outputs) != 13 or len(out['traces']) != 13:
        raise ValueError(f'Unexpected outputs in {source}')
    actual = np.column_stack([out['time'], *[outputs[f'Y{i}'] for i in range(1, 14)]])
    if actual.shape != (65, 14) or expected.shape != actual.shape or not np.isfinite(actual).all():
        raise ValueError(f'Invalid response for {source}')
    for j in range(14):
        print(f'{source.name} column {j} max error {abs(actual[:, j]-expected[:, j]).max():g}')
        np.testing.assert_array_equal(actual[:, j], expected[:, j], err_msg=f'column {j}')
    print(f'{actual.size} exact values including time at {len(actual)} sample hits')


if __name__ == '__main__':
    main()
