# MATLAB Free 0.66.0 R3 · performances face à la R2

[Rapport interactif hors ligne](performances-066-r3.html) · [Données](benchmark-066-r3.json) · [Livraison](version-066-r3.md) · [Historique R2](performances-066.md)

Le recalcul du produit 256³ avec une seule ligne modifiée réduit le P95 sur les six éditions, de 23,5 % à 53,2 %. Sur Apple M1 virtualisé, les écarts appariés atteignent −33,2 % au P50, −30,0 % au P95 et −28,1 % au P99. Le P95 baisse aussi de 11,5 % pour trois lignes modifiées et de 2,7 % pour le 384 × 64 × 32 sur 20 000 appels. Sur ce dernier cas, la série de 5 000 appels conserve un P99 à +6,8 %.

Sur les 108 séries suivies, 83 P95 baissent, 3 sont stables et 22 augmentent. Le worker Windows qui reconstruit deux matrices 128 × 128 avant les écritures reste à +5,8 % au P95. Le gain obtenu avec les opérandes conservés en session ne s’applique donc pas à tous les scripts.

Sur 20 000 appels, 17 des 18 P95 FFT baissent, parfois de moins de 0,1 %. L’exception est la FFT complexe de 997 points en WebAssembly (+0,6 %). Sur Apple Silicon, la FFT complexe de 4 096 points est proche de l’équilibre sur la série longue (−0,06 % au P95, +0,03 % au P99). Sur 5 000 appels, son P95 monte de 5,2 % et son P99 de 16,9 %. Quatre paires sur cinq y sont défavorables au P95. Les variations individuelles du P95 sont +57,1 %, +5,2 %, −5,2 %, +1,5 % et +7,5 %. Le changement de position du scénario ne suffit pas à expliquer ces écarts. La réduction des allocations ne garantit pas une réduction de toutes les latences.

Dans VS Code sur Windows, le délai jusqu’au premier rappel d’animation pour les rotations liées baisse au P95 de 5,0 % en natif et de 2,0 % en portable. En Chromium isolé, les variations respectives sont −1,9 % et −2,5 %. Pour la sortie texte native, le P95 baisse de 4,7 % mais le P99 monte de 2,9 %. La médiane des trois maxima passe de 84,5 à 338,7 ms. Le plus grand pic observé sur ce parcours atteint 360,1 ms en R2 et 352,2 ms en R3. La charge CPU médiane des profils natifs de commande se situe entre 75,9 % et 96,9 %. Ces résultats ne permettent pas d’attribuer les pics à un unique composant.

## Mesures appariées

Le signe moins indique un temps plus court. Les matrices utilisent la mise à jour d’une ligne, sauf la colonne de trois lignes. Il s’agit du recalcul incrémental en session. Une multiplication complète à froid ne bénéficie pas du panneau réutilisé. C désigne un signal complexe et R un signal réel.

### P95

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | -10,6 % | -17,3 % | -53,2 % | -5,4 % | -5,1 % | +0,6 % | -0,0 % | -1,8 % | +1,6 % |
| win32-x64 | -5,6 % | -4,6 % | -44,3 % | -6,6 % | -1,7 % | -0,9 % | -1,4 % | -2,7 % | +0,0 % |
| linux-x64 | -2,7 % | -1,3 % | -33,9 % | -4,5 % | -2,7 % | -1,0 % | -0,1 % | -4,1 % | -3,5 % |
| linux-arm64 | -1,1 % | -0,5 % | -28,1 % | -7,5 % | +0,5 % | -1,0 % | -1,2 % | -1,5 % | -1,0 % |
| darwin-x64 | -5,0 % | -6,7 % | -23,5 % | -2,6 % | -3,4 % | -1,4 % | -1,3 % | -3,7 % | -0,0 % |
| darwin-arm64 | -5,7 % | -11,5 % | -30,0 % | -2,7 % | -1,5 % | -0,7 % | -1,0 % | -0,1 % | -1,3 % |

### P50

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | -4,2 % | -13,2 % | -53,9 % | -4,8 % | -5,6 % | +0,0 % | +0,6 % | -2,1 % | +0,0 % |
| win32-x64 | -5,8 % | -12,1 % | -38,6 % | -7,1 % | -8,8 % | +0,2 % | -1,5 % | -2,2 % | -2,5 % |
| linux-x64 | -3,9 % | -9,5 % | -37,7 % | -5,2 % | -10,5 % | -0,8 % | -0,5 % | -0,3 % | -1,6 % |
| linux-arm64 | -0,3 % | -10,1 % | -32,3 % | -2,6 % | -1,1 % | +1,0 % | +0,6 % | -0,0 % | -2,2 % |
| darwin-x64 | -3,6 % | -10,9 % | -28,9 % | -6,0 % | -5,4 % | -2,1 % | -2,2 % | -2,4 % | -2,7 % |
| darwin-arm64 | -14,9 % | -9,6 % | -33,2 % | -2,9 % | -2,4 % | -0,9 % | -0,8 % | -0,9 % | -1,9 % |

### P99

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | -1,9 % | -14,1 % | -51,5 % | -3,8 % | -8,1 % | -0,7 % | +0,0 % | -0,7 % | +8,6 % |
| win32-x64 | -5,0 % | -3,7 % | -22,1 % | -0,4 % | -1,0 % | -2,8 % | -1,1 % | -4,1 % | +1,2 % |
| linux-x64 | -3,8 % | -1,9 % | -8,0 % | -0,1 % | +1,3 % | -2,4 % | +0,7 % | -3,7 % | -5,8 % |
| linux-arm64 | +5,5 % | +1,2 % | -1,3 % | -0,6 % | +0,1 % | +0,3 % | -0,2 % | -3,1 % | -5,2 % |
| darwin-x64 | -8,4 % | -4,3 % | -15,8 % | -7,9 % | +5,3 % | -1,8 % | -2,4 % | +3,1 % | -5,7 % |
| darwin-arm64 | -6,8 % | -2,0 % | -28,1 % | -3,8 % | +0,5 % | -2,9 % | -2,6 % | +0,0 % | -0,2 % |

### Toutes les hausses au P95 du périmètre suivi

| Série | Cas | En baisse | À égalité | En hausse |
| --- | ---: | ---: | ---: | ---: |
| 0.65 R3 → 0.66 R2 P50 | 108 | 57 | 15 | 36 |
| 0.65 R3 → 0.66 R2 P95 | 108 | 62 | 5 | 41 |
| 0.65 R3 → 0.66 R2 P99 | 108 | 66 | 0 | 42 |
| 0.66 R2 → 0.66 R3 P50 | 108 | 81 | 15 | 12 |
| 0.66 R2 → 0.66 R3 P95 | 108 | 83 | 3 | 22 |
| 0.66 R2 → 0.66 R3 P99 | 108 | 73 | 1 | 34 |

Ce décompte conserve les séries de 5 000 et 20 000 appels, y compris les scénarios communs, et les workers de 1 000 appels. Les deux évolutions n’ont pas le même témoin ni les mêmes machines. Elles ne s’additionnent pas. Les autres séries, y compris les mesures courtes et les profils instrumentés, sont consultables dans le rapport interactif. Les différences ne sont pas filtrées par un seuil de bruit arbitraire.

| Cible | Série | Scénario | Δ P50 | Δ P95 | Δ P99 | P95 en hausse sur 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| win32-x64 | worker | variable-bands | +6,3 % | +5,8 % | +4,4 % | 5 |
| darwin-arm64 | critical | fft-4096-complex | -0,5 % | +5,2 % | +16,9 % | 4 |
| linux-x64 | worker | repeat-singular | +0,0 % | +3,4 % | -6,7 % | 3 |
| win32-x64 | worker | variable-columns055 | +7,0 % | +3,0 % | +4,4 % | 5 |
| linux-arm64 | worker | repeat-singular | +0,0 % | +2,9 % | -8,1 % | 5 |
| win32-x64 | worker | repeat-singular | +0,0 % | +2,4 % | -0,8 % | 4 |
| wasm | worker | repeat-large | +0,0 % | +2,3 % | +4,8 % | 3 |
| darwin-x64 | worker | repeat-singular | +0,8 % | +2,2 % | -1,7 % | 4 |
| wasm | worker | repeat-power | +0,0 % | +2,0 % | -0,1 % | 3 |
| wasm | critical | fft-997-complex | +2,5 % | +1,8 % | +0,1 % | 3 |
| wasm | worker | variable-primefft | +0,0 % | +1,6 % | +8,6 % | 3 |
| wasm | critical | fft-4096-complex | -0,9 % | +1,4 % | +0,5 % | 3 |
| wasm | worker | repeat-singular | +0,0 % | +1,1 % | +5,0 % | 3 |
| wasm | critical | fft-1025-real | +1,3 % | +1,1 % | +1,7 % | 4 |
| linux-arm64 | worker | variable-bands | -3,3 % | +0,6 % | -1,5 % | 3 |
| wasm | tails | fft-997-complex | +0,0 % | +0,6 % | -0,7 % | 3 |
| linux-arm64 | critical | shape-512x64x32 | -1,1 % | +0,5 % | +0,1 % | 3 |
| darwin-x64 | critical | fft-1025-real | -2,0 % | +0,3 % | -5,9 % | 3 |
| linux-arm64 | critical | fft-4096-complex | +1,5 % | +0,1 % | +2,8 % | 3 |
| win32-x64 | worker | variable-primefft | -2,5 % | +0,0 % | +1,2 % | 3 |
| darwin-x64 | worker | repeat-large | -1,9 % | +0,0 % | +5,0 % | 3 |
| darwin-arm64 | worker | variable-bands | -2,2 % | +0,0 % | -1,5 % | 3 |

