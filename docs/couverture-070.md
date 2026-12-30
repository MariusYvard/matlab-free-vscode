# Couverture scientifique · 0.70.0

[Corpus compressé](benchmark-signatures-070.json.gz) · [Comparaison à MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52809439042) · [Nouvelles signatures](signatures-070.md)

Le recensement documentaire historique contient 37 214 entrées et 18 427 noms pour 142 rubriques de produits. Le catalogue des essais utilise 13 827 expressions fixes. Un nom peut apparaître dans de nombreuses expressions. Une variante est un couple nom et description de l’entrée. Un seul accord ne suffit pas à valider une fonction entière.

| Unité | 0.69 | 0.70 |
|---|---:|---:|
| Sondes simples positives | 392 | 413 |
| Exécution réussie, noms | 242 | 261 |
| Exécution réussie, variantes | 8118 | 11041 |
| Exécution réussie, expressions | 8190 | 11114 |
| Accord MATLAB, noms | 242 | 261 |
| Accord MATLAB, variantes | 7825 | 11029 |
| Accord MATLAB, expressions | 7897 | 11102 |
| MATLAB accepte, moteur en échec | 3107 | 2 |
| Double refus | 2530 | 2711 |
| Moteur seul en succès | 181 | 0 |
| Forme différente | 85 | 0 |
| Classe différente | 27 | 8 |
| Valeurs différentes | 0 | 4 |

La confrontation au résultat MATLAB donne 3205 accords supplémentaires et 0 pertes. Le classement du moteur portable extrait du VSIX concorde avec le relevé de la CI pour le corpus. Un double refus ne valide ni le message ni la nature de l’erreur. Les 26 nouvelles sorties scientifiques et les scripts de projet restent séparés de ce total.

## Origine des gains

