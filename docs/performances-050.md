# MATLAB Free 0.50.0 · mesures Windows x64

[Rapport interactif](performances-050.html) · [Données alternées](benchmark-050.json) · [MATLAB sur Linux](performances.md)

## Contrôle des alertes précédentes

La [contre-mesure 0.48 / 0.49](benchmark-050-before.json) utilise les anciennes éditions extraites. Deux ordres de démarrage, 4 séries de 61 mesures et 10 passages de chauffe par série. Chaque paire ci-dessous est remise dans l’ordre 0.48 → 0.49. Les écarts changent selon la charge. Une médiane plus basse sur un seul passage ne démontre pas une correction.

| Mode et cas | Médianes série A en ms | Médianes série B en ms |
|---|---:|---:|
| wasm · simulation | 0,6205 → 0,6870 | 0,5329 → 0,5769 |
| wasm · drift | 1,5747 → 1,0291 | 1,5254 → 1,1466 |
| wasm · matrix | 0,3669 → 0,4121 | 0,4809 → 0,4690 |
| wasm · primefft | 0,6029 → 0,5098 | 0,5242 → 0,5093 |
| wasm · response | 0,5222 → 0,5242 | 0,5485 → 0,5688 |
| native · drift | 1,7691 → 1,4754 | 1,6788 → 1,4862 |
| native · matrix | 0,6609 → 0,6335 | 0,6041 → 0,6308 |
| native · response | 0,7533 → 0,7885 | 0,8128 → 0,8121 |

## Comparaison 0.49 → 0.50

Machine Intel(R) Core(TM) Ultra 7 258V, Node v24.22.2. Le banc utilise les workers de 0.49.0 et de la [première compilation verte 0.50](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50764875338), avant les raccourcis. Les modes restent séparés. Aucune compilation locale lourde ou recette graphique lancée pendant les mesures. Des exécutables de test Rust de développement se lançaient encore en arrière-plan. La charge n’est donc pas entièrement contrôlée. Les chiffres ci-dessous décrivent cette campagne uniquement.

Chaque version passe en premier à tour de rôle. Onze démarrages, trois séries de cinq passages de chauffe et 31 mesures par cas chaud. Les entrées fixes peuvent être mises en cache. Les résultats numériques sont contrôlés hors chronomètre avec les mêmes seuils que la 0.49. La simulation inclut le décodage des traces. La récupération des matrices des scripts est exclue. Les RSS instantanés du processus Node excluent le processus Rust et VS Code.

| Mode | Médianes plus basses / 20 | P95 plus bas / 20 | Composantes contrôlées | Écart maximal |
|---|---:|---:|---:|---:|
| wasm | 7 | 16 | 6751595 | 0 |
| native | 12 | 6 | 6751595 | 0 |

Médianes puis p95, en ms, dans l’ordre 0.49 → 0.50. Le cas bands modifie trois bandes distinctes. Le cas diffusion est un stencil périodique indépendant de cette optimisation.

