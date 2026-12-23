# Produits par pages et traitement du signal · MATLAB Free 0.62.0

L’[exemple calcul062](../examples/calcul062.m) produit un balayage de 8 à 80 Hz, le filtre sur deux voies et mesure leurs composantes à quatre fréquences. Il découpe les 256 échantillons en quatre fenêtres pour calculer simultanément leurs matrices de Gram. Chaque diagonale donne l’énergie de la voie correspondante sur la fenêtre.

## Produits après édition de matrices

Le [bilan 0.61](performances-061.md) montre une hausse du P95 sur les six éditions lorsque les deux opérandes changent. La [mise à jour incrémentale](../core/src/matrix/product.rs) contrôle désormais la liste des écritures de B pour repérer les colonnes à recalculer. Le même mécanisme existait déjà pour les lignes de A. La liste contient au plus 64 indices pour les tampons de 2 048 à 65 536 coefficients.

* Une référence faible vérifie que la version mise en cache est exactement celle dont provient la liste. En son absence, le moteur compare les colonnes entières. Les écritures répétées sont jugées sur leur valeur finale. Une valeur rétablie ne provoque aucune mise à jour. Les signes de zéro restent distincts.
* Lorsque les deux entrées changent, le moteur recalcule les lignes avec l’ancienne matrice de droite puis les colonnes avec la nouvelle matrice de gauche. Les intersections incluent ainsi les deux modifications. Les produits scalaires utilisent toute la dimension intérieure. Les panneaux en cache restent intacts si un changement est refusé.
* Un [accès en écriture réservé aux réels](../core/src/matrix/buffer.rs) conserve le classement réel d’un résultat déjà vérifié, y compris après détachement d’une copie partagée. Les bandes de huit lignes se chargent par tranches contiguës dans chaque colonne. En WebAssembly SIMD, les petits groupes peuvent utiliser la même tuile de quatre lignes ou colonnes que le calcul complet. Les noyaux natifs conservent les panneaux de huit.

Pour isoler la sélection des lignes et colonnes, lancer depuis la racine du dépôt le [profil Rust](../core/src/matrix/product/profile062.rs) explicitement exclu des tests ordinaires.

```sh
cargo test --locked --manifest-path core/Cargo.toml --release --lib profile_plans_062 -- --ignored --nocapture
```

Le profil traite les formes 64 × 64 × 64, 128 × 128 × 128, 384 × 64 × 32, 512 × 64 × 32 et 1 024 × 64 × 32. Il mesure deux niveaux d’édition sur la forme 384. Après 20 passages d’échauffement par scénario, 240 passages sont conservés. Le champ `first` fait tourner l’ordre entre comparaison générale (0), indices conservés (1) et produit complet (2). Les temps en nanosecondes de détection des lignes et colonnes sont des moyennes de 16 appels. Les colonnes `refresh_*` concernent les modifications des deux opérandes et `left_*` celles de A seul. La préparation des données et des panneaux précède le chronomètre. Le détachement du résultat partagé est inclus dans les mises à jour.

Chaque passage compare les parties réelles et imaginaires bit à bit avec le produit complet. Les plans comparés appartiennent au même exécutable. Ces durées isolent le coût de la décision et du produit, sans l’interpréteur, l’éditeur ni le transport du worker. Pour établir une évolution entre versions, il faut aussi comparer les paquets sur la même machine.

## Quinze fonctions numériques

Les liens du tableau renvoient aux spécifications MathWorks. Les [fonctions implémentées](../core/src/signal/library.rs) portent sur des tableaux denses non vides en double précision.