| Nom | Accords supplémentaires |
|---|---:|
| diag | 59 |
| std | 44 |
| var | 44 |
| max | 44 |
| min | 44 |
| sort | 42 |
| dot | 38 |
| lt | 36 |
| le | 36 |
| gt | 36 |
| ge | 36 |
| movmin | 36 |
| movmax | 36 |
| setdiff | 34 |
| isfloat | 33 |
| nonzeros | 33 |
| unique | 33 |
| int8 | 33 |
| uint8 | 33 |
| int16 | 33 |
| uint16 | 33 |
| int32 | 33 |
| uint32 | 33 |
| isinteger | 33 |
| setxor | 33 |
| diff | 31 |
| intersect | 28 |
| pol2cart | 28 |
| poisspdf | 28 |
| raylpdf | 28 |
| expinv | 27 |
| exppdf | 27 |
| expcdf | 27 |
| wblpdf | 27 |
| wblcdf | 27 |
| eps | 26 |
| mrdivide | 26 |
| mldivide | 26 |
| raylcdf | 26 |
| acosh | 21 |
| acoth | 21 |
| acsc | 21 |
| acscd | 21 |
| asec | 21 |
| asecd | 21 |
| range | 21 |
| harmmean | 21 |
| peak2peak | 21 |
| zscore | 21 |
| hilbert | 20 |
| polyarea | 20 |
| skewness | 20 |
| kurtosis | 20 |
| detrend | 19 |
| normcdf | 18 |
| asech | 17 |
| atanh | 17 |
| nchoosek | 16 |
| plus | 16 |
| minus | 16 |
| times | 16 |
| rdivide | 16 |
| ldivide | 16 |
| power | 16 |
| eq | 16 |
| ne | 16 |
| movsum | 16 |
| movmean | 16 |
| mod | 16 |
| rem | 16 |
| tpdf | 16 |
| chi2pdf | 16 |
| fft | 15 |
| ifft | 15 |
| fftshift | 15 |
| ifftshift | 15 |
| poisscdf | 15 |
| dct | 14 |
| idct | 14 |
| sum | 14 |
| prod | 14 |
| mean | 14 |
| median | 14 |
| any | 14 |
| all | 14 |
| unwrap | 14 |
| trapz | 13 |
| acot | 13 |
| acotd | 13 |
| acsch | 13 |
| asinh | 13 |
| cosh | 13 |
| cot | 13 |
| cotd | 13 |
| coth | 13 |
| csc | 13 |
| cscd | 13 |
| csch | 13 |
| expm1 | 13 |
| sec | 13 |
| secd | 13 |
| sech | 13 |
| sinh | 13 |
| tanh | 13 |
| roots | 12 |
| and | 12 |
| or | 12 |
| xor | 12 |
| complex | 12 |
| vecnorm | 12 |
| normpdf | 12 |
| cumsum | 12 |
| cumprod | 12 |
| cummin | 12 |
| cummax | 12 |
| flip | 12 |
| rot90 | 12 |
| cumtrapz | 12 |
| tinv | 12 |
| chi2inv | 12 |
| mtimes | 11 |
| rcond | 10 |
| expm | 10 |
| logm | 10 |
| sqrtm | 10 |
| ismember | 10 |
| fix | 10 |
| sign | 10 |
| uplus | 10 |
| uminus | 10 |
| iqr | 9 |
| tril | 9 |
| triu | 9 |
| union | 9 |
| abs | 8 |
| angle | 8 |
| ceil | 8 |
| conj | 8 |
| floor | 8 |
| imag | 8 |
| real | 8 |
| round | 8 |
| nextpow2 | 8 |
| sinc | 8 |
| ismissing | 8 |
| xcorr | 8 |
| hypot | 8 |
| isequal | 8 |
| isequaln | 8 |
| movstd | 8 |
| movvar | 8 |
| movmedian | 8 |
| movprod | 8 |
| circshift | 8 |
| isreal | 7 |
| nnz | 7 |
| find | 7 |
| chol | 6 |
| cos | 6 |
| exp | 6 |
| log | 6 |
| log10 | 6 |
| sin | 6 |
| sqrt | 6 |
| tan | 6 |
| corrcoef | 6 |
| kron | 6 |
| blkdiag | 6 |
| conv2 | 6 |
| compan | 5 |
| isfinite | 5 |
| isnan | 5 |
| isinf | 5 |
| single | 5 |
| fft2 | 5 |
| ifft2 | 5 |
| rssq | 4 |
| atan2 | 4 |
| atan2d | 4 |
| cart2pol | 4 |
| islogical | 4 |
| isnumeric | 4 |
| isscalar | 4 |
| isvector | 4 |
| isrow | 4 |
| iscolumn | 4 |
| ismatrix | 4 |
| issparse | 4 |
| isempty | 4 |
| isdiag | 4 |
| issymmetric | 4 |
| ishermitian | 4 |
| length | 4 |
| numel | 4 |
| ndims | 4 |
| size | 4 |
| double | 4 |
| fliplr | 4 |
| flipud | 4 |
| squeeze | 4 |
| rms | 4 |
| vander | 4 |
| hankel | 4 |
| tiedrank | 4 |
| tcdf | 4 |
| chi2cdf | 4 |
| quantile | 4 |
| prctile | 4 |
| logical | 3 |
| not | 3 |
| transpose | 3 |
| ctranspose | 3 |
| mpower | 3 |
| deconv | 3 |
| pdist2 | 3 |
| acos | 3 |
| acosd | 3 |
| asin | 3 |
| asind | 3 |
| atan | 3 |
| atand | 3 |
| cosd | 3 |
| log1p | 3 |
| log2 | 3 |
| sind | 3 |
| tand | 3 |
| rad2deg | 3 |
| deg2rad | 3 |
| norminv | 3 |
| geomean | 2 |
| norm | 2 |
| rank | 2 |
| det | 2 |
| inv | 2 |
| pinv | 2 |
| cond | 2 |
| eig | 2 |
| svd | 2 |
| poly | 2 |
| trace | 2 |
| cov | 2 |
| beta | 2 |
| betaln | 2 |
| besselj | 2 |
| bessely | 2 |
| besseli | 2 |
| besselk | 2 |
| gammainc | 2 |
| gammaincinv | 2 |
| toeplitz | 2 |
| erf | 1 |
| erfc | 1 |
| erfinv | 1 |
| erfcinv | 1 |
| erfcx | 1 |
| gamma | 1 |
| gammaln | 1 |
| psi | 1 |
| factorial | 1 |

## Écarts nouvellement observés

Chaque changement de catégorie est conservé, y compris les refus et les divergences nouvellement observées. Ces lignes ne sont pas incluses dans les accords.

