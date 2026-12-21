# Reproduire les contrôles complémentaires 0.54

[Résultats de la campagne principale](performances-054.md) · [Code testé](https://github.com/MariusYvard/matlab-free-vscode/tree/98689c5)

Décompresser les VSIX portable et Windows x64 dans quatre répertoires voisins wasm53, wasm54, native53 et native54. Chacun doit contenir extension/out. Remplacer $racine par le chemin de leur parent. Lancer les commandes à la racine du dépôt, après installation des dépendances de développement de l’extension. Employer de nouveaux dossiers de sortie à chaque passage.

```powershell
python test/perf/pipes051.py "$racine/native53" "$racine/native54"
node test/perf/direct054.cjs "$racine/wasm53" "$racine/wasm54"
$env:MFV_COMPARE='054'
node test/perf/compare046.cjs "$racine/wasm53" "$racine/wasm54" "$racine/native53" "$racine/native54" "$racine/performances-054.html"
```

[Comparaisons natives sur GitHub](../.github/workflows/native-pairs.yml) avec previous=50812786164 et candidate=50827318322. Les [mesures préparatoires WebAssembly](benchmark-054-pre.json) utilisent une compilation locale intermédiaire, écartée des séries sur les VSIX définitifs.

## Cohérence scientifique

Sur Windows, le contrôle des deux workers extraits a comparé 10 376 composantes FFT par moteur avec une transformée directe indépendante, erreur absolue maximale de 2,51 × 10⁻¹² arrondie par excès. 24 192 éléments des produits ont coïncidé exactement. Le contrôle RC a également réussi.

## Décomposition de la simulation

[Mesures individuelles](benchmark-054-profile.json). Les valeurs donnent les médianes de chaque étape en microsecondes, version 0.53 puis 0.54. Les 200 couples après 20 chauffes alternent l’ordre des appels et vérifient l’égalité binaire. Les médianes par étape ne se somment pas pour obtenir la médiane totale. L’aller-retour natif inclut les tubes, le processus Rust et la réponse. Le rendu VS Code est exclu. Le cas variable allonge progressivement la durée simulée, il ne se compare pas directement au cas fixe.

| Moteur | Horizon | Étape | 0.53 (µs) | 0.54 (µs) |
|---|---|---|---:|---:|
| native | fixed | dispatch | 95.30 | 97.20 |
| native | fixed | queue | 7.85 | 8.20 |
| native | fixed | nativeRoundTrip | 454.30 | 284.75 |
| native | fixed | return | 6287.75 | 5773.15 |
| native | fixed | decode | 84.10 | 84.15 |
| native | variable | dispatch | 90.60 | 88.15 |
| native | variable | queue | 7.80 | 8.05 |
| native | variable | nativeRoundTrip | 469.05 | 497.45 |
| native | variable | return | 3299.85 | 4447.70 |
| native | variable | decode | 90.60 | 93.70 |
| wasm | fixed | dispatch | 13399.65 | 14229.70 |
| wasm | fixed | input | 33.45 | 34.50 |
| wasm | fixed | rust | 205.90 | 10.00 |
| wasm | fixed | output | 31.90 | 25.10 |
| wasm | fixed | return | 12639.85 | 11413.00 |
| wasm | fixed | decode | 102.60 | 97.95 |
| wasm | variable | dispatch | 9991.35 | 8736.00 |
| wasm | variable | input | 31.20 | 31.95 |
| wasm | variable | rust | 195.70 | 223.35 |
| wasm | variable | output | 31.60 | 33.90 |
| wasm | variable | return | 9871.00 | 9565.10 |
| wasm | variable | decode | 100.10 | 96.15 |

Enregistrer ce script dans profile054.cjs et exécuter `node profile054.cjs "$racine"`.

```js
const {Worker}=require('node:worker_threads')
const {once}=require('node:events')
const path=require('node:path')
const fs=require('node:fs')
const assert=require('node:assert/strict')
const codec={}
new Function('module',require(path.resolve('extension/node_modules/esbuild')).buildSync({
    entryPoints:['extension/src/Binary.ts'],bundle:true,platform:'node',write:false
}).outputFiles[0].text)(codec)
async function request(worker,operation,data){
    const waiting=once(worker,'message')
    const start=performance.now()
    worker.postMessage({operation,data})
    const [{trace,result,error}]=await waiting
    const received=performance.now()
    if(error)throw Error(error)
    if(operation==='simulateBinary')codec.exports.decodeTraces(result)
    const points=[start,...trace,received,performance.now()]
    return {result,stages:points.slice(1).map((b,i)=>b-points[i])}
}
async function bench(dir,engine){
    const threads=[53,54].map(version=>new Worker(path.resolve(dir,engine+version,'extension/out/worker.js'),{workerData:{profile:true}}))
    try{
        const model=fs.readFileSync('examples/feedback.mdl')
        const systems=[]
        for(const worker of threads){
            assert.equal((await request(worker,'runtime','')).result.engine,engine)
            systems.push((await request(worker,'diagram',model)).result.systems[0])
        }
        assert.deepEqual(systems[0],systems[1])
        const stages=engine==='wasm'?['dispatch','input','rust','output','return','decode']:
            ['dispatch','queue','nativeRoundTrip','return','decode']
        const rows={stages}
        for(const name of ['fixed','variable']){
            const samples=[[],[]]
            for(let i=0;i<220;i++){
                const data=JSON.stringify([systems[0],name==='fixed'?2:2+(i+1)/100,0.01,1])
                const outputs=[]
                for(const j of (i%2?[1,0]:[0,1])){
                    const reply=await request(threads[j],'simulateBinary',data)
                    assert.equal(reply.stages.length,stages.length)
                    outputs[j]=Buffer.from(reply.result)
                    if(i>=20)samples[j].push(reply.stages)
                }
                assert.ok(outputs[0].equals(outputs[1])&&outputs[0].length>100)
            }
            rows[name]=samples
        }
        return rows
    }finally{for(const t of threads)await t.terminate()}
}
;(async()=>console.log(JSON.stringify({unit:'ms',node:process.version,
    wasm:await bench(process.argv[2],'wasm'),native:await bench(process.argv[2],'native')})))()
    .catch(e=>{console.error(e);process.exitCode=1})
```

## Tailles et dispositions supplémentaires

[Données des trois séries](benchmark-054-independent.json). Le cas dense du script modifie six lignes espacées. Lancer `python independent.py "$racine/native53" "$racine/native54"` sur chaque paire Windows.

```python
from pathlib import Path
from subprocess import Popen, PIPE
from time import perf_counter_ns
from contextlib import ExitStack
from hashlib import sha256
from statistics import median, quantiles
import json, struct, sys, os, platform

def call(worker, op, payload):
    worker.stdin.write(struct.pack('<II', op, len(payload)) + payload)
    worker.stdin.flush()
    n, = struct.unpack('<i', worker.stdout.read(4))
    data = worker.stdout.read(abs(n))
    if n < 0:
        raise ValueError(data.decode())
    assert len(data) == n
    return data

with ExitStack() as stack:
    paths = [Path(p) / 'extension/out' / ('mfv-worker.exe' if os.name == 'nt' else 'mfv-worker') for p in sys.argv[1:]]
    assert len(paths) == 2
    workers = [stack.enter_context(Popen([path], stdin=PIPE, stdout=PIPE)) for path in paths]
    for worker in workers:
        assert worker.stdout.read(4) == b'MFV1'
    results = {'os':platform.system(),'machine':platform.machine(),'exe_sha256': [sha256(p.read_bytes()).hexdigest() for p in paths], 'cases': {}}
    for key in ['one','two','three','four','five','dense','fft315','fft997','fft1025','fft2048']:
        if key.startswith('fft'):
            n=int(key[3:])
            script=f't=0:{n-1}; x=sin(t/31)+1i*cos((t-pass)/5); answer=fft(x);'.encode()
        else:
            lines = ['one','two','three','four','five','dense'].index(key)+1
            base='A=reshape(sin(1:12288),96,128);B=reshape(cos(1:10240),128,80);'
            script=(base+''.join(f'A({3+16*i},{6+7*i})=pass/{i+1};' for i in range(lines))+'answer=A*B;').encode()
        times = [[], []]
        digest = sha256()
        for i in range(330):
            source = f'pass={i+1};\n'.encode() + script
            outputs = []
            for j in ([1, 0] if i % 2 else [0, 1]):
                t = perf_counter_ns()
                call(workers[j], 0, source)
                dt = (perf_counter_ns() - t) / 1e6
                if i >= 30:
                    times[j].append(dt)
                outputs.append(call(workers[j], 30, b'answer'))
            assert len(outputs[0]) > 100 and outputs[0] == outputs[1], (key, i)
            digest.update(outputs[0])
        results['cases'][key] = {
            'digest': digest.hexdigest(),
            'ms': [{'p50': median(t), 'p95': quantiles(t, n=100, method='inclusive')[94], 'raw': t} for t in times]
        }
print(json.dumps(results))
```

## Vérification indépendante des workers

Enregistrer le script sous oracle054.cjs puis lancer à la racine du dépôt `node oracle054.cjs "$racine/wasm54/extension/out/worker.js" "$racine/native54/extension/out/worker.js"`. Conserver les noms de répertoires indiqués pour le contrôle du moteur.

```js
const assert=require('node:assert/strict')
const path=require('node:path')
const {session}=require(path.resolve('test/perf/worker.cjs'))
const {buildSync}=require(path.resolve('extension/node_modules/esbuild'))
const codec={}
new Function('module',buildSync({entryPoints:['extension/src/Binary.ts'],bundle:true,
    platform:'node',write:false}).outputFiles[0].text)(codec)
async function check(file){
    await session(file,async call=>{
        const backend=(await call('runtime')).engine
        assert.equal(backend, file.includes('native')?'native':'wasm')
        const get=async name=>codec.exports.decodeMatrix(await call('getMatrix',name),name)
        let err=0, count=0
        for(const n of [257,315,997,1025]){
            const re=j=>(13*j)%17-8, im=j=>(7*j)%11-5
            const row=f=>Array.from({length:n},(_,i)=>f(i)).join(',')
            await call('run','x=['+row(re)+']+1i*['+row(im)+'];Y=fft(x);z=ifft(Y);')
            const Y=await get('Y'), z=await get('z'), x=await get('x')
            for(let k=0;k<n;k++){
                let a=0,b=0
                for(let j=0;j<n;j++){
                    const angle=-2*Math.PI*((j*k)%n)/n
                    const c=Math.cos(angle),s=Math.sin(angle)
                    a+=c*re(j)-s*im(j)
                    b+=s*re(j)+c*im(j)
                }
                assert.equal(x.real[k],re(k));assert.equal(x.imag[k],im(k))
                err=Math.max(err,Math.abs(Y.real[k]-a),Math.abs(Y.imag[k]-b),
                    Math.abs(z.real[k]-re(k)),Math.abs(z.imag[k]-im(k)))
                count+=4
            }
        }
        assert.ok(err<1e-8,String(err))
        let exact=0
        await call('run','A=reshape(1:3072,96,32);B=reshape(1:1152,32,36);')
        for(let p=0;p<7;p++){
            await call('run','A(8,3)='+p+';A(9,8)='+(-p)+';A(71,12)='+p+';A(96,32)='+p+';C=A*B;')
            const c=await get('C')
            for(let j=0;j<36;j++)for(let i=0;i<96;i++){
                let x=0
                for(let k=0;k<32;k++){
                    const id=1+i+96*k
                    const a=id===681?-p:[200,1127,3072].includes(id)?p:id
                    x+=a*(1+k+32*j)
                }
                assert.equal(c.real[i+96*j],x);exact++
            }
        }
        await call('run',"plantRC = ss(-eye(2),eye(2),eye(2),zeros(2));\ncoupledRC = feedback(plantRC,[2 -2;-2 2]);\ngainRC = dcgain(coupledRC);\nsampleRC = c2d(coupledRC,0.2,'zoh');\n[AdRC,BdRC,CdRC,DdRC] = ssdata(sampleRC);\nsumRC = AdRC*[1;1];\ndiffRC = AdRC*[1;-1];\nvoltageRC = gainRC*[1;0];")
        for(const [name,expected] of Object.entries({sumRC:[Math.exp(-.2),Math.exp(-.2)],diffRC:[Math.exp(-1),-Math.exp(-1)],voltageRC:[.6,.4]})){
            const x=await get(name)
            assert.equal(x.real.length,2)
            for(let i=0;i<2;i++)assert.ok(Math.abs(x.real[i]-expected[i])<1e-12,name)
        }
        console.log('RC PASS')
        console.log(file,backend,{count,err,exact})
    })
}
;(async()=>{for(const file of process.argv.slice(2))await check(file)})().catch(err=>{console.error(err);process.exitCode=1})
```
