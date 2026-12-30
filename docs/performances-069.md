# MATLAB Free 0.69.0 · performances face à la 0.68.0

[Rapport interactif hors ligne](performances-069.html) · [Données](benchmark-069.json) · [Livraison](version-069.md) · [Historique 0.68.0](performances-068.md)

Sur les 108 couples édition et scénario, 75 P95 baissent, 5 sont inchangés et 28 augmentent. Au P99, 76 baissent et 32 augmentent. Au P99,9, 61 baissent. Parmi les 49 hausses de P95 de la 0.68, 29 changent de sens, 3 se stabilisent et 17 se poursuivent. Changer de sens ne garantit pas de retrouver le niveau de la 0.67.

- **FFT 4 096.** Sur 20 000 appels, le P95 baisse de 54,5 % en portable et de 3,6 à 9,4 % en natif. Le P99 baisse sur les six éditions. Le maximum absolu passe toutefois de 0,411 à 1,392 ms en portable. Sur Linux x64, les séries de 5 000 appels donnent +12,3 % au P95 et +132,7 % au P99. Le P99 monte dans les trois campagnes en ordre normal et baisse dans les deux en ordre inverse. À 20 000 appels, il baisse de 9,6 % en médiane appariée. Le contrôle Linux indépendant en ordre alterné donne −0,6 %. La taille de série, la place du scénario et les collectes de mémoire doivent rester visibles dans la comparaison. L’origine de chaque pause reste indéterminée.
- **Autres longueurs.** En série de 5 000 appels, les cinq passages du 997 complexe Apple Silicon et du 1 025 réel Linux x64 augmentent au P95, respectivement de 3,0 et 2,5 % en médiane. Sur 20 000 appels, le pire temps du 1 025 sur Mac Intel passe de 73,42 à 134,86 ms malgré la baisse du P99.
- **Workers.** La FFT à entrée variable gagne de 1,5 à 5,6 % au P95 sur les six éditions. Son P99,9 augmente de 28 % sur Apple Silicon. Le P99 du message structuré sur matrice répétée monte de 10,1 % en portable, de 4,6 % sous Windows et de 4,0 et 4,7 % sous Linux x64 et ARM64. Sur le PC Windows avec le message texte court de RustSession, le P99,9 natif passe de 149,10 à 122,90 µs. Celui du portable monte de 149,90 à 160,71 µs. Les mesures instrumentées situent l’essentiel des appels lents dans le transfert et l’attente.
- **Interface.** Dans VS Code Windows, le P95 des rotations liées augmente de 3,7 % en natif et de 7,6 % en portable. Les trois hôtes Chromium Linux et macOS présentent une légère baisse du P95 au premier rappel après rotation, avec une ouverture plus lente. Deux lots de texte portables dépassent 330 ms sous VS Code. Dans les deux cas, la commande dure moins de 2 ms et le délai se concentre entre son achèvement et l’observation du texte.

Les cinq campagnes retenues utilisent macOS 26 sur Apple Silicon. La quatrième a démarré à la huitième tentative sur cette cible, après sept annulations faute de capacité. Le [passage de secours](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52785106903) a connu la même pénurie sur macOS 15. Ses cinq autres éditions restent disponibles séparément dans `Verification/pair-extra-15.zip` et ne sont pas incluses dans les cinq paires.

[Suivi des hausses constatées en 0.68](historique-069.md)

## Mesures appariées

Le signe moins indique un temps plus court. Les matrices utilisent la mise à jour d’une ligne, sauf la colonne de trois lignes. Il s’agit du recalcul incrémental en session. Une multiplication complète à froid ne bénéficie pas du panneau réutilisé. C désigne un signal complexe et R un signal réel.

### P95

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | -1,9 % | -0,8 % | +0,0 % | -3,0 % | -1,6 % | -2,5 % | +0,0 % | -54,5 % | -1,7 % |
| win32-x64 | -0,2 % | -0,0 % | +0,8 % | -1,6 % | +0,5 % | -0,1 % | -0,2 % | -7,4 % | -1,5 % |
| linux-x64 | +1,0 % | -0,3 % | -2,9 % | +0,4 % | +0,1 % | -0,3 % | -0,0 % | -8,2 % | -5,6 % |
| linux-arm64 | -0,7 % | -0,3 % | -0,6 % | -0,6 % | -0,7 % | -0,3 % | -0,3 % | -5,7 % | -3,9 % |
| darwin-x64 | +0,4 % | +1,0 % | -0,2 % | -0,3 % | -0,4 % | +1,1 % | -0,8 % | -3,6 % | -2,8 % |
| darwin-arm64 | +1,2 % | -0,1 % | -0,4 % | +0,8 % | +0,7 % | +0,9 % | +0,9 % | -9,4 % | -4,4 % |

### P50

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | -2,2 % | -0,8 % | -0,8 % | -4,8 % | -2,2 % | -1,9 % | +0,0 % | -62,1 % | -2,4 % |
| win32-x64 | +0,0 % | -0,9 % | +0,2 % | +0,0 % | -0,0 % | -0,5 % | -0,2 % | -10,5 % | -2,0 % |
| linux-x64 | +0,9 % | +0,7 % | -0,5 % | -0,1 % | +1,1 % | +0,1 % | -0,0 % | -9,4 % | -4,8 % |
| linux-arm64 | -1,6 % | +0,1 % | -0,5 % | +0,0 % | -0,5 % | -0,0 % | -0,1 % | -7,9 % | -1,0 % |
| darwin-x64 | +0,7 % | +0,7 % | +0,9 % | +0,2 % | +0,1 % | +0,8 % | -0,1 % | -6,3 % | -3,4 % |
| darwin-arm64 | +1,2 % | +0,4 % | -0,6 % | +1,0 % | -0,3 % | -0,1 % | +0,1 % | -8,4 % | -3,4 % |

### P99

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | +0,0 % | -2,3 % | +1,3 % | -2,0 % | -2,5 % | -1,3 % | +1,6 % | -47,0 % | -1,3 % |
| win32-x64 | -0,1 % | +0,2 % | -0,8 % | -0,3 % | -0,1 % | -0,7 % | -0,7 % | -4,8 % | -2,8 % |
| linux-x64 | -5,2 % | +0,4 % | -2,1 % | -0,3 % | -0,5 % | -0,6 % | -0,2 % | -9,6 % | -7,1 % |
| linux-arm64 | -0,2 % | +2,3 % | -0,9 % | -0,2 % | +0,0 % | -1,0 % | +0,0 % | -3,0 % | -4,1 % |
| darwin-x64 | -1,7 % | -3,2 % | -3,3 % | -3,2 % | -1,2 % | -0,1 % | -2,4 % | -3,8 % | +1,5 % |
| darwin-arm64 | +6,2 % | -0,6 % | -0,2 % | -2,8 % | -1,1 % | +1,9 % | +0,9 % | -5,5 % | +0,2 % |

### Toutes les hausses au P95 du périmètre suivi

| Série | Cas | En baisse | À égalité | En hausse |
| --- | ---: | ---: | ---: | ---: |
| 0.67.0 → 0.68.0 P50 | 108 | 48 | 20 | 40 |
| 0.67.0 → 0.68.0 P95 | 108 | 57 | 2 | 49 |
| 0.67.0 → 0.68.0 P99 | 108 | 62 | 0 | 46 |
| 0.68.0 → 0.69.0 P50 | 108 | 67 | 17 | 24 |
| 0.68.0 → 0.69.0 P95 | 108 | 75 | 5 | 28 |
| 0.68.0 → 0.69.0 P99 | 108 | 76 | 0 | 32 |

Ce décompte conserve les séries de 5 000 et 20 000 appels, y compris les scénarios communs, et les workers de 1 000 appels. Les deux évolutions n’ont pas le même témoin ni les mêmes machines. Elles ne s’additionnent pas. Les autres séries, y compris les mesures courtes et les profils instrumentés, sont consultables dans le rapport interactif. Les différences ne sont pas filtrées par un seuil de bruit arbitraire.

| Cible | Série | Scénario | Δ P50 | Δ P95 | Δ P99 | P95 en hausse sur 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| linux-x64 | critical | fft-4096-complex | -7,5 % | +12,3 % | +132,7 % | 3 |
| win32-x64 | worker | repeat-power | +0,0 % | +3,9 % | -3,7 % | 4 |
| darwin-arm64 | worker | repeat-large | -3,1 % | +3,6 % | +0,0 % | 3 |
| darwin-arm64 | critical | fft-997-complex | +0,1 % | +3,0 % | +3,2 % | 5 |
| linux-x64 | critical | fft-1025-real | +3,0 % | +2,5 % | +1,4 % | 5 |
| darwin-arm64 | critical | shape-384x64x32 | +0,4 % | +1,6 % | +7,5 % | 4 |
| darwin-arm64 | worker | variable-columns055 | -2,0 % | +1,5 % | +3,7 % | 3 |
| darwin-arm64 | critical | shape-32x32x32 | +1,2 % | +1,2 % | +6,2 % | 3 |
| win32-x64 | critical | fft-997-complex | +0,0 % | +1,2 % | +0,7 % | 4 |
| darwin-x64 | tails | fft-997-complex | +0,8 % | +1,1 % | -0,1 % | 4 |
| darwin-x64 | critical | fft-997-complex | +0,4 % | +1,1 % | -0,2 % | 4 |
| linux-x64 | critical | shape-32x32x32 | +0,9 % | +1,0 % | -5,2 % | 4 |
| darwin-x64 | critical | rows-3-auto | +0,7 % | +1,0 % | -3,2 % | 3 |
| win32-x64 | worker | repeat-large | +0,0 % | +1,0 % | +4,6 % | 3 |
| darwin-arm64 | tails | fft-997-complex | -0,1 % | +0,9 % | +1,9 % | 3 |
| darwin-arm64 | tails | fft-1025-real | +0,1 % | +0,9 % | +0,9 % | 3 |
| win32-x64 | critical | shape-256x256x256 | +0,2 % | +0,8 % | -0,8 % | 4 |
| darwin-arm64 | tails | shape-384x64x32 | +1,0 % | +0,8 % | -2,8 % | 4 |
| darwin-arm64 | critical | shape-512x64x32 | -0,3 % | +0,7 % | -1,1 % | 3 |
| darwin-x64 | worker | repeat-power | -1,0 % | +0,7 % | -0,3 % | 4 |
| win32-x64 | critical | shape-512x64x32 | -0,0 % | +0,5 % | -0,1 % | 3 |
| linux-x64 | tails | shape-384x64x32 | -0,1 % | +0,4 % | -0,3 % | 3 |
| darwin-x64 | critical | shape-32x32x32 | +0,7 % | +0,4 % | -1,7 % | 3 |
| wasm | critical | fft-997-complex | +0,0 % | +0,3 % | -0,2 % | 4 |
| win32-x64 | critical | fft-1025-real | +0,0 % | +0,2 % | +6,0 % | 3 |
| linux-x64 | critical | shape-512x64x32 | +1,1 % | +0,1 % | -0,5 % | 3 |
| win32-x64 | critical | shape-384x64x32 | -0,0 % | +0,1 % | +0,6 % | 3 |
| darwin-x64 | critical | shape-384x64x32 | +0,8 % | +0,0 % | -10,0 % | 3 |

## Conditions de mesure

- Les cinq campagnes [52766921398](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766921398) · [52766927174](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766927174) · [52766933318](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766933318) · [52766941188](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766941188) · [52766949088](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766949088) utilisent les paquets issus des builds 0.68.0 [52748711925](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52748711925) et 0.69.0 [52762436557](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52762436557). Les six SHA-256 du témoin ont été comparés aux paquets qualifiés en 0.68.0. Les contrôles portent sur les empreintes des moteurs et des workers, l’architecture, la version de Node et l’identité du moteur interrogé. Les séries Windows portent aussi le portable.
- Sur chaque hôte, les deux versions sont mesurées ensemble. Les campagnes 2 et 4 inversent les scénarios directs. Pour chaque série, on interpole les percentiles puis on prend la médiane des cinq écarts relatifs appariés. Les durées présentées sont les médianes des percentiles, sauf le maximum absolu des cinq séries. La variation de max est la médiane des variations de maximum. Ces écarts peuvent différer du rapport des deux nombres affichés.
- Node 24.24.0, cinq tours de chauffe puis 120 mesures pour full, 500 puis 5 000 pour critical et 500 puis 20 000 pour tails. Le 384 × 64 × 32 et les trois FFT de la synthèse utilisent tails. La suite current reprend full sous Node 26.15.1. Les commandes comprennent le traitement de session et le transport natif applicable. Les durées du worker incluent son aller-retour, 1 000 mesures, ou 300 en profil instrumenté. Les percentiles des étapes ne s’additionnent pas.
- Les trames MFM1 sont comparées hors chronométrage. Une seconde vérification porte sur 2 749 réponses matricielles et 8 785 coefficients par cible et par campagne face aux références MATLAB. Les 210 fichiers de mesures et de vérifications sont conservés dans measurements.zip. Le banc de performances ne mesure pas toute l’interface et ne sépare pas à lui seul les instructions arithmétiques de la FFT.

## Allocations du moteur Windows

