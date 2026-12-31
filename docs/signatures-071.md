# Signatures et qualification · 0.71.0

[Données compressées](benchmark-signatures-071.json.gz) · [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387729) · [VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387695) · [Couverture](couverture-071.md)

Les signatures décrivent ici les appels numériques à une seule sortie. La clé associe le nom à la suite ordonnée des types d’entrée de la grille, en conservant la distinction entre réel et complexe. Les arguments d’option numériques comptent comme double. Une variante ajoute les formes, les échantillons de limites et les valeurs d’options décrites par le générateur. Plusieurs expressions peuvent donc valider la même signature. Ni les surcharges générales, ni les autres nombres de sorties ne sont certifiés.

| Appels distincts sur les deux grilles | Noms | Signatures typées | Variantes | Expressions |
|---|---:|---:|---:|---:|
| Sondés | 274 | 3 940 | 34 745 | 34 823 |
| Retenus par MATLAB | 268 | 2 752 | 22 416 | 22 489 |
| Exécutés en portable 0.71 | 268 | 2 590 | 21 686 | 21 759 |
| Avec accord sur au moins une entrée | 268 | 2 590 | 21 604 | 21 677 |

## Preuves par nom documentaire

Le [relevé du 23 décembre 2026](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/produits-062.md) comprend 32 262 entrées de fonction et 4 952 entrées de bloc réparties sur 142 rubriques. Les 18 427 noms simples distincts sont sondés dans WebAssembly sans import. Un même nom peut désigner des produits, méthodes ou classes différents. Les chiffres ci-dessous sont des bornes d’observation. Les lignes se recoupent et ne doivent pas être additionnées.

| Niveau | Noms documentaires | Preuve retenue |
|---|---:|---:|
| C0 | 18 427 | Inventaire de noms simples |
| C1 | 512 | Au moins une affectation ou un diagnostic spécifique, reconnaissance indicative |
| C2 | 420 | Au moins une affectation réussie, implémentation partielle observable |
| C3 | 235 | Noms couverts par les 6 441 contrats Rust historiques et les 16 cas individuels de la 0.71 |
| C4 | 268 | Au moins une signature ayant un accord MATLAB sur une entrée |
| C5 | 0 | Aucune qualification conjointe des limites, erreurs et projets dans cette grille |

Les [sondes simples](../test/parity/probe062.cjs) obtiennent 420 réponses positives en 0.71, contre 413 en 0.70. Les sondes essaient successivement un scalaire, une ligne, deux scalaires puis aucun argument. 18 007 noms restent sans exécution dans ces sondes et nos deux grilles. Un échec ne démontre pas l’absence de la fonction. Il peut aussi manquer une entrée valide ou un type d’objet. Le catalogue hors ligne fournit la liste filtrable et l’export CSV.

### Recensement des preuves internes

Le premier recensement de la 0.71 se limitait aux quatre noms des 16 cas individuels. Le recensement final rapproche chaque expression des [contrats historiques](../test/parity/contracts066.json.gz) et des [16 cas complémentaires](../test/parity/contracts071.json) de sa ligne exacte dans la grille historique. Les 6 441 premières expressions couvrent 234 noms. Les 16 suivantes en ajoutent un, `detrend`. Le total atteint 6 457 expressions distinctes et 235 noms. Les [tests Rust](../core/src/contracts066.rs) emploient ces expressions et leurs sorties MATLAB archivées. Les autres suites internes ne sont pas indexées ici.

Dans les données, `summary.rustRows` contient les numéros des expressions historiques à partir de 1. Les filtres C3 et C4 sont indépendants. Les noms ayant les deux preuves restent affichés au niveau C4 avec leur nombre de contrats Rust. Ce recensement ne crée aucun accord MATLAB supplémentaire.

## Inventaire des signatures vérifiées par fonction

Les grilles sont générées par [sweep066](../test/parity/sweep066.py) et [sweep071](../test/parity/sweep071.py). Les expressions identiques sont exclues de la seconde. Le relevé par nom dédoublonne à nouveau les signatures sur les deux séries. L’égalité d’une seule entrée ne suffit pas à qualifier les autres variantes.

