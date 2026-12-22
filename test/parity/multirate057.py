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


def numpy_response(pg, ph, sign):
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
    for j in k:
        g, h = j % 3 == pg, j % 4 == ph
        mat = np.eye(5)
        rhs = y.copy()
        states.append(x.copy())
        if g:
            rhs[:3] = cg @ x[:2] + dg @ r[j]
            mat[:3, 3:] = -sign * dg
        if h:
            rhs[3:] = ch @ x[2:]
            mat[3:, :3] = -dh
        y = np.linalg.solve(mat, rhs)
        samples.append(y)
        if g:
            x[:2] = ag @ x[:2] + r[j] + sign*y[3:]
        if h:
            x[2:] = .125*x[2:] + bh @ y[:3]
    return np.array(samples)[:, :3], k[:, None]*.01, np.array(states), np.array(samples)[:, 3:]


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
        result = json.loads(subprocess.check_output(
            [*cmd, 'simulate', EXAMPLES / 'rlc057.mdl', '2', '0.01'], timeout=30))
        traces = result['traces']
        if len(traces) != 7 or traces[2]['scope'] != 'Bilan électrique':
            raise ValueError('Missing electrical energy balance')
        actual['RLC057'] = np.column_stack([result['time']] + [t['values'] for t in traces])
        count = check(expected, actual, 'RLC057', (201, 8))
        for letter, width in zip('YTXVPQSW', [3, 1, 4, 2] * 2, strict=True):
            count += check(expected, actual, letter + '057', (241, width))
        print(f'Multirate and RLC: 9 arrays, {count} checked values')


if __name__ == '__main__':
    main()