## Conditions de mesure

- Les cinq campagnes [52569010818](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52569010818) · [52569018419](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52569018419) · [52569025791](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52569025791) · [52569033247](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52569033247) · [52569040865](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52569040865) utilisent les paquets issus des builds R2 [52516826521](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826521) et R3 [52556460662](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52556460662). Les deux extensions portent le numéro 0.66.0. Les contrôles portent sur les empreintes des moteurs et des workers, l’architecture, la version de Node et l’identité du moteur interrogé. Les séries Windows portent aussi le portable.
- Les mesures couvrent les 29 et 30 décembre 2026. Le dernier passage Apple Silicon de la troisième campagne a démarré le 30 après plusieurs files d’attente sans runner et une interruption locale de connexion. Sur chaque hôte, les deux versions sont mesurées ensemble. Les campagnes 2 et 4 inversent les scénarios directs. Pour chaque série, on interpole les percentiles puis on prend la médiane des cinq écarts relatifs appariés. Les durées présentées sont les médianes des percentiles, sauf le maximum absolu des cinq séries. La variation de max est la médiane des variations de maximum. Ces écarts peuvent différer du rapport des deux nombres affichés.
- Node 24.24.0, cinq tours de chauffe puis 120 mesures pour full, 500 puis 5 000 pour critical et 500 puis 20 000 pour tails. Le 384 × 64 × 32 et les trois FFT de la synthèse utilisent tails. La suite current reprend full sous Node 26.15.1. Les commandes comprennent le traitement de session et le transport natif applicable. Les durées du worker incluent son aller-retour, 1 000 mesures, ou 300 en profil instrumenté. Les percentiles des étapes ne s’additionnent pas.
- Les trames MFM1 sont comparées hors chronométrage. Une seconde vérification porte sur 2 749 réponses matricielles et 8 785 coefficients par cible et par campagne face aux références MATLAB. Les 180 fichiers de mesures et de vérifications sont conservés dans measurements.zip. Le banc de performances ne mesure pas toute l’interface et ne sépare pas à lui seul les instructions arithmétiques de la FFT.

## Réduction des allocations

Les sources Rust de 00662fed et de 71ed8a3 (identiques à d39ad43 pour le moteur) sont compilées localement avec le profil de développement Rust Windows. Sur 64 changements successifs d’une entrée, les 16 premiers servent à l’échauffement. Le tableau donne la médiane des 48 suivants, séparément pour la commande et la lecture. Les 320 trames MFM1 concaténées sont identiques octet pour octet. Les octets demandés à l’allocateur diffèrent de la mémoire résidente. Les espaces conservés par la session restent en mémoire et ne sont pas comptés comme de nouvelles allocations.

| Taille | Commande, appels | Octets demandés | Lecture, appels | Octets demandés |
| --- | ---: | ---: | ---: | ---: |
| 32 | 21 → 10 | 16934 → 1886 | 1 → 0 | 8272 → 0 |
| 256 | 24 → 10 | 576086 → 1886 | 1 → 0 | 524368 → 0 |
| 997 | 17 → 11 | 2925 → 2341 | 1 → 0 | 16032 → 0 |
| 1025 | 19 → 11 | 2957 → 2341 | 1 → 0 | 16480 → 0 |
| 4096 | 19 → 11 | 2957 → 2341 | 1 → 0 | 65616 → 0 |

## Rotations et mise à jour de la figure

Le premier geste, la liaison et le premier geste synchronisé sont chronométrés séparément des 120 rotations suivantes. La sonde contrôle l’empreinte du script chargé, la synchronisation des angles et la modification des pixels des deux surfaces. Sous Windows, trois paires de profils VS Code par moteur utilisent le rendu logiciel. Les cinq paires dans Chromium isolé utilisent le script extrait, un ou deux canevas, et 36 mesures à chaud par opération. Les deux parcours ont des conditions de rendu différentes. Le rappel d’animation estime un délai logiciel, sans garantir le moment où la dalle présente les pixels.

### Délai au premier rappel en millisecondes

| Application | Mode | Opération | n | P50 | Δ | P95 | Δ | P99 | Δ | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| VS Code | native | Premier geste solo | 1 | 10,700 → 9,900 | +23,8 % | 10,700 → 9,900 | +23,8 % | 10,700 → 9,900 | +23,8 % | 12,100 → 16,600 |
| VS Code | native | Liaison | 1 | 12,000 → 8,800 | -30,2 % | 12,000 → 8,800 | -30,2 % | 12,000 → 8,800 | -30,2 % | 12,600 → 9,700 |
| VS Code | native | Premier geste lié | 1 | 11,500 → 12,500 | +8,7 % | 11,500 → 12,500 | +8,7 % | 11,500 → 12,500 | +8,7 % | 12,100 → 21,400 |
| VS Code | native | Rotation liée | 120 | 10,400 → 9,800 | -4,8 % | 16,210 → 15,310 | -5,0 % | 19,377 → 16,267 | -16,4 % | 22,700 → 23,200 |
| VS Code | wasm | Premier geste solo | 1 | 10,300 → 9,600 | +2,2 % | 10,300 → 9,600 | +2,2 % | 10,300 → 9,600 | +2,2 % | 11,000 → 11,200 |
| VS Code | wasm | Liaison | 1 | 12,400 → 10,100 | -20,2 % | 12,400 → 10,100 | -20,2 % | 12,400 → 10,100 | -20,2 % | 13,300 → 19,200 |
| VS Code | wasm | Premier geste lié | 1 | 11,100 → 13,000 | +9,9 % | 11,100 → 13,000 | +9,9 % | 11,100 → 13,000 | +9,9 % | 20,200 → 16,500 |
| VS Code | wasm | Rotation liée | 120 | 10,000 → 9,800 | -2,0 % | 16,400 → 16,000 | -2,0 % | 17,205 → 17,424 | -0,8 % | 21,500 → 20,800 |
| Chromium | wasm | Ouverture · 1 | 1 | 42,100 → 43,600 | -2,3 % | 42,100 → 43,600 | -2,3 % | 42,100 → 43,600 | -2,3 % | 59,600 → 51,300 |
| Chromium | wasm | Premier geste · 1 | 1 | 19,000 → 18,900 | -4,9 % | 19,000 → 18,900 | -4,9 % | 19,000 → 18,900 | -4,9 % | 21,100 → 19,400 |
| Chromium | wasm | Rotation · 1 | 36 | 18,300 → 17,800 | -2,7 % | 19,625 → 19,100 | -3,0 % | 19,795 → 19,300 | -2,5 % | 20,400 → 19,500 |
| Chromium | wasm | Identique · 1 | 36 | 16,750 → 16,650 | +0,3 % | 17,850 → 17,750 | +1,0 % | 18,000 → 17,965 | +0,4 % | 18,200 → 18,100 |
| Chromium | wasm | Modification · 1 | 36 | 16,500 → 16,650 | +0,9 % | 17,675 → 17,650 | +0,0 % | 17,930 → 17,995 | -0,4 % | 18,100 → 18,100 |
| Chromium | wasm | Création · 1 | 36 | 16,600 → 16,600 | -0,3 % | 17,900 → 17,925 | +0,4 % | 18,030 → 18,065 | +0,1 % | 18,200 → 18,100 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 16,600 → 16,650 | +0,6 % | 17,900 → 17,900 | +0,1 % | 17,965 → 18,065 | +0,6 % | 18,000 → 18,200 |
| Chromium | wasm | Ouverture · 2 | 1 | 52,000 → 52,000 | +4,9 % | 52,000 → 52,000 | +4,9 % | 52,000 → 52,000 | +4,9 % | 59,000 → 75,500 |
| Chromium | wasm | Premier geste · 2 | 1 | 21,600 → 19,900 | -8,6 % | 21,600 → 19,900 | -8,6 % | 21,600 → 19,900 | -8,6 % | 22,100 → 20,600 |
| Chromium | wasm | Rotation · 2 | 36 | 19,500 → 19,000 | -2,6 % | 20,775 → 20,475 | -2,5 % | 21,290 → 20,895 | -2,7 % | 23,200 → 21,700 |
| Chromium | wasm | Identique · 2 | 36 | 16,550 → 16,700 | +0,9 % | 17,825 → 17,750 | -0,6 % | 18,030 → 17,965 | -0,6 % | 18,200 → 18,200 |
| Chromium | wasm | Modification · 2 | 36 | 16,900 → 16,600 | -1,2 % | 17,900 → 17,650 | -1,4 % | 17,965 → 17,995 | -0,2 % | 18,200 → 18,100 |
| Chromium | wasm | Création · 2 | 36 | 16,700 → 16,600 | +1,2 % | 17,925 → 17,725 | -1,1 % | 18,000 → 17,960 | -0,2 % | 18,300 → 18,100 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 16,550 → 16,700 | +0,6 % | 18,000 → 17,725 | -1,0 % | 18,945 → 18,065 | -3,7 % | 33,900 → 29,500 |
| Chromium | native | Ouverture · 1 | 1 | 43,800 → 45,300 | +9,4 % | 43,800 → 45,300 | +9,4 % | 43,800 → 45,300 | +9,4 % | 95,400 → 53,800 |
| Chromium | native | Premier geste · 1 | 1 | 18,900 → 18,300 | -7,4 % | 18,900 → 18,300 | -7,4 % | 18,900 → 18,300 | -7,4 % | 21,800 → 19,900 |
| Chromium | native | Rotation · 1 | 36 | 18,400 → 17,850 | -3,0 % | 19,475 → 19,150 | -1,7 % | 19,825 → 19,630 | -1,3 % | 20,600 → 20,000 |
| Chromium | native | Identique · 1 | 36 | 16,450 → 16,550 | +0,0 % | 17,825 → 17,600 | -1,1 % | 18,000 → 17,865 | -1,4 % | 18,300 → 18,100 |
| Chromium | native | Modification · 1 | 36 | 16,750 → 16,650 | +0,3 % | 17,825 → 17,925 | +0,4 % | 17,965 → 18,030 | +0,4 % | 18,000 → 18,100 |
| Chromium | native | Création · 1 | 36 | 16,700 → 16,600 | -1,2 % | 18,000 → 17,700 | -1,7 % | 18,065 → 17,965 | -0,4 % | 18,200 → 18,100 |
| Chromium | native | Nouvelle grille · 1 | 36 | 16,700 → 16,400 | -1,8 % | 18,000 → 17,925 | -0,0 % | 18,000 → 18,065 | +0,4 % | 18,100 → 18,500 |
| Chromium | native | Ouverture · 2 | 1 | 51,100 → 60,000 | +15,3 % | 51,100 → 60,000 | +15,3 % | 51,100 → 60,000 | +15,3 % | 99,300 → 65,100 |
| Chromium | native | Premier geste · 2 | 1 | 19,500 → 20,300 | +4,1 % | 19,500 → 20,300 | +4,1 % | 19,500 → 20,300 | +4,1 % | 20,800 → 20,700 |
| Chromium | native | Rotation · 2 | 36 | 19,500 → 19,000 | -2,6 % | 20,850 → 20,325 | -1,9 % | 21,860 → 20,730 | -5,2 % | 23,000 → 21,200 |
| Chromium | native | Identique · 2 | 36 | 16,650 → 16,600 | -0,6 % | 17,950 → 17,900 | -0,3 % | 18,065 → 18,030 | -0,6 % | 18,200 → 18,200 |
| Chromium | native | Modification · 2 | 36 | 16,900 → 16,850 | +0,0 % | 17,925 → 17,850 | +0,0 % | 18,000 → 18,130 | +0,8 % | 18,100 → 18,500 |
| Chromium | native | Création · 2 | 36 | 16,800 → 16,500 | -0,6 % | 17,825 → 18,000 | +1,0 % | 18,065 → 18,000 | +0,2 % | 18,400 → 18,600 |
| Chromium | native | Nouvelle grille · 2 | 36 | 16,850 → 16,750 | +0,6 % | 18,000 → 18,025 | +0,0 % | 21,965 → 18,425 | -17,3 % | 34,000 → 33,200 |

