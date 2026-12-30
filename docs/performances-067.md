# MATLAB Free 0.67.0 · performances face à la 0.66.1

[Rapport interactif hors ligne](performances-067.html) · [Données](benchmark-067.json) · [Livraison](version-067.md) · [Historique 0.66.1](performances-0661.md)

Le P95 diminue sur 59 des 108 séries suivies, reste à égalité sur deux et augmente sur 47. Le P50 baisse sur 49 séries et le P99 sur 62. Le maximum absolu baisse sur 50. La hausse de P95 la plus forte du périmètre suivi concerne la FFT complexe de 997 points en WASM sur 20 000 appels (+4,9 % dans la médiane des cinq écarts, hausse dans les cinq paires). Les noyaux FFT et matrice restent ceux de la 0.66.1.

Sur Apple Silicon, le 256³ après modification d’une ligne prend +0,3 % au P95. La FFT complexe de 4 096 points sur 20 000 appels prend +0,3 % au P95 et −2,6 % au P99. Le P95 du worker FFT diminue sur les six éditions, de 0,4 à 3,1 %. Les écarts proches de zéro ne démontrent pas une accélération générale.

Sous Linux x64, les cinq comparaisons longues montrent une hausse du P99 de la FFT complexe de 4 096 points. L’écart médian apparié atteint +56,4 %, contre +2,7 % au P95. Sur 5 000 appels, le P99 diminue de 6,2 %. Sur les deux séries longues où la FFT passe en premier, les P99 évoluent de 94,07 à 96,16 µs et de 54,45 à 63,55 µs. Lorsqu’elle passe en dernier, les trois évolutions sont de 91,62 à 143,27 µs, de 93,94 à 239,49 µs et de 109,15 à 276,82 µs. Les machines diffèrent entre campagnes. Ces observations seules ne permettent pas d’attribuer l’écart à l’ordre.

Le [contrôle supplémentaire Linux x64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52739677157) a rejoué 21 séries de 20 000 appels avec les mêmes empreintes et 500 appels de chauffe. Trois machines ont chacune exécuté deux séquences commençant par la FFT, deux la terminant et trois essais isolés. Le P99 varie de +0,03 % en début et de −30,8 % en fin dans ce second échantillon. Le +56,4 % initial reste une alerte sur la latence de bout en bout. Il ne se reproduit pas de façon stable sur ce contrôle.

Dans VS Code sur Windows, le délai jusqu’à l’affichage du texte sur les 120 premiers lots après échauffement évolue au P95 de 45,63 à 46,96 ms en natif (+2,9 %) et de 52,36 à 46,55 ms en portable (−11,1 %). Sur l’ensemble des 160 lots par profil, les pires délais passent de 64,74 à 87,77 ms en natif et de 351,20 à 350,29 ms en portable. Pour le pic portable de 350,29 ms, la commande occupe 1,21 ms et le délai jusqu’à l’observation du texte 341,38 ms.

Le P95 apparié des rotations liées augmente de 7,1 % en natif et de 6,9 % en portable dans VS Code, contre 0,2 % et 0,4 % dans Chromium isolé à deux surfaces. Le code du visualiseur est identique. Les 102 comparaisons de pixels réussissent. La charge CPU médiane des profils varie de 61 à 93 %. Le rendu sur GPU matériel et la restitution vocale NVDA ne sont pas établis par ces essais.

## Mesures appariées

Le signe moins indique un temps plus court. Les matrices utilisent la mise à jour d’une ligne, sauf la colonne de trois lignes. Il s’agit du recalcul incrémental en session. Une multiplication complète à froid ne bénéficie pas du panneau réutilisé. C désigne un signal complexe et R un signal réel.

### P95

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +0,0 % | +2,2 % | -0,2 % | +2,5 % | +2,3 % | +4,9 % | -0,6 % | -1,0 % | -2,1 % |
| win32-x64 | -0,7 % | +0,6 % | +1,0 % | +0,2 % | +0,6 % | -0,1 % | -0,3 % | +0,1 % | -0,4 % |
| linux-x64 | +3,5 % | +2,3 % | -0,2 % | +1,5 % | -0,1 % | +0,5 % | -0,0 % | +2,7 % | -3,1 % |
| linux-arm64 | +0,0 % | +1,5 % | -0,5 % | -0,7 % | -0,2 % | +0,1 % | -0,3 % | -0,5 % | -1,7 % |
| darwin-x64 | +1,1 % | +0,5 % | +1,5 % | +0,5 % | -0,5 % | +0,3 % | -0,4 % | -1,5 % | -3,0 % |
| darwin-arm64 | -3,2 % | -0,5 % | +0,3 % | +1,3 % | +0,4 % | +1,8 % | +0,4 % | +0,3 % | -1,2 % |

### P50

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +1,1 % | +1,7 % | +1,0 % | +2,4 % | +1,1 % | +2,3 % | +0,2 % | +0,3 % | -0,8 % |
| win32-x64 | +0,2 % | +0,2 % | +0,2 % | +0,0 % | +0,0 % | +0,2 % | +0,3 % | +0,3 % | -1,0 % |
| linux-x64 | +0,1 % | +3,6 % | -0,2 % | +0,2 % | +0,3 % | -0,9 % | -0,1 % | +0,6 % | +1,4 % |
| linux-arm64 | -0,4 % | -0,2 % | +0,2 % | -0,0 % | -0,2 % | -0,1 % | -0,6 % | -0,1 % | -1,0 % |
| darwin-x64 | -0,2 % | +0,0 % | +0,7 % | -0,0 % | -0,0 % | +0,1 % | -0,1 % | -0,5 % | -2,2 % |
| darwin-arm64 | -0,2 % | -0,4 % | -0,3 % | -0,3 % | -0,1 % | +0,1 % | +0,1 % | -0,4 % | -2,9 % |

### P99

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +1,2 % | +0,4 % | -0,7 % | +2,0 % | +4,4 % | +3,0 % | +0,2 % | -1,1 % | +1,2 % |
| win32-x64 | -4,1 % | +2,1 % | -0,3 % | -0,5 % | +0,4 % | -0,2 % | +0,8 % | +0,1 % | -0,8 % |
| linux-x64 | +3,3 % | +0,8 % | -0,9 % | +0,9 % | +1,8 % | +0,0 % | +1,5 % | +56,4 % | -5,3 % |
| linux-arm64 | +0,7 % | -0,4 % | -0,2 % | -0,4 % | -0,0 % | -0,4 % | +1,2 % | -4,3 % | -2,8 % |
| darwin-x64 | -7,7 % | -2,9 % | +1,7 % | +3,7 % | -3,4 % | +2,2 % | +1,8 % | -2,2 % | -2,3 % |
| darwin-arm64 | +1,3 % | +1,5 % | +0,8 % | -0,2 % | -1,3 % | +1,0 % | +0,8 % | -2,6 % | -0,8 % |

### Toutes les hausses au P95 du périmètre suivi

| Série | Cas | En baisse | À égalité | En hausse |
| --- | ---: | ---: | ---: | ---: |
| 0.66.0 R3 → 0.66.1 P50 | 108 | 48 | 17 | 43 |
| 0.66.0 R3 → 0.66.1 P95 | 108 | 62 | 4 | 42 |
| 0.66.0 R3 → 0.66.1 P99 | 108 | 74 | 0 | 34 |
| 0.66.1 → 0.67.0 P50 | 108 | 49 | 18 | 41 |
| 0.66.1 → 0.67.0 P95 | 108 | 59 | 2 | 47 |
| 0.66.1 → 0.67.0 P99 | 108 | 62 | 0 | 46 |

Ce décompte conserve les séries de 5 000 et 20 000 appels, y compris les scénarios communs, et les workers de 1 000 appels. Les deux évolutions n’ont pas le même témoin ni les mêmes machines. Elles ne s’additionnent pas. Les autres séries, y compris les mesures courtes et les profils instrumentés, sont consultables dans le rapport interactif. Les différences ne sont pas filtrées par un seuil de bruit arbitraire.

| Cible | Série | Scénario | Δ P50 | Δ P95 | Δ P99 | P95 en hausse sur 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | tails | fft-997-complex | +2,3 % | +4,9 % | +3,0 % | 5 |
| linux-x64 | worker | repeat-singular | +0,0 % | +3,8 % | -2,4 % | 3 |
| linux-x64 | critical | fft-1025-real | +0,3 % | +3,6 % | -1,6 % | 5 |
| linux-x64 | critical | shape-32x32x32 | +0,1 % | +3,5 % | +3,3 % | 4 |
| linux-x64 | tails | fft-4096-complex | +0,6 % | +2,7 % | +56,4 % | 5 |
| wasm | tails | shape-384x64x32 | +2,4 % | +2,5 % | +2,0 % | 5 |
| linux-x64 | critical | rows-3-auto | +3,6 % | +2,3 % | +0,8 % | 4 |
| wasm | critical | shape-512x64x32 | +1,1 % | +2,3 % | +4,4 % | 4 |
| linux-x64 | critical | shape-384x64x32 | -0,4 % | +2,3 % | +2,0 % | 3 |
| linux-x64 | critical | fft-4096-complex | +1,2 % | +2,2 % | -6,2 % | 4 |
| wasm | critical | rows-3-auto | +1,7 % | +2,2 % | +0,4 % | 3 |
| win32-x64 | worker | repeat-singular | +0,0 % | +2,1 % | -5,3 % | 5 |
| darwin-x64 | critical | shape-384x64x32 | -1,0 % | +2,1 % | +4,1 % | 4 |
| darwin-arm64 | tails | fft-997-complex | +0,1 % | +1,8 % | +1,0 % | 4 |
| linux-arm64 | critical | rows-3-auto | -0,2 % | +1,5 % | -0,4 % | 5 |
| linux-x64 | tails | shape-384x64x32 | +0,2 % | +1,5 % | +0,9 % | 3 |
| darwin-x64 | critical | shape-256x256x256 | +0,7 % | +1,5 % | +1,7 % | 4 |
| darwin-arm64 | tails | shape-384x64x32 | -0,3 % | +1,3 % | -0,2 % | 4 |
| win32-x64 | critical | shape-384x64x32 | +0,0 % | +1,2 % | +0,2 % | 5 |
| wasm | worker | repeat-singular | +0,0 % | +1,2 % | +6,4 % | 3 |
| darwin-x64 | critical | shape-32x32x32 | -0,2 % | +1,1 % | -7,7 % | 3 |
| win32-x64 | critical | shape-256x256x256 | +0,2 % | +1,0 % | -0,3 % | 3 |
| win32-x64 | critical | rows-3-auto | +0,2 % | +0,6 % | +2,1 % | 3 |
| wasm | critical | shape-384x64x32 | +1,5 % | +0,6 % | -4,9 % | 4 |
| win32-x64 | critical | shape-512x64x32 | +0,0 % | +0,6 % | +0,4 % | 5 |
| darwin-x64 | tails | shape-384x64x32 | -0,0 % | +0,5 % | +3,7 % | 4 |
| linux-arm64 | critical | shape-384x64x32 | +0,4 % | +0,5 % | +1,4 % | 3 |
| linux-x64 | tails | fft-997-complex | -0,9 % | +0,5 % | +0,0 % | 4 |
| darwin-x64 | critical | rows-3-auto | +0,0 % | +0,5 % | -2,9 % | 3 |
| darwin-arm64 | critical | shape-512x64x32 | -0,1 % | +0,4 % | -1,3 % | 4 |
| darwin-x64 | worker | repeat-large | +0,0 % | +0,4 % | +2,4 % | 3 |
| darwin-arm64 | tails | fft-1025-real | +0,1 % | +0,4 % | +0,8 % | 3 |
| darwin-x64 | tails | fft-997-complex | +0,1 % | +0,3 % | +2,2 % | 3 |
| darwin-arm64 | critical | shape-256x256x256 | -0,3 % | +0,3 % | +0,8 % | 3 |
| darwin-arm64 | tails | fft-4096-complex | -0,4 % | +0,3 % | -2,6 % | 3 |
| win32-x64 | tails | shape-384x64x32 | +0,0 % | +0,2 % | -0,5 % | 3 |
| win32-x64 | tails | fft-4096-complex | +0,3 % | +0,1 % | +0,1 % | 3 |
| darwin-arm64 | critical | shape-384x64x32 | -0,6 % | +0,1 % | +0,5 % | 3 |
| linux-arm64 | tails | fft-997-complex | -0,1 % | +0,1 % | -0,4 % | 3 |
| darwin-arm64 | worker | variable-bands | -2,4 % | +0,1 % | -2,4 % | 3 |
| linux-x64 | worker | repeat-large | +0,0 % | +0,1 % | -5,5 % | 3 |
| darwin-x64 | critical | fft-1025-real | +0,3 % | +0,1 % | +0,8 % | 3 |
| win32-x64 | worker | repeat-power | +0,0 % | +0,1 % | -0,1 % | 3 |
| linux-x64 | worker | repeat-power | +0,0 % | +0,1 % | +1,2 % | 3 |
| darwin-x64 | critical | fft-997-complex | -0,5 % | +0,0 % | -1,0 % | 3 |
| wasm | critical | fft-997-complex | +1,3 % | +0,0 % | +0,3 % | 3 |
| linux-arm64 | critical | shape-32x32x32 | -0,4 % | +0,0 % | +0,7 % | 3 |

