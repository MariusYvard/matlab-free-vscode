# MATLAB Free 0.59.0 · Résultats du 22 décembre 2026

[Explorer les mesures hors ligne](performances-059.html) · [Données JSON](benchmark-059.json) · [Guide des figures](version-059.md) · [Architecture](architecture-059.md) · [Comparatif des extensions](comparatif-059.md)

Télécharger le HTML et l’ouvrir dans un navigateur moderne. Il intègre les séries, les filtres par édition et les exports CSV et JSON. Les séries « Archives » comparent la 0.57 à la 0.58. Celles marquées 0.55 comparent directement le paquet natif Windows et le paquet portable publiés aux éditions correspondantes de la 0.59. Les autres comparaisons entre versions portent sur la 0.58 et la 0.59.

## Résultats principaux

Sur le produit répété avec `disp` dans VS Code, la médiane des variations de P95 est de −58,6 % en natif Windows et −81,4 % en WebAssembly. Le bénéfice vient du rejeu autorisé pour cette section autonome. Il ne se retrouve pas sur toutes les entrées variables. Le scénario de trois bandes modifiées gagne au P95 du worker sur cinq éditions. Le calcul direct reste contrasté, avec moins de la moitié des scénarios en progrès au P95.

Pour les mesures visuelles, la [version 0.59](version-059.md) relie les abscisses, conserve un repère spatial et permet de superposer les réponses de deux solveurs. Les contrôles dans VS Code et Edge sont décrits plus bas.

## Les six éditions sur GitHub Actions

Chaque cellule compte les cas plus rapides par rapport au nombre de scénarios de la colonne. P50 désigne la médiane. Le P95 laisse 5 % des appels au-delà de cette durée. Pour chaque cas et chaque campagne, le calcul utilise les quantiles interpolés à la position (n − 1) × p. La variation retenue est la médiane des trois écarts relatifs mesurés sur la même machine par paire. Elle peut différer du rapport des deux temps médians affichés. Dans les tableaux de durées, une baisse est favorable. Les maxima sont les pires appels observés sur toutes les séries.

| Édition | Worker P50 | P95 | P99 | Profil P95 | Direct P50 | P95 | FFT P95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 3/6 | 5/6 | 6/6 | 4/6 | 18/60 | 16/60 | 7/16 |
| Windows x64 | 2/6 | 2/6 | 1/6 | 4/6 | 33/60 | 32/60 | 9/16 |
| Linux x64 | 3/6 | 4/6 | 4/6 | 6/6 | 29/60 | 33/60 | 12/16 |
| Linux ARM64 | 5/6 | 5/6 | 3/6 | 6/6 | 18/60 | 21/60 | 5/16 |
| macOS Intel | 5/6 | 3/6 | 4/6 | 5/6 | 32/60 | 33/60 | 6/16 |
| macOS Apple Silicon | 4/6 | 2/6 | 4/6 | 6/6 | 22/60 | 22/60 | 7/16 |

Les 36 comparaisons du worker donnent 22 gains en médiane, 23 au P90, 21 au P95, 22 au P99 et 19 sur le maximum par série. Sur les 360 comparaisons directes, les comptes sont respectivement de 152, 161, 157, 182 et 175. Le P95 baisse dans 46 des 96 cas de FFT. Le profil instrumenté donne 31 gains sur 36 au P95, avec des sources et une fréquence de mesure différentes. Les écarts nuls après arrondi peuvent correspondre à de petites variations dans les séries brutes.

Les six cas du worker comptent chacun 1 000 mesures par version et par campagne, après 20 échauffements. Trois sources restent fixes, les trois autres changent réellement les lignes, les colonnes ou le signal à 997 points. Le profil instrumenté utilise 300 appels et modifie aussi les sources fixes. Dans les 60 cas directs, 16 concernent les FFT. Le chemin natif direct inclut les tubes, celui de WebAssembly appelle le module. Le portable a été mesuré sous Windows x64. La série historique à horizon variable est disponible pour les deux éditions Windows.

### Variation du P95 sur les cas suivis

| Édition | 3 lignes | 3 colonnes | FFT 997 | A et B | Axe 2 | FFT complexe 4 096 | Simulation variable |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | −2,2 % | −0,8 % | −1,5 % | +6,5 % | +3,5 % | −5,5 % | +14,5 % |
| Windows x64 | +15,7 % | +4,3 % | −0,6 % | −5,9 % | +0,1 % | −31,3 % | −2,1 % |
| Linux x64 | −1,9 % | −3,5 % | −1,7 % | +1,6 % | +1,9 % | +116,9 % | — |
| Linux ARM64 | −0,6 % | −3,3 % | −1,3 % | −0,6 % | −1,4 % | −39,3 % | — |
| macOS Intel | −1,7 % | +0,0 % | −4,1 % | +5,3 % | −8,6 % | +5,3 % | — |
| macOS Apple Silicon | −2,0 % | −2,8 % | +0,4 % | +0,6 % | +6,1 % | −8,3 % | — |

Sur Windows x64, les trois bandes se dégradent de 15,7 % au P95 alors que la médiane baisse de 0,9 %. Dans le profil des appels lents, le retour au processus appelant contribue le plus au surcroît mesuré sur ce cas. Le produit à deux opérandes variables gagne 5,9 % sur les mesures directes Windows et perd 6,5 % sur le portable. Le scénario à 32 lignes variables régresse de 31,9 % sur Linux x64 et de 30,1 % sur Linux ARM64. Le chemin incrémental reste plus rapide que le produit complet à 32 lignes sur les six éditions. À 24 lignes, le rapport atteint 1,067 sur Mac Intel. Ce seuil mérite une nouvelle mesure ciblée.

### Produits et FFT sur des entrées variables

| Édition | 24 lignes | 32 lignes | 48 lignes | Colonnes | A et B | FFT réelle | FFT complexe | Auto/complet 24 | Auto/complet 32 |
|---|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | −0,8 % | +2,0 % | −1,3 % | −3,0 % | +6,5 % | +2,6 % | −5,5 % | 0,4072 | 0,7127 |
| Windows x64 | −10,7 % | +2,1 % | −5,8 % | −3,6 % | −5,9 % | +41,3 % | −31,3 % | 0,8414 | 0,8042 |
| Linux x64 | −1,3 % | +31,9 % | +6,1 % | +0,6 % | +1,6 % | −52,3 % | +116,9 % | 0,4896 | 0,6805 |
| Linux ARM64 | +0,1 % | +30,1 % | +3,5 % | +2,7 % | −0,6 % | +73,8 % | −39,3 % | 0,5153 | 0,6872 |
| macOS Intel | −0,5 % | −3,6 % | −5,9 % | −0,9 % | +5,3 % | −22,3 % | +5,3 % | 1,067 | 0,854 |
| macOS Apple Silicon | −1,6 % | +2,3 % | +9,4 % | +1,1 % | +0,6 % | +9,6 % | −8,3 % | 0,642 | 0,7979 |

