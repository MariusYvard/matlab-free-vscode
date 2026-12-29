# Calcul numérique et classes de précision en 0.65

La révision 2 ajoute les [distributions et traitements du signal](toolbox-065.md). Le [banc de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52328662630) exécute 72 sorties pour 48 noms, 272 valeurs confrontées à MATLAB R2025b. La vérification inclut les dimensions, le type et les valeurs non finies des cas sélectionnés. Les [familles de lois documentées](https://www.mathworks.com/help/stats/supported-distributions.html) comportent aussi des objets ajustés et des méthodes qui restent hors du champ de ce banc.

Depuis une section VS Code, essayer le [script de probabilités et de fonctions cylindriques](../examples/probability065.m). Les expressions du [jeu de référence](../test/parity/library065_cases.m) montrent les signatures précises. Une sortie réussie sur un tableau ne garantit pas la prise en charge de tous les arguments d’une fonction.

## Nouvelles familles

| Appels | Domaine de calcul autonome |
|---|---|
| [pascal](https://www.mathworks.com/help/matlab/ref/pascal.html) | Matrice symétrique, facteur triangulaire signé avec 1, permutation transposée avec 2. Le signe dépend de la parité et le cube de la troisième forme est l’identité en arithmétique exacte. Option finale `'single'` ou `'double'`. Le résultat de `pascal(0,2)` est une ligne 1 × 0, tandis que `pascal(0)` est de taille 0 × 0. |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | Pour −256 ≤ x < 0 et 0 ≤ a ≤ 10⁶, intégration terme à terme de la série de exp(−xt) sur [0,1]. Le facteur complexe vient de la puissance principale xᵃ. Pour a entier les valeurs sont réelles, avec un plan imaginaire nul conservé dans le MAT comme dans MATLAB R2025b. Les variantes lower, upper, scaledlower et scaledupper partagent la série. Les grandes amplitudes et les soustractions près d’un zéro restent à qualifier. |
| [betainc](https://www.mathworks.com/help/matlab/ref/betainc.html), [psi](https://www.mathworks.com/help/matlab/ref/psi.html) | Calcul en double ou avec résultat single. La dérivée de psi reste bornée aux ordres 0 à 16 et aux arguments non négatifs. Le cas bêta avec un paramètre nul dans l’intervalle ouvert est traité comme une limite. |
| [betaincinv](https://www.mathworks.com/help/matlab/ref/betaincinv.html), [gammaincinv](https://www.mathworks.com/help/matlab/ref/gammaincinv.html), [erfinv](https://www.mathworks.com/help/matlab/ref/erfinv.html), [erfcinv](https://www.mathworks.com/help/matlab/ref/erfcinv.html) | Recherche dichotomique parmi les représentations positives des doubles, au plus 63 évaluations. Les deux premières fonctions acceptent lower et upper avec des paramètres de forme strictement positifs. Les très petites probabilités utilisent la queue demandée sans former son complément. |
| [besselj](https://www.mathworks.com/help/matlab/ref/besselj.html), [besseli](https://www.mathworks.com/help/matlab/ref/besseli.html) | Ordres négatifs fractionnaires jusqu’à −16, sauf voisinage à moins de 10⁻⁷ d’un entier et argument nul. Domaine des [séries de la 0.64](version-064.md) conservé. Pour un argument réel négatif, branche de phase positive π. |
| [bessely](https://www.mathworks.com/help/matlab/ref/bessely.html), [besselh](https://www.mathworks.com/help/matlab/ref/besselh.html) | Y entier à argument réel avec prolongement sur l’axe négatif. H accepte les espèces 1 et 2 et leur mise à l’échelle sur l’axe réel positif. Pour les ordres fractionnaires, 0 < x ≤ 8, module de l’ordre ≤ 16 et distance à un entier ≥ 10⁻⁴. La combinaison des J opposés perd de la précision près des entiers. |
| [besselk](https://www.mathworks.com/help/matlab/ref/besselk.html) | Quadrature de exp(−x cosh(t)) cosh(νt) avec échelle exp(x) intégrée. Pas réduit selon x et raffiné jusqu’à convergence. Ordre réel de module ≤ 32 et 10⁻¹² ≤ x ≤ 10¹², limite infinie en zéro. Débordement intermédiaire ou absence de convergence signalés. |

## Probabilités

Le [module de probabilités](../core/src/value/probability.rs) fournit sept lois continues. Chaque fonction accepte des tableaux réels de même forme ou des scalaires. Les fonctions de répartition acceptent l’option finale `'upper'`. Les paramètres de forme et d’échelle doivent être strictement positifs et finis. Le mode autonome ne calcule pas les intervalles de confiance ni les variantes sur objets de distribution.

| Loi et paramètres | Densité | Répartition | Quantile |
|---|---|---|---|
| [Normale](https://www.mathworks.com/help/stats/normcdf.html), μ, σ | normpdf | normcdf | norminv |
| [Lognormale](https://www.mathworks.com/help/stats/logncdf.html), μ, σ du logarithme | lognpdf | logncdf | logninv |
| [Exponentielle](https://www.mathworks.com/help/stats/expcdf.html), moyenne | exppdf | expcdf | expinv |
| [Khi-deux](https://www.mathworks.com/help/stats/chi2cdf.html), degrés de liberté | chi2pdf | chi2cdf | chi2inv |
| [Student](https://www.mathworks.com/help/stats/tcdf.html), degrés de liberté | tpdf | tcdf | tinv |
| [Gamma](https://www.mathworks.com/help/stats/gamcdf.html), forme et échelle | gampdf | gamcdf | gaminv |
| [Bêta](https://www.mathworks.com/help/stats/betacdf.html), deux paramètres de forme | betapdf | betacdf | betainv |

## Précision et persistance

Les matrices et tenseurs denses non vides peuvent conserver la classe single. La conversion arrondit séparément les composantes réelle et imaginaire au format IEEE binary32. Les calculs utilisent des registres et tampons élargis en double, puis arrondissent le résultat des opérations prises en charge. La mémoire interne des doubles reste donc nécessaire. Le format MAT niveau 5 écrit une classe mxSINGLE et des plans miSINGLE. La conversion explicite `double(x)` permet de reprendre les calculs qui exigent cette classe.

Le périmètre contrôlé comprend les conversions, les constructeurs `ones`, `zeros` et `eye` avec option de type, l’arithmétique élémentaire, les affectations indexées, plusieurs fonctions spéciales et les fichiers MAT. Les transformées, les solveurs, les opérations sur données creuses et les autres bibliothèques ne garantissent pas la propagation de la classe. Les tableaux vides typés single restent hors périmètre. Rien ne garantit l’identité bit à bit avec un calcul qui arrondit chaque opération intermédiaire en simple précision.

## Reproduction

Le [comparateur](../test/parity/library065.py) exige les 60 sorties, la classe déclarée dans le MAT, la forme, le caractère complexe, les NaN et les infinis. Pour les valeurs finies la tolérance relative est de 2 × 10⁻¹¹ en double et 2 × 10⁻⁶ en single. La tolérance absolue est de 3 × 10⁻¹², ramenée à zéro sur la petite queue de la loi normale. Le [test Rust](../core/tests/library065.rs) vérifie séparément les erreurs, le retour arrière, les identités de Bessel, le cube des matrices et les queues jusqu’à 10⁻⁴⁰.

Avec `MFV_CLI` pointant sur le moteur compilé, lancer depuis la racine du dépôt les commandes suivantes. Le premier contrôle fonctionne sans installation MathWorks. Les deux suivants demandent MATLAB avec Statistics and Machine Learning Toolbox pour produire les références, puis Python pour la comparaison.

```sh
python test/parity/library065.py --scipy
matlab -batch "cd test/parity; library065"
python test/parity/library065.py
```

Le contrôle local Windows GNU avec SciPy sur le CLI de développement a comparé 236 valeurs. L’écart absolu maximal de 3,73 × 10⁻⁹ provient du résultat single de betainc. Les références MATLAB de la version sont suivies dans le [bilan de qualification](performances-065.md).
