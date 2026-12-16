"""Run from repo root: python fft-primes.py path/to/extracted/win32-x64/extension/out/worker.js"""
import json, tempfile, subprocess, sys
from pathlib import Path
import numpy as np
from scipy.io import loadmat

lengths = [257, 509, 997, 4093, 8191, 8192, 16384]
runs = []
for n in lengths:
    for imag in [False, True]:
        for phase in [0, 1, 2, 3]:
            # Change both frequencies. No repeated transform.
            runs.append((n,imag,phase))
code = """
const fs=require('node:fs'), {session}=require('./test/perf/worker.cjs')
const [file,dir]=process.argv.slice(2)
;(async()=>{
 const tests=JSON.parse(fs.readFileSync(dir+'/cases.json'))
 for(const wasm of [true,false]){
  const mode=wasm?'wasm':'native'
  await session(file,async call=>{
   for(const [i,[n,imag,phase]] of tests.entries()){
    const src='t=0:'+(n-1)+'; x=cos(2*pi*'+(37+phase/16)+'*t/'+n+')+'+(imag?'0.4i':'0.4')+'*sin(2*pi*'+(123+phase/8)+'*t/'+n+'); y=fft(x); z=ifft(y);'
    await call('run',src)
    fs.writeFileSync(dir+'/'+mode+i+'.mat',await call('save',''))
   }
   if((await call('runtime')).engine!==mode)throw Error('wrong engine')
  },{wasm})
 }
})().catch(err=>{console.error(err);process.exitCode=1})
"""
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)
    (path/'cases.json').write_text(json.dumps(runs))
    subprocess.run(['node','-',str(Path(sys.argv[1]).resolve()),tmp],input=code,text=True,check=True)
    stats={}
    for mode in ('wasm','native'):
        counts=0
        errors={}
        for i,(n,imag,phase) in enumerate(runs):
            data=loadmat(path/f'{mode}{i}.mat')
            t=np.arange(n)[None,:]
            x=np.cos(2*np.pi*(37+phase/16)*t/n)+(0.4j if imag else 0.4)*np.sin(2*np.pi*(123+phase/8)*t/n)
            for k,ref in dict(x=x,y=np.fft.fft(x),z=x).items():
                assert ref.shape==data[k].shape and np.isfinite(data[k]).all()
                np.testing.assert_allclose(data[k],ref,rtol=2e-7,atol=2e-9)
                errors[k]=max(errors.get(k,0.),float(np.max(np.abs(data[k]-ref))))
                counts+=ref.size
        stats[mode]=dict(scripts=len(runs),values=counts,outputs=3*len(runs),maxAbs=errors,lengths=lengths)
    print(json.dumps(stats,indent=2))
