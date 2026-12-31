# Régressions et historique · 0.72.0

Les 108 couples édition et scénario associent huit séries critiques, quatre séries longues et six séries worker par édition. Les appels explicitement instrumentés sont détaillés à part dans les [mesures](performances-072.md). Une variation est la médiane des cinq écarts relatifs mesurés sur la même machine. Une baisse après une hausse ne prouve pas le retour à la valeur de 0.70. Les deux campagnes historiques utilisent des machines différentes et les pourcentages ne sont pas cumulés.

## Évolution des hausses de la 0.71

| Quantile | Hausses 0.71 | Puis baisse | Puis égalité | Nouvelle hausse | Hausses dans les 5 paires des deux versions |
|---|---:|---:|---:|---:|---:|
| p50 | 49 | 46 | 2 | 1 | 0 |
| p90 | 50 | 46 | 2 | 2 | 0 |
| p95 | 52 | 44 | 3 | 5 | 0 |
| p99 | 48 | 36 | 0 | 12 | 0 |
| p999 | 58 | 37 | 0 | 21 | 0 |
| max | 53 | 31 | 0 | 22 | 0 |

## De la 0.55 à la 0.72

La [0.55](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-055.md) suivait 343 tests Rust, 173 Node portables et 176 par cible native. La [0.71](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-071.md) en comptait 699, 243 et 246. Le [bilan de qualification](version-072.md) distingue les réussites des contrôles ignorés et des mesures MATLAB. Ces volumes décrivent les suites de vérification. Ils ne mesurent pas la compatibilité générale. Aucun facteur de vitesse entre la 0.55 et la 0.72 n’est déduit de ces campagnes.

## P50 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.70 → 0.71 | Δ 0.71 → 0.72 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| darwin-arm64 | critical | shape-32x32x32 | +1,8 % | -11,5 % | 33,79 → 28,17 | 0 |
| darwin-arm64 | critical | shape-256x256x256 | +1,4 % | -4,3 % | 113,85 → 109,83 | 0 |
| darwin-arm64 | critical | shape-512x64x32 | +0,8 % | -4,1 % | 54,73 → 52,31 | 0 |
| darwin-arm64 | critical | fft-4096-complex | +0,6 % | -5,3 % | 48,83 → 46,25 | 0 |
| darwin-arm64 | tails | shape-384x64x32 | +1,1 % | -4,1 % | 47,42 → 44,54 | 0 |
| darwin-arm64 | tails | fft-997-complex | +0,1 % | -2,9 % | 54,71 → 53,08 | 1 |
| darwin-arm64 | worker | repeat-large | +1,6 % | +0,0 % | 29,50 → 30,00 | 2 |
| darwin-x64 | critical | shape-32x32x32 | +0,2 % | -1,1 % | 156,33 → 154,93 | 0 |
| darwin-x64 | critical | shape-384x64x32 | +0,2 % | -1,6 % | 206,17 → 199,66 | 0 |
| darwin-x64 | critical | shape-512x64x32 | +0,3 % | -2,1 % | 203,45 → 197,73 | 0 |
| darwin-x64 | critical | fft-997-complex | +0,1 % | -1,7 % | 182,60 → 178,29 | 0 |
| darwin-x64 | tails | shape-384x64x32 | +0,8 % | -1,8 % | 174,28 → 171,28 | 0 |
| darwin-x64 | tails | fft-1025-real | +0,0 % | -1,6 % | 164,07 → 161,45 | 0 |
| darwin-x64 | worker | repeat-power | +1,1 % | -0,5 % | 183,00 → 187,00 | 2 |
| darwin-x64 | worker | repeat-singular | +1,1 % | +0,0 % | 207,00 → 207,00 | 2 |
| wasm | critical | rows-3-auto | +0,4 % | -8,9 % | 16,90 → 15,30 | 0 |
| wasm | critical | shape-384x64x32 | +2,1 % | -20,9 % | 6,50 → 5,30 | 0 |
| wasm | critical | fft-997-complex | +2,4 % | -8,3 % | 26,70 → 24,40 | 1 |
| wasm | critical | fft-4096-complex | +2,6 % | -15,8 % | 11,10 → 9,30 | 0 |
| wasm | tails | shape-384x64x32 | +1,0 % | -17,9 % | 7,10 → 5,90 | 0 |
| wasm | tails | fft-4096-complex | +1,4 % | -14,3 % | 10,90 → 9,10 | 0 |
| linux-x64 | critical | shape-32x32x32 | +0,7 % | +7,2 % | 40,36 → 41,04 | 3 |
| linux-x64 | critical | shape-384x64x32 | +0,1 % | -3,8 % | 44,61 → 44,52 | 1 |
| linux-x64 | critical | shape-512x64x32 | +0,7 % | -2,5 % | 46,30 → 44,85 | 0 |
| linux-x64 | critical | fft-997-complex | +0,7 % | -0,9 % | 53,27 → 52,76 | 2 |
| linux-x64 | critical | fft-4096-complex | +4,2 % | -3,3 % | 50,29 → 52,01 | 2 |
| linux-x64 | tails | fft-997-complex | +0,3 % | -2,5 % | 54,12 → 52,75 | 0 |
| linux-arm64 | critical | rows-3-auto | +1,2 % | -1,8 % | 91,07 → 88,07 | 1 |
| linux-arm64 | critical | shape-256x256x256 | +0,3 % | -2,1 % | 117,58 → 113,78 | 0 |
| linux-arm64 | critical | shape-384x64x32 | +1,9 % | -2,9 % | 63,69 → 62,74 | 0 |
| linux-arm64 | critical | shape-512x64x32 | +1,7 % | -3,6 % | 70,07 → 66,87 | 0 |
| linux-arm64 | critical | fft-1025-real | +0,3 % | -2,2 % | 55,78 → 54,88 | 0 |
| linux-arm64 | critical | fft-4096-complex | +1,5 % | -2,9 % | 66,32 → 66,04 | 1 |
| linux-arm64 | tails | shape-384x64x32 | +1,6 % | -2,7 % | 65,45 → 63,74 | 1 |
| linux-arm64 | tails | fft-997-complex | +0,3 % | -2,8 % | 75,31 → 72,99 | 0 |
| linux-arm64 | tails | fft-1025-real | +0,2 % | -2,4 % | 55,93 → 53,77 | 0 |
| linux-arm64 | tails | fft-4096-complex | +1,3 % | -2,8 % | 66,92 → 65,02 | 0 |
| linux-arm64 | worker | variable-columns055 | +0,5 % | -2,9 % | 219,00 → 216,00 | 0 |
| win32-x64 | critical | shape-32x32x32 | +0,5 % | -2,5 % | 36,00 → 35,10 | 0 |
| win32-x64 | critical | rows-3-auto | +0,3 % | -1,8 % | 66,10 → 64,80 | 0 |
| win32-x64 | critical | shape-384x64x32 | +0,4 % | -2,4 % | 37,80 → 37,10 | 0 |
| win32-x64 | critical | shape-512x64x32 | +0,5 % | -2,2 % | 39,20 → 38,40 | 0 |
| win32-x64 | critical | fft-997-complex | +0,6 % | -1,6 % | 44,00 → 43,90 | 1 |
| win32-x64 | critical | fft-1025-real | +0,6 % | -2,0 % | 40,30 → 39,30 | 0 |
| win32-x64 | critical | fft-4096-complex | +0,7 % | -0,3 % | 40,30 → 48,50 | 2 |
| win32-x64 | tails | shape-384x64x32 | +0,7 % | -2,2 % | 41,30 → 40,40 | 0 |
| win32-x64 | tails | fft-997-complex | +0,9 % | -3,3 % | 44,50 → 42,10 | 0 |
| win32-x64 | tails | fft-1025-real | +0,4 % | -2,0 % | 59,40 → 58,00 | 0 |
| win32-x64 | tails | fft-4096-complex | +0,9 % | -2,8 % | 61,10 → 59,40 | 1 |

