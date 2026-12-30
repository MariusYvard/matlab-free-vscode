# MATLAB Free 0.66.1 · performances face à la 0.66.0 R3 publiée

[Rapport interactif hors ligne](performances-0661.html) · [Données](benchmark-0661.json) · [Livraison](version-0661.md) · [Historique R3](performances-066-r3.md)

Le P95 de la FFT complexe de 4 096 points baisse dans les cinq paires Apple Silicon sur chacune des deux longueurs de série. Sur 5 000 appels, les écarts appariés médians sont de −11,8 % au P50, −20,3 % au P95, −26,0 % au P99 et −28,0 % au P99,9. Sur 20 000 appels, ils atteignent −11,6 %, −20,1 %, −14,9 % et −17,7 %. Linux ARM64 gagne 14,1 % au P95 sur la série longue. Cette accélération concerne un signal complexe dont une seule entrée change à chaque commande.

Les pics Apple Silicon restent irréguliers. Sur les cinq séries courtes, les appels d’au moins 1 ms passent de 9 à 21 sur 25 000 et le maximum de 18,124 à 110,312 ms. Ce dernier survient au 49ᵉ appel mesuré de la campagne 3. Sur les cinq séries longues, les appels d’au moins 1 ms passent de 68 à 57 sur 100 000, ceux d’au moins 10 ms de cinq à deux. Le pic passe de 27,498 à 25,876 ms. Les conditions de virtualisation et d’ordonnancement ne sont pas isolées.

Les six scénarios du worker Windows améliorent leur P95. Les produits avec entrées reconstruites gagnent 47,5 % pour trois lignes modifiées et 36,9 % pour trois colonnes. Les P99 baissent respectivement de 41,6 % et 29,5 %. Leurs maxima absolus augmentent à 6,490 et 6,787 ms, contre 3,106 et 4,152 ms. Dans le profil instrumenté distinct de bands, le plus grand pic de la 0.66.1 dure 7 303 µs, dont 84 µs dans Rust, 4 457 µs dans l’intervalle IPC et 2 608 µs au décodage. En portable, le P99,9 des deux scénarios augmente de 165,3 % et 232,3 % sur des séries de 1 000 mesures. Il dépend des deux plus grands temps par série. Les plus grands pics portables instrumentés surviennent pendant l’aller vers le worker.

Sur les 108 séries suivies, 62 P95 baissent, 4 sont inchangés et 42 montent. La plus forte hausse médiane au P95 atteint 2,3 % pour trois lignes modifiées dans le moteur WebAssembly. Le P99 baisse sur 74 séries. Le maximum absolu baisse sur 55. Les gains médians et les pointes isolées restent deux critères distincts.

Dans VS Code sur Windows, le P95 du rendu du texte baisse de 8,4 % en natif et de 11,3 % en portable sur les 120 premiers lots après échauffement. Le P99 natif augmente de 22,5 %. Le plus grand pic natif de la 0.66.1 atteint 357,5 ms pour une commande de 1,2 ms. Les 40 lots suivants restent comptés séparément. La charge CPU médiane des profils de commandes varie d’environ 74 à 89 %. Sur les rotations liées, le P95 baisse de 2,3 % en natif et 2,4 % en portable dans VS Code. Le rendu Chromium à deux surfaces évolue de −1,4 % en natif et +0,3 % en portable. Le code de rendu reste celui de la R3.

## Mesures appariées

Le signe moins indique un temps plus court. Les matrices utilisent la mise à jour d’une ligne, sauf la colonne de trois lignes. Il s’agit du recalcul incrémental en session. Une multiplication complète à froid ne bénéficie pas du panneau réutilisé. C désigne un signal complexe et R un signal réel.

### P95

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +0,0 % | +2,3 % | -0,5 % | +1,3 % | +0,8 % | -0,8 % | +0,9 % | -0,3 % | -1,9 % |
| win32-x64 | +0,2 % | +0,1 % | +1,5 % | -0,7 % | -2,0 % | -0,1 % | +0,2 % | -0,5 % | -3,6 % |
| linux-x64 | +0,0 % | +0,2 % | +1,2 % | -1,3 % | +1,3 % | +0,6 % | +1,6 % | +0,1 % | -4,1 % |
| linux-arm64 | +1,7 % | +0,3 % | -1,2 % | +0,8 % | +0,3 % | +0,6 % | +0,6 % | -14,1 % | -5,2 % |
| darwin-x64 | -1,9 % | +1,3 % | -2,4 % | +0,0 % | +0,8 % | +0,5 % | +0,1 % | +1,2 % | -0,9 % |
| darwin-arm64 | +2,2 % | -2,6 % | +0,9 % | +0,2 % | +0,9 % | -0,8 % | +0,1 % | -20,1 % | -1,4 % |

### P50

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +0,0 % | +0,6 % | +0,4 % | +1,4 % | +0,0 % | -1,3 % | +0,2 % | +0,0 % | -1,2 % |
| win32-x64 | +0,3 % | +0,2 % | +0,1 % | +0,0 % | +0,0 % | -0,8 % | -0,1 % | -0,4 % | -2,5 % |
| linux-x64 | -1,8 % | -0,5 % | +2,5 % | +0,1 % | +0,6 % | -0,1 % | +0,2 % | +0,7 % | -6,2 % |
| linux-arm64 | +0,7 % | +0,1 % | +0,4 % | -0,1 % | +0,6 % | +0,7 % | +0,6 % | -17,4 % | -4,3 % |
| darwin-x64 | -0,2 % | +0,7 % | -0,4 % | +0,5 % | +0,3 % | +0,3 % | +0,2 % | +0,9 % | -2,3 % |
| darwin-arm64 | +0,9 % | +0,9 % | +0,9 % | +0,1 % | +0,0 % | +0,1 % | +0,2 % | -11,6 % | -2,6 % |

### P99

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +1,1 % | +2,9 % | -0,9 % | +1,5 % | +2,8 % | -0,8 % | +0,2 % | +0,5 % | -2,4 % |
| win32-x64 | -1,2 % | -0,5 % | -1,3 % | -0,8 % | -0,9 % | -3,1 % | +0,4 % | -2,5 % | -12,7 % |
| linux-x64 | -2,9 % | -0,1 % | +2,4 % | -0,5 % | +0,5 % | +0,2 % | +1,1 % | -0,9 % | -3,1 % |
| linux-arm64 | +2,5 % | +1,6 % | -0,5 % | +1,6 % | -1,0 % | -0,8 % | +1,0 % | -13,2 % | -6,3 % |
| darwin-x64 | -0,2 % | -5,9 % | +3,9 % | +6,3 % | +0,8 % | -0,4 % | -0,2 % | -1,5 % | +3,6 % |
| darwin-arm64 | -1,1 % | -0,5 % | -0,9 % | +0,7 % | -1,9 % | +4,3 % | -2,2 % | -14,9 % | -4,2 % |

### Toutes les hausses au P95 du périmètre suivi

| Série | Cas | En baisse | À égalité | En hausse |
| --- | ---: | ---: | ---: | ---: |
| 0.66 R2 → 0.66 R3 P50 | 108 | 81 | 15 | 12 |
| 0.66 R2 → 0.66 R3 P95 | 108 | 83 | 3 | 22 |
| 0.66 R2 → 0.66 R3 P99 | 108 | 73 | 1 | 34 |
| 0.66 R3 → 0.66.1 P50 | 108 | 48 | 17 | 43 |
| 0.66 R3 → 0.66.1 P95 | 108 | 62 | 4 | 42 |
| 0.66 R3 → 0.66.1 P99 | 108 | 74 | 0 | 34 |

Ce décompte conserve les séries de 5 000 et 20 000 appels, y compris les scénarios communs, et les workers de 1 000 appels. Les deux évolutions n’ont pas le même témoin ni les mêmes machines. Elles ne s’additionnent pas. Les autres séries, y compris les mesures courtes et les profils instrumentés, sont consultables dans le rapport interactif. Les différences ne sont pas filtrées par un seuil de bruit arbitraire.

| Cible | Série | Scénario | Δ P50 | Δ P95 | Δ P99 | P95 en hausse sur 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | critical | rows-3-auto | +0,6 % | +2,3 % | +2,9 % | 4 |
| darwin-arm64 | critical | shape-32x32x32 | +0,9 % | +2,2 % | -1,1 % | 4 |
| linux-arm64 | critical | shape-32x32x32 | +0,7 % | +1,7 % | +2,5 % | 4 |
| linux-x64 | tails | fft-1025-real | +0,2 % | +1,6 % | +1,1 % | 3 |
| win32-x64 | critical | shape-256x256x256 | +0,1 % | +1,5 % | -1,3 % | 4 |
| darwin-x64 | critical | rows-3-auto | +0,7 % | +1,3 % | -5,9 % | 3 |
| wasm | tails | shape-384x64x32 | +1,4 % | +1,3 % | +1,5 % | 5 |
| linux-x64 | critical | shape-512x64x32 | +0,6 % | +1,3 % | +0,5 % | 3 |
| linux-x64 | critical | shape-256x256x256 | +2,5 % | +1,2 % | +2,4 % | 3 |
| darwin-x64 | tails | fft-4096-complex | +0,9 % | +1,2 % | -1,5 % | 4 |
| linux-x64 | critical | fft-1025-real | +1,2 % | +1,1 % | +2,3 % | 5 |
| wasm | critical | fft-997-complex | +0,2 % | +1,1 % | +0,3 % | 3 |
| linux-arm64 | critical | fft-1025-real | +0,6 % | +0,9 % | -1,2 % | 3 |
| darwin-arm64 | critical | shape-512x64x32 | +0,0 % | +0,9 % | -1,9 % | 4 |
| darwin-arm64 | critical | shape-256x256x256 | +0,9 % | +0,9 % | -0,9 % | 4 |
| wasm | tails | fft-1025-real | +0,2 % | +0,9 % | +0,2 % | 3 |
| linux-arm64 | tails | shape-384x64x32 | -0,1 % | +0,8 % | +1,6 % | 3 |
| wasm | critical | shape-512x64x32 | +0,0 % | +0,8 % | +2,8 % | 4 |
| darwin-x64 | critical | shape-512x64x32 | +0,3 % | +0,8 % | +0,8 % | 3 |
| darwin-x64 | critical | shape-384x64x32 | +1,0 % | +0,7 % | +1,2 % | 4 |
| linux-arm64 | tails | fft-1025-real | +0,6 % | +0,6 % | +1,0 % | 5 |
| linux-x64 | tails | fft-997-complex | -0,1 % | +0,6 % | +0,2 % | 3 |
| linux-arm64 | tails | fft-997-complex | +0,7 % | +0,6 % | -0,8 % | 4 |
| darwin-x64 | critical | fft-997-complex | +0,3 % | +0,5 % | +1,3 % | 4 |
| darwin-x64 | tails | fft-997-complex | +0,3 % | +0,5 % | -0,4 % | 4 |
| linux-arm64 | critical | rows-3-auto | +0,1 % | +0,3 % | +1,6 % | 3 |
| linux-arm64 | critical | shape-384x64x32 | +1,4 % | +0,3 % | -0,1 % | 4 |
| linux-arm64 | critical | shape-512x64x32 | +0,6 % | +0,3 % | -1,0 % | 3 |
| linux-x64 | critical | rows-3-auto | -0,5 % | +0,2 % | -0,1 % | 3 |
| darwin-arm64 | tails | shape-384x64x32 | +0,1 % | +0,2 % | +0,7 % | 4 |
| win32-x64 | critical | shape-32x32x32 | +0,3 % | +0,2 % | -1,2 % | 3 |
| win32-x64 | tails | fft-1025-real | -0,1 % | +0,2 % | +0,4 % | 3 |
| linux-arm64 | critical | fft-997-complex | +0,1 % | +0,1 % | -2,1 % | 3 |
| linux-x64 | critical | shape-384x64x32 | -0,4 % | +0,1 % | +0,3 % | 3 |
| linux-x64 | tails | fft-4096-complex | +0,7 % | +0,1 % | -0,9 % | 3 |
| darwin-arm64 | tails | fft-1025-real | +0,2 % | +0,1 % | -2,2 % | 3 |
| win32-x64 | critical | rows-3-auto | +0,2 % | +0,1 % | -0,5 % | 3 |
| darwin-x64 | tails | fft-1025-real | +0,2 % | +0,1 % | -0,2 % | 3 |
| darwin-x64 | tails | shape-384x64x32 | +0,5 % | +0,0 % | +6,3 % | 3 |
| linux-x64 | critical | shape-32x32x32 | -1,8 % | +0,0 % | -2,9 % | 3 |
| wasm | critical | fft-1025-real | -0,2 % | +0,0 % | +0,7 % | 3 |
| win32-x64 | critical | fft-4096-complex | +0,3 % | +0,0 % | -0,3 % | 3 |

