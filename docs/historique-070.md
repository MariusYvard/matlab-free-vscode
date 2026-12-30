# Régressions et historique · 0.70.0

Les 108 couples édition et scénario associent huit séries critiques, quatre séries longues et six séries worker par édition. Les appels explicitement instrumentés sont détaillés à part dans les [mesures](performances-070.md). Une variation est la médiane des cinq écarts relatifs mesurés sur la même machine. Une baisse après une hausse ne prouve pas le retour à la valeur de 0.68. Les deux campagnes historiques utilisent des machines différentes et les pourcentages ne sont pas cumulés.

## Évolution des hausses de la 0.69

| Quantile | Hausses 0.69 | Puis baisse | Puis égalité | Nouvelle hausse | Hausses dans les 5 paires des deux versions |
|---|---:|---:|---:|---:|---:|
| p50 | 24 | 18 | 1 | 5 | 0 |
| p90 | 26 | 23 | 1 | 2 | 0 |
| p95 | 28 | 17 | 1 | 10 | 0 |
| p99 | 32 | 22 | 0 | 10 | 0 |
| p999 | 47 | 22 | 0 | 25 | 0 |
| max | 43 | 26 | 0 | 17 | 0 |

## De la 0.55 à la 0.70

La [0.55](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-055.md) suivait 343 tests Rust, 173 Node portables et 176 par cible native. La [0.69](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-069.md) en comptait 651, 240 et 243. Le [bilan de qualification](version-070.md) distingue les réussites des contrôles ignorés et des mesures MATLAB. Ces volumes décrivent les suites de vérification. Ils ne mesurent pas la compatibilité générale. Aucun facteur de vitesse entre la 0.55 et la 0.70 n’est déduit de ces campagnes.

## P50 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.68 → 0.69 | Δ 0.69 → 0.70 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| linux-x64 | critical | shape-32x32x32 | +0,9 % | +0,4 % | 23,71 → 23,82 | 3 |
| linux-x64 | critical | rows-3-auto | +0,7 % | -0,7 % | 40,11 → 40,89 | 2 |
| linux-x64 | critical | shape-512x64x32 | +1,1 % | +0,8 % | 35,84 → 35,70 | 3 |
| linux-x64 | critical | fft-997-complex | +0,1 % | -6,0 % | 41,32 → 39,35 | 1 |
| linux-x64 | critical | fft-1025-real | +3,0 % | +3,1 % | 27,46 → 27,01 | 3 |
| linux-x64 | tails | fft-997-complex | +0,1 % | -5,4 % | 30,23 → 28,81 | 1 |
| darwin-arm64 | critical | shape-32x32x32 | +1,2 % | -1,0 % | 28,04 → 27,50 | 1 |
| darwin-arm64 | critical | rows-3-auto | +0,4 % | -0,9 % | 63,33 → 62,62 | 1 |
| darwin-arm64 | critical | shape-384x64x32 | +0,4 % | -0,7 % | 43,31 → 42,33 | 1 |
| darwin-arm64 | critical | fft-997-complex | +0,1 % | -8,5 % | 63,31 → 57,75 | 0 |
| darwin-arm64 | critical | fft-1025-real | +0,3 % | -21,5 % | 65,21 → 51,21 | 0 |
| darwin-arm64 | tails | shape-384x64x32 | +1,0 % | -1,2 % | 50,54 → 49,67 | 1 |
| darwin-arm64 | tails | fft-1025-real | +0,1 % | -27,3 % | 62,42 → 45,40 | 0 |
| darwin-x64 | critical | shape-32x32x32 | +0,7 % | -0,4 % | 209,33 → 208,49 | 0 |
| darwin-x64 | critical | rows-3-auto | +0,7 % | -0,7 % | 299,81 → 298,70 | 1 |
| darwin-x64 | critical | shape-256x256x256 | +0,9 % | -0,9 % | 345,67 → 340,86 | 1 |
| darwin-x64 | critical | shape-384x64x32 | +0,8 % | -0,5 % | 246,92 → 245,80 | 0 |
| darwin-x64 | critical | shape-512x64x32 | +0,1 % | -0,8 % | 264,21 → 264,78 | 1 |
| darwin-x64 | critical | fft-997-complex | +0,4 % | -1,4 % | 232,89 → 229,64 | 0 |
| darwin-x64 | tails | shape-384x64x32 | +0,2 % | +0,1 % | 226,42 → 226,64 | 3 |
| darwin-x64 | tails | fft-997-complex | +0,8 % | -1,0 % | 228,61 → 225,46 | 0 |
| linux-arm64 | critical | rows-3-auto | +0,1 % | -0,1 % | 93,57 → 93,72 | 2 |
| linux-arm64 | tails | shape-384x64x32 | +0,0 % | +0,4 % | 69,50 → 66,98 | 4 |
| win32-x64 | critical | shape-256x256x256 | +0,2 % | +0,0 % | 89,60 → 89,40 | 2 |

