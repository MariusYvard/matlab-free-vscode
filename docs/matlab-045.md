# Regrouper les mesures d’un tableau multidimensionnel en 0.45.0

## Exemple

Exécuter [reductions.m](../examples/reductions.m). Deux capteurs enregistrent trois températures par jour pendant deux jours. Un relevé manque le premier jour. Dans le tableau de dimensions 3 × 2 × 2, le premier axe représente l’heure, le deuxième le capteur et le troisième le jour.

| Expression | Résultat dans l’exemple |
|---|---|
| `mean(temperatures,[2 3],'omitmissing')` | Moyennes par heure de 19, 21 et 23 °C, tracées dans la figure |
| `mean(temperatures,[1 2],'omitmissing')` | Moyennes de 21 °C sur cinq relevés le premier jour et six le second |
| `any(hot,[2 3])` | Seule la troisième heure présente une température strictement supérieure à 23 °C |

Chaque mesure disponible pèse le même poids. Pour le deuxième créneau, la moyenne utilise les trois relevés valides. Une moyenne des moyennes journalières donnerait un autre résultat.

## Fonctions et axes

[sum](https://www.mathworks.com/help/matlab/ref/double.sum.html), [mean](https://www.mathworks.com/help/matlab/ref/double.mean.html), [prod](https://www.mathworks.com/help/matlab/ref/double.prod.html), [any](https://www.mathworks.com/help/matlab/ref/any.html) et [all](https://www.mathworks.com/help/matlab/ref/all.html) acceptent un axe, un vecteur d’axes distincts ou `'all'`. Sans axe explicite, le moteur choisit le premier dont la longueur diffère de 1. Chaque dimension réduite prend la taille 1. Les dimensions finales de taille 1 au-delà de la deuxième disparaissent de la forme MATLAB. Un axe au-delà du rang équivaut à une dimension de taille 1.

Les sommes, moyennes et produits propagent les NaN par défaut. Les options finales `'omitnan'` et `'omitmissing'` excluent les échantillons manquants avant le calcul. Si aucun échantillon ne reste, la somme vaut zéro, le produit vaut un et la moyenne vaut NaN. Les options `'includenan'` et `'includemissing'` rétablissent le comportement par défaut. Les tests `any` et `all` donnent un tableau logique. Un NaN seul ne rend plus `any` vrai.

Le [module Rust](../core/src/script/reductions.rs) parcourt les pages dans l’ordre colonne du tableau, sans permuter les données. Pour `mean` avec omission, un compteur par résultat permet de pondérer chaque relevé valide de la même façon, y compris sur plusieurs axes. Les tests logiques globaux s’arrêtent au premier élément décisif.

## Périmètre

Les entrées prises en charge sont les tableaux denses de réels, de complexes et de valeurs logiques. Le moteur accepte jusqu’à seize dimensions et un million d’éléments. Le vecteur d’axes contient un à seize entiers distincts compris entre 1 et 1 000 000. Le tableau vide a une représentation unique. Les types de sortie explicites, la pondération par `Weights`, les entiers spécialisés, les matrices creuses, les tables et les timetables restent hors périmètre.

## Reproduire les contrôles

Le [scénario de parité MATLAB](../test/parity/reductions.m) ajoute 24 sorties et 109 valeurs. Le [contrôle NumPy](../test/parity/check_reductions.py) recalcule ces sorties et vérifie 4 500 autres valeurs sur toutes les combinaisons non vides d’axes de quatre tableaux tirés avec une graine fixe. Les [tests Rust](../core/tests/reductions.rs) vérifient aussi les types, les données manquantes, les arguments invalides et l’exemple.

Depuis la racine du dépôt, avec les dépendances de développement installées, exécuter les commandes suivantes. La variable `MFV_CLI` permet de choisir un autre exécutable local.

~~~sh
cargo test --locked --manifest-path core/Cargo.toml --test reductions
cargo build --locked --release --manifest-path core/Cargo.toml --bin mfv-core
python test/parity/check_reductions.py
~~~
