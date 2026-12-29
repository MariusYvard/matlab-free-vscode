"""Freeze only independently observed matches, without regenerating them during tests.
Usage: python contracts066.py PATH_TO_EXTRACTED_REFERENCE
The input is the immutable artifact of MATLAB run 52512237144.
"""
import gzip
import json
import sys
import math
from pathlib import Path
from scipy.io import loadmat, whosmat
import numpy as np


def pack(values):
    return [float(v) if math.isfinite(v) else str(float(v)) for v in values]


def build(root):
    results = json.loads(next(root.rglob('sweep066-results.json')).read_bytes())
    folder = next(root.rglob('sweep066_1.mat')).parent
    records = []
    for k,(name, variant, expr, status, reference, execution) in enumerate(results,1):
        if k%128==1:
            mat = folder/f'sweep066_{k}.mat'
            data = loadmat(mat)
            types = {x:t for x,_,t in whosmat(mat)}
        if status != 'match':
            continue
        assert reference==execution=='ok'
        key = f'r{k}'
        a = data[key]
        kind = types[key]
        vector = a.ravel(order='F')
        imag = pack(vector.imag) if np.iscomplexobj(a) else []
        records.append([expr,list(a.shape),kind,pack(vector.real),imag])
    assert len(records)==6441
    raw = json.dumps(records,allow_nan=False,separators=(',',':')).encode()
    return gzip.compress(raw,mtime=0)


if __name__=='__main__':
    Path(__file__).with_suffix('.json.gz').write_bytes(build(Path(sys.argv[1])))