## P90 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.68 → 0.69 | Δ 0.69 → 0.70 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | tails | fft-1025-real | +0,8 % | +0,0 % | 15,10 → 15,10 | 2 |
| wasm | worker | repeat-large | +0,1 % | -3,9 % | 69,00 → 65,00 | 0 |
| linux-x64 | critical | shape-32x32x32 | +0,3 % | +0,0 % | 34,85 → 35,41 | 3 |
| linux-x64 | critical | shape-512x64x32 | +0,6 % | -1,3 % | 47,46 → 46,22 | 2 |
| linux-x64 | critical | fft-997-complex | +0,1 % | -6,0 % | 45,27 → 41,80 | 1 |
| linux-x64 | critical | fft-1025-real | +1,6 % | -1,6 % | 40,67 → 41,91 | 2 |
| darwin-arm64 | critical | shape-32x32x32 | +2,9 % | -0,6 % | 46,92 → 46,79 | 1 |
| darwin-arm64 | critical | shape-256x256x256 | +0,2 % | -0,6 % | 217,97 → 211,83 | 2 |
| darwin-arm64 | critical | shape-384x64x32 | +1,3 % | -0,3 % | 110,09 → 106,46 | 1 |
| darwin-arm64 | critical | fft-997-complex | +0,3 % | -6,1 % | 110,23 → 107,96 | 0 |
| darwin-arm64 | tails | shape-384x64x32 | +0,1 % | -0,4 % | 123,83 → 120,59 | 1 |
| darwin-arm64 | tails | fft-997-complex | +0,3 % | -0,4 % | 109,17 → 109,88 | 2 |
| darwin-x64 | critical | shape-32x32x32 | +0,2 % | +0,9 % | 340,24 → 343,27 | 3 |
| darwin-x64 | critical | rows-3-auto | +1,4 % | -0,5 % | 533,73 → 520,39 | 0 |
| darwin-x64 | critical | shape-256x256x256 | +0,2 % | -0,1 % | 543,76 → 536,09 | 2 |
| darwin-x64 | critical | shape-512x64x32 | +0,1 % | -1,4 % | 429,45 → 437,32 | 2 |
| darwin-x64 | critical | fft-997-complex | +0,1 % | -0,5 % | 339,02 → 337,20 | 1 |
| darwin-x64 | critical | fft-1025-real | +0,2 % | -1,1 % | 359,48 → 356,21 | 1 |
| darwin-x64 | tails | shape-384x64x32 | +0,4 % | -0,3 % | 396,13 → 394,80 | 2 |
| darwin-x64 | tails | fft-997-complex | +0,1 % | -1,2 % | 358,30 → 354,10 | 0 |
| darwin-x64 | worker | repeat-power | +0,8 % | -0,4 % | 310,00 → 305,10 | 2 |
| win32-x64 | critical | shape-32x32x32 | +0,1 % | -0,5 % | 64,10 → 64,00 | 1 |
| win32-x64 | critical | shape-256x256x256 | +0,4 % | -0,5 % | 120,00 → 118,60 | 1 |
| win32-x64 | critical | shape-384x64x32 | +0,5 % | -0,9 % | 72,40 → 72,90 | 2 |
| win32-x64 | critical | shape-512x64x32 | +0,3 % | -0,3 % | 76,40 → 74,71 | 2 |
| win32-x64 | critical | fft-997-complex | +1,4 % | -3,7 % | 78,80 → 76,41 | 0 |

