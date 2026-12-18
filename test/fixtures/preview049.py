"""Rebuild the small HDF5 fixture, or write a >32 MiB specimen elsewhere."""
from pathlib import Path
import sys

import h5py
import numpy as np

target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).with_suffix('.mat')
with h5py.File(target, 'w', userblock_size=512, libver='earliest') as f:
    columns = 8
    rows = 524289 if len(sys.argv) > 1 else 10
    values = np.arange(rows * columns, dtype='<f8').reshape((columns, rows))
    f.create_dataset('A', data=values).attrs['MATLAB_class'] = np.bytes_('double')
    small = np.arange(80).reshape((8, 10))
    f.create_dataset('B', data=small.astype('>f4')).attrs['MATLAB_class'] = np.bytes_('single')
    f.create_dataset('I', data=small.astype('<i8') + 2**54).attrs['MATLAB_class'] = np.bytes_('int64')
    f.create_dataset('C', data=small.astype('<f8'), compression='gzip').attrs['MATLAB_class'] = np.bytes_('double')
    f.create_dataset('NotMatlab', data=small)
    f.create_group('group')
    f['alias'] = h5py.SoftLink('/A')

with target.open('r+b') as out:
    out.write(b'MATLAB 7.3 MAT-file'.ljust(124, b' ') + b'\0\x02IM')