## Conditions de mesure

- Les cinq campagnes [52717158651](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52717158651) · [52717164739](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52717164739) · [52717171275](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52717171275) · [52717177430](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52717177430) · [52717184548](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52717184548) utilisent les paquets issus des builds R3 [52556460662](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52556460662) et 0.66.1 [52714586798](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52714586798). Les six SHA-256 du témoin ont été comparés aux téléchargements publics. Les contrôles portent sur les empreintes des moteurs et des workers, l’architecture, la version de Node et l’identité du moteur interrogé. Les séries Windows portent aussi le portable.
- Sur chaque hôte, les deux versions sont mesurées ensemble. Les campagnes 2 et 4 inversent les scénarios directs. Pour chaque série, on interpole les percentiles puis on prend la médiane des cinq écarts relatifs appariés. Les durées présentées sont les médianes des percentiles, sauf le maximum absolu des cinq séries. La variation de max est la médiane des variations de maximum. Ces écarts peuvent différer du rapport des deux nombres affichés.
- Node 24.24.0, cinq tours de chauffe puis 120 mesures pour full, 500 puis 5 000 pour critical et 500 puis 20 000 pour tails. Le 384 × 64 × 32 et les trois FFT de la synthèse utilisent tails. La suite current reprend full sous Node 26.15.1. Les commandes comprennent le traitement de session et le transport natif applicable. Les durées du worker incluent son aller-retour, 1 000 mesures, ou 300 en profil instrumenté. Les percentiles des étapes ne s’additionnent pas.
- Les trames MFM1 sont comparées hors chronométrage. Une seconde vérification porte sur 2 749 réponses matricielles et 8 785 coefficients par cible et par campagne face aux références MATLAB. Les 180 fichiers de mesures et de vérifications sont conservés dans measurements.zip. Le banc de performances ne mesure pas toute l’interface et ne sépare pas à lui seul les instructions arithmétiques de la FFT.

## Allocations du moteur Windows

Les sources Rust de d39ad43 et de c274deb sont compilées localement avec le profil de développement Rust Windows. Sur 64 changements successifs d’une entrée, les 16 premiers servent à l’échauffement. Le tableau donne la médiane des 48 suivants, séparément pour la commande et la lecture. Les lignes 128 et 96 correspondent aux scripts bands et columns055, avec reconstruction des deux entrées. Les 448 trames MFM1 concaténées sont identiques octet pour octet. Les octets demandés à l’allocateur diffèrent de la mémoire résidente. Les espaces conservés par la session restent en mémoire et ne sont pas comptés comme de nouvelles allocations.

| Taille | Commande, appels | Octets demandés | Lecture, appels | Octets demandés |
| --- | ---: | ---: | ---: | ---: |
| 32 | 10 → 10 | 1886 → 1886 | 0 → 0 | 0 → 0 |
| 256 | 10 → 10 | 1886 → 1886 | 0 → 0 | 0 → 0 |
| 128 | 39 → 33 | 427064 → 9032 | 0 → 0 | 0 → 0 |
| 96 | 40 → 33 | 261336 → 9032 | 0 → 0 | 0 → 0 |
| 997 | 11 → 11 | 2341 → 2341 | 0 → 0 | 0 → 0 |
| 1025 | 11 → 11 | 2341 → 2341 | 0 → 0 | 0 → 0 |
| 4096 | 11 → 11 | 2341 → 2341 | 0 → 0 | 0 → 0 |

## Rotations et mise à jour de la figure

Le premier geste, la liaison et le premier geste synchronisé sont chronométrés séparément des 120 rotations suivantes. La sonde contrôle l’empreinte du script chargé, la synchronisation des angles et la modification des pixels des deux surfaces. Sous Windows, trois paires de profils VS Code par moteur utilisent le rendu logiciel. Les cinq paires dans Chromium isolé utilisent le script extrait, un ou deux canevas, et 36 mesures à chaud par opération. Les deux parcours ont des conditions de rendu différentes. Le rappel d’animation estime un délai logiciel, sans garantir le moment où la dalle présente les pixels.

### Délai au premier rappel en millisecondes

| Application | Mode | Opération | n | P50 | Δ | P95 | Δ | P99 | Δ | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| VS Code | native | Premier geste solo | 1 | 9,300 → 9,800 | +7,7 % | 9,300 → 9,800 | +7,7 % | 9,300 → 9,800 | +7,7 % | 10,200 → 12,000 |
| VS Code | native | Liaison | 1 | 9,400 → 9,900 | +5,3 % | 9,400 → 9,900 | +5,3 % | 9,400 → 9,900 | +5,3 % | 10,900 → 10,700 |
| VS Code | native | Premier geste lié | 1 | 11,100 → 11,400 | +4,6 % | 11,100 → 11,400 | +4,6 % | 11,100 → 11,400 | +4,6 % | 12,100 → 11,700 |
| VS Code | native | Rotation liée | 120 | 9,800 → 9,800 | -1,0 % | 12,300 → 12,105 | -2,3 % | 13,062 → 12,581 | -3,5 % | 15,300 → 18,500 |
| VS Code | wasm | Premier geste solo | 1 | 10,600 → 9,500 | -9,4 % | 10,600 → 9,500 | -9,4 % | 10,600 → 9,500 | -9,4 % | 12,200 → 9,600 |
| VS Code | wasm | Liaison | 1 | 9,400 → 9,600 | +1,1 % | 9,400 → 9,600 | +1,1 % | 9,400 → 9,600 | +1,1 % | 9,500 → 10,300 |
| VS Code | wasm | Premier geste lié | 1 | 10,600 → 10,000 | -2,9 % | 10,600 → 10,000 | -2,9 % | 10,600 → 10,000 | -2,9 % | 11,000 → 12,400 |
| VS Code | wasm | Rotation liée | 120 | 10,000 → 10,000 | +1,0 % | 12,910 → 12,710 | -2,4 % | 15,162 → 13,762 | -9,2 % | 22,800 → 18,800 |
| Chromium | wasm | Ouverture · 1 | 1 | 48,200 → 61,700 | -4,1 % | 48,200 → 61,700 | -4,1 % | 48,200 → 61,700 | -4,1 % | 83,300 → 75,500 |
| Chromium | wasm | Premier geste · 1 | 1 | 18,800 → 19,000 | +1,6 % | 18,800 → 19,000 | +1,6 % | 18,800 → 19,000 | +1,6 % | 19,700 → 19,800 |
| Chromium | wasm | Rotation · 1 | 36 | 18,200 → 18,350 | +1,4 % | 19,225 → 19,825 | +1,7 % | 19,755 → 19,950 | +0,4 % | 20,600 → 21,100 |
| Chromium | wasm | Identique · 1 | 36 | 16,700 → 16,600 | -0,3 % | 17,725 → 17,750 | -0,6 % | 18,000 → 17,965 | -0,7 % | 18,500 → 18,200 |
| Chromium | wasm | Modification · 1 | 36 | 16,750 → 16,600 | -1,2 % | 17,825 → 17,750 | -0,1 % | 18,000 → 18,000 | +0,2 % | 18,200 → 18,200 |
| Chromium | wasm | Création · 1 | 36 | 16,650 → 16,550 | -0,3 % | 17,700 → 17,700 | +0,1 % | 17,730 → 18,030 | +0,9 % | 18,000 → 18,100 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 16,750 → 16,600 | -1,2 % | 17,925 → 17,750 | -0,4 % | 18,065 → 17,965 | -0,6 % | 18,400 → 18,700 |
| Chromium | wasm | Ouverture · 2 | 1 | 72,700 → 78,400 | +7,3 % | 72,700 → 78,400 | +7,3 % | 72,700 → 78,400 | +7,3 % | 82,500 → 91,300 |
| Chromium | wasm | Premier geste · 2 | 1 | 20,100 → 19,800 | -2,5 % | 20,100 → 19,800 | -2,5 % | 20,100 → 19,800 | -2,5 % | 23,000 → 21,400 |
| Chromium | wasm | Rotation · 2 | 36 | 19,700 → 19,350 | -1,5 % | 21,325 → 21,225 | +0,3 % | 21,895 → 21,740 | +0,3 % | 22,600 → 22,300 |
| Chromium | wasm | Identique · 2 | 36 | 16,600 → 16,650 | +0,6 % | 17,750 → 17,725 | +0,0 % | 17,965 → 17,995 | +0,6 % | 18,200 → 18,500 |
| Chromium | wasm | Modification · 2 | 36 | 16,600 → 16,600 | -0,3 % | 17,650 → 17,550 | -0,6 % | 18,030 → 17,895 | -0,8 % | 18,200 → 18,300 |
| Chromium | wasm | Création · 2 | 36 | 16,650 → 16,700 | +0,3 % | 17,850 → 17,925 | +0,6 % | 18,000 → 18,100 | +0,6 % | 18,100 → 18,300 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 16,650 → 16,600 | -0,6 % | 18,125 → 18,050 | -1,0 % | 21,120 → 19,730 | +3,3 % | 29,200 → 30,600 |
| Chromium | native | Ouverture · 1 | 1 | 65,000 → 52,300 | -13,2 % | 65,000 → 52,300 | -13,2 % | 65,000 → 52,300 | -13,2 % | 67,800 → 70,500 |
| Chromium | native | Premier geste · 1 | 1 | 18,700 → 19,000 | +1,1 % | 18,700 → 19,000 | +1,1 % | 18,700 → 19,000 | +1,1 % | 19,200 → 19,400 |
| Chromium | native | Rotation · 1 | 36 | 18,500 → 18,600 | +0,3 % | 19,625 → 19,550 | -0,5 % | 19,795 → 19,830 | -0,8 % | 20,500 → 20,100 |
| Chromium | native | Identique · 1 | 36 | 16,650 → 16,600 | -0,3 % | 17,850 → 17,675 | -1,0 % | 18,065 → 17,900 | -0,9 % | 18,100 → 18,100 |
| Chromium | native | Modification · 1 | 36 | 16,600 → 16,600 | -0,6 % | 17,950 → 17,850 | -0,7 % | 18,000 → 18,195 | +0,5 % | 18,200 → 18,400 |
| Chromium | native | Création · 1 | 36 | 16,650 → 16,600 | -0,3 % | 17,875 → 17,850 | +0,3 % | 18,100 → 18,065 | -0,4 % | 18,400 → 18,700 |
| Chromium | native | Nouvelle grille · 1 | 36 | 16,500 → 16,600 | +1,2 % | 17,800 → 17,900 | +0,0 % | 18,065 → 18,030 | +0,0 % | 18,500 → 18,300 |
| Chromium | native | Ouverture · 2 | 1 | 68,800 → 80,400 | +19,9 % | 68,800 → 80,400 | +19,9 % | 68,800 → 80,400 | +19,9 % | 107,300 → 86,600 |
| Chromium | native | Premier geste · 2 | 1 | 20,300 → 20,400 | +1,0 % | 20,300 → 20,400 | +1,0 % | 20,300 → 20,400 | +1,0 % | 21,100 → 21,500 |
| Chromium | native | Rotation · 2 | 36 | 20,150 → 20,200 | +0,0 % | 21,700 → 21,425 | -1,4 % | 21,765 → 21,760 | -0,8 % | 23,800 → 22,700 |
| Chromium | native | Identique · 2 | 36 | 16,650 → 16,600 | -0,9 % | 17,800 → 17,725 | -0,7 % | 17,930 → 18,030 | +0,0 % | 18,400 → 18,200 |
| Chromium | native | Modification · 2 | 36 | 16,550 → 16,800 | +0,6 % | 17,700 → 17,875 | +1,8 % | 17,720 → 18,100 | +0,7 % | 18,100 → 18,200 |
| Chromium | native | Création · 2 | 36 | 16,650 → 16,700 | +0,3 % | 18,025 → 17,875 | -0,1 % | 18,100 → 18,065 | +0,6 % | 18,200 → 19,000 |
| Chromium | native | Nouvelle grille · 2 | 36 | 16,550 → 16,600 | -0,3 % | 17,850 → 18,150 | +1,7 % | 22,615 → 22,585 | +2,9 % | 33,200 → 29,000 |

