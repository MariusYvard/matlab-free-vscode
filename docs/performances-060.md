# MATLAB Free 0.60.0 · Résultats des 22 et 23 décembre 2026

[Explorer les mesures hors ligne](performances-060.html) · [Données JSON](benchmark-060.json) · [Guide des figures](version-060.md) · [Architecture](architecture-060.md) · [Comparatif des extensions](comparatif-060.md)

Télécharger le HTML et l’ouvrir dans un navigateur moderne. Il intègre les séries, les filtres par édition et les exports CSV et JSON. Les séries « Archives » comparent la 0.58 à la 0.59. Celles marquées 0.55 comparent directement les paquets publiés de Windows, Linux x64 sous WSL2 et WebAssembly aux éditions correspondantes de la 0.60. Les autres comparaisons entre versions portent sur la 0.59 et la 0.60.

## Résultats principaux

Le changement le plus régulier concerne les produits matriciels après modification de plusieurs lignes. Sur les six éditions, le P95 diminue dans les douze cas à 24 ou 32 lignes modifiées. La variation médiane est de −54,3 %. Sur les 360 comparaisons directes, le P95 baisse dans 277 cas. Pour les workers, il baisse dans 22 cas sur 36.

Les résultats sont plus partagés sur les FFT. Le P95 de la FFT complexe de 4 096 points augmente notamment sur Windows x64 et Linux. Les essais qui distinguent calcul, transfert, ordre des appels et affichage sont présentés ci-dessous. Les durées et les écarts extrêmes ne permettent pas de conclure à une accélération générale.

Les contrôles numériques couvrent notamment les interpolations cubiques, les FFT inverses, un SLX créé et simulé par Simulink et un circuit électrothermique comparé à deux essais Simscape. Les [limites de compatibilité](compatibilite.md) restent applicables.

## Les six éditions sur GitHub Actions

Chaque cellule compte les cas plus rapides par rapport au nombre de scénarios de la colonne. P50 désigne la médiane. Le P95 laisse 5 % des appels au-delà de cette durée. Pour chaque cas et chaque campagne, le calcul utilise les quantiles interpolés à la position (n − 1) × p. La variation retenue est la médiane des trois écarts relatifs mesurés sur la même machine par paire. Elle peut différer du rapport des deux temps médians affichés. Dans les tableaux de durées, une baisse est favorable. Les maxima sont les pires appels observés sur toutes les séries.

| Édition | Worker P50 | P95 | P99 | Profil P95 | Direct P50 | P95 | FFT P95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 3/6 | 2/6 | 6/6 | 5/6 | 43/60 | 43/60 | 4/16 |
| Windows x64 | 3/6 | 5/6 | 5/6 | 5/6 | 43/60 | 50/60 | 12/16 |
| Linux x64 | 3/6 | 4/6 | 3/6 | 6/6 | 53/60 | 51/60 | 11/16 |
| Linux ARM64 | 3/6 | 5/6 | 6/6 | 6/6 | 42/60 | 41/60 | 7/16 |
| macOS Intel | 3/6 | 3/6 | 4/6 | 5/6 | 44/60 | 51/60 | 9/16 |
| macOS Apple Silicon | 3/6 | 3/6 | 5/6 | 6/6 | 47/60 | 41/60 | 8/16 |

Pour les 36 cas du worker, 18 médianes, 22 P95, 29 P99 et 19 maxima baissent. Les variations médianes respectives sont de −0,3 %, −2,7 %, −5,9 % et −3,0 %. Le profil instrumenté donne 33 baisses de P95 sur 36. Les sources et le nombre d’appels diffèrent de la série principale.

Sur les 360 comparaisons directes, 272 médianes, 277 P95, 259 P99 et 250 maxima baissent. Les variations médianes sont respectivement de −8,0 %, −9,1 %, −12,6 % et −11,3 %. Sur les 96 FFT, 51 P95 baissent et la variation médiane du P95 est de −1,0 %. La série historique directe donne 34 baisses de P95 sur 68 et une variation médiane arrondie à 0,0 %.

Les six cas du worker comptent chacun 1 000 mesures par version et par campagne, après 20 échauffements. Trois sources restent fixes, les trois autres changent réellement les lignes, les colonnes ou le signal à 997 points. Le profil instrumenté utilise 300 appels et modifie aussi les sources fixes. Dans les 60 cas directs, 16 concernent les FFT. Le chemin natif direct inclut les tubes, celui de WebAssembly appelle le module. Le portable a été mesuré sous Windows x64. La série historique à horizon variable est disponible pour les deux éditions Windows.

### Variation du P95 sur les cas suivis

| Édition | 3 lignes | 3 colonnes | FFT 997 | A et B | Axe 2 | FFT complexe 4 096 | Simulation variable |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | −7,9 % | −8,0 % | +2,6 % | −32,9 % | −1,5 % | +1,7 % | −5,4 % |
| Windows x64 | −18,2 % | −16,7 % | −5,6 % | −11,7 % | −1,2 % | +76,3 % | −2,2 % |
| Linux x64 | −2,5 % | −31,3 % | −6,1 % | −19,2 % | −5,1 % | +83,6 % | — |
| Linux ARM64 | −3,0 % | −23,4 % | −4,0 % | −15,4 % | −1,4 % | +82,1 % | — |
| macOS Intel | −6,5 % | −9,7 % | −5,4 % | −26,5 % | −3,1 % | +7,7 % | — |
| macOS Apple Silicon | −9,2 % | −5,5 % | −4,9 % | −26,3 % | +10,3 % | −5,3 % | — |

Les P95 des modifications de trois lignes et de trois colonnes baissent sur les six éditions. Le moteur évite de recopier la matrice entière à chaque écriture admissible. Sur le cas suivi, les 24 ou 32 copies de 256 Kio sont ramenées à une seule. Le P95 des douze comparaisons correspondantes diminue de 40,5 % à 68,0 %. Le chemin automatique reste plus rapide que le produit complet sur ces douze cas. Les garde-fous conservent les valeurs des alias et les résultats antérieurs en cas d’erreur.

La FFT à 997 points du worker gagne sur les cinq éditions natives. En portable, son P95 augmente de 2,6 %. La transformation selon le deuxième axe augmente de 10,3 % sur Apple Silicon. Le calcul en cas de modification des deux opérandes progresse sur les six éditions.

### Produits et FFT sur des entrées variables

| Édition | 24 lignes | 32 lignes | 48 lignes | Colonnes | A et B | FFT réelle | FFT complexe | Auto/complet 24 | Auto/complet 32 |
|---|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | −63,1 % | −62,6 % | −48,8 % | −23,4 % | −32,9 % | +11,9 % | +1,7 % | 0,2882 | 0,4176 |
| Windows x64 | −51,2 % | −57,2 % | −54,4 % | −8,4 % | −11,7 % | −35,7 % | +76,3 % | 0,571 | 0,5939 |
| Linux x64 | −53,5 % | −68,0 % | −63,7 % | −0,7 % | −19,2 % | −47,7 % | +83,6 % | 0,5482 | 0,617 |
| Linux ARM64 | −40,5 % | −57,7 % | −51,4 % | +1,2 % | −15,4 % | −56,3 % | +82,1 % | 0,5262 | 0,5737 |
| macOS Intel | −44,4 % | −44,3 % | −50,7 % | −14,1 % | −26,5 % | −21,2 % | +7,7 % | 0,726 | 0,8961 |
| macOS Apple Silicon | −54,1 % | −54,6 % | −46,5 % | −7,6 % | −26,3 % | +11,0 % | −5,3 % | 0,5513 | 0,6506 |

Les deux dernières colonnes divisent les P95 du chemin automatique par ceux du produit complet **dans la 0.60**. Une valeur inférieure à 1 favorise le chemin automatique. Les autres colonnes comparent les deux versions. Le [contrôle des écritures et du cache](calcul-060.md) décrit les seuils et les conditions du recalcul.

### Mémoire du processus Windows

Trois paires de processus natifs ont calculé 200 produits chacune. Les 600 trames de réponse des matrices coïncident octet par octet. Les nombres sont les médianes de trois relevés en Mio. La mémoire privée, le pic et les pages résidentes concernent le processus entier.

| Version | Mio | Initialisation | 1 | 5 | 50 | 100 | 200 |
|---|---|---|---|---|---|---|---|
| 0.59 | rss | 5,535 | 5,746 | 5,879 | 6,125 | 6 | 6,125 |
| 0.59 | private | 1,746 | 1,887 | 2,012 | 2,523 | 2,285 | 2,523 |
| 0.59 | peak | 5,719 | 6,668 | 6,824 | 6,898 | 6,898 | 6,898 |
| 0.60 | rss | 5,531 | 5,723 | 5,824 | 6,059 | 6,07 | 6,195 |
| 0.60 | private | 1,727 | 1,867 | 1,996 | 2,379 | 2,383 | 2,516 |
| 0.60 | peak | 5,703 | 6,754 | 6,754 | 7,004 | 7,004 | 7,031 |

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,63 → 45,68 | 77,71 → 77,63 | 49,38 → 51,08 |
| Windows x64 | 46,02 → 46 | 60,14 → 60,06 | 48,28 → 46,71 |ory

