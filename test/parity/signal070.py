"""Compare dimension-wise signal operations and distributions to MATLAB or SciPy."""
import argparse
from pathlib import Path
import subprocess
import tempfile

import numpy as np

from multirate057 import command, HERE
from signal068 import read


def local():
    a = np.arange(1.,25.).reshape((2,3,4), order='F')
    b = np.arange(1.,9.).reshape((2,1,4), order='F')
    z = a + .125j
    c = np.array([.25+.125j,.5-.25j,1.5+.5j])
    refs = [
        b + np.arange(1.,4.)[None,:,None], b * (a-.5j), abs(z), z.astype('F')+1,
        (z.conj()*a).sum(axis=2), z.std(axis=1,ddof=1,keepdims=True),
        z.var(axis=0,keepdims=True), a.astype('f').var(axis=2),
        np.diag(np.array([1.,2.,3.],dtype='f'),k=-2),
        np.array([[3.],[7.]]), np.array([[1.],[3.],[4.]]),
        np.array([1.,2.,3.,4.]),np.array([-1j,1.,1j,2.]),np.spacing([.75,1.,4.]),
        np.arccosh(c), np.arcsinh(c), np.arctanh(c),np.arctan(1/c),
        1/np.cos(c), np.expm1(c), np.exp(-c/2)/2, -np.expm1(-c/2),
        c/4*np.exp(-c*c/8), -np.expm1(-c*c/8), np.exp(-c/2)/2, -np.expm1(-c/2)
    ]
    return {f'r{i:02d}': np.atleast_2d(np.real_if_close(a)) for i, a in enumerate(refs, 1)}


def compare(tmp, refs, scipy):
    expected = local() if scipy else read(refs / 'signal070.mat')
    dest = tmp / 'observed.mat'
    subprocess.run([*command(tmp), 'run', HERE / 'signal070_cases.m', '--save', dest],
                   check=True, timeout=90, stdout=subprocess.DEVNULL)
    observed = read(dest)
    if set(expected) != set(observed) or set(observed) != {f'r{i:02d}' for i in range(1, 27)}:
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
    print(f'signal070: {len(expected)} outputs, {count} values, maximum absolute error {worst:.6g}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true', help='Use independent SciPy reference')
    args = parser.parse_args()
    print('Local SciPy' if args.local else 'MATLAB MAT')
    with tempfile.TemporaryDirectory() as folder:
        compare(Path(folder), args.refs, args.local)