| Cas | WebAssembly avec worker | Natif avec worker |
|---|---:|---:|
| cold | 325,1609 → 387,6701 / 1457,7650 → 13681,3932 | 177,2437 → 172,2116 / 6572,3218 → 3633,9120 |
| scalar | 0,1717 → 0,2073 / 0,8979 → 0,6607 | 0,3848 → 0,3593 / 0,5683 → 0,6089 |
| script | 0,2035 → 0,2256 / 0,6670 → 0,5336 | 0,4347 → 0,4462 / 0,6346 → 0,8178 |
| matrix | 0,5200 → 0,3771 / 6,2796 → 2,6929 | 0,5723 → 0,4924 / 1,1563 → 1,1822 |
| large | 1,5736 → 1,5445 / 6,2935 → 5,8661 | 0,7097 → 0,7032 / 1,0647 → 1,1090 |
| power | 0,3595 → 0,4098 / 1,1814 → 1,1892 | 0,6077 → 0,5791 / 1,0421 → 1,2149 |
| fourier | 1,5965 → 1,6650 / 6,5649 → 10,5029 | 0,9183 → 0,9143 / 1,3216 → 1,3519 |
| filtering | 2,6603 → 2,8265 / 17,2362 → 11,0134 | 1,6141 → 1,6452 / 2,1212 → 2,2375 |
| singular | 1,3902 → 2,1403 / 12,0029 → 12,5963 | 0,3818 → 0,4177 / 0,6682 → 0,7359 |
| response | 0,6144 → 0,6944 / 1,7653 → 1,6713 | 0,7738 → 0,7601 / 1,5527 → 1,4839 |
| simulation | 1,0969 → 0,8156 / 2,6492 → 2,3653 | 0,7278 → 0,6999 / 1,2208 → 1,2655 |
| drift | 1,3767 → 1,4667 / 5,8315 → 5,3694 | 1,6318 → 1,7250 / 3,2918 → 3,7356 |
| sweep | 0,9797 → 1,1756 / 3,7617 → 3,6758 | 1,2482 → 1,1934 / 2,0566 → 2,2766 |
| solve | 0,4809 → 0,5544 / 1,5063 → 2,7241 | 0,6766 → 0,7156 / 2,1678 → 2,6279 |
| vector | 0,4397 → 0,6216 / 3,0583 → 2,5358 | 0,7015 → 0,6525 / 1,6003 → 1,5886 |
| changing | 0,8319 → 0,7275 / 2,3076 → 1,8883 | 1,0082 → 1,0438 / 1,3899 → 1,3841 |
| primefft | 0,8289 → 0,6675 / 3,2776 → 1,9949 | 0,4898 → 0,5051 / 0,9579 → 0,7658 |
| varysvd | 0,9448 → 0,9779 / 4,1925 → 3,3454 | 0,5499 → 0,5510 / 0,8525 → 1,0281 |
| rankpair | 0,9702 → 1,0821 / 2,8364 → 2,7914 | 0,5545 → 0,5067 / 0,7969 → 0,8256 |
| bands | 1,6899 → 1,3544 / 4,3213 → 3,8313 | 1,7346 → 1,6414 / 2,0893 → 2,0490 |
| diffusion | 1,0057 → 0,9315 / 2,1822 → 1,9750 | 0,5734 → 0,5723 / 1,1292 → 1,0236 |

### Interprétation et livrables

Sur les trois bandes modifiées, la médiane diminue de 19,9 % en portable avec worker et de 5,4 % en natif. Le p95 diminue dans les deux cas. En revanche le cas à une bande et le solveur ralentissent en médiane dans les deux modes. Sur la FFT complexe 997, la médiane baisse avec le worker portable mais monte en direct et en natif. La campagne ne permet pas de déclarer la régression FFT résolue.

Les [paquets finaux](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50774796521) incluent les raccourcis, les menus et le correctif de renommage. Leurs deux worker.js et leurs deux modules WebAssembly Windows et portable sont identiques octet par octet aux fichiers du banc. Le binaire Windows natif mesure 4 920 832 octets et diffère sur 24 octets. Les chiffres natifs restent attribués à la compilation du banc.

## Exécutables Windows x64 livrés

[Mesures et empreintes des exécutables](benchmark-050-native.json). La sonde Python appelle directement les deux mfv-worker.exe extraits des VSIX 0.49 et 0.50 (c4d6531) sous Windows. Elle inclut les tubes binaires, le calcul et la réponse de la commande. Elle exclut le démarrage, le worker JavaScript, la lecture de la matrice et le rendu. Ce temps ne mesure donc pas le calcul Rust seul. Les deux processus restent ouverts et l’ordre alterne à chaque passage. Chaque scénario comporte 30 passages de chauffe puis 300 chronométrés par version. Les 1 980 paires de matrices, chauffe comprise, correspondent octet par octet. La charge du poste reste variable.

| Cas | Médiane 0.49 (ms) | Médiane 0.50 (ms) | P95 0.49 (ms) | P95 0.50 (ms) |
|---|---:|---:|---:|---:|
| bands | 0,9705 | 0,8998 | 1,8778 | 1,6352 |
| drift | 0,5285 | 0,5465 | 0,8106 | 0,8319 |
| primefft | 0,1022 | 0,1031 | 0,2370 | 0,2142 |
| solve | 0,0835 | 0,0862 | 0,1856 | 0,1835 |
| varysvd | 0,2077 | 0,2112 | 0,3515 | 0,3468 |
| diffusion | 0,1883 | 0,1770 | 0,3666 | 0,3547 |

Trois bandes changées donnent une médiane en baisse de 7,3 % et un p95 en baisse de 12,9 %. Pour une bande, les deux augmentent. La FFT 997, la SVD variable et le solveur ont des médianes légèrement plus élevées. Ces mesures n’isolent pas le gain éventuel des transferts JavaScript. Les durées de deux campagnes distinctes ne se soustraient pas pour estimer ce coût.

## WebAssembly direct

[Échantillons et empreintes](benchmark-050-direct.json). Deux instances dans le même processus, ordre alterné, 30 passages de chauffe puis 300 chronométrés. Appel Core.run ou simulateBinary, sans worker ni récupération de la matrice dans la durée du script. Contrôle binaire de chaque paire, y compris les passages de chauffe.

