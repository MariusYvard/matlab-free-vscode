"""Exercise the same route through the CLI, portable VSIX and native VSIX."""
import argparse
from pathlib import Path
import tempfile
import json
import subprocess

import numpy as np
from scipy.integrate import solve_ivp
from scipy.io import loadmat

import joule064
import joule065
from multirate057 import command, HERE, EXAMPLES


def sampled():
    times = np.arange(33)/8.
    signals = 2*np.where(times[:, None] < [.5, 1, 1.5, 2], [-2, 1, 0, 4], [3, -1, 2, 1])-1
    prev = np.vstack([np.zeros(4), signals[:-1]])
    return np.column_stack((times, prev @ [2, -1, 3, -2], signals.sum(axis=1),
                            signals.prod(axis=1), signals.max(axis=1),
                            signals[:, :2].sum(axis=1), signals[:, 2:].sum(axis=1), signals != prev))


def thermal():
    """Independent junction elimination by hand and DOP853 by segment."""
    bridge = joule064.local_network()
    grid = bridge[:, 0]

    def junctions(a, b, p):
        # 2*u - v/2 = a + p/2 and 7*v/4 - u/2 = b + p/4
        return (7*a + 2*b + 4*p)/13., (2*a + 8*b + 3*p)/13.

    def rhs(_, y):
        a, b, p = y
        u, v = junctions(a, b, p)
        r = 1. + 5e-5*(y[:2]-298.15)
        pa, pb = r*(voltage/r.sum())**2
        qa, qb = a-p, (b-p)/2
        return [(pa-qa-a+u)/.01, (pb-qb-b+v)/.01,
                (qa+qb+(u-p)/2+(v-p)/4-(p-293.15)/4)/.02]
    state = np.full(3, 300.)
    values = np.empty((len(grid), 3))
    for start, stop, voltage in [(0, 2505, 2.), (2505, 10000, 8.)]:
        res = solve_ivp(rhs, (grid[start], grid[stop]), state, t_eval=grid[start:stop+1],
                        method='DOP853', atol=1e-13, rtol=1e-13)
        if not res.success:
            raise RuntimeError(res.message)
        values[start:stop+1] = res.y.T
        state = res.y[:, -1]
    ra, rb = 1. + 5e-5*(values[:, :2].T-298.15)
    current = np.where(grid < grid[2505], 2., 8.)/(ra+rb)
    u, v = junctions(*values.T)
    return np.column_stack((bridge, values, current, ra*current, rb*current*1000,
                            (values[:, 2]-293.15)*250., u-273.15, v*1.8-459.67, (u-v)*1000))


def run(cmd, slx, stop, step, names):
    response = json.loads(subprocess.check_output([*cmd, 'simulate', slx, stop, step], timeout=120))
    outputs = {t['scope']: t['values'] for t in response['traces']}
    if set(outputs) != set(names) or len(response['traces']) != len(names):
        raise ValueError(f'Unexpected outputs in {slx}')
    actual = np.column_stack([response['time'], *[outputs[key] for key in names]])
    if not np.isfinite(actual).all():
        raise ValueError(f'Non-finite response for {slx}')
    return actual, response


def compare(cmd, refs, local):
    vectors = EXAMPLES/'sim066.mdl' if local else refs/'mfv_sim066.slx'
    network = EXAMPLES/'thermal_sim066.mdl' if local else refs/'mfv_thermal_sim066.slx'
    sampled_ref = sampled() if local else loadmat(refs/'sim066.mat')['VECTORS066']
    thermal_ref = thermal() if local else loadmat(refs/'thermal_sim066.mat')['THERMAL066']
    if sampled_ref.shape != (33, 11) or thermal_ref.shape != (10001, 35):
        raise ValueError('Reference shape mismatch')
    if not np.isfinite(sampled_ref).all() or not np.isfinite(thermal_ref).all():
        raise ValueError('Non-finite reference')
    data, _ = run(cmd, vectors, '4', '0.125', [f'Y{i}' for i in range(1, 11)])
    np.testing.assert_array_equal(data, sampled_ref)
    print(f'{vectors.name}: {data.size} exact values including time')
    # The local MDL exercises a millikelvin extension. R2025b requires kelvin.
    to_kelvin = 1e-3 if local else 1.
    names = [*joule065.NAMES, 'JunctionC', 'JunctionF', 'SpreadMK' if local else 'SpreadK']
    actual, out = run(cmd, network, '0.05', '0.00005', names)
    if actual.shape != (1001, 35) or out['states'] != 10 or sorted(n['states'] for n in out['networks']) != [3, 7]:
        raise ValueError('Unexpected states, partition or grid')
    expected = thermal_ref[::10]
    atol = [joule065.TOL[u] for u in ['s', *joule065.UNITS]] + [1e-4, 1.8e-4, 2e-4/to_kelvin]
    for i, label in enumerate(['time', *names]):
        diff = abs(actual[:, i]-expected[:, i]).max()
        print(f'{network.name} {label}: maximum absolute difference {diff:.7g}')
        np.testing.assert_allclose(actual[:, i], expected[:, i], atol=atol[i], rtol=0., err_msg=label)
    a, b, p = actual[:, 25:28].T
    u, v = actual[:, 32]+273.15, (actual[:, 33]+459.67)/1.8
    for residual in [a-u+(v-u)/2+(p-u)/2, b-v+(u-v)/2+(p-v)/4, u-v-actual[:, 34]*to_kelvin]:
        np.testing.assert_allclose(residual, 0., rtol=0., atol=1e-9)
    obs, ref = joule065.energy(actual[:, :32]), joule065.energy(expected[:, :32])
    np.testing.assert_allclose(obs, ref, rtol=0., atol=3.2e-6)
    np.testing.assert_allclose(obs[:, [5, 10]], 0., rtol=0., atol=3.2e-6)
    print(f'{network.name}: {actual.size} values including time, {obs.size} energy values, '
          f'peak residual {abs(obs[:, [5, 10]]).max():.7g} J, peak difference {abs(obs-ref).max():.7g} J')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true', help='Use MDL with NumPy and DOP853 only')
    args = parser.parse_args()
    print('Local MDL and SciPy' if args.local else 'Simulink and Simscape SLX with MAT references')
    with tempfile.TemporaryDirectory() as folder:
        compare(command(Path(folder)), args.refs, args.local)
