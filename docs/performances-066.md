# Performances 0.66.0 R2 face à la 0.65.0 R3

> Rectificatif R2 · La durée `paint-last` mesure la sortie texte de `disp` après `runSection`. Les écarts de +36,3 % et +4,6 % ne renseignent pas sur la rotation. Les rotations R2 dans Chromium sont une série distincte. Voir les [mesures corrigées et le comparatif R3](performances-066-r3.md).

[Rapport interactif](performances-066.html) · [Données par campagne](benchmark-066.json) · [VSIX contrôlés](version-066.md) · [Historique 0.65](performances-065.md)

## Variations du P95 par édition

Les pourcentages négatifs indiquent moins de temps. La récurrence scalaire fait 4 096 tours avec deux affectations et trois valeurs de sortie. Son accélération ne préjuge ni du produit matriciel ni des boucles contenant des appels. Les colonnes FFT et 384 utilisent ici les séries de 20 000 appels. La colonne worker couvre un autre parcours avec données variables.

| Édition | Boucle Node 24 | Boucle Node 26 | 256³ | 384 × 64 × 32 | FFT 1 025 réelle | FFT 997 complexe | FFT 4 096 complexe | Worker FFT |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| wasm | -97,6 % | -97,6 % | ≈ 0,0 % | -4,3 % | -2,4 % | -0,8 % | -1,0 % | +1,1 % |
| win32-x64 | -95,6 % | -95,9 % | +0,9 % | +1,4 % | +0,4 % | +0,1 % | +0,2 % | -2,0 % |
| linux-x64 | -95,7 % | -95,3 % | -4,2 % | -1,4 % | -0,3 % | ≈ 0,0 % | +1,9 % | -3,1 % |
| linux-arm64 | -96,8 % | -96,5 % | -1,0 % | -3,1 % | -0,1 % | ≈ 0,0 % | -0,5 % | -1,6 % |
| darwin-x64 | -95,8 % | -95,9 % | ≈ 0,0 % | -0,4 % | +0,4 % | -0,3 % | +0,4 % | -2,0 % |
| darwin-arm64 | -93,9 % | -94,2 % | +2,7 % | +0,9 % | +0,8 % | +0,6 % | -0,9 % | -3,8 % |

## Protocole reproductible

