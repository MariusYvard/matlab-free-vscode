"""Evaluate the same script and compare shape, precision and values."""
import argparse
from pathlib import Path
import tempfile
import subprocess
import numpy as np
from scipy.io import loadmat
from multirate057 import command, HERE, EXAMPLES


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true')
    args = parser.parse_args()
    x = np.arange(1., 65.).reshape(1, -1)
    target = dict(a069=x, b069=-3*x[:, ::2], c069=2*x[:, ::4]+1)
    if not args.local:
        oracle = loadmat(args.refs/'options069.mat', mat_dtype=True)
        for k, expected in target.items():
            np.testing.assert_array_equal(oracle[k], expected, strict=True)
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        dest = root/'options.mat'
        subprocess.check_output([*command(root), 'run', EXAMPLES/'options069.m',
                                 '--save', dest], timeout=120)
        actual = loadmat(dest, mat_dtype=True)
        for k, expected in target.items():
            np.testing.assert_array_equal(actual[k], expected, strict=True)
        print('options069: 112 double values, 3 arrays, zero error')


if __name__ == '__main__':
    main()
