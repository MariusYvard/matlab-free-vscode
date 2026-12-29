# Performances de MATLAB Free 0.65.0 · révision 3
[Version](version-065.md) · [Rapport interactif](performances-065.html) · [Séries brutes](benchmark-065.json.gz) · [Index](benchmark-065.json) · [Révision 2](https://github.com/MariusYvard/matlab-free-vscode/blob/321dac1/docs/performances-065.md)
[Sources des six VSIX](https://github.com/MariusYvard/matlab-free-vscode/commit/f4c1557691c5565b500ea0ae25314d216d7064d0) · [Compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52487360511) · [MathWorks](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52487360541) · [Compilation croisée](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52487358439) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52491884398) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52491892715) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52491901213)

## Décisions et limites de la révision 3
Le P95 long du rectangle 384 × 64 × 32 est inférieur à celui de la 0.64 dans les six éditions. Sur Linux ARM64, la variation médiane est de −3,4 % et le P99 de −3,6 %. Le traitement interne instrumenté recule de 14,4 % au P95 face à R2. Le P95 long de la commande directe reste voisin de R2 (+0,2 %). Sur 120 appels le P95 reste supérieur de 30,0 % à la 0.64. Dans deux passages, 10 puis 7 mesures sur 120 dépassent 150 µs, au voisinage des six observations qui constituent les 5 % les plus lents.
Les FFT alternées gagnent sur Windows, les FFT isolées donnent des résultats variables. Les P99 de la FFT complexe 4 096 augmentent de 49,4 % sur Linux x64 et de 58,8 % sur Windows face à la 0.64. Sur deux vues, le dessin prend moins de temps. Le délai jusqu’au deuxième rafraîchissement ne baisse pas sur tous les passages.
Les campagnes ont nécessité respectivement une, quatre et trois tentatives en raison de la capacité des runners macOS ARM64. Les autres jobs déjà réussis ont été conservés. Les 33 artefacts de comparaison sont couverts par leurs empreintes. La compilation croisée ne remplace pas la qualification sur Apple Silicon.

## Méthode et périmètre
Les mesures GitHub comparent les deux paquets sur un même hôte à chaque passage. Les machines peuvent changer entre campagnes. Les appels alternent avec inversion tous les douze tours dans les séries longues. La deuxième campagne inverse aussi les scénarios. La série principale conserve 2 000 mesures après 500 échauffements et la série historique courte 120 après 5. Les réponses binaires MFM1 sont comparées en entier hors chronométrage. La fenêtre directe mesure la commande, avec IPC pour le natif. Elle exclut la relecture. Le worker mesure un parcours distinct.
Les durées sont en microsecondes. Les flèches vont du témoin au candidat. Les variations sont les médianes de trois variations appariées. Les durées sont les médianes des percentiles et les maxima sont les deux pointes absolues. Une variation négative correspond à une baisse de latence. Les observations défavorables restent dans les séries. Les petites différences ne démontrent pas un gain reproductible.
Le rapport interactif contient les séries par passage, les contrôles V8, les profils du noyau, les données de mémoire, les étapes de transport et les relevés VS Code. Le WASM a été mesuré sur Windows. Chaque cible native a exécuté son propre binaire.

### Versions des mesures longues
Les versions exactes de Node peuvent différer par plateforme ou campagne. À l’intérieur d’une paire, les moteurs partagent le même processus Node de commande.

| Plateforme | Campagne 1 | Campagne 2 | Campagne 3 |
|---|---|---|---|
| WebAssembly SIMD | v24.24.0 | v24.24.0 | v24.24.0 |
| Windows x64 | v24.24.0 | v24.24.0 | v24.24.0 |
| Linux x64 | v24.22.3 | v24.22.3 | v24.22.3 |
| Linux ARM64 | v24.24.0 | v24.24.0 | v24.24.0 |
| macOS Intel | v24.24.0 | v24.24.0 | v24.24.0 |
| macOS Apple Silicon | v24.24.0 | v24.24.0 | v24.24.0 |

## Résultats globaux

| Comparaison | P50 en baisse | P95 en baisse | P99 en baisse | Scénarios |
|---|---|---|---|---|
| Long · 0.64 · Node 24 | 45 | 41 | 39 | 48 |
| Long · R2 · Node 24 | 25 | 25 | 25 | 48 |
| Long · 0.64 · Node 26 | 42 | 37 | 35 | 48 |
| Court · 0.64 | 275 | 235 | 223 | 360 |
| Worker · 0.64 | 17 | 23 | 21 | 36 |

## 384 × 64 × 32

La mise à jour scalaire change une seule ligne du produit. Le chemin ARM64 avec NEON et WASM SIMD traite directement une ligne pour les largeurs de sortie multiples de huit, lorsque les deux dimensions internes et de sortie sont au plus 128. Il garde l’ordre de réduction et le mode de multiplication de la cible. Sous Unix le worker regroupe aussi en écriture vectorielle les grandes réponses et leur en-tête. Le protocole est inchangé. Le chronométrage direct exclut cette relecture, qui peut néanmoins modifier les conditions de réveil suivantes.

### 0.64 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 37,6 → 10 | -70,7 % | -65,2 % | -64,6 % | -54,6 % | 49,9 → 17,5 | 65,71 → 29,81 | 184,1 → 61,8 |
| Windows x64 | 92,8 → 69,7 | -24,9 % | -17,7 % | -12,9 % | -3,0 % | 157,6 → 144,4 | 189,3 → 189,7 | 2255 → 1590 |
| Linux x64 | 61,31 → 41,18 | -35,1 % | -39,8 % | -22,3 % | -7,8 % | 132,5 → 102,9 | 208,9 → 161 | 1065 → 378,5 |
| Linux ARM64 | 106,5 → 74,9 | -29,4 % | -29,0 % | -3,4 % | -3,6 % | 137,8 → 109,7 | 222,5 → 214,5 | 286,3 → 272,5 |
| macOS Intel | 289,2 → 209,5 | -27,6 % | -14,7 % | -12,7 % | -26,8 % | 540,2 → 429,6 | 1127 → 790,5 | 9688 → 6394 |
| macOS Apple Silicon | 72,5 → 57,5 | -22,2 % | -22,8 % | -17,5 % | -20,2 % | 200,1 → 152,3 | 381,9 → 304,8 | 3159 → 3854 |

### R2 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 11,1 → 10,1 | -9,0 % | -8,3 % | -6,7 % | +18,8 % | 19,3 → 18 | 33,41 → 39,7 | 111,6 → 143,4 |
| Windows x64 | 66,5 → 67,4 | +1,4 % | +0,1 % | -16,8 % | +1,5 % | 112,7 → 121,6 | 174,9 → 176,1 | 288,1 → 225,1 |
| Linux x64 | 36,47 → 42,41 | +14,1 % | +0,8 % | +5,8 % | -5,2 % | 137,9 → 127,7 | 200,6 → 202,3 | 877,6 → 972,2 |
| Linux ARM64 | 72,71 → 71,65 | -1,5 % | -3,8 % | +0,2 % | -0,2 % | 168,1 → 97,84 | 207 → 206,6 | 282,9 → 268,4 |
| macOS Intel | 213,2 → 216,3 | +0,1 % | +0,3 % | +1,5 % | -0,6 % | 351,5 → 356,6 | 448,8 → 440,8 | 1903 → 938,7 |
| macOS Apple Silicon | 43,83 → 40,27 | -8,1 % | -9,4 % | -2,5 % | -8,6 % | 121 → 118 | 172,5 → 182,8 | 3588 → 357,9 |

### 0.64 → R3 · Node 26.15.1

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 40,3 → 9,6 | -72,2 % | -67,1 % | -64,3 % | -53,9 % | 51,11 → 17,1 | 75,32 → 32,51 | 196,7 → 129,9 |
| Windows x64 | 85,9 → 63,7 | -25,8 % | -18,5 % | -3,8 % | -2,6 % | 155,2 → 149,2 | 185 → 168,9 | 285,6 → 285,6 |
| Linux x64 | 59,47 → 42,35 | -44,5 % | -37,2 % | +5,6 % | +1,0 % | 139,4 → 147,2 | 193,1 → 207,4 | 1476 → 1413 |
| Linux ARM64 | 98,83 → 70,56 | -28,7 % | -26,7 % | -1,2 % | +0,2 % | 186,8 → 181,7 | 229,5 → 230 | 3308 → 618,5 |
| macOS Intel | 364,4 → 286,3 | -22,5 % | -12,6 % | -9,8 % | -3,9 % | 658,6 → 579,1 | 2034 → 1871 | 6,945e+04 → 1,494e+04 |
| macOS Apple Silicon | 54,08 → 34,21 | -36,7 % | -17,5 % | -19,2 % | -8,9 % | 169,6 → 137,1 | 291 → 263,1 | 1777 → 1080 |

### Série courte historique · 0.64 → R3

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 141,9 → 13 | -89,9 % | -87,9 % | -87,9 % | -81,0 % | 165,6 → 20,11 | 200,6 → 38,03 | 325 → 59,7 |
| Windows x64 | 100,4 → 70,5 | -25,8 % | -22,2 % | -27,9 % | +8,1 % | 133,1 → 105,7 | 184 → 209,9 | 281,2 → 231,7 |
| Linux x64 | 63,41 → 45,41 | -34,8 % | -35,9 % | -17,2 % | -5,6 % | 121,4 → 100,5 | 194,1 → 152,1 | 372,9 → 233,4 |
| Linux ARM64 | 111,2 → 78 | -29,7 % | -29,5 % | +30,0 % | +7,3 % | 131,6 → 172,9 | 182,1 → 195,4 | 252,7 → 275,1 |
| macOS Intel | 303,9 → 254,9 | -22,2 % | -23,0 % | -21,5 % | -15,7 % | 533 → 378,5 | 746,7 → 629,2 | 1286 → 1592 |
| macOS Apple Silicon | 66,19 → 44,92 | -32,1 % | -24,8 % | -23,5 % | -10,6 % | 186 → 156,7 | 290,1 → 259,2 | 399,5 → 311,8 |

### Décomposition MFV3 · R2 → R3
Séries instrumentées distinctes de la série principale. La durée d’attente inclut le travail du client entre commandes. Les durées de calcul, de transport et d’attente ne s’additionnent pas percentile par percentile.

| Édition | Commande P95 | Rust P95 | Entrée P95 | Attente et client P95 | Lecture P95 | Écriture réponse P95 |
|---|---|---|---|---|---|---|
| Windows x64 | 111,7 → 109,3 | 31,8 → 28,3 | 0,5 → 0,5 | 910,5 → 918,2 | 207,1 → 201,7 | 63,21 → 62 |
| Linux x64 | 52,09 → 52,7 | 13,31 → 13,58 | 0,25 → 0,216 | 435,1 → 404,7 | 93,77 → 87,63 | 22,58 → 20,43 |
| Linux ARM64 | 90,06 → 87,9 | 19,74 → 16,9 | 0,928 → 1,088 | 564,5 → 558,4 | 118,3 → 122,3 | 21,14 → 21,52 |
| macOS Intel | 416,2 → 413,6 | 82,44 → 81,59 | 1,596 → 1,831 | 2753 → 2814 | 707,4 → 666,6 | 308,4 → 288,2 |
| macOS Apple Silicon | 79,51 → 77,01 | 29,26 → 26,18 | 0,334 → 0,416 | 510,2 → 514,9 | 142,8 → 140,1 | 74,93 → 75,88 |

### Linux ARM64 · détail par campagne
Seuil descriptif conservé à 150 µs pour situer les pointes par rapport aux 100 échantillons de la queue supérieure de 5 %. Aucun échantillon retiré.

| Campagne · Node · témoin | P95 premier | P95 second | ≥ 150 µs | Δ P95 global |
|---|---|---|---|---|
| 1 · v24.24.0 · 0.64 | 107 → 104,6 | 40,64 → 27,73 | 0 → 1 | -3,4 % |
| 2 · v24.24.0 · 0.64 | 186,4 → 182,4 | 128,7 → 92,69 | 121 → 104 | -1,7 % |
| 3 · v24.24.0 · 0.64 | 212 → 204,4 | 127,1 → 93,48 | 96 → 97 | -20,4 % |
| 1 · v24.24.0 · R2 | 89,69 → 90,7 | 27,46 → 26,68 | 1 → 0 | +0,2 % |
| 2 · v24.24.0 · R2 | 189,8 → 177,3 | 90,59 → 86,15 | 103 → 94 | -41,8 % |
| 3 · v24.24.0 · R2 | 215,1 → 217,5 | 89,18 → 86,31 | 108 → 110 | +1,3 % |
| 1 · v26.15.1 · 0.64 | 90,9 → 90,71 | 36,74 → 25,74 | 0 → 0 | -1,2 % |
| 2 · v26.15.1 · 0.64 | 215,1 → 214,5 | 116 → 83,96 | 116 → 112 | -2,7 % |
| 3 · v26.15.1 · 0.64 | 225,3 → 228,8 | 120,2 → 86,71 | 107 → 120 | +3,1 % |

## FFT réelle 1 025

Les transformations directes impaires ARM64 de 512 à 2 048 points peuvent lire le signal partagé sans copie préalable. La politique de cache conserve jusqu’à huit petits plans ou quatre grands. Les [profils FFT](fft-065.md) documentent la sélection. Aucune accélération du noyau 4 096 ne peut être déduite des seules variations de l’aller-retour.

### 0.64 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 49,65 → 50,7 | -0,3 % | -0,3 % | -0,0 % | -0,7 % | 65,9 → 63,1 | 96,2 → 95,5 | 190,3 → 260,8 |
| Windows x64 | 76,4 → 75,7 | -0,3 % | -0,3 % | +1,1 % | +0,7 % | 116,7 → 117,2 | 148,8 → 166,5 | 324,7 → 302,6 |
| Linux x64 | 38,85 → 40,69 | -0,5 % | +0,5 % | -0,3 % | -7,7 % | 51,82 → 54,61 | 84,87 → 77,97 | 362,1 → 338,9 |
| Linux ARM64 | 70,36 → 70,37 | +0,0 % | -1,2 % | -0,7 % | -1,7 % | 90,36 → 89,72 | 103,5 → 100,8 | 364,4 → 308,1 |
| macOS Intel | 206,7 → 210,5 | +0,2 % | +0,4 % | -0,6 % | -12,6 % | 407,2 → 418,8 | 749,4 → 775,4 | 5658 → 5865 |
| macOS Apple Silicon | 65,17 → 64,29 | -2,3 % | -0,3 % | +0,1 % | +4,5 % | 155,1 → 155,4 | 185,6 → 201,1 | 2728 → 1134 |

### R2 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 51,7 → 52,1 | +0,6 % | +0,2 % | +1,0 % | -0,2 % | 64,61 → 62,5 | 96,4 → 93,51 | 246,2 → 184,4 |
| Windows x64 | 74,1 → 75 | +1,6 % | +0,5 % | +0,9 % | +1,8 % | 108,1 → 108 | 167,7 → 127,1 | 284,3 → 291,4 |
| Linux x64 | 32,96 → 33,53 | +1,7 % | +1,6 % | +0,2 % | -10,6 % | 52,86 → 55,09 | 136,4 → 69,69 | 405,7 → 316,6 |
| Linux ARM64 | 71,61 → 70,42 | -0,1 % | -0,1 % | +0,5 % | +1,7 % | 85,27 → 85,65 | 97,1 → 109,7 | 311,8 → 282,9 |
| macOS Intel | 204,1 → 205,3 | +0,6 % | -0,0 % | -0,2 % | +1,5 % | 306,3 → 305,6 | 359,7 → 365,1 | 1911 → 2696 |
| macOS Apple Silicon | 57,54 → 56,31 | -2,0 % | +0,4 % | -3,2 % | +0,4 % | 125,1 → 116 | 200,6 → 199,2 | 2256 → 1103 |

### 0.64 → R3 · Node 26.15.1

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 49,6 → 48,9 | +0,4 % | +1,0 % | +0,9 % | -1,0 % | 85,5 → 86,3 | 94,2 → 93,3 | 496,8 → 233,4 |
| Windows x64 | 71,2 → 71,3 | +0,0 % | -0,5 % | -1,1 % | -5,5 % | 104,4 → 104,6 | 119 → 127,3 | 450,9 → 265,8 |
| Linux x64 | 41,85 → 41,27 | +3,7 % | +1,2 % | -0,2 % | -4,7 % | 57,96 → 57,47 | 99,35 → 114,9 | 566,1 → 503,1 |
| Linux ARM64 | 70,69 → 69,82 | -0,6 % | -0,6 % | -0,3 % | +0,9 % | 83,06 → 82,6 | 99,06 → 99,99 | 255,7 → 3702 |
| macOS Intel | 254,7 → 251,2 | -0,6 % | +0,4 % | -0,6 % | -6,6 % | 346,3 → 344,3 | 483,2 → 451,4 | 2,825e+04 → 1,377e+04 |
| macOS Apple Silicon | 50,29 → 49,19 | -2,2 % | +0,3 % | +2,2 % | -2,1 % | 130 → 137,8 | 207,2 → 202,9 | 1294 → 3319 |

## FFT complexe 997

### 0.64 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 40,5 → 40 | -1,2 % | -1,3 % | -2,4 % | -0,6 % | 53,91 → 52,6 | 84,4 → 83,91 | 182,7 → 200 |
| Windows x64 | 78,5 → 78 | -0,6 % | -0,2 % | +0,0 % | -0,5 % | 114,5 → 115,5 | 152,7 → 164,5 | 276,7 → 696,6 |
| Linux x64 | 42,51 → 42,33 | -1,0 % | -2,5 % | -4,1 % | -37,9 % | 58,28 → 53,76 | 140,9 → 87,71 | 617,1 → 288,2 |
| Linux ARM64 | 77,2 → 76,81 | -0,5 % | -0,3 % | -0,5 % | -1,2 % | 103,1 → 100,5 | 116,7 → 116,5 | 428,4 → 349,8 |
| macOS Intel | 201 → 201,5 | +0,0 % | -0,3 % | -0,9 % | -2,2 % | 343,1 → 344,2 | 422,1 → 412,7 | 4120 → 5895 |
| macOS Apple Silicon | 70,79 → 71,44 | -0,6 % | -1,2 % | -2,0 % | -0,6 % | 163,8 → 160,6 | 195,9 → 194,8 | 757,7 → 2180 |

### R2 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 41,3 → 41,2 | +0,5 % | +0,5 % | +1,1 % | -1,0 % | 52,21 → 53,06 | 84,2 → 84,6 | 292,5 → 161,1 |
| Windows x64 | 77,3 → 77,5 | +0,6 % | -0,2 % | +1,3 % | -0,8 % | 111,4 → 112,9 | 141,5 → 139,7 | 318,4 → 262,2 |
| Linux x64 | 43,26 → 43,11 | -1,7 % | -2,3 % | -3,4 % | +1,9 % | 58,81 → 55,99 | 142,5 → 99,78 | 620,9 → 452,2 |
| Linux ARM64 | 81,12 → 79,57 | +0,3 % | -0,5 % | -0,6 % | +0,8 % | 100,6 → 100 | 121,8 → 131,6 | 507,2 → 821,4 |
| macOS Intel | 218 → 220,8 | +0,1 % | +1,3 % | +0,1 % | -0,6 % | 323,3 → 323,6 | 404,7 → 402,1 | 1830 → 6767 |
| macOS Apple Silicon | 59,54 → 59 | -1,1 % | +0,0 % | -2,5 % | +2,1 % | 121,3 → 111 | 174,9 → 176,7 | 957,4 → 2099 |

### 0.64 → R3 · Node 26.15.1

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 39,5 → 39,3 | -0,5 % | -0,8 % | -3,6 % | -5,4 % | 49,51 → 47,51 | 86,62 → 81,9 | 262,3 → 252,5 |
| Windows x64 | 76,5 → 76,35 | -0,3 % | -0,4 % | -0,1 % | -0,9 % | 113,1 → 113 | 144,7 → 148 | 553,2 → 477,3 |
| Linux x64 | 45,47 → 45,58 | +0,2 % | +0,3 % | +2,7 % | +39,3 % | 59,11 → 57,87 | 89,84 → 143 | 450,9 → 463,7 |
| Linux ARM64 | 81,81 → 80,26 | -1,9 % | -0,1 % | +0,6 % | -6,7 % | 102,2 → 99,27 | 122,1 → 113,9 | 1488 → 266,7 |
| macOS Intel | 261,3 → 258,5 | +0,6 % | -0,0 % | +2,5 % | +0,1 % | 446,6 → 457,9 | 734,9 → 735,6 | 2,175e+04 → 1,034e+04 |
| macOS Apple Silicon | 49,25 → 48,33 | -1,4 % | -0,1 % | -1,6 % | -5,8 % | 84,72 → 81,72 | 185 → 169,3 | 2517 → 830,1 |

## FFT complexe 4 096

### 0.64 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 56,1 → 37,9 | -31,2 % | -22,0 % | -20,7 % | -20,5 % | 70,3 → 52,62 | 101,3 → 74,6 | 169,6 → 156,6 |
| Windows x64 | 89,4 → 87 | -2,7 % | +3,1 % | +12,4 % | +58,8 % | 132,9 → 133,9 | 152,4 → 167,3 | 524,8 → 474,6 |
| Linux x64 | 55,04 → 48,54 | -0,2 % | -5,3 % | -5,0 % | +49,4 % | 80,45 → 76,4 | 110,8 → 165,5 | 1089 → 408,9 |
| Linux ARM64 | 96,94 → 94,99 | -1,7 % | -2,1 % | -1,0 % | -27,6 % | 113,5 → 118,8 | 159,2 → 141,4 | 854,4 → 1519 |
| macOS Intel | 259,9 → 254 | -2,3 % | -0,8 % | -0,5 % | +8,3 % | 375,9 → 374,5 | 472,4 → 482,3 | 859,8 → 1196 |
| macOS Apple Silicon | 90,6 → 89,62 | -1,2 % | +4,6 % | +10,4 % | +9,6 % | 186,1 → 205,5 | 216,8 → 298,7 | 4353 → 6015 |

### R2 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 38,8 → 38,1 | +0,0 % | +0,0 % | -0,8 % | +2,3 % | 63,92 → 62,9 | 79,11 → 82 | 245,6 → 161,3 |
| Windows x64 | 83,2 → 78,6 | -5,5 % | -4,2 % | -4,2 % | -6,7 % | 130,3 → 111,9 | 165,6 → 129,5 | 675,1 → 1001 |
| Linux x64 | 58,96 → 57,69 | -2,2 % | +1,6 % | +4,5 % | +21,4 % | 76,81 → 80,46 | 197,1 → 210,7 | 678,9 → 1936 |
| Linux ARM64 | 93,73 → 90,37 | -0,0 % | -2,3 % | -9,5 % | -48,6 % | 117,2 → 108 | 169,8 → 118,2 | 313,5 → 780,4 |
| macOS Intel | 250 → 250,8 | +0,1 % | +0,4 % | +1,4 % | +6,8 % | 355,3 → 366 | 446,7 → 492 | 4270 → 1983 |
| macOS Apple Silicon | 63,23 → 62,42 | -1,3 % | -3,3 % | -17,8 % | +0,7 % | 162,4 → 110,8 | 269,6 → 271,5 | 4057 → 866,4 |

### 0.64 → R3 · Node 26.15.1

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 55,4 → 38,7 | -30,1 % | -22,2 % | -11,7 % | -19,0 % | 77,43 → 68,4 | 105,9 → 79,21 | 415,9 → 240 |
| Windows x64 | 79,8 → 76,2 | -4,6 % | -1,5 % | -1,5 % | +17,9 % | 112,2 → 127,4 | 131 → 184,3 | 273,3 → 688,2 |
| Linux x64 | 49,89 → 49,73 | -0,3 % | +5,0 % | +15,9 % | +145,7 % | 69,73 → 97,68 | 96,29 → 237,9 | 337,2 → 574,6 |
| Linux ARM64 | 96,35 → 95,1 | -1,3 % | -2,5 % | -3,4 % | +1,6 % | 109,7 → 115,1 | 141,3 → 171,3 | 536,8 → 915,1 |
| macOS Intel | 324,5 → 319,2 | -3,1 % | -2,2 % | +0,3 % | +1,8 % | 506,7 → 540 | 1214 → 2003 | 6,534e+04 → 5,696e+04 |
| macOS Apple Silicon | 52,54 → 51,94 | -1,2 % | +8,4 % | +47,9 % | +13,1 % | 95,31 → 140,9 | 184,8 → 209 | 1082 → 1750 |

## 256³

### 0.64 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 155 → 66,8 | -56,9 % | -59,5 % | -55,2 % | -46,8 % | 187,9 → 84,22 | 216,8 → 115,3 | 512,1 → 191 |
| Windows x64 | 647 → 136 | -79,0 % | -74,5 % | -73,7 % | -67,2 % | 741,7 → 187 | 805,5 → 264,6 | 1947 → 1320 |
| Linux x64 | 548,4 → 114,9 | -78,0 % | -77,1 % | -76,0 % | -66,7 % | 699,1 → 142 | 739,6 → 246,4 | 1341 → 661,2 |
| Linux ARM64 | 532,1 → 177,1 | -71,7 % | -71,8 % | -71,0 % | -70,3 % | 682,7 → 198,9 | 706 → 209,7 | 1847 → 302,2 |
| macOS Intel | 798,5 → 465,2 | -41,2 % | -39,6 % | -39,0 % | -37,5 % | 1151 → 683,8 | 1967 → 1306 | 2,441e+04 → 1,226e+04 |
| macOS Apple Silicon | 384,8 → 164,1 | -58,5 % | -55,1 % | -51,1 % | -53,0 % | 798,5 → 354,7 | 954 → 448,4 | 4801 → 1962 |

### R2 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 66,9 → 67 | -0,2 % | -1,2 % | -2,5 % | +0,4 % | 88,73 → 86,52 | 113,2 → 111 | 218,7 → 281,3 |
| Windows x64 | 141,4 → 137,8 | -6,0 % | +1,5 % | +1,9 % | +2,0 % | 257,1 → 184,5 | 294 → 268,5 | 969,5 → 549,7 |
| Linux x64 | 106,1 → 104,8 | -1,3 % | -0,7 % | -2,3 % | -0,5 % | 155 → 149,5 | 238,6 → 237,3 | 446,8 → 676,3 |
| Linux ARM64 | 175,9 → 176,3 | +0,2 % | -0,2 % | -0,3 % | +2,3 % | 195,2 → 195,9 | 203,8 → 208,9 | 333,9 → 954 |
| macOS Intel | 465,2 → 472,4 | +1,5 % | +2,1 % | +2,5 % | +4,8 % | 575,8 → 590 | 688,3 → 721,4 | 1,948e+04 → 2,924e+04 |
| macOS Apple Silicon | 141,2 → 140,5 | -0,6 % | -2,3 % | -6,1 % | -0,0 % | 283,6 → 266,2 | 373,4 → 403,9 | 1028 → 2292 |

### 0.64 → R3 · Node 26.15.1

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 202 → 67 | -66,8 % | -67,8 % | -63,4 % | -57,3 % | 235 → 86,01 | 253,7 → 108,3 | 551,3 → 178,7 |
| Windows x64 | 632,4 → 131,2 | -79,3 % | -76,1 % | -74,2 % | -69,2 % | 713,6 → 184,3 | 801,7 → 243 | 4022 → 897,5 |
| Linux x64 | 588,7 → 128 | -76,9 % | -79,0 % | -78,4 % | -72,6 % | 869,7 → 152,8 | 960 → 208,1 | 3012 → 2071 |
| Linux ARM64 | 593,2 → 176,1 | -72,1 % | -71,6 % | -70,8 % | -69,1 % | 683,5 → 200 | 707,7 → 218,7 | 1494 → 511,8 |
| macOS Intel | 859,1 → 499,7 | -41,3 % | -37,9 % | -38,2 % | -33,9 % | 1046 → 669,4 | 1264 → 940,1 | 1,264e+05 → 8,41e+04 |
| macOS Apple Silicon | 416,7 → 157,9 | -62,1 % | -53,8 % | -53,3 % | -50,9 % | 910,4 → 425 | 1309 → 642,8 | 3257 → 1,39e+04 |

## 512 × 64 × 32

### 0.64 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 40,7 → 10,4 | -74,4 % | -71,6 % | -71,6 % | -64,8 % | 54,6 → 18,2 | 72,72 → 26,6 | 473,7 → 96,1 |
| Windows x64 | 100,4 → 70,5 | -29,8 % | -24,8 % | -3,8 % | -6,7 % | 177,5 → 170,8 | 202 → 202,2 | 507 → 744,5 |
| Linux x64 | 74,67 → 33,57 | -41,8 % | -42,8 % | -0,5 % | -9,1 % | 165,6 → 133,4 | 235,4 → 194,5 | 460,8 → 350,8 |
| Linux ARM64 | 115,7 → 77,48 | -33,0 % | -31,3 % | -0,4 % | -0,6 % | 186,4 → 186,4 | 224,9 → 216,4 | 293,1 → 652 |
| macOS Intel | 299,6 → 198 | -32,8 % | -21,0 % | -15,8 % | -13,9 % | 421,6 → 329,7 | 502,5 → 432,5 | 1957 → 1444 |
| macOS Apple Silicon | 81,87 → 62 | -22,7 % | -25,7 % | -24,0 % | -11,7 % | 223,1 → 164,9 | 299 → 290,5 | 1959 → 2363 |

### R2 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 11 → 10 | -9,1 % | -7,8 % | -8,9 % | -9,6 % | 19 → 17,3 | 34,1 → 30,81 | 78,3 → 87,3 |
| Windows x64 | 67,5 → 68,8 | +1,9 % | +3,3 % | +0,7 % | -1,6 % | 162,9 → 163,9 | 195,4 → 203 | 311,5 → 411,2 |
| Linux x64 | 34,75 → 34,69 | +4,4 % | +3,2 % | +1,4 % | +0,2 % | 125 → 125,7 | 182,9 → 183,2 | 707,5 → 553,1 |
| Linux ARM64 | 75,58 → 73,55 | -2,7 % | -5,8 % | -0,7 % | -1,0 % | 177 → 181,8 | 208,7 → 214,4 | 259,9 → 994,2 |
| macOS Intel | 235,1 → 235,4 | +0,0 % | -2,3 % | +1,2 % | +2,2 % | 459,5 → 468,6 | 702,9 → 616,4 | 1,395e+04 → 1,252e+04 |
| macOS Apple Silicon | 50,94 → 43,25 | -7,1 % | -6,5 % | -1,9 % | -11,4 % | 129,8 → 129,8 | 208,1 → 189,7 | 550,1 → 1001 |

### 0.64 → R3 · Node 26.15.1

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 36,65 → 9,5 | -74,1 % | -72,9 % | -73,3 % | -71,0 % | 47,1 → 16,9 | 62,9 → 24,2 | 419,2 → 156,7 |
| Windows x64 | 93,1 → 64,2 | -31,0 % | -23,9 % | -7,0 % | -6,9 % | 165,2 → 151,6 | 200,2 → 186,5 | 830,3 → 605,2 |
| Linux x64 | 75,12 → 43,14 | -48,5 % | -49,8 % | -12,2 % | -13,9 % | 162,2 → 133,2 | 228 → 190,2 | 742,8 → 578,4 |
| Linux ARM64 | 113 → 76,08 | -33,8 % | -26,9 % | +9,5 % | +0,9 % | 181,9 → 203,2 | 233,2 → 235,4 | 413,3 → 503,1 |
| macOS Intel | 400,9 → 286,4 | -28,6 % | -19,0 % | -16,6 % | -18,1 % | 585,4 → 488,1 | 788,8 → 732,8 | 1,418e+04 → 1,255e+05 |
| macOS Apple Silicon | 60,17 → 37,29 | -37,9 % | -28,9 % | -20,2 % | -9,1 % | 180,2 → 143,9 | 320,3 → 291,1 | 1,06e+04 → 1,099e+04 |

## Trois lignes

### 0.64 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 45,3 → 25,7 | -43,3 % | -39,0 % | -37,3 % | -25,8 % | 56,8 → 35,61 | 85,3 → 63,31 | 1062 → 171,4 |
| Windows x64 | 104,6 → 86,2 | -17,6 % | -6,7 % | -4,8 % | -5,6 % | 154,4 → 127,9 | 230,1 → 225,8 | 1671 → 859,5 |
| Linux x64 | 70,85 → 47,78 | -34,9 % | -21,3 % | -15,3 % | +3,7 % | 144,5 → 130,5 | 235,2 → 206,3 | 495,7 → 608,2 |
| Linux ARM64 | 128 → 105,2 | -17,8 % | -16,6 % | +0,6 % | -4,1 % | 173,3 → 132,6 | 230,3 → 230,6 | 792,7 → 404,7 |
| macOS Intel | 348,8 → 299,9 | -14,0 % | -10,1 % | -6,4 % | -4,5 % | 497,5 → 458,4 | 671,2 → 688,9 | 1,424e+04 → 3,508e+04 |
| macOS Apple Silicon | 84,21 → 75,87 | -13,1 % | -10,0 % | -8,8 % | -6,3 % | 250,4 → 225,4 | 449,3 → 325,5 | 3199 → 4114 |

### R2 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 26,7 → 26,4 | -1,1 % | +0,6 % | -2,0 % | -6,2 % | 35,61 → 35,9 | 56,1 → 54,81 | 137,8 → 120,1 |
| Windows x64 | 85,5 → 86,7 | +2,2 % | +1,5 % | +3,2 % | +6,0 % | 132,8 → 142,8 | 218,5 → 223,7 | 623,6 → 368,2 |
| Linux x64 | 48,11 → 58,68 | -0,0 % | +3,4 % | +0,9 % | -0,4 % | 128,6 → 128 | 204,5 → 203,7 | 1187 → 924,7 |
| Linux ARM64 | 104,8 → 106,1 | +0,5 % | -0,1 % | -2,2 % | -0,9 % | 137 → 130,5 | 236,3 → 229,6 | 623,9 → 2846 |
| macOS Intel | 305,9 → 309,2 | +0,1 % | +1,4 % | +1,2 % | +4,9 % | 414,3 → 418,6 | 492,1 → 516,3 | 2538 → 1,357e+04 |
| macOS Apple Silicon | 60,46 → 60,17 | +0,1 % | -0,4 % | +0,5 % | -1,6 % | 185,1 → 178,4 | 289,4 → 302 | 818 → 863,3 |

### 0.64 → R3 · Node 26.15.1

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 46,4 → 25,8 | -44,4 % | -37,8 % | -42,3 % | -35,0 % | 60,81 → 35,1 | 86 → 55,9 | 442,1 → 304,5 |
| Windows x64 | 102 → 83,4 | -15,4 % | -10,6 % | -10,9 % | -3,4 % | 149,9 → 132,1 | 222,9 → 215,3 | 394,7 → 309,9 |
| Linux x64 | 72,02 → 56,4 | -33,3 % | -12,0 % | -15,0 % | -6,8 % | 131,3 → 111,6 | 222,6 → 197,8 | 1859 → 2025 |
| Linux ARM64 | 128,1 → 104,5 | -18,4 % | -0,3 % | -2,1 % | +0,1 % | 173,7 → 136,5 | 213,9 → 214,2 | 1080 → 723,2 |
| macOS Intel | 398,9 → 350,7 | -13,5 % | -11,4 % | -5,9 % | +1,5 % | 569,3 → 535,7 | 755,9 → 712,7 | 1,147e+04 → 1,28e+05 |
| macOS Apple Silicon | 75,02 → 62,21 | -17,1 % | -11,5 % | -9,5 % | -8,8 % | 237,9 → 207,1 | 390,1 → 396 | 1559 → 4899 |

## 32³

### 0.64 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 13,5 → 8,6 | -36,3 % | -39,0 % | -32,8 % | -22,8 % | 18,01 → 15,6 | 32,3 → 30,51 | 2065 → 1205 |
| Windows x64 | 67,7 → 66,4 | -1,9 % | +0,1 % | +0,8 % | +9,4 % | 98,5 → 99,3 | 112,9 → 119,5 | 363,6 → 357,5 |
| Linux x64 | 35,39 → 33,36 | -4,2 % | -3,3 % | -0,2 % | -1,2 % | 47,64 → 44,52 | 62,78 → 75,11 | 671 → 2256 |
| Linux ARM64 | 50,17 → 47,65 | -5,0 % | -5,3 % | -5,4 % | -0,1 % | 59,94 → 56,71 | 71,04 → 65,82 | 602,6 → 1218 |
| macOS Intel | 183,5 → 183,6 | -0,6 % | -3,9 % | -2,7 % | -2,4 % | 303,8 → 307,1 | 478,3 → 466,7 | 4,253e+04 → 1,752e+04 |
| macOS Apple Silicon | 40,83 → 36,54 | -10,5 % | -8,2 % | -9,7 % | +4,1 % | 110,1 → 101,6 | 164 → 156,5 | 917 → 455,7 |

### R2 → R3 · Node 24

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 9,6 → 9 | -6,7 % | -7,1 % | -7,4 % | -12,4 % | 15,7 → 14,91 | 25,8 → 35,1 | 1602 → 1246 |
| Windows x64 | 66,1 → 66,3 | -0,1 % | +0,2 % | +0,2 % | -0,7 % | 96 → 97,6 | 107,2 → 108,6 | 309,1 → 344,2 |
| Linux x64 | 27,14 → 34,25 | -0,5 % | -0,8 % | +2,3 % | +15,4 % | 43,38 → 43,02 | 56,83 → 61,85 | 408 → 628,7 |
| Linux ARM64 | 49,12 → 49,1 | -3,5 % | -3,3 % | -4,9 % | +0,5 % | 57,55 → 57,86 | 67,88 → 68,04 | 270,1 → 325,9 |
| macOS Intel | 177,4 → 179,2 | +0,5 % | -0,6 % | -2,1 % | -0,2 % | 302,1 → 295,6 | 402,7 → 468,1 | 1,763e+04 → 6454 |
| macOS Apple Silicon | 34,56 → 30,9 | -8,3 % | -6,4 % | -4,5 % | -7,5 % | 82,31 → 83,67 | 145,1 → 142,1 | 941,5 → 2341 |

### 0.64 → R3 · Node 26.15.1

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 13,2 → 8,4 | -36,4 % | -38,4 % | -29,1 % | -27,1 % | 18,21 → 14,01 | 39,3 → 34,51 | 2374 → 995,4 |
| Windows x64 | 64,4 → 63,1 | -1,6 % | -1,2 % | -1,2 % | -5,4 % | 94,1 → 93,01 | 114,4 → 108,8 | 296,9 → 308,4 |
| Linux x64 | 26,34 → 34,31 | +0,9 % | +0,8 % | +0,5 % | -3,1 % | 43,15 → 45,74 | 92,89 → 67,93 | 595,8 → 315,6 |
| Linux ARM64 | 46,29 → 44,23 | -4,4 % | -5,1 % | -4,6 % | -7,8 % | 56,32 → 53,7 | 70,72 → 65,2 | 451,9 → 283,6 |
| macOS Intel | 232,3 → 226,3 | -0,7 % | -1,1 % | -1,0 % | -0,1 % | 339,5 → 346,2 | 528,5 → 528,3 | 5092 → 4848 |
| macOS Apple Silicon | 31,17 → 24,83 | -9,3 % | -10,1 % | -8,3 % | -7,6 % | 102,5 → 93,93 | 162,7 → 151,4 | 1071 → 1200 |

## FFT complexe 4 096 dans le processus natif
Dans le diagnostic MFV2, les deux processus chronomètrent le traitement Rust de la commande après lecture et avant écriture. Le complément comprend notamment les échanges avec Node. Les deux parties sont calculées pour chaque observation avant estimation des percentiles. Cette série distincte de 1 000 mesures ne corrige pas la série principale.
En Linux x64, le P99 de la partie Rust diminue de 2,6 % dans cette série, contre une hausse de 49,4 % pour la commande complète dans la série principale. Les fenêtres sont différentes. Les pics de bout en bout restent à surveiller sous Linux x64 et Windows.

### Traitement Rust · 0.64 → R3

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| Windows x64 | 33,5 → 31,6 | -7,8 % | -4,5 % | -4,3 % | -11,5 % | 46,6 → 46,3 | 66,31 → 57,9 | 87,5 → 90,2 |
| Linux x64 | 25,43 → 22,19 | -12,7 % | -0,5 % | -3,8 % | -2,6 % | 34,79 → 34,32 | 44,91 → 39,87 | 75,08 → 127,6 |
| Linux ARM64 | 41,02 → 40,62 | -1,9 % | +0,9 % | +1,1 % | +0,1 % | 52,81 → 50,36 | 60,41 → 60,83 | 76,32 → 163,4 |
| macOS Intel | 59,2 → 53,72 | -5,2 % | -6,0 % | -4,7 % | -5,1 % | 92 → 87,69 | 144,7 → 137,7 | 1032 → 623,9 |
| macOS Apple Silicon | 30,67 → 28,88 | -6,1 % | -8,0 % | -8,9 % | -3,3 % | 45,95 → 41,88 | 112,4 → 108,7 | 2014 → 1108 |

### Hors traitement Rust · 0.64 → R3

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| Windows x64 | 55 → 55,2 | +0,4 % | +0,0 % | -0,1 % | +8,1 % | 97,51 → 97,41 | 126,2 → 136,4 | 4739 → 414 |
| Linux x64 | 34,12 → 33,47 | -1,9 % | -1,4 % | +0,0 % | +3,3 % | 47,08 → 47,1 | 73,94 → 70,69 | 422,1 → 1656 |
| Linux ARM64 | 56,7 → 57,4 | -0,0 % | +2,0 % | +2,2 % | -0,5 % | 76,94 → 78,27 | 98,38 → 112,9 | 486,9 → 986,3 |
| macOS Intel | 173,2 → 172,1 | -0,6 % | +1,2 % | +11,4 % | -2,2 % | 282,1 → 314,4 | 479,6 → 511,5 | 1,626e+04 → 8047 |
| macOS Apple Silicon | 26,21 → 26,65 | -1,1 % | +3,3 % | -0,7 % | -6,6 % | 61,31 → 68,34 | 119,8 → 128,6 | 593,7 → 480,1 |

### Aller-retour · 0.64 → R3

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| Windows x64 | 88 → 86,7 | -2,9 % | -1,8 % | -1,5 % | -0,6 % | 144,1 → 141,9 | 177,2 → 176,1 | 4782 → 452,9 |
| Linux x64 | 61,13 → 56,74 | -7,2 % | -2,9 % | -1,9 % | +4,8 % | 79,64 → 78,15 | 118,4 → 106,9 | 445,1 → 1721 |
| Linux ARM64 | 100,4 → 100,6 | -1,2 % | -0,2 % | +2,6 % | +1,9 % | 124,7 → 125 | 149,9 → 164,2 | 545 → 1039 |
| macOS Intel | 229,7 → 225,1 | -2,0 % | +1,7 % | +6,1 % | -2,4 % | 353 → 379,9 | 563,4 → 624,3 | 1,637e+04 → 8136 |
| macOS Apple Silicon | 59,94 → 58,17 | -3,4 % | -2,0 % | -8,5 % | +0,5 % | 125,1 → 109,8 | 206,2 → 208 | 2261 → 1242 |

## FFT 4 096 et ramasse-miettes Node sur Linux x64
Pour chaque version et chaque campagne, le tableau donne le nombre de commandes qui chevauchent un événement de ramasse-miettes parmi les 1 200 appels, puis parmi les appels atteignant leur P99. Le banc instrumenté enregistre les intervalles Node. La séquence AB commence par A puis alterne, BA inverse la parité et la troisième série change la parité tous les douze tours. La version qui reçoit le plus d’événements peut changer selon le passage et l’ordre. Le recouvrement ne prouve pas une cause unique. Les séries longues à 2 000 appels ne comportent pas ces marques. Leurs pointes sont conservées sans correction.

| Campagne · fichier | P50 µs | P95 µs | P99 µs | Maximum µs | GC | GC au-delà du P99 inclus |
|---|---|---|---|---|---|---|
| 1 · critical-native · v24.22.3 | 55,98 → 55,85 | 91,57 → 76,26 | 231,9 → 87,31 | 270,2 → 126,9 | — | — |
| 1 · critical-rc2 · v24.22.3 | 63,72 → 61,49 | 94,21 → 80,46 | 246,7 → 93,51 | 366,4 → 1936 | — | — |
| 1 · critical-stable · v26.15.1 | 63,39 → 62,17 | 84,27 → 97,68 | 96,29 → 249 | 127,2 → 574,6 | — | — |
| 1 · gc-AB · v24.22.3 | 69,83 → 68,1 | 102,5 → 326 | 322,5 → 406,7 | 2057 → 1406 | 4 → 159 | 4 → 9 |
| 1 · gc-BA · v24.22.3 | 68,67 → 68,02 | 103,6 → 341,8 | 272,7 → 448 | 1462 → 1162 | 6 → 158 | 6 → 8 |
| 1 · gc-rotate · v24.22.3 | 68,19 → 67,4 | 292,3 → 281 | 374 → 350 | 3627 → 480,2 | 86 → 79 | 9 → 12 |
| 2 · critical-native · v24.22.3 | 55,04 → 48,54 | 80,45 → 76,4 | 110,8 → 165,5 | 1089 → 305,4 | — | — |
| 2 · critical-rc2 · v24.22.3 | 58,96 → 57,69 | 76,81 → 80,27 | 197,1 → 239,3 | 678,9 → 451,9 | — | — |
| 2 · critical-stable · v26.15.1 | 49,89 → 49,73 | 69,73 → 67,65 | 95,54 → 88,17 | 279,2 → 227,7 | — | — |
| 2 · gc-AB · v24.22.3 | 64,28 → 62,27 | 87,27 → 240,2 | 114,2 → 280,6 | 348,8 → 996,1 | 4 → 158 | 4 → 11 |
| 2 · gc-BA · v24.22.3 | 64,11 → 57,8 | 241,3 → 81,67 | 281,5 → 108,5 | 1517 → 299 | 158 → 1 | 10 → 1 |
| 2 · gc-rotate · v24.22.3 | 66,5 → 62,94 | 227,5 → 227,2 | 282,3 → 275,4 | 3533 → 728,3 | 82 → 82 | 10 → 12 |
| 3 · critical-native · v24.22.3 | 37,16 → 41,81 | 59,91 → 124,9 | 88,74 → 243,2 | 316,5 → 408,9 | — | — |
| 3 · critical-rc2 · v24.22.3 | 44,88 → 46,33 | 58,06 → 106,6 | 77,08 → 210,7 | 463,1 → 334 | — | — |
| 3 · critical-stable · v26.15.1 | 38,77 → 46,12 | 57,54 → 110,2 | 96,84 → 237,9 | 337,2 → 478,7 | — | — |
| 3 · gc-AB · v24.22.3 | 51,24 → 47,14 | 234,9 → 68,52 | 282,7 → 140,3 | 464,1 → 913,5 | 159 → 4 | 11 → 4 |
| 3 · gc-BA · v24.22.3 | 48,47 → 47,58 | 69,38 → 238 | 126,9 → 306,1 | 2899 → 701,4 | 5 → 159 | 5 → 11 |
| 3 · gc-rotate · v24.22.3 | 48,72 → 47,22 | 211,1 → 216 | 292,4 → 321,9 | 850,9 → 779,6 | 80 → 82 | 8 → 10 |

Le témoin est la 0.64 sauf pour critical-rc2 où il s’agit de la révision 2. La version exacte de Node accompagne chaque mesure. Le fichier critical-stable utilise Node 26.15.1.

## Alternance de trois tailles de FFT sous Windows
Diagnostic local supplémentaire. À chaque appel, trois signaux changent. La commande enchaîne les FFT et IFFT sur 997, 1 025 et 4 096 points. Les trois spectres et les trois reconstructions sont contrôlés après chaque appel, y compris les 500 appels de chauffe. Trois séries de 2 000 appels par moteur, ordre des tailles et des versions inversé au deuxième passage. Ce cas mesure aussi la préparation, la concaténation et la session. Il ne remplace aucune FFT isolée.

### R2 → R3 · six transformations par appel

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 622 → 302,9 | -51,3 % | -50,0 % | -49,1 % | -49,9 % | 896,2 → 470,4 | 1161 → 563,7 | 5469 → 2862 |
| Windows x64 | 656 → 356,6 | -46,6 % | -43,3 % | -42,0 % | -39,1 % | 1005 → 595,8 | 1208 → 771,4 | 5237 → 2572 |

## Worker et latences extrêmes

### Commande fixe 256³ · 0.64 → R3

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | 54 → 55 | +0,0 % | +0,1 % | -2,3 % | -0,8 % | 88 → 86 | 127,1 → 131 | 2936 → 2797 |
| Windows x64 | 55 → 56 | +0,0 % | +0,0 % | -3,7 % | +1,7 % | 95,05 → 89 | 129,1 → 136 | 1415 → 1492 |
| Linux x64 | 37 → 37 | +0,0 % | -2,0 % | +2,1 % | -6,5 % | 51,1 → 49 | 92,02 → 77,06 | 2139 → 2066 |
| Linux ARM64 | 55 → 54 | +0,0 % | +0,0 % | +0,0 % | +12,6 % | 73,05 → 72,05 | 128 → 141 | 2029 → 1838 |
| macOS Intel | 218 → 222 | +0,0 % | -0,4 % | +1,0 % | +10,1 % | 303 → 306 | 377 → 440,1 | 5419 → 6049 |
| macOS Apple Silicon | 27 → 28 | +3,2 % | -0,2 % | +9,1 % | +10,4 % | 58,05 → 58,05 | 105 → 115,2 | 1141 → 2297 |

### Hausses au P95 · Séries longues contre 0.64

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| Windows x64 · fft-4096-complex | 89,4 → 87 | -2,7 % | +3,1 % | +12,4 % | +58,8 % | 132,9 → 133,9 | 152,4 → 167,3 | 524,8 → 474,6 |
| macOS Apple Silicon · fft-4096-complex | 90,6 → 89,62 | -1,2 % | +4,6 % | +10,4 % | +9,6 % | 186,1 → 205,5 | 216,8 → 298,7 | 4353 → 6015 |
| Windows x64 · fft-1025-real | 76,4 → 75,7 | -0,3 % | -0,3 % | +1,1 % | +0,7 % | 116,7 → 117,2 | 148,8 → 166,5 | 324,7 → 302,6 |
| Windows x64 · shape-32x32x32 | 67,7 → 66,4 | -1,9 % | +0,1 % | +0,8 % | +9,4 % | 98,5 → 99,3 | 112,9 → 119,5 | 363,6 → 357,5 |
| Linux ARM64 · rows-3-auto | 128 → 105,2 | -17,8 % | -16,6 % | +0,6 % | -4,1 % | 173,3 → 132,6 | 230,3 → 230,6 | 792,7 → 404,7 |
| macOS Apple Silicon · fft-1025-real | 65,17 → 64,29 | -2,3 % | -0,3 % | +0,1 % | +4,5 % | 155,1 → 155,4 | 185,6 → 201,1 | 2728 → 1134 |
| Windows x64 · fft-997-complex | 78,5 → 78 | -0,6 % | -0,2 % | +0,0 % | -0,5 % | 114,5 → 115,5 | 152,7 → 164,5 | 276,7 → 696,6 |

### Hausses au P95 · Séries longues contre R2

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| Linux x64 · shape-384x64x32 | 36,47 → 42,41 | +14,1 % | +0,8 % | +5,8 % | -5,2 % | 137,9 → 127,7 | 200,6 → 202,3 | 877,6 → 972,2 |
| Linux x64 · fft-4096-complex | 58,96 → 57,69 | -2,2 % | +1,6 % | +4,5 % | +21,4 % | 76,81 → 80,46 | 197,1 → 210,7 | 678,9 → 1936 |
| Windows x64 · rows-3-auto | 85,5 → 86,7 | +2,2 % | +1,5 % | +3,2 % | +6,0 % | 132,8 → 142,8 | 218,5 → 223,7 | 623,6 → 368,2 |
| macOS Intel · shape-256x256x256 | 465,2 → 472,4 | +1,5 % | +2,1 % | +2,5 % | +4,8 % | 575,8 → 590 | 688,3 → 721,4 | 1,948e+04 → 2,924e+04 |
| Linux x64 · shape-32x32x32 | 27,14 → 34,25 | -0,5 % | -0,8 % | +2,3 % | +15,4 % | 43,38 → 43,02 | 56,83 → 61,85 | 408 → 628,7 |
| Windows x64 · shape-256x256x256 | 141,4 → 137,8 | -6,0 % | +1,5 % | +1,9 % | +2,0 % | 257,1 → 184,5 | 294 → 268,5 | 969,5 → 549,7 |
| macOS Intel · shape-384x64x32 | 213,2 → 216,3 | +0,1 % | +0,3 % | +1,5 % | -0,6 % | 351,5 → 356,6 | 448,8 → 440,8 | 1903 → 938,7 |
| Linux x64 · shape-512x64x32 | 34,75 → 34,69 | +4,4 % | +3,2 % | +1,4 % | +0,2 % | 125 → 125,7 | 182,9 → 183,2 | 707,5 → 553,1 |
| macOS Intel · fft-4096-complex | 250 → 250,8 | +0,1 % | +0,4 % | +1,4 % | +6,8 % | 355,3 → 366 | 446,7 → 492 | 4270 → 1983 |
| Windows x64 · fft-997-complex | 77,3 → 77,5 | +0,6 % | -0,2 % | +1,3 % | -0,8 % | 111,4 → 112,9 | 141,5 → 139,7 | 318,4 → 262,2 |
| macOS Intel · rows-3-auto | 305,9 → 309,2 | +0,1 % | +1,4 % | +1,2 % | +4,9 % | 414,3 → 418,6 | 492,1 → 516,3 | 2538 → 1,357e+04 |
| macOS Intel · shape-512x64x32 | 235,1 → 235,4 | +0,0 % | -2,3 % | +1,2 % | +2,2 % | 459,5 → 468,6 | 702,9 → 616,4 | 1,395e+04 → 1,252e+04 |
| WebAssembly SIMD · fft-997-complex | 41,3 → 41,2 | +0,5 % | +0,5 % | +1,1 % | -1,0 % | 52,21 → 53,06 | 84,2 → 84,6 | 292,5 → 161,1 |
| WebAssembly SIMD · fft-1025-real | 51,7 → 52,1 | +0,6 % | +0,2 % | +1,0 % | -0,2 % | 64,61 → 62,5 | 96,4 → 93,51 | 246,2 → 184,4 |
| Windows x64 · fft-1025-real | 74,1 → 75 | +1,6 % | +0,5 % | +0,9 % | +1,8 % | 108,1 → 108 | 167,7 → 127,1 | 284,3 → 291,4 |
| Linux x64 · rows-3-auto | 48,11 → 58,68 | -0,0 % | +3,4 % | +0,9 % | -0,4 % | 128,6 → 128 | 204,5 → 203,7 | 1187 → 924,7 |
| Windows x64 · shape-512x64x32 | 67,5 → 68,8 | +1,9 % | +3,3 % | +0,7 % | -1,6 % | 162,9 → 163,9 | 195,4 → 203 | 311,5 → 411,2 |
| macOS Apple Silicon · rows-3-auto | 60,46 → 60,17 | +0,1 % | -0,4 % | +0,5 % | -1,6 % | 185,1 → 178,4 | 289,4 → 302 | 818 → 863,3 |
| Linux ARM64 · fft-1025-real | 71,61 → 70,42 | -0,1 % | -0,1 % | +0,5 % | +1,7 % | 85,27 → 85,65 | 97,1 → 109,7 | 311,8 → 282,9 |
| Windows x64 · shape-32x32x32 | 66,1 → 66,3 | -0,1 % | +0,2 % | +0,2 % | -0,7 % | 96 → 97,6 | 107,2 → 108,6 | 309,1 → 344,2 |
| Linux ARM64 · shape-384x64x32 | 72,71 → 71,65 | -1,5 % | -3,8 % | +0,2 % | -0,2 % | 168,1 → 97,84 | 207 → 206,6 | 282,9 → 268,4 |
| Linux x64 · fft-1025-real | 32,96 → 33,53 | +1,7 % | +1,6 % | +0,2 % | -10,6 % | 52,86 → 55,09 | 136,4 → 69,69 | 405,7 → 316,6 |
| macOS Intel · fft-997-complex | 218 → 220,8 | +0,1 % | +1,3 % | +0,1 % | -0,6 % | 323,3 → 323,6 | 404,7 → 402,1 | 1830 → 6767 |

### Hausses au P95 · Séries courtes contre 0.64

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| Linux ARM64 · shape-384x64x32 | 111,2 → 78 | -29,7 % | -29,5 % | +30,0 % | +7,3 % | 131,6 → 172,9 | 182,1 → 195,4 | 252,7 → 275,1 |
| Linux x64 · rows-1-full | 183,7 → 238,9 | +18,5 % | +19,8 % | +25,5 % | +31,4 % | 247,9 → 295,7 | 257,7 → 399,1 | 356,9 → 450,5 |
| WebAssembly SIMD · shape-16x16x16 | 44,15 → 43,85 | +1,5 % | +5,9 % | +21,2 % | -11,3 % | 69,83 → 84,66 | 178,3 → 325,4 | 5834 → 1358 |
| macOS Intel · fft-997-complex | 235,8 → 261 | +1,5 % | +5,7 % | +17,4 % | -6,4 % | 336,9 → 395,5 | 508,7 → 476,3 | 818,9 → 3,739e+04 |
| Linux x64 · fft-997-complex | 44,05 → 43,67 | +0,2 % | +1,8 % | +16,8 % | +14,9 % | 54,84 → 64,85 | 103,7 → 128,3 | 306,8 → 274,4 |
| macOS Intel · spare-997-free | 241,8 → 250,9 | +1,2 % | +21,4 % | +16,8 % | +23,8 % | 481,6 → 530,5 | 952,3 → 1179 | 1,863e+04 → 2,941e+04 |
| macOS Apple Silicon · shape-16x16x16 | 38,92 → 38,65 | -0,7 % | +5,9 % | +16,3 % | +9,0 % | 87,71 → 103,7 | 204,7 → 223,2 | 541,1 → 846,5 |
| Linux x64 · fft-512-real | 38,52 → 37,51 | -2,6 % | +0,7 % | +16,2 % | +36,2 % | 52,06 → 52,13 | 58,12 → 79,13 | 260,6 → 257,8 |
| Linux ARM64 · columns | 131,1 → 111,9 | -14,6 % | -9,7 % | +15,7 % | +3,7 % | 173,3 → 174,7 | 227,2 → 205,9 | 269,5 → 273,7 |
| Linux x64 · spare-997-free | 36,75 → 50,07 | +36,2 % | +15,1 % | +13,8 % | +108,4 % | 51,55 → 58,65 | 60,08 → 148,1 | 1275 → 217 |
| macOS Apple Silicon · fft-512-complex | 31,69 → 32,62 | +3,0 % | +5,5 % | +13,7 % | -9,1 % | 87,45 → 108,5 | 141,8 → 128,9 | 340,3 → 341,3 |
| Linux x64 · fft-1000-real | 29,66 → 29,1 | -1,9 % | +8,1 % | +13,4 % | +201,2 % | 41,16 → 52,28 | 50,45 → 222,1 | 247,8 → 294,7 |
| Windows x64 · rows-4-full | 326,5 → 352,7 | +8,0 % | +11,3 % | +13,0 % | +3,3 % | 572,7 → 603,7 | 665,4 → 686,8 | 769,9 → 789,6 |
| Windows x64 · fft-2048-real | 74,6 → 73 | -2,4 % | +2,2 % | +12,4 % | +7,0 % | 90,8 → 90,12 | 161,7 → 181,3 | 189 → 222 |
| Windows x64 · rows-16-full | 276,5 → 275,6 | -0,3 % | +3,4 % | +10,6 % | +8,7 % | 368,9 → 362,9 | 516,3 → 501 | 634,6 → 666,9 |
| Linux ARM64 · position-middle | 147,4 → 109,6 | -25,6 % | -21,9 % | +10,0 % | -1,0 % | 182,1 → 200,7 | 219,9 → 217,9 | 245 → 242 |
| macOS Intel · fft-1000-real | 205,1 → 201,3 | +1,2 % | +3,7 % | +9,8 % | +15,4 % | 287,8 → 301,8 | 346,6 → 383,6 | 2899 → 1610 |
| Linux x64 · fft-315-complex | 37,15 → 36,89 | -0,0 % | +0,8 % | +9,6 % | +9,6 % | 46,72 → 53,52 | 56,27 → 65,08 | 186,9 → 203 |
| macOS Apple Silicon · fft-2048-real | 41,31 → 38,17 | -2,1 % | +2,6 % | +8,9 % | +7,6 % | 73,5 → 72,51 | 148,3 → 139,9 | 277,5 → 296,8 |
| WebAssembly SIMD · spare-2048-held | 22,15 → 21,7 | +2,2 % | +5,2 % | +8,6 % | +7,2 % | 32,56 → 35,42 | 44,36 → 50,17 | 64,4 → 73,3 |
| Linux ARM64 · fft-512-real | 49,92 → 49,19 | +0,1 % | +1,4 % | +8,4 % | +154,6 % | 60,02 → 65,51 | 76,49 → 109,1 | 87,82 → 252,7 |
| macOS Apple Silicon · fft-1024-real | 34,52 → 34,65 | +0,5 % | +2,0 % | +8,3 % | +5,9 % | 84,98 → 115,4 | 153,5 → 175 | 256,7 → 278,3 |
| Linux ARM64 · rows-4-auto | 139,6 → 111,5 | -18,7 % | +17,9 % | +8,3 % | +3,1 % | 202,1 → 218,8 | 218 → 236,1 | 259,8 → 276,3 |
| macOS Apple Silicon · rows-1-full | 240,9 → 240,8 | -1,0 % | -2,6 % | +8,2 % | -2,1 % | 378,6 → 338,1 | 583,5 → 571,4 | 705,5 → 757,2 |
| Linux ARM64 · shape-512x64x32 | 116,9 → 75,87 | -35,1 % | -31,2 % | +8,2 % | -1,7 % | 186,5 → 201,8 | 212,3 → 251 | 565,1 → 348,8 |
| macOS Apple Silicon · fft-315-complex | 33,23 → 34 | +1,0 % | +4,8 % | +8,1 % | +0,8 % | 75,46 → 92,24 | 140 → 136,2 | 184,2 → 195,5 |
| WebAssembly SIMD · rows-16-auto | 100,5 → 89,2 | -11,2 % | -2,7 % | +8,0 % | +6,7 % | 122,1 → 131,4 | 139,8 → 143,2 | 603,9 → 521,4 |
| Windows x64 · rows-8-full | 296,6 → 325,6 | +17,1 % | +23,3 % | +7,9 % | +9,2 % | 507,6 → 529,1 | 535,3 → 549,6 | 610,7 → 739,4 |
| Windows x64 · fft-512-complex | 64 → 63,7 | -0,5 % | -0,8 % | +7,7 % | -23,9 % | 76,51 → 73,71 | 109,5 → 83,37 | 228,4 → 110,9 |
| WebAssembly SIMD · fft-1024-complex | 15,9 → 16,15 | +4,4 % | +15,2 % | +7,5 % | +12,0 % | 26,15 → 29,95 | 37,34 → 37,82 | 189,4 → 75,4 |
| macOS Apple Silicon · axis-2 | 198,9 → 189,1 | -1,6 % | +0,3 % | +7,3 % | -10,4 % | 412,2 → 463,9 | 686,6 → 530,7 | 1660 → 800,6 |
| Windows x64 · shape-32x32x32 | 72,85 → 72,2 | -0,9 % | +0,9 % | +7,2 % | +5,4 % | 118,7 → 118 | 164 → 137,6 | 243,7 → 250,4 |
| macOS Intel · fft-2048-complex | 246,9 → 237 | -1,3 % | +0,9 % | +7,0 % | +21,8 % | 321 → 308,6 | 585,8 → 569 | 1134 → 815,4 |
| Windows x64 · fft-1000-complex | 69,6 → 69,1 | -0,7 % | +7,2 % | +6,7 % | +60,1 % | 81,16 → 107,8 | 104,5 → 148,5 | 186,1 → 237,8 |
| WebAssembly SIMD · fft-512-real | 16,65 → 20 | +6,0 % | +7,4 % | +6,5 % | +12,4 % | 43,99 → 43,75 | 64,5 → 61,67 | 1288 → 939,4 |
| Windows x64 · fft-4096-real | 82,35 → 80 | -3,4 % | +3,7 % | +6,3 % | +7,5 % | 113,5 → 120,7 | 172,8 → 185,7 | 197 → 208,8 |
| Linux ARM64 · fft-512-complex | 50,91 → 50,06 | -1,7 % | +4,2 % | +6,1 % | -61,7 % | 61,21 → 65,76 | 115,5 → 179 | 1715 → 259,2 |
| Linux x64 · rows-16-auto | 85,38 → 76,48 | -10,4 % | +9,4 % | +6,1 % | +2,9 % | 139,5 → 157,5 | 252,3 → 225,3 | 1469 → 1392 |
| Windows x64 · rows-32-full | 283,2 → 281,5 | +0,6 % | +1,5 % | +6,0 % | +11,9 % | 327 → 346,5 | 400,2 → 476,1 | 545,8 → 634,7 |
| macOS Intel · rows-12-full | 562 → 565 | +0,5 % | -2,1 % | +5,9 % | -1,6 % | 770,9 → 759,9 | 918,4 → 818,3 | 2069 → 1592 |
| macOS Apple Silicon · dense | 295,8 → 321,7 | +1,1 % | +2,9 % | +5,7 % | -0,3 % | 727,1 → 781,4 | 745,5 → 843,5 | 1556 → 1904 |
| WebAssembly SIMD · fft-315-real | 19,65 → 20,9 | +6,2 % | -6,5 % | +5,6 % | -4,0 % | 35,12 → 37,34 | 62,67 → 65,19 | 149,4 → 119,3 |
| Linux x64 · shape-96x96x96 | 66,48 → 57,4 | -13,7 % | -8,9 % | +5,6 % | +12,6 % | 143,5 → 151,6 | 175,3 → 232,8 | 218,5 → 358,1 |
| Linux x64 · shape-32x32x32 | 45,68 → 44,07 | -1,7 % | +0,9 % | +5,6 % | +144,6 % | 65,81 → 69,49 | 88,15 → 187,4 | 230,4 → 309,8 |
| Windows x64 · fft-512-real | 64,65 → 64,4 | -0,4 % | +9,1 % | +5,3 % | -4,4 % | 80,9 → 85,2 | 92,24 → 101,1 | 247,3 → 241,9 |
| Windows x64 · spare-997-free | 80,5 → 80,35 | -0,6 % | +2,4 % | +5,2 % | +7,0 % | 101,4 → 107,1 | 117,5 → 132,3 | 188 → 230,1 |
| macOS Intel · fft-4096-complex | 291,5 → 294,8 | -1,6 % | +5,5 % | +5,2 % | +9,4 % | 377,2 → 462,8 | 647,5 → 658,4 | 6984 → 4,786e+04 |
| WebAssembly SIMD · fft-1000-real | 30,1 → 31,6 | +5,0 % | +3,6 % | +5,1 % | +7,1 % | 57,19 → 62,11 | 71,58 → 78,64 | 87,5 → 978,2 |
| Windows x64 · spare-2048-free | 104,7 → 102,9 | -1,6 % | -0,3 % | +4,9 % | +18,4 % | 124,5 → 125,5 | 164,2 → 196,4 | 246,3 → 236,9 |
| Windows x64 · rows-12-full | 279,2 → 279,4 | +0,1 % | +11,5 % | +4,9 % | -7,3 % | 427,7 → 502,3 | 618,4 → 532,4 | 710,2 → 711,9 |
| macOS Apple Silicon · column | 77,54 → 65,35 | -10,3 % | -2,9 % | +4,8 % | -10,5 % | 167,3 → 189,7 | 223,9 → 324,3 | 863,3 → 1386 |
| Linux ARM64 · shape-1024x64x32 | 156,1 → 92,05 | -41,0 % | -40,3 % | +4,7 % | +4,7 % | 189,9 → 191,3 | 212,3 → 208,8 | 257,1 → 244,3 |
| macOS Apple Silicon · fft-997-real | 53,56 → 53,04 | -1,0 % | +5,1 % | +4,7 % | +34,2 % | 106,7 → 155,4 | 171,2 → 229,9 | 797,9 → 318,3 |
| Windows x64 · rows-16-auto | 129,9 → 117,6 | -9,5 % | -0,8 % | +4,5 % | +3,1 % | 189,9 → 185,7 | 231,3 → 238,5 | 314,5 → 562,4 |
| Linux ARM64 · fft-2048-real | 64,91 → 64,15 | -1,5 % | -0,7 % | +4,4 % | +6,8 % | 80,61 → 80,38 | 183,2 → 181,1 | 287,5 → 257,4 |
| Windows x64 · position-last | 125,1 → 105,3 | -16,8 % | -3,1 % | +4,2 % | -6,7 % | 196,3 → 190,2 | 245,9 → 233,5 | 268,9 → 319,9 |
| macOS Intel · rows-8-full | 537,8 → 529,5 | -1,4 % | -0,1 % | +4,0 % | -6,0 % | 708,3 → 758,7 | 828,9 → 779,1 | 1062 → 1060 |
| Linux x64 · columns | 69,61 → 52,76 | -19,7 % | -5,7 % | +3,8 % | -2,6 % | 137,5 → 156,5 | 186 → 195,2 | 336,6 → 257,6 |
| Linux ARM64 · position-last | 137,5 → 100 | -27,3 % | -15,8 % | +3,8 % | +6,0 % | 201,8 → 198,6 | 232,1 → 229,1 | 255,4 → 270,7 |
| Linux ARM64 · rows-1-full | 323,6 → 322,4 | -0,4 % | +2,0 % | +3,7 % | +10,7 % | 347,5 → 369,2 | 358,2 → 396,6 | 373,1 → 462,3 |
| Linux ARM64 · fft-1024-complex | 60,7 → 60,77 | +0,3 % | +0,1 % | +3,7 % | -57,0 % | 72,13 → 69,22 | 169 → 72,58 | 224,3 → 270,5 |
| macOS Intel · spare-2048-free | 245,9 → 229,8 | -2,7 % | -3,3 % | +3,7 % | +49,4 % | 333,8 → 557,3 | 1068 → 6530 | 9830 → 4,977e+04 |
| Linux ARM64 · rows-3-auto | 135,4 → 109 | -19,5 % | -12,1 % | +3,7 % | +3,5 % | 196 → 203,2 | 216,9 → 224,5 | 275,1 → 282,2 |
| Linux x64 · rows-3-full | 179,6 → 187,1 | -1,6 % | +2,1 % | +3,5 % | -0,8 % | 203,1 → 212,1 | 233,9 → 242,1 | 397,3 → 347,8 |
| WebAssembly SIMD · rows-3-full | 380,7 → 384,2 | +0,9 % | +2,5 % | +3,5 % | +10,2 % | 435,6 → 456,1 | 714,3 → 731 | 774,3 → 877,5 |
| WebAssembly SIMD · rows-16-full | 388,6 → 393,8 | +0,3 % | +0,8 % | +3,4 % | +3,0 % | 434 → 438,2 | 454,6 → 449,3 | 742,5 → 708,8 |
| macOS Apple Silicon · fft-4096-real | 65,02 → 66,1 | -1,5 % | -2,3 % | +3,4 % | -9,0 % | 185,7 → 164,7 | 292,4 → 259,8 | 506,4 → 326,5 |
| WebAssembly SIMD · axis-1 | 102,1 → 104,9 | +2,7 % | +4,1 % | +3,3 % | +9,7 % | 163,3 → 168,8 | 178,1 → 191,9 | 222,3 → 237,8 |
| Windows x64 · seed-56 | 119,6 → 108,2 | -10,3 % | +1,2 % | +3,3 % | -1,5 % | 180,5 → 183 | 247,5 → 220,6 | 425,9 → 270,4 |
| macOS Intel · rows-32-auto | 490,2 → 493,4 | -1,2 % | -1,1 % | +3,3 % | +36,8 % | 858,3 → 1099 | 1094 → 1496 | 9638 → 1,423e+04 |
| WebAssembly SIMD · fft-1024-real | 16,15 → 15,95 | +1,9 % | +3,4 % | +3,1 % | -4,3 % | 29,81 → 30,73 | 41,4 → 37,65 | 71 → 58,7 |
| Windows x64 · rows-1-full | 572,9 → 560,4 | +1,5 % | +0,5 % | +3,0 % | -0,3 % | 677,4 → 649,8 | 764,2 → 719,9 | 880,8 → 957 |
| Linux x64 · shape-512x64x32 | 69,98 → 47,34 | -46,2 % | -34,5 % | +2,8 % | -6,9 % | 158,7 → 140,7 | 175,6 → 157,4 | 259,6 → 260,7 |
| Windows x64 · rows-64-full | 307 → 304 | -1,3 % | -0,1 % | +2,7 % | +0,4 % | 354,4 → 364,1 | 368,5 → 418,8 | 511 → 586,1 |
| WebAssembly SIMD · spare-997-held | 41,9 → 42,55 | +2,1 % | +7,4 % | +2,7 % | -1,3 % | 49,25 → 49,43 | 83,49 → 82,42 | 94,9 → 87,8 |
| macOS Intel · fft-4096-real | 282,2 → 277,3 | -1,7 % | -3,0 % | +2,7 % | +20,5 % | 398,9 → 409,6 | 545,3 → 638,4 | 1711 → 2032 |
| WebAssembly SIMD · fft-2048-complex | 23,65 → 23,8 | +0,6 % | +1,0 % | +2,7 % | +2,7 % | 32,43 → 31,26 | 42,23 → 34,46 | 69,4 → 79,1 |
| macOS Apple Silicon · spare-2048-free | 53,79 → 50,46 | -1,4 % | +0,7 % | +2,6 % | +15,6 % | 127,7 → 157,5 | 211,3 → 259,3 | 602,7 → 1419 |
| Linux ARM64 · fft-1024-real | 59,18 → 59,67 | +0,9 % | +2,0 % | +2,6 % | -57,9 % | 68,12 → 67,04 | 85,88 → 70,69 | 244,2 → 244,8 |
| macOS Apple Silicon · fft-2048-complex | 54,13 → 54,04 | -0,2 % | +8,8 % | +2,6 % | +0,6 % | 138,2 → 141,7 | 154,4 → 161,6 | 424,4 → 452,9 |
| Linux ARM64 · rows-24-auto | 177 → 166,5 | -4,4 % | -0,6 % | +2,6 % | +5,9 % | 201,9 → 201,8 | 216 → 211,7 | 230,4 → 249,4 |
| macOS Apple Silicon · rows-64-full | 280,4 → 291,7 | +2,9 % | +1,8 % | +2,5 % | +11,1 % | 676,7 → 707,9 | 758,4 → 842,2 | 2923 → 4244 |
| Linux ARM64 · axis-1 | 163,6 → 163,1 | -0,1 % | +1,9 % | +2,4 % | +1,1 % | 188,2 → 188,2 | 210,9 → 202,8 | 299,2 → 268,3 |
| Linux ARM64 · fft-1025-real | 75,13 → 74,53 | -0,8 % | +0,7 % | +2,3 % | -50,4 % | 91,69 → 84,86 | 188,9 → 100,2 | 309,5 → 296,8 |
| Linux ARM64 · fft-4096-real | 93,61 → 88,08 | -5,9 % | -6,8 % | +2,2 % | -0,3 % | 119,7 → 112,4 | 195 → 192,5 | 242,8 → 313,6 |
| Linux ARM64 · fft-1025-complex | 83,36 → 80,34 | -2,2 % | -1,4 % | +2,2 % | +75,5 % | 92,58 → 93,58 | 104,3 → 124,4 | 294,7 → 268,4 |
| macOS Intel · fft-1025-real | 216,3 → 217,3 | +0,5 % | -3,0 % | +1,9 % | -0,7 % | 279,1 → 313,2 | 381,6 → 378,9 | 966,6 → 887,9 |
| WebAssembly SIMD · rows-48-full | 413,3 → 419,5 | +0,9 % | +0,4 % | +1,9 % | +2,3 % | 464,7 → 473,6 | 611,2 → 698,2 | 900,9 → 1389 |
| macOS Apple Silicon · fft-315-real | 31,52 → 31,65 | +0,3 % | -5,4 % | +1,9 % | +2,5 % | 61,77 → 67,25 | 128,4 → 122,2 | 142,4 → 181,2 |
| Linux x64 · column | 67,33 → 52,11 | -15,8 % | -15,2 % | +1,9 % | +6,3 % | 128,2 → 161,1 | 144,6 → 188,3 | 351,1 → 280 |
| macOS Apple Silicon · fft-4096-complex | 65,94 → 63,33 | -3,4 % | +2,6 % | +1,9 % | -12,9 % | 202,1 → 205,9 | 288,6 → 244,1 | 694,7 → 323,5 |
| Linux ARM64 · rows-8-auto | 133,6 → 112,1 | -15,5 % | -18,4 % | +1,8 % | -0,0 % | 191,7 → 201,7 | 210,1 → 227,4 | 333,5 → 252,7 |
| macOS Intel · fft-512-real | 220,3 → 217,7 | -1,2 % | +7,0 % | +1,8 % | +38,6 % | 331,6 → 337,6 | 496,9 → 1271 | 2,182e+04 → 1,172e+04 |
| Windows x64 · rows-24-full | 280,1 → 278,3 | -0,8 % | +5,0 % | +1,8 % | -4,5 % | 334,3 → 362,9 | 462,5 → 441,7 | 636,3 → 520,1 |
| Linux ARM64 · spare-2048-held | 60,81 → 60,69 | -1,1 % | -0,6 % | +1,8 % | +0,9 % | 80,06 → 74,42 | 175,1 → 159,9 | 206,6 → 244,2 |
| Linux x64 · spare-2048-free | 45,07 → 43,58 | -3,1 % | -0,9 % | +1,7 % | -10,6 % | 69,25 → 56,67 | 192,4 → 150,4 | 250,4 → 227,9 |
| macOS Intel · rows-16-full | 682,6 → 641,6 | +0,1 % | +2,8 % | +1,7 % | +3,0 % | 790,3 → 784 | 911,1 → 938,5 | 6170 → 2508 |
| WebAssembly SIMD · rows-48-auto | 436,4 → 442,5 | +1,4 % | +2,0 % | +1,7 % | +1,4 % | 478,1 → 488 | 537,3 → 545 | 590,5 → 1153 |
| Linux ARM64 · rows-16-auto | 157,2 → 141,2 | -10,2 % | +2,8 % | +1,7 % | -2,9 % | 207,3 → 213,6 | 229,8 → 223 | 2358 → 656,1 |
| macOS Apple Silicon · rows-64-auto | 319,1 → 315,6 | -1,1 % | +1,5 % | +1,7 % | +2,8 % | 776,8 → 794,3 | 827 → 875,4 | 915,3 → 1037 |
| Linux ARM64 · rows-32-full | 320,4 → 326,2 | +0,5 % | +0,7 % | +1,5 % | +0,4 % | 344,9 → 350,2 | 353,3 → 354,8 | 402 → 475,2 |
| Linux ARM64 · fft-315-complex | 46,04 → 46,04 | +0,0 % | +1,3 % | +1,4 % | +13,0 % | 60,16 → 60,51 | 64,99 → 65,82 | 84,44 → 253,8 |
| WebAssembly SIMD · fft-997-real | 42,2 → 41,1 | -1,5 % | +5,8 % | +1,2 % | +3,8 % | 70,79 → 82,8 | 96,85 → 102,8 | 234,2 → 120,7 |
| macOS Apple Silicon · rows-3-full | 253,5 → 249,4 | -1,6 % | -1,8 % | +1,1 % | +1,7 % | 549,7 → 609,1 | 657,2 → 696,3 | 734,9 → 914,5 |
| WebAssembly SIMD · rows-64-full | 424,8 → 429,1 | +1,0 % | +0,1 % | +1,1 % | -8,6 % | 469,8 → 485,6 | 539 → 501,5 | 766,6 → 847,6 |
| WebAssembly SIMD · rows-64-auto | 440,6 → 447 | +1,0 % | +0,4 % | +1,0 % | -1,2 % | 491,4 → 496,2 | 552,2 → 679,1 | 1048 → 984,4 |
| Linux x64 · fft-4096-real | 43,39 → 45,38 | -3,6 % | -3,1 % | +0,9 % | +19,5 % | 93,92 → 90,27 | 131,1 → 156,6 | 928,2 → 307,2 |
| WebAssembly SIMD · fft-2048-real | 20,2 → 19,55 | -1,2 % | -0,1 % | +0,8 % | -1,2 % | 27,57 → 28,51 | 31,59 → 29,86 | 63,8 → 63,9 |
| macOS Intel · rows-4-full | 531,2 → 528,7 | -0,5 % | -0,4 % | +0,8 % | -1,5 % | 740,9 → 706,7 | 779,5 → 767,4 | 1035 → 2108 |
| macOS Intel · rows-48-full | 610,8 → 626,6 | +0,7 % | -0,9 % | +0,8 % | -2,0 % | 827,4 → 833,9 | 909,1 → 890,9 | 2087 → 1114 |
| Linux ARM64 · rows-4-full | 320,8 → 322,2 | +0,4 % | +0,3 % | +0,6 % | +0,4 % | 343,8 → 345,8 | 365,4 → 367,2 | 421 → 385,6 |
| WebAssembly SIMD · dense | 399 → 403,2 | +0,5 % | +1,2 % | +0,6 % | -2,1 % | 448 → 445,9 | 478,8 → 468,6 | 764,3 → 739,9 |
| macOS Intel · rows-24-full | 705,8 → 695,5 | -1,0 % | -1,1 % | +0,6 % | +2,4 % | 982,4 → 920,7 | 1173 → 1151 | 1,577e+04 → 7,906e+04 |
| macOS Intel · fft-2048-real | 218,1 → 216,2 | -1,6 % | -5,5 % | +0,5 % | +30,4 % | 338,7 → 335,9 | 577,2 → 765,5 | 1,873e+04 → 4354 |
| Linux x64 · axis-2 | 107,3 → 105,9 | -1,3 % | -2,6 % | +0,5 % | +1,7 % | 179,7 → 144,7 | 229,1 → 238,6 | 355,2 → 480,1 |
| WebAssembly SIMD · fft-512-complex | 23,1 → 23,85 | +4,4 % | +4,3 % | +0,4 % | -2,5 % | 37 → 40,02 | 46,81 → 61,29 | 101,2 → 75,8 |
| Windows x64 · column | 98,65 → 90,15 | -8,6 % | -3,0 % | +0,4 % | -0,0 % | 177,1 → 147,4 | 184,2 → 189,6 | 292,3 → 248,3 |
| Linux ARM64 · rows-64-full | 347,2 → 346,9 | -0,3 % | -0,2 % | +0,3 % | -0,3 % | 371,4 → 376,7 | 408,1 → 387,8 | 428,5 → 449,6 |
| macOS Apple Silicon · rows-48-full | 253,7 → 260,7 | -0,7 % | -2,4 % | +0,3 % | +1,8 % | 316,6 → 317,5 | 377,4 → 450,8 | 705 → 765,2 |
| WebAssembly SIMD · rows-24-full | 397,1 → 399,8 | +0,6 % | +0,8 % | +0,2 % | -2,9 % | 439,8 → 443,5 | 451,5 → 453,5 | 872,9 → 553,1 |
| macOS Intel · rows-3-full | 524,1 → 530,4 | +0,5 % | +1,3 % | +0,2 % | +14,0 % | 700,3 → 725,4 | 731,4 → 834,1 | 993,5 → 3819 |
| Linux ARM64 · rows-32-auto | 188,6 → 178,2 | -3,6 % | -0,2 % | +0,2 % | +3,2 % | 206,1 → 209,3 | 221 → 228,2 | 252,2 → 249,9 |
| WebAssembly SIMD · rows-8-full | 387,5 → 390,2 | +0,4 % | +1,1 % | +0,1 % | -4,0 % | 433,1 → 433 | 445,2 → 443,4 | 674,7 → 496 |
| Windows x64 · axis-1 | 114,6 → 114,3 | -0,3 % | +1,4 % | +0,0 % | -15,2 % | 168,4 → 179,9 | 179,5 → 192,5 | 254,8 → 229,4 |
| Linux ARM64 · rows-64-auto | 392,6 → 391,1 | -0,4 % | -0,3 % | +0,0 % | -0,7 % | 413,4 → 413,4 | 422,3 → 419,4 | 451,2 → 467,9 |

### Hausses au P95 · Workers contre 0.64

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| macOS Apple Silicon · large | 27 → 28 | +3,2 % | -0,2 % | +9,1 % | +10,4 % | 58,05 → 58,05 | 105 → 115,2 | 1141 → 2297 |
| macOS Apple Silicon · power | 29 → 28 | +0,0 % | +0,0 % | +5,2 % | +4,5 % | 80,05 → 87,1 | 135 → 139 | 683 → 1277 |
| Linux x64 · large | 37 → 37 | +0,0 % | -2,0 % | +2,1 % | -6,5 % | 51,1 → 49 | 92,02 → 77,06 | 2139 → 2066 |
| Linux ARM64 · singular | 53 → 53 | +0,0 % | +0,0 % | +1,5 % | -6,5 % | 65 → 66 | 96,09 → 115 | 557 → 676 |
| WebAssembly SIMD · singular | 55 → 55 | +0,0 % | +0,0 % | +1,1 % | +0,0 % | 83,05 → 84 | 114 → 108 | 815 → 787 |
| macOS Intel · large | 218 → 222 | +0,0 % | -0,4 % | +1,0 % | +10,1 % | 303 → 306 | 377 → 440,1 | 5419 → 6049 |
| WebAssembly SIMD · primefft | 163 → 161 | -1,2 % | -0,9 % | +0,8 % | +3,7 % | 253 → 255 | 303 → 314,1 | 8314 → 6433 |

## Surfaces, rotations et affichage
Tests Chromium hors ligne sur Windows avec les deux moteurs. Les changements de hauteur localisés redessinent la zone affectée si la géométrie le permet. Les caméras liées partagent un rappel. Le temps synchrone exclut le travail différé. Pour le geste complet, utiliser aussi les délais après un puis deux rappels de rafraîchissement. Ces délais ne mesurent pas la lumière émise par la dalle. Le premier geste et le démarrage ont une observation par passage.

Les deux premiers groupes ont atteint 100 % de charge CPU sur 21 lots sur 24. Le rejeu R2 → R3 a démarré à 72,7 % et a ensuite varié de 68,5 à 100 %. Il est distinct du contrôle face à la 0.64. Le [rapport graphique](figures-065.md) détaille les durées des rappels de dessin et les contrôles de fidélité. Pour deux vues, le P95 de ces rappels baisse de 19,8 % puis 10,2 % en portable et de 10,8 % puis 7,3 % en natif. Le délai à deux rafraîchissements ne suit pas systématiquement cette baisse.

### R2 → R3 · 1 vue · traitement

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 6,37e+04 → 6,06e+04 | -4,9 % | — | — | — | — | — | 6,48e+04 → 6,13e+04 |
| WebAssembly SIMD · Trame répétée | 100 → 100 | +0,0 % | +0,0 % | +62,5 % | +15,1 % | 200 → 325 | 525 → 595 | 800 → 1000 |
| WebAssembly SIMD · Après survol | 200 → 200 | +0,0 % | -0,0 % | +16,7 % | +26,5 % | 325 → 350 | 1730 → 2480 | 2800 → 3900 |
| WebAssembly SIMD · Z modifié | 2000 → 1650 | -18,2 % | -13,3 % | -16,4 % | +15,4 % | 2750 → 2300 | 3425 → 4120 | 4700 → 5200 |
| WebAssembly SIMD · Premier geste | 500 → 400 | -33,3 % | — | — | — | — | — | 600 → 600 |
| WebAssembly SIMD · Rotation | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | -0,0 % | 200 → 200 | 265 → 265 | 300 → 300 |
| WebAssembly SIMD · Grille modifiée | 2000 → 1850 | -7,5 % | -2,2 % | -1,1 % | -17,7 % | 2325 → 2300 | 2920 → 2560 | 4100 → 2900 |
| Windows x64 · Réception initiale | 6,54e+04 → 6,1e+04 | -6,7 % | — | — | — | — | — | 1,424e+05 → 6,27e+04 |
| Windows x64 · Trame répétée | 100 → 100 | +0,0 % | +50,0 % | +25,0 % | +17,9 % | 225 → 325 | 560 → 660 | 900 → 1200 |
| Windows x64 · Après survol | 200 → 200 | +0,0 % | +0,0 % | +8,3 % | -15,3 % | 300 → 400 | 2315 → 1800 | 3400 → 2800 |
| Windows x64 · Z modifié | 2200 → 1750 | -20,5 % | -24,1 % | -12,9 % | +9,3 % | 2900 → 2400 | 3745 → 4320 | 4900 → 5500 |
| Windows x64 · Premier geste | 500 → 600 | +0,0 % | — | — | — | — | — | 700 → 600 |
| Windows x64 · Rotation | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | +0,0 % | 200 → 200 | 265 → 265 | 300 → 300 |
| Windows x64 · Grille modifiée | 2050 → 2000 | -2,4 % | +2,2 % | +1,0 % | -1,2 % | 2400 → 2425 | 2985 → 2950 | 3300 → 3400 |

### R2 → R3 · 1 vue · 1 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 7,51e+04 → 7,06e+04 | -6,0 % | — | — | — | — | — | 7,68e+04 → 7,13e+04 |
| WebAssembly SIMD · Trame répétée | 1,665e+04 → 1,655e+04 | +0,6 % | +0,6 % | -0,7 % | +0,9 % | 1,782e+04 → 1,77e+04 | 1,79e+04 → 1,807e+04 | 1,8e+04 → 1,82e+04 |
| WebAssembly SIMD · Après survol | 1,655e+04 → 1,665e+04 | +0,6 % | +0,0 % | -0,4 % | +1,4 % | 1,8e+04 → 1,775e+04 | 1,8e+04 → 1,796e+04 | 1,81e+04 → 1,85e+04 |
| WebAssembly SIMD · Z modifié | 1,695e+04 → 1,68e+04 | -0,3 % | -1,7 % | -2,0 % | +0,3 % | 1,792e+04 → 1,77e+04 | 1,807e+04 → 1,812e+04 | 1,81e+04 → 1,99e+04 |
| WebAssembly SIMD · Premier geste | 1,94e+04 → 2e+04 | +0,0 % | — | — | — | — | — | 2,13e+04 → 2,09e+04 |
| WebAssembly SIMD · Rotation | 1,93e+04 → 1,92e+04 | -1,0 % | -1,2 % | -1,8 % | -2,1 % | 2,07e+04 → 2,033e+04 | 2,09e+04 → 2,047e+04 | 2,16e+04 → 2,06e+04 |
| WebAssembly SIMD · Grille modifiée | 1,685e+04 → 1,66e+04 | -1,2 % | +1,1 % | +1,7 % | +1,1 % | 1,762e+04 → 1,77e+04 | 1,789e+04 → 1,8e+04 | 1,93e+04 → 1,81e+04 |
| Windows x64 · Réception initiale | 7,61e+04 → 7,2e+04 | -5,4 % | — | — | — | — | — | 1,529e+05 → 7,43e+04 |
| Windows x64 · Trame répétée | 1,655e+04 → 1,64e+04 | +0,0 % | -1,4 % | -1,0 % | -0,2 % | 1,795e+04 → 1,765e+04 | 1,8e+04 → 1,796e+04 | 1,82e+04 → 1,81e+04 |
| Windows x64 · Après survol | 1,655e+04 → 1,65e+04 | -0,3 % | +0,9 % | +0,0 % | -0,7 % | 1,775e+04 → 1,775e+04 | 1,803e+04 → 1,79e+04 | 1,81e+04 → 1,8e+04 |
| Windows x64 · Z modifié | 1,685e+04 → 1,67e+04 | -1,2 % | -0,9 % | -1,5 % | -3,1 % | 1,795e+04 → 1,772e+04 | 1,836e+04 → 1,796e+04 | 1,88e+04 → 1,81e+04 |
| Windows x64 · Premier geste | 1,96e+04 → 2e+04 | +6,4 % | — | — | — | — | — | 1,99e+04 → 2,14e+04 |
| Windows x64 · Rotation | 1,925e+04 → 1,935e+04 | +0,3 % | +3,0 % | +3,0 % | +4,5 % | 2,027e+04 → 2,088e+04 | 2,076e+04 → 2,13e+04 | 2,14e+04 → 2,2e+04 |
| Windows x64 · Grille modifiée | 1,645e+04 → 1,66e+04 | +0,3 % | -1,4 % | -0,3 % | -0,0 % | 1,75e+04 → 1,763e+04 | 1,78e+04 → 1,796e+04 | 1,81e+04 → 1,81e+04 |

### R2 → R3 · 1 vue · 2 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 8,27e+04 → 8,18e+04 | -3,6 % | — | — | — | — | — | 8,64e+04 → 8,33e+04 |
| WebAssembly SIMD · Trame répétée | 3,33e+04 → 3,34e+04 | +0,5 % | +0,1 % | +0,6 % | +0,8 % | 3,423e+04 → 3,442e+04 | 3,44e+04 → 3,463e+04 | 3,46e+04 → 3,5e+04 |
| WebAssembly SIMD · Après survol | 3,325e+04 → 3,345e+04 | +0,3 % | +0,0 % | +0,3 % | +0,3 % | 3,41e+04 → 3,423e+04 | 3,423e+04 → 3,443e+04 | 3,44e+04 → 3,47e+04 |
| WebAssembly SIMD · Z modifié | 3,345e+04 → 3,325e+04 | -0,6 % | -0,4 % | -0,1 % | +0,2 % | 3,44e+04 → 3,442e+04 | 3,479e+04 → 3,495e+04 | 3,53e+04 → 3,57e+04 |
| WebAssembly SIMD · Premier geste | 3,35e+04 → 3,39e+04 | -0,9 % | — | — | — | — | — | 3,42e+04 → 3,41e+04 |
| WebAssembly SIMD · Rotation | 3,34e+04 → 3,335e+04 | -0,1 % | +0,3 % | +0,1 % | -0,3 % | 3,43e+04 → 3,433e+04 | 3,46e+04 → 3,446e+04 | 3,49e+04 → 3,46e+04 |
| WebAssembly SIMD · Grille modifiée | 3,345e+04 → 3,32e+04 | -0,6 % | -0,4 % | -0,4 % | +0,2 % | 3,462e+04 → 3,443e+04 | 3,49e+04 → 3,499e+04 | 3,52e+04 → 3,53e+04 |
| Windows x64 · Réception initiale | 8,37e+04 → 8,25e+04 | -0,5 % | — | — | — | — | — | 1,591e+05 → 8,37e+04 |
| Windows x64 · Trame répétée | 3,34e+04 → 3,33e+04 | -0,3 % | -0,1 % | +0,1 % | -0,4 % | 3,43e+04 → 3,432e+04 | 3,463e+04 → 3,457e+04 | 3,49e+04 → 3,47e+04 |
| Windows x64 · Après survol | 3,325e+04 → 3,32e+04 | -0,6 % | -0,1 % | -0,2 % | -0,9 % | 3,435e+04 → 3,423e+04 | 3,482e+04 → 3,45e+04 | 3,85e+04 → 3,47e+04 |
| Windows x64 · Z modifié | 3,325e+04 → 3,325e+04 | -0,2 % | -0,4 % | -0,9 % | -2,4 % | 3,46e+04 → 3,43e+04 | 3,516e+04 → 3,43e+04 | 3,55e+04 → 3,48e+04 |
| Windows x64 · Premier geste | 3,33e+04 → 3,35e+04 | +2,1 % | — | — | — | — | — | 3,39e+04 → 3,4e+04 |
| Windows x64 · Rotation | 3,335e+04 → 3,335e+04 | +0,3 % | +1,0 % | +0,5 % | +0,9 % | 3,43e+04 → 3,45e+04 | 3,469e+04 → 3,496e+04 | 3,5e+04 → 3,52e+04 |
| Windows x64 · Grille modifiée | 3,33e+04 → 3,315e+04 | -0,5 % | +0,1 % | -0,3 % | -1,2 % | 3,433e+04 → 3,45e+04 | 3,498e+04 → 3,463e+04 | 3,54e+04 → 3,47e+04 |

### R2 → R3 · 2 vues · traitement

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 7,69e+04 → 7,81e+04 | -4,8 % | — | — | — | — | — | 8,2e+04 → 7,95e+04 |
| WebAssembly SIMD · Trame répétée | 100 → 200 | +100,0 % | +0,0 % | +0,0 % | +3,8 % | 250 → 250 | 720 → 725 | 1000 → 1100 |
| WebAssembly SIMD · Après survol | 200 → 200 | +0,0 % | +0,0 % | -0,0 % | -34,1 % | 400 → 325 | 2285 → 1505 | 3600 → 2100 |
| WebAssembly SIMD · Z modifié | 2300 → 1400 | -34,8 % | -29,1 % | -25,9 % | +10,8 % | 2900 → 2150 | 3460 → 2625 | 3800 → 4700 |
| WebAssembly SIMD · Premier geste | 500 → 600 | +0,0 % | — | — | — | — | — | 600 → 600 |
| WebAssembly SIMD · Rotation | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | +0,0 % | 200 → 200 | 265 → 265 | 300 → 300 |
| WebAssembly SIMD · Grille modifiée | 2100 → 2100 | +0,0 % | -6,1 % | -3,1 % | +1,0 % | 2600 → 2550 | 1,044e+04 → 1,087e+04 | 1,51e+04 → 1,59e+04 |
| Windows x64 · Réception initiale | 7,68e+04 → 8,08e+04 | +12,8 % | — | — | — | — | — | 8,03e+04 → 9,67e+04 |
| Windows x64 · Trame répétée | 100 → 100 | +0,0 % | +0,0 % | +50,0 % | +56,2 % | 225 → 300 | 560 → 820 | 800 → 1900 |
| Windows x64 · Après survol | 200 → 200 | +0,0 % | +16,7 % | +21,4 % | -24,0 % | 350 → 400 | 2255 → 1930 | 4200 → 2800 |
| Windows x64 · Z modifié | 2200 → 1600 | -27,3 % | -20,4 % | -13,9 % | -0,7 % | 2800 → 2325 | 3415 → 3830 | 4500 → 4600 |
| Windows x64 · Premier geste | 600 → 400 | -33,3 % | — | — | — | — | — | 800 → 500 |
| Windows x64 · Rotation | 100 → 100 | +0,0 % | -0,0 % | +0,0 % | -9,6 % | 200 → 200 | 265 → 330 | 400 → 600 |
| Windows x64 · Grille modifiée | 2100 → 2000 | -4,8 % | -3,9 % | -1,0 % | +20,4 % | 2625 → 2600 | 1,033e+04 → 1,213e+04 | 1,45e+04 → 1,72e+04 |

### R2 → R3 · 2 vues · 1 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 9,26e+04 → 9,4e+04 | -3,9 % | — | — | — | — | — | 9,78e+04 → 9,46e+04 |
| WebAssembly SIMD · Trame répétée | 1,67e+04 → 1,66e+04 | -0,3 % | -2,0 % | -1,8 % | -0,6 % | 1,803e+04 → 1,77e+04 | 1,81e+04 → 1,8e+04 | 1,93e+04 → 1,84e+04 |
| WebAssembly SIMD · Après survol | 1,675e+04 → 1,66e+04 | -0,9 % | -0,8 % | -0,4 % | -0,4 % | 1,8e+04 → 1,79e+04 | 1,807e+04 → 1,809e+04 | 2,04e+04 → 1,83e+04 |
| WebAssembly SIMD · Z modifié | 1,67e+04 → 1,65e+04 | -0,6 % | +0,9 % | -1,3 % | -2,5 % | 1,797e+04 → 1,775e+04 | 1,897e+04 → 1,796e+04 | 3,34e+04 → 1,86e+04 |
| WebAssembly SIMD · Premier geste | 2,2e+04 → 2,15e+04 | -1,0 % | — | — | — | — | — | 2,24e+04 → 2,19e+04 |
| WebAssembly SIMD · Rotation | 2,22e+04 → 2,16e+04 | -2,7 % | -0,4 % | +0,1 % | +0,4 % | 2,423e+04 → 2,28e+04 | 2,574e+04 → 2,306e+04 | 2,7e+04 → 2,92e+04 |
| WebAssembly SIMD · Grille modifiée | 1,655e+04 → 1,66e+04 | +0,0 % | -2,2 % | -0,6 % | +0,0 % | 1,8e+04 → 1,792e+04 | 2,623e+04 → 2,639e+04 | 3,25e+04 → 3,22e+04 |
| Windows x64 · Réception initiale | 9,46e+04 → 9,65e+04 | +9,2 % | — | — | — | — | — | 9,55e+04 → 1,128e+05 |
| Windows x64 · Trame répétée | 1,67e+04 → 1,67e+04 | -0,6 % | +0,6 % | +0,8 % | +5,1 % | 1,765e+04 → 1,78e+04 | 1,787e+04 → 1,89e+04 | 1,81e+04 → 2,12e+04 |
| Windows x64 · Après survol | 1,66e+04 → 1,66e+04 | +0,0 % | +0,3 % | -1,3 % | +1,0 % | 1,792e+04 → 1,77e+04 | 1,8e+04 → 1,8e+04 | 1,81e+04 → 1,93e+04 |
| Windows x64 · Z modifié | 1,665e+04 → 1,655e+04 | -0,6 % | +0,6 % | -0,6 % | -0,2 % | 1,79e+04 → 1,78e+04 | 1,8e+04 → 1,8e+04 | 1,83e+04 → 1,81e+04 |
| Windows x64 · Premier geste | 2,33e+04 → 2,13e+04 | -3,4 % | — | — | — | — | — | 2,34e+04 → 2,26e+04 |
| Windows x64 · Rotation | 2,18e+04 → 2,175e+04 | -1,4 % | -1,1 % | -1,6 % | +2,4 % | 2,385e+04 → 2,39e+04 | 2,43e+04 → 2,468e+04 | 2,51e+04 → 2,6e+04 |
| Windows x64 · Grille modifiée | 1,655e+04 → 1,65e+04 | +1,5 % | +1,7 % | +0,6 % | +10,5 % | 1,792e+04 → 1,803e+04 | 2,458e+04 → 2,798e+04 | 2,92e+04 → 3,33e+04 |

### R2 → R3 · 2 vues · 2 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 9,95e+04 → 9,88e+04 | -9,9 % | — | — | — | — | — | 1,096e+05 → 1,084e+05 |
| WebAssembly SIMD · Trame répétée | 3,34e+04 → 3,33e+04 | -0,1 % | +0,1 % | +0,3 % | +1,1 % | 3,423e+04 → 3,433e+04 | 3,436e+04 → 3,476e+04 | 3,53e+04 → 3,49e+04 |
| WebAssembly SIMD · Après survol | 3,345e+04 → 3,33e+04 | -0,4 % | -0,1 % | -0,1 % | -1,5 % | 3,455e+04 → 3,435e+04 | 3,496e+04 → 3,45e+04 | 3,54e+04 → 3,47e+04 |
| WebAssembly SIMD · Z modifié | 3,35e+04 → 3,325e+04 | -0,7 % | -0,3 % | -0,4 % | +0,0 % | 3,45e+04 → 3,435e+04 | 3,476e+04 → 3,476e+04 | 5,05e+04 → 3,49e+04 |
| WebAssembly SIMD · Premier geste | 3,35e+04 → 3,4e+04 | +2,7 % | — | — | — | — | — | 3,4e+04 → 4,97e+04 |
| WebAssembly SIMD · Rotation | 3,48e+04 → 3,4e+04 | -1,9 % | +1,0 % | +1,0 % | +1,5 % | 3,792e+04 → 3,523e+04 | 4,058e+04 → 3,537e+04 | 4,12e+04 → 6,82e+04 |
| WebAssembly SIMD · Grille modifiée | 3,34e+04 → 3,325e+04 | -0,6 % | -0,7 % | -0,9 % | -3,0 % | 3,482e+04 → 3,42e+04 | 3,53e+04 → 3,658e+04 | 4,88e+04 → 4,04e+04 |
| Windows x64 · Réception initiale | 1,08e+05 → 1,025e+05 | +0,9 % | — | — | — | — | — | 1,108e+05 → 1,247e+05 |
| Windows x64 · Trame répétée | 3,34e+04 → 3,325e+04 | -0,4 % | +0,1 % | -0,1 % | -0,2 % | 3,442e+04 → 3,44e+04 | 3,483e+04 → 3,476e+04 | 3,57e+04 → 3,53e+04 |
| Windows x64 · Après survol | 3,32e+04 → 3,345e+04 | +0,8 % | +0,6 % | +0,7 % | +0,9 % | 3,412e+04 → 3,43e+04 | 3,439e+04 → 3,476e+04 | 3,46e+04 → 3,5e+04 |
| Windows x64 · Z modifié | 3,335e+04 → 3,34e+04 | +0,1 % | +0,4 % | +0,5 % | +0,1 % | 3,432e+04 → 3,44e+04 | 3,456e+04 → 3,44e+04 | 3,47e+04 → 3,48e+04 |
| Windows x64 · Premier geste | 3,55e+04 → 3,35e+04 | -1,7 % | — | — | — | — | — | 3,55e+04 → 3,49e+04 |
| Windows x64 · Rotation | 3,405e+04 → 3,44e+04 | -0,1 % | +2,5 % | +0,2 % | +5,3 % | 3,723e+04 → 3,73e+04 | 4,074e+04 → 4,028e+04 | 4,22e+04 → 4,62e+04 |
| Windows x64 · Grille modifiée | 3,315e+04 → 3,345e+04 | +1,1 % | +1,2 % | +1,2 % | +7,0 % | 3,41e+04 → 3,452e+04 | 3,463e+04 → 3,706e+04 | 3,47e+04 → 5,05e+04 |

### 0.64 → R3 · 1 vue · traitement

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 6,37e+04 → 6,62e+04 | +12,8 % | — | — | — | — | — | 6,49e+04 → 1,025e+05 |
| WebAssembly SIMD · Trame répétée | 6250 → 100 | -98,4 % | -97,2 % | -96,4 % | -92,4 % | 8275 → 300 | 9020 → 690 | 1,43e+04 → 1000 |
| WebAssembly SIMD · Après survol | 6000 → 200 | -96,7 % | -95,6 % | -95,0 % | -78,8 % | 7050 → 325 | 7265 → 1540 | 8700 → 2600 |
| WebAssembly SIMD · Z modifié | 5600 → 1600 | -72,5 % | -69,3 % | -69,9 % | -47,6 % | 6725 → 2450 | 6865 → 4225 | 9200 → 5300 |
| WebAssembly SIMD · Premier geste | 400 → 500 | +0,0 % | — | — | — | — | — | 500 → 700 |
| WebAssembly SIMD · Rotation | 100 → 100 | +0,0 % | +0,0 % | -0,0 % | -33,3 % | 200 → 200 | 300 → 200 | 700 → 300 |
| WebAssembly SIMD · Grille modifiée | 5650 → 2000 | -66,7 % | -65,0 % | -64,9 % | -62,8 % | 6575 → 2575 | 6800 → 2830 | 8500 → 3200 |
| Windows x64 · Réception initiale | 5,94e+04 → 6,06e+04 | -1,3 % | — | — | — | — | — | 6,14e+04 → 6,25e+04 |
| Windows x64 · Trame répétée | 6250 → 100 | -98,4 % | -97,4 % | -96,0 % | -91,9 % | 7925 → 325 | 8625 → 725 | 9000 → 1100 |
| Windows x64 · Après survol | 6000 → 200 | -96,7 % | -95,6 % | -95,3 % | -74,2 % | 6975 → 325 | 7330 → 1795 | 8200 → 2700 |
| Windows x64 · Z modifié | 5600 → 1650 | -70,5 % | -67,6 % | -65,3 % | -44,8 % | 6700 → 2375 | 7025 → 4135 | 8500 → 5300 |
| Windows x64 · Premier geste | 500 → 700 | +75,0 % | — | — | — | — | — | 500 → 900 |
| Windows x64 · Rotation | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | -0,0 % | 200 → 200 | 265 → 265 | 300 → 300 |
| Windows x64 · Grille modifiée | 5700 → 1900 | -67,7 % | -66,2 % | -65,2 % | -63,7 % | 6800 → 2400 | 6900 → 2400 | 7500 → 2700 |

### 0.64 → R3 · 1 vue · 1 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 7,58e+04 → 7,69e+04 | +10,3 % | — | — | — | — | — | 7,66e+04 → 1,136e+05 |
| WebAssembly SIMD · Trame répétée | 1,68e+04 → 1,68e+04 | -2,3 % | -7,0 % | -25,8 % | -42,7 % | 2,428e+04 → 1,79e+04 | 3,19e+04 → 1,819e+04 | 4,16e+04 → 1,83e+04 |
| WebAssembly SIMD · Après survol | 1,66e+04 → 1,665e+04 | +0,0 % | -21,3 % | -30,3 % | -33,1 % | 2,588e+04 → 1,8e+04 | 2,708e+04 → 1,8e+04 | 2,77e+04 → 1,81e+04 |
| WebAssembly SIMD · Z modifié | 1,7e+04 → 1,665e+04 | -2,1 % | -6,7 % | -29,9 % | -30,1 % | 2,485e+04 → 1,768e+04 | 2,546e+04 → 1,796e+04 | 2,58e+04 → 1,81e+04 |
| WebAssembly SIMD · Premier geste | 2,11e+04 → 1,96e+04 | -8,1 % | — | — | — | — | — | 2,24e+04 → 2,04e+04 |
| WebAssembly SIMD · Rotation | 1,935e+04 → 1,92e+04 | -1,3 % | -1,0 % | -2,3 % | -1,0 % | 2,083e+04 → 2,035e+04 | 2,103e+04 → 2,082e+04 | 2,13e+04 → 2,19e+04 |
| WebAssembly SIMD · Grille modifiée | 1,685e+04 → 1,665e+04 | -0,9 % | -5,3 % | -27,8 % | -31,2 % | 2,418e+04 → 1,773e+04 | 2,595e+04 → 1,786e+04 | 2,91e+04 → 1,79e+04 |
| Windows x64 · Réception initiale | 6,98e+04 → 7,11e+04 | -1,7 % | — | — | — | — | — | 7,23e+04 → 7,47e+04 |
| Windows x64 · Trame répétée | 1,68e+04 → 1,67e+04 | -0,6 % | -7,8 % | -20,4 % | -39,0 % | 2,243e+04 → 1,785e+04 | 3,046e+04 → 1,836e+04 | 4,07e+04 → 1,89e+04 |
| Windows x64 · Après survol | 1,685e+04 → 1,655e+04 | -1,8 % | -14,9 % | -28,3 % | -29,9 % | 2,51e+04 → 1,77e+04 | 2,569e+04 → 1,777e+04 | 2,84e+04 → 1,8e+04 |
| Windows x64 · Z modifié | 1,695e+04 → 1,66e+04 | -2,1 % | -24,5 % | -28,3 % | -31,3 % | 2,495e+04 → 1,79e+04 | 2,614e+04 → 1,797e+04 | 2,71e+04 → 1,81e+04 |
| Windows x64 · Premier geste | 2e+04 → 2,08e+04 | +3,9 % | — | — | — | — | — | 2,05e+04 → 2,13e+04 |
| Windows x64 · Rotation | 1,92e+04 → 1,93e+04 | +0,5 % | +2,8 % | +2,0 % | +0,7 % | 2,023e+04 → 2,062e+04 | 2,066e+04 → 2,07e+04 | 2,21e+04 → 2,08e+04 |
| Windows x64 · Grille modifiée | 1,665e+04 → 1,675e+04 | +0,0 % | -24,7 % | -27,7 % | -30,2 % | 2,483e+04 → 1,792e+04 | 2,606e+04 → 1,81e+04 | 2,63e+04 → 1,83e+04 |

### 0.64 → R3 · 1 vue · 2 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 8,65e+04 → 8,33e+04 | -1,8 % | — | — | — | — | — | 8,69e+04 → 1,293e+05 |
| WebAssembly SIMD · Trame répétée | 3,325e+04 → 3,35e+04 | +0,9 % | -0,4 % | -1,6 % | -16,7 % | 3,47e+04 → 3,43e+04 | 4,15e+04 → 3,456e+04 | 5,57e+04 → 3,64e+04 |
| WebAssembly SIMD · Après survol | 3,33e+04 → 3,36e+04 | +0,8 % | -0,0 % | +0,2 % | +0,4 % | 3,427e+04 → 3,44e+04 | 3,479e+04 → 3,499e+04 | 3,51e+04 → 3,58e+04 |
| WebAssembly SIMD · Z modifié | 3,345e+04 → 3,35e+04 | +0,0 % | -0,3 % | -0,7 % | -0,2 % | 3,435e+04 → 3,41e+04 | 3,457e+04 → 3,436e+04 | 3,5e+04 → 3,53e+04 |
| WebAssembly SIMD · Premier geste | 3,35e+04 → 3,31e+04 | -1,5 % | — | — | — | — | — | 3,36e+04 → 3,31e+04 |
| WebAssembly SIMD · Rotation | 3,35e+04 → 3,355e+04 | +0,1 % | -0,7 % | -1,4 % | -1,4 % | 3,472e+04 → 3,423e+04 | 3,507e+04 → 3,449e+04 | 3,54e+04 → 3,52e+04 |
| WebAssembly SIMD · Grille modifiée | 3,35e+04 → 3,31e+04 | -0,5 % | -0,4 % | -0,6 % | -0,6 % | 3,442e+04 → 3,412e+04 | 3,479e+04 → 3,442e+04 | 3,7e+04 → 3,52e+04 |
| Windows x64 · Réception initiale | 8e+04 → 8,31e+04 | +3,8 % | — | — | — | — | — | 8,35e+04 → 8,82e+04 |
| Windows x64 · Trame répétée | 3,34e+04 → 3,33e+04 | -0,3 % | -0,9 % | -0,8 % | -16,3 % | 3,48e+04 → 3,45e+04 | 4,154e+04 → 3,473e+04 | 4,94e+04 → 3,49e+04 |
| Windows x64 · Après survol | 3,315e+04 → 3,35e+04 | +0,8 % | +0,0 % | -0,4 % | +0,1 % | 3,418e+04 → 3,42e+04 | 3,46e+04 → 3,463e+04 | 3,5e+04 → 3,47e+04 |
| Windows x64 · Z modifié | 3,32e+04 → 3,3e+04 | -0,6 % | +0,4 % | +0,7 % | +1,1 % | 3,423e+04 → 3,445e+04 | 3,437e+04 → 3,473e+04 | 3,45e+04 → 3,49e+04 |
| Windows x64 · Premier geste | 3,35e+04 → 3,4e+04 | +0,9 % | — | — | — | — | — | 3,45e+04 → 3,48e+04 |
| Windows x64 · Rotation | 3,34e+04 → 3,35e+04 | +0,3 % | +0,3 % | +0,4 % | -0,1 % | 3,428e+04 → 3,45e+04 | 3,51e+04 → 3,45e+04 | 3,61e+04 → 3,53e+04 |
| Windows x64 · Grille modifiée | 3,34e+04 → 3,325e+04 | -0,3 % | -0,6 % | -0,4 % | -0,1 % | 3,45e+04 → 3,437e+04 | 3,469e+04 → 3,466e+04 | 3,52e+04 → 3,5e+04 |

### 0.64 → R3 · 2 vues · traitement

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 7,02e+04 → 7,15e+04 | +8,5 % | — | — | — | — | — | 8,28e+04 → 8,98e+04 |
| WebAssembly SIMD · Trame répétée | 1,135e+04 → 150 | -98,7 % | -98,4 % | -97,9 % | -95,2 % | 1,4e+04 → 300 | 1,443e+04 → 730 | 1,65e+04 → 1000 |
| WebAssembly SIMD · Après survol | 1,15e+04 → 200 | -98,3 % | -97,6 % | -97,7 % | -88,5 % | 1,293e+04 → 350 | 1,566e+04 → 1735 | 2,55e+04 → 2600 |
| WebAssembly SIMD · Z modifié | 1,04e+04 → 1500 | -85,6 % | -85,0 % | -82,4 % | -77,3 % | 1,235e+04 → 2500 | 1,477e+04 → 3565 | 1,85e+04 → 4700 |
| WebAssembly SIMD · Premier geste | 700 → 400 | -28,6 % | — | — | — | — | — | 700 → 500 |
| WebAssembly SIMD · Rotation | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | +0,0 % | 200 → 200 | 200 → 200 | 200 → 200 |
| WebAssembly SIMD · Grille modifiée | 1,04e+04 → 2100 | -80,2 % | -79,5 % | -79,2 % | -16,1 % | 1,15e+04 → 2525 | 1,221e+04 → 1,12e+04 | 2,01e+04 → 1,64e+04 |
| Windows x64 · Réception initiale | 6,74e+04 → 7,73e+04 | +15,9 % | — | — | — | — | — | 7,31e+04 → 8,47e+04 |
| Windows x64 · Trame répétée | 1,07e+04 → 100 | -99,0 % | -97,9 % | -97,6 % | -94,9 % | 1,253e+04 → 300 | 1,409e+04 → 690 | 1,5e+04 → 1100 |
| Windows x64 · Après survol | 1,035e+04 → 200 | -98,1 % | -97,5 % | -95,8 % | -87,2 % | 1,242e+04 → 525 | 1,326e+04 → 1610 | 1,4e+04 → 2400 |
| Windows x64 · Z modifié | 1,045e+04 → 1450 | -85,5 % | -85,3 % | -85,4 % | -77,9 % | 1,253e+04 → 1825 | 1,273e+04 → 2745 | 1,3e+04 → 4100 |
| Windows x64 · Premier geste | 500 → 400 | +20,0 % | — | — | — | — | — | 500 → 600 |
| Windows x64 · Rotation | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | +32,5 % | 200 → 200 | 200 → 265 | 300 → 300 |
| Windows x64 · Grille modifiée | 1,085e+04 → 2000 | -82,5 % | -80,6 % | -75,3 % | -24,0 % | 1,315e+04 → 3250 | 1,559e+04 → 1,075e+04 | 1,66e+04 → 1,56e+04 |

### 0.64 → R3 · 2 vues · 1 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 8,51e+04 → 8,61e+04 | +6,3 % | — | — | — | — | — | 9,85e+04 → 1,081e+05 |
| WebAssembly SIMD · Trame répétée | 2,56e+04 → 1,66e+04 | -35,2 % | -40,0 % | -42,0 % | -45,5 % | 3,042e+04 → 1,76e+04 | 3,289e+04 → 1,786e+04 | 3,49e+04 → 1,8e+04 |
| WebAssembly SIMD · Après survol | 2,645e+04 → 1,65e+04 | -37,4 % | -42,3 % | -48,7 % | -47,6 % | 3,46e+04 → 1,762e+04 | 3,467e+04 → 1,789e+04 | 4,72e+04 → 1,83e+04 |
| WebAssembly SIMD · Z modifié | 2,49e+04 → 1,665e+04 | -33,2 % | -34,4 % | -34,2 % | -40,1 % | 2,703e+04 → 1,765e+04 | 2,964e+04 → 1,787e+04 | 4,49e+04 → 1,82e+04 |
| WebAssembly SIMD · Premier geste | 2,14e+04 → 2,15e+04 | +0,5 % | — | — | — | — | — | 2,15e+04 → 2,16e+04 |
| WebAssembly SIMD · Rotation | 2,155e+04 → 2,16e+04 | -1,2 % | +1,1 % | +5,0 % | +6,2 % | 2,278e+04 → 2,392e+04 | 2,365e+04 → 2,512e+04 | 2,4e+04 → 2,65e+04 |
| WebAssembly SIMD · Grille modifiée | 2,475e+04 → 1,66e+04 | -32,5 % | -32,4 % | -31,1 % | -4,3 % | 2,632e+04 → 1,81e+04 | 2,828e+04 → 2,708e+04 | 3,83e+04 → 3,36e+04 |
| Windows x64 · Réception initiale | 8,23e+04 → 9,25e+04 | +14,1 % | — | — | — | — | — | 8,79e+04 → 1,005e+05 |
| Windows x64 · Trame répétée | 2,47e+04 → 1,65e+04 | -33,6 % | -34,2 % | -36,0 % | -42,8 % | 2,788e+04 → 1,775e+04 | 3,176e+04 → 1,807e+04 | 3,33e+04 → 1,83e+04 |
| Windows x64 · Après survol | 2,455e+04 → 1,67e+04 | -31,4 % | -33,7 % | -33,9 % | -35,2 % | 2,732e+04 → 1,803e+04 | 2,818e+04 → 1,826e+04 | 2,87e+04 → 1,85e+04 |
| Windows x64 · Z modifié | 2,475e+04 → 1,67e+04 | -32,3 % | -34,5 % | -34,4 % | -37,8 % | 2,745e+04 → 1,8e+04 | 2,926e+04 → 1,817e+04 | 3,38e+04 → 1,83e+04 |
| Windows x64 · Premier geste | 2,29e+04 → 2,11e+04 | -7,9 % | — | — | — | — | — | 2,35e+04 → 2,16e+04 |
| Windows x64 · Rotation | 2,18e+04 → 2,145e+04 | -0,5 % | +1,8 % | +2,0 % | -3,7 % | 2,355e+04 → 2,31e+04 | 2,532e+04 → 2,329e+04 | 2,8e+04 → 2,45e+04 |
| Windows x64 · Grille modifiée | 2,59e+04 → 1,645e+04 | -34,7 % | -37,3 % | -37,7 % | -15,2 % | 2,96e+04 → 1,78e+04 | 3,143e+04 → 2,623e+04 | 3,92e+04 → 3,06e+04 |

### 0.64 → R3 · 2 vues · 2 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 9,63e+04 → 9,2e+04 | -1,7 % | — | — | — | — | — | 1,04e+05 → 1,231e+05 |
| WebAssembly SIMD · Trame répétée | 3,39e+04 → 3,34e+04 | -1,5 % | -20,2 % | -29,0 % | -31,8 % | 4,87e+04 → 3,45e+04 | 5,133e+04 → 3,457e+04 | 5,31e+04 → 3,52e+04 |
| WebAssembly SIMD · Après survol | 3,43e+04 → 3,32e+04 | -3,2 % | -26,5 % | -31,1 % | -31,5 % | 4,975e+04 → 3,428e+04 | 5,063e+04 → 3,47e+04 | 5,81e+04 → 3,49e+04 |
| WebAssembly SIMD · Z modifié | 3,375e+04 → 3,335e+04 | -1,5 % | -11,1 % | -13,7 % | -25,3 % | 3,965e+04 → 3,423e+04 | 4,633e+04 → 3,46e+04 | 5,13e+04 → 3,54e+04 |
| WebAssembly SIMD · Premier geste | 3,21e+04 → 3,33e+04 | +0,3 % | — | — | — | — | — | 3,33e+04 → 3,34e+04 |
| WebAssembly SIMD · Rotation | 3,36e+04 → 3,415e+04 | +0,4 % | +2,2 % | +4,4 % | +3,9 % | 3,543e+04 → 3,715e+04 | 3,599e+04 → 3,88e+04 | 3,86e+04 → 4,19e+04 |
| WebAssembly SIMD · Grille modifiée | 3,355e+04 → 3,34e+04 | -0,4 % | -11,6 % | -11,6 % | -12,4 % | 3,93e+04 → 3,442e+04 | 4,041e+04 → 3,699e+04 | 5,06e+04 → 4,93e+04 |
| Windows x64 · Réception initiale | 8,7e+04 → 1,043e+05 | +17,0 % | — | — | — | — | — | 1,002e+05 → 1,172e+05 |
| Windows x64 · Trame répétée | 3,35e+04 → 3,34e+04 | -0,4 % | -14,4 % | -19,4 % | -31,4 % | 4,238e+04 → 3,415e+04 | 5,006e+04 → 3,436e+04 | 5,67e+04 → 3,45e+04 |
| Windows x64 · Après survol | 3,37e+04 → 3,35e+04 | -1,0 % | -10,2 % | -11,4 % | -15,7 % | 3,868e+04 → 3,428e+04 | 4,137e+04 → 3,45e+04 | 4,31e+04 → 3,51e+04 |
| Windows x64 · Z modifié | 3,385e+04 → 3,35e+04 | -0,9 % | -14,1 % | -17,4 % | -25,0 % | 4,192e+04 → 3,455e+04 | 4,691e+04 → 3,499e+04 | 4,94e+04 → 3,6e+04 |
| Windows x64 · Premier geste | 3,5e+04 → 3,32e+04 | -5,1 % | — | — | — | — | — | 3,63e+04 → 3,36e+04 |
| Windows x64 · Rotation | 3,38e+04 → 3,385e+04 | +0,3 % | +2,3 % | +2,9 % | +2,8 % | 3,61e+04 → 3,585e+04 | 3,763e+04 → 4,149e+04 | 4,79e+04 → 4,99e+04 |
| Windows x64 · Grille modifiée | 3,385e+04 → 3,335e+04 | -1,0 % | -20,2 % | -29,0 % | -31,4 % | 4,865e+04 → 3,46e+04 | 5,097e+04 → 3,517e+04 | 6,13e+04 → 3,68e+04 |

### R2 · rejeu → R3 · 1 vue · traitement

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 8,01e+04 → 6,04e+04 | -39,0 % | — | — | — | — | — | 1,156e+05 → 6,08e+04 |
| WebAssembly SIMD · Trame répétée | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | +25,7 % | 300 → 300 | 525 → 660 | 900 → 900 |
| WebAssembly SIMD · Après survol | 200 → 200 | +0,0 % | -0,0 % | -7,7 % | -33,8 % | 325 → 300 | 2155 → 1440 | 3200 → 2100 |
| WebAssembly SIMD · Z modifié | 2200 → 1500 | -33,3 % | -31,6 % | -37,6 % | -19,8 % | 3350 → 2175 | 4280 → 3375 | 5500 → 4300 |
| WebAssembly SIMD · Premier geste | 500 → 500 | +0,0 % | — | — | — | — | — | 800 → 500 |
| WebAssembly SIMD · Rotation | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | +0,0 % | 200 → 200 | 265 → 265 | 400 → 400 |
| WebAssembly SIMD · Grille modifiée | 2100 → 1800 | -14,3 % | -12,5 % | -18,8 % | -9,3 % | 2675 → 2125 | 2900 → 2590 | 6800 → 3000 |
| Windows x64 · Réception initiale | 6,08e+04 → 6,28e+04 | +2,1 % | — | — | — | — | — | 6,27e+04 → 6,4e+04 |
| Windows x64 · Trame répétée | 100 → 100 | +0,0 % | +0,0 % | -10,0 % | +17,9 % | 250 → 250 | 530 → 625 | 800 → 800 |
| Windows x64 · Après survol | 200 → 200 | +0,0 % | +0,0 % | +0,0 % | -25,3 % | 325 → 325 | 2055 → 1540 | 3900 → 2600 |
| Windows x64 · Z modifié | 2200 → 1550 | -29,5 % | -20,0 % | -20,0 % | +11,4 % | 2625 → 2200 | 3090 → 4065 | 4000 → 5200 |
| Windows x64 · Premier geste | 400 → 500 | +25,0 % | — | — | — | — | — | 500 → 500 |
| Windows x64 · Rotation | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | +0,0 % | 200 → 200 | 200 → 200 | 300 → 200 |
| Windows x64 · Grille modifiée | 2100 → 1800 | -6,8 % | -6,5 % | -2,2 % | +6,1 % | 2300 → 2250 | 2690 → 2855 | 3000 → 5600 |

### R2 · rejeu → R3 · 1 vue · 1 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 9,12e+04 → 7,12e+04 | -36,8 % | — | — | — | — | — | 1,277e+05 → 7,17e+04 |
| WebAssembly SIMD · Trame répétée | 1,67e+04 → 1,65e+04 | -1,2 % | +0,9 % | +0,1 % | +0,2 % | 1,773e+04 → 1,8e+04 | 1,799e+04 → 1,8e+04 | 1,81e+04 → 1,81e+04 |
| WebAssembly SIMD · Après survol | 1,68e+04 → 1,69e+04 | +0,6 % | -0,6 % | -0,1 % | -0,6 % | 1,772e+04 → 1,768e+04 | 1,807e+04 → 1,793e+04 | 1,81e+04 → 1,81e+04 |
| WebAssembly SIMD · Z modifié | 1,64e+04 → 1,66e+04 | +1,8 % | +0,6 % | +1,0 % | +0,2 % | 1,755e+04 → 1,773e+04 | 1,783e+04 → 1,81e+04 | 1,81e+04 → 1,82e+04 |
| WebAssembly SIMD · Premier geste | 1,94e+04 → 1,96e+04 | -2,6 % | — | — | — | — | — | 2,03e+04 → 1,98e+04 |
| WebAssembly SIMD · Rotation | 1,93e+04 → 1,915e+04 | +0,0 % | -1,5 % | -0,6 % | -1,9 % | 2,053e+04 → 2,023e+04 | 2,086e+04 → 2,037e+04 | 2,13e+04 → 2,37e+04 |
| WebAssembly SIMD · Grille modifiée | 1,665e+04 → 1,655e+04 | -0,6 % | +0,3 % | +1,0 % | +0,0 % | 1,773e+04 → 1,79e+04 | 1,806e+04 → 1,803e+04 | 1,84e+04 → 1,81e+04 |
| Windows x64 · Réception initiale | 7,08e+04 → 7,24e+04 | +3,3 % | — | — | — | — | — | 7,34e+04 → 7,58e+04 |
| Windows x64 · Trame répétée | 1,645e+04 → 1,68e+04 | +2,1 % | +2,3 % | +1,0 % | +0,6 % | 1,775e+04 → 1,792e+04 | 1,796e+04 → 1,8e+04 | 1,8e+04 → 1,81e+04 |
| Windows x64 · Après survol | 1,65e+04 → 1,65e+04 | +0,0 % | +0,6 % | -1,1 % | -0,7 % | 1,775e+04 → 1,765e+04 | 1,817e+04 → 1,809e+04 | 1,85e+04 → 1,84e+04 |
| Windows x64 · Z modifié | 1,66e+04 → 1,66e+04 | -0,0 % | -0,3 % | +0,4 % | -0,4 % | 1,752e+04 → 1,78e+04 | 1,799e+04 → 1,793e+04 | 1,81e+04 → 1,84e+04 |
| Windows x64 · Premier geste | 1,95e+04 → 1,94e+04 | +0,0 % | — | — | — | — | — | 2,02e+04 → 2,05e+04 |
| Windows x64 · Rotation | 1,95e+04 → 1,915e+04 | -2,3 % | -0,7 % | -1,2 % | -1,9 % | 2,063e+04 → 2,023e+04 | 2,102e+04 → 2,06e+04 | 2,21e+04 → 2,15e+04 |
| Windows x64 · Grille modifiée | 1,65e+04 → 1,665e+04 | +0,6 % | -0,0 % | -0,1 % | +0,0 % | 1,757e+04 → 1,742e+04 | 1,78e+04 → 1,796e+04 | 1,81e+04 → 1,82e+04 |

### R2 · rejeu → R3 · 1 vue · 2 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 1,031e+05 → 7,75e+04 | -35,4 % | — | — | — | — | — | 1,34e+05 → 8,54e+04 |
| WebAssembly SIMD · Trame répétée | 3,335e+04 → 3,335e+04 | +0,0 % | +0,3 % | +0,3 % | +0,9 % | 3,442e+04 → 3,453e+04 | 3,466e+04 → 3,496e+04 | 3,51e+04 → 3,52e+04 |
| WebAssembly SIMD · Après survol | 3,345e+04 → 3,34e+04 | -0,1 % | +0,0 % | +0,2 % | +0,2 % | 3,41e+04 → 3,425e+04 | 3,436e+04 → 3,49e+04 | 3,53e+04 → 3,5e+04 |
| WebAssembly SIMD · Z modifié | 3,31e+04 → 3,32e+04 | +0,5 % | +0,0 % | -0,4 % | -0,6 % | 3,443e+04 → 3,43e+04 | 3,457e+04 → 3,453e+04 | 3,51e+04 → 3,49e+04 |
| WebAssembly SIMD · Premier geste | 3,28e+04 → 3,28e+04 | +0,9 % | — | — | — | — | — | 3,58e+04 → 3,35e+04 |
| WebAssembly SIMD · Rotation | 3,325e+04 → 3,34e+04 | +0,3 % | +0,7 % | +2,0 % | +1,8 % | 3,433e+04 → 3,492e+04 | 3,46e+04 → 3,506e+04 | 3,5e+04 → 4,93e+04 |
| WebAssembly SIMD · Grille modifiée | 3,31e+04 → 3,355e+04 | +1,4 % | +1,0 % | +1,1 % | +0,3 % | 3,41e+04 → 3,448e+04 | 3,473e+04 → 3,507e+04 | 3,51e+04 → 3,51e+04 |
| Windows x64 · Réception initiale | 7,85e+04 → 8,51e+04 | +11,1 % | — | — | — | — | — | 8,1e+04 → 8,92e+04 |
| Windows x64 · Trame répétée | 3,34e+04 → 3,34e+04 | +0,1 % | +0,3 % | -0,1 % | -0,2 % | 3,418e+04 → 3,42e+04 | 3,446e+04 → 3,44e+04 | 3,45e+04 → 3,46e+04 |
| Windows x64 · Après survol | 3,32e+04 → 3,345e+04 | +0,6 % | +0,3 % | +0,4 % | +0,2 % | 3,422e+04 → 3,418e+04 | 3,449e+04 → 3,453e+04 | 3,47e+04 → 3,46e+04 |
| Windows x64 · Z modifié | 3,335e+04 → 3,335e+04 | +0,4 % | -0,1 % | -0,8 % | -0,3 % | 3,44e+04 → 3,415e+04 | 3,476e+04 → 3,467e+04 | 3,54e+04 → 3,47e+04 |
| Windows x64 · Premier geste | 3,27e+04 → 3,31e+04 | +1,5 % | — | — | — | — | — | 3,32e+04 → 3,35e+04 |
| Windows x64 · Rotation | 3,36e+04 → 3,34e+04 | -0,6 % | -0,3 % | -0,5 % | -0,8 % | 3,455e+04 → 3,423e+04 | 3,486e+04 → 3,457e+04 | 3,5e+04 → 3,47e+04 |
| Windows x64 · Grille modifiée | 3,325e+04 → 3,315e+04 | -0,2 % | +0,4 % | +0,4 % | +0,6 % | 3,41e+04 → 3,425e+04 | 3,429e+04 → 3,45e+04 | 3,45e+04 → 3,51e+04 |

### R2 · rejeu → R3 · 2 vues · traitement

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 7,26e+04 → 6,95e+04 | -5,1 % | — | — | — | — | — | 8,24e+04 → 7,82e+04 |
| WebAssembly SIMD · Trame répétée | 100 → 100 | +0,0 % | +0,0 % | +8,3 % | +18,8 % | 225 → 300 | 625 → 820 | 900 → 1200 |
| WebAssembly SIMD · Après survol | 200 → 200 | +0,0 % | +0,0 % | +8,3 % | -19,1 % | 400 → 425 | 2055 → 1540 | 3100 → 2500 |
| WebAssembly SIMD · Z modifié | 2200 → 1400 | -36,4 % | -31,9 % | -26,2 % | +9,8 % | 2900 → 1950 | 3165 → 3460 | 4000 → 4300 |
| WebAssembly SIMD · Premier geste | 500 → 500 | +0,0 % | — | — | — | — | — | 500 → 600 |
| WebAssembly SIMD · Rotation | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | +0,0 % | 200 → 200 | 265 → 200 | 300 → 300 |
| WebAssembly SIMD · Grille modifiée | 2100 → 2200 | +4,8 % | +1,9 % | -1,2 % | -1,9 % | 2950 → 2850 | 1,01e+04 → 9900 | 1,91e+04 → 1,69e+04 |
| Windows x64 · Réception initiale | 7,43e+04 → 7,08e+04 | -2,2 % | — | — | — | — | — | 7,58e+04 → 7,27e+04 |
| Windows x64 · Trame répétée | 100 → 200 | +100,0 % | +0,0 % | -30,8 % | +10,4 % | 300 → 225 | 660 → 690 | 900 → 1000 |
| Windows x64 · Après survol | 200 → 200 | +0,0 % | -0,0 % | -25,0 % | -34,9 % | 400 → 300 | 1960 → 1340 | 3100 → 2100 |
| Windows x64 · Z modifié | 2050 → 1400 | -28,9 % | -24,5 % | -28,6 % | +19,2 % | 2525 → 2125 | 2600 → 3230 | 3700 → 4600 |
| Windows x64 · Premier geste | 400 → 400 | +0,0 % | — | — | — | — | — | 500 → 500 |
| Windows x64 · Rotation | 100 → 100 | +0,0 % | +0,0 % | +0,0 % | +0,0 % | 200 → 200 | 200 → 200 | 300 → 200 |
| Windows x64 · Grille modifiée | 1900 → 1900 | +0,0 % | +2,2 % | -5,2 % | +6,0 % | 2425 → 2550 | 1,007e+04 → 9840 | 1,42e+04 → 1,48e+04 |

### R2 · rejeu → R3 · 2 vues · 1 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 8,87e+04 → 8,72e+04 | -3,4 % | — | — | — | — | — | 9,93e+04 → 9,59e+04 |
| WebAssembly SIMD · Trame répétée | 1,65e+04 → 1,66e+04 | +0,6 % | +0,9 % | +1,3 % | +0,2 % | 1,768e+04 → 1,777e+04 | 1,803e+04 → 1,807e+04 | 1,82e+04 → 1,87e+04 |
| WebAssembly SIMD · Après survol | 1,675e+04 → 1,665e+04 | -0,6 % | -0,3 % | +0,4 % | -0,4 % | 1,783e+04 → 1,785e+04 | 1,806e+04 → 1,8e+04 | 1,81e+04 → 1,86e+04 |
| WebAssembly SIMD · Z modifié | 1,65e+04 → 1,65e+04 | +0,0 % | +0,9 % | -0,6 % | -0,7 % | 1,793e+04 → 1,78e+04 | 1,81e+04 → 1,796e+04 | 1,94e+04 → 1,8e+04 |
| WebAssembly SIMD · Premier geste | 2,18e+04 → 2,15e+04 | -6,9 % | — | — | — | — | — | 2,46e+04 → 2,29e+04 |
| WebAssembly SIMD · Rotation | 2,225e+04 → 2,15e+04 | -1,9 % | -0,5 % | +0,8 % | -1,6 % | 2,39e+04 → 2,322e+04 | 2,426e+04 → 2,33e+04 | 2,52e+04 → 2,45e+04 |
| WebAssembly SIMD · Grille modifiée | 1,67e+04 → 1,66e+04 | -0,6 % | +1,1 % | -0,6 % | -2,3 % | 1,803e+04 → 1,8e+04 | 2,428e+04 → 2,424e+04 | 3,46e+04 → 3,2e+04 |
| Windows x64 · Réception initiale | 9,09e+04 → 8,53e+04 | -3,1 % | — | — | — | — | — | 9,23e+04 → 8,81e+04 |
| Windows x64 · Trame répétée | 1,665e+04 → 1,645e+04 | -1,2 % | +0,9 % | +0,0 % | +0,9 % | 1,8e+04 → 1,752e+04 | 1,8e+04 → 1,813e+04 | 1,81e+04 → 1,84e+04 |
| Windows x64 · Après survol | 1,66e+04 → 1,67e+04 | +0,6 % | +1,7 % | +0,3 % | -0,6 % | 1,765e+04 → 1,77e+04 | 1,799e+04 → 1,8e+04 | 1,99e+04 → 1,82e+04 |
| Windows x64 · Z modifié | 1,675e+04 → 1,685e+04 | -0,0 % | -1,7 % | -1,7 % | -0,9 % | 1,793e+04 → 1,763e+04 | 1,807e+04 → 1,79e+04 | 1,81e+04 → 1,8e+04 |
| Windows x64 · Premier geste | 2,14e+04 → 2,19e+04 | +2,3 % | — | — | — | — | — | 2,34e+04 → 2,26e+04 |
| Windows x64 · Rotation | 2,2e+04 → 2,1e+04 | -4,3 % | -3,7 % | -4,1 % | -5,0 % | 2,35e+04 → 2,245e+04 | 2,399e+04 → 2,28e+04 | 2,43e+04 → 2,38e+04 |
| Windows x64 · Grille modifiée | 1,66e+04 → 1,675e+04 | +0,9 % | -1,4 % | -0,1 % | +1,4 % | 1,785e+04 → 1,78e+04 | 2,452e+04 → 2,476e+04 | 2,85e+04 → 2,88e+04 |

### R2 · rejeu → R3 · 2 vues · 2 RAF

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Réception initiale | 9,63e+04 → 1,027e+05 | -1,8 % | — | — | — | — | — | 1,07e+05 → 1,051e+05 |
| WebAssembly SIMD · Trame répétée | 3,34e+04 → 3,34e+04 | -0,2 % | -0,7 % | -0,7 % | -0,5 % | 3,415e+04 → 3,41e+04 | 3,439e+04 → 3,429e+04 | 3,45e+04 → 3,5e+04 |
| WebAssembly SIMD · Après survol | 3,33e+04 → 3,335e+04 | -0,3 % | -0,6 % | +0,0 % | -0,6 % | 3,432e+04 → 3,432e+04 | 3,46e+04 → 3,446e+04 | 3,49e+04 → 3,48e+04 |
| WebAssembly SIMD · Z modifié | 3,33e+04 → 3,345e+04 | +0,5 % | -0,3 % | -0,4 % | -0,4 % | 3,453e+04 → 3,45e+04 | 3,49e+04 → 3,476e+04 | 3,55e+04 → 3,49e+04 |
| WebAssembly SIMD · Premier geste | 3,42e+04 → 3,41e+04 | -5,8 % | — | — | — | — | — | 3,67e+04 → 3,42e+04 |
| WebAssembly SIMD · Rotation | 3,46e+04 → 3,385e+04 | -1,3 % | +0,4 % | +0,1 % | +0,3 % | 3,673e+04 → 3,535e+04 | 3,723e+04 → 3,658e+04 | 4,1e+04 → 4,6e+04 |
| WebAssembly SIMD · Grille modifiée | 3,345e+04 → 3,36e+04 | +0,4 % | +1,5 % | +1,5 % | +0,5 % | 3,443e+04 → 3,495e+04 | 3,515e+04 → 3,712e+04 | 4,83e+04 → 3,82e+04 |
| Windows x64 · Réception initiale | 9,61e+04 → 9,85e+04 | +8,0 % | — | — | — | — | — | 9,76e+04 → 1,038e+05 |
| Windows x64 · Trame répétée | 3,325e+04 → 3,34e+04 | +0,9 % | +0,3 % | +0,0 % | +0,6 % | 3,423e+04 → 3,435e+04 | 3,443e+04 → 3,476e+04 | 3,46e+04 → 3,51e+04 |
| Windows x64 · Après survol | 3,345e+04 → 3,345e+04 | +0,5 % | +1,0 % | +1,5 % | +0,8 % | 3,433e+04 → 3,453e+04 | 3,446e+04 → 3,46e+04 | 3,52e+04 → 3,52e+04 |
| Windows x64 · Z modifié | 3,31e+04 → 3,33e+04 | +0,6 % | +0,1 % | +0,1 % | -0,3 % | 3,413e+04 → 3,42e+04 | 3,479e+04 → 3,476e+04 | 3,51e+04 → 3,51e+04 |
| Windows x64 · Premier geste | 3,41e+04 → 3,38e+04 | -0,9 % | — | — | — | — | — | 5,06e+04 → 3,4e+04 |
| Windows x64 · Rotation | 3,4e+04 → 3,34e+04 | -2,9 % | -2,7 % | -3,0 % | -8,4 % | 3,593e+04 → 3,443e+04 | 3,753e+04 → 3,45e+04 | 4,39e+04 → 3,78e+04 |
| Windows x64 · Grille modifiée | 3,34e+04 → 3,33e+04 | +0,0 % | -1,6 % | -2,0 % | -1,8 % | 3,435e+04 → 3,405e+04 | 3,463e+04 → 3,446e+04 | 3,6e+04 → 3,64e+04 |

## VS Code installé sous Windows

### VS Code · commandes

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Produit sans affichage | 446,9 → 337,5 | -25,2 % | -44,1 % | -81,6 % | +3,3 % | 6175 → 1122 | 2,018e+04 → 2,896e+04 | 8,185e+04 → 8,699e+04 |
| WebAssembly SIMD · Produit avec disp | 382,8 → 349,6 | -5,1 % | -9,1 % | -22,8 % | +21,7 % | 1565 → 1098 | 1,033e+04 → 1,257e+04 | 6,608e+04 → 6,094e+04 |
| Windows x64 · Produit sans affichage | 384,1 → 383,3 | -0,2 % | -1,5 % | -9,7 % | +41,6 % | 1021 → 1005 | 9847 → 9520 | 5,979e+04 → 5,134e+04 |
| Windows x64 · Produit avec disp | 363,3 → 365,8 | -0,9 % | -10,5 % | -14,6 % | +16,2 % | 1116 → 750,4 | 7686 → 6684 | 6,43e+04 → 9,955e+04 |

### VS Code · affichage par lot

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 4,406e+04 → 4,314e+04 | -2,8 % | -5,1 % | -5,9 % | -12,4 % | 6,681e+04 → 6,373e+04 | 9,426e+04 → 9,082e+04 | 3,487e+05 → 3,449e+05 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 5,484e+04 → 5,332e+04 | -2,9 % | -5,3 % | -5,7 % | -11,2 % | 7,735e+04 → 7,678e+04 | 1,06e+05 → 1,007e+05 | 3,576e+05 → 3,577e+05 |
| WebAssembly SIMD · Dernière commande → retour | 4413 → 4550 | +7,1 % | +10,1 % | +20,0 % | +3,7 % | 1,473e+04 → 1,992e+04 | 2,57e+04 → 3,456e+04 | 4,686e+04 → 4,197e+04 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 8,869e+04 → 8,539e+04 | +6,6 % | +11,2 % | -7,7 % | -15,3 % | 1,766e+05 → 1,63e+05 | 2,391e+05 → 2,026e+05 | 4,543e+05 → 3,892e+05 |
| Windows x64 · Dernière commande → texte dans le panneau | 3,337e+04 → 3,039e+04 | -12,0 % | -0,8 % | -0,8 % | +9,2 % | 5,299e+04 → 5,074e+04 | 5,884e+04 → 6,181e+04 | 1,126e+05 → 1,851e+06 |
| Windows x64 · Dernière commande → deux rafraîchissements | 4,468e+04 → 4,058e+04 | -9,2 % | +0,4 % | -2,5 % | +0,8 % | 6,442e+04 → 6,278e+04 | 7,185e+04 → 7,242e+04 | 1,23e+05 → 1,863e+06 |
| Windows x64 · Dernière commande → retour | 1326 → 1279 | -3,5 % | -19,0 % | -60,6 % | -17,3 % | 8657 → 3411 | 1,702e+04 → 1,408e+04 | 4,819e+04 → 7,09e+04 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 6,308e+04 → 6,149e+04 | -1,1 % | -3,9 % | -1,0 % | +2,1 % | 8,756e+04 → 8,39e+04 | 1,299e+05 → 1,057e+05 | 1,497e+05 → 1,88e+06 |

### VS Code · après 1 000 commandes

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 4,329e+04 → 3,961e+04 | -8,5 % | -8,9 % | -15,1 % | -18,5 % | 6,452e+04 → 6,266e+04 | 8,061e+04 → 7,198e+04 | 1,351e+05 → 1,281e+05 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 5,526e+04 → 4,903e+04 | -11,3 % | -7,0 % | -9,7 % | -15,8 % | 7,341e+04 → 7,474e+04 | 9,266e+04 → 8,262e+04 | 1,426e+05 → 1,407e+05 |
| WebAssembly SIMD · Dernière commande → retour | 5157 → 5853 | +13,5 % | +26,0 % | -10,3 % | -10,8 % | 1,539e+04 → 3,123e+04 | 3,372e+04 → 3,802e+04 | 4,354e+04 → 1,051e+05 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 1,048e+05 → 8,877e+04 | -21,2 % | -17,9 % | -19,2 % | -27,6 % | 1,863e+05 → 1,616e+05 | 2,014e+05 → 2,006e+05 | 4,116e+05 → 4,686e+05 |
| Windows x64 · Dernière commande → texte dans le panneau | 3,383e+04 → 3,459e+04 | +4,0 % | +5,4 % | +8,9 % | +25,5 % | 5,45e+04 → 5,935e+04 | 7,411e+04 → 9,303e+04 | 3,543e+05 → 4,791e+05 |
| Windows x64 · Dernière commande → deux rafraîchissements | 4,416e+04 → 4,483e+04 | +1,6 % | +7,6 % | +10,3 % | +19,7 % | 6,481e+04 → 7,147e+04 | 8,76e+04 → 1,049e+05 | 3,615e+05 → 4,902e+05 |
| Windows x64 · Dernière commande → retour | 1198 → 1238 | +7,8 % | +14,7 % | -26,7 % | -0,5 % | 6453 → 4664 | 8706 → 8661 | 1,864e+04 → 5,702e+04 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 6,215e+04 → 6,332e+04 | +1,9 % | +10,4 % | +8,3 % | +24,5 % | 8,319e+04 → 8,828e+04 | 1,015e+05 → 1,264e+05 | 3,812e+05 → 5,125e+05 |

### Windows 0.55 → 0.65

| Édition ou scénario | P50 µs | Δ P50 | Δ P90 | Δ P95 | Δ P99 | P95 µs | P99 µs | Max µs |
|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD · Produit 256 × 256 | 202 → 37 | -81,7 % | -71,8 % | -68,1 % | -66,2 % | 561,1 → 141 | 1097 → 242,2 | 4,338e+04 → 2,638e+04 |
| WebAssembly SIMD · Puissance matricielle | 75 → 38 | -49,3 % | -52,7 % | -49,0 % | -40,4 % | 312 → 131 | 448,1 → 308,3 | 3935 → 2105 |
| WebAssembly SIMD · SVD fixe | 64 → 39 | -39,1 % | -44,4 % | -38,9 % | -4,6 % | 275,2 → 168,2 | 461,1 → 590,1 | 1583 → 2207 |
| WebAssembly SIMD · Produit à trois bandes variables | 277 → 238,5 | -20,4 % | -18,2 % | -14,3 % | -16,4 % | 520 → 498 | 985 → 823,8 | 4217 → 3466 |
| WebAssembly SIMD · FFT complexe 997 | 109 → 106,5 | -2,3 % | -1,4 % | -5,5 % | -4,3 % | 327 → 309 | 470 → 441,3 | 2,564e+04 → 3,396e+04 |
| WebAssembly SIMD · Trois colonnes variables à droite | 160 → 115 | -29,4 % | -19,3 % | -10,7 % | -15,0 % | 341 → 297 | 461,1 → 412,1 | 1455 → 1468 |
| Windows x64 · Produit 256 × 256 | 200 → 33 | -83,2 % | -75,3 % | -73,5 % | -68,1 % | 541,1 → 150 | 740,1 → 266 | 1510 → 2076 |
| Windows x64 · Puissance matricielle | 115 → 27 | -75,7 % | -72,4 % | -69,3 % | -68,6 % | 363,1 → 123 | 527,2 → 204,3 | 2610 → 615 |
| Windows x64 · SVD fixe | 86 → 32 | -62,8 % | -71,0 % | -67,4 % | -61,7 % | 325,1 → 106 | 435,1 → 180 | 1177 → 763 |
| Windows x64 · Produit à trois bandes variables | 522 → 364 | -33,3 % | -35,8 % | -35,0 % | -32,0 % | 989,1 → 652,2 | 1133 → 771 | 2722 → 1810 |
| Windows x64 · FFT complexe 997 | 105 → 98 | -6,8 % | -7,9 % | -8,7 % | -7,0 % | 311 → 284 | 415,2 → 386 | 1310 → 848 |
| Windows x64 · Trois colonnes variables à droite | 609 → 391 | -35,8 % | -30,9 % | -31,0 % | -28,6 % | 1007 → 695,1 | 1817 → 1218 | 9922 → 7517 |

### Charge et reprises de VS Code
Sur les quatorze hôtes, douze sont chronométrés et deux réservés aux essais scientifiques. Les quatorze hôtes d’extension ont rendu un code de sortie nul. Le lanceur a fermé neuf enveloppes Electron restées ouvertes après validation et trente secondes supplémentaires. Les profils both désignent la 0.64 et final la révision 3. N désigne le natif et W le portable. Le premier profil natif R3 a partagé le début de la mesure avec les derniers contrôles de fidélité Chromium. Les deux premiers passages du témoin portable ont nécessité une reprise sur profil neuf, après une expiration de la CLI puis une édition de document refusée dans le deuxième essai. Les 165 lots complets sont exigés, même si le code de sortie est nul. Les traces incomplètes sont conservées dans le dossier de qualification locale. La charge du poste limite les conclusions sur les écarts de quelques millisecondes.

| Profil | CPU médian | Minimum disponible en Mio |
|---|---|---|
| bothN | 100 % | 734 |
| bothN2 | 100 % | 3613 |
| bothN3 | 100 % | 3858 |
| bothW | 100 % | 590 |
| bothW2 | 100 % | 3477 |
| bothW3 | 100 % | 3790 |
| finalN | 100 % | 1296 |
| finalN2 | 100 % | 3258 |
| finalN3 | 100 % | 3111 |
| finalW | 100 % | 1671 |
| finalW2 | 100 % | 1312 |
| finalW3 | 100 % | 2468 |

## Références et intégrité
Sur les 16 cas mesurés sur le même hôte Linux x64 que MATLAB R2025b, la médiane du calcul Rust est inférieure dans 16 cas et celles des workers natif et portable dans 14 chacun. Au P95, les décomptes sont respectivement de 16, 13 et 7. La portée est limitée aux commandes du banc.
Les archives 0.55 des autres plateformes sont descriptives. Les comparaisons locales appariées avec 0.55 portent sur Windows natif et portable. Les essais VS Code sont limités à Windows. NVDA reste à vérifier.
Les suites comptent 515 tests Rust, 216 tests Node portables et 219 par édition native. Les trois modes Windows ont reproduit chacun 412 sorties MATLAB historiques sur 95 978 valeurs. Le jeu Simulink supplémentaire couvre 910 valeurs dont les temps. La comparaison électrothermique couvre 32 032 valeurs. Ces essais ne démontrent pas une compatibilité générale.

| Édition | SHA-256 du VSIX |
|---|---|
| matlab-free-vscode-0.65.0.vsix | cab11cd87cbe868c6215be0f0d924070660a8ccb957210617567bc40fa9f181b |
| matlab-free-vscode-darwin-arm64-0.65.0.vsix | b9decd299f38cfb4074e252ed4ab5bbe3298aef2e0084630d077fac8573989f3 |
| matlab-free-vscode-darwin-x64-0.65.0.vsix | 509466204f096218e49db1777e6f63178dc1bfcdd4c8e4972ca6afd3c88b408b |
| matlab-free-vscode-linux-arm64-0.65.0.vsix | 7cf9b8cedc3b675f8247cd46b1c7fd9b77a99a6c6224486523ddd44a212b9e20 |
| matlab-free-vscode-linux-x64-0.65.0.vsix | 216b449d240d1e35b3237fe24d85418f88c1bf6f406bc3646fbf2c52eca45855 |
| matlab-free-vscode-win32-x64-0.65.0.vsix | d764a5856878f97e3e1b8ec791d5494dda29d6cd1c289b67a55ec1f6cc996155 |
