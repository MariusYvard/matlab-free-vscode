# MATLAB Free 0.68.0 · performances face à la 0.67.0

[Rapport interactif hors ligne](performances-068.html) · [Données](benchmark-068.json) · [Livraison](version-068.md) · [Historique 0.67.0](performances-067.md)

- **FFT après modification ponctuelle.** Sur cinq campagnes de 20 000 appels par série, la médiane des variations appariées du P95 en WASM atteint −23,2 % à 997 points complexes et −71,4 % à 1 025 points réels. Le P99 baisse respectivement de 16,3 % et 60,7 %. En WASM à 4 096 points, le P95 augmente encore de 1,3 % et le P99 de 2,2 %. La décomposition des longueurs impaires ne s’applique pas à ce scénario.
- **Linux x64 à 4 096 points complexes.** Le P50 baisse de 10,5 %, le P95 de 6,9 % et le P99 de 14,7 %. Le P99,9 augmente de 2,0 %. Le maximum sur les cinq essais passe de 1,31 à 1,96 ms. Sur les 21 séries complémentaires, 19 P95 et 12 P99 baissent. Au P99, les six séries en ordre normal donnent +54,6 % en médiane contre −6,2 % en ordre inversé. Le réemploi du premier étage aide le calcul courant. La régression des pointes reste partiellement résolue.
- **Surfaces synchronisées.** Sous VS Code Windows, le délai jusqu’au prochain rappel d’animation pour les rotations liées baisse au P95 de 2,7 % en natif et de 4,8 % en portable. Au P99 les variations sont de −3,5 % et −0,9 %. Dans Chromium à deux surfaces, les P95 baissent de 1,0 % et 1,4 %. Le premier geste natif en Chromium augmente de 5,1 %. Les 102 comparaisons automatiques de pixels sont identiques.
- **Latences extrêmes.** Sur 108 cas suivis, 57 P95 diminuent, 2 sont égaux et 49 augmentent. Au P99, 62 diminuent et 46 augmentent. Le scénario worker repeat-large reste préoccupant, avec +7,1 % au P95 sur Apple Silicon, +22,4 % au P99 sous Linux ARM64 et +12,3 % au P99 sous Windows. Sur la sortie texte VS Code, deux lots chauds dépassent 300 ms contre trois précédemment. Pour les deux lots de la 0.68, la commande se termine en moins de 1 ms et le texte est détecté 330,6 et 338,7 ms après cette fin. Ces observations localisent le délai sans identifier son mécanisme exact.
- **Lecture des chiffres.** Les pourcentages sont les médianes de variations calculées sur la même machine. Les valeurs absolues résument les distributions par version. Leur rapport peut donc différer du pourcentage apparié. Les maxima bruts conservent les incidents de chaque plateforme. Les petites variations ne démontrent pas un gain reproductible.

## Mesures appariées

Le signe moins indique un temps plus court. Les matrices utilisent la mise à jour d’une ligne, sauf la colonne de trois lignes. Il s’agit du recalcul incrémental en session. Une multiplication complète à froid ne bénéficie pas du panneau réutilisé. C désigne un signal complexe et R un signal réel.

### P95

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +0,0 % | -2,3 % | -0,9 % | +0,0 % | +0,6 % | -23,2 % | -71,4 % | +1,3 % | -1,5 % |
| win32-x64 | +0,3 % | +1,8 % | +0,0 % | +1,9 % | +2,2 % | +0,4 % | +0,6 % | -2,8 % | -0,7 % |
| linux-x64 | +1,3 % | +1,8 % | -2,8 % | +0,6 % | +1,0 % | +0,5 % | -0,5 % | -6,9 % | -1,0 % |
| linux-arm64 | +0,1 % | -0,6 % | -0,4 % | -0,7 % | -0,3 % | -0,1 % | +0,9 % | -0,2 % | -2,2 % |
| darwin-x64 | -0,3 % | +0,7 % | -3,3 % | +0,5 % | +1,9 % | +1,0 % | +0,6 % | -0,8 % | -2,2 % |
| darwin-arm64 | +0,7 % | +1,6 % | -1,9 % | -0,8 % | -0,7 % | +0,3 % | -1,9 % | -0,7 % | -1,3 % |

### P50

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +0,0 % | -1,2 % | -0,4 % | +1,3 % | +0,0 % | -22,3 % | -71,8 % | +1,3 % | +0,0 % |
| win32-x64 | +0,0 % | +0,3 % | +0,3 % | +0,4 % | +0,2 % | +0,6 % | +0,6 % | -3,8 % | -1,2 % |
| linux-x64 | +0,5 % | -1,4 % | -0,2 % | +0,3 % | -1,7 % | -0,2 % | -0,1 % | -10,5 % | -3,9 % |
| linux-arm64 | +0,2 % | +0,3 % | -0,8 % | +0,5 % | +0,5 % | +0,4 % | +0,6 % | +1,7 % | -1,0 % |
| darwin-x64 | +0,1 % | +0,9 % | -1,7 % | -0,0 % | +0,6 % | +0,6 % | +0,6 % | -1,3 % | -2,5 % |
| darwin-arm64 | -1,5 % | +0,6 % | +0,6 % | -0,6 % | +0,4 % | -0,1 % | -0,3 % | -0,1 % | -1,9 % |

### P99

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | -3,3 % | -0,2 % | +0,3 % | -2,2 % | +4,0 % | -16,3 % | -60,7 % | +2,2 % | -7,3 % |
| win32-x64 | -1,8 % | +2,8 % | -0,4 % | -0,4 % | -2,0 % | -0,5 % | +1,6 % | +0,9 % | -8,2 % |
| linux-x64 | -4,0 % | +0,8 % | -1,9 % | +1,1 % | +0,8 % | +0,5 % | -0,7 % | -14,7 % | -7,1 % |
| linux-arm64 | -0,8 % | +2,4 % | -1,5 % | -0,7 % | +0,5 % | -1,3 % | -0,4 % | -4,3 % | -1,9 % |
| darwin-x64 | +0,4 % | +2,1 % | -3,6 % | +0,6 % | -0,6 % | -0,2 % | -1,1 % | +1,9 % | +0,6 % |
| darwin-arm64 | +2,9 % | +3,1 % | +1,1 % | +2,5 % | -0,1 % | +0,4 % | -2,2 % | -2,3 % | +0,5 % |

### Toutes les hausses au P95 du périmètre suivi

| Série | Cas | En baisse | À égalité | En hausse |
| --- | ---: | ---: | ---: | ---: |
| 0.66.1 → 0.67.0 P50 | 108 | 49 | 18 | 41 |
| 0.66.1 → 0.67.0 P95 | 108 | 59 | 2 | 47 |
| 0.66.1 → 0.67.0 P99 | 108 | 62 | 0 | 46 |
| 0.67.0 → 0.68.0 P50 | 108 | 48 | 20 | 40 |
| 0.67.0 → 0.68.0 P95 | 108 | 57 | 2 | 49 |
| 0.67.0 → 0.68.0 P99 | 108 | 62 | 0 | 46 |

Ce décompte conserve les séries de 5 000 et 20 000 appels, y compris les scénarios communs, et les workers de 1 000 appels. Les deux évolutions n’ont pas le même témoin ni les mêmes machines. Elles ne s’additionnent pas. Les autres séries, y compris les mesures courtes et les profils instrumentés, sont consultables dans le rapport interactif. Les différences ne sont pas filtrées par un seuil de bruit arbitraire.

| Cible | Série | Scénario | Δ P50 | Δ P95 | Δ P99 | P95 en hausse sur 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| darwin-arm64 | worker | repeat-large | +0,0 % | +7,1 % | +0,1 % | 4 |
| darwin-arm64 | critical | fft-1025-real | -0,2 % | +2,9 % | +1,0 % | 4 |
| linux-arm64 | worker | repeat-large | +0,0 % | +2,5 % | +22,4 % | 3 |
| win32-x64 | worker | repeat-singular | +0,0 % | +2,4 % | -0,8 % | 4 |
| win32-x64 | critical | shape-512x64x32 | +0,2 % | +2,2 % | -2,0 % | 3 |
| darwin-x64 | critical | shape-512x64x32 | +0,6 % | +1,9 % | -0,6 % | 4 |
| win32-x64 | tails | shape-384x64x32 | +0,4 % | +1,9 % | -0,4 % | 4 |
| wasm | worker | repeat-power | +0,0 % | +1,9 % | -2,5 % | 3 |
| win32-x64 | critical | rows-3-auto | +0,3 % | +1,8 % | +2,8 % | 5 |
| darwin-x64 | worker | repeat-power | +0,6 % | +1,8 % | -0,8 % | 3 |
| linux-x64 | worker | repeat-singular | -2,5 % | +1,8 % | -10,6 % | 3 |
| linux-x64 | critical | rows-3-auto | -1,4 % | +1,8 % | +0,8 % | 5 |
| linux-x64 | worker | repeat-large | +0,0 % | +1,7 % | -1,4 % | 4 |
| darwin-arm64 | critical | shape-384x64x32 | -0,6 % | +1,6 % | -1,0 % | 4 |
| darwin-arm64 | critical | rows-3-auto | +0,6 % | +1,6 % | +3,1 % | 5 |
| win32-x64 | critical | fft-1025-real | +0,5 % | +1,5 % | +0,2 % | 4 |
| darwin-x64 | critical | fft-4096-complex | +0,0 % | +1,5 % | +2,5 % | 3 |
| win32-x64 | critical | shape-384x64x32 | +0,3 % | +1,4 % | -2,3 % | 3 |
| wasm | tails | fft-4096-complex | +1,3 % | +1,3 % | +2,2 % | 4 |
| linux-x64 | critical | shape-32x32x32 | +0,5 % | +1,3 % | -4,0 % | 3 |
| darwin-x64 | worker | variable-bands | -1,2 % | +1,2 % | +8,4 % | 3 |
| darwin-x64 | tails | fft-997-complex | +0,6 % | +1,0 % | -0,2 % | 5 |
| linux-x64 | critical | shape-512x64x32 | -1,7 % | +1,0 % | +0,8 % | 3 |
| linux-arm64 | tails | fft-1025-real | +0,6 % | +0,9 % | -0,4 % | 4 |
| linux-x64 | critical | shape-384x64x32 | +0,2 % | +0,9 % | +0,0 % | 4 |
| wasm | critical | shape-384x64x32 | +0,0 % | +0,9 % | +5,2 % | 3 |
| win32-x64 | critical | fft-997-complex | -0,0 % | +0,8 % | -1,7 % | 4 |
| darwin-arm64 | critical | shape-32x32x32 | -1,5 % | +0,7 % | +2,9 % | 3 |
| darwin-x64 | critical | rows-3-auto | +0,9 % | +0,7 % | +2,1 % | 3 |
| linux-x64 | critical | fft-1025-real | +0,7 % | +0,7 % | -0,6 % | 3 |
| darwin-x64 | critical | fft-1025-real | +0,4 % | +0,6 % | -1,0 % | 3 |
| linux-x64 | tails | shape-384x64x32 | +0,3 % | +0,6 % | +1,1 % | 4 |
| wasm | critical | shape-512x64x32 | +0,0 % | +0,6 % | +4,0 % | 3 |
| darwin-x64 | tails | fft-1025-real | +0,6 % | +0,6 % | -1,1 % | 4 |
| win32-x64 | tails | fft-1025-real | +0,6 % | +0,6 % | +1,6 % | 5 |
| darwin-arm64 | critical | fft-997-complex | -0,1 % | +0,5 % | +3,2 % | 3 |
| linux-x64 | tails | fft-997-complex | -0,2 % | +0,5 % | +0,5 % | 3 |
| darwin-x64 | tails | shape-384x64x32 | -0,0 % | +0,5 % | +0,6 % | 3 |
| win32-x64 | tails | fft-997-complex | +0,6 % | +0,4 % | -0,5 % | 5 |
| linux-arm64 | critical | fft-997-complex | +0,2 % | +0,4 % | +2,4 % | 4 |
| darwin-arm64 | tails | fft-997-complex | -0,1 % | +0,3 % | +0,4 % | 3 |
| win32-x64 | critical | shape-32x32x32 | +0,0 % | +0,3 % | -1,8 % | 3 |
| wasm | critical | fft-4096-complex | +0,3 % | +0,2 % | +0,4 % | 3 |
| linux-arm64 | critical | shape-32x32x32 | +0,2 % | +0,1 % | -0,8 % | 3 |
| linux-arm64 | worker | repeat-singular | +0,0 % | +0,1 % | +7,6 % | 3 |
| wasm | worker | repeat-large | +0,0 % | +0,1 % | -0,1 % | 3 |
| linux-x64 | critical | fft-997-complex | +0,5 % | +0,1 % | +1,4 % | 3 |
| win32-x64 | worker | variable-bands | -2,3 % | +0,0 % | -0,3 % | 3 |
| win32-x64 | critical | shape-256x256x256 | +0,3 % | +0,0 % | -0,4 % | 3 |

