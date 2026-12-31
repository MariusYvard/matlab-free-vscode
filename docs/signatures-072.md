# Signatures et qualification · 0.72.0

[Données compressées](benchmark-signatures-072.json.gz) · [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273028) · [VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273087) · [Couverture](couverture-072.md)

Les signatures décrivent ici les appels numériques à une seule sortie. La clé associe le nom à la suite ordonnée des types d’entrée de la grille, en conservant la distinction entre réel et complexe. Les arguments d’option numériques comptent comme double. Une variante ajoute les formes, les échantillons de limites et les valeurs d’options décrites par le générateur. Plusieurs expressions peuvent donc valider la même signature. Ni les surcharges générales, ni les autres nombres de sorties ne sont certifiés.

| Appels distincts sur les trois grilles | Noms | Signatures typées | Variantes | Expressions |
|---|---:|---:|---:|---:|
| Sondés | 274 | 3 941 | 46 951 | 47 145 |
| Retenus par MATLAB | 268 | 2 753 | 33 488 | 33 677 |
| Exécutés en portable 0.72 | 268 | 2 753 | 33 488 | 33 677 |
| Avec accord sur au moins une entrée | 268 | 2 753 | 33 473 | 33 662 |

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

Les [sondes simples](../test/parity/probe062.cjs) obtiennent 420 réponses positives en 0.72, contre 420 en 0.71. Les sondes essaient successivement un scalaire, une ligne, deux scalaires puis aucun argument. 18 007 noms restent sans exécution dans ces sondes et nos trois grilles. Un échec ne démontre pas l’absence de la fonction. Il peut aussi manquer une entrée valide ou un type d’objet. Le catalogue hors ligne fournit la liste filtrable et l’export CSV.

Dans le dossier de vérification, le fichier `noms-sans-execution-072.csv` rassemble séparément les noms de niveaux C0 et C1. Il conserve le diagnostic spécifique lorsqu’il existe.

### Recensement des preuves internes

Le premier recensement de la 0.71 se limitait aux quatre noms des 16 cas individuels. Le recensement final rapproche chaque expression des [contrats historiques](../test/parity/contracts066.json.gz) et des [16 cas complémentaires](../test/parity/contracts071.json) de sa ligne exacte dans la grille historique. Les 6 441 premières expressions couvrent 234 noms. Les 16 suivantes en ajoutent un, `detrend`. Le total atteint 6 457 expressions distinctes et 235 noms. Les [tests Rust](../core/src/contracts066.rs) emploient ces expressions et leurs sorties MATLAB archivées. Les autres suites internes ne sont pas indexées ici.

Dans les données, `summary.rustRows` contient les numéros des expressions historiques à partir de 1. Les filtres C3 et C4 sont indépendants. Les noms ayant les deux preuves restent affichés au niveau C4 avec leur nombre de contrats Rust. Ce recensement ne crée aucun accord MATLAB supplémentaire.

## Inventaire des signatures vérifiées par fonction

Les grilles sont générées par [sweep066](../test/parity/sweep066.py), [sweep071](../test/parity/sweep071.py) et [sweep072](../test/parity/sweep072.py). Les expressions identiques sont exclues des extensions. Le relevé par nom dédoublonne à nouveau les signatures sur les trois séries. L’égalité d’une seule entrée ne suffit pas à qualifier les autres variantes.