## P90 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.70 → 0.71 | Δ 0.71 → 0.72 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| darwin-arm64 | critical | shape-32x32x32 | +0,8 % | -5,0 % | 57,00 → 54,58 | 0 |
| darwin-arm64 | critical | shape-512x64x32 | +2,5 % | -4,1 % | 133,04 → 128,22 | 1 |
| darwin-arm64 | critical | fft-4096-complex | +2,8 % | -4,3 % | 138,46 → 119,80 | 2 |
| darwin-arm64 | tails | shape-384x64x32 | +0,7 % | -4,2 % | 121,13 → 115,92 | 0 |
| darwin-arm64 | tails | fft-997-complex | +1,2 % | -1,1 % | 88,67 → 88,85 | 2 |
| darwin-arm64 | tails | fft-4096-complex | +1,2 % | +0,6 % | 115,08 → 116,80 | 3 |
| darwin-arm64 | worker | repeat-large | +0,2 % | +0,0 % | 74,10 → 74,00 | 2 |
| darwin-x64 | critical | shape-32x32x32 | +0,8 % | -1,0 % | 249,11 → 241,60 | 1 |
| darwin-x64 | tails | shape-384x64x32 | +0,5 % | -1,0 % | 293,26 → 287,60 | 0 |
| darwin-x64 | worker | repeat-large | +0,6 % | +2,4 % | 253,00 → 260,20 | 4 |
| darwin-x64 | worker | repeat-power | +0,4 % | -1,5 % | 265,10 → 260,10 | 1 |
| wasm | critical | shape-32x32x32 | +2,0 % | -20,2 % | 11,40 → 9,10 | 0 |
| wasm | critical | rows-3-auto | +1,3 % | -8,9 % | 22,80 → 20,60 | 0 |
| wasm | critical | shape-256x256x256 | +0,3 % | -3,8 % | 28,70 → 27,30 | 0 |
| wasm | critical | shape-512x64x32 | +1,4 % | -17,0 % | 9,60 → 8,00 | 0 |
| wasm | critical | fft-997-complex | +2,8 % | -7,5 % | 28,50 → 25,80 | 1 |
| wasm | critical | fft-4096-complex | +1,0 % | -15,3 % | 13,60 → 11,70 | 0 |
| wasm | tails | shape-384x64x32 | +1,7 % | -15,9 % | 12,40 → 10,70 | 0 |
| wasm | tails | fft-997-complex | +0,3 % | -8,7 % | 27,60 → 25,30 | 0 |
| wasm | tails | fft-4096-complex | +1,0 % | -13,7 % | 13,60 → 11,60 | 0 |
| wasm | worker | variable-columns055 | +0,5 % | -3,1 % | 140,00 → 135,00 | 0 |
| linux-x64 | critical | shape-32x32x32 | +1,5 % | -1,9 % | 58,23 → 56,58 | 1 |
| linux-x64 | critical | rows-3-auto | +0,0 % | -2,9 % | 82,60 → 80,16 | 1 |
| linux-x64 | critical | shape-384x64x32 | +0,8 % | -2,3 % | 63,10 → 62,01 | 0 |
| linux-x64 | critical | shape-512x64x32 | +0,9 % | -3,9 % | 65,01 → 62,50 | 0 |
| linux-x64 | critical | fft-997-complex | +1,3 % | -1,5 % | 71,84 → 70,34 | 2 |
| linux-x64 | critical | fft-4096-complex | +9,7 % | -4,1 % | 70,00 → 67,77 | 0 |
| linux-x64 | tails | fft-997-complex | +0,3 % | -2,7 % | 72,67 → 70,83 | 0 |
| linux-x64 | tails | fft-1025-real | +0,1 % | -2,3 % | 68,53 → 66,75 | 0 |
| linux-x64 | tails | fft-4096-complex | +0,4 % | -2,9 % | 70,01 → 66,55 | 0 |
| linux-arm64 | critical | rows-3-auto | +1,0 % | -3,0 % | 109,52 → 107,70 | 1 |
| linux-arm64 | critical | shape-256x256x256 | +0,2 % | -1,5 % | 134,52 → 130,55 | 0 |
| linux-arm64 | critical | shape-512x64x32 | +1,3 % | -3,9 % | 85,61 → 81,28 | 0 |
| linux-arm64 | critical | fft-4096-complex | +0,7 % | -2,9 % | 80,37 → 80,16 | 1 |
| linux-arm64 | tails | shape-384x64x32 | +0,3 % | -3,2 % | 78,63 → 75,48 | 0 |
| linux-arm64 | tails | fft-997-complex | +0,5 % | -2,6 % | 84,50 → 83,31 | 0 |
| linux-arm64 | tails | fft-1025-real | +0,8 % | -2,6 % | 63,40 → 61,60 | 0 |
| linux-arm64 | tails | fft-4096-complex | +0,1 % | -4,0 % | 78,78 → 77,35 | 0 |
| linux-arm64 | worker | repeat-singular | +1,8 % | +0,0 % | 53,00 → 52,10 | 0 |
| linux-arm64 | worker | variable-columns055 | +0,3 % | -2,5 % | 268,10 → 258,00 | 0 |
| win32-x64 | critical | shape-32x32x32 | +0,7 % | -3,0 % | 60,80 → 58,90 | 0 |
| win32-x64 | critical | rows-3-auto | +0,7 % | -1,4 % | 92,61 → 87,82 | 1 |
| win32-x64 | critical | shape-384x64x32 | +0,4 % | -1,1 % | 54,22 → 54,41 | 1 |
| win32-x64 | critical | shape-512x64x32 | +0,2 % | -1,7 % | 56,11 → 54,60 | 0 |
| win32-x64 | critical | fft-997-complex | +1,8 % | -2,1 % | 63,80 → 64,50 | 2 |
| win32-x64 | critical | fft-1025-real | +0,2 % | -1,7 % | 55,90 → 55,70 | 0 |
| win32-x64 | tails | shape-384x64x32 | +0,2 % | -2,5 % | 67,70 → 66,00 | 0 |
| win32-x64 | tails | fft-997-complex | +0,3 % | -2,8 % | 67,30 → 63,80 | 0 |
| win32-x64 | tails | fft-1025-real | +0,3 % | -1,6 % | 72,70 → 70,71 | 0 |
| win32-x64 | tails | fft-4096-complex | +0,4 % | -2,7 % | 70,60 → 68,70 | 1 |

