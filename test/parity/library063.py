"""Independent SciPy smoke or MATLAB R2025b references, with shapes and logical masks."""
from pathlib import Path
import subprocess
import sys
import tempfile
import numpy as np
from scipy import special, linalg
from scipy.io import loadmat
from multirate057 import command

HERE = Path(__file__).parent


def local():
    grid = np.arange(1., 9.).reshape((2, 2, 2), order='F')
    t = [-5, 0, .25, 1, 10]
    v = [0, .25, .75, .999]
    values = [
        0., .5, special.erfcx(1), special.jv(1, 2), linalg.pascal(3), special.ellipk(.5),
        .5, 2 + np.sqrt(2), 3, 1, 1/3, 1/3, [0, 1], [0, 1],
        [[True], [True], [False]], [[True], [False], [False]], [0, 1, 0, 1, 4],
        2-1/3, -3+1/3, .5, special.gamma([-2.5, .125, 1, 8]), special.erf(t),
        special.erfc(t), special.erfcx([-2, 0, 1, 7, 28, 100]),
        special.betaln([.5, 1, 5, 100], [2, 3, 6, 80]),
        special.yv(2, [.25, .5, 1, 9]), special.jv(3, [0, .25, .5, 1, 9]),
        linalg.hilbert(4), linalg.pascal(5, 'lower', exact=False)*(-1)**np.arange(5),
        special.ellipk(v), special.ellipe(v), special.gamma(grid), 1/grid, 17, -4]
    return {f'r{i:02d}': np.atleast_2d(x).astype(bool if i in (15, 16) else float)
            for i, x in enumerate(values, 1)}


refs = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
reference = local() if '--scipy' in sys.argv else loadmat(refs / 'library063.mat', mat_dtype=True)
with tempfile.TemporaryDirectory() as folder:
    tmp = Path(folder)
    dest = tmp / 'observed.mat'
    subprocess.check_output([*command(tmp), 'run', HERE / 'library063_cases.m', '--save', dest], timeout=90)
    observed = loadmat(dest, mat_dtype=True)
    total = 0
    worst = 0.
    keys = {f'r{i:02d}' for i in range(1, 36)}
    assert keys == {k for k in reference if k.startswith('r')} == {k for k in observed if k.startswith('r')}
    for k in sorted(keys):
        a, b = observed[k], reference[k]
        assert a.shape == b.shape, (k, a.shape, b.shape)
        assert a.dtype == b.dtype, (k, a.dtype, b.dtype)
        assert np.isfinite(a).all() and np.isfinite(b).all(), k
        np.testing.assert_allclose(a, b, atol=2e-12, rtol=2e-12, err_msg=k)
        total += a.size
        worst = max(worst, np.max(np.abs(a.astype(float)-b)))
    print(f'library063: 35 outputs, {total} values, maximum absolute error {worst:.6g}')
