# MATLAB Free 0.51.0 · mesures du 21 décembre 2026

[Rapport interactif hors ligne](performances-051.html) · [Workers Windows](benchmark-051.json) · [Comparaisons directes](benchmark-051-native.json) · [MATLAB sur Linux](performances.md) · [Données MATLAB](benchmark-0.51.0.json)

## Résultat principal

La 0.51.0 réduit le temps médian de multiplication quand une seule bande de lignes change sur les cinq plateformes natives, dans les trois campagnes complètes, ainsi que dans la mesure WebAssembly locale. Avec trois bandes modifiées, la médiane baisse dans 14 des 15 paires natives de ces campagnes. Sur Linux x64, elle augmente de 6,6 % puis diminue de 18,4 % et 16,7 %. Les trois P95 correspondants diminuent. Sur les quinze paires, le P95 baisse quinze fois pour trois bandes et quatorze fois pour une seule. Le scénario dépend de la réutilisation d’un opérande droit inchangé.

La SVD variable de taille 40 × 40 reste un point faible. Sa médiane augmente sur les deux Linux et les deux macOS à chaque campagne complète, jusqu’à 6,8 % sur Linux ARM64. Elle baisse sur Windows hébergé. En direct portable elle augmente de 6,7 %. Pour la FFT complexe de longueur 997, elle augmente de 4,9 % en WebAssembly direct et de 2,8 à 3,1 % en Windows hébergé. Les mêmes scripts avec worker sous Windows local donnent des baisses pour la FFT. Le solveur et la simulation présentent aussi des hausses selon le mode. Aucune conclusion de gain global.

### Changements du moteur

- Le [cache](../core/src/cache.rs) conserve la matrice droite préparée après vérification bit à bit de l’opérande. Les bandes passent de 16 à 8 lignes. Le [produit](../core/src/matrix.rs) recalcule les lignes concernées sans accumuler de corrections successives. Il revient au produit complet au-delà des limites, notamment de quatre bandes ou de la moitié de la hauteur. Cette optimisation peut garder une copie réelle supplémentaire de la matrice droite en mémoire.
- La substitution réelle avec un seul second membre jusqu’à 256 lignes utilise un tampon local. En cas de résultat non fini, le chemin général reste disponible.
- La [SVD réelle](../core/src/linalg/real.rs) traite des groupes de quatre éléments et sélectionne AVX2 à l’exécution sur x64 compatible. La vectorisation effective dépend du compilateur sur ARM64 et WebAssembly SIMD. Le [cache FFT](../core/src/fourier.rs) consulte le dernier plan en premier. Aucun nouveau calcul GPU, chemin AVX-512 ou backend NEON dédié.
- Les paires comparent deux versions complètes. On ne peut pas attribuer une variation à un changement individuel sans le désactiver isolément.

## Exécutables extraits et WebAssembly direct

Les [VSIX 0.50.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50774796521) et [0.51.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50787219677) sont extraits dans des dossiers distincts. Chaque paire alterne l’ordre sur une même machine. Le [banc natif](../test/perf/pipes051.py) mesure l’appel à mfv-worker, tubes et réponse inclus, sans ordonnancement par le worker JavaScript. Le portable direct utilise Core dans Node. Ces durées excluent la récupération de la matrice de contrôle, le démarrage et le rendu. La simulation portable inclut la production de ses traces binaires.

Pour chaque scénario et version, 30 passages de chauffe puis 300 chronométrés. Les résultats binaires sont comparés à chaque passage, chauffe comprise. Les SHA-256 des exécutables mesurés correspondent à ceux des VSIX. Les 2 310 comparaisons par série native et les 2 640 comparaisons portables locales concordent. La concordance avec une version antérieure ne suffit pas à valider un résultat scientifique. Le banc [MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50787219664) vérifie séparément 149 800 valeurs sur 16 scénarios. L’oscillateur amorti est un témoin indépendant des modifications du produit, comparé ici entre versions.

[Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50789127291) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50789573643) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50789714283) · [Premier essai incomplet](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50788786465) où unzip manquait sur Windows. L’extraction est désormais assurée par zipfile. Les machines hébergées peuvent varier entre les campagnes.

