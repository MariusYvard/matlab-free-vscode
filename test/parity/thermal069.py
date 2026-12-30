"""Verify switched thermal injections and transfers against Simscape or SciPy."""
import argparse
from pathlib import Path
import tempfile

import numpy as np
from scipy.integrate import solve_ivp
from scipy.io import loadmat
from scipy.optimize import root

import joule064
import joule065
import thermal068
from multirate057 import command, HERE, EXAMPLES
from sim066 import run


VOLTAGE_EDGE = .012525
HEAT_EDGE = .027525


def balances(nodes, temperatures, heat):
    residuals = thermal068.balances(nodes, temperatures)
    residuals[2] += heat
    return residuals


def junctions(y, heat):
    result = root(balances, y, args=(y, heat), method='hybr', tol=1e-12)
    if not np.isfinite(result.x).all() or np.max(np.abs(result.fun)) > 1e-10:
        raise ArithmeticError(result.message)
    return result.x


def independent():
    bridge = joule064.local_network()[::10]
    time = bridge[:, 0]
    state = np.full(3, 300.)
    values = np.empty((len(time), 3))

    def rhs(_, y, voltage, heat):
        a, b, plate = y
        u, v, shield = junctions(y, heat)
        r = 1. + 5e-5*(y[:2]-298.15)
        pa, pb = r*(voltage/r.sum())**2
        qa, qb = a-plate, (b-plate)/2
        to_plate = (u-plate)/2 + (v-plate)/4 + 2e-9*(shield**4 - plate**4)
        return [(pa-qa-a+u-heat)/.01, (pb-qb-b+v+heat)/.01,
                (qa+qb+to_plate-(plate-293.15)/4+.25)/.02]

    for start, stop, voltage, heat in [(0., VOLTAGE_EDGE, 2., 3.),
                                       (VOLTAGE_EDGE, HEAT_EDGE, 8., 3.),
                                       (HEAT_EDGE, time[-1], 8., -1.7)]:
        result = solve_ivp(rhs, (start, stop), state, args=(voltage, heat), dense_output=True,
                           method='DOP853', atol=1e-13, rtol=1e-13)
        if not result.success:
            raise RuntimeError(result.message)
        mask = (time >= start) & (time <= stop)
        values[mask] = result.sol(time[mask]).T
        state = result.y[:, -1]
    ra, rb = 1. + 5e-5*(values[:, :2].T-298.15)
    current = np.where(time < VOLTAGE_EDGE, 2., 8.)/(ra+rb)
    demand = np.where(time < HEAT_EDGE, 3., -1.7)
    u, v, w = np.array([junctions(y, q) for y, q in zip(values, demand, strict=True)]).T
    return np.column_stack((bridge, values, current, ra*current, rb*current*1000,
                            (values[:, 2]-293.15)*250., u-273.15, v*1.8-459.67,
                            (u-v)*1000, w, 4e-9*(u**4-w**4), demand, demand*1000,
                            np.full_like(time, .25)))


def energy(data):
    work = joule065.energy(data[:, :32])
    time = data[1:, 0]
    before = np.minimum(time, HEAT_EDGE)
    # Integrate each source using the exact event time, even off the sample grid.
    def integral(column):
        return before*data[0, column]+(time-before)*data[-1, column]
    external = integral(37)
    internal = integral(38)*1e-3
    bias = integral(39)
    work[:, 10] -= external+bias
    return np.column_stack((work, external, internal, bias))


def compare(cmd, refs, local):
    if local:
        model = EXAMPLES/'thermal069.mdl'
        expected = independent()
    else:
        model = refs/'mfv_thermal069.slx'
        dense = loadmat(refs/'thermal069.mat')['THERMAL069']
        if dense.shape != (10001, 40) or not np.isfinite(dense).all():
            raise ValueError('Invalid THERMAL069 reference')
        expected = dense[::10]
    names = [*joule065.NAMES, 'JunctionC', 'JunctionF', 'SpreadMK' if local else 'SpreadK',
             'ShieldK', 'IncidentW', 'DriveW', 'TransferMW', 'BiasW']
    actual, out = run(cmd, model, '0.05', '0.00005', names)
    if (expected.shape != (1001, 40) or actual.shape != expected.shape or
            not np.isfinite(expected).all() or out['states'] != 10 or
            sorted(n['states'] for n in out['networks']) != [3, 7]):
        raise ValueError('Unexpected states, partition or grid')
    factor = .001 if local else 1.
    atol = [joule065.TOL[u] for u in ['s', *joule065.UNITS]]
    atol += [1e-4, 1.8e-4, 2e-4/factor, 1e-4, 1e-4, 1e-9, 1e-6, 1e-9]
    for i, label in enumerate(['time', *names]):
        diff = abs(actual[:, i]-expected[:, i]).max()
        print(f'{model.name} {label}: maximum absolute difference {diff:.7g}')
        np.testing.assert_allclose(actual[:, i], expected[:, i], atol=atol[i], rtol=0., err_msg=label)
    u, v, w = actual[:, 32]+273.15, (actual[:, 33]+459.67)/1.8, actual[:, 35]
    residuals = balances((u, v, w), actual[:, 25:28].T, actual[:, 37])
    np.testing.assert_allclose(residuals, 0., rtol=0., atol=1e-9)
    np.testing.assert_allclose(u-v, actual[:, 34]*factor, rtol=0., atol=1e-9)
    np.testing.assert_allclose(actual[:, 36], 4e-9*(u**4-w**4), rtol=0., atol=1e-9)
    drive = np.where(actual[:, 0] < HEAT_EDGE, 3., -1.7)
    np.testing.assert_allclose(actual[:, 37], drive, rtol=0., atol=1e-9)
    np.testing.assert_allclose(actual[:, 38], drive*1000, rtol=0., atol=1e-6)
    np.testing.assert_allclose(actual[:, 39], .25, rtol=0., atol=1e-9)
    obs, ref = energy(actual), energy(expected)
    np.testing.assert_allclose(obs, ref, rtol=0., atol=3.2e-6)
    np.testing.assert_allclose(obs[:, [5, 10]], 0., rtol=0., atol=3.2e-6)
    print(f'{model.name}: {actual.size} values including time, {obs.size} energy values, '
          f'{residuals.size} balances, peak junction residual {abs(residuals).max():.7g} W, '
          f'peak energy residual {abs(obs[:, [5, 10]]).max():.7g} J, '
          f'peak energy difference {abs(obs-ref).max():.7g} J')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true', help='Use MDL with SciPy only')
    args = parser.parse_args()
    print('Local MDL / SciPy' if args.local else 'Simscape SLX / MATLAB MAT')
    with tempfile.TemporaryDirectory() as folder:
        compare(command(Path(folder)), args.refs, args.local)