### Durée synchrone en millisecondes

| Application | Mode | Opération | n | P50 | Δ | P95 | Δ | P99 | Δ | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| VS Code | native | Premier geste solo | 1 | 0,800 → 0,800 | +0,0 % | 0,800 → 0,800 | +0,0 % | 0,800 → 0,800 | +0,0 % | 1,000 → 0,900 |
| VS Code | native | Liaison | 1 | 0,400 → 0,500 | +25,0 % | 0,400 → 0,500 | +25,0 % | 0,400 → 0,500 | +25,0 % | 0,400 → 0,500 |
| VS Code | native | Premier geste lié | 1 | 0,200 → 0,300 | +50,0 % | 0,200 → 0,300 | +50,0 % | 0,200 → 0,300 | +50,0 % | 0,400 → 0,400 |
| VS Code | native | Rotation liée | 120 | 0,200 → 0,200 | +0,0 % | 0,300 → 0,300 | -0,0 % | 0,400 → 0,400 | +0,0 % | 0,900 → 0,600 |
| VS Code | wasm | Premier geste solo | 1 | 0,700 → 0,700 | +16,7 % | 0,700 → 0,700 | +16,7 % | 0,700 → 0,700 | +16,7 % | 0,800 → 0,900 |
| VS Code | wasm | Liaison | 1 | 0,400 → 0,400 | +25,0 % | 0,400 → 0,400 | +25,0 % | 0,400 → 0,400 | +25,0 % | 0,500 → 0,500 |
| VS Code | wasm | Premier geste lié | 1 | 0,200 → 0,300 | -0,0 % | 0,200 → 0,300 | -0,0 % | 0,200 → 0,300 | -0,0 % | 0,400 → 0,500 |
| VS Code | wasm | Rotation liée | 120 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,300 → 0,381 | +0,0 % | 0,400 → 0,600 |
| Chromium | wasm | Ouverture · 1 | 1 | 35,600 → 37,400 | -4,2 % | 35,600 → 37,400 | -4,2 % | 35,600 → 37,400 | -4,2 % | 50,100 → 43,400 |
| Chromium | wasm | Premier geste · 1 | 1 | 0,300 → 0,400 | +33,3 % | 0,300 → 0,400 | +33,3 % | 0,300 → 0,400 | +33,3 % | 0,400 → 0,700 |
| Chromium | wasm | Rotation · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | -0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 |
| Chromium | wasm | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,200 | +0,0 % | 0,495 → 0,460 | -26,4 % | 0,900 → 0,600 |
| Chromium | wasm | Modification · 1 | 36 | 1,050 → 1,000 | +0,0 % | 1,775 → 1,825 | +6,4 % | 2,960 → 2,850 | -0,6 % | 4,700 → 4,900 |
| Chromium | wasm | Création · 1 | 36 | 0,200 → 0,200 | +0,0 % | 0,300 → 0,300 | -0,0 % | 1,115 → 1,275 | -3,1 % | 1,900 → 2,600 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 1,200 → 1,200 | +0,0 % | 1,800 → 1,675 | -6,9 % | 1,865 → 1,965 | +5,4 % | 2,100 → 2,300 |
| Chromium | wasm | Ouverture · 2 | 1 | 42,600 → 41,800 | +5,2 % | 42,600 → 41,800 | +5,2 % | 42,600 → 41,800 | +5,2 % | 48,400 → 60,900 |
| Chromium | wasm | Premier geste · 2 | 1 | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,400 → 0,400 |
| Chromium | wasm | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,265 → 0,200 | -0,0 % | 0,300 → 0,300 |
| Chromium | wasm | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,200 | -11,1 % | 0,590 → 0,525 | -10,4 % | 1,000 → 1,300 |
| Chromium | wasm | Modification · 2 | 36 | 1,000 → 1,000 | +0,0 % | 1,575 → 1,500 | -12,7 % | 2,060 → 2,770 | +6,9 % | 3,200 → 3,500 |
| Chromium | wasm | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,325 → 0,325 | +0,0 % | 1,085 → 1,050 | -6,8 % | 2,700 → 2,000 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 1,200 → 1,200 | +0,0 % | 2,025 → 1,850 | -6,8 % | 6,650 → 5,640 | -2,5 % | 9,400 → 15,500 |
| Chromium | native | Ouverture · 1 | 1 | 37,400 → 39,200 | +4,8 % | 37,400 → 39,200 | +4,8 % | 37,400 → 39,200 | +4,8 % | 83,400 → 45,100 |
| Chromium | native | Premier geste · 1 | 1 | 0,300 → 0,400 | -0,0 % | 0,300 → 0,400 | -0,0 % | 0,300 → 0,400 | -0,0 % | 0,700 → 0,400 |
| Chromium | native | Rotation · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,400 → 0,500 |
| Chromium | native | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,200 | -25,0 % | 0,495 → 0,625 | +0,0 % | 1,000 → 1,200 |
| Chromium | native | Modification · 1 | 36 | 1,100 → 1,150 | +4,5 % | 1,900 → 1,800 | -5,3 % | 3,005 → 2,840 | -5,5 % | 5,900 → 4,600 |
| Chromium | native | Création · 1 | 36 | 0,200 → 0,200 | +0,0 % | 0,325 → 0,325 | +0,0 % | 1,180 → 1,180 | -6,4 % | 2,700 → 1,800 |
| Chromium | native | Nouvelle grille · 1 | 36 | 1,200 → 1,200 | +0,0 % | 1,800 → 1,825 | +7,8 % | 1,865 → 2,030 | +12,0 % | 2,900 → 2,700 |
| Chromium | native | Ouverture · 2 | 1 | 41,700 → 49,000 | +14,0 % | 41,700 → 49,000 | +14,0 % | 41,700 → 49,000 | +14,0 % | 83,400 → 53,100 |
| Chromium | native | Premier geste · 2 | 1 | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,300 → 0,400 |
| Chromium | native | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,265 | +0,0 % | 0,400 → 0,300 |
| Chromium | native | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,250 → 0,225 | -0,0 % | 0,625 → 0,560 | +7,1 % | 0,900 → 1,100 |
| Chromium | native | Modification · 2 | 36 | 1,000 → 1,000 | +0,0 % | 1,400 → 1,550 | +14,0 % | 1,855 → 2,385 | +16,2 % | 4,300 → 3,600 |
| Chromium | native | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,325 → 0,300 | +0,0 % | 1,050 → 1,145 | +5,5 % | 1,800 → 2,200 |
| Chromium | native | Nouvelle grille · 2 | 36 | 1,200 → 1,200 | -0,0 % | 2,025 → 1,825 | -9,9 % | 6,715 → 5,930 | -8,8 % | 10,600 → 8,400 |