Les deux dernières colonnes divisent les P95 du chemin automatique par ceux du produit complet **dans la 0.59**. Une valeur inférieure à 1 favorise le chemin automatique. Les autres colonnes comparent les deux versions. Le [contrôle de 256 produits](calcul-059.md) sépare les 224 mises à jour incrémentales des 32 recalculs complets. Il vérifie aussi la conservation de 14 alias.

### Mémoire du processus Windows

Trois paires de processus natifs ont calculé 200 produits chacune. Les 600 trames de réponse des matrices coïncident octet par octet. Les nombres sont les médianes de trois relevés en Mio. La mémoire privée, le pic et les pages résidentes concernent le processus entier.

| Version | Mio | Initialisation | 1 | 5 | 50 | 100 | 200 |
|---|---|---|---|---|---|---|---|
| 0.58 | rss | 5,586 | 6,043 | 5,922 | 6,363 | 6,238 | 6,363 |
| 0.58 | private | 1,707 | 2,223 | 1,977 | 2,711 | 2,465 | 2,711 |
| 0.58 | peak | 5,766 | 6,809 | 6,809 | 7,121 | 7,121 | 7,121 |
| 0.59 | rss | 5,574 | 5,793 | 5,922 | 6,125 | 6,047 | 6,168 |
| 0.59 | private | 1,734 | 1,887 | 2,004 | 2,504 | 2,285 | 2,516 |
| 0.59 | peak | 5,758 | 6,707 | 6,863 | 6,945 | 6,945 | 6,945 |

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,68 → 45,64 | 77,65 → 77,72 | 47,64 → 50,57 |
| Windows x64 | 46,05 → 46,04 | 60,25 → 60,04 | 47,95 → 46,64 |ory

## FFT de 4 096 points

Les deux tableaux suivants comparent des stratégies internes à la 0.59 dans le même binaire Rust. Les mesures ne couvrent ni les tubes, ni la création des plans, ni le coût du worker. Les colonnes A puis B alternent dans l’ordre AB et BA sur des données communes, après 50 échauffements. Les six longueurs, les trois séries de 1 000 paires par hôte et les valeurs brutes figurent dans le rapport. Windows GNU local est distinct du binaire Windows de GitHub.

En réel, A sépare les étapes de préparation et B les fusionne. En complexe, A lit directement et B copie.

| Hôte | 4 096 | P50 en µs | Δ P50 | P95 en µs | Δ P95 | Δ P99 | Maxima en µs |
|---|---|---|---|---|---|---|---|
| win32-x64 | Réelle | 11,9 → 11,7 | −1,7 % | 12 → 11,9 | −0,8 % | −6,5 % | 54,4 → 46 |
| win32-x64 | Complexe | 10,6 → 12,9 | +12,2 % | 10,8 → 13,1 | +9,8 % | +6,1 % | 55,4 → 47,3 |
| linux-x64 | Réelle | 9,133 → 8,615 | −5,7 % | 9,375 → 8,848 | −1,0 % | +17,2 % | 24,21 → 27,3 |
| linux-x64 | Complexe | 8,628 → 9,14 | +8,2 % | 8,956 → 9,487 | +7,4 % | −3,2 % | 30,02 → 22,47 |
| linux-arm64 | Réelle | 20,62 → 19,85 | −3,8 % | 20,7 → 19,9 | −3,9 % | −3,5 % | 28,99 → 27,65 |
| linux-arm64 | Complexe | 27,8 → 29,73 | +6,9 % | 27,91 → 29,88 | +7,0 % | +6,4 % | 103,1 → 41,44 |
| darwin-x64 | Réelle | 16,82 → 16,55 | −1,6 % | 24,42 → 25,15 | +2,2 % | +2,2 % | 359 → 792,4 |
| darwin-x64 | Complexe | 16,02 → 16,37 | +5,0 % | 20,46 → 22,3 | +9,0 % | +7,6 % | 319,7 → 383,2 |
| darwin-arm64 | Réelle | 13,04 → 13,04 | +0,6 % | 39,71 → 39,79 | +0,2 % | −9,2 % | 143,1 → 147,8 |
| darwin-arm64 | Complexe | 14,88 → 17,58 | +18,0 % | 54,21 → 59,67 | +10,1 % | +5,0 % | 228,4 → 1561 |
| local | Réelle | 14,4 → 13,7 | −4,9 % | 15,7 → 14,7 | −6,4 % | −6,6 % | 220,2 → 132,6 |
| local | Complexe | 15,4 → 16,8 | +0,0 % | 19,6 → 20,8 | +4,7 % | +37,9 % | 195,1 → 184,6 |

En réel uniquement, A réserve une zone pour le plan et B réutilise la moitié de la sortie lorsque sa capacité le permet. Les deux sorties doivent être identiques bit à bit.

| Hôte | Réserve en octets | P50 en µs | Δ P50 | P95 en µs | Δ P95 | Δ P99 | Maxima en µs |
|---|---|---|---|---|---|---|---|
| win32-x64 | 32768 → 0 | 11,3 → 12 | +4,3 % | 11,7 → 12,1 | +3,6 % | +1,5 % | 100,7 → 55,7 |
| linux-x64 | 32768 → 0 | 8,618 → 8,935 | +3,7 % | 8,863 → 9,192 | +3,7 % | −10,5 % | 28,19 → 27,96 |
| linux-arm64 | 32768 → 0 | 19,86 → 19,77 | −0,4 % | 19,9 → 19,91 | +0,0 % | +0,4 % | 28,46 → 29,53 |
| darwin-x64 | 32768 → 0 | 16,9 → 17,21 | +1,9 % | 22,41 → 22,46 | +0,2 % | +13,5 % | 115,9 → 204 |
| darwin-arm64 | 32768 → 0 | 13,21 → 12,5 | −5,4 % | 39,38 → 39,38 | −0,0 % | +1,4 % | 95,75 → 91,88 |
| local | 32768 → 0 | 14 → 13,4 | −4,3 % | 15,5 → 15,4 | −1,3 % | −14,0 % | 284,7 → 279,9 |

La réutilisation de la demi-sortie économise 32 Kio de réserve à 4 096 points sur les cinq hôtes natifs. Elle coûte environ 0,4 µs au P95 sur les deux hôtes x64 Windows et Linux. En complexe, la copie supplémentaire est plus lente au P95 sur les cinq hôtes, ce qui conforte la lecture directe. La hausse de 116,9 % du P95 de la commande complexe Linux x64 recouvre trois variations de +160,7 %, −40,2 % et +116,9 %. Sa médiane de durée baisse de 5,0 %. Le chemin isolé ne suffit donc pas à expliquer les extrêmes de la commande complète. Sous Windows, le P95 de la commande complexe s’améliore de 31,3 % et celui de la commande réelle se dégrade de 41,3 %.

### Fréquence de lecture des résultats

Sur le poste Windows, une valeur du signal change à chaque appel. Le chronomètre mesure la commande, hors lecture explicite du spectre. Dans **all**, la trame complète est lue et comparée après chaque commande. Dans **last**, seule la dernière est demandée. Les dernières sorties doivent coïncider entre politiques. La dernière colonne compte les appels au-delà du P95 qui recouvrent une collecte mémoire de Node.