| Fonctions | Comportement couvert |
|---|---|
| [pagemtimes](https://www.mathworks.com/help/matlab/ref/pagemtimes.html) | Produit des deux premières dimensions, avec expansion des axes suivants de longueur 1. La forme à quatre arguments accepte `'none'`, `'transpose'` ou `'ctranspose'` pour chaque entrée. |
| [pagetranspose](https://www.mathworks.com/help/matlab/ref/pagetranspose.html), [pagectranspose](https://www.mathworks.com/help/matlab/ref/pagectranspose.html) | Échange des deux premiers axes sur toutes les pages. La seconde fonction conjugue aussi les coefficients. |
| [convmtx](https://www.mathworks.com/help/signal/ref/convmtx.html) | Matrice de convolution linéaire complète. L’orientation du filtre détermine celle de la matrice. |
| [upsample](https://www.mathworks.com/help/signal/ref/upsample.html), [downsample](https://www.mathworks.com/help/signal/ref/downsample.html) | Insertion de zéros ou sélection périodique par colonne. La phase entière va de 0 à n−1. Les vecteurs lignes conservent leur orientation. Une sélection vide donne `[]`. |
| [upfirdn](https://www.mathworks.com/help/signal/ref/upfirdn.html) | Interpolation entière, filtrage FIR puis décimation entière. Seuls les termes utiles aux instants de sortie sont calculés. Un filtre commun, un signal commun et les paires de colonnes sont acceptés. |
| [fftfilt](https://www.mathworks.com/help/signal/ref/fftfilt.html) | Filtrage FIR réel ou complexe par addition de blocs recouvrants. La longueur FFT demandée est arrondie à une puissance de deux suffisante pour le filtre. Par défaut, le moteur part du double de la longueur du filtre. La sortie conserve la longueur du signal. |
| [goertzel](https://www.mathworks.com/help/signal/ref/goertzel.html) | Grille complète par FFT ou indices explicites, y compris fractionnaires. L’indice 1 correspond à la composante continue. Axe existant explicite ou première dimension non unitaire. |
| [czt](https://www.mathworks.com/help/signal/ref/czt.html) | Transformée en Z sur vecteurs, matrices et tableaux 3D. Sur le cercle par défaut, le moteur replie les échantillons modulo la longueur demandée avant la FFT si celle-ci est plus courte. Le contour complexe `w,a` accepte des paramètres finis non nuls. |
| [square](https://www.mathworks.com/help/signal/ref/square.html), [sawtooth](https://www.mathworks.com/help/signal/ref/sawtooth.html) | Signaux de période 2π. Rapport cyclique en pourcentage pour le créneau et position relative du sommet entre 0 et 1 pour la dent de scie. |
| [rectpuls](https://www.mathworks.com/help/signal/ref/rectpuls.html), [tripuls](https://www.mathworks.com/help/signal/ref/tripuls.html) | Impulsion de largeur positive. Le rectangle inclut la borne gauche et exclut la droite. L’asymétrie du triangle va de −1 à 1. |
| [chirp](https://www.mathworks.com/help/signal/ref/chirp.html) | Balayage linéaire, quadratique ou logarithmique à fréquences positives, phase en degrés, sortie réelle ou complexe. Le balayage quadratique accepte une forme concave ou convexe. |

Les indices explicites de `goertzel` et les contours personnalisés de `czt` utilisent une évaluation polynomiale par la méthode de Horner. Un contour éloigné du cercle unité peut dépasser la dynamique des doubles. Les fonctions conservent la limite d’un million de coefficients par tableau. Les produits par pages, les évaluations directes et le filtrage polyphasé limitent le travail estimé à 50 millions de termes. Le cumul des longueurs de blocs FFT de `fftfilt` est limité à 16 millions de points.

## Reproduire les contrôles

```sh
cargo test --locked --manifest-path core/Cargo.toml --lib -- cache::tests matrix:: signal::library fourier::
cargo build --locked --manifest-path core/Cargo.toml --bin mfv-core
MFV_CLI=core/target/debug/mfv-core python test/parity/calcul062.py --numpy
```

Le [script partagé](../test/parity/calcul062_cases.m) enchaîne les modifications des deux opérandes, de B puis de A pour une forme 384 × 64 × 32. Il exerce aussi les produits complexes de rang quatre et les quinze fonctions. Le [contrôle Python](../test/parity/calcul062.py) vérifie les dimensions, le caractère réel ou complexe et la finitude des valeurs. Les tolérances absolue et relative valent 2 × 10⁻¹¹.

Pour la référence MathWorks, lancer `calcul062` dans `test/parity` avec Signal Processing Toolbox. La [fonction MATLAB](../test/parity/calcul062.m) crée `calcul062.mat`. Retirer ensuite `--numpy` de la commande Python pour confronter MATLAB aux calculs NumPy et SciPy puis le moteur à MATLAB. Le même script accepte `MFV_VSIX` et `MFV_EXPECT` parmi `wasm`, `native` et `auto` pour contrôler un paquet.

Le 23 décembre 2026, en mode debug Windows GNU x64, les 62 tests ciblés Rust ont réussi et le profil de durée a été exclu comme prévu. La CLI a reproduit les 36 tableaux de référence NumPy et SciPy, soit 49 848 valeurs avec un écart absolu maximal de 8,492 × 10⁻¹⁴ arrondi par excès. L’exemple a renvoyé une énergie de 29,054647584557586 pour la première voie de la première fenêtre. Ces résultats locaux ne couvrent ni la comparaison MATLAB ni les mesures des paquets.
