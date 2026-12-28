"""Typed numerical parity, including complex, nonfinite and empty arrays."""
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from scipy import linalg, special as s, stats
from scipy.io import loadmat, whosmat

from multirate057 import command

HERE = Path(__file__).resolve().parent


def pascal(n):
    p = linalg.pascal(n, 'lower', exact=False) * (-1.)**np.arange(n)
    return (-1.)**(n-1) * np.fliplr(p.T)


def local():
    grid = np.arange(1., 9.).reshape((2, 2, 2), order='F')
    t = np.array([.25, 1., 4.])
    x = np.array([-2., -1., -.5])
    z = np.array([-2., 0., 3.])
    y = np.array([.1, .5, .9])
    p = np.array([.001, .5, .999])
    # MATLAB keeps a zero imaginary plane on the negative axis.
    q = (np.exp(-x)*(1+x+x*x/2)).astype(complex)
    scale = 6*np.exp(x)/x**3
    ln = stats.lognorm(2, scale=np.e)
    empty = np.empty((0, 0))
    values = [
        pascal(3), pascal(4), pascal(6).astype('f'), np.array([1/3, 1e-8, 16777217], 'f'),
        float(np.float32(1/7)), np.array([1+2j, 2-3j], 'F'), grid.astype('f'),
        s.polygamma(1, t).astype('f'), 1-q, q, (1-q)*scale, q*scale,
        s.betainc(2, 3, y.astype('f')).astype('f'),
        s.ive(-.5, t), s.jv(-1.5, t), s.yve(.5, t), s.yv(2, x+0j),
        s.kv(1, [.01, .1, 1, 10]), s.kve([0, .5, 1.5, 3], 1000),
        s.hankel1(2, t), s.hankel2e(.5, t),
        s.betaincinv(2, 5, p), s.betainccinv(.5, 3, [1e-10, .1, .9]),
        s.gammaincinv(2, p), s.gammainccinv(.5, [1e-12, .1, .9]),
        s.erfinv([-.95, -.001, 0, .5, .9]), s.erfcinv([1e-30, .01, 1, 1.5, 1.99]),
        stats.norm.pdf(z), stats.norm.cdf(z, 1, 2), stats.norm.sf([3, 6, 9]),
        stats.norm.ppf(p, 2, 3), ln.pdf(t), ln.sf(t), ln.ppf(p),
        stats.expon.pdf(z, scale=2), stats.expon.sf(t, scale=2), stats.expon.ppf(p, scale=2),
        stats.chi2.pdf(t, 3), stats.chi2.sf(t, 3), stats.chi2.ppf(p, 3),
        stats.t.pdf(z, 7), stats.t.sf(z, 7), stats.t.ppf(p, 7),
        stats.gamma.pdf(t, 3, scale=2), stats.gamma.sf(t, 3, scale=2), stats.gamma.ppf(p, 3, scale=2),
        stats.beta.pdf(y, 2, 3), stats.beta.sf(y, 2, 3), stats.beta.ppf(p, 2, 3),
        empty, empty, stats.norm.cdf(grid), [np.inf, -np.inf, np.nan], [-np.inf, np.inf, np.nan],
        s.jv(.5, x+0j), s.iv(1.5, x+0j), (x+0j)**1.5*s.hyp1f1(1.5, 2.5, -x)/s.gamma(2.5),
        stats.norm.pdf(1, [[0], [1], [2]], 2), np.arange(1, 4, dtype='f')/3, np.empty((1, 0))]
    return {f'r{i:02d}': np.atleast_2d(v) for i, v in enumerate(values, 1)}


def read(path):
    data = loadmat(path)
    result = {}
    for key, shape, kind in whosmat(path):
        if not key.startswith('r'):
            continue
        assert kind in ('single', 'double'), (key, kind)
        dtype = 'f' if kind == 'single' else 'd'
        a = data[key]
        assert a.shape == shape
        result[key] = a.astype(dtype.upper() if np.iscomplexobj(a) else dtype)
    return result


refs = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
reference = local() if '--scipy' in sys.argv else read(refs / 'library065.mat')
with tempfile.TemporaryDirectory() as folder:
    tmp = Path(folder)
    dest = tmp / 'observed.mat'
    subprocess.check_output([*command(tmp), 'run', HERE / 'library065_cases.m', '--save', dest], timeout=90)
    observed = read(dest)
    assert set(observed) == set(reference) == {f'r{i:02d}' for i in range(1, 61)}
    worst, count = 0., 0
    for key, a in sorted(observed.items()):
        b = reference[key]
        assert a.shape == b.shape and a.dtype == b.dtype, (key, a.shape, b.shape, a.dtype, b.dtype)
        single = a.dtype.char in 'fF'
        np.testing.assert_allclose(a, b, atol=0 if key == 'r30' else 3e-12,
                                   rtol=2e-6 if single else 2e-11, equal_nan=True, err_msg=key)
        count += a.size
        mask = np.isfinite(b)
        err = np.max(np.abs(a[mask]-b[mask]), initial=0.)
        worst = max(worst, err)
        print(f'{key} {a.shape} {a.dtype} {err:.6g}')
    print(f'library065: 60 outputs, {count} values, maximum absolute error {worst:.6g}')
