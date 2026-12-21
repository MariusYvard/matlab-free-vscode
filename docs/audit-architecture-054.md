# Audit d’architecture et d’organisation · MATLAB Free 0.54.0

**21 décembre 2026 · [arbre de référence 98689c5](https://github.com/MariusYvard/matlab-free-vscode/tree/98689c5)**

La séparation entre le moteur Rust, les interfaces VS Code et les anciens modes est solide. Les principaux risques de maintenance se trouvent dans le contrat binaire implicite, le regroupement de responsabilités dans les gros modules et la reproduction des mesures. Je recommande de conserver un seul dépôt et une seule bibliothèque Rust pour les six distributions, puis de découper les responsabilités en modules internes testables. Le découpage en bibliothèques indépendantes ne se justifie pas encore au regard des dépendances communes.

## Trajet d’une requête

```mermaid
flowchart TD
  V["VS Code • commandes, tests, débogueur"] --> T["RustTools • fichiers, orchestration"]
  T --> S["RustSession • file, journal, reprise"]
  S --> L["ScalarSession • petits calculs locaux"]
  S --> W["worker.ts • routage et repli"]
  L --> C["Core.ts • ABI WebAssembly"]
  W --> C
  W --> N["Native.ts • processus et tubes"]
  N --> H["Rust handle • opérations numérotées"]
  C --> H
  H --> I["Session • interpréteur et caches"]
  H --> M["Simulation et traces"]
  I --> K["Algèbre, FFT, automatique"]
  I --> F["MAT et tables"]
  M --> B["Réponses binaires, métadonnées JSON"]
  I --> B
  B --> S
  T --> D["Lecteurs bornés LargeMat / LargeHdf"]
  D --> S
  S --> U["Variables et figures dans VS Code"]
```

Le worker natif et la voie portable partagent le répartiteur Rust. L’état d’un calcul n’est pas librement interchangeable entre moteurs. Le routage conserve le moteur de l’espace de travail pour les opérations qui lisent ses variables. Les simulations autonomes peuvent être traitées séparément. Un état scalaire local rejoint le worker par copie de session lors de la première opération incompatible. Voir [RustSession](../extension/src/RustSession.ts), [worker](../extension/src/worker.ts), [Core](../extension/src/Core.ts), [Native](../extension/src/Native.ts) et [handle](../core/src/lib.rs).

## Résultats mesurés

L’arbre du commit compte 791 fichiers et 75 341 177 octets de contenu suivi, avant ajout de ce rapport et de ses mesures. Ce total exclut les artefacts ignorés, les dépendances installées et l’historique Git. Il ne représente ni la taille d’un clone compressé ni celle du VSIX.

| Chemin | Fichiers | Octets | Responsabilité |
|---|---:|---:|---|
| core/src | 72 | 930 133 | Bibliothèque, CLI et protocole Rust |
| core/tests | 60 | 212 399 | Tests d’intégration Rust |
| extension/src | 43 | 519 555 | Hôte, worker et vues |
| extension/test | 38 | 332 671 | Tests Node, VS Code et navigateur |
| test | 94 | 202 369 | Références externes, interopérabilité, mesures |
| examples | 149 | 126 275 | Projets, simulations et démonstrations |
| interop | 4 | 6 066 | Contrats et échanges |
| legacy | 61 | 236 025 | Compatibilité historique isolée |
| docs | 241 | 72 485 923 | Guides, rapports et données brutes |
| .github/workflows | 7 | 25 271 | Contrôles, compilation et diffusion |

- Les 58 fichiers benchmark-* et 40 fichiers performances-* totalisent 70 737 094 octets, soit environ 94 % du contenu suivi. Les [règles de packaging](../extension/.vscodeignore) limitent le VSIX aux fichiers d’exécution, présentations et mentions légales. Aucune suppression de donnée historique.
- L’analyse des trois entrées esbuild de l’édition portable retrouve les 43 sources, 86 liens internes et aucun cycle de modules d’exécution. L’entrée extension traverse 36 modules, le worker 3 et le viewer 11, avec recouvrement. Le graphe ne couvre pas les relations dynamiques via messages, les types effacés à la compilation et les chemins interactifs.
- CompatibilityScan est importé par 8 modules et RustSession par 7. Le manifeste ne déclare aucune dépendance npm de production. Les 36 commandes distinctes ont toutes un titre résolu dans les deux fichiers de localisation. Cela ne garantit pas la traduction de chaque message du produit.
- Les modules les plus longs sont simulation.rs (2 373 lignes), script.rs (1 566), matrix.rs (1 123), linalg.rs (1 058) et electrical.rs (933). Côté TypeScript, Debugger.ts (724), viewer.ts (636), RustTools.ts (538) et RustSession.ts (494) concentrent les comportements transverses. La longueur signale où examiner les responsabilités. Elle ne constitue pas un indice de défaut à elle seule.

## Constats, corrections et décisions proposées

| Priorité | Risque observé | Changement 0.54 ou mesure proposée | Critère de vérification |
|---|---|---|---|
| P1 | L’ordre de la liste des opérations TypeScript fixe directement les numéros utilisés en Rust. Un décalage change le sens des messages. | **Fait** · [registre de 36 identifiants](../interop/operations.json) et [contrôle CI](../test/protocol.py). Ajouter ensuite une version de négociation et des contrats de réponse. | Décalage d’un identifiant détecté avant compilation. Le contrôle actuel examine les branches du match, sans prouver la sémantique des charges utiles. |
| P1 | Les règles de mutation, de repli, de transfert et de rejeu sont réparties entre RustSession et worker. | **Partiel** · l’arrêt pendant la résolution d’un fichier interrompt l’attente et ignore le résultat tardif. Regrouper les métadonnées de mutation et d’isolation dans le registre. | Même session après arrêt, journal saturé, import et panne du processus. |
| P1 | La mesure d’une simulation répétée peut refléter surtout le cache. | **Fait** · horizon variable dans les bancs [direct](../test/perf/direct054.cjs) et [worker](../test/perf/compare046.cjs). La trame autonome est limitée à une clé de 64 Kio et une sortie de 256 Kio par session. | Contrôler à chaque passage la sortie et séparer les résultats identiques des recalculs. |
| P1 | Les tests qui assimilent un élément de langage non pris en charge à une erreur deviennent fragiles. | **Fait** · gain en boucle fermée, erreurs distinctes sur périodes et signes, identifiant inconnu distinct de missing. Cargo poursuit les suites après échec avec --no-fail-fast. | L’échec reste bloquant. Contrôler le contenu numérique en plus du statut. |
| P2 | Le moteur associe construction du graphe, validation, événements et intégration dans simulation.rs. | **Partiel** · extraction du [pas RK4](../core/src/simulation/rk4.rs) et du [cache binaire](../core/src/simulation/frames.rs). Extraire ensuite la planification des discontinuités et la construction du réseau. | Résultats constants, discontinuités, modèles hybrides et budgets inchangés. |
| P2 | La gestion des produits denses, de l’indexation et des fonctions élémentaires est mêlée dans matrix.rs. | **Fait sur les produits** · [noyaux séparés](../core/src/matrix/product.rs). Poursuivre la séparation des solveurs. | Tests d’alias, comparaison binaire, changements de bandes disjointes et entrées complexes. |
| P2 | Les versions sont répétées dans des scripts et des workflows. Les anciens noms de bancs entraînent un risque de collision. | **Partiel** · suppression des ternaires de versions imbriqués dans compare046.cjs. Le banc ABI historique et direct054.cjs ont chacun leur point d’entrée. Centraliser les commandes dans une recette versionnée. | Relancer deux versions à partir de VSIX conservés, sans réécrire leurs scripts. |
| P2 | La CI répartit le même inventaire de tests Node entre plusieurs fichiers. Les journaux GitHub signalent un remplacement automatique du runtime Node 20 par Node 24 pour certaines actions. | Mutualiser les commandes npm et qualifier les mises à niveau des actions dans une branche dédiée. Préserver les permissions du workflow de publication. | Même inventaire sur les six éditions, test de publication désactivé et installation sur les hôtes cibles. |
| P2 | La majorité du poids Git provient des preuves et rapports cumulés. | **Partiel** · rapport 0.54 autonome avec données incorporées compressées, une seule copie des trois séries locales. À terme, manifester les historiques par somme de contrôle et les conserver dans des archives durables avant toute migration. | Comparer les téléchargements JSON aux données originales et vérifier le rapport hors connexion. |
| P3 | Les anciens modes ne doivent pas entrer dans les paquets autonomes. | Conserver legacy et [son workflow dédié](../.github/workflows/legacy.yml). Garder les exemples hors du chemin d’activation. | Contrôler les archives, le graphe du bundle et les mentions de licence. |

## Reproduire les constats

Dans une copie du commit 98689c5 avec les dépendances de développement installées, exécuter `python test/protocol.py`. Enregistrer ensuite ce bloc dans un fichier temporaire .cjs et l’exécuter avec Node depuis la racine. Les tailles Git utilisent les blobs et les longueurs de source utilisent les fichiers de la copie de travail. Le test ne lance pas l’extension.

```js
const fs=require('node:fs'),path=require('node:path')
const {execFileSync}=require('node:child_process')
const esbuild=require(path.resolve('extension/node_modules/esbuild'))
const root=execFileSync('git',['ls-tree','-rlz','HEAD']).toString().split('\0').filter(Boolean)
const files=root.map(x=>{const [key,file]=x.split('\t');return [file,Number(key.trim().split(/\s+/).at(-1))]})
const groups=['','core/src/','core/tests/','test/','docs/','docs/benchmark-','docs/performances-','examples/','interop/','legacy/','extension/src/','extension/test/','.github/workflows/']
for(const folder of groups){
 const list=files.filter(([p])=>p.startsWith(folder))
 console.log(folder||'TOTAL',list.length,list.reduce((a,[,size])=>a+size,0))
 if(folder.endsWith('/src/'))console.log(list.filter(([p])=>/\.(ts|rs)$/.test(p)).map(([p])=>[fs.readFileSync(p,'utf8').trimEnd().split('\n').length,p]).sort((a,b)=>b[0]-a[0]).slice(0,5))
}
const inputs={},roots={}
for(const [file,platform] of [['extension','node'],['worker','node'],['viewer','browser']]){
 const result=esbuild.buildSync({entryPoints:['extension/src/'+file+'.ts'],platform,bundle:true,write:false,metafile:true,external:['vscode'],define:{MFV_TARGET:'""'},minify:true})
 Object.assign(inputs,result.metafile.inputs)
 roots[file]=Object.keys(result.metafile.inputs)
 console.log(file,roots[file].length,result.outputFiles[0].contents.length,'bytes',roots[file].filter(f=>!f.startsWith('extension/src/')))
}
const nodes=Object.keys(inputs)
const links=k=>inputs[k].imports.filter(i=>!i.external&&inputs[i.path]).map(i=>i.path)
const reach=k=>{const s=new Set(),todo=[k];while(todo.length){const x=todo.pop();if(!s.has(x)){s.add(x);todo.push(...links(x))}}return s}
const cycles=nodes.map(k=>[...reach(k)].filter(y=>reach(y).has(k)).sort()).filter(v=>v.length>1)
console.log('total',nodes.length,'edges',nodes.reduce((n,k)=>n+links(k).length,0),'cycles',[...new Set(cycles.map(group=>group.join(' ')))])
console.log('common',nodes.filter(f=>roots.worker.includes(f)&&roots.extension.includes(f)))
console.log('outside',files.filter(([f])=>f.startsWith('extension/src/')&&f.endsWith('.ts')&&!nodes.includes(f)))
console.log('largest fan-in',nodes.map(k=>[nodes.filter(f=>links(f).includes(k)).length,k]).sort((a,b)=>b[0]-a[0]).slice(0,5))
console.log('top',files.sort((a,b)=>b[1]-a[1]).slice(0,5))
```

## Épreuve du registre

Sur une copie temporaire, permuter run et inspect puis, séparément, remplacer le code 35 par 85 déclenche bien un échec du vérificateur de protocole. Avec la copie d’origine il réussit. Ce test contrôle l’identité des opérations. Il ne prouve pas l’équivalence de toutes les charges utiles.