### Durée synchrone en millisecondes

| Application | Mode | Opération | n | P50 | Δ | P95 | Δ | P99 | Δ | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| VS Code | native | Premier geste solo | 1 | 0,600 → 0,500 | +0,0 % | 0,600 → 0,500 | +0,0 % | 0,600 → 0,500 | +0,0 % | 0,800 → 0,600 |
| VS Code | native | Liaison | 1 | 0,400 → 0,500 | -28,6 % | 0,400 → 0,500 | -28,6 % | 0,400 → 0,500 | -28,6 % | 0,700 → 1,500 |
| VS Code | native | Premier geste lié | 1 | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,400 |
| VS Code | native | Rotation liée | 120 | 0,200 → 0,200 | +0,0 % | 0,400 → 0,400 | +25,0 % | 0,500 → 0,500 | +4,0 % | 0,600 → 0,800 |
| VS Code | wasm | Premier geste solo | 1 | 0,500 → 0,600 | +20,0 % | 0,500 → 0,600 | +20,0 % | 0,500 → 0,600 | +20,0 % | 0,600 → 0,800 |
| VS Code | wasm | Liaison | 1 | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,400 → 0,400 |
| VS Code | wasm | Premier geste lié | 1 | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 |
| VS Code | wasm | Rotation liée | 120 | 0,200 → 0,200 | +0,0 % | 0,400 → 0,400 | +0,0 % | 0,500 → 0,581 | +16,2 % | 0,700 → 0,600 |
| Chromium | wasm | Ouverture · 1 | 1 | 39,400 → 53,600 | -2,8 % | 39,400 → 53,600 | -2,8 % | 39,400 → 53,600 | -2,8 % | 71,600 → 64,300 |
| Chromium | wasm | Premier geste · 1 | 1 | 0,500 → 0,500 | -14,3 % | 0,500 → 0,500 | -14,3 % | 0,500 → 0,500 | -14,3 % | 1,000 → 0,700 |
| Chromium | wasm | Rotation · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,265 → 0,265 | +0,0 % | 0,300 → 0,400 |
| Chromium | wasm | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,325 → 0,325 | +0,0 % | 0,500 → 0,765 | +29,5 % | 0,800 → 1,100 |
| Chromium | wasm | Modification · 1 | 36 | 1,300 → 1,400 | +0,0 % | 2,100 → 2,350 | -11,0 % | 3,895 → 4,385 | -1,2 % | 6,500 → 6,400 |
| Chromium | wasm | Création · 1 | 36 | 0,200 → 0,200 | +0,0 % | 0,400 → 0,400 | -5,9 % | 1,440 → 1,310 | -14,9 % | 3,200 → 2,400 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 1,500 → 1,750 | +13,3 % | 2,325 → 2,525 | +8,6 % | 2,895 → 2,665 | +2,7 % | 3,500 → 3,200 |
| Chromium | wasm | Ouverture · 2 | 1 | 57,700 → 63,600 | +9,5 % | 57,700 → 63,600 | +9,5 % | 57,700 → 63,600 | +9,5 % | 65,500 → 73,400 |
| Chromium | wasm | Premier geste · 2 | 1 | 0,400 → 0,400 | -25,0 % | 0,400 → 0,400 | -25,0 % | 0,400 → 0,400 | -25,0 % | 1,000 → 0,500 |
| Chromium | wasm | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,300 |
| Chromium | wasm | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,250 | -16,7 % | 0,625 → 0,655 | +4,8 % | 1,100 → 1,100 |
| Chromium | wasm | Modification · 2 | 36 | 1,400 → 1,400 | +0,0 % | 2,075 → 1,950 | -12,4 % | 3,155 → 3,115 | +8,0 % | 5,100 → 4,400 |
| Chromium | wasm | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,400 → 0,400 | -10,5 % | 1,180 → 1,600 | +26,0 % | 2,200 → 2,900 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 1,700 → 1,550 | -7,3 % | 2,500 → 2,325 | -3,8 % | 7,855 → 7,405 | +2,4 % | 12,700 → 13,100 |
| Chromium | native | Ouverture · 1 | 1 | 55,400 → 44,100 | -15,9 % | 55,400 → 44,100 | -15,9 % | 55,400 → 44,100 | -15,9 % | 57,200 → 59,400 |
| Chromium | native | Premier geste · 1 | 1 | 0,400 → 0,500 | +0,0 % | 0,400 → 0,500 | +0,0 % | 0,400 → 0,500 | +0,0 % | 0,500 → 0,600 |
| Chromium | native | Rotation · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,265 | +0,0 % | 0,400 → 0,400 |
| Chromium | native | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,250 | +0,0 % | 0,560 → 0,560 | +0,0 % | 0,800 → 0,800 |
| Chromium | native | Modification · 1 | 36 | 1,400 → 1,400 | +0,0 % | 2,275 → 2,300 | -3,5 % | 4,055 → 4,100 | -1,2 % | 5,100 → 5,600 |
| Chromium | native | Création · 1 | 36 | 0,200 → 0,200 | +0,0 % | 0,400 → 0,325 | +6,3 % | 1,280 → 1,730 | +19,9 % | 2,200 → 2,700 |
| Chromium | native | Nouvelle grille · 1 | 36 | 1,650 → 1,900 | +27,3 % | 2,100 → 2,300 | +19,5 % | 2,165 → 2,430 | +11,4 % | 3,500 → 3,300 |
| Chromium | native | Ouverture · 2 | 1 | 56,100 → 65,000 | +22,6 % | 56,100 → 65,000 | +22,6 % | 56,100 → 65,000 | +22,6 % | 80,300 → 70,800 |
| Chromium | native | Premier geste · 2 | 1 | 0,500 → 0,400 | -20,0 % | 0,500 → 0,400 | -20,0 % | 0,500 → 0,400 | -20,0 % | 0,600 → 0,400 |
| Chromium | native | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,500 → 0,300 |
| Chromium | native | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,300 | +25,0 % | 0,625 → 0,720 | +10,7 % | 1,300 → 1,000 |
| Chromium | native | Modification · 2 | 36 | 1,100 → 1,300 | +4,5 % | 1,750 → 1,750 | +0,0 % | 2,845 → 3,200 | +11,6 % | 4,000 → 4,100 |
| Chromium | native | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,300 → 0,400 | +16,7 % | 1,310 → 1,315 | +5,8 % | 2,000 → 2,100 |
| Chromium | native | Nouvelle grille · 2 | 36 | 1,950 → 1,600 | -10,0 % | 2,825 → 2,300 | -15,0 % | 8,360 → 8,190 | -3,3 % | 16,300 → 12,800 |

## Commandes et affichage de texte dans VS Code

La mesure paint-last chronomètre la dernière commande runSection et l’observation du texte de disp dans le panneau de sortie. Cette mesure exclut les rotations. Les douze profils de ce parcours totalisent 24 000 commandes et 1 980 lots de texte, dont 60 d’échauffement. Le rapport des médianes des trois percentiles est conservé ici pour la continuité avec R3, y compris pour P100. Les douze profils de rotation et le dernier profil Scope complètent la recette.

