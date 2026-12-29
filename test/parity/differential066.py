"""Independent, batched MATLAB comparisons. No evaluation of downloaded scripts."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat, whosmat
from scipy import special
from multirate057 import command

HERE = Path(__file__).resolve().parent


def local(x):
    degrees = np.pi/180
    return [
        np.sin(x), np.cos(x), np.tan(x), np.arcsin(x), np.arccos(x),
        np.arctan(x), np.sinh(x), np.cosh(x), np.tanh(x), np.arcsinh(x),
        np.arccosh(1+x), np.arctanh(x), np.exp(x), np.expm1(x), np.log(x),
        np.log1p(x), np.log2(x), np.log10(x), np.sqrt(x), abs(x-0.4),
        special.erf(x), special.erfc(x), special.gamma(1+x), special.gammaln(1+x),
        np.hypot(x, 1-x), np.arctan2(x, 1-x), np.sin(90*x*degrees),
        np.cos(90*x*degrees), np.tan(45*x*degrees), np.arctan(x)/degrees,
        np.arcsin(x)/degrees, np.arccos(x)/degrees, np.floor(65537*x),
        np.ceil(65537*x), np.trunc(65537*(x-.5)),
        np.sign(x-.5)*np.floor(abs(65537*(x-.5))+.5),
        np.mod(127*x, 3), np.fmod(127*x, 3),
        np.exp(1j*x).real, np.exp(1j*x).imag
    ]


def main():
    expr = (HERE / 'grid066.txt').read_text().splitlines()
    assert len(expr) == 40
    offline = os.environ.get('MFV_SCIPY') == '1'
    source = 'SciPy' if offline else 'MATLAB'
    refs = local(np.arange(1., 250001.).reshape(1,-1)/262144) if offline else []
    stats = []
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        cmd = command(root)
        for start in range(0, len(expr), 5):
            keys = {f'y{i+1}': i for i in range(start, start+5)}
            path = root / 'grid.m'
            path.write_text('x=(1:250000)/262144;\n' +
                            ''.join(f'{k}={expr[i]};\n' for k,i in keys.items()))
            dest = root / f'g{start}.mat'
            subprocess.run([*cmd,'run',path,'--save',dest], check=True, timeout=150, stdout=subprocess.DEVNULL)
            actual = loadmat(dest)
            types = {k:t for k,_,t in whosmat(dest)}
            if not offline:
                ref = HERE / f'grid066_{start}.mat'
                matlab = loadmat(ref)
                assert {k:t for k,_,t in whosmat(ref)} == dict.fromkeys(keys,'double')
            for k,i in keys.items():
                a = refs[i] if offline else matlab[k]
                b = actual[k]
                assert a.shape == b.shape == (1, 250000) and types[k]=='double'
                assert all(np.isrealobj(t) and np.isfinite(t).all() for t in (a,b))
                np.testing.assert_allclose(b, a, rtol=2e-11, atol=3e-12, err_msg=expr[i])
                stats.append(dict(expr=expr[i], count=a.size, maxAbs=float(abs(a-b).max())))
            print(source, start, stats[-1], flush=True)
    label = os.environ.get('MFV_EXPECT', 'wasm' if 'MFV_VSIX' in os.environ else 'cli')
    report = dict(source=source, mode=label, cases=stats, values=sum(t['count'] for t in stats))
    print(source, label, report['values'], max(t['maxAbs'] for t in stats))
    Path(f'differential066-{source}-{label}.json').write_text(json.dumps(report,indent=2))


if __name__ == '__main__':
    main()
