"""Cross-check a nonlinear exponential fit and box-constrained linear data against SciPy."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from scipy.io import savemat, loadmat
from scipy.optimize import least_squares

rng = np.random.default_rng(20261215)
records = []
with tempfile.TemporaryDirectory() as work:
    base = Path(work)
    for i in range(12):
        t = np.linspace(0, 3, 25)[:, None]
        matrix = np.hstack([t, np.ones_like(t)])
        if i < 6:
            def model(x):
                return x[0] * np.exp(-x[1] * t)
            expr = 'u(1)*exp(-u(2)*t)'
        else:
            def model(x):
                return matrix @ np.reshape(x, (2, 1))
            expr = 'A*u'
        y = model([1.3 + .3 * i, .6 + .02 * i]) + rng.normal(0, .001, t.shape)
        ref = least_squares(lambda x: (model(x) - y).ravel(), [1., 1.],
                            bounds=([0., 0.], [3., 2.]), gtol=1e-12, ftol=1e-13, xtol=1e-13)
        assert ref.success
        savemat(base / 'in.mat', dict(A=matrix, t=t, y=y))
        script = base / 'fit.m'
        target = base / f'fit{i}.mat'
        script.write_text(f'[p,c,r,flag]=lsqnonlin(@(u) {expr}-y,[1;1],[0;0],[3;2]);',
                          encoding='utf-8')
        subprocess.run([sys.argv[1], 'run', script, '--load', base / 'in.mat',
                        '--save', target], check=True, stdout=subprocess.DEVNULL)
        d = loadmat(target)
        err = float(np.max(np.abs(d['p'].ravel() - ref.x)))
        cost = float(abs(d['c'].item() - 2*ref.cost))
        np.testing.assert_allclose(d['r'], model(d['p'].ravel()) - y, atol=1e-12)
        records.append(dict(index=i, error=err, costError=cost, flag=int(d['flag'].item())))
print(json.dumps(records, indent=2))
assert all(r['error'] < 1e-7 and r['costError'] < 1e-9 for r in records)
