# Régressions et historique · 0.69.0

Les 108 couples édition et scénario associent huit séries critiques, quatre séries longues et six séries worker par édition. Les appels explicitement instrumentés sont détaillés à part dans les [mesures](performances-069.md). Une variation est la médiane des cinq écarts relatifs mesurés sur la même machine. Une baisse après une hausse ne prouve pas le retour à la valeur de 0.67. Les deux campagnes historiques utilisent des machines différentes et les pourcentages ne sont pas cumulés.

## Évolution des hausses de la 0.68

| Quantile | Hausses 0.68 | Puis baisse | Puis égalité | Nouvelle hausse | Hausses dans les 5 paires des deux versions |
|---|---:|---:|---:|---:|---:|
| p50 | 40 | 22 | 5 | 13 | 1 |
| p90 | 39 | 24 | 1 | 14 | 0 |
| p95 | 49 | 29 | 3 | 17 | 0 |
| p99 | 46 | 27 | 0 | 19 | 0 |
| p999 | 48 | 28 | 0 | 20 | 0 |
| max | 41 | 22 | 0 | 19 | 0 |

## De la 0.55 à la 0.69

La [0.55](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-055.md) suivait 343 tests Rust, 173 Node portables et 176 par cible native. La [0.68](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-068.md) en comptait 628, 232 et 235. Le [bilan de qualification](version-069.md) distingue les réussites des contrôles ignorés et des mesures MATLAB. Ces volumes décrivent les suites de vérification. Ils ne mesurent pas la compatibilité générale. Aucun facteur de vitesse entre la 0.55 et la 0.69 n’est déduit de ces campagnes.

## P50 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.67 → 0.68 | Δ 0.68 → 0.69 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | fft-4096-complex | +0,3 % | -61,0 % | 28,70 → 11,20 | 0 |
| wasm | tails | shape-384x64x32 | +1,3 % | -4,8 % | 7,20 → 6,90 | 0 |
| wasm | tails | fft-4096-complex | +1,3 % | -62,1 % | 29,00 → 11,00 | 0 |
| linux-x64 | critical | shape-32x32x32 | +0,5 % | +0,9 % | 28,84 → 33,18 | 4 |
| linux-x64 | critical | shape-384x64x32 | +0,2 % | -0,6 % | 38,56 → 36,68 | 2 |
| linux-x64 | critical | fft-997-complex | +0,5 % | +0,1 % | 43,93 → 44,59 | 3 |
| linux-x64 | critical | fft-1025-real | +0,7 % | +3,0 % | 40,65 → 41,87 | 4 |
| linux-x64 | tails | shape-384x64x32 | +0,3 % | -0,1 % | 36,39 → 36,35 | 2 |
| darwin-arm64 | critical | rows-3-auto | +0,6 % | +0,4 % | 65,19 → 65,79 | 3 |
| darwin-arm64 | critical | shape-256x256x256 | +0,6 % | -0,6 % | 108,98 → 109,52 | 1 |
| darwin-arm64 | critical | shape-512x64x32 | +0,4 % | -0,3 % | 53,81 → 53,29 | 2 |
| darwin-arm64 | worker | repeat-power | +2,8 % | +0,0 % | 30,00 → 30,00 | 0 |
| darwin-x64 | critical | shape-32x32x32 | +0,1 % | +0,7 % | 182,78 → 184,83 | 3 |
| darwin-x64 | critical | rows-3-auto | +0,9 % | +0,7 % | 272,20 → 274,18 | 5 |
| darwin-x64 | critical | shape-384x64x32 | +1,1 % | +0,8 % | 204,97 → 206,51 | 4 |
| darwin-x64 | critical | shape-512x64x32 | +0,6 % | +0,1 % | 208,20 → 207,72 | 3 |
| darwin-x64 | critical | fft-997-complex | +1,0 % | +0,4 % | 230,69 → 231,08 | 4 |
| darwin-x64 | critical | fft-1025-real | +0,4 % | -0,0 % | 201,09 → 201,63 | 2 |
| darwin-x64 | critical | fft-4096-complex | +0,0 % | -6,3 % | 235,87 → 220,90 | 0 |
| darwin-x64 | tails | fft-997-complex | +0,6 % | +0,8 % | 199,28 → 202,29 | 5 |
| darwin-x64 | tails | fft-1025-real | +0,6 % | -0,1 % | 187,90 → 186,72 | 1 |
| darwin-x64 | worker | repeat-power | +0,6 % | -1,0 % | 182,50 → 183,00 | 2 |
| linux-arm64 | critical | shape-32x32x32 | +0,2 % | -1,6 % | 46,91 → 45,85 | 0 |
| linux-arm64 | critical | rows-3-auto | +0,3 % | +0,1 % | 95,81 → 94,85 | 3 |
| linux-arm64 | critical | shape-512x64x32 | +0,5 % | -0,5 % | 76,02 → 75,06 | 1 |
| linux-arm64 | critical | fft-997-complex | +0,2 % | -0,9 % | 84,52 → 83,14 | 1 |
| linux-arm64 | critical | fft-1025-real | +0,1 % | -1,4 % | 72,23 → 71,21 | 1 |
| linux-arm64 | critical | fft-4096-complex | +0,4 % | -6,3 % | 79,50 → 73,76 | 0 |
| linux-arm64 | tails | shape-384x64x32 | +0,5 % | +0,0 % | 68,19 → 69,74 | 3 |
| linux-arm64 | tails | fft-997-complex | +0,4 % | -0,0 % | 84,64 → 84,11 | 2 |
| linux-arm64 | tails | fft-1025-real | +0,6 % | -0,1 % | 73,43 → 73,39 | 2 |
| linux-arm64 | tails | fft-4096-complex | +1,7 % | -7,9 % | 77,01 → 71,02 | 0 |
| win32-x64 | critical | rows-3-auto | +0,3 % | -0,9 % | 69,50 → 67,50 | 1 |
| win32-x64 | critical | shape-256x256x256 | +0,3 % | +0,2 % | 87,10 → 87,30 | 3 |
| win32-x64 | critical | shape-384x64x32 | +0,3 % | -0,0 % | 57,40 → 57,50 | 2 |
| win32-x64 | critical | shape-512x64x32 | +0,2 % | -0,0 % | 60,40 → 60,30 | 1 |
| win32-x64 | critical | fft-1025-real | +0,5 % | +0,0 % | 57,40 → 57,00 | 2 |
| win32-x64 | tails | shape-384x64x32 | +0,4 % | +0,0 % | 53,50 → 53,00 | 2 |
| win32-x64 | tails | fft-997-complex | +0,6 % | -0,5 % | 60,80 → 61,30 | 2 |
| win32-x64 | tails | fft-1025-real | +0,6 % | -0,2 % | 57,20 → 56,80 | 2 |