Les sources Rust de d3a503a et de d09c01f sont compilées localement avec le profil de développement Rust Windows. Sur 64 changements successifs d’une entrée, les 16 premiers servent à l’échauffement. Le tableau donne la médiane des 48 suivants, séparément pour la commande et la lecture. Les lignes 128 et 96 correspondent aux scripts bands et columns055, avec reconstruction des deux entrées. Les 448 trames MFM1 concaténées sont identiques octet pour octet. Les octets demandés à l’allocateur diffèrent de la mémoire résidente. Les espaces conservés par la session restent en mémoire et ne sont pas comptés comme de nouvelles allocations.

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
| VS Code | native | Premier geste solo | 1 | 10,300 → 11,400 | +13,0 % | 10,300 → 11,400 | +13,0 % | 10,300 → 11,400 | +13,0 % | 10,300 → 12,200 |
| VS Code | native | Liaison | 1 | 9,900 → 9,400 | -11,3 % | 9,900 → 9,400 | -11,3 % | 9,900 → 9,400 | -11,3 % | 10,600 → 10,300 |
| VS Code | native | Premier geste lié | 1 | 12,000 → 12,200 | +3,0 % | 12,000 → 12,200 | +3,0 % | 12,000 → 12,200 | +3,0 % | 13,200 → 13,600 |
| VS Code | native | Rotation liée | 120 | 10,500 → 9,600 | -8,6 % | 15,810 → 16,105 | +3,7 % | 16,981 → 17,024 | -0,8 % | 20,500 → 19,200 |
| VS Code | wasm | Premier geste solo | 1 | 10,500 → 9,800 | -2,9 % | 10,500 → 9,800 | -2,9 % | 10,500 → 9,800 | -2,9 % | 10,500 → 10,200 |
| VS Code | wasm | Liaison | 1 | 9,800 → 10,600 | +21,4 % | 9,800 → 10,600 | +21,4 % | 9,800 → 10,600 | +21,4 % | 9,800 → 11,900 |
| VS Code | wasm | Premier geste lié | 1 | 12,600 → 11,300 | -10,3 % | 12,600 → 11,300 | -10,3 % | 12,600 → 11,300 | -10,3 % | 17,400 → 17,500 |
| VS Code | wasm | Rotation liée | 120 | 9,600 → 9,450 | -1,6 % | 14,410 → 15,505 | +7,6 % | 15,081 → 16,962 | +10,5 % | 18,500 → 20,400 |
| Chromium | wasm | Ouverture · 1 | 1 | 41,200 → 41,600 | -3,2 % | 41,200 → 41,600 | -3,2 % | 41,200 → 41,600 | -3,2 % | 68,100 → 56,500 |
| Chromium | wasm | Premier geste · 1 | 1 | 17,700 → 18,200 | +1,1 % | 17,700 → 18,200 | +1,1 % | 17,700 → 18,200 | +1,1 % | 19,700 → 19,300 |
| Chromium | wasm | Rotation · 1 | 36 | 17,800 → 17,900 | +0,6 % | 19,000 → 19,050 | -0,4 % | 19,265 → 19,300 | +0,3 % | 19,600 → 19,500 |
| Chromium | wasm | Identique · 1 | 36 | 16,600 → 16,700 | +0,0 % | 17,675 → 17,725 | +1,0 % | 17,965 → 17,890 | +0,2 % | 18,500 → 18,300 |
| Chromium | wasm | Modification · 1 | 36 | 16,550 → 16,600 | +0,0 % | 17,750 → 17,850 | +0,6 % | 18,030 → 18,065 | -0,4 % | 18,400 → 18,100 |
| Chromium | wasm | Création · 1 | 36 | 16,650 → 16,600 | -1,5 % | 17,725 → 17,825 | +1,7 % | 18,065 → 18,125 | +1,1 % | 18,200 → 24,300 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 16,700 → 16,600 | -0,9 % | 17,800 → 17,900 | +1,3 % | 17,930 → 18,065 | -0,4 % | 24,900 → 18,400 |
| Chromium | wasm | Ouverture · 2 | 1 | 55,200 → 55,700 | +2,5 % | 55,200 → 55,700 | +2,5 % | 55,200 → 55,700 | +2,5 % | 79,000 → 57,100 |
| Chromium | wasm | Premier geste · 2 | 1 | 20,000 → 20,700 | +3,0 % | 20,000 → 20,700 | +3,0 % | 20,000 → 20,700 | +3,0 % | 20,400 → 21,100 |
| Chromium | wasm | Rotation · 2 | 36 | 18,800 → 18,800 | +0,0 % | 20,250 → 19,800 | -1,2 % | 20,430 → 20,365 | -0,5 % | 20,800 → 20,600 |
| Chromium | wasm | Identique · 2 | 36 | 16,500 → 16,550 | +0,3 % | 17,475 → 17,600 | -0,8 % | 17,900 → 17,730 | -1,5 % | 18,100 → 18,500 |
| Chromium | wasm | Modification · 2 | 36 | 16,500 → 16,600 | +0,3 % | 17,550 → 17,825 | +2,0 % | 17,765 → 17,965 | +1,1 % | 18,800 → 18,500 |
| Chromium | wasm | Création · 2 | 36 | 16,500 → 16,550 | -0,6 % | 17,925 → 17,650 | +0,1 % | 18,160 → 18,095 | -0,7 % | 23,800 → 18,200 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 16,650 → 16,750 | -0,3 % | 17,650 → 17,800 | -0,7 % | 17,995 → 17,950 | -0,4 % | 18,400 → 18,300 |
| Chromium | native | Ouverture · 1 | 1 | 40,600 → 43,600 | +7,4 % | 40,600 → 43,600 | +7,4 % | 40,600 → 43,600 | +7,4 % | 43,000 → 143,100 |
| Chromium | native | Premier geste · 1 | 1 | 18,100 → 17,900 | -1,1 % | 18,100 → 17,900 | -1,1 % | 18,100 → 17,900 | -1,1 % | 18,800 → 19,000 |
| Chromium | native | Rotation · 1 | 36 | 18,000 → 17,750 | +0,6 % | 19,125 → 19,225 | +0,1 % | 19,395 → 19,430 | -0,7 % | 20,400 → 20,200 |
| Chromium | native | Identique · 1 | 36 | 16,400 → 16,550 | +0,9 % | 17,825 → 17,800 | +0,7 % | 18,030 → 18,160 | +0,4 % | 25,500 → 18,300 |
| Chromium | native | Modification · 1 | 36 | 16,500 → 16,650 | +0,9 % | 17,525 → 17,775 | +1,4 % | 17,825 → 18,100 | +1,5 % | 18,300 → 18,400 |
| Chromium | native | Création · 1 | 36 | 16,500 → 16,500 | +0,6 % | 17,675 → 17,650 | -0,4 % | 17,900 → 17,925 | +0,0 % | 18,200 → 18,200 |
| Chromium | native | Nouvelle grille · 1 | 36 | 16,450 → 16,500 | +0,3 % | 17,425 → 17,575 | +0,9 % | 17,890 → 18,065 | +0,9 % | 18,100 → 18,200 |
| Chromium | native | Ouverture · 2 | 1 | 48,200 → 57,600 | +5,6 % | 48,200 → 57,600 | +5,6 % | 48,200 → 57,600 | +5,6 % | 64,300 → 65,500 |
| Chromium | native | Premier geste · 2 | 1 | 20,400 → 19,700 | -3,4 % | 20,400 → 19,700 | -3,4 % | 20,400 → 19,700 | -3,4 % | 21,200 → 20,100 |
| Chromium | native | Rotation · 2 | 36 | 18,750 → 18,800 | +1,3 % | 19,700 → 20,000 | +1,6 % | 19,960 → 20,465 | +0,9 % | 22,000 → 20,900 |
| Chromium | native | Identique · 2 | 36 | 16,500 → 16,500 | -0,9 % | 17,800 → 17,650 | -0,1 % | 17,930 → 17,890 | -0,2 % | 18,600 → 18,100 |
| Chromium | native | Modification · 2 | 36 | 16,650 → 16,650 | +0,0 % | 17,750 → 18,000 | +0,3 % | 18,030 → 18,065 | +0,0 % | 18,500 → 19,300 |
| Chromium | native | Création · 2 | 36 | 16,650 → 16,500 | -0,3 % | 17,800 → 17,650 | -0,1 % | 18,000 → 18,100 | +0,6 % | 19,200 → 18,700 |
| Chromium | native | Nouvelle grille · 2 | 36 | 16,500 → 16,650 | +1,2 % | 18,025 → 17,650 | -2,1 % | 22,985 → 17,920 | -23,1 % | 32,300 → 19,000 |

### Durée synchrone en millisecondes

| Application | Mode | Opération | n | P50 | Δ | P95 | Δ | P99 | Δ | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| VS Code | native | Premier geste solo | 1 | 0,600 → 0,900 | +80,0 % | 0,600 → 0,900 | +80,0 % | 0,600 → 0,900 | +80,0 % | 0,700 → 1,200 |
| VS Code | native | Liaison | 1 | 1,100 → 1,100 | -9,1 % | 1,100 → 1,100 | -9,1 % | 1,100 → 1,100 | -9,1 % | 1,300 → 1,400 |
| VS Code | native | Premier geste lié | 1 | 0,300 → 0,200 | -33,3 % | 0,300 → 0,200 | -33,3 % | 0,300 → 0,200 | -33,3 % | 0,300 → 0,600 |
| VS Code | native | Rotation liée | 120 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,300 | -0,0 % | 0,400 → 0,381 | -4,7 % | 0,500 → 0,700 |
| VS Code | wasm | Premier geste solo | 1 | 0,600 → 0,700 | +16,7 % | 0,600 → 0,700 | +16,7 % | 0,600 → 0,700 | +16,7 % | 0,600 → 0,900 |
| VS Code | wasm | Liaison | 1 | 0,900 → 0,900 | +11,1 % | 0,900 → 0,900 | +11,1 % | 0,900 → 0,900 | +11,1 % | 0,900 → 1,000 |
| VS Code | wasm | Premier geste lié | 1 | 0,300 → 0,200 | -0,0 % | 0,300 → 0,200 | -0,0 % | 0,300 → 0,200 | -0,0 % | 0,300 → 0,300 |
| VS Code | wasm | Rotation liée | 120 | 0,100 → 0,100 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,381 → 0,300 | -21,3 % | 0,700 → 0,400 |
| Chromium | wasm | Ouverture · 1 | 1 | 35,000 → 35,500 | -3,4 % | 35,000 → 35,500 | -3,4 % | 35,000 → 35,500 | -3,4 % | 57,700 → 48,400 |
| Chromium | wasm | Premier geste · 1 | 1 | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,300 → 0,300 | +0,0 % | 0,400 → 0,400 |
| Chromium | wasm | Rotation · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,125 | -37,5 % | 0,200 → 0,200 | +0,0 % | 0,400 → 0,200 |
| Chromium | wasm | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,225 | +0,0 % | 0,430 → 0,430 | -0,0 % | 0,900 → 0,800 |
| Chromium | wasm | Modification · 1 | 36 | 1,050 → 1,050 | +5,0 % | 1,775 → 1,950 | +1,5 % | 2,920 → 3,015 | -8,1 % | 4,500 → 5,500 |
| Chromium | wasm | Création · 1 | 36 | 0,150 → 0,200 | +33,3 % | 0,300 → 0,325 | +8,3 % | 1,180 → 1,020 | -5,6 % | 1,900 → 2,000 |
| Chromium | wasm | Nouvelle grille · 1 | 36 | 1,200 → 1,200 | +8,3 % | 1,725 → 1,925 | +11,3 % | 1,800 → 2,065 | +18,3 % | 2,300 → 2,800 |
| Chromium | wasm | Ouverture · 2 | 1 | 43,500 → 44,200 | +2,2 % | 43,500 → 44,200 | +2,2 % | 43,500 → 44,200 | +2,2 % | 66,100 → 47,000 |
| Chromium | wasm | Premier geste · 2 | 1 | 0,300 → 0,400 | +0,0 % | 0,300 → 0,400 | +0,0 % | 0,300 → 0,400 | +0,0 % | 0,400 → 0,400 |
| Chromium | wasm | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | -0,0 % | 0,200 → 0,200 | +0,0 % | 0,500 → 0,500 |
| Chromium | wasm | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,250 → 0,325 | +33,3 % | 0,560 → 0,560 | -5,9 % | 0,800 → 0,800 |
| Chromium | wasm | Modification · 2 | 36 | 1,000 → 0,900 | -10,0 % | 1,600 → 1,475 | -12,5 % | 3,095 → 2,375 | -10,0 % | 5,400 → 3,600 |
| Chromium | wasm | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,300 → 0,300 | +0,0 % | 1,275 → 1,145 | -11,7 % | 2,000 → 1,700 |
| Chromium | wasm | Nouvelle grille · 2 | 36 | 1,200 → 1,200 | -0,0 % | 1,725 → 1,850 | +4,5 % | 5,645 → 5,930 | +6,5 % | 8,100 → 8,500 |
| Chromium | native | Ouverture · 1 | 1 | 34,500 → 37,100 | +8,5 % | 34,500 → 37,100 | +8,5 % | 34,500 → 37,100 | +8,5 % | 36,500 → 131,600 |
| Chromium | native | Premier geste · 1 | 1 | 0,400 → 0,400 | +0,0 % | 0,400 → 0,400 | +0,0 % | 0,400 → 0,400 | +0,0 % | 0,600 → 0,600 |
| Chromium | native | Rotation · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,400 |
| Chromium | native | Identique · 1 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,325 | +44,4 % | 0,395 → 0,465 | +16,0 % | 0,800 → 0,900 |
| Chromium | native | Modification · 1 | 36 | 1,000 → 1,100 | +9,5 % | 1,775 → 1,900 | +10,1 % | 2,910 → 3,050 | +12,1 % | 3,400 → 6,500 |
| Chromium | native | Création · 1 | 36 | 0,200 → 0,200 | +0,0 % | 0,300 → 0,325 | +8,3 % | 1,080 → 1,115 | +3,2 % | 2,200 → 3,000 |
| Chromium | native | Nouvelle grille · 1 | 36 | 1,200 → 1,200 | -0,0 % | 1,625 → 1,825 | +7,4 % | 1,730 → 1,930 | +13,5 % | 4,300 → 2,400 |
| Chromium | native | Ouverture · 2 | 1 | 39,200 → 47,200 | +7,0 % | 39,200 → 47,200 | +7,0 % | 39,200 → 47,200 | +7,0 % | 52,800 → 53,500 |
| Chromium | native | Premier geste · 2 | 1 | 0,400 → 0,500 | +25,0 % | 0,400 → 0,500 | +25,0 % | 0,400 → 0,500 | +25,0 % | 0,400 → 0,700 |
| Chromium | native | Rotation · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,200 → 0,200 | +0,0 % | 0,400 → 0,300 |
| Chromium | native | Identique · 2 | 36 | 0,100 → 0,100 | +0,0 % | 0,225 → 0,225 | -11,1 % | 0,525 → 0,500 | -4,8 % | 0,800 → 0,900 |
| Chromium | native | Modification · 2 | 36 | 1,000 → 1,000 | +0,0 % | 1,425 → 1,475 | +5,8 % | 2,405 → 2,840 | -3,7 % | 3,800 → 3,600 |
| Chromium | native | Création · 2 | 36 | 0,200 → 0,200 | +0,0 % | 0,325 → 0,300 | -7,7 % | 1,245 → 1,275 | +2,4 % | 2,600 → 2,400 |
| Chromium | native | Nouvelle grille · 2 | 36 | 1,200 → 1,200 | +0,0 % | 1,825 → 1,850 | +1,4 % | 5,540 → 5,935 | +2,7 % | 14,000 → 8,900 |

