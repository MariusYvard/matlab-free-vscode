"""Compare a Windows or CI timings directory with the archived MATLAB answer files."""
import json
from pathlib import Path
import sys

import numpy as np
from scipy.io import loadmat


def verify(work, reference):
    results = json.loads((work / 'timings.json').read_text(encoding='utf-8'))
    assert len(results['cases']) == 16
    checked = 0
    for key, case in results['cases'].items():
        expected = loadmat(reference / f'matlab-{key}.mat', variable_names=['answer'])['answer']
        assert expected.size == case['count'] and np.isfinite(expected).all(), key
        for mode in ('rust', 'vsix', 'native', 'auto'):
            if key == 'simulation':
                path = work / f'{mode}-simulation.json'
                actual = np.asarray(json.loads(path.read_text(encoding='utf-8')))[:, None]
            else:
                actual = loadmat(work / f'{mode}-{key}.mat', variable_names=['answer'])['answer']
            assert expected.shape == actual.shape and np.isfinite(actual).all(), (mode, key)
            np.testing.assert_allclose(actual, expected, rtol=2e-7, atol=2e-9, err_msg=f'{mode}/{key}')
        checked += expected.size
    print('MATLAB reference arrays verified', checked, 'values per engine')


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('Usage: python test/perf/verify056.py WORK REFERENCE')
    verify(Path(sys.argv[1]), Path(sys.argv[2]))