## Conditions de mesure

- Les cinq campagnes [52752513714](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752513714) · [52752519886](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752519886) · [52752526246](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752526246) · [52752534816](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752534816) · [52752543639](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752543639) utilisent les paquets issus des builds 0.67.0 [52730779146](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52730779146) et 0.68.0 [52748711925](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52748711925). Les six SHA-256 du témoin ont été comparés aux paquets qualifiés en 0.67.0. Les contrôles portent sur les empreintes des moteurs et des workers, l’architecture, la version de Node et l’identité du moteur interrogé. Les séries Windows portent aussi le portable.
- Sur chaque hôte, les deux versions sont mesurées ensemble. Les campagnes 2 et 4 inversent les scénarios directs. Pour chaque série, on interpole les percentiles puis on prend la médiane des cinq écarts relatifs appariés. Les durées présentées sont les médianes des percentiles, sauf le maximum absolu des cinq séries. La variation de max est la médiane des variations de maximum. Ces écarts peuvent différer du rapport des deux nombres affichés.
- Node 24.24.0, cinq tours de chauffe puis 120 mesures pour full, 500 puis 5 000 pour critical et 500 puis 20 000 pour tails. Le 384 × 64 × 32 et les trois FFT de la synthèse utilisent tails. La suite current reprend full sous Node 26.15.1. Les commandes comprennent le traitement de session et le transport natif applicable. Les durées du worker incluent son aller-retour, 1 000 mesures, ou 300 en profil instrumenté. Les percentiles des étapes ne s’additionnent pas.
- Les trames MFM1 sont comparées hors chronométrage. Une seconde vérification porte sur 2 749 réponses matricielles et 8 785 coefficients par cible et par campagne face aux références MATLAB. Les 210 fichiers de mesures et de vérifications sont conservés dans measurements.zip. Le banc de performances ne mesure pas toute l’interface et ne sépare pas à lui seul les instructions arithmétiques de la FFT.

## Allocations du moteur Windows

Les sources Rust de a1418e6 et de d3a503a sont compilées localement avec le profil de développement Rust Windows. Sur 64 changements successifs d’une entrée, les 16 premiers servent à l’échauffement. Le tableau donne la médiane des 48 suivants, séparément pour la commande et la lecture. Les lignes 128 et 96 correspondent aux scripts bands et columns055, avec reconstruction des deux entrées. Les 448 trames MFM1 concaténées sont identiques octet pour octet. Les octets demandés à l’allocateur diffèrent de la mémoire résidente. Les espaces conservés par la session restent en mémoire et ne sont pas comptés comme de nouvelles allocations.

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
| VS Code | native | Premier geste solo | 1 | 10,300 → 9,500 | -5,0 % | 10,300 → 9,500 | -5,0 % | 10,300 → 9,500 | -5,0 % | 10,700 → 18,100 |
| VS Code | native | Liaison | 1 | 9,000 → 10,900 | +49,3 % | 9,000 → 10,900 | +49,3 % | 9,000 → 10,900 | +49,3 % | 10,500 → 16,400 |
| VS Code | native | Premier geste lié | 1 | 11,000 → 17,300 | +57,3 % | 11,000 → 17,300 | +57,3 % | 11,000 → 17,300 | +57,3 % | 11,800 → 18,300 |
| VS Code | native | Rotation liée | 120 | 10,300 → 10,250 | -0,5 % | 15,200 → 14,510 | -2,7 % | 16,162 → 15,562 | -3,5 % | 20,000 → 22,000 |
| VS Code | wasm | Premier geste solo | 1 | 10,000 → 10,900 | +2,8 % | 10,000 → 10,900 | +2,8 % | 10,000 → 10,900 | +2,8 % | 10,600 → 10,900 |
| VS Code | wasm | Liaison | 1 | 9,700 → 8,700 | +29,9 % | 9,700 → 8,700 | +29,9 % | 9,700 → 8,700 | +29,9 % | 10,600 → 15,600 |
| VS Code | wasm | Premier geste lié | 1 | 10,200 → 12,500 | +20,2 % | 10,200 → 12,500 | +20,2 % | 10,200 → 12,500 | +20,2 % | 10,400 → 18,400 |
| VS Code | wasm | Rotation liée | 120 | 10,250 → 10,100 | -1,9 % | 16,005 → 15,515 | -4,8 % | 19,624 → 17,767 | -0,9 % | 35,600 → 20,900 |
| Chromium | wasm | Ouverture · 1 | 1 | 47,500 → 46,600 | -8,0 % | 47,500 → 46,600 | -8,0 % | 47,500 → 46,600 | -8,0 % | 64,900 → 58,600 |
| Chromium | wasm | Premier geste · 1 | 1 | 18,200 → 18,500 | +5,5 % | 18,200 → 18,500 | +5,5 % | 18,200 → 18,500 | +5,5 % | 20,500 → 19,200 |
| Chromium | wasm | Rotation · 1 | 36 | 17,850 → 17,900 | -0,8 % | 19,075 → 19,050 | -0,1 % | 19,365 → 19,265 | -0,5 % | 20,000 → 20,100 |
| Chromium | wasm | Identique · 1 | 36 | 16,500 → 16,600 | +0,6 % | 17,750 → 17,900 | +0,8 % | 17,965 → 17,965 | +0,0 % | 18,200 → 18,300 |
| Chromium | wasm | Modification · 1 | 36 | 16,750 → 16,700 | -0,3 % | 17,850 → 18,000 | +0,1 % | 18,000 → 18,065 | +0,4 % | 18,200 → 18,600 |
| Chromium | wasm | Création · 1 | 36 | 16,750 → 16,700 | +0,3 % | 18,000 → 17,925 | -0,1 % | 18,130 → 18,065 | -0,0 % | 18,300 → 18,200 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 16,500 → 16,550 | +0,6 % | 17,925 → 17,825 | -1,0 % | 18,030 → 18,030 | -0,2 % | 18,300 → 18,200 |
| Chromium | wasm | Ouverture · 2 | 1 | 59,800 → 53,500 | -8,9 % | 59,800 → 53,500 | -8,9 % | 59,800 → 53,500 | -8,9 % | 78,600 → 63,700 |
| Chromium | wasm | Premier geste · 2 | 1 | 19,800 → 21,000 | +7,6 % | 19,800 → 21,000 | +7,6 % | 19,800 → 21,000 | +7,6 % | 21,100 → 21,300 |
| Chromium | wasm | Rotation · 2 | 36 | 19,200 → 18,800 | -1,3 % | 20,425 → 19,925 | -1,4 % | 20,630 → 20,065 | -1,0 % | 21,700 → 22,500 |
| Chromium | wasm | Identique · 2 | 36 | 16,800 → 16,750 | -0,3 % | 17,825 → 18,000 | +1,0 % | 18,000 → 18,000 | +0,4 % | 18,500 → 18,300 |
| Chromium | wasm | Modification · 2 | 36 | 16,600 → 16,500 | -1,2 % | 17,475 → 17,700 | +1,4 % | 17,965 → 17,900 | +0,8 % | 18,200 → 18,400 |
| Chromium | wasm | Création · 2 | 36 | 16,650 → 16,650 | +0,6 % | 17,525 → 17,825 | +1,0 % | 17,925 → 18,000 | +0,8 % | 18,100 → 18,100 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 16,600 → 16,550 | +0,6 % | 17,675 → 18,000 | +0,3 % | 18,945 → 18,555 | -0,2 % | 24,900 → 28,800 |
| Chromium | native | Ouverture · 1 | 1 | 64,000 → 39,300 | -16,4 % | 64,000 → 39,300 | -16,4 % | 64,000 → 39,300 | -16,4 % | 73,900 → 61,800 |
| Chromium | native | Premier geste · 1 | 1 | 17,600 → 18,300 | -3,4 % | 17,600 → 18,300 | -3,4 % | 17,600 → 18,300 | -3,4 % | 20,400 → 18,500 |
| Chromium | native | Rotation · 1 | 36 | 17,900 → 17,900 | +0,0 % | 19,225 → 18,950 | -1,4 % | 19,690 → 19,455 | -1,7 % | 20,000 → 29,700 |
| Chromium | native | Identique · 1 | 36 | 16,700 → 16,450 | -0,9 % | 18,000 → 17,925 | -0,6 % | 18,000 → 18,065 | -0,2 % | 18,200 → 18,100 |
| Chromium | native | Modification · 1 | 36 | 16,500 → 16,600 | +0,0 % | 17,800 → 17,925 | +0,7 % | 17,965 → 18,000 | +0,2 % | 18,200 → 18,200 |
| Chromium | native | Création · 1 | 36 | 16,650 → 16,450 | -1,2 % | 17,700 → 17,675 | +0,1 % | 17,765 → 18,000 | +0,9 % | 18,000 → 18,100 |
| Chromium | native | Nouvelle grille · 1 | 36 | 16,700 → 16,600 | -0,6 % | 17,925 → 17,850 | -0,7 % | 18,060 → 18,000 | -1,1 % | 18,900 → 18,500 |
| Chromium | native | Ouverture · 2 | 1 | 63,600 → 74,300 | -9,9 % | 63,600 → 74,300 | -9,9 % | 63,600 → 74,300 | -9,9 % | 83,700 → 93,600 |
| Chromium | native | Premier geste · 2 | 1 | 19,700 → 20,700 | +5,1 % | 19,700 → 20,700 | +5,1 % | 19,700 → 20,700 | +5,1 % | 20,100 → 22,200 |
| Chromium | native | Rotation · 2 | 36 | 19,100 → 19,100 | +0,0 % | 20,350 → 20,200 | -1,0 % | 20,530 → 20,630 | +0,3 % | 21,200 → 21,900 |
| Chromium | native | Identique · 2 | 36 | 16,500 → 16,550 | +0,0 % | 17,775 → 17,850 | -0,7 % | 18,100 → 18,065 | -0,2 % | 18,200 → 18,300 |
| Chromium | native | Modification · 2 | 36 | 16,650 → 16,550 | +0,6 % | 17,825 → 18,000 | +0,6 % | 17,965 → 18,065 | +0,6 % | 18,100 → 18,300 |
| Chromium | native | Création · 2 | 36 | 16,750 → 16,400 | -0,9 % | 17,825 → 17,600 | -0,9 % | 18,065 → 17,965 | -0,4 % | 18,200 → 18,400 |
| Chromium | native | Nouvelle grille · 2 | 36 | 16,550 → 16,800 | +1,5 % | 17,700 → 17,950 | +1,5 % | 18,065 → 23,005 | +28,7 % | 33,200 → 33,100 |

