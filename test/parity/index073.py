"""Compare array operations and deterministic uniform streams, including one twist."""
import argparse
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

from multirate057 import command, HERE


def independent():
    offsets = np.arange(24).reshape((4,6), order='F')
    first = np.random.RandomState(5489)
    second = np.random.RandomState(17)
    return {
        'I073': offsets%2+1, 'J073': (offsets//2)%3+1, 'K073': offsets//6+1,
        'P073': offsets+1, 'R073': np.array([[2,-1,-1],[-1,4,-1]]),
        'S073': np.arange(1,4)[:,None]+np.arange(3,7),
        'T073': first.rand(15).reshape((3,5), order='F'),
        'U073': np.floor(10*first.rand(14)).reshape((2,7),order='F')+1,
        'V073': second.rand(357).reshape((17,21),order='F'),
        'W073': np.floor(20*second.rand(12)).reshape((3,4),order='F')-7,
    }


def compare(cmd, refs, local, folder):
    path = folder/'result-index073.mat'
    subprocess.run([*cmd,'run',HERE/'index073.m','--save',path],stdout=subprocess.DEVNULL,
                   check=True,timeout=80)
    actual = loadmat(path)
    expected = independent()
    oracle = expected if local else loadmat(refs/'index073.mat')
    for key, sample in expected.items():
        np.testing.assert_array_equal(actual[key], sample, err_msg=key)
        np.testing.assert_array_equal(actual[key], oracle[key], err_msg=key)
    print('index073', sum(x.size for x in expected.values()),
          'values exact, 2 seeds, 2 uniform distributions, 4 array operations')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        compare(command(Path(folder)),args.refs,args.local,Path(folder))
