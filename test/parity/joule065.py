"""Run both physical networks as one untouched model, including shared commands."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.integrate import solve_ivp
from scipy.io import loadmat

import joule064
from multirate057 import command, EXAMPLES, HERE

NAMES = ('Temperature Current Loss Case Sink SinkLoss Between Difference AppliedVoltage '
         'Branch Temp2 Temp3 Current2 Current3 Voltage2 Voltage3 Temp4 Temp5 Current4 Current5 '
         'Voltage4 Voltage5 BridgeMilliAmps BridgeCopy UpperK LowerK PlateK SeriesA UpperV '
         'LowerMV EscapeMW').split()
UNITS = ('K A W K K W W K V W K K mA A V mV K K A A V V mA A K K K A V mV mW').split()
TOL = {'s': 1e-12, 'K': 1e-4, 'W': 1e-4, 'mW': 1e-1, 'A': 1e-6,
       'mA': 1e-3, 'V': 1e-6, 'mV': 1e-3}


def local_networks():
    """Independent DOP853 reference for two series resistors on a common plate."""
    bridge = joule064.local_network()
    t = bridge[:, 0]
    state = np.full(3, 300.)
    values = np.empty((len(t), 3))
    for start, stop, v in [(0, 2505, 2.), (2505, 10000, 8.)]:
        def rhs(_, y):
            a, b, plate = y
            r = 1. + 5e-5*(y[:2]-298.15)
            pa, pb = r*(v/r.sum())**2
            qa, qb = a-plate, (b-plate)/2
            return [(pa-qa)/.01, (pb-qb)/.01, (qa+qb-(plate-293.15)/4)/.02]
        result = solve_ivp(rhs, (t[start], t[stop]), state, t_eval=t[start:stop+1],
                           method='DOP853', atol=1e-13, rtol=1e-13)
        if not result.success:
            raise RuntimeError(result.message)
        values[start:stop+1] = result.y.T
        state = result.y[:, -1]
    ra, rb = 1. + 5e-5*(values[:, :2].T-298.15)
    current = np.where(t < t[2505], 2., 8.)/(ra+rb)
    return np.column_stack((bridge, values, current, ra*current, rb*current*1000,
                            (values[:, 2]-293.15)*250.))


def energy(data):
    """Integrate electrical work with separate limits at the shared step."""
    first = joule064.energy(data[:, :25])
    t = data[:, 0]
    a, b, plate, current, va, mv, mw = data[:, 25:].T
    vb, loss = mv*1e-3, mw*1e-3
    source = va+vb
    np.testing.assert_allclose(source, data[:, 9]+data[:, 16]*1e-3, rtol=0., atol=1e-7)
    np.testing.assert_allclose(loss, (plate-293.15)/4, rtol=0., atol=1e-7)
    np.testing.assert_allclose(va/current, 1.+5e-5*(a-298.15), rtol=0., atol=1e-7)
    np.testing.assert_allclose(vb/current, 1.+5e-5*(b-298.15), rtol=0., atol=1e-7)
    g = np.column_stack((va, vb))*current[:, None]/source[:, None]**2
    p = g*source[:, None]**2
    work = np.diff(t)[:, None]*(p[:-1]+p[1:])/2
    k = 250
    midpoint = (g[k]+g[k+1])/2
    work[k] = (t[k+1]-t[k])/4*(p[k]+midpoint*(source[k]**2+source[k+1]**2)+p[k+1])
    wa, wb = np.cumsum(work, axis=0).T
    stored = (data[1:, 25:28]-300.) @ [.01, .01, .02]
    lost = np.cumsum(np.diff(t)*(loss[:-1]+loss[1:])/2)
    return np.column_stack((first, wa, wb, stored, lost, stored+lost-wa-wb))


def compare(cmd, refs, local):
    slx = EXAMPLES / 'joule065.mdl' if local else refs / 'mfv_joule065.slx'
    data = local_networks() if local else loadmat(refs / 'joule065.mat')['DUAL065']
    if data.shape != (10001, 32) or not np.isfinite(data).all():
        raise ValueError(f'Unexpected reference for {slx}')
    np.testing.assert_allclose(data[:, 0], np.arange(10001)*5e-6, rtol=0., atol=1e-12)
    out = json.loads(subprocess.check_output([*cmd, 'simulate', slx, '0.05', '0.00005'], timeout=90))
    channels = out['traces']
    if [c['scope'] for c in channels] != NAMES or out['states'] != 10:
        raise ValueError(f'Unexpected channels or states in {slx}')
    if sorted(n['states'] for n in out['networks']) != [3, 7]:
        raise ValueError('Unexpected physical partition')
    for channel, unit in zip(channels, UNITS, strict=True):
        if not channel['source'].endswith(f'({unit})'):
            raise ValueError(f'Unexpected units for {channel["scope"]}')
    actual = np.column_stack([out['time']] + [c['values'] for c in channels])
    expected = data[::10]
    if actual.shape != expected.shape or not np.isfinite(actual).all():
        raise ValueError(f'Invalid response for {slx}')
    for i, (name, unit) in enumerate(zip(['time', *NAMES], ['s', *UNITS], strict=True)):
        diff = abs(actual[:, i] - expected[:, i])
        print(f'{slx.name} {name} max error {diff.max():.7g} {unit} at {actual[diff.argmax(), 0]:.6g} s')
        np.testing.assert_allclose(actual[:, i], expected[:, i], rtol=0., atol=TOL[unit],
                                   err_msg=f'{slx} {name}')
    observed, reference = energy(actual), energy(expected)
    np.testing.assert_allclose(observed, reference, rtol=0., atol=3.2e-6)
    residual = np.abs(observed[:, [5, 10]]).max()
    np.testing.assert_allclose(residual, 0., rtol=0., atol=3.2e-6)
    print(f'{slx.name} energy residual max {residual:.7g} J, '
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
