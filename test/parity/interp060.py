"""Compare interp1 results from a trusted CLI or VSIX with MATLAB or local SciPy."""
import argparse
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

from multirate057 import command, EXAMPLES, HERE


def scipy_reference():
    from scipy.interpolate import Akima1DInterpolator, CubicSpline, PchipInterpolator, interp1d

    x = np.array([-2., -.25, 1., 1.2, 3., 7.])
    y = np.array([2., -1., -1., 4., 0., 1.])
    w = np.array([-1., 3., 0., 0., 1., -3.])
    channels = np.column_stack((y, w))
    q = np.arange(89) / 8 - 3
    queries = np.arange(1.5, 6)
    indices = np.arange(1., 7.)
    pchip = PchipInterpolator(x, channels)(q)
    spline = CubicSpline(x, channels)(q)
    result = {
        'pchip060': pchip,
        'spline060': spline,
        'makima060': Akima1DInterpolator(x, channels, method='makima', extrapolate=True)(q),
        'complex060': (pchip[:, 0] + 1j*pchip[:, 1])[None, :],
        'backward060': np.where((q < x[0]) | (q > x[-1]), -42, spline[:, 0])[None, :],
        'linear060': interp1d(x, y, fill_value='extrapolate')(q)[None, :],
        'implicit060': np.interp(queries, indices, y)[None, :],
        'column060': PchipInterpolator(indices, y)(queries)[:, None],
        'matrix060': CubicSpline(x, y)([[-3, -.5, 0], [1.1, 2, 8]]),
        'quadratic060': (q**2 + q + 1)[None, :],
    }
    for mode in ('nearest', 'previous', 'next'):
        kind = 'nearest-up' if mode == 'nearest' else mode
        result[mode+'060'] = interp1d(x, y, kind=kind, fill_value=-1, bounds_error=False)(q)[None, :]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--scipy', action='store_true', help='Use SciPy instead of MATLAB')
    parser.add_argument('--mat', type=Path, default=HERE / 'interp060.mat')
    args = parser.parse_args()
    print('Local SciPy only' if args.scipy else f'MATLAB: {args.mat}')
    expected = scipy_reference() if args.scipy else loadmat(args.mat)
    keys = [name for name in expected if not name.startswith('__')]
    if len(keys) != 13:
        raise ValueError(f'Expected 13 independent references, got {keys}')
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        dest = tmp / 'result.mat'
        subprocess.run([*command(tmp), 'run', EXAMPLES / 'interpolation060.m', '--save', dest],
                       check=True, timeout=30, stdout=subprocess.DEVNULL)
        actual = loadmat(dest, variable_names=keys)
    count = 0
    worst = 0.
    for key in keys:
        a, b = expected[key], actual[key]
        if a.shape != b.shape or not a.size or not np.isfinite(a).all() or not np.isfinite(b).all():
            raise ValueError(f'{key}: nonfinite or shape mismatch {a.shape}, {b.shape}')
        np.testing.assert_allclose(b, a, rtol=2e-11, atol=2e-12, err_msg=key)
        error = float(np.max(np.abs(b-a)))
        print(f'{key:15s} {a.size} values, maximum absolute error {error:.6g}')
        count += a.size
        worst = max(worst, error)
    print(f'interp1: {len(keys)} arrays matched, {count} values, maximum absolute error {worst:.6g}')


if __name__ == '__main__':
    main()
