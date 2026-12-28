"""Compare every real/complex coefficient, MATLAB dimensions and classes."""
import sys
import subprocess
import tempfile
from pathlib import Path
import numpy as np
from scipy.io import loadmat, whosmat
from multirate057 import command

here = Path(__file__).resolve().parent
reference = (Path(sys.argv[1]) if len(sys.argv)>1 else here) / "diagonals065.mat"
with tempfile.TemporaryDirectory() as folder:
    tmp = Path(folder)
    dest = tmp / "result.mat"
    subprocess.check_output([*command(tmp), "run", here / "diagonals065_cases.m", "--save", dest], timeout=90)
    assert sorted(whosmat(reference)) == sorted(whosmat(dest))
    a,b = loadmat(reference), loadmat(dest)
    for i in range(1,8):
        k = f"r{i}"
        # MATLAB stores integral doubles as compact integer payloads.
        # whosmat above checks the declared class and complete dimensions.
        assert np.iscomplexobj(a[k]) == np.iscomplexobj(b[k])
        np.testing.assert_array_equal(a[k],b[k])
        print(k,a[k].shape,a[k].dtype,a[k].size)
