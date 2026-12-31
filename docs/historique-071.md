# Régressions et historique · 0.71.0

Les 108 couples édition et scénario associent huit séries critiques, quatre séries longues et six séries worker par édition. Les appels explicitement instrumentés sont détaillés à part dans les [mesures](performances-071.md). Une variation est la médiane des cinq écarts relatifs mesurés sur la même machine. Une baisse après une hausse ne prouve pas le retour à la valeur de 0.69. Les deux campagnes historiques utilisent des machines différentes et les pourcentages ne sont pas cumulés.

## Évolution des hausses de la 0.70

| Quantile | Hausses 0.70 | Puis baisse | Puis égalité | Nouvelle hausse | Hausses dans les 5 paires des deux versions |
|---|---:|---:|---:|---:|---:|
| p50 | 26 | 4 | 3 | 19 | 0 |
| p90 | 28 | 7 | 3 | 18 | 0 |
| p95 | 40 | 13 | 3 | 24 | 0 |
| p99 | 36 | 22 | 0 | 14 | 0 |
| p999 | 55 | 24 | 0 | 31 | 0 |
| max | 49 | 31 | 0 | 18 | 1 |

## De la 0.55 à la 0.71

La [0.55](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-055.md) suivait 343 tests Rust, 173 Node portables et 176 par cible native. La [0.70](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-070.md) en comptait 699, 243 et 246. Le [bilan de qualification](version-071.md) distingue les réussites des contrôles ignorés et des mesures MATLAB. Ces volumes décrivent les suites de vérification. Ils ne mesurent pas la compatibilité générale. Aucun facteur de vitesse entre la 0.55 et la 0.71 n’est déduit de ces campagnes.

## P50 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.69 → 0.70 | Δ 0.70 → 0.71 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-32x32x32 | +1,8 % | +0,0 % | 5,40 → 5,40 | 2 |
| wasm | critical | rows-3-auto | +1,2 % | +0,4 % | 16,90 → 16,90 | 3 |
| wasm | critical | shape-256x256x256 | +0,4 % | +0,0 % | 24,50 → 24,60 | 2 |
| wasm | critical | shape-384x64x32 | +1,6 % | +2,1 % | 6,40 → 6,60 | 3 |
| wasm | critical | fft-997-complex | +0,7 % | +2,4 % | 26,20 → 26,90 | 5 |
| wasm | tails | shape-384x64x32 | +1,5 % | +1,0 % | 6,80 → 6,90 | 3 |
| wasm | tails | fft-997-complex | +2,9 % | +0,0 % | 25,20 → 25,10 | 2 |
| wasm | tails | fft-4096-complex | +0,7 % | +1,4 % | 10,90 → 10,90 | 3 |
| linux-x64 | critical | shape-32x32x32 | +0,4 % | +0,7 % | 33,16 → 33,46 | 3 |
| linux-x64 | critical | shape-384x64x32 | +0,8 % | +0,1 % | 35,22 → 35,19 | 3 |
| linux-x64 | critical | shape-512x64x32 | +0,8 % | +0,7 % | 36,43 → 36,96 | 4 |
| linux-x64 | critical | fft-1025-real | +3,1 % | -0,9 % | 37,58 → 37,58 | 2 |
| linux-x64 | critical | fft-4096-complex | +1,8 % | +4,2 % | 35,53 → 37,64 | 4 |
| linux-x64 | tails | shape-384x64x32 | +0,6 % | -1,3 % | 35,56 → 34,98 | 0 |
| darwin-x64 | tails | shape-384x64x32 | +0,1 % | +0,8 % | 205,60 → 207,23 | 4 |
| darwin-x64 | worker | repeat-large | +0,5 % | -0,6 % | 197,00 → 192,00 | 1 |
| darwin-x64 | worker | repeat-singular | +0,2 % | +1,1 % | 199,00 → 200,00 | 4 |
| linux-arm64 | critical | shape-32x32x32 | +1,2 % | -0,8 % | 47,29 → 46,85 | 2 |
| linux-arm64 | critical | shape-256x256x256 | +0,7 % | +0,3 % | 113,24 → 113,72 | 3 |
| linux-arm64 | critical | shape-384x64x32 | +0,5 % | +1,9 % | 65,56 → 65,60 | 4 |
| linux-arm64 | critical | fft-4096-complex | +0,5 % | +1,5 % | 70,39 → 70,56 | 4 |
| linux-arm64 | tails | shape-384x64x32 | +0,4 % | +1,6 % | 66,74 → 68,41 | 4 |
| win32-x64 | critical | shape-32x32x32 | +0,2 % | +0,5 % | 51,40 → 51,50 | 4 |
| win32-x64 | critical | rows-3-auto | +0,2 % | +0,3 % | 46,90 → 46,60 | 3 |
| win32-x64 | critical | shape-384x64x32 | +0,2 % | +0,4 % | 37,30 → 37,30 | 4 |
| win32-x64 | critical | shape-512x64x32 | +0,2 % | +0,5 % | 38,00 → 38,00 | 4 |