## P95 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.70 → 0.71 | Δ 0.71 → 0.72 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| darwin-arm64 | critical | shape-256x256x256 | +1,4 % | -4,5 % | 288,61 → 273,83 | 1 |
| darwin-arm64 | critical | shape-512x64x32 | +1,6 % | -2,3 % | 153,04 → 149,92 | 0 |
| darwin-arm64 | critical | fft-1025-real | +0,5 % | -1,9 % | 133,63 → 135,79 | 1 |
| darwin-arm64 | critical | fft-4096-complex | +3,7 % | -4,4 % | 157,12 → 136,67 | 2 |
| darwin-arm64 | tails | shape-384x64x32 | +1,1 % | -2,9 % | 147,42 → 142,46 | 0 |
| darwin-arm64 | tails | fft-997-complex | +0,1 % | -2,8 % | 130,58 → 127,62 | 0 |
| darwin-arm64 | tails | fft-1025-real | +1,1 % | -4,1 % | 98,54 → 94,43 | 0 |
| darwin-arm64 | tails | fft-4096-complex | +0,2 % | +3,3 % | 138,67 → 144,38 | 3 |
| darwin-arm64 | worker | repeat-large | +2,3 % | +0,0 % | 89,05 → 89,00 | 2 |
| darwin-arm64 | worker | repeat-power | +1,9 % | -0,0 % | 80,00 → 79,10 | 2 |
| darwin-x64 | critical | shape-32x32x32 | +0,2 % | -3,8 % | 325,38 → 319,82 | 2 |
| darwin-x64 | critical | rows-3-auto | +0,8 % | +0,3 % | 449,58 → 444,90 | 3 |
| darwin-x64 | tails | fft-1025-real | +1,2 % | -1,6 % | 323,10 → 317,77 | 0 |
| darwin-x64 | worker | repeat-large | +1,3 % | +4,0 % | 276,05 → 287,05 | 4 |
| darwin-x64 | worker | repeat-power | +1,9 % | -1,3 % | 297,00 → 287,10 | 2 |
| wasm | critical | shape-32x32x32 | +0,4 % | -18,7 % | 15,20 → 12,40 | 0 |
| wasm | critical | rows-3-auto | +1,4 % | -8,8 % | 25,91 → 23,50 | 0 |
| wasm | critical | shape-512x64x32 | +1,3 % | -18,2 % | 11,90 → 9,70 | 0 |
| wasm | critical | fft-997-complex | +2,5 % | -7,6 % | 32,70 → 29,61 | 1 |
| wasm | critical | fft-4096-complex | +2,7 % | -12,9 % | 17,60 → 15,50 | 0 |
| wasm | tails | shape-384x64x32 | +2,3 % | -15,0 % | 13,90 → 12,10 | 0 |
| wasm | tails | fft-997-complex | +2,4 % | -9,9 % | 32,40 → 28,90 | 0 |
| wasm | tails | fft-4096-complex | +1,1 % | -12,4 % | 18,50 → 16,20 | 0 |
| wasm | worker | variable-columns055 | +0,8 % | -2,4 % | 155,00 → 148,00 | 0 |
| linux-x64 | critical | shape-32x32x32 | +2,9 % | -0,7 % | 61,93 → 60,74 | 1 |
| linux-x64 | critical | rows-3-auto | +0,3 % | -0,4 % | 161,97 → 170,09 | 2 |
| linux-x64 | critical | shape-512x64x32 | +2,3 % | -2,4 % | 79,67 → 77,67 | 0 |
| linux-x64 | critical | fft-997-complex | +0,6 % | +0,5 % | 75,05 → 74,39 | 3 |
| linux-x64 | critical | fft-4096-complex | +45,6 % | -15,2 % | 83,79 → 70,54 | 0 |
| linux-x64 | tails | fft-1025-real | +1,1 % | -2,2 % | 72,19 → 70,10 | 1 |
| linux-x64 | worker | repeat-large | +1,3 % | +0,0 % | 64,00 → 62,00 | 2 |
| linux-x64 | worker | repeat-singular | +2,3 % | -3,9 % | 66,00 → 62,00 | 1 |
| linux-arm64 | critical | shape-32x32x32 | +0,1 % | -2,9 % | 56,15 → 54,57 | 0 |
| linux-arm64 | critical | rows-3-auto | +0,2 % | +0,9 % | 124,46 → 126,11 | 3 |
| linux-arm64 | critical | shape-256x256x256 | +0,8 % | -1,3 % | 143,23 → 140,73 | 1 |
| linux-arm64 | critical | shape-384x64x32 | +1,7 % | -3,3 % | 86,36 → 83,08 | 0 |
| linux-arm64 | critical | shape-512x64x32 | +1,0 % | -3,0 % | 96,16 → 89,66 | 1 |
| linux-arm64 | critical | fft-1025-real | +0,2 % | -1,7 % | 69,29 → 68,09 | 0 |
| linux-arm64 | tails | shape-384x64x32 | +0,4 % | -3,6 % | 83,96 → 80,93 | 0 |
| linux-arm64 | tails | fft-997-complex | +0,5 % | -2,7 % | 89,14 → 88,55 | 0 |
| linux-arm64 | tails | fft-1025-real | +0,7 % | -2,6 % | 67,68 → 65,72 | 0 |
| linux-arm64 | tails | fft-4096-complex | +0,0 % | -5,6 % | 83,75 → 82,53 | 0 |
| win32-x64 | critical | rows-3-auto | +0,8 % | -0,4 % | 142,31 → 136,60 | 2 |
| win32-x64 | critical | shape-384x64x32 | +0,7 % | -1,2 % | 61,10 → 62,51 | 1 |
| win32-x64 | critical | shape-512x64x32 | +1,2 % | -0,1 % | 91,80 → 91,70 | 2 |
| win32-x64 | critical | fft-997-complex | +0,9 % | -2,0 % | 69,00 → 69,50 | 2 |
| win32-x64 | tails | shape-384x64x32 | +0,5 % | -1,7 % | 94,81 → 92,50 | 1 |
| win32-x64 | tails | fft-997-complex | +0,6 % | -3,3 % | 73,70 → 70,10 | 0 |
| win32-x64 | tails | fft-1025-real | +0,5 % | -1,8 % | 81,50 → 79,50 | 0 |
| win32-x64 | tails | fft-4096-complex | +0,7 % | -2,2 % | 80,30 → 79,80 | 1 |
| win32-x64 | worker | repeat-large | +2,0 % | -2,8 % | 69,00 → 67,05 | 2 |
| win32-x64 | worker | repeat-power | +1,2 % | +0,0 % | 56,05 → 53,00 | 2 |

