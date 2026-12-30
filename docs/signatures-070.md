# Signatures et références numériques · 0.70.0

Le [corpus fixe](couverture-070.md) sert à mesurer l’évolution entre versions. Les scripts ci-dessous isolent les nouvelles capacités et contrôlent des interactions entre fonctions. On ne les additionne pas aux 13 827 expressions du corpus.

## Calcul sur des tableaux denses

Le [script MATLAB](../test/parity/signal070_cases.m) et le [comparateur](../test/parity/signal070.py) échangent les données par fichier MAT. Pour les deux versions de référence disponibles, MATLAB R2025b et le calcul local indépendant avec NumPy, la comparaison exige les mêmes identifiants, dimensions et types. La tolérance absolue vaut 6 × 10⁻⁷ en simple précision et 3 × 10⁻¹² en double. La tolérance relative vaut respectivement 2 × 10⁻⁶ et 2 × 10⁻¹¹.

| Résultats | Appels et caractéristiques contrôlées |
|---|---|
| r01 à r04 | Expansion de 2 × 1 × 4 vers 2 × 3 × 4, produit élémentaire complexe, module et addition en simple précision |
| r05 à r08 | `dot(z,a,3)`, `std(z,0,2)`, `var(z,1,1)`, `var(single(a),1,3)` avec vérification des axes conservés |
| r09 à r14 | `diag` aux décalages −2 et +1, `nonzeros`, `unique`, `sort` à modules égaux et `eps` |
| r15 à r20 | `acosh`, `asinh`, `atanh`, `acot`, `sec`, `expm1` sur trois points complexes |
| r21 à r26 | `exppdf`, `expcdf`, `raylpdf`, `raylcdf`, `wblpdf`, `wblcdf` avec échelle 2 et forme implicite pour Weibull |

La [référence MathWorks](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52809439042) concerne 26 sorties et 205 valeurs finies. Ce choix n’établit pas le comportement aux singularités, sur toutes les coupures complexes ou pour toutes les options de chaque fonction. Les lois évaluées hors du domaine réel représentent un prolongement numérique.

## Contrôles distincts

- [Objets](objets-070.md) · dix vérifications de projet pour les propriétés, les méthodes et l’héritage.
- [Simulation](simulation-070.md) · comparaison de trajectoires temporelles et de grandeurs dérivées. Les mesures d’énergie dépendent des sorties simulées.
- [FFT](fft-070.md) · la validation d’un spectre après modification partielle et la mesure du temps de calcul sont deux contrôles indépendants.