## P90 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.69 → 0.70 | Δ 0.70 → 0.71 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-32x32x32 | +1,4 % | +2,0 % | 8,40 → 8,40 | 4 |
| wasm | critical | rows-3-auto | +0,7 % | +1,3 % | 22,20 → 22,20 | 4 |
| wasm | critical | shape-384x64x32 | +1,1 % | +0,0 % | 8,90 → 8,80 | 2 |
| wasm | critical | shape-512x64x32 | +1,1 % | +1,4 % | 9,40 → 9,50 | 4 |
| wasm | critical | fft-997-complex | +1,6 % | +2,8 % | 28,60 → 29,40 | 5 |
| wasm | critical | fft-1025-real | +0,8 % | -2,5 % | 13,80 → 13,30 | 1 |
| wasm | critical | fft-4096-complex | +0,8 % | +1,0 % | 13,70 → 13,71 | 4 |
| wasm | tails | shape-384x64x32 | +1,2 % | +1,7 % | 11,90 → 12,60 | 4 |
| wasm | tails | fft-997-complex | +2,8 % | +0,3 % | 27,20 → 27,10 | 3 |
| wasm | tails | fft-4096-complex | +0,6 % | +1,0 % | 13,20 → 13,30 | 5 |
| wasm | worker | variable-bands | +0,5 % | -1,0 % | 188,10 → 174,00 | 0 |
| linux-x64 | critical | shape-32x32x32 | +0,0 % | +1,5 % | 35,43 → 36,38 | 4 |
| linux-x64 | critical | shape-384x64x32 | +0,8 % | +0,8 % | 43,96 → 43,62 | 3 |
| linux-x64 | tails | shape-384x64x32 | +0,7 % | -1,5 % | 48,99 → 44,52 | 0 |
| linux-x64 | worker | repeat-singular | +2,7 % | +0,0 % | 42,00 → 42,00 | 2 |
| darwin-arm64 | tails | fft-4096-complex | +0,2 % | +1,2 % | 142,71 → 146,96 | 4 |
| darwin-arm64 | worker | repeat-power | +2,2 % | -1,1 % | 75,00 → 72,00 | 1 |
| darwin-x64 | critical | shape-32x32x32 | +0,9 % | +0,8 % | 235,34 → 237,29 | 3 |
| darwin-x64 | worker | repeat-large | +0,0 % | +0,6 % | 295,20 → 297,00 | 4 |
| darwin-x64 | worker | repeat-singular | +0,6 % | -1,0 % | 262,10 → 265,00 | 2 |
| linux-arm64 | critical | shape-32x32x32 | +0,0 % | -0,5 % | 54,74 → 54,15 | 2 |
| linux-arm64 | critical | shape-256x256x256 | +0,9 % | +0,2 % | 128,69 → 130,03 | 4 |
| linux-arm64 | critical | shape-512x64x32 | +0,1 % | +1,3 % | 87,21 → 88,78 | 3 |
| linux-arm64 | critical | fft-4096-complex | +0,3 % | +0,7 % | 85,23 → 81,33 | 3 |
| linux-arm64 | tails | fft-4096-complex | +0,6 % | +0,1 % | 80,44 → 79,82 | 3 |
| win32-x64 | critical | rows-3-auto | +1,1 % | +0,7 % | 73,32 → 73,20 | 4 |
| win32-x64 | worker | repeat-singular | +1,3 % | +0,0 % | 38,00 → 38,00 | 1 |
| win32-x64 | worker | variable-primefft | +0,0 % | -1,9 % | 162,00 → 159,00 | 0 |