## P95 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.68 → 0.69 | Δ 0.69 → 0.70 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | fft-997-complex | +0,3 % | +0,6 % | 45,62 → 45,30 | 3 |
| linux-x64 | critical | shape-32x32x32 | +1,0 % | +0,7 % | 37,87 → 38,15 | 3 |
| linux-x64 | critical | shape-512x64x32 | +0,1 % | -1,8 % | 109,84 → 107,69 | 1 |
| linux-x64 | critical | fft-1025-real | +2,5 % | -0,9 % | 45,21 → 47,43 | 2 |
| linux-x64 | critical | fft-4096-complex | +12,3 % | -5,4 % | 43,81 → 44,62 | 2 |
| linux-x64 | tails | shape-384x64x32 | +0,4 % | +2,0 % | 54,93 → 64,00 | 4 |
| darwin-arm64 | critical | shape-32x32x32 | +1,2 % | -0,7 % | 63,10 → 62,75 | 1 |
| darwin-arm64 | critical | shape-384x64x32 | +1,6 % | -0,8 % | 142,30 → 142,09 | 1 |
| darwin-arm64 | critical | shape-512x64x32 | +0,7 % | +0,8 % | 166,01 → 168,84 | 3 |
| darwin-arm64 | critical | fft-997-complex | +3,0 % | -5,8 % | 158,64 → 149,41 | 0 |
| darwin-arm64 | tails | shape-384x64x32 | +0,8 % | +0,1 % | 157,42 → 151,96 | 3 |
| darwin-arm64 | tails | fft-997-complex | +0,9 % | -5,8 % | 166,63 → 156,29 | 0 |
| darwin-arm64 | tails | fft-1025-real | +0,9 % | -21,3 % | 123,63 → 98,76 | 0 |
| darwin-arm64 | worker | repeat-large | +3,6 % | +0,0 % | 85,00 → 85,05 | 2 |
| darwin-arm64 | worker | variable-columns055 | +1,5 % | -3,4 % | 352,00 → 340,05 | 1 |
| darwin-x64 | critical | shape-32x32x32 | +0,4 % | +4,3 % | 439,68 → 468,29 | 4 |
| darwin-x64 | critical | rows-3-auto | +1,0 % | -1,1 % | 782,90 → 774,32 | 2 |
| darwin-x64 | critical | shape-384x64x32 | +0,0 % | -1,4 % | 570,21 → 588,08 | 2 |
| darwin-x64 | critical | fft-997-complex | +1,1 % | -1,3 % | 402,28 → 388,18 | 2 |
| darwin-x64 | tails | fft-997-complex | +1,1 % | -1,7 % | 449,08 → 441,35 | 0 |
| darwin-x64 | worker | repeat-power | +0,7 % | -0,0 % | 334,00 → 335,20 | 1 |
| win32-x64 | critical | shape-256x256x256 | +0,8 % | +0,5 % | 145,41 → 140,03 | 3 |
| win32-x64 | critical | shape-384x64x32 | +0,1 % | +0,3 % | 84,31 → 88,31 | 3 |
| win32-x64 | critical | shape-512x64x32 | +0,5 % | +0,8 % | 100,91 → 101,71 | 3 |
| win32-x64 | critical | fft-997-complex | +1,2 % | -2,5 % | 88,21 → 86,00 | 1 |
| win32-x64 | critical | fft-1025-real | +0,2 % | -1,0 % | 85,00 → 83,02 | 0 |
| win32-x64 | worker | repeat-large | +1,0 % | +1,2 % | 78,05 → 81,00 | 3 |
| win32-x64 | worker | repeat-power | +3,9 % | -0,1 % | 70,00 → 69,05 | 2 |