## P90 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.67 → 0.68 | Δ 0.68 → 0.69 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | rows-3-auto | +0,3 % | -1,7 % | 27,71 → 25,90 | 0 |
| wasm | critical | shape-512x64x32 | +0,7 % | -2,8 % | 12,40 → 12,30 | 0 |
| wasm | tails | fft-4096-complex | +0,9 % | -57,5 % | 31,80 → 13,50 | 0 |
| linux-x64 | critical | shape-32x32x32 | +0,0 % | +0,3 % | 50,22 → 48,48 | 3 |
| linux-x64 | critical | rows-3-auto | +1,7 % | -1,2 % | 74,50 → 67,56 | 2 |
| linux-x64 | critical | fft-997-complex | +1,0 % | +0,1 % | 51,75 → 55,34 | 3 |
| linux-x64 | tails | shape-384x64x32 | +0,7 % | -0,4 % | 54,03 → 53,81 | 2 |
| darwin-arm64 | critical | rows-3-auto | +0,4 % | -1,2 % | 146,60 → 147,22 | 2 |
| darwin-arm64 | critical | shape-256x256x256 | +0,2 % | +0,2 % | 216,10 → 214,38 | 3 |
| darwin-arm64 | critical | shape-384x64x32 | +0,5 % | +1,3 % | 107,00 → 105,30 | 3 |
| darwin-arm64 | critical | shape-512x64x32 | +0,5 % | -0,3 % | 122,80 → 123,80 | 1 |
| darwin-arm64 | critical | fft-1025-real | +1,1 % | -0,9 % | 116,00 → 116,38 | 2 |
| darwin-arm64 | worker | repeat-large | +5,1 % | +0,0 % | 47,00 → 45,00 | 1 |
| darwin-x64 | critical | rows-3-auto | +0,8 % | +1,4 % | 375,97 → 382,96 | 4 |
| darwin-x64 | critical | shape-512x64x32 | +1,2 % | +0,1 % | 346,56 → 346,98 | 3 |
| darwin-x64 | critical | fft-997-complex | +1,1 % | +0,1 % | 308,14 → 307,24 | 3 |
| darwin-x64 | critical | fft-1025-real | +0,5 % | +0,2 % | 271,04 → 274,58 | 4 |
| darwin-x64 | critical | fft-4096-complex | +2,1 % | -3,6 % | 368,99 → 344,33 | 0 |
| darwin-x64 | tails | shape-384x64x32 | +0,3 % | +0,4 % | 352,28 → 354,97 | 3 |
| darwin-x64 | tails | fft-997-complex | +0,6 % | +0,1 % | 282,96 → 285,80 | 3 |
| darwin-x64 | tails | fft-1025-real | +0,3 % | -0,0 % | 272,50 → 272,81 | 2 |
| darwin-x64 | worker | repeat-singular | +0,3 % | -2,5 % | 315,10 → 308,00 | 1 |
| linux-arm64 | critical | shape-32x32x32 | +0,2 % | -0,6 % | 54,01 → 53,99 | 0 |
| linux-arm64 | critical | rows-3-auto | +0,8 % | -0,5 % | 110,98 → 111,65 | 1 |
| linux-arm64 | critical | fft-997-complex | +0,6 % | -1,1 % | 98,00 → 95,55 | 2 |
| linux-arm64 | critical | fft-4096-complex | +0,1 % | -5,1 % | 91,41 → 86,21 | 0 |
| linux-arm64 | tails | shape-384x64x32 | +0,1 % | -0,8 % | 84,01 → 83,04 | 2 |
| linux-arm64 | tails | fft-997-complex | +0,3 % | -0,3 % | 95,95 → 95,05 | 0 |
| linux-arm64 | tails | fft-1025-real | +0,5 % | -0,3 % | 82,28 → 81,28 | 1 |
| linux-arm64 | tails | fft-4096-complex | +0,9 % | -5,8 % | 89,61 → 84,04 | 0 |
| win32-x64 | critical | rows-3-auto | +1,5 % | -0,5 % | 93,93 → 93,10 | 0 |
| win32-x64 | critical | shape-256x256x256 | +1,1 % | +0,4 % | 114,90 → 115,20 | 4 |
| win32-x64 | critical | shape-384x64x32 | +0,7 % | +0,5 % | 70,92 → 71,40 | 3 |
| win32-x64 | critical | shape-512x64x32 | +1,1 % | +0,3 % | 84,81 → 87,30 | 4 |
| win32-x64 | critical | fft-997-complex | +0,5 % | +1,4 % | 87,22 → 89,21 | 4 |
| win32-x64 | critical | fft-1025-real | +0,4 % | -0,5 % | 83,21 → 83,70 | 2 |
| win32-x64 | tails | shape-384x64x32 | +1,0 % | -0,2 % | 72,00 → 71,00 | 1 |
| win32-x64 | tails | fft-997-complex | +0,3 % | -0,0 % | 76,70 → 76,80 | 2 |
| win32-x64 | tails | fft-1025-real | +0,5 % | -0,3 % | 72,41 → 71,10 | 1 |

