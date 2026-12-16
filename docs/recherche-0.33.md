# Compatibilité sur un projet public et pistes techniques

Étude du 16 décembre 2026. Le seul corpus externe exécuté ici est celui de robotique décrit ci-dessous. Les autres projets ont fait l’objet d’une lecture documentaire. Aucun outil étudié n’a été installé pour cette étude. Les bibliothèques déjà présentes sont identifiées dans [Cargo.toml](../core/Cargo.toml). Les licences indiquées concernent les sources consultées. Avant toute redistribution, vérifier la révision retenue, ses dépendances et les mentions à joindre au VSIX.

## Un écart concret sur Modern Robotics

Les neuf fonctions originales proviennent du [dossier MATLAB de NxRLab/ModernRobotics](https://github.com/NxRLab/ModernRobotics/tree/cbd41fdf0bf75dbd5e986d832ae14226964ff0ac/packages/MATLAB/mr), sous [licence MIT](https://github.com/NxRLab/ModernRobotics/blob/cbd41fdf0bf75dbd5e986d832ae14226964ff0ac/LICENSE). Elles restent hors du dépôt et du paquet. Le [test facultatif](../test/modern-robotics.cjs) vérifie leurs identifiants de blobs Git après normalisation des fins de ligne. Il charge ensuite les fonctions par l’opération `project`, réinitialise la session entre les cas et contrôle chaque résidu affiché avec un seuil absolu de 10⁻¹².

| Épreuve | Fonctions | VSIX Windows x64 0.32.0 extrait, en natif et en WebAssembly |
|---|---|---|
| Vecteurs et matrices antisymétriques | `VecToso3`, `so3ToVec`, `Normalize` | 3 sur 3 |
| Rotations et changements de repère | `RotInv`, `TransInv`, `TransToRp`, `RpToTrans`, `Adjoint` | 5 sur 5 |
| Axe hélicoïdal | `ScrewToAxis` | Arrêt à la résolution de `cross` |

Après ajout de `cross`, les **9 cas sur 9** réussissent sur les deux moteurs du [VSIX Windows x64 0.33.0 extrait](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49782924922). Le test porte sur les résidus affichés pour ces neuf entrées.

Pour rejouer, disposer du dossier externe de cette révision et du contenu extrait du VSIX natif de l’hôte. Depuis la racine du dépôt, exécuter la commande suivante avec les deux chemins adaptés.

```sh
node test/modern-robotics.cjs /chemin/ModernRobotics/packages/MATLAB/mr /chemin/vsix/extension/out/worker.js
```

Le test exige les deux moteurs et renvoie un code d’échec dès qu’un cas manque ou diverge. Il contrôle des valeurs analytiques sur des entrées choisies ici. Il ne couvre ni le reste de la bibliothèque, ni sa résolution depuis le disque dans l’éditeur, ni la Robotics System Toolbox.

La 0.33 introduit [`cross(A,B)` et `cross(A,B,dim)`](https://www.mathworks.com/help/matlab/ref/cross.html) dans [le moteur](../core/src/value.rs). Le produit vectoriel opère sur deux tableaux denses de même forme en double précision réelle ou complexe. Le premier axe de longueur trois est choisi si `dim` est omis. Les autres axes définissent les lots de vecteurs. Le moteur conserve la forme et ne conjugue aucun argument. Les vecteurs d’orientations différentes, tableaux creux, logiques, vides et le type `single` restent hors couverture. Les [tests Rust](../core/tests/cross.rs) vérifient aussi les entrées invalides et la conservation des variables sources.

## Ce que les projets étudiés apportent

| Projet et licence observée | Application possible et limite |
|---|---|
| [MathWorks](https://github.com/mathworks) et [extension VS Code](https://github.com/mathworks/MATLAB-extension-for-vscode/blob/main/LICENSE) sous MIT avec composants tiers | Comparer navigation, analyse et exécution de sections. Chaque autre dépôt ou soumission File Exchange demande sa propre vérification. La licence de l’extension ne couvre pas les produits MATLAB. |
| [rust-anything](https://github.com/erkamyaman/rust-anything), MIT | Lors d’un déplacement de logique de TypeScript vers Rust, rejouer les mêmes entrées et comparer aussi erreurs, formes et état après exécution. La comparaison avec l’ancienne version seule peut perpétuer un défaut. |
| [fast-anything](https://github.com/EL4CTEO/fast-anything/blob/main/Cargo.toml), MIT ou Apache-2.0 | Isoler une modification, alterner référence et candidat puis publier temps et mémoire. Conserver les cas défavorables et les entrées modifiées. |
| [RunMat](https://github.com/runmat-org/runmat), [Business Source License 1.1 à partir de la série 0.7](https://github.com/runmat-org/runmat/blob/main/LICENSE.md) | La fusion d’expressions et la distinction entre démarrage et code chaud sont des pistes à étudier indépendamment. Cette licence n’est pas open source avant le changement prévu pour la version concernée. Aucun code repris. |
| [tree-sitter-matlab](https://github.com/acristoffers/tree-sitter-matlab), MIT | Tester la distinction entre commande, appel, chaîne et transposition dans l’éditeur. Un arbre syntaxique valide ne garantit aucune résolution correcte des classes ou des fonctions imbriquées. |
| [nalgebra](https://github.com/dimforge/nalgebra), Apache-2.0, et [RustFFT](https://github.com/ejmahler/RustFFT), MIT ou Apache-2.0, déjà utilisés | Mesurer plans FFT et espaces de travail réutilisables, tailles premières et puissances de deux. Pour la SVD, contrôler reconstruction et orthogonalité sur données changeantes et matrices presque singulières. |
| [faer](https://github.com/sarah-quinones/faer-rs), MIT, [Rayon](https://github.com/rayon-rs/rayon), MIT ou Apache-2.0 | Comparer produits rectangulaires et factorisations à mémoire et nombre de fils égaux. Le produit actuel répartit déjà certains calculs sur quatre fils au maximum. Éviter les groupes de fils imbriqués. |
| [wgpu](https://github.com/gfx-rs/wgpu), MIT ou Apache-2.0 | Étudier des chaînes de calcul résidentes sur GPU. Comptabiliser l’initialisation, les copies et la synchronisation. Garder le calcul sur CPU lorsque la précision demandée manque. |
| [SUNDIALS](https://github.com/LLNL/sundials), BSD-3-Clause, [OrdinaryDiffEq](https://github.com/SciML/OrdinaryDiffEq.jl) et [ModelingToolkit](https://github.com/SciML/ModelingToolkit.jl), MIT | Comparer hors extension les résidus d’équations algébro-différentielles, événements et bilans énergétiques. Tester les conditions initiales incohérentes et les réseaux singuliers avant d’étendre le modèle physique. |
| [xyflow](https://github.com/xyflow/xyflow) et [uPlot](https://github.com/leeoniya/uPlot), MIT | Évaluer l’édition de graphes au clavier et la synchronisation de curseurs. Comparer fluidité et poids du paquet avec le rendu actuel sur de grands jeux de données. |

## Essais à prioriser

1. **Transport**. Séparer dans le chronométrage le passage entre fils Node, le tube natif, le décodage et le calcul. Pour les grandes traces, comparer un en-tête versionné suivi de tableaux binaires à la voie JSON. Entre fils Node, transférer la propriété des tampons détachables. Une mémoire partagée réclame un protocole de synchronisation et ne partage pas automatiquement la mémoire du processus Rust. Conserver les entrées nécessaires à la reprise des sessions.
2. **Calcul**. Comparer SIMD128 aux chemins natifs AVX2 et NEON sur processeurs compatibles. N’évaluer AVX-512 qu’avec détection à l’exécution et solution de repli. Dissocier réutilisation d’un plan, réutilisation d’un résultat et recalcul. Invalider les plans d’expressions quand les fonctions du projet ou les dépendances changent.
3. **Bibliothèques**. Étendre [le chargeur existant](../core/src/toolbox.rs) avec un inventaire de signatures, types, dimensions, dépendances, provenance et cas de référence par fonction. Commencer par les chaînes filtrage–spectre–identification, puis systèmes de contrôle et ajustement. Ajouter des cas négatifs pour les appels non disponibles en statistiques, optimisation, calcul symbolique et communications. Pour les réseaux électriques et mécaniques, suivre aussi les unités, les lois de conservation et les ports.
4. **Interopérabilité**. Qualifier séparément lecture, modification, écriture et conservation des métadonnées. Sur MAT v7.3, comparer les objets HDF5 et leurs références. Sur MLX, FIG, SLX, applications et packages, contrôler les éléments inconnus avant et après conversion sur une copie. Distinguer une source lisible d’un binaire MEX, d’une S-Function compilée ou d’un P-code. Signaler les dépendances non prises en charge sans exécuter un installateur ni modifier l’original.
