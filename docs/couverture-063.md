# Quelle part de MATLAB peut-on exécuter en 0.63 ?

La couverture intégrale est exclue. L’index officiel décrit aussi des opérateurs, classes, méthodes, options de matériel et fonctions de bibliothèques indépendantes. Le nom seul ne donne ni les types ni les arguments nécessaires. Le moteur autonome ne charge pas les bibliothèques propriétaires.

## Inventaire du 23 décembre 2026

Cette version reprend le même inventaire que la 0.62, ce qui fixe la liste des noms pour la comparaison. Le [relevé par produit](produits-062.md) donne accès aux index disponibles pour chacune des 142 rubriques.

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

1. **Essais de découverte.** Le [sondage](../test/parity/probe062.cjs) tente une affectation avec un scalaire, un vecteur, deux scalaires puis aucun argument. Il s'arrête au premier succès pour chaque nom dans une mémoire WASM isolée. Sur 18 427 noms simples, 285 produisent un résultat contre 272 en 0.62. Aucune des 272 sondes positives précédentes n'a disparu. Une fonction homonyme peut répondre, et une erreur peut provenir d'arguments inadéquats.
2. **Expressions exactes.** Le [script de bibliothèque](../test/parity/library063_cases.m) reprend les sept refus de la 0.62. Les deux paquets Windows et portable acceptent désormais `gammaln(1)`, `beta(1,2)`, `erfcx(1)`, `besselj(1,2)`, `pascal(3)`, `ellipke(0.5)` et `polyshape([0 1 0],[0 0 1])`. La création de ce polygone nécessite des données absentes des sondes génériques.
3. **Comparaison scientifique.** La [campagne R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51355515321) a généré les fichiers de référence. La [matrice de 304 contrôles](signatures-063.md) réunit 254 noms et détaille les dimensions, le type MATLAB et les écarts maximaux dans les trois modes locaux. Certaines sorties sont des mesures dérivées communes à plusieurs opérations. Une page de référence peut indexer plusieurs libellés, d'où les 289 lignes du filtre des cas ciblés. Ces décomptes ne sont pas un pourcentage de compatibilité.

## Limites reproduites en 0.63

Les essais directs dans les deux workers refusent quatre appels usuels supplémentaires.

| Appel | Périmètre encore absent |
|---|---|
| [betainc(0.5,2,3)](https://www.mathworks.com/help/matlab/ref/betainc.html) | Bêta incomplète |
| [gammainc(1,2)](https://www.mathworks.com/help/matlab/ref/gammainc.html) | Gamma incomplète |
| [besseli(0,1)](https://www.mathworks.com/help/matlab/ref/besseli.html) | Bessel modifiée |
| [psi(2)](https://www.mathworks.com/help/matlab/ref/psi.html) | Fonction digamma |

Le moteur refuse aussi l'ordre demi-entier de Bessel, Pascal avec l'option 2 et les polygones auto-intersectés. Les [types d'objets](objets-063.md), les [modèles instrumentés](simulation-063.md) et les [fonctions de bibliothèque](version-063.md) ont chacun leurs propres limites. La comparaison de la base R2026b à une exécution R2025b ne permet aucune conclusion sur les seules nouveautés R2026b.