## Conditions de mesure

- Les cinq campagnes [52733917228](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52733917228) · [52733925886](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52733925886) · [52733932797](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52733932797) · [52733939393](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52733939393) · [52733947550](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52733947550) utilisent les paquets issus des builds 0.66.1 [52714586798](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52714586798) et 0.67.0 [52730779146](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52730779146). Les six SHA-256 du témoin ont été comparés aux paquets qualifiés en 0.66.1. Les contrôles portent sur les empreintes des moteurs et des workers, l’architecture, la version de Node et l’identité du moteur interrogé. Les séries Windows portent aussi le portable.
- Sur chaque hôte, les deux versions sont mesurées ensemble. Les campagnes 2 et 4 inversent les scénarios directs. Pour chaque série, on interpole les percentiles puis on prend la médiane des cinq écarts relatifs appariés. Les durées présentées sont les médianes des percentiles, sauf le maximum absolu des cinq séries. La variation de max est la médiane des variations de maximum. Ces écarts peuvent différer du rapport des deux nombres affichés.
- Node 24.24.0, cinq tours de chauffe puis 120 mesures pour full, 500 puis 5 000 pour critical et 500 puis 20 000 pour tails. Le 384 × 64 × 32 et les trois FFT de la synthèse utilisent tails. La suite current reprend full sous Node 26.15.1. Les commandes comprennent le traitement de session et le transport natif applicable. Les durées du worker incluent son aller-retour, 1 000 mesures, ou 300 en profil instrumenté. Les percentiles des étapes ne s’additionnent pas.
- Les trames MFM1 sont comparées hors chronométrage. Une seconde vérification porte sur 2 749 réponses matricielles et 8 785 coefficients par cible et par campagne face aux références MATLAB. Les 180 fichiers de mesures et de vérifications sont conservés dans measurements.zip. Le banc de performances ne mesure pas toute l’interface et ne sépare pas à lui seul les instructions arithmétiques de la FFT.

## Allocations du moteur Windows

Les sources Rust de c274deb et de 4629285 (sources Rust identiques à a1418e6) sont compilées localement avec le profil de développement Rust Windows. Sur 64 changements successifs d’une entrée, les 16 premiers servent à l’échauffement. Le tableau donne la médiane des 48 suivants, séparément pour la commande et la lecture. Les lignes 128 et 96 correspondent aux scripts bands et columns055, avec reconstruction des deux entrées. Les 448 trames MFM1 concaténées sont identiques octet pour octet. Les octets demandés à l’allocateur diffèrent de la mémoire résidente. Les espaces conservés par la session restent en mémoire et ne sont pas comptés comme de nouvelles allocations.

| Taille | Commande, appels | Octets demandés | Lecture, appels | Octets demandés |
| --- | ---: | ---: | ---: | ---: |
| 32 | 10 → 10 | 1886 → 1886 | 0 → 0 | 0 → 0 |
| 256 | 10 → 10 | 1886 → 1886 | 0 → 0 | 0 → 0 |
| 128 | 33 → 33 | 9032 → 9032 | 0 → 0 | 0 → 0 |
| 96 | 33 → 33 | 9032 → 9032 | 0 → 0 | 0 → 0 |
| 997 | 11 → 11 | 2341 → 2341 | 0 → 0 | 0 → 0 |
| 1025 | 11 → 11 | 2341 → 2341 | 0 → 0 | 0 → 0 |
| 4096 | 11 → 11 | 2341 → 2341 | 0 → 0 | 0 → 0 |

## Rotations et mise à jour de la figure

Le premier geste, la liaison et le premier geste synchronisé sont chronométrés séparément des 120 rotations suivantes. La sonde contrôle l’empreinte du script chargé, la synchronisation des angles et la modification des pixels des deux surfaces. Sous Windows, trois paires de profils VS Code par moteur utilisent le rendu logiciel. Les cinq paires dans Chromium isolé utilisent le script extrait, un ou deux canevas, et 36 mesures à chaud par opération. Les deux parcours ont des conditions de rendu différentes. Le rappel d’animation estime un délai logiciel, sans garantir le moment où la dalle présente les pixels.

### Délai au premier rappel en millisecondes

| Application | Mode | Opération | n | P50 | Δ | P95 | Δ | P99 | Δ | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| VS Code | native | Premier geste solo | 1 | 9,800 → 10,100 | +3,1 % | 9,800 → 10,100 | +3,1 % | 9,800 → 10,100 | +3,1 % | 10,800 → 12,500 |
| VS Code | native | Liaison | 1 | 9,200 → 10,300 | +4,0 % | 9,200 → 10,300 | +4,0 % | 9,200 → 10,300 | +4,0 % | 9,900 → 11,900 |
| VS Code | native | Premier geste lié | 1 | 10,900 → 11,100 | +8,6 % | 10,900 → 11,100 | +8,6 % | 10,900 → 11,100 | +8,6 % | 11,600 → 12,600 |
| VS Code | native | Rotation liée | 120 | 9,900 → 9,650 | +1,6 % | 15,410 → 15,620 | +7,1 % | 15,962 → 17,200 | +5,4 % | 19,600 → 18,100 |
| VS Code | wasm | Premier geste solo | 1 | 10,200 → 9,300 | -20,8 % | 10,200 → 9,300 | -20,8 % | 10,200 → 9,300 | -20,8 % | 12,300 → 10,700 |
| VS Code | wasm | Liaison | 1 | 9,500 → 6,000 | -45,3 % | 9,500 → 6,000 | -45,3 % | 9,500 → 6,000 | -45,3 % | 16,700 → 7,600 |
| VS Code | wasm | Premier geste lié | 1 | 14,800 → 11,800 | -19,6 % | 14,800 → 11,800 | -19,6 % | 14,800 → 11,800 | -19,6 % | 18,400 → 11,900 |
| VS Code | wasm | Rotation liée | 120 | 9,400 → 9,550 | +1,1 % | 15,320 → 16,200 | +6,9 % | 18,215 → 18,391 | -3,5 % | 22,900 → 19,900 |
| Chromium | wasm | Ouverture · 1 | 1 | 48,500 → 51,400 | +5,2 % | 48,500 → 51,400 | +5,2 % | 48,500 → 51,400 | +5,2 % | 61,200 → 71,000 |
| Chromium | wasm | Premier geste · 1 | 1 | 18,300 → 19,400 | +5,7 % | 18,300 → 19,400 | +5,7 % | 18,300 → 19,400 | +5,7 % | 19,200 → 20,300 |
| Chromium | wasm | Rotation · 1 | 36 | 17,850 → 18,000 | +0,3 % | 19,200 → 19,200 | -0,5 % | 19,495 → 19,430 | -1,1 % | 20,200 → 19,700 |
| Chromium | wasm | Identique · 1 | 36 | 16,450 → 16,500 | +0,6 % | 17,750 → 17,600 | +0,1 % | 18,095 → 17,990 | -0,6 % | 18,300 → 18,500 |
| Chromium | wasm | Modification · 1 | 36 | 16,500 → 16,450 | -0,6 % | 17,900 → 17,700 | -0,8 % | 18,060 → 18,100 | +0,2 % | 18,400 → 18,200 |
| Chromium | wasm | Création · 1 | 36 | 16,800 → 16,500 | -1,5 % | 17,950 → 17,925 | -0,7 % | 18,265 → 18,065 | -1,1 % | 41,000 → 18,100 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 16,700 → 16,550 | -0,9 % | 17,750 → 17,700 | +1,4 % | 17,965 → 18,065 | -0,2 % | 18,600 → 18,100 |
| Chromium | wasm | Ouverture · 2 | 1 | 69,600 → 76,300 | +9,6 % | 69,600 → 76,300 | +9,6 % | 69,600 → 76,300 | +9,6 % | 76,000 → 90,300 |
| Chromium | wasm | Premier geste · 2 | 1 | 20,700 → 19,900 | -1,5 % | 20,700 → 19,900 | -1,5 % | 20,700 → 19,900 | -1,5 % | 21,200 → 21,700 |
| Chromium | wasm | Rotation · 2 | 36 | 19,350 → 18,900 | -1,1 % | 20,150 → 20,250 | +0,4 % | 20,495 → 20,400 | +0,3 % | 21,600 → 21,600 |
| Chromium | wasm | Identique · 2 | 36 | 16,450 → 16,650 | +0,3 % | 17,425 → 17,525 | +0,6 % | 17,790 → 17,795 | -0,7 % | 18,300 → 18,100 |
| Chromium | wasm | Modification · 2 | 36 | 16,500 → 16,550 | +0,0 % | 17,725 → 17,700 | +0,0 % | 18,000 → 17,830 | -0,6 % | 18,200 → 18,100 |
| Chromium | wasm | Création · 2 | 36 | 16,450 → 16,500 | +0,0 % | 17,725 → 17,900 | +1,0 % | 18,000 → 18,095 | +0,6 % | 18,300 → 18,200 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 16,800 → 16,550 | -1,8 % | 18,100 → 18,025 | +0,8 % | 19,855 → 20,090 | +8,7 % | 34,100 → 32,300 |
| Chromium | native | Ouverture · 1 | 1 | 54,600 → 48,600 | +0,0 % | 54,600 → 48,600 | +0,0 % | 54,600 → 48,600 | +0,0 % | 71,500 → 72,700 |
| Chromium | native | Premier geste · 1 | 1 | 18,800 → 17,900 | -4,8 % | 18,800 → 17,900 | -4,8 % | 18,800 → 17,900 | -4,8 % | 19,100 → 19,400 |
| Chromium | native | Rotation · 1 | 36 | 18,000 → 18,200 | -1,7 % | 19,025 → 19,075 | -0,5 % | 19,425 → 19,795 | +0,2 % | 20,800 → 20,700 |
| Chromium | native | Identique · 1 | 36 | 16,500 → 16,600 | +0,6 % | 17,825 → 17,725 | -0,0 % | 18,100 → 18,000 | -0,6 % | 18,400 → 18,100 |
| Chromium | native | Modification · 1 | 36 | 16,500 → 16,750 | +0,0 % | 17,500 → 17,750 | +0,9 % | 17,995 → 18,195 | +1,5 % | 18,400 → 18,400 |
| Chromium | native | Création · 1 | 36 | 16,500 → 16,600 | +0,0 % | 17,475 → 18,025 | +3,0 % | 18,165 → 18,165 | +1,5 % | 18,400 → 18,600 |
| Chromium | native | Nouvelle grille · 1 | 36 | 16,650 → 16,600 | +0,9 % | 17,625 → 17,700 | +1,0 % | 18,000 → 18,065 | -1,3 % | 33,600 → 18,200 |
| Chromium | native | Ouverture · 2 | 1 | 59,500 → 68,300 | +14,8 % | 59,500 → 68,300 | +14,8 % | 59,500 → 68,300 | +14,8 % | 77,500 → 86,100 |
| Chromium | native | Premier geste · 2 | 1 | 19,800 → 20,300 | -1,0 % | 19,800 → 20,300 | -1,0 % | 19,800 → 20,300 | -1,0 % | 21,600 → 20,800 |
| Chromium | native | Rotation · 2 | 36 | 19,900 → 19,500 | +1,0 % | 20,950 → 20,975 | +0,2 % | 21,165 → 21,395 | +0,2 % | 25,100 → 25,500 |
| Chromium | native | Identique · 2 | 36 | 16,800 → 16,700 | -0,9 % | 17,825 → 17,900 | +1,0 % | 18,030 → 18,030 | +0,6 % | 18,400 → 18,200 |
| Chromium | native | Modification · 2 | 36 | 16,600 → 16,850 | +1,2 % | 17,725 → 18,025 | +1,7 % | 18,000 → 18,100 | +0,9 % | 18,100 → 18,200 |
| Chromium | native | Création · 2 | 36 | 16,500 → 16,600 | +0,6 % | 17,725 → 18,000 | -0,1 % | 17,930 → 18,065 | -0,2 % | 18,200 → 18,200 |
| Chromium | native | Nouvelle grille · 2 | 36 | 16,600 → 16,650 | +0,6 % | 18,025 → 17,925 | -0,6 % | 22,745 → 21,250 | -6,0 % | 32,900 → 25,300 |

