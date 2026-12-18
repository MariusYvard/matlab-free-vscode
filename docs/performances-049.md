# MATLAB Free 0.49.0 face à la 0.48.0 sur Windows x64

[Rapport interactif](performances-049.html) · [Données du contrôle ciblé](benchmark-049-control.json) · [Comparaison à MATLAB sur Linux](performances.md)

## Ce qui change dans le moteur

Le [cache des produits](../core/src/cache.rs) reconnaît le changement localisé dans une bande de 16 lignes du premier opérande réel dense quand le second reste identique bit à bit. Le moteur recalcule la bande au lieu de cumuler des corrections flottantes. Les autres cas conservent le chemin général. Le [simulateur](../core/src/simulation.rs) réutilise la sortie déjà calculée au début du pas pour le premier étage RK4 des systèmes couplés continus admissibles à pas fixe. Les recalculs restent nécessaires en présence de discontinuités.

## Point de départ

Avant modification, [deux séries de 604 passages](benchmark-049-before.json) ont comparé la 0.47.0 à la 0.48.0. Pour le produit variable natif, les médianes en ms sont 2,5495 → 2,3561 puis 1,3853 → 1,3608. La régression ne se reproduit pas dans ces séries. Pour la simulation portable elles sont 1,6401 → 1,7683 puis 1,1280 → 1,1695. Le ralentissement apparaît dans les deux ordres de démarrage.

## WebAssembly sans worker

Le même processus Node exécute deux instances du moteur avec l’adaptateur Core. Les versions alternent en premier, avec 30 passages de chauffe puis 300 chronométrés pour chaque cas. Pour la [boucle MDL](../examples/feedback.mdl) le temps couvre simulateBinary sans décodage. Pour le [produit variable](../test/perf/drift.m) il couvre le script, sans la récupération de la matrice. Chaque paire donne deux sorties binaires identiques, comparées hors chronomètre. [Échantillons et empreintes](benchmark-049-direct.json).

| Scénario | Médiane 0.48 → 0.49 en ms | p95 0.48 → 0.49 en ms |
|---|---:|---:|
| Simulation | 0,1712 → 0,1782 | 1,0032 → 0,6962 |
| Produit variable | 0,7646 → 0,4207 | 1,7141 → 1,3902 |

Le produit ne modifie que le dernier élément de A. La baisse de médiane ne vaut pas pour des matrices entièrement renouvelées. La simulation a une médiane légèrement plus haute malgré un p95 plus bas.

## Mesures avec le worker

Les trois campagnes portent sur les paquets extraits de [0.48.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50278453821) et de [0.49.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50299612348). Le [correctif final](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50301441755) concerne la prévisualisation HDF5. Les fichiers worker.js et mfv_core.wasm des deux éditions comparées sont identiques entre le banc et la livraison. Le fichier extension.js contient le correctif. Les 24 octets différents dans le binaire Windows concernent les horodatages PE et l’identifiant de débogage CodeView. Sur Intel(R) Core(TM) Ultra 7 258V, Node v24.22.2, chaque campagne vérifie 5 227 115 composantes par moteur, répétitions comprises. L’écart maximal entre versions est nul sur ces contrôles.

Nombre de scénarios à chaud où la 0.49.0 est plus rapide. La charge du poste a varié pendant les essais, avec une compilation Rust en parallèle au début de la première campagne. Les deux premières campagnes mesurent aussi les effets de cette charge et des tests locaux. La variation entre campagnes interdit une extrapolation à un autre poste. Les mesures ne couvrent ni l’activation de VS Code ni le rendu des figures.

| Campagne | WebAssembly médiane | WebAssembly p95 | Natif médiane | Natif p95 |
|---|---:|---:|---:|---:|
| 1 | 8/18 | 7/18 | 12/18 | 14/18 |
| 2 | 10/18 | 9/18 | 8/18 | 7/18 |
| 3 | 8/18 | 10/18 | 8/18 | 7/18 |

Le cas ciblé est la boucle MDL en portable et le produit matriciel variable en natif. Les paires suivantes vont de la 0.48.0 vers la 0.49.0. Les temps sont en millisecondes. Le démarrage inclut le premier calcul. La mémoire résidente est relevée après le scénario mémoire dans le processus Node et ses threads. Elle exclut le processus enfant Rust et ne mesure pas un pic.