| Mode | Entrée et lecture | P50 en µs | P95 en µs | P99 en µs | Δ P95 par série (%) | GC |
|---|---|---|---|---|---|---|
| native | real-all | 145,8 → 135,9 | 282,8 → 282,7 | 371,3 → 430,1 | -4,319 / 9,69 / 2,162 | 9 → 15 |
| native | real-last | 122,7 → 121,7 | 266,1 → 251,8 | 367,4 → 328,4 | -5,378 / -3,124 / 1,534 | 12 → 8 |
| native | complex-all | 135,4 → 141,1 | 276,7 → 286,9 | 366,2 → 374,9 | 3,709 / 1,195 / 5,56 | 9 → 11 |
| native | complex-last | 118 → 125,4 | 248,2 → 247,1 | 356,1 → 345,9 | 3,463 / 13,4 / -2,74 | 11 → 6 |
| wasm | real-all | 45,3 → 43,8 | 101,5 → 106,3 | 181,4 → 203,1 | -1,676 / -6,791 / 4,654 | 2 → 1 |
| wasm | real-last | 39,3 → 36,95 | 62,8 → 60,31 | 106 → 116,1 | -0,1363 / 0,4951 / -3,973 | 2 → 0 |
| wasm | complex-all | 45,6 → 49,1 | 75,8 → 74,21 | 137,5 → 134,3 | 2,132 / 5,247 / -6,319 | 4 → 1 |
| wasm | complex-last | 42,7 → 45,7 | 70,83 → 68,4 | 143,8 → 137,7 | -2,243 / -3,438 / 0,9267 | 2 → 0 |

Sur la FFT complexe native avec lecture systématique, le P95 local augmente dans les trois séries. Avec la lecture finale seule, le signe varie. Le mode de récupération change les allocations et la cadence des commandes voisines, même si la lecture est hors chronomètre. Les recouvrements avec le ramasse-miettes n’expliquent qu’une partie des appels lents. Le protocole ne sépare pas les préemptions système du temps CPU du processus enfant.

### Cinq séries de contrôle sur un autre hôte

Les fluctuations des FFT et des workers ont motivé cinq séries supplémentaires distinctes sur Intel Core Ultra 7 258V. Ubuntu WSL2 utilise les mêmes exécutables Linux x64, vérifiés par empreinte, et Node 24.22.3 comme les trois campagnes Linux x64. La fréquence de lecture suit le protocole précédent. Les mesures Windows reprennent le banc des workers sur les deux VSIX de GitHub installables sur Windows, avec 1 000 commandes ordinaires et 300 instrumentées par scénario. Ces résultats ne sont pas inclus dans les scores des trois campagnes GitHub.

| Contrôle | Édition | Cas | P50 en µs | Δ P50 | P95 en µs | Δ P95 | Δ P99 | P95 en baisse |
|---|---|---|---|---|---|---|---|---|
| Ubuntu WSL2 | Linux x64 | Réelle · chaque sortie | 105,8 → 104,3 | −1,5 % | 291,6 → 327,6 | +3,4 % | +0,9 % | 1/5 |
| Ubuntu WSL2 | Linux x64 | Réelle · dernière sortie | 91,08 → 89,88 | −0,6 % | 290,9 → 287,3 | +1,8 % | +2,2 % | 1/5 |
| Ubuntu WSL2 | Linux x64 | Complexe · chaque sortie | 104 → 105,2 | +1,1 % | 255,7 → 239,6 | −2,8 % | −10,1 % | 3/5 |
| Ubuntu WSL2 | Linux x64 | Complexe · dernière sortie | 83,9 → 85,39 | +0,8 % | 248,2 → 254,4 | +0,4 % | −2,3 % | 2/5 |
| Windows worker | Windows x64 | Produit 256 × 256 | 38 → 38 | +0,0 % | 128 → 126 | −1,5 % | +10,2 % | 3/5 |
| Windows worker | Windows x64 | Puissance matricielle | 38 → 37 | −0,8 % | 123 → 109 | −9,5 % | −6,0 % | 3/5 |
| Windows worker | Windows x64 | SVD fixe | 42 → 43 | +0,0 % | 110 → 109 | −0,9 % | −1,8 % | 3/5 |
| Windows worker | Windows x64 | Produit à trois bandes variables | 659 → 644 | −2,3 % | 1109 → 1054 | −5,0 % | −5,7 % | 4/5 |
| Windows worker | Windows x64 | FFT complexe 997 | 186 → 181 | −6,6 % | 398,1 → 372 | −1,7 % | +5,1 % | 4/5 |
| Windows worker | Windows x64 | Trois colonnes variables à droite | 507,5 → 464 | −4,9 % | 841,1 → 801 | −3,8 % | −5,0 % | 4/5 |
| Windows worker | WebAssembly SIMD | Produit 256 × 256 | 27 → 27 | +0,0 % | 72 → 78,05 | +4,7 % | +12,5 % | 1/5 |
| Windows worker | WebAssembly SIMD | Puissance matricielle | 26 → 26 | +0,0 % | 74 → 66,05 | +1,9 % | −0,9 % | 2/5 |
| Windows worker | WebAssembly SIMD | SVD fixe | 29 → 29 | +0,0 % | 67,1 → 69,05 | +6,8 % | −3,0 % | 2/5 |
| Windows worker | WebAssembly SIMD | Produit à trois bandes variables | 214 → 210 | −0,9 % | 366 → 385,2 | +4,1 % | +7,7 % | 0/5 |
| Windows worker | WebAssembly SIMD | FFT complexe 997 | 128,5 → 127 | −1,6 % | 307 → 291,1 | −5,5 % | +0,5 % | 5/5 |
| Windows worker | WebAssembly SIMD | Trois colonnes variables à droite | 243,5 → 229,5 | −2,7 % | 412 → 405 | −0,0 % | −4,4 % | 3/5 |
| Windows instrumenté | Windows x64 | Produit 256 × 256 | 489,5 → 423,5 | −5,0 % | 732 → 651,3 | −3,4 % | −6,6 % | 4/5 |
| Windows instrumenté | Windows x64 | Puissance matricielle | 360 → 327 | −2,4 % | 774,2 → 675,5 | −7,6 % | −11,6 % | 4/5 |
| Windows instrumenté | Windows x64 | SVD fixe | 300 → 255 | −6,0 % | 491,1 → 477,1 | +1,2 % | +8,3 % | 2/5 |
| Windows instrumenté | Windows x64 | Produit à trois bandes variables | 814 → 772 | −5,2 % | 1092 → 1074 | −2,9 % | +3,7 % | 3/5 |
| Windows instrumenté | Windows x64 | FFT complexe 997 | 282 → 257 | −11,7 % | 491,1 → 458,2 | −2,8 % | −4,2 % | 4/5 |
| Windows instrumenté | Windows x64 | Trois colonnes variables à droite | 674,5 → 628 | −4,4 % | 897 → 860,2 | −4,0 % | −3,2 % | 4/5 |
| Windows instrumenté | WebAssembly SIMD | Produit 256 × 256 | 297,5 → 299 | +0,0 % | 497,3 → 486 | −2,3 % | −0,0 % | 3/5 |
| Windows instrumenté | WebAssembly SIMD | Puissance matricielle | 100 → 94,5 | −2,6 % | 308,4 → 304 | +4,0 % | +8,5 % | 2/5 |
| Windows instrumenté | WebAssembly SIMD | SVD fixe | 75,5 → 74,5 | +0,7 % | 292 → 275,1 | −8,4 % | +18,0 % | 3/5 |
| Windows instrumenté | WebAssembly SIMD | Produit à trois bandes variables | 234 → 230 | −1,7 % | 385,2 → 397,2 | −6,2 % | −7,6 % | 4/5 |
| Windows instrumenté | WebAssembly SIMD | FFT complexe 997 | 197,5 → 196,5 | −3,4 % | 401,4 → 385,1 | −5,5 % | +6,4 % | 4/5 |
| Windows instrumenté | WebAssembly SIMD | Trois colonnes variables à droite | 336,5 → 331 | −1,8 % | 522,2 → 488,5 | −4,0 % | −7,7 % | 4/5 |

