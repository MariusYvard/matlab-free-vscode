# MATLAB Free 0.71.0 · Bilan de qualification

[Installer et essayer](moteur-071.md) · [Compatibilité](couverture-071.md) · [Signatures](signatures-071.md) · [142 rubriques](produits-071.md) · [22 postes de coût](segments-071.md) · [Performances](performances-071.md) · [Rapport interactif](performances-071.html) · [Version précédente](version-070.md)

**Les 14 écarts de la grille historique sont corrigés.** Les 11 116 résultats retenus par MATLAB R2025b concordent avec les fichiers MAT de référence. Les 2 711 refus des deux côtés ne valident pas les messages. Sur les 20 996 cas supplémentaires, 10 561 résultats sur 11 373 acceptés par MATLAB concordent (92,86 %). Il reste 815 divergences en comptant les acceptations indues.

Les six VSIX ont été construits sur [40516744](https://github.com/MariusYvard/matlab-free-vscode/commit/405167443007f682e1f75a0e4e4009d585743a19) dans le workflow [52941387695](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387695). La 0.71.0 est livrée hors Marketplace, sans tag. La référence des performances est la [0.70.0 qualifiée](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52809439043). Les deux passages par expression ont relevé un AMD EPYC 9V74 sous Linux x64. La recette de l’interface dans VS Code porte sur Windows x64. La validation des workers des autres architectures ne vaut pas essai dans leur interface VS Code.

## Ce qui change

| Domaine | Capacité vérifiée | Limite et preuve |
|---|---|---|
| Télémétrie | Lecture, édition, complément, déplacement et combinaison de mots avec sept opérations | [Exemple exécutable](../examples/telemetry071.m), entiers stockés sur 8, 16 ou 32 bits |
| Tableaux | Multiplication, division élémentaire, puissances, classe des échantillons, indices, cumuls saturés et triangles | [Signatures](signatures-071.md), mélanges de classes incomplets |
| Calcul | QR pivotée, tendances, loi de Rayleigh, systèmes singuliers, protection des amplitudes extrêmes | [14 cas et contre-exemples](calcul-071.md), rang et avertissements partiels |
| Exécution | Préparation de petits appels répétés, relecture des variables et contrôle de masquage | [Interpréteur et allocations](runtime-071.md), aucun JIT |
| Reprise | Restauration de tenseurs logiques et doubles seuls, priorité de fichiers utilisateur | [Journal et formats](objets-071.md), bornes de taille et de type |
| Graphiques | Mesure d’une région de matrice, sélection au clavier et export CSV | [Démonstrations et parcours](interface-071.md), performances dépendantes du poste |
| Simulink | Sous-système activé à deux cadences, 260 valeurs sur la grille de contrôle | [Modèles et pas](simulation-071.md), propagation des horloges limitée |
| Simscape | Deux excitations variables, 17 017 valeurs et 6 000 mesures énergétiques dérivées | [Réseau électrothermique](simulation-071.md), solveur spécialisé |
| Architecture | Plan séparé, noyau QR partagé, partition des opérations binaires et des contrôles de types | [Audit et diagrammes](architecture-071.md), dépendances réciproques à revoir |
| Recette | Corpus disjoints, durées par expression, séries longues, comparaison avec les archives | [Historique 0.55 à 0.71](historique-071.md), dénominateurs propres à chaque série |

## Où en est la parité complète ?

Sur 18 427 noms documentaires simples, 512 ont un indice de reconnaissance, 420 au moins une exécution et 268 au moins un accord contre MATLAB. L’implémentation partielle est ainsi démontrée pour 420 noms. Le nombre de fonctions complètement implémentées est inconnu. Les [niveaux C0 à C5](signatures-071.md) distinguent les preuves. Le nom seul ne donne ni les classes, ni les options, ni les sorties prises en charge.

| Appels distincts sur les deux grilles | Noms | Signatures typées | Variantes | Expressions |
|---|---:|---:|---:|---:|
| Sondés | 274 | 3 940 | 34 745 | 34 823 |
| Retenus par MATLAB | 268 | 2 752 | 22 416 | 22 489 |
| Exécutés en portable 0.71 | 268 | 2 590 | 21 686 | 21 759 |
| Avec accord sur au moins une entrée | 268 | 2 590 | 21 604 | 21 677 |

Ces totaux sont dédoublonnés. Un accord sur une seule entrée constitue une preuve locale sur une signature. La [grille de couverture](couverture-071.md) distingue les refus, les classes, les écarts de forme et les valeurs. Le catalogue hors ligne fournit les entrées sans exécution démontrée. Les familles de toolboxes, de blocs Simulink et de composants Simscape disposent de références incomplètes. Aucun dénominateur ne permet de donner un pourcentage global fiable pour ces quatre produits.

Les [projets publics](projets-071.md) représentent 139 dépôts distincts. Sur 419 scripts isolés, 63 produisent une sortie. Sur 52 appels de fonction, 44 fournissent la sortie attendue. Aucune application complète n’est qualifiée. L’exécution d’un script avec une sortie détectable ne prouve pas sa justesse. Les validations de fonctions tierces comparent des résultats attendus indépendants. Les [alternatives dans VS Code](comparatif-071.md) ont été étudiées à partir de leurs documentations.

## Tests et conditions de mesure

- Rust · 734 réussites, deux tests de profilage ignorés et aucun échec dans la suite principale. La revue a ajouté des tests sur les amplitudes, les pivots, la résolution de fichiers et les instantanés.
- Node · 243 réussites et trois exclusions propres au natif en portable, 246 réussites pour chacune des cinq cibles natives. Les tests de performance conservent Node 24.24.0 comme témoin et reprennent les séries courtes avec Node 26.15.1.
- Références · [52941387729](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387729) confirme 412 sorties sur 412, soit 95 978 éléments par chemin de contrôle. Les références Simulink et Simscape proviennent de modèles construits avec ces produits et de séries MAT. Les résultats locaux analytiques et SciPy sont identifiés à part.
- Interface · [compte rendu des installations isolées, des scénarios et des reprises](interface-071.md). Les captures et exports du répertoire Verification proviennent des contrôles automatisés. La validation humaine et le rendu sur un écran physique restent distincts.

### Cinq comparaisons des paquets définitifs

Chaque triplet mesure les baisses, égalités et hausses de durée sur les 108 couples historiques. Le détail par architecture, les seuils et les coûts de transport sont dans [les mesures](performances-071.md). Toutes les hausses figurent dans [le relevé des régressions](regressions-071.md).

| P50 | P90 | P95 | P99 | P99,9 | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| 40 / 19 / 49 | 48 / 10 / 50 | 49 / 7 / 52 | 60 / 0 / 48 | 50 / 0 / 58 | 55 / 0 / 53 |

Campagnes AB et BA · [52943552702](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943552702) · [52943557931](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943557931) · [52943563839](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943563839) · [52943570692](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943570692) · [52943576461](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943576461). Les contrôles FFT complémentaires [52943582642](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943582642) et [52943588525](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943588525) examinent [l’ordre et les collectes mémoire](fft-071.md). Chaque campagne recontrôle 2 749 trames et 8 785 coefficients par édition.

Le P50 se dégrade dans les cinq paires pour six cas sur 108. Le P95 de section avec affichage augmente sous Windows. Sur macOS Intel, un contrôle binaire a interrompu la quatrième campagne à la première tentative. Le rejeu du même calcul a réussi. Le [rapport des incidents](performances-071.md#essai-interrompu-sur-macos-intel) conserve le premier échec non expliqué. Le [test des bandes](bandes-071.md) documente aussi une limite du journal commune aux deux versions.

### Face à MATLAB réel

Deux passages indépendants [52943597654](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943597654) et [52943606430](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943606430) utilisent la même machine pour MATLAB, le VSIX natif Linux et le portable dans chaque passage. Les ratios sont les médianes des rapports individuels travailleur / MATLAB. Les résultats mixtes comprennent les égalités sur un seul passage.

| Fenêtre | Moteur | Indicateur | Plus rapide deux fois | Plus lent deux fois | Égal deux fois | Mixte | Ratios 1 / 2 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 31 | NATIVE | P50 | 192 | 10822 | 0 | 102 | 3,52 / 3,44 |
| 31 | WASM | P50 | 658 | 10116 | 0 | 342 | 1,86 / 1,85 |
| 31 | NATIVE | P95 | 8738 | 881 | 0 | 1497 | 0,65 / 0,64 |
| 31 | WASM | P95 | 11010 | 23 | 0 | 83 | 0,33 / 0,32 |
| 21 | NATIVE | P50 | 186 | 10836 | 0 | 94 | 3,57 / 3,48 |
| 21 | WASM | P50 | 633 | 10158 | 0 | 325 | 1,89 / 1,87 |
| 21 | NATIVE | P95 | 191 | 10777 | 0 | 148 | 3,82 / 3,75 |
| 21 | WASM | P95 | 651 | 9947 | 0 | 518 | 1,98 / 1,95 |

Les [ratios par fonction](ratios-071.md) et les [séries complètes](benchmark-expressions-071.json.gz) complètent le classement. Les [5 000 appels après stabilisation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943592824) isolent MATLAB direct, eval et les workers. Les petites commandes restent en majorité plus lentes en passant par les workers. La mesure d’une série de scripts ne donne pas la latence d’une frappe dans VS Code.

## Historique des correctifs

| Révision | Observation | Compilation et référence |
|---|---|---|
| [0a762a84](https://github.com/MariusYvard/matlab-free-vscode/commit/0a762a84aa39e24ef2a8cc94c95b6a6ba1a03e6d) | 14 corrections, deux nouvelles divergences de type sur detrend. Clippy signale les affectations du noyau QR. | [52932389449](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932389449) · [52932389371](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932389371) |
| [f74754a7](https://github.com/MariusYvard/matlab-free-vscode/commit/f74754a776297188012fa10d0f1db9c8791940db) | Clippy corrigé. Le contrôle de tri typé révèle un autre chemin de résolution. | [52932867362](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932867362) · [52932867301](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932867301) |
| [d452cd34](https://github.com/MariusYvard/matlab-free-vscode/commit/d452cd341c7a96407d3821c2f1aff4ac67803b08) | Tri et réductions corrigés. Deux vecteurs complexes single encore en écart. | [52933748493](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52933748493) · [52933748577](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52933748577) |
| [f069d1fb](https://github.com/MariusYvard/matlab-free-vscode/commit/f069d1fb90add3f8ce5f7cfee192f75b1f097d04) | Première candidate. La grille historique passe, la revue hors grille trouve le débordement à 10³⁰⁸ et le défaut de reprise. | [52935015248](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52935015248) · [52935015167](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52935015167) |
| [88b85f2a](https://github.com/MariusYvard/matlab-free-vscode/commit/88b85f2a2f4c1b494b0b24c79d1aec6d7ad24501) puis [032d1740](https://github.com/MariusYvard/matlab-free-vscode/commit/032d1740e1e18562505b039e02258819a5a4e595) | Séries longues de la première candidate. Largeur de stockage MAT confondue avec la classe, puis relecture et rejeu réussis. Une recompilation sans changement moteur a manqué de capacité macOS ARM. | [52937698598](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52937698598) · [52938382845](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52938382845) · [52938383714](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52938383714) |
| [40516744](https://github.com/MariusYvard/matlab-free-vscode/commit/405167443007f682e1f75a0e4e4009d585743a19) | Seconde candidate, correctifs de revue et reprise des campagnes. | [52941387695](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387695) · [52941387729](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387729) |

## Paquets distribués

| Édition | Fichier | Mio | SHA-256 |
| --- | ---: | ---: | ---: |
| darwin-arm64 | matlab-free-vscode-darwin-arm64-0.71.0.vsix | 5,27 | `5f7ac1f2837230317f30fa35fbf5105488112d15daddf75c045312f05a9ecc4a` |
| darwin-x64 | matlab-free-vscode-darwin-x64-0.71.0.vsix | 5,72 | `c43b3f33e46600ca737070e58b31f8434ca652235273d80bcf514313472765b9` |
| linux-arm64 | matlab-free-vscode-linux-arm64-0.71.0.vsix | 5,48 | `9a3c1612773dbf5fdeac27dc27899fcb66464908c163b33b2f359dab60c66e70` |
| linux-x64 | matlab-free-vscode-linux-x64-0.71.0.vsix | 5,51 | `a809c004645c40e3cffccf21b32eccb5bf3681a37885e1258c979b53b5b9fecb` |
| wasm | matlab-free-vscode-0.71.0.vsix | 2,33 | `d0ab9255ecc2a1255f7f67001960b644e562d69583955b1c6ff0c45863f296ab` |
| win32-x64 | matlab-free-vscode-win32-x64-0.71.0.vsix | 5,52 | `cf5db8ba281544c353c68b2ec2fd9299a01e3ae893f8f77c013db3da598ea226` |

Les 2 590 signatures validées sur au moins une entrée représentent 2 590 des 2 752 signatures acceptées par MATLAB dans ces grilles. Aucune généralisation aux formes non testées.

Le dossier MATLAB-Free-0.71.0-VSIX contient index.html, les paquets et Verification. Le manifeste SHA256SUMS.txt couvre les fichiers sauf lui-même. Les données brutes incluent les archives des campagnes, références scientifiques, diagnostics, captures, scripts et contrôles d’export. Les artefacts de CI peuvent expirer.

## Six priorités proposées pour la 0.72

1. Traiter les refus et divergences de la grille supplémentaire par classe et forme, puis tester les erreurs, les sorties multiples et les limites de précision sur deux processeurs.
2. Réduire les coûts fixes des commandes courtes. Séparer réveil du worker, encodage, IPC et rafraîchissement avant d’élargir les plans préparés.
3. Rejouer les hausses persistantes avec traces de charge et des collectes mémoire sur les six éditions. Mesurer les files de rendu sur Linux et macOS en plus de Windows.
4. Dépasser les scripts isolés avec des projets complets, leurs fichiers et leurs classes. Ajouter des références MATLAB préservant les dépendances et la provenance.
5. Étendre Simulink aux calendriers multi-cadences hérités, aux franchissements de zéro et aux boucles algébriques, avec trajectoires de référence.
6. Étendre Simscape aux contraintes différentielles et algébriques, à l’initialisation cohérente et aux bilans de plusieurs domaines physiques.
