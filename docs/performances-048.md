# MATLAB Free 0.48.0 face à la 0.47.0 sur Windows x64

[Rapport interactif](performances-048.html) · [Données du contrôle ciblé](benchmark-048-control.json) · [Comparaison à MATLAB sur Linux](performances.md)

## Ce qui change dans le moteur

Le [calcul RK4](../core/src/control.rs) évite le traitement matriciel générique pour certains systèmes continus à une entrée et une sortie, d’ordre 1 ou 2. La demande d’une trajectoire des états conserve le calcul général. Un test Rust compare les deux chemins sur des pas non uniformes et des entrées variables.

Le [script de réponse indicielle](../test/perf/response.m) est mesuré dans le même processus Node, adaptateur TypeScript Core et WebAssembly inclus, sans worker. Le premier moteur change à chaque paire. Après 30 passages de chauffe par version et 300 mesures, la médiane passe de 0,315 à 0,145 ms et le p95 de 1,009 à 0,453 ms. Les 660 lectures binaires donnent la même empreinte SHA-256. La lecture et le contrôle de cette empreinte sont hors chronomètre. [Échantillons et empreinte](benchmark-048-wasm.json).

## Mesures avec le worker

Les trois campagnes portent sur les paquets extraits de [0.47.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50268992581) et de [0.48.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50277381264). La [compilation finale](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50278453821) suit une correction du test Windows sur la casse du lecteur. Les fichiers extraits sont identiques, à l’exception de 24 octets de métadonnées de compilation dans l’exécutable Windows. Ces différences sont limitées aux horodatages PE et à l’identifiant CodeView. Les contrôles de parité sont rejoués sur la livraison finale. Sur Intel(R) Core(TM) Ultra 7 258V, Node v24.22.2, chaque campagne vérifie 5 227 115 composantes par moteur, répétitions comprises. L’écart maximal entre versions est nul sur ces contrôles.

Nombre de scénarios à chaud où la 0.48.0 est plus rapide. La charge du poste a varié pendant les tests Rust et les contrôles d’interface. Les mesures ne couvrent ni l’activation de VS Code ni le rendu des figures.

| Campagne | WebAssembly médiane | WebAssembly p95 | Natif médiane | Natif p95 |
|---|---:|---:|---:|---:|
| 1 | 11/18 | 9/18 | 10/18 | 6/18 |
| 2 | 8/18 | 7/18 | 13/18 | 10/18 |
| 3 | 12/18 | 12/18 | 9/18 | 11/18 |

Les paires suivantes vont de la 0.47.0 vers la 0.48.0. Les temps sont en millisecondes. Le démarrage inclut le premier calcul. La mémoire résidente est relevée après le scénario mémoire dans le processus Node et ses threads. Elle exclut le processus enfant Rust et ne mesure pas un pic.

| Campagne | Moteur | Démarrage médian | Réponse médiane | Réponse p95 | Mémoire en Mio |
|---|---|---:|---:|---:|---:|
| 1 | wasm | 276,0699 → 278,8210 | 20,1059 → 19,6283 | 41,3885 → 46,4694 | 96,7695 → 96,9336 |
| 1 | native | 370,3188 → 365,0336 | 1,8766 → 1,6138 | 5,9102 → 6,1089 | 77,7734 → 77,9570 |
| 2 | wasm | 446,6081 → 503,3949 | 3,7006 → 2,8615 | 6,8683 → 7,0597 | 95,1758 → 96,7891 |
| 2 | native | 222,6901 → 286,7158 | 1,4787 → 1,1521 | 2,7426 → 2,3873 | 78,7344 → 78,6797 |
| 3 | wasm | 126,9435 → 123,5403 | 2,0392 → 1,7416 | 7,7065 → 9,5262 | 85,1055 → 84,0273 |
| 3 | native | 810,4167 → 926,1170 | 3,1860 → 2,9098 | 7,5082 → 7,8745 | 78,5859 → 63,0156 |

## Contrôle avec inversion de l’ordre de démarrage

Chaque paire de résultats rassemble 604 passages après chauffe. Dans la série A la 0.47.0 est lancée en premier. Dans B la 0.48.0 démarre en premier. Les colonnes restent dans le même ordre de versions.

| Moteur | Calcul | Médiane A | Médiane B | p95 A | p95 B |
|---|---|---:|---:|---:|---:|
| wasm | Simulation | 1,0919 → 1,2737 | 2,4505 → 2,5632 | 11,9186 → 12,4164 | 24,4157 → 24,5601 |
| wasm | Réponse indicielle | 1,8295 → 1,1398 | 1,8656 → 1,3188 | 19,9171 → 18,3349 | 11,1762 → 8,8434 |
| wasm | FFT à deux fréquences | 0,6462 → 0,6079 | 2,2311 → 1,9048 | 3,3815 → 2,9608 | 10,6226 → 11,4984 |
| wasm | Produit matriciel | 0,3425 → 0,3423 | 0,3925 → 0,3706 | 1,4602 → 1,5732 | 3,6033 → 3,5695 |
| native | Réponse indicielle | 1,3332 → 1,1851 | 1,3063 → 0,9991 | 7,5184 → 8,0560 | 5,3058 → 4,2542 |
| native | FFT de taille 997 | 0,5578 → 0,5452 | 0,7085 → 0,7026 | 2,2773 → 2,4901 | 4,8191 → 4,5923 |
| native | Produit matriciel | 0,8472 → 0,8935 | 0,8280 → 0,8580 | 4,0419 → 3,8554 | 4,3898 → 4,0487 |

