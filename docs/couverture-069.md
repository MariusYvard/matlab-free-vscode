# Couverture scientifique · 0.69.0

[Corpus compressé](benchmark-signatures-069.json.gz) · [Comparaison à MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52762358189) · [Nouvelles signatures](signatures-069.md)

Le recensement documentaire historique contient 37 214 entrées et 18 427 noms pour 142 rubriques de produits. Le catalogue des essais utilise 13 827 expressions fixes. Un nom peut apparaître dans de nombreuses expressions. Une variante est un couple nom et description de l’entrée. Un seul accord ne suffit pas à valider une fonction entière.

| Unité | 0.68 | 0.69 |
|---|---:|---:|
| Sondes simples positives | 390 | 392 |
| Exécution réussie, noms | 240 | 242 |
| Exécution réussie, variantes | 7613 | 8118 |
| Exécution réussie, expressions | 7683 | 8190 |
| Accord MATLAB, noms | 240 | 242 |
| Accord MATLAB, variantes | 7329 | 7825 |
| Accord MATLAB, expressions | 7399 | 7897 |
| MATLAB accepte, moteur en échec | 3608 | 3107 |
| Double refus | 2536 | 2530 |
| Moteur seul en succès | 175 | 181 |
| Forme différente | 82 | 85 |
| Classe différente | 27 | 27 |
| Valeurs différentes | 0 | 0 |

La confrontation au résultat MATLAB donne 498 accords supplémentaires et 0 pertes. Le classement du moteur portable extrait du VSIX concorde avec le relevé de la CI pour le corpus. Un double refus ne valide ni le message ni la nature de l’erreur. Les 43 nouvelles sorties scientifiques et les scripts de projet restent séparés de ce total.

## Origine des gains

| Nom | Accords supplémentaires |
|---|---:|
| cumtrapz | 56 |
| trapz | 55 |
| normpdf | 48 |
| wblpdf | 32 |
| wblcdf | 32 |
| normcdf | 18 |
| raylpdf | 12 |
| raylcdf | 12 |
| tpdf | 12 |
| tcdf | 12 |
| tinv | 12 |
| chi2pdf | 12 |
| chi2cdf | 12 |
| chi2inv | 12 |
| diff | 9 |
| poisspdf | 6 |
| poisscdf | 6 |
| expinv | 6 |
| exppdf | 6 |
| expcdf | 6 |
| rms | 4 |
| isfinite | 3 |
| isnan | 3 |
| isinf | 3 |
| logical | 3 |
| not | 3 |
| median | 3 |
| sum | 3 |
| prod | 3 |
| mean | 3 |
| all | 3 |
| any | 3 |
| cumsum | 3 |
| cumprod | 3 |
| cummin | 3 |
| cummax | 3 |
| sort | 3 |
| flip | 3 |
| rot90 | 3 |
| fft | 3 |
| ifft | 3 |
| fftshift | 3 |
| ifftshift | 3 |
| isequal | 2 |
| isequaln | 2 |
| ismember | 2 |
| union | 2 |
| movstd | 2 |
| movvar | 2 |
| movmedian | 2 |
| movprod | 2 |
| circshift | 2 |
| quantile | 2 |
| prctile | 2 |
| islogical | 1 |
| isnumeric | 1 |
| isscalar | 1 |
| isvector | 1 |
| isrow | 1 |
| iscolumn | 1 |
| ismatrix | 1 |
| issparse | 1 |
| isempty | 1 |
| isdiag | 1 |
| issymmetric | 1 |
| ishermitian | 1 |
| length | 1 |
| numel | 1 |
| ndims | 1 |
| size | 1 |
| double | 1 |
| single | 1 |
| fliplr | 1 |
| flipud | 1 |
| squeeze | 1 |
| fft2 | 1 |
| ifft2 | 1 |
| unwrap | 1 |
| vander | 1 |
| hankel | 1 |
| tiedrank | 1 |
| intersect | 1 |
| setdiff | 1 |
| setxor | 1 |

## Écarts nouvellement observés

La conversion logical des tableaux à plusieurs dimensions permet de tester les opérations aval. Trois résultats ensemblistes vides ont une forme différente. DCT et IDCT acceptent six appels refusés par MATLAB. Ces lignes ne sont pas incluses dans les accords.

| Expression | Décision antérieure | Décision actuelle |
|---|---|---|
| `dct(logical(reshape(1:12,2,3,2)))` | bothRejected | extraAcceptance |
| `idct(logical(reshape(1:12,2,3,2)))` | bothRejected | extraAcceptance |
| `intersect(logical(reshape(1:12,2,3,2)),2)` | unsupported | shape |
| `setdiff(logical(reshape(1:12,2,3,2)),logical(reshape(1:12,2,3,2)))` | unsupported | shape |
| `setxor(logical(reshape(1:12,2,3,2)),logical(reshape(1:12,2,3,2)))` | unsupported | shape |
| `dct(logical(reshape(1:12,2,3,2)),1)` | bothRejected | extraAcceptance |
| `dct(logical(reshape(1:12,2,3,2)),2)` | bothRejected | extraAcceptance |
| `idct(logical(reshape(1:12,2,3,2)),1)` | bothRejected | extraAcceptance |
| `idct(logical(reshape(1:12,2,3,2)),2)` | bothRejected | extraAcceptance |

## Priorités suivantes

Les dix premiers noms pour lesquels MATLAB accepte encore le plus de cas refusés par le moteur sur ce catalogue sont diag (59), std (44), var (44), max (44), min (44), sort (42), dot (38), lt (36), le (36), gt (36). Cette fréquence est celle de la grille de tests. Elle ne mesure pas la fréquence d’utilisation dans des projets.