## P95 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.67 → 0.68 | Δ 0.68 → 0.69 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-384x64x32 | +0,9 % | -3,7 % | 16,80 → 16,70 | 0 |
| wasm | critical | shape-512x64x32 | +0,6 % | -1,6 % | 14,00 → 14,11 | 1 |
| wasm | critical | fft-4096-complex | +0,2 % | -54,6 % | 46,00 → 21,20 | 0 |
| wasm | tails | fft-4096-complex | +1,3 % | -54,5 % | 39,80 → 18,10 | 0 |
| wasm | worker | repeat-large | +0,1 % | +0,0 % | 88,05 → 88,05 | 2 |
| wasm | worker | repeat-power | +1,9 % | -2,3 % | 78,00 → 83,00 | 1 |
| linux-x64 | critical | shape-32x32x32 | +1,3 % | +1,0 % | 53,01 → 53,53 | 4 |
| linux-x64 | critical | rows-3-auto | +1,8 % | -0,3 % | 134,70 → 134,84 | 2 |
| linux-x64 | critical | shape-384x64x32 | +0,9 % | -0,2 % | 65,26 → 63,35 | 2 |
| linux-x64 | critical | shape-512x64x32 | +1,0 % | +0,1 % | 100,57 → 79,15 | 3 |
| linux-x64 | critical | fft-997-complex | +0,1 % | -0,7 % | 58,41 → 59,10 | 2 |
| linux-x64 | critical | fft-1025-real | +0,7 % | +2,5 % | 58,54 → 59,13 | 5 |
| linux-x64 | tails | shape-384x64x32 | +0,6 % | +0,4 % | 92,99 → 69,17 | 3 |
| linux-x64 | tails | fft-997-complex | +0,5 % | -0,3 % | 61,05 → 60,82 | 2 |
| linux-x64 | worker | repeat-large | +1,7 % | -1,8 % | 56,00 → 55,00 | 2 |
| linux-x64 | worker | repeat-singular | +1,8 % | -4,5 % | 58,00 → 51,00 | 1 |
| darwin-arm64 | critical | shape-32x32x32 | +0,7 % | +1,2 % | 82,25 → 82,05 | 3 |
| darwin-arm64 | critical | rows-3-auto | +1,6 % | -0,1 % | 175,96 → 175,72 | 2 |
| darwin-arm64 | critical | shape-384x64x32 | +1,6 % | +1,6 % | 133,25 → 135,54 | 4 |
| darwin-arm64 | critical | fft-997-complex | +0,5 % | +3,0 % | 137,54 → 138,98 | 5 |
| darwin-arm64 | critical | fft-1025-real | +2,9 % | -1,0 % | 150,59 → 149,67 | 1 |
| darwin-arm64 | tails | fft-997-complex | +0,3 % | +0,9 % | 131,13 → 133,21 | 3 |
| darwin-arm64 | worker | repeat-large | +7,1 % | +3,6 % | 55,00 → 57,00 | 3 |
| darwin-x64 | critical | rows-3-auto | +0,7 % | +1,0 % | 454,75 → 468,64 | 3 |
| darwin-x64 | critical | shape-512x64x32 | +1,9 % | -0,4 % | 430,17 → 419,50 | 1 |
| darwin-x64 | critical | fft-1025-real | +0,6 % | -0,2 % | 299,28 → 305,97 | 1 |
| darwin-x64 | critical | fft-4096-complex | +1,5 % | -3,3 % | 463,81 → 445,78 | 1 |
| darwin-x64 | tails | shape-384x64x32 | +0,5 % | -0,3 % | 470,97 → 463,60 | 2 |
| darwin-x64 | tails | fft-997-complex | +1,0 % | +1,1 % | 322,47 → 327,31 | 4 |
| darwin-x64 | tails | fft-1025-real | +0,6 % | -0,8 % | 306,62 → 303,85 | 1 |
| darwin-x64 | worker | repeat-power | +1,8 % | +0,7 % | 275,00 → 275,05 | 4 |
| darwin-x64 | worker | variable-bands | +1,2 % | -3,3 % | 1003,40 → 970,35 | 0 |
| linux-arm64 | critical | shape-32x32x32 | +0,1 % | -0,7 % | 57,18 → 57,39 | 2 |
| linux-arm64 | critical | fft-997-complex | +0,4 % | -0,9 % | 103,56 → 100,52 | 2 |
| linux-arm64 | tails | fft-1025-real | +0,9 % | -0,3 % | 87,13 → 85,51 | 1 |
| linux-arm64 | worker | repeat-large | +2,5 % | -1,4 % | 70,00 → 69,05 | 0 |
| linux-arm64 | worker | repeat-singular | +0,1 % | -2,9 % | 67,00 → 66,00 | 1 |
| win32-x64 | critical | shape-32x32x32 | +0,3 % | -0,2 % | 69,80 → 70,50 | 2 |
| win32-x64 | critical | rows-3-auto | +1,8 % | -0,0 % | 156,47 → 157,91 | 2 |
| win32-x64 | critical | shape-256x256x256 | +0,0 % | +0,8 % | 131,31 → 128,60 | 4 |
| win32-x64 | critical | shape-384x64x32 | +1,4 % | +0,1 % | 91,10 → 91,21 | 3 |
| win32-x64 | critical | shape-512x64x32 | +2,2 % | +0,5 % | 119,21 → 120,50 | 3 |
| win32-x64 | critical | fft-997-complex | +0,8 % | +1,2 % | 99,61 → 101,10 | 4 |
| win32-x64 | critical | fft-1025-real | +1,5 % | +0,2 % | 95,70 → 96,22 | 3 |
| win32-x64 | tails | shape-384x64x32 | +1,9 % | -1,6 % | 86,20 → 84,80 | 0 |
| win32-x64 | tails | fft-997-complex | +0,4 % | -0,1 % | 89,50 → 89,20 | 1 |
| win32-x64 | tails | fft-1025-real | +0,6 % | -0,2 % | 84,40 → 82,10 | 2 |
| win32-x64 | worker | repeat-singular | +2,4 % | +0,0 % | 84,05 → 84,05 | 1 |
| win32-x64 | worker | variable-bands | +0,0 % | -1,1 % | 276,05 → 279,00 | 1 |