Les valeurs extrêmes sur Linux x64 ne se reproduisent pas à l’identique sur WSL2. En complexe avec lecture à chaque passage, le P95 local évolue de +7,9 %, −13,4 %, +9,1 %, −6,7 % et −2,8 %. Le banc GitHub mesure moins d’appels, avec un autre processeur, un autre noyau et une charge différente. Ces essais excluent une conclusion uniforme sur la FFT complexe.

Sur les trois bandes variables, le P95 natif Windows est meilleur dans quatre contrôles locaux sur cinq, alors qu’il augmente sur GitHub. Le portable régresse dans les cinq contrôles locaux sur ce cas. À l’inverse, la FFT de 997 points y progresse dans les cinq séries. La variabilité du réveil du worker et des appels par tubes fait partie du temps perçu. Elle ne suffit pas à identifier une cause unique.

## VS Code, affichage et figures sur Windows

Les sept séries par version et par mode utilisent 28 profils distincts, avec ordre des versions alterné. Après activation de l’extension et cinq échauffements, chaque série mesure 31 commandes avec et sans affichage. Les 1 000 appels du worker isolé et du parcours chartSource par campagne sont des témoins. Le produit 128 × 128 identique est éligible au rejeu. Les lignes marquées 0.55 utilisent les VSIX de cette version comme point de départ. Elles ne couvrent pas les autres plateformes.

| Édition | Étape | Cas | Unité | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | commande | Produit sans affichage | ms | 0,3946 → 0,4666 | +25,4 % | 0,7927 → 0,8095 | +56,6 % | +67,4 % | 9,471 → 29,04 |
| WebAssembly SIMD | commande | Produit avec disp | ms | 5,395 → 0,4184 | −92,2 % | 15,38 → 0,8603 | −81,4 % | −88,8 % | 229,4 → 43,13 |
| Windows x64 | commande | Produit sans affichage | ms | 0,3949 → 0,4298 | −4,0 % | 0,9557 → 0,7982 | −23,4 % | −59,2 % | 16,11 → 26,56 |
| Windows x64 | commande | Produit avec disp | ms | 1,22 → 0,5277 | −58,5 % | 3,161 → 1,65 | −58,6 % | −71,9 % | 136,4 → 28,01 |
| WebAssembly SIMD | worker seul | Produit sans affichage | µs | 40,4 → 40,8 | +0,2 % | 111 → 132,1 | +3,2 % | +11,4 % | 2,293e+04 → 3390 |
| WebAssembly SIMD | worker seul | Produit avec disp | µs | 142,9 → 139,6 | +0,4 % | 369,8 → 344,2 | −5,5 % | −3,5 % | 3450 → 2317 |
| Windows x64 | worker seul | Produit sans affichage | µs | 41,2 → 41,05 | −1,0 % | 142,8 → 136,2 | −4,6 % | −14,0 % | 8272 → 6323 |
| Windows x64 | worker seul | Produit avec disp | µs | 207,3 → 209,6 | +0,9 % | 483 → 460,4 | +3,7 % | +10,2 % | 4720 → 5860 |
| WebAssembly SIMD | chartSource | Produit sans affichage | µs | 119,6 → 122,2 | +0,2 % | 319,2 → 304,5 | −4,6 % | +15,1 % | 6212 → 8619 |
| WebAssembly SIMD | chartSource | Produit avec disp | µs | 119,3 → 120,1 | −0,4 % | 311,3 → 363,7 | +0,7 % | +3,1 % | 2564 → 3792 |
| Windows x64 | chartSource | Produit sans affichage | µs | 193,2 → 196,3 | +1,6 % | 433,3 → 405,1 | +3,4 % | +10,7 % | 1,088e+04 → 1,055e+04 |
| Windows x64 | chartSource | Produit avec disp | µs | 198,8 → 202,7 | +2,0 % | 593,7 → 639,1 | +3,0 % | −1,4 % | 1,336e+04 → 1,215e+04 |
| WebAssembly SIMD | rendu | Courbe · deux rafraîchissements | ms | 13,9 → 13,9 | +0,0 % | 15,05 → 15,6 | +5,4 % | +8,6 % | 16,6 → 21,2 |
| WebAssembly SIMD | rendu | Trajectoire 3D · deux rafraîchissements | ms | 27 → 26,7 | −1,5 % | 30,1 → 28,85 | −1,9 % | −5,3 % | 38,3 → 43,3 |
| WebAssembly SIMD | rendu | Composition · deux rafraîchissements | ms | 13,8 → 13,8 | +0,0 % | 16,2 → 17,2 | −1,8 % | −0,9 % | 20,5 → 20,2 |
| WebAssembly SIMD | rendu | Surface · deux rafraîchissements | ms | 13,8 → 13,8 | −0,0 % | 19,85 → 19,3 | +2,3 % | +0,4 % | 21 → 20,8 |
| Windows x64 | rendu | Courbe · deux rafraîchissements | ms | 13,8 → 13,9 | +0,7 % | 15,25 → 15,3 | −4,7 % | −0,9 % | 21 → 20,9 |
| Windows x64 | rendu | Trajectoire 3D · deux rafraîchissements | ms | 26,7 → 27,2 | +1,9 % | 29,45 → 30 | +4,0 % | +6,7 % | 34,9 → 44,4 |
| Windows x64 | rendu | Composition · deux rafraîchissements | ms | 13,8 → 13,8 | +0,0 % | 15,85 → 15,8 | −5,4 % | +2,9 % | 18,9 → 20,7 |
| Windows x64 | rendu | Surface · deux rafraîchissements | ms | 13,9 → 13,9 | +0,0 % | 19,85 → 19,35 | −4,5 % | −4,6 % | 21,2 → 20,6 |
| Windows x64 | Windows 0.55 → 0.59 · worker seul | Produit sans affichage | µs | 168,6 → 44,4 | −73,9 % | 407,7 → 143,3 | −66,1 % | −55,3 % | 2875 → 1539 |
| Windows x64 | Windows 0.55 → 0.59 · worker seul | Produit avec disp | µs | 216,8 → 224,3 | +1,3 % | 596,5 → 576,7 | +2,9 % | +12,9 % | 7301 → 5527 |
| WebAssembly SIMD | Windows 0.55 → 0.59 · worker seul | Produit sans affichage | µs | 146,8 → 54,25 | −58,6 % | 845,9 → 306,8 | −56,7 % | −35,5 % | 4135 → 5392 |
| WebAssembly SIMD | Windows 0.55 → 0.59 · worker seul | Produit avec disp | µs | 121,6 → 122 | +0,4 % | 422,8 → 387,8 | +10,7 % | +52,0 % | 4953 → 1,498e+04 |
| Windows x64 | Windows 0.55 → 0.59 · chartSource | Produit sans affichage | µs | 193,7 → 195,7 | −0,7 % | 709,4 → 637,1 | −7,5 % | −17,4 % | 5781 → 5643 |
| Windows x64 | Windows 0.55 → 0.59 · chartSource | Produit avec disp | µs | 198,2 → 202,6 | +1,6 % | 475,3 → 484,8 | +1,9 % | +11,4 % | 3324 → 3817 |
| WebAssembly SIMD | Windows 0.55 → 0.59 · chartSource | Produit sans affichage | µs | 110,5 → 110,8 | −1,3 % | 350,4 → 318,9 | −6,3 % | +12,2 % | 3805 → 5306 |
| WebAssembly SIMD | Windows 0.55 → 0.59 · chartSource | Produit avec disp | µs | 111 → 112,4 | −0,2 % | 310,5 → 308,9 | +5,0 % | −1,4 % | 2931 → 7599 |

