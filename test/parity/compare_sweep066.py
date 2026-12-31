"""Separately report rejected, excluded, mismatched and matching calls."""
from collections import Counter
import gzip
import json
from pathlib import Path
import subprocess
import sys
stem = "filters073" if sys.argv[1:]==["filters073"] else "sweep"+sys.argv[1] if sys.argv[1:] in (["071"],["072"],["073"]) else "sweep066"
import tempfile
import numpy as np
from scipy.io import loadmat, whosmat

here = Path(__file__).resolve().parent
cases=json.loads((here/f'{stem}.json').read_text())
ref=(here/f'{stem}-status.txt').read_text().splitlines()


def read(path):
    return loadmat(path),{k:t for k,_,t in whosmat(path)}


def compare(i):
    if ref[i]!='ok':
        return 'excluded' if ref[i]=='excluded' else 'bothRejected' if seen[i]!='ok' else 'extraAcceptance'
    if seen[i]!='ok':
        return 'unsupported'
    key=f'r{i+1}'
    a,b=expected[key],observed[key]
    if a.shape!=b.shape:return 'shape'
    if types[key]!=kinds[key] or np.iscomplexobj(a)!=np.iscomplexobj(b):return 'type'
    if types[key] not in ('double','single'):
        return 'match' if np.array_equal(a,b) else 'value'
    tol=3e-6 if types[key]=='single' else 2e-11
    for u,v in [(a.real,b.real),(a.imag,b.imag)]:
        if not np.allclose(u,v,rtol=tol,atol=tol/10,equal_nan=True):
            return 'value'
    return 'match'


with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    subprocess.run(['node',here/'sweep066.cjs','extension/out/mfv_core.wasm',root,stem],check=True)
    seen=json.loads((root/'status.json').read_text())
    assert len(ref)==len(cases)==len(seen)
    rows=[]
    for i,case in enumerate(cases):
        if i%128==0:
            expected,types=read(here/f'{stem}_{i+1}.mat')
            observed,kinds=read(root/f'actual{i+1}.mat')
        rows.append([*case,compare(i),ref[i],seen[i]])
    counts=Counter(r[3] for r in rows)
    print(counts)
    print('Names with at least one match',len(set(r[0] for r in rows if r[3]=='match')))
    Path(f'{stem}-results.json').write_text(json.dumps(rows,ensure_ascii=False))
    if stem != "sweep066":
        sys.exit(0)
    baseline=json.loads(gzip.decompress((here/'contracts066.json.gz').read_bytes()))
    matches={r[2] for r in rows if r[3]=='match'}
    lost=[case[0] for case in baseline if case[0] not in matches]
    print('Archived agreements', len(baseline), 'lost', len(lost))
    assert not lost, lost[:20]