## FFT de 4 096 points

Les deux tableaux suivants comparent des stratégies internes à la 0.60 dans le même binaire Rust. Les mesures ne couvrent ni les tubes, ni la création des plans, ni le coût du worker. Les colonnes A puis B alternent dans l’ordre AB et BA sur des données communes, après 50 échauffements. Les six longueurs, les trois séries de 1 000 paires par hôte et les valeurs brutes figurent dans le rapport. Windows GNU local est distinct du binaire Windows de GitHub.

En réel, A sépare les étapes de préparation et B les fusionne. En complexe, A lit directement et B copie.

| Hôte | 4 096 | P50 en µs | Δ P50 | P95 en µs | Δ P95 | Δ P99 | Maxima en µs |
|---|---|---|---|---|---|---|---|
| win32-x64 | Réelle | 11,8 → 11,8 | −0,9 % | 12 → 11,9 | −0,8 % | −5,6 % | 57,2 → 59,4 |
| win32-x64 | Complexe | 11,8 → 12,7 | +10,2 % | 12 → 12,9 | +10,0 % | +17,1 % | 45,3 → 50,1 |
| linux-x64 | Réelle | 10,29 → 9,505 | −7,6 % | 10,47 → 9,694 | −6,2 % | −4,7 % | 145,9 → 124 |
| linux-x64 | Complexe | 8,853 → 9,724 | +8,9 % | 9,123 → 10,01 | +8,8 % | +15,9 % | 117,9 → 25,22 |
| linux-arm64 | Réelle | 20,5 → 19,72 | −3,8 % | 20,67 → 19,86 | −3,9 % | −3,5 % | 29,86 → 29,29 |
| linux-arm64 | Complexe | 27,79 → 29,72 | +6,9 % | 27,89 → 29,82 | +6,9 % | +6,0 % | 90,43 → 34,22 |
| darwin-x64 | Réelle | 16,08 → 15,52 | −3,5 % | 17,48 → 16,81 | −5,1 % | −7,7 % | 267,4 → 117,1 |
| darwin-x64 | Complexe | 14,37 → 14,76 | +3,2 % | 18,77 → 20,55 | +4,8 % | +9,9 % | 139,3 → 238,3 |
| darwin-arm64 | Réelle | 13,38 → 13,33 | −0,6 % | 28,31 → 22,11 | −7,3 % | +2,8 % | 255 → 205,2 |
| darwin-arm64 | Complexe | 15,21 → 17,96 | +18,1 % | 59,12 → 60,8 | +2,8 % | +14,1 % | 369,9 → 1936 |
| local | Réelle | 14,8 → 14,4 | −3,3 % | 17,6 → 16,6 | −4,4 % | +12,9 % | 261,2 → 316,9 |
| local | Complexe | 19,05 → 19,3 | −5,6 % | 26,6 → 22,1 | −17,6 % | +3,4 % | 958,8 → 350,3 |

En réel uniquement, A réserve une zone pour le plan et B réutilise la moitié de la sortie lorsque sa capacité le permet. Les deux sorties doivent être identiques bit à bit.

| Hôte | Réserve en octets | P50 en µs | Δ P50 | P95 en µs | Δ P95 | Δ P99 | Maxima en µs |
|---|---|---|---|---|---|---|---|
| win32-x64 | 32768 → 0 | 11,3 → 11,8 | +2,6 % | 11,5 → 12,1 | +4,1 % | +12,0 % | 45,6 → 80,7 |
| linux-x64 | 32768 → 0 | 9,515 → 10,03 | +5,4 % | 9,695 → 10,21 | +5,3 % | −19,9 % | 25,05 → 23,83 |
| linux-arm64 | 32768 → 0 | 19,74 → 19,89 | +0,8 % | 19,86 → 19,96 | +0,5 % | +0,8 % | 65,97 → 30,89 |
| darwin-x64 | 32768 → 0 | 15,27 → 15,01 | −0,4 % | 22,97 → 22,83 | −0,6 % | +9,0 % | 183,3 → 94,83 |
| darwin-arm64 | 32768 → 0 | 13,25 → 12,54 | −5,3 % | 20,63 → 21,27 | −0,1 % | −1,3 % | 702,9 → 4560 |
| local | 32768 → 0 | 13 → 12 | −7,4 % | 15,8 → 15,3 | −2,8 % | −8,9 % | 161,2 → 230 |

Dans le premier tableau, pour les entrées réelles, B fusionne le traitement et pour les entrées complexes A réalise le calcul direct tandis que B copie les données. Sur les cinq machines GitHub, le chemin complexe avec copie ajoute 2,8 à 10,0 % au P95 du noyau. Le deuxième tableau isole le réemploi de la demi-sortie pour supprimer 32 Kio de réserve. Le P95 de cette variante augmente notamment de 5,3 % sous Linux x64. La réduction de l’espace réservé ne garantit pas une réduction du temps.

Entre les versions livrées, le P95 direct de la FFT complexe à 4 096 points augmente de 83,6 % sous Linux x64, de 82,1 % sous Linux ARM64 et de 76,3 % sous Windows. Sur Apple Silicon, il baisse de 5,3 %. À cette même taille, la FFT réelle progresse sur quatre éditions, mais ralentit en WebAssembly et sur Apple Silicon.

### Influence de l’ordre sur la FFT complexe de 4 096 points

Le [banc direct](../test/perf/kernels056.cjs) alterne A (0.59) puis B (0.60) et l’ordre inverse. Après cinq échauffements, le premier tour conservé commence par B. Chaque paire GitHub comprend 120 tours. Les trois premières colonnes montrent les variations de P95 de chaque paire sur tous les tours. Les deux suivantes séparent les deux ordres, avec 60 tours par paire. Les deux dernières comparent A et B à position identique, sur des tours différents. Les quatre dernières colonnes donnent la médiane des trois variations de P95.

| Cible | Paire 1 | Paire 2 | Paire 3 | B avant A | A avant B | Premier appel | Second appel |
|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | −7,8 % | +1,7 % | +3,2 % | +3,9 % | +1,7 % | +4,0 % | −4,2 % |
| Windows x64 | +76,3 % | +77,7 % | −41,5 % | +76,3 % | +14,2 % | +83,7 % | +9,6 % |
| Linux x64 | +83,6 % | −42,9 % | +111,8 % | +114,9 % | −5,2 % | +116,6 % | +4,3 % |
| Linux ARM64 | −47,9 % | +137,9 % | +82,1 % | +85,6 % | +0,5 % | +93,5 % | −3,6 % |
| macOS Intel | +7,7 % | +33,9 % | −28,4 % | +38,6 % | +6,2 % | +53,5 % | −3,3 % |
| macOS Apple Silicon | −5,3 % | +16,0 % | −24,8 % | +10,5 % | −33,2 % | −23,8 % | −4,9 % |

Sur Linux x64, les trois variations complètes vont de −42,9 % à +111,8 %. À position égale, le P95 du premier appel augmente de 116,6 %, celui du second de 4,3 %. Sur Linux ARM64, ce sont +93,5 % et −3,6 %. Ce découpage met en évidence une sensibilité à la position. Il compare deux sous-ensembles de sources variables et chaque P95 ne repose que sur 60 observations. Il ne permet pas de départager le calcul, les échanges avec le processus natif et la planification du système.

### Symétrie et coût du transfert

La première colonne de variation compare, dans le même exécutable 0.60, la construction séparée puis fusionnée des fréquences conjuguées sur 4 096 points réels. Les trois suivantes comparent deux capacités de tampon en MFV3 sur des résultats complexes, de 8 vers 66 Kio. Chaque cellule donne la médiane des trois variations de P95. Le traitement de la lecture par Rust concerne la sérialisation du tableau déjà calculé.

| Cible | Symétrie réelle | Lecture complexe | Rust pendant la lecture | Écriture et vidange |
|---|---|---|---|---|
| Windows x64 | −5,0 % | +2,2 % | +0,6 % | +7,9 % |
| Linux x64 | +0,4 % | −3,9 % | −1,9 % | −4,8 % |
| Linux ARM64 | −3,8 % | +6,2 % | +0,2 % | +3,9 % |
| macOS Intel | −6,5 % | −2,4 % | −11,8 % | −1,2 % |
| macOS Apple Silicon | −4,3 % | +4,4 % | +0,5 % | +7,1 % |

Pour isoler l’effet du changement de version, cinq séries supplémentaires utilisent le même protocole MFV2 et les exécutables des VSIX 0.59 et 0.60. Chaque série comporte 1 000 commandes par signal et par version après 30 échauffements. Chaque réponse binaire est vérifiée. Le temps complémentaire est calculé par appel en retranchant le temps Rust de l’aller-retour, avant calcul du P95. Il inclut les tubes, le réveil, Node et le décodage de la trame. Les colonnes présentent les variations de P95, qui ne s’additionnent pas.