### Linux et macOS dans Chromium headless

Cinq paires de mesures par architecture, deux surfaces 41 × 41 liées, 120 rotations par version. Valeurs en ms, médianes des cinq statistiques par série, ordre 0.68 → 0.69. La mesure sync couvre le traitement synchrone, frame et twoFrames vont jusqu’au premier et au deuxième rappel. Les deux viewers utilisent la même feuille de style. Ce contrôle vérifie les canevas et les angles, sans mesurer le compositeur de VS Code.

| Hôte Chromium | Mesure | Ouverture | Premier geste | P50 | P95 | P99 | Max |
|---|---|---:|---:|---:|---:|---:|---:|
| linux-x64 | frame | 44,00 → 50,70 | 19,30 → 20,10 | 19,50 → 19,20 | 19,90 → 19,70 | 20,67 → 20,30 | 21,30 → 20,70 |
| linux-x64 | sync | 33,80 → 39,40 | 0,10 → 0,10 | 0,10 → 0,10 | 0,20 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 |
| linux-x64 | twoFrames | 55,80 → 58,50 | 33,30 → 33,40 | 33,30 → 33,30 | 33,40 → 33,50 | 33,58 → 33,50 | 33,70 → 33,60 |
| darwin-x64 | frame | 148,10 → 171,50 | 30,30 → 22,80 | 28,30 → 25,85 | 110,14 → 108,08 | 124,55 → 132,81 | 137,30 → 139,80 |
| darwin-x64 | sync | 95,80 → 113,20 | 0,10 → 0,20 | 0,10 → 0,10 | 0,20 → 0,20 | 0,30 → 0,30 | 0,60 → 0,30 |
| darwin-x64 | twoFrames | 165,60 → 212,40 | 49,50 → 42,20 | 64,80 → 63,75 | 166,31 → 167,13 | 203,06 → 204,82 | 208,80 → 206,70 |
| darwin-arm64 | frame | 74,50 → 102,00 | 34,20 → 31,60 | 28,45 → 28,30 | 72,41 → 70,58 | 81,29 → 79,45 | 83,00 → 85,40 |
| darwin-arm64 | sync | 52,70 → 67,60 | 0,10 → 0,20 | 0,10 → 0,10 | 0,20 → 0,20 | 0,30 → 0,30 | 0,40 → 0,40 |
| darwin-arm64 | twoFrames | 97,50 → 126,40 | 80,30 → 52,80 | 51,55 → 54,15 | 94,64 → 98,64 | 108,53 → 111,08 | 131,30 → 142,90 |

## Commandes et affichage de texte dans VS Code

La mesure paint-last chronomètre la dernière commande runSection et l’observation du texte de disp dans le panneau de sortie. Cette mesure exclut les rotations. Les douze profils de ce parcours totalisent 24 000 commandes et 1 980 lots de texte, dont 60 d’échauffement. Le rapport des médianes des trois percentiles est conservé ici pour la continuité avec 0.68.0, y compris pour P100. Les douze profils de rotation et le dernier profil Scope complètent la recette.

| Moteur | Opération | P50 | P90 | P95 | P99 | P100 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| native | fixed | 0,363 → 0,329 (-9,4 %) | 0,808 → 0,613 (-24,2 %) | 1,966 → 0,849 (-56,8 %) | 8,482 → 6,113 (-27,9 %) | 29,262 → 28,595 (-2,3 %) |
| native | recalc | 0,326 → 0,316 (-3,1 %) | 0,616 → 0,557 (-9,5 %) | 0,723 → 0,698 (-3,5 %) | 1,523 → 1,204 (-21,0 %) | 19,278 → 18,888 (-2,0 %) |
| native | paint-last | 29,531 → 30,232 (+2,4 %) | 39,330 → 42,113 (+7,1 %) | 44,638 → 46,891 (+5,0 %) | 50,220 → 54,945 (+9,4 %) | 53,754 → 57,540 (+7,0 %) |
| native | late-paint-last | 30,108 → 29,839 (-0,9 %) | 41,319 → 39,427 (-4,6 %) | 44,745 → 47,849 (+6,9 %) | 53,131 → 50,584 (-4,8 %) | 53,771 → 52,173 (-3,0 %) |
| native | paint-startSerial | 44,270 → 46,403 (+4,8 %) | 54,619 → 58,853 (+7,8 %) | 59,513 → 64,075 (+7,7 %) | 66,046 → 69,627 (+5,4 %) | 73,310 → 77,454 (+5,7 %) |
| wasm | fixed | 0,353 → 0,365 (+3,5 %) | 0,718 → 0,749 (+4,3 %) | 0,931 → 1,377 (+48,0 %) | 3,585 → 6,901 (+92,5 %) | 19,591 → 50,879 (+159,7 %) |
| wasm | recalc | 0,339 → 0,325 (-4,2 %) | 0,755 → 0,620 (-17,8 %) | 1,205 → 0,928 (-23,0 %) | 4,190 → 4,147 (-1,0 %) | 8,746 → 28,293 (+223,5 %) |
| wasm | paint-last | 32,886 → 34,135 (+3,8 %) | 51,193 → 52,531 (+2,6 %) | 53,945 → 57,379 (+6,4 %) | 62,026 → 61,403 (-1,0 %) | 62,540 → 339,880 (+443,5 %) |
| wasm | late-paint-last | 29,531 → 35,535 (+20,3 %) | 39,790 → 50,533 (+27,0 %) | 43,621 → 53,372 (+22,4 %) | 47,704 → 61,416 (+28,7 %) | 49,256 → 64,428 (+30,8 %) |
| wasm | paint-startSerial | 48,158 → 51,836 (+7,6 %) | 83,058 → 78,547 (-5,4 %) | 100,235 → 88,243 (-12,0 %) | 141,299 → 150,474 (+6,5 %) | 154,996 → 351,086 (+126,5 %) |

| Profil | Révision | Parcours | Moteur | CPU médian (%) | Mémoire min. (Mio) |
| --- | ---: | ---: | ---: | ---: | ---: |
| finalN | 0.69.0 | combined | native | 86,523 | 6132 |
| bothN | 0.68.0 | combined | native | 84,254 | 5926 |
| bothW | 0.68.0 | combined | wasm | 94,434 | 5783 |
| finalW | 0.69.0 | combined | wasm | 98,842 | 5805 |
| finalW2 | 0.69.0 | combined | wasm | 97,559 | 5556 |
| bothW2 | 0.68.0 | combined | wasm | 80,039 | 5994 |
| bothN2 | 0.68.0 | combined | native | 77,814 | 5962 |
| finalN2 | 0.69.0 | combined | native | 88,663 | 5927 |
| finalN3 | 0.69.0 | combined | native | 94,655 | 5665 |
| bothN3 | 0.68.0 | combined | native | 98,405 | 5352 |
| bothW3 | 0.68.0 | combined | wasm | 99,427 | 5471 |
| finalW3 | 0.69.0 | combined | wasm | 98,270 | 5580 |
| rotfinalN | 0.69.0 | science | native | 96,205 | 4624 |
| rotbothN | 0.68.0 | science | native | 100,000 | 2617 |
| rotbothW | 0.68.0 | science | wasm | 66,217 | 9350 |
| rotfinalW | 0.69.0 | science | wasm | 91,860 | 8335 |
| rotfinalW2 | 0.69.0 | science | wasm | 60,271 | 8511 |
| rotbothW2 | 0.68.0 | science | wasm | 68,750 | 8937 |
| rotbothN2 | 0.68.0 | science | native | 100,000 | 8996 |
| rotfinalN2 | 0.69.0 | science | native | 61,609 | 8832 |
| rotfinalN3 | 0.69.0 | science | native | 81,347 | 8275 |
| rotbothN3 | 0.68.0 | science | native | 73,923 | 8879 |
| rotbothW3 | 0.68.0 | science | wasm | 76,647 | 8635 |
| rotfinalW3 | 0.69.0 | science | wasm | 71,094 | 8660 |
| scopeW | 0.69.0 | scope | wasm | 68,732 | 8473 |

## Référence MathWorks

Durées en millisecondes P50 / P95 pour 31 observations par cas de la campagne [52762358189](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52762358189). Cette campagne compile séparément les sources de d09c01f. Elle ne constitue pas un classement des six VSIX face à MATLAB.

| Script | MATLAB | Rust | Worker natif | Portable | Auto |
| --- | ---: | ---: | ---: | ---: | ---: |
| matrix | 0,512 / 0,535 | 0,030 / 0,033 | 0,041 / 0,074 | 0,046 / 0,063 | 0,046 / 0,069 |
| large | 2,402 / 2,449 | 0,082 / 0,097 | 0,039 / 0,054 | 0,035 / 0,059 | 0,037 / 0,054 |
| power | 0,144 / 0,163 | 0,008 / 0,010 | 0,031 / 0,043 | 0,045 / 0,065 | 0,042 / 0,055 |
| fourier | 0,243 / 0,270 | 0,052 / 0,062 | 0,206 / 0,334 | 0,356 / 0,625 | 0,209 / 0,324 |
| filtering | 0,529 / 0,579 | 0,141 / 0,150 | 0,303 / 0,422 | 0,341 / 1,422 | 0,296 / 0,437 |
| singular | 0,123 / 0,148 | 0,004 / 0,004 | 0,034 / 0,059 | 0,040 / 0,061 | 0,041 / 0,074 |
| response | 1,568 / 1,980 | 0,059 / 0,066 | 0,177 / 0,267 | 0,145 / 0,209 | 0,173 / 0,284 |
| simulation | 75,403 / 91,465 | 0,023 / 0,024 | 0,178 / 0,319 | 0,131 / 0,211 | 0,165 / 0,343 |
| drift | 0,925 / 0,958 | 0,021 / 0,021 | 0,149 / 0,252 | 0,137 / 0,228 | 0,123 / 0,259 |
| sweep | 0,655 / 0,682 | 0,083 / 0,093 | 0,238 / 0,371 | 0,305 / 1,002 | 0,246 / 0,395 |
| solve | 0,462 / 0,495 | 0,015 / 0,016 | 0,127 / 0,257 | 0,144 / 0,997 | 0,118 / 0,275 |
| vector | 0,062 / 0,080 | 0,012 / 0,012 | 0,165 / 0,322 | 0,135 / 0,373 | 0,150 / 0,397 |
| changing | 0,700 / 0,730 | 0,096 / 0,105 | 0,268 / 0,370 | 0,355 / 1,111 | 0,264 / 0,419 |
| primefft | 0,465 / 0,490 | 0,028 / 0,029 | 0,146 / 0,264 | 0,197 / 0,281 | 0,132 / 0,268 |
| varysvd | 0,478 / 0,489 | 0,090 / 0,101 | 0,226 / 0,346 | 0,354 / 1,105 | 0,227 / 0,350 |
| rankpair | 0,647 / 0,683 | 0,091 / 0,101 | 0,224 / 0,322 | 0,467 / 0,621 | 0,235 / 0,353 |