## P99 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.68 → 0.69 | Δ 0.69 → 0.70 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-32x32x32 | +0,0 % | +3,2 % | 26,80 → 26,60 | 3 |
| wasm | critical | shape-256x256x256 | +1,3 % | +2,0 % | 59,60 → 63,00 | 4 |
| wasm | tails | fft-1025-real | +1,6 % | -0,8 % | 35,00 → 35,20 | 2 |
| wasm | worker | repeat-large | +10,1 % | -6,9 % | 133,04 → 123,01 | 1 |
| wasm | worker | repeat-singular | +1,2 % | -3,3 % | 121,01 → 111,07 | 0 |
| linux-x64 | critical | rows-3-auto | +0,4 % | +4,0 % | 186,41 → 195,88 | 5 |
| linux-x64 | critical | shape-384x64x32 | +0,6 % | +1,1 % | 162,14 → 165,20 | 4 |
| linux-x64 | critical | fft-1025-real | +1,4 % | +1,6 % | 62,44 → 110,25 | 3 |
| linux-x64 | critical | fft-4096-complex | +132,7 % | -45,2 % | 112,80 → 104,43 | 1 |
| linux-x64 | worker | repeat-large | +4,0 % | -5,5 % | 64,01 → 67,02 | 1 |
| linux-x64 | worker | repeat-power | +0,3 % | -6,6 % | 54,01 → 57,01 | 2 |
| darwin-arm64 | critical | shape-32x32x32 | +6,2 % | -1,5 % | 125,40 → 132,01 | 1 |
| darwin-arm64 | critical | shape-384x64x32 | +7,5 % | +2,9 % | 223,76 → 245,31 | 3 |
| darwin-arm64 | critical | fft-997-complex | +3,2 % | -3,8 % | 221,23 → 212,84 | 1 |
| darwin-arm64 | critical | fft-1025-real | +0,1 % | -18,2 % | 220,90 → 182,17 | 0 |
| darwin-arm64 | tails | fft-997-complex | +1,9 % | -5,1 % | 250,59 → 252,54 | 1 |
| darwin-arm64 | tails | fft-1025-real | +0,9 % | -16,5 % | 214,59 → 171,42 | 0 |
| darwin-arm64 | worker | repeat-large | +0,0 % | +0,0 % | 123,04 → 123,00 | 3 |
| darwin-arm64 | worker | repeat-power | +2,0 % | -1,5 % | 163,04 → 151,01 | 2 |
| darwin-arm64 | worker | variable-primefft | +0,2 % | +4,2 % | 519,20 → 515,01 | 3 |
| darwin-arm64 | worker | variable-columns055 | +3,7 % | -2,6 % | 515,83 → 485,06 | 2 |
| darwin-x64 | worker | variable-primefft | +1,5 % | -3,4 % | 1641,18 → 1538,46 | 2 |
| linux-arm64 | critical | rows-3-auto | +2,3 % | +0,4 % | 229,24 → 235,88 | 5 |
| linux-arm64 | critical | shape-512x64x32 | +0,0 % | -0,2 % | 210,43 → 214,97 | 2 |
| linux-arm64 | critical | fft-997-complex | +0,1 % | -6,7 % | 120,93 → 112,79 | 2 |
| linux-arm64 | tails | fft-1025-real | +0,0 % | -18,2 % | 100,42 → 82,89 | 0 |
| linux-arm64 | worker | repeat-large | +4,7 % | -6,3 % | 127,02 → 118,10 | 2 |
| win32-x64 | critical | rows-3-auto | +0,2 % | -0,3 % | 208,10 → 203,70 | 1 |
| win32-x64 | critical | shape-384x64x32 | +0,6 % | +3,3 % | 174,70 → 182,51 | 3 |
| win32-x64 | critical | fft-997-complex | +0,7 % | -0,7 % | 132,40 → 127,40 | 2 |
| win32-x64 | critical | fft-1025-real | +6,0 % | -1,1 % | 125,61 → 130,90 | 2 |
| win32-x64 | worker | repeat-large | +4,6 % | -0,1 % | 113,02 → 118,05 | 2 |