| Nom | Essais | Contrats Rust | MATLAB | Portable | Accords | Variantes conformes | Signatures conformes |
|---|---:|---:|---:|---:|---:|---:|---:|
| abs | 191 | 25 | 191 | 191 | 191 | 191 | 11 |
| acos | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| acosd | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| acosh | 111 | 5 | 50 | 50 | 50 | 50 | 4 |
| acot | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| acotd | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| acoth | 111 | 5 | 50 | 50 | 50 | 50 | 4 |
| acsc | 111 | 5 | 50 | 50 | 50 | 50 | 4 |
| acscd | 111 | 5 | 50 | 50 | 50 | 50 | 4 |
| acsch | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| all | 257 | 82 | 257 | 257 | 257 | 257 | 16 |
| and | 174 | 30 | 150 | 150 | 150 | 149 | 17 |
| angle | 111 | 25 | 57 | 57 | 57 | 57 | 5 |
| any | 257 | 82 | 257 | 257 | 257 | 257 | 16 |
| asec | 111 | 5 | 50 | 50 | 50 | 50 | 4 |
| asecd | 111 | 5 | 50 | 50 | 50 | 50 | 4 |
| asech | 111 | 9 | 50 | 50 | 50 | 50 | 4 |
| asin | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| asind | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| asinh | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| atan | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| atan2 | 174 | 12 | 28 | 28 | 28 | 27 | 3 |
| atan2d | 174 | 12 | 28 | 28 | 28 | 27 | 3 |
| atand | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| atanh | 111 | 9 | 50 | 50 | 50 | 50 | 4 |
| besseli | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| besselj | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| besselk | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| bessely | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| beta | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| betaln | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| bitand | 168 | 0 | 168 | 168 | 168 | 168 | 12 |
| bitcmp | 54 | 0 | 54 | 54 | 54 | 54 | 6 |
| bitget | 396 | 0 | 288 | 288 | 288 | 288 | 6 |
| bitor | 168 | 0 | 168 | 168 | 168 | 168 | 12 |
| bitset | 504 | 0 | 396 | 396 | 396 | 396 | 12 |
| bitshift | 666 | 0 | 666 | 666 | 666 | 666 | 6 |
| bitxor | 168 | 0 | 168 | 168 | 168 | 168 | 12 |
| blkdiag | 174 | 45 | 152 | 152 | 152 | 151 | 21 |
| cart2pol | 174 | 12 | 28 | 28 | 28 | 27 | 3 |
| ceil | 191 | 25 | 191 | 191 | 191 | 191 | 11 |
| chi2cdf | 174 | 26 | 150 | 150 | 150 | 149 | 17 |
| chi2inv | 174 | 26 | 158 | 158 | 158 | 157 | 21 |
| chi2pdf | 174 | 26 | 162 | 162 | 162 | 161 | 19 |
| chol | 111 | 0 | 6 | 6 | 6 | 6 | 2 |
| circshift | 66 | 56 | 66 | 66 | 66 | 66 | 5 |
| classUnderlying | 54 | 0 | 0 | 0 | 0 | 0 | 0 |
| compan | 134 | 8 | 78 | 78 | 78 | 78 | 11 |
| complex | 174 | 30 | 150 | 150 | 150 | 149 | 17 |
| cond | 119 | 10 | 43 | 43 | 42 | 41 | 4 |
| conj | 111 | 25 | 111 | 111 | 111 | 111 | 11 |
| conv | 174 | 30 | 90 | 90 | 90 | 89 | 21 |
| conv2 | 174 | 50 | 152 | 152 | 152 | 151 | 21 |
| corr | 285 | 24 | 73 | 73 | 73 | 72 | 14 |
| corrcoef | 285 | 18 | 71 | 71 | 71 | 70 | 13 |
| cos | 111 | 20 | 50 | 50 | 50 | 50 | 4 |
| cosd | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| cosh | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| cot | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| cotd | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| coth | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| cov | 365 | 18 | 92 | 92 | 92 | 91 | 20 |
| csc | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| cscd | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| csch | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| ctranspose | 191 | 25 | 145 | 145 | 145 | 145 | 11 |
| cummax | 257 | 84 | 257 | 257 | 257 | 257 | 16 |
| cummin | 257 | 84 | 257 | 257 | 257 | 257 | 16 |
| cumprod | 257 | 84 | 257 | 257 | 257 | 257 | 16 |
| cumsum | 257 | 84 | 257 | 257 | 257 | 257 | 16 |
| cumtrapz | 257 | 31 | 257 | 257 | 257 | 257 | 16 |
| dct | 177 | 64 | 102 | 102 | 102 | 102 | 8 |
| deconv | 174 | 30 | 93 | 93 | 93 | 92 | 21 |
| deg2rad | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| det | 111 | 4 | 12 | 12 | 12 | 12 | 4 |
| detrend | 119 | 9 | 58 | 58 | 58 | 57 | 4 |
| diag | 256 | 20 | 200 | 200 | 200 | 200 | 16 |
| diff | 257 | 59 | 257 | 257 | 257 | 257 | 16 |
| dot | 174 | 0 | 38 | 38 | 38 | 37 | 9 |
| double | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| eig | 111 | 3 | 10 | 10 | 10 | 10 | 4 |
| eps | 111 | 0 | 50 | 50 | 50 | 50 | 4 |
| eq | 334 | 50 | 334 | 334 | 334 | 323 | 21 |
| erf | 111 | 13 | 38 | 38 | 38 | 38 | 2 |
| erfc | 111 | 13 | 38 | 38 | 38 | 38 | 2 |
| erfcinv | 111 | 13 | 38 | 38 | 38 | 38 | 2 |
| erfcx | 111 | 13 | 38 | 38 | 38 | 38 | 2 |
| erfinv | 111 | 13 | 38 | 38 | 38 | 38 | 2 |
| exp | 111 | 20 | 50 | 50 | 50 | 50 | 4 |
| expcdf | 174 | 26 | 59 | 59 | 59 | 58 | 8 |
| expinv | 174 | 26 | 59 | 59 | 59 | 58 | 8 |
| expm | 111 | 0 | 10 | 10 | 10 | 10 | 4 |
| expm1 | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| exppdf | 174 | 26 | 59 | 59 | 59 | 58 | 8 |
| factorial | 110 | 5 | 69 | 69 | 69 | 69 | 8 |
| fft | 177 | 76 | 177 | 177 | 177 | 177 | 16 |
| fft2 | 111 | 27 | 111 | 111 | 111 | 111 | 11 |
| fftshift | 257 | 81 | 257 | 257 | 257 | 257 | 16 |
| filter | 174 | 0 | 0 | 0 | 0 | 0 | 0 |
| find | 191 | 26 | 191 | 191 | 191 | 191 | 11 |
| fix | 191 | 23 | 191 | 191 | 191 | 191 | 11 |
| flip | 257 | 84 | 257 | 257 | 257 | 257 | 16 |
| fliplr | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| flipud | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| floor | 191 | 25 | 191 | 191 | 191 | 191 | 11 |
| gamma | 111 | 13 | 38 | 38 | 38 | 38 | 2 |
| gammainc | 174 | 26 | 28 | 28 | 28 | 27 | 3 |
| gammaincinv | 174 | 18 | 20 | 20 | 20 | 19 | 3 |
| gammaln | 111 | 13 | 28 | 28 | 28 | 28 | 2 |
| ge | 174 | 30 | 174 | 174 | 174 | 173 | 21 |
| geomean | 191 | 12 | 42 | 42 | 42 | 42 | 2 |
| gt | 174 | 30 | 174 | 174 | 174 | 173 | 21 |
| hankel | 134 | 12 | 134 | 134 | 134 | 134 | 11 |
| harmmean | 191 | 12 | 191 | 191 | 191 | 191 | 11 |
| hilbert | 111 | 13 | 109 | 109 | 106 | 106 | 11 |
| hypot | 174 | 22 | 52 | 52 | 52 | 51 | 7 |
| idct | 177 | 64 | 102 | 102 | 102 | 102 | 8 |
| ifft | 177 | 76 | 177 | 177 | 177 | 177 | 16 |
| ifft2 | 111 | 27 | 111 | 111 | 111 | 111 | 11 |
| ifftshift | 257 | 81 | 257 | 257 | 257 | 257 | 16 |
| imag | 111 | 25 | 111 | 111 | 111 | 111 | 11 |
| int16 | 191 | 0 | 191 | 191 | 191 | 191 | 11 |
| int32 | 191 | 0 | 191 | 191 | 191 | 191 | 11 |
| int8 | 191 | 0 | 191 | 191 | 191 | 191 | 11 |
| intersect | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| inv | 111 | 8 | 10 | 10 | 10 | 10 | 4 |
| iqr | 191 | 12 | 179 | 179 | 179 | 179 | 9 |
| iscolumn | 111 | 28 | 111 | 111 | 111 | 111 | 11 |
| isdiag | 111 | 25 | 57 | 57 | 57 | 57 | 5 |
| isempty | 111 | 28 | 111 | 111 | 111 | 111 | 11 |
| isequal | 174 | 56 | 174 | 174 | 174 | 173 | 21 |
| isequaln | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| isfinite | 191 | 25 | 191 | 191 | 191 | 191 | 11 |
| isfloat | 111 | 0 | 111 | 111 | 111 | 111 | 11 |
| ishermitian | 111 | 25 | 57 | 57 | 57 | 57 | 5 |
| isinf | 191 | 25 | 191 | 191 | 191 | 191 | 11 |
| isinteger | 191 | 0 | 191 | 191 | 191 | 191 | 11 |
| islogical | 111 | 28 | 111 | 111 | 111 | 111 | 11 |
| ismatrix | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| ismember | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| ismissing | 111 | 25 | 111 | 111 | 111 | 111 | 11 |
| isnan | 191 | 25 | 191 | 191 | 191 | 191 | 11 |
| isnumeric | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| isreal | 191 | 26 | 191 | 191 | 191 | 191 | 11 |
| isrow | 111 | 28 | 111 | 111 | 111 | 111 | 11 |
| isscalar | 111 | 28 | 111 | 111 | 111 | 111 | 11 |
| issparse | 111 | 28 | 111 | 111 | 111 | 111 | 11 |
| issymmetric | 111 | 25 | 57 | 57 | 57 | 57 | 5 |
| isvector | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| kron | 174 | 50 | 152 | 152 | 152 | 151 | 21 |
| kurtosis | 111 | 12 | 56 | 56 | 56 | 56 | 5 |
| ldivide | 334 | 50 | 334 | 334 | 334 | 323 | 21 |
| le | 174 | 30 | 174 | 174 | 174 | 173 | 21 |
| length | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| log | 111 | 20 | 50 | 50 | 50 | 50 | 4 |
| log10 | 111 | 20 | 50 | 50 | 50 | 50 | 4 |
| log1p | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| log2 | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| logical | 191 | 15 | 174 | 174 | 174 | 174 | 9 |
| logm | 111 | 0 | 10 | 10 | 10 | 10 | 4 |
| lt | 334 | 30 | 334 | 334 | 334 | 323 | 21 |
| max | 525 | 35 | 525 | 525 | 525 | 514 | 32 |
| mean | 257 | 82 | 257 | 257 | 257 | 257 | 16 |
| median | 257 | 10 | 257 | 257 | 257 | 257 | 16 |
| min | 525 | 35 | 525 | 525 | 525 | 514 | 32 |
| minus | 334 | 50 | 334 | 334 | 334 | 323 | 21 |
| mldivide | 188 | 17 | 81 | 81 | 81 | 80 | 21 |
| mod | 334 | 26 | 310 | 310 | 310 | 299 | 17 |
| movmax | 66 | 20 | 66 | 66 | 66 | 66 | 5 |
| movmean | 66 | 50 | 66 | 66 | 66 | 66 | 5 |
| movmedian | 66 | 24 | 66 | 66 | 66 | 66 | 5 |
| movmin | 66 | 20 | 66 | 66 | 66 | 66 | 5 |
| movprod | 66 | 24 | 66 | 66 | 66 | 66 | 5 |
| movstd | 66 | 24 | 66 | 66 | 66 | 66 | 5 |
| movsum | 66 | 50 | 66 | 66 | 66 | 66 | 5 |
| movvar | 66 | 24 | 66 | 66 | 66 | 66 | 5 |
| mpower | 174 | 15 | 30 | 30 | 30 | 29 | 21 |
| mrdivide | 188 | 35 | 183 | 183 | 183 | 182 | 22 |
| mtimes | 174 | 35 | 154 | 154 | 154 | 153 | 21 |
| nchoosek | 246 | 0 | 136 | 136 | 136 | 136 | 18 |
| ndims | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| ne | 174 | 50 | 174 | 174 | 174 | 173 | 21 |
| nextpow2 | 111 | 25 | 111 | 111 | 111 | 111 | 11 |
| nnz | 191 | 26 | 191 | 191 | 191 | 191 | 11 |
| nonzeros | 191 | 0 | 191 | 191 | 191 | 191 | 11 |
| norm | 119 | 10 | 43 | 43 | 43 | 42 | 4 |
| normcdf | 285 | 39 | 99 | 99 | 99 | 98 | 10 |
| norminv | 285 | 39 | 66 | 66 | 66 | 65 | 5 |
| normpdf | 285 | 39 | 123 | 123 | 123 | 122 | 14 |
| not | 191 | 15 | 174 | 174 | 174 | 174 | 9 |
| numel | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| or | 174 | 30 | 150 | 150 | 150 | 149 | 17 |
| pdist2 | 254 | 14 | 56 | 56 | 56 | 55 | 17 |
| peak2peak | 191 | 12 | 191 | 191 | 191 | 191 | 11 |
| pinv | 119 | 10 | 43 | 43 | 43 | 42 | 4 |
| plus | 334 | 50 | 334 | 334 | 334 | 323 | 21 |
| poisscdf | 254 | 26 | 181 | 181 | 181 | 180 | 12 |
| poisspdf | 254 | 26 | 200 | 200 | 200 | 199 | 21 |
| pol2cart | 174 | 12 | 52 | 52 | 52 | 51 | 7 |
| poly | 135 | 18 | 80 | 80 | 80 | 80 | 11 |
| polyarea | 254 | 18 | 50 | 50 | 50 | 49 | 21 |
| power | 174 | 50 | 174 | 174 | 174 | 173 | 21 |
| prctile | 66 | 20 | 42 | 42 | 42 | 42 | 3 |
| prod | 257 | 82 | 257 | 257 | 257 | 257 | 16 |
| psi | 111 | 13 | 28 | 28 | 28 | 28 | 2 |
| quantile | 66 | 10 | 42 | 42 | 42 | 42 | 3 |
| rad2deg | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| range | 191 | 12 | 191 | 191 | 191 | 191 | 11 |
| rank | 119 | 20 | 38 | 38 | 38 | 37 | 4 |
| raylcdf | 174 | 28 | 78 | 78 | 78 | 77 | 21 |
| raylpdf | 174 | 26 | 78 | 78 | 78 | 77 | 21 |
| rcond | 111 | 0 | 10 | 10 | 10 | 10 | 4 |
| rdivide | 334 | 50 | 334 | 334 | 334 | 323 | 21 |
| real | 111 | 25 | 111 | 111 | 111 | 111 | 11 |
| realmax | 111 | 0 | 0 | 0 | 0 | 0 | 0 |
| realmin | 111 | 0 | 0 | 0 | 0 | 0 | 0 |
| rem | 334 | 26 | 310 | 310 | 310 | 299 | 17 |
| rms | 191 | 25 | 191 | 191 | 191 | 191 | 11 |
| roots | 135 | 4 | 52 | 52 | 45 | 45 | 11 |
| rot90 | 257 | 62 | 257 | 257 | 257 | 257 | 16 |
| round | 191 | 25 | 191 | 191 | 191 | 191 | 11 |
| rssq | 191 | 22 | 70 | 70 | 70 | 70 | 4 |
| sec | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| secd | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| sech | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| setdiff | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| setxor | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| sign | 191 | 23 | 191 | 191 | 191 | 191 | 11 |
| sin | 111 | 20 | 50 | 50 | 50 | 50 | 4 |
| sinc | 111 | 25 | 57 | 57 | 57 | 57 | 5 |
| sind | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| single | 191 | 27 | 191 | 191 | 191 | 191 | 11 |
| sinh | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| size | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| skewness | 111 | 12 | 56 | 56 | 56 | 56 | 5 |
| sort | 257 | 54 | 257 | 257 | 257 | 257 | 16 |
| sqrt | 111 | 20 | 50 | 50 | 50 | 50 | 4 |
| sqrtm | 111 | 0 | 10 | 10 | 10 | 10 | 4 |
| squeeze | 191 | 28 | 191 | 191 | 191 | 191 | 11 |
| std | 257 | 25 | 113 | 113 | 113 | 113 | 10 |
| sum | 257 | 82 | 257 | 257 | 257 | 257 | 16 |
| svd | 119 | 10 | 43 | 43 | 43 | 42 | 4 |
| tan | 111 | 20 | 50 | 50 | 50 | 50 | 4 |
| tand | 111 | 23 | 50 | 50 | 50 | 50 | 4 |
| tanh | 111 | 13 | 50 | 50 | 50 | 50 | 4 |
| tcdf | 174 | 26 | 42 | 42 | 42 | 41 | 5 |
| tiedrank | 191 | 9 | 191 | 191 | 191 | 191 | 11 |
| times | 334 | 50 | 334 | 334 | 334 | 323 | 21 |
| tinv | 174 | 26 | 50 | 50 | 50 | 49 | 9 |
| toeplitz | 134 | 12 | 108 | 108 | 108 | 108 | 10 |
| tpdf | 174 | 26 | 66 | 66 | 66 | 65 | 19 |
| trace | 191 | 10 | 47 | 47 | 47 | 47 | 11 |
| transpose | 191 | 25 | 145 | 145 | 145 | 145 | 11 |
| trapz | 257 | 31 | 257 | 257 | 257 | 257 | 16 |
| tril | 257 | 75 | 201 | 201 | 201 | 201 | 16 |
| triu | 257 | 75 | 201 | 201 | 201 | 201 | 16 |
| uint16 | 191 | 0 | 191 | 191 | 191 | 191 | 11 |
| uint32 | 191 | 0 | 191 | 191 | 191 | 191 | 11 |
| uint8 | 191 | 0 | 191 | 191 | 191 | 191 | 11 |
| uminus | 111 | 23 | 111 | 111 | 111 | 111 | 11 |
| unifcdf | 174 | 0 | 0 | 0 | 0 | 0 | 0 |
| unifpdf | 174 | 0 | 0 | 0 | 0 | 0 | 0 |
| union | 174 | 0 | 174 | 174 | 174 | 173 | 21 |
| unique | 191 | 0 | 191 | 191 | 191 | 191 | 11 |
| unwrap | 191 | 12 | 191 | 191 | 191 | 191 | 11 |
| uplus | 111 | 23 | 111 | 111 | 111 | 111 | 11 |
| vander | 134 | 15 | 134 | 134 | 134 | 134 | 11 |
| var | 257 | 25 | 113 | 113 | 113 | 113 | 10 |
| vecnorm | 177 | 33 | 102 | 102 | 102 | 102 | 8 |
| wblcdf | 174 | 0 | 59 | 59 | 59 | 58 | 8 |
| wblpdf | 174 | 0 | 59 | 59 | 59 | 58 | 8 |
| xcorr | 174 | 30 | 151 | 151 | 147 | 147 | 21 |
| xor | 174 | 30 | 150 | 150 | 150 | 149 | 17 |
| zscore | 191 | 12 | 83 | 83 | 83 | 83 | 11 |

## Reproduction

La livraison contient les décisions détaillées dans `signatures-072.json` et les sorties locales, scripts et résultats de sondes dans `sondes-072.zip`. Pour reproduire la collecte de référence, utiliser le [workflow numérique](https://github.com/MariusYvard/matlab-free-vscode/blob/e171eed7f35ae8adb402ba71689fa1a278fc2f36/.github/workflows/numerical.yml) avec les produits requis. Le fichier compressé contient les trois grilles dans `cases`, `extended.cases` et `additional.cases`. Les tableaux `metadata`, `baselineMetadata` et `nativeMetadata` suivent le même ordre. Le maximum d’écart absolu en module est calculé uniquement sur les paires finies de forme et classe compatibles. Les décisions incluent aussi les valeurs non finies.

Pour contrôler hors ligne les neuf classements de la livraison, extraire `audit-catalog.py` depuis `sondes-072.zip` puis décompresser l’artefact de référence MATLAB associé au workflow indiqué en tête de page. Avec NumPy et SciPy disponibles, lancer la commande suivante. Elle relit les matrices des trois corpus sans exécuter le contenu de l’artefact.

```sh
python audit-catalog.py chemin/Verification chemin/reference
```
