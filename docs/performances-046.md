# Comparaison locale de MATLAB Free 0.45.2 et 0.46.0

[Rapport interactif autonome](performances-046.html) · [Programme de mesure](../test/perf/compare046.cjs) · [Méthode des essais MATLAB sous Linux](performances.md)

Ouvrir le fichier HTML localement dans un navigateur. Les filtres permettent de choisir le moteur, la médiane ou le 95ᵉ percentile et de trier les variations. Le bouton de téléchargement fournit les mesures brutes, les versions et les empreintes SHA-256 des fichiers de calcul utilisés.

## Périmètre

Le programme exécute les workers de quatre VSIX extraits sous Windows x64, en forçant séparément WebAssembly et le binaire Rust. Il confirme le moteur actif pour chaque session. Le temps inclut la communication entre Node et le worker, les éventuels échanges avec le processus natif et la réponse au script. L’activation de VS Code, la sélection automatique du moteur par la session, les caches du panneau, le rendu, l’analyse de compatibilité et le débogueur sont hors périmètre.

- À froid, onze nouveaux workers par version reçoivent chacun une première affectation scalaire. Le chronomètre part avant la création du worker et s’arrête à sa première réponse. Les caches de fichiers du système peuvent rester chauds.
- À chaud, chaque scénario emploie une paire de sessions distinctes et persistantes. Trois séries comportent chacune cinq passages de chauffe et 31 mesures. Les versions alternent en première et seconde position. Les percentiles sont interpolés linéairement au rang `(n − 1) × p` parmi les 93 valeurs conservées.
- Les quinze scripts du [banc existant](../test/perf/) sont conservés. Une affectation scalaire, une boucle conditionnelle de 32 tours dont le résultat doit être 256 et le [modèle de rétroaction](../examples/feedback.mdl) complètent les cas à chaud. Le modèle est lu avant mesure et simulé sur 2 s avec un pas de sortie de 0,01 s. Le décodage des traces est inclus. Le modèle de décroissance du banc MATLAB et Simulink reste spécifique à ce dernier.
- Le programme contrôle les dimensions, le nombre de composantes, les valeurs finies et les écarts. Le seuil par composante vaut `2e-9 + 2e-7 × abs(référence)`. Pour les calculs variables, le transfert et la vérification des résultats suivent chaque paire mesurée, hors chronomètre. Pour les scripts fixes, ils suivent la dernière paire de chaque série. Chaque trace de simulation et chaque premier calcul sont contrôlés. Le rapport est écrit uniquement après validation de toutes les séries.
- La mémoire est la taille résidente du processus Node et de ses threads avant et après cinq produits de matrices 256 × 256 dans un hôte neuf. Cette observation ponctuelle exclut le processus Rust enfant, ne mesure aucun pic et ne permet pas de comparer l’empreinte totale des deux moteurs.

Le contrôle par rapport à la version précédente peut reproduire une même erreur dans les deux versions. La validation indépendante avec MATLAB relève du [workflow numérique](../.github/workflows/numerical.yml). Les durées Windows locales et celles des agents Linux ne sont pas directement comparables.

## Résultats locaux du 18 décembre 2026

Trois campagnes indépendantes sur le même poste Windows x64, Intel Core Ultra 7 258V et Node 24.22.2, ont comparé les mêmes quatre paquets locaux. Le programme ci-dessous produit une paire par lancement. Le rapport publié rassemble les trois sorties dans le sélecteur de campagne. Télécharger le JSON de chaque paire pour accéder à ses échantillons.

Les trois contrôles rendent un écart maximal nul entre versions sur 5 227 115 composantes par moteur et par campagne, répétitions incluses. Parmi les 18 cas à chaud, la médiane des trois variations de p50 est négative dans 10 cas en portable et 12 en natif. Pour le p95, les comptes sont de 9 et 8.

Les durées varient fortement entre campagnes. Sur la boucle avec condition en WebAssembly, la p50 passe de 0,4862 à 3,6023 ms lors de la première campagne, puis de 0,2072 à 0,2076 ms et de 0,2246 à 0,2305 ms lors des suivantes. Le premier écart de 640,9 % ne se reproduit pas. Deux hausses observées sur les trois campagnes méritent un contrôle sur machine dédiée, la SVD fixe en WebAssembly (+14,4 % en médiane) et le filtrage en WebAssembly (+7,0 %). Les données ne permettent pas d’attribuer ces écarts à une modification précise.

Chaque cellule donne les variations de **p50 / p95 en pourcentage** entre 0.45.2 et 0.46.0. Une valeur négative indique un temps plus court. La dernière colonne prend la médiane des trois variations de chaque indicateur, sans agréger les durées de campagnes différentes.

### WebAssembly SIMD

