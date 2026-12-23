"""Compare values, complexity, logical flags, empty shapes and tensor axes."""
from pathlib import Path
import subprocess
import sys
import tempfile
import numpy as np
from scipy import special as s
from scipy.io import loadmat, whosmat
from multirate057 import command

HERE = Path(__file__).parent


def local():
    t = np.array([.125, 1, 10, 50])
    v = np.array([1., 5., 50.])
    w = np.array([1., 50., 1000.])
    z = np.array([1+2j, 2-3j, 3+1j])
    p = [.125, 1, 3, 10, 100]
    grid = np.arange(1., 9.).reshape((2, 2, 2), order='F')
    empty = np.empty((0, 0))
    values = [
        s.betainc(2, 5, [0, .1, .5, .9, 1]),
        s.betaincc([.25, 1, 4], [2, 5, 10], .999),
        s.gammainc(2.5, np.r_[0, t]), s.gammaincc(2.5, t),
        s.gammainc(v, .125)*s.gamma(v+1)*np.exp(.125)/.125**v,
        6*(1+w+w*w/2)/w**3,
        s.iv(0, [0, .5, 4, 25]), s.ive(1.5, [.125, 3, 50, 1000]),
        s.jv(.5, [.125, 1, 4, 9]), s.jve([0, 1, 2.25], z), s.iv(2, z),
        s.digamma(p), s.polygamma(1, p), s.polygamma(3, p),
        s.betainc(.5, .5, grid/10), empty, empty, empty, empty,
        21., 32., [2., 1., 3., 12.], 72.5/21, 40.5/21,
        [True, False, True, True, False, True], [True, False, True, False, False, False],
        [0., 9.], [0., 4.], 21., s.iv([[0], [1], [2]], -2),
        s.polygamma(2, grid), empty, empty]
    return {f'r{i:02d}': np.atleast_2d(x).T if i in (25, 26) else np.atleast_2d(x) for i, x in enumerate(values, 1)}


def read(path):
    data = loadmat(path)
    result = {}
    for key, _, kind in whosmat(path):
        if not key.startswith('r'):
            continue
        a = data[key]
        # MATLAB v7 can store an mxDOUBLE_CLASS payload as
        # miUINT8 for integer-valued or empty matrices. Respect the class
        # without casting away imaginary parts as mat_dtype=True can do.
        assert kind in ('logical', 'double'), (key, kind)
        if kind == 'logical':
            a = a.astype(bool)
        elif not np.iscomplexobj(a):
            a = a.astype(np.float64)
        result[key] = a
    return result


refs = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
reference = local() if '--scipy' in sys.argv else read(refs / 'library064.mat')
with tempfile.TemporaryDirectory() as folder:
    tmp = Path(folder)
    dest = tmp / 'observed.mat'
    subprocess.check_output([*command(tmp), 'run', HERE / 'library064_cases.m', '--save', dest], timeout=90)
    observed = read(dest)
    assert set(observed) == set(reference) == {f'r{i:02d}' for i in range(1, 34)}
    worst, count = 0., 0
    for key, a in sorted(observed.items()):
        b = reference[key]
        assert a.shape == b.shape and a.dtype == b.dtype, (key, a.shape, b.shape, a.dtype, b.dtype)
        assert np.isfinite(a).all() and np.isfinite(b).all()
        np.testing.assert_allclose(a, b, atol=0 if key in ('r02', 'r04') else 3e-12, rtol=3e-12, err_msg=key)
        count += a.size
        if a.size:
            worst = max(worst, np.max(np.abs(a*1. - b)))
    print(f'library064: 33 outputs, {count} values, maximum absolute error {worst:.6g}')
