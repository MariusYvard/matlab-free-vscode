"""Root structure array and zero sparse matrix. No MATLAB installation needed."""
from pathlib import Path

import h5py
import numpy as np

target = Path(__file__).with_suffix('.mat')
with h5py.File(target, 'x', userblock_size=512, libver='earliest') as f:
    refs = f.create_group('#refs#')
    x = refs.create_dataset('x', data=np.arange(6, dtype='f8').reshape((3, 2)))
    x.attrs['MATLAB_class'] = np.bytes_('double')
    y = refs.create_dataset('y', data=np.array([[7]], dtype='f4'))
    y.attrs['MATLAB_class'] = np.bytes_('single')
    records = f.create_group('records')
    records.attrs['MATLAB_class'] = np.bytes_('struct')
    for key, a, b in [('signal', x, y), ('gain', y, x)]:
        grid = records.create_dataset(key, (2, 1), dtype=h5py.ref_dtype)
        grid[0, 0] = a.ref
        grid[1, 0] = b.ref
    sparse = f.create_group('zero')
    sparse.attrs['MATLAB_class'] = np.bytes_('double')
    sparse.attrs['MATLAB_sparse'] = np.uint64(1000000000)
    sparse.create_dataset('jc', data=np.zeros(4, dtype='u8'))
with target.open('r+b') as out:
    out.write(b'MATLAB 7.3 MAT-file')
    out.seek(124)
    out.write(bytes([0, 2]) + b'IM')