| Scénario | Paire 1 | Paire 2 | Paire 3 | Médiane des variations |
|---|---:|---:|---:|---:|
| Démarrage et premier scalaire | -7,4 / 9,6 | 1,3 / -3,6 | -12,9 / -5,0 | -7,4 / -3,6 |
| Scalaire à chaud | -5,5 / -12,5 | 32,8 / -14,0 | -13,0 / 40,3 | -5,5 / -12,5 |
| Boucle et condition | 640,9 / 34,1 | 0,2 / -38,6 | 2,6 / 9,1 | 2,6 / 9,1 |
| Produit 128 × 128 | -2,1 / -5,1 | 3,0 / -24,3 | -8,3 / -51,8 | -2,1 / -24,3 |
| Produit 256 × 256 | -22,0 / -32,3 | 15,4 / 86,3 | -16,0 / 11,4 | -16,0 / 11,4 |
| Puissance matricielle | 7,6 / -5,2 | -12,6 / -22,3 | -10,2 / -8,0 | -10,2 / -8,0 |
| FFT fixe | 11,7 / 23,3 | -14,9 / 8,9 | -24,2 / -9,2 | -14,9 / 8,9 |
| Filtrage | 6,9 / -5,2 | 8,6 / 36,0 | 7,0 / -7,5 | 7,0 / -5,2 |
| SVD fixe | 15,3 / -4,4 | 6,1 / -9,8 | 14,4 / 30,7 | 14,4 / -4,4 |
| Réponse indicielle | -2,9 / 11,9 | 11,9 / 23,3 | 134,2 / 42,2 | 11,9 / 23,3 |
| Boucle de rétroaction MDL | 2,1 / 16,5 | -19,7 / -7,8 | 29,2 / -7,8 | 2,1 / -7,8 |
| Produit variable | 4,8 / 6,1 | -0,6 / 8,6 | 16,9 / -15,2 | 4,8 / 6,1 |
| FFT à une fréquence variable | -8,9 / -40,4 | 1,2 / -13,0 | -4,2 / -16,2 | -4,2 / -16,2 |
| Système linéaire | -35,0 / -25,5 | 1,4 / 27,3 | 5,3 / 2,1 | 1,4 / 2,1 |
| Produits vectoriels | 5,2 / -6,9 | -8,0 / 41,9 | -0,6 / 0,7 | -0,6 / 0,7 |
| FFT à deux fréquences variables | -3,0 / 5,6 | 1,1 / 16,4 | 2,3 / -22,8 | 1,1 / 5,6 |
| FFT complexe 997 | -4,5 / -8,2 | -37,9 / -52,8 | -11,0 / -18,1 | -11,0 / -18,1 |
| SVD variable | 2,6 / 52,9 | -23,5 / -39,4 | -15,3 / 19,1 | -15,3 / 19,1 |
| SVD et rang | -2,9 / -15,4 | -1,3 / -22,5 | 12,6 / -13,5 | -1,3 / -15,4 |

### Natif Windows x64

| Scénario | Paire 1 | Paire 2 | Paire 3 | Médiane des variations |
|---|---:|---:|---:|---:|
| Démarrage et premier scalaire | 1,5 / -22,6 | -4,4 / -33,2 | 11,3 / 38,3 | 1,5 / -22,6 |
| Scalaire à chaud | -1,5 / -41,1 | 6,4 / 79,3 | 0,9 / 4,9 | 0,9 / 4,9 |
| Boucle et condition | 5,3 / -14,4 | 2,2 / -17,3 | -3,2 / -16,8 | 2,2 / -16,8 |
| Produit 128 × 128 | -0,3 / 52,3 | -5,0 / -3,9 | 6,9 / 24,9 | -0,3 / 24,9 |
| Produit 256 × 256 | -4,6 / -8,0 | 6,9 / 12,1 | 9,8 / 37,4 | 6,9 / 12,1 |
| Puissance matricielle | 1,0 / -1,3 | -5,2 / 15,7 | 0,7 / -14,0 | 0,7 / -1,3 |
| FFT fixe | -0,7 / 4,8 | -7,2 / -16,9 | -5,9 / 12,0 | -5,9 / 4,8 |
| Filtrage | -4,5 / 23,9 | 2,2 / 6,5 | -11,0 / -0,1 | -4,5 / 6,5 |
| SVD fixe | -8,3 / -19,5 | -2,1 / -11,2 | 4,6 / 98,3 | -2,1 / -11,2 |
| Réponse indicielle | 0,7 / 21,3 | -2,0 / -1,6 | 2,4 / -5,9 | 0,7 / -1,6 |
| Boucle de rétroaction MDL | -3,3 / -17,9 | 11,7 / 7,0 | -2,9 / 10,1 | -2,9 / 7,0 |
| Produit variable | -9,0 / -4,1 | -1,2 / 7,0 | -5,4 / 21,2 | -5,4 / 7,0 |
| FFT à une fréquence variable | -10,5 / 25,6 | 8,9 / 2,1 | -13,5 / -0,5 | -10,5 / 2,1 |
| Système linéaire | -2,2 / 10,1 | -4,3 / -12,7 | -5,2 / -3,1 | -4,3 / -3,1 |
| Produits vectoriels | -5,1 / -27,7 | -7,8 / -28,2 | 2,1 / -1,8 | -5,1 / -27,7 |
| FFT à deux fréquences variables | -11,2 / -10,8 | -6,0 / -13,0 | 0,1 / 2,1 | -6,0 / -10,8 |
| FFT complexe 997 | -1,5 / 10,7 | -14,8 / 15,4 | 11,9 / 25,4 | -1,5 / 15,4 |
| SVD variable | 0,2 / 18,0 | -2,4 / -23,3 | -13,4 / 8,4 | -2,4 / 8,4 |
| SVD et rang | -5,2 / -24,9 | 9,1 / 15,0 | 0,7 / -12,6 | 0,7 / -12,6 |

