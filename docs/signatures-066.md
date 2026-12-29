# Contrats d’appel · MATLAB R2025b

La [grille versionnée](../test/parity/sweep066.py) fournit les mêmes 13 827 expressions aux deux VSIX portables. [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826499) a produit les sorties attendues avec les produits disponibles sur ce runner. Un seul résultat est demandé. Les comptages sont limités à cette grille. Les contrôles historiques et les 97 sorties scientifiques se recoupent avec elle.

| Édition | Noms exécutés | Expressions exécutées | Formes exécutées | Expressions conformes | Formes avec accord |
|---|---:|---:|---:|---:|---:|
| 0.65 R3 | 208 | 6 400 | 5 639 | 5 903 | 5 221 |
| 0.66 R2 | 240 | 7 683 | 6 739 | 7 399 | 6 486 |

Une forme regroupe un nom et les profils de ses arguments, avec classe et géométrie des données. Deux dimensions alternatives passées comme scalaires sont regroupées. Ce chiffre ne représente pas autant de surcharges MATLAB ni de signatures documentaires uniques. Une forme avec au moins un accord peut aussi contenir un échec. La [grille compressée](benchmark-signatures-066.json.gz) donne les résultats par appel.

| Classement | 0.65 R3 | 0.66 R2 |
|---|---:|---:|
| Accord | 5 903 | 7 399 |
| Résultat MATLAB seul | 4 911 | 3 608 |
| Type ou complexité différents | 252 | 27 |
| Forme différente | 39 | 82 |
| Valeurs hors tolérance | 11 | 0 |
| Deux rejets | 2 516 | 2 536 |
| Calcul local malgré un rejet MATLAB | 195 | 175 |
| Exclus | 0 | 0 |

