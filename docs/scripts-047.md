# Trier des mesures et préparer des noms de fichiers

Avec MATLAB Free 0.47.0, ouvrir [scripts047.m](../examples/scripts047.m) et exécuter le fichier. Les quatre mesures sont regroupées par canal croissant, puis par amplitude décroissante. Les deux mesures de même amplitude du canal 2 gardent leur ordre d’arrivée. La console affiche les numéros de ligne d’origine `4, 2, 1, 3`, puis le nombre de fichiers CSV, soit `2`. Le script traite des noms en mémoire et ne lit aucun fichier.

## Tri numérique

| Appel | Périmètre du moteur Rust |
|---|---|
| `[B,I] = sort(A)` | Tri stable sur le premier axe non singleton. Les indices commencent à 1 et sont relatifs à cet axe. |
| `sort(A,dim,'descend')` | Matrices et tableaux denses réels ou logiques. Le tri conserve la taille du tableau. Une dimension au-delà du rang laisse les valeurs inchangées. |
| `[B,I] = sortrows(A,[1 -2])` | Matrice réelle ou logique, tri par clés successives. Le signe négatif choisit l’ordre décroissant pour cette colonne. Sans clés, toutes les colonnes participent, de gauche à droite. Les indices désignent les lignes entières. |
| `sort(A,'descend','MissingPlacement','last')` | Pour les deux tris, les options `first` et `last` imposent la place des NaN. Le défaut `auto` les place en fin de tri croissant et au début du tri décroissant. |

Le moteur refuse les données complexes, creuses, textuelles et les tables pour ces deux tris. Il ne gère pas les directions en cellules ni `ComparisonMethod`. Les clés de lignes doivent être distinctes. Utiliser soit des clés signées, soit des clés positives avec une direction globale.

## Texte

- `lower`, `upper`, `strtrim` et `strlength` traitent un texte ou une cellule de textes élément par élément. Les fonctions de transformation conservent la grille de cellules.
- `contains`, `startsWith` et `endsWith` acceptent un motif littéral scalaire et l’option `'IgnoreCase',true`. `strcmp` et `strcmpi` comparent un texte à un autre ou aux éléments d’un tableau de cellules. Les résultats sont logiques.
- `strfind('ababa','aba')` produit `[1 3]`. Les positions et longueurs de ces fonctions textuelles comptent les unités UTF-16. Cela ne change pas les règles d’indexation générales du moteur.
- Sur texte scalaire, `strrep('2222','22','x')` produit `'xxx'` en comptant les chevauchements. `replace('2222','22','x')` produit `'xx'`. Le second appel exige un motif non vide.

Les guillemets simples et doubles donnent encore le même type de texte dans MATLAB Free. Les tableaux MATLAB de type `string`, les motifs multiples ou réguliers et les remplacements sur cellules restent hors de ce périmètre. Les conversions Unicode de casse et d’espaces utilisent les règles de Rust. Des écarts peuvent subsister pour des écritures particulières.

## Vérification

Depuis `core`, exécuter `cargo test --locked --test scripts047`. Les [tests du moteur](../core/tests/scripts047.rs) couvrent les axes, égalités, NaN, chevauchements, cellules, positions Unicode et erreurs. Le [scénario partagé avec MATLAB](../test/parity/scripts047.m) compare sept sorties numériques sur 44 valeurs. Les tests de rejet, les cas NaN et les caractères supplémentaires Unicode restent des contrôles Rust séparés.

Les signatures prises comme références sont celles de [sort](https://www.mathworks.com/help/matlab/ref/double.sort.html), [sortrows](https://www.mathworks.com/help/matlab/ref/double.sortrows.html), [strlength](https://www.mathworks.com/help/matlab/ref/strlength.html), [strrep](https://www.mathworks.com/help/matlab/ref/strrep.html) et [replace](https://www.mathworks.com/help/matlab/ref/string.replace.html).
