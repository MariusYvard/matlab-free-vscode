"""Verify the actual arguments in index062_cases.m against MATLAB. No name-only match."""
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import numpy as np
from scipy.io import loadmat
from multirate057 import command

HERE = Path(__file__).parent
script = HERE / 'index062_cases.m'
cases = dict(re.findall(r'^(r\d+) = (.*);$', script.read_text(), re.M))
assert len(cases) == len(script.read_text().splitlines()) >= 150
refs = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
reference = loadmat(refs / "index062.mat")
with tempfile.TemporaryDirectory() as folder:
    tmp = Path(folder)
    dest = tmp / 'observed.mat'
    subprocess.check_output([*command(tmp), "run", script, "--save", dest], timeout=90)
    observed = loadmat(dest)
    total = 0
    worst = 0.
    assert cases.keys() == {k for k in reference if not k.startswith('__')}
    for k, expression in cases.items():
        a, b = observed[k], reference[k]
        assert a.shape == b.shape, (k, expression, a.shape, b.shape)
        assert np.isfinite(a).all() and np.isfinite(b).all(), expression
        np.testing.assert_allclose(a, b, atol=2e-11, rtol=2e-11, err_msg=expression)
        total += a.size
        worst = max(worst, np.max(np.abs(a.astype(complex)-b)))
    print(f"index062: {len(cases)} calls, {len(set(s.split('(')[0] for s in cases.values()))} names, {total} values, maximum absolute error {worst:.6g}")
