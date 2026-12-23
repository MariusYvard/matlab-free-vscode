"""Execute the untouched instrumented SLX files built by Simscape Foundation."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat
from scipy.integrate import solve_ivp

from multirate057 import command, EXAMPLES, HERE


def local_pair():
    """Split at the exact step before running DOP853 on the two thermal masses."""
    t = np.arange(10001)*5e-6
    states = np.empty((2, len(t)))
    state = [300., 300.]
    for start, stop, volts in [(0, 2505, 2.), (2505, 10000, 8.)]:
        def rhs(_, y):
            body, case = y
            work = volts**2/(1.+5e-5*(body-298.15))
            return [(work-body+case)/.01, (body-2.*case+293.15)/.02]
        result = solve_ivp(rhs, (t[start], t[stop]), state, t_eval=t[start:stop+1],
                           method='DOP853', atol=1e-13, rtol=1e-13)
        if not result.success:
            raise RuntimeError(result.message)
        states[:, start:stop+1] = result.y
        state = result.y[:, -1]
    body, case = states
    current = np.where(t < t[2505], 2., 8.) / (1. + 5e-5*(body-298.15))
    return np.column_stack((t, body, current, case-293.15, case))


def compare(cmd, refs, suffix, key, local=False):
    slx = EXAMPLES / 'joule061.mdl' if local else refs / f'mfv_joule{suffix}.slx'
    data = local_pair() if local else loadmat(refs / f'joule{suffix}.mat')[key]
    names = ['Temperature', 'Current', 'Loss']
    units = ['K', 'A', 'W']
    tolerances = [1e-12, 1e-4, 1e-6, 1e-4]
    if suffix == '061':
        names += ['Case']
        units += ['K']
        # A 5 us difference in switch localization at 60 W and 0.01 J/K
        # can shift the body by 0.03 K. Compare every output around the edge.
        tolerances = [1e-12, .031, 1.3e-5, .012, .012]
        if local:
            tolerances = [1e-12, 1e-4, 1e-6, 1e-4, 1e-4]
    if data.shape != (10001, len(tolerances)) or not np.isfinite(data).all():
        raise ValueError(f'Unexpected Simscape reference in {key}')
    np.testing.assert_allclose(data[:, 0], np.arange(10001)*5e-6, rtol=0., atol=1e-12)
    out = json.loads(subprocess.check_output([*cmd, 'simulate', slx, '0.05', '0.00005'], timeout=60))
    channels = out['traces']
    if [c['scope'] for c in channels] != names:
        raise ValueError(f'Unexpected output ports in {slx}')
    for channel, unit in zip(channels, units, strict=True):
        if not channel['source'].endswith(f'({unit})'):
            raise ValueError(f'Unexpected units for {channel["scope"]}')
    actual = np.column_stack([out['time']] + [c['values'] for c in channels])
    expected = data[::10]
    if actual.shape != expected.shape or not np.isfinite(actual).all():
        raise ValueError(f'Invalid response for {slx}')
    for i, label in enumerate(['time', *names]):
        diff = abs(actual[:, i] - expected[:, i])
        print(f'{slx.name} {label} max error {diff.max():.7g} at {actual[diff.argmax(), 0]:.6g} s')
        np.testing.assert_allclose(actual[:, i], expected[:, i], rtol=0., atol=tolerances[i],
                                   err_msg=f'{key} {label}')
    return actual.size


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument('--previous', action='store_true', help='Only run the previously exported 0.60 network')
    modes.add_argument('--scipy', action='store_true', help='Only run the local two-mass MDL against SciPy')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        cmd = command(Path(folder))
        if args.scipy:
            count = compare(cmd, args.refs, '061', 'PAIR061', local=True)
            print(f'Local MDL and SciPy only: {count} compared values')
            return
        count = compare(cmd, args.refs, '060', 'HOT060')
        if not args.previous:
            count += compare(cmd, args.refs, '061', 'PAIR061')
    print(f'Instrumented Simscape SLX: {count} compared values')


if __name__ == '__main__':
    main()