### Durée synchrone en millisecondes

| Application | Mode | Opération | n | P50 | Δ | P95 | Δ | P99 | Δ | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| VS Code | native | Premier geste solo | 1 | 0,700 → 0,600 | -14,3 % | 0,700 → 0,600 | -14,3 % | 0,700 → 0,600 | -14,3 % | 0,800 → 0,600 |
| VS Code | native | Liaison | 1 | 0,400 → 0,500 | +25,0 % | 0,400 → 0,500 | +25,0 % | 0,400 → 0,500 | +25,0 % | 0,500 → 0,600 |
| VS Code | native | Premier geste lié | 1 | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 |
| VS Code | native | Rotation liée | 120 | 0,200 → 0,100 | +0,0 % | 0,300 → 0,300 | -0,0 % | 0,381 → 0,300 | -21,3 % | 0,500 → 0,800 |
| VS Code | wasm | Premier geste solo | 1 | 0,500 → 0,700 | +20,0 % | 0,500 → 0,700 | +20,0 % | 0,500 → 0,700 | +20,0 % | 0,700 → 0,800 |
| VS Code | wasm | Liaison | 1 | 0,500 → 0,500 | +25,0 % | 0,500 → 0,500 | +25,0 % | 0,500 → 0,500 | +25,0 % | 0,600 → 0,700 |
| VS Code | wasm | Premier geste lié | 1 | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,400 → 0,300 |
| VS Code | wasm | Rotation liée | 120 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,500 → 0,400 |
| Chromium | wasm | Ouverture · 1 | 1 | 40,800 → 44,100 | +8,1 % | 40,800 → 44,100 | +8,1 % | 40,800 → 44,100 | +8,1 % | 52,700 → 60,800 |
| Chromium | wasm | Premier geste · 1 | 1 | 0,300 → 0,500 | +66,7 % | 0,300 → 0,500 | +66,7 % | 0,300 → 0,500 | +66,7 % | 0,600 → 0,500 |
| Chromium | wasm | Rotation · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | -0,0 % | 0,200 → 0,200 | +0,0 % | 0,300 → 0,200 |
| Chromium | wasm | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,225 | +0,0 % | 0,495 → 0,465 | -6,1 % | 1,000 → 0,700 |
| Chromium | wasm | Modification · 1 | 36 | 1,100 → 1,400 | +27,3 % | 1,700 → 2,000 | +11,1 % | 3,005 → 3,690 | +23,3 % | 4,300 → 5,200 |
| Chromium | wasm | Création · 1 | 36 | 0,200 → 0,200 | -0,0 % | 0,300 → 0,325 | +0,0 % | 1,210 → 1,440 | +11,4 % | 2,000 → 2,400 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 1,400 → 1,600 | +9,1 % | 1,800 → 1,900 | +17,1 % | 1,865 → 1,965 | +15,4 % | 2,100 → 2,600 |
| Chromium | wasm | Ouverture · 2 | 1 | 57,500 → 61,800 | +7,5 % | 57,500 → 61,800 | +7,5 % | 57,500 → 61,800 | +7,5 % | 61,500 → 73,500 |
| Chromium | wasm | Premier geste · 2 | 1 | 0,400 → 0,400 | -20,0 % | 0,400 → 0,400 | -20,0 % | 0,400 → 0,400 | -20,0 % | 0,600 → 0,400 |
| Chromium | wasm | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,300 → 0,300 |
| Chromium | wasm | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,225 | +12,5 % | 0,595 → 0,690 | +4,1 % | 1,100 → 1,000 |
| Chromium | wasm | Modification · 2 | 36 | 1,100 → 1,300 | +8,3 % | 1,600 → 1,825 | +4,3 % | 2,775 → 3,175 | +11,4 % | 3,600 → 4,600 |
| Chromium | wasm | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,400 → 0,325 | -0,0 % | 1,215 → 1,340 | -0,0 % | 2,000 → 2,700 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 1,500 → 1,400 | +15,4 % | 1,900 → 1,825 | +14,1 % | 6,325 → 6,390 | +10,0 % | 10,400 → 13,500 |
| Chromium | native | Ouverture · 1 | 1 | 46,300 → 41,100 | -0,7 % | 46,300 → 41,100 | -0,7 % | 46,300 → 41,100 | -0,7 % | 60,600 → 62,100 |
| Chromium | native | Premier geste · 1 | 1 | 0,500 → 0,400 | -20,0 % | 0,500 → 0,400 | -20,0 % | 0,500 → 0,400 | -20,0 % | 0,500 → 0,600 |
| Chromium | native | Rotation · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | -0,0 % | 0,200 → 0,200 | +0,0 % | 0,300 → 0,300 |
| Chromium | native | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,300 | +25,0 % | 0,590 → 0,560 | -18,8 % | 0,900 → 1,100 |
| Chromium | native | Modification · 1 | 36 | 1,400 → 1,500 | -4,2 % | 1,825 → 2,100 | +4,8 % | 3,620 → 4,385 | +13,6 % | 4,900 → 5,900 |
| Chromium | native | Création · 1 | 36 | 0,200 → 0,200 | -0,0 % | 0,300 → 0,300 | +8,3 % | 1,440 → 1,410 | -5,1 % | 2,700 → 2,500 |
| Chromium | native | Nouvelle grille · 1 | 36 | 1,500 → 1,700 | +0,0 % | 2,025 → 2,175 | +1,1 % | 2,165 → 2,400 | +2,6 % | 4,400 → 2,700 |
| Chromium | native | Ouverture · 2 | 1 | 48,200 → 55,300 | +14,7 % | 48,200 → 55,300 | +14,7 % | 48,200 → 55,300 | +14,7 % | 63,400 → 70,800 |
| Chromium | native | Premier geste · 2 | 1 | 0,400 → 0,400 | -0,0 % | 0,400 → 0,400 | -0,0 % | 0,400 → 0,400 | -0,0 % | 0,600 → 0,500 |
| Chromium | native | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,300 → 0,300 |
| Chromium | native | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,225 | -10,0 % | 0,625 → 0,690 | +10,4 % | 0,800 → 0,900 |
| Chromium | native | Modification · 2 | 36 | 1,000 → 1,150 | +10,0 % | 1,600 → 1,525 | +8,5 % | 2,380 → 2,670 | +1,4 % | 4,200 → 4,400 |
| Chromium | native | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,350 → 0,400 | +14,3 % | 1,245 → 1,505 | +22,6 % | 2,700 → 2,800 |
| Chromium | native | Nouvelle grille · 2 | 36 | 1,700 → 1,600 | +0,0 % | 2,300 → 2,025 | -9,5 % | 8,315 → 7,725 | -7,1 % | 16,200 → 14,000 |

## Commandes et affichage de texte dans VS Code

La mesure paint-last chronomètre la dernière commande runSection et l’observation du texte de disp dans le panneau de sortie. Cette mesure exclut les rotations. Les douze profils de ce parcours totalisent 24 000 commandes et 1 980 lots de texte, dont 60 d’échauffement. Le rapport des médianes des trois percentiles est conservé ici pour la continuité avec 0.66.1, y compris pour P100. Les douze profils de rotation et le dernier profil Scope complètent la recette.