Variation relative en pourcentage de la médiane puis du P95. Un signe négatif signifie une durée plus courte. Les noms sans suffixe désignent la première campagne complète ou la mesure locale. Les autres séries sont consultables dans le sélecteur du rapport.

| Plateforme | Trois bandes | Une bande | FFT 997 | Solveur | SVD variable | Diffusion | Oscillateur |
|---|---:|---:|---:|---:|---:|---:|---:|
| Windows local | -30.5 % / -8.7 % | -8.9 % / -8.4 % | -3.2 % / -5.3 % | -5.0 % / -7.0 % | +0.4 % / -1.4 % | -9.6 % / -10.1 % | +0.4 % / +16.8 % |
| darwin-arm64 | -23.2 % / -24.1 % | -17.3 % / -23.0 % | -0.7 % / -2.0 % | -5.3 % / -8.8 % | +1.9 % / +1.4 % | -1.2 % / +4.2 % | -0.2 % / -4.2 % |
| darwin-x64 | -17.6 % / -24.4 % | -16.2 % / -18.3 % | -1.0 % / +13.6 % | +0.7 % / -4.9 % | +1.2 % / +14.0 % | +2.1 % / -3.8 % | -0.2 % / -1.6 % |
| linux-arm64 | -21.1 % / -22.9 % | -13.1 % / -16.5 % | -0.2 % / +0.3 % | -5.7 % / -6.2 % | +6.8 % / +6.3 % | +0.4 % / +0.7 % | +0.9 % / -1.1 % |
| linux-x64 | +6.6 % / -4.5 % | -4.0 % / -3.3 % | -0.4 % / -1.1 % | -0.7 % / -0.2 % | +2.7 % / +7.2 % | -0.5 % / -0.2 % | -1.3 % / -2.3 % |
| win32-x64 | -14.2 % / -1.8 % | -15.4 % / -18.3 % | +2.9 % / -1.7 % | +2.5 % / +4.1 % | -2.7 % / -1.1 % | +2.4 % / +4.3 % | +5.2 % / +8.9 % |
| WebAssembly local | -23.8 % / -17.6 % | -13.1 % / -8.5 % | +4.9 % / +0.4 % | -1.2 % / +16.3 % | +6.7 % / -0.9 % | -0.8 % / -2.6 % | — |

## Windows local avec worker

Intel Core Ultra 7 258V, Node v24.22.2. Les modes sont forcés séparément. Chaque paire a vérifié 6 751 595 composantes, écart maximal nul. À chaud, les médianes baissent dans 11 cas sur 20 en natif et 8 sur 20 en portable. Les P95 baissent respectivement dans 14 et 11 cas. Après cinq produits 256 × 256, la mémoire résidente de Node passe entre versions de 72,1 à 72,2 Mio en natif et de 90,6 à 90,3 Mio en portable. Ce sont des instantanés hors processus Rust et VS Code.

Onze démarrages par version avec premier calcul scalaire. À chaud, trois séries de cinq passages de chauffe et 31 mesures par scénario. Les caches des sessions restent actifs. Les durées incluent les communications et le décodage des traces de simulation. Les matrices de contrôle sont récupérées hors chronomètre. L’activation de VS Code, le rendu et la reprise après interruption ne sont pas mesurés. Aucun seuil de significativité n’est appliqué. La charge et la fréquence du processeur peuvent varier.

Médianes puis P95 en millisecondes, dans l’ordre 0.50.0 → 0.51.0.