## P95 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.69 → 0.70 | Δ 0.70 → 0.71 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-32x32x32 | +0,7 % | +0,4 % | 9,90 → 9,60 | 3 |
| wasm | critical | rows-3-auto | +0,4 % | +1,4 % | 25,90 → 25,70 | 3 |
| wasm | critical | shape-256x256x256 | +0,4 % | -0,0 % | 38,91 → 39,90 | 2 |
| wasm | critical | shape-384x64x32 | +1,7 % | -0,0 % | 10,10 → 10,01 | 2 |
| wasm | critical | shape-512x64x32 | +0,7 % | +1,3 % | 11,20 → 11,60 | 3 |
| wasm | critical | fft-997-complex | +0,6 % | +2,5 % | 34,20 → 34,10 | 4 |
| wasm | critical | fft-1025-real | +0,7 % | -2,4 % | 20,50 → 19,70 | 1 |
| wasm | critical | fft-4096-complex | +0,4 % | +2,7 % | 17,50 → 18,40 | 5 |
| wasm | tails | fft-997-complex | +3,8 % | +2,4 % | 31,70 → 31,70 | 3 |
| wasm | tails | fft-1025-real | +0,6 % | -1,6 % | 15,20 → 15,00 | 0 |
| wasm | tails | fft-4096-complex | +0,5 % | +1,1 % | 15,50 → 15,80 | 4 |
| wasm | worker | repeat-singular | +1,3 % | +0,0 % | 48,05 → 45,00 | 2 |
| wasm | worker | variable-bands | +0,0 % | -2,1 % | 240,05 → 225,10 | 1 |
| wasm | worker | variable-columns055 | +0,7 % | +0,8 % | 156,00 → 151,00 | 3 |
| linux-x64 | critical | shape-32x32x32 | +0,7 % | +2,9 % | 40,52 → 42,11 | 4 |
| linux-x64 | critical | rows-3-auto | +0,8 % | +0,3 % | 100,33 → 101,06 | 3 |
| linux-x64 | critical | shape-256x256x256 | +1,1 % | -0,3 % | 120,08 → 116,10 | 2 |
| linux-x64 | tails | shape-384x64x32 | +2,0 % | -4,0 % | 72,30 → 70,62 | 0 |
| darwin-arm64 | critical | shape-512x64x32 | +0,8 % | +1,6 % | 187,75 → 203,13 | 5 |
| darwin-arm64 | tails | shape-384x64x32 | +0,1 % | +1,1 % | 175,80 → 178,30 | 4 |
| darwin-arm64 | tails | fft-4096-complex | +1,1 % | +0,2 % | 174,34 → 182,21 | 4 |
| darwin-arm64 | worker | repeat-power | +4,9 % | +1,9 % | 100,10 → 95,10 | 3 |
| darwin-arm64 | worker | variable-primefft | +0,4 % | -2,3 % | 441,10 → 430,10 | 1 |
| darwin-x64 | critical | shape-32x32x32 | +4,3 % | +0,2 % | 258,23 → 258,86 | 3 |
| darwin-x64 | critical | shape-256x256x256 | +1,1 % | -1,2 % | 506,99 → 510,41 | 2 |
| darwin-x64 | tails | shape-384x64x32 | +1,7 % | -0,2 % | 392,22 → 391,62 | 2 |
| darwin-x64 | worker | repeat-large | +0,7 % | +1,3 % | 321,00 → 325,05 | 3 |
| linux-arm64 | critical | shape-32x32x32 | +0,2 % | +0,1 % | 58,54 → 58,60 | 3 |
| linux-arm64 | critical | rows-3-auto | +0,0 % | +0,2 % | 178,27 → 178,61 | 3 |
| linux-arm64 | critical | shape-256x256x256 | +0,3 % | +0,8 % | 137,07 → 138,40 | 3 |
| linux-arm64 | critical | fft-4096-complex | +8,3 % | -0,2 % | 95,09 → 88,21 | 2 |
| linux-arm64 | tails | fft-4096-complex | +0,4 % | +0,0 % | 85,59 → 85,61 | 3 |
| linux-arm64 | worker | repeat-large | +1,4 % | -1,5 % | 65,00 → 66,00 | 2 |
| win32-x64 | critical | rows-3-auto | +1,0 % | +0,8 % | 119,22 → 120,11 | 5 |
| win32-x64 | critical | shape-256x256x256 | +0,5 % | -0,1 % | 151,31 → 100,30 | 2 |
| win32-x64 | critical | shape-384x64x32 | +0,3 % | +0,7 % | 63,20 → 62,60 | 3 |
| win32-x64 | critical | shape-512x64x32 | +0,8 % | +1,2 % | 101,41 → 100,91 | 3 |
| win32-x64 | worker | repeat-large | +1,2 % | +2,0 % | 51,00 → 52,00 | 3 |
| win32-x64 | worker | repeat-singular | +3,4 % | +0,0 % | 45,00 → 47,05 | 2 |
| win32-x64 | worker | variable-primefft | +3,1 % | -1,1 % | 199,20 → 189,15 | 1 |

