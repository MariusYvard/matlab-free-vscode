"""Compare both phase schedules and a constrained RLC diagram with MATLAB."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

import numpy as np
from scipy.io import loadmat

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
EXAMPLES = ROOT / 'examples'


def command(tmp):
    if 'MFV_VSIX' not in os.environ:
        return [os.environ.get('MFV_CLI', ROOT / 'core/target/release/mfv-core')]
    names = ['worker.js', 'mfv_core.wasm']
    if os.environ.get('MFV_EXPECT') in ('native', 'auto'):
        names.append('mfv-worker.exe' if os.name == 'nt' else 'mfv-worker')
    with zipfile.ZipFile(os.environ['MFV_VSIX']) as package:
        for name in names:
            dest = tmp / name
            dest.write_bytes(package.read('extension/out/' + name))
            if name.startswith('mfv-worker'):
                dest.chmod(0o700)
    return ['node', HERE / 'worker.cjs', tmp / 'worker.js']


def check(expected, actual, name, shape):
    a, b = expected[name], actual[name]
    if a.shape != shape or b.shape != shape or not np.isfinite(a).all() or not np.isfinite(b).all():
        raise ValueError(f'{name} invalid or non-finite: {a.shape}, {b.shape}, expected {shape}')
    np.testing.assert_allclose(b, a, rtol=2e-10, atol=2e-11, err_msg=name)
    print(f'{name} {a.size} values, maximum absolute error {np.abs(a-b).max():.6g}')
    return a.size


def numpy_response(pg, ph, sign, schedule=None):
    """Local offline check of the full 5-by-5 system used by MATLAB."""
    k = np.arange(241)
    r = np.c_[np.sin(.03*k), np.cos(.05*k)]
    x = np.array([1., -2., .5, -.25])
    ag = np.array([[.45, .1], [-.05, .3]])
    cg = np.array([[1., 0], [0, 1.], [1, -1]])
    dg = np.array([[.2, 0], [0, .1], [.1, -.2]])
    bh = np.array([[.2, 0, .2], [0, .25, -.125]])
    ch = np.array([[0, .5], [.25, 0]])
    dh = np.array([[.5, 0, .25], [.1, .25, .1]])
    y = np.zeros(5)
    states, samples = [], []
    schedule = schedule or {}
    for ms in sorted(set(k*10) | set(schedule)):
        j = ms // 10
        grid = ms % 10 == 0
        a, b = schedule.get(ms, (0, 0))
        g = a == 1 if a else grid and j % 3 == pg
        h = b == 1 if b else grid and j % 4 == ph
        mat = np.eye(5)
        rhs = y.copy()
        if grid:
            states.append(x.copy())
        if g:
            rhs[:3] = cg @ x[:2] + dg @ r[j]
            mat[:3, 3:] = -sign * dg
        if h:
            rhs[3:] = ch @ x[2:]
            mat[3:, :3] = -dh
        y = np.linalg.solve(mat, rhs)
        if grid:
            samples.append(y)
        if g:
            x[:2] = ag @ x[:2] + r[j] + sign*y[3:]
        if h:
            x[2:] = .125*x[2:] + bh @ y[:3]
    return np.array(samples)[:, :3], k[:, None]*.01, np.array(states), np.array(samples)[:, 3:]


def switched(rc, grid):
    rows = []
    x = 1. if rc else -1.
    loss = work = previous = 0.
    for t in grid:
        dt = t - previous
        u = 4. if t <= .035 else -2.
        pair = np.array([x, (x + dt*u)/(1 + 2*dt)])
        x = pair[1]
        currents = (u - pair)/2 if rc else pair
        losses = 2*currents**2 + (.5*pair**2 if rc else 0.)
        loss += dt * losses.mean()
        work += dt * u * currents.mean()
        electric, magnetic = (.25*x*x, 0.) if rc else (0., .5*x*x)
        residual = electric + magnetic - (.25 if rc else .5) + loss - work
        if t != .035:
            rows.append([t, u-1.5*currents[1], currents[1], electric, magnetic, loss, work, residual])
        previous = t
    return np.array(rows)


def numpy_reference():
    responses = (*numpy_response(1, 2, -1), *numpy_response(2, 1, 1))
    data = {k + '057': x for k, x in zip('YTXVPQSW', responses, strict=True)}
    grid = np.sort(np.r_[np.arange(201)*.01, .035])
    x = np.zeros(2)
    loss, work = 0., 0.
    rows = [np.zeros(8)]
    for a, b in zip(grid, grid[1:]):
        dt = b-a
        u = 4.*(a >= .035)
        previous = x[1]
        x = np.linalg.solve(np.eye(2) - dt*np.array([[0., 1.], [-2., -2.]]), x + [0, dt*u])
        q, i = x
        loss += dt*(previous**2 + i**2)
        work += .5*dt*u*(previous + i)
        if b != .035:
            rows.append([b, 2*q, i, q*q, .5*i*i, loss, work, q*q + .5*i*i + loss - work])
    data['RLC057'] = np.array(rows)
    schedule = {5:(1,0), 7:(0,1), 10:(-1,0), 35:(1,1), 60:(0,-1),
                100:(1,1), 190:(-1,1), 615:(0,1), 2400:(1,1)}
    for name, result in zip('YTXV', numpy_response(1, 2, -1, schedule), strict=True):
        data[name + '058'] = result
    data['RC058'] = switched(True, grid)
    data['RL058'] = switched(False, grid)
    return data


def main():
    if sys.argv[1:] == ['--numpy']:
        print('Local NumPy reference only')
        expected = numpy_reference()
    else:
        refs = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
        print('MATLAB reference:', refs / 'multirate057.mat')
        expected = loadmat(refs / 'multirate057.mat')
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        cmd = command(tmp)
        dest = tmp / 'observed.mat'
        subprocess.check_output([*cmd, 'run', EXAMPLES / 'multirate057.m', '--save', dest], timeout=30)
        actual = loadmat(dest)
        extra = tmp / 'events.mat'
        subprocess.check_output([*cmd, 'run', EXAMPLES / 'events058.m', '--save', extra], timeout=30)
        actual.update(loadmat(extra))
        count = 0
        for network in ['RLC057', 'RC058', 'RL058']:
            result = json.loads(subprocess.check_output(
                [*cmd, 'simulate', EXAMPLES / (network.lower()+'.mdl'), '2', '0.01'], timeout=30))
            traces = result['traces']
            if len(traces) != 7 or traces[2]['scope'] != 'Bilan électrique':
                raise ValueError('Missing electrical energy balance')
            actual[network] = np.column_stack([result['time']] + [t['values'] for t in traces])
            count += check(expected, actual, network, (201, 8))
        for letter, width in zip('YTXVPQSW', [3, 1, 4, 2] * 2, strict=True):
            count += check(expected, actual, letter + '057', (241, width))
        for letter, width in zip('YTXV', [3, 1, 4, 2], strict=True):
            count += check(expected, actual, letter + '058', (241, width))
        print(f'Multirate and RLC: 15 arrays, {count} checked values')


if __name__ == '__main__':
    main()
