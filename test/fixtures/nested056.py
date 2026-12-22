"""Synthetic HDF5 objects in MATLAB dimension order. Never overwrite an existing file."""
from pathlib import Path

import h5py
import numpy as np

target = Path(__file__).with_suffix('.mat')
with h5py.File(target, 'x', userblock_size=512, libver='earliest') as f:
    refs = f.create_group('#refs#')
    text = f.create_dataset('T', data=np.array([[114], [112], [109], [9], [233], [0xD800]], dtype='>u2'))
    text.attrs['MATLAB_class'] = np.bytes_('char')
    text.attrs['MATLAB_int_decode'] = np.int32(2)
    sample = refs.create_dataset('a', data=np.arange(6, dtype='f8').reshape((3, 2)))
    sample.attrs['MATLAB_class'] = np.bytes_('double')
    table = refs.create_dataset('b', (2, 2), dtype=h5py.ref_dtype, chunks=(2, 2), compression='gzip')
    table.attrs['MATLAB_class'] = np.bytes_('cell')
    root = f.create_dataset('N', (3, 1), dtype=h5py.ref_dtype)
    root.attrs['MATLAB_class'] = np.bytes_('cell')
    root[0, 0] = root[1, 0] = table.ref
    root[2, 0] = text.ref
    table[0, 0] = sample.ref
    table[0, 1] = text.ref
    table[1, 0] = root.ref
    table[1, 1] = h5py.Reference()
with target.open('r+b') as out:
    out.write(b'MATLAB 7.3 MAT-file')
    out.seek(124)
    out.write(bytes([0, 2]) + b'IM')
