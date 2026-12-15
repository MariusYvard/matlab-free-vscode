"""Verify the standalone Rust CLI against SciPy on sparse tridiagonal systems."""
from pathlib import Path
import json
import subprocess
import sys
from tempfile import TemporaryDirectory

import numpy as np
from scipy.io import savemat, loadmat
from scipy.sparse import diags
from scipy.sparse.linalg import spsolve


def check(cli, folder, n):
    off = -np.ones(n - 1)
    a = diags([off, np.full(n, 4.), off], [-1, 0, 1], format='csc')
    b = np.column_stack([np.ones(n), np.sin(np.arange(n))])
    src = folder / 'system.mat'
    case = folder / 'case.m'
    dst = folder / f'{n}.mat'
    savemat(src, dict(A=a, B=b), do_compression=True)
    case.write_text(r"""X=A\B;
[x,flag,relres,it]=pcg(A,B(:,2),1e-10,100);
""", encoding='utf-8')
    subprocess.run([cli, 'run', case, '--load', src, '--save', dst],
                   check=True, stdout=subprocess.DEVNULL, timeout=30)
    got = loadmat(dst, variable_names=['X', 'x', 'flag', 'relres', 'it'])
    exact = spsolve(a, b)
    np.testing.assert_allclose(got['X'], exact, rtol=1e-10, atol=1e-12)
    rel = np.linalg.norm(a @ got['x'] - b[:, [1]]) / np.linalg.norm(b[:, 1])
    np.testing.assert_allclose(rel, got['relres'].item(), atol=1e-14)
    if not rel <= 1e-10 or got['flag'].item() != 0:
        raise ValueError(f'pcg did not converge for n={n}')
    return dict(n=n, nnz=int(a.nnz), directMaxError=float(np.max(abs(got['X'] - exact))),
                pcgRelative=float(rel), iterations=int(got['it'].item()))


if __name__ == '__main__':
    default = Path(__file__).resolve().parents[1] / 'core/target/release/mfv-core'
    with TemporaryDirectory() as tmp:
        exe = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else default
        print(json.dumps([check(exe, Path(tmp), n) for n in (8, 1000, 25000)], indent=2))