### Durée synchrone en millisecondes

| Application | Mode | Opération | n | P50 | Δ | P95 | Δ | P99 | Δ | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| VS Code | native | Premier geste solo | 1 | 0,800 → 0,600 | -11,1 % | 0,800 → 0,600 | -11,1 % | 0,800 → 0,600 | -11,1 % | 0,900 → 0,800 |
| VS Code | native | Liaison | 1 | 0,600 → 1,000 | +66,7 % | 0,600 → 1,000 | +66,7 % | 0,600 → 1,000 | +66,7 % | 0,700 → 1,100 |
| VS Code | native | Premier geste lié | 1 | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,300 → 0,300 |
| VS Code | native | Rotation liée | 120 | 0,200 → 0,200 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,381 → 0,481 | +0,0 % | 0,500 → 1,400 |
| VS Code | wasm | Premier geste solo | 1 | 0,800 → 0,800 | +0,0 % | 0,800 → 0,800 | +0,0 % | 0,800 → 0,800 | +0,0 % | 1,000 → 1,000 |
| VS Code | wasm | Liaison | 1 | 0,300 → 1,200 | +200,0 % | 0,300 → 1,200 | +200,0 % | 0,300 → 1,200 | +200,0 % | 0,600 → 1,400 |
| VS Code | wasm | Premier geste lié | 1 | 0,300 → 0,300 | -0,0 % | 0,300 → 0,300 | -0,0 % | 0,300 → 0,300 | -0,0 % | 0,300 → 0,500 |
| VS Code | wasm | Rotation liée | 120 | 0,200 → 0,100 | -50,0 % | 0,300 → 0,300 | -0,0 % | 0,481 → 0,300 | -37,6 % | 0,500 → 0,600 |
| Chromium | wasm | Ouverture · 1 | 1 | 38,300 → 39,700 | -7,7 % | 38,300 → 39,700 | -7,7 % | 38,300 → 39,700 | -7,7 % | 55,800 → 48,900 |
| Chromium | wasm | Premier geste · 1 | 1 | 0,400 → 0,400 | -0,0 % | 0,400 → 0,400 | -0,0 % | 0,400 → 0,400 | -0,0 % | 0,500 → 0,400 |
| Chromium | wasm | Rotation · 1 | 36 | 0,100 → 0,100 | — | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | -17,5 % | 0,300 → 0,200 |
| Chromium | wasm | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,250 → 0,250 | +11,1 % | 0,595 → 0,495 | -7,5 % | 0,800 → 0,700 |
| Chromium | wasm | Modification · 1 | 36 | 1,100 → 1,100 | +0,0 % | 1,725 → 1,775 | +13,3 % | 2,940 → 2,910 | +1,6 % | 3,800 → 4,800 |
| Chromium | wasm | Création · 1 | 36 | 0,200 → 0,200 | +0,0 % | 0,350 → 0,300 | +6,3 % | 1,185 → 1,215 | -0,8 % | 2,100 → 2,900 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 1,200 → 1,400 | -0,0 % | 1,675 → 1,625 | -3,0 % | 1,865 → 1,765 | -10,2 % | 2,100 → 2,000 |
| Chromium | wasm | Ouverture · 2 | 1 | 49,000 → 43,500 | -3,6 % | 49,000 → 43,500 | -3,6 % | 49,000 → 43,500 | -3,6 % | 64,200 → 52,300 |
| Chromium | wasm | Premier geste · 2 | 1 | 0,300 → 0,500 | +33,3 % | 0,300 → 0,500 | +33,3 % | 0,300 → 0,500 | +33,3 % | 0,400 → 0,700 |
| Chromium | wasm | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,300 |
| Chromium | wasm | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,225 | +0,0 % | 0,495 → 0,560 | +13,1 % | 0,900 → 0,800 |
| Chromium | wasm | Modification · 2 | 36 | 1,000 → 1,000 | -5,0 % | 1,600 → 1,600 | -8,3 % | 3,065 → 2,615 | -7,1 % | 4,300 → 3,800 |
| Chromium | wasm | Création · 2 | 36 | 0,200 → 0,200 | -0,0 % | 0,325 → 0,325 | -7,7 % | 1,310 → 1,055 | -16,5 % | 2,100 → 1,800 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 1,300 → 1,400 | +0,0 % | 1,750 → 2,025 | +10,7 % | 6,320 → 6,220 | +9,0 % | 11,800 → 13,900 |
| Chromium | native | Ouverture · 1 | 1 | 55,200 → 33,900 | -14,5 % | 55,200 → 33,900 | -14,5 % | 55,200 → 33,900 | -14,5 % | 61,900 → 52,900 |
| Chromium | native | Premier geste · 1 | 1 | 0,400 → 0,400 | +0,0 % | 0,400 → 0,400 | +0,0 % | 0,400 → 0,400 | +0,0 % | 0,500 → 0,400 |
| Chromium | native | Rotation · 1 | 36 | 0,100 → 0,100 | -0,0 % | 0,200 → 0,200 | +0,0 % | 0,265 → 0,200 | +0,0 % | 0,300 → 0,300 |
| Chromium | native | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,250 → 0,225 | +0,0 % | 0,560 → 0,460 | -17,9 % | 1,000 → 0,600 |
| Chromium | native | Modification · 1 | 36 | 1,400 → 1,050 | -20,0 % | 2,175 → 1,725 | -1,1 % | 4,065 → 2,875 | -30,2 % | 5,700 → 3,900 |
| Chromium | native | Création · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,325 → 0,300 | -7,7 % | 1,345 → 1,080 | -19,7 % | 2,400 → 1,600 |
| Chromium | native | Nouvelle grille · 1 | 36 | 1,400 → 1,500 | -7,7 % | 1,800 → 1,900 | -16,0 % | 1,995 → 1,900 | -16,8 % | 2,900 → 2,600 |
| Chromium | native | Ouverture · 2 | 1 | 51,500 → 61,100 | -10,5 % | 51,500 → 61,100 | -10,5 % | 51,500 → 61,100 | -10,5 % | 69,200 → 77,800 |
| Chromium | native | Premier geste · 2 | 1 | 0,400 → 0,400 | +0,0 % | 0,400 → 0,400 | +0,0 % | 0,400 → 0,400 | +0,0 % | 0,400 → 0,500 |
| Chromium | native | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,300 |
| Chromium | native | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,300 | +44,4 % | 0,660 → 0,690 | -5,3 % | 1,500 → 1,200 |
| Chromium | native | Modification · 2 | 36 | 1,250 → 1,100 | -14,3 % | 1,775 → 1,675 | -12,0 % | 3,170 → 2,815 | -28,0 % | 4,800 → 4,000 |
| Chromium | native | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,425 → 0,325 | -29,4 % | 1,280 → 1,275 | -0,4 % | 2,100 → 2,300 |
| Chromium | native | Nouvelle grille · 2 | 36 | 1,200 → 1,200 | +9,1 % | 1,725 → 1,625 | -1,5 % | 6,025 → 6,215 | +27,2 % | 12,200 → 12,800 |

## Commandes et affichage de texte dans VS Code

La mesure paint-last chronomètre la dernière commande runSection et l’observation du texte de disp dans le panneau de sortie. Cette mesure exclut les rotations. Les douze profils de ce parcours totalisent 24 000 commandes et 1 980 lots de texte, dont 60 d’échauffement. Le rapport des médianes des trois percentiles est conservé ici pour la continuité avec 0.67.0, y compris pour P100. Les douze profils de rotation et le dernier profil Scope complètent la recette.

| Moteur | Opération | P50 | P90 | P95 | P99 | P100 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| native | fixed | 0,362 → 0,379 (+4,7 %) | 0,684 → 0,835 (+22,1 %) | 0,853 → 1,158 (+35,7 %) | 5,597 → 5,383 (-3,8 %) | 19,721 → 26,615 (+35,0 %) |
| native | recalc | 0,336 → 0,331 (-1,5 %) | 0,595 → 0,742 (+24,7 %) | 0,714 → 0,933 (+30,6 %) | 1,546 → 1,716 (+11,0 %) | 33,485 → 16,920 (-49,5 %) |
| native | paint-last | 32,120 → 30,861 (-3,9 %) | 46,946 → 43,177 (-8,0 %) | 51,004 → 49,293 (-3,4 %) | 68,440 → 53,906 (-21,2 %) | 91,057 → 101,947 (+12,0 %) |
| native | late-paint-last | 31,110 → 32,351 (+4,0 %) | 40,094 → 43,852 (+9,4 %) | 49,678 → 50,627 (+1,9 %) | 56,117 → 55,803 (-0,6 %) | 60,562 → 58,212 (-3,9 %) |
| native | paint-startSerial | 48,145 → 46,622 (-3,2 %) | 67,260 → 60,020 (-10,8 %) | 75,809 → 68,228 (-10,0 %) | 132,458 → 76,508 (-42,2 %) | 161,131 → 372,539 (+131,2 %) |
| wasm | fixed | 0,402 → 0,363 (-9,8 %) | 0,934 → 0,773 (-17,2 %) | 1,790 → 1,087 (-39,3 %) | 9,029 → 5,727 (-36,6 %) | 71,464 → 15,519 (-78,3 %) |
| wasm | recalc | 0,382 → 0,315 (-17,5 %) | 0,750 → 0,555 (-26,0 %) | 1,303 → 0,627 (-51,9 %) | 4,727 → 1,436 (-69,6 %) | 18,770 → 13,539 (-27,9 %) |
| wasm | paint-last | 30,167 → 30,398 (+0,8 %) | 43,933 → 44,372 (+1,0 %) | 47,515 → 46,496 (-2,1 %) | 54,064 → 53,332 (-1,4 %) | 350,719 → 59,512 (-83,0 %) |
| wasm | late-paint-last | 30,447 → 29,261 (-3,9 %) | 40,188 → 38,209 (-4,9 %) | 47,040 → 45,775 (-2,7 %) | 52,908 → 50,827 (-3,9 %) | 53,714 → 52,849 (-1,6 %) |
| wasm | paint-startSerial | 45,922 → 43,970 (-4,3 %) | 59,395 → 58,277 (-1,9 %) | 62,803 → 61,271 (-2,4 %) | 99,007 → 71,268 (-28,0 %) | 363,996 → 99,938 (-72,5 %) |

| Profil | Révision | Parcours | Moteur | CPU médian (%) | Mémoire min. (Mio) |
| --- | ---: | ---: | ---: | ---: | ---: |
| finalN | 0.68.0 | combined | native | 97,232 | 7853 |
| bothN | 0.67.0 | combined | native | 93,457 | 8156 |
| bothW | 0.67.0 | combined | wasm | 96,139 | 7654 |
| finalW | 0.68.0 | combined | wasm | 82,655 | 8182 |
| finalW2 | 0.68.0 | combined | wasm | 88,866 | 7949 |
| bothW2 | 0.67.0 | combined | wasm | 82,685 | 8226 |
| bothN2 | 0.67.0 | combined | native | 86,531 | 8475 |
| finalN2 | 0.68.0 | combined | native | 82,155 | 8001 |
| finalN3 | 0.68.0 | combined | native | 88,362 | 8410 |
| bothN3 | 0.67.0 | combined | native | 89,632 | 8172 |
| bothW3 | 0.67.0 | combined | wasm | 84,912 | 8187 |
| finalW3 | 0.68.0 | combined | wasm | 82,640 | 8323 |
| rotfinalN | 0.68.0 | science | native | 88,574 | 7358 |
| rotbothN | 0.67.0 | science | native | 94,268 | 7077 |
| rotbothW | 0.67.0 | science | wasm | 92,601 | 7000 |
| rotfinalW | 0.68.0 | science | wasm | 77,376 | 6903 |
| rotfinalW2 | 0.68.0 | science | wasm | 77,734 | 8079 |
| rotbothW2 | 0.67.0 | science | wasm | 92,597 | 7882 |
| rotbothN2 | 0.67.0 | science | native | 78,585 | 7833 |
| rotfinalN2 | 0.68.0 | science | native | 99,908 | 6719 |
| rotfinalN3 | 0.68.0 | science | native | 99,277 | 5516 |
| rotbothN3 | 0.67.0 | science | native | 96,150 | 7751 |
| rotbothW3 | 0.67.0 | science | wasm | 99,805 | 7895 |
| rotfinalW3 | 0.68.0 | science | wasm | 99,713 | 7348 |
| scopeW | 0.68.0 | scope | wasm | 97,756 | 6797 |

