# Calcul numérique de la 0.72

## Ce qui a changé

Les [815 divergences recensées en 0.71](couverture-071.md) regroupent 733 refus du moteur, 48 différences de classe ou de nature complexe, une différence de dimensions, 30 différences numériques et trois acceptations supplémentaires. Une correction qui rétablit un refus attendu demeure distincte d’un résultat numérique conforme.

- Les entiers de 8, 16 et 32 bits conservent leur classe dans les opérations concernées. Les calculs de `cumtrapz`, `trapz`, `poly`, `compan`, `unwrap`, `iqr` et `harmmean` [arrondissent ou saturent les intermédiaires](../core/src/value/integer/statistics.rs). Pour `int8([100 100 100])`, chaque somme de voisins sature à 127. L’intégrale finale vaut 127 en double. L’intégrale cumulative vaut `int8([0 64 64])`.
- Les [constructeurs et opérations sur tableaux vides](../core/src/value/empty.rs) conservent les axes, y compris au-delà de deux dimensions. Une réduction le long d’un axe vide peut produire un tableau plein. L’addition et le produit renvoient respectivement zéro et un par tranche vide. Les opérations binaires générales sur tableaux vides N-D restent limitées.
- Les [fonctions élémentaires](../core/src/value/elementary.rs) et les [réductions](../core/src/value/measurements.rs) distinguent une sortie réelle non finie d’une continuation complexe. Les calculs réels évitent de créer une composante imaginaire NaN par multiplication d’un zéro par l’infini. La réduction des grands angles pour le sinus et le cosinus réels passe par `libm` à partir de 2²⁰ radians en valeur absolue.
- `not(NaN)`, une moyenne géométrique de valeurs réelles négatives et `gammaln` sur les réels négatifs sont rejetés dans les cas contrôlés. Le double refus ne valide pas les messages de diagnostic.
- Les [calculs spectraux](../core/src/linalg.rs) à une sortie contrôlent les NaN avant la décomposition. Le spectre de `svd` pour une matrice contenant NaN ou Inf renvoie des NaN, conformément au [changement MATLAB R2021b](https://www.mathworks.com/help/matlab/ref/double.svd.html). Les [tests du cache](../core/tests/svd_forms.rs) vérifient les options invalides et le retour à une matrice finie. La pseudo-inverse d’un vecteur réel fini utilise un réflecteur de Householder quand les intermédiaires sont représentables. La tolérance de rang reste appliquée.
- Pour la [loi de Poisson](../core/src/value/distributions.rs), au-delà de dix millions, lorsque l’indice entier est au moins deux fois la moyenne, la borne supérieure de la queue est inférieure au plus petit nombre positif représentable en double. La limite de travail reste en vigueur pour les autres indices excessifs.

## Vérification intermédiaire sur les références archivées

Le worker Windows de développement a exécuté les 13 827 appels historiques et les 20 996 appels complémentaires de la 0.71. Les sorties MAT ont été relues par lots de 128 avec les références de [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387729). Les tableaux sont comparés en dimensions, en classe, en caractère réel ou complexe puis en valeurs, avec les [tolérances historiques](../test/parity/compare_sweep066.py). La comparaison porte séparément sur les parties réelles et imaginaires.

Avant la restitution exacte de la partie réelle de Hilbert, cette vérification intermédiaire a retrouvé les décisions historiques sans divergence et résolu 806 des 815 écarts de la grille complémentaire. Les neuf lignes suivantes sont conservées pour contrôler les effets des dernières modifications sur les paquets livrés. Les écarts relatifs globaux et le contrôle après permutation ne participent pas aux scores.

| Lignes de la grille 071 | Appels | Diagnostic intermédiaire |
|---|---|---|
| 9342, 12654, 15966, 19278 | `hilbert` pour int16, uint16, int32 et uint32 | Erreurs relatives globales de 2,62 × 10⁻¹⁶ à 3,61 × 10⁻¹⁶. Certaines composantes proches de zéro dépassent le seuil absolu. |
| 16118, 16119 | `xcorr` pour int32, retards 3 et 2 | Erreur relative globale de 3,33 × 10⁻¹⁶. Écarts absolus maximaux à la somme exacte de 2 053 dans MATLAB et 1 019 dans le worker. |
| 19430, 19431 | `xcorr` pour uint32, retards 3 et 2 | Erreur relative globale de 2,84 × 10⁻¹⁷. Écarts absolus maximaux à la somme exacte de 524,498 dans MATLAB et 509 dans le worker. |
| 20035 | `roots([-3 -2 -1 0 1])` | L’ordre de déflation diffère. Le meilleur appariement parmi les 24 permutations donne un écart absolu maximal de 1,05 × 10⁻¹⁵. |

Les huit essais de signal partent de `[-Inf -257 -1 0 1 255 256 Inf NaN]`, converti dans la classe indiquée. L’autocorrélation réelle exacte est symétrique. Sur les retards de −3 à 3, la différence maximale entre les sorties MATLAB aux retards opposés atteint 455,111 en int32 et 252,853 en uint32. Elle vaut zéro pour le worker intermédiaire. Les références restent inchangées.

## Apport de la troisième grille

Le [premier passage MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52954538902) de la grille 072 a mis en évidence 42 divergences supplémentaires. Les trente cas suivants ont été rejoués avec succès sur le worker de développement après correction.

- Les huit appels de `tiedrank` traitent les colonnes d’un tableau à trois dimensions séparément, même lorsque chaque colonne ne contient qu’une valeur. Une ligne à deux dimensions reste classée comme un vecteur.
- Les six appels de `compan` conservent le degré lorsque le premier coefficient est nul. La division réelle par zéro produit une valeur infinie signée ou NaN selon le numérateur.
- Les seize essais sur les axes vides couvrent `range`, `peak2peak`, `find`, `poly`, `det` et `hilbert`. La transformée de Hilbert distingue une collection vide de canaux et des canaux sans échantillons. Ces derniers provoquent une erreur.

Au même stade, les deux anciennes grilles ont conservé toutes leurs décisions conformes. Après restitution exacte de la partie réelle de Hilbert, la ligne 9342 a rejoint les accords. Le détail par moteur livré et les contrôles complémentaires sont établis séparément lors de la qualification des VSIX.

## Résultats MATLAB et WebAssembly

Le [passage MATLAB R2025b de la révision e171eed](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273028) a retenu 33 677 expressions sur les 47 145 soumises. WebAssembly a produit 33 662 résultats conformes en classe, dimensions et valeurs. Les 13 468 doubles refus sont comptés séparément. Parmi les 815 écarts initiaux de la grille 071, 804 sont devenus des accords numériques et trois des doubles refus. Les huit autres dépassent encore les seuils de comparaison par position. Sur la grille 072, 35 des 42 écarts du premier passage ont été résolus. Il reste six différences pour `roots` et une pour `cond` sur une matrice de rang déficient.

Le fichier MATLAB `nonfinite072.mat` du même passage contient le résultat de `svd(single([Inf 0 0;0 1 0]))`, un vecteur colonne single de deux NaN. Le résultat de `svd([NaN 0;0 1],'matrix')` est une matrice double 2 × 2 avec des NaN sur la diagonale et des zéros hors diagonale. Le contrôle distinct de `svd([NaN 0;0 1])` valide deux NaN en colonne. Ces trois contrôles complémentaires ne sont pas ajoutés aux scores des grilles.

## Reproduction

Les [tests Rust dédiés](../core/tests/parity072.rs) exercent les saturations, les dimensions vides, les branches complexes, les grands angles, les vecteurs de petite amplitude et l’isolation des canaux de Hilbert.

```sh
cargo test --locked --manifest-path core/Cargo.toml --test parity072
python test/parity/sweep072.py
```

Le [générateur 072](../test/parity/sweep072.py) ajoute 12 322 expressions distinctes après exclusion des deux grilles précédentes. Elles couvrent notamment les valeurs saturées, les axes vides, les tableaux à quatre dimensions et les écarts d’échelle. Une exécution locale sans comparaison MATLAB ne mesure pas leur conformité. Le [workflow numérique](../.github/workflows/numerical.yml) produit les nouvelles références MATLAB et applique le même comparateur aux trois grilles.
