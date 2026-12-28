"""Strict MATLAB parity on Statistics and Signal Toolbox expressions."""
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from scipy import signal, stats
from scipy.io import loadmat, whosmat

from multirate057 import command

HERE = Path(__file__).resolve().parent


def local():
    grid = np.arange(1., 25.).reshape((2, 3, 4), order='F')
    x = np.array([1., 2., 3., 6., 11.])
    y = np.array([[1., 2., 3.], [4., 7., 11.]])
    z = np.array([-3., 1., 2., 7.])
    q = np.array([1., 3., 8., 3., 2., 1., 4., 1., 3.])
    w = np.array([0., .5, 1., .5, 0.])
    d = np.array([0., .2, 1., 2*np.pi, 4*np.pi])
    laws = [
        stats.binom(12, .3), stats.poisson(3.5), stats.nbinom(2.5, .4),
        stats.geom(.3, loc=-1), stats.randint(1, 9), stats.uniform(-2, 7),
        stats.weibull_min(1.5, scale=2), stats.rayleigh(scale=2),
        stats.gumbel_l(1, 2), stats.f(3, 8)]
    values = []
    for i, law in enumerate(laws):
        v = [0, 1, 4, 9] if i < 5 else [.1, .5, 2., 4.]
        values.extend([law.pmf(v) if i < 5 else law.pdf(v), law.sf(v), law.ppf([.025, .37, .95])])

    # Independent reference, direct weighted polynomial fits per window.
    weighted = []
    for i in range(len(q)):
        start = min(max(i-2, 0), len(q)-5)
        coef = np.polyfit(np.arange(5.), q[start:start+5], 2, w=np.sqrt([1, 2, 3, 2, 1]))
        weighted.append(np.polyval(coef, i-start))
    values.extend([
        stats.binom.cdf(2, [8, 12, 16], .2), stats.poisson.sf([25, 30, 35], 3),
        stats.weibull_min.cdf([-2, 0, 1, np.inf], 2, scale=3),
        stats.geom.pmf([1, 2, 3], .5), np.ones(3, dtype='f'),
        stats.rayleigh.ppf([0, .5, 1]), stats.f.cdf([.01, .1, 1, 10], 5, 7),
        stats.gumbel_l.cdf([-1, 0, 1]), stats.binom.pmf(np.arange(4), 3, 1),
        stats.poisson.pmf(np.arange(4), 1),
        np.ptp(y, axis=0), np.mean(np.abs(x-x.mean())), stats.median_abs_deviation(x),
        np.diff(np.quantile(x, [.25, .75], method='hazen')), stats.gmean(x), stats.hmean(x),
        stats.moment(x, order=4), stats.skew(x), stats.skew(x, bias=False),
        stats.kurtosis(x, fisher=False), stats.kurtosis(x, fisher=False, bias=False),
        stats.zscore(y, axis=1, ddof=1), stats.zscore(y), stats.moment(grid, order=2, axis=2),
        stats.median_abs_deviation(y.ravel()), np.ptp(y, axis=1, keepdims=True),
        np.linalg.norm([1+2j, 2-3j, 3+4j]), np.linalg.norm(grid, axis=1, keepdims=True),
        np.max(np.abs(z))/np.sqrt(np.mean(z**2)), np.ptp(y, axis=1, keepdims=True),
        w.size*np.dot(w, w)/w.sum()**2, 8000*np.dot(w, w)/w.sum()**2,
        np.mean(np.cos(d[:, None]*np.arange(-1.5, 2.)), axis=1),
        signal.gausspulse(np.array([-.001, 0., .0005, .001]), 1000, .5, -6),
        signal.gausspulse('cutoff', 1200, .7, -6, -50),
        np.convolve([1., 2., 3., 4.], [1., -1., 2.]).reshape(2, 3).sum(axis=0),
        np.convolve([1., 2., 3.], [1., 2.])[:, None],
        signal.windows.chebwin(9, 65)[:, None], signal.windows.chebwin(12, 80)[:, None],
        signal.savgol_filter(q, 5, 2), weighted, grid.reshape(2, 12, order='F')])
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
reference = local() if '--scipy' in sys.argv else read(refs / 'toolbox065.mat')
with tempfile.TemporaryDirectory() as folder:
    tmp = Path(folder)
    dest = tmp / 'observed.mat'
    subprocess.check_output([*command(tmp), 'run', HERE / 'toolbox065_cases.m', '--save', dest], timeout=90)
    observed = read(dest)
    assert set(observed) == set(reference) == {f'r{i:02d}' for i in range(1, 73)}
    worst, count = 0., 0
    for key, a in sorted(observed.items()):
        b = reference[key]
        assert a.shape == b.shape and a.dtype == b.dtype, (key, a.shape, b.shape, a.dtype, b.dtype)
        single = a.dtype.char in 'fF'
        np.testing.assert_allclose(a, b, atol=0 if key == 'r32' else 3e-12,
                                   rtol=2e-6 if single else 2e-11, equal_nan=True, err_msg=key)
        count += a.size
        mask = np.isfinite(b)
        err = np.max(np.abs(a[mask]-b[mask]), initial=0.)
        worst = max(worst, err)
        print(f'{key} {a.shape} {a.dtype} {err:.6g}')
    print(f'toolbox065: 72 outputs, {count} values, maximum absolute error {worst:.6g}')