| Cible | Signal | Commande | Rust | Temps complémentaire | Lecture du tableau |
|---|---|---|---|---|---|
| Windows x64 | Réelle | −0,8 % | −3,2 % | −6,1 % | +3,4 % |
| Windows x64 | Complexe | +1,2 % | +0,2 % | +3,1 % | +2,7 % |
| Ubuntu WSL2 x64 | Réelle | −2,8 % | −6,2 % | +1,7 % | −7,0 % |
| Ubuntu WSL2 x64 | Complexe | −7,3 % | −3,5 % | −8,2 % | +6,9 % |

Les mesures Windows sur la FFT complexe donnent +0,2 % dans Rust et +1,2 % sur l’aller-retour. Sous WSL2 elles donnent −3,5 % et −7,3 %. Les longues séries instrumentées ne reproduisent pas systématiquement les écarts des séries GitHub plus courtes. L’attribution à un unique facteur serait prématurée. Voir le [protocole de diagnostic](architecture-060.md).

### Fréquence de lecture des résultats

Sur le poste Windows, une valeur du signal change à chaque appel. Le chronomètre mesure la commande, hors lecture explicite du spectre. Dans **all**, la trame complète est lue et comparée après chaque commande. Dans **last**, seule la dernière est demandée. Les dernières sorties doivent coïncider entre politiques. La dernière colonne compte les appels au-delà du P95 qui recouvrent une collecte mémoire de Node.

| Mode | Entrée et lecture | P50 en µs | P95 en µs | P99 en µs | Δ P95 par série (%) | GC |
|---|---|---|---|---|---|---|
| native | real-all | 143,2 → 137,3 | 261,1 → 267 | 372,6 → 382,4 | 2,248 / 4,244 / -13,69 | 11 → 10 |
| native | real-last | 133,9 → 129 | 241,8 → 249,5 | 338,9 → 337,4 | 5,859 / 3,172 / 3,188 | 11 → 9 |
| native | complex-all | 149,5 → 157,3 | 263,1 → 256,5 | 347,3 → 338,9 | -2,505 / -5,897 / -6,204 | 11 → 11 |
| native | complex-last | 123 → 123,1 | 222,4 → 233,3 | 363,7 → 342,9 | 4,896 / -1,188 / 5,44 | 5 → 13 |
| wasm | real-all | 50,75 → 48,6 | 143,1 → 141,7 | 858,6 → 479,9 | -15,03 / -6,833 / -0,9228 | 1 → 1 |
| wasm | real-last | 46,25 → 41,7 | 171,7 → 124,9 | 405 → 477,2 | -27,25 / -0,1168 / -2,763 | 0 → 0 |
| wasm | complex-all | 52,1 → 51,75 | 134,5 → 131 | 317,7 → 333,5 | -1,355 / 1,347 / -4,748 | 2 → 1 |
| wasm | complex-last | 48,65 → 51,1 | 131 → 120,7 | 449,5 → 312,6 | -5,059 / -16,65 / 18,85 | 2 → 0 |

| Contrôle | Édition | Cas | P50 en µs | Δ P50 | P95 en µs | Δ P95 | Δ P99 | P95 en baisse |
|---|---|---|---|---|---|---|---|---|
| Ubuntu WSL2 | Linux x64 | Réelle · chaque sortie | 131,7 → 124,8 | +0,1 % | 401,2 → 400,5 | +0,5 % | +24,1 % | 2/5 |
| Ubuntu WSL2 | Linux x64 | Réelle · dernière sortie | 106,4 → 102,2 | −3,2 % | 329,1 → 326,5 | −0,8 % | −10,1 % | 3/5 |
| Ubuntu WSL2 | Linux x64 | Complexe · chaque sortie | 121,8 → 120,8 | +0,5 % | 428,2 → 394,9 | −0,2 % | −5,7 % | 3/5 |
| Ubuntu WSL2 | Linux x64 | Complexe · dernière sortie | 104,2 → 104,3 | +0,1 % | 278,6 → 272,2 | +2,6 % | +0,1 % | 2/5 |
| Windows worker | Windows x64 | Produit 256 × 256 | 45 → 45 | +0,0 % | 129,2 → 142 | +6,9 % | +5,8 % | 1/5 |
| Windows worker | Windows x64 | Puissance matricielle | 43 → 43 | +0,0 % | 137 → 136 | +0,9 % | +16,9 % | 1/5 |
| Windows worker | Windows x64 | SVD fixe | 46 → 46 | +0,0 % | 138 → 138 | −4,3 % | −5,4 % | 3/5 |
| Windows worker | Windows x64 | Produit à trois bandes variables | 740,5 → 707,5 | −0,9 % | 1286 → 1042 | −10,8 % | −7,3 % | 4/5 |
| Windows worker | Windows x64 | FFT complexe 997 | 270 → 256 | −3,6 % | 502,1 → 449 | −1,4 % | −5,2 % | 3/5 |
| Windows worker | Windows x64 | Trois colonnes variables à droite | 604 → 531 | −11,4 % | 990 → 849 | −14,2 % | −11,6 % | 4/5 |
| Windows worker | WebAssembly SIMD | Produit 256 × 256 | 45 → 41 | −2,2 % | 127 → 123 | +3,6 % | −3,1 % | 2/5 |
| Windows worker | WebAssembly SIMD | Puissance matricielle | 42 → 42 | +0,0 % | 136 → 126 | −7,4 % | −10,7 % | 3/5 |
| Windows worker | WebAssembly SIMD | SVD fixe | 43 → 44 | +0,0 % | 130 → 136 | +0,8 % | −11,5 % | 2/5 |
| Windows worker | WebAssembly SIMD | Produit à trois bandes variables | 372 → 327 | −8,9 % | 670 → 576 | −9,0 % | −13,9 % | 5/5 |
| Windows worker | WebAssembly SIMD | FFT complexe 997 | 193 → 191,5 | −0,3 % | 419,1 → 404,1 | −1,2 % | −6,2 % | 3/5 |
| Windows worker | WebAssembly SIMD | Trois colonnes variables à droite | 237 → 222 | −7,0 % | 476 → 444 | −6,7 % | −13,8 % | 5/5 |
| Windows instrumenté | Windows x64 | Produit 256 × 256 | 532,5 → 478,5 | −8,4 % | 741,3 → 704,4 | −7,8 % | −15,8 % | 4/5 |
| Windows instrumenté | Windows x64 | Puissance matricielle | 332 → 319,5 | −4,8 % | 561,4 → 552,1 | −1,6 % | −18,1 % | 4/5 |
| Windows instrumenté | Windows x64 | SVD fixe | 244 → 214 | −9,4 % | 426,7 → 422,3 | −4,5 % | +3,4 % | 4/5 |
| Windows instrumenté | Windows x64 | Produit à trois bandes variables | 847 → 780,5 | −7,9 % | 1203 → 1110 | −13,6 % | −19,4 % | 4/5 |
| Windows instrumenté | Windows x64 | FFT complexe 997 | 302 → 285 | −7,0 % | 561,8 → 531,5 | −8,0 % | −16,1 % | 5/5 |
| Windows instrumenté | Windows x64 | Trois colonnes variables à droite | 828,5 → 678 | −19,4 % | 1875 → 1667 | −11,7 % | −0,6 % | 4/5 |
| Windows instrumenté | WebAssembly SIMD | Produit 256 × 256 | 459,5 → 454,5 | −4,0 % | 713,4 → 701,5 | +0,5 % | −13,5 % | 2/5 |
| Windows instrumenté | WebAssembly SIMD | Puissance matricielle | 160 → 165 | +0,2 % | 468,2 → 547,6 | +7,2 % | +4,8 % | 2/5 |
| Windows instrumenté | WebAssembly SIMD | SVD fixe | 161,5 → 157,5 | −2,1 % | 594,8 → 425,7 | +2,3 % | −7,8 % | 1/5 |
| Windows instrumenté | WebAssembly SIMD | Produit à trois bandes variables | 379,5 → 380 | −7,5 % | 702 → 756,6 | +0,5 % | +1,0 % | 2/5 |
| Windows instrumenté | WebAssembly SIMD | FFT complexe 997 | 207,5 → 209 | −0,7 % | 436,5 → 448,1 | −1,2 % | −2,7 % | 3/5 |
| Windows instrumenté | WebAssembly SIMD | Trois colonnes variables à droite | 272,5 → 254 | −9,6 % | 566,2 → 516,6 | −13,9 % | −7,7 % | 5/5 |

Sur Windows, le P95 natif de la commande FFT complexe baisse dans les trois séries quand le spectre est relu à chaque appel. En demandant seulement la dernière sortie, deux séries sur trois donnent une hausse. La fréquence de lecture change le contexte des commandes suivantes. Le décompte des collectes concomitantes ne suffit pas à leur attribuer les écarts. Les mesures de la 0.60 ne justifient pas de modifier globalement la politique de lecture.

### Quel composant change la latence ?