## Commandes et affichage de texte dans VS Code

La mesure paint-last chronomètre la dernière commande runSection et l’observation du texte de disp dans la webview. Les hausses de la R2 précédemment attribuées aux rotations appartiennent à cette mesure. Les douze profils de ce parcours totalisent 24 000 commandes et 1 980 lots de texte, dont 60 d’échauffement. Le rapport des médianes des trois percentiles est conservé ici pour la continuité avec R2, y compris pour P100. Les douze profils de rotation et le dernier profil Scope complètent la recette.

| Moteur | Opération | P50 | P90 | P95 | P99 | P100 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| native | fixed | 0,369 → 0,337 (-8,4 %) | 0,657 → 0,611 (-7,0 %) | 0,938 → 0,715 (-23,8 %) | 4,846 → 1,127 (-76,7 %) | 17,217 → 9,516 (-44,7 %) |
| native | recalc | 0,326 → 0,362 (+11,1 %) | 0,570 → 0,643 (+12,9 %) | 0,653 → 0,800 (+22,4 %) | 0,883 → 1,392 (+57,8 %) | 4,877 → 29,439 (+503,6 %) |
| native | paint-last | 39,432 → 38,832 (-1,5 %) | 51,048 → 51,051 (+0,0 %) | 55,717 → 53,072 (-4,7 %) | 59,707 → 61,463 (+2,9 %) | 84,516 → 338,671 (+300,7 %) |
| native | late-paint-last | 38,366 → 38,617 (+0,7 %) | 48,101 → 47,608 (-1,0 %) | 51,021 → 49,548 (-2,9 %) | 57,404 → 54,695 (-4,7 %) | 61,177 → 57,639 (-5,8 %) |
| native | paint-startSerial | 54,251 → 51,794 (-4,5 %) | 67,911 → 62,926 (-7,3 %) | 71,860 → 69,890 (-2,7 %) | 80,654 → 77,736 (-3,6 %) | 95,318 → 353,066 (+270,4 %) |
| wasm | fixed | 0,349 → 0,378 (+8,4 %) | 0,688 → 0,725 (+5,4 %) | 0,986 → 0,959 (-2,8 %) | 4,095 → 3,061 (-25,3 %) | 23,198 → 21,245 (-8,4 %) |
| wasm | recalc | 0,383 → 0,222 (-42,2 %) | 0,852 → 0,482 (-43,4 %) | 1,499 → 0,630 (-58,0 %) | 4,087 → 1,410 (-65,5 %) | 48,148 → 6,437 (-86,6 %) |
| wasm | paint-last | 39,150 → 38,682 (-1,2 %) | 51,429 → 49,599 (-3,6 %) | 54,332 → 51,986 (-4,3 %) | 63,320 → 62,009 (-2,1 %) | 66,987 → 66,301 (-1,0 %) |
| wasm | late-paint-last | 38,473 → 39,436 (+2,5 %) | 50,890 → 50,789 (-0,2 %) | 52,802 → 51,149 (-3,1 %) | 53,807 → 51,538 (-4,2 %) | 54,308 → 52,284 (-3,7 %) |
| wasm | paint-startSerial | 52,717 → 51,699 (-1,9 %) | 64,407 → 62,328 (-3,2 %) | 68,635 → 72,855 (+6,1 %) | 82,529 → 89,223 (+8,1 %) | 92,311 → 104,924 (+13,7 %) |

| Profil | Révision | Parcours | Moteur | CPU médian (%) | Mémoire min. (Mio) |
| --- | ---: | ---: | ---: | ---: | ---: |
| finalN | R3 | combined | native | 83,398 | 6953 |
| bothN | R2 | combined | native | 75,884 | 6914 |
| bothW | R2 | combined | wasm | 75,391 | 6948 |
| finalW | R3 | combined | wasm | 73,730 | 6866 |
| finalW2 | R3 | combined | wasm | 80,329 | 6717 |
| bothW2 | R2 | combined | wasm | 82,035 | 6815 |
| bothN2 | R2 | combined | native | 95,053 | 6720 |
| finalN2 | R3 | combined | native | 96,948 | 6460 |
| finalN3 | R3 | combined | native | 84,707 | 6290 |
| bothN3 | R2 | combined | native | 82,529 | 6645 |
| bothW3 | R2 | combined | wasm | 82,074 | 6637 |
| finalW3 | R3 | combined | wasm | 89,693 | 6483 |
| rotfinalN | R3 | science | native | 78,711 | 6833 |
| rotbothN | R2 | science | native | 67,285 | 7041 |
| rotbothW | R2 | science | wasm | 68,164 | 7010 |
| rotfinalW | R3 | science | wasm | 70,736 | 7073 |
| rotfinalW2 | R3 | science | wasm | 79,151 | 6783 |
| rotbothW2 | R2 | science | wasm | 60,019 | 7036 |
| rotbothN2 | R2 | science | native | 60,154 | 6628 |
| rotfinalN2 | R3 | science | native | 92,151 | 6332 |
| rotfinalN3 | R3 | science | native | 67,969 | 6314 |
| rotbothN3 | R2 | science | native | 79,923 | 6775 |
| rotbothW3 | R2 | science | wasm | 69,864 | 7143 |
| rotfinalW3 | R3 | science | wasm | 66,699 | 7028 |
| scopeW | R3 | scope | wasm | 74,017 | 7138 |

## Référence MathWorks

Durées en millisecondes P50 / P95 pour 31 observations par cas de la campagne [52547219884](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52547219884). Cette campagne compile séparément les sources de 71ed8a3. Le changement de d39ad43 concerne uniquement deux workflows. Elle ne constitue pas un classement des six VSIX face à MATLAB.

| Script | MATLAB | Rust | Worker natif | Portable | Auto |
| --- | ---: | ---: | ---: | ---: | ---: |
| matrix | 0,339 / 0,363 | 0,021 / 0,022 | 0,039 / 0,054 | 0,036 / 0,057 | 0,023 / 0,076 |
| large | 1,508 / 1,551 | 0,151 / 0,173 | 0,039 / 0,050 | 0,041 / 0,071 | 0,021 / 0,029 |
| power | 0,073 / 0,093 | 0,008 / 0,009 | 0,016 / 0,024 | 0,039 / 0,044 | 0,020 / 0,028 |
| fourier | 0,181 / 0,201 | 0,053 / 0,071 | 0,166 / 0,258 | 0,225 / 0,679 | 0,176 / 0,262 |
| filtering | 0,372 / 0,393 | 0,155 / 0,178 | 0,291 / 0,419 | 0,322 / 1,579 | 0,288 / 0,364 |
| singular | 0,110 / 0,136 | 0,003 / 0,004 | 0,037 / 0,064 | 0,015 / 0,039 | 0,016 / 0,052 |
| response | 1,528 / 1,621 | 0,052 / 0,060 | 0,132 / 0,224 | 0,106 / 0,152 | 0,140 / 0,208 |
| simulation | 59,328 / 62,334 | 0,019 / 0,025 | 0,108 / 0,244 | 0,064 / 0,178 | 0,117 / 0,255 |
| drift | 0,767 / 0,808 | 0,047 / 0,054 | 0,192 / 0,287 | 0,194 / 0,820 | 0,191 / 0,327 |
| sweep | 0,657 / 0,683 | 0,080 / 0,092 | 0,196 / 0,322 | 0,210 / 1,028 | 0,196 / 0,349 |
| solve | 0,459 / 0,518 | 0,014 / 0,014 | 0,099 / 0,183 | 0,096 / 0,174 | 0,097 / 0,196 |
| vector | 0,048 / 0,060 | 0,010 / 0,011 | 0,104 / 0,268 | 0,090 / 0,535 | 0,091 / 0,577 |
| changing | 0,678 / 0,724 | 0,094 / 0,104 | 0,218 / 0,453 | 0,326 / 1,225 | 0,205 / 0,346 |
| primefft | 0,493 / 0,534 | 0,025 / 0,030 | 0,107 / 0,201 | 0,149 / 0,358 | 0,114 / 0,201 |
| varysvd | 0,474 / 0,518 | 0,084 / 0,092 | 0,185 / 0,299 | 0,341 / 0,519 | 0,177 / 0,292 |
| rankpair | 0,660 / 0,690 | 0,086 / 0,096 | 0,179 / 0,293 | 0,318 / 0,534 | 0,181 / 0,280 |