## FFT complexe 4 096 sur Apple Silicon

Durées en ms, puis nombre de dépassements et position du maximum dans chaque série à chaud. Ces compteurs complètent les percentiles sans enlever aucun appel. Les deux valeurs de chaque cellule suivent l’ordre 0.68.0 → 0.69.0. La durée inclut la session et l’aller-retour avec le moteur. Ces données ne permettent pas d’attribuer un pic au seul noyau FFT. La trace directe ne possède pas d’horodatage de suspension du processus.

| Passage | Appels | P95 | P99 | P99,9 | Pic | ≥ 1 ms | ≥ 10 ms | Position du pic |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5000 | 0,153 → 0,168 | 0,205 → 0,308 | 0,430 → 0,900 | 0,662 → 2,415 | 0 → 5 | 0 → 0 | 4827 → 2097 |
| 2 | 5000 | 0,082 → 0,078 | 0,164 → 0,159 | 0,775 → 0,888 | 2,021 → 1,526 | 2 → 3 | 0 → 0 | 3767 → 3119 |
| 3 | 5000 | 0,234 → 0,189 | 0,498 → 0,453 | 3,421 → 4,264 | 11,570 → 7,497 | 19 → 30 | 1 → 0 | 1667 → 3208 |
| 4 | 5000 | 0,137 → 0,126 | 0,230 → 0,249 | 0,616 → 1,183 | 1,992 → 4,557 | 2 → 8 | 0 → 0 | 298 → 2664 |
| 5 | 5000 | 0,160 → 0,130 | 0,331 → 0,198 | 1,590 → 1,945 | 7,953 → 7,606 | 11 → 11 | 0 → 0 | 3258 → 3555 |
| 1 | 20000 | 0,179 → 0,153 | 0,354 → 0,247 | 1,156 → 1,027 | 4,601 → 7,144 | 26 → 22 | 0 → 0 | 13349 → 12765 |
| 2 | 20000 | 0,099 → 0,095 | 0,174 → 0,166 | 0,391 → 0,337 | 3,365 → 3,667 | 7 → 5 | 0 → 0 | 19056 → 5244 |
| 3 | 20000 | 0,152 → 0,134 | 0,256 → 0,214 | 0,938 → 0,680 | 15,205 → 12,659 | 18 → 14 | 1 → 1 | 4779 → 7630 |
| 4 | 20000 | 0,128 → 0,118 | 0,170 → 0,161 | 0,421 → 0,405 | 2,610 → 2,874 | 5 → 6 | 0 → 0 | 15524 → 18272 |
| 5 | 20000 | 0,136 → 0,123 | 0,199 → 0,189 | 0,680 → 0,495 | 5,684 → 1,701 | 12 → 2 | 0 → 0 | 10842 → 1410 |

## Contrôle complémentaire des FFT sur Linux x64

[Diagnostic d’ordre](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766990693). Trois machines Linux x64 exécutent chacune les deux moteurs de chaque paire. Ces essais WASM sur Linux sont séparés des cinq campagnes WASM sur Windows. Chaque machine mesure deux fois les scénarios dans chaque sens, puis isole les trois FFT avec la 0.68 en premier (AB), la 0.69 en premier (BA) et un ordre alterné. Après 500 appels de chauffe, chaque version effectue 20 000 appels par série. Les colonnes Δ sont les médianes des variations appariées. La dernière colonne indique la coïncidence temporelle avec une collecte de mémoire de Node parmi les appels au moins aussi lents que le P99. Le recouvrement ne démontre pas à lui seul une causalité.

| Moteur | Cas | Ordre | Séries | Δ P50 | Δ P95 | Δ P99 | Δ P99,9 | Δ maximum | Hausses P99 | GC au P99 |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| linux-x64 | fft-4096-complex | normal | 6 | -10,3 % | -12,0 % | -66,7 % | -10,8 % | +18,5 % | 2 | — |
| linux-x64 | fft-4096-complex | reverse | 6 | -11,7 % | -9,9 % | -8,7 % | +0,8 % | -27,8 % | 0 | — |
| linux-x64 | fft-4096-complex | AB | 3 | -11,5 % | -5,7 % | +5,9 % | +2,9 % | +11,7 % | 3 | 569/600 → 577/600 |
| linux-x64 | fft-4096-complex | BA | 3 | -12,1 % | -14,9 % | -16,8 % | -0,7 % | -41,2 % | 1 | 580/600 → 572/600 |
| linux-x64 | fft-4096-complex | rotate | 3 | -12,2 % | -9,3 % | -0,6 % | -5,9 % | -3,4 % | 1 | 556/600 → 560/600 |
| linux-x64 | fft-997-complex | normal | 6 | -1,0 % | -0,6 % | +0,5 % | -0,4 % | +33,6 % | 4 | — |
| linux-x64 | fft-997-complex | reverse | 6 | -0,5 % | +0,3 % | -0,3 % | -2,7 % | -0,6 % | 2 | — |
| linux-x64 | fft-997-complex | AB | 3 | +0,0 % | -2,2 % | +1,4 % | -0,5 % | -6,1 % | 2 | 490/600 → 522/600 |
| linux-x64 | fft-997-complex | BA | 3 | +0,9 % | -0,6 % | -2,9 % | +0,1 % | -39,0 % | 1 | 517/600 → 516/600 |
| linux-x64 | fft-997-complex | rotate | 3 | +0,6 % | +2,0 % | +9,4 % | +3,9 % | +60,5 % | 3 | 481/600 → 538/600 |
| linux-x64 | fft-1025-real | normal | 6 | +0,7 % | -0,5 % | +0,3 % | +0,7 % | -18,9 % | 4 | — |
| linux-x64 | fft-1025-real | reverse | 6 | -0,2 % | +0,5 % | -0,6 % | -0,8 % | +59,5 % | 3 | — |
| linux-x64 | fft-1025-real | AB | 3 | -0,3 % | +0,3 % | +87,9 % | +4,0 % | +75,9 % | 2 | 442/600 → 530/600 |
| linux-x64 | fft-1025-real | BA | 3 | -0,5 % | +0,0 % | +8,5 % | +0,8 % | +95,3 % | 2 | 465/600 → 504/600 |
| linux-x64 | fft-1025-real | rotate | 3 | +1,2 % | +1,1 % | -0,0 % | +0,1 % | +86,7 % | 1 | 517/600 → 493/600 |
| wasm | fft-4096-complex | normal | 6 | -58,7 % | -55,7 % | -50,1 % | -39,0 % | -37,4 % | 0 | — |
| wasm | fft-4096-complex | reverse | 6 | -60,8 % | -56,6 % | -48,1 % | -40,0 % | -10,4 % | 0 | — |
| wasm | fft-4096-complex | AB | 3 | -59,5 % | -48,9 % | -45,8 % | -35,8 % | -82,2 % | 0 | 4/600 → 8/600 |
| wasm | fft-4096-complex | BA | 3 | -58,8 % | -48,2 % | -44,5 % | -35,7 % | +298,9 % | 0 | 6/600 → 11/600 |
| wasm | fft-4096-complex | rotate | 3 | -59,8 % | -48,9 % | -45,8 % | -39,8 % | -32,7 % | 0 | 2/600 → 6/600 |
| wasm | fft-997-complex | normal | 6 | -0,2 % | +0,0 % | -0,3 % | -0,7 % | -20,5 % | 2 | — |
| wasm | fft-997-complex | reverse | 6 | -5,4 % | -4,0 % | -3,5 % | -2,0 % | -10,5 % | 0 | — |
| wasm | fft-997-complex | AB | 3 | -2,1 % | -0,8 % | -1,0 % | +0,0 % | -77,1 % | 1 | 8/600 → 6/601 |
| wasm | fft-997-complex | BA | 3 | +0,8 % | -0,7 % | -0,6 % | +2,0 % | +53,8 % | 1 | 5/600 → 10/600 |
| wasm | fft-997-complex | rotate | 3 | -1,0 % | -0,8 % | -0,8 % | -0,5 % | +40,4 % | 0 | 7/600 → 4/602 |
| wasm | fft-1025-real | normal | 6 | -0,6 % | -1,2 % | +0,3 % | +2,7 % | +34,6 % | 3 | — |
| wasm | fft-1025-real | reverse | 6 | +1,1 % | -0,5 % | +0,1 % | +5,1 % | +16,3 % | 3 | — |
| wasm | fft-1025-real | AB | 3 | -1,4 % | -1,6 % | -3,4 % | -3,2 % | +15,6 % | 1 | 4/600 → 4/600 |
| wasm | fft-1025-real | BA | 3 | -1,6 % | -1,0 % | +2,5 % | +3,1 % | -8,8 % | 2 | 8/600 → 8/600 |
| wasm | fft-1025-real | rotate | 3 | +0,1 % | +0,2 % | +2,3 % | -1,3 % | +115,4 % | 2 | 4/600 → 8/600 |

### Recouvrement des appels par le ramasse-miettes de Node

Pour chaque version, neuf séries isolées de 20 000 appels par scénario, hors chauffe. La colonne complète donne la médiane des neuf P99 et conserve tous les appels. La dernière colonne, descriptive, recalcule ce chiffre sur le seul sous-ensemble sans chevauchement temporel observé. Elle ne sert ni au classement ni au calcul des gains. Les données détaillées figurent dans gc-069.json. Les distributions des neuf séries ne se confondent pas avec les séries appariées des cinq campagnes.

| Édition | FFT | Version | Appels avec GC | Parmi les appels ≥ P99 | P99 complet µs | P99 du sous-ensemble sans GC observé µs |
|---|---|---|---:|---:|---:|---:|
| linux-x64 | fft-4096-complex | 0.68.0 | 3269 / 180000 | 1705 / 1800 | 326.05 | 95.05 |
| linux-x64 | fft-4096-complex | 0.69.0 | 3920 / 180000 | 1709 / 1800 | 271.11 | 87.00 |
| linux-x64 | fft-997-complex | 0.68.0 | 1492 / 180000 | 1488 / 1800 | 106.75 | 97.67 |
| linux-x64 | fft-997-complex | 0.69.0 | 1583 / 180000 | 1576 / 1800 | 108.28 | 97.27 |
| linux-x64 | fft-1025-real | 0.68.0 | 1471 / 180000 | 1424 / 1800 | 98.62 | 89.40 |
| linux-x64 | fft-1025-real | 0.69.0 | 1583 / 180000 | 1527 / 1800 | 124.84 | 88.98 |
| wasm | fft-4096-complex | 0.68.0 | 12 / 180000 | 12 / 1800 | 64.88 | 64.81 |
| wasm | fft-4096-complex | 0.69.0 | 25 / 180000 | 25 / 1800 | 36.08 | 36.02 |
| wasm | fft-997-complex | 0.68.0 | 20 / 180000 | 20 / 1800 | 57.38 | 57.25 |
| wasm | fft-997-complex | 0.69.0 | 20 / 180000 | 20 / 1803 | 55.99 | 55.93 |
| wasm | fft-1025-real | 0.68.0 | 16 / 180000 | 16 / 1800 | 38.44 | 38.37 |
| wasm | fft-1025-real | 0.69.0 | 20 / 180000 | 20 / 1800 | 36.14 | 35.92 |

La commande native inclut la communication par tubes et la construction des tampons par Node. La lecture de contrôle de la matrice suit le chronométrage. Les allocations du programme de contrôle peuvent décaler une collecte vers l’appel suivant. Sur 4 096 points x64, le chevauchement avec Node concerne 1 705 des 1 800 appels les plus lents de la 0.68 et 1 709 sur 1 800 en 0.69. La variabilité restante sans chevauchement et l’effet de l’ordre interdisent d’attribuer tous les pics au GC. WASM exécute ses appels dans le processus. Les formes de transfert et de mise en mémoire sont différentes.

## Effet de l’ordre sur la FFT complexe 4 096 Windows

Les séries complémentaires de 20 000 commandes alternent la position du scénario dans la suite longue et l’ordre des deux révisions dans des lancements isolés. AB commence par la 0.68.0 et BA par la 0.69.0, puis les versions alternent. Rotate inverse également cet ordre tous les douze appels. La dernière colonne indique la coïncidence des appels lents avec le ramasse-miettes lorsque l’instrumentation est disponible. Une coïncidence ne démontre pas une causalité.

