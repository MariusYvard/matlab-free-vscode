# Calcul scientifique · 0.70.0

## Tableaux et dimensions

Le [module paged](../core/src/value/paged.rs) vérifie séparément chaque axe des tableaux denses. Deux dimensions sont compatibles si elles ont la même taille ou si l’une vaut 1. Les dimensions terminales absentes valent 1. Par exemple, un tableau 2 × 1 × 4 additionné à une ligne de trois coefficients fournit un tableau 2 × 3 × 4. En revanche, les tailles 2 × 2 × 3 et 2 × 3 × 2 sont incompatibles malgré le même nombre de valeurs.

Les opérations élément par élément réutilisent le chemin matriciel si les deux formes sont égales ou si l’un des opérandes est scalaire. L’expansion générale matérialise les entrées élargies en ordre colonne après contrôle du volume. Ce chemin peut consommer deux tampons supplémentaires. Les produits matriciels de deux tableaux N-D restent exclus.

Les fonctions `dot`, `var` et `std` lisent les séries selon un pas égal au produit des dimensions précédentes. Le produit scalaire conjugue le premier argument. Les dispersions utilisent le module des écarts complexes et les normalisations par N ou N − 1. Les vecteurs de poids et les options générales de traitement des valeurs manquantes ne sont pas couverts.

## Ordre et types

- `sort` trie les nombres complexes par module, puis par phase, en conservant les indices. `sortrows` complexe reste exclu. Les comparaisons relationnelles portent sur la partie réelle. Les extrema complexes à deux entrées utilisent le module et la phase.
- `diag` construit et extrait des diagonales décalées. `unique` prend en charge le tri et la déduplication sur une sortie numérique. `nonzeros` respecte l’ordre colonne des données denses.
- `eps` utilise l’exposant de la valeur absolue et le format de stockage demandé, y compris au voisinage de zéro. Les prédicats `isfloat` et `isinteger` distinguent les classes. Les conversions entières de 8, 16 et 32 bits figurent ci-dessous.
- La puissance élémentaire de deux entrées single avec exposant complexe arrondit les étapes logarithme, produit et exponentielle en simple précision. Les exposants réels et la base nulle gardent le chemin existant.

## Fonctions complexes

Les [fonctions élémentaires](../core/src/value/elementary.rs) étendent les fonctions hyperboliques, leurs inverses, les réciproques trigonométriques et `expm1`. Les valeurs réelles hors domaine de certaines inverses suivent la branche complexe. Les choix sur la coupure réelle font partie des tests. La transformation polaire `pol2cart` accepte aussi des arguments complexes denses.

Les [lois à paramètre d’échelle](../core/src/value/probability.rs) acceptent des observations et échelles complexes finies pour les densités et fonctions de répartition exponentielles, de Rayleigh et de Weibull, avec un paramètre de forme réel positif. Il s’agit du prolongement numérique des formules. Un résultat complexe ne représente pas une probabilité réelle. Pour `normcdf`, l’écart entre observation et moyenne doit rester réel.

## Vérification

Les [tests Rust](../core/tests/science070.rs) couvrent les axes incompatibles, les copies de tableaux, les branches principales, l’ordre complexe et les refus. Le [jeu de 26 sorties](../test/parity/signal070_cases.m) comprend 205 valeurs. Le [comparateur](../test/parity/signal070.py) contrôle les dimensions, les classes, les composantes complexes et les valeurs. Il accepte une tolérance absolue de 3 × 10⁻¹² et relative de 2 × 10⁻¹¹ en double, respectivement 6 × 10⁻⁷ et 2 × 10⁻⁶ en simple. Sur le moteur WebAssembly de développement, la comparaison indépendante à NumPy a donné un écart absolu maximal de 3,56 × 10⁻¹⁵ ou moins.

Le corpus historique de 13 827 expressions reste séparé. Parmi les écarts à surveiller figurent les sorties vides de taille 0 × 1 repliées sur 0 × 0, les dimensions unitaires de certaines DCT et la conservation du type complexe sur des résultats purement réels. Les opérations sur les tableaux vides typés et les classes entières ne bénéficient pas encore d’une représentation générale.

## Entiers et tableaux de volume nul

Le [module entier](../core/src/value/integer.rs) prend en charge les six conversions signées et non signées sur 8, 16 et 32 bits. Chaque composante est arrondie au plus proche, les demi-entiers sont arrondis en s’éloignant de zéro et le résultat est saturé aux bornes de la classe. NaN donne zéro. Le moteur réutilise le stockage dense en double, exact sur ces domaines entiers. Le fichier MAT utilise la largeur réelle de chaque classe. L’économie de stockage du fichier ne s’applique donc pas automatiquement à la mémoire de travail.

Les contrôles portent sur le type, les limites, la conversion inverse, l’indexation en lecture, les opérations élémentaires prises en charge et la [restauration](../core/tests/integers070.rs). L’arithmétique entière générale, les opérations bit à bit et les conversions int64 et uint64 restent hors périmètre.

La [représentation des vides](../core/src/value/empty.rs) conserve la classe et les axes sans transmettre un tampon de taille nulle aux noyaux qui attendent des éléments. Le produit de deux matrices 2 × 0 et 0 × 3 produit six zéros. Une différence d’ordre 2 sur la première dimension d’un tableau 2 × 3 × 2 conserve les deux axes suivants. Les [tests de forme](../core/tests/shapesmore070.rs) étudient aussi les types des résultats d’ensembles et les réductions sur pages. Les tableaux vides N-D restent limités à certaines productions, consultations et conversions.

## Analyse numérique

- Les [divisions rectangulaires](../core/src/matrix/solve.rs) utilisent une décomposition QR avec pivotage de colonnes. Une solution de base sur un système sous-déterminé peut différer de la solution de norme minimale. Les essais vérifient entre autres le résidu sur plusieurs seconds membres. La taille est bornée et un pivot singulier sur le chemin carré reste une erreur.
- Les [fonctions matricielles](../core/src/linalg/functions.rs) ciblent les matrices carrées flottantes finies d’ordre au plus 128. L’exponentielle utilise Padé, le logarithme et la racine reposent sur Schur et contrôlent le résidu. Certaines matrices sur les coupures ou mal conditionnées restent refusées. Le calcul du conditionnement réciproque par la norme 1 peut différer de l’estimateur MATLAB. La factorisation de Cholesky accepte le triangle supérieur ou inférieur sur une sortie.
- Les [tests statistiques](../core/tests/statmore070.rs) couvrent entre autres le nombre de combinaisons et les lignes de combinaisons, les moments complexes, les axes de polygones et certaines lois continues et discrètes. Le nombre de lignes et le volume des combinaisons sont bornés.
- Les [fenêtres glissantes](../core/src/signal/moving.rs) étendent les extrema aux données complexes et aux pages. Le [retrait d’une tendance](../core/src/signal/detrend.rs) utilise QR. Les petits résidus peuvent changer la représentation réelle ou complexe par rapport à MATLAB. Le calcul en double est conservé jusqu’à l’arrondi de sortie. Le déroulement d’une phase complexe demande un décalage imaginaire constant par série. Voir les [contrôles signal](../core/tests/signalsmore070.rs).

L’[exemple de traitement d’une série](../examples/arrays070.m) enchaîne les contrôles de dimensions, de saturation, de tendance et de résolution avant de tracer le résidu et le maximum glissant de l’enveloppe.
