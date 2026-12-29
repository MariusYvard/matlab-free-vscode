# Calcul scientifique 0.66 — matrices, statistiques et signal

Le moteur Rust intègre 54 nouveaux noms et étend `xcorr`. Les fonctions sont autonomes, partagées entre le natif et WebAssembly. Aucune dépendance d’exécution supplémentaire. Le nombre de noms ne mesure ni les signatures couvertes ni la parité avec MATLAB.

## Périmètre des nouvelles fonctions

| Module sous `core/src/value/` | Fonctions | Contrat et limites |
|---|---|---|
| `construct.rs` | `toeplitz hankel vander compan` | Construction à partir de vecteurs, y compris complexes. Une entrée unique pour `hankel`, `vander` ou `toeplitz` peut aussi être linéarisée par colonne. Priorité au vecteur colonne en cas de raccord incohérent, sans reproduire l’avertissement. |
| | `magic invhilb hadamard wilkinson` | Ordre positif et option de précision. Carrés magiques impairs, pairs simples ou doubles, sauf ordre 2. Hadamard de Sylvester aux puissances de deux. Inverse de Hilbert par coefficients binomiaux jusqu’à 40, avec perte possible des entiers exacts aux grands ordres. |
| | `kron blkdiag trace isdiag issymmetric ishermitian` | Matrices denses, carrées pour `trace`. Option `'skew'` pour les deux derniers prédicats. |
| | `repmat repelem` | Répétitions par axe sur tableaux numériques ou logiques. Multiplicités vectorielles pour `repelem`, zéros permis si la sortie reste non vide. Limite de 16 axes. |
| `fitting.rs` | `poly polyfit roots deconv polyarea` | Polynôme de racines ou caractéristique d’une matrice d’ordre ≤ 40 par Faddeev-LeVerrier. Régression QR avec abscisses réelles et ordonnées éventuellement complexes, degré ≤ 32 et strictement inférieur au nombre de points. Racines par décomposition de Schur, coefficients réels de degré ≤ 128, ordre de sortie non garanti. Division euclidienne, quotient seul. Aires par ligne ou colonne. |
| `geometry.rs` | `inpolygon` | Appartenance logique, frontière incluse, sur requêtes réelles de même forme. Réutilise les contours simples du moteur polygonal. Pas de deuxième sortie de frontière. |
| `observations.rs` | `pdist pdist2 squareform` | Distances euclidienne, carrée, de Manhattan, de Tchebychev, de Minkowski, de Hamming, de Jaccard, cosinus et corrélation sur observations réelles. Matrices symétriques à diagonale nulle ou listes triangulaires de distances. |
| | `tiedrank corr corrcoef cov quantile prctile` | Rangs moyens par colonne ou premier axe non singleton avec ex æquo et NaN exclus. Corrélations de Pearson complexes ou réelles, option Spearman sur les données réelles de `corr`. Covariance selon le diviseur n ou n−1. Quantiles par position au milieu des intervalles de probabilité, NaN exclus, sur un axe de tenseur. |
| `sliding.rs` | `unwrap movmedian movstd movvar movprod medfilt1` | Statistiques glissantes sur tenseurs réels, logiques ou complexes, fenêtre scalaire ou asymétrique, `omitnan`, bords réduits ou écartés. Filtre médian avec zéros ou troncature. Pas de grille temporelle irrégulière. |
| `prediction.rs` | `aryule arburg levinson lpc ac2poly ac2rc rc2poly rc2ac poly2ac poly2rc` | Modèles autorégressifs par autocorrélation biaisée ou erreurs avant/arrière. Récurrences de Levinson-Durbin et conversions inverses entre corrélations, coefficients de réflexion et polynômes normalisés. Estimation par colonne, conversions inverses vectorielles. Énergie positive, stabilité stricte, ordre ≤ 2 048. |
| `responses.rs` | `filtic stepz grpdelay phasez freqs sosfilt xcov`, compléments `xcorr` | Conditions initiales, réponse indicielle de longueur explicite, retard de groupe par dérivée logarithmique, phase déroulée, réponse analogique sur grille explicite et cascade de biquads normalisés. Corrélation et covariance avec retard maximal, normalisation et voies multiples. |

Ces signatures couvrent la première sortie sur des données denses. Seules certaines formes vides sont prises en charge. La sortie vide de `roots` appliquée à un scalaire reste 0 × 0 en double au lieu de 0 × 1 dans la classe de l’entrée. Les formes non prises en charge, les dépassements des limites matricielles et les coûts excessifs peuvent produire un diagnostic. Les méthodes directes de corrélation et de fenêtre sont bornées en travail. Les coefficients mal conditionnés, les fortes dynamiques, les fréquences singulières, les options avancées et les avertissements MATLAB restent à qualifier. Les entrées `single` utilisent le mécanisme de quantification du moteur, avec calcul intermédiaire en double.

## Corrections issues du balayage MATLAB R2025b