## Effet de l’ordre sur la FFT complexe 4 096 Windows

Les séries complémentaires de 20 000 commandes alternent la position du scénario dans la suite longue et l’ordre des deux révisions dans des lancements isolés. AB commence par R2 et BA par R3, puis les versions alternent. Rotate inverse également cet ordre tous les douze appels. La dernière colonne indique la coïncidence des appels lents avec le ramasse-miettes lorsque l’instrumentation est disponible. Une coïncidence ne démontre pas une causalité.

| Source | Position | Essais | Δ P50 | Δ P95 | P99 µs | Δ P99 | Δ P99,9 | GC au P99 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| GitHub initial | Fin | 3 | -3,8 % | -5,0 % | 191,01 → 103,20 | -52,4 % | -4,4 % | — |
| GitHub initial | Début | 2 | -1,5 % | -1,8 % | 135,30 → 131,50 | -2,7 % | -5,6 % | — |
| PC v24.22.2 | AB | 3 | -1,8 % | +10,5 % | 345,40 → 315,60 | +3,3 % | -0,7 % | 449/600 → 475/600 |
| PC v24.22.2 | BA | 3 | -2,0 % | +8,7 % | 316,50 → 363,70 | +4,4 % | +6,6 % | 399/601 → 466/601 |
| PC v24.22.2 | Début | 3 | +2,1 % | -1,0 % | 301,11 → 307,70 | -2,1 % | -1,9 % | — |
| PC v24.22.2 | Fin | 3 | -3,0 % | -2,8 % | 299,50 → 291,00 | -1,7 % | +2,0 % | — |
| PC v24.22.2 | rotate | 3 | -2,7 % | -3,2 % | 391,92 → 412,50 | +2,1 % | -4,1 % | 436/600 → 452/600 |
| PC v26.15.1 | AB | 3 | -1,1 % | -5,2 % | 256,80 → 209,00 | -9,0 % | -28,0 % | 471/600 → 295/600 |
| PC v26.15.1 | BA | 3 | -1,2 % | +10,4 % | 207,70 → 226,20 | +16,5 % | +25,8 % | 252/601 → 452/601 |
| PC v26.15.1 | Début | 3 | +0,6 % | -2,0 % | 205,60 → 202,50 | -1,1 % | -6,2 % | — |
| PC v26.15.1 | Fin | 3 | -4,5 % | -7,6 % | 201,20 → 183,40 | -7,6 % | -7,5 % | — |
| PC v26.15.1 | rotate | 3 | -3,2 % | -5,9 % | 246,70 → 248,60 | -6,3 % | -1,7 % | 380/600 → 316/601 |

## Matrices reconstruites dans le worker Windows

Le parcours bands demande à chaque commande de construire A et B de taille 128 × 128 avec sinus et cosinus, modifie trois cellules de A puis calcule le produit. Le P95 des cinq paires Windows sur GitHub varie de +5,8 %. Sur le PC, cinq passages avec une paire neuve à chaque fois donnent +8,1 % sous Node 24.22.2 et +10,0 % sous Node 26.15.1. Pour columns055, les écarts sont de +3,0 % sur GitHub, +3,3 % et +4,1 % sur ce PC.

Un diagnostic complémentaire modifie les entrées préparées, avec 20 tours de chauffe puis 800 commandes instrumentées par paire. Chaque sortie est comparée en binaire. Les colonnes ci-dessous sont les médianes de cinq écarts appariés du P95 des commandes, en incluant le worker.

| Préparation | Node 24.22.2 | Node 26.15.1 |
|---|---:|---:|
| Reconstruction de A et B, trois écritures, produit | +8,2 % | +8,9 % |
| Reconstruction de A seule, trois écritures, produit | +8,2 % | +3,5 % |
| Reconstruction de B seule, trois écritures, produit | -3,8 % | -12,1 % |
| Réutilisation des deux entrées, trois écritures, produit | -20,9 % | -20,2 % |
| Préparation des deux entrées avec lecture de deux scalaires | -5,4 % | -4,8 % |

La régression dépend de la reconstruction de A suivie des écritures. Dans le cache, prepare_scalar_edit vérifie l’identité de l’opérande précédente. Si A a été réaffectée depuis une autre source, la trace du calcul précédent est inutilisable. Le profil de la partie Rust montre un surcoût. Il ne permet pas de départager précisément la copie au premier changement, la recherche des différences et le recalcul. Toute extension de ce chemin doit préserver les alias et les retours arrière. Les fichiers diagnostic-workers.zip gardent les variantes, les empreintes et les chronométrages.

## Séries détaillées en microsecondes


### wasm

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 5,800 → 5,700 | -4,2 % | 8,700 → 8,200 | 12,500 → 12,500 | -10,6 % | 20,600 → 20,201 | -1,9 % | 48,500 → 52,901 | 3457,800 → 3488,600 | +53,3 % | 0 |
| critical | rows-3-auto | 23,800 → 19,600 | -13,2 % | 27,900 → 23,300 | 33,300 → 27,505 | -17,3 % | 53,801 → 42,702 | -14,1 % | 72,600 → 70,300 | 148,900 → 152,500 | -6,7 % | 0 |
| critical | shape-256x256x256 | 64,200 → 29,000 | -53,9 % | 71,500 → 34,900 | 83,310 → 37,800 | -53,2 % | 112,104 → 60,005 | -51,5 % | 158,200 → 79,800 | 1437,600 → 16081,300 | -9,7 % | 0 |
| critical | shape-384x64x32 | 7,900 → 7,200 | -8,9 % | 11,500 → 11,000 | 13,400 → 12,600 | -6,0 % | 26,502 → 28,602 | -1,8 % | 53,700 → 49,906 | 127,000 → 239,700 | +7,4 % | 0 |
| critical | shape-512x64x32 | 8,500 → 8,100 | -5,6 % | 12,400 → 12,100 | 14,500 → 13,700 | -5,1 % | 27,505 → 23,101 | -8,1 % | 53,800 → 41,801 | 140,000 → 160,300 | -24,9 % | 0 |
| critical | fft-997-complex | 34,500 → 35,500 | +2,5 % | 45,700 → 46,600 | 61,100 → 61,100 | +1,8 % | 70,803 → 69,301 | +0,1 % | 111,103 → 113,404 | 247,200 → 274,700 | +15,1 % | 3 |
| critical | fft-1025-real | 47,800 → 46,900 | +1,3 % | 50,800 → 51,600 | 62,510 → 63,310 | +1,1 % | 83,103 → 84,500 | +1,7 % | 129,502 → 117,501 | 10428,000 → 878,000 | -8,7 % | 4 |
| critical | fft-4096-complex | 33,300 → 32,900 | -0,9 % | 38,700 → 38,600 | 47,205 → 48,700 | +1,4 % | 69,100 → 70,400 | +0,5 % | 88,807 → 90,703 | 1234,300 → 362,300 | -30,1 % | 3 |
| tails | shape-384x64x32 | 8,400 → 8,000 | -4,8 % | 13,000 → 12,700 | 14,700 → 14,200 | -5,4 % | 25,801 → 22,501 | -3,8 % | 55,801 → 50,000 | 491,700 → 213,000 | -62,5 % | 0 |
| tails | fft-997-complex | 34,500 → 34,800 | +0,0 % | 36,600 → 36,900 | 43,300 → 43,600 | +0,6 % | 66,000 → 66,200 | -0,7 % | 85,602 → 86,300 | 308,700 → 682,200 | +31,0 % | 3 |
| tails | fft-1025-real | 43,800 → 44,800 | +0,6 % | 46,600 → 47,800 | 55,500 → 55,800 | -0,0 % | 78,600 → 78,600 | +0,0 % | 118,102 → 114,400 | 596,900 → 515,300 | +13,8 % | 2 |
| tails | fft-4096-complex | 32,400 → 31,600 | -2,1 % | 36,400 → 36,100 | 44,400 → 43,400 | -1,8 % | 68,602 → 68,100 | -0,7 % | 91,500 → 91,400 | 916,200 → 1711,200 | +39,4 % | 1 |
| worker | repeat-large | 38,000 → 38,000 | +0,0 % | 58,100 → 58,000 | 69,000 → 71,000 | +2,3 % | 106,030 → 118,050 | +4,8 % | 543,086 → 544,382 | 3413,000 → 3334,000 | -2,0 % | 3 |
| worker | repeat-power | 34,000 → 34,000 | +0,0 % | 47,000 → 45,100 | 58,100 → 56,050 | +2,0 % | 95,070 → 91,010 | -0,1 % | 593,008 → 579,178 | 761,000 → 757,000 | -0,5 % | 3 |
| worker | repeat-singular | 35,000 → 36,000 | +0,0 % | 48,000 → 47,000 | 59,000 → 58,050 | +1,1 % | 93,030 → 102,000 | +5,0 % | 511,275 → 402,097 | 852,000 → 842,000 | -8,9 % | 3 |
| worker | variable-bands | 160,000 → 156,000 | -2,2 % | 229,100 → 226,100 | 253,000 → 251,000 | -1,3 % | 330,230 → 313,000 | -2,7 % | 1044,698 → 1088,280 | 10866,000 → 7005,000 | -9,0 % | 0 |
| worker | variable-primefft | 132,000 → 131,000 | +0,0 % | 202,000 → 204,000 | 218,000 → 228,000 | +1,6 % | 279,120 → 316,240 | +8,6 % | 1719,148 → 1065,701 | 11567,000 → 9511,000 | -58,2 % | 3 |
| worker | variable-columns055 | 134,000 → 134,000 | -0,6 % | 195,100 → 201,000 | 219,000 → 220,050 | -0,0 % | 273,060 → 268,060 | -1,8 % | 3020,632 → 4786,945 | 5841,000 → 12237,000 | +56,9 % | 2 |

