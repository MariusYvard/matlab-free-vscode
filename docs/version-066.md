# MATLAB Free 0.66.0 · deuxième candidat

> Rectificatif R2 · La durée `paint-last` mesure la sortie texte de `disp` après `runSection`. Les écarts de +36,3 % et +4,6 % ne renseignent pas sur la rotation. Les rotations R2 dans Chromium sont une série distincte. Voir les [mesures corrigées et le comparatif R3](performances-066-r3.md).

Révision fonctionnelle [00662fe](https://github.com/MariusYvard/matlab-free-vscode/commit/00662fed17c01abf829f7f07ab6535d1750cf586) issue de la 0.65 R3. [Compilation des six VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826521) et [références MATLAB, Simulink et Simscape](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826499). Aucune publication Marketplace. La compatibilité reste partielle.

## Essayer la version

1. Dans [project066](../examples/project066/measure066.m), tester les propriétés contrôlées et le calcul par colonnes. Les récurrences arithmétiques simples utilisent un programme à registres. Les boucles avec appels et contrôle de flux restent interprétées.
2. Exécuter [science066.m](../examples/science066.m) pour explorer matrices structurées, statistiques et signal. La commande **MATLAB : Parcourir les appels comparés à MATLAB** ouvre hors ligne une des 477 observations de la référence R3.
3. Simuler les [voies vectorielles](../examples/sim066.mdl) et les [jonctions thermiques](../examples/thermal_sim066.mdl). Explorer les signaux, les deux surfaces synchronisées et l’intervalle du Scope dans les [outils de mesure](figures-066.md).

## Qualification et limites

- 558 tests Rust réussis, 2 ignorés. Sur Node 26.15.1 sous Windows, 220 tests portables et 223 tests natifs réussis. Les trois cas réservés au natif sont ignorés en mode portable. Les 6 441 correspondances archivées sont vérifiées dans un seul test Rust.
- [Calcul](calcul-066.md) · 412/412 sorties historiques, 97 sorties scientifiques du lot 066, 10 millions de valeurs denses par mode. [Signatures](signatures-066.md) · 7 399 accords sur 13 827 tentatives du balayage exploratoire, y compris les refus. [Corpus](couverture-066.md) · 63 résultats observables pour 419 scripts isolés. Aucun pourcentage général de parité n’en découle.
- [Simulation](simulation-066.md) · 363 valeurs Simulink exactes, 35 035 mesures de réseau dont le temps et 11 000 grandeurs d’énergie dérivées contre les références réelles. Deux réseaux de 3 et 7 états et deux jonctions sans masse. Le contrôle de mK est local, celui de l’écart dans le modèle Simscape est en K.
- [Performances](performances-066.md) · [rapport hors ligne](performances-066.html) · [données](benchmark-066.json). La référence MATLAB provient d’un hôte Linux, la qualification des paquets couvre les six éditions. Sur Windows, 14 profils VS Code, dont 12 chronométrés et deux parcours scientifiques. Les tests Chromium et les noms accessibles ne prouvent pas la restitution vocale NVDA.
- [Architecture](architecture-066.md) · [objets](objets-066.md) · [comparatif documentaire](comparatif-066.md).

## Ce qui progresse et ce qui reste ouvert

La part de résultats reproduits parmi les 11 116 tentatives ayant donné une valeur sous MATLAB passe de 53,10 % en 0.65 R3 à 66,56 % en 0.66 R2. Les fonctions de construction de matrices, le traitement des types et les opérations sur les ensembles apportent une partie des 1 496 nouveaux accords. Aucun des 5 903 anciens accords n’est perdu. Sur les projets réels, la sélection isolée donne toujours 63 scripts avec un tracé ou une variable non vide. Le nombre de projets fonctionnant entièrement reste à établir.

| Objectif étendu | Mesure sur cette version |
|---|---|
| 3 500 noms détectés et 2 000 comparés | 389 sondes simples positives. 266 noms soumis au balayage, 261 avec sortie MATLAB et 240 avec au moins un accord. |
| 5 000 signatures distinctes | 6 739 formes de données exécutées, dont 6 486 avec au moins un accord. La déduplication des signatures documentaires reste à établir. |
| 4 000 tests Rust et 1 000 Node | 558 tests Rust passés. La suite Node contient 223 tests. Les différents modes rejouent les mêmes cas. |
| 10 millions de valeurs | Atteint sur une grille de 40 expressions. Les modes ne s’additionnent pas. |
| 1 000 projets et 15 000 scripts | 1 000 dépôts inventoriés, 5 804 scripts distincts, 419 exécutés en isolation. |
| 300 blocs et 120 composants qualifiés | [35 intitulés Simulink et 18 Simscape](blocs-066.md) présents à la racine des 25 modèles SLX. Ces décomptes ne certifient pas les types individuellement. |
| 30 familles de bibliothèques | Contrôles par appel. Aucun décompte de familles entièrement compatibles. Les composants propriétaires ne sont pas redistribués. |
| 5 campagnes sur 6 éditions | Atteint. 5 000 appels par série critique et 20 000 sur les séries longues. |

La récurrence scalaire gagne de 93,9 à 97,6 % au P95 sous Node 24.24.0. Sur les 108 autres combinaisons critiques, longues ou worker hors profil, 41 P95 augmentent. L’affichage du texte de disp dans VS Code subit des hausses de 36,3 % en natif et de 4,6 % en portable sur un poste chargé. Les contrôles Chromium isolés et les essais d’ordre de la FFT Windows restent documentés à part. La correction globale des régressions reste ouverte.

### Six priorités proposées pour la suite

1. Préserver la forme et le type des tableaux vides à travers les opérations, les trames et la restauration.
2. Traiter les refus fréquents, les options et les erreurs des intégrales cumulées, des lois statistiques et des opérations logiques.
3. Étendre l’exécution des projets à plusieurs fichiers, aux chemins de packages et aux classes, avec sorties MATLAB de contrôle.
4. Isoler les latences du GC, de l’IPC et du calcul des FFT. Profiler les petits produits Linux x64 et les matrices Apple Silicon.
5. Mesurer les rotations dans VS Code avec charge contrôlée, suivre les délais du rendu et vérifier la restitution NVDA.
6. Élargir la couverture des sous-systèmes, des bus et des contraintes non linéaires, avec erreurs et énergies contrôlées par composant.

## Paquets du workflow

Chaque lien désigne l’archive GitHub Actions contenant le paquet. Le téléchargement GitHub peut exiger une connexion et les artefacts expirent. Le VSIX portable et celui de Linux x64 partagent l'archive du job principal.

| Cible | Fichier | SHA-256 |
|---|---|---|
| wasm | [matlab-free-vscode-0.66.0.vsix](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826521/artifacts/18143426476) | `ea2f0cce9f811199cfe1cbe8d56443d34bdf406256d7498dcf399222a291a6bd` |
| linux-x64 | [matlab-free-vscode-linux-x64-0.66.0.vsix](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826521/artifacts/18143426476) | `93689e74c370a87aefd8bc7f1ad64a764e71f3d82a5a30ea15d51ad1d76ff624` |
| darwin-arm64 | [matlab-free-vscode-darwin-arm64-0.66.0.vsix](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826521/artifacts/18144486533) | `fe81e36e42114cff861b4f5f18317f4d3f9d81e3986cbb15f96d378205a98d76` |
| darwin-x64 | [matlab-free-vscode-darwin-x64-0.66.0.vsix](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826521/artifacts/18143377657) | `03e3a9e74e3e0bfe87330b862db3255bb87601a385596d815addbf1539a03906` |
| linux-arm64 | [matlab-free-vscode-linux-arm64-0.66.0.vsix](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826521/artifacts/18142941977) | `ca95462c443960dd9c3c4bda03658a200c0ae4d82aa3e972f9c2470f1606ceb0` |
| win32-x64 | [matlab-free-vscode-win32-x64-0.66.0.vsix](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826521/artifacts/18141768697) | `41fe4a444ef49342b6c13107329143e35f96b5eca4c2e1d3191df5226a4ede64` |
