"""Verify the writer independently of MATLAB Free. No sparse-to-dense operation."""
from pathlib import Path

import h5py
import numpy as np

root = Path(__file__).parent
checked = 0
for source in ['data057', 'arrays057', 'empty059']:
    with h5py.File(root / (source + '.mat'), 'r') as f:
        for key, matrix in f.items():
            if 'MATLAB_sparse' not in matrix.attrs:
                continue
            with h5py.File(root / 'sparse059' / (key + '.mat'), 'r') as g:
                assert list(g.keys()) == [key]
                copy = g[key]
                assert copy.attrs['MATLAB_sparse'] == matrix.attrs['MATLAB_sparse']
                assert copy.attrs['MATLAB_class'] == matrix.attrs['MATLAB_class']
                assert set(copy.keys()) == set(matrix.keys())
                for field in matrix.keys():
                    assert copy[field].dtype == matrix[field].dtype
                    np.testing.assert_array_equal(copy[field][:], matrix[field][:])
                if key == 'L057':
                    assert copy.attrs['MATLAB_int_decode'] == 1
                print(key, int(copy.attrs['MATLAB_sparse']), len(copy['jc']) - 1, int(copy['jc'][-1]))
                checked += 1
assert checked == 8