| Moteur | Opération | P50 | P90 | P95 | P99 | P100 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| native | fixed | 0,381 → 0,197 (-48,3 %) | 0,677 → 0,428 (-36,8 %) | 0,765 → 0,541 (-29,3 %) | 1,087 → 0,715 (-34,2 %) | 2,066 → 2,262 (+9,5 %) |
| native | recalc | 0,354 → 0,200 (-43,6 %) | 0,626 → 0,511 (-18,4 %) | 0,727 → 0,639 (-12,1 %) | 1,026 → 0,954 (-6,9 %) | 14,311 → 4,879 (-65,9 %) |
| native | paint-last | 46,394 → 35,258 (-24,0 %) | 58,193 → 51,582 (-11,4 %) | 60,177 → 55,139 (-8,4 %) | 64,937 → 79,557 (+22,5 %) | 66,137 → 124,328 (+88,0 %) |
| native | late-paint-last | 38,660 → 34,358 (-11,1 %) | 55,902 → 44,620 (-20,2 %) | 59,987 → 48,186 (-19,7 %) | 67,609 → 58,776 (-13,1 %) | 68,910 → 61,636 (-10,6 %) |
| native | paint-startSerial | 58,053 → 47,769 (-17,7 %) | 69,092 → 64,298 (-6,9 %) | 71,747 → 67,574 (-5,8 %) | 79,852 → 112,802 (+41,3 %) | 82,502 → 158,676 (+92,3 %) |
| wasm | fixed | 0,209 → 0,238 (+13,7 %) | 0,548 → 0,567 (+3,5 %) | 0,746 → 0,697 (-6,5 %) | 1,675 → 1,110 (-33,7 %) | 10,419 → 2,020 (-80,6 %) |
| wasm | recalc | 0,279 → 0,190 (-31,9 %) | 0,590 → 0,422 (-28,5 %) | 0,677 → 0,519 (-23,4 %) | 0,816 → 0,847 (+3,8 %) | 1,427 → 1,574 (+10,3 %) |
| wasm | paint-last | 39,494 → 33,855 (-14,3 %) | 58,300 → 49,658 (-14,8 %) | 60,394 → 53,584 (-11,3 %) | 66,493 → 62,591 (-5,9 %) | 78,485 → 68,333 (-12,9 %) |
| wasm | late-paint-last | 37,963 → 34,108 (-10,2 %) | 56,501 → 53,462 (-5,4 %) | 62,537 → 61,077 (-2,3 %) | 64,091 → 65,835 (+2,7 %) | 66,732 → 68,598 (+2,8 %) |
| wasm | paint-startSerial | 54,313 → 47,278 (-13,0 %) | 68,834 → 60,057 (-12,8 %) | 73,888 → 67,582 (-8,5 %) | 82,378 → 74,662 (-9,4 %) | 92,132 → 151,025 (+63,9 %) |

| Profil | Révision | Parcours | Moteur | CPU médian (%) | Mémoire min. (Mio) |
| --- | ---: | ---: | ---: | ---: | ---: |
| finalN | 0.66.1 | combined | native | 78,889 | 7871 |
| bothN | 0.66.0 | combined | native | 83,034 | 7836 |
| bothW | 0.66.0 | combined | wasm | 83,315 | 7681 |
| finalW | 0.66.1 | combined | wasm | 85,896 | 7367 |
| finalW2 | 0.66.1 | combined | wasm | 80,824 | 6977 |
| bothW2 | 0.66.0 | combined | wasm | 74,805 | 7264 |
| bothN2 | 0.66.0 | combined | native | 78,027 | 8493 |
| finalN2 | 0.66.1 | combined | native | 78,678 | 8691 |
| finalN3 | 0.66.1 | combined | native | 89,350 | 8592 |
| bothN3 | 0.66.0 | combined | native | 87,305 | 8953 |
| bothW3 | 0.66.0 | combined | wasm | 87,403 | 8086 |
| finalW3 | 0.66.1 | combined | wasm | 81,977 | 8061 |
| rotfinalN | 0.66.1 | science | native | 66,311 | 8357 |
| rotbothN | 0.66.0 | science | native | 69,835 | 8397 |
| rotbothW | 0.66.0 | science | wasm | 69,404 | 8525 |
| rotfinalW | 0.66.1 | science | wasm | 75,684 | 8212 |
| rotfinalW2 | 0.66.1 | science | wasm | 74,846 | 8162 |
| rotbothW2 | 0.66.0 | science | wasm | 73,021 | 7467 |
| rotbothN2 | 0.66.0 | science | native | 73,247 | 7816 |
| rotfinalN2 | 0.66.1 | science | native | 74,332 | 8243 |
| rotfinalN3 | 0.66.1 | science | native | 79,235 | 7811 |
| rotbothN3 | 0.66.0 | science | native | 79,079 | 7220 |
| rotbothW3 | 0.66.0 | science | wasm | 79,460 | 8042 |
| rotfinalW3 | 0.66.1 | science | wasm | 72,852 | 8348 |
| scopeW | 0.66.1 | scope | wasm | 83,721 | 7158 |

## Référence MathWorks

Durées en millisecondes P50 / P95 pour 31 observations par cas de la campagne [52714586789](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52714586789). Cette campagne compile séparément les sources de c274deb. Elle ne constitue pas un classement des six VSIX face à MATLAB.

| Script | MATLAB | Rust | Worker natif | Portable | Auto |
| --- | ---: | ---: | ---: | ---: | ---: |
| matrix | 0,681 / 0,740 | 0,030 / 0,032 | 0,054 / 0,108 | 0,070 / 0,108 | 0,057 / 0,113 |
| large | 3,091 / 3,165 | 0,107 / 0,118 | 0,074 / 0,099 | 0,065 / 0,095 | 0,047 / 0,094 |
| power | 0,180 / 0,207 | 0,010 / 0,010 | 0,070 / 0,090 | 0,081 / 0,102 | 0,057 / 0,085 |
| fourier | 0,323 / 0,350 | 0,068 / 0,099 | 0,275 / 0,497 | 0,376 / 0,954 | 0,253 / 0,409 |
| filtering | 0,686 / 0,717 | 0,187 / 0,203 | 0,386 / 0,548 | 0,456 / 1,243 | 0,397 / 0,613 |
| singular | 0,169 / 0,209 | 0,005 / 0,005 | 0,065 / 0,102 | 0,048 / 0,109 | 0,067 / 0,098 |
| response | 1,996 / 2,349 | 0,068 / 0,073 | 0,238 / 0,390 | 0,219 / 0,259 | 0,227 / 0,382 |
| simulation | 81,041 / 88,244 | 0,029 / 0,033 | 0,208 / 0,393 | 0,153 / 0,300 | 0,226 / 0,474 |
| drift | 1,224 / 1,275 | 0,030 / 0,037 | 0,202 / 0,352 | 0,189 / 1,600 | 0,188 / 0,334 |
| sweep | 0,870 / 0,953 | 0,106 / 0,116 | 0,329 / 0,518 | 0,425 / 1,499 | 0,320 / 0,512 |
| solve | 0,621 / 0,670 | 0,019 / 0,020 | 0,193 / 0,382 | 0,227 / 2,163 | 0,206 / 0,399 |
| vector | 0,089 / 0,106 | 0,014 / 0,015 | 0,287 / 0,541 | 0,194 / 0,407 | 0,210 / 0,407 |
| changing | 0,910 / 1,065 | 0,118 / 0,128 | 0,348 / 0,509 | 0,478 / 1,478 | 0,351 / 0,495 |
| primefft | 0,610 / 0,637 | 0,034 / 0,035 | 0,218 / 0,366 | 0,261 / 1,252 | 0,197 / 0,397 |
| varysvd | 0,623 / 0,655 | 0,108 / 0,118 | 0,312 / 0,449 | 0,501 / 1,564 | 0,300 / 0,455 |
| rankpair | 0,850 / 0,883 | 0,109 / 0,121 | 0,300 / 0,467 | 0,372 / 1,361 | 0,303 / 0,464 |

## FFT complexe 4 096 sur Apple Silicon

Durées en ms, puis nombre de dépassements et position du maximum dans chaque série à chaud. Ces compteurs complètent les percentiles sans enlever aucun appel. Les deux valeurs de chaque cellule suivent l’ordre R3 → 0.66.1. La durée inclut la session et l’aller-retour avec le moteur. Ces données ne permettent pas d’attribuer un pic au seul noyau FFT. La trace directe ne possède pas d’horodatage de suspension du processus.

| Passage | Appels | P95 | P99 | P99,9 | Pic | ≥ 1 ms | ≥ 10 ms | Position du pic |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5000 | 0,185 → 0,137 | 0,300 → 0,172 | 0,633 → 0,370 | 1,102 → 2,288 | 1 → 1 | 0 → 0 | 941 → 451 |
| 2 | 5000 | 0,203 → 0,162 | 0,309 → 0,308 | 1,319 → 1,171 | 18,124 → 21,573 | 7 → 8 | 1 → 1 | 2591 → 2607 |
| 3 | 5000 | 0,218 → 0,187 | 0,302 → 0,369 | 0,681 → 1,622 | 1,678 → 110,312 | 1 → 10 | 0 → 1 | 3747 → 49 |
| 4 | 5000 | 0,067 → 0,059 | 0,108 → 0,080 | 0,240 → 0,161 | 0,745 → 1,361 | 0 → 2 | 0 → 0 | 2132 → 2134 |
| 5 | 5000 | 0,129 → 0,067 | 0,169 → 0,099 | 0,249 → 0,180 | 0,283 → 0,404 | 0 → 0 | 0 → 0 | 1805 → 1320 |
| 1 | 20000 | 0,190 → 0,146 | 0,314 → 0,221 | 0,735 → 0,558 | 27,498 → 5,021 | 15 → 10 | 4 → 0 | 9797 → 14293 |
| 2 | 20000 | 0,201 → 0,160 | 0,306 → 0,260 | 1,219 → 0,820 | 19,435 → 17,276 | 24 → 20 | 1 → 1 | 7444 → 3878 |
| 3 | 20000 | 0,219 → 0,191 | 0,303 → 0,372 | 0,933 → 0,933 | 5,617 → 4,465 | 20 → 20 | 0 → 0 | 8667 → 16690 |
| 4 | 20000 | 0,075 → 0,066 | 0,144 → 0,130 | 0,287 → 0,240 | 4,333 → 1,863 | 3 → 2 | 0 → 0 | 9451 → 224 |
| 5 | 20000 | 0,155 → 0,098 | 0,219 → 0,160 | 0,488 → 0,402 | 3,390 → 25,876 | 6 → 5 | 0 → 1 | 15576 → 14117 |