| Cas | Médianes / p95 en ms |
|---|---:|
| simulation | 0,1637 → 0,1568 / 0,5374 → 0,6022 |
| drift | 0,3564 → 0,3594 / 0,6867 → 0,8393 |
| matrix | 0,0856 → 0,0851 / 0,2010 → 0,2185 |
| bands | 0,6868 → 0,4610 / 1,6685 → 1,1776 |
| primefft | 0,1067 → 0,1170 / 0,3916 → 0,3944 |
| solve | 0,0361 → 0,0356 / 0,1293 → 0,1278 |
| varysvd | 0,2996 → 0,3085 / 0,8799 → 0,9085 |
| diffusion | 0,2810 → 0,2585 / 0,8886 → 0,9650 |

## Décomposition optionnelle

[Mesures](benchmark-050-profile.json) et [sonde](../test/perf/profile050.cjs). Médianes en ms sur 100 passages après dix chauffes. Source fixe, matrice 128 × 128 avec première et dernière valeur vérifiées. L’option workerData.profile est désactivée en utilisation normale.

| Mode et étape | Exécution | Lecture de matrice |
|---|---:|---:|
| wasm · dispatch | 0,0450 | 0,0388 |
| wasm · input | 0,0132 | 0,0122 |
| wasm · rust | 0,0293 | 0,0348 |
| wasm · output | 0,0189 | 0,1225 |
| wasm · return | 0,0759 | 0,0927 |
| wasm · decode | 0,0004 | 0,0183 |
| native · dispatch | 0,0619 | 0,0680 |
| native · queue | 0,0047 | 0,0042 |
| native · nativeRoundTrip | 0,2025 | 0,4860 |
| native · return | 0,0983 | 0,1178 |
| native · decode | 0,0005 | 0,0222 |

Dispatch comprend envoi et ordonnancement. Queue mesure l’attente dans la file native. Input et output incluent l’adaptation des trames WebAssembly. Rust correspond à process, sérialisation Rust comprise. NativeRoundTrip agrège tuyaux, calcul et décodage côté worker. Return inclut le transfert et la reprise du fil appelant. Decode mesure le décodage de la matrice côté appelant. Ces horodatages ont leur propre coût. Aucun résultat de rendu ni d’activation de l’extension ne peut en être déduit.

## Reproduction

Extraire les VSIX de confiance dans quatre répertoires contenant extension/package.json et extension/out. Avec les dépendances de développement de l’extension installées, exécuter depuis la racine sous PowerShell.

~~~powershell
$env:MFV_COMPARE='050'
node test/perf/compare046.cjs wasm49 wasm50 native49 native50 docs/performances-050.html
node test/perf/profile050.cjs wasm50/extension/out native50/extension/out
node bench-direct050.cjs wasm49 wasm50
~~~

Le recalcul des produits conserve le second opérande à l’identique et refait tous les produits scalaires des bandes touchées, au plus quatre bandes de 16 lignes et au plus la moitié de la hauteur. Au-delà, le calcul complet reste actif. La sonde ne démontre aucune optimisation générale des FFT, SVD, solveurs ou simulations. Les buffers natifs fragmentés d’au moins 1 Kio utilisent un stockage indépendant transférable. Le choix automatique et les règles de reprise de session restent inchangés.

### Sonde directe

Enregistrer ce script dans bench-direct050.cjs à la racine pour le dernier appel ci-dessus.

~~~javascript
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


~~~

### Sonde des exécutables Windows

Enregistrer dans pipes050.py à la racine, puis exécuter `python pipes050.py native49 native50` avec les dossiers extraits.

~~~python
from pathlib import Path
from subprocess import Popen, PIPE
from time import perf_counter_ns
from contextlib import ExitStack
from hashlib import sha256
from statistics import median, quantiles
import json, struct, sys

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
    paths = [Path(p) / 'extension/out/mfv-worker.exe' for p in sys.argv[1:]]
    assert len(paths) == 2
    workers = [stack.enter_context(Popen([path], stdin=PIPE, stdout=PIPE)) for path in paths]
    for worker in workers:
        assert worker.stdout.read(4) == b'MFV1'
    results = {'exe_sha256': [sha256(p.read_bytes()).hexdigest() for p in paths], 'cases': {}}
    for key in ['bands', 'drift', 'primefft', 'solve', 'varysvd', 'diffusion']:
        script = Path('test/perf', key + '.m').read_bytes()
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
~~~
