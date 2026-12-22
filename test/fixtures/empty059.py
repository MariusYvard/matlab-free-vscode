"""Sparse groups with a zero dimension, generated with h5py."""
from pathlib import Path

import h5py
import numpy as np

target = Path(__file__).with_suffix('.mat')
with h5py.File(target, 'x', userblock_size=512, libver='earliest') as f:
    for key, rows, cols in [('noRows', 0, 3), ('noCols', 4, 0), ('empty059', 0, 0)]:
        group = f.create_group(key)
        group.attrs['MATLAB_class'] = np.bytes_('double')
        group.attrs['MATLAB_sparse'] = np.uint64(rows)
        group.create_dataset('jc', data=np.zeros(cols + 1, dtype='u8'))
with target.open('r+b') as out:
    out.write(b'MATLAB 7.3 MAT-file')
    out.seek(124)
    out.write(bytes([0, 2]) + b'IM')