| Moteur | Opération | P50 | P90 | P95 | P99 | P100 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| native | fixed | 0,323 → 0,346 (+7,1 %) | 0,628 → 0,637 (+1,5 %) | 0,806 → 0,756 (-6,1 %) | 3,369 → 1,922 (-42,9 %) | 6,548 → 10,557 (+61,2 %) |
| native | recalc | 0,213 → 0,224 (+5,3 %) | 0,522 → 0,492 (-5,7 %) | 0,667 → 0,583 (-12,6 %) | 1,028 → 0,797 (-22,4 %) | 2,527 → 18,184 (+619,6 %) |
| native | paint-last | 29,680 → 29,964 (+1,0 %) | 39,516 → 43,665 (+10,5 %) | 45,631 → 46,965 (+2,9 %) | 52,407 → 52,311 (-0,2 %) | 52,559 → 54,508 (+3,7 %) |
| native | late-paint-last | 30,956 → 30,367 (-1,9 %) | 39,597 → 38,903 (-1,8 %) | 41,011 → 44,071 (+7,5 %) | 45,623 → 46,632 (+2,2 %) | 48,190 → 46,769 (-2,9 %) |
| native | paint-startSerial | 42,214 → 43,278 (+2,5 %) | 52,651 → 57,756 (+9,7 %) | 58,656 → 61,597 (+5,0 %) | 63,245 → 64,876 (+2,6 %) | 65,347 → 67,139 (+2,7 %) |
| wasm | fixed | 0,351 → 0,355 (+1,0 %) | 0,617 → 0,633 (+2,7 %) | 0,720 → 0,725 (+0,6 %) | 1,469 → 1,415 (-3,7 %) | 21,752 → 22,396 (+3,0 %) |
| wasm | recalc | 0,298 → 0,362 (+21,4 %) | 0,559 → 0,630 (+12,7 %) | 0,671 → 0,801 (+19,3 %) | 1,880 → 1,843 (-2,0 %) | 4,989 → 8,251 (+65,4 %) |
| wasm | paint-last | 31,290 → 29,530 (-5,6 %) | 46,414 → 44,107 (-5,0 %) | 52,358 → 46,547 (-11,1 %) | 66,192 → 51,685 (-21,9 %) | 336,708 → 344,461 (+2,3 %) |
| wasm | late-paint-last | 32,354 → 29,052 (-10,2 %) | 44,783 → 41,247 (-7,9 %) | 45,945 → 46,190 (+0,5 %) | 50,864 → 49,652 (-2,4 %) | 53,384 → 51,564 (-3,4 %) |
| wasm | paint-startSerial | 45,799 → 42,122 (-8,0 %) | 59,881 → 54,708 (-8,6 %) | 64,927 → 59,140 (-8,9 %) | 127,941 → 65,174 (-49,1 %) | 348,764 → 350,732 (+0,6 %) |

| Profil | Révision | Parcours | Moteur | CPU médian (%) | Mémoire min. (Mio) |
| --- | ---: | ---: | ---: | ---: | ---: |
| finalN | 0.67.0 | combined | native | 71,484 | 6451 |
| bothN | 0.66.1 | combined | native | 75,170 | 6610 |
| bothW | 0.66.1 | combined | wasm | 78,198 | 6719 |
| finalW | 0.67.0 | combined | wasm | 73,159 | 6794 |
| finalW2 | 0.67.0 | combined | wasm | 79,264 | 6700 |
| bothW2 | 0.66.1 | combined | wasm | 89,794 | 6595 |
| bothN2 | 0.66.1 | combined | native | 73,242 | 7071 |
| finalN2 | 0.67.0 | combined | native | 73,062 | 7104 |
| finalN3 | 0.67.0 | combined | native | 72,093 | 7084 |
| bothN3 | 0.66.1 | combined | native | 71,191 | 7132 |
| bothW3 | 0.66.1 | combined | wasm | 80,136 | 7126 |
| finalW3 | 0.67.0 | combined | wasm | 78,973 | 6858 |
| rotfinalN | 0.67.0 | science | native | 60,774 | 7024 |
| rotbothN | 0.66.1 | science | native | 62,791 | 7026 |
| rotbothW | 0.66.1 | science | wasm | 62,479 | 6999 |
| rotfinalW | 0.67.0 | science | wasm | 69,657 | 7054 |
| rotfinalW2 | 0.67.0 | science | wasm | 68,229 | 6859 |
| rotbothW2 | 0.66.1 | science | wasm | 67,172 | 6711 |
| rotbothN2 | 0.66.1 | science | native | 80,184 | 6608 |
| rotfinalN2 | 0.67.0 | science | native | 93,120 | 6160 |
| rotfinalN3 | 0.67.0 | science | native | 72,119 | 6874 |
| rotbothN3 | 0.66.1 | science | native | 73,740 | 7248 |
| rotbothW3 | 0.66.1 | science | wasm | 62,755 | 7270 |
| rotfinalW3 | 0.67.0 | science | wasm | 60,610 | 7061 |
| scopeW | 0.67.0 | scope | wasm | 64,833 | 7080 |

## Référence MathWorks

Durées en millisecondes P50 / P95 pour 31 observations par cas de la campagne [52730779221](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52730779221). Cette campagne compile séparément les sources de a1418e6. Elle ne constitue pas un classement des six VSIX face à MATLAB.

| Script | MATLAB | Rust | Worker natif | Portable | Auto |
| --- | ---: | ---: | ---: | ---: | ---: |
| matrix | 0,712 / 0,768 | 0,032 / 0,037 | 0,064 / 0,108 | 0,069 / 0,111 | 0,072 / 0,105 |
| large | 3,122 / 3,236 | 0,108 / 0,145 | 0,054 / 0,086 | 0,085 / 0,116 | 0,068 / 0,122 |
| power | 0,202 / 0,229 | 0,010 / 0,011 | 0,053 / 0,074 | 0,064 / 0,091 | 0,065 / 0,112 |
| fourier | 0,322 / 0,349 | 0,070 / 0,099 | 0,277 / 0,466 | 0,484 / 0,712 | 0,345 / 0,542 |
| filtering | 0,689 / 0,722 | 0,193 / 0,214 | 0,432 / 0,612 | 0,504 / 0,899 | 0,481 / 0,652 |
| singular | 0,172 / 0,218 | 0,005 / 0,005 | 0,063 / 0,098 | 0,059 / 0,087 | 0,062 / 0,117 |
| response | 2,045 / 2,583 | 0,068 / 0,073 | 0,270 / 0,365 | 0,203 / 0,311 | 0,261 / 0,405 |
| simulation | 78,211 / 84,739 | 0,030 / 0,038 | 0,236 / 0,440 | 0,152 / 0,302 | 0,271 / 0,536 |
| drift | 1,257 / 1,300 | 0,041 / 0,052 | 0,205 / 0,320 | 0,219 / 1,832 | 0,215 / 0,386 |
| sweep | 0,853 / 0,889 | 0,108 / 0,118 | 0,374 / 0,549 | 0,423 / 0,713 | 0,345 / 0,615 |
| solve | 0,606 / 0,663 | 0,020 / 0,020 | 0,197 / 0,408 | 0,225 / 1,000 | 0,221 / 0,425 |
| vector | 0,092 / 0,113 | 0,015 / 0,015 | 0,238 / 0,476 | 0,204 / 0,424 | 0,217 / 0,449 |
| changing | 0,886 / 0,970 | 0,125 / 0,135 | 0,403 / 0,549 | 0,477 / 0,984 | 0,390 / 0,621 |
| primefft | 0,606 / 0,647 | 0,035 / 0,038 | 0,211 / 0,377 | 0,276 / 0,423 | 0,232 / 0,399 |
| varysvd | 0,609 / 0,632 | 0,109 / 0,121 | 0,335 / 0,472 | 0,462 / 1,456 | 0,310 / 0,502 |
| rankpair | 0,829 / 0,889 | 0,110 / 0,123 | 0,345 / 0,469 | 0,446 / 0,996 | 0,320 / 0,477 |

## FFT complexe 4 096 sur Apple Silicon

Durées en ms, puis nombre de dépassements et position du maximum dans chaque série à chaud. Ces compteurs complètent les percentiles sans enlever aucun appel. Les deux valeurs de chaque cellule suivent l’ordre 0.66.1 → 0.67.0. La durée inclut la session et l’aller-retour avec le moteur. Ces données ne permettent pas d’attribuer un pic au seul noyau FFT. La trace directe ne possède pas d’horodatage de suspension du processus.

| Passage | Appels | P95 | P99 | P99,9 | Pic | ≥ 1 ms | ≥ 10 ms | Position du pic |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5000 | 0,141 → 0,101 | 0,200 → 0,162 | 0,416 → 0,349 | 1,321 → 1,185 | 2 → 1 | 0 → 0 | 4463 → 1221 |
| 2 | 5000 | 0,162 → 0,162 | 0,248 → 0,233 | 0,713 → 0,763 | 16,694 → 1,292 | 2 → 2 | 1 → 0 | 3488 → 2137 |
| 3 | 5000 | 0,140 → 0,123 | 0,264 → 0,153 | 0,607 → 0,616 | 1,355 → 1,297 | 3 → 2 | 0 → 0 | 985 → 4233 |
| 4 | 5000 | 0,115 → 0,115 | 0,180 → 0,171 | 0,399 → 0,478 | 0,993 → 1,787 | 0 → 2 | 0 → 0 | 3202 → 771 |
| 5 | 5000 | 0,132 → 0,150 | 0,177 → 0,262 | 0,359 → 0,413 | 0,990 → 1,658 | 0 → 2 | 0 → 0 | 77 → 1404 |
| 1 | 20000 | 0,087 → 0,076 | 0,183 → 0,132 | 0,327 → 0,252 | 2,097 → 2,774 | 2 → 5 | 0 → 0 | 6458 → 4752 |
| 2 | 20000 | 0,166 → 0,166 | 0,257 → 0,261 | 1,039 → 0,889 | 4,410 → 4,282 | 21 → 17 | 0 → 0 | 19893 → 2943 |
| 3 | 20000 | 0,137 → 0,125 | 0,236 → 0,167 | 0,516 → 0,414 | 16,260 → 5,915 | 8 → 7 | 1 → 0 | 1620 → 3222 |
| 4 | 20000 | 0,127 → 0,128 | 0,175 → 0,170 | 0,629 → 0,579 | 3,001 → 15,675 | 13 → 10 | 0 → 1 | 14138 → 1215 |
| 5 | 20000 | 0,131 → 0,142 | 0,189 → 0,236 | 0,601 → 0,603 | 8,961 → 42,257 | 9 → 12 | 0 → 1 | 18978 → 2064 |

## Contrôle de la FFT complexe 4 096 sous Linux x64

