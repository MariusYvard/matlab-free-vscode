"""Import and execute a Simulink-generated Discrete Filter cascade."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.signal import lfilter

from multirate057 import command, EXAMPLES, HERE


def scipy_reference():
    def stage(b, a, initial, signal):
        # Reconstruct a finite input history that produces the given delay
        # vector. SciPy's transposed filter can then start at zero.
        history = np.convolve(initial[::-1], a)[:len(initial)]
        return lfilter(b, a, np.r_[history, signal])[len(history):]

    t = np.arange(201)*.01
    u = np.where(t < .25, -.5, 1.75)
    first = stage([.5, .25], [2., -1., .25], [1., -2.], u)
    second = stage([0., .5, .25, .125], [1., -.125], [.25, -.125, .5], first)
    return np.column_stack((t, first, second))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--scipy', action='store_true', help='Use the local MDL and scipy.signal')
    parser.add_argument('--refs', type=Path, default=HERE)
    args = parser.parse_args()
    if args.scipy:
        source = EXAMPLES / 'filter060.mdl'
        expected = scipy_reference()
        print('Local MDL and SciPy only')
    else:
        source = args.refs / 'mfv_filter060.slx'
        expected = loadmat(args.refs / 'filter060.mat')['FILTER060']
        print('Simulink reference and SLX:', source)
    with tempfile.TemporaryDirectory() as folder:
        cmd = command(Path(folder))
        out = json.loads(subprocess.check_output([*cmd, 'simulate', source, '2', '0.01'], timeout=60))
    traces = out['traces']
    outputs = {trace['scope']: trace['values'] for trace in traces}
    if len(traces) != 2 or set(outputs) != {'First', 'Second'}:
        raise ValueError(f'Unexpected filter outputs: {list(outputs)}')
    actual = np.column_stack((out['time'], outputs['First'], outputs['Second']))
    for values in (expected, actual):
        if values.shape != (201, 3) or not np.isfinite(values).all():
            raise ValueError(f'Bad shape or nonfinite values in {source}: {values.shape}')
    for i, name in enumerate(('time', 'First', 'Second')):
        diff = np.abs(actual[:, i]-expected[:, i])
        print(f'{name} max absolute error {diff.max():.6g}')
        np.testing.assert_allclose(actual[:, i], expected[:, i], atol=2e-12, rtol=0., err_msg=name)
    print(f'Discrete Filter: {actual.size} compared values')


if __name__ == '__main__':
    main()