| Source | Position | Essais | Δ P50 | Δ P95 | P99 µs | Δ P99 | Δ P99,9 | GC au P99 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| GitHub initial | Fin | 3 | -10,5 % | -7,2 % | 218,80 → 212,23 | -26,7 % | +0,7 % | — |
| GitHub initial | Début | 2 | -10,6 % | -7,7 % | 102,30 → 97,55 | -4,6 % | +3,3 % | — |
| PC v24.22.2 | AB | 3 | -12,1 % | -7,8 % | 254,90 → 268,51 | -2,8 % | -4,2 % | 558/600 → 557/600 |
| PC v24.22.2 | BA | 3 | -9,2 % | +0,5 % | 265,90 → 327,20 | +25,0 % | +8,9 % | 520/600 → 583/600 |
| PC v24.22.2 | Début | 3 | -10,0 % | -10,3 % | 179,10 → 162,40 | -6,4 % | -8,3 % | — |
| PC v24.22.2 | Fin | 3 | -9,1 % | -6,3 % | 208,20 → 195,20 | -6,0 % | -0,8 % | — |
| PC v24.22.2 | rotate | 3 | -11,1 % | -10,6 % | 370,01 → 297,20 | -19,7 % | -7,7 % | 588/600 → 593/601 |
| PC v26.15.1 | AB | 3 | -9,0 % | -11,8 % | 203,00 → 198,60 | -2,2 % | -2,6 % | 300/602 → 487/600 |
| PC v26.15.1 | BA | 3 | -11,4 % | -7,7 % | 205,10 → 211,90 | +8,2 % | +15,0 % | 461/600 → 545/600 |
| PC v26.15.1 | Début | 3 | -12,2 % | -8,5 % | 160,90 → 145,00 | -9,9 % | -6,2 % | — |
| PC v26.15.1 | Fin | 3 | -9,2 % | -7,0 % | 167,10 → 157,30 | -4,8 % | +3,8 % | — |
| PC v26.15.1 | rotate | 3 | -11,9 % | -3,8 % | 263,50 → 265,21 | +0,7 % | +10,2 % | 451/600 → 477/600 |

## Matrices reconstruites dans le worker Windows

Le parcours bands demande à chaque commande de construire A et B de taille 128 × 128 avec sinus et cosinus, modifie trois cellules de A puis calcule le produit. Le P95 des cinq paires Windows sur GitHub varie de -1,1 %. Sur le PC, cinq passages avec une paire neuve à chaque fois donnent -3,2 % sous Node 24.22.2 et -4,8 % sous Node 26.15.1. Pour columns055, les écarts sont de -3,7 % sur GitHub, -6,2 % et -6,1 % sur ce PC.

Un diagnostic complémentaire modifie les entrées préparées, avec 20 tours de chauffe puis 800 commandes instrumentées par paire. Chaque sortie est comparée en binaire. Les colonnes ci-dessous sont les médianes de cinq écarts appariés du P95 des commandes, en incluant le worker.

| Préparation | Node 24.22.2 | Node 26.15.1 |
|---|---:|---:|
| Reconstruction de A et B, trois écritures, produit | -1,9 % | -5,3 % |
| Reconstruction de A seule, trois écritures, produit | -0,6 % | -2,5 % |
| Reconstruction de B seule, trois écritures, produit | -5,8 % | -4,4 % |
| Réutilisation des deux entrées, trois écritures, produit | -6,3 % | -4,0 % |
| Préparation des deux entrées avec lecture de deux scalaires | -4,6 % | -6,9 % |

Les deux versions emploient la même vérification de la trace d’édition du calcul précédent. Les mesures comparent le parcours complet, avec analyse des instructions et exécution. Elles ne permettent pas d’isoler une modification du noyau de multiplication.

## Décomposition des plus grands pics observés

Pour les workers, chaque ligne donne le maximum des cinq séries instrumentées du scénario choisi en µs. Les intervalles proviennent du même appel. IPC inclut l’attente du processus. Les temps arrondis peuvent présenter un écart de quelques microsecondes. Le rapport interactif fournit les 180 paires de profils.

| Cible | Scénario | Version | Total | Aller | File | Encodage | Rust | IPC | Décodage | Retour |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | bands | 0.68.0 | 6016 | 5725 | — | 20 | 152 | — | 20 | 99 |
| wasm | bands | 0.69.0 | 7984 | 72 | — | 24 | 201 | — | 20 | 7667 |
| wasm | columns055 | 0.68.0 | 10606 | 25 | — | 13 | 128 | — | 11 | 10429 |
| wasm | columns055 | 0.69.0 | 7736 | 14 | — | 5 | 7587 | — | 16 | 113 |
| wasm | primefft | 0.68.0 | 13679 | 9095 | — | 16 | 4423 | — | 20 | 125 |
| wasm | primefft | 0.69.0 | 9274 | 8765 | — | 38 | 241 | — | 25 | 205 |
| win32-x64 | bands | 0.68.0 | 2441 | 2137 | 1 | 9 | 67 | 141 | 12 | 74 |
| win32-x64 | bands | 0.69.0 | 3692 | 139 | 1 | 41 | 77 | 265 | 10 | 3159 |
| win32-x64 | columns055 | 0.68.0 | 2605 | 37 | 1 | 11 | 50 | 2429 | 19 | 59 |
| win32-x64 | columns055 | 0.69.0 | 4774 | 4120 | 2 | 12 | 66 | 150 | 27 | 397 |
| win32-x64 | primefft | 0.68.0 | 1720 | 242 | 1 | 22 | 92 | 204 | 180 | 980 |
| win32-x64 | primefft | 0.69.0 | 796 | 96 | 1 | 18 | 84 | 335 | 183 | 80 |
| linux-x64 | bands | 0.68.0 | 4896 | 25 | 0 | 10 | 69 | 4239 | 17 | 536 |
| linux-x64 | bands | 0.69.0 | 4308 | 12 | 0 | 6 | 69 | 3685 | 14 | 521 |
| linux-x64 | columns055 | 0.68.0 | 9836 | 7823 | 1 | 21 | 107 | 1098 | 22 | 764 |
| linux-x64 | columns055 | 0.69.0 | 6227 | 5123 | 2 | 15 | 62 | 923 | 14 | 90 |
| linux-x64 | primefft | 0.68.0 | 1865 | 161 | 0 | 31 | 89 | 157 | 45 | 1383 |
| linux-x64 | primefft | 0.69.0 | 841 | 29 | 6 | 7 | 58 | 642 | 10 | 88 |
| linux-arm64 | bands | 0.68.0 | 3911 | 49 | 0 | 9 | 60 | 3494 | 19 | 278 |
| linux-arm64 | bands | 0.69.0 | 872 | 56 | 1 | 13 | 62 | 600 | 11 | 129 |
| linux-arm64 | columns055 | 0.68.0 | 7829 | 6185 | 1 | 16 | 77 | 918 | 16 | 617 |
| linux-arm64 | columns055 | 0.69.0 | 4291 | 3283 | 2 | 16 | 85 | 809 | 14 | 82 |
| linux-arm64 | primefft | 0.68.0 | 1531 | 121 | 0 | 32 | 89 | 137 | 26 | 1126 |
| linux-arm64 | primefft | 0.69.0 | 892 | 43 | 1 | 19 | 77 | 578 | 12 | 162 |
| darwin-x64 | bands | 0.68.0 | 35323 | 10429 | 2 | 23 | 143 | 24407 | 21 | 298 |
| darwin-x64 | bands | 0.69.0 | 12095 | 5165 | 6 | 26 | 1498 | 5159 | 46 | 196 |
| darwin-x64 | columns055 | 0.68.0 | 17368 | 11584 | 1 | 25 | 2979 | 2328 | 49 | 403 |
| darwin-x64 | columns055 | 0.69.0 | 48671 | 244 | 144 | 63 | 14292 | 33078 | 71 | 778 |
| darwin-x64 | primefft | 0.68.0 | 3723 | 660 | 1 | 97 | 250 | 1540 | 145 | 1029 |
| darwin-x64 | primefft | 0.69.0 | 4737 | 106 | 3 | 18 | 481 | 1943 | 54 | 2132 |
| darwin-arm64 | bands | 0.68.0 | 856 | 49 | 0 | 8 | 63 | 666 | 27 | 42 |
| darwin-arm64 | bands | 0.69.0 | 818 | 11 | 0 | 18 | 58 | 524 | 28 | 179 |
| darwin-arm64 | columns055 | 0.68.0 | 10239 | 8817 | 1 | 30 | 150 | 1040 | 34 | 166 |
| darwin-arm64 | columns055 | 0.69.0 | 1675 | 55 | 1 | 20 | 70 | 1062 | 31 | 436 |
| darwin-arm64 | primefft | 0.68.0 | 1427 | 61 | 0 | 14 | 90 | 1096 | 28 | 136 |
| darwin-arm64 | primefft | 0.69.0 | 1490 | 14 | 1 | 13 | 1290 | 105 | 11 | 56 |

Pour la sortie texte, chaque ligne donne le maximum après échauffement sur 160 lots par profil en ms. La colonne texte mesure l’écart entre fin de commande et observation du texte. Les intervalles peuvent se chevaucher.

| Profil | Mode | Version | Total | Commande | Texte | Rendu |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| finalN | native | 0.69.0 | 95,547 | 71,931 | 14,016 | 9,600 |
| bothN | native | 0.68.0 | 53,771 | 1,048 | 43,523 | 9,200 |
| bothW | wasm | 0.68.0 | 77,217 | 36,673 | 27,544 | 13,000 |
| finalW | wasm | 0.69.0 | 64,442 | 1,230 | 50,512 | 12,700 |
| finalW2 | wasm | 0.69.0 | 344,344 | 1,679 | 329,265 | 13,400 |
| bothW2 | wasm | 0.68.0 | 53,620 | 1,021 | 38,899 | 13,700 |
| bothN2 | native | 0.68.0 | 56,650 | 0,958 | 40,092 | 15,600 |
| finalN2 | native | 0.69.0 | 88,384 | 1,549 | 70,934 | 15,900 |
| finalN3 | native | 0.69.0 | 57,535 | 1,332 | 35,603 | 20,600 |
| bothN3 | native | 0.68.0 | 64,432 | 38,364 | 14,667 | 11,400 |
| bothW3 | wasm | 0.68.0 | 62,540 | 9,084 | 42,056 | 11,400 |
| finalW3 | wasm | 0.69.0 | 339,880 | 1,105 | 330,975 | 7,800 |

## Windows, séries complémentaires du worker sur réponse réutilisable

Node 26.15.1, cinq paires de 20 000 appels par mode, 500 échauffements par session. Les deux versions alternent à chaque tour. Les mentions objet et texte correspondent au message structuré historique et au protocole court de RustSession. La trace ajoute des horodatages à un message structuré. Ce cas répète un script fermé et silencieux sur matrices 256 × 256. Il mesure le trajet du message et la restitution de métadonnées en cache. Il ne chronomètre pas un nouveau produit à chaque appel. Les matrices sont lues hors série avant et après. Les six éditions conservent le protocole historique dans les cinq campagnes principales.

| Moteur | Message | P50 (µs) | P95 | P99 | P99,9 | Max absolu | ≥ 1 ms | Dont recouvrement GC parent |
|---|---|---:|---:|---:|---:|---:|---:|
| native | object | 16,20 → 16,00 | 25,30 → 24,30 | 63,90 → 65,50 | 196,71 → 212,90 | 1819,30 → 847,60 | 2 → 0 | 1 → 0 |
| native | text | 13,90 → 13,90 | 18,30 → 18,80 | 45,10 → 42,81 | 149,10 → 122,90 | 564,50 → 962,90 | 0 → 0 | 0 → 0 |
| native | trace | 16,70 → 16,70 | 23,60 → 23,60 | 55,90 → 56,00 | 170,21 → 196,21 | 5136,20 → 1881,60 | 3 → 2 | 2 → 1 |
| wasm | object | 16,70 → 16,70 | 24,70 → 25,80 | 66,40 → 69,10 | 220,80 → 224,10 | 2082,00 → 2328,60 | 1 → 3 | 1 → 3 |
| wasm | text | 13,70 → 13,70 | 23,00 → 22,80 | 55,90 → 55,20 | 149,90 → 160,71 | 771,50 → 1059,90 | 0 → 1 | 0 → 1 |
| wasm | trace | 17,30 → 17,20 | 23,80 → 24,00 | 52,30 → 62,20 | 175,90 → 222,61 | 1531,10 → 1722,40 | 1 → 1 | 1 → 1 |

Les quatre matrices sont archivées. Les 65 536 coefficients sont identiques octet pour octet entre versions pour chaque moteur. Les empreintes natives et portables diffèrent entre moteurs. Écart absolu maximal de 4.885e-15 entre les deux tableaux de doubles.
Sur les 1 000 appels tracés les plus lents de chaque moteur 0.69, la plus longue phase est le transfert aller ou retour pour 997 appels en natif et 1 000 en portable. Les transferts incluent le temps de planification des threads.

Les chevauchements ne concernent que les collectes observables dans le processus parent. Ils ne mesurent pas les collectes de l’isolate worker et n’attribuent pas la cause du pic. Les surcoûts de la trace interdisent de soustraire sa durée de celle des autres séries.

## Latences extrêmes sur les six éditions

Le décompte porte sur les cinq campagnes complètes, hors échauffement. Les seuils absolus restent fixes entre versions. Chaque ligne donne les effectifs cumulés par version et le pire temps réellement observé en ms. Les valeurs sont dans l’ordre 0.68 → 0.69. Le compteur à 1 ms n’est pas une garantie de temps réel. Les maxima sont sensibles à une seule interruption.

