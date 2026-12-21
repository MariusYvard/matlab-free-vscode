"""Reproduce the v7.3-like HDF5 sample in a new file, never overwrite input."""
from pathlib import Path
import sys

import h5py
import numpy as np

target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).with_name('complex-h5py054.mat')
with h5py.File(target, 'x', userblock_size=512, libver='earliest') as f:
    for name, fmt, label in [('A', '<f8', 'double'), ('Z', '>f4', 'single'), ('Wrong', '<f8', 'double')]:
        data = np.zeros((8, 10), dtype=[('real', fmt), ('imag' if name != 'Wrong' else 'magnitude', fmt)])
        k = np.arange(80).reshape((8, 10))
        data['real'] = k + 0.25
        if name != 'Wrong':
            data['imag'] = 40 - k
        options = dict(compression='gzip', chunks=(4, 5)) if name == 'Z' else {}
        f.create_dataset(name, data=data, track_times=False, **options).attrs['MATLAB_class'] = np.bytes_(label)

with target.open('r+b') as out:
    out.write(b'MATLAB 7.3 MAT-file'.ljust(124, b' ') + b'\0\x02IM')