## P99 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.69 → 0.70 | Δ 0.70 → 0.71 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-32x32x32 | +3,2 % | -0,7 % | 25,10 → 24,80 | 2 |
| wasm | critical | rows-3-auto | +2,6 % | +8,6 % | 37,30 → 40,32 | 5 |
| wasm | critical | shape-256x256x256 | +2,0 % | -2,5 % | 60,20 → 58,60 | 1 |
| wasm | tails | shape-384x64x32 | +1,5 % | +3,1 % | 22,70 → 23,40 | 5 |
| wasm | tails | fft-997-complex | +3,4 % | -0,2 % | 50,60 → 50,50 | 2 |
| linux-x64 | critical | rows-3-auto | +4,0 % | +0,4 % | 193,60 → 206,74 | 3 |
| linux-x64 | critical | shape-384x64x32 | +1,1 % | +2,9 % | 204,90 → 215,91 | 3 |
| linux-x64 | critical | fft-1025-real | +1,6 % | +2,3 % | 99,44 → 84,92 | 3 |
| linux-x64 | tails | shape-384x64x32 | +0,1 % | -0,7 % | 192,53 → 174,89 | 1 |
| linux-x64 | tails | fft-1025-real | +6,3 % | +0,6 % | 58,47 → 57,03 | 4 |
| darwin-arm64 | critical | shape-256x256x256 | +0,6 % | -0,3 % | 538,79 → 532,61 | 2 |
| darwin-arm64 | critical | shape-384x64x32 | +2,9 % | -1,1 % | 318,95 → 327,16 | 2 |
| darwin-arm64 | critical | shape-512x64x32 | +1,7 % | -0,3 % | 358,97 → 368,50 | 2 |
| darwin-arm64 | tails | fft-4096-complex | +1,5 % | -3,1 % | 337,00 → 334,34 | 2 |
| darwin-arm64 | worker | repeat-large | +0,0 % | +6,0 % | 150,04 → 159,02 | 4 |
| darwin-arm64 | worker | repeat-singular | +7,0 % | +3,0 % | 198,13 → 154,01 | 4 |
| darwin-arm64 | worker | variable-bands | +3,6 % | -6,8 % | 648,22 → 606,01 | 1 |
| darwin-arm64 | worker | variable-primefft | +4,2 % | -10,0 % | 663,24 → 597,05 | 1 |
| darwin-x64 | critical | rows-3-auto | +0,7 % | -1,3 % | 1497,40 → 1354,16 | 2 |
| darwin-x64 | critical | shape-256x256x256 | +2,0 % | +0,2 % | 1024,02 → 862,54 | 3 |
| darwin-x64 | critical | shape-512x64x32 | +1,7 % | -7,6 % | 1303,60 → 1497,42 | 2 |
| darwin-x64 | critical | fft-997-complex | +0,8 % | -3,6 % | 522,00 → 506,71 | 1 |
| darwin-x64 | tails | fft-4096-complex | +0,2 % | +1,5 % | 544,74 → 539,57 | 3 |
| darwin-x64 | worker | variable-columns055 | +0,8 % | -9,6 % | 2239,08 → 1967,90 | 1 |
| linux-arm64 | critical | shape-32x32x32 | +0,8 % | +0,1 % | 77,21 → 76,02 | 3 |
| linux-arm64 | critical | rows-3-auto | +0,4 % | -0,3 % | 235,56 → 233,58 | 1 |
| linux-arm64 | critical | shape-256x256x256 | +0,1 % | -0,5 % | 239,83 → 238,95 | 1 |
| linux-arm64 | critical | shape-384x64x32 | +0,2 % | +1,1 % | 232,68 → 239,07 | 5 |
| linux-arm64 | critical | fft-4096-complex | +155,9 % | +10,8 % | 141,05 → 117,06 | 3 |
| linux-arm64 | tails | fft-4096-complex | +2,4 % | +0,5 % | 236,25 → 112,10 | 3 |
| linux-arm64 | worker | repeat-singular | +6,9 % | -1,7 % | 114,00 → 112,03 | 2 |
| win32-x64 | critical | shape-32x32x32 | +1,3 % | -7,1 % | 90,00 → 81,50 | 1 |
| win32-x64 | critical | shape-384x64x32 | +3,3 % | -0,1 % | 189,81 → 187,10 | 1 |
| win32-x64 | critical | shape-512x64x32 | +2,1 % | -0,4 % | 155,00 → 157,10 | 2 |
| win32-x64 | worker | variable-bands | +4,1 % | -1,6 % | 255,08 → 251,03 | 2 |
| win32-x64 | worker | variable-primefft | +4,7 % | -1,0 % | 327,05 → 330,02 | 1 |