## Effet de l’ordre sur la FFT complexe 4 096 Windows

Les séries complémentaires de 20 000 commandes alternent la position du scénario dans la suite longue et l’ordre des deux révisions dans des lancements isolés. AB commence par la R3 et BA par la 0.66.1, puis les versions alternent. Rotate inverse également cet ordre tous les douze appels. La dernière colonne indique la coïncidence des appels lents avec le ramasse-miettes lorsque l’instrumentation est disponible. Une coïncidence ne démontre pas une causalité.

| Source | Position | Essais | Δ P50 | Δ P95 | P99 µs | Δ P99 | Δ P99,9 | GC au P99 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| GitHub initial | Fin | 3 | -0,4 % | -0,4 % | 215,90 → 146,00 | -43,2 % | -3,9 % | — |
| GitHub initial | Début | 2 | -0,6 % | -1,0 % | 115,35 → 112,50 | -2,5 % | -1,7 % | — |
| PC v24.22.2 | AB | 3 | +0,2 % | +0,4 % | 314,11 → 308,40 | -5,9 % | -4,2 % | 457/600 → 476/601 |
| PC v24.22.2 | BA | 3 | +3,0 % | +5,8 % | 340,81 → 345,90 | +3,9 % | +4,4 % | 447/600 → 429/600 |
| PC v24.22.2 | Début | 3 | +0,4 % | +0,1 % | 235,80 → 227,60 | -0,7 % | +2,4 % | — |
| PC v24.22.2 | Fin | 3 | +0,7 % | -0,8 % | 244,40 → 247,40 | -1,6 % | -1,7 % | — |
| PC v24.22.2 | rotate | 3 | +0,7 % | +4,7 % | 306,20 → 312,71 | +3,9 % | +27,0 % | 443/600 → 469/600 |
| PC v26.15.1 | AB | 3 | -0,3 % | -0,1 % | 274,91 → 254,60 | -3,0 % | -5,0 % | 281/600 → 223/601 |
| PC v26.15.1 | BA | 3 | +2,2 % | +0,4 % | 229,00 → 229,60 | +1,6 % | +1,6 % | 274/600 → 258/600 |
| PC v26.15.1 | Début | 3 | +3,2 % | -1,5 % | 207,70 → 207,20 | +1,7 % | +8,7 % | — |
| PC v26.15.1 | Fin | 3 | +0,7 % | -3,1 % | 217,51 → 219,20 | +0,8 % | +0,5 % | — |
| PC v26.15.1 | rotate | 3 | +0,3 % | +0,8 % | 243,90 → 238,50 | -2,1 % | +4,2 % | 226/600 → 244/600 |

## Matrices reconstruites dans le worker Windows

Le parcours bands demande à chaque commande de construire A et B de taille 128 × 128 avec sinus et cosinus, modifie trois cellules de A puis calcule le produit. Le P95 des cinq paires Windows sur GitHub varie de -47,5 %. Sur le PC, cinq passages avec une paire neuve à chaque fois donnent -43,0 % sous Node 24.22.2 et -46,0 % sous Node 26.15.1. Pour columns055, les écarts sont de -36,9 % sur GitHub, -38,0 % et -38,9 % sur ce PC.

Un diagnostic complémentaire modifie les entrées préparées, avec 20 tours de chauffe puis 800 commandes instrumentées par paire. Chaque sortie est comparée en binaire. Les colonnes ci-dessous sont les médianes de cinq écarts appariés du P95 des commandes, en incluant le worker.

| Préparation | Node 24.22.2 | Node 26.15.1 |
|---|---:|---:|
| Reconstruction de A et B, trois écritures, produit | -41,7 % | -45,0 % |
| Reconstruction de A seule, trois écritures, produit | -43,0 % | -47,5 % |
| Reconstruction de B seule, trois écritures, produit | -0,8 % | -4,8 % |
| Réutilisation des deux entrées, trois écritures, produit | -4,3 % | -12,0 % |
| Préparation des deux entrées avec lecture de deux scalaires | -5,0 % | -2,1 % |

En R3, une reconstruction pouvait casser le lien entre la matrice et la trace d’édition du calcul précédent. La 0.66.1 vérifie l’identité de l’ancêtre et sa révision. Si elles sont communes, elle examine l’union des indices des deux traces, y compris les positions rétablies. La mesure des allocations ci-dessus permet de vérifier séparément l’effet sur la copie des entrées.

## Décomposition des plus grands pics observés

Pour les workers, chaque ligne donne le maximum des cinq séries instrumentées du scénario choisi en µs. Les intervalles proviennent du même appel. IPC inclut l’attente du processus. Les temps arrondis peuvent présenter un écart de quelques microsecondes. Le rapport interactif fournit les 180 paires de profils.

| Cible | Scénario | Version | Total | Aller | File | Encodage | Rust | IPC | Décodage | Retour |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | bands | R3 | 7756 | 23 | — | 10 | 7614 | — | 18 | 92 |
| wasm | bands | 0.66.1 | 6111 | 5771 | — | 18 | 186 | — | 16 | 120 |
| wasm | columns055 | R3 | 8890 | 16 | — | 8 | 8722 | — | 27 | 117 |
| wasm | columns055 | 0.66.1 | 7153 | 6933 | — | 20 | 112 | — | 13 | 75 |
| wasm | primefft | R3 | 17892 | 21 | — | 10 | 17710 | — | 33 | 118 |
| wasm | primefft | 0.66.1 | 4278 | 3937 | — | 22 | 184 | — | 15 | 120 |
| win32-x64 | bands | R3 | 4677 | 43 | 3 | 12 | 351 | 171 | 12 | 4085 |
| win32-x64 | bands | 0.66.1 | 7303 | 60 | 1 | 8 | 84 | 4457 | 2608 | 86 |
| win32-x64 | columns055 | R3 | 1817 | 26 | 1 | 7 | 154 | 1571 | 7 | 51 |
| win32-x64 | columns055 | 0.66.1 | 736 | 79 | 1 | 10 | 59 | 526 | 9 | 53 |
| win32-x64 | primefft | R3 | 961 | 138 | 3 | 19 | 81 | 132 | 74 | 514 |
| win32-x64 | primefft | 0.66.1 | 818 | 25 | 0 | 34 | 99 | 600 | 12 | 48 |
| linux-x64 | bands | R3 | 3826 | 22 | 2 | 18 | 197 | 3270 | 19 | 298 |
| linux-x64 | bands | 0.66.1 | 769 | 26 | 1 | 8 | 49 | 632 | 10 | 43 |
| linux-x64 | columns055 | R3 | 3060 | 120 | 5 | 12 | 81 | 139 | 12 | 2691 |
| linux-x64 | columns055 | 0.66.1 | 4881 | 4022 | 0 | 14 | 86 | 644 | 24 | 91 |
| linux-x64 | primefft | R3 | 2835 | 2394 | 3 | 22 | 89 | 132 | 30 | 164 |
| linux-x64 | primefft | 0.66.1 | 1003 | 20 | 0 | 9 | 46 | 882 | 11 | 36 |
| linux-arm64 | bands | R3 | 3776 | 63 | 5 | 41 | 192 | 3182 | 34 | 259 |
| linux-arm64 | bands | 0.66.1 | 3828 | 47 | 0 | 8 | 64 | 3380 | 16 | 312 |
| linux-arm64 | columns055 | R3 | 1700 | 116 | 3 | 34 | 73 | 167 | 37 | 1269 |
| linux-arm64 | columns055 | 0.66.1 | 3701 | 2809 | 1 | 20 | 117 | 629 | 17 | 108 |
| linux-arm64 | primefft | R3 | 1884 | 143 | 4 | 37 | 114 | 1441 | 33 | 113 |
| linux-arm64 | primefft | 0.66.1 | 943 | 48 | 10 | 11 | 90 | 699 | 12 | 74 |
| darwin-x64 | bands | R3 | 12325 | 1707 | 37 | 720 | 3218 | 2045 | 347 | 4250 |
| darwin-x64 | bands | 0.66.1 | 10117 | 316 | 0 | 10 | 4542 | 3506 | 423 | 1320 |
| darwin-x64 | columns055 | R3 | 1596 | 247 | 35 | 128 | 278 | 609 | 42 | 256 |
| darwin-x64 | columns055 | 0.66.1 | 8774 | 4115 | 2 | 112 | 136 | 3988 | 91 | 329 |
| darwin-x64 | primefft | R3 | 1908 | 355 | 9 | 45 | 123 | 388 | 42 | 945 |
| darwin-x64 | primefft | 0.66.1 | 2351 | 128 | 1 | 31 | 120 | 1429 | 46 | 597 |
| darwin-arm64 | bands | R3 | 21613 | 10 | 1 | 4 | 81 | 53 | 8 | 21456 |
| darwin-arm64 | bands | 0.66.1 | 23685 | 35 | 1 | 14 | 150 | 23226 | 74 | 185 |
| darwin-arm64 | columns055 | R3 | 4309 | 2736 | 8 | 26 | 186 | 1251 | 17 | 84 |
| darwin-arm64 | columns055 | 0.66.1 | 4639 | 15 | 0 | 21 | 4296 | 194 | 21 | 91 |
| darwin-arm64 | primefft | R3 | 2422 | 32 | 3 | 11 | 163 | 147 | 21 | 2045 |
| darwin-arm64 | primefft | 0.66.1 | 2319 | 166 | 1 | 42 | 86 | 467 | 29 | 1528 |

Pour la sortie texte, chaque ligne donne le maximum après échauffement sur 160 lots par profil en ms. La colonne texte mesure l’écart entre fin de commande et observation du texte. Les intervalles peuvent se chevaucher.

| Profil | Mode | Version | Total | Commande | Texte | Rendu |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| finalN | native | 0.66.1 | 357,540 | 1,208 | 344,032 | 12,300 |
| bothN | native | 0.66.0 | 68,152 | 0,595 | 52,656 | 14,900 |
| bothW | wasm | 0.66.0 | 78,485 | 1,414 | 70,471 | 6,600 |
| finalW | wasm | 0.66.1 | 68,658 | 1,352 | 55,906 | 11,400 |
| finalW2 | wasm | 0.66.1 | 68,598 | 0,578 | 55,320 | 12,700 |
| bothW2 | wasm | 0.66.0 | 71,901 | 0,800 | 57,401 | 13,700 |
| bothN2 | native | 0.66.0 | 68,910 | 0,727 | 52,782 | 15,400 |
| finalN2 | native | 0.66.1 | 74,308 | 0,644 | 58,964 | 14,700 |
| finalN3 | native | 0.66.1 | 124,328 | 3,410 | 107,018 | 13,900 |
| bothN3 | native | 0.66.0 | 352,630 | 0,795 | 344,335 | 7,500 |
| bothW3 | wasm | 0.66.0 | 202,592 | 0,926 | 62,466 | 139,200 |
| finalW3 | wasm | 0.66.1 | 114,788 | 79,900 | 27,788 | 7,100 |

