# Contrôle indépendant des FFT et produits matriciels

Depuis la racine du dépôt, après installation des dépendances de développement de l’extension, copier le bloc suivant dans un fichier temporaire `oracle.cjs`. Lancer `node oracle.cjs portable/extension/out/worker.js native/extension/out/worker.js` en remplaçant les dossiers par les répertoires où sont extraits les deux VSIX. Conserver le mot `native` uniquement dans le chemin du second moteur. Le script contrôle le mode effectif, compare les résultats, puis termine les workers. Les chronométrages sont séparés de cette vérification.

Les longueurs 257, 315, 997 et 1025 couvrent deux nombres premiers et deux composés. Le calcul de référence emploie la définition directe de la transformée avec réduction des angles modulo la longueur. La vérification inverse utilise les données initiales. Le produit 96 × 32 par 32 × 36 touche quatre bandes de huit lignes, dont les deux côtés d’une frontière et la dernière ligne. Les produits et sommes de ces petits entiers sont exactement représentables.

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

## Reproduire le banc portable direct

Extraire les deux VSIX portables dans des dossiers séparés en conservant le chemin interne `extension/out`. Enregistrer le bloc suivant dans un fichier temporaire `direct.cjs`. Depuis la racine, lancer trois fois `node direct.cjs dossier-052 dossier-053` et conserver chaque sortie JSON séparément. Les entrées changent à chaque passage. Le chronomètre exclut le contrôle d’égalité des trames de sortie. Le tout premier [essai préparatoire](benchmark-053-pre.json) utilisait la compilation locale de développement et la 0.52 extraite. Il reste à part des trois mesures sur les VSIX livrés.

```js
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const {createHash}=require('node:crypto')
const {buildSync}=require(path.resolve('extension/node_modules/esbuild'))
const code=buildSync({entryPoints:['extension/src/Core.ts'],bundle:true,platform:'node',write:false}).outputFiles[0].text
const results={}
for(const key of ['simulation','drift','matrix','bands','primefft','solve','varysvd','diffusion']){
 const src=fs.readFileSync('test/perf/'+(key==='simulation'?'drift':key)+'.m','utf8')
 const engines=process.argv.slice(2).map(p=>{
    const mod={}
    new Function('module','require','__dirname',code)(mod,require,path.resolve(p,'extension/out'))
    return new mod.exports.Core()
 })
 assert.equal(engines.length,2)
 const models=engines.map(e=>JSON.stringify([e.call('diagram',fs.readFileSync('examples/feedback.mdl')).systems[0],2,0.01,1]))
 assert.equal(models[0],models[1])
 const times=[[],[]],digests=[createHash('sha256'),createHash('sha256')]
 for(let i=0;i<330;i++){
    const input='pass='+(i+1)+';\n'+src
    const outputs=[]
    for(const j of (i%2?[1,0]:[0,1])){
        const t=performance.now()
        const res=key==='simulation'?engines[j].call('simulateBinary',models[j]):engines[j].call('run',input)
        const ms=performance.now()-t
        if(i>=30)times[j].push(ms)
        outputs[j]=Buffer.from(key==='simulation'?res:engines[j].call('getMatrix','answer'))
        assert.ok(outputs[j].length>100)
        digests[j].update(outputs[j])
    }
    assert.ok(outputs[0].equals(outputs[1]))
 }
 results[key]={digest:digests.map(h=>h.digest('hex')),ms:times.map(raw=>{
    const sorted=raw.slice().sort((a,b)=>a-b)
    const pct=q=>{const x=(sorted.length-1)*q,k=Math.floor(x);return sorted[k]+(sorted[k+1]-sorted[k])*(x-k)}
    return {p50:pct(.50),p95:pct(.95),raw}
 })}
}
console.log(JSON.stringify(results))
```

## Essais complémentaires sur Windows natif

Ces trois campagnes locales utilisent un produit 96 × 128 par 128 × 80 et des FFT à phase variable. Une à six bandes disjointes changent. Les cas five et dense (six bandes) dépassent le seuil de quatre bandes. Le scénario dense ne renouvelle pas toute la matrice. Le contrôle compare les sorties binaires à chaque itération. Les chiffres ci-dessous donnent la médiane des trois écarts relatifs de la médiane puis du P95. Les durées incluent les tubes et peuvent être affectées par la charge du poste.

| Cas | Médiane / P95 |
|---|---:|
| one | -3.6 % / -1.5 % |
| two | -2.4 % / -1.0 % |
| three | -6.5 % / +1.5 % |
| four | -9.5 % / -1.4 % |
| five | -2.8 % / +1.3 % |
| dense | -0.5 % / +2.0 % |
| fft315 | -0.4 % / +2.6 % |
| fft997 | -0.4 % / +6.5 % |
| fft1025 | -1.1 % / +1.6 % |
| fft2048 | -1.2 % / -3.2 % |

[Données brutes](benchmark-053-independent.json). Enregistrer le bloc suivant dans un fichier temporaire, puis l’exécuter depuis la racine du dépôt avec les deux répertoires extraits en arguments, 0.52 puis 0.53.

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