Ce test Windows croise les deux versions de `worker.js` avec les deux moteurs, en natif puis en WebAssembly. Seules les copies du banc contiennent ces assemblages. Chaque cas utilise quatre workers Node isolés. Après 20 échauffements, un ordre équilibré répartit les quatre positions sur 1 000 appels par combinaison, pendant cinq séries. La durée mesurée va de l’envoi à la réception de la réponse à la commande. La lecture ultérieure de la matrice est exclue.

Dans les deux premières colonnes de résultats, seul le worker passe de 0.59 à 0.60, avec le moteur indiqué. Dans les deux suivantes, seul le moteur change, avec la version de worker indiquée. La dernière compare les deux assemblages d’origine. Les parenthèses comptent les séries dont le P95 a diminué.

| Cible | Cas | Worker sur 0.59 | Worker sur 0.60 | Moteur sur 0.59 | Moteur sur 0.60 | Les deux |
|---|---|---|---|---|---|---|
| Windows x64 | Produit | −3,7 % (5/5) | +3,8 % (2/5) | −4,1 % (4/5) | +3,4 % (1/5) | −0,4 % (3/5) |
| Windows x64 | Produit et disp | −6,6 % (4/5) | −6,1 % (4/5) | −0,2 % (3/5) | +0,7 % (2/5) | −6,0 % (4/5) |
| Windows x64 | FFT complexe | −2,7 % (4/5) | −5,8 % (4/5) | −2,4 % (3/5) | −4,3 % (3/5) | −5,5 % (4/5) |
| WebAssembly SIMD | Produit | +0,1 % (2/5) | −1,0 % (3/5) | +1,1 % (2/5) | −1,7 % (4/5) | −2,2 % (3/5) |
| WebAssembly SIMD | Produit et disp | −5,1 % (3/5) | +3,6 % (1/5) | −0,1 % (3/5) | +8,3 % (1/5) | +2,8 % (1/5) |
| WebAssembly SIMD | FFT complexe | −4,8 % (3/5) | +1,8 % (1/5) | −1,9 % (3/5) | +2,7 % (1/5) | +1,8 % (2/5) |

Sur le produit avec `disp` en natif, le nouveau worker réduit le P95 dans quatre séries sur cinq avec chacun des moteurs. Les deux changements ensemble donnent −6,0 % hors de l’éditeur. La hausse observée sur la commande longue dans VS Code n’est donc pas reproduite dans ce parcours. Les interactions avec l’hôte et l’ordonnancement restent à isoler. Pour le même cas en WebAssembly, changer de worker donne −5,1 % avec l’ancien moteur et +3,6 % avec le nouveau. Ces effets dépendent de la configuration.

Pour chaque mode, les quatre combinaisons donnent des trames identiques sur les 1 020 FFT complexes de chaque série et sur les produits contrôlés à la fin de l’échauffement et de la série. Entre natif et portable, les spectres diffèrent au plus de 9,10 × 10⁻¹³ en module. Une vérification indépendante par NumPy 2.5.5 sur les mêmes 4 177 920 valeurs complexes par mode donne une erreur absolue maximale de 4,56 × 10⁻¹³ en natif et 1,14 × 10⁻¹² en portable. Les empreintes de ces trames correspondent aux séries chronométrées.

## VS Code, affichage et figures sur Windows

Les sept séries par version et par mode utilisent 28 profils distincts, avec ordre des versions alterné. Après activation de l’extension et cinq échauffements, chaque série mesure 31 commandes avec et sans affichage. Les 1 000 appels du worker isolé et du parcours chartSource par campagne sont des témoins. Le produit 128 × 128 identique est éligible au rejeu. Les lignes marquées 0.55 utilisent les VSIX de cette version comme point de départ. Elles ne couvrent pas les autres plateformes.

| Édition | Étape | Cas | Unité | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | commande | Produit sans affichage | ms | 0,4874 → 0,4262 | −8,5 % | 0,8108 → 1,025 | +27,0 % | +22,3 % | 37,52 → 95,13 |
| WebAssembly SIMD | commande | Produit avec disp | ms | 0,4464 → 0,4763 | +16,5 % | 0,8841 → 0,9146 | +8,4 % | +101,0 % | 23,74 → 3,242 |
| Windows x64 | commande | Produit sans affichage | ms | 0,4902 → 0,4559 | −3,7 % | 0,9776 → 2,883 | +42,5 % | +67,2 % | 24,61 → 47,75 |
| Windows x64 | commande | Produit avec disp | ms | 0,6286 → 0,4813 | −23,4 % | 5,497 → 0,8195 | −76,3 % | −86,5 % | 48,42 → 49,78 |
| WebAssembly SIMD | worker seul | Produit sans affichage | µs | 54,75 → 49,9 | −8,9 % | 612,9 → 591,6 | −17,6 % | −5,5 % | 8911 → 9071 |
| WebAssembly SIMD | worker seul | Produit avec disp | µs | 202,1 → 221,6 | +9,6 % | 2622 → 2347 | −10,5 % | −18,1 % | 1,602e+04 → 2,238e+04 |
| Windows x64 | worker seul | Produit sans affichage | µs | 43,5 → 43,9 | +0,1 % | 136,2 → 140,7 | +0,5 % | −18,5 % | 2184 → 1757 |
| Windows x64 | worker seul | Produit avec disp | µs | 322 → 306 | −4,4 % | 2151 → 2083 | −3,2 % | +0,9 % | 1,692e+04 → 2,39e+04 |
| WebAssembly SIMD | chartSource | Produit sans affichage | µs | 127 → 123,4 | −2,9 % | 664,8 → 673 | −4,5 % | +12,3 % | 1,102e+04 → 6612 |
| WebAssembly SIMD | chartSource | Produit avec disp | µs | 163,4 → 163,2 | −0,2 % | 1305 → 968,5 | −16,3 % | −12,8 % | 4,132e+04 → 4,803e+04 |
| Windows x64 | chartSource | Produit sans affichage | µs | 197,3 → 191,6 | −4,7 % | 903,8 → 711,8 | −12,3 % | +3,3 % | 1,472e+04 → 1,53e+04 |
| Windows x64 | chartSource | Produit avec disp | µs | 212 → 201,2 | −4,8 % | 508,5 → 477,2 | −6,2 % | −7,0 % | 1,183e+04 → 8702 |
| WebAssembly SIMD | rendu | Courbe · deux rafraîchissements | ms | 13,8 → 13,9 | +0,7 % | 14,45 → 14,25 | −1,4 % | +8,7 % | 15,6 → 20,6 |
| WebAssembly SIMD | rendu | Trajectoire 3D · deux rafraîchissements | ms | 27,7 → 27 | −2,9 % | 30,4 → 30,75 | +1,2 % | −0,2 % | 38,3 → 32,6 |
| WebAssembly SIMD | rendu | Composition · deux rafraîchissements | ms | 13,8 → 13,8 | +0,0 % | 15,1 → 18,65 | +13,7 % | +12,8 % | 17,8 → 20,3 |
| WebAssembly SIMD | rendu | Surface · deux rafraîchissements | ms | 15 → 16,5 | +5,8 % | 17,55 → 19,15 | +6,4 % | +11,7 % | 19,2 → 21,2 |
| Windows x64 | rendu | Courbe · deux rafraîchissements | ms | 13,9 → 13,9 | +0,0 % | 14,5 → 14,05 | −0,4 % | +7,4 % | 17,1 → 20,8 |
| Windows x64 | rendu | Trajectoire 3D · deux rafraîchissements | ms | 27,2 → 28,1 | +1,8 % | 32,2 → 31,5 | +0,3 % | −5,5 % | 44,2 → 41,7 |
| Windows x64 | rendu | Composition · deux rafraîchissements | ms | 13,8 → 13,8 | +0,0 % | 16,5 → 19,75 | +19,7 % | +15,3 % | 21 → 22,2 |
| Windows x64 | rendu | Surface · deux rafraîchissements | ms | 13,9 → 13,8 | −0,7 % | 19,15 → 18 | −4,8 % | −5,4 % | 20,4 → 19,6 |
| Windows x64 | Windows 0.55 → 0.60 · worker seul | Produit sans affichage | µs | 151,5 → 37,15 | −74,1 % | 334,7 → 110,2 | −67,1 % | −63,1 % | 3620 → 543,6 |
| Windows x64 | Windows 0.55 → 0.60 · worker seul | Produit avec disp | µs | 160,4 → 157,6 | −1,8 % | 383,5 → 375,6 | −5,0 % | −1,9 % | 1514 → 810,5 |
| WebAssembly SIMD | Windows 0.55 → 0.60 · worker seul | Produit sans affichage | µs | 122,1 → 47,3 | −61,2 % | 302 → 149,6 | −53,7 % | −44,7 % | 1642 → 1698 |
| WebAssembly SIMD | Windows 0.55 → 0.60 · worker seul | Produit avec disp | µs | 126,5 → 129,2 | +1,7 % | 382,5 → 349,4 | −8,6 % | −33,1 % | 2587 → 2496 |
| Windows x64 | Windows 0.55 → 0.60 · chartSource | Produit sans affichage | µs | 155,6 → 149,2 | −4,1 % | 357,6 → 334,9 | −6,4 % | −0,2 % | 2020 → 2301 |
| Windows x64 | Windows 0.55 → 0.60 · chartSource | Produit avec disp | µs | 159,8 → 157,3 | −4,0 % | 363,4 → 331,7 | −5,1 % | −15,1 % | 5140 → 5796 |
| WebAssembly SIMD | Windows 0.55 → 0.60 · chartSource | Produit sans affichage | µs | 98,25 → 97,85 | +2,8 % | 274,7 → 281,6 | +2,5 % | +18,8 % | 1405 → 1480 |
| WebAssembly SIMD | Windows 0.55 → 0.60 · chartSource | Produit avec disp | µs | 114,3 → 114,4 | +1,7 % | 296,1 → 289,7 | −0,9 % | +8,3 % | 2398 → 2063 |

