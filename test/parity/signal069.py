"""Compare dimension-wise signal operations and distributions to MATLAB or SciPy."""
import argparse
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy import integrate, stats

from multirate057 import command, HERE
from signal068 import read


def local():
    t = np.arange(1., 385.)
    y = t.reshape((8, 12, 4), order='F')
    z = (t + 1j*t[::-1]**2).reshape(y.shape, order='F')
    g = [1., .5, .5, -1., -1.25, -1.5, -2., -3.]
    h = [0., .125, .25, 1.]
    a = np.array([[1., 2., -1.], [0., 3., 4.]])
    b = np.array([[1., 0., 1.], [0., 1., 1.]])
    x = np.array([0., .25, 1., 2., 4., 20.])
    s = np.array([1., 2., 1., .5, 3., 2.])
    c = np.array([-1+.25j, .5-1j, 3+.125j])

    def integral(values, axis=0, **kwargs):
        result = integrate.trapezoid(values, axis=axis, **kwargs)
        return np.expand_dims(result, axis) if axis < 2 else result

    def scan(values, axis=0, **kwargs):
        return integrate.cumulative_trapezoid(values, axis=axis, initial=0., **kwargs)

    refs = [
        integral(y), integral(y, 1), integral(z, 2, x=h), integral(z, x=g),
        scan(y), scan(z.astype('F'), 1), scan(z, 2, x=h), scan(z, x=g),
        integral(a, 1, dx=.125), scan(a, dx=-.25), integral(a), integral(a, 1),
        integral(np.array([[1., 2., 3.]])), scan(np.array([[1.], [2.], [3.]]), 1),
        integral(b, 1), scan(b),
        np.diff(z, axis=0), np.diff(y, n=2, axis=1), np.diff(z, n=2, axis=2),
        np.sqrt(np.mean(abs(z)**2, axis=2)),
        np.sqrt(np.mean(y.astype('f')**2, axis=0, keepdims=True)),
        stats.weibull_min.pdf(x, 1), stats.weibull_min.pdf(x, 1, scale=2).astype('f'),
        stats.weibull_min.cdf(x, 1, scale=s), stats.weibull_min.sf(x, 1, scale=2),
        stats.norm.pdf(c), stats.norm.pdf(c, loc=2), stats.norm.pdf(c, loc=.5*c),
        stats.norm.pdf(b), stats.norm.cdf(b, loc=2),
        stats.rayleigh.pdf(b, scale=2), stats.rayleigh.cdf(b, scale=2),
        stats.t.pdf(b, 2), stats.t.cdf(b, 2), stats.chi2.pdf(b, 2), stats.chi2.cdf(b, 2),
        stats.poisson.pmf(b, 2), stats.poisson.cdf(b, 2),
        stats.expon.pdf(b, scale=2), stats.expon.cdf(b, scale=2),
        stats.weibull_min.pdf(b, 1, scale=2), stats.weibull_min.cdf(b, 1, scale=2),
    ]
    refs.append((np.arange(24).reshape((2, 3, 4), order="F") != 0).astype(float))
    return {f'r{i:02d}': np.atleast_2d(np.real_if_close(a)) for i, a in enumerate(refs, 1)}


def compare(tmp, refs, scipy):
    expected = local() if scipy else read(refs / 'signal069.mat')
    dest = tmp / 'observed.mat'
    subprocess.run([*command(tmp), 'run', HERE / 'signal069_cases.m', '--save', dest],
                   check=True, timeout=90, stdout=subprocess.DEVNULL)
    observed = read(dest)
    if set(expected) != set(observed) or set(observed) != {f'r{i:02d}' for i in range(1, 44)}:
        raise ValueError('Missing or extra outputs')
    worst, count = 0., 0
    for key, a in sorted(observed.items()):
        b = expected[key]
        if a.shape != b.shape or a.dtype != b.dtype or not np.isfinite(b).all():
            raise ValueError((key, a.shape, b.shape, a.dtype, b.dtype))
        single = a.dtype.char in 'fF'
        np.testing.assert_allclose(a, b, atol=6e-7 if single else 3e-12,
                                   rtol=2e-6 if single else 2e-11, err_msg=key)
        err = np.max(np.abs(a-b), initial=0.)
        worst = max(worst, err)
        count += a.size
        print(f'{key} {a.shape} {a.dtype} {err:.6g}')
    print(f'signal069: {len(expected)} outputs, {count} values, maximum absolute error {worst:.6g}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true', help='Use independent SciPy reference')
    args = parser.parse_args()
    print('Local SciPy' if args.local else 'MATLAB MAT')
    with tempfile.TemporaryDirectory() as folder:
        compare(Path(folder), args.refs, args.local)