## P99 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.67 → 0.68 | Δ 0.68 → 0.69 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-256x256x256 | +0,3 % | +1,3 % | 65,70 → 66,90 | 4 |
| wasm | critical | shape-384x64x32 | +5,2 % | -1,5 % | 23,60 → 26,60 | 2 |
| wasm | critical | shape-512x64x32 | +4,0 % | -2,5 % | 24,20 → 23,61 | 2 |
| wasm | critical | fft-4096-complex | +0,4 % | -50,5 % | 61,90 → 35,00 | 0 |
| wasm | tails | fft-4096-complex | +2,2 % | -47,0 % | 55,80 → 29,60 | 0 |
| wasm | worker | repeat-singular | +7,1 % | +1,2 % | 116,08 → 94,02 | 3 |
| wasm | worker | variable-bands | +2,2 % | -2,3 % | 307,20 → 275,16 | 1 |
| wasm | worker | variable-columns055 | +1,9 % | -3,2 % | 277,12 → 275,24 | 1 |
| linux-x64 | critical | rows-3-auto | +0,8 % | +0,4 % | 201,38 → 190,68 | 3 |
| linux-x64 | critical | shape-384x64x32 | +0,0 % | +0,6 % | 191,90 → 203,64 | 4 |
| linux-x64 | critical | shape-512x64x32 | +0,8 % | -0,5 % | 184,61 → 184,62 | 2 |
| linux-x64 | critical | fft-997-complex | +1,4 % | -1,3 % | 101,85 → 100,49 | 1 |
| linux-x64 | tails | shape-384x64x32 | +1,1 % | -0,3 % | 214,62 → 213,49 | 2 |
| linux-x64 | tails | fft-997-complex | +0,5 % | -0,6 % | 90,65 → 87,47 | 2 |
| darwin-arm64 | critical | shape-32x32x32 | +2,9 % | +6,2 % | 143,58 → 146,38 | 4 |
| darwin-arm64 | critical | rows-3-auto | +3,1 % | -0,6 % | 283,32 → 297,63 | 2 |
| darwin-arm64 | critical | shape-256x256x256 | +1,1 % | -0,2 % | 402,59 → 392,88 | 2 |
| darwin-arm64 | critical | fft-997-complex | +3,2 % | +3,2 % | 204,55 → 203,27 | 3 |
| darwin-arm64 | critical | fft-1025-real | +1,0 % | +0,1 % | 214,82 → 216,63 | 3 |
| darwin-arm64 | tails | shape-384x64x32 | +2,5 % | -2,8 % | 283,04 → 288,04 | 2 |
| darwin-arm64 | tails | fft-997-complex | +0,4 % | +1,9 % | 196,29 → 200,33 | 5 |
| darwin-arm64 | worker | repeat-large | +0,1 % | +0,0 % | 120,03 → 120,05 | 3 |
| darwin-arm64 | worker | repeat-power | +3,1 % | +2,0 % | 112,02 → 104,01 | 3 |
| darwin-arm64 | worker | repeat-singular | +0,6 % | -8,5 % | 125,09 → 118,20 | 1 |
| darwin-arm64 | worker | variable-primefft | +0,5 % | +0,2 % | 405,04 → 440,02 | 3 |
| darwin-x64 | critical | shape-32x32x32 | +0,4 % | -1,7 % | 406,98 → 400,24 | 2 |
| darwin-x64 | critical | rows-3-auto | +2,1 % | -3,2 % | 1088,72 → 1061,14 | 1 |
| darwin-x64 | critical | fft-4096-complex | +2,5 % | -3,3 % | 1181,74 → 1142,55 | 2 |
| darwin-x64 | tails | shape-384x64x32 | +0,6 % | -3,2 % | 1142,15 → 1027,89 | 2 |
| darwin-x64 | tails | fft-4096-complex | +1,9 % | -3,8 % | 817,50 → 785,07 | 2 |
| darwin-x64 | worker | repeat-large | +1,7 % | -6,5 % | 374,05 → 362,09 | 1 |
| darwin-x64 | worker | variable-bands | +8,4 % | -5,5 % | 1949,66 → 1728,40 | 2 |
| darwin-x64 | worker | variable-primefft | +0,6 % | +1,5 % | 825,08 → 837,05 | 3 |
| darwin-x64 | worker | variable-columns055 | +3,1 % | -7,5 % | 974,16 → 973,62 | 2 |
| linux-arm64 | critical | rows-3-auto | +2,4 % | +2,3 % | 244,39 → 252,00 | 3 |
| linux-arm64 | critical | shape-512x64x32 | +0,5 % | +0,0 % | 249,45 → 252,15 | 3 |
| linux-arm64 | critical | fft-997-complex | +2,4 % | +0,1 % | 118,40 → 117,32 | 3 |
| linux-arm64 | critical | fft-1025-real | +0,3 % | -1,2 % | 107,48 → 106,37 | 1 |
| linux-arm64 | worker | repeat-large | +22,4 % | +4,7 % | 125,01 → 131,01 | 4 |
| linux-arm64 | worker | repeat-singular | +7,6 % | -4,9 % | 121,03 → 112,01 | 2 |
| linux-arm64 | worker | variable-columns055 | +3,2 % | -4,5 % | 329,00 → 319,08 | 0 |
| win32-x64 | critical | rows-3-auto | +2,8 % | +0,2 % | 196,10 → 192,90 | 3 |
| win32-x64 | critical | fft-1025-real | +0,2 % | +6,0 % | 130,21 → 127,70 | 4 |
| win32-x64 | tails | fft-1025-real | +1,6 % | -0,7 % | 126,01 → 119,70 | 2 |
| win32-x64 | tails | fft-4096-complex | +0,9 % | -4,8 % | 149,31 → 125,47 | 1 |
| win32-x64 | worker | repeat-large | +12,3 % | +4,6 % | 133,03 → 139,10 | 5 |