Le [workflow de diagnostic](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52739677157) de [739e5ed](https://github.com/MariusYvard/matlab-free-vscode/commit/739e5ed) vérifie l’empreinte des deux VSIX avant extraction. Les trois processeurs observés sont AMD EPYC 9V45, AMD EPYC 7763 et Intel Xeon Platinum 8573C. Les ordres début et fin sont alternés sur chaque hôte. Les séries AB, BA et rotate instrumentent séparément les collectes mémoire du processus Node. Les lignes du contrôle sont exclues des médianes de la campagne principale.

| Ordre | Séries | Δ P50 | Δ P95 | Δ P99 | Δ P99,9 | Δ maximum | Hausses P99 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Début | 6 | +0,7 % | +0,5 % | +0,0 % | -1,5 % | +8,7 % | 3 |
| Fin | 6 | +1,3 % | -0,7 % | -30,8 % | -6,2 % | -14,7 % | 2 |
| AB | 3 | -0,1 % | +1,6 % | -4,7 % | -3,0 % | -16,8 % | 1 |
| BA | 3 | -0,3 % | -0,5 % | +0,9 % | +7,2 % | +81,3 % | 3 |
| rotate | 3 | -1,3 % | -6,1 % | -15,3 % | -0,7 % | +91,8 % | 0 |

La série de fin la plus défavorable au candidat passe de 102,9 à 309,7 µs au P99. Sur le même hôte, l’autre passage de fin passe de 317,3 à 101,1 µs. Les deux versions peuvent donc être pénalisées. Parmi les neuf séries instrumentées, 3 510 appels sur 3 600 au niveau du P99 ou au-dessus coïncident avec une collecte du processus Node, contre 7 230 appels sur 360 000 au total. Ces coïncidences ne permettent pas d’attribuer toute la durée à la collecte, ni d’extrapoler les neuf traces aux cinq premiers essais non instrumentés. Le maximum de la série rotate atteint 3,51 ms en 0.67.0 contre 2,04 ms auparavant. Les échantillons, les empreintes des trois artefacts et le détail des 21 séries sont conservés dans le fichier diagnostic-linux.zip de la livraison.

## Effet de l’ordre sur la FFT complexe 4 096 Windows

Les séries complémentaires de 20 000 commandes alternent la position du scénario dans la suite longue et l’ordre des deux révisions dans des lancements isolés. AB commence par la 0.66.1 et BA par la 0.67.0, puis les versions alternent. Rotate inverse également cet ordre tous les douze appels. La dernière colonne indique la coïncidence des appels lents avec le ramasse-miettes lorsque l’instrumentation est disponible. Une coïncidence ne démontre pas une causalité.

| Source | Position | Essais | Δ P50 | Δ P95 | P99 µs | Δ P99 | Δ P99,9 | GC au P99 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| GitHub initial | Fin | 3 | +0,0 % | -0,9 % | 251,10 → 254,50 | -8,4 % | -4,2 % | — |
| GitHub initial | Début | 2 | +0,5 % | +0,5 % | 107,00 → 108,30 | +1,1 % | +0,9 % | — |
| PC v24.22.2 | AB | 3 | +2,1 % | +1,6 % | 369,71 → 383,00 | -2,0 % | -4,4 % | 532/600 → 502/600 |
| PC v24.22.2 | BA | 3 | -0,1 % | -4,0 % | 367,41 → 357,31 | -2,7 % | -3,6 % | 461/600 → 501/600 |
| PC v24.22.2 | Début | 3 | +0,2 % | +0,5 % | 226,50 → 227,00 | -0,8 % | +5,2 % | — |
| PC v24.22.2 | Fin | 3 | +1,4 % | -0,4 % | 212,51 → 213,90 | -0,7 % | -4,2 % | — |
| PC v24.22.2 | rotate | 3 | -0,6 % | -2,3 % | 406,50 → 387,91 | -4,6 % | +0,9 % | 507/600 → 480/600 |
| PC v26.15.1 | AB | 3 | -0,7 % | +8,9 % | 290,40 → 320,71 | +10,4 % | +14,7 % | 316/600 → 436/600 |
| PC v26.15.1 | BA | 3 | -1,6 % | -4,4 % | 350,30 → 359,11 | -5,3 % | -8,8 % | 376/600 → 325/600 |
| PC v26.15.1 | Début | 3 | +0,2 % | -0,1 % | 209,90 → 217,50 | +3,6 % | +0,4 % | — |
| PC v26.15.1 | Fin | 3 | +1,1 % | +1,3 % | 252,10 → 239,40 | -0,6 % | +2,2 % | — |
| PC v26.15.1 | rotate | 3 | +0,8 % | -0,7 % | 294,70 → 278,70 | -6,4 % | -2,9 % | 416/601 → 385/600 |

## Matrices reconstruites dans le worker Windows

Le parcours bands demande à chaque commande de construire A et B de taille 128 × 128 avec sinus et cosinus, modifie trois cellules de A puis calcule le produit. Le P95 des cinq paires Windows sur GitHub varie de -3,1 %. Sur le PC, cinq passages avec une paire neuve à chaque fois donnent -3,0 % sous Node 24.22.2 et -2,3 % sous Node 26.15.1. Pour columns055, les écarts sont de -2,2 % sur GitHub, -5,5 % et -3,7 % sur ce PC.

Un diagnostic complémentaire modifie les entrées préparées, avec 20 tours de chauffe puis 800 commandes instrumentées par paire. Chaque sortie est comparée en binaire. Les colonnes ci-dessous sont les médianes de cinq écarts appariés du P95 des commandes, en incluant le worker.

| Préparation | Node 24.22.2 | Node 26.15.1 |
|---|---:|---:|
| Reconstruction de A et B, trois écritures, produit | -0,9 % | -2,5 % |
| Reconstruction de A seule, trois écritures, produit | -4,5 % | -9,8 % |
| Reconstruction de B seule, trois écritures, produit | -4,3 % | -3,1 % |
| Réutilisation des deux entrées, trois écritures, produit | -7,1 % | -2,7 % |
| Préparation des deux entrées avec lecture de deux scalaires | -5,0 % | -3,0 % |

Les deux versions emploient la même vérification de la trace d’édition du calcul précédent. Les mesures comparent le parcours complet, avec analyse des instructions et exécution. Elles ne permettent pas d’isoler une modification du noyau de multiplication.

## Décomposition des plus grands pics observés

Pour les workers, chaque ligne donne le maximum des cinq séries instrumentées du scénario choisi en µs. Les intervalles proviennent du même appel. IPC inclut l’attente du processus. Les temps arrondis peuvent présenter un écart de quelques microsecondes. Le rapport interactif fournit les 180 paires de profils.

| Cible | Scénario | Version | Total | Aller | File | Encodage | Rust | IPC | Décodage | Retour |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | bands | 0.66.1 | 13834 | 26 | — | 10 | 196 | — | 13 | 13590 |
| wasm | bands | 0.67.0 | 21745 | 275 | — | 1353 | 7023 | — | 34 | 13059 |
| wasm | columns055 | 0.66.1 | 8362 | 21 | — | 7 | 8135 | — | 47 | 152 |
| wasm | columns055 | 0.67.0 | 6585 | 6265 | — | 22 | 144 | — | 18 | 136 |
| wasm | primefft | 0.66.1 | 12618 | 12203 | — | 34 | 221 | — | 31 | 129 |
| wasm | primefft | 0.67.0 | 14175 | 13763 | — | 35 | 223 | — | 26 | 129 |
| win32-x64 | bands | 0.66.1 | 2348 | 143 | 1 | 11 | 112 | 1346 | 19 | 717 |
| win32-x64 | bands | 0.67.0 | 3708 | 33 | 1 | 9 | 110 | 3462 | 17 | 76 |
| win32-x64 | columns055 | 0.66.1 | 2110 | 26 | 0 | 7 | 38 | 1971 | 10 | 57 |
| win32-x64 | columns055 | 0.67.0 | 2505 | 72 | 1 | 15 | 62 | 2249 | 24 | 82 |
| win32-x64 | primefft | 0.66.1 | 2166 | 199 | 0 | 42 | 104 | 328 | 101 | 1391 |
| win32-x64 | primefft | 0.67.0 | 6501 | 41 | 0 | 5 | 90 | 69 | 6 | 6291 |
| linux-x64 | bands | 0.66.1 | 1986 | 103 | 0 | 25 | 67 | 136 | 33 | 1623 |
| linux-x64 | bands | 0.67.0 | 1213 | 81 | 1 | 27 | 83 | 936 | 15 | 69 |
| linux-x64 | columns055 | 0.66.1 | 10835 | 9839 | 17 | 12 | 75 | 805 | 14 | 73 |
| linux-x64 | columns055 | 0.67.0 | 5329 | 4274 | 1 | 16 | 59 | 875 | 20 | 85 |
| linux-x64 | primefft | 0.66.1 | 2336 | 139 | 1 | 37 | 94 | 154 | 37 | 1874 |
| linux-x64 | primefft | 0.67.0 | 1184 | 119 | 15 | 15 | 94 | 146 | 15 | 780 |
| linux-arm64 | bands | 0.66.1 | 1231 | 102 | 0 | 22 | 67 | 165 | 36 | 839 |
| linux-arm64 | bands | 0.67.0 | 975 | 13 | 0 | 9 | 54 | 858 | 14 | 27 |
| linux-arm64 | columns055 | 0.66.1 | 4491 | 3560 | 4 | 16 | 57 | 745 | 15 | 94 |
| linux-arm64 | columns055 | 0.67.0 | 4222 | 28 | 0 | 11 | 53 | 3730 | 13 | 387 |
| linux-arm64 | primefft | 0.66.1 | 1520 | 77 | 0 | 26 | 83 | 148 | 26 | 1159 |
| linux-arm64 | primefft | 0.67.0 | 852 | 48 | 1 | 9 | 67 | 624 | 13 | 90 |
| darwin-x64 | bands | 0.66.1 | 4265 | 2833 | 3 | 329 | 166 | 733 | 58 | 143 |
| darwin-x64 | bands | 0.67.0 | 76932 | 207 | 1 | 16 | 136 | 213 | 12 | 76348 |
| darwin-x64 | columns055 | 0.66.1 | 14687 | 8951 | 1 | 30 | 128 | 5124 | 51 | 401 |
| darwin-x64 | columns055 | 0.67.0 | 13220 | 724 | 2 | 53 | 162 | 10333 | 21 | 1923 |
| darwin-x64 | primefft | 0.66.1 | 1461 | 307 | 1 | 37 | 148 | 723 | 56 | 188 |
| darwin-x64 | primefft | 0.67.0 | 1170 | 221 | 2 | 57 | 268 | 325 | 47 | 251 |
| darwin-arm64 | bands | 0.66.1 | 1513 | 51 | 0 | 20 | 272 | 120 | 91 | 958 |
| darwin-arm64 | bands | 0.67.0 | 4383 | 59 | 0 | 16 | 3823 | 397 | 19 | 68 |
| darwin-arm64 | columns055 | 0.66.1 | 6763 | 2769 | 1 | 20 | 83 | 1592 | 20 | 2277 |
| darwin-arm64 | columns055 | 0.67.0 | 6135 | 2925 | 0 | 29 | 107 | 2730 | 39 | 304 |
| darwin-arm64 | primefft | 0.66.1 | 1477 | 68 | 1 | 17 | 86 | 1222 | 34 | 49 |
| darwin-arm64 | primefft | 0.67.0 | 2600 | 1904 | 3 | 44 | 96 | 441 | 33 | 78 |

Pour la sortie texte, chaque ligne donne le maximum après échauffement sur 160 lots par profil en ms. La colonne texte mesure l’écart entre fin de commande et observation du texte. Les intervalles peuvent se chevaucher.

| Profil | Mode | Version | Total | Commande | Texte | Rendu |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| finalN | native | 0.67.0 | 87,773 | 0,653 | 76,321 | 10,800 |
| bothN | native | 0.66.1 | 51,420 | 0,620 | 37,800 | 13,000 |
| bothW | wasm | 0.66.1 | 66,472 | 3,292 | 42,280 | 20,900 |
| finalW | wasm | 0.67.0 | 350,291 | 1,211 | 341,380 | 7,700 |
| finalW2 | wasm | 0.67.0 | 344,461 | 0,649 | 333,212 | 10,600 |
| bothW2 | wasm | 0.66.1 | 336,708 | 1,476 | 326,733 | 8,500 |
| bothN2 | native | 0.66.1 | 64,738 | 0,796 | 53,442 | 10,500 |
| finalN2 | native | 0.67.0 | 54,352 | 13,206 | 32,046 | 9,100 |
| finalN3 | native | 0.67.0 | 54,508 | 1,231 | 38,977 | 14,300 |
| bothN3 | native | 0.66.1 | 53,067 | 0,904 | 37,762 | 14,400 |
| bothW3 | wasm | 0.66.1 | 351,196 | 1,409 | 340,287 | 9,500 |
| finalW3 | wasm | 0.67.0 | 58,240 | 3,336 | 41,504 | 13,400 |

## Séries détaillées en microsecondes


### wasm

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 7,000 → 7,100 | +1,1 % | 14,500 → 15,000 | 21,000 → 21,700 | +0,0 % | 37,813 → 40,202 | +1,2 % | 71,704 → 93,816 | 3879,200 → 737,700 | -54,9 % | 2 |
| critical | rows-3-auto | 22,700 → 23,100 | +1,7 % | 29,900 → 30,600 | 35,600 → 36,600 | +2,2 % | 54,904 → 56,905 | +0,4 % | 83,702 → 78,806 | 272,400 → 188,600 | -18,4 % | 3 |
| critical | shape-256x256x256 | 33,900 → 34,100 | +1,0 % | 39,510 → 39,900 | 47,700 → 47,600 | -0,2 % | 65,101 → 67,600 | -0,7 % | 88,202 → 96,201 | 220,400 → 801,700 | +12,7 % | 2 |
| critical | shape-384x64x32 | 7,000 → 7,200 | +1,5 % | 10,600 → 11,200 | 12,600 → 13,200 | +0,6 % | 21,701 → 22,001 | -4,9 % | 53,600 → 50,406 | 134,300 → 163,000 | +2,2 % | 4 |
| critical | shape-512x64x32 | 8,100 → 8,200 | +1,1 % | 12,700 → 13,000 | 14,900 → 15,300 | +2,3 % | 25,601 → 26,501 | +4,4 % | 53,518 → 58,401 | 166,700 → 373,500 | +6,5 % | 4 |
| critical | fft-997-complex | 37,400 → 37,900 | +1,3 % | 41,300 → 41,700 | 54,505 → 54,600 | +0,0 % | 72,501 → 72,701 | +0,3 % | 114,705 → 119,411 | 274,800 → 365,400 | +19,3 % | 3 |
| critical | fft-1025-real | 48,200 → 48,500 | -0,2 % | 54,100 → 54,700 | 68,605 → 67,715 | -0,8 % | 91,404 → 90,603 | -0,4 % | 116,601 → 117,301 | 1516,900 → 652,400 | -27,8 % | 2 |
| critical | fft-4096-complex | 34,000 → 33,800 | +0,3 % | 40,710 → 40,300 | 52,800 → 51,805 | -1,9 % | 75,601 → 77,006 | -0,3 % | 132,214 → 107,906 | 787,900 → 371,600 | -23,4 % | 1 |
| tails | shape-384x64x32 | 8,200 → 8,400 | +2,4 % | 13,800 → 14,200 | 17,200 → 17,600 | +2,5 % | 35,401 → 36,100 | +2,0 % | 64,200 → 64,200 | 3793,800 → 6382,800 | +19,2 % | 5 |
| tails | fft-997-complex | 35,500 → 36,300 | +2,3 % | 38,700 → 39,700 | 50,100 → 52,600 | +4,9 % | 71,101 → 75,601 | +3,0 % | 102,503 → 102,601 | 332,900 → 1475,400 | +16,9 % | 5 |
| tails | fft-1025-real | 47,700 → 48,400 | +0,2 % | 53,800 → 53,500 | 66,305 → 65,305 | -0,6 % | 89,501 → 90,300 | +0,2 % | 121,802 → 129,900 | 3568,100 → 1122,200 | -21,3 % | 2 |
| tails | fft-4096-complex | 33,000 → 32,700 | +0,3 % | 38,000 → 37,800 | 46,100 → 46,700 | -1,0 % | 72,001 → 73,801 | -1,1 % | 106,702 → 103,401 | 824,900 → 2374,100 | -5,2 % | 1 |
| worker | repeat-large | 52,000 → 52,000 | +0,0 % | 71,100 → 70,000 | 91,050 → 87,000 | -2,1 % | 138,050 → 133,020 | -6,5 % | 607,419 → 632,373 | 3589,000 → 3544,000 | +3,2 % | 1 |
| worker | repeat-power | 52,000 → 52,000 | +0,0 % | 73,100 → 72,000 | 88,050 → 87,100 | -0,1 % | 129,010 → 123,000 | -6,7 % | 623,227 → 479,245 | 948,000 → 1137,000 | +1,1 % | 1 |
| worker | repeat-singular | 52,000 → 53,000 | +0,0 % | 69,100 → 69,100 | 83,050 → 82,050 | +1,2 % | 115,030 → 133,090 | +6,4 % | 560,331 → 509,279 | 922,000 → 883,000 | -5,0 % | 3 |
| worker | variable-bands | 141,000 → 139,000 | -1,3 % | 212,100 → 207,100 | 234,000 → 233,050 | -0,8 % | 311,020 → 298,010 | -3,0 % | 2405,911 → 2917,898 | 8311,000 → 4814,000 | -47,5 % | 1 |
| worker | variable-primefft | 140,000 → 141,000 | -0,8 % | 228,000 → 229,000 | 257,000 → 251,000 | -2,1 % | 343,260 → 339,060 | +1,2 % | 1904,513 → 2429,894 | 15044,000 → 16593,000 | -20,3 % | 1 |
| worker | variable-columns055 | 131,000 → 128,000 | -2,2 % | 188,000 → 187,000 | 210,050 → 207,050 | -1,4 % | 314,230 → 295,030 | -16,5 % | 1449,397 → 4088,233 | 14388,000 → 13312,000 | -7,5 % | 1 |

### win32-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 53,500 → 53,700 | +0,2 % | 74,200 → 73,900 | 88,100 → 86,900 | -0,7 % | 128,003 → 122,800 | -4,1 % | 232,002 → 228,613 | 889,000 → 4279,100 | +89,5 % | 0 |
| critical | rows-3-auto | 75,800 → 76,300 | +0,2 % | 114,600 → 114,310 | 171,410 → 172,505 | +0,6 % | 210,712 → 208,100 | +2,1 % | 284,001 → 266,461 | 1270,900 → 1747,000 | -15,8 % | 3 |
| critical | shape-256x256x256 | 86,400 → 87,100 | +0,2 % | 114,000 → 114,100 | 138,105 → 143,200 | +1,0 % | 234,104 → 233,502 | -0,3 % | 284,904 → 273,801 | 1544,600 → 2098,700 | -13,6 % | 3 |
| critical | shape-384x64x32 | 56,700 → 57,000 | +0,0 % | 79,710 → 81,300 | 96,200 → 98,905 | +1,2 % | 217,512 → 217,901 | +0,2 % | 264,602 → 272,803 | 1477,100 → 4927,500 | +12,1 % | 5 |
| critical | shape-512x64x32 | 60,100 → 60,200 | +0,0 % | 86,600 → 89,910 | 110,700 → 115,805 | +0,6 % | 213,901 → 210,607 | +0,4 % | 262,702 → 272,503 | 2931,300 → 786,600 | +12,8 % | 5 |
| critical | fft-997-complex | 69,300 → 67,800 | -0,4 % | 89,600 → 89,100 | 101,910 → 99,705 | -2,2 % | 152,101 → 144,913 | -5,8 % | 250,802 → 243,002 | 522,500 → 494,200 | -5,4 % | 1 |
| critical | fft-1025-real | 62,200 → 62,400 | +0,3 % | 84,100 → 85,010 | 95,905 → 95,705 | -0,2 % | 141,713 → 141,400 | +2,2 % | 256,705 → 249,907 | 934,500 → 352,300 | -2,0 % | 1 |
| critical | fft-4096-complex | 70,900 → 70,900 | +0,0 % | 98,800 → 98,310 | 112,705 → 110,500 | -1,5 % | 186,654 → 141,011 | -12,2 % | 306,208 → 289,579 | 1711,300 → 2301,000 | +34,5 % | 2 |
| tails | shape-384x64x32 | 56,700 → 56,800 | +0,0 % | 85,600 → 85,700 | 108,000 → 110,200 | +0,2 % | 222,900 → 225,200 | -0,5 % | 263,101 → 260,200 | 2992,100 → 2462,700 | +39,7 % | 3 |
| tails | fft-997-complex | 66,900 → 67,100 | +0,2 % | 84,900 → 84,800 | 97,600 → 98,100 | -0,1 % | 139,601 → 137,900 | -0,2 % | 276,504 → 265,002 | 1990,500 → 1571,200 | +23,2 % | 1 |
| tails | fft-1025-real | 61,200 → 61,400 | +0,3 % | 78,300 → 78,300 | 90,800 → 90,100 | -0,3 % | 122,201 → 124,902 | +0,8 % | 279,205 → 284,703 | 1060,900 → 2832,000 | +70,2 % | 2 |
| tails | fft-4096-complex | 68,800 → 68,800 | +0,3 % | 93,500 → 92,800 | 109,300 → 107,600 | +0,1 % | 156,606 → 147,703 | +0,1 % | 304,501 → 288,500 | 2280,400 → 2293,200 | -7,0 % | 3 |
| worker | repeat-large | 51,500 → 52,000 | +0,0 % | 66,000 → 66,000 | 79,000 → 78,050 | -1,2 % | 108,020 → 137,030 | +4,6 % | 588,246 → 604,610 | 1981,000 → 2036,000 | -0,8 % | 2 |
| worker | repeat-power | 50,000 → 50,000 | +0,0 % | 66,000 → 67,000 | 81,050 → 85,000 | +0,1 % | 120,050 → 126,100 | -0,1 % | 492,062 → 383,195 | 2406,000 → 582,000 | -23,2 % | 3 |
| worker | repeat-singular | 51,000 → 51,000 | +0,0 % | 61,000 → 65,000 | 76,050 → 77,000 | +2,1 % | 115,020 → 115,040 | -5,3 % | 415,005 → 369,443 | 839,000 → 812,000 | +6,7 % | 5 |
| worker | variable-bands | 198,000 → 188,000 | -2,5 % | 256,100 → 257,000 | 281,050 → 278,050 | -3,1 % | 348,030 → 347,030 | -2,4 % | 1119,849 → 762,288 | 4387,000 → 3018,000 | -24,3 % | 1 |
| worker | variable-primefft | 161,000 → 159,000 | -1,0 % | 222,100 → 219,000 | 263,150 → 268,250 | -0,4 % | 331,080 → 362,000 | -0,8 % | 815,591 → 500,031 | 1478,000 → 1016,000 | -46,7 % | 1 |
| worker | variable-columns055 | 183,000 → 180,000 | -1,9 % | 248,000 → 238,000 | 286,000 → 281,000 | -2,2 % | 353,060 → 385,010 | -2,7 % | 1961,893 → 871,367 | 8848,000 → 2317,000 | -71,9 % | 0 |

### linux-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 31,888 → 32,334 | +0,1 % | 44,007 → 44,900 | 46,600 → 48,678 | +3,5 % | 69,869 → 65,420 | +3,3 % | 231,833 → 236,151 | 2100,539 → 2456,396 | -34,7 % | 4 |
| critical | rows-3-auto | 48,675 → 56,571 | +3,6 % | 67,662 → 69,245 | 88,095 → 88,432 | +2,3 % | 190,310 → 191,763 | +0,8 % | 225,637 → 228,370 | 2420,991 → 1984,468 | -10,6 % | 4 |
| critical | shape-256x256x256 | 73,156 → 68,859 | -0,2 % | 94,607 → 92,570 | 106,557 → 103,480 | -0,2 % | 229,538 → 217,287 | -0,9 % | 304,056 → 272,654 | 1242,674 → 1667,937 | +74,2 % | 2 |
| critical | shape-384x64x32 | 38,217 → 38,075 | -0,4 % | 56,184 → 55,546 | 66,751 → 66,843 | +2,3 % | 195,374 → 199,154 | +2,0 % | 235,217 → 242,376 | 1444,573 → 1764,809 | -14,1 % | 3 |
| critical | shape-512x64x32 | 39,930 → 38,734 | +0,3 % | 57,918 → 59,959 | 74,233 → 76,087 | -0,1 % | 178,760 → 178,541 | +1,8 % | 237,784 → 270,203 | 1233,757 → 1484,946 | +6,4 % | 2 |
| critical | fft-997-complex | 46,675 → 46,980 | +0,3 % | 60,682 → 59,280 | 65,951 → 66,544 | -0,2 % | 91,012 → 88,639 | +0,7 % | 222,108 → 227,294 | 338,670 → 1059,564 | +15,8 % | 2 |
| critical | fft-1025-real | 39,099 → 40,821 | +0,3 % | 52,991 → 55,495 | 58,108 → 61,114 | +3,6 % | 94,035 → 95,898 | -1,6 % | 251,139 → 234,226 | 568,787 → 447,157 | +11,9 % | 5 |
| critical | fft-4096-complex | 56,391 → 52,714 | +1,2 % | 78,438 → 72,616 | 84,088 → 78,788 | +2,2 % | 109,003 → 104,528 | -6,2 % | 304,274 → 246,352 | 3718,832 → 2459,104 | -30,2 % | 4 |
| tails | shape-384x64x32 | 36,428 → 38,929 | +0,2 % | 54,001 → 54,342 | 66,013 → 64,956 | +1,5 % | 211,534 → 217,561 | +0,9 % | 247,048 → 256,516 | 2176,295 → 3049,086 | +113,4 % | 3 |
| tails | fft-997-complex | 45,979 → 46,039 | -0,9 % | 60,272 → 60,280 | 63,806 → 64,117 | +0,5 % | 82,844 → 82,565 | +0,0 % | 244,088 → 248,854 | 1080,071 → 2602,069 | +4,8 % | 4 |
| tails | fft-1025-real | 39,770 → 39,309 | -0,1 % | 53,531 → 52,970 | 57,098 → 56,796 | -0,0 % | 76,306 → 76,246 | +1,5 % | 235,234 → 236,437 | 2798,341 → 2310,421 | -42,6 % | 2 |
| tails | fft-4096-complex | 52,132 → 52,482 | +0,6 % | 71,078 → 72,303 | 76,179 → 79,063 | +2,7 % | 93,940 → 143,269 | +56,4 % | 297,156 → 288,611 | 1920,420 → 1806,501 | +13,5 % | 5 |
| worker | repeat-large | 37,000 → 37,000 | +0,0 % | 48,000 → 49,000 | 55,000 → 55,050 | +0,1 % | 82,020 → 102,010 | -5,5 % | 678,231 → 537,297 | 3872,000 → 2022,000 | -1,2 % | 3 |
| worker | repeat-power | 31,000 → 31,500 | +0,0 % | 43,000 → 42,000 | 49,050 → 50,050 | +0,1 % | 74,090 → 75,010 | +1,2 % | 287,126 → 388,286 | 647,000 → 789,000 | +0,7 % | 3 |
| worker | repeat-singular | 38,000 → 38,000 | +0,0 % | 43,000 → 43,000 | 53,000 → 54,000 | +3,8 % | 82,070 → 81,030 | -2,4 % | 368,214 → 351,172 | 672,000 → 663,000 | -6,3 % | 3 |
| worker | variable-bands | 155,000 → 143,000 | -2,4 % | 188,000 → 186,000 | 210,000 → 197,000 | -3,5 % | 270,040 → 254,020 | -1,7 % | 631,095 → 515,776 | 1525,000 → 8958,000 | +628,2 % | 1 |
| worker | variable-primefft | 132,000 → 137,000 | +1,4 % | 181,100 → 179,000 | 205,150 → 203,000 | -3,1 % | 265,030 → 254,050 | -5,3 % | 667,227 → 453,119 | 1893,000 → 903,000 | -65,3 % | 0 |
| worker | variable-columns055 | 121,000 → 119,000 | -4,8 % | 170,100 → 164,100 | 194,000 → 185,100 | -3,1 % | 252,060 → 238,070 | -2,8 % | 728,037 → 507,016 | 3028,000 → 3998,000 | -33,7 % | 2 |

### linux-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 42,629 → 42,354 | -0,4 % | 51,347 → 51,659 | 56,154 → 56,211 | +0,0 % | 83,625 → 76,557 | +0,7 % | 220,159 → 264,929 | 3038,946 → 3121,061 | +6,1 % | 3 |
| critical | rows-3-auto | 86,407 → 87,243 | -0,2 % | 108,618 → 106,821 | 184,008 → 186,120 | +1,5 % | 215,577 → 218,753 | -0,4 % | 244,920 → 247,735 | 1552,187 → 1530,045 | +17,6 % | 5 |
| critical | shape-256x256x256 | 108,927 → 109,073 | +0,2 % | 123,416 → 122,617 | 131,265 → 129,280 | -0,5 % | 195,187 → 194,129 | -0,2 % | 228,055 → 224,638 | 2964,718 → 3362,900 | +13,4 % | 2 |
| critical | shape-384x64x32 | 56,794 → 59,330 | +0,4 % | 69,877 → 70,338 | 76,364 → 76,765 | +0,5 % | 201,353 → 203,024 | +1,4 % | 230,682 → 236,244 | 983,086 → 2551,560 | +159,5 % | 3 |
| critical | shape-512x64x32 | 64,270 → 66,172 | -0,2 % | 78,032 → 78,516 | 87,806 → 88,573 | -0,2 % | 218,148 → 221,764 | -0,0 % | 262,813 → 258,170 | 1786,183 → 851,216 | -21,9 % | 2 |
| critical | fft-997-complex | 78,330 → 78,175 | -0,3 % | 90,661 → 90,253 | 95,924 → 94,775 | -1,1 % | 108,979 → 106,720 | -2,5 % | 256,355 → 273,536 | 1276,662 → 3263,700 | -10,9 % | 0 |
| critical | fft-1025-real | 67,570 → 68,002 | -0,6 % | 76,803 → 77,405 | 81,363 → 82,282 | -0,8 % | 92,995 → 97,071 | -0,5 % | 247,638 → 266,396 | 473,020 → 2245,163 | -13,3 % | 2 |
| critical | fft-4096-complex | 73,545 → 72,392 | -0,8 % | 85,674 → 81,396 | 96,821 → 85,844 | -9,8 % | 216,395 → 94,051 | -55,8 % | 246,675 → 117,497 | 1113,801 → 1061,162 | -60,4 % | 0 |
| tails | shape-384x64x32 | 57,578 → 57,738 | -0,0 % | 74,156 → 73,586 | 86,333 → 83,156 | -0,7 % | 224,880 → 223,090 | -0,4 % | 253,442 → 253,315 | 2739,662 → 3132,070 | +14,3 % | 1 |
| tails | fft-997-complex | 77,155 → 77,683 | -0,1 % | 89,131 → 89,715 | 93,723 → 94,443 | +0,1 % | 108,701 → 109,300 | -0,4 % | 259,245 → 261,955 | 946,640 → 2000,130 | -48,2 % | 3 |
| tails | fft-1025-real | 67,723 → 68,122 | -0,6 % | 76,684 → 76,468 | 80,804 → 80,546 | -0,3 % | 92,332 → 92,476 | +1,2 % | 311,813 → 297,332 | 792,540 → 1029,907 | -1,1 % | 1 |
| tails | fft-4096-complex | 71,790 → 72,103 | -0,1 % | 83,627 → 81,171 | 89,716 → 85,787 | -0,5 % | 215,415 → 94,940 | -4,3 % | 290,434 → 201,952 | 2054,238 → 957,625 | -53,4 % | 1 |
| worker | repeat-large | 52,000 → 52,000 | +0,0 % | 62,000 → 60,000 | 68,000 → 65,000 | -1,5 % | 107,100 → 112,160 | -11,5 % | 516,128 → 448,786 | 1842,000 → 1814,000 | -1,9 % | 1 |
| worker | repeat-power | 52,000 → 52,000 | +0,0 % | 57,000 → 57,000 | 61,000 → 61,050 | -1,6 % | 97,040 → 94,060 | +2,0 % | 403,137 → 277,196 | 1359,000 → 1101,000 | -20,2 % | 2 |
| worker | repeat-singular | 51,000 → 51,000 | +0,0 % | 57,000 → 55,000 | 62,000 → 61,000 | -1,6 % | 109,010 → 99,070 | -1,8 % | 412,200 → 322,130 | 737,000 → 645,000 | -8,9 % | 0 |
| worker | variable-bands | 240,000 → 228,000 | -3,5 % | 274,000 → 266,100 | 286,000 → 283,000 | -2,7 % | 320,010 → 319,000 | -1,4 % | 417,874 → 499,228 | 6257,000 → 5340,000 | +72,0 % | 0 |
| worker | variable-primefft | 231,000 → 224,000 | -1,0 % | 267,000 → 258,000 | 276,000 → 268,000 | -1,7 % | 326,040 → 317,070 | -2,8 % | 652,397 → 427,296 | 1461,000 → 723,000 | -38,7 % | 0 |
| worker | variable-columns055 | 197,000 → 202,000 | -1,0 % | 246,000 → 239,000 | 259,000 → 248,100 | -4,1 % | 308,010 → 296,020 | -3,9 % | 537,189 → 816,165 | 1069,000 → 7066,000 | +60,4 % | 0 |

### darwin-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 187,424 → 186,635 | -0,2 % | 241,333 → 245,350 | 267,469 → 273,042 | +1,1 % | 479,218 → 455,494 | -7,7 % | 2422,684 → 1448,574 | 125434,830 → 125158,159 | -31,9 % | 3 |
| critical | rows-3-auto | 237,066 → 238,384 | +0,0 % | 370,089 → 367,458 | 482,102 → 489,686 | +0,5 % | 1495,429 → 1306,746 | -2,9 % | 5441,629 → 5875,010 | 145662,489 → 33601,115 | -67,8 % | 3 |
| critical | shape-256x256x256 | 286,621 → 288,712 | +0,7 % | 418,537 → 426,496 | 506,678 → 517,280 | +1,5 % | 1071,777 → 1090,366 | +1,7 % | 5618,072 → 6849,888 | 41101,264 → 123173,079 | +90,7 % | 4 |
| critical | shape-384x64x32 | 196,209 → 198,647 | -1,0 % | 336,709 → 330,601 | 467,691 → 484,229 | +2,1 % | 1060,423 → 1093,334 | +4,1 % | 5526,911 → 3222,332 | 52742,058 → 125509,121 | +225,9 % | 4 |
| critical | shape-512x64x32 | 182,020 → 182,933 | -0,0 % | 291,849 → 286,724 | 387,541 → 379,600 | -0,5 % | 643,834 → 657,313 | -3,4 % | 2563,816 → 2487,327 | 95901,730 → 26346,655 | -42,5 % | 0 |
| critical | fft-997-complex | 189,276 → 189,462 | -0,5 % | 253,211 → 253,936 | 274,269 → 274,316 | +0,0 % | 381,933 → 382,673 | -1,0 % | 1382,949 → 1353,496 | 32356,514 → 5918,835 | -41,0 % | 3 |
| critical | fft-1025-real | 189,156 → 189,774 | +0,3 % | 256,937 → 255,105 | 300,370 → 300,622 | +0,1 % | 506,857 → 514,426 | +0,8 % | 2453,083 → 1959,727 | 37803,793 → 70729,275 | -17,1 % | 3 |
| critical | fft-4096-complex | 219,476 → 221,024 | +0,6 % | 330,965 → 330,762 | 437,877 → 433,649 | -1,0 % | 1180,285 → 1188,078 | +1,0 % | 6282,790 → 6299,464 | 36026,283 → 130291,446 | +65,2 % | 2 |
| tails | shape-384x64x32 | 183,797 → 184,098 | -0,0 % | 319,488 → 320,994 | 408,758 → 411,132 | +0,5 % | 1010,036 → 1061,568 | +3,7 % | 4717,946 → 5366,692 | 399961,915 → 236503,358 | -30,9 % | 4 |
| tails | fft-997-complex | 171,453 → 170,935 | +0,1 % | 273,341 → 271,664 | 331,829 → 325,578 | +0,3 % | 813,865 → 815,254 | +2,2 % | 3492,532 → 2931,717 | 328293,574 → 130149,628 | -26,4 % | 3 |
| tails | fft-1025-real | 176,223 → 176,121 | -0,1 % | 281,356 → 280,180 | 333,279 → 333,612 | -0,4 % | 605,347 → 631,897 | +1,8 % | 3679,921 → 2579,452 | 47445,138 → 77885,844 | -5,1 % | 2 |
| tails | fft-4096-complex | 234,186 → 230,707 | -0,5 % | 336,026 → 337,743 | 404,488 → 402,811 | -1,5 % | 824,095 → 789,695 | -2,2 % | 3365,884 → 3242,415 | 125970,471 → 267418,397 | +112,3 % | 1 |
| worker | repeat-large | 200,000 → 201,500 | +0,0 % | 257,000 → 263,000 | 274,100 → 279,000 | +0,4 % | 308,080 → 317,020 | +2,4 % | 942,393 → 1026,813 | 36515,000 → 90036,000 | +6,5 % | 3 |
| worker | repeat-power | 194,000 → 195,000 | +0,5 % | 262,100 → 252,100 | 283,050 → 278,000 | -1,8 % | 341,000 → 327,030 | -3,4 % | 752,412 → 807,066 | 1164,000 → 1731,000 | +11,3 % | 1 |
| worker | repeat-singular | 207,500 → 200,000 | +0,5 % | 272,000 → 270,100 | 290,050 → 288,000 | -0,6 % | 420,120 → 368,060 | -1,5 % | 908,068 → 842,062 | 4215,000 → 2729,000 | -37,5 % | 0 |
| worker | variable-bands | 642,000 → 615,000 | -2,9 % | 783,100 → 765,200 | 891,350 → 855,550 | -3,5 % | 1876,850 → 1708,470 | -5,4 % | 3736,330 → 3236,824 | 6589,000 → 14984,000 | +1,0 % | 0 |
| worker | variable-primefft | 524,000 → 511,000 | -2,2 % | 663,300 → 654,200 | 726,050 → 693,000 | -3,0 % | 954,050 → 848,210 | -2,3 % | 1355,077 → 1201,024 | 10191,000 → 13575,000 | +3,7 % | 1 |
| worker | variable-columns055 | 474,000 → 473,000 | -1,0 % | 606,100 → 593,100 | 671,150 → 678,050 | -0,7 % | 883,050 → 934,490 | -3,1 % | 1293,292 → 1846,352 | 7591,000 → 9220,000 | +68,8 % | 2 |

### darwin-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 31,667 → 30,750 | -0,2 % | 59,463 → 59,716 | 93,333 → 86,487 | -3,2 % | 165,194 → 167,351 | +1,3 % | 741,175 → 415,604 | 5461,625 → 1442,833 | -55,3 % | 1 |
| critical | rows-3-auto | 66,458 → 66,917 | -0,4 % | 144,625 → 149,379 | 181,685 → 184,546 | -0,5 % | 306,384 → 307,924 | +1,5 % | 1015,924 → 912,827 | 4455,167 → 41811,416 | +139,4 % | 2 |
| critical | shape-256x256x256 | 111,355 → 110,292 | -0,3 % | 225,504 → 228,917 | 266,585 → 274,680 | +0,3 % | 379,692 → 399,358 | +0,8 % | 1198,253 → 1001,660 | 16294,041 → 27028,000 | -8,1 % | 3 |
| critical | shape-384x64x32 | 41,438 → 41,208 | -0,6 % | 94,129 → 96,921 | 130,517 → 131,508 | +0,1 % | 216,125 → 262,693 | +0,5 % | 464,463 → 510,189 | 8125,875 → 23163,833 | +91,9 % | 3 |
| critical | shape-512x64x32 | 51,584 → 52,063 | -0,1 % | 124,046 → 124,900 | 149,294 → 149,586 | +0,4 % | 309,543 → 302,671 | -1,3 % | 736,394 → 543,383 | 5998,292 → 55263,666 | -13,8 % | 4 |
| critical | fft-997-complex | 62,062 → 61,917 | -0,2 % | 102,433 → 99,184 | 164,333 → 162,467 | -1,1 % | 223,304 → 225,542 | +3,8 % | 614,811 → 559,653 | 2865,917 → 3306,791 | +2,5 % | 2 |
| critical | fft-1025-real | 63,105 → 63,166 | +0,1 % | 102,091 → 103,371 | 148,716 → 150,133 | -0,2 % | 202,502 → 215,524 | +3,0 % | 364,520 → 404,789 | 4201,250 → 2893,000 | -26,9 % | 2 |
| critical | fft-4096-complex | 58,250 → 57,667 | +0,5 % | 106,892 → 111,629 | 140,458 → 123,131 | -0,6 % | 200,465 → 171,308 | -6,0 % | 415,748 → 477,929 | 16694,458 → 1787,375 | -4,3 % | 1 |
| tails | shape-384x64x32 | 42,959 → 43,125 | -0,3 % | 105,129 → 105,667 | 129,502 → 132,542 | +1,3 % | 253,626 → 237,419 | -0,2 % | 418,855 → 425,450 | 23027,750 → 13297,209 | -28,3 % | 4 |
| tails | fft-997-complex | 59,958 → 59,625 | +0,1 % | 77,958 → 78,625 | 108,217 → 117,180 | +1,8 % | 193,960 → 201,334 | +1,0 % | 396,683 → 502,486 | 19814,250 → 20943,708 | -31,8 % | 4 |
| tails | fft-1025-real | 61,417 → 61,500 | +0,1 % | 85,916 → 85,208 | 127,875 → 129,260 | +0,4 % | 198,667 → 199,752 | +0,8 % | 489,299 → 495,214 | 11459,417 → 28179,333 | +28,8 % | 3 |
| tails | fft-4096-complex | 57,917 → 58,000 | -0,4 % | 104,708 → 104,629 | 131,045 → 128,166 | +0,3 % | 188,503 → 170,046 | -2,6 % | 600,556 → 578,850 | 16259,667 → 42256,792 | +32,3 % | 3 |
| worker | repeat-large | 29,000 → 30,000 | +3,4 % | 71,100 → 72,100 | 91,050 → 90,000 | -1,2 % | 151,090 → 147,030 | -1,8 % | 395,640 → 575,396 | 2726,000 → 3721,000 | +11,1 % | 2 |
| worker | repeat-power | 33,000 → 34,000 | -2,6 % | 86,000 → 85,000 | 94,000 → 96,000 | -0,1 % | 162,010 → 152,030 | -2,3 % | 488,065 → 342,160 | 1221,000 → 926,000 | -15,5 % | 2 |
| worker | repeat-singular | 29,000 → 29,000 | +0,0 % | 70,000 → 69,100 | 83,000 → 84,000 | +0,0 % | 149,070 → 146,030 | -4,8 % | 327,253 → 270,020 | 665,000 → 633,000 | +5,4 % | 2 |
| worker | variable-bands | 146,000 → 143,000 | -2,4 % | 297,000 → 282,200 | 344,000 → 344,350 | +0,1 % | 451,020 → 506,210 | -2,4 % | 852,740 → 1638,261 | 4243,000 → 8229,000 | +108,9 % | 3 |
| worker | variable-primefft | 137,000 → 133,000 | -2,9 % | 249,100 → 243,100 | 331,000 → 318,000 | -1,2 % | 427,050 → 429,110 | -0,8 % | 1022,404 → 788,024 | 2930,000 → 2136,000 | -15,2 % | 2 |
| worker | variable-columns055 | 141,000 → 134,000 | -5,3 % | 249,000 → 228,200 | 287,050 → 280,000 | -4,0 % | 391,040 → 341,260 | -3,1 % | 846,097 → 681,513 | 1933,000 → 3109,000 | +16,4 % | 0 |