## Séries détaillées en microsecondes


### wasm

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 6,900 → 6,900 | +0,0 % | 11,300 → 11,300 | 15,005 → 15,100 | +0,0 % | 26,901 → 27,201 | +1,1 % | 52,304 → 54,007 | 3946,500 → 6153,800 | +56,0 % | 2 |
| critical | rows-3-auto | 22,000 → 21,900 | +0,6 % | 27,300 → 27,200 | 30,200 → 30,305 | +2,3 % | 49,800 → 48,604 | +2,9 % | 72,500 → 78,901 | 159,000 → 220,100 | +16,7 % | 4 |
| critical | shape-256x256x256 | 31,000 → 30,900 | +0,4 % | 36,000 → 36,400 | 40,805 → 41,500 | -0,5 % | 56,404 → 55,611 | -0,9 % | 79,302 → 76,203 | 156,700 → 243,200 | -2,7 % | 2 |
| critical | shape-384x64x32 | 7,300 → 7,200 | +0,0 % | 10,100 → 10,300 | 12,300 → 12,000 | +0,0 % | 22,201 → 23,808 | +4,7 % | 50,002 → 45,301 | 111,800 → 1821,600 | -7,6 % | 2 |
| critical | shape-512x64x32 | 8,100 → 8,000 | +0,0 % | 11,500 → 11,800 | 13,300 → 13,600 | +0,8 % | 23,301 → 22,701 | +2,8 % | 47,600 → 49,600 | 100,300 → 98,400 | -1,9 % | 4 |
| critical | fft-997-complex | 37,100 → 37,200 | +0,2 % | 39,500 → 39,400 | 45,905 → 46,405 | +1,1 % | 72,901 → 73,104 | +0,3 % | 102,007 → 100,703 | 222,600 → 471,800 | +38,7 % | 3 |
| critical | fft-1025-real | 47,600 → 47,500 | -0,2 % | 53,800 → 53,900 | 66,900 → 66,900 | +0,0 % | 83,702 → 86,301 | +0,7 % | 127,907 → 135,900 | 1599,700 → 254,800 | -8,0 % | 3 |
| critical | fft-4096-complex | 33,500 → 33,900 | -0,3 % | 38,400 → 38,510 | 51,005 → 49,410 | -0,6 % | 72,814 → 77,301 | -1,0 % | 111,201 → 110,824 | 707,900 → 368,400 | -23,6 % | 2 |
| tails | shape-384x64x32 | 7,900 → 7,700 | +1,4 % | 12,800 → 12,800 | 15,000 → 15,200 | +1,3 % | 26,401 → 25,800 | +1,5 % | 55,701 → 52,201 | 4163,700 → 593,600 | -33,2 % | 5 |
| tails | fft-997-complex | 36,400 → 35,300 | -1,3 % | 43,600 → 42,900 | 50,500 → 51,000 | -0,8 % | 74,400 → 73,801 | -0,8 % | 101,801 → 95,000 | 18710,400 → 3657,900 | -3,2 % | 2 |
| tails | fft-1025-real | 46,500 → 46,600 | +0,2 % | 53,200 → 53,900 | 68,300 → 69,100 | +0,9 % | 88,300 → 89,400 | +0,2 % | 114,400 → 121,802 | 328,200 → 1464,900 | +22,5 % | 3 |
| tails | fft-4096-complex | 33,600 → 33,300 | +0,0 % | 41,800 → 41,300 | 51,905 → 51,800 | -0,3 % | 73,000 → 72,801 | +0,5 % | 108,600 → 107,100 | 1258,600 → 656,600 | -12,9 % | 2 |
| worker | repeat-large | 50,000 → 50,000 | +0,0 % | 65,100 → 65,000 | 78,000 → 76,150 | -2,4 % | 128,000 → 110,020 | -1,1 % | 573,925 → 501,950 | 3386,000 → 3443,000 | +1,7 % | 1 |
| worker | repeat-power | 49,000 → 49,000 | +0,0 % | 61,100 → 62,000 | 75,000 → 75,000 | +0,0 % | 107,050 → 119,010 | +2,6 % | 530,056 → 470,297 | 780,000 → 826,000 | +0,5 % | 2 |
| worker | repeat-singular | 50,000 → 50,000 | +0,0 % | 65,000 → 63,000 | 75,000 → 75,000 | -1,1 % | 108,030 → 102,100 | -5,5 % | 547,356 → 484,196 | 903,000 → 821,000 | -5,4 % | 1 |
| worker | variable-bands | 183,000 → 140,000 | -23,9 % | 257,000 → 199,100 | 283,100 → 221,000 | -21,9 % | 340,030 → 270,040 | -20,6 % | 1081,508 → 2872,474 | 5686,000 → 6586,000 | +177,6 % | 0 |
| worker | variable-primefft | 143,000 → 142,000 | -1,2 % | 232,000 → 223,000 | 259,000 → 254,000 | -1,9 % | 329,060 → 313,130 | -2,4 % | 5495,696 → 2149,008 | 22981,000 → 9600,000 | -58,2 % | 1 |
| worker | variable-columns055 | 154,000 → 126,000 | -20,3 % | 216,100 → 182,000 | 233,050 → 200,000 | -14,3 % | 272,060 → 242,010 | -14,7 % | 1027,860 → 3496,948 | 12876,000 → 5993,000 | -33,9 % | 0 |

### win32-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 50,600 → 50,600 | +0,3 % | 67,610 → 67,300 | 76,400 → 75,800 | +0,2 % | 110,502 → 109,214 | -1,2 % | 216,910 → 218,120 | 368,900 → 423,300 | +4,6 % | 3 |
| critical | rows-3-auto | 73,200 → 73,000 | +0,2 % | 101,300 → 101,900 | 139,700 → 139,800 | +0,1 % | 203,707 → 201,501 | -0,5 % | 262,703 → 247,733 | 606,900 → 862,100 | -10,9 % | 3 |
| critical | shape-256x256x256 | 84,300 → 83,700 | +0,1 % | 111,500 → 111,400 | 141,440 → 143,505 | +1,5 % | 205,704 → 205,600 | -1,3 % | 271,313 → 266,801 | 1830,500 → 5604,700 | +25,6 % | 4 |
| critical | shape-384x64x32 | 52,900 → 53,400 | +0,3 % | 74,200 → 74,800 | 89,705 → 90,605 | -0,1 % | 181,502 → 179,608 | -0,5 % | 219,900 → 230,704 | 2359,400 → 1400,600 | +9,8 % | 2 |
| critical | shape-512x64x32 | 56,100 → 56,800 | +0,0 % | 75,710 → 75,920 | 117,400 → 115,105 | -2,0 % | 190,610 → 188,802 | -0,9 % | 232,502 → 220,304 | 795,500 → 447,700 | -14,5 % | 1 |
| critical | fft-997-complex | 65,900 → 66,100 | -0,0 % | 81,410 → 81,700 | 91,905 → 91,500 | -0,4 % | 137,704 → 139,604 | +1,0 % | 229,200 → 226,602 | 1164,900 → 1098,200 | +0,4 % | 1 |
| critical | fft-1025-real | 60,200 → 60,200 | +0,0 % | 74,300 → 74,700 | 82,310 → 82,200 | -0,1 % | 125,119 → 124,406 | -0,8 % | 238,901 → 248,602 | 373,800 → 797,600 | -19,2 % | 1 |
| critical | fft-4096-complex | 67,700 → 68,100 | +0,3 % | 90,300 → 89,600 | 103,200 → 104,005 | +0,0 % | 187,701 → 186,110 | -0,3 % | 265,419 → 374,315 | 2995,900 → 1397,000 | +97,3 % | 3 |
| tails | shape-384x64x32 | 52,800 → 53,300 | +0,0 % | 75,700 → 75,800 | 92,500 → 92,900 | -0,7 % | 196,801 → 195,503 | -0,8 % | 249,903 → 255,506 | 1124,700 → 4024,200 | +5,1 % | 2 |
| tails | fft-997-complex | 64,700 → 65,600 | -0,8 % | 80,600 → 81,500 | 90,400 → 90,800 | -0,1 % | 136,204 → 132,004 | -3,1 % | 241,502 → 241,801 | 1446,300 → 428,900 | -63,6 % | 2 |
| tails | fft-1025-real | 58,800 → 59,200 | -0,1 % | 74,000 → 73,900 | 82,800 → 82,000 | +0,2 % | 117,300 → 117,802 | +0,4 % | 248,201 → 242,105 | 1678,200 → 2053,900 | -36,3 % | 3 |
| tails | fft-4096-complex | 66,200 → 66,600 | -0,4 % | 87,200 → 86,910 | 98,705 → 98,300 | -0,5 % | 144,502 → 132,103 | -2,5 % | 264,801 → 260,900 | 1361,800 → 1118,800 | -36,2 % | 1 |
| worker | repeat-large | 52,000 → 52,000 | +0,0 % | 74,000 → 72,000 | 85,050 → 81,000 | -3,6 % | 123,010 → 124,050 | +4,9 % | 585,698 → 648,619 | 2059,000 → 1954,000 | -1,4 % | 1 |
| worker | repeat-power | 49,000 → 48,000 | -1,7 % | 64,100 → 63,000 | 76,050 → 74,050 | -1,7 % | 103,000 → 109,040 | -3,9 % | 373,070 → 397,135 | 656,000 → 703,000 | +16,0 % | 1 |
| worker | repeat-singular | 51,000 → 50,000 | -1,7 % | 65,000 → 64,000 | 77,000 → 73,050 | -5,1 % | 118,070 → 120,000 | -3,1 % | 402,109 → 373,235 | 831,000 → 738,000 | +19,0 % | 0 |
| worker | variable-bands | 381,000 → 183,000 | -55,2 % | 452,100 → 250,000 | 487,000 → 274,050 | -47,5 % | 546,210 → 319,050 | -41,6 % | 1196,403 → 627,058 | 3106,000 → 6490,000 | -25,5 % | 0 |
| worker | variable-primefft | 155,000 → 153,000 | -2,5 % | 223,000 → 215,100 | 260,200 → 250,050 | -3,6 % | 342,010 → 316,090 | -12,7 % | 704,316 → 474,011 | 1190,000 → 746,000 | -35,8 % | 1 |
| worker | variable-columns055 | 336,000 → 175,000 | -45,8 % | 399,100 → 226,100 | 422,100 → 261,000 | -36,9 % | 488,020 → 370,000 | -29,5 % | 1604,382 → 651,707 | 4152,000 → 6787,000 | +10,5 % | 0 |