**Réponse indicielle.** Avec le worker, sa médiane baisse dans les trois campagnes pour les deux moteurs. Le p95 portable augmente dans les trois campagnes et baisse lors des deux contrôles ciblés. Ces résultats ne prouvent pas une amélioration générale de la latence.

### Ralentissements et répétabilité

La grande matrice portable, le scalaire natif et le produit matriciel variable natif sont plus lents en médiane sur les trois campagnes. La simulation portable est également plus lente sur les deux premières séries ciblées. Un [second contrôle](benchmark-048-retest.json) reprend ces quatre cas avec la même méthode et les deux ordres de démarrage.

| Moteur | Calcul | Médiane A | Médiane B | p95 A | p95 B |
|---|---|---:|---:|---:|---:|
| wasm | Grande matrice | 1,0196 → 0,9965 | 0,6206 → 0,6141 | 13,7120 → 15,2512 | 23,4102 → 25,3717 |
| wasm | Simulation | 0,5318 → 0,5333 | 3,8909 → 3,9724 | 1,7880 → 1,7992 | 25,5355 → 27,2264 |
| native | Scalaire | 0,6833 → 0,6921 | 8,0710 → 8,0254 | 3,9398 → 3,9060 | 31,9242 → 27,0214 |
| native | Produit matriciel variable | 2,2194 → 2,2465 | 3,1386 → 3,4230 | 13,5606 → 14,0586 | 13,3727 → 13,2991 |

Sur ce second contrôle, la grande matrice portable retrouve une médiane légèrement meilleure dans les deux ordres, tandis que son p95 augmente. La simulation portable reste plus lente dans les deux ordres, de 0,3 à 2,1 % en médiane sur cette répétition. Le produit variable natif reste plus lent dans les deux séries de ce contrôle, avec un écart qui varie de 1,2 à 9,1 %. Le scalaire natif varie de +1,3 à −0,6 %. Le traitement des produits variables et la simulation portable restent à isoler sur une machine au repos. Les différences de charge entre séries empêchent de les attribuer au changement de RK4.

## Reproduire

1. Extraire les deux VSIX portables dans wasm7 et wasm8 et les deux VSIX Windows dans native7 et native8. Chaque dossier doit contenir extension/package.json et extension/out. Installer les dépendances de développement avec `npm ci` dans extension, puis revenir à la racine du dépôt.
2. Copier le [banc](../test/perf/compare046.cjs) dans test/perf/compare048.cjs. Dans la copie, remplacer d’abord 0.46.0 par 0.48.0 puis 0.45.2 par 0.47.0. Exécuter trois fois `node test/perf/compare048.cjs wasm7 wasm8 native7 native8 campagne.html` avec des noms de sortie distincts. Chaque campagne retient 11 démarrages à froid et 3 séries de 5 passages de chauffe puis 31 mesures alternées par cas. Les percentiles sont interpolés sur les 93 valeurs à chaud. Les scripts variables sont contrôlés à chaque paire chronométrée. Pour les entrées fixes le dernier résultat de chaque série est contrôlé. Les simulations incluent le décodage des traces.
3. Pour le contrôle ciblé conserver les scripts response, simulation, changing et matrix en portable, response, primefft et matrix en natif. Omettre le démarrage et la mémoire, utiliser quatre séries de dix passages de chauffe et 151 mesures par cas. Inverser les racines pour le second essai dans compare, puis inverser timing pour présenter les paires dans l’ordre des versions.
4. Pour la mesure directe créer un fichier local direct.cjs avec le contenu suivant. Lancer `node direct.cjs wasm7 wasm8` à la racine.

```js
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const {buildSync}=require(path.resolve('extension/node_modules/esbuild'))
const code=buildSync({entryPoints:['extension/src/Core.ts'],bundle:true,platform:'node',write:false}).outputFiles[0].text
const src=fs.readFileSync('test/perf/response.m','utf8')
const engines=process.argv.slice(2).map(p=>{
 const mod={}
 new Function('module','require','__dirname',code)(mod,require,path.resolve(p,'extension/out'))
 return new mod.exports.Core()
})
assert.equal(engines.length,2)
const times=[[],[]]
let digest
for(let i=0;i<330;i++){
 for(const j of (i%2?[1,0]:[0,1])){
    const t=performance.now()
    engines[j].call('run',src)
    const ms=performance.now()-t
    if(i>=30)times[j].push(ms)
    const result=engines[j].call('getMatrix','answer')
    const hash=require('node:crypto').createHash('sha256').update(result).digest('hex')
    digest??=hash
    assert.equal(hash,digest)
 }
}
console.log(JSON.stringify({digest,ms:times.map(raw=>{
 const sorted=raw.slice().sort((a,b)=>a-b)
 const pct=q=>{const x=(sorted.length-1)*q,k=Math.floor(x);return sorted[k]+(sorted[k+1]-sorted[k])*(x-k)}
 return {p50:pct(.50),p95:pct(.95),raw}
})}))
```