| Édition | Scénario | Appels par version | ≥ 0,5 ms | ≥ 1 ms | ≥ 5 ms | Pire durée (ms) |
|---|---|---:|---:|---:|---:|---:|
| wasm | fft-4096-complex | 100000 | 0 → 4 | 0 → 2 | 0 → 0 | 0,411 → 1,393 |
| wasm | fft-1025-real | 100000 | 0 → 1 | 0 → 1 | 0 → 0 | 0,359 → 1,383 |
| wasm | fft-997-complex | 100000 | 0 → 0 | 0 → 0 | 0 → 0 | 0,369 → 0,373 |
| wasm | shape-384x64x32 | 100000 | 3 → 2 | 2 → 1 | 0 → 0 | 1,258 → 1,102 |
| wasm | repeat-large | 5000 | 15 → 10 | 5 → 5 | 0 → 1 | 4,083 → 5,314 |
| wasm | variable-primefft | 5000 | 22 → 19 | 10 → 10 | 5 → 5 | 14,897 → 13,038 |
| wasm | variable-bands | 5000 | 24 → 22 | 13 → 11 | 3 → 5 | 10,080 → 10,812 |
| wasm | variable-columns055 | 5000 | 26 → 37 | 13 → 23 | 3 → 4 | 8,540 → 6,997 |
| wasm | repeat-power | 5000 | 8 → 8 | 0 → 0 | 0 → 0 | 0,905 → 0,846 |
| wasm | repeat-singular | 5000 | 8 → 9 | 0 → 0 | 0 → 0 | 0,976 → 0,863 |
| linux-x64 | fft-4096-complex | 100000 | 9 → 13 | 2 → 4 | 1 → 0 | 5,831 → 2,847 |
| linux-x64 | fft-1025-real | 100000 | 12 → 12 | 1 → 5 | 0 → 0 | 1,035 → 2,759 |
| linux-x64 | fft-997-complex | 100000 | 9 → 12 | 0 → 0 | 0 → 0 | 0,930 → 0,849 |
| linux-x64 | shape-384x64x32 | 100000 | 15 → 15 | 4 → 4 | 0 → 0 | 1,662 → 1,769 |
| linux-x64 | repeat-large | 5000 | 10 → 11 | 5 → 5 | 0 → 0 | 1,936 → 2,025 |
| linux-x64 | variable-primefft | 5000 | 9 → 4 | 2 → 0 | 0 → 0 | 1,329 → 0,827 |
| linux-x64 | variable-bands | 5000 | 11 → 10 | 2 → 4 | 1 → 2 | 5,931 → 9,864 |
| linux-x64 | variable-columns055 | 5000 | 13 → 7 | 5 → 3 | 0 → 0 | 3,864 → 2,884 |
| linux-x64 | repeat-power | 5000 | 3 → 2 | 0 → 0 | 0 → 0 | 0,714 → 0,674 |
| linux-x64 | repeat-singular | 5000 | 2 → 4 | 0 → 0 | 0 → 0 | 0,689 → 0,611 |
| darwin-arm64 | fft-4096-complex | 100000 | 177 → 138 | 68 → 49 | 4 → 3 | 15,205 → 12,659 |
| darwin-arm64 | fft-1025-real | 100000 | 129 → 119 | 44 → 47 | 3 → 7 | 44,412 → 61,704 |
| darwin-arm64 | fft-997-complex | 100000 | 89 → 111 | 38 → 40 | 6 → 4 | 22,731 → 40,105 |
| darwin-arm64 | shape-384x64x32 | 100000 | 256 → 252 | 94 → 93 | 7 → 6 | 40,661 → 19,703 |
| darwin-arm64 | repeat-large | 5000 | 8 → 10 | 5 → 4 | 0 → 0 | 1,593 → 1,308 |
| darwin-arm64 | variable-primefft | 5000 | 39 → 33 | 7 → 9 | 0 → 1 | 2,405 → 5,045 |
| darwin-arm64 | variable-bands | 5000 | 60 → 45 | 15 → 10 | 3 → 2 | 6,627 → 7,447 |
| darwin-arm64 | variable-columns055 | 5000 | 18 → 23 | 4 → 2 | 1 → 0 | 6,618 → 4,619 |
| darwin-arm64 | repeat-power | 5000 | 4 → 6 | 1 → 1 | 0 → 0 | 2,061 → 1,323 |
| darwin-arm64 | repeat-singular | 5000 | 12 → 3 | 3 → 1 | 0 → 0 | 1,347 → 1,198 |
| darwin-x64 | fft-4096-complex | 100000 | 2824 → 2673 | 941 → 906 | 103 → 87 | 608,644 → 285,874 |
| darwin-x64 | fft-1025-real | 100000 | 2025 → 1985 | 677 → 677 | 47 → 57 | 73,419 → 134,855 |
| darwin-x64 | fft-997-complex | 100000 | 2789 → 2819 | 1124 → 1120 | 61 → 57 | 53,747 → 94,809 |
| darwin-x64 | shape-384x64x32 | 100000 | 3716 → 3708 | 1119 → 1116 | 115 → 93 | 171,407 → 133,832 |
| darwin-x64 | repeat-large | 5000 | 32 → 20 | 13 → 8 | 0 → 0 | 3,896 → 4,703 |
| darwin-x64 | variable-primefft | 5000 | 2836 → 2476 | 57 → 58 | 2 → 1 | 7,744 → 6,045 |
| darwin-x64 | variable-bands | 5000 | 3893 → 3728 | 283 → 244 | 8 → 5 | 18,538 → 9,082 |
| darwin-x64 | variable-columns055 | 5000 | 3239 → 2977 | 95 → 82 | 6 → 6 | 8,609 → 9,756 |
| darwin-x64 | repeat-power | 5000 | 23 → 21 | 5 → 6 | 1 → 3 | 6,368 → 15,887 |
| darwin-x64 | repeat-singular | 5000 | 160 → 152 | 52 → 37 | 7 → 3 | 70,083 → 7,730 |
| linux-arm64 | fft-4096-complex | 100000 | 10 → 9 | 3 → 3 | 0 → 0 | 1,513 → 2,777 |
| linux-arm64 | fft-1025-real | 100000 | 6 → 7 | 2 → 2 | 0 → 0 | 1,206 → 1,113 |
| linux-arm64 | fft-997-complex | 100000 | 5 → 4 | 2 → 1 | 1 → 0 | 5,679 → 1,351 |
| linux-arm64 | shape-384x64x32 | 100000 | 5 → 12 | 2 → 5 | 0 → 0 | 1,886 → 1,681 |
| linux-arm64 | repeat-large | 5000 | 10 → 10 | 5 → 5 | 0 → 0 | 2,008 → 1,877 |
| linux-arm64 | variable-primefft | 5000 | 17 → 15 | 3 → 0 | 0 → 0 | 1,719 → 0,870 |
| linux-arm64 | variable-bands | 5000 | 13 → 10 | 4 → 2 | 0 → 1 | 4,742 → 5,056 |
| linux-arm64 | variable-columns055 | 5000 | 14 → 6 | 4 → 1 | 0 → 0 | 1,731 → 2,851 |
| linux-arm64 | repeat-power | 5000 | 6 → 6 | 0 → 0 | 0 → 0 | 0,818 → 0,791 |
| linux-arm64 | repeat-singular | 5000 | 5 → 3 | 0 → 0 | 0 → 0 | 0,764 → 0,735 |
| win32-x64 | fft-4096-complex | 100000 | 22 → 8 | 19 → 1 | 2 → 1 | 6,786 → 6,284 |
| win32-x64 | fft-1025-real | 100000 | 10 → 5 | 4 → 2 | 1 → 1 | 7,797 → 7,017 |
| win32-x64 | fft-997-complex | 100000 | 7 → 3 | 3 → 1 | 1 → 0 | 6,022 → 1,140 |
| win32-x64 | shape-384x64x32 | 100000 | 12 → 15 | 8 → 5 | 0 → 0 | 3,125 → 4,231 |
| win32-x64 | repeat-large | 5000 | 12 → 9 | 6 → 5 | 0 → 0 | 2,462 → 2,511 |
| win32-x64 | variable-primefft | 5000 | 11 → 7 | 4 → 0 | 0 → 0 | 1,420 → 0,721 |
| win32-x64 | variable-bands | 5000 | 26 → 20 | 10 → 9 | 0 → 3 | 4,064 → 6,284 |
| win32-x64 | variable-columns055 | 5000 | 19 → 16 | 14 → 7 | 3 → 0 | 7,276 → 3,839 |
| win32-x64 | repeat-power | 5000 | 6 → 4 | 1 → 1 | 0 → 0 | 2,195 → 1,829 |
| win32-x64 | repeat-singular | 5000 | 2 → 2 | 0 → 0 | 0 → 0 | 0,634 → 0,533 |

## Séries détaillées en microsecondes


### wasm

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 5,300 → 5,100 | -2,2 % | 11,800 → 11,500 | 16,500 → 16,200 | -1,9 % | 29,701 → 27,307 | +0,0 % | 48,604 → 54,401 | 319,100 → 1442,200 | -17,0 % | 1 |
| critical | rows-3-auto | 21,400 → 20,100 | -0,8 % | 27,710 → 25,900 | 31,600 → 29,600 | -0,8 % | 55,903 → 56,212 | -2,3 % | 81,102 → 79,703 | 330,800 → 124,900 | -0,1 % | 0 |
| critical | shape-256x256x256 | 34,500 → 34,900 | -0,8 % | 41,600 → 42,200 | 45,600 → 46,400 | +0,0 % | 65,701 → 66,904 | +1,3 % | 87,300 → 95,103 | 1167,200 → 294,300 | +8,4 % | 2 |
| critical | shape-384x64x32 | 8,900 → 8,800 | -1,5 % | 14,300 → 14,300 | 16,800 → 16,700 | -3,7 % | 23,601 → 26,600 | -1,5 % | 63,301 → 61,302 | 3707,900 → 1123,500 | +14,1 % | 0 |
| critical | shape-512x64x32 | 7,900 → 7,800 | -2,2 % | 12,400 → 12,300 | 14,000 → 14,105 | -1,6 % | 24,202 → 23,606 | -2,5 % | 49,602 → 50,901 | 127,300 → 86,700 | +0,6 % | 1 |
| critical | fft-997-complex | 24,800 → 24,900 | +0,0 % | 27,500 → 27,500 | 38,000 → 38,005 | +0,3 % | 54,000 → 51,102 | -0,2 % | 77,716 → 80,605 | 210,200 → 151,600 | -31,3 % | 4 |
| critical | fft-1025-real | 11,800 → 11,800 | -0,9 % | 15,100 → 15,100 | 18,100 → 17,405 | -1,4 % | 34,407 → 35,002 | -0,8 % | 63,811 → 63,301 | 290,200 → 234,700 | -19,5 % | 2 |
| critical | fft-4096-complex | 28,700 → 11,200 | -61,0 % | 33,400 → 14,700 | 46,000 → 21,205 | -54,6 % | 61,900 → 35,001 | -50,5 % | 104,901 → 63,400 | 538,600 → 5464,700 | -43,1 % | 0 |
| tails | shape-384x64x32 | 7,200 → 6,900 | -4,8 % | 12,800 → 12,400 | 14,400 → 14,000 | -3,0 % | 25,800 → 28,801 | -2,0 % | 58,800 → 58,200 | 1258,300 → 1101,900 | -12,4 % | 0 |
| tails | fft-997-complex | 24,000 → 24,000 | -1,9 % | 25,400 → 25,300 | 31,600 → 30,800 | -2,5 % | 66,900 → 66,000 | -1,3 % | 88,301 → 91,602 | 368,800 → 372,600 | -43,6 % | 0 |
| tails | fft-1025-real | 11,600 → 11,600 | +0,0 % | 12,500 → 12,600 | 16,600 → 16,300 | +0,0 % | 25,503 → 31,001 | +1,6 % | 63,901 → 67,002 | 359,000 → 1383,500 | -37,4 % | 2 |
| tails | fft-4096-complex | 29,000 → 11,000 | -62,1 % | 31,800 → 13,500 | 39,800 → 18,100 | -54,5 % | 55,800 → 29,601 | -47,0 % | 91,401 → 63,201 | 410,800 → 1392,500 | -5,8 % | 0 |
| worker | repeat-large | 53,000 → 54,000 | +0,0 % | 72,100 → 73,000 | 88,050 → 88,050 | +0,0 % | 127,010 → 116,020 | +10,1 % | 593,762 → 525,648 | 4083,000 → 5314,000 | -1,9 % | 2 |
| worker | repeat-power | 54,000 → 54,000 | +0,0 % | 67,000 → 71,000 | 78,000 → 83,000 | -2,3 % | 100,060 → 107,040 | -7,6 % | 568,047 → 561,104 | 905,000 → 846,000 | -1,1 % | 1 |
| worker | repeat-singular | 47,000 → 46,000 | +0,0 % | 63,000 → 62,000 | 76,000 → 73,000 | -1,8 % | 116,080 → 94,020 | +1,2 % | 516,435 → 547,159 | 976,000 → 863,000 | -10,6 % | 1 |
| worker | variable-bands | 147,000 → 144,000 | -1,9 % | 211,000 → 202,000 | 230,000 → 228,050 | -2,4 % | 307,200 → 275,160 | -2,3 % | 2442,646 → 4125,989 | 10080,000 → 10812,000 | +80,0 % | 0 |
| worker | variable-primefft | 149,500 → 143,000 | -2,4 % | 209,100 → 205,000 | 243,050 → 239,000 | -1,7 % | 328,510 → 331,020 | -1,3 % | 733,230 → 1142,400 | 14897,000 → 13038,000 | -2,5 % | 0 |
| worker | variable-columns055 | 121,000 → 120,000 | -1,9 % | 174,000 → 167,100 | 197,000 → 194,000 | -3,3 % | 277,120 → 275,240 | -3,2 % | 4781,188 → 3970,269 | 8540,000 → 6997,000 | -2,4 % | 0 |