### linux-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 25,728 → 25,468 | -1,8 % | 34,321 → 35,403 | 37,207 → 37,778 | +0,0 % | 58,282 → 61,727 | -2,9 % | 247,526 → 229,678 | 1689,910 → 1239,387 | -47,0 % | 3 |
| critical | rows-3-auto | 43,575 → 47,241 | -0,5 % | 56,625 → 57,240 | 93,989 → 94,206 | +0,2 % | 133,714 → 134,615 | -0,1 % | 171,898 → 205,726 | 1201,769 → 936,373 | -47,7 % | 3 |
| critical | shape-256x256x256 | 58,247 → 55,124 | +2,5 % | 72,949 → 71,264 | 80,033 → 79,160 | +1,2 % | 183,283 → 185,051 | +2,4 % | 253,501 → 235,368 | 1350,376 → 2274,061 | +167,1 % | 3 |
| critical | shape-384x64x32 | 28,963 → 29,974 | -0,4 % | 41,335 → 42,635 | 44,899 → 48,208 | +0,1 % | 174,867 → 178,944 | +0,3 % | 216,048 → 203,661 | 680,040 → 480,919 | -55,8 % | 3 |
| critical | shape-512x64x32 | 30,355 → 32,538 | +0,6 % | 43,024 → 44,537 | 49,548 → 53,394 | +1,3 % | 165,250 → 164,470 | +0,5 % | 204,409 → 199,665 | 1897,351 → 2330,887 | -1,4 % | 3 |
| critical | fft-997-complex | 36,835 → 36,905 | +0,0 % | 47,941 → 48,263 | 50,104 → 50,425 | -0,0 % | 64,047 → 65,118 | +2,1 % | 209,600 → 195,707 | 2423,196 → 1070,220 | -55,2 % | 2 |
| critical | fft-1025-real | 32,529 → 33,610 | +1,2 % | 43,816 → 44,458 | 45,770 → 47,641 | +1,1 % | 62,186 → 62,774 | +2,3 % | 204,265 → 207,506 | 1086,976 → 2259,941 | -31,7 % | 5 |
| critical | fft-4096-complex | 48,828 → 47,661 | -2,4 % | 62,644 → 61,746 | 66,542 → 65,790 | -1,1 % | 113,743 → 82,515 | +1,6 % | 229,115 → 192,137 | 612,557 → 2496,362 | +140,5 % | 2 |
| tails | shape-384x64x32 | 30,986 → 32,089 | +0,1 % | 43,925 → 43,896 | 69,086 → 70,111 | -1,3 % | 194,398 → 195,157 | -0,5 % | 244,382 → 231,864 | 2683,184 → 2206,199 | +62,7 % | 2 |
| tails | fft-997-complex | 36,674 → 36,644 | -0,1 % | 48,172 → 48,822 | 50,566 → 51,326 | +0,6 % | 65,287 → 65,287 | +0,2 % | 242,558 → 246,032 | 2280,823 → 1233,647 | -63,1 % | 3 |
| tails | fft-1025-real | 34,080 → 35,344 | +0,2 % | 43,636 → 43,896 | 46,129 → 46,880 | +1,6 % | 59,309 → 61,071 | +1,1 % | 264,334 → 254,843 | 1092,141 → 1146,676 | +109,7 % | 3 |
| tails | fft-4096-complex | 48,282 → 47,812 | +0,7 % | 61,372 → 61,612 | 64,446 → 64,015 | +0,1 % | 106,910 → 104,896 | -0,9 % | 264,399 → 283,060 | 1947,227 → 1187,438 | -27,0 % | 3 |
| worker | repeat-large | 28,000 → 26,000 | -3,0 % | 35,000 → 34,000 | 42,050 → 42,000 | -2,5 % | 76,020 → 65,130 | -13,6 % | 633,886 → 589,014 | 3536,000 → 3637,000 | +0,8 % | 1 |
| worker | repeat-power | 29,000 → 26,000 | -10,3 % | 35,000 → 35,000 | 39,050 → 40,000 | -4,4 % | 66,030 → 67,000 | -13,6 % | 343,208 → 312,321 | 687,000 → 633,000 | -13,7 % | 1 |
| worker | repeat-singular | 26,000 → 25,000 | -3,4 % | 36,000 → 35,000 | 43,000 → 44,000 | -3,2 % | 80,020 → 78,050 | -3,7 % | 400,192 → 284,236 | 1009,000 → 662,000 | -11,0 % | 2 |
| worker | variable-bands | 227,000 → 124,000 | -46,8 % | 273,100 → 154,000 | 287,000 → 164,050 | -43,0 % | 358,110 → 212,090 | -36,6 % | 500,294 → 622,915 | 4993,000 → 9556,000 | +23,9 % | 0 |
| worker | variable-primefft | 126,000 → 117,000 | -6,2 % | 161,000 → 149,000 | 171,000 → 164,000 | -4,1 % | 227,050 → 215,030 | -3,1 % | 612,729 → 417,283 | 1896,000 → 700,000 | -53,9 % | 0 |
| worker | variable-columns055 | 132,000 → 109,000 | -21,6 % | 166,000 → 140,000 | 179,050 → 151,000 | -17,0 % | 232,210 → 206,040 | -10,1 % | 657,379 → 580,119 | 5510,000 → 2974,000 | -82,7 % | 0 |

### linux-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 47,181 → 47,514 | +0,7 % | 54,955 → 55,067 | 58,966 → 58,363 | +1,7 % | 79,711 → 78,379 | +2,5 % | 269,024 → 280,464 | 2334,609 → 2537,711 | +17,3 % | 4 |
| critical | rows-3-auto | 92,278 → 92,322 | +0,1 % | 110,677 → 110,901 | 181,137 → 183,077 | +0,3 % | 232,738 → 237,134 | +1,6 % | 304,659 → 290,904 | 1237,020 → 1737,459 | +9,2 % | 3 |
| critical | shape-256x256x256 | 119,496 → 119,995 | +0,4 % | 138,629 → 137,088 | 154,761 → 152,857 | -1,2 % | 259,376 → 259,392 | -0,5 % | 310,726 → 313,213 | 2566,659 → 3275,663 | +89,7 % | 2 |
| critical | shape-384x64x32 | 67,675 → 68,922 | +1,4 % | 79,518 → 80,565 | 86,828 → 87,773 | +0,3 % | 232,341 → 238,673 | -0,1 % | 273,044 → 267,612 | 923,230 → 1372,785 | +2,3 % | 4 |
| critical | shape-512x64x32 | 72,888 → 73,335 | +0,6 % | 84,816 → 85,131 | 93,487 → 96,387 | +0,3 % | 232,635 → 232,637 | -1,0 % | 261,840 → 260,538 | 615,273 → 443,100 | -1,7 % | 3 |
| critical | fft-997-complex | 83,599 → 83,475 | +0,1 % | 94,508 → 96,077 | 99,846 → 101,030 | +0,1 % | 119,263 → 116,720 | -2,1 % | 282,667 → 280,127 | 532,674 → 644,861 | -5,4 % | 3 |
| critical | fft-1025-real | 72,483 → 72,906 | +0,6 % | 81,668 → 84,177 | 88,101 → 89,708 | +0,9 % | 112,939 → 108,835 | -1,2 % | 271,555 → 275,564 | 636,133 → 3052,187 | +25,1 % | 3 |
| critical | fft-4096-complex | 94,651 → 77,203 | -17,7 % | 108,143 → 90,635 | 117,595 → 100,348 | -14,4 % | 139,361 → 119,738 | -14,1 % | 303,039 → 282,285 | 1770,009 → 1357,122 | -58,5 % | 0 |
| tails | shape-384x64x32 | 66,290 → 69,071 | -0,1 % | 80,467 → 81,595 | 88,943 → 91,723 | +0,8 % | 270,255 → 274,688 | +1,6 % | 318,862 → 320,757 | 1973,867 → 1247,032 | -16,2 % | 3 |
| tails | fft-997-complex | 83,314 → 84,771 | +0,7 % | 94,044 → 95,066 | 99,076 → 100,147 | +0,6 % | 114,085 → 113,268 | -0,8 % | 314,627 → 312,410 | 1316,217 → 797,305 | -39,4 % | 4 |
| tails | fft-1025-real | 71,843 → 73,042 | +0,6 % | 80,668 → 80,755 | 85,203 → 85,891 | +0,6 % | 98,593 → 99,607 | +1,0 % | 335,540 → 332,669 | 1150,952 → 1850,893 | -46,3 % | 5 |
| tails | fft-4096-complex | 93,651 → 78,594 | -17,4 % | 104,915 → 88,675 | 110,077 → 94,597 | -14,1 % | 123,077 → 107,203 | -13,2 % | 329,331 → 342,949 | 2033,209 → 1845,396 | -23,1 % | 0 |
| worker | repeat-large | 56,000 → 55,000 | -1,8 % | 67,000 → 65,000 | 75,000 → 72,050 | -2,7 % | 134,070 → 124,070 | -8,3 % | 673,291 → 655,078 | 1963,000 → 1891,000 | -1,6 % | 0 |
| worker | repeat-power | 55,000 → 55,000 | -1,8 % | 62,000 → 62,000 | 67,000 → 66,050 | -1,5 % | 120,160 → 99,020 | -15,7 % | 524,148 → 538,169 | 799,000 → 923,000 | +7,6 % | 1 |
| worker | repeat-singular | 55,000 → 54,000 | -1,8 % | 62,000 → 61,000 | 68,000 → 67,050 | -1,5 % | 129,060 → 119,050 | -7,3 % | 487,241 → 426,224 | 728,000 → 703,000 | -6,6 % | 1 |
| worker | variable-bands | 384,000 → 260,000 | -31,8 % | 438,000 → 298,100 | 457,050 → 319,000 | -30,7 % | 514,040 → 359,030 | -26,9 % | 858,937 → 529,003 | 5791,000 → 4971,000 | -84,0 % | 0 |
| worker | variable-primefft | 256,000 → 245,000 | -4,3 % | 297,000 → 281,000 | 314,000 → 299,050 | -5,2 % | 374,020 → 342,040 | -6,3 % | 570,084 → 572,407 | 1491,000 → 979,000 | -26,4 % | 0 |
| worker | variable-columns055 | 280,000 → 228,000 | -16,7 % | 319,000 → 270,000 | 330,050 → 288,050 | -12,7 % | 400,130 → 329,110 | -16,5 % | 870,050 → 616,251 | 8811,000 → 913,000 | -77,5 % | 0 |