### win32-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 40,200 → 37,700 | -5,8 % | 63,500 → 59,300 | 72,100 → 68,200 | -5,6 % | 94,008 → 89,010 | -5,0 % | 217,404 → 224,505 | 880,400 → 642,300 | -7,6 % | 0 |
| critical | rows-3-auto | 77,300 → 68,400 | -12,1 % | 112,720 → 88,000 | 129,320 → 123,320 | -4,6 % | 189,011 → 194,300 | -3,7 % | 271,608 → 256,605 | 6520,700 → 1761,900 | -32,5 % | 0 |
| critical | shape-256x256x256 | 135,100 → 84,300 | -38,6 % | 180,510 → 109,500 | 205,100 → 147,705 | -44,3 % | 270,112 → 226,402 | -22,1 % | 462,455 → 274,427 | 4649,400 → 6768,300 | -16,7 % | 0 |
| critical | shape-384x64x32 | 46,200 → 41,600 | -9,3 % | 70,410 → 63,800 | 81,805 → 75,305 | -7,9 % | 184,502 → 188,003 | +1,4 % | 237,002 → 244,400 | 1158,900 → 2071,700 | +23,0 % | 1 |
| critical | shape-512x64x32 | 48,600 → 44,000 | -8,8 % | 80,000 → 73,710 | 111,005 → 107,310 | -1,7 % | 183,503 → 187,704 | -1,0 % | 238,300 → 250,806 | 5986,000 → 4950,800 | +59,3 % | 2 |
| critical | fft-997-complex | 49,600 → 48,100 | -2,1 % | 72,900 → 70,400 | 81,400 → 78,305 | -3,8 % | 129,206 → 134,605 | -2,0 % | 228,611 → 212,503 | 1014,600 → 899,000 | -7,8 % | 1 |
| critical | fft-1025-real | 43,000 → 41,700 | -3,0 % | 63,600 → 61,810 | 68,205 → 67,300 | -2,5 % | 117,702 → 110,316 | -2,5 % | 212,107 → 210,804 | 1359,500 → 3221,300 | +38,9 % | 0 |
| critical | fft-4096-complex | 67,200 → 68,000 | -3,8 % | 90,100 → 85,810 | 98,400 → 94,600 | -9,2 % | 167,330 → 120,202 | -31,7 % | 278,403 → 269,702 | 1260,900 → 1699,300 | +2,2 % | 0 |
| tails | shape-384x64x32 | 56,300 → 53,000 | -7,1 % | 78,300 → 72,500 | 100,500 → 93,900 | -6,6 % | 208,305 → 209,502 | -0,4 % | 282,500 → 284,200 | 6486,400 → 4989,300 | -38,8 % | 0 |
| tails | fft-997-complex | 62,200 → 62,300 | +0,2 % | 77,800 → 77,610 | 88,000 → 86,800 | -0,9 % | 118,503 → 117,002 | -2,8 % | 250,500 → 245,600 | 2237,900 → 4491,300 | +16,6 % | 2 |
| tails | fft-1025-real | 58,600 → 57,500 | -1,5 % | 73,100 → 71,900 | 81,400 → 80,100 | -1,4 % | 107,702 → 106,000 | -1,1 % | 270,500 → 263,902 | 3346,400 → 1723,300 | +42,5 % | 0 |
| tails | fft-4096-complex | 67,900 → 65,300 | -2,2 % | 89,900 → 88,000 | 99,600 → 98,200 | -2,7 % | 188,301 → 126,302 | -4,1 % | 262,901 → 268,200 | 1714,200 → 2189,400 | -63,7 % | 0 |
| worker | repeat-large | 36,000 → 36,000 | +0,0 % | 49,000 → 46,100 | 65,000 → 64,050 | -1,1 % | 103,030 → 104,070 | +10,0 % | 688,758 → 477,633 | 2640,000 → 2500,000 | -4,3 % | 1 |
| worker | repeat-power | 36,000 → 36,000 | +0,0 % | 53,000 → 53,000 | 63,000 → 67,000 | +0,0 % | 93,010 → 101,000 | +7,5 % | 429,054 → 403,129 | 663,000 → 666,000 | +9,6 % | 2 |
| worker | repeat-singular | 38,000 → 39,000 | +0,0 % | 52,000 → 52,100 | 63,050 → 65,000 | +2,4 % | 99,050 → 116,090 | -0,8 % | 328,126 → 303,358 | 755,000 → 965,000 | +9,0 % | 4 |
| worker | variable-bands | 319,000 → 331,000 | +6,3 % | 371,000 → 389,000 | 395,050 → 413,000 | +5,8 % | 456,010 → 470,030 | +4,4 % | 874,087 → 869,812 | 5479,000 → 4678,000 | -50,6 % | 5 |
| worker | variable-primefft | 156,000 → 154,000 | -2,5 % | 203,000 → 198,000 | 220,050 → 222,050 | +0,0 % | 285,000 → 288,010 | +1,2 % | 686,542 → 461,109 | 1554,000 → 1637,000 | -16,8 % | 3 |
| worker | variable-columns055 | 270,000 → 281,000 | +7,0 % | 332,000 → 351,100 | 367,000 → 376,000 | +3,0 % | 420,010 → 430,050 | +4,4 % | 716,282 → 1534,969 | 1700,000 → 7693,000 | +217,2 % | 5 |

### linux-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 34,356 → 34,213 | -3,9 % | 49,228 → 46,112 | 52,545 → 51,129 | -2,7 % | 69,795 → 69,584 | -3,8 % | 278,918 → 269,120 | 1919,460 → 639,738 | -49,2 % | 1 |
| critical | rows-3-auto | 58,267 → 53,123 | -9,5 % | 91,457 → 81,203 | 138,174 → 137,739 | -1,3 % | 210,156 → 205,929 | -1,9 % | 254,111 → 249,691 | 926,764 → 2724,213 | +13,8 % | 1 |
| critical | shape-256x256x256 | 133,869 → 83,406 | -37,7 % | 162,437 → 104,071 | 182,305 → 132,631 | -33,9 % | 248,379 → 228,417 | -8,0 % | 330,476 → 293,288 | 2022,126 → 1073,626 | +21,2 % | 0 |
| critical | shape-384x64x32 | 40,821 → 39,291 | -5,6 % | 58,380 → 57,007 | 68,972 → 67,130 | -4,7 % | 198,252 → 196,809 | -0,7 % | 251,161 → 241,548 | 897,108 → 1489,666 | -29,2 % | 0 |
| critical | shape-512x64x32 | 41,972 → 37,328 | -10,5 % | 63,798 → 58,443 | 76,486 → 74,417 | -2,7 % | 206,646 → 209,892 | +1,3 % | 260,192 → 262,792 | 1050,685 → 2981,105 | -3,3 % | 2 |
| critical | fft-997-complex | 48,786 → 48,264 | -0,7 % | 62,681 → 62,566 | 67,084 → 67,833 | -0,4 % | 130,411 → 156,491 | +3,3 % | 281,756 → 280,963 | 664,887 → 669,022 | -36,3 % | 1 |
| critical | fft-1025-real | 42,978 → 42,834 | -0,3 % | 59,186 → 58,136 | 66,156 → 65,301 | -1,3 % | 99,873 → 100,504 | -5,2 % | 275,349 → 269,089 | 802,062 → 2454,391 | +56,5 % | 0 |
| critical | fft-4096-complex | 57,867 → 52,367 | -1,4 % | 74,883 → 73,490 | 82,247 → 80,896 | -1,6 % | 114,131 → 112,362 | -7,1 % | 271,824 → 270,791 | 2117,089 → 1035,379 | -22,5 % | 2 |
| tails | shape-384x64x32 | 40,803 → 39,227 | -5,2 % | 61,413 → 58,399 | 100,838 → 82,462 | -4,5 % | 223,598 → 224,849 | -0,1 % | 279,819 → 278,575 | 4896,046 → 3210,795 | +109,1 % | 2 |
| tails | fft-997-complex | 48,320 → 47,864 | -0,8 % | 63,860 → 63,978 | 69,969 → 70,452 | -1,0 % | 96,670 → 94,342 | -2,4 % | 305,092 → 292,508 | 1883,377 → 1495,767 | +60,0 % | 1 |
| tails | fft-1025-real | 42,366 → 42,443 | -0,5 % | 56,246 → 56,351 | 61,439 → 61,381 | -0,1 % | 79,899 → 82,984 | +0,7 % | 308,056 → 314,318 | 2728,140 → 2353,373 | +76,3 % | 2 |
| tails | fft-4096-complex | 53,839 → 53,958 | -0,3 % | 73,403 → 71,949 | 81,290 → 76,990 | -4,1 % | 204,683 → 100,585 | -3,7 % | 323,502 → 268,416 | 2681,892 → 1482,190 | -18,9 % | 1 |
| worker | repeat-large | 38,000 → 37,000 | +2,4 % | 56,000 → 56,100 | 62,050 → 61,000 | +0,0 % | 106,000 → 90,000 | -12,3 % | 786,435 → 700,427 | 2284,000 → 2238,000 | -3,7 % | 2 |
| worker | repeat-power | 38,000 → 38,000 | +0,0 % | 51,000 → 51,000 | 57,000 → 54,000 | +0,0 % | 84,060 → 84,110 | -1,5 % | 456,235 → 424,305 | 1636,000 → 922,000 | -2,4 % | 2 |
| worker | repeat-singular | 38,000 → 38,000 | +0,0 % | 51,000 → 52,000 | 59,000 → 59,000 | +3,4 % | 104,010 → 94,090 | -6,7 % | 380,455 → 375,244 | 879,000 → 2155,000 | +4,9 % | 3 |
| worker | variable-bands | 274,500 → 260,000 | -3,8 % | 347,100 → 324,100 | 383,050 → 353,050 | -4,4 % | 462,100 → 417,050 | -7,1 % | 872,349 → 693,278 | 3725,000 → 5920,000 | +33,3 % | 1 |
| worker | variable-primefft | 138,000 → 136,000 | -1,6 % | 174,200 → 171,100 | 202,000 → 196,000 | -3,5 % | 293,070 → 276,040 | -5,8 % | 708,111 → 544,037 | 1939,000 → 993,000 | -30,5 % | 0 |
| worker | variable-columns055 | 174,000 → 162,000 | -0,8 % | 222,100 → 208,000 | 247,050 → 241,050 | -4,0 % | 337,010 → 330,010 | -0,6 % | 790,607 → 1254,876 | 6444,000 → 5127,000 | -6,6 % | 2 |