Avec affichage, le P95 baisse dans cinq des sept paires natives et les sept paires portables. La 0.59 peut rejouer la réponse d’une section autonome avec un affichage terminal simple. Le travail évité ne s’applique pas à une entrée variable. Sans affichage, la dispersion est forte et le P95 relatif médian du portable augmente. Les variations individuelles atteignent plusieurs centaines de pour cent autour de durées souvent inférieures à une milliseconde. Éviter d’extrapoler ces mesures à une charge continue.

### Texte et variables

| Mode | Version | Lignes | Affichages | Écritures | Afficher | Écrire | Variables |
|---|---|---|---|---|---|---|---|
| native | 0.58 | 200 | 3 | 23 | 0,143 | 0,729 | 2,505 |
| native | 0.59 | 200 | 3 | 2 | 0,3045 | 0,1155 | 2,805 |
| wasm | 0.58 | 200 | 2 | 24 | 0,1335 | 0,766 | 2,219 |
| wasm | 0.59 | 200 | 2 | 2 | 0,1195 | 0,2885 | 2,184 |

Les trois dernières colonnes donnent les microsecondes cumulées divisées par 200 commandes. Quatre copies instrumentées séparément contrôlent les appels au canal de sortie et au panneau des variables. Le décompte des lignes vérifie le passage à l’API. Il ne prouve ni le délai jusqu’à l’affichage du dernier caractère, ni la lecture par une technologie d’assistance. Le panneau peut regrouper ses rafraîchissements sur 24 ms.

### Affichage scientifique

Le [test de rendu](../extension/test/render.cjs) charge le script de visualisation des VSIX dans Edge depuis un hôte de test commun. Les mesures couvrent le traitement synchrone et deux rafraîchissements à 1 300 × 820, après cinq passages. Le tableau présente le second indicateur. Deux cycles de changement et de retour au cadrage initial ont reproduit les pixels des scènes testées, sur Intel Arc 140V et SwiftShader, chacun comparé à sa propre référence.

Le premier contenu visible des trois démonstrations hors ligne a été mesuré dans Edge 159 à 1 440 × 900. Sur onze chargements par page, premier inclus, la médiane vaut 152 ms pour la galerie 3D, 52 ms pour les courbes et 56 ms pour le Scope. Cet indicateur peut précéder la fin du tracé. Il exclut l’activation de VS Code et le calcul des données. Dans l’arbre d’accessibilité d’Edge, les 57, 15 et 12 commandes des types contrôlés possèdent toutes un nom. Les tests incluent navigation au clavier et écrans étroits de 320 et 390 px. Un essai humain avec lecteur d’écran reste à faire.

Dans l’exemple du Scope, RK4 et TR-BDF2 partagent 51 instants sur cinq secondes. Le maximum de l’écart absolu affiché est de 0,0006132337354. Il mesure le désaccord des solveurs sur cette grille. Il ne désigne pas le plus exact.

## Références MATLAB, Simulink et Simscape

[MATLAB R2025b Update 7 sur Linux x64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51082092257) a servi de référence. Sur les 16 scripts historiques, Rust seul obtient une médiane et un P95 inférieurs dans 16 cas. En automatique les comptes sont 14 et 13, en natif 15 et 13, en portable 14 et 7. Chaque cellule donne la médiane et le P95 en millisecondes sur 31 mesures. Les campagnes des versions antérieures n’ont pas le même hôte garanti.

| Script | MATLAB | Rust | Auto | Natif | WASM |
|---|---|---|---|---|---|
| matrix | 0,511 / 0,5615 | 0,02303 / 0,0246 | 0,04389 / 0,0714 | 0,03639 / 0,08603 | 0,03899 / 0,05946 |
| large | 2,346 / 2,392 | 0,08099 / 0,09409 | 0,04778 / 0,05933 | 0,03582 / 0,04831 | 0,03416 / 0,05703 |
| power | 0,145 / 0,1575 | 0,007972 / 0,008227 | 0,04725 / 0,07486 | 0,03911 / 0,05731 | 0,03308 / 0,04819 |
| fourier | 0,241 / 0,2555 | 0,05193 / 0,05953 | 0,2586 / 0,3929 | 0,237 / 0,3642 | 0,2786 / 0,5293 |
| filtering | 0,526 / 0,545 | 0,1393 / 0,1553 | 0,4377 / 0,5539 | 0,4477 / 0,5859 | 0,3487 / 0,706 |
| singular | 0,123 / 0,1535 | 0,003595 / 0,003776 | 0,03419 / 0,06196 | 0,03983 / 0,07011 | 0,03791 / 0,05846 |
| response | 1,347 / 1,435 | 0,05922 / 0,06425 | 0,1885 / 0,3482 | 0,2121 / 0,324 | 0,1422 / 0,2065 |
| simulation | 62,43 / 65,51 | 0,02301 / 0,02344 | 0,1989 / 0,4128 | 0,1625 / 0,3641 | 0,1195 / 0,1904 |
| drift | 0,933 / 1,046 | 0,05497 / 0,06273 | 0,2158 / 0,3404 | 0,2022 / 0,3363 | 0,2526 / 0,3744 |
| sweep | 0,648 / 0,6675 | 0,08312 / 0,09162 | 0,2415 / 0,4231 | 0,2656 / 0,425 | 0,3577 / 0,8402 |
| solve | 0,454 / 0,4895 | 0,01489 / 0,01506 | 0,1666 / 0,4883 | 0,1678 / 0,3218 | 0,175 / 0,8006 |
| vector | 0,062 / 0,0765 | 0,01132 / 0,01171 | 0,1611 / 0,5163 | 0,1575 / 0,4244 | 0,1468 / 1,04 |
| changing | 0,682 / 0,7 | 0,09669 / 0,1066 | 0,234 / 0,4224 | 0,2518 / 0,3632 | 0,5533 / 0,8517 |
| primefft | 0,452 / 0,4715 | 0,02793 / 0,02819 | 0,1556 / 0,3043 | 0,1769 / 0,2952 | 0,2076 / 2,329 |
| varysvd | 0,471 / 0,4915 | 0,09025 / 0,09568 | 0,2711 / 0,4904 | 0,2587 / 0,3943 | 0,3437 / 0,8075 |
| rankpair | 0,63 / 0,668 | 0,09101 / 0,09836 | 0,2475 / 0,3851 | 0,2634 / 0,4226 | 0,4442 / 0,8398 |

