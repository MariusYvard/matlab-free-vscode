# Quelle part de MATLAB peut-on exécuter en 0.65 ?

La couverture intégrale est exclue. L’index officiel décrit aussi des opérateurs, classes, méthodes, options de matériel et fonctions de bibliothèques indépendantes. Le nom seul ne donne ni les types ni les arguments nécessaires. Le moteur autonome ne charge pas les bibliothèques propriétaires.

## Inventaire du 23 décembre 2026

Cette version reprend le même inventaire que la 0.64, ce qui fixe la liste des noms pour la comparaison. Le [relevé par produit](produits-062.md) donne accès aux index disponibles pour chacune des 142 rubriques.

À partir de la [présentation MATLAB](https://www.mathworks.com/products/matlab.html), de la [liste de référence](https://www.mathworks.com/help/matlab/referencelist.html?type=function) et du [catalogue documentaire R2026b](https://www.mathworks.com/help/releases/R2026b/docset.xml), on relève les index alphabétiques des fonctions et blocs annoncés, par exemple [MATLAB](https://www.mathworks.com/help/releases/R2026b/matlab/referencelist_function_alpha.xml), [Simulink](https://www.mathworks.com/help/releases/R2026b/simulink/referencelist_block_alpha.xml) et [Simscape](https://www.mathworks.com/help/releases/R2026b/simscape/referencelist_block_alpha.xml). Le relevé conserve les intitulés, cibles et marqueurs d’index. Il ne contient pas le texte des pages.

| Périmètre | Résultat |
|---|---:|
| Rubriques du catalogue | 142 |
| Rubriques avec références collectées | 132 |
| Entrées de fonction, tous produits, doublons inclus | 32 262 |
| Entrées de bloc dont 524 Simulink et 303 Simscape | 4 952 |
| Entrées de fonction de la rubrique MATLAB | 4 255 |
| Intitulés distincts de cette rubrique | 3 891 |
| Intitulés distincts hors entrées masquées et modules complémentaires de cette rubrique | 2 881 |
| Noms simples distincts de cette dernière sélection | 2 246 |

Neuf rubriques ne proposent aucun de ces deux types. Les index agrégés de la rubrique overview ont renvoyé HTTP 404. La liste publique de 569 dépôts de [MathWorks](https://github.com/mathworks) sert à retrouver des exemples et outils. Un dépôt peut contenir des exemples privés à un projet ou cibler du matériel. Il ne définit pas la liste des fonctions installées. L’[extension officielle](https://github.com/mathworks/MATLAB-extension-for-vscode) et le [serveur de langage](https://github.com/mathworks/MATLAB-language-server) sont des repères pour l’éditeur.

## Ce que les contrôles démontrent

La [sonde](../test/parity/probe062.cjs) tente jusqu’à quatre appels sur chacun des 18 427 noms simples. 346 noms produisent une affectation en révision 2, contre 311 dans la première 0.65 et 288 en 0.64. Toutes les réponses positives de la série précédente sont conservées. Les nouvelles réponses concernent besselh, besselk, cconv, chebwin, chi2cdf, chi2inv, chi2pdf, diric, enbw, erfcinv, erfinv, evcdf, evinv, evpdf, expcdf, expinv, exppdf, gammaincinv, gauspuls, geocdf, geoinv, geomean, geopdf, harmmean, iqr, isequal, kurtosis, logncdf, logninv, lognpdf, mad, moment, normcdf, norminv, normpdf, peak2peak, peak2rms, poisscdf, poissinv, poisspdf, range, raylcdf, raylinv, raylpdf, rssq, single, skewness, spdiags, tcdf, tinv, tpdf, unidcdf, unidinv, unidpdf, unifcdf, unifinv, unifpdf, zscore. Une réponse positive peut venir d’un homonyme et un échec peut être dû aux arguments. Les sondes vérifient les moteurs WASM embarqués dans les six fichiers VSIX, en regroupant les empreintes identiques.

La [matrice de mesures](signatures-065.md) passe de 338 à 477 observations et de 258 à 336 noms. Elle précise la forme, le type MATLAB et les écarts sur trois modes Windows. Le catalogue contient 375 entrées liées à ces tests, certaines pages référencent plusieurs libellés. Les [tests de bibliothèque](../test/parity/library065_cases.m) et [opérations sur diagonales](../test/parity/diagonals065_cases.m) font partie du contrôle [MathWorks](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52328662630). Les [72 contrôles statistiques et de signal](toolbox-065.md) font partie de ces 477 observations réparties sur 464 lignes de script. Les assertions sur isequal sont séparées des valeurs exportées.

## Usages dans quatre projets publics

Nombre de fichiers .m comportant un motif d’appel pour chaque nom. Le comptage lexical inclut des ambiguïtés entre appel, indexation et définition. Les résultats servent à ordonner le travail, ils ne prouvent ni l’exécution des projets ni la fréquence à l’échelle de MATLAB.

| Projet et révision | Fichiers | exist | fullfile | fileparts | isequal | spdiags |
|---|---:|---:|---:|---:|---:|---:|
| [matpower/matpower](https://github.com/matpower/matpower/tree/a3a6d8241ef594244c93c14ea49e825c171c2e1b) | 1767 | 67 | 35 | 29 | 29 | 32 |
| [petercorke/robotics-toolbox-matlab](https://github.com/petercorke/robotics-toolbox-matlab/tree/06fddf5228cbfa1132fa63b8e336b43c5ed04899) | 467 | 59 | 54 | 35 | 5 | 0 |
| [mathworks/MATLAB-Live-Task-for-Python](https://github.com/mathworks/MATLAB-Live-Task-for-Python/tree/1a32edbc57177b0357d9bd8a6627d822116c4028) | 3 | 0 | 2 | 1 | 0 | 0 |
| [MathWorks-Teaching-Resources/Programming-Structuring-Code](https://github.com/MathWorks-Teaching-Resources/Programming-Structuring-Code/tree/116d73ea959839a74b5353c1cfed8403c80a7e7d) | 47 | 3 | 10 | 5 | 2 | 0 |

La 0.65 couvre notamment les diagonales creuses et l’égalité de tableaux numériques. Les variantes d’exist liées aux fichiers, la manipulation des chemins de plateforme et les dépendances des projets restent à qualifier. Les restrictions d’accès au système de fichiers de VS Code s’appliquent toujours. Aucun extrait de ces dépôts n’est intégré au moteur.

## Limites

Les [domaines numériques](numerique-065.md) précisent les restrictions de type, d’ordre et d’argument. Les objets de bibliothèques propriétaires, tables et timetables générales, les géométries arbitraires, les solveurs DAE et les palettes de blocs complètes restent hors de cette validation. Les 569 dépôts de l’inventaire [MathWorks](https://github.com/mathworks) sont des références documentaires. Le catalogue R2026b est distinct de la version R2025b utilisée comme oracle.


## Bibliothèques de blocs

L’[inventaire par bloc](blocs-065.md) couvre 4 952 entrées du relevé documentaire. Les 13 nouveaux cas exécutés par Simulink, les quatre opérations PS testées localement et les 119 autres chemins partiels sont séparés des 4 816 lignes sans évaluation individuelle. Les noms de bloc et les noms de fonction ne s’additionnent pas.
