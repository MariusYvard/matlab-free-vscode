"""Validate outputs before reporting latencies. Run after the three harnesses."""
from pathlib import Path
import json
import platform
import sys
import hashlib
import numpy as np
from scipy.io import loadmat

root = Path(sys.argv[1])
engines = ['matlab','rust','vsix'] if (root/'matlab.json').exists() else ['rust','vsix']
if len(sys.argv)>3:
    engines.append('native')
    if '--auto' in sys.argv[4:]:
        engines.append('auto')
reports = {key: json.loads((root/(key+'.json')).read_text()) for key in engines}

def read(key,name):
    if name=='simulation' and key!='matlab':
        return np.asarray(json.loads((root/f'{key}-simulation.json').read_text()))[:,None]
    return loadmat(root/f'{key}-{name}.mat', variable_names=['answer'])['answer']

def stats(values,expected=31):
    assert len(values)==expected and np.isfinite(values).all() and min(values)>0
    return dict(p50=float(np.median(values)),p95=float(np.percentile(values,95)),raw=values)

cpu = platform.processor()
if Path('/proc/cpuinfo').is_file():
    cpu = next((s.split(':',1)[1].strip() for s in Path('/proc/cpuinfo').read_text().splitlines()
                if s.startswith('model name')),cpu)
result = dict(platform=platform.system(),machine=platform.machine(),cpu=cpu,unit='ms',
              reference=engines[0],cases={},cold=stats(reports['vsix']['cold'],11),
              warm=stats(reports['vsix']['warm']))
if len(sys.argv)>2:
    result['vsix_sha256']=hashlib.sha256(Path(sys.argv[2]).read_bytes()).hexdigest()
if 'native' in engines:
    result['native_sha256']=hashlib.sha256(Path(sys.argv[3]).read_bytes()).hexdigest()
    result['nativeCold']=stats(reports['native']['cold'],11)
    result['nativeWarm']=stats(reports['native']['warm'])
    print('native startup + request / warm request',result['nativeCold']['p50'],result['nativeWarm']['p50'])
if 'auto' in engines:
    result['autoCold']=stats(reports['auto']['cold'],11)
    result['autoWarm']=stats(reports['auto']['warm'])
print(result['platform'],cpu,'| median / p95, milliseconds')
for case in ['matrix','large','power','fourier','filtering','singular','response','simulation',
             'drift','sweep','solve','vector','changing','primefft','varysvd','rankpair']:
    ref=read(engines[0],case)
    values={}
    for key in engines:
        actual=read(key,case)
        assert np.isfinite(actual).all() and actual.shape==ref.shape and actual.size, (case,key)
        np.testing.assert_allclose(actual,ref,rtol=2e-7,atol=2e-9,err_msg=f'{key}/{case}')
        values[key]=dict(stats(reports[key][case]),maxAbs=float(np.max(abs(actual-ref))))
    result['cases'][case]=dict(count=int(ref.size),timings=values)
    print(case,ref.shape,' '.join(f"{key} {v['p50']:.4f}/{v['p95']:.4f}" for key,v in values.items()))
print('worker startup + request / warm request',result['cold']['p50'],result['warm']['p50'])
(root/'timings.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf8')