## P999 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.69 → 0.70 | Δ 0.70 → 0.71 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-32x32x32 | +5,5 % | +45,2 % | 77,91 → 171,08 | 4 |
| wasm | critical | shape-256x256x256 | +4,1 % | -5,0 % | 110,10 → 99,60 | 1 |
| wasm | critical | shape-384x64x32 | +2,3 % | +5,9 % | 49,10 → 53,30 | 4 |
| wasm | critical | fft-997-complex | +1,2 % | +16,5 % | 64,60 → 66,31 | 4 |
| wasm | critical | fft-1025-real | +2,3 % | +4,1 % | 47,60 → 58,40 | 3 |
| wasm | critical | fft-4096-complex | +2,9 % | -23,5 % | 65,90 → 48,30 | 2 |
| wasm | tails | shape-384x64x32 | +4,2 % | -1,9 % | 49,70 → 47,90 | 1 |
| wasm | tails | fft-997-complex | +3,0 % | -3,0 % | 81,60 → 71,80 | 2 |
| wasm | tails | fft-4096-complex | +0,6 % | -0,7 % | 67,10 → 68,20 | 2 |
| wasm | worker | repeat-singular | +4,1 % | +1,6 % | 628,28 → 458,40 | 3 |
| wasm | worker | variable-columns055 | +5,5 % | +91,1 % | 947,10 → 1695,86 | 4 |
| linux-x64 | critical | rows-3-auto | +10,0 % | -23,9 % | 301,96 → 308,95 | 2 |
| linux-x64 | critical | shape-384x64x32 | +3,9 % | +4,8 % | 301,87 → 306,42 | 4 |
| linux-x64 | tails | fft-997-complex | +1,2 % | -13,2 % | 315,59 → 252,81 | 0 |
| linux-x64 | tails | fft-1025-real | +3,3 % | +2,2 % | 239,71 → 278,48 | 3 |
| linux-x64 | worker | repeat-singular | +14,9 % | -2,8 % | 260,16 → 249,23 | 2 |
| linux-x64 | worker | variable-columns055 | +13,7 % | +19,7 % | 1135,95 → 668,47 | 3 |
| darwin-arm64 | critical | shape-32x32x32 | +1,5 % | +0,6 % | 830,03 → 788,00 | 3 |
| darwin-arm64 | critical | shape-256x256x256 | +42,6 % | +42,6 % | 1465,54 → 1944,73 | 3 |
| darwin-arm64 | critical | shape-512x64x32 | +14,3 % | +19,0 % | 1049,93 → 948,25 | 3 |
| darwin-arm64 | critical | fft-997-complex | +7,4 % | +9,6 % | 1220,69 → 925,16 | 3 |
| darwin-arm64 | critical | fft-4096-complex | +5,9 % | -21,2 % | 1512,71 → 1271,09 | 1 |
| darwin-arm64 | tails | fft-997-complex | +5,1 % | +10,8 % | 1023,73 → 1131,63 | 4 |
| darwin-arm64 | tails | fft-4096-complex | +9,4 % | +12,9 % | 1043,21 → 1000,61 | 3 |
| darwin-arm64 | worker | repeat-large | +48,9 % | +55,1 % | 517,65 → 779,33 | 5 |
| darwin-arm64 | worker | variable-bands | +14,3 % | -42,2 % | 1436,51 → 1415,34 | 1 |
| darwin-x64 | critical | rows-3-auto | +20,1 % | -24,4 % | 9908,52 → 4993,27 | 2 |
| darwin-x64 | critical | shape-256x256x256 | +15,2 % | -34,1 % | 6107,14 → 3152,35 | 1 |
| darwin-x64 | critical | fft-997-complex | +15,2 % | +1,8 % | 2947,31 → 2770,93 | 3 |
| darwin-x64 | critical | fft-4096-complex | +0,4 % | +0,1 % | 3929,35 → 3097,31 | 3 |
| darwin-x64 | tails | shape-384x64x32 | +30,1 % | -4,8 % | 7641,32 → 6124,06 | 2 |
| darwin-x64 | tails | fft-1025-real | +0,8 % | +16,5 % | 4397,93 → 5406,46 | 4 |
| darwin-x64 | worker | repeat-power | +6,8 % | +5,0 % | 891,28 → 549,88 | 3 |
| darwin-x64 | worker | variable-primefft | +0,3 % | -6,3 % | 1342,93 → 1122,08 | 2 |
| darwin-x64 | worker | variable-columns055 | +8,4 % | -37,3 % | 6955,75 → 2998,99 | 0 |
| linux-arm64 | critical | shape-32x32x32 | +4,6 % | +6,3 % | 251,94 → 257,48 | 4 |
| linux-arm64 | critical | rows-3-auto | +3,3 % | +0,5 % | 257,50 → 258,84 | 3 |
| linux-arm64 | critical | shape-256x256x256 | +1,6 % | +1,1 % | 273,17 → 272,97 | 3 |
| linux-arm64 | critical | shape-384x64x32 | +3,1 % | +3,3 % | 263,86 → 280,99 | 4 |
| linux-arm64 | critical | shape-512x64x32 | +0,4 % | +2,0 % | 284,77 → 290,36 | 3 |
| linux-arm64 | critical | fft-997-complex | +1,7 % | -1,8 % | 265,51 → 261,44 | 2 |
| linux-arm64 | critical | fft-4096-complex | +178,1 % | -1,3 % | 282,36 → 252,75 | 2 |
| linux-arm64 | tails | shape-384x64x32 | +0,7 % | +0,1 % | 276,66 → 280,25 | 3 |
| linux-arm64 | tails | fft-997-complex | +0,7 % | -0,4 % | 292,77 → 297,19 | 2 |
| linux-arm64 | tails | fft-4096-complex | +2,5 % | +0,6 % | 328,12 → 321,23 | 3 |
| linux-arm64 | worker | repeat-large | +22,9 % | -6,2 % | 649,08 → 621,34 | 2 |
| linux-arm64 | worker | repeat-power | +6,1 % | +6,8 % | 496,25 → 457,22 | 3 |
| linux-arm64 | worker | repeat-singular | +4,8 % | -7,1 % | 436,03 → 390,28 | 1 |
| win32-x64 | critical | shape-32x32x32 | +1,5 % | +0,5 % | 200,61 → 204,20 | 3 |
| win32-x64 | critical | rows-3-auto | +1,8 % | -5,9 % | 203,60 → 193,81 | 0 |
| win32-x64 | critical | shape-384x64x32 | +5,0 % | -1,2 % | 243,00 → 272,57 | 2 |
| win32-x64 | critical | shape-512x64x32 | +5,6 % | -1,1 % | 190,81 → 181,50 | 1 |
| win32-x64 | critical | fft-997-complex | +6,1 % | +4,5 % | 280,60 → 278,41 | 3 |
| win32-x64 | worker | repeat-power | +1,8 % | +3,1 % | 391,73 → 408,13 | 3 |
| win32-x64 | worker | variable-bands | +9,2 % | -1,2 % | 680,66 → 496,74 | 2 |

