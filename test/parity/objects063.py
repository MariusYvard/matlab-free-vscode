"""Compare object arrays and handles with MATLAB from a local CLI or a trusted packaged worker."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

from multirate057 import command, EXAMPLES, HERE, ROOT


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--mat', type=Path, default=HERE / 'objects063.mat')
    parser.add_argument('--local', action='store_true', help='Use hand-computed results instead of MATLAB')
    args = parser.parse_args()
    expected = dict(initial063=[[16, 29, 15, 55]], args063=[[99, 3, 7, 5, 11, 88]],
                    swapped063=[[11, 5, 5, 11]], changed063=[[11, 5, 7, 3]],
                    final063=[[22, 21, 18, 25]], flags063=[[1, 1, 1, 1]],
                    growth063=[[8, 0, 0, 9, 0, 4, 1]])
    expected = {key: np.asarray(values, dtype=np.bool_ if key == 'flags063' else np.float64)
                for key, values in expected.items()}
    if not args.local:
        reference = loadmat(args.mat, mat_dtype=True)
        for key in expected:
            np.testing.assert_equal(reference[key].dtype, expected[key].dtype, err_msg=key)
            np.testing.assert_array_equal(reference[key], expected[key], err_msg=key)
            expected[key] = reference[key]
    with tempfile.TemporaryDirectory() as path:
        tmp = Path(path)
        cmd = command(tmp)
        dest = tmp / 'result.mat'
        if 'MFV_VSIX' in os.environ:
            subprocess.run(['node', ROOT / 'extension/test/objects061.cjs', tmp, dest, '063'],
                           check=True, timeout=120)
        else:
            subprocess.run([*cmd, 'run', EXAMPLES / 'project063/main063.m', '--save', dest],
                           check=True, timeout=30)
        actual = loadmat(dest, mat_dtype=True)
        for key, values in expected.items():
            np.testing.assert_equal(actual[key].dtype, values.dtype, err_msg=key)
            np.testing.assert_array_equal(actual[key], values, err_msg=key)
    print('33 exact object results matched', 'local expectations' if args.local else 'MATLAB')


if __name__ == '__main__':
    main()