## P999 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.68 → 0.69 | Δ 0.69 → 0.70 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-32x32x32 | +11,9 % | +5,5 % | 135,12 → 114,22 | 4 |
| wasm | critical | shape-256x256x256 | +8,5 % | +4,1 % | 76,70 → 96,30 | 4 |
| wasm | critical | shape-512x64x32 | +1,3 % | -12,4 % | 46,70 → 46,41 | 2 |
| wasm | critical | fft-997-complex | +1,9 % | +1,2 % | 91,10 → 92,40 | 3 |
| wasm | critical | fft-1025-real | +1,6 % | +2,3 % | 62,10 → 63,30 | 4 |
| wasm | tails | fft-1025-real | +1,3 % | -1,1 % | 61,90 → 62,90 | 2 |
| wasm | worker | repeat-singular | +7,3 % | +4,1 % | 451,40 → 503,11 | 3 |
| wasm | worker | variable-bands | +75,2 % | -32,7 % | 4833,83 → 2721,14 | 1 |
| wasm | worker | variable-primefft | +1,8 % | -32,3 % | 2238,26 → 1724,62 | 2 |
| linux-x64 | critical | rows-3-auto | +8,2 % | +10,0 % | 297,46 → 290,01 | 4 |
| linux-x64 | critical | fft-1025-real | +5,8 % | -1,1 % | 162,25 → 256,75 | 2 |
| linux-x64 | critical | fft-4096-complex | +27,7 % | -56,0 % | 266,98 → 299,52 | 2 |
| linux-x64 | tails | shape-384x64x32 | +2,2 % | -2,6 % | 284,35 → 277,03 | 1 |
| linux-x64 | tails | fft-997-complex | +1,8 % | +1,2 % | 263,28 → 269,77 | 3 |
| linux-x64 | tails | fft-1025-real | +0,0 % | +3,3 % | 261,46 → 241,94 | 3 |
| linux-x64 | worker | repeat-large | +0,8 % | -10,6 % | 563,15 → 482,78 | 1 |
| linux-x64 | worker | variable-bands | +11,2 % | -8,2 % | 619,08 → 426,09 | 1 |
| darwin-arm64 | critical | shape-512x64x32 | +13,5 % | +14,3 % | 936,73 → 1183,81 | 3 |
| darwin-arm64 | critical | fft-997-complex | +3,8 % | +7,4 % | 386,29 → 382,77 | 4 |
| darwin-arm64 | critical | fft-1025-real | +29,1 % | -31,0 % | 580,75 → 386,30 | 1 |
| darwin-arm64 | critical | fft-4096-complex | +24,7 % | +5,9 % | 926,62 → 1130,52 | 3 |
| darwin-arm64 | tails | fft-997-complex | +16,7 % | +5,1 % | 776,39 → 1049,73 | 3 |
| darwin-arm64 | worker | repeat-large | +20,3 % | +48,9 % | 527,76 → 568,80 | 3 |
| darwin-arm64 | worker | repeat-power | +30,5 % | -8,6 % | 443,03 → 428,24 | 1 |
| darwin-arm64 | worker | variable-primefft | +28,0 % | -22,5 % | 1380,00 → 1149,83 | 2 |
| darwin-x64 | critical | rows-3-auto | +16,4 % | +20,1 % | 14280,69 → 12274,93 | 3 |
| darwin-x64 | critical | shape-512x64x32 | +14,3 % | -9,6 % | 6972,41 → 6302,14 | 1 |
| darwin-x64 | critical | fft-997-complex | +7,1 % | +15,2 % | 5659,61 → 6518,05 | 3 |
| darwin-x64 | tails | fft-997-complex | +1,4 % | -8,8 % | 4733,38 → 3572,66 | 2 |
| darwin-x64 | tails | fft-4096-complex | +1,3 % | -7,2 % | 5186,67 → 4007,84 | 2 |
| linux-arm64 | critical | shape-32x32x32 | +5,3 % | +4,6 % | 245,80 → 257,18 | 3 |
| linux-arm64 | critical | rows-3-auto | +2,4 % | +3,3 % | 275,17 → 284,24 | 4 |
| linux-arm64 | critical | shape-512x64x32 | +0,2 % | +0,4 % | 243,35 → 244,35 | 3 |
| linux-arm64 | critical | fft-1025-real | +0,5 % | -4,7 % | 288,11 → 230,23 | 0 |
| linux-arm64 | critical | fft-4096-complex | +0,6 % | +178,1 % | 117,13 → 318,62 | 5 |
| linux-arm64 | tails | fft-1025-real | +0,8 % | -0,5 % | 283,99 → 285,31 | 2 |
| linux-arm64 | tails | fft-4096-complex | +0,3 % | +2,5 % | 302,59 → 295,77 | 3 |
| linux-arm64 | worker | repeat-singular | +2,8 % | +4,8 % | 416,20 → 429,22 | 3 |
| linux-arm64 | worker | variable-bands | +28,5 % | -10,7 % | 786,61 → 560,31 | 1 |
| win32-x64 | critical | shape-32x32x32 | +1,2 % | +1,5 % | 236,11 → 236,11 | 3 |
| win32-x64 | critical | rows-3-auto | +6,1 % | +1,8 % | 246,11 → 254,10 | 4 |
| win32-x64 | critical | shape-256x256x256 | +4,7 % | -4,9 % | 254,41 → 257,51 | 1 |
| win32-x64 | critical | shape-384x64x32 | +0,1 % | +5,0 % | 245,61 → 252,41 | 4 |
| win32-x64 | critical | shape-512x64x32 | +2,8 % | +5,6 % | 219,40 → 238,30 | 4 |
| win32-x64 | critical | fft-4096-complex | +2,9 % | -9,9 % | 287,71 → 259,12 | 2 |
| win32-x64 | tails | fft-4096-complex | +2,9 % | -2,6 % | 262,20 → 264,00 | 2 |
| win32-x64 | worker | repeat-singular | +7,0 % | -1,7 % | 371,21 → 363,10 | 2 |