## Référence MathWorks

Durées en millisecondes P50 / P95 pour 31 observations par cas de la campagne [52748711862](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52748711862). Cette campagne compile séparément les sources de d3a503a. Elle ne constitue pas un classement des six VSIX face à MATLAB.

| Script | MATLAB | Rust | Worker natif | Portable | Auto |
| --- | ---: | ---: | ---: | ---: | ---: |
| matrix | 0,366 / 0,384 | 0,014 / 0,015 | 0,027 / 0,050 | 0,030 / 0,046 | 0,029 / 0,058 |
| large | 1,658 / 1,720 | 0,046 / 0,054 | 0,025 / 0,035 | 0,032 / 0,053 | 0,028 / 0,040 |
| power | 0,098 / 0,105 | 0,006 / 0,008 | 0,024 / 0,032 | 0,030 / 0,038 | 0,033 / 0,040 |
| fourier | 0,167 / 0,177 | 0,042 / 0,052 | 0,142 / 0,241 | 0,218 / 0,771 | 0,131 / 0,231 |
| filtering | 0,375 / 0,390 | 0,113 / 0,127 | 0,223 / 0,327 | 0,198 / 0,923 | 0,218 / 0,348 |
| singular | 0,092 / 0,118 | 0,003 / 0,003 | 0,025 / 0,047 | 0,028 / 0,043 | 0,027 / 0,051 |
| response | 0,961 / 1,074 | 0,048 / 0,049 | 0,104 / 0,192 | 0,111 / 0,170 | 0,124 / 0,213 |
| simulation | 57,218 / 62,444 | 0,017 / 0,017 | 0,083 / 0,206 | 0,063 / 0,135 | 0,129 / 0,258 |
| drift | 0,608 / 0,643 | 0,013 / 0,015 | 0,071 / 0,154 | 0,084 / 0,820 | 0,087 / 0,174 |
| sweep | 0,474 / 0,495 | 0,064 / 0,070 | 0,168 / 0,316 | 0,262 / 1,138 | 0,169 / 0,304 |
| solve | 0,330 / 0,653 | 0,012 / 0,013 | 0,073 / 0,227 | 0,088 / 1,351 | 0,072 / 0,199 |
| vector | 0,042 / 0,050 | 0,008 / 0,008 | 0,113 / 0,292 | 0,083 / 0,278 | 0,090 / 0,573 |
| changing | 0,488 / 0,518 | 0,076 / 0,084 | 0,186 / 0,291 | 0,232 / 0,363 | 0,183 / 0,284 |
| primefft | 0,335 / 0,361 | 0,020 / 0,020 | 0,078 / 0,172 | 0,132 / 1,500 | 0,076 / 0,165 |
| varysvd | 0,353 / 0,382 | 0,077 / 0,082 | 0,180 / 0,274 | 0,310 / 1,106 | 0,179 / 0,242 |
| rankpair | 0,481 / 0,497 | 0,078 / 0,082 | 0,163 / 0,235 | 0,259 / 1,122 | 0,147 / 0,241 |

## FFT complexe 4 096 sur Apple Silicon

Durées en ms, puis nombre de dépassements et position du maximum dans chaque série à chaud. Ces compteurs complètent les percentiles sans enlever aucun appel. Les deux valeurs de chaque cellule suivent l’ordre 0.67.0 → 0.68.0. La durée inclut la session et l’aller-retour avec le moteur. Ces données ne permettent pas d’attribuer un pic au seul noyau FFT. La trace directe ne possède pas d’horodatage de suspension du processus.

| Passage | Appels | P95 | P99 | P99,9 | Pic | ≥ 1 ms | ≥ 10 ms | Position du pic |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5000 | 0,181 → 0,165 | 0,319 → 0,237 | 1,321 → 1,227 | 13,202 → 29,301 | 8 → 6 | 2 → 1 | 1731 → 1750 |
| 2 | 5000 | 0,103 → 0,106 | 0,186 → 0,183 | 0,571 → 0,580 | 1,149 → 3,548 | 2 → 3 | 0 → 0 | 2584 → 2731 |
| 3 | 5000 | 0,159 → 0,137 | 0,293 → 0,204 | 0,925 → 0,621 | 5,930 → 7,570 | 5 → 3 | 0 → 0 | 2298 → 2223 |
| 4 | 5000 | 0,128 → 0,123 | 0,189 → 0,177 | 1,073 → 1,065 | 2,082 → 11,476 | 6 → 6 | 0 → 1 | 1257 → 1190 |
| 5 | 5000 | 0,143 → 0,112 | 0,195 → 0,168 | 0,330 → 0,280 | 0,823 → 1,575 | 0 → 1 | 0 → 0 | 1805 → 740 |
| 1 | 20000 | 0,153 → 0,164 | 0,217 → 0,243 | 0,539 → 0,551 | 5,063 → 3,694 | 9 → 6 | 0 → 0 | 306 → 606 |
| 2 | 20000 | 0,176 → 0,173 | 0,338 → 0,329 | 1,078 → 1,147 | 7,860 → 5,784 | 28 → 27 | 0 → 0 | 18431 → 737 |
| 3 | 20000 | 0,116 → 0,090 | 0,187 → 0,154 | 0,371 → 0,252 | 1,434 → 3,487 | 3 → 3 | 0 → 0 | 12734 → 9429 |
| 4 | 20000 | 0,177 → 0,176 | 0,332 → 0,324 | 1,163 → 1,321 | 3,815 → 22,739 | 34 → 27 | 0 → 2 | 19862 → 19017 |
| 5 | 20000 | 0,145 → 0,151 | 0,196 → 0,221 | 0,410 → 0,486 | 14,876 → 13,688 | 3 → 8 | 1 → 1 | 9689 → 9667 |

## Contrôle complémentaire des FFT sur Linux x64

