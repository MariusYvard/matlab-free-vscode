# Quelle part de MATLAB peut-on exécuter en 0.64 ?

La couverture intégrale est exclue. L’index officiel décrit aussi des opérateurs, classes, méthodes, options de matériel et fonctions de bibliothèques indépendantes. Le nom seul ne donne ni les types ni les arguments nécessaires. Le moteur autonome ne charge pas les bibliothèques propriétaires.

## Inventaire du 23 décembre 2026

Cette version reprend le même inventaire que la 0.63, ce qui fixe la liste des noms pour la comparaison. Le [relevé par produit](produits-062.md) donne accès aux index disponibles pour chacune des 142 rubriques.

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

La [sonde](../test/parity/probe062.cjs) tente quatre formes d’appel simples, sans connaissance de la signature. Sur 18 427 noms, 288 produisent une affectation en 0.64 contre 285 en 0.63. Le contrôle final exige qu’aucune réponse auparavant positive ne disparaisse. Les nouvelles réponses viennent de besseli, gammainc, psi. Une fonction homonyme peut répondre. Une sonde négative peut aussi provenir d’un argument manquant ou d’un type inadéquat.

La [matrice de 338 mesures](signatures-064.md) réunit 258 noms avec une expression exacte, la classe et la dimension retournées par MATLAB et les écarts dans les deux VSIX Windows et portable, y compris le mode automatique. Les libellés différents qui partagent une page expliquent les 293 entrées du filtre des cas ciblés. Ces décomptes ne mesurent pas la couverture de toutes les signatures.

Les deux workers acceptent les quatre expressions refusées en 0.63, betainc(0.5,2,3), besseli(0,1), psi(2) et gammainc(1,2). Le [script 0.64](../test/parity/library064_cases.m) compare aussi les petites probabilités, les entrées complexes, les dérivées, les entrées vides et les polygones avec trous à [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51390518451). La matrice conserve plusieurs observations d'une même fonction et des mesures dérivées de l'objet polyshape.

## Limites observées

Les essais en 0.64 acceptent besselj(0.5,2). Ils refusent encore pascal(3,2) et les frontières auto-intersectées. Les contrôles par nom ne certifient ni les fonctions de chaque produit, ni les composants Simscape personnalisés, ni l’intégralité de Simulink. Le catalogue R2026b est un inventaire documentaire distinct de la version des références numériques.

[Domaines numériques](version-064.md) · [Objets](objets-064.md) · [Réseaux et déclenchements](simulation-064.md) · [Bilan](performances-064.md)
