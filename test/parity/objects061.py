"""Compare scalar class results with MATLAB from a local CLI or a trusted packaged worker."""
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
    parser.add_argument('--mat', type=Path, default=HERE / 'objects061.mat')
    parser.add_argument('--local', action='store_true', help='Use hand-computed results instead of MATLAB')
    args = parser.parse_args()
    expected = dict(values061=[[12, 20, 60, 10, 10, 32]], operators061=[[-10, 36, 80, 42, 2]],
                    flags061=[[1, 1, 0, 1]])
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
            subprocess.run(['node', ROOT / 'extension/test/objects061.cjs', tmp, dest],
                           check=True, timeout=60)
        else:
            subprocess.run([*cmd, 'run', EXAMPLES / 'project061/main061.m', '--save', dest],
                           check=True, timeout=30)
        actual = loadmat(dest)
        for key, values in expected.items():
            np.testing.assert_array_equal(actual[key], values, err_msg=key)
    print('15 exact object results matched', 'local expectations' if args.local else 'MATLAB')


if __name__ == '__main__':
    main()
