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


def local_network():
    """Split at the exact step before running DOP853 on the three thermal masses."""
    t = np.arange(10001)*5e-6
    states = np.empty((3, len(t)))
    state = [300., 300., 300.]
    for start, stop, volts in [(0, 2505, 2.), (2505, 10000, 8.)]:
        def rhs(_, y):
            body, case, sink = y
            work = volts**2/(1.+5e-5*(body-298.15))
            q1 = 1.25*(body-case)
            q2 = .5*(body-sink)
            q3 = (sink-case)/3.
            return [(work-q1-q2)/.01, (q1+q3-.25*(case-293.15))/.02,
                    (q2-q3-.5*(sink-293.15))/.03]
        result = solve_ivp(rhs, (t[start], t[stop]), state, t_eval=t[start:stop+1],
                           method='DOP853', atol=1e-13, rtol=1e-13)
        if not result.success:
            raise RuntimeError(result.message)
        states[:, start:stop+1] = result.y
        state = result.y[:, -1]
    body, case, sink = states
    current = np.where(t < t[2505], 2., 8.) / (1. + 5e-5*(body-298.15))
    return np.column_stack((t, body, current, .25*(case-293.15), case,
                            sink, .5*(sink-293.15), (sink-case)/3., body-sink,
                            np.where(t < t[2505], 2., 8.), .25*(body-case)))


def energy(data):
    t, body, current, loss, case, sink, fins, _, _, voltage, _ = data.T
    thermal = .01*(body-300.) + .02*(case-300.) + .03*(sink-300.)
    exchanged = np.cumsum(np.diff(t)*(loss[:-1]+loss[1:]+fins[:-1]+fins[1:])/2)
    # The electrical edge lies halfway between samples 250 and 251.
    # Integrate V²/R on each side rather than interpolating current across it.
    conductance = current/voltage
    power = voltage*current
    work = np.diff(t)*(power[:-1]+power[1:])/2
    middle = (conductance[250]+conductance[251])/2
    work[250] = (t[251]-t[250])/4*(power[250]+middle*(voltage[250]**2+voltage[251]**2)+power[251])
    supplied = np.cumsum(work)
    return np.column_stack((thermal[1:], exchanged, supplied, thermal[1:]+exchanged-supplied))


def compare(cmd, refs, local):
    slx = EXAMPLES / 'joule062.mdl' if local else refs / 'mfv_joule062.slx'
    data = local_network() if local else loadmat(refs / 'joule062.mat')['MESH062']
    names = ['Temperature', 'Current', 'Loss', 'Case', 'Sink', 'SinkLoss', 'Between', 'Difference']
    names += ['AppliedVoltage', 'Branch']
    units = ['K', 'A', 'W', 'K', 'K', 'W', 'W', 'K', 'V', 'W']
    tolerances = [1e-12, 1e-4, 1e-6, 1e-4, 1e-4, 1e-4, 1e-4, 1e-4, 1e-4, 1e-9, 1e-4]
    if data.shape != (10001, len(tolerances)) or not np.isfinite(data).all():
        raise ValueError(f'Unexpected Simscape reference in {slx}')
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
                                   err_msg=f'{slx} {label}')
    observed, reference = energy(actual), energy(expected)
    # Internal flows cancel. A one-tick timing error (0.00030 J) must fail.
    np.testing.assert_allclose(observed, reference, rtol=0., atol=3.2e-6)
    np.testing.assert_allclose(observed[:, -1], 0., rtol=0., atol=3.2e-6)
    print(f'{slx.name} energy residual max {abs(observed[:, -1]).max():.7g} J, '
          f'max energy difference {abs(observed-reference).max():.7g} J')
    return actual.size, observed.size


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--scipy', action='store_true', help='Local MDL and DOP853 only')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        count, energies = compare(command(Path(folder)), args.refs, args.scipy)
    source = 'Local MDL and SciPy' if args.scipy else 'Instrumented Simscape SLX'
    print(f'{source}: {count} compared values, {energies} derived energy values')


if __name__ == '__main__':
    main()