## MAX · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.69 → 0.70 | Δ 0.70 → 0.71 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-32x32x32 | +40,8 % | -9,9 % | 1376,30 → 2258,60 | 2 |
| wasm | critical | fft-1025-real | +56,5 % | +9,7 % | 200,50 → 121,20 | 3 |
| wasm | tails | shape-384x64x32 | +53,7 % | +170,4 % | 571,80 → 1476,00 | 4 |
| wasm | tails | fft-997-complex | +52,2 % | -14,2 % | 351,60 → 301,80 | 2 |
| wasm | tails | fft-4096-complex | +87,3 % | -6,2 % | 638,50 → 2623,20 | 2 |
| wasm | worker | repeat-power | +4,9 % | -4,2 % | 979,00 → 1144,00 | 2 |
| wasm | worker | repeat-singular | +1,1 % | -1,1 % | 904,00 → 924,00 | 2 |
| wasm | worker | variable-columns055 | +1,8 % | +189,4 % | 12353,00 → 15255,00 | 3 |
| linux-x64 | critical | rows-3-auto | +95,4 % | -30,0 % | 2834,19 → 1983,27 | 1 |
| linux-x64 | critical | fft-997-complex | +0,7 % | +26,4 % | 1261,97 → 1595,37 | 3 |
| linux-x64 | critical | fft-1025-real | +4,0 % | -32,2 % | 977,15 → 1316,68 | 2 |
| linux-x64 | tails | fft-4096-complex | +4,6 % | -4,9 % | 2369,92 → 2648,87 | 2 |
| linux-x64 | worker | repeat-power | +0,4 % | -4,7 % | 2314,00 → 688,00 | 2 |
| linux-x64 | worker | variable-bands | +325,0 % | -3,0 % | 6008,00 → 5961,00 | 2 |
| darwin-arm64 | critical | shape-32x32x32 | +7,9 % | -29,4 % | 12583,00 → 8754,75 | 2 |
| darwin-arm64 | critical | shape-256x256x256 | +359,6 % | -16,4 % | 6689,83 → 100071,33 | 2 |
| darwin-arm64 | critical | shape-384x64x32 | +143,4 % | +4,9 % | 18210,29 → 3732,54 | 3 |
| darwin-arm64 | tails | shape-384x64x32 | +23,7 % | -46,9 % | 31563,96 → 16758,67 | 2 |
| darwin-arm64 | tails | fft-997-complex | +50,1 % | -19,1 % | 29752,04 → 28824,54 | 2 |
| darwin-arm64 | tails | fft-4096-complex | +26,7 % | -63,6 % | 38889,50 → 6178,25 | 1 |
| darwin-arm64 | worker | repeat-large | +6,2 % | -3,5 % | 3166,00 → 2691,00 | 2 |
| darwin-arm64 | worker | variable-bands | +26,3 % | -63,4 % | 110898,00 → 5228,00 | 1 |
| darwin-x64 | critical | rows-3-auto | +19,4 % | +1,9 % | 124918,84 → 127297,90 | 3 |
| darwin-x64 | critical | shape-384x64x32 | +79,3 % | -27,6 % | 125638,23 → 124341,82 | 2 |
| darwin-x64 | critical | fft-997-complex | +4,4 % | +29,3 % | 43391,10 → 58646,71 | 4 |
| darwin-x64 | tails | fft-4096-complex | +7,7 % | +22,0 % | 31575,70 → 482407,64 | 3 |
| darwin-x64 | worker | repeat-power | +5,4 % | +4,8 % | 1414,00 → 3351,00 | 3 |
| darwin-x64 | worker | repeat-singular | +5,6 % | -1,8 % | 2261,00 → 1166,00 | 2 |
| darwin-x64 | worker | variable-bands | +34,7 % | -4,6 % | 196805,00 → 29485,00 | 2 |
| darwin-x64 | worker | variable-primefft | +11,8 % | -14,5 % | 3689,00 → 5491,00 | 2 |
| darwin-x64 | worker | variable-columns055 | +37,6 % | -40,1 % | 23318,00 → 5322,00 | 0 |
| linux-arm64 | critical | shape-32x32x32 | +20,4 % | +3,5 % | 1602,33 → 2651,90 | 3 |
| linux-arm64 | critical | rows-3-auto | +59,4 % | +40,2 % | 456,16 → 678,93 | 3 |
| linux-arm64 | critical | shape-384x64x32 | +1,2 % | +16,2 % | 433,52 → 620,01 | 4 |
| linux-arm64 | critical | fft-997-complex | +74,3 % | -13,2 % | 409,54 → 389,69 | 2 |
| linux-arm64 | critical | fft-4096-complex | +105,6 % | +82,1 % | 1531,12 → 1423,30 | 3 |
| linux-arm64 | tails | shape-384x64x32 | +6,0 % | -11,9 % | 1511,82 → 1462,26 | 1 |
| linux-arm64 | worker | repeat-large | +1,3 % | +0,1 % | 1958,00 → 1959,00 | 3 |
| linux-arm64 | worker | repeat-power | +2,9 % | -16,8 % | 1132,00 → 942,00 | 1 |
| linux-arm64 | worker | repeat-singular | +6,2 % | +0,5 % | 665,00 → 668,00 | 3 |
| win32-x64 | critical | rows-3-auto | +4,1 % | +12,9 % | 789,40 → 463,60 | 4 |
| win32-x64 | critical | shape-384x64x32 | +19,0 % | -7,1 % | 2230,70 → 1526,90 | 2 |
| win32-x64 | critical | shape-512x64x32 | +2,1 % | -14,8 % | 869,40 → 851,50 | 1 |
| win32-x64 | critical | fft-997-complex | +8,6 % | -4,4 % | 1165,70 → 1657,10 | 1 |
| win32-x64 | critical | fft-1025-real | +25,5 % | +11,7 % | 327,60 → 367,50 | 4 |
| win32-x64 | tails | fft-997-complex | +27,0 % | -44,5 % | 1144,10 → 1005,40 | 2 |
| win32-x64 | tails | fft-1025-real | +41,7 % | -38,4 % | 1818,40 → 722,70 | 2 |
| win32-x64 | worker | repeat-singular | +10,5 % | -1,8 % | 585,00 → 599,00 | 1 |
| win32-x64 | worker | variable-bands | +16,0 % | +434,9 % | 2340,00 → 8178,00 | 5 |