- `quantile(X,1)` prend la probabilité 1 et renvoie le maximum des observations présentes. Un entier n strictement supérieur à 1 génère n probabilités. Pour un vecteur colonne sans dimension explicite, `quantile(X,2)` produit une ligne. Pour `quantile(X,2,1)`, les deux résultats suivent le premier axe.
- `hankel`, `compan` et `blkdiag` conservent le type logique sur leurs entrées entièrement logiques. La [trace](https://www.mathworks.com/help/matlab/ref/trace.html) refuse les matrices rectangulaires.
- [`corrcoef`](https://www.mathworks.com/help/matlab/ref/corrcoef.html) sur deux scalaires numériques finis distincts produit 1 et sur deux scalaires identiques produit NaN. Le retard maximal explicite de `xcorr` sur un scalaire produit une colonne.
- Les fenêtres complexes de `movstd` et `movvar` utilisent le module des écarts à la moyenne. `movprod` conserve le produit complexe. `movmedian` et [`tiedrank`](https://www.mathworks.com/help/stats/tiedrank.html) ordonnent les valeurs complexes par module, puis par argument. Les cas de modules égaux avec des phases distinctes restent à qualifier.

## Résultat local

Le CLI Rust de développement Windows a fourni 97 sorties et 827 valeurs conformes aux références analytiques, NumPy et SciPy du comparateur, avec une erreur absolue maximale de 1,66533 × 10⁻¹⁴. Cette mesure locale n’établit pas à elle seule la parité avec MATLAB. Pour les résultats contre MATLAB et les paquets qualifiés, consulter les journaux de la campagne 0.66.

## Reproduction

- [Exemple de filtrage et prédiction](../examples/science066.m) à exécuter dans MATLAB Free.
- `cargo test --manifest-path core/Cargo.toml --test science066` pour les identités, les bords, les refus et l’exécution du [corpus](../test/parity/science066_cases.m).
- `python test/parity/science066.py --scipy` pour les références locales NumPy, SciPy, équations indépendantes et exemples analytiques. `MFV_CLI` permet de désigner l’exécutable à vérifier.
- Dans MATLAB avec Statistics and Machine Learning Toolbox et Signal Processing Toolbox, depuis `test/parity`, lancer `science066`. Depuis la racine du dépôt, lancer `python test/parity/science066.py chemin_du_dossier_mat`. Le [comparateur](../test/parity/science066.py) vérifie les noms exacts, les formes, le type logique ou numérique avec précision réelle ou complexe et les valeurs, NaN compris. Seuil absolu de 3 × 10⁻¹² et relatif de 2 × 10⁻¹¹ pour les doubles ou 2 × 10⁻⁶ pour les simples. La comparaison de racines porte sur un ensemble réel trié.

## Références de comportement

- MathWorks décrit les conventions de [Toeplitz](https://www.mathworks.com/help/matlab/ref/toeplitz.html), [répétition](https://www.mathworks.com/help/matlab/ref/repelem.html), [régression polynomiale](https://www.mathworks.com/help/matlab/ref/polyfit.html) et [classification polygonale](https://www.mathworks.com/help/matlab/ref/inpolygon.html).
- Les règles de [distance](https://www.mathworks.com/help/stats/pdist2.html), [corrélation](https://www.mathworks.com/help/stats/corr.html), [quantile](https://www.mathworks.com/help/matlab/ref/quantile.html) et [filtrage médian](https://www.mathworks.com/help/signal/ref/medfilt1.html) guident les options documentées.
- Les algorithmes de [Levinson](https://www.mathworks.com/help/signal/ref/levinson.html), [Burg](https://www.mathworks.com/help/signal/ref/arburg.html), [Yule-Walker](https://www.mathworks.com/help/signal/ref/aryule.html), [conversion inverse](https://www.mathworks.com/help/signal/ref/rc2ac.html), [retard de groupe](https://www.mathworks.com/help/signal/ref/grpdelay.html) et [covariance croisée](https://www.mathworks.com/help/matlab/ref/xcov.html) sont implémentés indépendamment en Rust.

## Deuxième candidat

- Les [quantiles](https://www.mathworks.com/help/matlab/ref/quantile.html) distinguent la probabilité 1 du nombre entier de fractiles strictement supérieur à 1. Les vecteurs de probabilité, les axes explicites et les données de dimension supérieure ont des sondes distinctes.
- `eig` trie les valeurs des matrices hermitiennes et applique la même permutation aux vecteurs propres. Les entrées single restent typées lors de la restitution des décompositions et des coordonnées. Les calculs internes utilisent encore le stockage élargi.
- `median` partage l’algorithme de sélection des fenêtres glissantes, avec axe, réduction globale, omission des valeurs manquantes et comparaisons complexes. `diag` conserve le type logique. Le remplissage de `fft` et `ifft` à partir d'un scalaire sans axe explicite produit une ligne.
- `union`, `intersect`, `setdiff` et `setxor` fournissent une sortie numérique, avec ordre trié ou stable et comparaison par lignes sur les matrices denses prises en charge. `ismember` peut aussi renvoyer le premier indice en ordre colonne. `isequaln` accepte les comparaisons numériques et logiques. La forme et la classe des tableaux vides restent partielles.
- Sur [filtic](https://www.mathworks.com/help/signal/ref/filtic.html), le résultat observé de R2025b est une ligne pour les cinq combinaisons essayées. L'aide consultée décrit une colonne. La qualification conserve les mesures de la version de référence.

Les [contrats archivés](../test/parity/contracts066.py) proviennent du [run MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52512237144). Un test Rust relit les 6 441 cas conformes du premier candidat, sans intégrer le fichier au moteur de production. Les workers comparent aussi les trames MFM1 des 2 749 sorties double non vides à deux dimensions. Ces contrôles se recouvrent.