Le premier [essai du diagnostic](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752725466) a révélé une restriction du banc aux lancements natifs pour les phases isolées. La correction [ff36f1f](https://github.com/MariusYvard/matlab-free-vscode/commit/ff36f1f) autorise aussi le mode portable. Les contrôles de trames et les chronomètres restent les mêmes. Les cinq campagnes principales n’utilisent pas cette option. Les données incomplètes de cet essai sont conservées séparément.

[Diagnostic d’ordre](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52753192227). Trois machines Linux x64 exécutent chacune les deux moteurs de chaque paire. Ces essais WASM sur Linux sont séparés des cinq campagnes WASM sur Windows. Chaque machine mesure deux fois les scénarios dans chaque sens, puis isole les trois FFT avec la 0.67 en premier (AB), la 0.68 en premier (BA) et un ordre alterné. Après 500 appels de chauffe, chaque version effectue 20 000 appels par série. Les colonnes Δ sont les médianes des variations appariées. La dernière colonne indique la coïncidence temporelle avec une collecte de mémoire de Node parmi les appels au moins aussi lents que le P99. Le recouvrement ne démontre pas à lui seul une causalité.

| Moteur | Cas | Ordre | Séries | Δ P50 | Δ P95 | Δ P99 | Δ P99,9 | Δ maximum | Hausses P99 | GC au P99 |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| linux-x64 | fft-4096-complex | normal | 6 | -11,1 % | -6,0 % | +54,6 % | +2,1 % | +0,6 % | 4 | — |
| linux-x64 | fft-4096-complex | reverse | 6 | -11,6 % | -8,5 % | -6,2 % | +6,7 % | +6,7 % | 2 | — |
| linux-x64 | fft-4096-complex | AB | 3 | +3,8 % | -7,3 % | -2,6 % | +0,5 % | +32,1 % | 1 | 481/600 → 458/600 |
| linux-x64 | fft-4096-complex | BA | 3 | -2,7 % | -7,1 % | +3,0 % | +7,0 % | -31,1 % | 2 | 391/600 → 490/600 |
| linux-x64 | fft-4096-complex | rotate | 3 | -1,5 % | -13,5 % | -13,1 % | -10,9 % | +27,3 % | 0 | 538/600 → 477/600 |
| linux-x64 | fft-997-complex | normal | 6 | +0,1 % | +0,2 % | +0,1 % | -3,2 % | -19,9 % | 3 | — |
| linux-x64 | fft-997-complex | reverse | 6 | -0,1 % | +0,1 % | +1,2 % | -1,5 % | +15,3 % | 4 | — |
| linux-x64 | fft-997-complex | AB | 3 | -0,4 % | -0,5 % | +4,6 % | +1,0 % | +18,3 % | 2 | 496/600 → 514/600 |
| linux-x64 | fft-997-complex | BA | 3 | -20,3 % | -2,7 % | -24,1 % | -4,1 % | +88,9 % | 0 | 470/600 → 513/600 |
| linux-x64 | fft-997-complex | rotate | 3 | -0,9 % | -0,3 % | +5,9 % | -1,1 % | +34,6 % | 2 | 513/600 → 482/600 |
| linux-x64 | fft-1025-real | normal | 6 | +0,3 % | +0,2 % | +2,6 % | +3,3 % | +36,4 % | 6 | — |
| linux-x64 | fft-1025-real | reverse | 6 | +0,4 % | +1,3 % | -1,9 % | +0,7 % | +32,0 % | 2 | — |
| linux-x64 | fft-1025-real | AB | 3 | +0,3 % | -1,6 % | +2,9 % | -0,6 % | -20,4 % | 2 | 462/600 → 512/600 |
| linux-x64 | fft-1025-real | BA | 3 | +0,2 % | -0,0 % | +65,0 % | +2,2 % | +3,1 % | 2 | 491/600 → 487/600 |
| linux-x64 | fft-1025-real | rotate | 3 | -4,1 % | -0,2 % | +2,2 % | +7,0 % | -45,1 % | 2 | 489/600 → 500/600 |
| wasm | fft-4096-complex | normal | 6 | +2,8 % | +3,8 % | +1,9 % | +1,3 % | -10,7 % | 6 | — |
| wasm | fft-4096-complex | reverse | 6 | +0,2 % | -0,4 % | +0,2 % | -1,2 % | -3,1 % | 3 | — |
| wasm | fft-4096-complex | AB | 3 | -0,9 % | -3,4 % | -0,1 % | -0,6 % | +59,9 % | 1 | 5/600 → 14/600 |
| wasm | fft-4096-complex | BA | 3 | +0,1 % | +0,6 % | +1,7 % | -0,1 % | -14,9 % | 3 | 3/600 → 15/600 |
| wasm | fft-4096-complex | rotate | 3 | -0,1 % | -1,6 % | +0,1 % | +2,2 % | +6,1 % | 2 | 10/600 → 8/600 |
| wasm | fft-997-complex | normal | 6 | -21,5 % | -23,3 % | -15,3 % | -16,6 % | -34,1 % | 0 | — |
| wasm | fft-997-complex | reverse | 6 | -20,9 % | -22,0 % | -14,5 % | -14,8 % | -48,6 % | 0 | — |
| wasm | fft-997-complex | AB | 3 | -19,6 % | -21,6 % | -16,8 % | -13,1 % | -9,5 % | 0 | 5/600 → 4/600 |
| wasm | fft-997-complex | BA | 3 | -23,0 % | -24,7 % | -17,3 % | -14,0 % | +22,0 % | 0 | 9/600 → 10/600 |
| wasm | fft-997-complex | rotate | 3 | -22,3 % | -21,8 % | -17,3 % | -12,2 % | -81,0 % | 0 | 6/600 → 7/600 |
| wasm | fft-1025-real | normal | 6 | -71,3 % | -73,1 % | -56,7 % | -55,2 % | -10,8 % | 0 | — |
| wasm | fft-1025-real | reverse | 6 | -72,9 % | -74,4 % | -56,7 % | -56,0 % | -43,8 % | 0 | — |
| wasm | fft-1025-real | AB | 3 | -71,9 % | -69,4 % | -57,1 % | -49,6 % | -9,6 % | 0 | 10/600 → 4/600 |
| wasm | fft-1025-real | BA | 3 | -72,0 % | -68,5 % | -57,4 % | -53,2 % | +1,0 % | 0 | 9/601 → 8/600 |
| wasm | fft-1025-real | rotate | 3 | -72,0 % | -69,7 % | -56,6 % | -52,4 % | +5,3 % | 0 | 7/600 → 7/601 |

### Recouvrement des appels par le ramasse-miettes de Node

Pour chaque version, neuf séries isolées de 20 000 appels par scénario, hors chauffe. La colonne complète donne la médiane des neuf P99 et conserve tous les appels. La dernière colonne, descriptive, recalcule ce chiffre sur le seul sous-ensemble sans chevauchement temporel observé. Elle ne sert ni au classement ni au calcul des gains. Les données détaillées figurent dans gc-068.json. Les distributions des neuf séries ne se confondent pas avec les séries appariées des cinq campagnes.

| Édition | FFT | Version | Appels avec GC | Parmi les appels ≥ P99 | P99 complet µs | P99 du sous-ensemble sans GC observé µs |
|---|---|---|---:|---:|---:|---:|
| linux-x64 | fft-4096-complex | 0.67.0 | 3792 / 180000 | 1410 / 1800 | 258.28 | 94.84 |
| linux-x64 | fft-4096-complex | 0.68.0 | 3530 / 180000 | 1425 / 1800 | 262.00 | 156.48 |
| linux-x64 | fft-997-complex | 0.67.0 | 1552 / 180000 | 1479 / 1800 | 106.64 | 58.61 |
| linux-x64 | fft-997-complex | 0.68.0 | 1550 / 180000 | 1509 / 1800 | 154.47 | 57.92 |
| linux-x64 | fft-1025-real | 0.67.0 | 1463 / 180000 | 1442 / 1800 | 159.77 | 54.71 |
| linux-x64 | fft-1025-real | 0.68.0 | 1591 / 180000 | 1499 / 1800 | 181.46 | 55.06 |
| wasm | fft-4096-complex | 0.67.0 | 18 / 180000 | 18 / 1800 | 50.01 | 49.96 |
| wasm | fft-4096-complex | 0.68.0 | 37 / 180000 | 37 / 1800 | 50.17 | 50.08 |
| wasm | fft-997-complex | 0.67.0 | 20 / 180000 | 20 / 1800 | 48.06 | 47.95 |
| wasm | fft-997-complex | 0.68.0 | 21 / 180000 | 21 / 1800 | 39.22 | 39.15 |
| wasm | fft-1025-real | 0.67.0 | 26 / 180000 | 26 / 1801 | 58.52 | 58.42 |
| wasm | fft-1025-real | 0.68.0 | 19 / 180000 | 19 / 1801 | 25.32 | 25.30 |

La commande native inclut la communication par tubes et la construction des tampons par Node. La lecture de contrôle de la matrice suit le chronométrage. Les allocations du programme de contrôle peuvent décaler une collecte vers l’appel suivant. Sur 4 096 points x64, le chevauchement avec Node concerne 1 425 des 1 800 appels les plus lents de la 0.68. La variabilité restante sans chevauchement et l’effet de l’ordre interdisent d’attribuer tous les pics au GC. WASM exécute ses appels dans le processus. Les formes de transfert et de mise en mémoire sont différentes.

## Effet de l’ordre sur la FFT complexe 4 096 Windows

Les séries complémentaires de 20 000 commandes alternent la position du scénario dans la suite longue et l’ordre des deux révisions dans des lancements isolés. AB commence par la 0.67.0 et BA par la 0.68.0, puis les versions alternent. Rotate inverse également cet ordre tous les douze appels. La dernière colonne indique la coïncidence des appels lents avec le ramasse-miettes lorsque l’instrumentation est disponible. Une coïncidence ne démontre pas une causalité.

| Source | Position | Essais | Δ P50 | Δ P95 | P99 µs | Δ P99 | Δ P99,9 | GC au P99 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| GitHub initial | Fin | 3 | -3,7 % | -1,3 % | 235,81 → 242,81 | +8,1 % | -0,0 % | — |
| GitHub initial | Début | 2 | -4,3 % | -3,0 % | 106,95 → 105,30 | -1,0 % | +1,0 % | — |
| PC v24.22.2 | AB | 3 | -7,2 % | -8,7 % | 369,81 → 346,61 | -7,9 % | -7,3 % | 510/600 → 465/600 |
| PC v24.22.2 | BA | 3 | -6,1 % | -3,1 % | 311,10 → 318,90 | +1,3 % | +7,8 % | 561/600 → 561/600 |
| PC v24.22.2 | Début | 3 | -6,7 % | +0,1 % | 217,91 → 219,80 | +0,9 % | +6,5 % | — |
| PC v24.22.2 | Fin | 3 | -5,2 % | -3,3 % | 232,20 → 226,90 | -2,2 % | -1,1 % | — |
| PC v24.22.2 | rotate | 3 | -7,7 % | -1,5 % | 340,90 → 333,50 | +3,1 % | +3,5 % | 526/600 → 534/600 |
| PC v26.15.1 | AB | 3 | -10,7 % | -3,0 % | 229,30 → 224,00 | +0,0 % | +6,9 % | 386/600 → 413/600 |
| PC v26.15.1 | BA | 3 | -4,5 % | +8,1 % | 234,10 → 243,20 | +20,5 % | +12,0 % | 343/600 → 491/600 |
| PC v26.15.1 | Début | 3 | -11,9 % | -3,3 % | 158,10 → 155,10 | -1,3 % | -3,0 % | — |
| PC v26.15.1 | Fin | 3 | -5,1 % | -4,7 % | 198,00 → 187,00 | -5,6 % | -9,0 % | — |
| PC v26.15.1 | rotate | 3 | -6,9 % | -7,4 % | 257,00 → 254,80 | -0,9 % | +2,7 % | 436/600 → 419/600 |

## Matrices reconstruites dans le worker Windows

Le parcours bands demande à chaque commande de construire A et B de taille 128 × 128 avec sinus et cosinus, modifie trois cellules de A puis calcule le produit. Le P95 des cinq paires Windows sur GitHub varie de +0,0 %. Sur le PC, cinq passages avec une paire neuve à chaque fois donnent -6,4 % sous Node 24.22.2 et -1,8 % sous Node 26.15.1. Pour columns055, les écarts sont de -1,3 % sur GitHub, -1,2 % et -3,4 % sur ce PC.

Un diagnostic complémentaire modifie les entrées préparées, avec 20 tours de chauffe puis 800 commandes instrumentées par paire. Chaque sortie est comparée en binaire. Les colonnes ci-dessous sont les médianes de cinq écarts appariés du P95 des commandes, en incluant le worker.

| Préparation | Node 24.22.2 | Node 26.15.1 |
|---|---:|---:|
| Reconstruction de A et B, trois écritures, produit | -0,6 % | -5,9 % |
| Reconstruction de A seule, trois écritures, produit | -1,4 % | -5,4 % |
| Reconstruction de B seule, trois écritures, produit | -5,3 % | -4,5 % |
| Réutilisation des deux entrées, trois écritures, produit | -3,0 % | -5,3 % |
| Préparation des deux entrées avec lecture de deux scalaires | +0,0 % | +1,5 % |

Les deux versions emploient la même vérification de la trace d’édition du calcul précédent. Les mesures comparent le parcours complet, avec analyse des instructions et exécution. Elles ne permettent pas d’isoler une modification du noyau de multiplication.

## Décomposition des plus grands pics observés

Pour les workers, chaque ligne donne le maximum des cinq séries instrumentées du scénario choisi en µs. Les intervalles proviennent du même appel. IPC inclut l’attente du processus. Les temps arrondis peuvent présenter un écart de quelques microsecondes. Le rapport interactif fournit les 180 paires de profils.

| Cible | Scénario | Version | Total | Aller | File | Encodage | Rust | IPC | Décodage | Retour |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | bands | 0.67.0 | 3499 | 38 | — | 7 | 85 | — | 7 | 3363 |
| wasm | bands | 0.68.0 | 10580 | 18 | — | 8 | 164 | — | 16 | 10376 |
| wasm | columns055 | 0.67.0 | 6542 | 6236 | — | 38 | 137 | — | 23 | 108 |
| wasm | columns055 | 0.68.0 | 13149 | 11 | — | 4 | 913 | — | 19 | 12202 |
| wasm | primefft | 0.67.0 | 23182 | 20504 | — | 40 | 208 | — | 27 | 2404 |
| wasm | primefft | 0.68.0 | 11199 | 189 | — | 15 | 193 | — | 13 | 10789 |
| win32-x64 | bands | 0.67.0 | 6035 | 150 | 1 | 47 | 94 | 307 | 15 | 5421 |
| win32-x64 | bands | 0.68.0 | 5958 | 103 | 1 | 37 | 79 | 228 | 12 | 5498 |
| win32-x64 | columns055 | 0.67.0 | 2728 | 71 | 1 | 14 | 76 | 2461 | 25 | 79 |
| win32-x64 | columns055 | 0.68.0 | 2682 | 22 | 0 | 7 | 38 | 2563 | 12 | 40 |
| win32-x64 | primefft | 0.67.0 | 1756 | 155 | 1 | 31 | 95 | 261 | 95 | 1119 |
| win32-x64 | primefft | 0.68.0 | 1009 | 25 | 0 | 35 | 105 | 774 | 15 | 55 |
| linux-x64 | bands | 0.67.0 | 1598 | 94 | 0 | 29 | 79 | 145 | 42 | 1209 |
| linux-x64 | bands | 0.68.0 | 857 | 577 | 1 | 12 | 70 | 121 | 12 | 65 |
| linux-x64 | columns055 | 0.67.0 | 8742 | 6565 | 1 | 15 | 68 | 481 | 15 | 1598 |
| linux-x64 | columns055 | 0.68.0 | 843 | 93 | 0 | 33 | 105 | 196 | 34 | 383 |
| linux-x64 | primefft | 0.67.0 | 2403 | 148 | 1 | 29 | 91 | 152 | 60 | 1923 |
| linux-x64 | primefft | 0.68.0 | 827 | 18 | 0 | 4 | 44 | 657 | 12 | 93 |
| linux-arm64 | bands | 0.67.0 | 3713 | 42 | 0 | 8 | 65 | 3400 | 40 | 157 |
| linux-arm64 | bands | 0.68.0 | 1343 | 958 | 1 | 33 | 83 | 176 | 15 | 76 |
| linux-arm64 | columns055 | 0.67.0 | 5943 | 5128 | 1 | 21 | 87 | 572 | 19 | 117 |
| linux-arm64 | columns055 | 0.68.0 | 4183 | 3329 | 0 | 17 | 68 | 646 | 16 | 106 |
| linux-arm64 | primefft | 0.67.0 | 1211 | 141 | 0 | 29 | 94 | 194 | 33 | 719 |
| linux-arm64 | primefft | 0.68.0 | 897 | 567 | 1 | 12 | 89 | 152 | 10 | 66 |
| darwin-x64 | bands | 0.67.0 | 4028 | 937 | 20 | 253 | 952 | 1658 | 61 | 147 |
| darwin-x64 | bands | 0.68.0 | 9695 | 126 | 0 | 9063 | 160 | 199 | 14 | 132 |
| darwin-x64 | columns055 | 0.67.0 | 17923 | 16665 | 1 | 29 | 128 | 900 | 22 | 179 |
| darwin-x64 | columns055 | 0.68.0 | 7035 | 3587 | 3 | 60 | 192 | 2506 | 136 | 551 |
| darwin-x64 | primefft | 0.67.0 | 16516 | 47 | 1 | 7 | 69 | 123 | 8 | 16261 |
| darwin-x64 | primefft | 0.68.0 | 10497 | 559 | 30 | 482 | 8637 | 569 | 17 | 204 |
| darwin-arm64 | bands | 0.67.0 | 3548 | 15 | 0 | 8 | 84 | 2888 | 428 | 123 |
| darwin-arm64 | bands | 0.68.0 | 2296 | 422 | 1 | 9 | 419 | 619 | 519 | 308 |
| darwin-arm64 | columns055 | 0.67.0 | 5243 | 3973 | 1 | 16 | 143 | 907 | 34 | 170 |
| darwin-arm64 | columns055 | 0.68.0 | 9734 | 1014 | 1 | 19 | 91 | 5734 | 40 | 2836 |
| darwin-arm64 | primefft | 0.67.0 | 2521 | 81 | 1 | 23 | 1020 | 1207 | 33 | 156 |
| darwin-arm64 | primefft | 0.68.0 | 3407 | 32 | 0 | 7 | 147 | 88 | 5 | 3127 |

Pour la sortie texte, chaque ligne donne le maximum après échauffement sur 160 lots par profil en ms. La colonne texte mesure l’écart entre fin de commande et observation du texte. Les intervalles peuvent se chevaucher.

| Profil | Mode | Version | Total | Commande | Texte | Rendu |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| finalN | native | 0.68.0 | 101,947 | 2,319 | 28,428 | 71,200 |
| bothN | native | 0.67.0 | 341,573 | 2,212 | 329,161 | 10,200 |
| bothW | wasm | 0.67.0 | 67,455 | 23,809 | 31,546 | 12,100 |
| finalW | wasm | 0.68.0 | 59,512 | 1,074 | 41,539 | 16,900 |
| finalW2 | wasm | 0.68.0 | 344,649 | 0,851 | 330,599 | 13,200 |
| bothW2 | wasm | 0.67.0 | 350,719 | 1,059 | 337,360 | 12,300 |
| bothN2 | native | 0.67.0 | 60,562 | 1,598 | 46,164 | 12,800 |
| finalN2 | native | 0.68.0 | 352,463 | 0,962 | 338,701 | 12,800 |
| finalN3 | native | 0.68.0 | 78,418 | 2,505 | 65,713 | 10,200 |
| bothN3 | native | 0.67.0 | 91,057 | 35,244 | 43,513 | 12,300 |
| bothW3 | wasm | 0.67.0 | 358,740 | 15,602 | 333,338 | 9,800 |
| finalW3 | wasm | 0.68.0 | 54,231 | 1,405 | 38,426 | 14,400 |

## Séries détaillées en microsecondes


### wasm

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 5,900 → 5,900 | +0,0 % | 12,900 → 13,200 | 17,000 → 16,700 | +0,0 % | 32,101 → 34,105 | -3,3 % | 103,911 → 80,327 | 3722,100 → 7232,400 | -21,0 % | 2 |
| critical | rows-3-auto | 24,300 → 24,200 | -1,2 % | 29,300 → 29,700 | 34,800 → 34,005 | -2,3 % | 54,005 → 54,302 | -0,2 % | 73,601 → 80,204 | 129,000 → 170,500 | +5,0 % | 0 |
| critical | shape-256x256x256 | 33,400 → 33,300 | -0,4 % | 40,100 → 39,900 | 45,200 → 44,805 | -0,9 % | 64,504 → 63,501 | +0,3 % | 79,801 → 92,602 | 178,600 → 172,800 | -0,2 % | 1 |
| critical | shape-384x64x32 | 7,000 → 6,900 | +0,0 % | 10,200 → 10,200 | 11,600 → 11,600 | +0,9 % | 19,411 → 19,718 | +5,2 % | 47,501 → 46,901 | 143,400 → 113,700 | -15,3 % | 3 |
| critical | shape-512x64x32 | 7,800 → 8,000 | +0,0 % | 12,200 → 12,300 | 14,800 → 14,800 | +0,6 % | 22,200 → 23,204 | +4,0 % | 48,601 → 51,702 | 119,700 → 196,100 | +83,6 % | 3 |
| critical | fft-997-complex | 37,400 → 28,200 | -21,5 % | 40,700 → 31,800 | 57,310 → 43,905 | -21,8 % | 74,000 → 64,301 | -16,5 % | 97,403 → 87,004 | 254,600 → 229,100 | -22,8 % | 0 |
| critical | fft-1025-real | 48,700 → 14,300 | -70,5 % | 52,800 → 16,400 | 65,115 → 18,500 | -70,2 % | 82,001 → 35,904 | -57,9 % | 105,906 → 61,304 | 361,200 → 201,800 | -57,3 % | 0 |
| critical | fft-4096-complex | 33,100 → 32,500 | +0,3 % | 39,200 → 38,200 | 52,805 → 55,005 | +0,2 % | 68,901 → 70,000 | +0,4 % | 94,804 → 97,200 | 389,200 → 1710,600 | -21,5 % | 3 |
| tails | shape-384x64x32 | 7,500 → 7,600 | +1,3 % | 13,000 → 13,000 | 14,400 → 14,400 | +0,0 % | 29,501 → 27,700 | -2,2 % | 51,002 → 50,801 | 1352,300 → 263,100 | -81,6 % | 2 |
| tails | fft-997-complex | 36,100 → 28,100 | -22,3 % | 38,300 → 30,400 | 48,500 → 37,500 | -23,2 % | 68,700 → 56,302 | -16,3 % | 99,501 → 87,101 | 291,200 → 293,200 | -20,5 % | 0 |
| tails | fft-1025-real | 49,500 → 13,300 | -71,8 % | 52,600 → 15,500 | 68,000 → 17,900 | -71,4 % | 86,100 → 33,901 | -60,7 % | 117,601 → 60,700 | 370,000 → 291,800 | -45,2 % | 0 |
| tails | fft-4096-complex | 31,900 → 32,300 | +1,3 % | 35,700 → 36,010 | 45,800 → 47,200 | +1,3 % | 66,200 → 67,701 | +2,2 % | 101,400 → 101,200 | 845,200 → 947,800 | +6,8 % | 4 |
| worker | repeat-large | 52,000 → 52,000 | +0,0 % | 66,000 → 64,100 | 76,000 → 76,050 | +0,1 % | 124,070 → 121,040 | -0,1 % | 619,332 → 593,313 | 3425,000 → 3874,000 | +1,6 % | 3 |
| worker | repeat-power | 51,000 → 51,000 | +0,0 % | 63,000 → 63,000 | 73,000 → 75,000 | +1,9 % | 110,030 → 111,080 | -2,5 % | 587,178 → 574,245 | 842,000 → 823,000 | -2,9 % | 3 |
| worker | repeat-singular | 50,000 → 51,000 | +0,0 % | 63,000 → 63,000 | 75,000 → 72,050 | -2,5 % | 109,010 → 119,020 | +7,1 % | 592,293 → 472,180 | 885,000 → 835,000 | -5,6 % | 2 |
| worker | variable-bands | 145,500 → 145,000 | -0,9 % | 209,000 → 199,000 | 230,050 → 223,050 | -3,0 % | 317,210 → 314,040 | +2,2 % | 2391,312 → 2421,097 | 9084,000 → 5312,000 | -21,2 % | 1 |
| worker | variable-primefft | 139,000 → 138,500 | +0,0 % | 228,000 → 228,000 | 253,050 → 256,150 | -1,5 % | 331,010 → 402,350 | -7,3 % | 6531,635 → 3434,168 | 20123,000 → 11189,000 | -34,3 % | 2 |
| worker | variable-columns055 | 124,000 → 123,000 | -0,8 % | 195,000 → 190,000 | 218,050 → 215,000 | -2,2 % | 312,010 → 292,610 | +1,9 % | 1877,479 → 3581,088 | 5734,000 → 12842,000 | +95,8 % | 0 |

### win32-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 49,900 → 49,700 | +0,0 % | 61,310 → 62,010 | 69,105 → 69,305 | +0,3 % | 93,303 → 91,101 | -1,8 % | 237,801 → 211,718 | 12070,500 → 3306,900 | -18,4 % | 3 |
| critical | rows-3-auto | 67,000 → 68,600 | +0,3 % | 92,000 → 93,400 | 140,805 → 141,105 | +1,8 % | 209,326 → 215,101 | +2,8 % | 266,302 → 256,602 | 1677,200 → 1556,700 | +42,1 % | 5 |
| critical | shape-256x256x256 | 88,700 → 88,500 | +0,3 % | 117,110 → 116,300 | 138,015 → 144,415 | +0,0 % | 213,702 → 213,200 | -0,4 % | 291,304 → 293,624 | 10777,100 → 10238,500 | -4,7 % | 3 |
| critical | shape-384x64x32 | 53,400 → 53,700 | +0,3 % | 74,100 → 74,800 | 88,510 → 90,005 | +1,4 % | 191,602 → 188,202 | -2,3 % | 243,001 → 245,001 | 504,400 → 3052,700 | -7,0 % | 3 |
| critical | shape-512x64x32 | 55,200 → 55,300 | +0,2 % | 77,000 → 78,300 | 106,320 → 108,945 | +2,2 % | 206,503 → 202,203 | -2,0 % | 264,405 → 269,005 | 1352,600 → 1806,900 | -15,9 % | 3 |
| critical | fft-997-complex | 62,800 → 62,800 | -0,0 % | 80,600 → 79,900 | 90,905 → 89,900 | +0,8 % | 131,905 → 130,902 | -1,7 % | 233,810 → 241,703 | 615,500 → 1205,000 | -0,8 % | 4 |
| critical | fft-1025-real | 60,600 → 60,500 | +0,5 % | 73,010 → 72,710 | 82,405 → 84,000 | +1,5 % | 128,926 → 133,001 | +0,2 % | 237,613 → 230,808 | 1207,000 → 401,000 | +6,5 % | 4 |
| critical | fft-4096-complex | 70,100 → 64,500 | -4,4 % | 94,310 → 88,100 | 114,800 → 98,405 | -6,3 % | 181,736 → 141,620 | -20,6 % | 263,803 → 274,102 | 880,500 → 1206,500 | +1,1 % | 1 |
| tails | shape-384x64x32 | 53,400 → 53,600 | +0,4 % | 72,510 → 73,200 | 84,700 → 85,500 | +1,9 % | 223,103 → 223,101 | -0,4 % | 283,000 → 271,401 | 604,500 → 1297,000 | +24,6 % | 4 |
| tails | fft-997-complex | 62,400 → 62,800 | +0,6 % | 77,400 → 77,600 | 87,200 → 87,300 | +0,4 % | 131,401 → 125,501 | -0,5 % | 274,700 → 265,904 | 1814,700 → 647,100 | -18,7 % | 5 |
| tails | fft-1025-real | 58,100 → 58,600 | +0,6 % | 73,000 → 73,500 | 81,505 → 82,000 | +0,6 % | 116,400 → 120,703 | +1,6 % | 294,300 → 288,302 | 1676,700 → 1445,300 | -15,7 % | 5 |
| tails | fft-4096-complex | 65,800 → 62,700 | -3,8 % | 88,000 → 85,300 | 99,500 → 96,700 | -2,8 % | 136,401 → 221,214 | +0,9 % | 295,104 → 291,701 | 2334,600 → 913,300 | -7,3 % | 1 |
| worker | repeat-large | 49,000 → 50,000 | +0,0 % | 64,000 → 62,000 | 74,050 → 75,000 | -0,1 % | 113,030 → 127,000 | +12,3 % | 683,743 → 566,660 | 1983,000 → 1948,000 | -2,7 % | 2 |
| worker | repeat-power | 49,000 → 49,000 | +0,0 % | 61,000 → 61,000 | 72,000 → 72,000 | -1,4 % | 111,000 → 100,010 | -4,7 % | 490,190 → 416,094 | 680,000 → 654,000 | -8,9 % | 1 |
| worker | repeat-singular | 51,000 → 51,000 | +0,0 % | 63,000 → 62,000 | 74,000 → 75,000 | +2,4 % | 107,020 → 116,060 | -0,8 % | 367,215 → 339,099 | 582,000 → 542,000 | +1,5 % | 4 |
| worker | variable-bands | 181,000 → 178,000 | -2,3 % | 255,000 → 255,000 | 275,050 → 273,050 | +0,0 % | 336,030 → 335,070 | -0,3 % | 889,693 → 573,708 | 5878,000 → 8850,000 | -37,0 % | 3 |
| worker | variable-primefft | 158,000 → 156,000 | -1,2 % | 213,000 → 212,000 | 252,100 → 256,050 | -0,7 % | 345,010 → 330,070 | -8,2 % | 779,166 → 511,075 | 2044,000 → 942,000 | -35,4 % | 1 |
| worker | variable-columns055 | 177,000 → 174,000 | -1,7 % | 246,000 → 243,000 | 281,050 → 279,050 | -1,3 % | 353,090 → 337,050 | -1,9 % | 1296,430 → 516,539 | 9718,000 → 5202,000 | -74,1 % | 1 |

### linux-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 33,721 → 33,312 | +0,5 % | 36,700 → 36,142 | 41,527 → 41,073 | +1,3 % | 58,488 → 49,487 | -4,0 % | 266,395 → 225,546 | 2930,467 → 3582,585 | -4,9 % | 3 |
| critical | rows-3-auto | 41,678 → 48,393 | -1,4 % | 63,429 → 65,911 | 131,958 → 136,282 | +1,8 % | 201,091 → 198,643 | +0,8 % | 279,126 → 283,205 | 2386,838 → 2468,344 | -9,6 % | 5 |
| critical | shape-256x256x256 | 68,406 → 68,243 | -0,2 % | 86,807 → 84,238 | 110,490 → 98,640 | -2,8 % | 207,698 → 203,850 | -1,9 % | 247,774 → 270,342 | 3253,508 → 1335,325 | -54,2 % | 2 |
| critical | shape-384x64x32 | 38,072 → 35,548 | +0,2 % | 44,910 → 44,733 | 63,916 → 64,486 | +0,9 % | 186,324 → 186,387 | +0,0 % | 227,527 → 225,145 | 642,053 → 439,844 | -27,7 % | 4 |
| critical | shape-512x64x32 | 36,254 → 35,269 | -1,7 % | 47,822 → 47,242 | 70,336 → 70,226 | +1,0 % | 149,259 → 153,976 | +0,8 % | 217,785 → 216,314 | 411,667 → 969,581 | +35,1 % | 3 |
| critical | fft-997-complex | 37,886 → 36,725 | +0,5 % | 49,535 → 48,905 | 53,903 → 55,173 | +0,1 % | 95,041 → 99,994 | +1,4 % | 253,036 → 226,446 | 545,600 → 487,683 | -6,9 % | 3 |
| critical | fft-1025-real | 39,569 → 39,574 | +0,7 % | 43,985 → 44,803 | 50,026 → 52,131 | +0,7 % | 89,613 → 93,751 | -0,6 % | 231,603 → 234,259 | 640,820 → 481,423 | -33,6 % | 3 |
| critical | fft-4096-complex | 52,630 → 45,611 | -11,1 % | 61,704 → 57,414 | 66,370 → 71,839 | -13,4 % | 80,042 → 88,309 | -9,2 % | 278,525 → 194,258 | 834,046 → 2718,132 | +15,3 % | 1 |
| tails | shape-384x64x32 | 36,243 → 35,922 | +0,3 % | 48,643 → 49,818 | 88,559 → 90,472 | +0,6 % | 200,822 → 203,058 | +1,1 % | 237,972 → 248,119 | 2347,875 → 2167,158 | +16,1 % | 4 |
| tails | fft-997-complex | 42,678 → 42,462 | -0,2 % | 48,923 → 48,633 | 53,109 → 53,389 | +0,5 % | 87,698 → 86,459 | +0,5 % | 259,370 → 263,829 | 1121,813 → 1330,420 | +8,4 % | 3 |
| tails | fft-1025-real | 38,735 → 38,695 | -0,1 % | 44,628 → 44,510 | 48,520 → 48,476 | -0,5 % | 62,635 → 61,674 | -0,7 % | 268,817 → 272,979 | 2168,333 → 2259,093 | -6,7 % | 1 |
| tails | fft-4096-complex | 46,530 → 40,334 | -10,5 % | 60,020 → 49,418 | 63,214 → 56,456 | -6,9 % | 197,456 → 88,867 | -14,7 % | 306,021 → 277,598 | 1314,146 → 1956,768 | -29,7 % | 0 |
| worker | repeat-large | 31,000 → 31,000 | +0,0 % | 38,000 → 38,000 | 43,000 → 44,000 | +1,7 % | 90,000 → 70,060 | -1,4 % | 710,328 → 567,885 | 3783,000 → 2191,000 | -5,2 % | 4 |
| worker | repeat-power | 24,000 → 25,000 | +0,0 % | 38,000 → 38,000 | 43,000 → 43,050 | -2,6 % | 67,000 → 56,010 | -8,2 % | 389,270 → 337,219 | 726,000 → 754,000 | -12,3 % | 1 |
| worker | repeat-singular | 35,000 → 33,000 | -2,5 % | 40,000 → 38,000 | 46,000 → 43,050 | +1,8 % | 78,020 → 61,040 | -10,6 % | 280,168 → 310,104 | 679,000 → 803,000 | +7,3 % | 3 |
| worker | variable-bands | 128,500 → 125,000 | -2,7 % | 161,100 → 159,000 | 196,050 → 176,050 | -3,6 % | 307,260 → 251,060 | -3,2 % | 539,065 → 548,819 | 5951,000 → 10686,000 | -22,4 % | 0 |
| worker | variable-primefft | 122,000 → 117,000 | -3,9 % | 153,000 → 155,000 | 167,000 → 168,000 | -1,0 % | 222,140 → 217,040 | -7,1 % | 678,959 → 393,346 | 1637,000 → 778,000 | -52,5 % | 1 |
| worker | variable-columns055 | 111,000 → 109,000 | -3,1 % | 137,000 → 133,000 | 157,000 → 147,000 | -3,7 % | 236,150 → 196,180 | -10,2 % | 791,202 → 467,196 | 3587,000 → 5658,000 | -48,1 % | 0 |

### linux-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 49,421 → 49,560 | +0,2 % | 55,366 → 55,061 | 58,885 → 59,052 | +0,1 % | 75,556 → 77,253 | -0,8 % | 284,287 → 271,092 | 1719,455 → 2818,301 | -1,5 % | 3 |
| critical | rows-3-auto | 91,362 → 91,463 | +0,3 % | 110,076 → 111,255 | 195,125 → 195,217 | -0,6 % | 248,527 → 254,396 | +2,4 % | 294,307 → 316,231 | 3987,772 → 2123,841 | -19,2 % | 2 |
| critical | shape-256x256x256 | 118,077 → 117,113 | -0,8 % | 134,221 → 133,430 | 157,685 → 154,607 | -0,4 % | 261,751 → 252,813 | -1,5 % | 295,281 → 292,619 | 3209,666 → 3133,999 | +78,1 % | 1 |
| critical | shape-384x64x32 | 66,532 → 68,014 | -0,5 % | 77,293 → 79,363 | 84,196 → 84,989 | -0,9 % | 244,050 → 241,597 | -1,0 % | 277,425 → 281,000 | 1132,502 → 697,484 | -1,0 % | 1 |
| critical | shape-512x64x32 | 70,652 → 72,266 | +0,5 % | 86,004 → 86,753 | 99,111 → 97,331 | -0,3 % | 246,740 → 250,450 | +0,5 % | 278,393 → 279,034 | 1162,988 → 1912,386 | +133,2 % | 0 |
| critical | fft-997-complex | 84,247 → 84,275 | +0,2 % | 95,540 → 96,518 | 102,181 → 103,499 | +0,4 % | 119,066 → 118,427 | +2,4 % | 298,528 → 303,226 | 1805,473 → 2464,711 | -4,8 % | 4 |
| critical | fft-1025-real | 70,802 → 70,858 | +0,1 % | 81,303 → 81,035 | 87,941 → 88,194 | -0,7 % | 106,481 → 109,123 | +0,3 % | 270,201 → 264,747 | 490,391 → 1129,063 | -20,3 % | 2 |
| critical | fft-4096-complex | 77,771 → 78,514 | +0,4 % | 89,013 → 91,852 | 98,115 → 96,477 | -0,4 % | 120,235 → 109,538 | -2,9 % | 298,934 → 148,762 | 1400,651 → 2260,048 | +66,2 % | 2 |
| tails | shape-384x64x32 | 65,601 → 66,186 | +0,5 % | 79,380 → 78,516 | 94,549 → 91,253 | -0,7 % | 262,897 → 264,368 | -0,7 % | 302,916 → 308,157 | 2191,783 → 1792,253 | +8,4 % | 2 |
| tails | fft-997-complex | 81,475 → 81,324 | +0,4 % | 92,708 → 93,083 | 98,090 → 97,778 | -0,1 % | 112,937 → 111,178 | -1,3 % | 301,079 → 306,983 | 2803,072 → 778,888 | -38,8 % | 2 |
| tails | fft-1025-real | 71,220 → 71,324 | +0,6 % | 79,674 → 79,892 | 84,531 → 84,443 | +0,9 % | 102,323 → 101,914 | -0,4 % | 363,803 → 356,992 | 1065,743 → 2843,125 | +169,1 % | 4 |
| tails | fft-4096-complex | 76,660 → 76,468 | +1,7 % | 88,348 → 86,939 | 94,594 → 91,490 | -0,2 % | 111,809 → 104,291 | -4,3 % | 326,357 → 321,115 | 1356,886 → 1282,674 | +11,7 % | 2 |
| worker | repeat-large | 55,000 → 54,000 | +0,0 % | 63,000 → 64,000 | 68,050 → 72,000 | +2,5 % | 125,030 → 131,180 | +22,4 % | 444,572 → 652,315 | 2015,000 → 1969,000 | -2,4 % | 3 |
| worker | repeat-power | 52,000 → 53,000 | +0,0 % | 60,000 → 59,000 | 66,000 → 65,000 | -1,6 % | 119,030 → 107,010 | -2,3 % | 499,103 → 473,004 | 1153,000 → 851,000 | -17,8 % | 0 |
| worker | repeat-singular | 53,000 → 53,000 | +0,0 % | 58,100 → 58,000 | 64,000 → 64,050 | +0,1 % | 119,010 → 113,030 | +7,6 % | 462,104 → 453,186 | 1046,000 → 779,000 | +8,3 % | 3 |
| worker | variable-bands | 244,000 → 235,000 | -3,0 % | 285,100 → 285,000 | 299,050 → 301,050 | -3,0 % | 348,030 → 351,060 | -2,4 % | 525,132 → 895,448 | 1160,000 → 8336,000 | +499,4 % | 1 |
| worker | variable-primefft | 245,000 → 240,000 | -1,0 % | 291,000 → 278,000 | 313,000 → 297,000 | -2,2 % | 371,030 → 360,120 | -1,9 % | 622,672 → 515,423 | 1710,000 → 938,000 | -41,6 % | 0 |
| worker | variable-columns055 | 222,000 → 224,000 | -1,2 % | 275,000 → 265,000 | 290,050 → 280,000 | -0,4 % | 332,140 → 320,040 | +3,2 % | 513,269 → 492,107 | 2780,000 → 3519,000 | -22,3 % | 2 |

### darwin-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 184,865 → 183,399 | +0,1 % | 242,050 → 244,587 | 268,562 → 272,018 | -0,3 % | 519,773 → 522,056 | +0,4 % | 3433,716 → 2918,634 | 88385,298 → 24041,851 | -27,7 % | 2 |
| critical | rows-3-auto | 285,731 → 288,218 | +0,9 % | 430,174 → 414,488 | 596,085 → 575,499 | +0,7 % | 1884,590 → 1482,535 | +2,1 % | 7781,646 → 8119,726 | 65751,162 → 121811,773 | +89,9 % | 3 |
| critical | shape-256x256x256 | 334,120 → 328,536 | -1,7 % | 473,832 → 474,920 | 565,100 → 546,535 | -3,3 % | 1328,748 → 1142,140 | -3,6 % | 7687,906 → 7404,197 | 134691,005 → 112214,106 | -16,7 % | 0 |
| critical | shape-384x64x32 | 241,112 → 245,156 | +1,1 % | 332,561 → 331,295 | 414,679 → 415,746 | -0,3 % | 698,919 → 680,882 | -2,0 % | 3668,135 → 7828,536 | 126319,505 → 105419,566 | -79,6 % | 2 |
| critical | shape-512x64x32 | 253,281 → 257,620 | +0,6 % | 387,443 → 393,196 | 544,334 → 554,926 | +1,9 % | 1696,207 → 1710,442 | -0,6 % | 6535,343 → 5818,510 | 126411,471 → 126078,201 | -70,7 % | 4 |
| critical | fft-997-complex | 249,765 → 252,322 | +1,0 % | 307,116 → 310,976 | 407,467 → 405,523 | -0,1 % | 888,511 → 797,480 | -3,8 % | 2096,987 → 4027,948 | 99513,273 → 91072,843 | +32,3 % | 2 |
| critical | fft-1025-real | 250,004 → 250,776 | +0,4 % | 308,480 → 309,906 | 344,039 → 353,397 | +0,6 % | 564,830 → 574,479 | -1,0 % | 2815,117 → 2711,899 | 20523,450 → 99375,272 | +80,1 % | 3 |
| critical | fft-4096-complex | 277,381 → 275,471 | +0,0 % | 348,259 → 350,417 | 403,708 → 412,945 | +1,5 % | 616,403 → 665,435 | +2,5 % | 1281,288 → 1909,623 | 37393,802 → 125795,760 | -3,2 % | 3 |
| tails | shape-384x64x32 | 203,513 → 203,506 | -0,0 % | 318,622 → 323,214 | 409,914 → 404,632 | +0,5 % | 656,412 → 625,882 | +0,6 % | 2423,195 → 2302,286 | 128243,427 → 98530,101 | +40,8 % | 3 |
| tails | fft-997-complex | 197,835 → 198,894 | +0,6 % | 297,690 → 299,181 | 344,455 → 348,284 | +1,0 % | 622,221 → 611,254 | -0,2 % | 2374,311 → 2922,339 | 215341,219 → 125310,184 | -7,5 % | 5 |
| tails | fft-1025-real | 203,793 → 205,540 | +0,6 % | 304,193 → 310,000 | 343,758 → 344,579 | +0,6 % | 654,147 → 646,926 | -1,1 % | 2420,470 → 2407,922 | 530412,256 → 156294,943 | -11,6 % | 4 |
| tails | fft-4096-complex | 232,375 → 229,029 | -1,3 % | 327,506 → 323,849 | 383,010 → 383,203 | -0,8 % | 691,333 → 732,596 | +1,9 % | 2536,803 → 2676,278 | 226277,156 → 125651,724 | +211,1 % | 2 |
| worker | repeat-large | 213,000 → 210,000 | -0,4 % | 293,100 → 289,000 | 323,050 → 315,050 | -1,0 % | 382,000 → 409,040 | +1,7 % | 1110,853 → 897,120 | 3973,000 → 4428,000 | +0,6 % | 2 |
| worker | repeat-power | 215,000 → 217,000 | +0,6 % | 316,000 → 322,100 | 340,050 → 361,050 | +1,8 % | 562,670 → 557,070 | -0,8 % | 1092,011 → 1285,016 | 19243,000 → 6898,000 | -11,4 % | 3 |
| worker | repeat-singular | 231,000 → 231,000 | +0,0 % | 293,000 → 294,000 | 323,100 → 324,100 | -0,3 % | 392,160 → 398,080 | -2,7 % | 1038,233 → 947,155 | 2168,000 → 1891,000 | +8,5 % | 2 |
| worker | variable-bands | 619,000 → 616,000 | -1,2 % | 766,100 → 759,100 | 820,250 → 832,150 | +1,2 % | 1119,050 → 1131,310 | +8,4 % | 2473,033 → 1683,038 | 24715,000 → 11593,000 | -47,9 % | 3 |
| worker | variable-primefft | 617,500 → 599,500 | -2,5 % | 728,000 → 737,200 | 907,900 → 896,450 | -2,2 % | 2158,310 → 2585,170 | +0,6 % | 3503,343 → 3949,995 | 14891,000 → 18018,000 | +19,1 % | 0 |
| worker | variable-columns055 | 626,000 → 606,000 | -2,1 % | 809,000 → 795,100 | 906,100 → 883,000 | -3,0 % | 1312,300 → 1352,480 | +3,1 % | 3384,606 → 1793,388 | 7948,000 → 36042,000 | +43,6 % | 1 |

### darwin-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 34,458 → 33,917 | -1,5 % | 75,958 → 74,833 | 98,596 → 99,673 | +0,7 % | 163,802 → 166,500 | +2,9 % | 1028,918 → 740,593 | 25855,792 → 5837,500 | +67,9 % | 3 |
| critical | rows-3-auto | 72,563 → 71,709 | +0,6 % | 174,512 → 173,096 | 211,169 → 213,684 | +1,6 % | 355,727 → 355,883 | +3,1 % | 720,999 → 743,109 | 6684,709 → 14908,542 | +123,0 % | 5 |
| critical | shape-256x256x256 | 123,834 → 124,792 | +0,6 % | 264,713 → 264,808 | 323,750 → 315,146 | -1,9 % | 499,280 → 476,711 | +1,1 % | 1408,604 → 1262,573 | 6505,959 → 9135,250 | -40,8 % | 2 |
| critical | shape-384x64x32 | 46,084 → 45,812 | -0,6 % | 119,545 → 120,142 | 146,966 → 149,333 | +1,6 % | 273,107 → 305,672 | -1,0 % | 645,504 → 587,980 | 10591,333 → 18885,375 | -59,5 % | 4 |
| critical | shape-512x64x32 | 49,875 → 50,083 | +0,4 % | 128,587 → 130,088 | 155,875 → 154,809 | -0,7 % | 319,929 → 319,711 | -0,1 % | 501,921 → 451,311 | 29388,084 → 8691,875 | -9,9 % | 2 |
| critical | fft-997-complex | 62,458 → 62,750 | -0,1 % | 111,799 → 109,275 | 147,925 → 148,719 | +0,5 % | 245,724 → 236,440 | +3,2 % | 887,175 → 651,686 | 17591,917 → 15957,958 | +2,0 % | 3 |
| critical | fft-1025-real | 64,145 → 64,042 | -0,2 % | 117,609 → 121,754 | 152,845 → 157,260 | +2,9 % | 236,340 → 231,268 | +1,0 % | 485,640 → 578,813 | 26178,958 → 5130,458 | -24,6 % | 4 |
| critical | fft-4096-complex | 55,792 → 55,542 | -0,7 % | 100,067 → 86,559 | 142,543 → 123,229 | -8,8 % | 195,379 → 182,889 | -14,1 % | 925,112 → 620,926 | 13202,375 → 29301,167 | +121,9 % | 1 |
| tails | shape-384x64x32 | 43,625 → 43,375 | -0,6 % | 99,050 → 98,879 | 129,333 → 131,877 | -0,8 % | 202,046 → 214,087 | +2,5 % | 557,926 → 522,184 | 26523,500 → 15032,792 | -16,5 % | 2 |
| tails | fft-997-complex | 63,500 → 63,459 | -0,1 % | 124,416 → 122,291 | 177,750 → 174,211 | +0,3 % | 256,305 → 255,085 | +0,4 % | 790,751 → 704,787 | 9238,583 → 15640,375 | +19,4 % | 3 |
| tails | fft-1025-real | 63,500 → 63,250 | -0,3 % | 100,800 → 98,333 | 150,919 → 148,090 | -1,9 % | 219,334 → 219,752 | -2,2 % | 494,320 → 490,832 | 6557,083 → 6167,666 | +6,7 % | 1 |
| tails | fft-4096-complex | 56,750 → 57,083 | -0,1 % | 121,258 → 131,958 | 153,377 → 164,169 | -0,7 % | 216,850 → 242,917 | -2,3 % | 538,769 → 551,382 | 14875,792 → 22739,167 | -8,0 % | 2 |
| worker | repeat-large | 30,000 → 30,000 | +0,0 % | 72,000 → 77,000 | 89,100 → 101,000 | +7,1 % | 147,050 → 148,190 | +0,1 % | 466,576 → 565,560 | 2662,000 → 2335,000 | +2,1 % | 4 |
| worker | repeat-power | 30,000 → 31,000 | +2,8 % | 77,100 → 75,100 | 89,000 → 87,000 | -2,2 % | 130,040 → 136,030 | +3,1 % | 429,314 → 538,058 | 1332,000 → 1681,000 | -18,6 % | 1 |
| worker | repeat-singular | 28,000 → 28,000 | +0,0 % | 68,000 → 66,000 | 86,050 → 82,050 | -4,6 % | 160,060 → 149,120 | +0,6 % | 735,207 → 357,089 | 2985,000 → 942,000 | -44,2 % | 1 |
| worker | variable-bands | 162,000 → 164,000 | -0,3 % | 303,300 → 307,600 | 371,050 → 379,050 | -2,7 % | 657,100 → 561,010 | -4,5 % | 1718,083 → 1701,154 | 8294,000 → 3166,000 | -61,1 % | 1 |
| worker | variable-primefft | 157,000 → 156,000 | -1,9 % | 337,100 → 323,000 | 437,000 → 419,150 | -1,3 % | 580,150 → 641,070 | +0,5 % | 1112,181 → 1435,247 | 2900,000 → 5288,000 | +30,1 % | 2 |
| worker | variable-columns055 | 142,000 → 136,500 | -1,5 % | 243,200 → 238,000 | 293,050 → 286,050 | -2,5 % | 440,000 → 429,050 | -1,6 % | 1158,762 → 1415,294 | 5830,000 → 12900,000 | +72,8 % | 1 |
