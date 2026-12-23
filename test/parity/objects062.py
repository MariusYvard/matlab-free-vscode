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
    parser.add_argument('--mat', type=Path, default=HERE / 'objects062.mat')
    parser.add_argument('--local', action='store_true', help='Use hand-computed results instead of MATLAB')
    args = parser.parse_args()
    expected = dict(values062=[[3, 7, 5, 11]], copies062=[[3, 13, 5, 3]],
                    summary062=[[3, 7, 26, 24, 3, 1, 19]], handles062=[[15, 15, 15, 22, 15]],
                    identity062=[[1, 1, 1, 1]], valid062=[[0, 0, 1, 0]])
    if not args.local:
        reference = loadmat(args.mat)
        for key in expected:
            np.testing.assert_array_equal(reference[key], expected[key], err_msg=key)
            expected[key] = reference[key]
    with tempfile.TemporaryDirectory() as path:
        tmp = Path(path)
        cmd = command(tmp)
        dest = tmp / 'result.mat'
        if 'MFV_VSIX' in os.environ:
            subprocess.run(['node', ROOT / 'extension/test/objects061.cjs', tmp, dest, '062'],
                           check=True, timeout=60)
        else:
            subprocess.run([*cmd, 'run', EXAMPLES / 'project062/main062.m', '--save', dest],
                           check=True, timeout=30)
        actual = loadmat(dest)
        for key, values in expected.items():
            np.testing.assert_array_equal(actual[key], values, err_msg=key)
    print('28 exact object results matched', 'local expectations' if args.local else 'MATLAB')


if __name__ == '__main__':
    main()