### darwin-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 152,783 → 152,059 | -0,2 % | 202,918 → 203,786 | 231,868 → 225,369 | -1,9 % | 369,985 → 360,186 | -0,2 % | 959,358 → 817,744 | 30629,694 → 47053,826 | -14,2 % | 1 |
| critical | rows-3-auto | 231,220 → 232,838 | +0,7 % | 356,245 → 348,317 | 435,166 → 456,266 | +1,3 % | 1080,189 → 1016,702 | -5,9 % | 5541,566 → 6736,231 | 70850,167 → 105961,779 | -32,0 % | 3 |
| critical | shape-256x256x256 | 261,278 → 259,812 | -0,4 % | 379,171 → 373,656 | 463,535 → 447,914 | -2,4 % | 1309,680 → 1363,274 | +3,9 % | 6422,000 → 6788,650 | 108450,420 → 99397,073 | -28,0 % | 1 |
| critical | shape-384x64x32 | 194,094 → 196,037 | +1,0 % | 292,784 → 293,015 | 383,093 → 383,263 | +0,7 % | 668,982 → 677,235 | +1,2 % | 3036,755 → 3666,344 | 105553,548 → 125195,118 | +43,1 % | 4 |
| critical | shape-512x64x32 | 194,180 → 196,566 | +0,3 % | 316,945 → 320,787 | 413,515 → 422,129 | +0,8 % | 1071,306 → 1012,895 | +0,8 % | 4536,669 → 5215,151 | 39033,286 → 23084,187 | -40,9 % | 3 |
| critical | fft-997-complex | 195,929 → 196,501 | +0,3 % | 265,761 → 266,974 | 289,497 → 292,219 | +0,5 % | 445,003 → 444,891 | +1,3 % | 1385,903 → 1318,994 | 21229,389 → 16185,632 | +17,9 % | 4 |
| critical | fft-1025-real | 189,343 → 189,494 | +0,1 % | 264,966 → 266,310 | 297,770 → 297,543 | -1,4 % | 517,138 → 528,639 | -0,9 % | 2062,593 → 2365,538 | 29063,728 → 41427,571 | +55,7 % | 1 |
| critical | fft-4096-complex | 209,804 → 208,854 | -0,0 % | 307,490 → 307,217 | 386,754 → 382,759 | -1,0 % | 715,535 → 783,630 | -4,7 % | 4055,623 → 3979,085 | 30239,612 → 90007,335 | -22,8 % | 2 |
| tails | shape-384x64x32 | 169,184 → 170,441 | +0,5 % | 292,226 → 291,265 | 378,603 → 376,035 | +0,0 % | 788,841 → 907,485 | +6,3 % | 4664,660 → 3984,246 | 130149,794 → 198419,595 | +60,6 % | 3 |
| tails | fft-997-complex | 162,502 → 161,823 | +0,3 % | 240,646 → 240,825 | 273,413 → 275,609 | +0,5 % | 441,264 → 470,836 | -0,4 % | 1138,660 → 1558,976 | 125168,616 → 201862,804 | +50,5 % | 4 |
| tails | fft-1025-real | 154,181 → 154,131 | +0,2 % | 237,070 → 237,010 | 268,135 → 267,724 | +0,1 % | 345,859 → 352,765 | -0,2 % | 727,535 → 779,050 | 35606,951 → 38734,233 | -43,4 % | 3 |
| tails | fft-4096-complex | 178,543 → 181,155 | +0,9 % | 293,201 → 298,365 | 340,713 → 348,826 | +1,2 % | 635,730 → 626,356 | -1,5 % | 2613,676 → 2560,622 | 244414,161 → 125559,823 | -48,5 % | 4 |
| worker | repeat-large | 164,000 → 161,000 | -1,0 % | 216,100 → 213,000 | 248,050 → 236,000 | -1,0 % | 353,010 → 357,010 | -0,7 % | 968,539 → 1088,954 | 8523,000 → 7037,000 | -27,1 % | 1 |
| worker | repeat-power | 171,000 → 169,000 | -0,7 % | 230,000 → 227,000 | 249,000 → 244,050 | -1,7 % | 384,070 → 334,000 | -8,5 % | 863,415 → 774,247 | 3883,000 → 5593,000 | +11,2 % | 1 |
| worker | repeat-singular | 167,000 → 166,000 | +0,0 % | 215,000 → 216,000 | 233,050 → 234,000 | +0,0 % | 295,030 → 293,010 | -0,7 % | 674,044 → 718,025 | 5557,000 → 1734,000 | -4,9 % | 2 |
| worker | variable-bands | 641,000 → 530,000 | -17,9 % | 825,000 → 695,100 | 917,100 → 763,150 | -16,8 % | 1165,050 → 997,690 | -20,4 % | 2617,911 → 1528,458 | 30212,000 → 207553,000 | -25,7 % | 0 |
| worker | variable-primefft | 402,000 → 393,000 | -2,3 % | 503,100 → 514,400 | 572,050 → 563,200 | -0,9 % | 751,030 → 657,020 | +3,6 % | 2496,162 → 1468,902 | 17497,000 → 7652,000 | -9,7 % | 2 |
| worker | variable-columns055 | 540,000 → 466,000 | -14,9 % | 689,500 → 587,200 | 838,150 → 707,250 | -16,1 % | 1730,130 → 1623,210 | -22,1 % | 5336,035 → 3776,663 | 10405,000 → 7744,000 | -25,6 % | 0 |

### darwin-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 27,209 → 27,625 | +0,9 % | 46,546 → 46,959 | 57,302 → 59,166 | +2,2 % | 127,461 → 125,926 | -1,1 % | 355,794 → 277,332 | 1757,166 → 10285,291 | +192,4 % | 4 |
| critical | rows-3-auto | 55,625 → 56,459 | +0,9 % | 93,216 → 97,004 | 146,004 → 149,048 | -2,6 % | 210,590 → 237,762 | -0,5 % | 405,557 → 480,674 | 7363,750 → 24566,166 | +61,4 % | 2 |
| critical | shape-256x256x256 | 106,834 → 108,291 | +0,9 % | 222,963 → 226,674 | 272,919 → 275,343 | +0,9 % | 437,931 → 433,949 | -0,9 % | 1033,835 → 1162,459 | 9392,667 → 28932,750 | -39,5 % | 4 |
| critical | shape-384x64x32 | 51,145 → 51,834 | +1,0 % | 129,208 → 129,841 | 163,438 → 163,340 | -0,1 % | 311,246 → 306,759 | -1,4 % | 728,098 → 1108,645 | 4880,250 → 12454,333 | -13,8 % | 2 |
| critical | shape-512x64x32 | 59,105 → 60,125 | +0,0 % | 134,174 → 137,846 | 165,635 → 166,613 | +0,9 % | 327,713 → 332,462 | -1,9 % | 513,645 → 630,410 | 6246,625 → 2826,209 | -30,5 % | 4 |
| critical | fft-997-complex | 60,167 → 60,334 | +0,1 % | 107,792 → 109,879 | 157,002 → 154,929 | -0,0 % | 219,986 → 210,253 | -2,0 % | 455,007 → 373,207 | 11578,709 → 6605,250 | +43,4 % | 2 |
| critical | fft-1025-real | 61,917 → 62,125 | +0,2 % | 112,050 → 111,958 | 158,460 → 155,894 | -2,5 % | 231,352 → 229,643 | -1,2 % | 774,940 → 393,594 | 4020,000 → 18159,041 | -14,7 % | 2 |
| critical | fft-4096-complex | 68,417 → 60,355 | -11,8 % | 158,458 → 114,549 | 184,754 → 136,877 | -20,3 % | 300,274 → 171,843 | -26,0 % | 633,219 → 369,622 | 18123,583 → 110312,000 | +82,8 % | 0 |
| tails | shape-384x64x32 | 41,417 → 41,209 | +0,1 % | 87,625 → 89,671 | 127,258 → 127,794 | +0,2 % | 182,004 → 183,258 | +0,7 % | 371,555 → 421,721 | 33821,208 → 17607,292 | -1,6 % | 4 |
| tails | fft-997-complex | 57,500 → 57,833 | +0,1 % | 76,629 → 75,708 | 113,919 → 110,841 | -0,8 % | 201,172 → 201,178 | +4,3 % | 367,503 → 418,962 | 24138,125 → 8525,083 | -20,5 % | 1 |
| tails | fft-1025-real | 60,666 → 60,750 | +0,2 % | 91,379 → 90,417 | 145,338 → 142,971 | +0,1 % | 238,917 → 231,211 | -2,2 % | 670,323 → 535,651 | 42640,083 → 16293,541 | -29,8 % | 3 |
| tails | fft-4096-complex | 68,000 → 60,375 | -11,6 % | 160,833 → 119,916 | 189,918 → 146,127 | -20,1 % | 303,047 → 221,002 | -14,9 % | 735,256 → 558,013 | 27498,166 → 25875,667 | -20,5 % | 0 |
| worker | repeat-large | 31,000 → 31,000 | +0,0 % | 80,100 → 82,100 | 96,000 → 97,000 | -2,0 % | 174,780 → 161,210 | -0,9 % | 926,656 → 1011,451 | 1659,000 → 1847,000 | +1,6 % | 2 |
| worker | repeat-power | 30,000 → 29,000 | -3,3 % | 85,000 → 80,100 | 97,050 → 90,050 | -7,4 % | 177,030 → 130,040 | -2,0 % | 436,398 → 362,244 | 1445,000 → 4874,000 | -22,8 % | 1 |
| worker | repeat-singular | 28,000 → 28,000 | +0,0 % | 73,000 → 71,000 | 96,000 → 93,000 | -1,4 % | 126,050 → 127,020 | +1,7 % | 390,087 → 296,219 | 1192,000 → 1719,000 | -8,0 % | 0 |
| worker | variable-bands | 191,000 → 159,000 | -16,8 % | 381,100 → 319,000 | 454,100 → 369,000 | -18,7 % | 570,130 → 492,090 | -14,7 % | 1623,429 → 1387,325 | 8046,000 → 4352,000 | -11,7 % | 0 |
| worker | variable-primefft | 170,000 → 169,000 | -2,6 % | 387,200 → 378,000 | 439,250 → 433,250 | -1,4 % | 638,190 → 806,250 | -4,2 % | 1773,536 → 2453,385 | 5306,000 → 10212,000 | +0,1 % | 2 |
| worker | variable-columns055 | 166,000 → 145,000 | -16,0 % | 352,100 → 277,100 | 402,500 → 334,500 | -18,1 % | 535,180 → 454,170 | -15,1 % | 1180,201 → 713,161 | 7597,000 → 1727,000 | -76,6 % | 0 |