### Contrôle prolongé de la commande de section

Douze autres profils isolés exécutent chacun les deux sections sur 1 000 commandes après 20 échauffements. L’ordre des sections est inversé lors du deuxième passage. La durée s’arrête au retour de la commande. Le P95 du produit natif avec affichage augmente de 59,9 % en médiane. Selon la série il va de 0,957 à 0,792 ms, de 0,804 à 1,285 ms ou de 0,874 à 2,802 ms. L’effet est irrégulier. Le portable varie de −0,1 % en médiane dans ce cas. Les maxima augmentent dans les quatre comparaisons. Les séries courtes et longues sont conservées séparément.

| Cible | Section | Δ P50 | Δ P95 | Δ P99 | Δ P95 des trois paires | Maxima (ms) |
|---|---|---|---|---|---|---|
| Windows x64 | Produit sans affichage | +5,3 % | +8,6 % | −33,4 % | −0,7 % / +8,6 % / +418,5 % | 35,417 → 40,515 |
| Windows x64 | Produit avec disp | +4,1 % | +59,9 % | +52,7 % | −17,3 % / +59,9 % / +220,7 % | 27,050 → 40,118 |
| WebAssembly SIMD | Produit sans affichage | −3,5 % | −61,5 % | −73,4 % | −81,7 % / +236,9 % / −61,5 % | 63,599 → 69,362 |
| WebAssembly SIMD | Produit avec disp | −7,1 % | −0,1 % | −6,6 % | −16,3 % / +3,7 % / −0,1 % | 47,452 → 57,413 |

### Texte et variables

| Mode | Version | Lignes | Affichages | Écritures | Afficher | Écrire | Variables |
|---|---|---|---|---|---|---|---|
| native | 0.59 | 200 | 2 | 2 | 0,097 | 0,1675 | 2,439 |
| native | 0.60 | 200 | 2 | 2 | 0,119 | 0,1515 | 2,306 |
| wasm | 0.59 | 200 | 1 | 2 | 0,057 | 0,176 | 2,186 |
| wasm | 0.60 | 200 | 2 | 2 | 0,1245 | 0,365 | 4,394 |

Les trois dernières colonnes donnent les microsecondes cumulées divisées par 200 commandes. Quatre copies instrumentées séparément contrôlent les appels au canal de sortie et au panneau des variables. Le décompte des lignes vérifie le passage à l’API. Il ne prouve ni le délai jusqu’à l’affichage du dernier caractère, ni la lecture par une technologie d’assistance. Le panneau peut regrouper ses rafraîchissements sur 24 ms.

### Affichage scientifique

Le [test de rendu](../extension/test/render.cjs) charge le script de visualisation des VSIX dans Edge depuis un hôte de test commun. Les mesures couvrent le traitement synchrone et deux rafraîchissements à 1 300 × 820, après cinq passages. Le tableau présente le second indicateur. Deux cycles de changement et de retour au cadrage initial ont reproduit les pixels des scènes testées, sur Intel Arc 140V et SwiftShader, chacun comparé à sa propre référence.

Le test hors ligne vérifie les vues à 320, 390 et 1 440 pixels. L’arbre d’accessibilité d’Edge recense 65 commandes sur les figures 3D, 26 sur les interpolations et 16 sur le Scope, toutes nommées. Le premier affichage de contenu médian sur 11 ouvertures est de 156 ms en 3D et 60 ms pour les interpolations. NVDA est absent des emplacements locaux contrôlés. La lecture audio n’a pas été vérifiée.

Le pack comprend une comparaison électrothermique interactive et hors ligne. Elle exploite les réponses enregistrées du VSIX Windows et les capteurs de Simscape. Les 14 combinaisons de tension et de grandeur sont contrôlées ainsi que les pics et le CSV de température. À 8 V, la différence maximale apparaît à 9,95 ms. À 50 ms, la température finale vaut 356,584605 K contre 356,584603 K dans Simscape. Les échantillons proches à 10⁻¹² s près reçoivent la grille commune du moteur pour cette démonstration.

Le laboratoire du pack exécute aussi le module WebAssembly exact de l’édition portable, hors ligne dans Edge. Il recalcule le modèle pour 81 tensions de 0 à 8 V au pas de 0,1 V. À 2 et 8 V, il relit les capteurs de référence Simscape. Les 79 autres tensions sont comparées à une intégration Runge-Kutta d’ordre 4 au pas de 5 µs de la même équation scalaire. Les 567 maxima respectent les tolérances des sept grandeurs. Le contrôle vérifie la croissance de la température finale avec la tension, l’export du MDL à 2,1 V et les 1 001 lignes du CSV à 8 V. Ce laboratoire est un fichier HTML du dossier de vérification.

## Comparaison avec la 0.55.0 publiée

### Commandes du worker sur la même machine

Trois séries par scénario opposent les VSIX 0.55 et 0.60 de Windows x64, du portable et de Linux x64 sous Ubuntu WSL2. Le banc alterne les versions à chaque requête. Chaque série comprend 20 échauffements puis 1 000 mesures. Pour les sources variables, il compare chaque sortie binaire, pour les répétitions fixes il vérifie la fin de l’échauffement et la dernière réponse. La colonne instrumentée correspond à des exécutions distinctes de 300 appels avec une affectation variable supplémentaire.

| Cible | Cas | Δ P50 | Δ P95 | Δ P99 | Maxima (µs) | Δ P95 instrumenté |
|---|---|---|---|---|---|---|
| Linux x64 | Produit 256 × 256 | −78,5 % | −71,6 % | −86,7 % | 66201 → 16401 | −5,2 % |
| Linux x64 | Puissance matricielle | −65,6 % | −64,2 % | −83,1 % | 21339 → 16427 | −22,9 % |
| Linux x64 | SVD fixe | −64,2 % | −63,4 % | −92,8 % | 75086 → 34133 | +4,0 % |
| Linux x64 | Produit à trois bandes variables | −32,8 % | −37,1 % | −63,5 % | 18541 → 19128 | −33,9 % |
| Linux x64 | FFT complexe 997 | −8,6 % | −0,9 % | +121,8 % | 16991 → 22231 | −8,0 % |
| Linux x64 | Trois colonnes variables à droite | −31,2 % | −24,4 % | −20,8 % | 22662 → 16911 | −24,8 % |
| Windows x64 | Produit 256 × 256 | −82,9 % | −73,1 % | −59,6 % | 25223 → 34427 | −5,1 % |
| Windows x64 | Puissance matricielle | −75,8 % | −68,2 % | −57,2 % | 3209 → 1694 | −1,6 % |
| Windows x64 | SVD fixe | −67,9 % | −63,2 % | −11,0 % | 34281 → 42697 | −14,5 % |
| Windows x64 | Produit à trois bandes variables | −1,0 % | −8,6 % | −18,2 % | 36756 → 30085 | −4,1 % |
| Windows x64 | FFT complexe 997 | −8,5 % | −9,8 % | −7,9 % | 16182 → 16011 | −7,8 % |
| Windows x64 | Trois colonnes variables à droite | −28,4 % | −29,4 % | −30,8 % | 37846 → 16760 | −21,3 % |
| WebAssembly SIMD | Produit 256 × 256 | −80,4 % | −69,0 % | −64,2 % | 2419 → 4356 | −0,4 % |
| WebAssembly SIMD | Puissance matricielle | −49,4 % | −47,6 % | −38,8 % | 26392 → 22904 | −5,4 % |
| WebAssembly SIMD | SVD fixe | −36,4 % | −43,8 % | −33,4 % | 2776 → 5769 | +3,4 % |
| WebAssembly SIMD | Produit à trois bandes variables | −7,3 % | −14,3 % | −12,7 % | 52884 → 33387 | +2,4 % |
| WebAssembly SIMD | FFT complexe 997 | −1,1 % | −4,7 % | −5,3 % | 13527 → 11983 | +12,4 % |
| WebAssembly SIMD | Trois colonnes variables à droite | −17,9 % | −9,8 % | −8,4 % | 8411 → 4162 | −14,7 % |