| Campagne | Moteur | Démarrage médian | Cas ciblé médian | Cas ciblé p95 | Mémoire en Mio |
|---|---|---:|---:|---:|---:|
| 1 | wasm | 281,1129 → 332,0026 | 41,3493 → 43,1002 | 96,0268 → 115,0309 | 98,2539 → 98,3594 |
| 1 | native | 281,1066 → 218,7843 | 9,8048 → 8,6619 | 57,3396 → 44,1100 | 79,9297 → 79,3594 |
| 2 | wasm | 466,3525 → 472,9380 | 18,8916 → 18,5328 | 51,7045 → 49,7488 | 98,1641 → 97,9023 |
| 2 | native | 415,7607 → 399,3189 | 9,4708 → 9,8114 | 60,7374 → 58,7868 | 79,5625 → 79,4453 |
| 3 | wasm | 207,9502 → 187,1150 | 15,6773 → 19,9411 | 43,0312 → 44,8764 | 97,9844 → 98,0820 |
| 3 | native | 527,2366 → 422,0001 | 1,6455 → 1,4463 | 4,9283 → 4,9714 | 79,5508 → 79,6875 |

## Contrôle avec inversion de l’ordre de démarrage

Chaque paire de résultats rassemble 604 passages après chauffe. Dans la série A la 0.48.0 est lancée en premier. Dans B la 0.49.0 démarre en premier. Les colonnes restent dans le même ordre de versions.

| Moteur | Calcul | Médiane A | Médiane B | p95 A | p95 B |
|---|---|---:|---:|---:|---:|
| wasm | Simulation | 5,9521 → 6,0525 | 0,5454 → 0,5840 | 56,1507 → 64,6957 | 4,3892 → 4,5672 |
| wasm | Produit variable | 1,5257 → 1,0574 | 1,3633 → 0,9159 | 13,9311 → 15,9971 | 5,7274 → 5,0206 |
| wasm | Produit matriciel | 0,2704 → 0,2697 | 0,3372 → 0,4159 | 1,3904 → 1,4834 | 1,5554 → 3,0751 |
| wasm | Réponse indicielle | 0,3249 → 0,3593 | 0,3921 → 0,4239 | 1,1823 → 1,8720 | 2,6334 → 3,4634 |
| native | Produit variable | 16,3886 → 16,2429 | 14,1597 → 13,4630 | 71,6386 → 69,2925 | 52,0693 → 69,3487 |
| native | Produit matriciel | 9,6708 → 9,1073 | 42,2030 → 41,8416 | 36,2482 → 43,7110 | 132,2876 → 141,3863 |
| native | Réponse indicielle | 17,1421 → 17,2311 | 20,2528 → 18,5939 | 47,2857 → 40,3069 | 75,7261 → 72,3247 |

Les trois campagnes montrent une baisse de médiane de 1,3 à 15,8 % sur le produit variable portable et de 2,9 à 10,5 % sur la simulation native. Le produit fixe portable ralentit de 1,8 à 3,8 % et la FFT 997 de 0,7 à 6,9 %. La simulation portable et le produit variable natif changent de sens selon les campagnes. Les contrôles inversés ne permettent pas de conclure à une correction stable des deux régressions initiales. Le coût du worker varie beaucoup plus que le temps direct du moteur. Isoler ces coûts et renouveler le contrôle sur un poste au repos avant de généraliser.

## Reproduire

1. Extraire les deux VSIX portables dans wasm8 et wasm9 et les deux VSIX Windows dans native8 et native9. Chaque dossier doit contenir extension/package.json et extension/out. Installer les dépendances de développement avec `npm ci` dans extension, puis revenir à la racine du dépôt.
2. Copier le [banc](../test/perf/compare046.cjs) dans test/perf/compare049.cjs. Dans la copie, remplacer d’abord 0.46.0 par 0.49.0 puis 0.45.2 par 0.48.0. Exécuter trois fois `node test/perf/compare049.cjs wasm8 wasm9 native8 native9 campagne.html` avec des noms de sortie distincts. Chaque campagne retient 11 démarrages à froid et 3 séries de 5 passages de chauffe puis 31 mesures alternées par cas. Les percentiles sont interpolés sur les 93 valeurs à chaud. Les scripts variables sont contrôlés à chaque paire chronométrée. Pour les entrées fixes le dernier résultat de chaque série est contrôlé. Les simulations incluent le décodage des traces.
3. Pour le contrôle ciblé conserver les scripts simulation, drift, matrix et response en portable, drift, matrix et response en natif. Omettre le démarrage et la mémoire, utiliser quatre séries de dix passages de chauffe et 151 mesures par cas. Inverser les racines pour le second essai dans compare, puis inverser timing pour présenter les paires dans l’ordre des versions.
4. Pour le point de départ, utiliser les paquets 0.47.0 et 0.48.0 avec scalar et drift en natif, large et simulation en portable.
5. Pour les deux essais sans worker, enregistrer le code suivant dans direct.cjs à la racine. Exécuter `node direct.cjs wasm8 wasm9`.

```js
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const {createHash}=require('node:crypto')
const {buildSync}=require(path.resolve('extension/node_modules/esbuild'))
const code=buildSync({entryPoints:['extension/src/Core.ts'],bundle:true,platform:'node',write:false}).outputFiles[0].text
const results={}
for(const key of ['simulation','drift']){
 const src=fs.readFileSync('test/perf/drift.m','utf8')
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