- Les quatre modes Linux puis les trois modes Windows respectent les tolérances sur **412 cas et 95 978 valeurs par mode**. L’écart absolu maximal est de 5,335 × 10⁻¹⁰. Les cinq modules WebAssembly embarqués dans les VSIX natifs ont aussi été forcés sous Windows. Cela vérifie le repli et laisse le contrôle des exécutables étrangers à leurs machines respectives.
- Les contrôles complémentaires couvrent 149 800 éléments par moteur, 395 480 valeurs par mode du banc indépendant et 45 cas de relais. Les [22 tableaux de simulation](simulation-059.md) apportent 20 011 valeurs par mode. Ces volumes sont présentés séparément pour éviter de les compter comme autant de cas indépendants.
- Le contrôle inclut un modèle SLX et des références numériques, dont des systèmes à trois horloges. Les réseaux thermiques disposent aussi d’une vérification analytique. La comparaison MATLAB des deux masses utilise la même discrétisation. Elle ne démontre pas l’exécution des réseaux dans Simscape.
- MATLAB a relu [huit exports de matrices creuses](donnees-059.md), dont 0 × 0, 0 × 3, 4 × 0 et une matrice sans coefficient stocké d’un milliard de lignes. La navigation dans neuf sources externes teste la résolution statique. Elle ne valide pas l’exécution de Chebfun ou de Robotics Toolbox.

## Durées des workers

### P95 des étapes en microsecondes

| Scénario | Envoi | File | Préparation | Rust | Tubes | Décodage | Retour |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · columns055 | 55 → 50,05 | — | 9 → 9 | 163,2 → 164,2 | — | 18 → 17 | 76,05 → 78,2 |
| WebAssembly SIMD · bands | 54,1 → 49 | — | 9 → 9 | 252,5 → 247 | — | 17,05 → 18 | 72,05 → 74,05 |
| WebAssembly SIMD · primefft | 57,1 → 55,2 | — | 9 → 10 | 157,3 → 152,1 | — | 19 → 18 | 77,15 → 74,15 |
| Windows x64 · columns055 | 60,05 → 53 | 4 → 3 | 11 → 12 | 286 → 325 | 140,1 → 141,1 | 12 → 11 | 65,05 → 61,05 |
| Windows x64 · bands | 66 → 64,05 | 4 → 3 | 16,05 → 23,1 | 485 → 479,2 | 141,1 → 140,2 | 14 → 12 | 74,05 → 77,05 |
| Windows x64 · primefft | 56,05 → 59,05 | 3 → 3 | 13 → 14 | 74,1 → 79 | 123,2 → 130,1 | 12 → 11 | 67 → 60 |
| Linux x64 · columns055 | 31,05 → 28,05 | 2 → 2 | 11 → 11 | 158,1 → 157 | 81 → 78 | 9 → 9 | 43 → 41 |
| Linux x64 · bands | 38 → 33 | 2 → 2 | 11 → 10,05 | 99,05 → 102 | 79 → 77,05 | 9 → 9 | 43,05 → 37,05 |
| Linux x64 · primefft | 29 → 29,05 | 2 → 2 | 10,05 → 10 | 58,05 → 56 | 72 → 67,05 | 8 → 8 | 33 → 35,05 |
| Linux ARM64 · columns055 | 61 → 58,05 | 4 → 3 | 16 → 14 | 175,1 → 177,1 | 136,1 → 125,3 | 13 → 13 | 84,05 → 81 |
| Linux ARM64 · bands | 72,15 → 66 | 4 → 4 | 17 → 17,05 | 141,1 → 138 | 138,1 → 133,1 | 16 → 14 | 84,05 → 85,05 |
| Linux ARM64 · primefft | 61,05 → 58 | 4 → 3 | 15 → 15 | 89,05 → 91 | 125,2 → 125,2 | 13 → 13 | 71,1 → 75 |
| macOS Intel · columns055 | 339,2 → 280 | 13 → 12 | 71,3 → 46,1 | 378,4 → 408,2 | 565,5 → 561,3 | 55 → 48,1 | 303,6 → 319,3 |
| macOS Intel · bands | 295,4 → 310,3 | 16 → 14,1 | 59,05 → 57,1 | 536,4 → 551,1 | 587 → 521,2 | 62 → 62 | 325,3 → 367,1 |
| macOS Intel · primefft | 185 → 160 | 9 → 8 | 29 → 25,05 | 181,1 → 170,2 | 303,1 → 276,2 | 25 → 25 | 188,3 → 192,1 |
| macOS Apple Silicon · columns055 | 48,1 → 55,1 | 8,05 → 7 | 19,1 → 24 | 209,2 → 206,1 | 149,3 → 168,1 | 19 → 25 | 90,1 → 87,25 |
| macOS Apple Silicon · bands | 71,1 → 65 | 9 → 9 | 25 → 26 | 266 → 260,1 | 176,2 → 167,2 | 26 → 24,05 | 98 → 90,05 |
| macOS Apple Silicon · primefft | 63,05 → 61,05 | 9,05 → 7 | 21,05 → 21 | 155,1 → 164,1 | 136,2 → 139,1 | 19,05 → 21 | 80,1 → 86 |

Les quantiles de chaque étape sont calculés séparément. Leur somme ne représente pas le P95 total.

### Où se concentrent les attentes lors des appels les plus longs ?

Le [profil instrumenté](../test/perf/tails056.cjs) conserve l’ordre des appels et de leurs étapes. Pour chaque série de 300 appels, on trie les durées totales et on compare les 15 appels les plus lents aux 150 appels centraux. On conserve les mêmes indices pour toutes les étapes de cette série. L’écart indiqué est la différence des moyennes des deux groupes, en µs, moyennée sur les trois campagnes. Le contrôle de la somme des étapes accepte 4 µs d’arrondi par appel. Chaque version a son propre classement.