Les 18 cas non instrumentés ont des médianes et P95 plus faibles. Pour le produit 256 × 256 inchangé, le P95 recule de 73,1 % en natif Windows, de 71,6 % sous WSL2 et de 69,0 % en portable. L’ajout d’une affectation variable réduit fortement ces gains. Pour la FFT à 997 points sous WSL2, la baisse de 0,9 % du P95 coexiste avec une hausse de 121,8 % du P99. Le pire appel passe de 16,99 à 22,23 ms.

### Évolution des mesures historiques sur les six éditions

Les [séries de la 0.55](benchmark-055.json) permettent de retrouver les mêmes scénarios directs sur chaque architecture. Les empreintes des résultats concordent. Les versions ont été chronométrées lors de campagnes distinctes, sans garantie de retrouver le même processeur ni la même charge. Ce tableau décrit donc les temps observés, sans attribuer les variations au code. Pour chaque scénario, on compare les médianes de trois quantiles, chacun établi sur 300 appels. Le tableau donne ensuite le nombre de scénarios plus rapides et la variation médiane entre scénarios.

| Cible | P50 plus bas | Δ médian | P95 plus bas | Δ médian | P99 plus bas | Δ médian |
|---|---|---|---|---|---|---|
| WebAssembly SIMD | 6/13 | +0,7 % | 3/13 | +4,2 % | 2/13 | +8,7 % |
| Windows x64 | 5/11 | +1,2 % | 4/11 | +3,1 % | 1/11 | +7,1 % |
| Linux x64 | 5/11 | +0,4 % | 6/11 | −0,6 % | 4/11 | +0,2 % |
| Linux ARM64 | 7/11 | −0,8 % | 5/11 | +0,1 % | 5/11 | +1,9 % |
| macOS Intel | 2/11 | +23,5 % | 3/11 | +30,5 % | 3/11 | +15,3 % |
| macOS Apple Silicon | 3/11 | +8,7 % | 0/11 | +163,9 % | 0/11 | +163,0 % |

## Références MATLAB, Simulink et Simscape

[MATLAB R2025b Update 7 sur Linux x64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51113427810) fournit les références. Chaque cellule compare la médiane et le P95 en millisecondes sur 31 mesures. Les campagnes antérieures n’ont pas le même hôte garanti.

Sur les 16 scripts de cette campagne, le moteur Rust seul affiche une médiane et un P95 plus faibles que MATLAB dans les 16 cas. Les modes natif et automatique comptent chacun 13 médianes et 13 P95 plus faibles. Pour le portable, ces nombres sont 13 et 6. Les scripts sont courts et le moteur ne couvre qu’une partie du langage. Ces résultats ne permettent pas de classer les environnements sur des projets complets.

| Script | MATLAB | Rust | Auto | Natif | WASM |
|---|---|---|---|---|---|
| matrix | 0,373 / 0,4215 | 0,02445 / 0,04608 | 0,05455 / 0,07925 | 0,04038 / 0,06378 | 0,05765 / 0,08849 |
| large | 1,561 / 1,607 | 0,1455 / 0,1676 | 0,05979 / 0,072 | 0,04213 / 0,05641 | 0,04762 / 0,0589 |
| power | 0,086 / 0,1035 | 0,009654 / 0,01002 | 0,05621 / 0,07012 | 0,05116 / 0,06576 | 0,04696 / 0,05789 |
| fourier | 0,178 / 0,208 | 0,06269 / 0,07494 | 0,2341 / 0,4276 | 0,2101 / 0,3026 | 0,2853 / 0,6115 |
| filtering | 0,362 / 0,398 | 0,1613 / 0,1927 | 0,4392 / 0,6098 | 0,4299 / 0,5815 | 0,3921 / 0,7885 |
| singular | 0,115 / 0,148 | 0,003508 / 0,003722 | 0,03431 / 0,06382 | 0,05494 / 0,087 | 0,03998 / 0,06845 |
| response | 1,601 / 1,875 | 0,05658 / 0,06449 | 0,1538 / 0,2438 | 0,1596 / 0,2986 | 0,1298 / 1,109 |
| simulation | 68,73 / 72,88 | 0,01947 / 0,02225 | 0,1668 / 0,373 | 0,1231 / 0,2655 | 0,1076 / 0,1904 |
| drift | 0,756 / 0,8275 | 0,06778 / 0,08122 | 0,2045 / 0,333 | 0,2128 / 0,4953 | 0,3045 / 1,109 |
| sweep | 0,667 / 0,727 | 0,09 / 0,09968 | 0,204 / 0,3673 | 0,2119 / 0,3647 | 0,3343 / 1,272 |
| solve | 0,464 / 0,522 | 0,01525 / 0,01551 | 0,1202 / 0,2661 | 0,1238 / 0,2563 | 0,1213 / 1,011 |
| vector | 0,048 / 0,066 | 0,01053 / 0,01096 | 0,1078 / 0,3156 | 0,1462 / 0,354 | 0,1529 / 1,049 |
| changing | 0,693 / 0,737 | 0,1032 / 0,1137 | 0,2141 / 0,3514 | 0,2126 / 0,3364 | 0,3721 / 1,247 |
| primefft | 0,506 / 0,5585 | 0,02727 / 0,02767 | 0,135 / 0,2441 | 0,1317 / 0,2411 | 0,1606 / 1,167 |
| varysvd | 0,498 / 0,552 | 0,09193 / 0,1007 | 0,2172 / 0,3008 | 0,2015 / 0,2955 | 0,4453 / 0,7855 |
| rankpair | 0,676 / 0,7095 | 0,09238 / 0,1016 | 0,2027 / 0,3681 | 0,1951 / 0,3682 | 0,537 / 0,7772 |

Les quatre modes Linux (Rust, natif, automatique et portable) et les trois modes Windows (natif, automatique et portable) sont contrôlés séparément. Voici le périmètre des tests numériques.

| Référence | Comparaisons par mode | Résultat et limites |
|---|---:|---|
| Corpus principal | 412 cas, 95 978 valeurs | Écart maximal de 5,335 × 10⁻¹⁰ sur Linux. Chaque cas est jugé selon sa tolérance. |
| Horloges, RLC, thermique | 22 tableaux, 20 011 valeurs | Modèles antérieurs conservés. |
| [Interpolation](../test/parity/interp060.m) | 13 tableaux, 1 173 valeurs | Sept méthodes dont spline, PCHIP et Makima. Écart absolu maximal de 6,395 × 10⁻¹⁴ sur Linux. |
| [FFT inverse](../test/parity/fft060_cases.m) | 9 tableaux, 406 valeurs | Options de symétrie, pages, tailles choisies. Écart maximal de 7,106 × 10⁻¹⁵ sur Linux. |
| [Filtre discret](../test/parity/filter060.m) | 603 valeurs | Le modèle est construit et simulé par Simulink, puis son SLX est importé par MATLAB Free. Deux filtres en cascade avec états initiaux. Sur le VSIX Windows, le MDL et le SLX donnent les mêmes valeurs, à moins de 4,45 × 10⁻¹⁶ de Simulink. La démo hors ligne du pack inclut le SLX et les références MAT. Les 201 lignes de son CSV ont été vérifiées. |
| [Réseau électrothermique](../test/parity/joule060.m) | 2 tableaux, 16 016 valeurs | Deux tensions, huit colonnes et 1 001 instants par essai. Erreur maximale en température de 2,134 × 10⁻⁵ K pour un seuil de 10⁻⁴ K. |

Les quatre dernières lignes ajoutent 18 198 valeurs par mode aux suites existantes. Le contrôle [Simscape](simulation-060.md) utilise les capteurs de deux simulations d’un circuit câblé indépendamment du fichier MDL. Les énergies sont calculées à partir des mesures. L’import du SLX instrumenté n’est pas couvert. MATLAB signale une collision potentielle du nom filter dans les exemples lors du changement de répertoire.

MATLAB a relu [huit exports de matrices creuses](donnees-060.md). Le lecteur sur fichier a vérifié dix produits creux contre MATLAB. Les contrôles complémentaires couvrent 149 800 éléments par moteur, 395 480 valeurs par mode du banc indépendant et 45 cas de relais. Ces campagnes se recouvrent et leurs tailles ne constituent pas une estimation de la proportion de MATLAB prise en charge.

## Durées des workers

### P95 des étapes en microsecondes

