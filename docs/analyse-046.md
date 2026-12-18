# Vérifier un projet avant de lancer un calcul

Dans MATLAB Free 0.46.0, l’analyse de compatibilité complète les contrôles de syntaxe automatiques du document. Elle ne lance aucun script, n’appelle aucun binaire du projet et ne modifie ni les fichiers ni la session de calcul.

1. Ouvrir un fichier `.m`, puis lancer **MATLAB: Analyser la compatibilité du fichier** depuis la palette. Dans l’Explorateur, utiliser le menu contextuel pour cibler explicitement un autre fichier ou un dossier.
2. Lire le résumé dans **Sortie**. Il distingue les avertissements des cibles à vérifier et signale les fichiers ignorés ou un parcours incomplet.
3. Dans **Problèmes** (`Ctrl+Maj+M` sous Windows et Linux), sélectionner un diagnostic pour rejoindre la ligne concernée. Les lignes et les colonnes affichées dans la sortie commencent à 1.
4. Corriger le script, puis relancer l’analyse. Les résultats constituent un instantané. Le nouveau rapport remplace le précédent.

## Exemple à copier dans un fichier .m

```matlab
A = ones(2,3);
B = zeros(4,2);
C = A*B;
y = monCalcul(C);
```

Le produit de la troisième ligne emploie trois colonnes à gauche et quatre lignes à droite. Si le modèle mathématique le permet, remplacer `zeros(4,2)` par `zeros(3,2)`. Vérifier ensuite que la fonction `monCalcul` est définie localement, dans un fichier voisin `monCalcul.m` ou dans une bibliothèque activée. Si seul un fichier `monCalcul.p` est présent, fournir une implémentation source compatible.

## Interprétation

| Code | Niveau | Ce qu’il faut vérifier |
|---|---|---|
| `MFV_SHAPE` | Avertissement | Produit simple `A*B` de matrices non scalaires dont les dimensions internes déduites diffèrent. |
| `MFV_BINARY` | Avertissement | Fichier P-code ou MEX voisin ou répertorié dans la bibliothèque active sans source reconnue pour l’appel. |
| `MFV_UNSUPPORTED` | Avertissement | Appel explicite à une fonction absente du moteur intégré, par exemple `gpuArray` ou `sim`. L’éditeur de blocs dispose de sa propre commande de simulation. |
| `MFV_UNKNOWN` | Information | Le nom précédant les parenthèses n’a pas été résolu. Il peut aussi s’agir d’une variable provenant d’une autre section, de la session ou d’un chemin externe. |
| `MFV_DYNAMIC` | Information | La cible d’un appel tel que `eval` ou `run` nécessite une vérification manuelle. |

Le catalogue combine les noms proposés par la complétion, les sources de la bibliothèque active, les fonctions locales et les noms de fichiers `.m` du même répertoire. Une analyse de dossier parcourt les sous-dossiers séparément. Elle ne les ajoute pas au chemin de recherche du moteur. Les contenus ouverts dans VS Code priment sur les versions enregistrées.

Les dimensions sont déduites pour des constructions numériques simples avec `zeros`, `ones` et `eye`, des matrices littérales, certaines copies et des produits compatibles. L’analyse prend en compte des affectations et arguments de fonction simples. Elle reste lexicale. Dispatch objet, packages qualifiés, chemins dynamiques, syntaxe commande, surcharges, signatures et exécution réelle des branches ne sont pas validés. Une absence de diagnostic ne prouve aucune parité de résultats. L’inspection des blocs de fichiers SLX et MDL relève de la visionneuse de modèles.

## Limites de parcours

Le scanner parcourt au plus 512 dossiers et 20 000 entrées. Il exclut les liens symboliques parcourus et les dossiers `.git`, `.hg`, `.svn`, `node_modules`, `target`, `slprj` et `codegen`. Limites de 256 éléments analysés ou ignorés, 1 Mio par fichier, 8 Mio cumulés et 500 diagnostics, dont 100 au maximum par fichier. Les fichiers fermés doivent être en UTF-8. Les gros dossiers peuvent être analysés en plusieurs fois. Annuler un parcours conserve le dernier résultat terminé.

## Contrôle reproductible

Dans `extension`, après installation des dépendances de développement, lancer `node --test test/compatibility.cjs`. Les tests couvrent les diagnostics et les commandes avec un adaptateur VS Code simulé, y compris les éditions non enregistrées et la priorité du fichier choisi dans l’Explorateur.

## Contrôle sur trois scripts publics

Le 18 décembre 2026, lecture statique de scripts isolés avec la liste des fonctions de base, sans bibliothèque active ni fichier voisin. Le texte des scripts n’a été ni exécuté ni intégré au paquet. Pour reproduire le contrôle, utiliser la révision du fichier indiquée par son empreinte Git, dans un dossier vide pour chaque script.

| Script | Empreinte du fichier | Appels non résolus | Exemples de cibles à vérifier |
|---|---|---:|---|
| [ex_matlab_basics.m](https://github.com/danielrherber/engineering-optimization-examples/blob/main/1-introduction/matlab/ex_matlab_basics.m) | `9cb4f34ccfd128db4d158d09d2f06978721dd23e` | 17 | sort, strcat, strsplit |
| [Coax_CylinderCoords.m](https://github.com/thliebig/openEMS/blob/master/matlab/examples/waveguide/Coax_CylinderCoords.m) | `ff42c9ad113998c58a59442af0369f823bd3f871` | 39 | CleanupSimPath, InitCylindricalFDTD |
| [d19_DBTexample.m](https://github.com/CERN/TIGRE/blob/master/MATLAB/Demos/d19_DBTexample.m) | `f0c3daf2a51fa81c579c0f697ccec141ca42ff5b` | 6 | staticDetectorGeo, headPhantom, Ax |

Ces 62 occurrences ont toutes le niveau information. Le cas openEMS et le cas TIGRE illustrent les dépendances à des fonctions de projet. Le premier script montre aussi que des fonctions usuelles absentes du catalogue nécessitent une vérification. Ces chiffres ne mesurent pas la compatibilité des projets complets ni un taux de réussite.
