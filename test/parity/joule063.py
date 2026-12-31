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


def electrical(body, b, common, left, right):
    g1, g2, g3 = [1./(1.+5e-5*(temp-298.15)) for temp in (body, b, common)]
    mid = (left*g1 + right*g2)/(g1+g2+g3)
    return (left-mid)*g1, (right-mid)*g2, mid*g3, mid


def local_network(stacked=False, alternating=False):
    """Eliminate the common potential analytically and integrate five masses."""
    t = np.arange(10001)*5e-6
    states = np.empty((5, len(t)))
    state = np.full(5, 300.)
    for start, stop, left, right in [(0, 2505, 2., 6.), (2505, 6205, 8., 6.),
                                       (6205, 10000, 8., 3.)]:
        def rhs(time, y, left=left, right=right):
            if alternating:
                left = 2. + np.sin(time * 80.)
            if stacked:
                right += left
            body, case, sink, b, common = y
            i1, i2, i3, mid = electrical(body, b, common, left, right)
            q1 = 1.25*(body-case)
            q2 = .5*(body-sink)
            q3 = (sink-case)/3.
            q4 = .5*(b-case)
            q5 = b-sink
            q6 = common-sink
            q7 = .25*(common-b)
            return [((left-mid)*i1-q1-q2)/.01, (q1+q3+q4-.25*(case-293.15))/.02,
                    (q2-q3+q5+q6-.5*(sink-293.15))/.03,
                    ((right-mid)*i2-q4-q5+q7)/.01, (mid*i3-q6-q7)/.01]
        result = solve_ivp(rhs, (t[start], t[stop]), state, t_eval=t[start:stop+1],
                           method='DOP853', atol=1e-13, rtol=1e-13)
        if not result.success:
            raise RuntimeError(result.message)
        states[:, start:stop+1] = result.y
        state = result.y[:, -1]
    body, case, sink, b, common = states
    left = 2. + np.sin(t * 80.) if alternating else np.where(t < t[2505], 2., 8.)
    right = np.where(t < t[6205], 6., 3.)
    if stacked:
        right += left
    i1, i2, i3, mid = electrical(body, b, common, left, right)
    return np.column_stack((t, body, i1, .25*(case-293.15), case,
                            sink, .5*(sink-293.15), (sink-case)/3., body-sink,
                            left-mid, .25*(body-case), b, common, i2*1000., i3,
                            right-mid, mid*1000.))


def energy(data, stacked=False, alternating=False):
    t, body, i1, loss, case, sink, fins, _, _, u1, _, b, common, ma, i3, u2, mv = data.T
    i2, mid = ma*1e-3, mv*1e-3
    np.testing.assert_allclose(i1+i2, i3, rtol=0., atol=1e-7)
    left, right = u1+mid, u2+mid
    expected = 2. + np.sin(t * 80.) if alternating else np.where(t < .012525, 2., 8.)
    np.testing.assert_allclose(left, expected, rtol=0., atol=1e-7)
    np.testing.assert_allclose(right-left if stacked else right, np.where(t < .031025, 6., 3.), rtol=0., atol=1e-7)
    thermal = .01*(body+b+common-900.) + .02*(case-300.) + .03*(sink-300.)
    def source_power(l, r, a, b):
        return (l*(a+b), (r-l)*b) if stacked else (l*a, r*b)
    powers = np.column_stack((*source_power(left, right, i1, i2), u1*i1+u2*i2+mid*i3))
    work = np.diff(t)[:, None]*(powers[:-1]+powers[1:])/2
    # Both steps occur halfway between observations. Recover conductances
    # from measured V and I and interpolate them at the edge, never the power.
    for k in ((620,) if alternating else (250, 620)):
        g1, g2, g3 = [np.mean(i[k:k+2]/u[k:k+2])
                      for i, u in [(i1, u1), (i2, u2), (i3, mid)]]
        def power_at(l, r):
            v = (l*g1+r*g2)/(g1+g2+g3)
            return np.array([*source_power(l, r, (l-v)*g1, (r-v)*g2),
                             (l-v)**2*g1+(r-v)**2*g2+v*v*g3])
        def edge(j):
            l = 2. + np.sin(80. * .031025) if alternating else left[j]
            r = right[j] + (l - left[j]) if stacked else right[j]
            return power_at(l, r)
        work[k] = (t[k+1]-t[k])/4*(powers[k]+edge(k)+edge(k+1)+powers[k+1])
    first, second, joule = np.cumsum(work, axis=0).T
    exchanged = np.cumsum(np.diff(t)*(loss[:-1]+loss[1:]+fins[:-1]+fins[1:])/2)
    np.testing.assert_allclose(first+second, joule, rtol=0., atol=1e-7)
    return np.column_stack((thermal[1:], exchanged, first, second, joule,
                            thermal[1:]+exchanged-first-second))


def compare(cmd, refs, local, stacked=False, alternating=False):
    tag = "071" if alternating else "070" if stacked else "063"
    slx = EXAMPLES / f'joule{tag}.mdl' if local else refs / f'mfv_joule{tag}.slx'
    data = local_network(stacked, alternating) if local else loadmat(refs / f'joule{tag}.mat')[f'MESH{tag}']
    names = ['Temperature', 'Current', 'Loss', 'Case', 'Sink', 'SinkLoss', 'Between', 'Difference']
    names += ['AppliedVoltage', 'Branch', 'Temp2', 'Temp3', 'Current2', 'Current3', 'Voltage2', 'Voltage3']
    units = ['K', 'A', 'W', 'K', 'K', 'W', 'W', 'K', 'V', 'W', 'K', 'K', 'mA', 'A', 'V', 'mV']
    tolerances = [1e-12, 1e-4, 1e-6, 1e-4, 1e-4, 1e-4, 1e-4, 1e-4, 1e-4, 1e-6, 1e-4,
                  1e-4, 1e-4, 1e-3, 1e-6, 1e-6, 1e-3]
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
    observed, reference = energy(actual, stacked, alternating), energy(expected, stacked, alternating)
    # Internal flows cancel. Both electrical commutations are resolved.
    np.testing.assert_allclose(observed, reference, rtol=0., atol=3.2e-6)
    np.testing.assert_allclose(observed[:, -1], 0., rtol=0., atol=3.2e-6)
    print(f'{slx.name} energy residual max {abs(observed[:, -1]).max():.7g} J, '
          f'max energy difference {abs(observed-reference).max():.7g} J')
    return actual.size, observed.size


def main(stacked=False, alternating=False):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--scipy', action='store_true', help='Local MDL and DOP853 only')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        count, energies = compare(command(Path(folder)), args.refs, args.scipy, stacked, alternating)
    source = 'Local MDL and SciPy' if args.scipy else 'Instrumented Simscape SLX'
    print(f'{source}: {count} compared values, {energies} derived energy values')


if __name__ == '__main__':
    main()