## P999 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.67 → 0.68 | Δ 0.68 → 0.69 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | rows-3-auto | +11,5 % | -2,2 % | 81,10 → 79,70 | 1 |
| wasm | critical | shape-256x256x256 | +16,0 % | +8,5 % | 87,30 → 95,10 | 4 |
| wasm | critical | shape-384x64x32 | +2,3 % | -3,1 % | 63,30 → 61,30 | 2 |
| wasm | critical | shape-512x64x32 | +6,6 % | +1,3 % | 49,60 → 50,90 | 4 |
| wasm | critical | fft-4096-complex | +10,9 % | -39,6 % | 104,90 → 63,40 | 0 |
| wasm | worker | repeat-large | +1,1 % | -7,7 % | 593,76 → 525,65 | 2 |
| wasm | worker | repeat-power | +1,5 % | -10,1 % | 568,05 → 561,10 | 1 |
| wasm | worker | variable-bands | +4,5 % | +75,2 % | 2442,65 → 4125,99 | 3 |
| wasm | worker | variable-columns055 | +139,5 % | -19,1 % | 4781,19 → 3970,27 | 2 |
| linux-x64 | critical | shape-384x64x32 | +1,2 % | -2,5 % | 255,89 → 259,12 | 2 |
| linux-x64 | critical | shape-512x64x32 | +2,9 % | -1,6 % | 274,32 → 263,81 | 2 |
| linux-x64 | tails | shape-384x64x32 | +1,6 % | +2,2 % | 279,87 → 285,91 | 4 |
| linux-x64 | tails | fft-1025-real | +4,2 % | +0,0 % | 245,97 → 244,70 | 3 |
| linux-x64 | tails | fft-4096-complex | +2,0 % | -2,4 % | 299,36 → 322,96 | 2 |
| linux-x64 | worker | repeat-singular | +6,4 % | -5,9 % | 326,30 → 286,22 | 2 |
| linux-x64 | worker | variable-bands | +11,6 % | +11,2 % | 615,16 → 545,00 | 3 |
| darwin-arm64 | critical | shape-32x32x32 | +3,2 % | -4,7 % | 456,93 → 561,85 | 1 |
| darwin-arm64 | critical | rows-3-auto | +22,1 % | -17,0 % | 677,71 → 616,20 | 0 |
| darwin-arm64 | critical | shape-384x64x32 | +6,2 % | -7,3 % | 679,46 → 538,95 | 2 |
| darwin-arm64 | critical | shape-512x64x32 | +5,0 % | +13,5 % | 738,61 → 1323,31 | 4 |
| darwin-arm64 | tails | fft-997-complex | +2,0 % | +16,7 % | 381,25 → 509,30 | 4 |
| darwin-arm64 | tails | fft-4096-complex | +6,4 % | -13,9 % | 680,04 → 494,76 | 0 |
| darwin-arm64 | worker | repeat-large | +52,2 % | +20,3 % | 412,69 → 558,53 | 4 |
| darwin-arm64 | worker | variable-primefft | +29,0 % | +28,0 % | 964,44 → 1050,42 | 3 |
| darwin-arm64 | worker | variable-columns055 | +21,5 % | -5,2 % | 641,98 → 608,62 | 2 |
| darwin-x64 | critical | rows-3-auto | +21,4 % | +16,4 % | 7562,28 → 5083,73 | 3 |
| darwin-x64 | critical | shape-384x64x32 | +56,7 % | -5,9 % | 2715,60 → 2930,26 | 2 |
| darwin-x64 | critical | fft-997-complex | +1,5 % | +7,1 % | 1616,09 → 1667,28 | 5 |
| darwin-x64 | critical | fft-4096-complex | +49,0 % | -13,8 % | 5305,75 → 4575,72 | 2 |
| darwin-x64 | tails | shape-384x64x32 | +0,4 % | -6,5 % | 4640,23 → 4304,56 | 2 |
| darwin-x64 | tails | fft-997-complex | +5,5 % | +1,4 % | 3027,41 → 3151,57 | 3 |
| darwin-x64 | tails | fft-4096-complex | +4,7 % | +1,3 % | 3712,14 → 3194,08 | 3 |
| darwin-x64 | worker | repeat-large | +4,4 % | -14,5 % | 1173,18 → 1047,83 | 0 |
| darwin-x64 | worker | repeat-power | +5,6 % | -1,4 % | 820,85 → 912,05 | 2 |
| linux-arm64 | critical | rows-3-auto | +2,1 % | +2,4 % | 290,65 → 299,04 | 4 |
| linux-arm64 | critical | shape-384x64x32 | +1,3 % | -2,8 % | 304,79 → 291,48 | 0 |
| linux-arm64 | critical | shape-512x64x32 | +0,2 % | +0,2 % | 270,57 → 273,15 | 3 |
| linux-arm64 | critical | fft-997-complex | +5,1 % | -0,5 % | 267,67 → 264,69 | 2 |
| linux-arm64 | tails | shape-384x64x32 | +0,3 % | -0,9 % | 307,78 → 310,43 | 2 |
| linux-arm64 | worker | repeat-large | +46,7 % | -2,4 % | 683,26 → 664,18 | 2 |
| linux-arm64 | worker | variable-bands | +61,9 % | +28,5 % | 616,21 → 561,19 | 3 |
| linux-arm64 | worker | variable-columns055 | +13,9 % | -1,9 % | 847,02 → 495,01 | 2 |
| win32-x64 | critical | rows-3-auto | +6,9 % | +6,1 % | 240,80 → 246,51 | 3 |
| win32-x64 | critical | shape-512x64x32 | +1,7 % | +2,8 % | 264,50 → 296,31 | 4 |
| win32-x64 | critical | fft-1025-real | +6,6 % | -2,4 % | 244,01 → 222,90 | 1 |
| win32-x64 | critical | fft-4096-complex | +2,7 % | +2,9 % | 284,60 → 255,80 | 4 |
| win32-x64 | tails | fft-997-complex | +0,4 % | -1,1 % | 245,10 → 249,70 | 2 |
| win32-x64 | tails | fft-1025-real | +0,4 % | -2,1 % | 266,70 → 263,50 | 0 |