## P99 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.70 → 0.71 | Δ 0.71 → 0.72 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| darwin-arm64 | critical | fft-997-complex | +1,2 % | -1,7 % | 253,67 → 238,73 | 2 |
| darwin-arm64 | critical | fft-4096-complex | +8,1 % | +2,5 % | 281,43 → 225,05 | 3 |
| darwin-arm64 | tails | shape-384x64x32 | +2,0 % | +2,7 % | 243,84 → 255,01 | 4 |
| darwin-arm64 | tails | fft-997-complex | +0,0 % | -4,1 % | 206,79 → 193,76 | 0 |
| darwin-arm64 | tails | fft-1025-real | +2,8 % | -1,1 % | 162,25 → 160,54 | 1 |
| darwin-arm64 | worker | repeat-large | +6,0 % | +7,6 % | 169,05 → 142,08 | 3 |
| darwin-arm64 | worker | repeat-singular | +3,0 % | -4,3 % | 142,08 → 149,10 | 2 |
| darwin-x64 | critical | shape-256x256x256 | +0,2 % | -3,8 % | 1491,73 → 1427,39 | 2 |
| darwin-x64 | critical | shape-384x64x32 | +11,1 % | -9,3 % | 1648,39 → 1704,42 | 1 |
| darwin-x64 | critical | fft-1025-real | +0,1 % | -2,1 % | 555,38 → 543,61 | 1 |
| darwin-x64 | critical | fft-4096-complex | +6,9 % | -2,7 % | 886,32 → 1035,13 | 2 |
| darwin-x64 | tails | fft-997-complex | +0,0 % | -6,4 % | 824,25 → 771,23 | 2 |
| darwin-x64 | tails | fft-4096-complex | +1,5 % | -4,3 % | 575,27 → 565,01 | 0 |
| darwin-x64 | worker | repeat-large | +1,1 % | +14,5 % | 374,09 → 468,08 | 4 |
| darwin-x64 | worker | repeat-power | +3,4 % | -0,8 % | 351,00 → 347,01 | 2 |
| darwin-x64 | worker | repeat-singular | +0,8 % | +9,8 % | 576,04 → 488,37 | 3 |
| darwin-x64 | worker | variable-bands | +1,0 % | -4,2 % | 1110,06 → 991,55 | 1 |
| wasm | critical | rows-3-auto | +8,6 % | -12,6 % | 42,80 → 37,30 | 1 |
| wasm | critical | shape-384x64x32 | +0,0 % | -19,1 % | 17,00 → 14,70 | 1 |
| wasm | critical | fft-997-complex | +1,8 % | -4,5 % | 53,90 → 51,50 | 1 |
| wasm | critical | fft-1025-real | +5,0 % | -4,8 % | 25,40 → 24,10 | 0 |
| wasm | critical | fft-4096-complex | +4,1 % | -7,9 % | 24,90 → 22,60 | 0 |
| wasm | tails | shape-384x64x32 | +3,1 % | -20,2 % | 25,80 → 20,60 | 0 |
| wasm | tails | fft-4096-complex | +0,7 % | -10,5 % | 27,90 → 24,90 | 0 |
| wasm | worker | repeat-large | +1,6 % | +3,8 % | 92,05 → 88,05 | 3 |
| linux-x64 | critical | shape-32x32x32 | +24,8 % | -0,2 % | 78,77 → 78,40 | 2 |
| linux-x64 | critical | rows-3-auto | +0,4 % | +0,6 % | 206,02 → 208,06 | 4 |
| linux-x64 | critical | shape-384x64x32 | +2,9 % | +0,7 % | 188,97 → 189,11 | 4 |
| linux-x64 | critical | shape-512x64x32 | +1,9 % | -0,8 % | 196,41 → 197,53 | 2 |
| linux-x64 | critical | fft-997-complex | +5,4 % | -2,2 % | 93,21 → 92,27 | 1 |
| linux-x64 | critical | fft-1025-real | +2,3 % | -0,8 % | 98,97 → 92,78 | 2 |
| linux-x64 | critical | fft-4096-complex | +26,4 % | -57,7 % | 201,11 → 84,40 | 0 |
| linux-x64 | tails | fft-1025-real | +0,6 % | -2,4 % | 90,98 → 87,95 | 0 |
| linux-x64 | worker | repeat-power | +1,7 % | +2,2 % | 82,01 → 84,02 | 3 |
| linux-x64 | worker | repeat-singular | +1,9 % | -9,6 % | 91,06 → 85,02 | 1 |
| linux-arm64 | critical | shape-32x32x32 | +0,1 % | -3,8 % | 66,69 → 64,18 | 0 |
| linux-arm64 | critical | shape-384x64x32 | +1,1 % | +0,0 % | 227,73 → 223,99 | 3 |
| linux-arm64 | critical | shape-512x64x32 | +0,2 % | -0,1 % | 229,40 → 232,48 | 2 |
| linux-arm64 | critical | fft-4096-complex | +10,8 % | -11,7 % | 102,67 → 101,26 | 2 |
| linux-arm64 | tails | shape-384x64x32 | +0,4 % | +0,4 % | 241,05 → 240,02 | 3 |
| linux-arm64 | tails | fft-997-complex | +0,4 % | -2,9 % | 104,20 → 103,62 | 0 |
| linux-arm64 | tails | fft-1025-real | +0,2 % | -3,2 % | 81,77 → 79,56 | 0 |
| linux-arm64 | tails | fft-4096-complex | +0,5 % | -66,1 % | 117,24 → 95,12 | 0 |
| linux-arm64 | worker | variable-primefft | +0,3 % | -4,7 % | 352,14 → 347,03 | 2 |
| win32-x64 | critical | rows-3-auto | +0,1 % | -1,8 % | 186,30 → 182,80 | 1 |
| win32-x64 | critical | fft-997-complex | +0,5 % | +1,5 % | 93,70 → 100,80 | 3 |
| win32-x64 | critical | fft-1025-real | +0,5 % | -2,4 % | 89,80 → 91,71 | 2 |
| win32-x64 | critical | fft-4096-complex | +13,3 % | -29,7 % | 181,80 → 114,40 | 1 |