## Du premier témoin aux six éditions

Le scénario large répète le produit 256 × 256 via le worker. Le tableau donne les médianes de P50 / P95 en µs sur 1 000 requêtes par passage. Chaque ligne restitue une série de mesure datée de sa version. Les premiers témoins proviennent du même essai isolé de 0.56. Les lignes suivantes utilisent les séries GitHub des candidats. L’évolution des réponses réutilisées, du matériel, des runtimes et du protocole interdit de diviser directement deux lignes pour en déduire une accélération du noyau matriciel. Un tiret indique une mesure non retenue dans cette série.

| Version | Portable | Windows | Linux x64 | Linux ARM64 | macOS Intel | Apple Silicon | Séries par cible |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [0.55](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-056.json) | 293,0 / 584,1 | 235,0 / 518,0 | — | — | — | — | 3 |
| [0.56](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-056.json) | 63,0 / 170,1 | 38,0 / 141,1 | — | — | — | — | 3 |
| [0.57](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-057.json) | 46,0 / 66,0 | 47,0 / 74,0 | 27,0 / 56,0 | 54,0 / 75,0 | 163,0 / 246,1 | 24,0 / 92,0 | 3 |
| [0.58](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-058.json) | 56,0 / 88,0 | 58,0 / 96,0 | 43,0 / 69,0 | 54,0 / 75,0 | 210,0 / 302,1 | 32,0 / 101,0 | 3 |
| [0.59](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-059.json) | 58,0 / 95,0 | 62,0 / 90,0 | 29,0 / 45,0 | 55,0 / 76,0 | 238,0 / 440,1 | 24,0 / 111,0 | 3 |
| [0.60](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-060.json) | 54,0 / 88,0 | 58,0 / 92,0 | 33,0 / 47,0 | 54,0 / 73,0 | 210,0 / 310,1 | 23,0 / 89,0 | 3 |
| [0.61](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-061.json) | 26,0 / 43,0 | 25,0 / 41,0 | 39,0 / 56,0 | 23,0 / 29,0 | 199,0 / 289,0 | 29,0 / 106,0 | 3 |
| [0.62](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-062.json) | 49,0 / 73,0 | 51,0 / 94,0 | 34,0 / 45,0 | 48,0 / 64,0 | 177,5 / 259,1 | 23,0 / 76,0 | 3 |
| [0.63](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-063.json) | 40,0 / 73,0 | 40,0 / 70,0 | 36,0 / 46,0 | 54,0 / 72,0 | 226,0 / 297,0 | 25,0 / 43,0 | 3 |
| [0.64](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-064.json) | 40,0 / 87,1 | 39,0 / 72,0 | 31,0 / 45,0 | 53,0 / 70,0 | 283,0 / 382,1 | 26,0 / 94,0 | 3 |
| [0.65](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-065.json) | 55,0 / 86,0 | 56,0 / 89,0 | 37,0 / 49,0 | 54,0 / 72,0 | 222,0 / 306,0 | 28,0 / 58,0 | 3 |
| [0.66](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-066.json) | 56,0 / 87,0 | 57,0 / 89,0 | 22,0 / 42,0 | 23,0 / 29,0 | 181,0 / 327,0 | 28,0 / 80,1 | 5 |
| [0.67](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-067.json) | 52,0 / 87,0 | 52,0 / 78,0 | 37,0 / 55,0 | 52,0 / 65,0 | 201,5 / 279,0 | 30,0 / 90,0 | 5 |
| [0.68](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-068.json) | 52,0 / 76,0 | 50,0 / 75,0 | 31,0 / 44,0 | 54,0 / 72,0 | 210,0 / 315,1 | 30,0 / 101,0 | 5 |
| [0.69](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-069.json) | 54,0 / 88,0 | 53,0 / 89,0 | 38,0 / 55,0 | 52,0 / 69,0 | 196,0 / 287,0 | 31,0 / 57,0 | 5 |
| [0.70](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-070.json) | 50,0 / 79,0 | 49,0 / 81,0 | 22,0 / 45,0 | 50,0 / 67,0 | 213,0 / 315,1 | 29,0 / 85,0 | 5 |
| [0.71](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-071.json) | 31,0 / 52,0 | 30,0 / 52,0 | 36,0 / 47,1 | 50,0 / 66,0 | 192,0 / 325,1 | 30,0 / 97,0 | 5 |