### linux-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 47,413 → 47,765 | -0,3 % | 57,167 → 56,146 | 61,012 → 60,359 | -1,1 % | 78,677 → 87,171 | +5,5 % | 256,418 → 270,993 | 2648,950 → 1457,682 | +14,9 % | 1 |
| critical | rows-3-auto | 103,916 → 93,378 | -10,1 % | 124,730 → 110,841 | 187,295 → 189,492 | -0,5 % | 253,503 → 254,822 | +1,2 % | 305,351 → 302,023 | 1550,994 → 1043,020 | -4,6 % | 2 |
| critical | shape-256x256x256 | 172,683 → 117,072 | -32,3 % | 190,930 → 132,978 | 205,255 → 144,257 | -28,1 % | 254,298 → 251,047 | -1,3 % | 302,932 → 305,878 | 2701,944 → 2432,530 | +118,4 % | 0 |
| critical | shape-384x64x32 | 70,733 → 70,072 | -0,9 % | 83,014 → 80,900 | 90,124 → 88,131 | -2,2 % | 242,012 → 250,037 | -0,6 % | 298,143 → 296,695 | 1029,761 → 1875,141 | -8,2 % | 0 |
| critical | shape-512x64x32 | 76,043 → 76,480 | -1,1 % | 90,541 → 89,704 | 106,862 → 115,959 | +0,5 % | 261,543 → 258,480 | +0,1 % | 293,128 → 296,497 | 2099,605 → 2892,290 | +5,6 % | 3 |
| critical | fft-997-complex | 84,326 → 84,435 | -1,4 % | 96,972 → 95,052 | 102,525 → 100,579 | -1,4 % | 129,816 → 127,515 | -1,3 % | 300,564 → 296,341 | 924,438 → 682,173 | -2,1 % | 0 |
| critical | fft-1025-real | 71,083 → 71,596 | -1,0 % | 81,149 → 81,546 | 86,628 → 87,788 | -0,0 % | 110,985 → 116,936 | +0,1 % | 283,954 → 291,990 | 1599,731 → 1540,104 | +22,0 % | 2 |
| critical | fft-4096-complex | 95,806 → 97,234 | +1,5 % | 107,618 → 107,835 | 114,143 → 114,313 | +0,1 % | 137,969 → 139,877 | +2,8 % | 290,778 → 307,336 | 1343,716 → 2278,739 | +96,6 % | 3 |
| tails | shape-384x64x32 | 73,331 → 71,300 | -2,6 % | 88,418 → 85,363 | 103,678 → 95,945 | -7,5 % | 255,498 → 257,720 | -0,6 % | 316,420 → 316,628 | 2034,688 → 1070,353 | -27,9 % | 0 |
| tails | fft-997-complex | 83,459 → 84,147 | +1,0 % | 95,714 → 95,298 | 101,985 → 100,899 | -1,0 % | 118,570 → 115,593 | +0,3 % | 311,246 → 316,137 | 3220,457 → 1265,997 | +4,6 % | 1 |
| tails | fft-1025-real | 72,972 → 73,436 | +0,6 % | 82,308 → 80,938 | 87,932 → 87,091 | -1,2 % | 102,971 → 101,304 | -0,2 % | 358,267 → 352,996 | 2231,378 → 1077,180 | -29,2 % | 0 |
| tails | fft-4096-complex | 95,775 → 95,739 | -0,0 % | 107,378 → 106,939 | 113,794 → 112,243 | -1,5 % | 144,488 → 122,433 | -3,1 % | 333,542 → 319,655 | 2417,072 → 2692,358 | -45,7 % | 0 |
| worker | repeat-large | 55,000 → 55,000 | +0,0 % | 66,000 → 66,000 | 73,100 → 73,050 | -0,1 % | 139,050 → 123,040 | -7,2 % | 662,136 → 660,100 | 2100,000 → 1873,000 | -1,1 % | 2 |
| worker | repeat-power | 56,000 → 55,000 | +0,0 % | 63,000 → 63,000 | 71,000 → 69,000 | -2,8 % | 118,010 → 102,060 | -10,5 % | 523,158 → 494,127 | 835,000 → 730,000 | -8,8 % | 2 |
| worker | repeat-singular | 55,000 → 56,000 | +0,0 % | 62,000 → 61,100 | 68,000 → 70,000 | +2,9 % | 124,020 → 121,080 | -8,1 % | 472,034 → 417,252 | 738,000 → 693,000 | -9,3 % | 5 |
| worker | variable-bands | 361,000 → 353,000 | -3,3 % | 411,000 → 416,000 | 426,000 → 432,000 | +0,6 % | 478,010 → 484,020 | -1,5 % | 753,273 → 772,238 | 5430,000 → 3719,000 | -42,9 % | 3 |
| worker | variable-primefft | 250,000 → 247,000 | -2,2 % | 287,000 → 286,000 | 299,000 → 298,050 | -1,0 % | 371,180 → 343,030 | -5,2 % | 837,231 → 517,236 | 1217,000 → 855,000 | -33,8 % | 1 |
| worker | variable-columns055 | 276,000 → 275,000 | -0,2 % | 320,000 → 315,100 | 334,050 → 335,000 | -1,4 % | 378,010 → 382,060 | +0,0 % | 542,022 → 552,405 | 1484,000 → 4593,000 | -40,7 % | 1 |