## P999 · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.70 → 0.71 | Δ 0.71 → 0.72 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| darwin-arm64 | critical | shape-32x32x32 | +0,6 % | -15,7 % | 533,53 → 345,08 | 2 |
| darwin-arm64 | critical | shape-256x256x256 | +42,6 % | +6,0 % | 1046,57 → 1071,95 | 3 |
| darwin-arm64 | critical | shape-512x64x32 | +19,0 % | -15,3 % | 535,22 → 613,01 | 2 |
| darwin-arm64 | critical | fft-997-complex | +9,6 % | +6,1 % | 870,32 → 864,49 | 3 |
| darwin-arm64 | tails | shape-384x64x32 | +20,1 % | +4,8 % | 604,89 → 725,60 | 3 |
| darwin-arm64 | tails | fft-997-complex | +10,8 % | +1,3 % | 532,88 → 485,67 | 3 |
| darwin-arm64 | tails | fft-4096-complex | +12,9 % | +13,6 % | 588,14 → 686,40 | 3 |
| darwin-arm64 | worker | repeat-large | +55,1 % | +5,4 % | 705,61 → 711,87 | 4 |
| darwin-arm64 | worker | repeat-power | +2,0 % | -0,5 % | 563,02 → 375,14 | 2 |
| darwin-arm64 | worker | repeat-singular | +1,7 % | +24,8 % | 314,02 → 541,85 | 5 |
| darwin-x64 | critical | shape-32x32x32 | +35,2 % | -11,3 % | 3402,79 → 2989,66 | 2 |
| darwin-x64 | critical | shape-512x64x32 | +20,9 % | -31,5 % | 6589,88 → 3645,68 | 1 |
| darwin-x64 | critical | fft-997-complex | +1,8 % | -4,3 % | 1309,32 → 1982,66 | 2 |
| darwin-x64 | critical | fft-1025-real | +2,2 % | -4,4 % | 2590,35 → 2353,41 | 2 |
| darwin-x64 | critical | fft-4096-complex | +0,1 % | -8,4 % | 4279,03 → 4030,93 | 2 |
| darwin-x64 | tails | fft-1025-real | +16,5 % | +16,3 % | 1992,14 → 2316,87 | 3 |
| darwin-x64 | worker | repeat-power | +5,0 % | -35,6 % | 875,09 → 726,35 | 1 |
| darwin-x64 | worker | repeat-singular | +2,8 % | -9,6 % | 1280,10 → 1040,10 | 1 |
| darwin-x64 | worker | variable-bands | +5,5 % | +39,9 % | 3244,01 → 2310,11 | 3 |
| wasm | critical | shape-32x32x32 | +45,2 % | -6,0 % | 98,42 → 63,11 | 2 |
| wasm | critical | rows-3-auto | +13,0 % | -6,0 % | 67,00 → 63,00 | 1 |
| wasm | critical | shape-384x64x32 | +5,9 % | -4,8 % | 35,10 → 37,90 | 2 |
| wasm | critical | fft-997-complex | +16,5 % | +7,7 % | 80,10 → 95,80 | 4 |
| wasm | critical | fft-1025-real | +4,1 % | -3,4 % | 50,61 → 41,80 | 2 |
| wasm | worker | repeat-large | +3,3 % | -13,5 % | 556,28 → 487,47 | 1 |
| wasm | worker | repeat-power | +7,0 % | -1,5 % | 451,41 → 477,37 | 2 |
| wasm | worker | repeat-singular | +1,6 % | -6,9 % | 478,20 → 445,23 | 1 |
| wasm | worker | variable-bands | +242,3 % | +177,2 % | 1168,58 → 2080,86 | 4 |
| wasm | worker | variable-primefft | +66,0 % | -78,0 % | 7811,18 → 611,06 | 0 |
| wasm | worker | variable-columns055 | +91,1 % | +121,3 % | 1507,82 → 3336,80 | 3 |
| linux-x64 | critical | shape-32x32x32 | +4,2 % | -2,9 % | 235,82 → 227,21 | 1 |
| linux-x64 | critical | shape-256x256x256 | +1,3 % | -9,7 % | 267,37 → 222,40 | 1 |
| linux-x64 | critical | shape-384x64x32 | +4,8 % | -2,8 % | 225,45 → 229,67 | 2 |
| linux-x64 | critical | fft-997-complex | +5,0 % | +1,3 % | 212,17 → 212,94 | 5 |
| linux-x64 | critical | fft-4096-complex | +34,7 % | -62,6 % | 249,76 → 94,38 | 2 |
| linux-x64 | tails | fft-1025-real | +2,2 % | -0,3 % | 260,21 → 275,06 | 2 |
| linux-x64 | tails | fft-4096-complex | +1,4 % | -1,9 % | 258,92 → 261,30 | 2 |
| linux-x64 | worker | variable-bands | +25,8 % | -25,2 % | 813,85 → 763,72 | 1 |
| linux-x64 | worker | variable-columns055 | +19,7 % | -5,6 % | 726,22 → 484,41 | 2 |
| linux-arm64 | critical | shape-32x32x32 | +6,3 % | +1,0 % | 248,17 → 278,05 | 4 |
| linux-arm64 | critical | rows-3-auto | +0,5 % | +1,7 % | 261,61 → 265,94 | 3 |
| linux-arm64 | critical | shape-256x256x256 | +1,1 % | -1,0 % | 263,66 → 260,96 | 1 |
| linux-arm64 | critical | shape-384x64x32 | +3,3 % | +5,0 % | 253,14 → 264,60 | 5 |
| linux-arm64 | critical | shape-512x64x32 | +2,0 % | +2,3 % | 269,59 → 275,88 | 3 |
| linux-arm64 | critical | fft-1025-real | +0,3 % | -2,8 % | 251,60 → 260,46 | 1 |
| linux-arm64 | tails | shape-384x64x32 | +0,1 % | -0,2 % | 275,07 → 274,44 | 1 |
| linux-arm64 | tails | fft-1025-real | +0,9 % | -0,1 % | 301,83 → 309,93 | 2 |
| linux-arm64 | tails | fft-4096-complex | +0,6 % | -0,9 % | 338,89 → 198,67 | 2 |
| linux-arm64 | worker | repeat-power | +6,8 % | +25,0 % | 275,29 → 454,04 | 3 |
| linux-arm64 | worker | variable-bands | +46,5 % | -6,3 % | 534,78 → 481,24 | 1 |
| win32-x64 | critical | shape-32x32x32 | +0,5 % | +7,4 % | 231,13 → 234,00 | 5 |
| win32-x64 | critical | fft-997-complex | +4,5 % | +6,2 % | 220,70 → 207,60 | 4 |
| win32-x64 | critical | fft-4096-complex | +5,3 % | -7,3 % | 274,40 → 253,41 | 1 |
| win32-x64 | tails | fft-997-complex | +0,6 % | -1,9 % | 246,80 → 257,10 | 2 |
| win32-x64 | tails | fft-4096-complex | +0,8 % | +0,7 % | 249,70 → 278,20 | 3 |
| win32-x64 | worker | repeat-large | +2,0 % | -4,4 % | 587,79 → 521,66 | 2 |
| win32-x64 | worker | repeat-power | +3,1 % | -1,2 % | 399,10 → 393,11 | 1 |
| win32-x64 | worker | variable-columns055 | +12,1 % | -79,2 % | 2167,12 → 452,55 | 2 |

