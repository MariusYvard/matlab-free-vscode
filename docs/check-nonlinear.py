"""Check fsolve against known roots, in row and column orientation."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from scipy.io import savemat, loadmat

rng = np.random.default_rng(20261215)
records = []
with tempfile.TemporaryDirectory() as work:
    base = Path(work)
    for size in (1, 2, 4, 8, 16, 32):
        for row in (False, True):
            truth = rng.uniform(-1, 1, (size, 1))
            A = np.eye(size) * 3 + rng.normal(0, .1, (size, size))
            b = A @ truth + np.sin(truth)
            expected = truth.T if row else truth
            savemat(base / 'in.mat', dict(A=A, b=b, x0=expected * .6))
            expr = "A*x.'+sin(x.')-b" if row else "A*x+sin(x)-b"
            script = base / 'solve.m'
            target = base / f'out{size}{row}.mat'
            script.write_text(f"[root,residual,flag]=fsolve(@(x) {expr},x0);", encoding='utf-8')
            subprocess.run([sys.argv[1], 'run', script, '--load', base / 'in.mat',
                            '--save', target], check=True, stdout=subprocess.DEVNULL)
            d = loadmat(target)
            assert d['root'].shape == expected.shape and d['flag'].item() == 1
            error = np.max(np.abs(d['root'] - expected))
            assert error < 1e-9 and np.max(np.abs(d['residual'])) <= 1e-10
            records.append(dict(row=row, n=size, error=float(error)))
print(json.dumps(records, indent=2))