| Expression | Décision antérieure | Décision actuelle |
|---|---|---|
| `detrend(single([1 2 3;4 5 6]))` | unsupported | value |
| `mldivide(single([1 2 3;4 5 6]),single([1 2 3;4 5 6]))` | unsupported | value |
| `detrend(single(reshape(1:12,2,3,2)))` | unsupported | value |
| `logical((0.75+0.5i))` | extraAcceptance | bothRejected |
| `not((0.75+0.5i))` | extraAcceptance | bothRejected |
| `and((0.75+0.5i),2)` | extraAcceptance | bothRejected |
| `and((0.75+0.5i),(0.75+0.5i))` | extraAcceptance | bothRejected |
| `or((0.75+0.5i),2)` | extraAcceptance | bothRejected |
| `or((0.75+0.5i),(0.75+0.5i))` | extraAcceptance | bothRejected |
| `xor((0.75+0.5i),2)` | extraAcceptance | bothRejected |
| `xor((0.75+0.5i),(0.75+0.5i))` | extraAcceptance | bothRejected |
| `logical(([0.25 0.5 0.75]+0.5i))` | extraAcceptance | bothRejected |
| `not(([0.25 0.5 0.75]+0.5i))` | extraAcceptance | bothRejected |
| `detrend(([0.25 0.5 0.75]+0.5i))` | unsupported | type |
| `and(([0.25 0.5 0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `and(([0.25 0.5 0.75]+0.5i),([0.25 0.5 0.75]+0.5i))` | extraAcceptance | bothRejected |
| `or(([0.25 0.5 0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `or(([0.25 0.5 0.75]+0.5i),([0.25 0.5 0.75]+0.5i))` | extraAcceptance | bothRejected |
| `xor(([0.25 0.5 0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `xor(([0.25 0.5 0.75]+0.5i),([0.25 0.5 0.75]+0.5i))` | extraAcceptance | bothRejected |
| `logical(([0.25;0.5;0.75]+0.5i))` | extraAcceptance | bothRejected |
| `not(([0.25;0.5;0.75]+0.5i))` | extraAcceptance | bothRejected |
| `detrend(([0.25;0.5;0.75]+0.5i))` | unsupported | type |
| `and(([0.25;0.5;0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `and(([0.25;0.5;0.75]+0.5i),([0.25;0.5;0.75]+0.5i))` | extraAcceptance | bothRejected |
| `or(([0.25;0.5;0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `or(([0.25;0.5;0.75]+0.5i),([0.25;0.5;0.75]+0.5i))` | extraAcceptance | bothRejected |
| `xor(([0.25;0.5;0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `xor(([0.25;0.5;0.75]+0.5i),([0.25;0.5;0.75]+0.5i))` | extraAcceptance | bothRejected |
| `logical(([0.75 0.25;0.25 0.5]+0.5i))` | extraAcceptance | bothRejected |
| `not(([0.75 0.25;0.25 0.5]+0.5i))` | extraAcceptance | bothRejected |
| `and(([0.75 0.25;0.25 0.5]+0.5i),2)` | extraAcceptance | bothRejected |
| `and(([0.75 0.25;0.25 0.5]+0.5i),([0.75 0.25;0.25 0.5]+0.5i))` | extraAcceptance | bothRejected |
| `or(([0.75 0.25;0.25 0.5]+0.5i),2)` | extraAcceptance | bothRejected |
| `or(([0.75 0.25;0.25 0.5]+0.5i),([0.75 0.25;0.25 0.5]+0.5i))` | extraAcceptance | bothRejected |
| `xor(([0.75 0.25;0.25 0.5]+0.5i),2)` | extraAcceptance | bothRejected |
| `xor(([0.75 0.25;0.25 0.5]+0.5i),([0.75 0.25;0.25 0.5]+0.5i))` | extraAcceptance | bothRejected |
| `logical(([1 2 3;4 5 6]+0.5i))` | extraAcceptance | bothRejected |
| `not(([1 2 3;4 5 6]+0.5i))` | extraAcceptance | bothRejected |
| `and(([1 2 3;4 5 6]+0.5i),2)` | extraAcceptance | bothRejected |
| `and(([1 2 3;4 5 6]+0.5i),([1 2 3;4 5 6]+0.5i))` | extraAcceptance | bothRejected |
| `or(([1 2 3;4 5 6]+0.5i),2)` | extraAcceptance | bothRejected |
| `or(([1 2 3;4 5 6]+0.5i),([1 2 3;4 5 6]+0.5i))` | extraAcceptance | bothRejected |
| `xor(([1 2 3;4 5 6]+0.5i),2)` | extraAcceptance | bothRejected |
| `xor(([1 2 3;4 5 6]+0.5i),([1 2 3;4 5 6]+0.5i))` | extraAcceptance | bothRejected |
| `raylcdf((reshape(1:12,2,3,2)+0.5i),(reshape(1:12,2,3,2)+0.5i))` | unsupported | type |
| `cos(logical(0.75))` | extraAcceptance | bothRejected |
| `exp(logical(0.75))` | extraAcceptance | bothRejected |
| `log(logical(0.75))` | extraAcceptance | bothRejected |
| `log10(logical(0.75))` | extraAcceptance | bothRejected |
| `sin(logical(0.75))` | extraAcceptance | bothRejected |
| `sqrt(logical(0.75))` | extraAcceptance | bothRejected |
| `tan(logical(0.75))` | extraAcceptance | bothRejected |
| `dct(logical(0.75))` | extraAcceptance | bothRejected |
| `idct(logical(0.75))` | extraAcceptance | bothRejected |
| `norm(logical(0.75))` | extraAcceptance | bothRejected |
| `rank(logical(0.75))` | extraAcceptance | bothRejected |
| `det(logical(0.75))` | extraAcceptance | bothRejected |
| `inv(logical(0.75))` | extraAcceptance | bothRejected |
| `pinv(logical(0.75))` | extraAcceptance | bothRejected |
| `cond(logical(0.75))` | extraAcceptance | bothRejected |
| `eig(logical(0.75))` | extraAcceptance | bothRejected |
| `svd(logical(0.75))` | extraAcceptance | bothRejected |
| `dct(logical(0.75),1)` | extraAcceptance | bothRejected |
| `dct(logical(0.75),2)` | extraAcceptance | bothRejected |
| `idct(logical(0.75),1)` | extraAcceptance | bothRejected |
| `idct(logical(0.75),2)` | extraAcceptance | bothRejected |
| `cos(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `exp(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `log(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `log10(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `sin(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `sqrt(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `tan(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `dct(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `idct(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `norm(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `rank(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `pinv(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `cond(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `svd(logical([0.25 0.5 0.75]))` | extraAcceptance | bothRejected |
| `dct(logical([0.25 0.5 0.75]),1)` | extraAcceptance | bothRejected |
| `dct(logical([0.25 0.5 0.75]),2)` | extraAcceptance | bothRejected |
| `idct(logical([0.25 0.5 0.75]),1)` | extraAcceptance | bothRejected |
| `idct(logical([0.25 0.5 0.75]),2)` | extraAcceptance | bothRejected |
| `cos(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `exp(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `log(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `log10(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `sin(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `sqrt(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `tan(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `dct(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `idct(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `norm(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `rank(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `pinv(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `cond(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `svd(logical([0.25;0.5;0.75]))` | extraAcceptance | bothRejected |
| `dct(logical([0.25;0.5;0.75]),1)` | extraAcceptance | bothRejected |
| `dct(logical([0.25;0.5;0.75]),2)` | extraAcceptance | bothRejected |
| `idct(logical([0.25;0.5;0.75]),1)` | extraAcceptance | bothRejected |
| `idct(logical([0.25;0.5;0.75]),2)` | extraAcceptance | bothRejected |
| `cos(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `exp(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `log(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `log10(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `sin(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `sqrt(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `tan(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `dct(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `idct(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `norm(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `rank(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `det(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `pinv(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `cond(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `eig(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `svd(logical([0.75 0.25;0.25 0.5]))` | extraAcceptance | bothRejected |
| `dct(logical([0.75 0.25;0.25 0.5]),1)` | extraAcceptance | bothRejected |
| `dct(logical([0.75 0.25;0.25 0.5]),2)` | extraAcceptance | bothRejected |
| `idct(logical([0.75 0.25;0.25 0.5]),1)` | extraAcceptance | bothRejected |
| `idct(logical([0.75 0.25;0.25 0.5]),2)` | extraAcceptance | bothRejected |
| `cos(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `exp(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `log(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `log10(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `sin(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `sqrt(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `tan(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `dct(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `idct(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `norm(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `rank(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `pinv(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `cond(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `svd(logical([1 2 3;4 5 6]))` | extraAcceptance | bothRejected |
| `dct(logical([1 2 3;4 5 6]),1)` | extraAcceptance | bothRejected |
| `dct(logical([1 2 3;4 5 6]),2)` | extraAcceptance | bothRejected |
| `idct(logical([1 2 3;4 5 6]),1)` | extraAcceptance | bothRejected |
| `idct(logical([1 2 3;4 5 6]),2)` | extraAcceptance | bothRejected |
| `dct(logical(reshape(1:12,2,3,2)))` | extraAcceptance | bothRejected |
| `idct(logical(reshape(1:12,2,3,2)))` | extraAcceptance | bothRejected |
| `dct(logical(reshape(1:12,2,3,2)),1)` | extraAcceptance | bothRejected |
| `dct(logical(reshape(1:12,2,3,2)),2)` | extraAcceptance | bothRejected |
| `idct(logical(reshape(1:12,2,3,2)),1)` | extraAcceptance | bothRejected |
| `idct(logical(reshape(1:12,2,3,2)),2)` | extraAcceptance | bothRejected |
| `logical(single(0.75+0.5i))` | extraAcceptance | bothRejected |
| `not(single(0.75+0.5i))` | extraAcceptance | bothRejected |
| `and(single(0.75+0.5i),2)` | extraAcceptance | bothRejected |
| `and(single(0.75+0.5i),single(0.75+0.5i))` | extraAcceptance | bothRejected |
| `or(single(0.75+0.5i),2)` | extraAcceptance | bothRejected |
| `or(single(0.75+0.5i),single(0.75+0.5i))` | extraAcceptance | bothRejected |
| `xor(single(0.75+0.5i),2)` | extraAcceptance | bothRejected |
| `xor(single(0.75+0.5i),single(0.75+0.5i))` | extraAcceptance | bothRejected |
| `logical(single([0.25 0.5 0.75]+0.5i))` | extraAcceptance | bothRejected |
| `not(single([0.25 0.5 0.75]+0.5i))` | extraAcceptance | bothRejected |
| `and(single([0.25 0.5 0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `and(single([0.25 0.5 0.75]+0.5i),single([0.25 0.5 0.75]+0.5i))` | extraAcceptance | bothRejected |
| `or(single([0.25 0.5 0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `or(single([0.25 0.5 0.75]+0.5i),single([0.25 0.5 0.75]+0.5i))` | extraAcceptance | bothRejected |
| `xor(single([0.25 0.5 0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `xor(single([0.25 0.5 0.75]+0.5i),single([0.25 0.5 0.75]+0.5i))` | extraAcceptance | bothRejected |
| `logical(single([0.25;0.5;0.75]+0.5i))` | extraAcceptance | bothRejected |
| `not(single([0.25;0.5;0.75]+0.5i))` | extraAcceptance | bothRejected |
| `and(single([0.25;0.5;0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `and(single([0.25;0.5;0.75]+0.5i),single([0.25;0.5;0.75]+0.5i))` | extraAcceptance | bothRejected |
| `or(single([0.25;0.5;0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `or(single([0.25;0.5;0.75]+0.5i),single([0.25;0.5;0.75]+0.5i))` | extraAcceptance | bothRejected |
| `xor(single([0.25;0.5;0.75]+0.5i),2)` | extraAcceptance | bothRejected |
| `xor(single([0.25;0.5;0.75]+0.5i),single([0.25;0.5;0.75]+0.5i))` | extraAcceptance | bothRejected |
| `logical(single([0.75 0.25;0.25 0.5]+0.5i))` | extraAcceptance | bothRejected |
| `not(single([0.75 0.25;0.25 0.5]+0.5i))` | extraAcceptance | bothRejected |
| `detrend(single([0.75 0.25;0.25 0.5]+0.5i))` | unsupported | type |
| `and(single([0.75 0.25;0.25 0.5]+0.5i),2)` | extraAcceptance | bothRejected |
| `and(single([0.75 0.25;0.25 0.5]+0.5i),single([0.75 0.25;0.25 0.5]+0.5i))` | extraAcceptance | bothRejected |
| `or(single([0.75 0.25;0.25 0.5]+0.5i),2)` | extraAcceptance | bothRejected |
| `or(single([0.75 0.25;0.25 0.5]+0.5i),single([0.75 0.25;0.25 0.5]+0.5i))` | extraAcceptance | bothRejected |
| `xor(single([0.75 0.25;0.25 0.5]+0.5i),2)` | extraAcceptance | bothRejected |
| `xor(single([0.75 0.25;0.25 0.5]+0.5i),single([0.75 0.25;0.25 0.5]+0.5i))` | extraAcceptance | bothRejected |
| `logical(single([1 2 3;4 5 6]+0.5i))` | extraAcceptance | bothRejected |
| `not(single([1 2 3;4 5 6]+0.5i))` | extraAcceptance | bothRejected |
| `detrend(single([1 2 3;4 5 6]+0.5i))` | unsupported | type |
| `mldivide(single([1 2 3;4 5 6]+0.5i),single([1 2 3;4 5 6]+0.5i))` | unsupported | value |
| `and(single([1 2 3;4 5 6]+0.5i),2)` | extraAcceptance | bothRejected |
| `and(single([1 2 3;4 5 6]+0.5i),single([1 2 3;4 5 6]+0.5i))` | extraAcceptance | bothRejected |
| `or(single([1 2 3;4 5 6]+0.5i),2)` | extraAcceptance | bothRejected |
| `or(single([1 2 3;4 5 6]+0.5i),single([1 2 3;4 5 6]+0.5i))` | extraAcceptance | bothRejected |
| `xor(single([1 2 3;4 5 6]+0.5i),2)` | extraAcceptance | bothRejected |
| `xor(single([1 2 3;4 5 6]+0.5i),single([1 2 3;4 5 6]+0.5i))` | extraAcceptance | bothRejected |
| `detrend(single(reshape(1:12,2,3,2)+0.5i))` | unsupported | type |
| `raylcdf(single(reshape(1:12,2,3,2)+0.5i),single(reshape(1:12,2,3,2)+0.5i))` | unsupported | type |

## Priorités suivantes

Fonctions présentant encore des refus malgré une référence MATLAB acceptée sur le catalogue (jusqu’à dix noms) · mrdivide (1), mldivide (1). Cette fréquence est celle de la grille de tests. Elle ne mesure pas la fréquence d’utilisation dans des projets.


## Écarts sur les entrées que MATLAB accepte

MATLAB valide 11116 expressions dans cette grille. Le moteur en exécute 11114, dont 11102 avec les valeurs, dimensions et classes attendues. Ce rapport dépend fortement des données choisies. Les conversions et les tableaux vides représentent de nombreux essais du même nom.

| Expression | Écart |
|---|---|
| `detrend(single([1 2 3;4 5 6]))` | Valeur hors tolérance |
| `mldivide(single([1 2 3;4 5 6]),single([1 2 3;4 5 6]))` | Valeur hors tolérance |
| `detrend(single(reshape(1:12,2,3,2)))` | Valeur hors tolérance |
| `detrend(([0.25 0.5 0.75]+0.5i))` | Classe ou caractère complexe |
| `detrend(([0.25;0.5;0.75]+0.5i))` | Classe ou caractère complexe |
| `mldivide(([0.75 0.25;0.25 0.5]+0.5i),([0.75 0.25;0.25 0.5]+0.5i))` | Classe ou caractère complexe |
| `raylcdf((reshape(1:12,2,3,2)+0.5i),(reshape(1:12,2,3,2)+0.5i))` | Classe ou caractère complexe |
| `mrdivide(logical([0.75 0.25;0.25 0.5]),logical([0.75 0.25;0.25 0.5]))` | Refus du moteur |
| `mldivide(logical([0.75 0.25;0.25 0.5]),logical([0.75 0.25;0.25 0.5]))` | Refus du moteur |
| `detrend(single([0.75 0.25;0.25 0.5]+0.5i))` | Classe ou caractère complexe |
| `detrend(single([1 2 3;4 5 6]+0.5i))` | Classe ou caractère complexe |
| `mldivide(single([1 2 3;4 5 6]+0.5i),single([1 2 3;4 5 6]+0.5i))` | Valeur hors tolérance |
| `detrend(single(reshape(1:12,2,3,2)+0.5i))` | Classe ou caractère complexe |
| `raylcdf(single(reshape(1:12,2,3,2)+0.5i),single(reshape(1:12,2,3,2)+0.5i))` | Classe ou caractère complexe |

Pour les deux divisions logiques, les coefficients de la matrice carrée valent tous un. Le système est singulier. MATLAB produit quatre NaN dans chaque cas. Le moteur conserve un diagnostic de singularité. Les avertissements de MATLAB ne sont pas comparés par cette sonde.

Les écarts de type peuvent provenir de la présence ou de l’absence d’une partie imaginaire résiduelle. Les tests de résidu des [divisions rectangulaires](../core/tests/linalg070.rs) complètent la comparaison numérique sans changer les tolérances.
