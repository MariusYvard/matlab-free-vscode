# Suivre des mesures cumulées dans MATLAB Free 0.44.0

## Exemple de débit journalier

Ouvrir [cumuls.m](../examples/cumuls.m) et exécuter le fichier. Les relevés du troisième et du sixième jour manquent. La première courbe additionne les volumes connus depuis le début. La seconde additionne les volumes connus à partir du jour choisi, jour compris. Les deux totaux affichés valent 27 L et l’écart entre le maximum et le minimum vaut 5 L. Ignorer un relevé manquant ne reconstitue pas le volume réellement écoulé.

## Sens du calcul et valeurs manquantes

Pour les quatre fonctions, l’ordre des arguments est `fonction(A,dim,direction,nanflag)`. Seul le tableau est obligatoire. L’axe par défaut est le premier dont la longueur diffère de 1. Par exemple, `cummax(A,2)` suit chaque ligne indépendamment. Avec `'reverse'`, le calcul commence par la dernière valeur de l’axe et le résultat conserve l’ordre et la forme du tableau initial.

| Appel | Calcul | Comportement par défaut face à NaN |
|---|---|---|
| [cummax](https://www.mathworks.com/help/matlab/ref/double.cummax.html) | Plus grande valeur rencontrée | Ignore NaN |
| [cummin](https://www.mathworks.com/help/matlab/ref/double.cummin.html) | Plus petite valeur rencontrée | Ignore NaN |
| [cumsum](https://www.mathworks.com/help/matlab/ref/double.cumsum.html) | Somme cumulée | Propage NaN |
| [cumprod](https://www.mathworks.com/help/matlab/ref/double.cumprod.html) | Produit cumulé | Propage NaN |

Les directions sont `'forward'` et `'reverse'`. Les options `'includenan'` et `'includemissing'` propagent les valeurs manquantes, alors que `'omitnan'` et `'omitmissing'` les ignorent. Dans ce dernier cas, tant qu’aucune valeur valide n’a été rencontrée, la somme vaut zéro, le produit vaut un et les extrema restent à NaN.

## Portée et limites

- Tableaux denses numériques ou logiques de 2 à 16 dimensions. Un axe au-delà du rang a une longueur de 1. Le moteur représente le tableau vide par une forme unique.
- Les extrema comparent les nombres complexes par module puis par phase en cas d’égalité. L’ordre complexe s’applique si le tableau possède au moins un coefficient de partie imaginaire non nulle. Le moteur ne distingue pas un tableau réel de son équivalent complexe à parties imaginaires toutes nulles.
- Les extrema conservent le type logique. Les sommes et produits de valeurs logiques donnent des nombres. Les types entiers spécialisés, matrices creuses, cellules, tables et timetables sont hors périmètre.
- Le [moteur Rust](../core/src/signal/cumulative.rs) parcourt les données en ordre colonne et réutilise le résultat partiel précédent. La modification d’un tableau partagé déclenche sa copie avant la première écriture.

## Vérification

Le [scénario MATLAB](../test/parity/cumulative.m) fournit 24 sorties sur 288 valeurs finies. Le [contrôle NumPy](../test/parity/check_cumulative.py) recalcule ces sorties à partir des entrées, puis compare 12 168 autres valeurs sur cinq formes de tableaux. Les [tests Rust](../core/tests/cumulative.rs) couvrent en plus la propagation de NaN, les égalités de module, les options invalides et la préservation des entrées.

Depuis la racine du dépôt avec les dépendances de développement installées, exécuter les commandes suivantes. Définir `MFV_CLI` pour sélectionner un exécutable différent du chemin de compilation par défaut.

~~~sh
cargo test --locked --manifest-path core/Cargo.toml --test cumulative
cargo build --locked --release --manifest-path core/Cargo.toml --bin mfv-core
python test/parity/check_cumulative.py
~~~