| Scénario | Envoi | File | Préparation | Rust | Tubes | Décodage | Retour |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · columns055 | 60,05 → 52,1 | — | 10 → 10 | 176,1 → 147,1 | — | 18,05 → 18,05 | 80 → 85,1 |
| WebAssembly SIMD · bands | 61 → 54 | — | 10 → 10 | 264,1 → 223,5 | — | 19,05 → 19 | 72 → 73 |
| WebAssembly SIMD · primefft | 54,1 → 59,15 | — | 11 → 11 | 162 → 159,3 | — | 19,05 → 19 | 78,05 → 73,05 |
| Windows x64 · columns055 | 67,05 → 64,05 | 4 → 4 | 17,15 → 13,05 | 396,6 → 276 | 164,1 → 155,1 | 12,05 → 12 | 81 → 74,05 |
| Windows x64 · bands | 61,1 → 59,1 | 3,05 → 3 | 14 → 15 | 488 → 351,1 | 129,3 → 123 | 12 → 12 | 75,1 → 74,05 |
| Windows x64 · primefft | 60,05 → 53,05 | 3 → 3 | 12 → 11 | 78,05 → 79,05 | 129 → 119,3 | 11 → 11 | 64 → 59,05 |
| Linux x64 · columns055 | 39,05 → 32 | 2 → 2 | 11 → 10 | 147 → 67 | 89,05 → 73,05 | 9 → 8 | 43,05 → 40 |
| Linux x64 · bands | 36,05 → 32,05 | 2 → 2 | 11 → 11 | 102 → 87 | 82 → 68,05 | 9 → 8 | 40 → 40 |
| Linux x64 · primefft | 34 → 31,05 | 2 → 2 | 10 → 10 | 63 → 59 | 80,05 → 67 | 9 → 7,05 | 39 → 36,05 |
| Linux ARM64 · columns055 | 60 → 64,1 | 3 → 4 | 15 → 16 | 178,1 → 84,2 | 137,1 → 118,1 | 13 → 13 | 84 → 76 |
| Linux ARM64 · bands | 65,05 → 64,05 | 4 → 4 | 16 → 15 | 127,1 → 114 | 130,1 → 113,1 | 13 → 12 | 78 → 77 |
| Linux ARM64 · primefft | 58,05 → 55 | 4 → 3 | 14 → 13 | 88,05 → 89 | 125,2 → 106,1 | 13 → 12 | 65 → 67 |
| macOS Intel · columns055 | 497 → 354,7 | 22,25 → 34,25 | 88,05 → 85,5 | 809,7 → 628,6 | 1074 → 725,7 | 90,05 → 76,2 | 467,4 → 449,7 |
| macOS Intel · bands | 248 → 215,3 | 12 → 10 | 53,15 → 31,05 | 443,4 → 450,1 | 379,4 → 375,3 | 38 → 33,25 | 224,2 → 230,1 |
| macOS Intel · primefft | 255,8 → 216,1 | 9,05 → 9 | 55 → 37,05 | 217,2 → 208,1 | 438 → 350,2 | 27 → 25 | 256,3 → 234,5 |
| macOS Apple Silicon · columns055 | 78 → 74 | 9 → 9 | 30 → 34 | 238,2 → 214,1 | 223,4 → 194,6 | 33 → 28,05 | 112 → 115 |
| macOS Apple Silicon · bands | 99,1 → 93 | 11 → 10,05 | 41,05 → 37,05 | 328,1 → 287,1 | 297,1 → 260,1 | 39 → 38,05 | 155,3 → 140 |
| macOS Apple Silicon · primefft | 88,05 → 78,1 | 10 → 9 | 28,05 → 29 | 178 → 184,1 | 204,5 → 170,1 | 24,1 → 20 | 101 → 101,1 |

Les quantiles de chaque étape sont calculés séparément. Leur somme ne représente pas le P95 total.

### Où se concentrent les attentes lors des appels les plus longs ?

Le [profil instrumenté](../test/perf/tails056.cjs) conserve l’ordre des appels et de leurs étapes. Pour chaque série de 300 appels, on trie les durées totales et on compare les 15 appels les plus lents aux 150 appels centraux. On conserve les mêmes indices pour toutes les étapes de cette série. L’écart indiqué est la différence des moyennes des deux groupes, en µs, moyennée sur les trois campagnes. Le contrôle de la somme des étapes accepte 4 µs d’arrondi par appel. Chaque version a son propre classement.

| Édition | Cas | Surcroît 0.59 | Première contribution | Surcroît 0.60 | Première contribution |
|---|---|---:|---|---:|---|
| WebAssembly SIMD | bands | 418,7 | Calcul Rust (+217,3) | 169,0 | Calcul Rust (+98,3) |
| WebAssembly SIMD | columns055 | 276,4 | Calcul Rust (+171,2) | 144,5 | Calcul Rust (+63,7) |
| WebAssembly SIMD | primefft | 945,8 | Retour (+494,6) | 1681,5 | Calcul Rust (+952,2) |
| Windows x64 | bands | 505,8 | Calcul Rust (+190,2) | 500,0 | Envoi (+158,1) |
| Windows x64 | columns055 | 529,3 | Tubes et attente (+179,4) | 382,6 | Tubes et attente (+152,1) |
| Windows x64 | primefft | 272,2 | Tubes et attente (+107,6) | 365,8 | Tubes et attente (+172,9) |
| Linux x64 | bands | 321,5 | Tubes et attente (+138,4) | 271,0 | Tubes et attente (+181,4) |
| Linux x64 | columns055 | 195,7 | Tubes et attente (+56,1) | 154,8 | Tubes et attente (+65,3) |
| Linux x64 | primefft | 250,6 | Tubes et attente (+102,3) | 131,7 | Tubes et attente (+39,6) |
| Linux ARM64 | bands | 295,3 | Envoi (+128,4) | 142,5 | Tubes et attente (+57,7) |
| Linux ARM64 | columns055 | 152,7 | Tubes et attente (+81,2) | 120,5 | Tubes et attente (+48,6) |
| Linux ARM64 | primefft | 145,7 | Envoi (+51,0) | 164,4 | Retour (+67,4) |
| macOS Intel | bands | 947,7 | Tubes et attente (+431,1) | 1001,5 | Tubes et attente (+421,5) |
| macOS Intel | columns055 | 2673,2 | Tubes et attente (+954,6) | 2520,5 | Tubes et attente (+946,1) |
| macOS Intel | primefft | 899,5 | Tubes et attente (+370,6) | 1028,2 | Tubes et attente (+388,0) |
| macOS Apple Silicon | bands | 997,5 | Tubes et attente (+364,3) | 1002,7 | Tubes et attente (+292,8) |
| macOS Apple Silicon | columns055 | 571,6 | Tubes et attente (+226,1) | 646,4 | Tubes et attente (+254,2) |
| macOS Apple Silicon | primefft | 561,6 | Tubes et attente (+213,2) | 567,0 | Calcul Rust (+183,3) |

Une contribution élevée peut correspondre à un seul appel très long. Le temps attribué aux tubes inclut les attentes autour du processus natif. Une interruption système peut affecter toute étape, y compris le calcul. Ces montants ne sont donc pas une estimation du temps CPU ni une explication causale de la variation du P95 entre versions.

### Mémoire de Node et démarrage à froid

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,63 → 45,68 | 77,71 → 77,63 | 49,38 → 51,08 |
| Windows x64 | 46,02 → 46 | 60,14 → 60,06 | 48,28 → 46,71 |

### Latences par scénario du worker

