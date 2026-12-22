"""Compare interrupted clocks and electrical and electrothermal diagrams with MATLAB."""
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


def numpy_response(pg, ph, sign, schedule=None, reference=False):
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
    states, samples, log = [], [], []
    held = np.zeros(2)
    enabled = np.ones(3, dtype=bool)
    counts = np.zeros(3)
    schedule = schedule or {}
    for ms in sorted(set(k*10) | set(schedule)):
        j = ms // 10
        grid = ms % 10 == 0
        periodic = grid & np.array([j % 3 == pg, j % 4 == ph, not reference or j % 5 == 2])
        action = np.zeros(3)
        if ms in schedule:
            action[:len(schedule[ms])] = schedule[ms]
        enabled[action == -2] = False
        enabled[action == 2] = True
        hits = enabled & ((periodic & (action != -1)) | (action == 1))
        counts += hits
        g, h, acquire = hits
        if acquire:
            held = r[j]
        mat = np.eye(5)
        rhs = y.copy()
        if grid:
            states.append(x.copy())
            log.append(counts.copy())
            counts.fill(0)
        if g:
            rhs[:3] = cg @ x[:2] + dg @ held
            mat[:3, 3:] = -sign * dg
        if h:
            rhs[3:] = ch @ x[2:]
            mat[3:, :3] = -dh
        y = np.linalg.solve(mat, rhs)
        if grid:
            samples.append(y)
        if g:
            x[:2] = ag @ x[:2] + held + sign*y[3:]
        if h:
            x[2:] = .125*x[2:] + bh @ y[:3]
    result = np.array(samples)[:, :3], k[:, None]*.01, np.array(states), np.array(samples)[:, 3:]
    return (*result, np.array(log)) if reference else result


def thermal(pulse):
    """Scalar TR-BDF2 stability factors on the symmetric and antisymmetric modes."""
    gamma = 2 - np.sqrt(2)
    modes = np.array([0., 2.])
    previous = power = work = loss = 0.
    rows = []
    edges = range(35, 2001, 100) if pulse else [355]
    for ms in sorted(set(range(0, 2001, 10)) | set(edges)):
        dt = (ms - previous) / 1000
        previous = ms
        z = -dt*np.array([1., 3.])
        factor = (1 + (1-gamma)*z) / (1 - gamma*z/2)**2
        target = power / np.array([2., 6.])
        old_mean = modes[0]
        modes = target + (modes-target)*factor
        m, d = modes
        loss += dt*(old_mean+m)
        work += dt*power
        on = ms >= 35 and (ms-35) % 200 < 100 if pulse else ms < 355
        power = 20.*on
        if ms % 10 == 0:
            rows.append([ms/1000, 300+m+d, 300+m-d, power, 2*m, 0, 0, work, loss,
                         2*m, 2*m+loss-work, 2*d])
    return np.array(rows)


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
    interruptions = {5:(0,0,1), 15:(-2,0,0), 40:(0,1,1), 70:(2,-2,0), 85:(0,0,-2),
                     130:(0,2,0), 140:(1,1,0), 170:(0,0,2), 220:(-1,0,-1), 275:(1,0,1),
                     278:(1,1,0), 310:(-2,-2,-2), 410:(2,2,2), 2400:(1,1,1)}
    for name, result in zip('YTXVN', numpy_response(1, 2, -1, interruptions, True), strict=True):
        data[name + '059'] = result
    data['CUT059'] = thermal(False)
    data['PULSE059'] = thermal(True)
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
        clocks = tmp / 'clocks.mat'
        subprocess.check_output([*cmd, 'run', EXAMPLES / 'clocks059.m', '--save', clocks], timeout=30)
        actual.update(loadmat(clocks))
        count = 0
        for network in ['RLC057', 'RC058', 'RL058', 'CUT059', 'PULSE059']:
            result = json.loads(subprocess.check_output(
                [*cmd, 'simulate', EXAMPLES / (network.lower()+'.mdl'), '2', '0.01'], timeout=30))
            traces = result['traces']
            width, scope = (12, 'Bilan électrothermique') if network.endswith('059') else (8, 'Bilan électrique')
            if len(traces) != width-1 or traces[2]['scope'] != scope:
                raise ValueError(f'Missing energy balance in {network}')
            actual[network] = np.column_stack([result['time']] + [t['values'] for t in traces])
            count += check(expected, actual, network, (201, width))
        for letter, width in zip('YTXVPQSW', [3, 1, 4, 2] * 2, strict=True):
            count += check(expected, actual, letter + '057', (241, width))
        for letter, width in zip('YTXV', [3, 1, 4, 2], strict=True):
            count += check(expected, actual, letter + '058', (241, width))
        for letter, width in zip('YTXVN', [3, 1, 4, 2, 3], strict=True):
            count += check(expected, actual, letter + '059', (241, width))
        print(f'Multirate, RLC and Joule: 22 arrays, {count} checked values')


if __name__ == '__main__':
    main()