1 496 accords nouveaux, 0 perdus. Écarts entre les classifications WASM du poste et du workflow de référence sur le candidat · 0. La suite de non-régression fixe aussi les 6 441 succès du premier candidat [8453e9b](https://github.com/MariusYvard/matlab-free-vscode/commit/8453e9b904decbecea5a58d76b7de5d44270e392).

Le [comparateur](../test/parity/compare_sweep066.py) vérifie d'abord les dimensions, la classe puis la présence d'une composante complexe. Pour les données flottantes, par composante, l'écart admis vaut la tolérance relative multipliée par la valeur absolue de la référence plus un dixième de la tolérance relative. Elle vaut 2 × 10⁻¹¹ en double et 3 × 10⁻⁶ en simple. NaN doit occuper la même position. Les rejets communs, avertissements non mesurés et fonctions absentes ne sont pas assimilés à des accords.

Parmi les 82 écarts de dimensions du candidat, 58 correspondent à des appels que la R3 refusait. Quinze des 39 anciens écarts de dimensions sont corrigés. Les tableaux vides peuvent perdre type et orientation. Les plus grands groupes de refus malgré un résultat MATLAB sont `trapz` (68), `cumtrapz` (68), `normpdf` (60), `wblpdf` (59), `wblcdf` (59), `diag` (59), `sort` (45), `std` (44), `var` (44), `max` (44). Chaque groupe porte sur des variantes d’entrée.

## Résultats par nom

Parmi 266 noms soumis au banc, 261 ont produit au moins un résultat de référence. Sur les 11 116 tentatives pour lesquelles MATLAB a fourni une valeur, la R2 en reproduit 7 399 (66,56 %), la R3 précédente 5 903 (53,10 %). La grille privilégie les variantes de types et de formes. Ces ratios ne se transposent pas à un script choisi au hasard.

**32 noms supplémentaires avec un accord sur cette grille** · `blkdiag`, `compan`, `corr`, `corrcoef`, `cov`, `deconv`, `hankel`, `intersect`, `isdiag`, `isequaln`, `ishermitian`, `ismember`, `issymmetric`, `kron`, `movmedian`, `movprod`, `movstd`, `movvar`, `pdist2`, `poly`, `polyarea`, `prctile`, `quantile`, `roots`, `setdiff`, `setxor`, `tiedrank`, `toeplitz`, `trace`, `union`, `unwrap`, `vander`.

**21 noms avec une sortie MATLAB et aucun accord sur cette grille** · `chol`, `detrend`, `dot`, `eps`, `expm`, `int16`, `int32`, `int8`, `isfloat`, `isinteger`, `logm`, `nchoosek`, `nonzeros`, `rcond`, `sqrtm`, `uint16`, `uint32`, `uint8`, `unique`, `wblcdf`, `wblpdf`. Une fonction peut néanmoins prendre en charge d’autres signatures que les formes choisies.

Les opérations intersect, setdiff et setxor regroupent 52 des 82 écarts de dimensions. Les refus malgré un résultat MATLAB dominent pour les intégrales trapézoïdales et certaines lois de probabilité. Les rejets réciproques n’entrent pas dans les accords. La dernière colonne indique les résultats supplémentaires produits localement lorsque MATLAB refuse la tentative.

| Nom | Tentatives | Sorties MATLAB | Accords 065 | Accords 066 | Refus 066 | Forme | Type | Acceptation supplémentaire |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `abs` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `acos` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `acosd` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `acosh` | 33 | 26 | 5 | 5 | 21 | 0 | 0 | 0 |
| `acot` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `acotd` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `acoth` | 33 | 26 | 5 | 5 | 21 | 0 | 0 | 0 |
| `acsc` | 33 | 26 | 5 | 5 | 21 | 0 | 0 | 0 |
| `acscd` | 33 | 26 | 5 | 5 | 21 | 0 | 0 | 0 |
| `acsch` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `all` | 99 | 99 | 82 | 82 | 15 | 2 | 0 | 0 |
| `and` | 66 | 42 | 30 | 30 | 12 | 0 | 0 | 20 |
| `angle` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `any` | 99 | 99 | 82 | 82 | 15 | 2 | 0 | 0 |
| `asec` | 33 | 26 | 5 | 5 | 21 | 0 | 0 | 0 |
| `asecd` | 33 | 26 | 5 | 5 | 21 | 0 | 0 | 0 |
| `asech` | 33 | 26 | 9 | 9 | 17 | 0 | 0 | 0 |
| `asin` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `asind` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `asinh` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `atan` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `atan2` | 66 | 28 | 12 | 24 | 4 | 0 | 0 | 0 |
| `atan2d` | 66 | 28 | 12 | 24 | 4 | 0 | 0 | 0 |
| `atand` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `atanh` | 33 | 26 | 9 | 9 | 17 | 0 | 0 | 0 |
| `besseli` | 66 | 28 | 26 | 26 | 2 | 0 | 0 | 0 |
| `besselj` | 66 | 28 | 26 | 26 | 2 | 0 | 0 | 0 |
| `besselk` | 66 | 28 | 26 | 26 | 2 | 0 | 0 | 0 |
| `bessely` | 66 | 28 | 26 | 26 | 2 | 0 | 0 | 0 |
| `beta` | 66 | 28 | 26 | 26 | 2 | 0 | 0 | 0 |
| `betaln` | 66 | 28 | 26 | 26 | 2 | 0 | 0 | 0 |
| `blkdiag` | 66 | 56 | 0 | 50 | 6 | 0 | 0 | 0 |
| `cart2pol` | 66 | 28 | 12 | 24 | 4 | 0 | 0 | 0 |
| `ceil` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `chi2cdf` | 66 | 42 | 26 | 26 | 16 | 0 | 0 | 0 |
| `chi2inv` | 66 | 50 | 26 | 26 | 24 | 0 | 0 | 0 |
| `chi2pdf` | 66 | 54 | 26 | 26 | 28 | 0 | 0 | 0 |
| `chol` | 33 | 6 | 0 | 0 | 6 | 0 | 0 | 0 |
| `circshift` | 66 | 66 | 56 | 56 | 10 | 0 | 0 | 0 |
| `compan` | 33 | 15 | 0 | 10 | 5 | 0 | 0 | 0 |
| `complex` | 66 | 42 | 30 | 30 | 12 | 0 | 0 | 0 |
| `cond` | 33 | 22 | 10 | 20 | 2 | 0 | 0 | 5 |
| `conj` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `conv` | 66 | 30 | 30 | 30 | 0 | 0 | 0 | 0 |
| `conv2` | 66 | 56 | 50 | 50 | 6 | 0 | 0 | 0 |
| `corr` | 99 | 60 | 0 | 60 | 0 | 0 | 0 | 0 |
| `corrcoef` | 99 | 58 | 0 | 52 | 6 | 0 | 0 | 0 |
| `cos` | 33 | 26 | 20 | 20 | 6 | 0 | 0 | 5 |
| `cosd` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `cosh` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `cot` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `cotd` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `coth` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `cov` | 99 | 59 | 0 | 57 | 2 | 0 | 0 | 0 |
| `csc` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `cscd` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `csch` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `ctranspose` | 33 | 28 | 25 | 25 | 3 | 0 | 0 | 0 |
| `cummax` | 99 | 99 | 84 | 84 | 15 | 0 | 0 | 0 |
| `cummin` | 99 | 99 | 84 | 84 | 15 | 0 | 0 | 0 |
| `cumprod` | 99 | 99 | 84 | 84 | 15 | 0 | 0 | 0 |
| `cumsum` | 99 | 99 | 84 | 84 | 15 | 0 | 0 | 0 |
| `cumtrapz` | 99 | 99 | 31 | 31 | 68 | 0 | 0 | 0 |
| `dct` | 99 | 78 | 64 | 64 | 12 | 2 | 0 | 15 |
| `deconv` | 66 | 33 | 0 | 30 | 3 | 0 | 0 | 0 |
| `deg2rad` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `det` | 33 | 10 | 4 | 8 | 2 | 0 | 0 | 2 |
| `detrend` | 33 | 26 | 0 | 0 | 26 | 0 | 0 | 0 |
| `diag` | 99 | 84 | 20 | 25 | 59 | 0 | 0 | 0 |
| `diff` | 99 | 99 | 59 | 59 | 24 | 10 | 6 | 0 |
| `dot` | 66 | 38 | 0 | 0 | 38 | 0 | 0 | 0 |
| `double` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `eig` | 33 | 10 | 3 | 8 | 2 | 0 | 0 | 2 |
| `eps` | 33 | 26 | 0 | 0 | 26 | 0 | 0 | 0 |
| `eq` | 66 | 66 | 50 | 50 | 16 | 0 | 0 | 0 |
| `erf` | 33 | 14 | 13 | 13 | 1 | 0 | 0 | 0 |
| `erfc` | 33 | 14 | 13 | 13 | 1 | 0 | 0 | 0 |
| `erfcinv` | 33 | 14 | 13 | 13 | 1 | 0 | 0 | 0 |
| `erfcx` | 33 | 14 | 13 | 13 | 1 | 0 | 0 | 0 |
| `erfinv` | 33 | 14 | 13 | 13 | 1 | 0 | 0 | 0 |
| `exp` | 33 | 26 | 20 | 20 | 6 | 0 | 0 | 5 |
| `expcdf` | 66 | 59 | 26 | 26 | 33 | 0 | 0 | 0 |
| `expinv` | 66 | 59 | 26 | 26 | 33 | 0 | 0 | 0 |
| `expm` | 33 | 10 | 0 | 0 | 10 | 0 | 0 | 0 |
| `expm1` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `exppdf` | 66 | 59 | 26 | 26 | 33 | 0 | 0 | 0 |
| `factorial` | 33 | 6 | 5 | 5 | 1 | 0 | 0 | 0 |
| `fft` | 99 | 99 | 76 | 81 | 18 | 0 | 0 | 0 |
| `fft2` | 33 | 33 | 27 | 27 | 6 | 0 | 0 | 0 |
| `fftshift` | 99 | 99 | 81 | 81 | 18 | 0 | 0 | 0 |
| `filter` | 66 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `find` | 33 | 33 | 26 | 26 | 7 | 0 | 0 | 0 |
| `fix` | 33 | 33 | 23 | 23 | 10 | 0 | 0 | 0 |
| `flip` | 99 | 99 | 84 | 84 | 15 | 0 | 0 | 0 |
| `fliplr` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `flipud` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `floor` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `gamma` | 33 | 14 | 13 | 13 | 1 | 0 | 0 | 0 |
| `gammainc` | 66 | 28 | 26 | 26 | 2 | 0 | 0 | 0 |
| `gammaincinv` | 66 | 20 | 18 | 18 | 2 | 0 | 0 | 0 |
| `gammaln` | 33 | 14 | 13 | 13 | 1 | 0 | 0 | 0 |
| `ge` | 66 | 66 | 30 | 30 | 36 | 0 | 0 | 0 |
| `geomean` | 33 | 14 | 12 | 12 | 2 | 0 | 0 | 0 |
| `gt` | 66 | 66 | 30 | 30 | 36 | 0 | 0 | 0 |
| `hankel` | 33 | 33 | 0 | 28 | 5 | 0 | 0 | 0 |
| `harmmean` | 33 | 33 | 12 | 12 | 21 | 0 | 0 | 0 |
| `hilbert` | 33 | 33 | 13 | 13 | 18 | 0 | 2 | 0 |
| `hypot` | 66 | 52 | 22 | 44 | 8 | 0 | 0 | 0 |
| `idct` | 99 | 78 | 64 | 64 | 12 | 2 | 0 | 15 |
| `ifft` | 99 | 99 | 76 | 81 | 18 | 0 | 0 | 0 |
| `ifft2` | 33 | 33 | 27 | 27 | 6 | 0 | 0 | 0 |
| `ifftshift` | 99 | 99 | 81 | 81 | 18 | 0 | 0 | 0 |
| `imag` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `int16` | 33 | 33 | 0 | 0 | 33 | 0 | 0 | 0 |
| `int32` | 33 | 33 | 0 | 0 | 33 | 0 | 0 | 0 |
| `int8` | 33 | 33 | 0 | 0 | 33 | 0 | 0 | 0 |
| `intersect` | 66 | 66 | 0 | 37 | 10 | 15 | 4 | 0 |
| `inv` | 33 | 10 | 8 | 8 | 2 | 0 | 0 | 1 |
| `iqr` | 33 | 21 | 12 | 12 | 9 | 0 | 0 | 0 |
| `iscolumn` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `isdiag` | 33 | 33 | 0 | 28 | 5 | 0 | 0 | 0 |
| `isempty` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `isequal` | 66 | 66 | 56 | 56 | 10 | 0 | 0 | 0 |
| `isequaln` | 66 | 66 | 0 | 56 | 10 | 0 | 0 | 0 |
| `isfinite` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `isfloat` | 33 | 33 | 0 | 0 | 33 | 0 | 0 | 0 |
| `ishermitian` | 33 | 33 | 0 | 28 | 5 | 0 | 0 | 0 |
| `isinf` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `isinteger` | 33 | 33 | 0 | 0 | 33 | 0 | 0 | 0 |
| `islogical` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `ismatrix` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `ismember` | 66 | 66 | 0 | 54 | 10 | 0 | 2 | 0 |
| `ismissing` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `isnan` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `isnumeric` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `isreal` | 33 | 33 | 26 | 26 | 7 | 0 | 0 | 0 |
| `isrow` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `isscalar` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `issparse` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `issymmetric` | 33 | 33 | 0 | 28 | 5 | 0 | 0 | 0 |
| `isvector` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `kron` | 66 | 56 | 0 | 50 | 6 | 0 | 0 | 0 |
| `kurtosis` | 33 | 32 | 12 | 12 | 20 | 0 | 0 | 0 |
| `ldivide` | 66 | 66 | 50 | 50 | 16 | 0 | 0 | 0 |
| `le` | 66 | 66 | 30 | 30 | 36 | 0 | 0 | 0 |
| `length` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `log` | 33 | 26 | 20 | 20 | 6 | 0 | 0 | 5 |
| `log10` | 33 | 26 | 20 | 20 | 6 | 0 | 0 | 5 |
| `log1p` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `log2` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `logical` | 33 | 21 | 15 | 15 | 6 | 0 | 0 | 10 |
| `logm` | 33 | 10 | 0 | 0 | 10 | 0 | 0 | 0 |
| `lt` | 66 | 66 | 30 | 30 | 36 | 0 | 0 | 0 |
| `max` | 99 | 99 | 35 | 55 | 44 | 0 | 0 | 0 |
| `mean` | 99 | 99 | 82 | 82 | 15 | 2 | 0 | 0 |
| `median` | 99 | 99 | 10 | 82 | 17 | 0 | 0 | 0 |
| `min` | 99 | 99 | 35 | 55 | 44 | 0 | 0 | 0 |
| `minus` | 66 | 66 | 50 | 50 | 16 | 0 | 0 | 0 |
| `mldivide` | 66 | 43 | 13 | 13 | 29 | 0 | 1 | 0 |
| `mod` | 66 | 42 | 26 | 26 | 16 | 0 | 0 | 0 |
| `movmax` | 66 | 66 | 20 | 30 | 36 | 0 | 0 | 0 |
| `movmean` | 66 | 66 | 50 | 50 | 16 | 0 | 0 | 0 |
| `movmedian` | 66 | 66 | 0 | 56 | 10 | 0 | 0 | 0 |
| `movmin` | 66 | 66 | 20 | 30 | 36 | 0 | 0 | 0 |
| `movprod` | 66 | 66 | 0 | 56 | 10 | 0 | 0 | 0 |
| `movstd` | 66 | 66 | 0 | 56 | 10 | 0 | 0 | 0 |
| `movsum` | 66 | 66 | 50 | 50 | 16 | 0 | 0 | 0 |
| `movvar` | 66 | 66 | 0 | 56 | 10 | 0 | 0 | 0 |
| `mpower` | 66 | 18 | 15 | 15 | 3 | 0 | 0 | 0 |
| `mrdivide` | 66 | 61 | 34 | 34 | 27 | 0 | 0 | 0 |
| `mtimes` | 66 | 46 | 35 | 35 | 11 | 0 | 0 | 0 |
| `nchoosek` | 66 | 16 | 0 | 0 | 16 | 0 | 0 | 0 |
| `ndims` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `ne` | 66 | 66 | 50 | 50 | 16 | 0 | 0 | 0 |
| `nextpow2` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `nnz` | 33 | 33 | 26 | 26 | 7 | 0 | 0 | 0 |
| `nonzeros` | 33 | 33 | 0 | 0 | 33 | 0 | 0 | 0 |
| `norm` | 33 | 22 | 10 | 20 | 2 | 0 | 0 | 5 |
| `normcdf` | 99 | 75 | 39 | 39 | 36 | 0 | 0 | 0 |
| `norminv` | 99 | 42 | 39 | 39 | 3 | 0 | 0 | 0 |
| `normpdf` | 99 | 99 | 39 | 39 | 60 | 0 | 0 | 0 |
| `not` | 33 | 21 | 15 | 15 | 6 | 0 | 0 | 10 |
| `numel` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `or` | 66 | 42 | 30 | 30 | 12 | 0 | 0 | 20 |
| `pdist2` | 66 | 24 | 0 | 21 | 3 | 0 | 0 | 0 |
| `peak2peak` | 33 | 33 | 12 | 12 | 21 | 0 | 0 | 0 |
| `pinv` | 33 | 22 | 10 | 20 | 2 | 0 | 0 | 5 |
| `plus` | 66 | 66 | 50 | 50 | 16 | 0 | 0 | 0 |
| `poisscdf` | 66 | 47 | 26 | 26 | 21 | 0 | 0 | 0 |
| `poisspdf` | 66 | 60 | 26 | 26 | 34 | 0 | 0 | 0 |
| `pol2cart` | 66 | 52 | 12 | 24 | 28 | 0 | 0 | 0 |
| `poly` | 33 | 20 | 0 | 18 | 2 | 0 | 0 | 0 |
| `polyarea` | 66 | 38 | 0 | 18 | 20 | 0 | 0 | 0 |
| `power` | 66 | 66 | 50 | 50 | 16 | 0 | 0 | 0 |
| `prctile` | 66 | 42 | 0 | 36 | 6 | 0 | 0 | 0 |
| `prod` | 99 | 99 | 82 | 82 | 15 | 2 | 0 | 0 |
| `psi` | 33 | 14 | 13 | 13 | 1 | 0 | 0 | 0 |
| `quantile` | 66 | 42 | 0 | 36 | 6 | 0 | 0 | 0 |
| `rad2deg` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `range` | 33 | 33 | 12 | 12 | 21 | 0 | 0 | 0 |
| `rank` | 33 | 22 | 20 | 20 | 2 | 0 | 0 | 5 |
| `raylcdf` | 66 | 66 | 26 | 26 | 40 | 0 | 0 | 0 |
| `raylpdf` | 66 | 66 | 26 | 26 | 40 | 0 | 0 | 0 |
| `rcond` | 33 | 10 | 0 | 0 | 10 | 0 | 0 | 0 |
| `rdivide` | 66 | 66 | 50 | 50 | 16 | 0 | 0 | 0 |
| `real` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `realmax` | 33 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `realmin` | 33 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `rem` | 66 | 42 | 26 | 26 | 16 | 0 | 0 | 0 |
| `rms` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `roots` | 33 | 16 | 0 | 4 | 7 | 5 | 0 | 0 |
| `rot90` | 99 | 99 | 62 | 84 | 15 | 0 | 0 | 0 |
| `round` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `rssq` | 33 | 26 | 22 | 22 | 4 | 0 | 0 | 0 |
| `sec` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `secd` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `sech` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `setdiff` | 66 | 66 | 0 | 31 | 10 | 19 | 6 | 0 |
| `setxor` | 66 | 66 | 0 | 32 | 10 | 18 | 6 | 0 |
| `sign` | 33 | 33 | 23 | 23 | 10 | 0 | 0 | 0 |
| `sin` | 33 | 26 | 20 | 20 | 6 | 0 | 0 | 5 |
| `sinc` | 33 | 33 | 25 | 25 | 8 | 0 | 0 | 0 |
| `sind` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `single` | 33 | 33 | 27 | 27 | 6 | 0 | 0 | 0 |
| `sinh` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `size` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `skewness` | 33 | 32 | 12 | 12 | 20 | 0 | 0 | 0 |
| `sort` | 99 | 99 | 54 | 54 | 45 | 0 | 0 | 0 |
| `sqrt` | 33 | 26 | 20 | 20 | 6 | 0 | 0 | 5 |
| `sqrtm` | 33 | 10 | 0 | 0 | 10 | 0 | 0 | 0 |
| `squeeze` | 33 | 33 | 28 | 28 | 5 | 0 | 0 | 0 |
| `std` | 99 | 69 | 25 | 25 | 44 | 0 | 0 | 0 |
| `sum` | 99 | 99 | 82 | 82 | 15 | 2 | 0 | 0 |
| `svd` | 33 | 22 | 10 | 20 | 2 | 0 | 0 | 5 |
| `tan` | 33 | 26 | 20 | 20 | 6 | 0 | 0 | 5 |
| `tand` | 33 | 26 | 23 | 23 | 3 | 0 | 0 | 0 |
| `tanh` | 33 | 26 | 13 | 13 | 13 | 0 | 0 | 0 |
| `tcdf` | 66 | 42 | 26 | 26 | 16 | 0 | 0 | 0 |
| `tiedrank` | 33 | 33 | 0 | 28 | 5 | 0 | 0 | 0 |
| `times` | 66 | 66 | 50 | 50 | 16 | 0 | 0 | 0 |
| `tinv` | 66 | 50 | 26 | 26 | 24 | 0 | 0 | 0 |
| `toeplitz` | 33 | 24 | 0 | 22 | 2 | 0 | 0 | 0 |
| `tpdf` | 66 | 54 | 26 | 26 | 28 | 0 | 0 | 0 |
| `trace` | 33 | 13 | 0 | 11 | 2 | 0 | 0 | 0 |
| `transpose` | 33 | 28 | 25 | 25 | 3 | 0 | 0 | 0 |
| `trapz` | 99 | 99 | 31 | 31 | 68 | 0 | 0 | 0 |
| `tril` | 99 | 84 | 75 | 75 | 9 | 0 | 0 | 0 |
| `triu` | 99 | 84 | 75 | 75 | 9 | 0 | 0 | 0 |
| `uint16` | 33 | 33 | 0 | 0 | 33 | 0 | 0 | 0 |
| `uint32` | 33 | 33 | 0 | 0 | 33 | 0 | 0 | 0 |
| `uint8` | 33 | 33 | 0 | 0 | 33 | 0 | 0 | 0 |
| `uminus` | 33 | 33 | 23 | 23 | 10 | 0 | 0 | 0 |
| `unifcdf` | 66 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `unifpdf` | 66 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `union` | 66 | 66 | 0 | 55 | 10 | 1 | 0 | 0 |
| `unique` | 33 | 33 | 0 | 0 | 33 | 0 | 0 | 0 |
| `unwrap` | 33 | 33 | 0 | 18 | 15 | 0 | 0 | 0 |
| `uplus` | 33 | 33 | 23 | 23 | 10 | 0 | 0 | 0 |
| `vander` | 33 | 33 | 0 | 28 | 5 | 0 | 0 | 0 |
| `var` | 99 | 69 | 25 | 25 | 44 | 0 | 0 | 0 |
| `vecnorm` | 99 | 78 | 33 | 66 | 12 | 0 | 0 | 0 |
| `wblcdf` | 66 | 59 | 0 | 0 | 59 | 0 | 0 | 0 |
| `wblpdf` | 66 | 59 | 0 | 0 | 59 | 0 | 0 | 0 |
| `xcorr` | 66 | 43 | 10 | 35 | 8 | 0 | 0 | 0 |
| `xor` | 66 | 42 | 30 | 30 | 12 | 0 | 0 | 20 |
| `zscore` | 33 | 33 | 12 | 12 | 21 | 0 | 0 | 0 |