| Édition | Cas | Surcroît 0.58 | Première contribution | Surcroît 0.59 | Première contribution |
|---|---|---:|---|---:|---|
| WebAssembly SIMD | bands | 631,6 | Calcul Rust (+370,2) | 337,6 | Calcul Rust (+141,6) |
| WebAssembly SIMD | columns055 | 364,7 | Calcul Rust (+199,9) | 417,3 | Envoi (+220,7) |
| WebAssembly SIMD | primefft | 949,3 | Retour (+534,2) | 1794,5 | Calcul Rust (+760,4) |
| Windows x64 | bands | 394,9 | Calcul Rust (+136,1) | 468,7 | Retour (+243,9) |
| Windows x64 | columns055 | 281,5 | Retour (+84,7) | 334,8 | Retour (+152,0) |
| Windows x64 | primefft | 209,3 | Tubes et attente (+74,5) | 176,8 | Tubes et attente (+98,2) |
| Linux x64 | bands | 372,9 | Tubes et attente (+154,6) | 240,5 | Tubes et attente (+79,1) |
| Linux x64 | columns055 | 208,1 | Retour (+76,8) | 205,3 | Envoi (+82,6) |
| Linux x64 | primefft | 182,4 | Retour (+64,9) | 132,7 | Tubes et attente (+55,5) |
| Linux ARM64 | bands | 189,4 | Retour (+62,7) | 163,9 | Tubes et attente (+55,0) |
| Linux ARM64 | columns055 | 164,4 | Tubes et attente (+58,4) | 165,9 | Retour (+80,3) |
| Linux ARM64 | primefft | 199,3 | Tubes et attente (+69,7) | 265,6 | Retour (+151,0) |
| macOS Intel | bands | 1773,3 | Tubes et attente (+670,4) | 1757,2 | Tubes et attente (+617,2) |
| macOS Intel | columns055 | 2483,9 | Tubes et attente (+1133,6) | 1720,6 | Tubes et attente (+682,1) |
| macOS Intel | primefft | 718,2 | Tubes et attente (+245,7) | 792,7 | Tubes et attente (+466,3) |
| macOS Apple Silicon | bands | 670,3 | Tubes et attente (+308,2) | 486,3 | Tubes et attente (+205,7) |
| macOS Apple Silicon | columns055 | 483,9 | Tubes et attente (+184,4) | 417,4 | Tubes et attente (+143,3) |
| macOS Apple Silicon | primefft | 561,4 | Tubes et attente (+359,4) | 413,7 | Calcul Rust (+135,0) |

Une contribution élevée peut correspondre à un seul appel très long. Le temps attribué aux tubes inclut les attentes autour du processus natif. Une interruption système peut affecter toute étape, y compris le calcul. Ces montants ne sont donc pas une estimation du temps CPU ni une explication causale de la variation du P95 entre versions.

### Mémoire de Node et démarrage à froid

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,68 → 45,64 | 77,65 → 77,72 | 47,64 → 50,57 |
| Windows x64 | 46,05 → 46,04 | 60,25 → 60,04 | 47,95 → 46,64 |

### Latences par scénario du worker

| Worker en µs | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 58 → 58 | +0,0 % | 96 → 95,05 | +2,6 % | −3,0 % | 3017 → 3537 |
| WebAssembly SIMD · Puissance matricielle | 56 → 56 | +0,0 % | 82,05 → 82 | −0,1 % | −0,8 % | 628 → 670 |
| WebAssembly SIMD · SVD fixe | 55 → 55 | +0,0 % | 87,05 → 75,05 | −4,4 % | −9,5 % | 703 → 681 |
| WebAssembly SIMD · Produit à trois bandes variables | 240 → 236 | −1,3 % | 358 → 346 | −2,2 % | −2,2 % | 6992 → 5073 |
| WebAssembly SIMD · FFT complexe 997 | 160 → 158 | −0,9 % | 259 → 255 | −1,5 % | −2,6 % | 9409 → 9301 |
| WebAssembly SIMD · Trois colonnes variables à droite | 176 → 173 | −1,1 % | 268 → 261 | −0,8 % | −2,3 % | 7091 → 5048 |
| Windows x64 · Produit 256 × 256 | 62 → 62 | +0,0 % | 90,05 → 90,05 | +0,0 % | +6,1 % | 3688 → 3284 |
| Windows x64 · Puissance matricielle | 59 → 59 | +0,0 % | 87 → 86 | −1,1 % | −9,0 % | 1951 → 665 |
| Windows x64 · SVD fixe | 63 → 63 | +0,0 % | 90 → 92 | +2,2 % | +1,3 % | 711 → 781 |
| Windows x64 · Produit à trois bandes variables | 443 → 436 | −0,9 % | 598 → 657 | +15,7 % | +14,5 % | 3682 → 5342 |
| Windows x64 · FFT complexe 997 | 213 → 207 | −2,8 % | 277 → 269 | −0,6 % | +2,7 % | 1847 → 1201 |
| Windows x64 · Trois colonnes variables à droite | 447 → 448 | +0,8 % | 585 → 590,1 | +4,3 % | +1,4 % | 6141 → 7256 |
| Linux x64 · Produit 256 × 256 | 24 → 29 | +4,2 % | 43 → 45 | +4,7 % | +10,9 % | 1729 → 1662 |
| Linux x64 · Puissance matricielle | 30 → 30 | +0,0 % | 46 → 38,1 | −7,3 % | −2,6 % | 723 → 504 |
| Linux x64 · SVD fixe | 31 → 31 | +4,0 % | 41 → 43 | +5,0 % | −6,1 % | 1566 → 543 |
| Linux x64 · Produit à trois bandes variables | 262,5 → 252 | −2,4 % | 351,1 → 321 | −1,9 % | +1,8 % | 4674 → 3010 |
| Linux x64 · FFT complexe 997 | 107 → 103 | −1,1 % | 156 → 148 | −1,7 % | −3,2 % | 1934 → 441 |
| Linux x64 · Trois colonnes variables à droite | 191 → 182 | −3,1 % | 264 → 236 | −3,5 % | −7,0 % | 2565 → 8055 |
| Linux ARM64 · Produit 256 × 256 | 56 → 55 | −1,8 % | 74 → 76 | +2,6 % | +6,7 % | 2131 → 2141 |
| Linux ARM64 · Puissance matricielle | 55 → 54 | +0,0 % | 70 → 67 | −4,3 % | −14,5 % | 883 → 635 |
| Linux ARM64 · SVD fixe | 54 → 53 | −1,8 % | 65 → 64 | −0,1 % | +13,2 % | 700 → 718 |
| Linux ARM64 · Produit à trois bandes variables | 403 → 387 | −3,2 % | 482 → 477 | −0,6 % | +0,4 % | 1295 → 2772 |
| Linux ARM64 · FFT complexe 997 | 255 → 247 | −2,8 % | 313 → 303 | −1,3 % | −5,0 % | 3006 → 1250 |
| Linux ARM64 · Trois colonnes variables à droite | 336,5 → 321 | −3,0 % | 416,1 → 402 | −3,3 % | −7,2 % | 6447 → 4386 |
| macOS Intel · Produit 256 × 256 | 236 → 238 | +0,8 % | 401,1 → 440,1 | +2,0 % | +4,8 % | 1,944e+04 → 3,744e+04 |
| macOS Intel · Puissance matricielle | 195 → 192 | −0,5 % | 299 → 301 | +0,7 % | +1,3 % | 5095 → 3042 |
| macOS Intel · SVD fixe | 195 → 195 | −0,1 % | 330,2 → 319,1 | −3,3 % | −5,4 % | 1,203e+04 → 1,344e+04 |
| macOS Intel · Produit à trois bandes variables | 828 → 800,5 | −3,3 % | 1192 → 1190 | −1,7 % | −3,1 % | 1,787e+04 → 1,375e+04 |
| macOS Intel · FFT complexe 997 | 653 → 621 | −4,7 % | 875,2 → 861,7 | −4,1 % | −7,9 % | 4967 → 1,807e+04 |
| macOS Intel · Trois colonnes variables à droite | 887 → 861 | −2,8 % | 2583 → 2656 | +0,0 % | −2,6 % | 8552 → 1,799e+04 |
| macOS Apple Silicon · Produit 256 × 256 | 23 → 24 | +6,7 % | 107 → 111 | +3,7 % | −6,2 % | 2790 → 2969 |
| macOS Apple Silicon · Puissance matricielle | 18 → 17 | −1,2 % | 79 → 74 | +1,5 % | −8,9 % | 2192 → 2064 |
| macOS Apple Silicon · SVD fixe | 25 → 25 | +0,0 % | 94,05 → 96 | +2,1 % | −1,0 % | 1279 → 1654 |
| macOS Apple Silicon · Produit à trois bandes variables | 213 → 199,5 | −4,1 % | 452,1 → 443 | −2,0 % | +0,4 % | 1534 → 1922 |
| macOS Apple Silicon · FFT complexe 997 | 134 → 130 | −0,8 % | 352 → 354,1 | +0,4 % | +2,8 % | 3082 → 2237 |
| macOS Apple Silicon · Trois colonnes variables à droite | 174,5 → 170 | −2,0 % | 476,1 → 486 | −2,8 % | −2,6 % | 1,207e+04 → 2120 |