## MAX · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.67 → 0.68 | Δ 0.68 → 0.69 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | rows-3-auto | +5,0 % | -0,1 % | 330,80 → 124,90 | 2 |
| wasm | critical | shape-512x64x32 | +83,6 % | +0,6 % | 127,30 → 86,70 | 3 |
| wasm | tails | fft-4096-complex | +6,8 % | -5,8 % | 410,80 → 1392,50 | 2 |
| wasm | worker | repeat-large | +1,6 % | -1,9 % | 4083,00 → 5314,00 | 1 |
| wasm | worker | variable-columns055 | +95,8 % | -2,4 % | 8540,00 → 6997,00 | 2 |
| linux-x64 | critical | shape-512x64x32 | +35,1 % | -9,6 % | 1818,88 → 1921,68 | 2 |
| linux-x64 | critical | fft-4096-complex | +15,3 % | +95,5 % | 2302,18 → 1418,97 | 3 |
| linux-x64 | tails | shape-384x64x32 | +16,1 % | -41,0 % | 1662,36 → 1769,00 | 2 |
| linux-x64 | tails | fft-997-complex | +8,4 % | -12,1 % | 930,05 → 849,34 | 2 |
| linux-x64 | worker | repeat-singular | +7,3 % | -1,9 % | 689,00 → 611,00 | 2 |
| darwin-arm64 | critical | shape-32x32x32 | +67,9 % | +30,5 % | 3981,92 → 18675,08 | 4 |
| darwin-arm64 | critical | rows-3-auto | +123,0 % | -4,7 % | 12985,21 → 4518,71 | 2 |
| darwin-arm64 | critical | fft-997-complex | +2,0 % | +28,0 % | 27680,42 → 11683,00 | 3 |
| darwin-arm64 | critical | fft-4096-complex | +121,9 % | -4,4 % | 11569,92 → 7606,29 | 2 |
| darwin-arm64 | tails | fft-997-complex | +19,4 % | -12,1 % | 22730,67 → 40104,88 | 2 |
| darwin-arm64 | tails | fft-1025-real | +6,7 % | +228,6 % | 44412,08 → 61704,00 | 4 |
| darwin-arm64 | worker | repeat-large | +2,1 % | -3,3 % | 1593,00 → 1308,00 | 2 |
| darwin-arm64 | worker | variable-primefft | +30,1 % | +8,9 % | 2405,00 → 5045,00 | 3 |
| darwin-arm64 | worker | variable-columns055 | +72,8 % | -22,7 % | 6618,00 → 4619,00 | 1 |
| darwin-x64 | critical | rows-3-auto | +89,9 % | -75,4 % | 125918,85 → 75977,83 | 1 |
| darwin-x64 | critical | fft-997-complex | +32,3 % | +17,2 % | 14519,01 → 28956,27 | 4 |
| darwin-x64 | critical | fft-1025-real | +80,1 % | +4,4 % | 43319,76 → 31040,42 | 3 |
| darwin-x64 | tails | shape-384x64x32 | +40,8 % | -23,7 % | 171406,77 → 133832,00 | 1 |
| darwin-x64 | tails | fft-4096-complex | +211,1 % | -53,0 % | 608643,65 → 285873,80 | 2 |
| darwin-x64 | worker | repeat-large | +0,6 % | +10,4 % | 3896,00 → 4703,00 | 4 |
| darwin-x64 | worker | repeat-singular | +8,5 % | -34,1 % | 70083,00 → 7730,00 | 1 |
| darwin-x64 | worker | variable-primefft | +19,1 % | -42,1 % | 7744,00 → 6045,00 | 1 |
| darwin-x64 | worker | variable-columns055 | +43,6 % | +10,5 % | 8609,00 → 9756,00 | 3 |
| linux-arm64 | critical | shape-256x256x256 | +78,1 % | +17,0 % | 1972,46 → 1400,50 | 3 |
| linux-arm64 | critical | shape-512x64x32 | +133,2 % | +27,0 % | 890,08 → 635,81 | 3 |
| linux-arm64 | critical | fft-4096-complex | +66,2 % | -28,7 % | 2079,90 → 1482,09 | 2 |
| linux-arm64 | tails | shape-384x64x32 | +8,4 % | +7,3 % | 1885,53 → 1680,80 | 3 |
| linux-arm64 | tails | fft-1025-real | +169,1 % | +19,8 % | 1205,93 → 1113,22 | 3 |
| linux-arm64 | tails | fft-4096-complex | +11,7 % | +52,5 % | 1512,94 → 2776,72 | 3 |
| linux-arm64 | worker | repeat-singular | +8,3 % | +0,1 % | 764,00 → 735,00 | 3 |
| linux-arm64 | worker | variable-bands | +499,4 % | -8,0 % | 4742,00 → 5056,00 | 2 |
| win32-x64 | critical | rows-3-auto | +42,1 % | +6,6 % | 628,20 → 1256,30 | 3 |
| win32-x64 | critical | fft-1025-real | +6,5 % | -27,0 % | 1922,00 → 783,00 | 2 |
| win32-x64 | critical | fft-4096-complex | +1,1 % | -8,7 % | 3774,10 → 2088,40 | 2 |
| win32-x64 | tails | shape-384x64x32 | +24,6 % | +17,4 % | 3125,20 → 4230,90 | 3 |
| win32-x64 | worker | repeat-singular | +1,5 % | +6,3 % | 634,00 → 533,00 | 3 |
