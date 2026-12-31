from pathlib import Path
import numpy as np
from scipy.io import loadmat

# MATLAB may pack exact double values into an miUINT8 payload.
# Compare the declared MATLAB classes, not the MAT storage width.
for i in range(1, 6):
    expected = loadmat(Path(f"steady/reference{i}.mat"), mat_dtype=True)
    for mode in ("native", "wasm"):
        values = loadmat(Path(f"steady/{mode}{i}.mat"), mat_dtype=True)
        for key in ("a", "b"):
            x, y = values[key], expected[key]
            assert x.shape == y.shape and x.dtype == y.dtype
            np.testing.assert_allclose(x, y, rtol=2e-11, atol=2e-12)
        print(i, mode, "both assignments match")