### win32-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 46,600 → 46,800 | +0,0 % | 63,600 → 63,800 | 69,800 → 70,500 | -0,2 % | 89,103 → 97,104 | -0,1 % | 215,209 → 228,800 | 1310,000 → 912,500 | +23,9 % | 2 |
| critical | rows-3-auto | 69,500 → 67,500 | -0,9 % | 93,930 → 93,100 | 156,465 → 157,910 | -0,0 % | 196,101 → 192,900 | +0,2 % | 240,804 → 246,511 | 628,200 → 1256,300 | +6,6 % | 2 |
| critical | shape-256x256x256 | 87,100 → 87,300 | +0,2 % | 114,900 → 115,200 | 131,305 → 128,605 | +0,8 % | 212,003 → 205,805 | -0,8 % | 256,701 → 269,231 | 1191,600 → 2573,400 | +13,2 % | 4 |
| critical | shape-384x64x32 | 57,400 → 57,500 | -0,0 % | 70,920 → 71,400 | 91,100 → 91,210 | +0,1 % | 186,400 → 188,102 | +0,6 % | 228,601 → 228,803 | 1572,300 → 5847,300 | +33,9 % | 3 |
| critical | shape-512x64x32 | 60,400 → 60,300 | -0,0 % | 84,810 → 87,300 | 119,210 → 120,505 | +0,5 % | 188,204 → 185,609 | -0,1 % | 264,503 → 296,307 | 3445,500 → 2416,400 | -29,9 % | 3 |
| critical | fft-997-complex | 60,300 → 60,300 | +0,0 % | 87,220 → 89,210 | 99,605 → 101,100 | +1,2 % | 132,900 → 134,407 | +0,7 % | 220,801 → 219,901 | 1814,000 → 2550,300 | -2,2 % | 4 |
| critical | fft-1025-real | 57,400 → 57,000 | +0,0 % | 83,210 → 83,700 | 95,700 → 96,215 | +0,2 % | 130,207 → 127,701 | +6,0 % | 244,015 → 222,902 | 1922,000 → 783,000 | -27,0 % | 3 |
| critical | fft-4096-complex | 67,200 → 60,200 | -10,0 % | 98,900 → 88,900 | 112,305 → 101,200 | -9,9 % | 173,402 → 132,812 | -17,8 % | 284,604 → 255,800 | 3774,100 → 2088,400 | -8,7 % | 0 |
| tails | shape-384x64x32 | 53,500 → 53,000 | +0,0 % | 72,000 → 71,000 | 86,200 → 84,800 | -1,6 % | 188,400 → 190,202 | -0,3 % | 228,800 → 229,102 | 3125,200 → 4230,900 | +17,4 % | 0 |
| tails | fft-997-complex | 60,800 → 61,300 | -0,5 % | 76,700 → 76,800 | 89,505 → 89,200 | -0,1 % | 135,600 → 128,400 | -0,7 % | 245,101 → 249,700 | 6022,100 → 1139,900 | -8,6 % | 1 |
| tails | fft-1025-real | 57,200 → 56,800 | -0,2 % | 72,410 → 71,100 | 84,400 → 82,100 | -0,2 % | 126,009 → 119,701 | -0,7 % | 266,700 → 263,501 | 7797,000 → 7017,200 | -10,0 % | 2 |
| tails | fft-4096-complex | 60,100 → 54,300 | -10,5 % | 78,000 → 71,400 | 89,100 → 82,000 | -7,4 % | 149,305 → 125,474 | -4,8 % | 254,500 → 261,803 | 6785,700 → 6284,000 | -7,4 % | 0 |
| worker | repeat-large | 53,000 → 53,000 | +0,0 % | 72,000 → 70,100 | 87,000 → 89,000 | +1,0 % | 133,030 → 139,100 | +4,6 % | 591,872 → 643,869 | 2462,000 → 2511,000 | +0,3 % | 3 |
| worker | repeat-power | 55,000 → 55,000 | +0,0 % | 64,000 → 65,000 | 75,000 → 79,050 | +3,9 % | 97,060 → 93,030 | -3,7 % | 456,262 → 435,058 | 2195,000 → 1829,000 | -5,7 % | 4 |
| worker | repeat-singular | 56,000 → 55,000 | +0,0 % | 70,000 → 71,000 | 84,050 → 84,050 | +0,0 % | 115,040 → 114,030 | -13,6 % | 369,264 → 370,068 | 634,000 → 533,000 | +6,3 % | 1 |
| worker | variable-bands | 206,500 → 201,000 | -3,9 % | 252,000 → 251,000 | 276,050 → 279,000 | -1,1 % | 347,060 → 341,060 | -4,1 % | 919,148 → 593,817 | 4064,000 → 6284,000 | +286,2 % | 1 |
| worker | variable-primefft | 148,000 → 142,000 | -2,0 % | 194,000 → 188,000 | 216,000 → 218,000 | -1,5 % | 281,010 → 273,100 | -2,8 % | 705,380 → 482,071 | 1420,000 → 721,000 | -51,1 % | 1 |
| worker | variable-columns055 | 203,000 → 197,000 | -3,3 % | 251,000 → 244,100 | 270,000 → 265,000 | -3,7 % | 334,080 → 331,130 | -3,5 % | 2770,410 → 989,380 | 7276,000 → 3839,000 | -43,8 % | 0 |

### linux-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 28,844 → 33,184 | +0,9 % | 50,225 → 48,482 | 53,012 → 53,534 | +1,0 % | 66,710 → 63,249 | -5,2 % | 221,588 → 218,097 | 2979,737 → 1644,145 | +20,9 % | 4 |
| critical | rows-3-auto | 50,122 → 50,075 | +0,7 % | 74,503 → 67,557 | 134,696 → 134,837 | -0,3 % | 201,375 → 190,685 | +0,4 % | 279,603 → 343,924 | 2573,856 → 3100,809 | +20,5 % | 2 |
| critical | shape-256x256x256 | 73,468 → 73,130 | -0,5 % | 93,410 → 92,870 | 133,781 → 106,591 | -2,9 % | 246,481 → 229,747 | -2,1 % | 292,316 → 279,385 | 1464,714 → 1881,100 | +3,7 % | 1 |
| critical | shape-384x64x32 | 38,557 → 36,681 | -0,6 % | 48,167 → 49,208 | 65,257 → 63,348 | -0,2 % | 191,895 → 203,642 | +0,6 % | 255,889 → 259,117 | 1212,565 → 726,776 | -20,8 % | 2 |
| critical | shape-512x64x32 | 37,418 → 40,551 | +1,1 % | 54,274 → 55,024 | 100,572 → 79,149 | +0,1 % | 184,610 → 184,617 | -0,5 % | 274,322 → 263,812 | 1818,876 → 1921,678 | -9,6 % | 3 |
| critical | fft-997-complex | 43,931 → 44,592 | +0,1 % | 51,748 → 55,337 | 58,410 → 59,101 | -0,7 % | 101,851 → 100,490 | -1,3 % | 247,258 → 214,708 | 6430,371 → 577,379 | -54,8 % | 2 |
| critical | fft-1025-real | 40,648 → 41,870 | +3,0 % | 56,675 → 56,877 | 58,537 → 59,126 | +2,5 % | 99,368 → 96,102 | +1,4 % | 261,280 → 244,748 | 496,079 → 1458,074 | +29,7 % | 5 |
| critical | fft-4096-complex | 45,374 → 40,547 | -7,5 % | 58,251 → 56,491 | 60,842 → 68,265 | +12,3 % | 93,008 → 191,460 | +132,7 % | 228,895 → 271,693 | 2302,184 → 1418,973 | +95,5 % | 3 |
| tails | shape-384x64x32 | 36,392 → 36,350 | -0,1 % | 54,028 → 53,811 | 92,988 → 69,165 | +0,4 % | 214,624 → 213,489 | -0,3 % | 279,865 → 285,905 | 1662,357 → 1769,002 | -41,0 % | 3 |
| tails | fft-997-complex | 45,953 → 46,474 | +0,1 % | 59,673 → 59,381 | 61,048 → 60,822 | -0,3 % | 90,652 → 87,466 | -0,6 % | 250,976 → 266,874 | 930,046 → 849,339 | -12,1 % | 2 |
| tails | fft-1025-real | 41,110 → 40,617 | -0,0 % | 56,261 → 56,124 | 57,422 → 57,421 | -0,0 % | 83,823 → 88,616 | -0,2 % | 245,968 → 244,698 | 1034,973 → 2759,244 | +56,7 % | 2 |
| tails | fft-4096-complex | 44,883 → 39,358 | -9,4 % | 59,388 → 54,849 | 68,497 → 57,990 | -8,2 % | 98,084 → 205,710 | -9,6 % | 299,359 → 322,961 | 5831,176 → 2846,926 | -4,3 % | 1 |
| worker | repeat-large | 37,500 → 38,000 | +0,0 % | 53,000 → 52,000 | 56,000 → 55,000 | -1,8 % | 86,010 → 80,110 | +4,0 % | 571,366 → 531,222 | 1936,000 → 2025,000 | -0,1 % | 2 |
| worker | repeat-power | 40,000 → 36,000 | -2,3 % | 47,000 → 46,000 | 51,000 → 49,000 | -3,4 % | 70,020 → 70,210 | +0,3 % | 361,153 → 381,086 | 714,000 → 674,000 | -5,6 % | 1 |
| worker | repeat-singular | 37,000 → 36,000 | -2,1 % | 55,000 → 47,000 | 58,000 → 51,000 | -4,5 % | 69,080 → 73,040 | -4,7 % | 326,297 → 286,219 | 689,000 → 611,000 | -1,9 % | 1 |
| worker | variable-bands | 155,000 → 141,000 | -3,1 % | 192,000 → 183,000 | 205,000 → 202,050 | -4,5 % | 252,110 → 252,030 | -0,0 % | 615,158 → 544,995 | 5931,000 → 9864,000 | +228,1 % | 0 |
| worker | variable-primefft | 126,000 → 120,000 | -4,8 % | 160,000 → 152,000 | 178,100 → 162,050 | -5,6 % | 264,030 → 249,110 | -7,1 % | 546,783 → 476,027 | 1329,000 → 827,000 | -35,3 % | 0 |
| worker | variable-columns055 | 130,000 → 131,000 | -2,9 % | 162,000 → 155,000 | 175,000 → 168,000 | -4,1 % | 226,060 → 205,020 | -6,4 % | 733,134 → 451,239 | 3864,000 → 2884,000 | -6,3 % | 0 |

### linux-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 46,909 → 45,849 | -1,6 % | 54,006 → 53,990 | 57,179 → 57,390 | -0,7 % | 68,807 → 70,716 | -0,2 % | 266,371 → 278,347 | 1810,062 → 2928,322 | +18,3 % | 2 |
| critical | rows-3-auto | 95,811 → 94,847 | +0,1 % | 110,981 → 111,650 | 124,084 → 122,702 | -0,3 % | 244,393 → 252,002 | +2,3 % | 290,650 → 299,042 | 1154,692 → 637,516 | -2,2 % | 2 |
| critical | shape-256x256x256 | 118,127 → 118,118 | -0,5 % | 135,140 → 134,181 | 145,170 → 143,521 | -0,6 % | 266,371 → 266,564 | -0,9 % | 295,693 → 285,889 | 1972,459 → 1400,496 | +17,0 % | 2 |
| critical | shape-384x64x32 | 69,228 → 66,906 | -1,4 % | 81,339 → 81,196 | 88,774 → 87,670 | -1,5 % | 250,240 → 252,621 | -0,3 % | 304,793 → 291,479 | 1092,529 → 1037,265 | -5,3 % | 1 |
| critical | shape-512x64x32 | 76,022 → 75,062 | -0,5 % | 90,165 → 90,316 | 100,041 → 100,047 | -0,7 % | 249,446 → 252,147 | +0,0 % | 270,565 → 273,145 | 890,084 → 635,811 | +27,0 % | 2 |
| critical | fft-997-complex | 84,519 → 83,138 | -0,9 % | 97,997 → 95,548 | 103,564 → 100,517 | -0,9 % | 118,404 → 117,325 | +0,1 % | 267,670 → 264,688 | 358,340 → 889,734 | -1,3 % | 2 |
| critical | fft-1025-real | 72,226 → 71,215 | -1,4 % | 82,148 → 81,843 | 88,338 → 86,268 | -1,0 % | 107,481 → 106,366 | -1,2 % | 260,467 → 252,699 | 814,373 → 510,750 | +1,7 % | 1 |
| critical | fft-4096-complex | 79,502 → 73,762 | -6,3 % | 91,408 → 86,210 | 96,302 → 91,814 | -4,7 % | 119,591 → 126,871 | -4,3 % | 306,212 → 310,867 | 2079,899 → 1482,090 | -28,7 % | 1 |
| tails | shape-384x64x32 | 68,189 → 69,738 | +0,0 % | 84,010 → 83,037 | 90,037 → 89,469 | -0,6 % | 269,024 → 269,624 | -0,2 % | 307,776 → 310,425 | 1885,530 → 1680,796 | +7,3 % | 1 |
| tails | fft-997-complex | 84,635 → 84,108 | -0,0 % | 95,946 → 95,052 | 101,491 → 100,067 | -0,3 % | 116,000 → 116,349 | -1,0 % | 321,583 → 314,414 | 5679,370 → 1351,169 | -20,4 % | 1 |
| tails | fft-1025-real | 73,426 → 73,389 | -0,1 % | 82,283 → 81,276 | 87,131 → 85,508 | -0,3 % | 101,627 → 102,630 | +0,0 % | 312,238 → 316,862 | 1205,930 → 1113,217 | +19,8 % | 1 |
| tails | fft-4096-complex | 77,013 → 71,017 | -7,9 % | 89,613 → 84,045 | 94,588 → 88,844 | -5,7 % | 109,076 → 105,805 | -3,0 % | 351,171 → 338,383 | 1512,945 → 2776,718 | +52,5 % | 0 |
| worker | repeat-large | 54,000 → 52,000 | -1,9 % | 64,100 → 63,000 | 70,000 → 69,050 | -1,4 % | 125,010 → 131,010 | +4,7 % | 683,263 → 664,184 | 2008,000 → 1877,000 | -3,5 % | 0 |
| worker | repeat-power | 54,000 → 52,000 | -3,6 % | 61,000 → 59,000 | 67,000 → 64,000 | -3,0 % | 113,070 → 98,050 | -12,4 % | 485,279 → 498,198 | 818,000 → 791,000 | +0,3 % | 0 |
| worker | repeat-singular | 53,000 → 52,000 | -1,9 % | 60,000 → 59,000 | 67,000 → 66,000 | -2,9 % | 121,030 → 112,010 | -4,9 % | 449,232 → 447,288 | 764,000 → 735,000 | +0,1 % | 1 |
| worker | variable-bands | 264,000 → 253,000 | -2,3 % | 305,000 → 290,000 | 317,050 → 312,050 | -3,4 % | 364,030 → 352,160 | -4,8 % | 616,209 → 561,187 | 4742,000 → 5056,000 | -8,0 % | 1 |
| worker | variable-primefft | 250,000 → 246,000 | -1,0 % | 286,000 → 278,000 | 297,050 → 288,050 | -3,9 % | 349,060 → 343,020 | -4,1 % | 789,930 → 585,123 | 1719,000 → 870,000 | -28,9 % | 0 |
| worker | variable-columns055 | 236,000 → 225,000 | -2,5 % | 271,000 → 265,100 | 284,000 → 284,000 | -1,7 % | 329,000 → 319,080 | -4,5 % | 847,017 → 495,009 | 1731,000 → 2851,000 | -41,7 % | 1 |