## Reproduire sur Windows x64

Utiliser Node 24, les dépendances de développement de l’extension et les quatre VSIX de confiance. La commande suivante suppose un dossier voisin du dépôt par version, nommé par exemple `MATLAB-Free-0.46.0-VSIX`. Depuis la racine du dépôt sous PowerShell 7, exécuter ce bloc.

```powershell
$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $root | Out-Null
foreach ($version in '0.45.2', '0.46.0') {
    foreach ($suffix in '', '-win32-x64') {
        $vsix = Resolve-Path "../MATLAB-Free-$version-VSIX/matlab-free-vscode$suffix-$version.vsix"
        [IO.Compression.ZipFile]::ExtractToDirectory($vsix.Path, "$root/$version$suffix")
    }
}
node test/perf/compare046.cjs "$root/0.45.2" "$root/0.46.0" `
    "$root/0.45.2-win32-x64" "$root/0.46.0-win32-x64" "$root/rapport.html"
if ($LASTEXITCODE -ne 0) { throw 'Échec des contrôles' }
Write-Output "$root/rapport.html"
```

Le rapport est autonome. Les liens relatifs vers la documentation et le script supposent qu’il se trouve dans le dossier `docs` du dépôt.

## Contre-mesure ciblée

Les écarts de SVD fixe et de filtrage ont motivé un nouvel essai. Quatre paires de workers WebAssembly neufs ont traité 40 échauffements puis 201 mesures chacun, avec inversion de l’ordre de création et alternance de l’ordre des appels. La matrice de sortie a été comparée bit à bit tous les 20 passages. Les nombres sont les médianes de chaque paire, en millisecondes, dans l’ordre 0.45.2 → 0.46.0.

| Cas | Paire 1 | Paire 2 | Paire 3 | Paire 4 |
|---|---|---|---|---|
| SVD fixe | 0,1224 → 0,1165 | 0,0979 → 0,0985 | 0,1713 → 0,1709 | 0,1252 → 0,1257 |
| Filtrage | 0,4859 → 0,4785 | 0,5253 → 0,5271 | 0,5390 → 0,5333 | 0,5787 → 0,5655 |
| SVD variable | 0,2902 → 0,2778 | 0,3677 → 0,3749 | 0,4220 → 0,3455 | 0,4327 → 0,4331 |
| FFT variable à deux fréquences | 0,5478 → 0,5400 | 0,3953 → 0,3960 | 0,4658 → 0,4869 | 0,5172 → 0,4935 |
| Produit 128 × 128 | 0,2010 → 0,1914 | 0,3057 → 0,3074 | 0,2635 → 0,2581 | 0,3137 → 0,2918 |

Les hausses initiales ne se retrouvent pas systématiquement dans ces essais plus longs. Ces observations complémentaires ne remplacent pas les trois campagnes complètes du rapport.

<details>
<summary>Reproduire le contrôle depuis la racine du dépôt</summary>

Enregistrer ce programme dans `confirmation.cjs` à la racine, puis exécuter `node confirmation.cjs chemin-du-dossier-des-extractions`. Le dossier doit contenir les deux sous-dossiers portables décrits plus haut.

```js
// Run from the repository root with the two extracted VSIX folders.
const fs=require('fs'),p=require('path'),assert=require('node:assert/strict')
const {session}=require('./test/perf/worker.cjs')
const worker=v=>p.resolve(process.argv[2],v,'extension/out/worker.js')
const cases=['singular','filtering','varysvd','changing','matrix']
const median=xs=>xs.slice().sort((a,b)=>a-b)[Math.floor(xs.length/2)]
;(async()=>{
let data={}
for(let key of cases){
const src=fs.readFileSync('test/perf/'+key+'.m','utf8')
let runs=[]
for(let j=0;j<4;j++)await session(worker(j%2?'0.46.0':'0.45.2'),async a=>session(worker(j%2?'0.45.2':'0.46.0'),async b=>{
const calls=j%2?[b,a]:[a,b], times=[[],[]]
for(let i=0;i<241;i++){
 const code=(src.includes('pass')?'pass='+(i%31+1)+';\n':'')+src
 for(const h of (i%2?[0,1]:[1,0])){
 const start=performance.now()
 await calls[h]('run',code)
 if(i>=40)times[h].push(performance.now()-start)
 }
 if(i%20===0)assert.deepEqual(await a('getMatrix','answer'),await b('getMatrix','answer'))
}
runs.push(times.map(median))
},{wasm:true}),{wasm:true})
console.log(key,runs)
data[key]=runs
}fs.writeFileSync(p.join(process.argv[2],'confirmation.json'),JSON.stringify(data))
})().catch(e=>{console.error(e.message.slice(0,200));process.exitCode=1})
```
</details>
