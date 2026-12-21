# Test-only fixture, using h5py and numpy. All arrays are stored in HDF order.
from pathlib import Path

import h5py
import numpy as np

target = Path(__file__).with_suffix('.mat')
with h5py.File(target, 'x', userblock_size=512, libver='earliest') as f:
    group = f.create_group('#refs#')
    a = group.create_dataset('a', data=np.arange(6, dtype='f8').reshape((3, 2)))
    a.attrs['MATLAB_class'] = np.bytes_('double')
    b = group.create_dataset('b', data=np.array([[7]], dtype='f4'))
    b.attrs['MATLAB_class'] = np.bytes_('single')
    z = group.create_dataset('z', data=np.array([[(2, 1)]], dtype=[('real', '<f8'), ('imag', '<f8')]))
    z.attrs['MATLAB_class'] = np.bytes_('double')
    refs = np.empty((2, 10), dtype=h5py.ref_dtype)
    refs[:] = a.ref
    refs[0, 1] = b.ref
    refs[1, 0] = z.ref
    refs[1, 9] = h5py.Reference()
    for name, options in [('C', {}), ('D', dict(chunks=(1, 5), compression='gzip'))]:
        cells = f.create_dataset(name, data=refs, **options)
        cells.attrs['MATLAB_class'] = np.bytes_('cell')
        cells[1, 8] = cells.ref
with target.open('r+b') as out:
    out.write(b'MATLAB 7.3 MAT-file')
    out.seek(124)
    out.write(bytes([0, 2]) + b'IM')