### darwin-x64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 182,782 → 184,827 | +0,7 % | 257,185 → 257,683 | 293,030 → 289,508 | +0,4 % | 406,976 → 400,242 | -1,7 % | 688,802 → 687,711 | 125548,973 → 117324,503 | -6,6 % | 3 |
| critical | rows-3-auto | 272,204 → 274,180 | +0,7 % | 375,975 → 382,958 | 454,750 → 468,635 | +1,0 % | 1088,715 → 1061,138 | -3,2 % | 7562,278 → 5083,728 | 125918,850 → 75977,829 | -75,4 % | 3 |
| critical | shape-256x256x256 | 300,700 → 306,765 | +0,9 % | 463,778 → 464,741 | 602,552 → 583,677 | -0,2 % | 1561,764 → 1623,915 | -3,3 % | 6876,643 → 6038,867 | 126198,221 → 84838,654 | +43,1 % | 1 |
| critical | shape-384x64x32 | 204,971 → 206,510 | +0,8 % | 311,806 → 311,122 | 423,607 → 404,760 | +0,0 % | 687,052 → 662,966 | -10,0 % | 2715,596 → 2930,262 | 30704,723 → 50280,168 | -4,6 % | 3 |
| critical | shape-512x64x32 | 208,202 → 207,725 | +0,1 % | 346,560 → 346,980 | 430,167 → 419,498 | -0,4 % | 801,915 → 735,093 | -1,2 % | 2950,732 → 3373,442 | 30413,890 → 25311,558 | +7,1 % | 1 |
| critical | fft-997-complex | 230,691 → 231,079 | +0,4 % | 308,138 → 307,242 | 368,162 → 372,104 | +1,1 % | 591,423 → 575,888 | -0,2 % | 1616,086 → 1667,277 | 14519,011 → 28956,268 | +17,2 % | 4 |
| critical | fft-1025-real | 201,091 → 201,627 | -0,0 % | 271,039 → 274,579 | 299,282 → 305,974 | -0,2 % | 427,780 → 515,773 | -1,1 % | 983,422 → 1149,339 | 43319,760 → 31040,423 | +4,4 % | 1 |
| critical | fft-4096-complex | 235,871 → 220,896 | -6,3 % | 368,988 → 344,330 | 463,815 → 445,784 | -3,3 % | 1181,741 → 1142,551 | -3,3 % | 5305,755 → 4575,717 | 126559,408 → 125779,887 | -0,6 % | 1 |
| tails | shape-384x64x32 | 212,006 → 211,812 | +0,2 % | 352,277 → 354,974 | 470,967 → 463,595 | -0,3 % | 1142,147 → 1027,893 | -3,2 % | 4640,234 → 4304,565 | 171406,775 → 133832,003 | -23,7 % | 2 |
| tails | fft-997-complex | 199,283 → 202,293 | +0,8 % | 282,962 → 285,798 | 322,469 → 327,312 | +1,1 % | 865,320 → 895,824 | -0,1 % | 3027,410 → 3151,568 | 53747,279 → 94809,342 | -49,4 % | 4 |
| tails | fft-1025-real | 187,904 → 186,724 | -0,1 % | 272,499 → 272,810 | 306,615 → 303,853 | -0,8 % | 598,533 → 568,454 | -2,4 % | 2074,197 → 1688,472 | 73418,796 → 134855,271 | -16,4 % | 1 |
| tails | fft-4096-complex | 229,106 → 211,530 | -6,3 % | 335,790 → 321,005 | 404,230 → 389,550 | -3,6 % | 817,497 → 785,072 | -3,8 % | 3712,136 → 3194,079 | 608643,653 → 285873,805 | -53,0 % | 0 |
| worker | repeat-large | 196,000 → 196,000 | +0,0 % | 265,000 → 263,000 | 292,150 → 287,000 | -1,8 % | 374,050 → 362,090 | -6,5 % | 1173,179 → 1047,825 | 3896,000 → 4703,000 | +10,4 % | 1 |
| worker | repeat-power | 182,500 → 183,000 | -1,0 % | 248,000 → 250,000 | 275,000 → 275,050 | +0,7 % | 358,010 → 348,080 | -0,3 % | 820,851 → 912,051 | 6368,000 → 15887,000 | +2,8 % | 4 |
| worker | repeat-singular | 213,000 → 213,000 | -0,8 % | 315,100 → 308,000 | 389,000 → 377,050 | -3,1 % | 591,330 → 636,100 | -1,4 % | 934,197 → 1111,195 | 70083,000 → 7730,000 | -34,1 % | 1 |
| worker | variable-bands | 609,500 → 581,500 | -2,8 % | 860,000 → 834,100 | 1003,400 → 970,350 | -3,3 % | 1949,660 → 1728,400 | -5,5 % | 5192,995 → 3224,830 | 18538,000 → 9082,000 | -1,7 % | 0 |
| worker | variable-primefft | 524,000 → 502,000 | -3,4 % | 671,000 → 650,100 | 719,050 → 699,050 | -2,8 % | 825,080 → 837,050 | +1,5 % | 1767,982 → 2055,404 | 7744,000 → 6045,000 | -42,1 % | 0 |
| worker | variable-columns055 | 528,000 → 513,500 | -2,6 % | 648,100 → 632,000 | 714,250 → 689,050 | -3,5 % | 974,160 → 973,620 | -7,5 % | 1336,155 → 1500,147 | 8609,000 → 9756,000 | +10,5 % | 0 |

### darwin-arm64

| Série | Cas | P50 | Δ | P90 | P95 | Δ | P99 | Δ | P99,9 | Max | Δ max | Hausses P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| critical | shape-32x32x32 | 32,625 → 30,208 | +1,2 % | 57,625 → 57,013 | 82,252 → 82,045 | +1,2 % | 143,583 → 146,376 | +6,2 % | 456,931 → 561,851 | 3981,917 → 18675,083 | +30,5 % | 3 |
| critical | rows-3-auto | 65,188 → 65,792 | +0,4 % | 146,601 → 147,216 | 175,962 → 175,719 | -0,1 % | 283,317 → 297,627 | -0,6 % | 677,712 → 616,204 | 12985,208 → 4518,709 | -4,7 % | 2 |
| critical | shape-256x256x256 | 108,980 → 109,520 | -0,6 % | 216,104 → 214,375 | 265,027 → 263,260 | -0,4 % | 402,593 → 392,882 | -0,2 % | 1423,214 → 1235,806 | 15232,500 → 4263,791 | -2,1 % | 1 |
| critical | shape-384x64x32 | 47,792 → 47,938 | +0,4 % | 107,004 → 105,296 | 133,252 → 135,544 | +1,6 % | 217,088 → 233,317 | +7,5 % | 679,463 → 538,947 | 7259,417 → 9353,417 | +2,3 % | 4 |
| critical | shape-512x64x32 | 53,812 → 53,292 | -0,3 % | 122,804 → 123,805 | 157,666 → 161,211 | +0,7 % | 295,418 → 296,211 | -1,1 % | 738,607 → 1323,311 | 13977,666 → 19171,000 | +131,0 % | 3 |
| critical | fft-997-complex | 64,208 → 64,500 | +0,1 % | 109,263 → 106,091 | 137,541 → 138,977 | +3,0 % | 204,546 → 203,268 | +3,2 % | 509,129 → 541,794 | 27680,417 → 11683,000 | +28,0 % | 5 |
| critical | fft-1025-real | 64,500 → 64,667 | +0,3 % | 116,004 → 116,379 | 150,593 → 149,671 | -1,0 % | 214,818 → 216,629 | +0,1 % | 467,864 → 582,755 | 8669,125 → 31775,791 | +14,7 % | 1 |
| critical | fft-4096-complex | 60,375 → 56,395 | -6,6 % | 129,504 → 98,900 | 153,171 → 130,054 | -7,4 % | 230,194 → 249,435 | -2,6 % | 774,599 → 1182,564 | 11569,916 → 7606,291 | -4,4 % | 1 |
| tails | shape-384x64x32 | 47,500 → 47,959 | +1,0 % | 107,250 → 111,333 | 141,000 → 144,044 | +0,8 % | 283,044 → 288,044 | -2,8 % | 694,506 → 658,643 | 40661,375 → 19702,709 | -36,8 % | 4 |
| tails | fft-997-complex | 61,750 → 61,625 | -0,1 % | 87,583 → 86,300 | 131,129 → 133,213 | +0,9 % | 196,291 → 200,334 | +1,9 % | 381,251 → 509,296 | 22730,667 → 40104,875 | -12,1 % | 3 |
| tails | fft-1025-real | 62,416 → 62,333 | +0,1 % | 94,629 → 91,708 | 132,294 → 129,917 | +0,9 % | 201,211 → 203,588 | +0,9 % | 465,045 → 448,213 | 44412,083 → 61704,000 | +228,6 % | 3 |
| tails | fft-4096-complex | 54,792 → 50,166 | -8,4 % | 100,966 → 92,125 | 135,960 → 123,167 | -9,4 % | 199,334 → 188,502 | -5,5 % | 680,036 → 494,764 | 15204,875 → 12659,416 | +9,0 % | 0 |
| worker | repeat-large | 32,000 → 31,000 | -3,1 % | 47,000 → 45,000 | 55,000 → 57,000 | +3,6 % | 120,030 → 120,050 | +0,0 % | 412,693 → 558,534 | 1593,000 → 1308,000 | -3,3 % | 3 |
| worker | repeat-power | 30,000 → 30,000 | +0,0 % | 70,000 → 70,000 | 84,000 → 79,000 | -6,0 % | 112,020 → 104,010 | +2,0 % | 363,046 → 368,379 | 2061,000 → 1323,000 | -18,0 % | 1 |
| worker | repeat-singular | 27,000 → 27,000 | -1,6 % | 63,000 → 62,100 | 77,000 → 76,000 | -5,6 % | 125,090 → 118,200 | -8,5 % | 443,105 → 232,123 | 1347,000 → 1198,000 | -24,4 % | 0 |
| worker | variable-bands | 153,000 → 149,500 | -1,2 % | 268,000 → 266,000 | 342,050 → 340,000 | -4,9 % | 469,060 → 425,010 | -9,9 % | 1138,640 → 602,253 | 6627,000 → 7447,000 | -4,2 % | 0 |
| worker | variable-primefft | 133,000 → 130,000 | -3,4 % | 238,200 → 229,200 | 312,000 → 296,050 | -4,4 % | 405,040 → 440,020 | +0,2 % | 964,442 → 1050,417 | 2405,000 → 5045,000 | +8,9 % | 0 |
| worker | variable-columns055 | 121,000 → 116,000 | -2,0 % | 167,100 → 159,000 | 216,050 → 223,150 | +1,5 % | 371,040 → 334,030 | +3,7 % | 641,982 → 608,616 | 6618,000 → 4619,000 | -22,7 % | 3 |
