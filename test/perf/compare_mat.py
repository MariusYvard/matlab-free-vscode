"""Compare twice-saved numeric workspaces, excluding MAT metadata."""
import json
import sys

import numpy as np
from scipy.io import loadmat

def read(name):
    return {k:v for k,v in loadmat(name).items() if not k.startswith('__')}

old, new = map(read, sys.argv[1:])
if not old or old.keys() != new.keys():
    raise ValueError('Different workspace variables')
maximum = 0.
for key, left in old.items():
    right = new[key]
    if left.shape != right.shape or left.dtype != right.dtype or not left.size:
        raise ValueError(key + ': shape or dtype mismatch')
    if not np.isfinite(left).all() or not np.isfinite(right).all():
        raise ValueError(key + ': non-finite benchmark output')
    np.testing.assert_allclose(right,left,rtol=2e-7,atol=2e-9,err_msg=key)
    maximum = max(maximum,float(np.max(np.abs(right-left))))
print(json.dumps(maximum,allow_nan=False))
