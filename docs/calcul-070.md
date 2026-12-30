# Calcul scientifique · 0.70.0

## Tableaux et dimensions

Le [module paged](../core/src/value/paged.rs) vérifie séparément chaque axe des tableaux denses. Deux dimensions sont compatibles si elles ont la même taille ou si l’une vaut 1. Les dimensions terminales absentes valent 1. Par exemple, un tableau 2 × 1 × 4 additionné à une ligne de trois coefficients fournit un tableau 2 × 3 × 4. En revanche, les tailles 2 × 2 × 3 et 2 × 3 × 2 sont incompatibles malgré le même nombre de valeurs.

Les opérations élément par élément réutilisent le chemin matriciel si les deux formes sont égales ou si l’un des opérandes est scalaire. L’expansion générale matérialise les entrées élargies en ordre colonne après contrôle du volume. Ce chemin peut consommer deux tampons supplémentaires. Les produits matriciels de deux tableaux N-D restent exclus.

Les fonctions `dot`, `var` et `std` lisent les séries selon un pas égal au produit des dimensions précédentes. Le produit scalaire conjugue le premier argument. Les dispersions utilisent le module des écarts complexes et les normalisations par N ou N − 1. Les vecteurs de poids et les options générales de traitement des valeurs manquantes ne sont pas couverts.

## Ordre et types

- `sort` trie les nombres complexes par module, puis par phase, en conservant les indices. `sortrows` complexe reste exclu. Les comparaisons relationnelles portent sur la partie réelle. Les extrema complexes à deux entrées utilisent le module et la phase.
- `diag` construit et extrait des diagonales décalées. `unique` prend en charge le tri et la déduplication sur une sortie numérique. `nonzeros` respecte l’ordre colonne des données denses.
- `eps` utilise l’exposant de la valeur absolue et le format de stockage demandé, y compris au voisinage de zéro. Les prédicats `isfloat` et `isinteger` distinguent les classes. Les conversions générales vers les entiers restent à développer.
- La puissance élémentaire de deux entrées single avec exposant complexe arrondit les étapes logarithme, produit et exponentielle en simple précision. Les exposants réels et la base nulle gardent le chemin existant.

## Fonctions complexes

Les [fonctions élémentaires](../core/src/value/elementary.rs) étendent les fonctions hyperboliques, leurs inverses, les réciproques trigonométriques et `expm1`. Les valeurs réelles hors domaine de certaines inverses suivent la branche complexe. Les choix sur la coupure réelle font partie des tests. La transformation polaire `pol2cart` accepte aussi des arguments complexes denses.

Les [lois à paramètre d’échelle](../core/src/value/probability.rs) acceptent des observations et échelles complexes finies pour les densités et fonctions de répartition exponentielles, de Rayleigh et de Weibull, avec un paramètre de forme réel positif. Il s’agit du prolongement numérique des formules. Un résultat complexe ne représente pas une probabilité réelle. Pour `normcdf`, l’écart entre observation et moyenne doit rester réel.

## Vérification

Les [tests Rust](../core/tests/science070.rs) couvrent les axes incompatibles, les copies de tableaux, les branches principales, l’ordre complexe et les refus. Le [jeu de 26 sorties](../test/parity/signal070_cases.m) comprend 205 valeurs. Le [comparateur](../test/parity/signal070.py) contrôle les dimensions, les classes, les composantes complexes et les valeurs. Il accepte une tolérance absolue de 3 × 10⁻¹² et relative de 2 × 10⁻¹¹ en double, respectivement 6 × 10⁻⁷ et 2 × 10⁻⁶ en simple. Sur le moteur WebAssembly de développement, la comparaison indépendante à NumPy a donné un écart absolu maximal de 3,56 × 10⁻¹⁵ ou moins.

Le corpus historique de 13 827 expressions reste séparé. Parmi les écarts à surveiller figurent les sorties vides de taille 0 × 1 repliées sur 0 × 0, les dimensions unitaires de certaines DCT et la conservation du type complexe sur des résultats purement réels. Les opérations sur les tableaux vides typés et les classes entières ne bénéficient pas encore d’une représentation générale.