## MAX · toutes les hausses antérieures

| Édition | Série | Cas | Δ 0.70 → 0.71 | Δ 0.71 → 0.72 | Nouvelle paire (µs) | Hausses / 5 |
|---|---|---|---:|---:|---:|---:|
| darwin-arm64 | critical | shape-384x64x32 | +4,9 % | -33,6 % | 4276,88 → 5881,12 | 2 |
| darwin-arm64 | critical | shape-512x64x32 | +3,1 % | -17,8 % | 6302,33 → 5168,92 | 2 |
| darwin-arm64 | critical | fft-997-complex | +1,0 % | -60,7 % | 9787,71 → 4686,04 | 2 |
| darwin-arm64 | critical | fft-4096-complex | +2,5 % | +48,4 % | 28467,33 → 12786,62 | 4 |
| darwin-arm64 | tails | fft-1025-real | +210,3 % | -6,6 % | 18772,38 → 5189,04 | 2 |
| darwin-arm64 | worker | repeat-power | +18,9 % | +26,7 % | 4328,00 → 32439,00 | 3 |
| darwin-x64 | critical | shape-32x32x32 | +19,4 % | +37,6 % | 56780,29 → 125741,25 | 3 |
| darwin-x64 | critical | rows-3-auto | +1,9 % | +62,7 % | 125610,03 → 125885,65 | 4 |
| darwin-x64 | critical | fft-997-complex | +29,3 % | +42,6 % | 8341,80 → 8865,18 | 3 |
| darwin-x64 | critical | fft-1025-real | +49,1 % | +38,4 % | 125381,73 → 20724,14 | 3 |
| darwin-x64 | critical | fft-4096-complex | +4,7 % | +29,6 % | 27098,75 → 27188,54 | 3 |
| darwin-x64 | tails | shape-384x64x32 | +58,5 % | +46,9 % | 125325,50 → 178927,87 | 3 |
| darwin-x64 | tails | fft-1025-real | +8,9 % | +12,8 % | 125123,32 → 172559,40 | 3 |
| darwin-x64 | tails | fft-4096-complex | +22,0 % | -36,5 % | 203544,79 → 125365,40 | 1 |
| darwin-x64 | worker | repeat-large | +0,4 % | -12,0 % | 34667,00 → 5721,00 | 1 |
| darwin-x64 | worker | repeat-power | +4,8 % | -2,6 % | 5721,00 → 3409,00 | 2 |
| wasm | critical | rows-3-auto | +26,5 % | +5,5 % | 209,90 → 272,50 | 3 |
| wasm | critical | shape-384x64x32 | +0,5 % | -40,3 % | 2049,10 → 136,10 | 1 |
| wasm | critical | fft-997-complex | +49,0 % | -12,4 % | 142,20 → 242,80 | 2 |
| wasm | critical | fft-1025-real | +9,7 % | -13,3 % | 295,20 → 137,10 | 2 |
| wasm | tails | shape-384x64x32 | +170,4 % | +23,2 % | 1381,70 → 1357,90 | 3 |
| wasm | tails | fft-1025-real | +8,4 % | +22,2 % | 304,00 → 256,30 | 3 |
| wasm | worker | variable-bands | +90,7 % | +21,4 % | 6035,00 → 4752,00 | 4 |
| wasm | worker | variable-primefft | +49,4 % | -77,9 % | 14979,00 → 4410,00 | 0 |
| wasm | worker | variable-columns055 | +189,4 % | -40,3 % | 14428,00 → 9528,00 | 2 |
| linux-x64 | critical | shape-32x32x32 | +162,2 % | -13,8 % | 2984,44 → 1788,14 | 2 |
| linux-x64 | critical | shape-256x256x256 | +94,7 % | +6,0 % | 4885,16 → 2354,81 | 3 |
| linux-x64 | critical | shape-384x64x32 | +18,2 % | -41,2 % | 1978,89 → 1212,66 | 0 |
| linux-x64 | critical | fft-997-complex | +26,4 % | -8,8 % | 1573,23 → 3026,82 | 2 |
| linux-x64 | critical | fft-4096-complex | +15,8 % | -30,7 % | 6902,78 → 2702,86 | 1 |
| linux-x64 | tails | shape-384x64x32 | +4,0 % | -14,1 % | 1945,20 → 2264,00 | 2 |
| linux-x64 | tails | fft-997-complex | +38,0 % | +10,1 % | 2300,16 → 2666,01 | 3 |
| linux-x64 | worker | repeat-large | +0,1 % | -2,4 % | 1975,00 → 1888,00 | 1 |
| linux-x64 | worker | repeat-singular | +15,6 % | -13,6 % | 610,00 → 731,00 | 2 |
| linux-arm64 | critical | shape-32x32x32 | +3,5 % | +13,1 % | 2232,12 → 2525,44 | 5 |
| linux-arm64 | critical | rows-3-auto | +40,2 % | +62,7 % | 575,33 → 998,98 | 4 |
| linux-arm64 | critical | shape-256x256x256 | +116,3 % | -24,1 % | 1910,96 → 906,15 | 2 |
| linux-arm64 | critical | shape-384x64x32 | +16,2 % | -22,3 % | 1224,50 → 960,83 | 2 |
| linux-arm64 | critical | shape-512x64x32 | +58,9 % | -6,5 % | 834,33 → 3247,03 | 2 |
| linux-arm64 | critical | fft-4096-complex | +82,1 % | -43,9 % | 1683,99 → 1549,18 | 2 |
| linux-arm64 | tails | fft-997-complex | +89,3 % | -29,2 % | 1072,11 → 638,80 | 2 |
| linux-arm64 | tails | fft-1025-real | +47,2 % | -11,4 % | 1019,69 → 1045,61 | 2 |
| linux-arm64 | tails | fft-4096-complex | +96,8 % | -14,0 % | 1059,19 → 1780,65 | 1 |
| linux-arm64 | worker | repeat-large | +0,1 % | -4,1 % | 1954,00 → 1853,00 | 1 |
| linux-arm64 | worker | repeat-singular | +0,5 % | +5,7 % | 851,00 → 556,00 | 3 |
| linux-arm64 | worker | variable-bands | +763,5 % | +15,0 % | 3229,00 → 5972,00 | 3 |
| win32-x64 | critical | rows-3-auto | +12,9 % | +27,6 % | 573,40 → 666,90 | 4 |
| win32-x64 | critical | shape-256x256x256 | +69,4 % | -3,8 % | 962,60 → 687,90 | 2 |
| win32-x64 | critical | fft-1025-real | +11,7 % | -4,4 % | 309,90 → 293,30 | 1 |
| win32-x64 | tails | shape-384x64x32 | +107,6 % | +5,3 % | 837,80 → 865,80 | 3 |
| win32-x64 | tails | fft-4096-complex | +141,2 % | -29,0 % | 1916,90 → 3046,40 | 1 |
| win32-x64 | worker | repeat-large | +0,2 % | -0,2 % | 1592,00 → 1624,00 | 2 |
| win32-x64 | worker | variable-bands | +434,9 % | +192,0 % | 4510,00 → 7201,00 | 4 |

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
| [0.72](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/benchmark-072.json) | 31,0 / 54,0 | 40,0 / 67,0 | 39,0 / 62,0 | 49,0 / 66,0 | 194,0 / 287,1 | 30,0 / 89,0 | 5 |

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
| 0.72 | 91 / 14 / 3 | 94 / 8 / 6 | 93 / 5 / 10 | 79 / 0 / 29 | 64 / 0 / 44 | 66 / 0 / 42 |