### darwin-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 171,892 → 164,984 | -3,6 % | 252,076 → 241,595 | 288,381 → 273,955 | -5,0 % | 571,937 → 523,375 | -8,4 % | 6565,178 → 5028,725 | 93305,258 → 125455,788 | -27,6 % | 0 |
| critical | rows-3-auto | 286,245 → 255,147 | -10,9 % | 411,842 → 381,509 | 533,023 → 480,558 | -6,7 % | 860,894 → 877,599 | -4,3 % | 6104,492 → 5064,876 | 125292,162 → 56952,830 | -3,7 % | 0 |
| critical | shape-256x256x256 | 436,805 → 316,610 | -28,9 % | 558,388 → 435,533 | 651,023 → 497,408 | -23,5 % | 967,959 → 817,690 | -15,8 % | 6895,502 → 5477,177 | 114579,422 → 42705,674 | -70,3 % | 0 |
| critical | shape-384x64x32 | 236,861 → 227,369 | -5,9 % | 335,359 → 321,531 | 420,481 → 396,157 | -5,8 % | 661,220 → 637,874 | -5,2 % | 3014,125 → 2145,933 | 34000,748 → 133077,821 | +39,8 % | 0 |
| critical | shape-512x64x32 | 243,422 → 230,323 | -5,4 % | 364,143 → 340,657 | 437,437 → 420,293 | -3,4 % | 755,691 → 828,488 | +5,3 % | 3572,484 → 3204,996 | 93181,329 → 114951,716 | -48,1 % | 0 |
| critical | fft-997-complex | 231,794 → 229,840 | -1,9 % | 307,200 → 303,818 | 350,254 → 341,600 | -0,3 % | 634,763 → 616,082 | +2,3 % | 3649,966 → 4408,099 | 65876,542 → 125156,879 | -46,9 % | 2 |
| critical | fft-1025-real | 204,854 → 200,833 | -2,0 % | 291,598 → 284,532 | 328,298 → 317,585 | +0,3 % | 568,472 → 487,503 | -5,9 % | 3094,037 → 2862,071 | 121661,185 → 22348,689 | -54,2 % | 3 |
| critical | fft-4096-complex | 231,307 → 226,946 | -1,9 % | 309,890 → 306,183 | 353,606 → 358,729 | -1,9 % | 546,609 → 624,762 | -0,8 % | 2907,144 → 2517,158 | 125348,638 → 127174,340 | -43,1 % | 2 |
| tails | shape-384x64x32 | 202,057 → 188,118 | -6,0 % | 315,719 → 302,327 | 387,558 → 375,330 | -2,6 % | 734,427 → 676,585 | -7,9 % | 3573,234 → 2714,057 | 125138,089 → 126038,521 | +36,5 % | 0 |
| tails | fft-997-complex | 189,906 → 185,197 | -2,1 % | 284,617 → 277,757 | 315,514 → 311,075 | -1,4 % | 545,808 → 530,088 | -1,8 % | 1932,620 → 2195,923 | 111377,678 → 67609,517 | -34,2 % | 0 |
| tails | fft-1025-real | 197,681 → 191,073 | -2,2 % | 279,678 → 272,517 | 318,486 → 314,424 | -1,3 % | 754,442 → 736,482 | -2,4 % | 2776,049 → 2366,520 | 125465,512 → 100861,843 | +9,0 % | 1 |
| tails | fft-4096-complex | 236,240 → 229,440 | -2,4 % | 322,695 → 312,234 | 373,937 → 372,296 | -3,7 % | 710,895 → 732,721 | +3,1 % | 2638,739 → 2575,454 | 176139,808 → 218449,582 | -16,0 % | 0 |
| worker | repeat-large | 189,000 → 188,000 | -1,9 % | 253,000 → 255,000 | 275,000 → 275,050 | +0,0 % | 323,100 → 340,040 | +5,0 % | 1004,349 → 738,453 | 4205,000 → 3528,000 | +2,4 % | 3 |
| worker | repeat-power | 198,500 → 194,500 | -0,8 % | 257,000 → 256,000 | 276,000 → 274,000 | -2,7 % | 346,110 → 317,010 | -6,6 % | 964,010 → 873,007 | 77382,000 → 7152,000 | -1,8 % | 1 |
| worker | repeat-singular | 212,500 → 216,000 | +0,8 % | 289,000 → 294,000 | 310,000 → 329,050 | +2,2 % | 412,080 → 398,010 | -1,7 % | 910,923 → 993,698 | 125374,000 → 6357,000 | -9,5 % | 4 |
| worker | variable-bands | 720,000 → 693,000 | -3,3 % | 977,200 → 883,200 | 1235,000 → 1106,150 | -3,7 % | 2119,300 → 2093,010 | -1,2 % | 4608,289 → 7766,304 | 121289,000 → 315546,000 | +2,6 % | 0 |
| worker | variable-primefft | 526,000 → 511,000 | -2,7 % | 686,100 → 656,100 | 735,050 → 709,000 | -0,0 % | 1092,040 → 916,980 | -5,7 % | 1988,019 → 1385,646 | 26223,000 → 10023,000 | -15,5 % | 2 |
| worker | variable-columns055 | 663,000 → 644,000 | -3,4 % | 834,100 → 795,000 | 923,200 → 866,050 | -5,5 % | 1388,680 → 1404,180 | +1,1 % | 3279,351 → 2942,015 | 5249,000 → 11948,000 | +38,2 % | 0 |

### darwin-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 33,958 → 27,834 | -14,9 % | 56,583 → 53,300 | 72,429 → 67,625 | -5,7 % | 136,381 → 129,461 | -6,8 % | 219,473 → 226,879 | 2748,208 → 6609,417 | -35,3 % | 0 |
| critical | rows-3-auto | 71,542 → 64,666 | -9,6 % | 168,334 → 147,546 | 204,265 → 175,812 | -11,5 % | 322,714 → 315,644 | -2,0 % | 577,015 → 1064,554 | 25465,625 → 18963,708 | +103,0 % | 0 |
| critical | shape-256x256x256 | 174,333 → 115,459 | -33,2 % | 372,633 → 247,188 | 418,175 → 295,171 | -30,0 % | 529,230 → 445,677 | -28,1 % | 1673,496 → 1415,181 | 17575,125 → 29776,333 | -11,6 % | 0 |
| critical | shape-384x64x32 | 44,333 → 43,041 | -2,9 % | 104,583 → 104,221 | 141,129 → 137,585 | -2,1 % | 258,218 → 250,927 | +6,8 % | 525,159 → 688,653 | 6078,292 → 6785,333 | -3,9 % | 1 |
| critical | shape-512x64x32 | 52,333 → 51,292 | -2,4 % | 136,667 → 131,212 | 164,381 → 160,754 | -1,5 % | 319,837 → 327,839 | +0,5 % | 788,545 → 713,511 | 4914,833 → 10561,042 | +15,9 % | 1 |
| critical | fft-997-complex | 62,208 → 61,125 | -1,2 % | 87,500 → 89,351 | 129,583 → 129,291 | -2,0 % | 213,012 → 211,400 | -0,8 % | 375,331 → 696,188 | 8990,375 → 15814,708 | -6,3 % | 1 |
| critical | fft-1025-real | 62,583 → 61,792 | -1,3 % | 105,805 → 110,813 | 164,299 → 160,817 | -1,2 % | 262,374 → 266,602 | +1,6 % | 508,792 → 654,422 | 7126,334 → 3005,584 | -47,1 % | 2 |
| critical | fft-4096-complex | 66,542 → 65,458 | -0,5 % | 155,008 → 162,083 | 199,004 → 189,350 | +5,2 % | 315,544 → 277,172 | +16,9 % | 988,094 → 1102,010 | 6497,166 → 4605,958 | -41,7 % | 4 |
| tails | shape-384x64x32 | 45,375 → 44,166 | -2,9 % | 99,924 → 97,542 | 126,877 → 124,212 | -2,7 % | 205,418 → 214,932 | -3,8 % | 521,881 → 510,177 | 8775,083 → 6326,125 | +28,0 % | 0 |
| tails | fft-997-complex | 60,958 → 60,417 | -0,9 % | 90,000 → 89,008 | 140,125 → 139,794 | -0,7 % | 227,213 → 222,672 | -2,9 % | 629,465 → 726,538 | 7086,166 → 28164,791 | +214,3 % | 0 |
| tails | fft-1025-real | 61,459 → 60,958 | -0,8 % | 87,416 → 85,833 | 128,958 → 127,709 | -1,0 % | 208,208 → 205,960 | -2,6 % | 543,542 → 640,083 | 8893,334 → 24500,750 | +47,5 % | 2 |
| tails | fft-4096-complex | 66,834 → 66,292 | -0,9 % | 143,708 → 155,041 | 187,044 → 187,791 | -0,1 % | 264,416 → 264,505 | +0,0 % | 771,727 → 1004,290 | 11889,375 → 72622,875 | -8,2 % | 2 |
| worker | repeat-large | 33,000 → 32,000 | +0,0 % | 92,000 → 94,000 | 103,000 → 102,000 | -1,0 % | 139,050 → 150,030 | +7,4 % | 432,843 → 485,819 | 2797,000 → 11105,000 | -9,0 % | 2 |
| worker | repeat-power | 29,000 → 30,000 | +3,1 % | 84,000 → 79,000 | 105,000 → 100,000 | -4,8 % | 205,080 → 160,030 | -13,7 % | 597,054 → 537,161 | 1313,000 → 992,000 | +9,9 % | 2 |
| worker | repeat-singular | 30,000 → 30,000 | +0,0 % | 78,000 → 79,000 | 92,000 → 91,000 | -1,1 % | 138,090 → 127,010 | -2,6 % | 334,090 → 345,373 | 1671,000 → 718,000 | -47,2 % | 2 |
| worker | variable-bands | 210,000 → 206,000 | -2,2 % | 360,300 → 355,100 | 438,300 → 454,050 | +0,0 % | 583,040 → 605,040 | -1,5 % | 1184,174 → 1048,190 | 12188,000 → 30556,000 | -64,1 % | 3 |
| worker | variable-primefft | 158,000 → 155,000 | -1,9 % | 317,000 → 295,300 | 365,050 → 353,050 | -1,3 % | 494,140 → 493,090 | -0,2 % | 1063,060 → 983,054 | 2122,000 → 2931,000 | -21,0 % | 2 |
| worker | variable-columns055 | 171,000 → 163,000 | -2,0 % | 348,300 → 345,000 | 398,150 → 398,050 | -0,2 % | 515,030 → 508,040 | +2,0 % | 912,895 → 940,144 | 5803,000 → 7616,000 | +65,1 % | 1 |