| Nom | Essais | Contrats Rust | MATLAB | Portable | Accords | Variantes conformes | Signatures conformes |
|---|---:|---:|---:|---:|---:|---:|---:|
| abs | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| acos | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| acosd | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| acosh | 93 | 5 | 32 | 31 | 31 | 31 | 4 |
| acot | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| acotd | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| acoth | 93 | 5 | 32 | 31 | 31 | 31 | 4 |
| acsc | 93 | 5 | 32 | 31 | 31 | 31 | 4 |
| acscd | 93 | 5 | 32 | 31 | 31 | 31 | 4 |
| acsch | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| all | 159 | 82 | 159 | 158 | 158 | 158 | 16 |
| and | 174 | 30 | 150 | 150 | 150 | 149 | 17 |
| angle | 93 | 25 | 39 | 38 | 38 | 38 | 5 |
| any | 159 | 82 | 159 | 158 | 158 | 158 | 16 |
| asec | 93 | 5 | 32 | 31 | 31 | 31 | 4 |
| asecd | 93 | 5 | 32 | 31 | 31 | 31 | 4 |
| asech | 93 | 9 | 32 | 31 | 31 | 31 | 4 |
| asin | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| asind | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| asinh | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| atan | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| atan2 | 174 | 12 | 28 | 28 | 28 | 27 | 3 |
| atan2d | 174 | 12 | 28 | 28 | 28 | 27 | 3 |
| atand | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| atanh | 93 | 9 | 32 | 31 | 31 | 31 | 4 |
| besseli | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| besselj | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| besselk | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| bessely | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| beta | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| betaln | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| bitand | 108 | 0 | 108 | 108 | 108 | 108 | 12 |
| bitcmp | 54 | 0 | 54 | 54 | 54 | 54 | 6 |
| bitget | 216 | 0 | 108 | 108 | 108 | 108 | 6 |
| bitor | 108 | 0 | 108 | 108 | 108 | 108 | 12 |
| bitset | 324 | 0 | 216 | 216 | 216 | 216 | 12 |
| bitshift | 486 | 0 | 486 | 486 | 486 | 486 | 6 |
| bitxor | 108 | 0 | 108 | 108 | 108 | 108 | 12 |
| blkdiag | 174 | 45 | 152 | 152 | 152 | 151 | 21 |
| cart2pol | 174 | 12 | 28 | 28 | 28 | 27 | 3 |
| ceil | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| chi2cdf | 174 | 26 | 150 | 150 | 150 | 149 | 17 |
| chi2inv | 174 | 26 | 158 | 158 | 158 | 157 | 21 |
| chi2pdf | 174 | 26 | 162 | 162 | 162 | 161 | 19 |
| chol | 93 | 0 | 6 | 6 | 6 | 6 | 2 |
| circshift | 66 | 56 | 66 | 66 | 66 | 66 | 5 |
| classUnderlying | 54 | 0 | 0 | 0 | 0 | 0 | 0 |
| compan | 92 | 8 | 48 | 18 | 17 | 17 | 5 |
| complex | 174 | 30 | 150 | 150 | 150 | 149 | 17 |
| cond | 93 | 10 | 27 | 26 | 26 | 26 | 4 |
| conj | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| conv | 174 | 30 | 90 | 90 | 90 | 89 | 21 |
| conv2 | 174 | 50 | 152 | 152 | 152 | 151 | 21 |
| corr | 267 | 24 | 65 | 65 | 64 | 63 | 14 |
| corrcoef | 267 | 18 | 63 | 63 | 62 | 61 | 13 |
| cos | 93 | 20 | 32 | 31 | 30 | 30 | 4 |
| cosd | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| cosh | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| cot | 93 | 13 | 32 | 31 | 30 | 30 | 4 |
| cotd | 93 | 13 | 32 | 31 | 30 | 30 | 4 |
| coth | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| cov | 267 | 18 | 70 | 64 | 63 | 62 | 14 |
| csc | 93 | 13 | 32 | 31 | 30 | 30 | 4 |
| cscd | 93 | 13 | 32 | 31 | 30 | 30 | 4 |
| csch | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| ctranspose | 93 | 25 | 81 | 81 | 81 | 81 | 11 |
| cummax | 159 | 84 | 159 | 158 | 158 | 158 | 16 |
| cummin | 159 | 84 | 159 | 158 | 158 | 158 | 16 |
| cumprod | 159 | 84 | 159 | 158 | 158 | 158 | 16 |
| cumsum | 159 | 84 | 159 | 158 | 158 | 158 | 16 |
| cumtrapz | 159 | 31 | 159 | 104 | 104 | 104 | 10 |
| dct | 159 | 64 | 84 | 83 | 83 | 83 | 8 |
| deconv | 174 | 30 | 93 | 93 | 93 | 92 | 21 |
| deg2rad | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| det | 93 | 4 | 10 | 10 | 10 | 10 | 4 |
| detrend | 93 | 9 | 32 | 31 | 31 | 31 | 4 |
| diag | 158 | 20 | 136 | 136 | 136 | 136 | 16 |
| diff | 159 | 59 | 159 | 158 | 158 | 158 | 16 |
| dot | 174 | 0 | 38 | 38 | 38 | 37 | 9 |
| double | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| eig | 93 | 3 | 10 | 10 | 10 | 10 | 4 |
| eps | 93 | 0 | 32 | 31 | 31 | 31 | 4 |
| eq | 174 | 50 | 174 | 174 | 174 | 173 | 21 |
| erf | 93 | 13 | 20 | 19 | 19 | 19 | 2 |
| erfc | 93 | 13 | 20 | 19 | 19 | 19 | 2 |
| erfcinv | 93 | 13 | 20 | 19 | 19 | 19 | 2 |
| erfcx | 93 | 13 | 20 | 19 | 19 | 19 | 2 |
| erfinv | 93 | 13 | 20 | 19 | 19 | 19 | 2 |
| exp | 93 | 20 | 32 | 31 | 30 | 30 | 4 |
| expcdf | 174 | 26 | 59 | 59 | 59 | 58 | 8 |
| expinv | 174 | 26 | 59 | 59 | 59 | 58 | 8 |
| expm | 93 | 0 | 10 | 10 | 10 | 10 | 4 |
| expm1 | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| exppdf | 174 | 26 | 59 | 59 | 59 | 58 | 8 |
| factorial | 92 | 5 | 59 | 58 | 58 | 58 | 8 |
| fft | 159 | 76 | 159 | 158 | 158 | 158 | 16 |
| fft2 | 93 | 27 | 93 | 92 | 92 | 92 | 11 |
| fftshift | 159 | 81 | 159 | 158 | 158 | 158 | 16 |
| filter | 174 | 0 | 0 | 0 | 0 | 0 | 0 |
| find | 93 | 26 | 93 | 92 | 92 | 92 | 11 |
| fix | 93 | 23 | 93 | 92 | 92 | 92 | 11 |
| flip | 159 | 84 | 159 | 158 | 158 | 158 | 16 |
| fliplr | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| flipud | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| floor | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| gamma | 93 | 13 | 20 | 18 | 17 | 17 | 2 |
| gammainc | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| gammaincinv | 174 | 18 | 20 | 20 | 20 | 19 | 3 |
| gammaln | 93 | 13 | 18 | 18 | 17 | 17 | 2 |
| ge | 174 | 30 | 174 | 174 | 174 | 173 | 21 |
| geomean | 93 | 12 | 18 | 18 | 17 | 17 | 2 |
| gt | 174 | 30 | 174 | 174 | 174 | 173 | 21 |
| hankel | 92 | 12 | 92 | 91 | 91 | 91 | 11 |
| harmmean | 93 | 12 | 93 | 37 | 37 | 37 | 5 |
| hilbert | 93 | 13 | 93 | 92 | 87 | 87 | 11 |
| hypot | 174 | 22 | 52 | 52 | 52 | 51 | 7 |
| idct | 159 | 64 | 84 | 83 | 83 | 83 | 8 |
| ifft | 159 | 76 | 159 | 158 | 158 | 158 | 16 |
| ifft2 | 93 | 27 | 93 | 92 | 92 | 92 | 11 |
| ifftshift | 159 | 81 | 159 | 158 | 158 | 158 | 16 |
| imag | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| int16 | 93 | 0 | 93 | 92 | 92 | 92 | 11 |
| int32 | 93 | 0 | 93 | 92 | 92 | 92 | 11 |
| int8 | 93 | 0 | 93 | 92 | 92 | 92 | 11 |
| intersect | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| inv | 93 | 8 | 10 | 10 | 10 | 10 | 4 |
| iqr | 93 | 12 | 81 | 26 | 26 | 26 | 3 |
| iscolumn | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| isdiag | 93 | 25 | 39 | 38 | 38 | 38 | 5 |
| isempty | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| isequal | 174 | 56 | 174 | 174 | 174 | 173 | 21 |
| isequaln | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| isfinite | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| isfloat | 93 | 0 | 93 | 92 | 92 | 92 | 11 |
| ishermitian | 93 | 25 | 39 | 38 | 38 | 38 | 5 |
| isinf | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| isinteger | 93 | 0 | 93 | 92 | 92 | 92 | 11 |
| islogical | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| ismatrix | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| ismember | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| ismissing | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| isnan | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| isnumeric | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| isreal | 93 | 26 | 93 | 92 | 92 | 92 | 11 |
| isrow | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| isscalar | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| issparse | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| issymmetric | 93 | 25 | 39 | 38 | 38 | 38 | 5 |
| isvector | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| kron | 174 | 50 | 152 | 152 | 152 | 151 | 21 |
| kurtosis | 93 | 12 | 38 | 37 | 37 | 37 | 5 |
| ldivide | 174 | 50 | 174 | 174 | 174 | 173 | 21 |
| le | 174 | 30 | 174 | 174 | 174 | 173 | 21 |
| length | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| log | 93 | 20 | 32 | 31 | 30 | 30 | 4 |
| log10 | 93 | 20 | 32 | 31 | 30 | 30 | 4 |
| log1p | 93 | 23 | 32 | 31 | 29 | 29 | 4 |
| log2 | 93 | 23 | 32 | 31 | 29 | 29 | 4 |
| logical | 93 | 15 | 80 | 79 | 79 | 79 | 9 |
| logm | 93 | 0 | 10 | 10 | 10 | 10 | 4 |
| lt | 174 | 30 | 174 | 174 | 174 | 173 | 21 |
| max | 267 | 35 | 267 | 266 | 266 | 265 | 32 |
| mean | 159 | 82 | 159 | 158 | 158 | 158 | 16 |
| median | 159 | 10 | 159 | 158 | 158 | 158 | 16 |
| min | 267 | 35 | 267 | 266 | 266 | 265 | 32 |
| minus | 174 | 50 | 174 | 174 | 174 | 173 | 21 |
| mldivide | 184 | 17 | 77 | 65 | 65 | 64 | 21 |
| mod | 174 | 26 | 150 | 150 | 150 | 149 | 17 |
| movmax | 66 | 20 | 66 | 66 | 66 | 66 | 5 |
| movmean | 66 | 50 | 66 | 66 | 66 | 66 | 5 |
| movmedian | 66 | 24 | 66 | 66 | 66 | 66 | 5 |
| movmin | 66 | 20 | 66 | 66 | 66 | 66 | 5 |
| movprod | 66 | 24 | 66 | 66 | 66 | 66 | 5 |
| movstd | 66 | 24 | 66 | 66 | 66 | 66 | 5 |
| movsum | 66 | 50 | 66 | 66 | 66 | 66 | 5 |
| movvar | 66 | 24 | 66 | 66 | 66 | 66 | 5 |
| mpower | 174 | 15 | 30 | 18 | 18 | 17 | 9 |
| mrdivide | 184 | 35 | 179 | 179 | 179 | 178 | 21 |
| mtimes | 174 | 35 | 154 | 154 | 154 | 153 | 21 |
| nchoosek | 174 | 0 | 64 | 16 | 16 | 16 | 6 |
| ndims | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| ne | 174 | 50 | 174 | 174 | 174 | 173 | 21 |
| nextpow2 | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| nnz | 93 | 26 | 93 | 92 | 92 | 92 | 11 |
| nonzeros | 93 | 0 | 93 | 92 | 92 | 92 | 11 |
| norm | 93 | 10 | 27 | 27 | 26 | 26 | 4 |
| normcdf | 267 | 39 | 81 | 80 | 80 | 79 | 10 |
| norminv | 267 | 39 | 48 | 47 | 47 | 46 | 5 |
| normpdf | 267 | 39 | 105 | 104 | 104 | 103 | 14 |
| not | 93 | 15 | 80 | 80 | 79 | 79 | 9 |
| numel | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| or | 174 | 30 | 150 | 150 | 150 | 149 | 17 |
| pdist2 | 174 | 14 | 48 | 24 | 24 | 23 | 5 |
| peak2peak | 93 | 12 | 93 | 92 | 91 | 91 | 11 |
| pinv | 93 | 10 | 27 | 26 | 25 | 25 | 4 |
| plus | 174 | 50 | 174 | 174 | 174 | 173 | 21 |
| poisscdf | 174 | 26 | 101 | 47 | 47 | 46 | 6 |
| poisspdf | 174 | 26 | 120 | 60 | 60 | 59 | 9 |
| pol2cart | 174 | 12 | 52 | 52 | 52 | 51 | 7 |
| poly | 93 | 18 | 48 | 24 | 23 | 23 | 5 |
| polyarea | 174 | 18 | 50 | 38 | 38 | 37 | 9 |
| power | 174 | 50 | 174 | 174 | 174 | 173 | 21 |
| prctile | 66 | 20 | 42 | 42 | 42 | 42 | 3 |
| prod | 159 | 82 | 159 | 158 | 157 | 157 | 16 |
| psi | 93 | 13 | 18 | 17 | 17 | 17 | 2 |
| quantile | 66 | 10 | 42 | 42 | 42 | 42 | 3 |
| rad2deg | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| range | 93 | 12 | 93 | 92 | 92 | 92 | 11 |
| rank | 93 | 20 | 26 | 26 | 26 | 26 | 4 |
| raylcdf | 174 | 28 | 78 | 66 | 66 | 65 | 9 |
| raylpdf | 174 | 26 | 78 | 66 | 66 | 65 | 9 |
| rcond | 93 | 0 | 10 | 10 | 10 | 10 | 4 |
| rdivide | 174 | 50 | 174 | 174 | 174 | 173 | 21 |
| real | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| realmax | 93 | 0 | 0 | 0 | 0 | 0 | 0 |
| realmin | 93 | 0 | 0 | 0 | 0 | 0 | 0 |
| rem | 174 | 26 | 150 | 150 | 150 | 149 | 17 |
| rms | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| roots | 93 | 4 | 32 | 19 | 18 | 18 | 5 |
| rot90 | 159 | 62 | 159 | 158 | 158 | 158 | 16 |
| round | 93 | 25 | 93 | 92 | 92 | 92 | 11 |
| rssq | 93 | 22 | 32 | 31 | 30 | 30 | 4 |
| sec | 93 | 13 | 32 | 31 | 30 | 30 | 4 |
| secd | 93 | 13 | 32 | 31 | 30 | 30 | 4 |
| sech | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| setdiff | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| setxor | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| sign | 93 | 23 | 93 | 92 | 92 | 92 | 11 |
| sin | 93 | 20 | 32 | 31 | 30 | 30 | 4 |
| sinc | 93 | 25 | 39 | 38 | 37 | 37 | 5 |
| sind | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| single | 93 | 27 | 93 | 92 | 92 | 92 | 11 |
| sinh | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| size | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| skewness | 93 | 12 | 38 | 37 | 37 | 37 | 5 |
| sort | 159 | 54 | 159 | 158 | 158 | 158 | 16 |
| sqrt | 93 | 20 | 32 | 31 | 31 | 31 | 4 |
| sqrtm | 93 | 0 | 10 | 10 | 10 | 10 | 4 |
| squeeze | 93 | 28 | 93 | 92 | 92 | 92 | 11 |
| std | 159 | 25 | 75 | 74 | 74 | 74 | 10 |
| sum | 159 | 82 | 159 | 158 | 158 | 158 | 16 |
| svd | 93 | 10 | 27 | 26 | 26 | 26 | 4 |
| tan | 93 | 20 | 32 | 31 | 30 | 30 | 4 |
| tand | 93 | 23 | 32 | 31 | 31 | 31 | 4 |
| tanh | 93 | 13 | 32 | 31 | 31 | 31 | 4 |
| tcdf | 174 | 26 | 42 | 42 | 42 | 41 | 5 |
| tiedrank | 93 | 9 | 93 | 92 | 68 | 68 | 11 |
| times | 174 | 50 | 174 | 174 | 174 | 173 | 21 |
| tinv | 174 | 26 | 50 | 50 | 50 | 49 | 9 |
| toeplitz | 92 | 12 | 76 | 76 | 76 | 76 | 10 |
| tpdf | 174 | 26 | 66 | 54 | 54 | 53 | 7 |
| trace | 93 | 10 | 31 | 13 | 13 | 13 | 5 |
| transpose | 93 | 25 | 81 | 81 | 81 | 81 | 11 |
| trapz | 159 | 31 | 159 | 158 | 143 | 143 | 16 |
| tril | 159 | 75 | 137 | 137 | 137 | 137 | 16 |
| triu | 159 | 75 | 137 | 137 | 137 | 137 | 16 |
| uint16 | 93 | 0 | 93 | 92 | 92 | 92 | 11 |
| uint32 | 93 | 0 | 93 | 92 | 92 | 92 | 11 |
| uint8 | 93 | 0 | 93 | 92 | 92 | 92 | 11 |
| uminus | 93 | 23 | 93 | 92 | 92 | 92 | 11 |
| unifcdf | 174 | 0 | 0 | 0 | 0 | 0 | 0 |
| unifpdf | 174 | 0 | 0 | 0 | 0 | 0 | 0 |
| union | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| unique | 93 | 0 | 93 | 92 | 92 | 92 | 11 |
| unwrap | 93 | 12 | 93 | 38 | 38 | 38 | 5 |
| uplus | 93 | 23 | 93 | 92 | 92 | 92 | 11 |
| vander | 92 | 15 | 92 | 91 | 90 | 90 | 11 |
| var | 159 | 25 | 75 | 74 | 74 | 74 | 10 |
| vecnorm | 159 | 33 | 84 | 83 | 83 | 83 | 8 |
| wblcdf | 174 | 0 | 59 | 59 | 59 | 58 | 8 |
| wblpdf | 174 | 0 | 59 | 59 | 59 | 58 | 8 |
| xcorr | 174 | 30 | 151 | 151 | 147 | 147 | 21 |
| xor | 174 | 30 | 150 | 150 | 150 | 149 | 17 |
| zscore | 93 | 12 | 45 | 38 | 37 | 37 | 5 |

## Reproduction

La livraison contient les décisions détaillées dans `signatures-071.json` et les sorties locales, scripts et résultats de sondes dans `sondes-071.zip`. Pour reproduire la collecte de référence, utiliser le [workflow numérique](https://github.com/MariusYvard/matlab-free-vscode/blob/405167443007f682e1f75a0e4e4009d585743a19/.github/workflows/numerical.yml) avec les produits requis. Le fichier compressé contient les deux grilles dans `cases` et `extended.cases`. Les tableaux `metadata`, `baselineMetadata` et `nativeMetadata` suivent le même ordre. Le maximum d’écart absolu en module est calculé uniquement sur les paires finies de forme et classe compatibles. Les décisions incluent aussi les valeurs non finies.

Pour contrôler hors ligne les six classements de la livraison, extraire `audit-catalog.py` depuis `sondes-071.zip` puis décompresser l’artefact de référence MATLAB associé au workflow indiqué en tête de page. Avec NumPy et SciPy disponibles, lancer la commande suivante. Elle relit les matrices des deux corpus sans exécuter le contenu de l’artefact.

```sh
python audit-catalog.py chemin/Verification chemin/reference
```
