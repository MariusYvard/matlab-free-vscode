# MATLAB Free 0.70.0 · performances face à la 0.69.0

[Rapport interactif hors ligne](performances-070.html) · [Données](benchmark-070.json) · [Livraison](version-070.md) · [Historique 0.69.0](performances-069.md)

## Bilan des mesures

Sur les 108 couples édition et scénario, 59 médianes baissent, 23 sont inchangées et 26 augmentent. Le P95 baisse dans 64 cas, reste identique dans 4 et augmente dans 40. Le P99 baisse dans 71 cas, reste identique dans un et augmente dans 36. Des 28 hausses du P95 de la version précédente, 17 s’inversent, une se stabilise et 10 continuent. L’amélioration est donc partielle.

- **FFT en session.** Sur 20 000 appels, la FFT réelle de 1 025 points profite surtout des changements ARM. Le P95 recule de 20,4 % sous Linux ARM64 et de 21,3 % sur Apple Silicon. La FFT complexe de 997 points gagne sur les cinq éditions natives, mais perd 3,8 % au P95 en portable sur Windows. Sous Linux x64, le P99 de la FFT 4 096 avait augmenté de 132,7 % sur 5 000 appels. Il baisse de 45,2 % cette fois et de 14,0 % sur 20 000 appels. Les hôtes ont changé entre versions de la campagne. Ces chiffres ne démontrent pas un retour au niveau absolu de la 0.68.
- **Extrêmes.** Sur la FFT 4 096 Linux ARM64, le P99 augmente de 155,9 % sur 5 000 appels et de 2,4 % sur 20 000. Sur la série longue en WASM, le maximum passe de 604 à 2 417 µs malgré un P99 en baisse de 0,3 %. Sur Mac Intel, le maximum absolu de cette série passe de 773 à 144 ms. L’instrumentation Linux x64 relève souvent un ramasse-miettes pendant les appels lents. Le recouvrement ne prouve pas une causalité et ne justifie aucune exclusion.
- **Workers.** La réponse compacte réduit le P50 de 2,0 à 3,6 % avec le vecteur variable sur les six éditions, avec des hausses ponctuelles au P99,9. Les valeurs sont contrôlées à chaque calcul, même lorsque les métadonnées sont identiques. Pour le protocole historique, le worker FFT Windows gagne 28,1 % au P99,9, mais perd 3,1 % au P95 et 4,7 % au P99.
- **VS Code Windows.** La rotation liée gagne 6,1 % au P95 en natif et 0,7 % en portable. Le P99 portable augmente de 12,3 %. Le recalcul de commande portable augmente de 44,5 % au P95 et de 137,5 % au P99. Le rendu du dernier texte du lot augmente de 3,8 % au P95. Ces étapes ont des horloges distinctes.
- **Expressions face à MATLAB.** Deux machines Linux x64 exécutent chacune MATLAB R2025b et les deux workers. Sur les 11 102 cas conformes, le P50 est inférieur à celui de MATLAB lors des deux passages pour 93 expressions natives et 517 portables. Le coût des messages fait partie du temps des workers. Les petites entrées dominent et les scripts numériques plus lourds donnent un autre classement. Voir les [mesures par expression](performances-070.md#temps-des-expressions-face-à-matlab-r2025b).

[Suivi des hausses constatées en 0.69](historique-070.md)

## Mesures appariées

Le signe moins indique un temps plus court. Les matrices utilisent la mise à jour d’une ligne, sauf la colonne de trois lignes. Il s’agit du recalcul incrémental en session. Une multiplication complète à froid ne bénéficie pas du panneau réutilisé. C désigne un signal complexe et R un signal réel.

### P95

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +0,7 % | +0,4 % | +0,4 % | -0,8 % | +0,7 % | +3,8 % | +0,6 % | +0,5 % | -0,8 % |
| win32-x64 | -0,3 % | +1,0 % | +0,5 % | -2,5 % | +0,8 % | -2,5 % | -1,2 % | -0,5 % | +3,1 % |
| linux-x64 | +0,7 % | +0,8 % | +1,1 % | +2,0 % | -1,8 % | -3,5 % | -1,2 % | -3,6 % | -2,9 % |
| linux-arm64 | +0,2 % | +0,0 % | +0,3 % | -1,6 % | -0,1 % | -8,5 % | -20,4 % | +0,4 % | -2,0 % |
| darwin-x64 | +4,3 % | -1,1 % | +1,1 % | +1,7 % | -0,7 % | -1,7 % | -0,5 % | -1,6 % | -0,8 % |
| darwin-arm64 | -0,7 % | -2,3 % | -0,0 % | +0,1 % | +0,8 % | -5,8 % | -21,3 % | +1,1 % | +0,4 % |

### P50

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +1,8 % | +1,2 % | +0,4 % | +1,5 % | +0,0 % | +2,9 % | +0,0 % | +0,7 % | +0,0 % |
| win32-x64 | +0,2 % | +0,2 % | +0,0 % | -0,4 % | +0,2 % | -4,6 % | -2,1 % | -0,2 % | -0,8 % |
| linux-x64 | +0,4 % | -0,7 % | -0,1 % | +0,6 % | +0,8 % | -5,4 % | -2,7 % | -4,1 % | -2,6 % |
| linux-arm64 | +1,2 % | -0,1 % | +0,7 % | +0,4 % | -0,7 % | -10,1 % | -22,4 % | -0,8 % | -1,7 % |
| darwin-x64 | -0,4 % | -0,7 % | -0,9 % | +0,1 % | -0,8 % | -1,0 % | -1,3 % | -0,7 % | -1,6 % |
| darwin-arm64 | -1,0 % | -0,9 % | -1,1 % | -1,2 % | -0,9 % | -7,1 % | -27,3 % | -0,3 % | -1,7 % |

### P99

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +3,2 % | +2,6 % | +2,0 % | +1,5 % | -1,5 % | +3,4 % | -0,8 % | -0,3 % | -6,0 % |
| win32-x64 | +1,3 % | -0,3 % | -2,6 % | -0,9 % | +2,1 % | -3,7 % | -2,0 % | -2,1 % | +4,7 % |
| linux-x64 | -1,8 % | +4,0 % | -1,0 % | +0,1 % | -1,4 % | -3,4 % | +6,3 % | -14,0 % | -1,1 % |
| linux-arm64 | +0,8 % | +0,4 % | +0,1 % | -0,3 % | -0,2 % | -6,3 % | -18,2 % | +2,4 % | -8,4 % |
| darwin-x64 | -7,5 % | +0,7 % | +2,0 % | -1,9 % | +1,7 % | -0,9 % | -0,8 % | +0,2 % | -3,4 % |
| darwin-arm64 | -1,5 % | -1,0 % | +0,6 % | -2,8 % | +1,7 % | -5,1 % | -16,5 % | +1,5 % | +4,2 % |

### Toutes les hausses au P95 du périmètre suivi

| Série | Cas | En baisse | À égalité | En hausse |
| --- | ---: | ---: | ---: | ---: |
| 0.68.0 → 0.69.0 P50 | 108 | 67 | 17 | 24 |
| 0.68.0 → 0.69.0 P95 | 108 | 75 | 5 | 28 |
| 0.68.0 → 0.69.0 P99 | 108 | 76 | 0 | 32 |
| 0.69.0 → 0.70.0 P50 | 108 | 59 | 23 | 26 |
| 0.69.0 → 0.70.0 P95 | 108 | 64 | 4 | 40 |
| 0.69.0 → 0.70.0 P99 | 108 | 71 | 1 | 36 |

Ce décompte conserve les séries de 5 000 et 20 000 appels, y compris les scénarios communs, et les workers de 1 000 appels. Les deux évolutions n’ont pas le même témoin ni les mêmes machines. Elles ne s’additionnent pas. Les autres séries, y compris les mesures courtes et les profils instrumentés, sont consultables dans le rapport interactif. Les différences ne sont pas filtrées par un seuil de bruit arbitraire.

| Cible | Série | Scénario | Δ P50 | Δ P95 | Δ P99 | P95 en hausse sur 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| linux-arm64 | critical | fft-4096-complex | +0,5 % | +8,3 % | +155,9 % | 4 |
| darwin-arm64 | worker | repeat-power | +0,0 % | +4,9 % | -1,5 % | 4 |
| darwin-x64 | critical | shape-32x32x32 | -0,4 % | +4,3 % | -7,5 % | 4 |
| wasm | tails | fft-997-complex | +2,9 % | +3,8 % | +3,4 % | 4 |
| win32-x64 | worker | repeat-singular | +0,0 % | +3,4 % | -3,9 % | 4 |
| win32-x64 | worker | variable-primefft | -0,8 % | +3,1 % | +4,7 % | 3 |
| linux-x64 | tails | shape-384x64x32 | +0,6 % | +2,0 % | +0,1 % | 4 |
| wasm | critical | shape-384x64x32 | +1,6 % | +1,7 % | -1,7 % | 3 |
| darwin-x64 | tails | shape-384x64x32 | +0,1 % | +1,7 % | -1,9 % | 3 |
| linux-arm64 | worker | repeat-large | +0,0 % | +1,4 % | -6,3 % | 3 |
| wasm | worker | repeat-singular | +0,0 % | +1,3 % | -3,3 % | 3 |
| win32-x64 | worker | repeat-large | +0,0 % | +1,2 % | -0,1 % | 3 |
| darwin-x64 | critical | shape-256x256x256 | -0,9 % | +1,1 % | +2,0 % | 3 |
| darwin-arm64 | tails | fft-4096-complex | -0,3 % | +1,1 % | +1,5 % | 5 |
| linux-x64 | critical | shape-256x256x256 | -0,1 % | +1,1 % | -1,0 % | 3 |
| win32-x64 | critical | rows-3-auto | +0,2 % | +1,0 % | -0,3 % | 3 |
| linux-x64 | critical | rows-3-auto | -0,7 % | +0,8 % | +4,0 % | 4 |
| win32-x64 | critical | shape-512x64x32 | +0,2 % | +0,8 % | +2,1 % | 3 |
| darwin-arm64 | critical | shape-512x64x32 | -0,9 % | +0,8 % | +1,7 % | 3 |
| linux-x64 | critical | shape-32x32x32 | +0,4 % | +0,7 % | -1,8 % | 3 |
| wasm | critical | fft-1025-real | -0,0 % | +0,7 % | -4,2 % | 3 |
| darwin-x64 | worker | repeat-large | +0,5 % | +0,7 % | +0,0 % | 3 |
| wasm | worker | variable-columns055 | -0,8 % | +0,7 % | -0,5 % | 3 |
| wasm | critical | shape-32x32x32 | +1,8 % | +0,7 % | +3,2 % | 3 |
| wasm | critical | shape-512x64x32 | +0,0 % | +0,7 % | -1,5 % | 4 |
| wasm | critical | fft-997-complex | +0,7 % | +0,6 % | -0,0 % | 3 |
| wasm | tails | fft-1025-real | +0,0 % | +0,6 % | -0,8 % | 3 |
| wasm | tails | fft-4096-complex | +0,7 % | +0,5 % | -0,3 % | 5 |
| win32-x64 | critical | shape-256x256x256 | +0,0 % | +0,5 % | -2,6 % | 3 |
| linux-arm64 | tails | fft-4096-complex | -0,8 % | +0,4 % | +2,4 % | 4 |
| darwin-arm64 | worker | variable-primefft | -1,7 % | +0,4 % | +4,2 % | 4 |
| wasm | critical | fft-4096-complex | +0,0 % | +0,4 % | -3,7 % | 3 |
| wasm | critical | rows-3-auto | +1,2 % | +0,4 % | +2,6 % | 3 |
| wasm | critical | shape-256x256x256 | +0,4 % | +0,4 % | +2,0 % | 4 |
| linux-arm64 | critical | shape-256x256x256 | +0,7 % | +0,3 % | +0,1 % | 3 |
| win32-x64 | critical | shape-384x64x32 | +0,2 % | +0,3 % | +3,3 % | 3 |
| linux-arm64 | critical | shape-32x32x32 | +1,2 % | +0,2 % | +0,8 % | 3 |
| darwin-arm64 | tails | shape-384x64x32 | -1,2 % | +0,1 % | -2,8 % | 3 |
| linux-arm64 | critical | rows-3-auto | -0,1 % | +0,0 % | +0,4 % | 3 |
| wasm | worker | variable-bands | -0,7 % | +0,0 % | -0,5 % | 3 |

## Conditions de mesure

- Les cinq campagnes [52812074752](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812074752) · [52812083701](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812083701) · [52812091240](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812091240) · [52812098901](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812098901) · [52812106212](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812106212) utilisent les paquets issus des builds 0.69.0 [52762436557](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52762436557) et 0.70.0 [52809439043](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52809439043). Les six SHA-256 du témoin ont été comparés aux paquets qualifiés en 0.69.0. Les contrôles portent sur les empreintes des moteurs et des workers, l’architecture, la version de Node et l’identité du moteur interrogé. Les séries Windows portent aussi le portable.
- Sur chaque hôte, les deux versions sont mesurées ensemble. Les campagnes 2 et 4 inversent les scénarios directs. Pour chaque série, on interpole les percentiles puis on prend la médiane des cinq écarts relatifs appariés. Les durées présentées sont les médianes des percentiles, sauf le maximum absolu des cinq séries. La variation de max est la médiane des variations de maximum. Ces écarts peuvent différer du rapport des deux nombres affichés.
- Node 24.24.0, cinq tours de chauffe puis 120 mesures pour full, 500 puis 5 000 pour critical et 500 puis 20 000 pour tails. Le 384 × 64 × 32 et les trois FFT de la synthèse utilisent tails. La suite current reprend full sous Node 26.15.1. Les commandes comprennent le traitement de session et le transport natif applicable. Les durées du worker incluent son aller-retour, 1 000 mesures, ou 300 en profil instrumenté. Les percentiles des étapes ne s’additionnent pas.
- Les trames MFM1 sont comparées hors chronométrage. Une seconde vérification porte sur 2 749 réponses matricielles et 8 785 coefficients par cible et par campagne face aux références MATLAB. Les 210 fichiers de mesures et de vérifications sont conservés dans measurements.zip. Le banc de performances ne mesure pas toute l’interface et ne sépare pas à lui seul les instructions arithmétiques de la FFT.

## Allocations du moteur Windows

Les sources Rust de d09c01f et de 5900de8 sont compilées localement avec le profil de développement Rust Windows. Sur 64 changements successifs d’une entrée, les 16 premiers servent à l’échauffement. Le tableau donne la médiane des 48 suivants, séparément pour la commande et la lecture. Les lignes 128 et 96 correspondent aux scripts bands et columns055, avec reconstruction des deux entrées. Les 448 trames MFM1 concaténées sont identiques octet pour octet. Les octets demandés à l’allocateur diffèrent de la mémoire résidente. Les espaces conservés par la session restent en mémoire et ne sont pas comptés comme de nouvelles allocations.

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
| VS Code | native | Premier geste solo | 1 | 10,200 → 9,600 | -6,8 % | 10,200 → 9,600 | -6,8 % | 10,200 → 9,600 | -6,8 % | 10,300 → 10,800 |
| VS Code | native | Liaison | 1 | 9,200 → 10,000 | +1,1 % | 9,200 → 10,000 | +1,1 % | 9,200 → 10,000 | +1,1 % | 10,600 → 10,500 |
| VS Code | native | Premier geste lié | 1 | 12,600 → 11,600 | -17,1 % | 12,600 → 11,600 | -17,1 % | 12,600 → 11,600 | -17,1 % | 15,800 → 13,100 |
| VS Code | native | Rotation liée | 120 | 9,150 → 9,250 | +1,6 % | 15,605 → 13,945 | -6,1 % | 16,362 → 15,767 | -3,1 % | 19,300 → 25,200 |
| VS Code | wasm | Premier geste solo | 1 | 10,300 → 11,200 | +9,8 % | 10,300 → 11,200 | +9,8 % | 10,300 → 11,200 | +9,8 % | 10,700 → 14,700 |
| VS Code | wasm | Liaison | 1 | 8,900 → 7,100 | -14,6 % | 8,900 → 7,100 | -14,6 % | 8,900 → 7,100 | -14,6 % | 11,800 → 7,600 |
| VS Code | wasm | Premier geste lié | 1 | 11,900 → 12,200 | -6,9 % | 11,900 → 12,200 | -6,9 % | 11,900 → 12,200 | -6,9 % | 13,100 → 17,000 |
| VS Code | wasm | Rotation liée | 120 | 9,300 → 9,400 | +1,1 % | 15,405 → 15,105 | -0,7 % | 16,762 → 18,824 | +12,3 % | 21,200 → 21,300 |
| Chromium | wasm | Ouverture · 1 | 1 | 42,500 → 38,300 | -3,3 % | 42,500 → 38,300 | -3,3 % | 42,500 → 38,300 | -3,3 % | 108,100 → 41,100 |
| Chromium | wasm | Premier geste · 1 | 1 | 17,700 → 18,200 | +0,0 % | 17,700 → 18,200 | +0,0 % | 17,700 → 18,200 | +0,0 % | 18,200 → 19,200 |
| Chromium | wasm | Rotation · 1 | 36 | 17,700 → 17,800 | -0,3 % | 18,800 → 18,725 | -0,8 % | 19,160 → 19,065 | -1,2 % | 19,800 → 19,200 |
| Chromium | wasm | Identique · 1 | 36 | 16,500 → 16,600 | +0,3 % | 17,875 → 17,900 | -0,6 % | 18,000 → 17,965 | -0,2 % | 20,600 → 18,200 |
| Chromium | wasm | Modification · 1 | 36 | 16,500 → 16,550 | +0,0 % | 17,525 → 17,900 | +1,3 % | 17,725 → 18,065 | +1,7 % | 25,800 → 18,200 |
| Chromium | wasm | Création · 1 | 36 | 16,750 → 16,600 | -0,3 % | 17,600 → 17,825 | +0,7 % | 17,965 → 18,000 | -0,2 % | 18,400 → 18,100 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 16,650 → 16,550 | -0,9 % | 17,850 → 17,750 | -0,6 % | 18,000 → 18,030 | +0,2 % | 18,200 → 18,200 |
| Chromium | wasm | Ouverture · 2 | 1 | 55,600 → 48,600 | -13,8 % | 55,600 → 48,600 | -13,8 % | 55,600 → 48,600 | -13,8 % | 78,500 → 51,900 |
| Chromium | wasm | Premier geste · 2 | 1 | 20,100 → 20,600 | +1,5 % | 20,100 → 20,600 | +1,5 % | 20,100 → 20,600 | +1,5 % | 20,300 → 21,400 |
| Chromium | wasm | Rotation · 2 | 36 | 18,650 → 18,900 | +1,1 % | 19,750 → 20,025 | +1,6 % | 20,000 → 20,165 | +1,5 % | 20,600 → 23,800 |
| Chromium | wasm | Identique · 2 | 36 | 16,350 → 16,600 | +0,6 % | 17,575 → 17,925 | -0,7 % | 18,060 → 18,000 | -2,0 % | 20,400 → 18,200 |
| Chromium | wasm | Modification · 2 | 36 | 16,400 → 16,450 | +0,6 % | 18,000 → 17,750 | -0,6 % | 18,100 → 18,030 | +0,2 % | 18,300 → 18,200 |
| Chromium | wasm | Création · 2 | 36 | 16,500 → 16,700 | +0,6 % | 17,675 → 17,575 | -0,6 % | 17,900 → 17,930 | +1,1 % | 18,100 → 18,200 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 16,600 → 16,550 | -0,3 % | 17,925 → 17,750 | -1,5 % | 18,195 → 18,130 | -0,8 % | 33,500 → 18,800 |
| Chromium | native | Ouverture · 1 | 1 | 43,700 → 41,700 | -0,5 % | 43,700 → 41,700 | -0,5 % | 43,700 → 41,700 | -0,5 % | 49,700 → 61,200 |
| Chromium | native | Premier geste · 1 | 1 | 17,800 → 18,200 | +2,3 % | 17,800 → 18,200 | +2,3 % | 17,800 → 18,200 | +2,3 % | 18,400 → 19,000 |
| Chromium | native | Rotation · 1 | 36 | 17,800 → 17,750 | -0,8 % | 18,975 → 18,700 | -0,9 % | 19,230 → 19,000 | -1,4 % | 20,000 → 20,100 |
| Chromium | native | Identique · 1 | 36 | 16,750 → 16,900 | +1,2 % | 18,000 → 18,050 | +0,6 % | 18,100 → 18,200 | +1,5 % | 18,300 → 19,700 |
| Chromium | native | Modification · 1 | 36 | 16,650 → 16,600 | +1,2 % | 17,550 → 17,750 | +1,1 % | 17,960 → 18,030 | +0,5 % | 18,100 → 18,200 |
| Chromium | native | Création · 1 | 36 | 16,450 → 16,750 | +1,5 % | 17,850 → 17,925 | -0,1 % | 18,065 → 18,130 | +0,2 % | 18,200 → 18,300 |
| Chromium | native | Nouvelle grille · 1 | 36 | 16,500 → 16,600 | +0,6 % | 17,900 → 17,800 | -0,4 % | 18,100 → 17,925 | -0,6 % | 18,200 → 18,100 |
| Chromium | native | Ouverture · 2 | 1 | 51,800 → 50,900 | +0,6 % | 51,800 → 50,900 | +0,6 % | 51,800 → 50,900 | +0,6 % | 56,700 → 61,800 |
| Chromium | native | Premier geste · 2 | 1 | 19,100 → 20,300 | +1,1 % | 19,100 → 20,300 | +1,1 % | 19,100 → 20,300 | +1,1 % | 20,700 → 20,700 |
| Chromium | native | Rotation · 2 | 36 | 18,800 → 18,900 | +0,5 % | 19,900 → 20,000 | +0,5 % | 20,395 → 20,430 | +0,9 % | 21,700 → 21,100 |
| Chromium | native | Identique · 2 | 36 | 16,600 → 16,500 | +0,6 % | 17,925 → 17,725 | -0,7 % | 18,065 → 17,965 | -1,1 % | 20,800 → 18,200 |
| Chromium | native | Modification · 2 | 36 | 16,500 → 16,550 | +0,3 % | 17,925 → 17,600 | -1,0 % | 18,100 → 18,095 | -0,2 % | 18,300 → 18,400 |
| Chromium | native | Création · 2 | 36 | 16,500 → 16,600 | -0,6 % | 17,875 → 17,825 | +0,0 % | 18,000 → 18,165 | +0,4 % | 18,200 → 18,600 |
| Chromium | native | Nouvelle grille · 2 | 36 | 16,600 → 16,650 | -0,3 % | 17,875 → 17,900 | +0,1 % | 18,065 → 18,065 | +0,6 % | 33,700 → 35,200 |

### Durée synchrone en millisecondes

| Application | Mode | Opération | n | P50 | Δ | P95 | Δ | P99 | Δ | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| VS Code | native | Premier geste solo | 1 | 0,700 → 1,000 | +11,1 % | 0,700 → 1,000 | +11,1 % | 0,700 → 1,000 | +11,1 % | 0,900 → 1,000 |
| VS Code | native | Liaison | 1 | 1,200 → 1,100 | -8,3 % | 1,200 → 1,100 | -8,3 % | 1,200 → 1,100 | -8,3 % | 1,300 → 1,300 |
| VS Code | native | Premier geste lié | 1 | 0,300 → 0,200 | -33,3 % | 0,300 → 0,200 | -33,3 % | 0,300 → 0,200 | -33,3 % | 0,300 → 0,200 |
| VS Code | native | Rotation liée | 120 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,300 | -0,0 % | 0,462 → 0,381 | -17,5 % | 4,200 → 0,800 |
| VS Code | wasm | Premier geste solo | 1 | 0,700 → 0,800 | -0,0 % | 0,700 → 0,800 | -0,0 % | 0,700 → 0,800 | -0,0 % | 0,800 → 0,800 |
| VS Code | wasm | Liaison | 1 | 1,000 → 1,300 | +10,0 % | 1,000 → 1,300 | +10,0 % | 1,000 → 1,300 | +10,0 % | 1,300 → 1,300 |
| VS Code | wasm | Premier geste lié | 1 | 0,300 → 0,200 | -33,3 % | 0,300 → 0,200 | -33,3 % | 0,300 → 0,200 | -33,3 % | 0,300 → 0,300 |
| VS Code | wasm | Rotation liée | 120 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,300 → 0,400 | +20,3 % | 0,500 → 0,600 |
| Chromium | wasm | Ouverture · 1 | 1 | 36,200 → 32,600 | -3,9 % | 36,200 → 32,600 | -3,9 % | 36,200 → 32,600 | -3,9 % | 90,500 → 34,800 |
| Chromium | wasm | Premier geste · 1 | 1 | 0,400 → 0,300 | -0,0 % | 0,400 → 0,300 | -0,0 % | 0,400 → 0,300 | -0,0 % | 0,400 → 0,400 |
| Chromium | wasm | Rotation · 1 | 36 | 0,100 → 0,100 | -0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,400 → 0,200 |
| Chromium | wasm | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,225 | +0,0 % | 0,460 → 0,495 | -16,5 % | 1,900 → 0,800 |
| Chromium | wasm | Modification · 1 | 36 | 1,100 → 1,000 | -9,1 % | 1,975 → 1,700 | -12,7 % | 2,850 → 2,910 | -2,4 % | 7,100 → 3,400 |
| Chromium | wasm | Création · 1 | 36 | 0,200 → 0,100 | -50,0 % | 0,300 → 0,300 | -25,0 % | 1,145 → 1,080 | -6,4 % | 2,100 → 1,700 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 1,200 → 1,100 | -8,3 % | 1,575 → 1,525 | -3,2 % | 1,800 → 1,700 | +0,0 % | 2,900 → 3,100 |
| Chromium | wasm | Ouverture · 2 | 1 | 45,200 → 39,800 | -12,6 % | 45,200 → 39,800 | -12,6 % | 45,200 → 39,800 | -12,6 % | 64,700 → 43,300 |
| Chromium | wasm | Premier geste · 2 | 1 | 0,400 → 0,400 | +33,3 % | 0,400 → 0,400 | +33,3 % | 0,400 → 0,400 | +33,3 % | 0,400 → 0,600 |
| Chromium | wasm | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,265 → 0,200 | -24,5 % | 0,400 → 0,300 |
| Chromium | wasm | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,225 | +0,0 % | 0,525 → 0,560 | -5,6 % | 0,800 → 0,800 |
| Chromium | wasm | Modification · 2 | 36 | 0,950 → 0,900 | -5,0 % | 1,400 → 1,450 | +5,6 % | 2,215 → 2,385 | +10,9 % | 2,800 → 3,600 |
| Chromium | wasm | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,325 → 0,325 | +7,7 % | 1,115 → 1,050 | -3,0 % | 2,000 → 1,700 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 1,200 → 1,200 | -7,7 % | 1,700 → 1,700 | +6,3 % | 5,865 → 5,250 | -8,2 % | 10,200 → 7,700 |
| Chromium | native | Ouverture · 1 | 1 | 36,800 → 35,600 | +0,6 % | 36,800 → 35,600 | +0,6 % | 36,800 → 35,600 | +0,6 % | 42,500 → 49,800 |
| Chromium | native | Premier geste · 1 | 1 | 0,400 → 0,400 | +0,0 % | 0,400 → 0,400 | +0,0 % | 0,400 → 0,400 | +0,0 % | 0,600 → 0,400 |
| Chromium | native | Rotation · 1 | 36 | 0,100 → 0,100 | -0,0 % | 0,200 → 0,200 | +0,0 % | 0,265 → 0,200 | -24,5 % | 0,300 → 0,200 |
| Chromium | native | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,300 | +50,0 % | 0,395 → 0,460 | +16,5 % | 0,600 → 0,600 |
| Chromium | native | Modification · 1 | 36 | 1,000 → 1,000 | +0,0 % | 1,625 → 1,675 | +3,1 % | 2,915 → 2,750 | +1,3 % | 3,800 → 4,700 |
| Chromium | native | Création · 1 | 36 | 0,100 → 0,200 | +0,0 % | 0,300 → 0,325 | +8,3 % | 1,275 → 1,115 | -10,7 % | 1,900 → 1,600 |
| Chromium | native | Nouvelle grille · 1 | 36 | 1,150 → 1,100 | +0,0 % | 1,625 → 1,525 | -6,6 % | 1,760 → 1,600 | -5,9 % | 2,000 → 2,100 |
| Chromium | native | Ouverture · 2 | 1 | 41,500 → 41,900 | +3,6 % | 41,500 → 41,900 | +3,6 % | 41,500 → 41,900 | +3,6 % | 47,600 → 51,500 |
| Chromium | native | Premier geste · 2 | 1 | 0,300 → 0,400 | +0,0 % | 0,300 → 0,400 | +0,0 % | 0,300 → 0,400 | +0,0 % | 0,500 → 0,500 |
| Chromium | native | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,300 |
| Chromium | native | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,225 | +0,0 % | 0,560 → 0,525 | +0,0 % | 0,800 → 1,000 |
| Chromium | native | Modification · 2 | 36 | 0,900 → 0,900 | +0,0 % | 1,475 → 1,400 | -1,9 % | 2,375 → 2,245 | -5,5 % | 3,300 → 4,200 |
| Chromium | native | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,300 → 0,300 | -0,0 % | 1,015 → 1,080 | +0,0 % | 1,600 → 1,600 |
| Chromium | native | Nouvelle grille · 2 | 36 | 1,200 → 1,200 | +0,0 % | 1,700 → 1,725 | +5,9 % | 5,535 → 5,570 | -0,6 % | 8,400 → 8,600 |

### Linux et macOS dans Chromium headless

Cinq paires de mesures par architecture, deux surfaces 41 × 41 liées, 120 rotations par version. Valeurs en ms, médianes des cinq statistiques par série, ordre 0.69 → 0.70. La mesure sync couvre le traitement synchrone, frame et twoFrames vont jusqu’au premier et au deuxième rappel. Les deux viewers utilisent la même feuille de style. Ce contrôle vérifie les canevas et les angles, sans mesurer le compositeur de VS Code.

| Hôte Chromium | Mesure | Ouverture | Premier geste | P50 | P95 | P99 | Max |
|---|---|---:|---:|---:|---:|---:|---:|
| linux-x64 | frame | 44,30 → 46,70 | 20,20 → 20,70 | 19,10 → 19,00 | 19,50 → 19,31 | 19,60 → 20,17 | 20,20 → 21,00 |
| linux-x64 | sync | 34,20 → 35,90 | 0,10 → 0,10 | 0,10 → 0,10 | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 |
| linux-x64 | twoFrames | 50,50 → 53,10 | 33,50 → 33,30 | 33,30 → 33,35 | 33,50 → 33,40 | 33,68 → 33,50 | 33,70 → 33,60 |
| darwin-x64 | frame | 181,00 → 236,00 | 25,40 → 23,90 | 28,95 → 28,85 | 110,12 → 117,87 | 138,23 → 142,30 | 153,10 → 146,70 |
| darwin-x64 | sync | 116,10 → 151,40 | 0,10 → 0,20 | 0,10 → 0,10 | 0,30 → 0,30 | 0,56 → 0,56 | 0,90 → 1,50 |
| darwin-x64 | twoFrames | 217,40 → 269,40 | 96,60 → 55,70 | 75,65 → 66,00 | 173,71 → 165,21 | 203,25 → 192,46 | 204,10 → 198,40 |
| darwin-arm64 | frame | 88,40 → 96,20 | 25,00 → 35,70 | 28,10 → 28,45 | 71,74 → 69,70 | 81,93 → 79,24 | 84,50 → 84,00 |
| darwin-arm64 | sync | 57,00 → 70,00 | 0,10 → 0,10 | 0,10 → 0,10 | 0,30 → 0,21 | 0,46 → 0,30 | 1,00 → 0,50 |
| darwin-arm64 | twoFrames | 110,50 → 117,00 | 42,30 → 54,80 | 50,95 → 52,45 | 97,85 → 100,05 | 128,37 → 123,95 | 139,40 → 146,00 |

## Commandes et affichage de texte dans VS Code

La mesure paint-last chronomètre la dernière commande runSection et l’observation du texte de disp dans le panneau de sortie. Cette mesure exclut les rotations. Les douze profils de ce parcours totalisent 24 000 commandes et 1 980 lots de texte, dont 60 d’échauffement. Le rapport des médianes des trois percentiles est conservé ici pour la continuité avec 0.69.0, y compris pour P100. Les douze profils de rotation et le dernier profil Scope complètent la recette.

| Moteur | Opération | P50 | P90 | P95 | P99 | P100 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| native | fixed | 0,363 → 0,364 (+0,3 %) | 0,735 → 0,788 (+7,3 %) | 0,938 → 1,102 (+17,5 %) | 3,771 → 3,608 (-4,3 %) | 17,586 → 19,812 (+12,7 %) |
| native | recalc | 0,322 → 0,300 (-6,9 %) | 0,720 → 0,605 (-16,0 %) | 0,925 → 0,821 (-11,3 %) | 1,752 → 2,044 (+16,6 %) | 15,546 → 13,413 (-13,7 %) |
| native | paint-last | 30,576 → 31,425 (+2,8 %) | 44,216 → 43,449 (-1,7 %) | 49,122 → 48,282 (-1,7 %) | 52,661 → 53,001 (+0,6 %) | 56,013 → 53,267 (-4,9 %) |
| native | late-paint-last | 30,053 → 31,312 (+4,2 %) | 41,372 → 40,754 (-1,5 %) | 46,292 → 48,250 (+4,2 %) | 50,170 → 53,382 (+6,4 %) | 52,199 → 54,170 (+3,8 %) |
| native | paint-startSerial | 44,417 → 44,835 (+0,9 %) | 58,752 → 56,083 (-4,5 %) | 60,564 → 59,577 (-1,6 %) | 65,818 → 67,050 (+1,9 %) | 70,924 → 69,090 (-2,6 %) |
| wasm | fixed | 0,385 → 0,357 (-7,2 %) | 1,061 → 0,707 (-33,3 %) | 2,874 → 3,021 (+5,1 %) | 11,877 → 17,793 (+49,8 %) | 41,590 → 42,248 (+1,6 %) |
| wasm | recalc | 0,341 → 0,339 (-0,5 %) | 0,622 → 0,729 (+17,2 %) | 0,775 → 1,120 (+44,5 %) | 1,219 → 2,896 (+137,5 %) | 24,217 → 43,682 (+80,4 %) |
| wasm | paint-last | 35,123 → 36,505 (+3,9 %) | 53,992 → 54,613 (+1,1 %) | 57,132 → 59,275 (+3,8 %) | 64,526 → 68,635 (+6,4 %) | 68,471 → 78,876 (+15,2 %) |
| wasm | late-paint-last | 32,182 → 31,095 (-3,4 %) | 45,007 → 46,862 (+4,1 %) | 50,322 → 50,657 (+0,7 %) | 58,983 → 64,529 (+9,4 %) | 63,380 → 69,237 (+9,2 %) |
| wasm | paint-startSerial | 54,063 → 53,664 (-0,7 %) | 81,766 → 83,338 (+1,9 %) | 92,128 → 92,231 (+0,1 %) | 147,739 → 110,657 (-25,1 %) | 178,834 → 119,057 (-33,4 %) |

| Profil | Révision | Parcours | Moteur | CPU médian (%) | Mémoire min. (Mio) |
| --- | ---: | ---: | ---: | ---: | ---: |
| finalN | 0.70.0 | combined | native | 73,988 | 6535 |
| bothN | 0.69.0 | combined | native | 82,324 | 6599 |
| bothW | 0.69.0 | combined | wasm | 99,712 | 6021 |
| finalW | 0.70.0 | combined | wasm | 98,930 | 6518 |
| finalW2 | 0.70.0 | combined | wasm | 100,000 | 5693 |
| bothW2 | 0.69.0 | combined | wasm | 100,000 | 4623 |
| bothN2 | 0.69.0 | combined | native | 80,740 | 6083 |
| finalN2 | 0.70.0 | combined | native | 73,340 | 6419 |
| finalN3 | 0.70.0 | combined | native | 89,258 | 6017 |
| bothN3 | 0.69.0 | combined | native | 71,680 | 6178 |
| bothW3 | 0.69.0 | combined | wasm | 83,333 | 6063 |
| finalW3 | 0.70.0 | combined | wasm | 72,335 | 6651 |
| rotfinalN | 0.70.0 | science | native | 65,649 | 6370 |
| rotbothN | 0.69.0 | science | native | 63,924 | 6627 |
| rotbothW | 0.69.0 | science | wasm | 70,221 | 6597 |
| rotfinalW | 0.70.0 | science | wasm | 42,285 | 7113 |
| rotfinalW2 | 0.70.0 | science | wasm | 80,664 | 6705 |
| rotbothW2 | 0.69.0 | science | wasm | 54,710 | 7055 |
| rotbothN2 | 0.69.0 | science | native | 61,041 | 7091 |
| rotfinalN2 | 0.70.0 | science | native | 46,252 | 7128 |
| rotfinalN3 | 0.70.0 | science | native | 52,295 | 7134 |
| rotbothN3 | 0.69.0 | science | native | 58,061 | 7106 |
| rotbothW3 | 0.69.0 | science | wasm | 55,181 | 7147 |
| rotfinalW3 | 0.70.0 | science | wasm | 54,736 | 6954 |
| scopeW | 0.70.0 | scope | wasm | 42,248 | 7128 |

## Référence MathWorks

Durées en millisecondes P50 / P95 pour 31 observations par cas de la campagne [52809439042](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52809439042). Cette campagne compile séparément les sources de 5900de8. Elle ne constitue pas un classement des six VSIX face à MATLAB.

| Script | MATLAB | Rust | Worker natif | Portable | Auto |
| --- | ---: | ---: | ---: | ---: | ---: |
| matrix | 0,675 / 0,723 | 0,026 / 0,027 | 0,059 / 0,107 | 0,066 / 0,093 | 0,054 / 0,105 |
| large | 3,025 / 3,081 | 0,088 / 0,101 | 0,052 / 0,079 | 0,065 / 0,094 | 0,047 / 0,085 |
| power | 0,178 / 0,195 | 0,010 / 0,010 | 0,046 / 0,073 | 0,080 / 0,099 | 0,057 / 0,080 |
| fourier | 0,317 / 0,339 | 0,067 / 0,084 | 0,256 / 0,404 | 0,481 / 0,712 | 0,251 / 0,400 |
| filtering | 0,686 / 0,713 | 0,176 / 0,201 | 0,412 / 0,543 | 0,451 / 0,960 | 0,389 / 0,729 |
| singular | 0,167 / 0,198 | 0,005 / 0,005 | 0,060 / 0,098 | 0,066 / 0,085 | 0,063 / 0,092 |
| response | 1,906 / 2,009 | 0,068 / 0,074 | 0,225 / 0,391 | 0,213 / 0,313 | 0,226 / 0,361 |
| simulation | 68,666 / 70,892 | 0,030 / 0,038 | 0,191 / 0,425 | 0,173 / 0,323 | 0,193 / 0,396 |
| drift | 1,191 / 1,228 | 0,027 / 0,028 | 0,204 / 0,346 | 0,181 / 0,494 | 0,186 / 0,340 |
| sweep | 0,860 / 0,886 | 0,103 / 0,113 | 0,335 / 0,451 | 0,417 / 1,052 | 0,284 / 0,471 |
| solve | 0,604 / 0,655 | 0,019 / 0,019 | 0,222 / 0,341 | 0,195 / 1,170 | 0,197 / 0,356 |
| vector | 0,089 / 0,108 | 0,015 / 0,015 | 0,222 / 0,404 | 0,173 / 0,319 | 0,206 / 0,384 |
| changing | 0,883 / 0,929 | 0,120 / 0,134 | 0,303 / 0,502 | 0,513 / 0,846 | 0,322 / 0,535 |
| primefft | 0,599 / 0,618 | 0,049 / 0,053 | 0,194 / 0,348 | 0,273 / 0,360 | 0,216 / 0,362 |
| varysvd | 0,604 / 0,627 | 0,109 / 0,130 | 0,300 / 0,458 | 0,444 / 0,850 | 0,313 / 0,436 |
| rankpair | 0,829 / 0,877 | 0,110 / 0,120 | 0,319 / 0,467 | 0,473 / 0,636 | 0,317 / 0,447 |

## Temps des expressions face à MATLAB R2025b

Le [rejeu sur le même runner Linux x64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52816349556) utilise les deux VSIX contrôlés du build 52809439043. Le script régénère les expressions du dépôt puis les compare à la liste de référence. Sur les 11116 expressions acceptées par MATLAB, 11102 ont passé les vérifications de type, dimensions et valeurs dans le corpus et dans les deux workers après chronométrage. Seules celles-ci participent au classement.

Chaque expression est affectée alternativement à deux variables, sans affichage. Cinq échauffements précèdent 31 observations. MATLAB exécute la commande avec eval et une horloge tic/toc. Les workers Node 24.24.0 chronomètrent la requête run jusqu’au retour du message structuré, transport inclus. Les deux moteurs de l’extension passent dans un ordre alterné après MATLAB. Les sessions restent ouvertes. Les écritures MAT de contrôle sont hors chronomètre. L’alternance évite le raccourci de réponse répétée, les caches de calcul restent actifs.

Les chiffres ci-dessous comptent les expressions dont le temps est inférieur à celui de MATLAB. Le ratio est la médiane des rapports individuels moteur / MATLAB. Une valeur supérieure à 1 indique une durée plus longue. Les temps sont en microsecondes.

| Moteur | P50 inférieur | P95 inférieur | Médiane des ratios P50 | Médiane des ratios P95 |
|---|---:|---:|---:|---:|
| Natif Linux x64 | 247 | 9180 | 3.51 | 0.67 |
| WASM SIMD | 747 | 11014 | 1.89 | 0.34 |

Médiane des P50 individuels, en µs · MATLAB 15.00 · natif 54.00 · WASM 29.03.

Le corpus contient beaucoup de petites entrées et de tableaux vides. Les durées incluent l’interpréteur, la gestion de session et, côté extension, le passage par le worker. Le classement ne mesure pas uniquement les noyaux numériques. Les trois mesures de chaque passage utilisent la même machine, avec deux jobs distincts des cinq campagnes interversions. Les mesures détaillées, les refus et les divergences figurent dans expressions-070.html et expressions-070.zip dans la livraison.

### Sensibilité à la mise en régime

Après les cinq échauffements, les observations 4 et 5 sous MATLAB ont des médianes de 188 et 168 µs, contre 15 µs à la dernière. Ces deux pics pèsent sur le P95 des 31 appels. Leur origine interne reste à confirmer. Le tableau suivant est un diagnostic a posteriori sur les 21 dernières observations des mêmes séries, sans modifier la mesure principale. Le P95 correspond alors à la deuxième plus grande durée, avec une précision limitée.

| Moteur | P50 médian (µs) | P95 médian (µs) | P50 inférieur à MATLAB | P95 inférieur à MATLAB |
|---|---:|---:|---:|---:|
| MATLAB | 15.00 | 16.00 | - | - |
| Natif Linux x64 | 53.97 | 62.68 | 238 | 271 |
| WASM SIMD | 28.99 | 32.82 | 718 | 808 |

Sur ces petites expressions, MATLAB reste généralement plus rapide en régime établi. Le P95 initial ne suffit donc pas pour conclure à un avantage durable de latence des workers.

### Deuxième passage

[Second essai sur Linux x64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52819145129), mêmes versions et protocole. Les chiffres ci-dessous utilisent les 11102 expressions conformes de ce passage. Les éventuels écarts avec les données de référence MATLAB sont exclus du classement sans changer le seuil de tolérance. Les archives et tableaux du second passage portent le suffixe `-bis`.

| Moteur | P50 inférieur | P95 inférieur | Médiane des ratios P50 | Médiane des ratios P95 |
|---|---:|---:|---:|---:|
| Natif Linux x64 | 102 | 7935 | 3.57 | 0.78 |
| WASM SIMD | 606 | 10938 | 1.95 | 0.41 |

Médiane des P50 individuels, en µs · MATLAB 12.00 · natif 44.70 · WASM 24.03.

#### Sensibilité à la mise en régime

Après les cinq échauffements, les observations 4 et 5 sous MATLAB ont des médianes de 150 et 104 µs, contre 12 µs à la dernière. Ces deux pics pèsent sur le P95 des 31 appels. Leur origine interne reste à confirmer. Le tableau suivant est un diagnostic a posteriori sur les 21 dernières observations des mêmes séries, sans modifier la mesure principale. Le P95 correspond alors à la deuxième plus grande durée, avec une précision limitée.

| Moteur | P50 médian (µs) | P95 médian (µs) | P50 inférieur à MATLAB | P95 inférieur à MATLAB |
|---|---:|---:|---:|---:|
| MATLAB | 12.00 | 13.00 | - | - |
| Natif Linux x64 | 44.64 | 48.97 | 95 | 164 |
| WASM SIMD | 24.01 | 26.21 | 584 | 753 |

### Contrôles de référence et tentatives

Les deux séries complètes utilisent des processeurs AMD EPYC 9V74 et 9V45. Lors de chacune, les 11 116 résultats MATLAB reproduisent la référence aux tolérances du banc. Le fichier des contrôles du premier passage ne contient pas de champ matlab. La vérification était bloquante dans le script MATLAB, avant l’export des durées.

Le premier essai interrompu a conduit à renommer une variable qui masquait la fonction times. Deux autres tentatives se sont interrompues pendant le contrôle des valeurs et du caractère réel ou complexe. Lors de la [tentative instrumentée](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52818354466), MATLAB a produit un écart de 4,77 × 10⁻⁷ sur un résidu de detrend en simple précision pour le cas 4753 et un écart également pour le cas 5172. Le dernier banc consigne ces variations dans repeat.csv et les exclut du classement. Aucune tolérance ni valeur de référence du corpus n’a été modifiée. Les deux séries complètes ne mesurent pas la fréquence de ces variations entre machines.

Le P50 du worker est plus court que celui de MATLAB deux fois pour 93 expressions natives sur 11 102 et 517 en WebAssembly. Pour le P95, le nombre de gains répétés passe de 7 496 à 99 en natif et de 10 884 à 519 en portable si l’on considère uniquement les 21 dernières mesures. Pour comparer une application entière, les opérations groupées et la taille réelle des données importent davantage que cette proportion sur de petits tableaux.

### Reproductibilité par type et forme

[Les deux séries brutes au format JSON compressé](benchmark-expressions-070.json.gz) incluent les échantillons, les cas et les contrôles. Le script consistency.py du dossier Verification relit les ZIP et vérifie leurs empreintes. Les compteurs exigent une durée strictement inférieure à celle de MATLAB pour **la même expression lors des deux passages**. Chaque cas est classé par type puis par forme du premier argument. Les deux répartitions se recouvrent.

#### 31 appels (protocole initial)

| Sélection | Cas | P50 natif inférieur deux fois | P50 WASM inférieur deux fois | P95 natif inférieur deux fois | P95 WASM inférieur deux fois |
|---|---:|---:|---:|---:|---:|
| ensemble | 11102 | 93 | 517 | 7496 | 10884 |
| double | 2696 | 19 | 95 | 1248 | 2556 |
| scalar | 1785 | 17 | 53 | 857 | 1669 |
| row | 1705 | 11 | 60 | 1083 | 1683 |
| column | 1698 | 13 | 62 | 1117 | 1676 |
| square | 1697 | 11 | 69 | 1097 | 1680 |
| rect | 1654 | 17 | 116 | 1092 | 1625 |
| nd | 1516 | 16 | 105 | 1495 | 1513 |
| empty | 1047 | 8 | 52 | 755 | 1038 |
| single | 2693 | 22 | 127 | 2050 | 2679 |
| complex | 1906 | 12 | 98 | 976 | 1867 |
| logical | 1902 | 25 | 119 | 1625 | 1886 |
| complexSingle | 1905 | 15 | 78 | 1597 | 1896 |

#### 21 appels (analyse secondaire)

| Sélection | Cas | P50 natif inférieur deux fois | P50 WASM inférieur deux fois | P95 natif inférieur deux fois | P95 WASM inférieur deux fois |
|---|---:|---:|---:|---:|---:|
| ensemble | 11102 | 90 | 507 | 99 | 519 |
| double | 2696 | 19 | 94 | 22 | 95 |
| scalar | 1785 | 16 | 51 | 16 | 49 |
| row | 1705 | 11 | 59 | 15 | 60 |
| column | 1698 | 13 | 62 | 14 | 69 |
| square | 1697 | 10 | 66 | 12 | 65 |
| rect | 1654 | 16 | 116 | 16 | 115 |
| nd | 1516 | 16 | 102 | 17 | 110 |
| empty | 1047 | 8 | 51 | 9 | 51 |
| single | 2693 | 22 | 125 | 24 | 127 |
| complex | 1906 | 10 | 97 | 13 | 104 |
| logical | 1902 | 25 | 116 | 24 | 109 |
| complexSingle | 1905 | 14 | 75 | 16 | 84 |



## FFT complexe 4 096 sur Apple Silicon

Durées en ms, puis nombre de dépassements et position du maximum dans chaque série à chaud. Ces compteurs complètent les percentiles sans enlever aucun appel. Les deux valeurs de chaque cellule suivent l’ordre 0.69.0 → 0.70.0. La durée inclut la session et l’aller-retour avec le moteur. Ces données ne permettent pas d’attribuer un pic au seul noyau FFT. La trace directe ne possède pas d’horodatage de suspension du processus.

| Passage | Appels | P95 | P99 | P99,9 | Pic | ≥ 1 ms | ≥ 10 ms | Position du pic |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5000 | 0,228 → 0,245 | 0,361 → 0,437 | 0,927 → 1,199 | 1,584 → 3,294 | 5 → 9 | 0 → 0 | 623 → 4521 |
| 2 | 5000 | 0,055 → 0,056 | 0,092 → 0,088 | 0,176 → 0,187 | 0,967 → 0,989 | 0 → 0 | 0 → 0 | 1340 → 1258 |
| 3 | 5000 | 0,155 → 0,131 | 0,271 → 0,191 | 0,517 → 0,549 | 2,763 → 1,011 | 1 → 1 | 0 → 0 | 4844 → 888 |
| 4 | 5000 | 0,160 → 0,158 | 0,342 → 0,320 | 2,161 → 1,372 | 25,014 → 5,646 | 11 → 9 | 1 → 0 | 3291 → 3678 |
| 5 | 5000 | 0,170 → 0,155 | 0,328 → 0,232 | 1,651 → 1,131 | 10,452 → 8,898 | 10 → 7 | 1 → 0 | 4504 → 1204 |
| 1 | 20000 | 0,147 → 0,148 | 0,223 → 0,223 | 0,749 → 0,841 | 4,320 → 7,095 | 11 → 15 | 0 → 0 | 3812 → 7220 |
| 2 | 20000 | 0,049 → 0,049 | 0,066 → 0,067 | 0,161 → 0,165 | 1,075 → 1,008 | 1 → 1 | 0 → 0 | 15207 → 2137 |
| 3 | 20000 | 0,142 → 0,158 | 0,212 → 0,296 | 0,597 → 0,838 | 4,120 → 5,221 | 10 → 13 | 0 → 0 | 11291 → 7265 |
| 4 | 20000 | 0,067 → 0,068 | 0,152 → 0,149 | 0,416 → 0,354 | 3,342 → 4,350 | 7 → 6 | 0 → 0 | 2845 → 7929 |
| 5 | 20000 | 0,151 → 0,160 | 0,284 → 0,337 | 1,349 → 1,476 | 10,903 → 7,082 | 30 → 35 | 1 → 0 | 3258 → 15644 |

## Contrôle complémentaire des FFT sur Linux x64

[Diagnostic d’ordre](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812114463). Trois machines Linux x64 exécutent chacune les deux moteurs de chaque paire. Ces essais WASM sur Linux sont séparés des cinq campagnes WASM sur Windows. Chaque machine mesure deux fois les scénarios dans chaque sens, puis isole les trois FFT avec la 0.69 en premier (AB), la 0.70 en premier (BA) et un ordre alterné. Après 500 appels de chauffe, chaque version effectue 20 000 appels par série. Les colonnes Δ sont les médianes des variations appariées. La dernière colonne indique la coïncidence temporelle avec une collecte de mémoire de Node parmi les appels au moins aussi lents que le P99. Le recouvrement ne démontre pas à lui seul une causalité.

| Moteur | Cas | Ordre | Séries | Δ P50 | Δ P95 | Δ P99 | Δ P99,9 | Δ maximum | Hausses P99 | GC au P99 |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| linux-x64 | fft-4096-complex | normal | 6 | -2,4 % | -1,7 % | -14,5 % | -9,4 % | -7,3 % | 2 | — |
| linux-x64 | fft-4096-complex | reverse | 6 | -0,2 % | +0,3 % | -0,8 % | -3,0 % | +88,3 % | 2 | — |
| linux-x64 | fft-4096-complex | AB | 3 | +1,1 % | -12,6 % | -69,8 % | -6,0 % | -25,2 % | 1 | 580/600 → 433/600 |
| linux-x64 | fft-4096-complex | BA | 3 | +0,9 % | -8,6 % | -14,7 % | -2,0 % | +11,8 % | 1 | 575/600 → 467/600 |
| linux-x64 | fft-4096-complex | rotate | 3 | +0,2 % | +1,4 % | +3,0 % | -3,0 % | +122,6 % | 2 | 579/600 → 570/600 |
| linux-x64 | fft-997-complex | normal | 6 | -5,1 % | -3,3 % | -2,4 % | -1,0 % | -32,0 % | 2 | — |
| linux-x64 | fft-997-complex | reverse | 6 | -5,0 % | -3,8 % | -1,1 % | -0,3 % | +218,8 % | 0 | — |
| linux-x64 | fft-997-complex | AB | 3 | -8,0 % | -6,9 % | -2,4 % | +0,4 % | +11,7 % | 0 | 520/600 → 513/600 |
| linux-x64 | fft-997-complex | BA | 3 | -7,9 % | -5,8 % | -0,9 % | +1,4 % | +2,9 % | 1 | 490/600 → 501/600 |
| linux-x64 | fft-997-complex | rotate | 3 | -6,8 % | -5,2 % | -2,4 % | +0,7 % | -29,0 % | 1 | 511/600 → 522/600 |
| linux-x64 | fft-1025-real | normal | 6 | -2,1 % | -1,1 % | -1,2 % | +0,1 % | -18,7 % | 1 | — |
| linux-x64 | fft-1025-real | reverse | 6 | -1,3 % | -0,9 % | -1,7 % | -2,0 % | -19,8 % | 2 | — |
| linux-x64 | fft-1025-real | AB | 3 | +1,8 % | -0,9 % | -26,8 % | +3,9 % | +1,2 % | 0 | 569/600 → 458/600 |
| linux-x64 | fft-1025-real | BA | 3 | -3,2 % | -2,4 % | -0,8 % | -2,4 % | -4,4 % | 1 | 479/600 → 522/600 |
| linux-x64 | fft-1025-real | rotate | 3 | -2,1 % | -1,2 % | -3,0 % | -1,0 % | +30,5 % | 1 | 496/600 → 483/600 |
| wasm | fft-4096-complex | normal | 6 | +0,8 % | +0,1 % | +1,5 % | +2,1 % | +44,0 % | 6 | — |
| wasm | fft-4096-complex | reverse | 6 | -0,4 % | -0,0 % | +0,5 % | -6,1 % | +28,4 % | 5 | — |
| wasm | fft-4096-complex | AB | 3 | -0,9 % | +1,0 % | +3,2 % | +7,0 % | -17,0 % | 3 | 7/601 → 6/600 |
| wasm | fft-4096-complex | BA | 3 | +0,3 % | +0,7 % | -0,5 % | -5,7 % | -3,5 % | 1 | 8/600 → 11/600 |
| wasm | fft-4096-complex | rotate | 3 | +0,2 % | +1,1 % | -0,2 % | +2,1 % | +20,5 % | 1 | 9/600 → 8/601 |
| wasm | fft-997-complex | normal | 6 | +3,1 % | +3,3 % | +3,2 % | +5,2 % | -6,4 % | 4 | — |
| wasm | fft-997-complex | reverse | 6 | +0,8 % | +1,1 % | +1,8 % | +3,7 % | -2,8 % | 6 | — |
| wasm | fft-997-complex | AB | 3 | +1,9 % | +4,4 % | +4,7 % | +2,9 % | -87,4 % | 3 | 9/600 → 4/600 |
| wasm | fft-997-complex | BA | 3 | +3,1 % | +1,7 % | +2,2 % | +1,1 % | +6,5 % | 3 | 9/600 → 12/600 |
| wasm | fft-997-complex | rotate | 3 | +3,1 % | +2,5 % | +5,8 % | +6,1 % | -4,3 % | 3 | 4/600 → 11/600 |
| wasm | fft-1025-real | normal | 6 | +0,3 % | +0,7 % | +0,3 % | -0,9 % | -25,4 % | 3 | — |
| wasm | fft-1025-real | reverse | 6 | +1,3 % | -0,7 % | -0,1 % | -1,8 % | -11,1 % | 3 | — |
| wasm | fft-1025-real | AB | 3 | +1,0 % | -1,1 % | -2,3 % | -2,9 % | -33,9 % | 1 | 10/600 → 5/600 |
| wasm | fft-1025-real | BA | 3 | +0,0 % | +0,9 % | -5,7 % | +0,4 % | -34,9 % | 1 | 5/600 → 10/600 |
| wasm | fft-1025-real | rotate | 3 | -0,7 % | -0,2 % | -5,5 % | -3,3 % | +63,3 % | 0 | 4/600 → 8/600 |

### Recouvrement des appels par le ramasse-miettes de Node

Pour chaque version, neuf séries isolées de 20 000 appels par scénario, hors chauffe. La colonne complète donne la médiane des neuf P99 et conserve tous les appels. La dernière colonne, descriptive, recalcule ce chiffre sur le seul sous-ensemble sans chevauchement temporel observé. Elle ne sert ni au classement ni au calcul des gains. Les données détaillées figurent dans gc-070.json. Les distributions des neuf séries ne se confondent pas avec les séries appariées des cinq campagnes.

| Édition | FFT | Version | Appels avec GC | Parmi les appels ≥ P99 | P99 complet µs | P99 du sous-ensemble sans GC observé µs |
|---|---|---|---:|---:|---:|---:|
| linux-x64 | fft-4096-complex | 0.69.0 | 4500 / 180000 | 1734 / 1800 | 283.80 | 77.50 |
| linux-x64 | fft-4096-complex | 0.70.0 | 2724 / 180000 | 1470 / 1800 | 272.60 | 78.23 |
| linux-x64 | fft-997-complex | 0.69.0 | 1545 / 180000 | 1521 / 1800 | 108.50 | 82.89 |
| linux-x64 | fft-997-complex | 0.70.0 | 1545 / 180000 | 1536 / 1800 | 101.96 | 81.23 |
| linux-x64 | fft-1025-real | 0.69.0 | 1564 / 180000 | 1544 / 1800 | 108.29 | 77.94 |
| linux-x64 | fft-1025-real | 0.70.0 | 1474 / 180000 | 1463 / 1800 | 98.05 | 77.80 |
| wasm | fft-4096-complex | 0.69.0 | 24 / 180000 | 24 / 1801 | 35.54 | 35.44 |
| wasm | fft-4096-complex | 0.70.0 | 25 / 180000 | 25 / 1801 | 36.58 | 36.51 |
| wasm | fft-997-complex | 0.69.0 | 22 / 180000 | 22 / 1800 | 53.65 | 53.43 |
| wasm | fft-997-complex | 0.70.0 | 27 / 180000 | 27 / 1800 | 54.54 | 54.50 |
| wasm | fft-1025-real | 0.69.0 | 19 / 180000 | 19 / 1800 | 36.12 | 36.07 |
| wasm | fft-1025-real | 0.70.0 | 23 / 180000 | 23 / 1800 | 35.95 | 35.77 |

La commande native inclut la communication par tubes et la construction des tampons par Node. La lecture de contrôle de la matrice suit le chronométrage. Les allocations du programme de contrôle peuvent décaler une collecte vers l’appel suivant. La variabilité restante sans chevauchement et l’effet de l’ordre interdisent d’attribuer tous les pics au GC. WASM exécute ses appels dans le processus. Les formes de transfert et de mise en mémoire sont différentes.

## Contrôle complémentaire des FFT sous Linux ARM64

Le [diagnostic sur trois machines](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52819989930) reprend les huit scénarios de 5 000 appels, deux fois dans chaque sens sur chaque machine. Les trois FFT sont aussi mesurées isolément, avec trois ordres de passage des versions. Comme pour Linux x64, les empreintes des VSIX et moteurs, les échantillons, la version de Node et les résultats numériques sont contrôlés. Les données figurent dans diagnostic-arm.zip et gc-arm-070.json. Le premier essai a échoué avant mesure, le paquet ARM64 provenant d’un artefact distinct du portable.

Sur la FFT native 4 096, le P99 augmente de 196,8 % quand la FFT termine le programme et de 2,7 % quand elle l’ouvre. Le P50 varie de 0,3 % ou moins. Isolément, la médiane des neuf P99 passe de 176,86 à 176,46 µs. Les résultats varient fortement selon l’ordre. Le P99 des séries principales reste publié sans correction.

| Moteur | Cas | Ordre | Séries | Δ P50 | Δ P95 | Δ P99 | Δ P99,9 | Δ maximum | Hausses P99 | GC au P99 |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| linux-arm64 | fft-4096-complex | normal | 6 | +0,3 % | +14,7 % | +196,8 % | +135,4 % | +35,9 % | 4 | — |
| linux-arm64 | fft-4096-complex | reverse | 6 | +0,0 % | +0,5 % | +2,7 % | +0,2 % | +8,9 % | 3 | — |
| linux-arm64 | fft-4096-complex | AB | 3 | +0,3 % | -77,3 % | -3,1 % | +1,4 % | -78,1 % | 1 | 103/150 → 103/150 |
| linux-arm64 | fft-4096-complex | BA | 3 | -0,5 % | -81,3 % | -74,5 % | -30,0 % | +37,3 % | 1 | 107/150 → 58/150 |
| linux-arm64 | fft-4096-complex | rotate | 3 | +0,0 % | +57,6 % | +4,6 % | +0,0 % | -19,7 % | 2 | 144/150 → 145/150 |
| linux-arm64 | fft-997-complex | normal | 6 | -17,7 % | -17,6 % | -13,0 % | +1,2 % | -7,9 % | 0 | — |
| linux-arm64 | fft-997-complex | reverse | 6 | -17,8 % | -17,8 % | -0,3 % | +5,4 % | +29,2 % | 3 | — |
| linux-arm64 | fft-997-complex | AB | 3 | -18,0 % | -17,4 % | -4,2 % | -1,5 % | +4,6 % | 0 | 148/150 → 145/150 |
| linux-arm64 | fft-997-complex | BA | 3 | -18,2 % | -17,8 % | -11,2 % | -5,3 % | -35,3 % | 0 | 144/150 → 147/150 |
| linux-arm64 | fft-997-complex | rotate | 3 | -17,9 % | -17,5 % | +2,5 % | +0,5 % | +215,0 % | 2 | 147/150 → 146/150 |
| linux-arm64 | fft-1025-real | normal | 6 | -35,1 % | -34,5 % | -31,0 % | +5,9 % | +20,4 % | 0 | — |
| linux-arm64 | fft-1025-real | reverse | 6 | -35,9 % | -35,3 % | -1,5 % | -2,1 % | -33,0 % | 2 | — |
| linux-arm64 | fft-1025-real | AB | 3 | -35,5 % | -34,1 % | +8,8 % | -9,1 % | -34,8 % | 2 | 146/150 → 146/150 |
| linux-arm64 | fft-1025-real | BA | 3 | -35,4 % | -35,0 % | +13,1 % | +6,4 % | -35,5 % | 2 | 148/150 → 143/150 |
| linux-arm64 | fft-1025-real | rotate | 3 | -35,8 % | -35,2 % | -5,7 % | +6,5 % | +164,5 % | 1 | 145/150 → 143/150 |
| wasm | fft-4096-complex | normal | 6 | -0,1 % | -0,2 % | +0,3 % | +1,3 % | -6,5 % | 3 | — |
| wasm | fft-4096-complex | reverse | 6 | +0,4 % | -0,2 % | +0,8 % | +7,9 % | -9,3 % | 3 | — |
| wasm | fft-4096-complex | AB | 3 | +0,5 % | -0,4 % | +1,9 % | +25,5 % | +151,5 % | 3 | 3/150 → 2/150 |
| wasm | fft-4096-complex | BA | 3 | +0,7 % | +0,4 % | +2,1 % | +0,5 % | +4,8 % | 3 | 2/150 → 6/150 |
| wasm | fft-4096-complex | rotate | 3 | +0,2 % | +0,2 % | +7,6 % | +1,3 % | -4,1 % | 3 | 2/150 → 4/150 |
| wasm | fft-997-complex | normal | 6 | -0,8 % | -0,8 % | -0,6 % | -4,1 % | -39,6 % | 1 | — |
| wasm | fft-997-complex | reverse | 6 | -0,6 % | -0,8 % | -1,0 % | -7,7 % | -48,8 % | 1 | — |
| wasm | fft-997-complex | AB | 3 | -0,5 % | -0,7 % | -2,2 % | -2,2 % | -72,5 % | 0 | 5/150 → 4/150 |
| wasm | fft-997-complex | BA | 3 | -0,6 % | -0,9 % | +1,2 % | +4,8 % | +161,7 % | 2 | 4/150 → 1/150 |
| wasm | fft-997-complex | rotate | 3 | -0,6 % | -1,0 % | -4,5 % | -19,6 % | -74,0 % | 1 | 9/150 → 2/150 |
| wasm | fft-1025-real | normal | 6 | -0,1 % | -0,5 % | -0,9 % | +7,2 % | -2,4 % | 1 | — |
| wasm | fft-1025-real | reverse | 6 | -0,3 % | -1,4 % | -0,8 % | -6,9 % | +24,4 % | 1 | — |
| wasm | fft-1025-real | AB | 3 | -0,9 % | +8,5 % | +0,1 % | -0,3 % | -15,9 % | 2 | 3/150 → 2/150 |
| wasm | fft-1025-real | BA | 3 | -0,6 % | -0,7 % | -1,4 % | +12,5 % | +162,2 % | 1 | 3/150 → 2/150 |
| wasm | fft-1025-real | rotate | 3 | -0,4 % | +6,5 % | +2,2 % | +1,6 % | -58,4 % | 3 | 4/150 → 1/150 |

Dans les neuf relevés isolés par scénario, 306 appels natifs sur les 450 au moins aussi lents que le P99 de la FFT 4 096 chevauchent une collecte Node en 0.70. La dernière colonne décrit le sous-ensemble sans chevauchement observé. Il s’agit d’une corrélation sur les relevés instrumentés. Elle n’établit pas l’origine des pics du programme complet.

| Édition | FFT | Version | Appels avec GC | Parmi les appels ≥ P99 | P99 complet µs | P99 hors chevauchement µs |
|---|---|---|---:|---:|---:|---:|
| linux-arm64 | fft-4096-complex | 0.69.0 | 1936 / 45000 | 354 / 450 | 176.86 | 44.82 |
| linux-arm64 | fft-4096-complex | 0.70.0 | 1465 / 45000 | 306 / 450 | 176.46 | 43.94 |
| linux-arm64 | fft-997-complex | 0.69.0 | 718 / 45000 | 439 / 450 | 153.41 | 65.07 |
| linux-arm64 | fft-997-complex | 0.70.0 | 595 / 45000 | 438 / 450 | 144.84 | 54.10 |
| linux-arm64 | fft-1025-real | 0.69.0 | 653 / 45000 | 439 / 450 | 152.41 | 51.44 |
| linux-arm64 | fft-1025-real | 0.70.0 | 679 / 45000 | 432 / 450 | 149.34 | 36.91 |
| wasm | fft-4096-complex | 0.69.0 | 7 / 45000 | 7 / 450 | 16.46 | 16.29 |
| wasm | fft-4096-complex | 0.70.0 | 12 / 45000 | 12 / 450 | 17.11 | 16.93 |
| wasm | fft-997-complex | 0.69.0 | 18 / 45000 | 18 / 450 | 38.22 | 37.84 |
| wasm | fft-997-complex | 0.70.0 | 7 / 45000 | 7 / 450 | 36.74 | 36.56 |
| wasm | fft-1025-real | 0.69.0 | 10 / 45000 | 10 / 450 | 23.22 | 23.16 |
| wasm | fft-1025-real | 0.70.0 | 5 / 45000 | 5 / 450 | 30.47 | 30.47 |

## Effet de l’ordre sur la FFT complexe 4 096 Windows

Les séries complémentaires de 20 000 commandes alternent la position du scénario dans la suite longue et l’ordre des deux révisions dans des lancements isolés. AB commence par la 0.69.0 et BA par la 0.70.0, puis les versions alternent. Rotate inverse également cet ordre tous les douze appels. La dernière colonne indique la coïncidence des appels lents avec le ramasse-miettes lorsque l’instrumentation est disponible. Une coïncidence ne démontre pas une causalité.

| Source | Position | Essais | Δ P50 | Δ P95 | P99 µs | Δ P99 | Δ P99,9 | GC au P99 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| GitHub initial | Fin | 3 | -1,0 % | -0,5 % | 200,90 → 169,02 | -3,4 % | +0,7 % | — |
| GitHub initial | Début | 2 | +0,0 % | -0,4 % | 103,25 → 102,75 | -0,7 % | -6,5 % | — |
| PC v24.22.2 | AB | 3 | -1,7 % | +7,5 % | 274,00 → 269,90 | -1,5 % | -10,4 % | 556/600 → 580/600 |
| PC v24.22.2 | BA | 3 | -1,5 % | -1,1 % | 340,50 → 326,11 | -4,2 % | -5,3 % | 515/600 → 515/600 |
| PC v24.22.2 | Début | 3 | -1,7 % | -1,9 % | 187,40 → 183,00 | -2,2 % | -4,5 % | — |
| PC v24.22.2 | Fin | 3 | -1,5 % | -2,0 % | 178,30 → 177,70 | -0,3 % | -2,6 % | — |
| PC v24.22.2 | rotate | 3 | -2,3 % | -21,0 % | 276,20 → 249,80 | -9,6 % | -16,3 % | 587/601 → 569/600 |
| PC v26.15.1 | AB | 3 | -1,5 % | -8,3 % | 177,00 → 183,00 | -0,7 % | +1,4 % | 380/601 → 331/601 |
| PC v26.15.1 | BA | 3 | -1,2 % | +16,6 % | 171,30 → 182,90 | +6,9 % | +0,5 % | 317/600 → 388/600 |
| PC v26.15.1 | Début | 3 | -1,5 % | +0,7 % | 159,40 → 157,40 | -1,3 % | -3,2 % | — |
| PC v26.15.1 | Fin | 3 | -2,4 % | +5,7 % | 156,90 → 151,60 | +6,9 % | -0,1 % | — |
| PC v26.15.1 | rotate | 3 | -2,4 % | -5,4 % | 190,80 → 193,10 | -1,3 % | -3,0 % | 399/601 → 387/600 |

## Canal texte de RustSession

Le scénario répété recalcule une première fois une matrice 256 × 256 et réutilise la réponse silencieuse admissible. Le second modifie à chaque tour un vecteur de 64 sinus. Cinq séries de 5 000 commandes par édition et scénario suivent 500 appels de chauffe. Les réponses JSON reconstruites sont identiques entre versions à chaque appel. Pour le vecteur variable, la trame des 64 valeurs est comparée après chaque commande. Pour la matrice, les confrontations ont lieu de part et d’autre de la série. Ces mesures supplémentaires sont séparées des 108 couples historiques.

Les temps sont en µs. Les changements sont les médianes de cinq variations appariées. Les octets désignent le contenu UTF-8 des réponses, sans l’enveloppe du port. Une chaîne vide a un coût de transmission non nul.

| Cible | Entrée | P50 | P95 | P99 | P99,9 | Max absolu | Références courtes | Octets UTF-8 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| wasm | repeat | -1,2 % | +0,2 % | -1,9 % | +2,1 % | 3374.8 → 3538.9 | 25000 / 25000 | 5775000 → 0 |
| wasm | changing | -2,0 % | -2,1 % | -1,6 % | +3,9 % | 2988.1 → 1168.1 | 25000 / 25000 | 2375000 → 0 |
| linux-x64 | repeat | -0,5 % | +0,0 % | +1,9 % | -27,0 % | 1976.5 → 1972.5 | 25000 / 25000 | 5775000 → 0 |
| linux-x64 | changing | -2,0 % | -0,4 % | +0,1 % | +6,7 % | 2130.5 → 2651.8 | 25000 / 25000 | 2375000 → 0 |
| darwin-arm64 | repeat | -1,4 % | +0,1 % | -1,1 % | +19,0 % | 1535.0 → 2288.5 | 25000 / 25000 | 5775000 → 0 |
| darwin-arm64 | changing | -3,6 % | -3,2 % | +2,0 % | -3,5 % | 5037.5 → 4096.2 | 25000 / 25000 | 2375000 → 0 |
| darwin-x64 | repeat | -0,1 % | -0,7 % | -5,4 % | +9,2 % | 12385.6 → 38416.3 | 25000 / 25000 | 5775000 → 0 |
| darwin-x64 | changing | -2,5 % | -2,1 % | -1,6 % | +22,0 % | 52238.8 → 42534.1 | 25000 / 25000 | 2375000 → 0 |
| linux-arm64 | repeat | -1,2 % | -2,1 % | -4,9 % | -6,1 % | 1999.7 → 1861.8 | 25000 / 25000 | 5775000 → 0 |
| linux-arm64 | changing | -2,0 % | -2,3 % | -5,0 % | -4,7 % | 2318.1 → 1482.5 | 25000 / 25000 | 2375000 → 0 |
| win32-x64 | repeat | -0,5 % | -0,5 % | -1,3 % | +7,6 % | 2033.1 → 2276.9 | 25000 / 25000 | 5775000 → 0 |
| win32-x64 | changing | -2,9 % | -2,8 % | -3,4 % | -6,7 % | 1681.6 → 3280.2 | 25000 / 25000 | 2375000 → 0 |

## Matrices reconstruites dans le worker Windows

Le parcours bands demande à chaque commande de construire A et B de taille 128 × 128 avec sinus et cosinus, modifie trois cellules de A puis calcule le produit. Le P95 des cinq paires Windows sur GitHub varie de -1,0 %. Sur le PC, cinq passages avec une paire neuve à chaque fois donnent -4,8 % sous Node 24.22.2 et -0,4 % sous Node 26.15.1. Pour columns055, les écarts sont de -2,0 % sur GitHub, -3,8 % et +2,1 % sur ce PC.

Un diagnostic complémentaire modifie les entrées préparées, avec 20 tours de chauffe puis 800 commandes instrumentées par paire. Chaque sortie est comparée en binaire. Les colonnes ci-dessous sont les médianes de cinq écarts appariés du P95 des commandes, en incluant le worker.

| Préparation | Node 24.22.2 | Node 26.15.1 |
|---|---:|---:|
| Reconstruction de A et B, trois écritures, produit | +1,1 % | -4,7 % |
| Reconstruction de A seule, trois écritures, produit | -5,3 % | -5,8 % |
| Reconstruction de B seule, trois écritures, produit | -7,9 % | -5,2 % |
| Réutilisation des deux entrées, trois écritures, produit | -3,1 % | -9,2 % |
| Préparation des deux entrées avec lecture de deux scalaires | -0,7 % | -0,5 % |

Les deux versions emploient la même vérification de la trace d’édition du calcul précédent. Les mesures comparent le parcours complet, avec analyse des instructions et exécution. Elles ne permettent pas d’isoler une modification du noyau de multiplication.

## Décomposition des plus grands pics observés

Pour les workers, chaque ligne donne le maximum des cinq séries instrumentées du scénario choisi en µs. Les intervalles proviennent du même appel. IPC inclut l’attente du processus. Les temps arrondis peuvent présenter un écart de quelques microsecondes. Le rapport interactif fournit les 180 paires de profils.

| Cible | Scénario | Version | Total | Aller | File | Encodage | Rust | IPC | Décodage | Retour |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | bands | 0.69.0 | 15977 | 19 | — | 11 | 162 | — | 12 | 15773 |
| wasm | bands | 0.70.0 | 3037 | 2604 | — | 17 | 265 | — | 21 | 131 |
| wasm | columns055 | 0.69.0 | 13111 | 23 | — | 12 | 12923 | — | 24 | 128 |
| wasm | columns055 | 0.70.0 | 5944 | 5754 | — | 14 | 98 | — | 12 | 66 |
| wasm | primefft | 0.69.0 | 14629 | 14 | — | 8 | 139 | — | 8 | 14461 |
| wasm | primefft | 0.70.0 | 4160 | 1996 | — | 28 | 172 | — | 17 | 1946 |
| win32-x64 | bands | 0.69.0 | 2877 | 36 | 1 | 7 | 71 | 494 | 11 | 2258 |
| win32-x64 | bands | 0.70.0 | 3268 | 28 | 1 | 6 | 93 | 532 | 15 | 2593 |
| win32-x64 | columns055 | 0.69.0 | 4620 | 3848 | 2 | 17 | 105 | 165 | 15 | 468 |
| win32-x64 | columns055 | 0.70.0 | 2871 | 2363 | 1 | 16 | 64 | 373 | 10 | 44 |
| win32-x64 | primefft | 0.69.0 | 1612 | 120 | 1 | 19 | 83 | 249 | 51 | 1091 |
| win32-x64 | primefft | 0.70.0 | 849 | 75 | 1 | 47 | 96 | 432 | 123 | 75 |
| linux-x64 | bands | 0.69.0 | 1694 | 140 | 1 | 20 | 67 | 128 | 33 | 1306 |
| linux-x64 | bands | 0.70.0 | 2147 | 18 | 1 | 5 | 36 | 2042 | 10 | 35 |
| linux-x64 | columns055 | 0.69.0 | 8287 | 6457 | 1 | 12 | 76 | 430 | 14 | 1296 |
| linux-x64 | columns055 | 0.70.0 | 3074 | 59 | 1 | 17 | 59 | 2040 | 21 | 877 |
| linux-x64 | primefft | 0.69.0 | 1312 | 116 | 1 | 24 | 74 | 117 | 41 | 939 |
| linux-x64 | primefft | 0.70.0 | 479 | 12 | 0 | 2 | 28 | 395 | 5 | 37 |
| linux-arm64 | bands | 0.69.0 | 2001 | 117 | 1 | 29 | 80 | 154 | 35 | 1586 |
| linux-arm64 | bands | 0.70.0 | 913 | 581 | 1 | 21 | 69 | 150 | 8 | 83 |
| linux-arm64 | columns055 | 0.69.0 | 8117 | 6476 | 2 | 15 | 64 | 1439 | 15 | 105 |
| linux-arm64 | columns055 | 0.70.0 | 2056 | 1654 | 1 | 44 | 75 | 178 | 27 | 75 |
| linux-arm64 | primefft | 0.69.0 | 1897 | 136 | 1 | 27 | 88 | 162 | 29 | 1455 |
| linux-arm64 | primefft | 0.70.0 | 845 | 39 | 1 | 18 | 63 | 652 | 9 | 63 |
| darwin-x64 | bands | 0.69.0 | 2479 | 616 | 193 | 20 | 403 | 1052 | 15 | 179 |
| darwin-x64 | bands | 0.70.0 | 5272 | 640 | 3 | 22 | 149 | 3072 | 22 | 1364 |
| darwin-x64 | columns055 | 0.69.0 | 107423 | 1302 | 2 | 23 | 129 | 104626 | 25 | 1315 |
| darwin-x64 | columns055 | 0.70.0 | 12803 | 841 | 2 | 1783 | 164 | 7809 | 789 | 1415 |
| darwin-x64 | primefft | 0.69.0 | 27157 | 84 | 1 | 11 | 26063 | 503 | 28 | 467 |
| darwin-x64 | primefft | 0.70.0 | 5730 | 198 | 9 | 89 | 686 | 4279 | 137 | 332 |
| darwin-arm64 | bands | 0.69.0 | 1823 | 73 | 3 | 34 | 1286 | 223 | 41 | 164 |
| darwin-arm64 | bands | 0.70.0 | 1170 | 122 | 3 | 34 | 107 | 263 | 114 | 526 |
| darwin-arm64 | columns055 | 0.69.0 | 10172 | 8775 | 2 | 20 | 138 | 1043 | 32 | 161 |
| darwin-arm64 | columns055 | 0.70.0 | 2685 | 15 | 1 | 15 | 158 | 2246 | 16 | 235 |
| darwin-arm64 | primefft | 0.69.0 | 16906 | 16 | 1 | 15 | 15409 | 1312 | 33 | 120 |
| darwin-arm64 | primefft | 0.70.0 | 1275 | 8 | 0 | 3 | 53 | 1117 | 16 | 78 |

Pour la sortie texte, chaque ligne donne le maximum après échauffement sur 160 lots par profil en ms. La colonne texte mesure l’écart entre fin de commande et observation du texte. Les intervalles peuvent se chevaucher.

| Profil | Mode | Version | Total | Commande | Texte | Rendu |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| finalN | native | 0.70.0 | 59,451 | 1,417 | 45,234 | 12,800 |
| bothN | native | 0.69.0 | 56,013 | 1,068 | 36,246 | 18,700 |
| bothW | wasm | 0.69.0 | 68,516 | 0,965 | 54,851 | 12,700 |
| finalW | wasm | 0.70.0 | 78,876 | 4,189 | 62,887 | 11,800 |
| finalW2 | wasm | 0.70.0 | 358,802 | 10,692 | 337,709 | 10,400 |
| bothW2 | wasm | 0.69.0 | 69,944 | 4,709 | 43,135 | 22,100 |
| bothN2 | native | 0.69.0 | 54,206 | 0,662 | 40,444 | 13,100 |
| finalN2 | native | 0.70.0 | 55,890 | 1,448 | 40,442 | 14,000 |
| finalN3 | native | 0.70.0 | 53,586 | 0,848 | 39,538 | 13,200 |
| bothN3 | native | 0.69.0 | 81,555 | 0,687 | 67,068 | 13,800 |
| bothW3 | wasm | 0.69.0 | 63,380 | 1,546 | 54,034 | 7,800 |
| finalW3 | wasm | 0.70.0 | 52,814 | 1,086 | 38,728 | 13,000 |

## Windows, séries complémentaires du worker sur réponse réutilisable

Node 26.15.1, cinq paires de 20 000 appels par mode, 500 échauffements par session. Les deux versions alternent à chaque tour. Les mentions objet et texte correspondent au message structuré historique et au protocole court de RustSession. La trace ajoute des horodatages à un message structuré. Ce cas répète un script fermé et silencieux sur matrices 256 × 256. Il mesure le trajet du message et la restitution de métadonnées en cache. Il ne chronomètre pas un nouveau produit à chaque appel. Les matrices sont lues hors série avant et après. Les six éditions conservent le protocole historique dans les cinq campagnes principales.

| Moteur | Message | P50 (µs) | P95 | P99 | P99,9 | Max absolu | ≥ 1 ms | Dont recouvrement GC parent |
|---|---|---:|---:|---:|---:|---:|---:|
| native | object | 23,30 → 23,20 | 67,90 → 70,60 | 141,71 → 196,92 | 511,93 → 724,22 | 43484,60 → 32179,00 | 70 → 92 | 1 → 2 |
| native | text | 17,80 → 17,70 | 45,60 → 46,70 | 112,91 → 111,30 | 273,61 → 339,50 | 4804,00 → 5077,00 | 29 → 35 | 0 → 1 |
| native | trace | 28,30 → 28,40 | 89,70 → 84,00 | 208,51 → 194,50 | 623,50 → 702,31 | 11294,10 → 11293,70 | 49 → 45 | 5 → 1 |
| wasm | object | 23,10 → 23,00 | 59,80 → 63,00 | 126,60 → 131,60 | 473,90 → 336,01 | 4210,60 → 2300,10 | 42 → 41 | 3 → 2 |
| wasm | text | 20,10 → 19,80 | 54,80 → 52,41 | 112,90 → 106,70 | 426,71 → 388,63 | 6225,10 → 4778,60 | 14 → 13 | 0 → 0 |
| wasm | trace | 23,30 → 23,40 | 64,91 → 67,91 | 128,50 → 136,21 | 338,91 → 408,43 | 1601,80 → 2896,00 | 8 → 16 | 1 → 4 |

Les quatre matrices sont archivées. Les 65 536 coefficients sont identiques octet pour octet entre versions pour chaque moteur. Les empreintes natives et portables diffèrent entre moteurs. Écart absolu maximal de 4.885e-15 entre les deux tableaux de doubles.
Sur les 1 000 appels tracés les plus lents de chaque moteur 0.70, la plus longue phase est le transfert aller ou retour pour 997 appels en natif et 1 000 en portable. Les transferts incluent le temps de planification des threads.

Les chevauchements ne concernent que les collectes observables dans le processus parent. Ils ne mesurent pas les collectes de l’isolate worker et n’attribuent pas la cause du pic. Les surcoûts de la trace interdisent de soustraire sa durée de celle des autres séries.

## Latences extrêmes sur les six éditions

Le décompte porte sur les cinq campagnes complètes, hors échauffement. Les seuils absolus restent fixes entre versions. Chaque ligne donne les effectifs cumulés par version et le pire temps réellement observé en ms. Les valeurs sont dans l’ordre 0.68 → 0.69. Le compteur à 1 ms n’est pas une garantie de temps réel. Les maxima sont sensibles à une seule interruption.

| Édition | Scénario | Appels par version | ≥ 0,5 ms | ≥ 1 ms | ≥ 5 ms | Pire durée (ms) |
|---|---|---:|---:|---:|---:|---:|
| wasm | fft-4096-complex | 100000 | 1 → 4 | 0 → 3 | 0 → 0 | 0,604 → 2,417 |
| wasm | fft-1025-real | 100000 | 1 → 0 | 0 → 0 | 0 → 0 | 0,554 → 0,260 |
| wasm | fft-997-complex | 100000 | 0 → 0 | 0 → 0 | 0 → 0 | 0,284 → 0,415 |
| wasm | shape-384x64x32 | 100000 | 1 → 3 | 0 → 1 | 0 → 0 | 0,696 → 1,159 |
| wasm | repeat-large | 5000 | 11 → 8 | 5 → 5 | 0 → 0 | 3,496 → 3,389 |
| wasm | variable-primefft | 5000 | 29 → 27 | 20 → 13 | 4 → 2 | 8,491 → 11,008 |
| wasm | variable-bands | 5000 | 23 → 17 | 16 → 14 | 4 → 2 | 7,776 → 6,631 |
| wasm | variable-columns055 | 5000 | 18 → 22 | 13 → 15 | 6 → 3 | 7,721 → 5,867 |
| wasm | repeat-power | 5000 | 9 → 8 | 0 → 0 | 0 → 0 | 0,848 → 0,913 |
| wasm | repeat-singular | 5000 | 6 → 8 | 0 → 0 | 0 → 0 | 0,855 → 0,873 |
| linux-x64 | fft-4096-complex | 100000 | 13 → 11 | 4 → 2 | 0 → 0 | 2,985 → 1,055 |
| linux-x64 | fft-1025-real | 100000 | 16 → 7 | 0 → 0 | 0 → 0 | 0,914 → 0,898 |
| linux-x64 | fft-997-complex | 100000 | 13 → 7 | 2 → 2 | 0 → 0 | 2,941 → 2,824 |
| linux-x64 | shape-384x64x32 | 100000 | 16 → 13 | 4 → 4 | 0 → 0 | 2,358 → 2,717 |
| linux-x64 | repeat-large | 5000 | 12 → 7 | 5 → 5 | 0 → 0 | 1,894 → 1,888 |
| linux-x64 | variable-primefft | 5000 | 10 → 3 | 4 → 0 | 0 → 0 | 1,484 → 0,787 |
| linux-x64 | variable-bands | 5000 | 10 → 7 | 3 → 4 | 0 → 3 | 4,646 → 11,230 |
| linux-x64 | variable-columns055 | 5000 | 8 → 10 | 5 → 3 | 0 → 1 | 4,564 → 5,422 |
| linux-x64 | repeat-power | 5000 | 2 → 3 | 0 → 0 | 0 → 0 | 0,552 → 0,589 |
| linux-x64 | repeat-singular | 5000 | 2 → 3 | 0 → 0 | 0 → 0 | 0,688 → 0,633 |
| darwin-arm64 | fft-4096-complex | 100000 | 167 → 184 | 59 → 70 | 2 → 5 | 10,903 → 7,095 |
| darwin-arm64 | fft-1025-real | 100000 | 216 → 161 | 57 → 52 | 1 → 0 | 6,093 → 4,720 |
| darwin-arm64 | fft-997-complex | 100000 | 314 → 281 | 96 → 99 | 7 → 9 | 21,390 → 16,638 |
| darwin-arm64 | shape-384x64x32 | 100000 | 385 → 355 | 125 → 107 | 11 → 8 | 33,658 → 26,721 |
| darwin-arm64 | repeat-large | 5000 | 9 → 10 | 6 → 5 | 0 → 0 | 2,005 → 1,631 |
| darwin-arm64 | variable-primefft | 5000 | 110 → 124 | 19 → 19 | 0 → 0 | 3,431 → 2,632 |
| darwin-arm64 | variable-bands | 5000 | 163 → 155 | 27 → 26 | 0 → 3 | 4,374 → 8,077 |
| darwin-arm64 | variable-columns055 | 5000 | 83 → 57 | 10 → 4 | 1 → 0 | 5,293 → 4,213 |
| darwin-arm64 | repeat-power | 5000 | 5 → 6 | 3 → 1 | 0 → 0 | 1,867 → 2,186 |
| darwin-arm64 | repeat-singular | 5000 | 23 → 20 | 8 → 10 | 0 → 0 | 2,992 → 3,275 |
| darwin-x64 | fft-4096-complex | 100000 | 4241 → 3980 | 1063 → 1007 | 100 → 85 | 773,414 → 143,643 |
| darwin-x64 | fft-1025-real | 100000 | 4953 → 4959 | 1581 → 1556 | 132 → 164 | 186,536 → 135,886 |
| darwin-x64 | fft-997-complex | 100000 | 3856 → 3685 | 1223 → 1161 | 97 → 80 | 472,934 → 114,930 |
| darwin-x64 | shape-384x64x32 | 100000 | 5705 → 5767 | 1519 → 1571 | 149 → 159 | 505,512 → 213,924 |
| darwin-x64 | repeat-large | 5000 | 164 → 173 | 39 → 36 | 6 → 1 | 146,455 → 6,007 |
| darwin-x64 | variable-primefft | 5000 | 3430 → 3238 | 99 → 102 | 0 → 2 | 4,272 → 7,227 |
| darwin-x64 | variable-bands | 5000 | 4532 → 4400 | 643 → 560 | 14 → 10 | 31,501 → 319,106 |
| darwin-x64 | variable-columns055 | 5000 | 3597 → 3429 | 116 → 104 | 2 → 0 | 7,560 → 3,718 |
| darwin-x64 | repeat-power | 5000 | 157 → 165 | 67 → 66 | 3 → 1 | 7,521 → 5,774 |
| darwin-x64 | repeat-singular | 5000 | 20 → 17 | 5 → 2 | 0 → 0 | 1,634 → 1,751 |
| linux-arm64 | fft-4096-complex | 100000 | 9 → 12 | 5 → 1 | 0 → 0 | 2,121 → 2,139 |
| linux-arm64 | fft-1025-real | 100000 | 5 → 1 | 2 → 0 | 0 → 0 | 1,087 → 0,877 |
| linux-arm64 | fft-997-complex | 100000 | 5 → 4 | 1 → 0 | 0 → 0 | 1,964 → 0,871 |
| linux-arm64 | shape-384x64x32 | 100000 | 14 → 17 | 8 → 7 | 0 → 0 | 2,359 → 3,155 |
| linux-arm64 | repeat-large | 5000 | 9 → 9 | 5 → 5 | 0 → 0 | 1,983 → 1,896 |
| linux-arm64 | variable-primefft | 5000 | 12 → 6 | 4 → 0 | 0 → 0 | 1,693 → 0,899 |
| linux-arm64 | variable-bands | 5000 | 15 → 14 | 5 → 2 | 0 → 1 | 4,397 → 8,399 |
| linux-arm64 | variable-columns055 | 5000 | 13 → 10 | 4 → 0 | 0 → 0 | 1,304 → 0,889 |
| linux-arm64 | repeat-power | 5000 | 3 → 6 | 0 → 1 | 0 → 0 | 0,750 → 1,394 |
| linux-arm64 | repeat-singular | 5000 | 5 → 2 | 0 → 0 | 0 → 0 | 0,724 → 0,785 |
| win32-x64 | fft-4096-complex | 100000 | 3 → 2 | 1 → 1 | 0 → 0 | 1,454 → 1,422 |
| win32-x64 | fft-1025-real | 100000 | 2 → 5 | 1 → 1 | 0 → 0 | 1,351 → 1,104 |
| win32-x64 | fft-997-complex | 100000 | 1 → 1 | 0 → 1 | 0 → 0 | 0,582 → 1,210 |
| win32-x64 | shape-384x64x32 | 100000 | 6 → 3 | 2 → 1 | 0 → 0 | 1,167 → 1,070 |
| win32-x64 | repeat-large | 5000 | 12 → 8 | 5 → 5 | 0 → 0 | 2,314 → 2,049 |
| win32-x64 | variable-primefft | 5000 | 16 → 9 | 4 → 0 | 0 → 0 | 1,401 → 0,816 |
| win32-x64 | variable-bands | 5000 | 26 → 27 | 5 → 6 | 0 → 1 | 3,285 → 6,734 |
| win32-x64 | variable-columns055 | 5000 | 23 → 17 | 10 → 7 | 2 → 0 | 8,464 → 3,382 |
| win32-x64 | repeat-power | 5000 | 4 → 4 | 0 → 0 | 0 → 0 | 0,683 → 0,692 |
| win32-x64 | repeat-singular | 5000 | 3 → 2 | 0 → 0 | 0 → 0 | 0,594 → 0,719 |

## Séries détaillées en microsecondes


### wasm

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 5,700 → 5,800 | +1,8 % | 10,800 → 11,000 | 14,205 → 14,300 | +0,7 % | 26,801 → 26,603 | +3,2 % | 135,124 → 114,221 | 2526,500 → 3557,900 | +40,8 % | 3 |
| critical | rows-3-auto | 23,200 → 23,300 | +1,2 % | 28,100 → 28,500 | 31,900 → 32,805 | +0,4 % | 50,900 → 52,206 | +2,6 % | 68,900 → 78,409 | 166,100 → 166,500 | -2,8 % | 3 |
| critical | shape-256x256x256 | 33,000 → 32,600 | +0,4 % | 39,200 → 38,900 | 43,405 → 43,505 | +0,4 % | 59,604 → 63,004 | +2,0 % | 76,700 → 96,305 | 178,200 → 278,000 | -14,8 % | 4 |
| critical | shape-384x64x32 | 7,000 → 7,500 | +1,6 % | 10,300 → 11,200 | 11,600 → 12,600 | +1,7 % | 22,401 → 22,001 | -1,7 % | 46,705 → 47,601 | 316,700 → 115,900 | -31,8 % | 3 |
| critical | shape-512x64x32 | 7,800 → 8,800 | +0,0 % | 11,200 → 12,300 | 12,500 → 13,700 | +0,7 % | 23,903 → 21,209 | -1,5 % | 46,703 → 46,406 | 132,500 → 124,200 | -12,6 % | 4 |
| critical | fft-997-complex | 27,300 → 27,300 | +0,7 % | 31,400 → 31,800 | 45,615 → 45,305 | +0,6 % | 63,001 → 62,002 | -0,0 % | 91,103 → 92,401 | 187,200 → 243,400 | -9,9 % | 3 |
| critical | fft-1025-real | 14,200 → 14,100 | -0,0 % | 16,300 → 16,400 | 21,200 → 20,700 | +0,7 % | 39,403 → 38,001 | -4,2 % | 62,100 → 63,301 | 488,900 → 182,300 | +56,5 % | 3 |
| critical | fft-4096-complex | 13,500 → 13,400 | +0,0 % | 17,300 → 18,400 | 21,500 → 21,500 | +0,4 % | 35,403 → 34,101 | -3,7 % | 62,203 → 62,500 | 375,100 → 1689,800 | -14,5 % | 3 |
| tails | shape-384x64x32 | 7,300 → 7,300 | +1,5 % | 12,100 → 12,400 | 13,600 → 13,900 | -0,8 % | 28,800 → 28,701 | +1,5 % | 51,800 → 55,700 | 696,300 → 1158,700 | +53,7 % | 2 |
| tails | fft-997-complex | 26,800 → 27,100 | +2,9 % | 29,400 → 29,800 | 39,605 → 39,500 | +3,8 % | 58,702 → 59,301 | +3,4 % | 80,501 → 91,301 | 283,600 → 415,300 | +52,2 % | 4 |
| tails | fft-1025-real | 13,500 → 13,500 | +0,0 % | 15,100 → 15,100 | 18,005 → 17,100 | +0,6 % | 35,003 → 35,200 | -0,8 % | 61,900 → 62,901 | 553,900 → 259,800 | -7,0 % | 3 |
| tails | fft-4096-complex | 12,400 → 12,400 | +0,7 % | 15,400 → 15,300 | 18,900 → 19,000 | +0,5 % | 37,700 → 37,700 | -0,3 % | 63,100 → 63,500 | 604,100 → 2417,100 | +87,3 % | 5 |
| worker | repeat-large | 50,000 → 50,000 | +0,0 % | 69,000 → 65,000 | 84,000 → 79,050 | -3,4 % | 133,040 → 123,010 | -6,9 % | 536,100 → 452,742 | 3496,000 → 3389,000 | -1,6 % | 2 |
| worker | repeat-power | 50,000 → 50,000 | +0,0 % | 62,000 → 59,000 | 74,050 → 70,050 | -5,4 % | 114,010 → 102,010 | -10,5 % | 551,082 → 524,140 | 848,000 → 913,000 | +4,9 % | 0 |
| worker | repeat-singular | 50,000 → 51,000 | +0,0 % | 66,000 → 65,000 | 75,050 → 76,000 | +1,3 % | 121,010 → 111,070 | -3,3 % | 451,404 → 503,107 | 855,000 → 873,000 | +1,1 % | 3 |
| worker | variable-bands | 144,000 → 142,000 | -0,7 % | 201,000 → 202,000 | 223,000 → 223,050 | +0,0 % | 292,110 → 284,040 | -0,5 % | 4833,826 → 2721,141 | 7776,000 → 6631,000 | -33,6 % | 3 |
| worker | variable-primefft | 137,000 → 137,000 | +0,0 % | 223,000 → 218,000 | 251,000 → 246,050 | -0,8 % | 339,110 → 318,340 | -6,0 % | 2238,259 → 1724,622 | 8491,000 → 11008,000 | -50,0 % | 2 |
| worker | variable-columns055 | 125,000 → 124,000 | -0,8 % | 190,000 → 185,100 | 208,050 → 206,050 | +0,7 % | 269,050 → 263,000 | -0,5 % | 2404,322 → 3211,036 | 7721,000 → 5867,000 | +1,8 % | 3 |

### win32-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 50,500 → 50,700 | +0,2 % | 64,100 → 64,000 | 73,610 → 73,405 | -0,3 % | 100,304 → 97,700 | +1,3 % | 236,114 → 236,106 | 815,500 → 412,700 | -4,3 % | 2 |
| critical | rows-3-auto | 65,400 → 66,800 | +0,2 % | 92,400 → 93,010 | 139,905 → 138,510 | +1,0 % | 208,101 → 203,704 | -0,3 % | 246,110 → 254,104 | 938,800 → 1729,600 | +4,1 % | 3 |
| critical | shape-256x256x256 | 89,600 → 89,400 | +0,0 % | 120,000 → 118,600 | 145,410 → 140,030 | +0,5 % | 206,002 → 209,104 | -2,6 % | 254,408 → 257,506 | 1171,000 → 461,900 | -34,9 % | 3 |
| critical | shape-384x64x32 | 51,600 → 51,900 | +0,2 % | 72,400 → 72,900 | 84,315 → 88,310 | +0,3 % | 174,702 → 182,507 | +3,3 % | 245,606 → 252,408 | 413,400 → 489,200 | +19,0 % | 3 |
| critical | shape-512x64x32 | 53,300 → 53,400 | +0,2 % | 76,400 → 74,710 | 100,905 → 101,710 | +0,8 % | 184,001 → 187,902 | +2,1 % | 219,401 → 238,300 | 1162,400 → 671,400 | +2,1 % | 3 |
| critical | fft-997-complex | 62,400 → 60,400 | -4,8 % | 78,800 → 76,410 | 88,210 → 86,000 | -2,5 % | 132,400 → 127,400 | -0,7 % | 225,708 → 224,607 | 319,000 → 1872,400 | +8,6 % | 1 |
| critical | fft-1025-real | 57,900 → 57,000 | -1,7 % | 74,510 → 73,500 | 85,000 → 83,015 | -1,0 % | 125,606 → 130,903 | -1,1 % | 221,101 → 212,603 | 629,900 → 1198,200 | +25,5 % | 0 |
| critical | fft-4096-complex | 59,200 → 59,400 | -0,4 % | 80,000 → 78,610 | 96,510 → 90,105 | -6,6 % | 180,703 → 113,901 | -22,8 % | 287,705 → 259,125 | 17310,300 → 2003,800 | -64,9 % | 2 |
| tails | shape-384x64x32 | 53,600 → 53,500 | -0,4 % | 74,200 → 74,500 | 88,005 → 88,600 | -2,5 % | 212,900 → 206,201 | -0,9 % | 264,001 → 262,001 | 1167,100 → 1069,800 | -19,1 % | 1 |
| tails | fft-997-complex | 62,200 → 59,900 | -4,6 % | 78,000 → 74,600 | 87,300 → 84,800 | -2,5 % | 126,603 → 125,601 | -3,7 % | 265,901 → 252,300 | 581,900 → 1209,600 | +27,0 % | 0 |
| tails | fft-1025-real | 58,100 → 56,900 | -2,1 % | 73,600 → 72,500 | 82,300 → 81,500 | -1,2 % | 123,001 → 112,501 | -2,0 % | 266,402 → 258,100 | 1350,600 → 1104,100 | +41,7 % | 0 |
| tails | fft-4096-complex | 56,300 → 56,300 | -0,2 % | 76,200 → 76,300 | 87,905 → 87,800 | -0,5 % | 175,001 → 149,610 | -2,1 % | 262,202 → 264,001 | 1454,300 → 1421,700 | -23,4 % | 0 |
| worker | repeat-large | 49,000 → 49,000 | +0,0 % | 61,000 → 63,000 | 78,050 → 81,000 | +1,2 % | 113,020 → 118,050 | -0,1 % | 769,546 → 459,688 | 2314,000 → 2049,000 | -0,4 % | 3 |
| worker | repeat-power | 49,000 → 48,000 | +0,0 % | 60,000 → 59,100 | 70,000 → 69,050 | -0,1 % | 104,020 → 101,000 | -7,6 % | 446,131 → 403,056 | 683,000 → 692,000 | -5,0 % | 2 |
| worker | repeat-singular | 50,000 → 50,000 | +0,0 % | 63,000 → 64,000 | 74,050 → 78,000 | +3,4 % | 120,010 → 108,020 | -3,9 % | 371,206 → 363,103 | 594,000 → 719,000 | +10,5 % | 4 |
| worker | variable-bands | 180,000 → 175,000 | -2,8 % | 253,000 → 252,000 | 270,050 → 273,050 | -1,0 % | 378,010 → 342,070 | +4,1 % | 698,973 → 720,020 | 3285,000 → 6734,000 | +16,0 % | 2 |
| worker | variable-primefft | 154,000 → 153,000 | -0,8 % | 221,000 → 223,100 | 253,050 → 261,000 | +3,1 % | 341,080 → 325,130 | +4,7 % | 696,292 → 544,008 | 1401,000 → 816,000 | -46,1 % | 3 |
| worker | variable-columns055 | 174,000 → 172,000 | -1,1 % | 240,200 → 243,100 | 276,050 → 270,000 | -2,0 % | 367,100 → 351,050 | -3,9 % | 2594,400 → 964,939 | 8464,000 → 3382,000 | -28,4 % | 1 |

### linux-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 23,715 → 23,816 | +0,4 % | 34,853 → 35,405 | 37,868 → 38,151 | +0,7 % | 53,845 → 53,351 | -1,8 % | 221,213 → 244,861 | 2764,749 → 1139,378 | -49,3 % | 3 |
| critical | rows-3-auto | 40,114 → 40,894 | -0,7 % | 56,952 → 58,053 | 98,543 → 99,364 | +0,8 % | 186,408 → 195,877 | +4,0 % | 297,462 → 290,013 | 622,541 → 1610,944 | +95,4 % | 4 |
| critical | shape-256x256x256 | 64,861 → 64,801 | -0,1 % | 81,607 → 82,616 | 98,590 → 112,488 | +1,1 % | 198,202 → 216,512 | -1,0 % | 317,523 → 312,757 | 6369,120 → 2965,060 | -49,9 % | 3 |
| critical | shape-384x64x32 | 27,972 → 27,882 | +0,8 % | 41,071 → 42,006 | 54,770 → 55,136 | -0,0 % | 162,142 → 165,199 | +1,1 % | 278,221 → 288,967 | 2249,234 → 911,566 | -19,0 % | 2 |
| critical | shape-512x64x32 | 35,836 → 35,699 | +0,8 % | 47,464 → 46,225 | 109,843 → 107,693 | -1,8 % | 186,482 → 167,148 | -1,4 % | 297,647 → 257,967 | 901,563 → 407,735 | -16,9 % | 1 |
| critical | fft-997-complex | 41,322 → 39,354 | -6,0 % | 45,266 → 41,796 | 49,284 → 46,744 | -5,2 % | 67,172 → 61,273 | -2,7 % | 190,610 → 163,100 | 661,884 → 1010,377 | +0,7 % | 1 |
| critical | fft-1025-real | 27,462 → 27,011 | +3,1 % | 40,667 → 41,907 | 45,211 → 47,428 | -0,9 % | 62,437 → 110,247 | +1,6 % | 162,252 → 256,749 | 959,289 → 1078,131 | +4,0 % | 2 |
| critical | fft-4096-complex | 29,214 → 32,611 | +1,8 % | 40,107 → 39,804 | 43,806 → 44,622 | -5,4 % | 112,801 → 104,429 | -45,2 % | 266,979 → 299,520 | 3105,068 → 1463,410 | -58,7 % | 2 |
| tails | shape-384x64x32 | 35,395 → 35,303 | +0,6 % | 42,572 → 42,968 | 54,928 → 63,996 | +2,0 % | 188,787 → 190,425 | +0,1 % | 284,355 → 277,026 | 2357,752 → 2716,991 | -37,5 % | 4 |
| tails | fft-997-complex | 30,235 → 28,814 | -5,4 % | 45,537 → 43,849 | 48,748 → 47,196 | -3,5 % | 74,526 → 71,107 | -3,4 % | 263,281 → 269,774 | 2940,646 → 2823,894 | -4,0 % | 1 |
| tails | fft-1025-real | 37,349 → 36,490 | -2,7 % | 42,599 → 42,079 | 46,431 → 46,642 | -1,2 % | 63,517 → 80,433 | +6,3 % | 261,460 → 241,942 | 913,673 → 897,973 | -3,6 % | 1 |
| tails | fft-4096-complex | 29,254 → 27,317 | -4,1 % | 42,179 → 40,550 | 52,934 → 46,271 | -3,6 % | 140,495 → 162,605 | -14,0 % | 290,022 → 295,823 | 2984,894 → 1055,436 | +4,6 % | 1 |
| worker | repeat-large | 28,000 → 22,000 | +0,0 % | 41,000 → 40,000 | 45,000 → 45,000 | +0,0 % | 64,010 → 67,020 | -5,5 % | 563,149 → 482,778 | 1894,000 → 1888,000 | -0,4 % | 2 |
| worker | repeat-power | 35,000 → 35,000 | +0,0 % | 40,000 → 41,000 | 44,050 → 44,000 | +0,0 % | 54,010 → 57,010 | -6,6 % | 341,211 → 306,133 | 552,000 → 589,000 | +0,4 % | 2 |
| worker | repeat-singular | 24,000 → 35,000 | +0,0 % | 37,000 → 38,000 | 40,000 → 43,000 | -2,2 % | 64,010 → 53,020 | -10,2 % | 254,205 → 293,239 | 688,000 → 633,000 | -3,4 % | 2 |
| worker | variable-bands | 124,000 → 124,000 | -2,5 % | 158,100 → 153,000 | 182,000 → 172,050 | -1,1 % | 289,050 → 271,010 | -1,6 % | 619,082 → 426,094 | 4646,000 → 11230,000 | +325,0 % | 0 |
| worker | variable-primefft | 99,000 → 89,000 | -2,6 % | 124,000 → 120,000 | 138,000 → 133,000 | -2,9 % | 193,120 → 184,070 | -1,1 % | 648,552 → 369,032 | 1484,000 → 787,000 | -63,8 % | 0 |
| worker | variable-columns055 | 107,000 → 103,000 | -3,7 % | 133,000 → 128,000 | 148,050 → 143,050 | -2,1 % | 229,070 → 217,120 | -5,2 % | 482,565 → 595,570 | 4564,000 → 5422,000 | -65,4 % | 0 |

### linux-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 46,681 → 47,877 | +1,2 % | 54,170 → 54,188 | 57,634 → 58,307 | +0,2 % | 67,636 → 67,594 | +0,8 % | 245,802 → 257,177 | 1565,980 → 2313,206 | +20,4 % | 3 |
| critical | rows-3-auto | 93,571 → 93,715 | -0,1 % | 108,534 → 107,726 | 120,312 → 118,351 | +0,0 % | 229,240 → 235,881 | +0,4 % | 275,170 → 284,241 | 1429,022 → 2278,212 | +59,4 % | 3 |
| critical | shape-256x256x256 | 112,567 → 113,308 | +0,7 % | 132,980 → 134,151 | 141,605 → 142,098 | +0,3 % | 254,267 → 249,847 | +0,1 % | 274,811 → 279,246 | 2205,984 → 2882,508 | -12,5 % | 3 |
| critical | shape-384x64x32 | 63,849 → 65,439 | +0,5 % | 77,863 → 78,124 | 84,244 → 83,588 | -0,8 % | 217,200 → 216,979 | +0,2 % | 274,640 → 263,061 | 1224,972 → 1230,404 | +1,2 % | 1 |
| critical | shape-512x64x32 | 72,763 → 73,486 | -0,7 % | 87,798 → 86,464 | 97,271 → 97,162 | -0,1 % | 210,434 → 214,971 | -0,2 % | 243,352 → 244,354 | 1058,595 → 617,424 | -15,7 % | 1 |
| critical | fft-997-complex | 82,251 → 76,410 | -9,5 % | 95,226 → 85,989 | 100,342 → 91,819 | -7,6 % | 120,926 → 112,790 | -6,7 % | 283,240 → 255,821 | 733,414 → 1604,988 | +74,3 % | 0 |
| critical | fft-1025-real | 70,334 → 54,458 | -21,0 % | 81,484 → 64,963 | 86,947 → 70,066 | -19,0 % | 112,211 → 91,403 | -18,0 % | 288,106 → 230,233 | 552,103 → 698,725 | -14,4 % | 0 |
| critical | fft-4096-complex | 69,427 → 70,290 | +0,5 % | 80,780 → 80,468 | 84,941 → 85,198 | +8,3 % | 97,394 → 113,776 | +155,9 % | 117,133 → 318,620 | 2178,785 → 3220,397 | +105,6 % | 4 |
| tails | shape-384x64x32 | 69,502 → 66,978 | +0,4 % | 81,020 → 79,075 | 86,418 → 85,060 | -1,6 % | 255,031 → 255,879 | -0,3 % | 297,071 → 300,360 | 2359,181 → 3155,324 | +6,0 % | 2 |
| tails | fft-997-complex | 81,831 → 73,531 | -10,1 % | 94,594 → 86,314 | 99,236 → 91,122 | -8,5 % | 113,819 → 107,043 | -6,3 % | 292,002 → 294,035 | 1964,094 → 871,330 | -3,1 % | 0 |
| tails | fft-1025-real | 70,682 → 54,858 | -22,4 % | 80,308 → 64,178 | 84,523 → 67,706 | -20,4 % | 100,421 → 82,894 | -18,2 % | 283,995 → 285,313 | 1086,674 → 876,624 | -47,3 % | 0 |
| tails | fft-4096-complex | 67,346 → 66,378 | -0,8 % | 79,818 → 80,267 | 84,628 → 84,995 | +0,4 % | 97,659 → 101,116 | +2,4 % | 302,588 → 295,770 | 2120,679 → 2139,401 | -56,6 % | 4 |
| worker | repeat-large | 50,000 → 50,000 | +0,0 % | 59,000 → 59,000 | 66,000 → 67,050 | +1,4 % | 127,020 → 118,100 | -6,3 % | 492,264 → 605,126 | 1983,000 → 1896,000 | +1,3 % | 3 |
| worker | repeat-power | 51,000 → 51,000 | +0,0 % | 59,000 → 59,000 | 62,000 → 63,000 | -1,5 % | 115,030 → 102,080 | -2,8 % | 475,037 → 504,890 | 750,000 → 1394,000 | +2,9 % | 2 |
| worker | repeat-singular | 50,000 → 50,000 | +0,0 % | 56,000 → 56,000 | 62,000 → 61,000 | +0,0 % | 109,010 → 113,040 | +6,9 % | 416,200 → 429,223 | 724,000 → 785,000 | +6,2 % | 2 |
| worker | variable-bands | 268,000 → 256,000 | -4,3 % | 301,100 → 294,000 | 314,050 → 303,000 | -4,1 % | 356,020 → 342,010 | -1,4 % | 786,614 → 560,306 | 4397,000 → 8399,000 | -51,9 % | 0 |
| worker | variable-primefft | 241,000 → 236,000 | -1,7 % | 281,000 → 276,100 | 295,000 → 288,000 | -2,0 % | 370,290 → 339,070 | -8,4 % | 716,352 → 485,401 | 1693,000 → 899,000 | -47,8 % | 0 |
| worker | variable-columns055 | 228,000 → 214,000 | -3,6 % | 268,000 → 252,100 | 280,050 → 266,000 | -6,5 % | 320,020 → 311,010 | -2,8 % | 663,441 → 518,344 | 1304,000 → 889,000 | -28,2 % | 1 |

### darwin-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 209,330 → 208,485 | -0,4 % | 340,236 → 343,270 | 439,680 → 468,288 | +4,3 % | 1913,209 → 1551,913 | -7,5 % | 7464,618 → 6965,080 | 77492,768 → 83532,476 | -1,2 % | 4 |
| critical | rows-3-auto | 299,813 → 298,704 | -0,7 % | 533,731 → 520,392 | 782,900 → 774,323 | -1,1 % | 2227,385 → 2321,774 | +0,7 % | 14280,686 → 12274,927 | 158307,104 → 188994,522 | +19,4 % | 2 |
| critical | shape-256x256x256 | 345,671 → 340,858 | -0,9 % | 543,758 → 536,095 | 675,850 → 683,456 | +1,1 % | 2036,846 → 2021,810 | +2,0 % | 10039,956 → 12650,073 | 216211,566 → 141424,390 | -64,7 % | 3 |
| critical | shape-384x64x32 | 246,922 → 245,804 | -0,5 % | 421,447 → 418,358 | 570,213 → 588,084 | -1,4 % | 1957,466 → 1888,172 | -0,7 % | 6793,705 → 7150,411 | 32903,804 → 137865,507 | +79,3 % | 2 |
| critical | shape-512x64x32 | 264,207 → 264,779 | -0,8 % | 429,450 → 437,321 | 581,223 → 561,427 | -0,7 % | 1580,251 → 1495,783 | +1,7 % | 6972,412 → 6302,143 | 129050,363 → 25804,336 | -29,0 % | 1 |
| critical | fft-997-complex | 232,888 → 229,644 | -1,4 % | 339,022 → 337,200 | 402,278 → 388,178 | -1,3 % | 1268,025 → 1374,429 | +0,8 % | 5659,614 → 6518,054 | 106468,089 → 44670,098 | +4,4 % | 2 |
| critical | fft-1025-real | 246,526 → 242,803 | -1,5 % | 359,478 → 356,215 | 495,962 → 495,493 | -0,1 % | 1218,929 → 1304,223 | -2,0 % | 4562,986 → 4548,387 | 132388,636 → 125440,034 | -5,2 % | 2 |
| critical | fft-4096-complex | 265,568 → 260,044 | -1,6 % | 376,751 → 370,332 | 455,437 → 445,186 | -1,4 % | 937,984 → 907,768 | -4,6 % | 3833,543 → 3394,043 | 156861,626 → 79517,345 | -44,0 % | 1 |
| tails | shape-384x64x32 | 226,421 → 226,636 | +0,1 % | 396,133 → 394,796 | 505,545 → 503,983 | +1,7 % | 1221,420 → 1128,596 | -1,9 % | 6389,438 → 5843,370 | 505512,468 → 213923,533 | -41,8 % | 3 |
| tails | fft-997-complex | 228,614 → 225,463 | -1,0 % | 358,301 → 354,099 | 449,081 → 441,351 | -1,7 % | 1069,017 → 1059,572 | -0,9 % | 4733,384 → 3572,658 | 472933,945 → 114929,598 | -9,5 % | 0 |
| tails | fft-1025-real | 220,294 → 217,529 | -1,3 % | 350,967 → 346,846 | 460,683 → 469,689 | -0,5 % | 1408,327 → 1425,975 | -0,8 % | 4194,360 → 5673,700 | 186536,165 → 135886,487 | -69,2 % | 2 |
| tails | fft-4096-complex | 230,224 → 228,374 | -0,7 % | 361,213 → 347,622 | 452,089 → 447,075 | -1,6 % | 1205,046 → 1065,683 | +0,2 % | 5186,668 → 4007,838 | 773413,666 → 143643,069 | +7,7 % | 0 |
| worker | repeat-large | 210,000 → 213,000 | +0,5 % | 281,100 → 278,000 | 315,050 → 315,050 | +0,7 % | 375,010 → 375,010 | +0,0 % | 1026,207 → 1062,367 | 146455,000 → 6007,000 | -6,2 % | 3 |
| worker | repeat-power | 217,000 → 217,000 | +0,0 % | 310,000 → 305,100 | 334,000 → 335,200 | -0,0 % | 493,110 → 501,020 | -7,0 % | 1017,094 → 1086,483 | 7521,000 → 5774,000 | +5,4 % | 1 |
| worker | repeat-singular | 212,000 → 214,000 | +0,2 % | 288,100 → 285,000 | 314,050 → 312,050 | -0,6 % | 372,020 → 382,040 | -2,3 % | 687,707 → 611,141 | 1634,000 → 1751,000 | +5,6 % | 2 |
| worker | variable-bands | 637,500 → 630,500 | -3,8 % | 875,500 → 828,100 | 1046,000 → 960,100 | -5,3 % | 1967,640 → 1797,740 | -10,8 % | 3236,230 → 2974,021 | 31501,000 → 319106,000 | +34,7 % | 1 |
| worker | variable-primefft | 514,000 → 506,000 | -1,6 % | 654,200 → 656,100 | 762,300 → 770,050 | -0,8 % | 1641,180 → 1538,460 | -3,4 % | 2630,414 → 2556,452 | 4272,000 → 7227,000 | +11,8 % | 1 |
| worker | variable-columns055 | 540,500 → 533,500 | -1,3 % | 682,500 → 667,100 | 784,050 → 760,250 | -3,0 % | 1050,360 → 1182,180 | +0,8 % | 1631,189 → 1749,332 | 7560,000 → 3718,000 | +37,6 % | 2 |

### darwin-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 28,041 → 27,500 | -1,0 % | 46,916 → 46,792 | 63,103 → 62,750 | -0,7 % | 125,398 → 132,009 | -1,5 % | 230,395 → 304,176 | 28814,917 → 11377,917 | +7,9 % | 1 |
| critical | rows-3-auto | 63,334 → 62,625 | -0,9 % | 162,217 → 163,896 | 208,419 → 207,998 | -2,3 % | 350,420 → 350,942 | -1,0 % | 874,063 → 827,478 | 9794,792 → 18951,500 | -8,1 % | 1 |
| critical | shape-256x256x256 | 103,709 → 102,375 | -1,1 % | 217,966 → 211,833 | 269,010 → 268,885 | -0,0 % | 392,418 → 390,421 | +0,6 % | 911,363 → 1764,767 | 8486,875 → 25018,500 | +359,6 % | 2 |
| critical | shape-384x64x32 | 43,312 → 42,333 | -0,7 % | 110,091 → 106,463 | 142,296 → 142,085 | -0,8 % | 223,758 → 245,312 | +2,9 % | 497,787 → 692,105 | 6159,292 → 13621,625 | +143,4 % | 1 |
| critical | shape-512x64x32 | 62,625 → 60,395 | -0,9 % | 141,054 → 139,767 | 166,008 → 168,839 | +0,8 % | 340,921 → 339,135 | +1,7 % | 936,732 → 1183,811 | 6460,125 → 5176,334 | -30,8 % | 3 |
| critical | fft-997-complex | 63,312 → 57,750 | -8,5 % | 110,233 → 107,962 | 158,635 → 149,408 | -5,8 % | 221,226 → 212,837 | -3,8 % | 386,294 → 382,770 | 2779,458 → 6119,000 | -5,0 % | 0 |
| critical | fft-1025-real | 65,208 → 51,209 | -21,5 % | 111,629 → 95,812 | 152,842 → 126,592 | -18,3 % | 220,896 → 182,172 | -18,2 % | 580,751 → 386,304 | 21519,084 → 17964,750 | -35,2 % | 0 |
| critical | fft-4096-complex | 62,708 → 62,375 | -0,5 % | 135,883 → 133,737 | 159,875 → 155,422 | -1,4 % | 328,346 → 232,460 | -6,7 % | 926,624 → 1130,520 | 25013,875 → 8897,666 | -14,9 % | 2 |
| tails | shape-384x64x32 | 50,542 → 49,666 | -1,2 % | 123,833 → 120,588 | 157,417 → 151,960 | +0,1 % | 313,793 → 316,050 | -2,8 % | 852,154 → 818,522 | 33657,583 → 26721,250 | +23,7 % | 3 |
| tails | fft-997-complex | 61,542 → 57,167 | -7,1 % | 109,166 → 109,879 | 166,629 → 156,294 | -5,8 % | 250,585 → 252,542 | -5,1 % | 776,392 → 1049,728 | 21389,542 → 16637,542 | +50,1 % | 0 |
| tails | fft-1025-real | 62,416 → 45,395 | -27,3 % | 82,666 → 72,625 | 123,627 → 98,758 | -21,3 % | 214,588 → 171,424 | -16,5 % | 637,464 → 623,050 | 6092,750 → 4719,916 | -5,8 % | 0 |
| tails | fft-4096-complex | 53,584 → 53,333 | -0,3 % | 112,292 → 118,833 | 141,588 → 147,543 | +1,1 % | 212,381 → 223,219 | +1,5 % | 597,063 → 838,376 | 10902,792 → 7094,750 | +26,7 % | 5 |
| worker | repeat-large | 29,000 → 29,000 | +0,0 % | 70,000 → 70,000 | 85,000 → 85,050 | +0,0 % | 123,040 → 123,000 | +0,0 % | 527,758 → 568,805 | 2005,000 → 1631,000 | +6,2 % | 2 |
| worker | repeat-power | 27,000 → 27,000 | +0,0 % | 55,000 → 51,000 | 67,050 → 71,050 | +4,9 % | 163,040 → 151,010 | -1,5 % | 443,026 → 428,242 | 1867,000 → 2186,000 | -7,6 % | 4 |
| worker | repeat-singular | 30,000 → 29,000 | +0,0 % | 95,000 → 88,000 | 121,050 → 118,050 | -1,1 % | 250,020 → 304,190 | +7,0 % | 794,933 → 510,891 | 2992,000 → 3275,000 | -8,7 % | 0 |
| worker | variable-bands | 188,000 → 186,000 | -1,1 % | 356,000 → 344,100 | 428,100 → 417,250 | -2,5 % | 669,870 → 588,400 | +3,6 % | 1506,096 → 2106,639 | 4374,000 → 8077,000 | +26,3 % | 2 |
| worker | variable-primefft | 157,000 → 154,000 | -1,7 % | 318,100 → 315,100 | 370,100 → 368,350 | +0,4 % | 519,200 → 515,010 | +4,2 % | 1380,004 → 1149,828 | 3431,000 → 2632,000 | -22,2 % | 4 |
| worker | variable-columns055 | 161,000 → 161,000 | +0,0 % | 294,000 → 287,200 | 352,000 → 340,050 | -3,4 % | 515,830 → 485,060 | -2,6 % | 1108,302 → 784,010 | 5293,000 → 4213,000 | -45,1 % | 1 |