## Reproduction et contrôle des paquets

[Code 3b74a47](https://github.com/MariusYvard/matlab-free-vscode/commit/3b74a472fe8b77e7cf04e05c89f146c740c55b50) · [Compilation 0.58](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51058689844) · [Compilation 0.59](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51082092226) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51087411258) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51087432206) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51087454296)

Utiliser le workflow [native-pairs](../.github/workflows/native-pairs.yml) avec la compilation 51058689844 comme référence et 51082092226 comme candidate. La compilation et les campagnes 1, 2 et 3 ont abouti respectivement aux tentatives 2, 2, 6 et 3. GitHub a signalé un manque de capacité Apple Silicon avant exécution. Seules les tâches concernées ont été relancées. La récupération locale des derniers journaux a aussi été reprise après une erreur mémoire du client GitHub. Les 39 archives ont été vérifiées, sans remplacer de mesure terminée.

Les 372 tests Rust réussissent sous Windows GNU et en intégration continue. Chaque édition native réussit 198 tests Node. Le portable en réussit 195 et ignore les trois cas propres au natif. Les contrôles incluent le formatage, Clippy, TypeScript, les 36 identifiants de protocole et le graphe des imports. Chaque archive GitHub téléchargée est contrôlée par son empreinte. Les fichiers installés dans les profils de recette sont comparés aux fichiers des VSIX. Les compilations locales et GitHub diffèrent sur le module WASM, l’exécutable natif Windows et certaines fins de ligne. Aucune identité binaire entre compilations n’est revendiquée. Le contrôle complémentaire des empreintes des moteurs relie directement les mesures des six cibles aux VSIX d’origine.

Dix-neuf scénarios en profils VS Code distincts ont vérifié l’installation, les commandes, les points d’arrêt, les changements de valeurs, la reprise, l’arrêt, le renommage, les classes, le lecteur MAT et l’explorateur de tests. Les deux modes réussissent 24/24 dans ce dernier. Un avertissement DisposableStore apparaît à la fermeture du profil de renommage. Quatre témoins sur cinq sans extension présentent une erreur MessagePortProtocolServer à la fermeture. Ces messages concernent l’hôte VS Code. Le témoin n’établit pas l’origine du premier avertissement.

Deux profils ont exécuté les trois exemples graphiques dans les panneaux réels de VS Code. Le curseur X, le repère XYZ et le rappel de caméra fonctionnent dans les deux modes. Dans les deux profils, le Scope restitue le même maximum que la démonstration puis refuse la superposition lorsqu’on passe de 0,1 à 0,05 seconde.

Deux erreurs de protocole de test ont été corrigées. Le premier lancement natif local attendait WebAssembly. Le premier passage de navigation dans les deux profils attendait la version 0.58.0. Les contrôles corrigés ont réussi sans modifier les paquets. Les tests de navigation ont utilisé deux nouveaux profils.

Les empreintes correspondent aux VSIX de GitHub Actions. Le rapport et les fichiers de mesures sont produits après leur compilation. Les workflows de contrôle ne publient pas la 0.59 sur le Marketplace.

| VSIX | SHA-256 |
|---|---:|
| matlab-free-vscode-0.59.0.vsix | b61a369d6fafe73c69988a9c03e15c0dac38fcfcd1edc7654d0e5a12ed097fc7 |
| matlab-free-vscode-darwin-arm64-0.59.0.vsix | 1fc473f42ae10341a508d91c823c738bfd0cbb2788d7f6788340983eff7362c1 |
| matlab-free-vscode-darwin-x64-0.59.0.vsix | 5b6274080b0cbe8c50124c185d4b66dd5b719db26013937cf9fe9b6ca8cdce95 |
| matlab-free-vscode-linux-arm64-0.59.0.vsix | 0dba6b2d59244bed134a4221820035158aac40066343c77160b4ef3b31a41c1b |
| matlab-free-vscode-linux-x64-0.59.0.vsix | dfb765d979689576b0300939f9e7c6c4a191da3785a2976f7d08b89bea9ce9c5 |
| matlab-free-vscode-win32-x64-0.59.0.vsix | 142e7e228ae97917dd30daafeac35900f8c88b2c24e4786f87b8cfd53e8073a8 |

## Six priorités proposées pour la 0.60

1. **Figures et Scope.** Ajouter une vue de l’écart seul, un axe de temps commun à plusieurs panneaux et une commande pour exporter les mesures avec leurs unités. Tester la lecture des valeurs sous NVDA.
2. **FFT.** Relier chaque appel à 4 096 points aux temps de calcul, écritures et réveils du processus natif sous Linux et Windows. Comparer les coûts de la réserve mémoire selon la taille de trame.
3. **Produits.** Rejouer les seuils de 24 et 32 lignes sur Mac Intel et Linux. Mesurer la mémoire et le coût de recalcul sur des suites alternant modifications groupées et dispersées.
4. **VS Code et workers.** Suivre le texte jusqu’au dernier caractère affiché, les files d’attente et le P99 du portable, y compris sans affichage. Reproduire les avertissements de fermeture dans des profils témoins.
5. **Données et classes.** Conserver la structure creuse dans un produit matrice-vecteur, confronter le résultat à MATLAB et étendre les tests de navigation à des projets multi-dossiers.
6. **Simulation.** Exposer les compteurs d’intervalles actifs dans le studio et confronter un réseau électrothermique à un modèle Simscape exécuté indépendamment.