| Worker en µs | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 54 → 54 | +0,0 % | 87 → 88 | +2,3 % | −4,6 % | 3132 → 3121 |
| WebAssembly SIMD · Puissance matricielle | 54 → 54 | +0,0 % | 85,05 → 88,05 | +3,5 % | −2,7 % | 718 → 825 |
| WebAssembly SIMD · SVD fixe | 56 → 56 | +0,0 % | 79,1 → 82,05 | +1,9 % | −0,9 % | 790 → 813 |
| WebAssembly SIMD · Produit à trois bandes variables | 239 → 215 | −9,3 % | 355 → 327 | −7,9 % | −7,2 % | 4351 → 4613 |
| WebAssembly SIMD · FFT complexe 997 | 161 → 160 | −0,6 % | 266 → 259,1 | +2,6 % | −3,6 % | 1,03e+04 → 5656 |
| WebAssembly SIMD · Trois colonnes variables à droite | 173 → 161 | −6,9 % | 273 → 251 | −8,0 % | −5,8 % | 3229 → 4859 |
| Windows x64 · Produit 256 × 256 | 58 → 58 | +0,0 % | 96 → 92,05 | −4,1 % | −8,0 % | 2029 → 1948 |
| Windows x64 · Puissance matricielle | 56 → 56 | +0,0 % | 88,05 → 88,05 | +0,0 % | −4,5 % | 1275 → 691 |
| Windows x64 · SVD fixe | 59 → 59 | +0,0 % | 92,05 → 91,05 | −1,1 % | +0,9 % | 568 → 569 |
| Windows x64 · Produit à trois bandes variables | 498 → 486 | −1,8 % | 751 → 603 | −18,2 % | −19,8 % | 7109 → 2866 |
| Windows x64 · FFT complexe 997 | 200 → 196 | −3,2 % | 294 → 277 | −5,6 % | −5,1 % | 2506 → 1015 |
| Windows x64 · Trois colonnes variables à droite | 466 → 394 | −14,8 % | 610,1 → 517 | −16,7 % | −14,2 % | 4462 → 6577 |
| Linux x64 · Produit 256 × 256 | 31 → 33 | +0,0 % | 46 → 47 | +2,2 % | +7,6 % | 1786 → 1724 |
| Linux x64 · Puissance matricielle | 32 → 31 | +0,0 % | 42,05 → 42 | +0,0 % | −7,2 % | 556 → 1216 |
| Linux x64 · SVD fixe | 28 → 32 | +3,2 % | 40,05 → 39,05 | −2,5 % | −18,7 % | 591 → 520 |
| Linux x64 · Produit à trois bandes variables | 282 → 275 | −2,8 % | 346 → 338 | −2,5 % | +2,9 % | 5043 → 788 |
| Linux x64 · FFT complexe 997 | 131 → 127 | −3,3 % | 181 → 170 | −6,1 % | +3,1 % | 1651 → 5943 |
| Linux x64 · Trois colonnes variables à droite | 205 → 141 | −28,8 % | 259,1 → 182 | −31,3 % | −31,2 % | 2707 → 3748 |
| Linux ARM64 · Produit 256 × 256 | 54 → 54 | +0,0 % | 74 → 73 | −1,4 % | −6,9 % | 1864 → 1779 |
| Linux ARM64 · Puissance matricielle | 52 → 52 | +0,0 % | 64 → 62 | −2,9 % | −16,1 % | 616 → 682 |
| Linux ARM64 · SVD fixe | 52 → 53 | +0,0 % | 64 → 64 | +0,0 % | −11,6 % | 656 → 718 |
| Linux ARM64 · Produit à trois bandes variables | 402 → 370,5 | −5,4 % | 481 → 459 | −3,0 % | −7,4 % | 3906 → 4278 |
| Linux ARM64 · FFT complexe 997 | 248 → 243 | −2,0 % | 300 → 288,1 | −4,0 % | −6,1 % | 2320 → 891 |
| Linux ARM64 · Trois colonnes variables à droite | 334 → 258 | −22,8 % | 409 → 324 | −23,4 % | −17,2 % | 6817 → 6978 |
| macOS Intel · Produit 256 × 256 | 207 → 210 | +1,4 % | 316 → 310 | +3,4 % | +7,3 % | 3695 → 3952 |
| macOS Intel · Puissance matricielle | 268 → 270 | +0,7 % | 506,1 → 543,5 | +7,4 % | −13,4 % | 1,564e+04 → 4,079e+05 |
| macOS Intel · SVD fixe | 241,5 → 238 | +0,0 % | 693,3 → 822 | +2,0 % | +11,6 % | 1,254e+05 → 4,125e+04 |
| macOS Intel · Produit à trois bandes variables | 1001 → 931,5 | −6,1 % | 2022 → 1890 | −6,5 % | −6,3 % | 7,047e+04 → 1,687e+05 |
| macOS Intel · FFT complexe 997 | 598,5 → 581,5 | −5,4 % | 909,3 → 860 | −5,4 % | −3,4 % | 7557 → 1,078e+04 |
| macOS Intel · Trois colonnes variables à droite | 796 → 734,5 | −7,7 % | 1412 → 1400 | −9,7 % | −4,4 % | 3,087e+04 → 2,967e+04 |
| macOS Apple Silicon · Produit 256 × 256 | 22 → 23 | +4,5 % | 86 → 89 | +0,0 % | −4,5 % | 1794 → 1250 |
| macOS Apple Silicon · Puissance matricielle | 28 → 28,5 | +1,8 % | 118 → 125 | +5,9 % | −10,6 % | 1951 → 3430 |
| macOS Apple Silicon · SVD fixe | 27 → 28 | +3,7 % | 134 → 137 | +4,7 % | −15,5 % | 1343 → 2466 |
| macOS Apple Silicon · Produit à trois bandes variables | 253 → 223 | −7,7 % | 753 → 675 | −9,2 % | +10,1 % | 3463 → 1,272e+04 |
| macOS Apple Silicon · FFT complexe 997 | 203 → 186 | −5,2 % | 581,2 → 573 | −4,9 % | −12,0 % | 3767 → 2923 |
| macOS Apple Silicon · Trois colonnes variables à droite | 200 → 180 | −8,1 % | 560 → 523 | −5,5 % | −0,7 % | 6861 → 5090 |

## Reproduction et contrôle des paquets

[Code 86f89ef](https://github.com/MariusYvard/matlab-free-vscode/commit/86f89ef62de79e810838e0b9ac15021322892415) · [Compilation 0.59](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51082092226) · [Compilation 0.60](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51113427950) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51115636532) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51115663072) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51115697016)

Les trois campagnes portent sur les mêmes deux builds. Pour les tâches Apple Silicon, GitHub a signalé un manque de capacité avant l’attribution de la machine. Les trois campagnes ont abouti aux tentatives 8, 2 et 4 respectivement. Les mesures de la première campagne sur Apple Silicon datent du 23 décembre. Les 39 archives GitHub ont été contrôlées par SHA-256, ainsi que l’identité des moteurs chronométrés et des moteurs des VSIX. Le rapport contient 4 104 séries du bilan courant et 1 392 séries archivées.

Les six paquets GitHub passent le contrôle des manifestes et des empreintes. Les contrôles automatisés totalisent 389 tests Rust, 208 succès par édition native et 205 succès dans l’édition portable avec trois cas réservés au natif. Le build local GNU et WASM a obtenu les mêmes comptes avec Clippy et le formatage validés. Les exécutables et les modules WASM locaux diffèrent des artefacts hébergés. Pour les deux paquets reconstruits, les autres différences de contenu se limitent aux fins de lignes.

Sur Windows, 17 profils isolés couvrent notamment les commandes, les points d’arrêt, les modifications à l’arrêt, la restauration, l’arrêt et la reprise, les classes, les matrices creuses et Test Explorer (24 tests sur 24 par mode). Deux autres profils ont vérifié le zoom X, les angles et repères 3D, la comparaison du Scope et la présence de 12 lignes dans le panneau de sortie après envoi en rafale. Les cinq replis WASM intégrés ont rejoué les contrôles numériques. Les avertissements de fermeture restent à surveiller. Un profil de projet portable émet DisposableStore. Trois des cinq profils sans extension émettent MessagePortProtocolServer. Les messages sont différents. Tous les hôtes ont quitté avec le code 0.

Le pack contient trois scripts, trois modèles MDL, le SLX issu de Simulink et son fichier MAT de référence. Sur Windows, les sept exemples ont été exécutés dans le worker natif Windows et dans chacun des six workers forcés en mode portable. Les 49 essais vérifient la sauvegarde des variables dans un fichier MAT ou la présence de signaux finis du nombre de points attendu. Les deux exemples de filtres sont comparés aux 603 valeurs de Simulink à chaque passage.

Les empreintes correspondent aux six VSIX des artefacts du workflow de compilation. Les rapports et jeux de mesures sont fournis séparément. Aucun tag de publication ni publication sur le Marketplace.

| VSIX | SHA-256 |
|---|---:|
| matlab-free-vscode-0.60.0.vsix | 99003bb7d9cd285eb65fa1c78f5b0725b2aedec7323c666abb3baa4979eb37a7 |
| matlab-free-vscode-darwin-arm64-0.60.0.vsix | 3e97cc5fd1c1c99954aeb33a782d02893395f2373b039d2a7d9a90fc57758098 |
| matlab-free-vscode-darwin-x64-0.60.0.vsix | 33fd32c23e4e1bf3717b20058b11429515aa49673350058ded204622b0e36e5e |
| matlab-free-vscode-linux-arm64-0.60.0.vsix | cb0c953cb4ca1a0d70836c5e5501606c521788b2f65bbbc63d5deec138d9103c |
| matlab-free-vscode-linux-x64-0.60.0.vsix | 197a1b0570ccea9af029b6a8d445a958be358dcfaac456bbd6e1924a9a58e646 |
| matlab-free-vscode-win32-x64-0.60.0.vsix | 38b4c179cfef7dabfb9c45c92be716adaed691ccc357ae6c638fed9c5841015c |

## Six priorités proposées pour la 0.61

1. **FFT complexe**. Comparer les deux versions en MFV2 sur les cinq machines natives, avec compteurs de changements de contexte, occupation des tubes et 1 000 requêtes par scénario. Conserver les sorties binaires comme preuve.
2. **Matrices**. Étendre l’écriture sans recopies aux affectations par blocs et aux tableaux nD avec tests d’alias, d’erreur et de retour arrière.
3. **VS Code et WASM**. Chronométrer l’apparition du dernier caractère par lot et comparer les P99 de rendu sur des scripts courts, des scripts modifiés et des sessions longues.
4. **Figures**. Permettre le choix explicite de la voie de référence, lier les axes Y par groupe, propager les unités des scripts aux exports et vérifier les annonces de valeurs avec NVDA.
5. **MATLAB**. Étendre les contrôles aux méthodes d’instance exécutables et aux produits creux par blocs de colonnes. Vérifier la parité sur des projets à espaces de noms imbriqués.
6. **Simulink et Simscape**. Ajouter les coefficients sur ports et la réinitialisation des filtres. Importer les capteurs et convertisseurs physiques du SLX instrumenté puis valider un montage à deux masses soumis à un échelon de tension.