## MAX · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.68 → 0.69 | Δ 0.69 → 0.70 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| wasm | critical | shape-256x256x256 | +8,4 % | -14,8 % | 178,20 → 278,00 | 2 |
| wasm | critical | shape-384x64x32 | +14,1 % | -31,8 % | 316,70 → 115,90 | 2 |
| wasm | critical | shape-512x64x32 | +0,6 % | -12,6 % | 132,50 → 124,20 | 1 |
| wasm | worker | variable-bands | +80,0 % | -33,6 % | 7776,00 → 6631,00 | 1 |
| linux-x64 | critical | shape-32x32x32 | +20,9 % | -49,3 % | 2764,75 → 1139,38 | 1 |
| linux-x64 | critical | rows-3-auto | +20,5 % | +95,4 % | 622,54 → 1610,94 | 4 |
| linux-x64 | critical | shape-256x256x256 | +3,7 % | -49,9 % | 6369,12 → 2965,06 | 1 |
| linux-x64 | critical | fft-1025-real | +29,7 % | +4,0 % | 959,29 → 1078,13 | 3 |
| linux-x64 | critical | fft-4096-complex | +95,5 % | -58,7 % | 3105,07 → 1463,41 | 0 |
| linux-x64 | tails | fft-1025-real | +56,7 % | -3,6 % | 913,67 → 897,97 | 2 |
| linux-x64 | worker | variable-bands | +228,1 % | +325,0 % | 4646,00 → 11230,00 | 4 |
| darwin-arm64 | critical | shape-32x32x32 | +30,5 % | +7,9 % | 28814,92 → 11377,92 | 3 |
| darwin-arm64 | critical | shape-384x64x32 | +2,3 % | +143,4 % | 6159,29 → 13621,62 | 4 |
| darwin-arm64 | critical | shape-512x64x32 | +131,0 % | -30,8 % | 6460,12 → 5176,33 | 2 |
| darwin-arm64 | critical | fft-997-complex | +28,0 % | -5,0 % | 2779,46 → 6119,00 | 1 |
| darwin-arm64 | critical | fft-1025-real | +14,7 % | -35,2 % | 21519,08 → 17964,75 | 2 |
| darwin-arm64 | tails | fft-1025-real | +228,6 % | -5,8 % | 6092,75 → 4719,92 | 2 |
| darwin-arm64 | tails | fft-4096-complex | +9,0 % | +26,7 % | 10902,79 → 7094,75 | 3 |
| darwin-arm64 | worker | variable-primefft | +8,9 % | -22,2 % | 3431,00 → 2632,00 | 1 |
| darwin-x64 | critical | shape-256x256x256 | +43,1 % | -64,7 % | 216211,57 → 141424,39 | 1 |
| darwin-x64 | critical | shape-512x64x32 | +7,1 % | -29,0 % | 129050,36 → 25804,34 | 2 |
| darwin-x64 | critical | fft-997-complex | +17,2 % | +4,4 % | 106468,09 → 44670,10 | 3 |
| darwin-x64 | critical | fft-1025-real | +4,4 % | -5,2 % | 132388,64 → 125440,03 | 2 |
| darwin-x64 | worker | repeat-large | +10,4 % | -6,2 % | 146455,00 → 6007,00 | 1 |
| darwin-x64 | worker | repeat-power | +2,8 % | +5,4 % | 7521,00 → 5774,00 | 3 |
| darwin-x64 | worker | variable-columns055 | +10,5 % | +37,6 % | 7560,00 → 3718,00 | 3 |
| linux-arm64 | critical | shape-32x32x32 | +18,3 % | +20,4 % | 1565,98 → 2313,21 | 4 |
| linux-arm64 | critical | shape-256x256x256 | +17,0 % | -12,5 % | 2205,98 → 2882,51 | 2 |
| linux-arm64 | critical | shape-512x64x32 | +27,0 % | -15,7 % | 1058,60 → 617,42 | 2 |
| linux-arm64 | critical | fft-1025-real | +1,7 % | -14,4 % | 552,10 → 698,73 | 2 |
| linux-arm64 | tails | shape-384x64x32 | +7,3 % | +6,0 % | 2359,18 → 3155,32 | 3 |
| linux-arm64 | tails | fft-1025-real | +19,8 % | -47,3 % | 1086,67 → 876,62 | 0 |
| linux-arm64 | tails | fft-4096-complex | +52,5 % | -56,6 % | 2120,68 → 2139,40 | 2 |
| linux-arm64 | worker | repeat-power | +0,3 % | +2,9 % | 750,00 → 1394,00 | 4 |
| linux-arm64 | worker | repeat-singular | +0,1 % | +6,2 % | 724,00 → 785,00 | 3 |
| win32-x64 | critical | shape-32x32x32 | +23,9 % | -4,3 % | 815,50 → 412,70 | 2 |
| win32-x64 | critical | rows-3-auto | +6,6 % | +4,1 % | 938,80 → 1729,60 | 3 |
| win32-x64 | critical | shape-256x256x256 | +13,2 % | -34,9 % | 1171,00 → 461,90 | 1 |
| win32-x64 | critical | shape-384x64x32 | +33,9 % | +19,0 % | 413,40 → 489,20 | 4 |
| win32-x64 | tails | shape-384x64x32 | +17,4 % | -19,1 % | 1167,10 → 1069,80 | 2 |
| win32-x64 | worker | repeat-large | +0,3 % | -0,4 % | 2314,00 → 2049,00 | 2 |
| win32-x64 | worker | repeat-singular | +6,3 % | +10,5 % | 594,00 → 719,00 | 3 |
| win32-x64 | worker | variable-bands | +286,2 % | +16,0 % | 3285,00 → 6734,00 | 5 |
