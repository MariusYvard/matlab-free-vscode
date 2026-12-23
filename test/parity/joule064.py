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


def bridge(g, left, right):
    """Solve both junction voltages by the explicit 2x2 determinant."""
    a, b, c, d, e = g
    x, y = a+c+e, b+d+e
    det = x*y-e*e
    p = (a*left*y + e*b*right)/det
    q = (b*right*x + e*a*left)/det
    volts = np.array([left-p, right-q, p, q, p-q])
    return volts, volts*g


def local_network():
    t = np.arange(10001)*5e-6
    states = np.empty((7, len(t)))
    state = np.full(7, 300.)
    for start, stop, left, right in [(0, 2505, 2., 6.), (2505, 6205, 8., 6.),
                                       (6205, 10000, 8., 3.)]:
        def rhs(_, y):
            body, b, c, d, e, case, sink = y
            u, i = bridge(1./(1.+5e-5*(y[:5]-298.15)), left, right)
            p = u*i
            q1 = 1.25*(body-case)
            q2 = .5*(body-sink)
            q3 = (sink-case)/3.
            q4 = .5*(b-case)
            q5 = b-sink
            q6 = c-sink
            q7 = .25*(c-b)
            q8 = .5*(d-sink)
            q9 = (d-case)/3.
            q10 = .5*(e-body)
            q11 = e-b
            q12 = .25*(e-d)
            return [(p[0]-q1-q2+q10)/.01, (p[1]-q4-q5+q7+q11)/.01,
                    (p[2]-q6-q7)/.01, (p[3]-q8-q9+q12)/.01,
                    (p[4]-q10-q11-q12)/.01, (q1+q3+q4+q9-.25*(case-293.15))/.02,
                    (q2-q3+q5+q6+q8-.5*(sink-293.15))/.03]
        result = solve_ivp(rhs, (t[start], t[stop]), state, t_eval=t[start:stop+1],
                           method='DOP853', atol=1e-13, rtol=1e-13)
        if not result.success:
            raise RuntimeError(result.message)
        states[:, start:stop+1] = result.y
        state = result.y[:, -1]
    body, b, c, d, e, case, sink = states
    left = np.where(t < t[2505], 2., 8.)
    right = np.where(t < t[6205], 6., 3.)
    u, i = bridge(1./(1.+5e-5*(states[:5]-298.15)), left, right)
    return np.column_stack((t, body, i[0], .25*(case-293.15), case,
                            sink, .5*(sink-293.15), (sink-case)/3., body-sink,
                            u[0], .25*(body-case), b, c, i[1]*1000., i[2],
                            u[1], u[2]*1000., d, e, i[3], i[4], u[3], u[4],
                            i[4]*1000., i[4]))


def energy(data):
    t = data[:, 0]
    u = data[:, [9, 15, 16, 21, 22]].copy()
    i = data[:, [2, 13, 14, 19, 20]].copy()
    u[:, 2] *= 1e-3
    i[:, 1] *= 1e-3
    np.testing.assert_allclose(i[:, 0]-i[:, 2], i[:, 4], rtol=0., atol=1e-7)
    np.testing.assert_allclose(i[:, 3]-i[:, 1], i[:, 4], rtol=0., atol=1e-7)
    np.testing.assert_allclose(u[:, 2]-u[:, 3], u[:, 4], rtol=0., atol=1e-7)
    for channel in [data[:, 23]*1e-3, data[:, 24]]:
        np.testing.assert_allclose(channel, i[:, 4], rtol=0., atol=1e-9)
    left, right = u[:, 0]+u[:, 2], u[:, 1]+u[:, 3]
    np.testing.assert_allclose(left, np.where(t < .012525, 2., 8.), rtol=0., atol=1e-7)
    np.testing.assert_allclose(right, np.where(t < .031025, 6., 3.), rtol=0., atol=1e-7)
    thermal = (data[:, [1, 11, 12, 17, 18, 4, 5]]-300.) @ [.01, .01, .01, .01, .01, .02, .03]
    powers = np.column_stack((left*i[:, 0], right*i[:, 1], np.sum(u*i, axis=1)))
    work = np.diff(t)[:, None]*(powers[:-1]+powers[1:])/2
    # Interpolate measured conductance at each edge, never the power.
    for k in (250, 620):
        g = np.mean(i[k:k+2]/u[k:k+2], axis=0)
        def power_at(l, r):
            v, current = bridge(g, l, r)
            return np.array([l*current[0], r*current[1], np.dot(v, current)])
        work[k] = (t[k+1]-t[k])/4*(powers[k]+power_at(left[k], right[k])
                                   + power_at(left[k+1], right[k+1])+powers[k+1])
    first, second, joule = np.cumsum(work, axis=0).T
    air = data[:, 3]+data[:, 6]
    exchanged = np.cumsum(np.diff(t)*(air[1:]+air[:-1])/2)
    np.testing.assert_allclose(first+second, joule, rtol=0., atol=1e-7)
    return np.column_stack((thermal[1:], exchanged, first, second, joule,
                            thermal[1:]+exchanged-first-second))


def compare(cmd, refs, local):
    slx = EXAMPLES / 'joule064.mdl' if local else refs / 'mfv_joule064.slx'
    data = local_network() if local else loadmat(refs / 'joule064.mat')['MESH064']
    names = ['Temperature', 'Current', 'Loss', 'Case', 'Sink', 'SinkLoss', 'Between', 'Difference']
    names += ['AppliedVoltage', 'Branch', 'Temp2', 'Temp3', 'Current2', 'Current3', 'Voltage2', 'Voltage3']
    names += ['Temp4', 'Temp5', 'Current4', 'Current5', 'Voltage4', 'Voltage5',
              'BridgeMilliAmps', 'BridgeCopy']
    units = ['K', 'A', 'W', 'K', 'K', 'W', 'W', 'K', 'V', 'W', 'K', 'K', 'mA', 'A', 'V', 'mV']
    units += ['K', 'K', 'A', 'A', 'V', 'V', 'mA', 'A']
    tolerances = [1e-12, 1e-4, 1e-6, 1e-4, 1e-4, 1e-4, 1e-4, 1e-4, 1e-4, 1e-6, 1e-4,
                  1e-4, 1e-4, 1e-3, 1e-6, 1e-6, 1e-3]
    tolerances += [1e-4, 1e-4, 1e-6, 1e-6, 1e-6, 1e-6, 1e-3, 1e-6]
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
    # Internal flows cancel. Both electrical commutations are resolved.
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