### Les mêmes 108 couples depuis la 0.66

Baisses / égalités / hausses de la durée appariée face au témoin de chaque campagne. Le changement de version témoin est propre à chaque ligne. Les variations ne sont pas cumulées.

| Candidat | P50 | P90 | P95 | P99 | P99,9 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.66 | 57 / 15 / 36 | 59 / 7 / 42 | 62 / 5 / 41 | 66 / 0 / 42 | 59 / 0 / 49 | 65 / 0 / 43 |
| 0.67 | 49 / 18 / 41 | 59 / 10 / 39 | 59 / 2 / 47 | 62 / 0 / 46 | 55 / 0 / 53 | 58 / 0 / 50 |
| 0.68 | 48 / 20 / 40 | 56 / 13 / 39 | 57 / 2 / 49 | 62 / 0 / 46 | 60 / 0 / 48 | 67 / 0 / 41 |
| 0.69 | 67 / 17 / 24 | 76 / 6 / 26 | 75 / 5 / 28 | 76 / 0 / 32 | 61 / 0 / 47 | 65 / 0 / 43 |
| 0.70 | 59 / 23 / 26 | 73 / 7 / 28 | 64 / 4 / 40 | 71 / 1 / 36 | 53 / 0 / 55 | 59 / 0 / 49 |
| 0.71 | 40 / 19 / 49 | 48 / 10 / 50 | 49 / 7 / 52 | 60 / 0 / 48 | 50 / 0 / 58 | 55 / 0 / 53 |
