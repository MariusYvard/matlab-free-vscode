"""Compare a native Rust CLI against fixed MATLAB/Simulink outputs. Never execute archive inputs."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import zipfile

import numpy as np
from scipy.io import loadmat

here = Path(__file__).resolve().parent
cli = Path(os.environ.get('MFV_CLI', here.parents[1] / 'core/target/release/mfv-core'))
refs = Path(sys.argv[1]) if len(sys.argv)>1 else here
groups = {
    'dsp': 'wide back packed analytic analyticPad analyticTrim mirror whole center inside separated complexConv tiny rectangularSvd complexProduct wideS wideRebuilt box trailing validBox complexBox d2 d3 tone biquad ending',
    'tensor': 'volumeFFT restored sized slices lanes centered reordered singleton',
    'arrays': 'solution singular inverseB determinant productAB complexInverse gram rounded rootscalar area',
    'spectrum': 'bins reconstruction response transfer frequencies impulses seconds bank delays part carry tail finalDelay',
    'control': 'openStep closedStep pulse Ad Bd Cd Dd outputs times states',
}
results = {}

def compare(name, expected, actual):
    x, y = np.asarray(expected), np.asarray(actual)
    assert x.shape == y.shape, (name, x.shape, y.shape)
    assert x.size and np.isfinite(x).all() and np.isfinite(y).all(), name
    diff = np.abs(x - y)
    results[name] = dict(shape=list(x.shape), count=int(x.size), maxAbs=float(diff.max()),
                         passed=bool(np.all(diff <= 2e-9 + 2e-7*np.abs(x))))
    print(f"{name:24s} {x.size:6d} values   max abs error {diff.max():.6g}   {results[name]['passed']}")

def main():
    with tempfile.TemporaryDirectory() as tmp:
        command = [cli]
        if 'MFV_VSIX' in os.environ:
            with zipfile.ZipFile(os.environ['MFV_VSIX']) as package:
                for name in ['worker.js','mfv_core.wasm']:
                    (Path(tmp)/name).write_bytes(package.read('extension/out/'+name))
            command = ['node',here/'worker.cjs',Path(tmp)/'worker.js']
        def run(*args):
            return subprocess.check_output([*command,*args], timeout=30)

        for group, names in groups.items():
            dest = Path(tmp) / (group+'.mat')
            run('run', here/(group+'.m'), '--save', dest)
            actual = loadmat(dest)
            expected = loadmat(refs/dest.name, variable_names=names.split())
            for key in names.split():
                compare(group+'.'+key,expected[key],actual[key])
        reference = loadmat(refs/'simulation.mat')
        sim = json.loads(run('simulate', refs/'mfv_decay.slx', '2', '0.01'))
        assert len(sim['traces']) == 1
        compare('simulink.time',reference['gridTime'],np.array(sim['time'])[:,None])
        compare('simulink.signal',reference['recorded'],np.array(sim['traces'][0]['values'])[:,None])
        for name, key, case, duration in [
            ('limits','limited','simulink.dynamic','2'),
            ('pulse','pulses','simulink.pulse','2'),
            ('kilovolts','voltage','simscape.kilovolts','0.2'),
            ('ramp','rampArea','simulink.ramp','2'),
            ('ac','voltage','simscape.ac','0.2'),
            ('millivolts','voltage','simscape.millivolts','0.2'),
        ]:
            expected = loadmat(refs/(name+'_output.mat'))[key]
            result = json.loads(run('simulate', refs/('mfv_'+name+'.slx'),duration,'0.01'))
            assert len(result['traces']) == 1
            compare(case, expected, np.array(result['traces'][0]['values'])[:,None])
        if (refs/'divider_output.mat').is_file():
            voltages = loadmat(refs/'divider_output.mat')['voltage']
            network = json.loads(run('simulate', refs/'mfv_divider.slx', '0.2', '0.01'))
            assert len(network['traces']) == 1
            compare('simscape.voltage',voltages,np.array(network['traces'][0]['values'])[:,None])
    print(f"{sum(v['passed'] for v in results.values())}/{len(results)} outputs, {sum(v['count'] for v in results.values())} elements")
    if not all(v['passed'] for v in results.values()):
        raise SystemExit('Numerical differences outside tolerance')

if __name__ == '__main__':
    try:
        main()
    finally:
        Path(os.environ.get('MFV_REPORT','comparison.json')).write_text(json.dumps(results,indent=2)+'\n', encoding='utf8')
