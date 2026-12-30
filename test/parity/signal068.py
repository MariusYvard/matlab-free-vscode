"""Verify section conversions, stability and filtering through the CLI or extracted VSIX."""
import argparse
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy import signal
from scipy.io import loadmat, whosmat

from multirate057 import command, HERE


def local():
    s = np.array([[1, -.75, .125, 1, -.375, .03125], [1, .75, .125, 1, .375, .03125]])
    f = np.array([[.35, -.17, .027, 1, -.47, .12], [1, .27, .052, 1, .24, .17]])
    x = np.array([[1., 2, -3, 4, 0, 2], [2, 3, 4, 5, 6, -1]])
    b, a = signal.sos2tf(s)
    z, p, k = signal.sos2zpk(s)
    c, d = signal.sos2tf(f)
    u, v, g = signal.sos2zpk(f)
    def stable(coeff):
        return np.all(np.abs(np.roots(coeff)) < 1-1e-14)
    def sorted_column(values):
        return np.sort(values)[:, None]
    refs = [
        b, a, 2.5*b, a, 2.5*k, sorted_column(z.real), sorted_column(p.real),
        *signal.zpk2tf(z, p, 2.5*k),
        *signal.zpk2tf([.25+.5j, .25-.5j], [.125+.25j, .125-.25j], 3.),
        *signal.zpk2tf([[.1,.5],[.2,-.3]], [.125,-.375], np.array([1.,2.])),
        stable(a), all(stable(row[3:]) for row in s), stable([1,-1.02]), stable([1,0,1]),
        signal.sosfilt(s, x, axis=0), signal.sosfilt(s, x), signal.sosfilt(s, x+1j*x),
        signal.sosfilt(f.astype('f'), x.astype('f')), signal.sosfilt(f.astype('f'), x.astype('f')),
        signal.sosfilt(f, x.reshape((2,2,3), order='F')),
        signal.sosfilt(f, np.r_[1., np.zeros(63)]), -1.7*c, d, g,
        sorted_column(u.real), sorted_column(u.imag), sorted_column(v.real), sorted_column(v.imag),
    ]
    return {f'r{i:02d}': np.atleast_2d(np.real_if_close(a)) for i, a in enumerate(refs, 1)}


def read(path):
    data = loadmat(path)
    outputs = {}
    for key, shape, kind in whosmat(path):
        if not key.startswith('r'):
            continue
        dtype = {'single':'f', 'double':'d', 'logical':'?'}[kind]
        a = data[key]
        if a.shape != shape:
            raise ValueError(f'{key}: inconsistent MAT dimensions')
        outputs[key] = a.astype(dtype.upper() if np.iscomplexobj(a) else dtype)
    return outputs


def compare(tmp, refs, scipy):
    reference = local() if scipy else read(refs / 'signal068.mat')
    dest = tmp / 'observed.mat'
    subprocess.check_output([*command(tmp), 'run', HERE / 'signal068_cases.m', '--save', dest], timeout=90)
    observed = read(dest)
    if set(observed) != set(reference) or set(observed) != {f'r{i:02d}' for i in range(1,32)}:
        raise ValueError('Missing or extra outputs')
    worst, count = 0., 0
    for key, a in sorted(observed.items()):
        b = reference[key]
        if a.shape != b.shape or a.dtype != b.dtype or not np.isfinite(b).all():
            raise ValueError((key, a.shape, b.shape, a.dtype, b.dtype))
        single = a.dtype.char in 'fF'
        np.testing.assert_allclose(a, b, atol=6e-7 if single else 3e-12,
                                   rtol=2e-6 if single else 2e-11, err_msg=key)
        err = np.max(np.abs(1.*a-1.*b), initial=0.)
        count += a.size
        worst = max(worst, err)
        print(f'{key} {a.shape} {a.dtype} {err:.6g}')
    print(f'signal068: {len(reference)} outputs, {count} values, maximum absolute error {worst:.6g}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true', help='Use SciPy independent reference')
    args = parser.parse_args()
    print('Local SciPy' if args.local else 'MATLAB MAT')
    with tempfile.TemporaryDirectory() as folder:
        compare(Path(folder), args.refs, args.local)