| Cas | Natif avec worker | WebAssembly avec worker |
|---|---:|---:|
| DÃ©marrage et premier scalaire | 74,8585 → 75,0350 / 81,3743 → 76,7373 | 42,2514 → 41,0622 / 45,9251 → 44,0476 |
| Scalaire Ã  chaud | 0,2155 → 0,2166 / 0,4853 → 0,4434 | 0,0414 → 0,0423 / 0,0918 → 0,1099 |
| Boucle et condition | 0,3048 → 0,3206 / 0,5867 → 0,6135 | 0,1880 → 0,1930 / 0,5729 → 0,4688 |
| Produit 128 Ã— 128 | 0,2788 → 0,2921 / 0,4865 → 0,4935 | 0,1168 → 0,1090 / 0,3340 → 0,3598 |
| Produit 256 Ã— 256 | 0,4141 → 0,3819 / 0,7539 → 0,6334 | 0,2714 → 0,2835 / 0,5654 → 0,5396 |
| Puissance matricielle | 0,3504 → 0,3333 / 0,5614 → 0,5895 | 0,1376 → 0,1105 / 0,5951 → 0,5961 |
| FFT fixe | 0,7420 → 0,7642 / 0,9618 → 0,9394 | 0,2375 → 0,2409 / 0,5768 → 0,5389 |
| Filtrage | 1,1464 → 1,1494 / 1,3530 → 1,4526 | 0,4596 → 0,4819 / 0,8375 → 0,7238 |
| SVD fixe | 0,2476 → 0,2626 / 0,5083 → 0,4978 | 0,1159 → 0,1310 / 0,6501 → 0,9755 |
| RÃ©ponse indicielle | 0,4534 → 0,4423 / 0,5793 → 0,6169 | 0,2374 → 0,2216 / 0,5170 → 0,4166 |
| Boucle de rÃ©troaction MDL | 0,4500 → 0,4551 / 0,6492 → 0,6781 | 0,3587 → 0,3666 / 0,6858 → 0,7102 |
| Produit variable | 0,8920 → 0,8721 / 1,0981 → 1,0967 | 0,3422 → 0,2998 / 0,6046 → 0,5452 |
| FFT Ã  une frÃ©quence variable | 0,7246 → 0,7024 / 0,9015 → 0,8668 | 0,4846 → 0,4441 / 0,7252 → 0,6509 |
| SystÃ¨me linÃ©aire | 0,2704 → 0,2646 / 0,5115 → 0,4725 | 0,2004 → 0,1972 / 0,4169 → 0,3816 |
| Produits vectoriels | 0,2105 → 0,2188 / 0,5113 → 0,4784 | 0,1197 → 0,1255 / 0,3480 → 0,3504 |
| FFT Ã  deux frÃ©quences variables | 0,7088 → 0,7000 / 0,9336 → 0,8716 | 0,4698 → 0,4780 / 0,6263 → 0,7128 |
| FFT complexe 997 | 0,3416 → 0,3030 / 0,5877 → 0,4999 | 0,2760 → 0,2595 / 0,4577 → 0,4244 |
| SVD variable | 0,3926 → 0,3772 / 0,5913 → 0,5841 | 0,4458 → 0,4603 / 0,5950 → 0,6188 |
| SVD et rang | 0,4276 → 0,3877 / 0,6834 → 0,6368 | 0,4037 → 0,4079 / 0,6275 → 0,5830 |
| Produit Ã  trois bandes variables | 1,3827 → 0,9315 / 1,9299 → 1,2700 | 0,5834 → 0,4989 / 0,7584 → 0,6661 |
| Diffusion pÃ©riodique | 0,3645 → 0,3725 / 0,6168 → 0,5824 | 0,3726 → 0,3776 / 0,5453 → 0,5804 |

## Reproduction

Extraire chaque archive dans un répertoire contenant extension/out. Depuis la racine du dépôt avec les dépendances de développement de l’extension installées, utiliser des dossiers de résultats vierges. Le script Windows produit la partie workers et son JSON. La partie directe du rapport publié rassemble les résultats de plusieurs machines.

```powershell
$env:MFV_COMPARE='051'
node test/perf/compare046.cjs wasm50 wasm51 native50 native51 workers.html
python test/perf/pipes051.py native50 native51 > native.json
```

[Workflow manuel des cinq plateformes](../.github/workflows/native-pairs.yml). Pour le portable direct, copier le bloc suivant à la racine sous le nom direct051.cjs puis lancer `node direct051.cjs wasm50 wasm51 > direct.json`.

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
