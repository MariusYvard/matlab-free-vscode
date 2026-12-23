# Quelle part de MATLAB peut-on exécuter en 0.62 ?

La couverture intégrale est exclue. L’index officiel décrit aussi des opérateurs, classes, méthodes, options de matériel et fonctions de bibliothèques indépendantes. Le nom seul ne donne ni les types ni les arguments nécessaires. Le moteur autonome ne charge pas les bibliothèques propriétaires.

## Inventaire du 23 décembre 2026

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

## Trois niveaux de preuve

1. Le [script de sondage](../test/parity/probe062.cjs) prend tous les noms de fonctions simples ASCII de 1 à 63 caractères, tous produits confondus, dédoublonnés avec respect de la casse. Dans une instance WASM locale, il vide l’espace de travail avant chaque affectation et essaie successivement un scalaire, un vecteur ligne, deux scalaires puis aucun argument. Il s’arrête au premier succès. Sur 18 427 noms identiques, 195 obtiennent un résultat en 0.61 et 272 en 0.62. Les 195 précédents restent positifs. Ce test ne vérifie ni la valeur ni la résolution d’une surcharge. Un échec ne prouve pas une absence.
2. Les [230 entrées d’aide](../extension/src/ReferenceExamples.ts) renvoient à des pages ciblées. Les [cas élémentaires](../test/parity/index062_cases.m) et [cas de calcul](../test/parity/calcul062_cases.m) permettent de comparer des expressions complètes, avec les arguments indiqués. Une expression composée ne teste pas isolément tous ses appels.
3. Le [workflow numérique](../.github/workflows/numerical.yml) produit des références R2025b et compare les sorties. La validation concerne uniquement les configurations exécutées. L’index R2026b peut contenir des nouveautés absentes de R2025b.

Les limites des [objets](objets-062.md), du [calcul](calcul-062.md) et des [modèles instrumentés](simulation-062.md) font partie du périmètre de la [version](version-062.md).
