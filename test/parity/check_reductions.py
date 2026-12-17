"""Independent MATLAB-order shape and value checks for dense reductions."""
from itertools import combinations
import os
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))


def check(script, expected):
    with tempfile.TemporaryDirectory() as tmp:
        dest = Path(tmp) / "outputs.mat"
        subprocess.run([cli, "run", script, "--save", dest], check=True, timeout=30)
        actual = loadmat(dest)
    for name, result in expected.items():
        # MATLAB keeps at least two dimensions but drops trailing singleton axes.
        shape = list(result.shape)
        while len(shape) > 2 and shape[-1] == 1:
            shape.pop()
        assert actual[name].shape == tuple(shape), (name, actual[name].shape, shape)
        np.testing.assert_allclose(actual[name], result.reshape(shape), rtol=2e-15, atol=1e-14,
                                   err_msg=name)
    return sum(v.size for v in expected.values())


v = np.array([1, 2, 3, 2, 1, 4, 2, 3, 1, 1, 2, 3, 1, 3, 1, 4, 1, 3, 1, 2, 2, 1, 3, 1])
a = v.reshape((2, 3, 4), order="F")
z = a + 1j * (2 - a)
mask = a > 2
d = np.array([2, 1, np.nan, 5, 1, 4, np.nan, 3, 1, 1, np.nan, np.nan]).reshape(
    (2, 3, 2), order="F")
pair = (0, 2)
refs = {
    "sumDefault": a.sum(axis=0, keepdims=True),
    "meanMiddle": a.mean(axis=1, keepdims=True),
    "productPages": a.prod(axis=2, keepdims=True),
    "sumPages": a.sum(axis=2, keepdims=True),
    "meanPairs": a.mean(axis=pair, keepdims=True),
    "productPairs": a.prod(axis=pair, keepdims=True),
    "sumMiddlePages": a.sum(axis=(1, 2), keepdims=True),
    "sumAll": a.sum(keepdims=True),
    "meanAll": a.mean(keepdims=True),
    "productAll": a.prod(keepdims=True),
    "outside": a,
    "singleton": v.reshape((1, 1, 4, 6), order="F").mean(axis=2, keepdims=True),
    "complexSum": z.sum(axis=pair, keepdims=True),
    "complexMean": z.mean(axis=2, keepdims=True),
    "complexProduct": z.prod(axis=2, keepdims=True),
    "maskCount": mask.sum(axis=pair, keepdims=True),
    "maskAny": mask.any(axis=pair, keepdims=True),
    "maskAll": mask.all(axis=pair, keepdims=True),
    "globalAny": mask.any(keepdims=True),
    "globalAll": mask.all(keepdims=True),
    "missingSum": np.nansum(d, axis=pair, keepdims=True),
    "missingProduct": np.nanprod(d, axis=pair, keepdims=True),
    "missingMean": np.nanmean(d, axis=pair, keepdims=True),
    "missingAll": np.nanmean(d, keepdims=True),
}
total = check(here / "reductions.m", refs)
assert len(refs) == 24 and total == 109
print(f"{len(refs)} outputs, {total} values checked")

# Every nonempty subset of axes, including disjoint axes in reverse order.
rng = np.random.default_rng(45)
extra = 0
with tempfile.TemporaryDirectory() as tmp:
    source = Path(tmp) / "volumes.m"
    for shape in [(4, 7), (3, 1, 8), (2, 3, 4, 5), (1, 2, 5, 3, 4)]:
        x = rng.integers(-2, 3, size=shape).astype(float)
        digits = " ".join(map(str, x.ravel(order="F")))
        lines = [f"A=reshape([{digits}],{','.join(map(str, shape))});"]
        expected = {}
        for length in range(1, len(shape) + 1):
            for axes in combinations(range(len(shape)), length):
                dims = " ".join(str(i + 1) for i in reversed(axes))
                for op in (np.sum, np.mean, np.prod, np.any, np.all):
                    key = f"result{len(expected)}"
                    lines.append(f"{key}={op.__name__}(A,[{dims}]);")
                    expected[key] = op(x, axis=axes, keepdims=True)
        source.write_text("\n".join(lines), encoding="utf-8")
        extra += check(source, expected)
print(f"{extra} additional NumPy values checked")
