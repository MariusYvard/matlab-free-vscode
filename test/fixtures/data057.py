"""MATLAB-like test data, generated independently of the MATLAB reference."""
from pathlib import Path

import h5py
import numpy as np

target = Path(__file__).with_suffix('.mat')
with h5py.File(target, 'x', userblock_size=512, libver='earliest') as f:
    record = f.create_group('record057')
    record.attrs['MATLAB_class'] = np.bytes_('struct')
    samples = record.create_dataset('samples', data=np.arange(6, dtype='f8').reshape((3, 2)))
    samples.attrs['MATLAB_class'] = np.bytes_('double')
    child = record.create_group('config')
    child.attrs['MATLAB_class'] = np.bytes_('struct')
    gain = child.create_dataset('gain', data=np.array([[7]], dtype='f4'))
    gain.attrs['MATLAB_class'] = np.bytes_('single')
    for name in ['S057', 'Z057', 'gzip057', 'L057']:
        sparse = f.create_group(name)
        logical = name == 'L057'
        sparse.attrs['MATLAB_class'] = np.bytes_('logical' if logical else 'double')
        sparse.attrs['MATLAB_sparse'] = np.uint64(10)
        opts = dict(compression='gzip', chunks=(2,)) if name == 'gzip057' else {}
        sparse.create_dataset('jc', data=np.array([0, 2, 2, 3, 3, 3, 3, 4], dtype='u8'), **opts)
        sparse.create_dataset('ir', data=np.array([0, 2, 1, 9], dtype='u8'), **opts)
        values = np.array([4, -2, 5, 7], dtype='f8')
        if name == 'Z057':
            values = np.array([(x, -x) for x in values], dtype=[('real', '<f8'), ('imag', '<f8')])
        elif logical:
            values = np.ones(4, dtype='u1')
        sparse.create_dataset('data', data=values, **opts)
with target.open('r+b') as out:
    out.write(b'MATLAB 7.3 MAT-file')
    out.seek(124)
    out.write(bytes([0, 2]) + b'IM')