Cinq campagnes GitHub [52521287056](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52521287056) · [52521294230](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52521294230) · [52521301362](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52521301362) · [52521307744](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52521307744) · [52521314736](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52521314736). [Révision du banc](https://github.com/MariusYvard/matlab-free-vscode/commit/5438a8582b6985c662378a5a2ed63415a81c9795) avec contrôle du seul écart de workflow depuis le [binaire qualifié](https://github.com/MariusYvard/matlab-free-vscode/commit/00662fed17c01abf829f7f07ab6535d1750cf586). Les mêmes VSIX sont téléchargés pour chaque paire, le témoin est le [build R3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52487360511). Les empreintes des moteurs sont rapprochées des paquets extraits et la comparaison MFM1 vérifie les valeurs hors du chronométrage. Un autre contrôle relit 2 749 réponses matricielles du candidat par cible, soit 8 785 coefficients par rejeu.

- Deux moteurs sur la même machine, alternance par groupes de douze pour les commandes, scénarios directs inversés aux campagnes 2 et 4. Le portable tourne sous Windows x64. La série principale utilise Node 24.24.0, les séries « current » utilisent [Node 26.15.1](https://nodejs.org/en/download/current) contrôlé à l’exécution. Le premier candidat non retenu a parfois reçu Node 27 alpha par résolution automatique, ses résultats sont exclus de ce tableau R2.
- Les séries « full » et « current » ont 5 tours de chauffe puis 120 mesures, « critical » et « tails » ont 500 tours de chauffe puis 5 000 et 20 000 mesures. La commande inclut la session et, en natif, le transport vers le processus. Le worker est mesuré séparément avec 1 000 appels et un profil de 300 appels. Les timings de profil sont instrumentés et ne s’additionnent pas entre quantiles.
- En microsecondes de la R3 vers la R2, médianes de cinq percentiles interpolés, sauf la colonne Max qui retient les pointes absolues sur les cinq essais. Les écarts relatifs sont les médianes des cinq écarts appariés. Le rapport des deux médianes peut donc être différent. P99,9 sur les séries courtes est proche du maximum. Aucun seuil de bruit arbitraire, aucune suppression d’observation défavorable.
- Les durées de calcul pur, les allocations et la contention ne sont pas isolées par ces seules commandes. Le système, le processeur, la mémoire disponible selon la série et les cinq paires restent dans les données. Le fichier measurements.zip de la livraison contient 180 fichiers, dont 30 bilans des contrôles de trames. Ce protocole ne fournit pas un classement face à MATLAB ni une comparaison directe à la 0.55 sur ces machines.

## Mémoire observée

La mémoire résidente (RSS) du processus Node est commune aux deux workers. Les bornes sont les plus petites et plus grandes lectures en début et fin de scénario sur les cinq essais. Elles excluent la mémoire des exécutables natifs séparés. La mémoire libre minimale porte sur les instantanés avant et après les séries critiques. Les octets de croissance de la mémoire linéaire WASM sont cumulés pendant le profilage, témoin puis candidat. Ils ne mesurent ni le nombre ni le volume des allocations Rust.

| Édition | RSS min. Mio | RSS max. Mio | Libre min. Mio | Croissance WASM en octets |
|---|---:|---:|---:|---:|
| wasm | 85,7 | 151,6 | 13 679,7 | 0 / 0 |
| win32-x64 | 63,5 | 206,3 | 13 504,4 | — |
| linux-x64 | 77,6 | 238,7 | 14 129,9 | — |
| linux-arm64 | 71,7 | 227,2 | 14 786,8 | — |
| darwin-x64 | 60,8 | 179,9 | 6 757,4 | — |
| darwin-arm64 | 71,0 | 262,0 | 72,9 | — |

## Hausses de latence à étudier

41 hausses médianes du P95 sur 108 combinaisons critiques, longues ou worker hors profil. Une hausse répétée mérite une mesure ciblée, une seule série ne permet pas d’attribuer une cause au compilateur, au cache ou au système.

| Édition | Série | P95 en µs | Variation | Campagnes en hausse |
|---|---|---|---:|---:|
| linux-x64 | worker · repeat-power | 38,00 → 39,00 | +6,7 % | 4/5 |
| darwin-arm64 | worker · repeat-large | 78,05 → 80,10 | +6,5 % | 4/5 |
| linux-x64 | critical · shape-32x32x32 | 39,78 → 41,40 | +3,3 % | 5/5 |
| win32-x64 | worker · repeat-power | 89,05 → 92,00 | +3,3 % | 3/5 |
| darwin-x64 | critical · shape-512x64x32 | 438,15 → 451,70 | +2,7 % | 5/5 |
| darwin-arm64 | critical · shape-256x256x256 | 453,59 → 454,46 | +2,7 % | 5/5 |
| darwin-x64 | critical · fft-1025-real | 318,53 → 316,65 | +2,2 % | 3/5 |
| linux-x64 | critical · rows-3-auto | 84,73 → 84,12 | +2,2 % | 3/5 |
| win32-x64 | critical · shape-32x32x32 | 97,10 → 97,20 | +1,9 % | 5/5 |
| linux-x64 | tails · fft-4096-complex | 54,71 → 56,17 | +1,9 % | 4/5 |
| darwin-arm64 | worker · repeat-power | 89,00 → 91,05 | +1,5 % | 3/5 |
| linux-x64 | critical · shape-512x64x32 | 72,12 → 109,62 | +1,5 % | 4/5 |
| darwin-arm64 | critical · shape-32x32x32 | 98,05 → 98,63 | +1,5 % | 3/5 |
| win32-x64 | tails · shape-384x64x32 | 114,11 → 117,30 | +1,4 % | 3/5 |
| darwin-arm64 | critical · fft-1025-real | 157,76 → 164,88 | +1,4 % | 3/5 |
| linux-x64 | critical · fft-4096-complex | 54,72 → 91,52 | +1,3 % | 3/5 |
| darwin-x64 | critical · rows-3-auto | 497,44 → 504,80 | +1,3 % | 3/5 |
| wasm | worker · repeat-power | 86,00 → 85,05 | +1,2 % | 3/5 |
| wasm | worker · variable-primefft | 255,10 → 256,05 | +1,1 % | 3/5 |
| linux-arm64 | critical · shape-512x64x32 | 98,05 → 99,12 | +1,0 % | 4/5 |
| win32-x64 | critical · shape-256x256x256 | 261,11 → 276,61 | +0,9 % | 3/5 |
| linux-x64 | critical · fft-1025-real | 42,29 → 42,24 | +0,9 % | 3/5 |
| darwin-arm64 | tails · shape-384x64x32 | 149,29 → 149,25 | +0,9 % | 3/5 |
| linux-arm64 | critical · fft-1025-real | 45,50 → 45,78 | +0,8 % | 5/5 |
| darwin-arm64 | critical · fft-4096-complex | 197,64 → 199,26 | +0,8 % | 3/5 |
| darwin-x64 | worker · repeat-large | 314,00 → 327,00 | +0,8 % | 4/5 |
| darwin-arm64 | tails · fft-1025-real | 127,29 → 130,96 | +0,8 % | 3/5 |
| darwin-arm64 | critical · shape-512x64x32 | 169,50 → 175,89 | +0,8 % | 3/5 |
| darwin-arm64 | tails · fft-997-complex | 135,17 → 132,21 | +0,6 % | 4/5 |
| darwin-x64 | tails · fft-4096-complex | 529,28 → 538,00 | +0,4 % | 3/5 |
| darwin-arm64 | critical · rows-3-auto | 214,75 → 216,22 | +0,4 % | 3/5 |
| win32-x64 | critical · fft-997-complex | 110,20 → 110,00 | +0,4 % | 3/5 |
| darwin-x64 | tails · fft-1025-real | 386,85 → 389,10 | +0,4 % | 3/5 |
| win32-x64 | tails · fft-1025-real | 103,60 → 104,40 | +0,4 % | 3/5 |
| linux-arm64 | critical · shape-32x32x32 | 22,98 → 23,01 | +0,2 % | 4/5 |
| win32-x64 | tails · fft-4096-complex | 113,40 → 112,00 | +0,2 % | 3/5 |
| win32-x64 | critical · shape-512x64x32 | 111,62 → 111,81 | +0,2 % | 3/5 |
| linux-arm64 | critical · fft-997-complex | 56,87 → 56,84 | +0,1 % | 4/5 |
| win32-x64 | tails · fft-997-complex | 109,30 → 109,30 | +0,1 % | 3/5 |
| win32-x64 | critical · rows-3-auto | 161,31 → 161,40 | +0,1 % | 3/5 |
| linux-x64 | tails · fft-997-complex | 49,32 → 49,81 | ≈ 0,0 % | 3/5 |

## VS Code 1.151.1 sur le poste Windows

Trois passages par paire et par moteur dans des profils isolés. Durées en millisecondes, médianes des trois percentiles, y compris pour P100. Les 12 profils chronométrés couvrent 24 000 commandes et 1 980 lots de sorties texte, dont 60 d’échauffement. Deux profils supplémentaires couvrent les parcours scientifiques. Les mesures de la webview jusqu’au rappel d’affichage constituent une approximation du rendu et ne mesurent pas la dalle physique. Les profils et temps individuels sont conservés dans la livraison.

| Mode et mesure | P50 | P90 | P95 | P99 | P100 | Δ P95 |
|---|---|---|---|---|---|---:|
| native · fixed | 0,352 → 0,356 | 0,639 → 0,784 | 0,732 → 1,074 | 1,303 → 6,552 | 3,101 → 23,953 | +46,9 % |
| native · recalc | 0,289 → 0,337 | 0,631 → 0,619 | 0,738 → 0,802 | 1,179 → 3,333 | 5,062 → 32,717 | +8,7 % |
| native · seen-last | 28,750 → 34,965 | 37,761 → 53,887 | 40,142 → 59,881 | 45,390 → 79,784 | 58,635 → 221,960 | +49,2 % |
| native · late-seen-last | 28,074 → 31,278 | 40,690 → 44,433 | 43,268 → 46,292 | 51,293 → 51,961 | 53,491 → 56,027 | +7,0 % |
| native · paint-last | 40,159 → 45,158 | 51,047 → 65,561 | 52,946 → 72,151 | 55,696 → 91,534 | 71,635 → 240,160 | +36,3 % |
| native · late-paint-last | 38,341 → 42,218 | 54,163 → 55,097 | 55,818 → 58,325 | 63,110 → 64,607 | 65,191 → 66,425 | +4,5 % |
| native · end-last | 0,896 → 1,341 | 1,405 → 3,166 | 1,696 → 12,386 | 2,474 → 52,462 | 2,691 → 68,119 | +630,3 % |
| native · late-end-last | 0,979 → 1,104 | 1,280 → 2,942 | 1,473 → 4,056 | 1,532 → 17,421 | 1,561 → 20,543 | +175,3 % |
| native · paint-startSerial | 53,627 → 65,468 | 64,175 → 90,723 | 67,242 → 98,859 | 70,070 → 136,182 | 98,840 → 258,667 | +47,0 % |
| native · late-paint-startSerial | 53,071 → 60,786 | 68,163 → 77,607 | 69,893 → 80,427 | 80,246 → 83,456 | 83,194 → 84,342 | +15,1 % |
| wasm · fixed | 0,390 → 0,395 | 1,098 → 0,913 | 2,734 → 2,142 | 10,115 → 5,822 | 41,824 → 25,686 | -21,6 % |
| wasm · recalc | 0,268 → 0,392 | 0,546 → 0,776 | 0,653 → 1,034 | 1,102 → 2,012 | 3,578 → 6,688 | +58,3 % |
| wasm · seen-last | 29,744 → 31,489 | 42,177 → 46,757 | 45,021 → 50,025 | 54,632 → 68,159 | 58,176 → 336,971 | +11,1 % |
| wasm · late-seen-last | 30,450 → 40,530 | 41,149 → 54,762 | 43,506 → 56,022 | 50,589 → 62,116 | 51,396 → 63,359 | +28,8 % |
| wasm · paint-last | 39,644 → 40,677 | 54,491 → 58,492 | 58,083 → 60,782 | 66,484 → 78,344 | 70,976 → 345,572 | +4,6 % |
| wasm · late-paint-last | 39,218 → 53,884 | 53,932 → 68,111 | 57,939 → 72,299 | 62,332 → 75,036 | 64,793 → 76,293 | +24,8 % |
| wasm · end-last | 0,909 → 1,219 | 1,497 → 4,045 | 1,767 → 6,931 | 2,633 → 15,805 | 6,557 → 17,165 | +292,2 % |
| wasm · late-end-last | 0,976 → 3,139 | 1,749 → 8,938 | 1,826 → 11,619 | 2,645 → 23,073 | 3,027 → 29,084 | +536,2 % |
| wasm · paint-startSerial | 53,687 → 59,589 | 71,547 → 81,351 | 75,776 → 91,964 | 86,059 → 160,226 | 98,478 → 358,067 | +21,4 % |
| wasm · late-paint-startSerial | 52,210 → 79,957 | 69,777 → 101,039 | 71,596 → 115,792 | 75,836 → 158,774 | 76,728 → 170,956 | +61,7 % |

## Mesures détaillées en microsecondes

### wasm

AMD EPYC 7763 64-Core Processor                , INTEL(R) XEON(R) PLATINUM 8573C, Intel(R) Xeon(R) 6973P-C

| Série | Appels | P50 | P90 | P95 | P99 | P99,9 | Max | Δ P95 | Δ P99 |
|---|---:|---|---|---|---|---|---|---:|---:|
| critical · shape-32x32x32 | 5 000 | 8,20 → 8,00 | 11,90 → 13,80 | 15,90 → 16,30 | 30,11 → 30,91 | 69,40 → 72,21 | 768,50 → 8 406,70 | -4,1 % | -2,5 % |
| critical · rows-3-auto | 5 000 | 26,20 → 25,70 | 33,30 → 32,50 | 38,00 → 38,10 | 64,90 → 62,20 | 87,31 → 96,41 | 450,60 → 429,70 | -0,8 % | +1,1 % |
| critical · shape-256x256x256 | 5 000 | 67,60 → 67,00 | 76,80 → 75,70 | 96,02 → 93,22 | 124,80 → 124,30 | 155,70 → 174,00 | 2 203,00 → 327,20 | ≈ 0,0 % | -0,4 % |
| critical · shape-384x64x32 | 5 000 | 9,80 → 9,50 | 14,70 → 14,60 | 16,70 → 16,30 | 26,70 → 24,60 | 56,50 → 56,10 | 195,80 → 150,40 | -4,0 % | -7,4 % |
| critical · shape-512x64x32 | 5 000 | 9,80 → 9,40 | 14,70 → 14,40 | 16,80 → 16,50 | 26,50 → 24,40 | 54,50 → 62,00 | 238,60 → 268,90 | -3,6 % | -4,7 % |
| critical · fft-997-complex | 5 000 | 39,30 → 38,80 | 45,80 → 44,90 | 62,20 → 61,30 | 78,90 → 77,21 | 106,01 → 105,90 | 253,50 → 3 548,50 | -1,4 % | -0,7 % |
| critical · fft-1025-real | 5 000 | 50,50 → 48,30 | 56,00 → 54,10 | 71,00 → 69,70 | 92,40 → 89,90 | 124,10 → 156,20 | 1 453,90 → 450,80 | -0,8 % | -2,4 % |
| critical · fft-4096-complex | 5 000 | 37,40 → 36,90 | 43,40 → 42,80 | 52,91 → 51,80 | 75,50 → 74,30 | 114,22 → 95,90 | 1 493,20 → 294,70 | -2,1 % | -1,3 % |
| tails · shape-384x64x32 | 20 000 | 10,10 → 9,70 | 16,00 → 15,30 | 18,50 → 17,70 | 35,10 → 35,40 | 61,10 → 60,30 | 845,50 → 1 220,10 | -4,3 % | -1,7 % |
| tails · fft-997-complex | 20 000 | 38,00 → 38,70 | 43,80 → 44,20 | 53,20 → 52,80 | 78,30 → 78,50 | 101,30 → 106,90 | 250,90 → 312,10 | -0,8 % | -0,2 % |
| tails · fft-1025-real | 20 000 | 49,80 → 48,80 | 55,80 → 54,30 | 64,20 → 63,01 | 92,70 → 90,30 | 118,30 → 122,90 | 938,90 → 1 516,20 | -2,4 % | -1,3 % |
| tails · fft-4096-complex | 20 000 | 36,50 → 36,20 | 42,20 → 42,40 | 52,80 → 53,10 | 74,10 → 74,10 | 106,70 → 108,30 | 1 162,60 → 776,80 | -1,0 % | -1,2 % |
| full · recurrence | 120 | 4 027,90 → 57,10 | 4 084,90 → 73,38 | 4 127,05 → 85,31 | 5 998,76 → 114,86 | 6 318,45 → 154,69 | 7 787,20 → 266,90 | -97,6 % | -97,6 % |
| current · recurrence | 120 | 4 047,05 → 62,80 | 4 148,76 → 85,86 | 4 299,06 → 97,54 | 4 601,29 → 117,89 | 6 404,32 → 142,96 | 7 429,50 → 210,70 | -97,6 % | -97,4 % |
| worker · repeat-large | 1 000 | 57,00 → 56,00 | 73,00 → 71,00 | 91,05 → 87,00 | 137,03 → 125,07 | 602,18 → 604,30 | 3 495,00 → 3 229,00 | 0,0 % | +2,2 % |
| worker · repeat-power | 1 000 | 54,00 → 54,00 | 74,10 → 71,10 | 86,00 → 85,05 | 121,03 → 131,01 | 492,33 → 580,12 | 877,00 → 838,00 | +1,2 % | +7,3 % |
| worker · repeat-singular | 1 000 | 55,00 → 55,00 | 68,00 → 69,00 | 83,00 → 81,00 | 123,00 → 120,00 | 578,24 → 546,34 | 899,00 → 1 129,00 | 0,0 % | -0,8 % |
| worker · variable-bands | 1 000 | 189,00 → 188,00 | 267,00 → 264,10 | 295,05 → 293,05 | 356,01 → 413,05 | 610,19 → 3 030,62 | 7 491,00 → 6 193,00 | -0,7 % | +9,9 % |
| worker · variable-primefft | 1 000 | 159,00 → 158,00 | 233,00 → 234,00 | 255,10 → 256,05 | 353,19 → 317,04 | 3 899,31 → 991,24 | 13 241,00 → 9 557,00 | +1,1 % | -1,6 % |
| worker · variable-columns055 | 1 000 | 159,00 → 158,00 | 225,20 → 221,00 | 246,05 → 244,10 | 304,12 → 289,03 | 581,06 → 3 964,87 | 1 691,00 → 16 192,00 | -0,8 % | -4,9 % |

### win32-x64

AMD EPYC 7763 64-Core Processor                , INTEL(R) XEON(R) PLATINUM 8573C, Intel(R) Xeon(R) 6973P-C

| Série | Appels | P50 | P90 | P95 | P99 | P99,9 | Max | Δ P95 | Δ P99 |
|---|---:|---|---|---|---|---|---|---:|---:|
| critical · shape-32x32x32 | 5 000 | 64,90 → 65,10 | 82,41 → 83,51 | 97,10 → 97,20 | 112,11 → 112,70 | 280,62 → 259,21 | 1 111,50 → 1 349,30 | +1,9 % | +1,9 % |
| critical · rows-3-auto | 5 000 | 84,70 → 84,60 | 141,62 → 140,60 | 161,31 → 161,40 | 199,21 → 199,50 | 260,60 → 251,40 | 1 967,80 → 2 381,20 | +0,1 % | -0,3 % |
| critical · shape-256x256x256 | 5 000 | 150,80 → 151,10 | 229,11 → 243,92 | 261,11 → 276,61 | 301,40 → 330,10 | 362,24 → 418,60 | 1 339,50 → 1 560,70 | +0,9 % | +1,6 % |
| critical · shape-384x64x32 | 5 000 | 66,10 → 66,40 | 95,20 → 93,50 | 102,20 → 100,80 | 209,70 → 211,70 | 254,01 → 269,01 | 1 714,10 → 577,60 | -2,3 % | -1,0 % |
| critical · shape-512x64x32 | 5 000 | 67,80 → 67,90 | 97,80 → 97,50 | 111,62 → 111,81 | 207,81 → 206,50 | 263,70 → 256,70 | 612,10 → 1 251,50 | +0,2 % | -0,6 % |
| critical · fft-997-complex | 5 000 | 76,30 → 76,70 | 99,21 → 98,51 | 110,20 → 110,00 | 138,80 → 141,80 | 248,91 → 259,91 | 317,30 → 352,90 | +0,4 % | +2,7 % |
| critical · fft-1025-real | 5 000 | 71,80 → 72,10 | 94,30 → 94,40 | 105,80 → 105,90 | 136,71 → 136,80 | 259,61 → 247,30 | 1 932,90 → 1 377,10 | -0,8 % | -1,7 % |
| critical · fft-4096-complex | 5 000 | 85,15 → 79,70 | 111,40 → 110,00 | 124,20 → 123,60 | 184,01 → 155,00 | 313,40 → 283,00 | 1 049,00 → 1 862,50 | -1,1 % | -6,1 % |
| tails · shape-384x64x32 | 20 000 | 65,90 → 66,40 | 96,80 → 96,80 | 114,11 → 117,30 | 243,10 → 242,70 | 306,90 → 302,80 | 941,80 → 1 309,20 | +1,4 % | -0,3 % |
| tails · fft-997-complex | 20 000 | 75,40 → 75,20 | 98,91 → 100,90 | 109,30 → 109,30 | 135,20 → 138,90 | 271,50 → 275,00 | 1 579,70 → 981,80 | +0,1 % | +1,9 % |
| tails · fft-1025-real | 20 000 | 71,30 → 71,80 | 91,50 → 92,80 | 103,60 → 104,40 | 128,70 → 130,51 | 303,80 → 282,50 | 2 796,80 → 1 024,50 | +0,4 % | +0,2 % |
| tails · fft-4096-complex | 20 000 | 77,60 → 78,00 | 107,90 → 107,50 | 113,40 → 112,00 | 141,10 → 232,30 | 296,90 → 305,80 | 4 349,90 → 1 161,30 | +0,2 % | +39,7 % |
| full · recurrence | 120 | 3 429,90 → 117,90 | 3 817,20 → 184,81 | 4 077,53 → 194,94 | 4 485,67 → 293,58 | 5 217,84 → 324,26 | 7 328,80 → 1 991,70 | -95,6 % | -94,9 % |
| current · recurrence | 120 | 3 469,65 → 134,60 | 3 604,79 → 187,10 | 3 690,14 → 198,25 | 4 050,16 → 220,96 | 5 509,88 → 260,95 | 16 005,70 → 640,20 | -95,9 % | -94,8 % |
| worker · repeat-large | 1 000 | 57,00 → 57,00 | 76,00 → 76,00 | 92,05 → 89,00 | 130,00 → 144,05 | 618,43 → 704,74 | 2 049,00 → 2 090,00 | -1,1 % | +13,1 % |
| worker · repeat-power | 1 000 | 57,00 → 57,00 | 76,00 → 77,00 | 89,05 → 92,00 | 118,12 → 116,02 | 442,01 → 448,01 | 1 632,00 → 657,00 | +3,3 % | -1,8 % |
| worker · repeat-singular | 1 000 | 58,00 → 58,00 | 72,00 → 74,00 | 86,00 → 83,00 | 135,08 → 118,02 | 408,05 → 355,07 | 617,00 → 598,00 | -2,4 % | -4,1 % |
| worker · variable-bands | 1 000 | 371,00 → 364,00 | 450,00 → 442,10 | 475,05 → 467,05 | 552,01 → 554,12 | 1 240,00 → 851,49 | 6 942,00 → 5 644,00 | -1,7 % | -1,6 % |
| worker · variable-primefft | 1 000 | 198,00 → 197,00 | 252,10 → 252,10 | 279,05 → 272,00 | 347,02 → 354,02 | 617,69 → 539,10 | 1 886,00 → 868,00 | -2,0 % | +1,7 % |
| worker · variable-columns055 | 1 000 | 330,00 → 325,50 | 392,00 → 395,10 | 428,00 → 416,05 | 507,11 → 496,03 | 1 537,20 → 1 085,92 | 5 298,00 → 8 844,00 | -1,3 % | -2,8 % |

### linux-x64

AMD EPYC 7763 64-Core Processor, AMD EPYC 9V45 96-Core Processor, Intel(R) Xeon(R) 6975P-C

| Série | Appels | P50 | P90 | P95 | P99 | P99,9 | Max | Δ P95 | Δ P99 |
|---|---:|---|---|---|---|---|---|---:|---:|
| critical · shape-32x32x32 | 5 000 | 22,25 → 32,49 | 35,71 → 35,62 | 39,78 → 41,40 | 48,62 → 51,71 | 208,28 → 228,44 | 3 410,77 → 1 930,98 | +3,3 % | +3,3 % |
| critical · rows-3-auto | 5 000 | 44,99 → 45,03 | 57,93 → 57,67 | 84,73 → 84,12 | 179,66 → 177,11 | 235,60 → 220,86 | 2 567,67 → 1 517,53 | +2,2 % | -1,6 % |
| critical · shape-256x256x256 | 5 000 | 97,24 → 98,66 | 130,17 → 125,79 | 157,71 → 148,07 | 222,43 → 221,39 | 360,01 → 379,28 | 2 463,16 → 3 896,74 | -4,2 % | -0,5 % |
| critical · shape-384x64x32 | 5 000 | 36,22 → 28,60 | 46,67 → 44,51 | 65,49 → 60,25 | 196,60 → 194,30 | 241,37 → 236,98 | 2 653,90 → 535,47 | -8,0 % | -1,2 % |
| critical · shape-512x64x32 | 5 000 | 31,80 → 32,05 | 47,55 → 48,52 | 72,12 → 109,62 | 154,65 → 159,92 | 224,90 → 237,65 | 2 800,70 → 2 996,37 | +1,5 % | +3,4 % |
| critical · fft-997-complex | 5 000 | 35,91 → 32,76 | 39,45 → 39,24 | 43,81 → 43,06 | 106,10 → 104,10 | 237,60 → 245,97 | 1 695,39 → 863,17 | -1,7 % | +3,9 % |
| critical · fft-1025-real | 5 000 | 27,89 → 27,99 | 36,95 → 36,91 | 42,29 → 42,24 | 92,32 → 115,51 | 178,83 → 182,37 | 2 773,98 → 1 306,03 | +0,9 % | +1,3 % |
| critical · fft-4096-complex | 5 000 | 32,93 → 32,03 | 50,47 → 50,10 | 54,72 → 91,52 | 88,20 → 107,99 | 256,38 → 236,14 | 1 561,39 → 1 777,66 | +1,3 % | +3,5 % |
| tails · shape-384x64x32 | 20 000 | 36,82 → 36,45 | 44,33 → 43,92 | 56,35 → 55,56 | 196,03 → 196,71 | 242,87 → 254,10 | 2 718,88 → 4 061,54 | -1,4 % | -0,5 % |
| tails · fft-997-complex | 20 000 | 41,62 → 41,68 | 46,49 → 46,58 | 49,32 → 49,81 | 80,98 → 69,91 | 248,85 → 237,66 | 2 330,63 → 930,46 | ≈ 0,0 % | ≈ 0,0 % |
| tails · fft-1025-real | 20 000 | 38,18 → 38,23 | 42,38 → 43,02 | 47,31 → 47,40 | 58,89 → 58,82 | 231,87 → 263,13 | 1 133,05 → 1 117,66 | -0,3 % | -0,6 % |
| tails · fft-4096-complex | 20 000 | 38,34 → 34,91 | 49,98 → 50,28 | 54,71 → 56,17 | 166,89 → 160,95 | 282,62 → 278,44 | 1 039,53 → 2 032,61 | +1,9 % | -5,5 % |
| full · recurrence | 120 | 1 735,65 → 67,92 | 1 869,78 → 115,56 | 2 337,66 → 125,73 | 2 367,33 → 195,01 | 2 374,36 → 233,05 | 5 540,61 → 543,04 | -95,7 % | -93,5 % |
| current · recurrence | 120 | 1 734,52 → 54,47 | 1 878,62 → 77,11 | 2 356,54 → 88,96 | 2 414,95 → 114,37 | 2 428,28 → 125,29 | 5 430,16 → 705,70 | -95,3 % | -94,2 % |
| worker · repeat-large | 1 000 | 22,00 → 22,00 | 38,00 → 38,00 | 41,00 → 42,00 | 62,02 → 61,00 | 513,02 → 481,81 | 1 886,00 → 1 842,00 | 0,0 % | +5,0 % |
| worker · repeat-power | 1 000 | 24,00 → 24,00 | 37,00 → 37,00 | 38,00 → 39,00 | 60,06 → 58,06 | 328,19 → 323,15 | 735,00 → 754,00 | +6,7 % | -2,1 % |
| worker · repeat-singular | 1 000 | 25,00 → 25,00 | 36,00 → 33,10 | 36,00 → 36,00 | 60,01 → 55,01 | 266,26 → 246,12 | 619,00 → 570,00 | -3,1 % | -5,2 % |
| worker · variable-bands | 1 000 | 208,00 → 199,00 | 262,00 → 239,00 | 281,05 → 259,00 | 352,12 → 377,08 | 656,02 → 599,37 | 4 658,00 → 11 588,00 | -1,9 % | +0,9 % |
| worker · variable-primefft | 1 000 | 101,00 → 96,00 | 127,00 → 121,10 | 145,00 → 138,05 | 208,03 → 199,05 | 559,43 → 357,05 | 1 346,00 → 601,00 | -3,1 % | -7,2 % |
| worker · variable-columns055 | 1 000 | 135,00 → 127,00 | 164,00 → 171,00 | 178,05 → 188,05 | 312,02 → 277,02 | 583,71 → 578,83 | 4 294,00 → 4 404,00 | -1,9 % | +2,9 % |

### linux-arm64

Le système ne fournit pas le modèle du processeur à Node.

| Série | Appels | P50 | P90 | P95 | P99 | P99,9 | Max | Δ P95 | Δ P99 |
|---|---:|---|---|---|---|---|---|---:|---:|
| critical · shape-32x32x32 | 5 000 | 21,44 → 21,46 | 22,55 → 22,54 | 22,98 → 23,01 | 34,92 → 33,67 | 154,23 → 153,15 | 2 469,83 → 2 492,85 | +0,2 % | -0,2 % |
| critical · rows-3-auto | 5 000 | 38,24 → 38,09 | 44,46 → 43,98 | 81,28 → 81,76 | 133,63 → 132,26 | 159,87 → 161,75 | 1 072,54 → 3 289,77 | ≈ 0,0 % | -1,0 % |
| critical · shape-256x256x256 | 5 000 | 86,08 → 85,57 | 101,95 → 100,59 | 121,61 → 110,49 | 154,45 → 149,94 | 176,60 → 176,79 | 2 563,93 → 838,43 | -1,0 % | -1,0 % |
| critical · shape-384x64x32 | 5 000 | 23,00 → 23,18 | 24,87 → 24,94 | 27,39 → 27,36 | 117,22 → 120,69 | 144,20 → 144,21 | 458,66 → 871,36 | -0,1 % | +0,5 % |
| critical · shape-512x64x32 | 5 000 | 23,40 → 23,36 | 27,59 → 27,17 | 98,05 → 99,12 | 111,20 → 109,12 | 149,57 → 124,02 | 619,23 → 1 613,95 | +1,0 % | -1,5 % |
| critical · fft-997-complex | 5 000 | 52,75 → 52,78 | 55,22 → 55,02 | 56,87 → 56,84 | 102,73 → 95,62 | 182,95 → 137,85 | 1 434,97 → 1 063,49 | +0,1 % | +0,4 % |
| critical · fft-1025-real | 5 000 | 41,14 → 41,13 | 42,97 → 42,99 | 45,50 → 45,78 | 92,70 → 88,23 | 153,32 → 132,07 | 862,69 → 465,13 | +0,8 % | -2,8 % |
| critical · fft-4096-complex | 5 000 | 49,63 → 49,59 | 52,26 → 52,47 | 55,00 → 61,51 | 83,33 → 109,14 | 174,70 → 135,96 | 2 485,22 → 2 478,28 | -0,9 % | -10,6 % |
| tails · shape-384x64x32 | 20 000 | 22,64 → 22,72 | 24,63 → 24,44 | 47,14 → 40,14 | 163,82 → 163,18 | 190,21 → 195,24 | 2 246,00 → 3 210,65 | -3,1 % | -0,4 % |
| tails · fft-997-complex | 20 000 | 52,76 → 52,77 | 54,88 → 54,58 | 56,66 → 56,46 | 72,26 → 73,26 | 179,76 → 185,18 | 963,21 → 1 343,26 | ≈ 0,0 % | +0,2 % |
| tails · fft-1025-real | 20 000 | 41,26 → 41,35 | 42,72 → 42,80 | 44,43 → 44,49 | 66,87 → 69,43 | 181,12 → 180,02 | 2 026,44 → 886,82 | -0,1 % | +0,1 % |
| tails · fft-4096-complex | 20 000 | 49,72 → 49,72 | 52,90 → 52,86 | 54,46 → 54,41 | 73,42 → 117,84 | 197,80 → 203,35 | 1 356,65 → 1 219,36 | -0,5 % | -2,5 % |
| full · recurrence | 120 | 1 934,93 → 52,80 | 1 961,43 → 62,00 | 1 972,52 → 63,72 | 1 991,47 → 71,47 | 1 998,64 → 172,11 | 3 059,37 → 398,68 | -96,8 % | -96,4 % |
| current · recurrence | 120 | 1 924,19 → 51,84 | 1 940,86 → 62,67 | 1 945,86 → 68,98 | 1 977,06 → 87,14 | 2 012,22 → 238,10 | 2 866,73 → 599,83 | -96,5 % | -95,6 % |
| worker · repeat-large | 1 000 | 23,50 → 23,00 | 26,00 → 27,00 | 29,00 → 29,00 | 60,01 → 58,03 | 367,83 → 361,87 | 1 958,00 → 1 934,00 | 0,0 % | +1,5 % |
| worker · repeat-power | 1 000 | 23,00 → 23,00 | 24,00 → 24,00 | 27,00 → 26,00 | 47,03 → 49,01 | 271,09 → 213,19 | 761,00 → 618,00 | 0,0 % | +0,1 % |
| worker · repeat-singular | 1 000 | 23,00 → 23,00 | 24,00 → 24,00 | 25,05 → 25,00 | 52,02 → 49,01 | 288,18 → 164,10 | 3 166,00 → 785,00 | -0,2 % | -5,3 % |
| worker · variable-bands | 1 000 | 135,00 → 134,00 | 163,10 → 157,10 | 187,00 → 181,05 | 246,00 → 220,04 | 330,42 → 567,98 | 6 333,00 → 4 968,00 | -3,7 % | -5,6 % |
| worker · variable-primefft | 1 000 | 103,00 → 103,00 | 113,00 → 112,00 | 131,10 → 127,00 | 178,03 → 168,01 | 469,70 → 386,15 | 1 199,00 → 984,00 | -1,6 % | -3,5 % |
| worker · variable-columns055 | 1 000 | 90,00 → 88,00 | 103,00 → 100,00 | 123,00 → 116,00 | 179,11 → 175,21 | 537,02 → 512,89 | 4 664,00 → 4 726,00 | -3,7 % | -1,2 % |

### darwin-x64

Intel(R) Core(TM) i7-8700B CPU @ 3.20GHz

| Série | Appels | P50 | P90 | P95 | P99 | P99,9 | Max | Δ P95 | Δ P99 |
|---|---:|---|---|---|---|---|---|---:|---:|
| critical · shape-32x32x32 | 5 000 | 200,68 → 199,13 | 270,29 → 261,25 | 325,44 → 299,30 | 576,50 → 558,20 | 3 626,10 → 4 787,74 | 32 482,31 → 88 089,56 | ≈ 0,0 % | -3,6 % |
| critical · rows-3-auto | 5 000 | 294,94 → 292,35 | 406,85 → 403,45 | 497,44 → 504,80 | 1 126,42 → 927,23 | 5 362,74 → 4 817,68 | 270 548,25 → 127 689,91 | +1,3 % | -10,5 % |
| critical · shape-256x256x256 | 5 000 | 407,82 → 402,25 | 522,90 → 518,01 | 585,77 → 582,70 | 1 359,38 → 1 450,23 | 5 631,38 → 5 165,50 | 146 097,64 → 239 275,37 | ≈ 0,0 % | +0,7 % |
| critical · shape-384x64x32 | 5 000 | 232,45 → 234,01 | 336,69 → 341,21 | 425,26 → 423,42 | 812,34 → 773,20 | 4 806,27 → 5 025,40 | 54 952,36 → 133 650,70 | -3,2 % | -4,8 % |
| critical · shape-512x64x32 | 5 000 | 242,06 → 241,54 | 343,69 → 346,77 | 438,15 → 451,70 | 686,20 → 747,99 | 3 210,25 → 4 461,07 | 24 154,33 → 27 717,65 | +2,7 % | +1,8 % |
| critical · fft-997-complex | 5 000 | 232,31 → 230,30 | 311,90 → 307,83 | 346,35 → 344,37 | 569,45 → 602,59 | 4 325,46 → 4 068,56 | 45 978,02 → 105 856,26 | -0,6 % | +5,8 % |
| critical · fft-1025-real | 5 000 | 216,14 → 215,64 | 291,26 → 290,69 | 318,53 → 316,65 | 494,50 → 463,03 | 1 361,27 → 1 038,18 | 131 066,82 → 23 199,17 | +2,2 % | -4,5 % |
| critical · fft-4096-complex | 5 000 | 231,06 → 232,05 | 316,59 → 314,56 | 396,55 → 366,58 | 730,84 → 681,32 | 3 114,20 → 3 927,91 | 22 858,81 → 35 117,63 | -2,0 % | -3,6 % |
| tails · shape-384x64x32 | 20 000 | 207,16 → 206,02 | 323,61 → 326,08 | 419,20 → 425,58 | 916,98 → 942,12 | 3 093,00 → 2 858,75 | 45 063,12 → 105 218,36 | -0,4 % | +2,7 % |
| tails · fft-997-complex | 20 000 | 210,19 → 210,29 | 338,07 → 334,87 | 460,49 → 456,17 | 1 383,46 → 1 338,69 | 5 047,15 → 6 593,83 | 170 953,00 → 220 748,48 | -0,3 % | -1,2 % |
| tails · fft-1025-real | 20 000 | 209,86 → 209,86 | 297,65 → 299,47 | 386,85 → 389,10 | 885,19 → 945,88 | 3 962,26 → 3 862,16 | 150 127,73 → 158 769,39 | +0,4 % | +4,5 % |
| tails · fft-4096-complex | 20 000 | 245,66 → 247,42 | 421,68 → 420,60 | 529,28 → 538,00 | 1 369,24 → 1 375,98 | 6 950,49 → 5 122,81 | 257 302,08 → 125 109,40 | +0,4 % | +3,1 % |
| full · recurrence | 120 | 9 240,72 → 438,92 | 10 850,09 → 526,75 | 12 083,75 → 573,78 | 24 662,60 → 615,35 | 33 186,72 → 911,07 | 200 541,97 → 7 325,93 | -95,8 % | -94,8 % |
| current · recurrence | 120 | 9 623,82 → 432,20 | 11 137,75 → 530,54 | 11 242,39 → 549,42 | 12 675,85 → 565,58 | 22 795,90 → 648,57 | 137 520,17 → 5 815,77 | -95,9 % | -95,5 % |
| worker · repeat-large | 1 000 | 179,50 → 181,00 | 289,00 → 298,10 | 314,00 → 327,00 | 401,03 → 394,00 | 1 782,27 → 1 097,64 | 14 156,00 → 8 882,00 | +0,8 % | +6,7 % |
| worker · repeat-power | 1 000 | 172,00 → 173,00 | 322,00 → 331,00 | 369,05 → 376,00 | 535,23 → 594,10 | 1 132,15 → 778,53 | 8 698,00 → 5 701,00 | -2,1 % | -2,5 % |
| worker · repeat-singular | 1 000 | 200,00 → 207,00 | 272,10 → 273,00 | 305,00 → 294,05 | 534,63 → 515,20 | 2 407,90 → 1 044,82 | 5 698,00 → 7 187,00 | -3,0 % | +2,0 % |
| worker · variable-bands | 1 000 | 763,00 → 743,50 | 931,20 → 902,10 | 1 086,35 → 988,40 | 1 776,14 → 1 670,08 | 4 310,53 → 3 154,93 | 12 779,00 → 12 217,00 | -4,2 % | -3,7 % |
| worker · variable-primefft | 1 000 | 530,00 → 522,00 | 655,30 → 637,10 | 693,15 → 679,05 | 921,11 → 810,07 | 1 570,39 → 1 266,03 | 9 392,00 → 18 378,00 | -2,0 % | -2,8 % |
| worker · variable-columns055 | 1 000 | 587,00 → 562,00 | 769,20 → 759,00 | 1 084,55 → 995,35 | 2 367,71 → 2 545,92 | 7 334,35 → 4 349,30 | 24 766,00 → 17 083,00 | -1,4 % | +7,5 % |

### darwin-arm64

Apple M1 (Virtual)

| Série | Appels | P50 | P90 | P95 | P99 | P99,9 | Max | Δ P95 | Δ P99 |
|---|---:|---|---|---|---|---|---|---:|---:|
| critical · shape-32x32x32 | 5 000 | 24,48 → 24,46 | 68,50 → 67,35 | 98,05 → 98,63 | 165,88 → 169,04 | 881,34 → 842,95 | 2 689,08 → 6 721,33 | +1,5 % | -0,8 % |
| critical · rows-3-auto | 5 000 | 70,40 → 71,42 | 182,43 → 185,50 | 214,75 → 216,22 | 350,97 → 356,93 | 1 017,82 → 804,89 | 21 901,00 → 9 902,00 | +0,4 % | +0,2 % |
| critical · shape-256x256x256 | 5 000 | 177,31 → 186,58 | 405,10 → 410,85 | 453,59 → 454,46 | 653,43 → 718,93 | 2 288,15 → 2 043,09 | 8 766,96 → 14 729,04 | +2,7 % | +10,3 % |
| critical · shape-384x64x32 | 5 000 | 40,83 → 40,25 | 121,84 → 124,27 | 147,26 → 146,92 | 320,76 → 299,88 | 1 051,51 → 1 015,86 | 5 202,88 → 6 170,42 | -0,3 % | -0,2 % |
| critical · shape-512x64x32 | 5 000 | 56,54 → 56,31 | 143,46 → 144,50 | 169,50 → 175,89 | 340,69 → 372,01 | 1 514,46 → 1 076,62 | 20 687,50 → 20 275,50 | +0,8 % | +6,1 % |
| critical · fft-997-complex | 5 000 | 49,54 → 50,00 | 95,50 → 99,81 | 146,28 → 152,22 | 225,46 → 232,52 | 1 015,90 → 896,79 | 10 747,71 → 27 501,08 | -0,5 % | -2,8 % |
| critical · fft-1025-real | 5 000 | 53,83 → 53,67 | 107,67 → 114,72 | 157,76 → 164,88 | 252,09 → 251,29 | 1 146,82 → 1 070,40 | 6 839,96 → 8 147,83 | +1,4 % | -0,3 % |
| critical · fft-4096-complex | 5 000 | 61,08 → 61,62 | 165,92 → 163,38 | 197,64 → 199,26 | 310,88 → 301,04 | 1 448,20 → 1 090,55 | 7 855,08 → 19 622,71 | +0,8 % | -6,9 % |
| tails · shape-384x64x32 | 20 000 | 41,29 → 41,38 | 121,58 → 119,96 | 149,29 → 149,25 | 266,59 → 286,62 | 949,61 → 1 068,34 | 25 488,04 → 11 373,33 | +0,9 % | +6,1 % |
| tails · fft-997-complex | 20 000 | 51,17 → 51,12 | 88,50 → 87,21 | 135,17 → 132,21 | 220,25 → 215,17 | 608,95 → 577,71 | 29 396,08 → 17 619,54 | +0,6 % | -0,3 % |
| tails · fft-1025-real | 20 000 | 51,79 → 51,92 | 82,21 → 83,17 | 127,29 → 130,96 | 203,71 → 206,46 | 501,64 → 422,88 | 17 106,67 → 14 621,67 | +0,8 % | +0,8 % |
| tails · fft-4096-complex | 20 000 | 59,25 → 59,29 | 152,30 → 157,67 | 188,71 → 191,50 | 266,76 → 269,96 | 822,67 → 1 037,26 | 14 320,67 → 42 659,71 | -0,9 % | -0,7 % |
| full · recurrence | 120 | 2 510,96 → 137,54 | 4 030,02 → 285,04 | 4 868,48 → 367,27 | 5 719,83 → 500,61 | 6 121,48 → 631,40 | 11 301,67 → 2 651,00 | -93,9 % | -92,0 % |
| current · recurrence | 120 | 2 385,25 → 130,48 | 4 603,48 → 229,59 | 5 042,19 → 293,67 | 7 114,81 → 444,93 | 8 131,14 → 525,48 | 28 553,96 → 917,50 | -94,2 % | -93,5 % |
| worker · repeat-large | 1 000 | 27,00 → 28,00 | 63,00 → 60,10 | 78,05 → 80,10 | 134,01 → 120,05 | 691,69 → 639,00 | 2 588,00 → 4 719,00 | +6,5 % | -1,9 % |
| worker · repeat-power | 1 000 | 26,00 → 26,00 | 64,10 → 67,00 | 89,00 → 91,05 | 172,06 → 184,02 | 720,28 → 967,29 | 2 176,00 → 9 289,00 | +1,5 % | +11,2 % |
| worker · repeat-singular | 1 000 | 34,00 → 35,00 | 85,10 → 79,00 | 95,00 → 96,05 | 174,05 → 151,06 | 717,35 → 605,32 | 3 712,00 → 1 919,00 | -1,0 % | -13,2 % |
| worker · variable-bands | 1 000 | 196,50 → 190,00 | 456,00 → 450,10 | 547,20 → 540,20 | 856,16 → 730,15 | 2 147,73 → 1 541,16 | 12 841,00 → 13 420,00 | -2,7 % | -5,2 % |
| worker · variable-primefft | 1 000 | 130,50 → 125,00 | 293,10 → 276,00 | 339,05 → 337,15 | 451,19 → 496,08 | 880,43 → 949,24 | 6 165,00 → 4 038,00 | -3,8 % | -17,5 % |
| worker · variable-columns055 | 1 000 | 164,00 → 156,00 | 278,10 → 278,10 | 364,10 → 368,20 | 572,23 → 542,01 | 1 192,21 → 1 061,86 | 4 401,00 → 9 046,00 | -4,2 % | -9,2 % |

## Comparaison sur le même hôte avec MATLAB R2025b

[Workflow de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826499) sur Linux x64, AMD EPYC 9V45 96-Core Processor. Les chiffres de cette section proviennent du fichier matlab-timings.json de la livraison. Le workflow numérique construit ses propres exécutables à la révision 00662fe. Les cinq campagnes de distribution ci-dessus utilisent les artefacts du workflow de compilation. Les fenêtres mesurées pour le calcul, la session et les workers ont des périmètres différents. Certaines commandes réutilisent des données ou un cache, la distribution des 16 cas ne représente pas les usages MATLAB en général.

| Chemin | Médiane inférieure à MATLAB sur 16 | P95 inférieur sur 16 |
|---|---:|---:|
| Calcul Rust | 16 | 16 |
| Worker natif | 15 | 13 |
| Worker portable | 14 | 8 |
| Sélection automatique | 15 | 14 |

Chaque case est en millisecondes et donne P50 / P95 sur 31 appels.

| Cas | MATLAB | Rust | Worker natif | Worker portable | Auto |
|---|---|---|---|---|---|
| matrix | 0,382 / 0,4035 | 0,01459 / 0,0153 | 0,03422 / 0,07329 | 0,02887 / 0,04615 | 0,03075 / 0,05067 |
| large | 1,794 / 1,915 | 0,04643 / 0,05805 | 0,02523 / 0,03676 | 0,02358 / 0,03623 | 0,02969 / 0,04073 |
| power | 0,107 / 0,1165 | 0,00651 / 0,007961 | 0,02463 / 0,03101 | 0,02684 / 0,04044 | 0,03646 / 0,04293 |
| fourier | 0,183 / 0,2015 | 0,04309 / 0,04835 | 0,1228 / 0,2262 | 0,2174 / 0,5289 | 0,135 / 0,2296 |
| filtering | 0,409 / 0,436 | 0,118 / 0,1284 | 0,3033 / 0,4727 | 0,1955 / 0,5607 | 0,3156 / 0,417 |
| singular | 0,099 / 0,1155 | 0,002894 / 0,003099 | 0,02605 / 0,04308 | 0,02696 / 0,04675 | 0,02739 / 0,04649 |
| response | 1,06 / 1,176 | 0,04904 / 0,04954 | 0,1042 / 0,2003 | 0,114 / 0,3703 | 0,1058 / 0,2011 |
| simulation | 52,28 / 59,58 | 0,01665 / 0,01718 | 0,07645 / 0,2083 | 0,036 / 0,1671 | 0,1309 / 0,2872 |
| drift | 0,681 / 0,7155 | 0,02867 / 0,02961 | 0,1753 / 0,2748 | 0,1095 / 0,4051 | 0,2034 / 0,2892 |
| sweep | 0,53 / 0,556 | 0,06475 / 0,06944 | 0,131 / 0,2861 | 0,2046 / 0,6521 | 0,1268 / 0,2649 |
| solve | 0,364 / 0,391 | 0,01225 / 0,0125 | 0,07036 / 0,203 | 0,0995 / 0,4181 | 0,08063 / 0,2095 |
| vector | 0,045 / 0,0575 | 0,008102 / 0,008277 | 0,08315 / 0,2523 | 0,1862 / 0,4912 | 0,09352 / 0,505 |
| changing | 0,553 / 0,5745 | 0,07671 / 0,08091 | 0,1385 / 0,2459 | 0,2469 / 0,8907 | 0,1566 / 0,2648 |
| primefft | 0,379 / 0,4085 | 0,01989 / 0,02008 | 0,09156 / 0,182 | 0,1177 / 1,244 | 0,09073 / 0,177 |
| varysvd | 0,405 / 0,4345 | 0,07866 / 0,08378 | 0,1463 / 0,2441 | 0,268 / 0,8366 | 0,1772 / 0,2689 |
| rankpair | 0,541 / 0,5665 | 0,0807 / 0,091 | 0,1588 / 0,2394 | 0,2691 / 0,5384 | 0,1917 / 0,2939 |

### Démarrage et session en millisecondes

| Cas | Appels | P50 | P95 |
|---|---:|---:|---:|
| Portable à froid | 11 | 33,75 | 41,29 |
| Portable à chaud | 31 | 0,02286 | 0,03156 |
| Natif à froid | 11 | 22,31 | 24,49 |
| Natif à chaud | 31 | 0,02789 | 0,03423 |
| Automatique à froid | 11 | 34,72 | 40,68 |
| Automatique à chaud | 31 | 0,02669 | 0,03375 |

## Évolution 0.55.0 → 0.66.0 R2

Trois séries locales sur Windows, Node v24.22.2, mêmes entrées et processus workers séparés, alternance à chaque tour, 20 appels de chauffe et 1 000 mesures. Les réponses binaires sont comparées à chaque entrée variable et aux bornes des séries constantes. Temps en microsecondes. Les résultats détaillés et les empreintes des moteurs figurent dans historique-055.zip. Les quatre autres éditions natives n’ont pas été comparées à la 0.55 sur ces hôtes.

| Moteur | Cas | P50 | Variation | P95 | Variation | P99 | Variation |
|---|---|---|---:|---|---:|---|---:|
| native | repeat-large | 178 → 29 | -83,5 % | 434,1 → 117,1 | -75,4 % | 596 → 190 | -65,9 % |
| native | repeat-power | 120 → 29 | -75,8 % | 427,1 → 126 | -70,5 % | 582 → 174,1 | -70,1 % |
| native | repeat-singular | 105 → 36 | -65,7 % | 391 → 149 | -66,7 % | 654,2 → 282,1 | -56,9 % |
| native | variable-bands | 540,5 → 385 | -28,8 % | 993 → 686 | -29,8 % | 1230 → 840 | -22,7 % |
| native | variable-primefft | 135 → 126 | -6,7 % | 426,1 → 398 | -6,1 % | 558,1 → 498,1 | -10,8 % |
| native | variable-columns055 | 519,5 → 307 | -37,8 % | 1007 → 680 | -32,2 % | 1310 → 982,2 | -25,0 % |
| wasm | repeat-large | 233 → 45 | -80,7 % | 545 → 171,1 | -68,6 % | 749,3 → 299 | -60,1 % |
| wasm | repeat-power | 71 → 37 | -47,9 % | 282,1 → 147,1 | -51,7 % | 484,8 → 362,4 | -33,7 % |
| wasm | repeat-singular | 47 → 31 | -34,0 % | 221,1 → 126 | -42,9 % | 365,1 → 230 | -37,0 % |
| wasm | variable-bands | 207 → 154 | -26,4 % | 429,1 → 346,2 | -20,0 % | 575,1 → 490,1 | -7,4 % |
| wasm | variable-primefft | 108 → 106 | -2,2 % | 327 → 314 | -4,0 % | 429 → 428 | -0,2 % |
| wasm | variable-columns055 | 263 → 197 | -25,1 % | 602,1 → 471,3 | -12,4 % | 1216 → 717 | -19,7 % |

## FFT complexe de 4 096 points sur Windows natif

La variation médiane appariée du P99 est de +39,7 % sur les cinq séries longues de la qualification initiale. Les fortes hausses sont observées lorsque la FFT vient en dernier. Les trois P99 du candidat concernés dépassent 200 µs. Ils sont sensibles au nombre d’appels au-delà de cette durée, seuil descriptif choisi après observation. Toutes les valeurs restent dans le calcul.

Le [diagnostic complémentaire](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52522826755) compare ces positions deux fois sur chacune de trois machines avec les deux VSIX vérifiés par empreinte. Les quatre séries se déroulent dans des processus neufs, dans l’ordre début-fin-fin-début ou l’inverse. Pour les essais isolés, AB et BA désignent l’ordre de départ. Le banc permute ensuite les moteurs à chaque itération. Rotate inverse aussi cet ordre tous les douze tours. Les essais PC ont été menés séparément sur les deux versions de Node. Chaque ligne donne les médianes de variations appariées, chaque série contient 20 000 temps par moteur et 500 appels de chauffe. Les 56 empreintes de résultats binaires sont identiques.

Dans les essais isolés, la dernière colonne compte les appels au moins aussi lents que le P99 de leur série dont la fenêtre chevauche une pause GC de Node, rapportés au nombre d’appels de cette tranche. Une coïncidence temporelle ne démontre pas la causalité. Le processus Rust, les copies, le transport et l’ordonnanceur peuvent également intervenir. Dans les six essais de contrôle par position sur trois AMD EPYC 7763, le P99 médian de la R3 passe de 145,45 à 223,42 µs et celui de la R2 de 145,40 à 238,85 µs lorsque cette FFT termine la série. La variation médiane appariée entre versions est de +0,7 % en début de série et de −0,9 % en fin. La hausse relative du premier banc ne se reproduit pas en médiane appariée sur le contrôle. La sensibilité à la position touche les deux révisions. Les mesures instrumentées sont séparées car le suivi du GC et la conservation des horodatages ajoutent des allocations. Sur les trois ordres isolés de GitHub, 1 715 des 1 800 appels au moins aussi lents que le P99 du candidat coïncident avec une pause Node, contre 1 702 des 1 800 du témoin.

Les données détaillées et les séries complémentaires sont dans diagnostic-fft.json et diagnostic-fft.zip.

| Série | Position | Essais | Δ P50 | Δ P95 | P99 en µs | Δ P99 | Δ P99,9 | GC dans la queue |
|---|---|---:|---:|---:|---|---:|---:|---|
| GitHub initial | Fin | 3 | +0,4 % | +0,2 % | 151,70 → 239,90 | +53,1 % | +1,9 % | — |
| GitHub initial | Début | 2 | +0,4 % | +0,1 % | 138,75 → 138,85 | +0,1 % | -1,5 % | — |
| GitHub contrôle | AB | 3 | ≈ 0,0 % | -3,9 % | 335,80 → 297,70 | -9,9 % | -8,3 % | 593/600 → 589/600 |
| GitHub contrôle | BA | 3 | -0,9 % | -0,2 % | 320,90 → 300,51 | -6,4 % | -9,6 % | 522/600 → 529/600 |
| GitHub contrôle | rotate | 3 | +0,1 % | +2,4 % | 311,00 → 337,93 | +6,1 % | +1,4 % | 587/600 → 597/600 |
| GitHub contrôle | Début | 6 | +0,4 % | +0,7 % | 145,45 → 145,40 | +0,7 % | -0,8 % | — |
| GitHub contrôle | Fin | 6 | +0,6 % | +0,7 % | 223,42 → 238,85 | -0,9 % | -1,8 % | — |
| PC v24.22.2 | AB | 3 | +0,8 % | +13,5 % | 339,30 → 388,40 | +14,5 % | -2,9 % | 484/600 → 518/600 |
| PC v24.22.2 | BA | 3 | +2,9 % | +3,8 % | 369,31 → 358,30 | -3,7 % | -0,4 % | 529/600 → 523/600 |
| PC v24.22.2 | Début | 3 | -0,5 % | +0,1 % | 241,10 → 237,60 | -1,5 % | +4,1 % | — |
| PC v24.22.2 | Fin | 3 | -0,2 % | +0,1 % | 260,80 → 258,40 | -0,8 % | +1,5 % | — |
| PC v24.22.2 | rotate | 3 | +0,8 % | -0,4 % | 324,80 → 312,11 | -3,9 % | -0,2 % | 538/600 → 526/600 |
| PC v26.15.1 | AB | 3 | -0,1 % | +4,5 % | 245,30 → 272,90 | +2,9 % | -6,9 % | 283/602 → 419/600 |
| PC v26.15.1 | BA | 3 | -0,4 % | -6,0 % | 257,10 → 237,10 | -7,8 % | -13,7 % | 430/601 → 288/600 |
| PC v26.15.1 | Début | 3 | -1,1 % | -0,1 % | 207,50 → 208,80 | +0,6 % | +3,8 % | — |
| PC v26.15.1 | Fin | 3 | -0,3 % | -2,2 % | 206,00 → 201,20 | -3,3 % | -7,8 % | — |
| PC v26.15.1 | rotate | 3 | -0,3 % | -2,9 % | 409,51 → 416,60 | -5,5 % | -1,5 % | 247/600 → 253/600 |
