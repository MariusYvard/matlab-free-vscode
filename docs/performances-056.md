# Mesures locales · MATLAB Free 0.56.0

[Rapport interactif autonome](performances-056.html) · [Séries brutes et empreintes](benchmark-056.json) · [Notes de version](version-056.md)

22 décembre 2026 · A désigne la 0.55 et B la 0.56. Les deux éditions disponibles ont été mesurées sur le même poste Windows. La référence principale utilise les paquets 0.55 dont les six SHA-256 ont été revérifiés contre le reçu Marketplace. La comparaison GNU complémentaire recompile le moteur 0.55 du commit deb1e25 avec la même chaîne que le moteur local 0.56. Le binaire Windows publié et le binaire local ont des conditions de construction différentes. Aucune valeur Linux ou macOS de la 0.56 n’est extrapolée.

Les quatre campagnes alternent l’ordre des versions à chaque paire. Les quatre passages du dernier lot ont été lancés après la compilation et les suites Node. Le démarrage séquentiel des exécutables de test Rust continuait en arrière-plan. Cette charge résiduelle peut perturber les maxima. Les trois derniers passages permettent un contrôle de sensibilité. Chaque temps A ou B est la médiane des quantiles des campagnes. Chaque Δ est la médiane des écarts relatifs appariés par campagne. Il peut donc différer du rapport des colonnes A et B. Le maximum est le maximum observé tous passages confondus. Aucune valeur extrême écartée. Une diminution de temps n’établit pas à elle seule une amélioration reproductible.

## Ce que les mesures permettent de conclure

Les temps sont exprimés relativement à la 0.55. Une baisse est favorable. Les séries « Isolé » correspondent aux passages après arrêt des autres tests de cette recette. Les quatre campagnes initiales sont conservées plus bas. Les séries à entrée identique mesurent la réutilisation de la réponse. Les séries à source modifiée empêchent cette réutilisation, sans neutraliser les caches internes.

| Cas à chaud | Natif médiane / P95 / P99 | Portable médiane / P95 / P99 | Natif / portable P95 avec source modifiée |
|---|---:|---:|---:|
| Produit 256 × 256 | −83,3 / −72,7 / −65,7 % | −78,5 / −65,0 / −57,9 % | −12,5 / −4,2 % |
| Puissance | −78,0 / −70,8 / −67,1 % | −47,5 / −49,6 / −38,9 % | −1,3 / +2,6 % |
| SVD | −63,3 / −66,0 / −60,8 % | −40,0 / −42,8 / −36,9 % | −1,6 / −1,1 % |

Même sur entrée identique, la pire durée observée peut augmenter. Sur les trois passages isolés, le produit natif passe de 1,994 à 2,393 ms au maximum. Sur les quatre campagnes initiales, il passe de 21,335 à 30,487 ms. Le cas à trois bandes atteint 93,401 ms sur ces campagnes. Le rapport permet de comparer ces séries individuellement.

Sur les 5 % de requêtes instrumentées les plus lentes des trois passages isolés, les médianes de temps pour la SVD native sont de 33 µs dans Rust et 163 µs dans les tubes et l’attente. Pour les trois bandes natives, les chiffres correspondants sont de 731 et 212 µs. Sur la FFT 997 native, le retour au client prend 425 µs contre 101 µs de calcul. Le travail dominant dépend donc du scénario. Ces mesures n’identifient pas un GC, un pilote ou un processus responsable.

**Matrice.** Les trois colonnes donnent un gain médian direct dans les 18 contrôles après correction. Face à la 0.55 publiée, il atteint 18,6 % en natif et 9,3 % en portable. À compilation GNU identique, le gain médian est de 14,0 % et le P95 augmente de 6,5 %. À 16 lignes dispersées, la stratégie automatique gagne encore 31,2 % et 46,8 % face à l’éviction du cache sur le carré de 128. À 24 lignes, elle perd 48,3 % et 17,8 %. Le chemin automatique refait alors tout le produit. Ces données soutiennent le plafond de 16 sans établir un seuil optimal universel.

**Trois bandes et simulation.** La régression des trois bandes n’est pas résolue sur tous les chemins. En direct, la médiane des six contrôles évolue de −1,1 % en natif, +0,5 % en portable et +4,4 % en GNU homogène. Sur les trois passages isolés avec worker, les médianes changent de +3,4 % et −0,9 %. La simulation à horizon variable avec worker varie de +3,1 % et −1,8 % en médiane, de −1,6 % et +10,4 % au P95. En portable direct, la médiane baisse de 5,5 % et le P95 de 10,5 %. Les gains précédents ne sont donc pas préservés uniformément.

**FFT.** Sur les trois contrôles isolés, 11 des 16 FFT vectorielles portables progressent en médiane et 15 au P95. En natif, les chiffres sont 6 et 7 sur 13 cas strictement comparables au binaire publié, puis 10 et 10 sur 16 à compilation GNU identique. Pour l’axe non contigu, la médiane baisse de 15,1 % en natif et 13,5 % en portable face aux binaires publiés. Le contrôle avec deux compilations GNU donne +0,8 % en médiane et −11,0 % au P95. La FFT complexe 4 096 prend 9,1 % de plus en natif et 4,2 % de plus en portable face aux éditions publiées. Pour le cas complexe 2 048 natif, les +20,1 % des quatre premières campagnes deviennent −3,0 % sur les trois autres. La charge et les conditions de compilation limitent l’interprétation.

**Seize scripts.** Le tableau compte les scénarios où la médiane des trois écarts appariés est favorable, en médiane puis au P95. Les deux colonnes portent sur la comparaison 0.56 contre 0.55 sur Windows. Elles ne mesurent pas de victoire sur MATLAB.

| Mode | Première série, médiane / P95 | Contrôle isolé, médiane / P95 |
|---|---:|---:|
| Rust seul GNU | 9 / 6 | 11 / 13 |
| Automatique | 6 / 5 | 6 / 5 |
| Natif avec worker | 4 / 4 | 8 / 7 |
| Portable avec worker | 7 / 5 | 9 / 9 |

Les seize scripts sont exécutés en lots entiers. Le nombre de médianes favorables du worker natif va de 3 à 15 selon la paire isolée. Les chronométrages à alternance par appel sont plus adaptés pour étudier une petite régression. L’automatique et les P95 des solveurs restent à travailler. Sur le solveur isolé, les P95 varient de −20,2 % en natif, +80,2 % en portable et +46,6 % en automatique.

**Hôte.** Dans VS Code, la section avec affichage présente un P95 portable de 25,15 ms contre 5,42 ms au premier passage. Les deux autres paires donnent 16,28 contre 13,83 puis 6,95 contre 13,60 ms. Le premier écart ne se reproduit pas avec la même amplitude. La médiane des écarts de P95 reste à +17,8 % en portable et −38,8 % en natif. Le natif atteint pourtant 137,0 ms sur une commande. Sur la section silencieuse, les P95 varient de +113,7 % en natif et +8,9 % en portable. La session pouvait déjà réutiliser sa réponse en 0.55. L’amélioration des temps du worker seul ne suffit pas à garantir la fluidité de l’éditeur.

## 1 000 appels à chaud par campagne · microsecondes

Les trois premiers scripts sont identiques d’un appel au suivant et bénéficient de la réutilisation de la réponse du worker. Les trois suivants modifient une donnée. Le lancement, les lectures de vérification et le rendu sont hors fenêtre. Voir le [protocole](workers-056.md).

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · Produit 256 × 256 | 430 → 84,5 | -81,0 % | 848,075 → 279,675 | -67,5 % | -46,7 % | 21335 → 30487 |
| Windows x64 · Puissance matricielle | 347,5 → 84,25 | -75,4 % | 1094,2 → 1033,8 | -31,3 % | -12,5 % | 5953 → 7909 |
| Windows x64 · SVD fixe | 234,5 → 69,5 | -70,3 % | 547,6 → 256,275 | -54,2 % | -3,7 % | 11706 → 24695 |
| Windows x64 · Produit à trois bandes variables | 926 → 900,5 | -2,2 % | 1989,3 → 1740,7 | -10,0 % | -8,2 % | 62564 → 93401 |
| Windows x64 · FFT complexe 997 | 365 → 354 | -4,7 % | 603,1 → 612,05 | +1,4 % | -4,5 % | 20787 → 24841 |
| Windows x64 · Trois colonnes variables à droite | 930,75 → 855 | -7,2 % | 2712,075 → 2568,1 | -10,0 % | +6,8 % | 27574 → 46907 |
| WebAssembly SIMD · Produit 256 × 256 | 444 → 104 | -76,6 % | 1949,2 → 560,125 | -72,0 % | -57,0 % | 38238 → 47765 |
| WebAssembly SIMD · Puissance matricielle | 147,75 → 67 | -53,5 % | 939,25 → 518,225 | -44,5 % | -6,8 % | 8091 → 8280 |
| WebAssembly SIMD · SVD fixe | 130,5 → 69,5 | -45,0 % | 389,15 → 230,575 | -39,9 % | -21,8 % | 3903 → 3390 |
| WebAssembly SIMD · Produit à trois bandes variables | 421 → 417,5 | -1,5 % | 736,75 → 781,425 | +1,4 % | +14,0 % | 13615 → 13275 |
| WebAssembly SIMD · FFT complexe 997 | 229,25 → 226,5 | -1,9 % | 590,375 → 589,375 | -2,6 % | +4,6 % | 4486 → 11718 |
| WebAssembly SIMD · Trois colonnes variables à droite | 401 → 377 | -5,6 % | 791,85 → 795,575 | -1,3 % | -1,2 % | 7715 → 6750 |

### Sensibilité à la charge

| Cas | Δ P95 dans chaque campagne, de 1 à 4 | Δ P95 médian, campagnes 2 à 4 |
|---|---|---:|
| Windows x64 · Produit 256 × 256 | -5,5 % / -75,8 % / -70,7 % / -64,3 % | -70,7 % |
| Windows x64 · Puissance matricielle | -13,0 % / -70,6 % / -49,6 % / +43,6 % | -49,6 % |
| Windows x64 · SVD fixe | -46,5 % / -65,4 % / -62,0 % / +5,9 % | -62,0 % |
| Windows x64 · Produit à trois bandes variables | -13,8 % / -8,4 % / -11,5 % / -0,5 % | -8,4 % |
| Windows x64 · FFT complexe 997 | +7,3 % / -2,0 % / -2,3 % / +4,9 % | -2,0 % |
| Windows x64 · Trois colonnes variables à droite | -7,3 % / -12,6 % / -17,3 % / +2,2 % | -12,6 % |
| WebAssembly SIMD · Produit 256 × 256 | -69,3 % / -76,4 % / -8,6 % / -74,8 % | -74,8 % |
| WebAssembly SIMD · Puissance matricielle | -49,1 % / -31,2 % / -60,6 % / -39,8 % | -39,8 % |
| WebAssembly SIMD · SVD fixe | -37,9 % / -41,9 % / -44,3 % / -37,3 % | -41,9 % |
| WebAssembly SIMD · Produit à trois bandes variables | +0,5 % / +9,8 % / +2,3 % / -3,2 % | +2,3 % |
| WebAssembly SIMD · FFT complexe 997 | -4,9 % / -0,3 % / +7,1 % / -9,2 % | -0,3 % |
| WebAssembly SIMD · Trois colonnes variables à droite | +6,1 % / +3,3 % / -10,5 % / -5,9 % | -5,9 % |

## Trois passages de contrôle après les autres tests · microsecondes

Ces séries de 1 000 observations ont été relancées après la fin des tests Rust, des sessions VS Code et de la recette graphique. Elles emploient les mêmes paquets et le même protocole. Les autres processus du poste ne sont pas contrôlés. Les quatre séries précédentes restent séparées.

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · Produit 256 × 256 | 235 → 38 | -83,3 % | 518 → 141,05 | -72,7 % | -65,7 % | 1994 → 2393 |
| Windows x64 · Puissance matricielle | 147 → 32 | -78,0 % | 384,25 → 112,05 | -70,8 % | -67,1 % | 1548 → 700 |
| Windows x64 · SVD fixe | 79 → 29 | -63,3 % | 241,05 → 82 | -66,0 % | -60,8 % | 1752 → 1494 |
| Windows x64 · Produit à trois bandes variables | 583 → 603 | +3,4 % | 846,4 → 877 | -2,7 % | -7,9 % | 4090 → 2154 |
| Windows x64 · FFT complexe 997 | 316 → 317 | -0,9 % | 740 → 754,05 | +4,2 % | -3,7 % | 19040 → 15469 |
| Windows x64 · Trois colonnes variables à droite | 726 → 676,5 | -9,6 % | 1397,1 → 1138,35 | -15,4 % | -9,7 % | 31129 → 22860 |
| WebAssembly SIMD · Produit 256 × 256 | 293 → 63 | -78,5 % | 584,15 → 170,05 | -65,0 % | -57,9 % | 7258 → 3752 |
| WebAssembly SIMD · Puissance matricielle | 61 → 32 | -47,5 % | 224,1 → 113 | -49,6 % | -38,9 % | 1310 → 1137 |
| WebAssembly SIMD · SVD fixe | 75 → 45 | -40,0 % | 280 → 146 | -42,8 % | -36,9 % | 2519 → 2485 |
| WebAssembly SIMD · Produit à trois bandes variables | 287,5 → 285 | -0,9 % | 526,05 → 526,2 | +0,0 % | -11,9 % | 7474 → 7464 |
| WebAssembly SIMD · FFT complexe 997 | 151,5 → 148 | +0,0 % | 352,05 → 356,2 | +0,9 % | +2,6 % | 1699 → 4162 |
| WebAssembly SIMD · Trois colonnes variables à droite | 266 → 251 | -6,4 % | 536,05 → 509,15 | -5,0 % | +14,9 % | 8434 → 11433 |

### Contrôle après les autres tests avec source modifiée

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · Produit 256 × 256 | 411 → 387 | -5,8 % | 607,15 → 561,1 | -12,5 % | -4,3 % | 3431 → 2089 |
| Windows x64 · Puissance matricielle | 211,5 → 201 | -5,9 % | 421,35 → 439,05 | -1,3 % | +3,7 % | 6546 → 1138 |
| Windows x64 · SVD fixe | 120 → 117 | -1,7 % | 317,15 → 287,05 | -1,6 % | +1,8 % | 1369 → 1461 |
| Windows x64 · Produit à trois bandes variables | 792 → 891 | +11,7 % | 1081,7 → 1205,4 | +10,7 % | +12,1 % | 2707 → 4224 |
| Windows x64 · FFT complexe 997 | 372,5 → 377,5 | -1,6 % | 665,45 → 649,05 | -2,5 % | -5,7 % | 6268 → 9074 |
| Windows x64 · Trois colonnes variables à droite | 823 → 712 | -17,0 % | 1214,75 → 979,35 | -19,1 % | -18,9 % | 4469 → 3479 |
| WebAssembly SIMD · Produit 256 × 256 | 406 → 400,5 | -1,7 % | 638,05 → 611,05 | -4,2 % | -6,1 % | 2526 → 1611 |
| WebAssembly SIMD · Puissance matricielle | 160,5 → 152,5 | -7,4 % | 358,15 → 367,4 | +2,6 % | -28,6 % | 3745 → 626 |
| WebAssembly SIMD · SVD fixe | 127 → 136 | -5,1 % | 392,1 → 358,7 | -1,1 % | +41,3 % | 2715 → 4438 |
| WebAssembly SIMD · Produit à trois bandes variables | 292,5 → 299 | +0,5 % | 534,3 → 558,2 | +4,5 % | +6,2 % | 2311 → 2049 |
| WebAssembly SIMD · FFT complexe 997 | 228,5 → 233,5 | -1,6 % | 505,2 → 527,3 | +1,2 % | -1,7 % | 6934 → 4485 |
| WebAssembly SIMD · Trois colonnes variables à droite | 287 → 268,5 | -7,8 % | 560 → 536,75 | -4,2 % | +2,7 % | 2027 → 2888 |

## Source renouvelée et instrumentation · microsecondes

Les séries suivantes forcent l’appel au moteur, avec 300 observations par version et campagne. La réutilisation de sous-expressions numériques reste possible. L’instrumentation ajoute un en-tête natif et des timestamps. On ne peut pas attribuer toute différence avec la série précédente à un unique cache.

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · Produit 256 × 256 | 635 → 611,5 | -3,1 % | 1438,5 → 1371,075 | -5,5 % | +10,6 % | 34874 → 33883 |
| Windows x64 · Puissance matricielle | 422,5 → 420,75 | +1,0 % | 628,3 → 663,575 | +6,0 % | +3,3 % | 11076 → 13096 |
| Windows x64 · SVD fixe | 357,5 → 332,75 | -4,4 % | 585,725 → 585,55 | -0,0 % | +5,5 % | 13591 → 24710 |
| Windows x64 · Produit à trois bandes variables | 1160,5 → 1117 | -0,2 % | 2863,35 → 3392,425 | +4,3 % | +5,3 % | 24316 → 32814 |
| Windows x64 · FFT complexe 997 | 465 → 450 | -3,0 % | 965,5 → 1091,05 | -2,4 % | +32,9 % | 32108 → 19376 |
| Windows x64 · Trois colonnes variables à droite | 1031,75 → 927,25 | -5,7 % | 1594,025 → 1388,25 | -8,2 % | -6,4 % | 3971 → 4919 |
| WebAssembly SIMD · Produit 256 × 256 | 577 → 572,25 | -1,4 % | 2120,175 → 2394,7 | +6,8 % | +2,4 % | 43124 → 46265 |
| WebAssembly SIMD · Puissance matricielle | 222,25 → 208,5 | -5,6 % | 998,25 → 993 | -2,6 % | +0,1 % | 15505 → 15203 |
| WebAssembly SIMD · SVD fixe | 181,25 → 175,75 | -3,2 % | 542,275 → 484,625 | -8,3 % | -37,5 % | 6653 → 6798 |
| WebAssembly SIMD · Produit à trois bandes variables | 499,5 → 493,5 | -0,6 % | 1553,2 → 1562,25 | +1,7 % | -11,8 % | 17722 → 6844 |
| WebAssembly SIMD · FFT complexe 997 | 264 → 267,75 | -0,8 % | 539,15 → 473,55 | -8,8 % | +10,6 % | 2156 → 7060 |
| WebAssembly SIMD · Trois colonnes variables à droite | 448 → 423,25 | -5,2 % | 842,225 → 939,25 | +7,5 % | -13,8 % | 26058 → 36004 |

### Où passent les requêtes lentes de la 0.56

Pour les 5 % d’appels les plus lents de chaque campagne, le tableau donne la médiane des durées observées pendant les mêmes requêtes. Envoi et retour comprennent l’ordonnancement. La mesure IPC comprend les tubes et l’attente hors calcul. Une valeur absente correspond à une étape sans mesure séparée.

| Édition et cas | Envoi | File | Entrée | Rust | IPC | Décodage | Retour |
|---|---:|---:|---:|---:|---:|---:|---:|
| Windows x64 · Produit 256 × 256 | 98,5 | 7 | 31,5 | 288 | 195,5 | 45,5 | 1578 |
| Windows x64 · Puissance matricielle | 81,5 | 7 | 30 | 124 | 230,5 | 48,5 | 211,5 |
| Windows x64 · SVD fixe | 88,5 | 7 | 32 | 47 | 218 | 48 | 153,5 |
| Windows x64 · Produit à trois bandes variables | 104 | 8 | 31,5 | 940,5 | 279,5 | 48,5 | 2750,5 |
| Windows x64 · FFT complexe 997 | 95 | 8 | 31,5 | 116 | 228 | 46 | 1104,5 |
| Windows x64 · Trois colonnes variables à droite | 84 | 7 | 29 | 641 | 281 | 51 | 463,5 |
| WebAssembly SIMD · Produit 256 × 256 | 437,5 | — | 31 | 357 | — | 54 | 928 |
| WebAssembly SIMD · Puissance matricielle | 648,5 | — | 35 | 104,5 | — | 52,5 | 775 |
| WebAssembly SIMD · SVD fixe | 163 | — | 30,5 | 80,5 | — | 40,5 | 205 |
| WebAssembly SIMD · Produit à trois bandes variables | 100 | — | 32 | 355 | — | 58 | 383,5 |
| WebAssembly SIMD · FFT complexe 997 | 84,5 | — | 31 | 182,5 | — | 47 | 149 |
| WebAssembly SIMD · Trois colonnes variables à droite | 193 | — | 30,5 | 282,5 | — | 57 | 149 |

## Produits denses et FFT · millisecondes

Le banc supplémentaire compte 60 scénarios avec 5 préchauffages et 40 mesures. Les cas au-delà de 256 lignes sont rectangulaires pour respecter le budget du moteur. La version native directe inclut les tubes. [Hypothèses matrices](matrices-056.md) · [Hypothèses FFT](fft-056.md).

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · position-first | 0,5974 → 0,5111 | -13,7 % | 0,7652 → 0,6658 | -14,1 % | -12,6 % | 0,995 → 0,8763 |
| Windows x64 · position-middle | 0,578 → 0,52 | -13,9 % | 0,7198 → 0,6906 | -7,8 % | -9,1 % | 0,9079 → 0,8811 |
| Windows x64 · position-last | 0,5863 → 0,5077 | -9,5 % | 0,7278 → 0,7071 | -4,4 % | -5,8 % | 1,0163 → 0,9795 |
| Windows x64 · rows-3-auto | 0,738 → 0,787 | +6,3 % | 0,9941 → 1,0779 | +8,2 % | +14,3 % | 2,2544 → 2,3858 |
| Windows x64 · rows-16-auto | 1,043 → 0,6293 | -39,7 % | 1,3662 → 0,9114 | -37,5 % | -33,0 % | 1,7636 → 1,1775 |
| Windows x64 · both | 0,5837 → 0,5283 | -12,9 % | 0,7257 → 0,66 | -9,4 % | +5,4 % | 1,7971 → 1,6915 |
| Windows x64 · column | 0,3337 → 0,2727 | -18,5 % | 0,4309 → 0,3746 | -11,5 % | -15,8 % | 0,6649 → 0,5265 |
| Windows x64 · columns | 0,3756 → 0,3079 | -15,5 % | 0,5425 → 0,4434 | -21,2 % | -13,8 % | 0,8564 → 0,7034 |
| Windows x64 · dense | 0,5293 → 0,5568 | +0,3 % | 0,6333 → 0,6726 | +2,5 % | +0,7 % | 1,1646 → 1,4267 |
| Windows x64 · seed-56 | 0,6429 → 0,3955 | -37,7 % | 0,8462 → 0,5873 | -30,6 % | -26,4 % | 0,9433 → 0,8032 |
| Windows x64 · axis-1 | 0,2669 → 0,2694 | +2,8 % | 0,3924 → 0,4167 | +6,2 % | +10,6 % | 0,7741 → 1,4542 |
| Windows x64 · axis-2 | 0,3496 → 0,3057 | -12,6 % | 0,4755 → 0,4205 | -15,1 % | -9,9 % | 0,8033 → 0,6974 |
| Windows x64 · fft-997-complex | 0,1262 → 0,1375 | +5,0 % | 0,204 → 0,2172 | +6,4 % | +3,4 % | 0,2963 → 0,3374 |
| Windows x64 · fft-2048-real | 0,1367 → 0,1267 | -5,7 % | 0,2479 → 0,2113 | +6,4 % | -3,0 % | 0,3711 → 0,3796 |
| Windows x64 · fft-4096-real | 0,1604 → 0,1599 | -6,5 % | 0,284 → 0,2464 | -14,8 % | -12,7 % | 1,3331 → 0,4347 |
| WebAssembly SIMD · position-first | 0,1857 → 0,1967 | +5,2 % | 0,2707 → 0,2838 | +5,3 % | -0,5 % | 0,417 → 0,6442 |
| WebAssembly SIMD · position-middle | 0,1845 → 0,1884 | +3,0 % | 0,2542 → 0,2668 | +8,4 % | +2,2 % | 0,3857 → 0,3913 |
| WebAssembly SIMD · position-last | 0,2065 → 0,2125 | +0,6 % | 0,2953 → 0,293 | -5,4 % | +4,5 % | 0,4489 → 0,484 |
| WebAssembly SIMD · rows-3-auto | 0,2111 → 0,2121 | +2,3 % | 0,2998 → 0,3097 | -0,6 % | +32,9 % | 0,6965 → 1,3041 |
| WebAssembly SIMD · rows-16-auto | 0,6842 → 0,3478 | -48,5 % | 0,9775 → 0,4698 | -47,2 % | -40,1 % | 1,6231 → 1,044 |
| WebAssembly SIMD · both | 0,6268 → 0,3843 | -38,7 % | 0,7871 → 0,501 | -33,8 % | -40,7 % | 5,1049 → 1,475 |
| WebAssembly SIMD · column | 0,1933 → 0,153 | -20,5 % | 0,3537 → 0,2484 | -24,5 % | -4,0 % | 0,5773 → 1,6722 |
| WebAssembly SIMD · columns | 0,2304 → 0,1915 | -18,5 % | 0,3273 → 0,2797 | -16,2 % | +11,8 % | 0,5457 → 1,068 |
| WebAssembly SIMD · dense | 0,5633 → 0,5598 | -0,6 % | 0,7452 → 0,8644 | +4,5 % | +17,9 % | 1,0883 → 1,6957 |
| WebAssembly SIMD · seed-56 | 0,6616 → 0,2908 | -56,0 % | 0,8098 → 0,4877 | -47,4 % | -49,1 % | 1,8405 → 0,8988 |
| WebAssembly SIMD · axis-1 | 0,2056 → 0,1945 | -4,5 % | 0,3288 → 0,3029 | +3,6 % | +3,2 % | 0,7574 → 1,1469 |
| WebAssembly SIMD · axis-2 | 0,2732 → 0,2269 | -16,6 % | 0,3841 → 0,4058 | -7,2 % | -17,3 % | 4,6641 → 3,098 |
| WebAssembly SIMD · fft-997-complex | 0,0553 → 0,0582 | +2,9 % | 0,1082 → 0,0957 | -4,0 % | -44,2 % | 0,6102 → 0,1638 |
| WebAssembly SIMD · fft-1000-complex | 0,0498 → 0,0507 | +3,1 % | 0,0758 → 0,0824 | +11,4 % | +33,4 % | 0,1408 → 0,2095 |
| WebAssembly SIMD · fft-1025-real | 0,078 → 0,0784 | -1,6 % | 0,1964 → 0,1963 | +9,4 % | +31,2 % | 0,3463 → 3,6927 |
| WebAssembly SIMD · fft-2048-real | 0,0378 → 0,0331 | -13,6 % | 0,0812 → 0,0642 | -24,6 % | -27,7 % | 0,1504 → 0,1119 |
| WebAssembly SIMD · fft-4096-real | 0,0563 → 0,0539 | -6,0 % | 0,1397 → 0,1148 | -7,9 % | -21,4 % | 3,0751 → 0,4865 |
| Windows x64 · 0.55 recompilée GNU · position-first | 0,6139 → 0,5814 | -13,8 % | 0,8023 → 0,7692 | -8,2 % | -11,0 % | 1,2563 → 1,0733 |
| Windows x64 · 0.55 recompilée GNU · position-middle | 0,6116 → 0,6105 | -6,5 % | 0,8498 → 0,9238 | -6,6 % | +10,3 % | 1,5364 → 2,3776 |
| Windows x64 · 0.55 recompilée GNU · position-last | 0,6252 → 0,5775 | -16,0 % | 0,8239 → 0,8008 | -10,3 % | -12,3 % | 1,3532 → 1,1292 |
| Windows x64 · 0.55 recompilée GNU · rows-3-auto | 0,9169 → 0,7896 | -11,3 % | 1,2366 → 1,1547 | -6,0 % | -32,0 % | 3,1307 → 1,5129 |
| Windows x64 · 0.55 recompilée GNU · rows-16-auto | 1,1873 → 0,6462 | -46,0 % | 1,6236 → 0,9666 | -38,7 % | -37,2 % | 1,9701 → 1,4307 |
| Windows x64 · 0.55 recompilée GNU · both | 0,5816 → 0,4938 | -16,1 % | 0,7527 → 0,6297 | -21,0 % | -35,2 % | 1,8436 → 1,138 |
| Windows x64 · 0.55 recompilée GNU · column | 0,334 → 0,2777 | -16,2 % | 0,4405 → 0,3794 | -14,0 % | -21,9 % | 1,4533 → 0,517 |
| Windows x64 · 0.55 recompilée GNU · columns | 0,3422 → 0,2725 | -18,2 % | 0,454 → 0,3836 | -15,6 % | -22,1 % | 0,6518 → 0,4611 |
| Windows x64 · 0.55 recompilée GNU · dense | 0,5229 → 0,5226 | +0,4 % | 0,6568 → 0,6494 | +0,4 % | -2,4 % | 0,7888 → 0,7751 |
| Windows x64 · 0.55 recompilée GNU · seed-56 | 0,6286 → 0,3616 | -39,8 % | 0,79 → 0,5039 | -36,5 % | -29,9 % | 1,1063 → 0,8044 |
| Windows x64 · 0.55 recompilée GNU · axis-1 | 0,2708 → 0,2738 | -1,0 % | 0,3608 → 0,3861 | +3,9 % | +4,1 % | 0,4923 → 0,5306 |
| Windows x64 · 0.55 recompilée GNU · axis-2 | 0,3678 → 0,3234 | -12,1 % | 0,4627 → 0,3957 | -13,9 % | -7,1 % | 0,5545 → 0,6011 |
| Windows x64 · 0.55 recompilée GNU · fft-997-complex | 0,129 → 0,1388 | +2,5 % | 0,2178 → 0,2344 | +2,0 % | +25,3 % | 0,3836 → 0,4247 |
| Windows x64 · 0.55 recompilée GNU · fft-1000-complex | 0,1194 → 0,1148 | -5,8 % | 0,2338 → 0,2233 | +11,1 % | +10,1 % | 0,6245 → 0,9409 |
| Windows x64 · 0.55 recompilée GNU · fft-1025-real | 0,1172 → 0,116 | +0,9 % | 0,213 → 0,2388 | +14,2 % | +15,6 % | 0,4348 → 0,4795 |
| Windows x64 · 0.55 recompilée GNU · fft-2048-real | 0,1288 → 0,1281 | -5,9 % | 0,2346 → 0,2487 | +7,7 % | -2,0 % | 0,5494 → 0,3372 |
| Windows x64 · 0.55 recompilée GNU · fft-4096-real | 0,1704 → 0,1767 | +5,3 % | 0,2642 → 0,32 | +17,3 % | +16,4 % | 0,3983 → 0,4138 |

### Trois autres campagnes après la recette

Les mêmes 60 cas sont réexécutés sur les binaires finaux. Les séries manquantes correspondent à des résultats qui diffèrent au bit près. La comparaison avec la recompilation GNU est conservée séparément.

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · rows-16-auto | 1,064 → 0,6667 | -36,9 % | 1,4881 → 0,8812 | -35,0 % | -30,1 % | 1,7532 → 1,3528 |
| Windows x64 · both | 0,4062 → 0,3186 | -21,6 % | 0,5811 → 0,436 | -25,0 % | -18,3 % | 0,6881 → 0,5751 |
| Windows x64 · columns | 0,2341 → 0,1883 | -29,6 % | 0,3551 → 0,2914 | -15,4 % | +3,2 % | 0,6755 → 0,5094 |
| Windows x64 · dense | 0,357 → 0,3633 | +1,8 % | 0,4975 → 0,5083 | +10,7 % | +35,6 % | 0,7979 → 1,0499 |
| Windows x64 · axis-1 | 0,1714 → 0,1785 | +4,2 % | 0,2715 → 0,2941 | +4,8 % | +18,2 % | 0,3272 → 0,8773 |
| Windows x64 · axis-2 | 0,2541 → 0,2118 | -15,1 % | 0,3403 → 0,3065 | -16,6 % | -17,0 % | 0,5053 → 0,4068 |
| Windows x64 · fft-315-real | 0,0522 → 0,057 | +8,5 % | 0,1386 → 0,127 | +8,2 % | +4,2 % | 0,3337 → 0,3358 |
| Windows x64 · fft-997-complex | 0,0772 → 0,0844 | -0,7 % | 0,1752 → 0,1805 | +5,5 % | +4,4 % | 0,2694 → 0,2632 |
| Windows x64 · fft-2048-real | 0,0847 → 0,0837 | -1,2 % | 0,1318 → 0,137 | +3,9 % | +15,6 % | 0,4348 → 0,3502 |
| Windows x64 · fft-2048-complex | 0,0717 → 0,0702 | -3,0 % | 0,1447 → 0,1566 | -18,2 % | -33,1 % | 0,4459 → 0,1963 |
| Windows x64 · fft-4096-real | 0,1096 → 0,1126 | +2,7 % | 0,1989 → 0,2052 | -3,2 % | +59,6 % | 1,63 → 0,5936 |
| Windows x64 · fft-4096-complex | 0,0948 → 0,0994 | +9,1 % | 0,1803 → 0,2029 | +12,5 % | -11,9 % | 0,3804 → 0,316 |
| WebAssembly SIMD · rows-16-auto | 0,546 → 0,281 | -48,1 % | 0,6745 → 0,3775 | -50,0 % | -50,0 % | 1,0436 → 0,5664 |
| WebAssembly SIMD · both | 0,4823 → 0,3224 | -35,1 % | 0,6775 → 0,4638 | -39,5 % | -35,0 % | 1,0007 → 0,6469 |
| WebAssembly SIMD · columns | 0,1849 → 0,1451 | -21,6 % | 0,3084 → 0,2282 | -27,2 % | -9,9 % | 0,3913 → 0,3351 |
| WebAssembly SIMD · dense | 0,424 → 0,4179 | -1,5 % | 0,6109 → 0,5686 | -4,4 % | +1,9 % | 0,9154 → 0,7805 |
| WebAssembly SIMD · axis-1 | 0,1668 → 0,1617 | -6,0 % | 0,278 → 0,2288 | -26,3 % | -31,7 % | 0,7129 → 0,4025 |
| WebAssembly SIMD · axis-2 | 0,2264 → 0,1957 | -13,5 % | 0,3121 → 0,2902 | +0,5 % | +3,2 % | 0,6465 → 0,6251 |
| WebAssembly SIMD · fft-315-real | 0,0157 → 0,0157 | -3,0 % | 0,0288 → 0,021 | -4,1 % | -15,0 % | 0,1258 → 0,0731 |
| WebAssembly SIMD · fft-997-complex | 0,0412 → 0,0421 | +0,3 % | 0,1042 → 0,094 | -17,5 % | -58,9 % | 1,4713 → 0,6986 |
| WebAssembly SIMD · fft-1000-complex | 0,0449 → 0,0456 | +1,6 % | 0,0851 → 0,0878 | -3,2 % | +7,4 % | 0,2878 → 0,9603 |
| WebAssembly SIMD · fft-1025-real | 0,0699 → 0,0683 | -1,4 % | 0,1752 → 0,1646 | -1,7 % | -10,9 % | 0,2839 → 0,2137 |
| WebAssembly SIMD · fft-2048-real | 0,0267 → 0,0226 | -16,5 % | 0,079 → 0,0485 | -27,4 % | -26,3 % | 0,2046 → 0,1286 |
| WebAssembly SIMD · fft-2048-complex | 0,0247 → 0,0245 | -0,8 % | 0,0746 → 0,0537 | -19,1 % | -32,6 % | 0,27 → 0,1108 |
| WebAssembly SIMD · fft-4096-real | 0,0373 → 0,0339 | -9,7 % | 0,0879 → 0,0692 | -18,7 % | +0,0 % | 0,2324 → 0,2044 |
| WebAssembly SIMD · fft-4096-complex | 0,0449 → 0,0468 | +4,2 % | 0,1329 → 0,1157 | -9,9 % | -23,2 % | 0,5407 → 0,3712 |
| Windows x64 · 0.55 recompilée GNU · rows-16-auto | 0,8318 → 0,5652 | -34,5 % | 1,125 → 0,7769 | -31,0 % | -36,7 % | 1,4184 → 0,95 |
| Windows x64 · 0.55 recompilée GNU · both | 0,364 → 0,3063 | -13,1 % | 0,6198 → 0,472 | -30,4 % | -40,0 % | 1,1265 → 0,6562 |
| Windows x64 · 0.55 recompilée GNU · columns | 0,2085 → 0,1676 | -20,0 % | 0,3196 → 0,3234 | +6,7 % | +26,3 % | 0,4103 → 0,552 |
| Windows x64 · 0.55 recompilée GNU · dense | 0,3295 → 0,329 | +2,5 % | 0,4801 → 0,51 | +6,2 % | +30,1 % | 0,5811 → 0,8653 |
| Windows x64 · 0.55 recompilée GNU · axis-1 | 0,1455 → 0,1541 | +8,9 % | 0,226 → 0,2868 | +18,8 % | -2,3 % | 0,7286 → 0,6658 |
| Windows x64 · 0.55 recompilée GNU · axis-2 | 0,1838 → 0,2 | +0,8 % | 0,311 → 0,2812 | -11,0 % | -21,8 % | 0,4674 → 0,3616 |
| Windows x64 · 0.55 recompilée GNU · fft-315-real | 0,0335 → 0,034 | -0,8 % | 0,0717 → 0,0728 | +17,3 % | +75,1 % | 0,1886 → 0,2072 |
| Windows x64 · 0.55 recompilée GNU · fft-997-complex | 0,0524 → 0,0557 | +3,2 % | 0,1454 → 0,1283 | -17,3 % | -11,9 % | 0,2395 → 0,2687 |
| Windows x64 · 0.55 recompilée GNU · fft-1000-complex | 0,0372 → 0,0351 | +0,0 % | 0,108 → 0,0702 | -6,9 % | -55,2 % | 0,2411 → 0,2697 |
| Windows x64 · 0.55 recompilée GNU · fft-1025-real | 0,0416 → 0,0413 | -1,1 % | 0,1064 → 0,1473 | +38,5 % | +9,0 % | 0,2946 → 0,315 |
| Windows x64 · 0.55 recompilée GNU · fft-2048-real | 0,0476 → 0,0497 | -4,1 % | 0,1258 → 0,1447 | -1,6 % | -10,1 % | 0,4367 → 0,22 |
| Windows x64 · 0.55 recompilée GNU · fft-2048-complex | 0,0409 → 0,0407 | -0,5 % | 0,1201 → 0,1312 | +0,6 % | -4,4 % | 0,2792 → 0,2211 |
| Windows x64 · 0.55 recompilée GNU · fft-4096-real | 0,0687 → 0,0592 | -1,2 % | 0,1522 → 0,1543 | -0,7 % | -15,1 % | 0,2287 → 0,3763 |
| Windows x64 · 0.55 recompilée GNU · fft-4096-complex | 0,0738 → 0,0837 | -7,1 % | 0,1769 → 0,1701 | -3,9 % | +11,4 % | 0,3874 → 0,2732 |

### Seuil empirique à 128 × 128

À entrée et sortie identiques, le témoin évince la dernière multiplication hors chronomètre. Une valeur négative favorise la stratégie automatique face au calcul forcé. Au-delà de 16 lignes, la stratégie peut elle-même recalculer le produit entier. Les écarts à 24 lignes et plus ne mesurent donc pas un noyau incrémental sans limite.

| Lignes | Windows A | Windows B | Portable A | Portable B | GNU A | GNU B |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | -35,3 % | -40,5 % | -62,5 % | -62,5 % | -28,4 % | -40,0 % |
| 3 | -29,8 % | -25,3 % | -61,2 % | -60,8 % | -18,4 % | -24,7 % |
| 4 | -34,8 % | -25,2 % | -61,0 % | -61,3 % | -35,8 % | -33,1 % |
| 8 | -37,3 % | -24,0 % | -59,7 % | -57,4 % | -31,3 % | -22,8 % |
| 12 | +6,6 % | -31,4 % | +7,4 % | -52,4 % | +9,3 % | -33,4 % |
| 16 | +5,8 % | -31,2 % | +0,4 % | -46,8 % | +35,7 % | -32,3 % |
| 24 | +49,7 % | +48,3 % | +9,0 % | +17,8 % | +36,8 % | +21,0 % |
| 32 | +10,6 % | +18,7 % | +6,3 % | +12,5 % | +8,7 % | +14,2 % |
| 48 | +1,4 % | +2,8 % | +6,9 % | +12,7 % | -0,5 % | +4,4 % |
| 64 | +4,6 % | +9,4 % | -0,5 % | +6,4 % | +0,7 % | +19,2 % |

### Contrôles numériques et échecs conservés

Les deux moteurs finaux ont reproduit chacun 395 480 valeurs de contrôle sur un cosinus, un signal complexe, leur inverse et des produits avec intersection de modifications. Erreur maximale de 3,68 × 10⁻¹² pour les signaux, écart relatif d’énergie inférieur à 7 × 10⁻¹⁶ et produits entiers exacts. La référence analytique couvre les huit longueurs du banc.

Le test strict contre Windows publié a rejeté FFT complexe 1 000, FFT réelle et complexe 1 025 et le cas historique fft1025v. Les mesures rejetées ne sont pas présentées comme valides. Les sept premiers essais de diagnostic par scénario supplémentaire montrent des entrées identiques et jusqu’à 5,69 × 10⁻¹⁴ d’écart en sortie. Le même phénomène est reproduit entre deux builds de la **seule 0.55**. Les deux moteurs locaux GNU concordent bit à bit sur le banc. L’effet est donc reproductible indépendamment de la modification de version. Les options de compilation, bibliothèques et instructions responsables ne sont pas isolées.

### Effet des alias de sortie sur les FFT

Les comparaisons ci-dessous conservent une sortie encore référencée (held) ou la libèrent (free). Une référence vivante impose de préserver ses valeurs. Il s’agit du coût de la session, y compris les affectations.

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · spare-997-held | 0,1243 → 0,1051 | -13,3 % | 0,2163 → 0,1908 | +1,5 % | -5,6 % | 0,3371 → 0,3006 |
| Windows x64 · spare-997-free | 0,128 → 0,1157 | +4,4 % | 0,206 → 0,2316 | +22,6 % | +19,1 % | 0,2825 → 0,3457 |
| Windows x64 · spare-2048-held | 0,1291 → 0,1415 | +6,6 % | 0,2279 → 0,2472 | +9,1 % | +4,9 % | 5,6216 → 0,323 |
| Windows x64 · spare-2048-free | 0,1386 → 0,1521 | +5,9 % | 0,247 → 0,2242 | -6,3 % | -6,7 % | 1,054 → 2,3762 |
| WebAssembly SIMD · spare-997-held | 0,0544 → 0,0537 | +0,1 % | 0,1261 → 0,1173 | -7,2 % | +3,8 % | 0,4596 → 0,3849 |
| WebAssembly SIMD · spare-997-free | 0,0551 → 0,054 | +0,3 % | 0,0851 → 0,088 | +1,6 % | -2,8 % | 0,3076 → 0,2375 |
| WebAssembly SIMD · spare-2048-held | 0,0444 → 0,0484 | +9,6 % | 0,1787 → 0,1225 | -17,4 % | +3,8 % | 2,6265 → 0,2809 |
| WebAssembly SIMD · spare-2048-free | 0,0408 → 0,0368 | -11,3 % | 0,1224 → 0,0972 | +7,8 % | -4,3 % | 0,3475 → 0,414 |
| Windows x64 · 0.55 recompilée GNU · spare-997-held | 0,1433 → 0,1589 | +4,4 % | 0,276 → 0,2458 | -9,3 % | -7,9 % | 0,4369 → 0,4362 |
| Windows x64 · 0.55 recompilée GNU · spare-997-free | 0,1411 → 0,1451 | +5,4 % | 0,2349 → 0,2511 | +9,9 % | +12,1 % | 0,3474 → 0,5558 |
| Windows x64 · 0.55 recompilée GNU · spare-2048-held | 0,1305 → 0,1399 | -4,3 % | 0,2463 → 0,2373 | -0,9 % | +10,0 % | 0,4556 → 0,4221 |
| Windows x64 · 0.55 recompilée GNU · spare-2048-free | 0,1429 → 0,1481 | +1,7 % | 0,2451 → 0,2396 | -6,4 % | -11,6 % | 0,4428 → 0,3721 |

## Banc historique avec worker · millisecondes

Onze démarrages, 93 observations chaudes par scénario. Chaque campagne valide 6 861 539 valeurs par moteur hors chronomètre. Les traces de simulation et les réponses variables sont comparées numériquement. Le P99 d’une série de 11 démarrages est proche du maximum.

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · Démarrage et premier scalaire | 105,5992 → 106,8438 | -0,4 % | 138,6619 → 214,1334 | +10,3 % | +17,6 % | 317,3729 → 406,8636 |
| Windows x64 · Scalaire à chaud | 0,3486 → 0,1132 | -65,2 % | 0,7092 → 0,5653 | -18,0 % | -0,5 % | 51,3421 → 36,6513 |
| Windows x64 · Boucle et condition | 0,386 → 0,4425 | +16,4 % | 0,7704 → 1,0024 | -4,2 % | -8,6 % | 12,6811 → 17,9523 |
| Windows x64 · Produit 128 × 128 | 0,4605 → 0,1309 | -71,8 % | 0,715 → 0,2642 | -63,2 % | -28,1 % | 4,0507 → 1,8181 |
| Windows x64 · Produit 256 × 256 | 0,6316 → 0,12 | -81,0 % | 0,9491 → 0,4497 | -52,2 % | -58,7 % | 3,3284 → 3,139 |
| Windows x64 · Puissance matricielle | 0,4793 → 0,1179 | -75,6 % | 0,8821 → 0,2331 | -73,6 % | -71,6 % | 4,4592 → 7,4362 |
| Windows x64 · FFT fixe | 1,0832 → 1,1132 | +3,2 % | 2,2081 → 2,1856 | -5,7 % | +3,4 % | 8,8986 → 13,4736 |
| Windows x64 · Filtrage | 1,6409 → 1,7364 | +6,0 % | 2,8285 → 2,7693 | +2,1 % | -7,2 % | 6,9395 → 10,9237 |
| Windows x64 · SVD fixe | 0,3316 → 0,0981 | -71,3 % | 0,6804 → 0,2873 | -58,0 % | -48,9 % | 4,3895 → 3,9776 |
| Windows x64 · Réponse indicielle | 0,5603 → 0,5632 | +2,5 % | 0,8302 → 0,869 | +4,2 % | +2,1 % | 1,3897 → 2,2087 |
| Windows x64 · Boucle de rétroaction MDL | 0,3815 → 0,404 | +1,7 % | 0,6899 → 0,695 | -0,0 % | +6,7 % | 3,587 → 2,472 |
| Windows x64 · Produit variable | 0,9829 → 0,9938 | -2,1 % | 1,3042 → 1,3613 | +4,9 % | -6,6 % | 5,3091 → 12,2282 |
| Windows x64 · FFT à une fréquence variable | 0,9627 → 0,8529 | -14,6 % | 1,2194 → 1,1613 | -10,8 % | -19,5 % | 17,919 → 3,8191 |
| Windows x64 · Système linéaire | 0,5032 → 0,4845 | -1,2 % | 0,9019 → 0,9687 | +7,3 % | +4,7 % | 2,5119 → 2,7006 |
| Windows x64 · Produits vectoriels | 0,4322 → 0,5104 | +14,8 % | 0,8374 → 0,922 | +14,5 % | +15,2 % | 3,676 → 4,4318 |
| Windows x64 · FFT à deux fréquences variables | 1,0922 → 0,9097 | -15,7 % | 2,039 → 1,7513 | -8,3 % | -16,4 % | 9,1017 → 7,7318 |
| Windows x64 · FFT complexe 997 | 0,571 → 0,5488 | -1,7 % | 0,8264 → 0,9228 | +6,1 % | +3,4 % | 3,1996 → 3,4985 |
| Windows x64 · SVD variable | 0,6246 → 0,5975 | -3,9 % | 0,9673 → 0,9135 | -5,5 % | -9,4 % | 3,7994 → 4,4434 |
| Windows x64 · SVD et rang | 0,6096 → 0,5858 | -5,2 % | 0,9325 → 0,896 | -1,1 % | +5,3 % | 2,1194 → 2,8698 |
| Windows x64 · Simulation à horizon variable | 0,5525 → 0,5928 | +3,1 % | 1,0702 → 1,0684 | -1,6 % | -16,2 % | 5,1085 → 3,715 |
| Windows x64 · Produit à trois bandes variables | 1,1651 → 1,0759 | -2,0 % | 1,7211 → 1,6145 | -0,1 % | +5,3 % | 2,6897 → 3,2473 |
| Windows x64 · Diffusion périodique | 0,6722 → 0,7107 | +6,2 % | 1,9146 → 1,6194 | -8,5 % | +3,9 % | 7,744 → 8,0153 |
| WebAssembly SIMD · Démarrage et premier scalaire | 67,9323 → 70,8227 | +4,2 % | 115,3032 → 146,6708 | +19,6 % | +26,9 % | 356,4657 → 239,1798 |
| WebAssembly SIMD · Scalaire à chaud | 0,0877 → 0,0594 | -26,9 % | 0,4787 → 0,2198 | -34,3 % | -25,0 % | 25,5815 → 20,787 |
| WebAssembly SIMD · Boucle et condition | 0,2824 → 0,3025 | +10,4 % | 3,2203 → 3,0355 | +15,4 % | +42,3 % | 18,785 → 19,1175 |
| WebAssembly SIMD · Produit 128 × 128 | 0,2274 → 0,0817 | -64,5 % | 0,6309 → 0,4436 | -48,8 % | -48,0 % | 6,5431 → 4,7082 |
| WebAssembly SIMD · Produit 256 × 256 | 0,458 → 0,1135 | -75,5 % | 1,1924 → 0,4945 | -57,8 % | -24,8 % | 2,9936 → 2,5385 |
| WebAssembly SIMD · Puissance matricielle | 0,166 → 0,0802 | -53,6 % | 0,6874 → 0,2451 | -52,9 % | -45,5 % | 4,4362 → 1,0891 |
| WebAssembly SIMD · FFT fixe | 0,3976 → 0,4224 | +10,1 % | 1,6161 → 1,3204 | +6,6 % | -2,0 % | 4,8989 → 5,5714 |
| WebAssembly SIMD · Filtrage | 0,6213 → 0,6875 | +9,0 % | 1,869 → 1,7103 | -8,4 % | +20,6 % | 3,5977 → 6,0343 |
| WebAssembly SIMD · SVD fixe | 0,152 → 0,0725 | -47,1 % | 0,466 → 0,2692 | -35,9 % | -51,5 % | 3,9684 → 3,3696 |
| WebAssembly SIMD · Réponse indicielle | 0,3604 → 0,3508 | +5,1 % | 0,8524 → 0,7846 | -6,9 % | -11,1 % | 22,2792 → 7,1942 |
| WebAssembly SIMD · Boucle de rétroaction MDL | 0,2499 → 0,2643 | +7,9 % | 0,6563 → 0,6899 | +21,5 % | +22,5 % | 6,8371 → 2,8752 |
| WebAssembly SIMD · Produit variable | 0,671 → 0,748 | +4,2 % | 3,3517 → 2,7031 | -14,4 % | -11,9 % | 17,5643 → 10,6784 |
| WebAssembly SIMD · FFT à une fréquence variable | 0,5532 → 0,5233 | -6,6 % | 1,9024 → 2,3448 | +17,9 % | +40,0 % | 10,4716 → 7,225 |
| WebAssembly SIMD · Système linéaire | 0,4647 → 0,3079 | -2,6 % | 2,683 → 1,9776 | +6,6 % | -10,3 % | 11,0882 → 17,8236 |
| WebAssembly SIMD · Produits vectoriels | 0,2182 → 0,2517 | +13,1 % | 1,3621 → 1,5898 | +65,2 % | -19,6 % | 6,4426 → 4,917 |
| WebAssembly SIMD · FFT à deux fréquences variables | 0,5907 → 0,57 | -0,9 % | 1,6124 → 1,5694 | +5,2 % | -6,2 % | 74,5528 → 40,3985 |
| WebAssembly SIMD · FFT complexe 997 | 0,3885 → 0,3937 | -8,4 % | 1,3694 → 3,3701 | +33,6 % | +9,4 % | 37,4175 → 36,0132 |
| WebAssembly SIMD · SVD variable | 0,5873 → 0,5798 | -2,1 % | 2,0179 → 1,5179 | -7,7 % | -40,8 % | 11,1569 → 8,9528 |
| WebAssembly SIMD · SVD et rang | 0,6642 → 0,6692 | -1,9 % | 2,6419 → 1,9693 | +1,9 % | +1,4 % | 10,2154 → 11,5797 |
| WebAssembly SIMD · Simulation à horizon variable | 0,4224 → 0,4352 | -1,8 % | 2,1935 → 2,2756 | +10,4 % | -0,7 % | 11,5072 → 8,0134 |
| WebAssembly SIMD · Produit à trois bandes variables | 0,5623 → 0,5685 | +1,0 % | 1,8441 → 2,1868 | +35,5 % | +19,8 % | 9,3977 → 18,4867 |
| WebAssembly SIMD · Diffusion périodique | 0,5021 → 0,5433 | +6,8 % | 1,3132 → 1,3196 | -3,4 % | +34,3 % | 4,7431 → 3,9097 |

## Banc historique direct · millisecondes

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · Produit à trois bandes variables | 0,7164 → 0,6147 | -14,2 % | 0,9557 → 0,818 | -15,3 % | -15,6 % | 1,9225 → 1,5911 |
| Windows x64 · Produit variable | 0,4702 → 0,4682 | -0,4 % | 0,5967 → 0,6016 | +1,9 % | +2,7 % | 0,819 → 0,9493 |
| Windows x64 · FFT complexe 997 | 0,0874 → 0,0876 | +0,7 % | 0,1799 → 0,1861 | +3,7 % | -15,1 % | 0,5 → 0,5471 |
| Windows x64 · Système linéaire | 0,0645 → 0,0659 | +1,3 % | 0,149 → 0,149 | +0,2 % | -1,4 % | 0,3371 → 0,3888 |
| Windows x64 · SVD variable | 0,1743 → 0,1747 | +0,2 % | 0,2618 → 0,2749 | +5,3 % | +2,7 % | 0,4532 → 0,9229 |
| Windows x64 · Diffusion périodique | 0,174 → 0,173 | -0,7 % | 0,2612 → 0,2554 | -3,1 % | -1,7 % | 0,5008 → 0,4548 |
| Windows x64 · Oscillateur amorti | 0,0425 → 0,0429 | +0,6 % | 0,084 → 0,0778 | -5,0 % | -7,0 % | 0,2168 → 0,281 |
| Windows x64 · FFT complexe 315 | 0,0462 → 0,0457 | -0,9 % | 0,104 → 0,1079 | +0,7 % | +6,9 % | 0,2727 → 0,3853 |
| Windows x64 · FFT complexe 2048 | 0,0712 → 0,0737 | +2,6 % | 0,1412 → 0,145 | +5,3 % | +11,2 % | 0,3655 → 0,4017 |
| Windows x64 · Trois colonnes variables à droite | 0,2621 → 0,1753 | -33,1 % | 0,5299 → 0,3989 | -22,7 % | -22,0 % | 0,695 → 0,6807 |
| WebAssembly SIMD · Boucle de rétroaction MDL | 0,0082 → 0,0081 | -0,8 % | 0,0393 → 0,0424 | +20,2 % | -14,9 % | 4,4155 → 3,4237 |
| WebAssembly SIMD · Simulation à horizon variable | 0,0899 → 0,0865 | -5,5 % | 0,2109 → 0,2001 | -10,5 % | +3,0 % | 8,4298 → 2,0326 |
| WebAssembly SIMD · Produit variable | 0,236 → 0,2362 | -1,3 % | 0,4223 → 0,4092 | -4,1 % | -23,4 % | 3,9895 → 3,2186 |
| WebAssembly SIMD · Produit 128 × 128 | 0,0906 → 0,0883 | +0,2 % | 0,2001 → 0,1902 | -2,1 % | -3,2 % | 3,6477 → 1,8236 |
| WebAssembly SIMD · Produit à trois bandes variables | 0,2783 → 0,2789 | +0,2 % | 0,4913 → 0,4874 | -1,1 % | -0,7 % | 10,7474 → 6,7315 |
| WebAssembly SIMD · FFT complexe 997 | 0,1102 → 0,1129 | +2,9 % | 0,2733 → 0,2667 | -1,6 % | -6,9 % | 6,8413 → 2,1145 |
| WebAssembly SIMD · Système linéaire | 0,0486 → 0,0505 | +3,9 % | 0,1432 → 0,1486 | +4,2 % | +10,4 % | 2,0147 → 4,2398 |
| WebAssembly SIMD · SVD variable | 0,2537 → 0,2551 | -0,1 % | 0,526 → 0,4911 | -4,7 % | -13,8 % | 13,4187 → 5,8013 |
| WebAssembly SIMD · Diffusion périodique | 0,2086 → 0,2095 | -1,2 % | 0,4063 → 0,4279 | -1,8 % | +16,0 % | 2,1244 → 4,1435 |
| WebAssembly SIMD · FFT complexe 315 | 0,0404 → 0,0394 | -3,4 % | 0,1275 → 0,1335 | +4,4 % | -32,3 % | 1,7225 → 5,2934 |
| WebAssembly SIMD · FFT complexe 1025 | 0,0988 → 0,0972 | -1,3 % | 0,2328 → 0,2293 | -5,0 % | +18,3 % | 3,8183 → 1,5987 |
| WebAssembly SIMD · FFT complexe 2048 | 0,0827 → 0,0817 | -0,3 % | 0,1954 → 0,1937 | +3,1 % | -0,3 % | 2,2224 → 3,4477 |
| WebAssembly SIMD · Trois colonnes variables à droite | 0,1995 → 0,1829 | -8,7 % | 0,3896 → 0,3614 | -12,2 % | -10,8 % | 2,3168 → 12,4427 |
| Windows x64 · 0.55 recompilée GNU · Produit à trois bandes variables | 0,6142 → 0,6219 | +1,2 % | 0,8421 → 0,8301 | -0,5 % | -5,8 % | 1,2985 → 1,3833 |
| Windows x64 · 0.55 recompilée GNU · Produit variable | 0,4657 → 0,4739 | +2,4 % | 0,6092 → 0,6424 | +6,1 % | +10,1 % | 1,1212 → 1,0835 |
| Windows x64 · 0.55 recompilée GNU · FFT complexe 997 | 0,0873 → 0,0869 | -0,4 % | 0,1874 → 0,1964 | +3,7 % | -1,0 % | 0,443 → 0,3632 |
| Windows x64 · 0.55 recompilée GNU · Système linéaire | 0,0777 → 0,0797 | +1,4 % | 0,1565 → 0,1612 | +1,4 % | -3,9 % | 0,458 → 0,7957 |
| Windows x64 · 0.55 recompilée GNU · SVD variable | 0,1651 → 0,1678 | +2,0 % | 0,2649 → 0,2644 | -3,2 % | -5,2 % | 0,561 → 0,4262 |
| Windows x64 · 0.55 recompilée GNU · Diffusion périodique | 0,1855 → 0,1861 | -0,2 % | 0,2667 → 0,2753 | +1,5 % | -0,0 % | 0,4551 → 0,6183 |
| Windows x64 · 0.55 recompilée GNU · Oscillateur amorti | 0,0442 → 0,0445 | -0,9 % | 0,1124 → 0,0989 | -8,8 % | -12,3 % | 0,278 → 0,2608 |
| Windows x64 · 0.55 recompilée GNU · FFT complexe 315 | 0,0524 → 0,0527 | +0,6 % | 0,1111 → 0,1126 | +0,6 % | +8,8 % | 0,246 → 0,5633 |
| Windows x64 · 0.55 recompilée GNU · FFT complexe 1025 | 0,0762 → 0,079 | +1,3 % | 0,1577 → 0,1545 | -2,9 % | -1,4 % | 0,9464 → 1,9268 |
| Windows x64 · 0.55 recompilée GNU · FFT complexe 2048 | 0,0921 → 0,0906 | -1,7 % | 0,1772 → 0,1825 | +2,2 % | +12,2 % | 0,3459 → 0,5047 |
| Windows x64 · 0.55 recompilée GNU · Trois colonnes variables à droite | 0,2191 → 0,2137 | -1,1 % | 0,4042 → 0,4103 | +9,4 % | -1,2 % | 0,6844 → 0,7757 |

## Contrôle direct des bandes et colonnes · millisecondes

Six campagnes supplémentaires de 1 000 mesures par cas après 30 préchauffages. Seuls bands et columns055 sont exécutés. Ordre inversé à chaque tour et arguments des versions inversés aux campagnes paires. Chaque résultat est comparé octet par octet. Les séries de 300 et de 1 000 restent distinctes. Le champ columnPilot du JSON permet de retrouver les 36 paires de la 0.56 intermédiaire avant conservation de A préparée. Les filtres du rapport portent uniquement sur le dernier lot et les références historiques.

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · Produit à trois bandes variables | 0,4728 → 0,4678 | -1,1 % | 0,8086 → 0,7235 | -6,6 % | -5,8 % | 1,3658 → 2,3388 |
| Windows x64 · Trois colonnes variables à droite | 0,1492 → 0,1215 | -18,6 % | 0,3816 → 0,3315 | -12,0 % | -17,9 % | 1,4106 → 1,2596 |
| WebAssembly SIMD · Produit à trois bandes variables | 0,21 → 0,2152 | +0,5 % | 0,3919 → 0,3805 | -0,9 % | -1,7 % | 8,9295 → 2,7495 |
| WebAssembly SIMD · Trois colonnes variables à droite | 0,1448 → 0,1319 | -9,3 % | 0,311 → 0,3084 | -1,1 % | -3,1 % | 3,4715 → 5,4769 |
| Windows x64 · 0.55 recompilée GNU · Produit à trois bandes variables | 0,462 → 0,4868 | +4,4 % | 0,7311 → 0,7908 | +2,3 % | +3,9 % | 1,8215 → 1,5774 |
| Windows x64 · 0.55 recompilée GNU · Trois colonnes variables à droite | 0,172 → 0,1452 | -14,0 % | 0,3291 → 0,3306 | +6,5 % | +2,7 % | 0,6884 → 0,7786 |

## Empreinte du processus Node · Mio

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · RSS avant | 65,584 → 65,6055 | -0,0 % | 65,584 → 65,6055 | -0,0 % | -0,0 % | 65,8203 → 65,8438 |
| Windows x64 · RSS après 5 produits | 79,5098 → 79,1719 | -0,3 % | 79,5098 → 79,1719 | -0,3 % | -0,3 % | 79,6328 → 79,3164 |
| WebAssembly SIMD · RSS avant | 65,5723 → 65,6055 | -0,0 % | 65,5723 → 65,6055 | -0,0 % | -0,0 % | 65,957 → 65,9102 |
| WebAssembly SIMD · RSS après 5 produits | 98,127 → 97,0156 | -1,2 % | 98,127 → 97,0156 | -1,2 % | -1,2 % | 98,2539 → 97,2617 |

Le RSS exclut le processus de calcul natif. Le binaire Windows local occupe 6 110 720 octets contre 5 058 048 pour l’exécutable publié 0.55. Les chaînes de construction diffèrent. Le module universel passe de 5 690 746 à 5 721 536 octets. Ni la taille du binaire ni le RSS de Node ne mesurent la mémoire privée du calcul.

## Les 16 cas Windows · millisecondes

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Rust seul · Windows GNU · Produit 128 × 128 | 0,0303 → 0,0306 | +3,7 % | 0,0467 → 0,061 | +8,9 % | +16,0 % | 0,0937 → 0,1445 |
| Rust seul · Windows GNU · Produit 256 × 256 | 0,2241 → 0,207 | -7,6 % | 0,2599 → 0,2707 | -14,7 % | -7,6 % | 0,3911 → 0,4834 |
| Rust seul · Windows GNU · Puissance matricielle | 0,0602 → 0,0601 | -0,2 % | 0,1081 → 0,1313 | +12,0 % | +8,0 % | 6,0207 → 2,2545 |
| Rust seul · Windows GNU · FFT fixe | 0,4317 → 0,3474 | -20,6 % | 0,6417 → 0,496 | -22,7 % | -22,7 % | 1,1853 → 1,819 |
| Rust seul · Windows GNU · Filtrage | 0,6951 → 0,6598 | -0,9 % | 1,4518 → 1,3932 | -2,9 % | -49,1 % | 7,7916 → 4,4138 |
| Rust seul · Windows GNU · SVD fixe | 0,0068 → 0,0059 | -13,2 % | 0,0076 → 0,0294 | +171,1 % | +54,4 % | 0,1877 → 1,056 |
| Rust seul · Windows GNU · Réponse indicielle | 0,136 → 0,1348 | -4,3 % | 0,1708 → 0,2185 | +23,5 % | +49,1 % | 0,7262 → 0,3099 |
| Rust seul · Windows GNU · Boucle de rétroaction MDL | 0,0318 → 0,0427 | +34,3 % | 0,0583 → 0,1363 | +196,9 % | +239,9 % | 0,298 → 0,3628 |
| Rust seul · Windows GNU · Produit variable | 0,3939 → 0,4705 | +13,9 % | 0,802 → 1,0667 | +33,0 % | +111,5 % | 7,7664 → 5,9311 |
| Rust seul · Windows GNU · FFT à une fréquence variable | 0,3816 → 0,3149 | -17,5 % | 1,1167 → 0,8654 | -40,6 % | -68,9 % | 10,6946 → 2,3013 |
| Rust seul · Windows GNU · Système linéaire | 0,0684 → 0,0767 | +5,1 % | 0,145 → 0,1608 | +81,5 % | +257,1 % | 0,724 → 1,5679 |
| Rust seul · Windows GNU · Produits vectoriels | 0,0243 → 0,0272 | +11,9 % | 0,0643 → 0,0772 | -23,1 % | -41,0 % | 0,3411 → 0,2255 |
| Rust seul · Windows GNU · FFT à deux fréquences variables | 0,3286 → 0,2537 | -22,0 % | 0,3833 → 0,482 | +25,8 % | +140,5 % | 1,177 → 5,9989 |
| Rust seul · Windows GNU · FFT complexe 997 | 0,0415 → 0,0475 | +8,7 % | 0,0503 → 0,059 | +11,6 % | -52,5 % | 0,2769 → 0,2561 |
| Rust seul · Windows GNU · SVD variable | 0,1474 → 0,1305 | -11,5 % | 0,3581 → 0,1912 | -46,6 % | -39,6 % | 5,1815 → 0,9082 |
| Rust seul · Windows GNU · SVD et rang | 0,135 → 0,1405 | +4,1 % | 0,3151 → 0,3365 | +55,3 % | +258,8 % | 0,4888 → 3,5539 |
| Automatique · Windows · Produit 128 × 128 | 0,4109 → 0,083 | -80,4 % | 1,2461 → 0,2831 | -81,3 % | -54,8 % | 2,0926 → 3,4789 |
| Automatique · Windows · Produit 256 × 256 | 0,6768 → 0,0995 | -86,2 % | 1,5963 → 0,2941 | -90,1 % | -80,9 % | 5,2666 → 4,051 |
| Automatique · Windows · Puissance matricielle | 0,307 → 0,058 | -82,2 % | 2,9186 → 0,2317 | -92,1 % | -90,3 % | 10,1712 → 4,3874 |
| Automatique · Windows · FFT fixe | 0,5248 → 0,5569 | +21,1 % | 1,9381 → 2,6627 | +37,4 % | -6,6 % | 3,9829 → 3,3881 |
| Automatique · Windows · Filtrage | 0,6341 → 0,9353 | +47,5 % | 1,8513 → 4,4231 | +138,9 % | +119,1 % | 3,4504 → 5,9125 |
| Automatique · Windows · SVD fixe | 0,366 → 0,2266 | -38,1 % | 0,7994 → 3,2118 | +301,8 % | +240,2 % | 3,9169 → 5,2418 |
| Automatique · Windows · Réponse indicielle | 0,4312 → 0,5316 | +3,7 % | 3,025 → 2,852 | -35,6 % | -30,0 % | 5,295 → 6,9196 |
| Automatique · Windows · Boucle de rétroaction MDL | 0,379 → 1,3798 | +21,6 % | 0,7259 → 4,3503 | +53,6 % | +35,7 % | 3,3866 → 9,3722 |
| Automatique · Windows · Produit variable | 0,4786 → 0,9877 | -17,8 % | 1,8183 → 3,1281 | +179,8 % | +208,3 % | 3,7962 → 12,0691 |
| Automatique · Windows · FFT à une fréquence variable | 0,7321 → 2,4809 | +96,5 % | 1,5561 → 4,4302 | +26,9 % | +41,7 % | 4,5379 → 9,3408 |
| Automatique · Windows · Système linéaire | 0,3781 → 0,7848 | +46,7 % | 0,6949 → 2,2348 | +67,9 % | +31,6 % | 3,7626 → 5,1163 |
| Automatique · Windows · Produits vectoriels | 0,2596 → 1,2288 | +72,3 % | 1,181 → 3,2153 | -9,9 % | -18,1 % | 4,3657 → 15,2695 |
| Automatique · Windows · FFT à deux fréquences variables | 1,367 → 1,1785 | -13,8 % | 4,0264 → 4,1127 | +8,7 % | -2,8 % | 9,3766 → 5,6265 |
| Automatique · Windows · FFT complexe 997 | 0,5113 → 0,6548 | +17,7 % | 2,0146 → 3,0188 | +61,1 % | +85,9 % | 13,7699 → 4,9898 |
| Automatique · Windows · SVD variable | 0,4989 → 0,494 | +12,0 % | 0,8282 → 2,0703 | +73,0 % | +33,6 % | 2,4228 → 4,0086 |
| Automatique · Windows · SVD et rang | 0,5863 → 0,7104 | +21,2 % | 1,4841 → 1,4596 | +58,4 % | +30,1 % | 2,9607 → 4,4155 |
| Windows x64 · Produit 128 × 128 | 0,779 → 0,172 | -79,9 % | 2,4979 → 1,263 | -49,4 % | -59,0 % | 12,9118 → 3,2479 |
| Windows x64 · Produit 256 × 256 | 0,9848 → 0,0902 | -86,1 % | 3,1838 → 0,7291 | -81,9 % | -64,3 % | 6,1049 → 3,1857 |
| Windows x64 · Puissance matricielle | 0,7058 → 0,1204 | -82,9 % | 4,2495 → 0,5382 | -84,1 % | -75,5 % | 10,0654 → 2,4658 |
| Windows x64 · FFT fixe | 0,8254 → 0,9296 | +12,6 % | 1,6529 → 1,3133 | +11,7 % | +19,6 % | 6,0112 → 24,551 |
| Windows x64 · Filtrage | 1,5786 → 1,6724 | +11,3 % | 2,3437 → 2,5624 | +9,3 % | +10,7 % | 16,2154 → 10,3001 |
| Windows x64 · SVD fixe | 0,2488 → 0,366 | +47,1 % | 0,8361 → 3,1894 | +412,3 % | +403,1 % | 21,2552 → 19,7554 |
| Windows x64 · Réponse indicielle | 0,5612 → 1,501 | +203,7 % | 0,9776 → 4,7344 | +496,2 % | +624,2 % | 2,0327 → 50,5775 |
| Windows x64 · Boucle de rétroaction MDL | 0,372 → 0,6376 | +75,8 % | 1,0668 → 2,6605 | +351,6 % | +221,5 % | 2,1106 → 6,7026 |
| Windows x64 · Produit variable | 1,0736 → 2,4893 | +136,2 % | 3,0407 → 4,8569 | +197,8 % | +125,5 % | 8,9806 → 14,5097 |
| Windows x64 · FFT à une fréquence variable | 1,1284 → 2,1345 | +0,7 % | 1,5701 → 4,1668 | +164,7 % | +169,1 % | 13,2355 → 42,1389 |
| Windows x64 · Système linéaire | 0,6647 → 1,4887 | +105,2 % | 1,2304 → 5,2606 | +327,6 % | +524,8 % | 4,0372 → 33,9214 |
| Windows x64 · Produits vectoriels | 0,5657 → 0,58 | +2,5 % | 1,367 → 2,63 | +92,4 % | +61,1 % | 6,0719 → 3,3927 |
| Windows x64 · FFT à deux fréquences variables | 1,047 → 1,7121 | +75,4 % | 3,8757 → 4,3485 | +84,7 % | +39,7 % | 14,6211 → 7,7886 |
| Windows x64 · FFT complexe 997 | 0,9803 → 0,5537 | -34,3 % | 2,9055 → 2,2855 | -11,0 % | -15,3 % | 7,5615 → 3,2374 |
| Windows x64 · SVD variable | 0,4797 → 0,5622 | +2,0 % | 0,9868 → 1,4687 | +48,8 % | +34,7 % | 1,622 → 2,554 |
| Windows x64 · SVD et rang | 0,6352 → 0,8669 | +36,5 % | 1,088 → 2,9506 | +171,2 % | +170,0 % | 17,9151 → 7,6066 |
| WebAssembly SIMD · Produit 128 × 128 | 0,3855 → 0,1094 | -67,3 % | 1,7558 → 1,4392 | -10,8 % | +14,4 % | 8,9608 → 11,1364 |
| WebAssembly SIMD · Produit 256 × 256 | 0,4999 → 0,0574 | -85,8 % | 1,3533 → 0,759 | -37,8 % | +8,9 % | 5,4199 → 17,8789 |
| WebAssembly SIMD · Puissance matricielle | 0,1767 → 0,0909 | -48,6 % | 1,0345 → 0,4249 | -5,9 % | +38,6 % | 3,9264 → 22,588 |
| WebAssembly SIMD · FFT fixe | 0,474 → 0,4918 | +15,6 % | 2,6952 → 2,3699 | +191,4 % | +161,3 % | 3,7016 → 21,9065 |
| WebAssembly SIMD · Filtrage | 0,8403 → 0,7378 | +4,0 % | 2,0049 → 2,4829 | +107,4 % | +157,2 % | 4,349 → 11,4716 |
| WebAssembly SIMD · SVD fixe | 0,1819 → 0,122 | -32,2 % | 1,1937 → 3,3512 | +661,7 % | +642,1 % | 1,9521 → 14,7963 |
| WebAssembly SIMD · Réponse indicielle | 0,3793 → 0,3892 | +6,5 % | 0,7186 → 3,3777 | +230,0 % | +399,0 % | 2,1803 → 10,7991 |
| WebAssembly SIMD · Boucle de rétroaction MDL | 0,1719 → 0,333 | +11,5 % | 0,6513 → 2,0819 | +182,2 % | +111,4 % | 1,1113 → 8,9384 |
| WebAssembly SIMD · Produit variable | 0,6399 → 0,4484 | +31,1 % | 1,8566 → 2,8375 | +43,9 % | +62,0 % | 3,6725 → 6,1743 |
| WebAssembly SIMD · FFT à une fréquence variable | 0,7186 → 0,99 | +25,0 % | 2,4245 → 3,8288 | +57,9 % | +40,1 % | 4,5388 → 10,8656 |
| WebAssembly SIMD · Système linéaire | 0,3542 → 0,9147 | +132,9 % | 1,7375 → 3,4792 | +21,5 % | -22,0 % | 5,0932 → 8,195 |
| WebAssembly SIMD · Produits vectoriels | 0,365 → 0,5364 | +83,5 % | 1,6859 → 4,2418 | +151,6 % | +167,7 % | 2,1403 → 6,8568 |
| WebAssembly SIMD · FFT à deux fréquences variables | 0,5723 → 0,9184 | -9,6 % | 2,8453 → 3,1612 | +3,0 % | +11,5 % | 6,7379 → 19,2876 |
| WebAssembly SIMD · FFT complexe 997 | 0,4866 → 0,6119 | -35,7 % | 1,2455 → 3,1297 | +2,2 % | -53,1 % | 15,1717 → 6,7653 |
| WebAssembly SIMD · SVD variable | 1,3523 → 0,7093 | -11,6 % | 3,4581 → 2,5839 | -53,9 % | -53,4 % | 7,2459 → 7,2433 |
| WebAssembly SIMD · SVD et rang | 0,7248 → 1,0354 | +6,2 % | 2,483 → 2,9108 | -25,5 % | -37,5 % | 8,1621 → 5,0254 |

## Les 16 cas Windows après les autres tests · millisecondes

Les six passages de ce contrôle sont effectués dans l’ordre BA, AB, BA. Chaque phase exécute un lot de seize scripts avant de changer de version. Les résultats des 149 800 valeurs de chaque passage sont comparés aux fichiers MATLAB conservés.

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Rust seul · Windows GNU · Produit 128 × 128 | 0,0251 → 0,0248 | +0,8 % | 0,0268 → 0,0252 | -6,7 % | +2,2 % | 0,0366 → 0,0314 |
| Rust seul · Windows GNU · Produit 256 × 256 | 0,1121 → 0,1278 | +14,2 % | 0,2122 → 0,1487 | -8,0 % | -24,7 % | 0,3036 → 0,2362 |
| Rust seul · Windows GNU · Puissance matricielle | 0,0474 → 0,0457 | -2,8 % | 0,0597 → 0,0559 | +7,5 % | -21,1 % | 0,1591 → 0,1182 |
| Rust seul · Windows GNU · FFT fixe | 0,3379 → 0,3006 | -7,8 % | 0,4623 → 0,3955 | -6,3 % | -22,5 % | 0,6258 → 0,5636 |
| Rust seul · Windows GNU · Filtrage | 0,7135 → 0,6831 | -4,3 % | 0,892 → 0,8258 | -7,4 % | -3,6 % | 0,9833 → 1,363 |
| Rust seul · Windows GNU · SVD fixe | 0,0052 → 0,0054 | +3,8 % | 0,0056 → 0,0057 | +0,9 % | +0,0 % | 0,0058 → 0,0061 |
| Rust seul · Windows GNU · Réponse indicielle | 0,1116 → 0,1098 | +0,9 % | 0,1825 → 0,1817 | -0,4 % | +9,5 % | 0,2038 → 0,8193 |
| Rust seul · Windows GNU · Boucle de rétroaction MDL | 0,0255 → 0,0279 | +18,1 % | 0,0383 → 0,0344 | -22,5 % | -22,8 % | 0,079 → 0,065 |
| Rust seul · Windows GNU · Produit variable | 0,4205 → 0,3307 | -21,4 % | 0,5128 → 0,4521 | -11,8 % | -7,1 % | 0,7433 → 1,8947 |
| Rust seul · Windows GNU · FFT à une fréquence variable | 0,3115 → 0,2339 | -23,3 % | 0,4496 → 0,3883 | -7,7 % | +3,2 % | 0,7199 → 1,0463 |
| Rust seul · Windows GNU · Système linéaire | 0,0584 → 0,0442 | -26,5 % | 0,1229 → 0,0513 | -55,3 % | -30,4 % | 0,1727 → 0,1362 |
| Rust seul · Windows GNU · Produits vectoriels | 0,0175 → 0,0169 | -4,6 % | 0,0539 → 0,0421 | -22,0 % | -32,3 % | 0,1224 → 0,0877 |
| Rust seul · Windows GNU · FFT à deux fréquences variables | 0,2524 → 0,2324 | -7,9 % | 0,3805 → 0,3437 | -16,5 % | -34,2 % | 0,7953 → 0,4592 |
| Rust seul · Windows GNU · FFT complexe 997 | 0,0332 → 0,0304 | -20,2 % | 0,0627 → 0,0309 | -49,0 % | -68,8 % | 0,2241 → 0,5388 |
| Rust seul · Windows GNU · SVD variable | 0,103 → 0,1002 | -2,7 % | 0,1394 → 0,1439 | -3,7 % | -17,9 % | 0,4287 → 0,2257 |
| Rust seul · Windows GNU · SVD et rang | 0,1073 → 0,1048 | -2,3 % | 0,1168 → 0,1707 | +51,6 % | +140,5 % | 0,2475 → 1,3568 |
| Automatique · Windows · Produit 128 × 128 | 0,1013 → 0,0436 | -68,6 % | 0,3112 → 0,1459 | -58,1 % | -45,4 % | 0,4061 → 0,5469 |
| Automatique · Windows · Produit 256 × 256 | 0,2554 → 0,0469 | -81,6 % | 0,5166 → 0,1722 | -68,1 % | -70,0 % | 1,0368 → 1,6872 |
| Automatique · Windows · Puissance matricielle | 0,0902 → 0,0343 | -62,0 % | 0,1669 → 0,1283 | -45,7 % | -40,2 % | 0,3857 → 0,8327 |
| Automatique · Windows · FFT fixe | 0,3354 → 0,4558 | +35,9 % | 0,5668 → 1,1923 | +137,4 % | +129,3 % | 1,0187 → 5,8071 |
| Automatique · Windows · Filtrage | 0,4455 → 0,5127 | -3,4 % | 0,8087 → 0,9383 | +7,2 % | -15,1 % | 2 → 1,5113 |
| Automatique · Windows · SVD fixe | 0,146 → 0,0364 | -75,1 % | 0,3299 → 0,0848 | -70,9 % | -73,9 % | 0,8204 → 0,2363 |
| Automatique · Windows · Réponse indicielle | 0,1419 → 0,1552 | +9,4 % | 0,3216 → 0,3414 | +2,3 % | +16,4 % | 0,4086 → 2,0542 |
| Automatique · Windows · Boucle de rétroaction MDL | 0,1893 → 0,2132 | +15,6 % | 0,538 → 0,3809 | -26,9 % | -32,9 % | 1,0863 → 0,9389 |
| Automatique · Windows · Produit variable | 0,2703 → 0,3225 | +19,3 % | 0,4835 → 0,6982 | +47,3 % | +51,2 % | 1,0443 → 1,7949 |
| Automatique · Windows · FFT à une fréquence variable | 0,4559 → 0,4988 | +9,3 % | 0,6889 → 0,8786 | +41,3 % | +27,8 % | 1,0915 → 5,075 |
| Automatique · Windows · Système linéaire | 0,1716 → 0,2925 | +71,8 % | 0,4246 → 0,6226 | +46,6 % | +25,9 % | 0,7099 → 2,3371 |
| Automatique · Windows · Produits vectoriels | 0,1131 → 0,2658 | +135,0 % | 0,4876 → 0,6997 | +41,1 % | +50,7 % | 0,8862 → 7,5264 |
| Automatique · Windows · FFT à deux fréquences variables | 0,5392 → 0,47 | -12,8 % | 0,7433 → 1,5318 | +106,1 % | +174,0 % | 0,8289 → 3,9897 |
| Automatique · Windows · FFT complexe 997 | 0,2101 → 0,2971 | +52,0 % | 0,3417 → 0,6034 | +76,6 % | +194,3 % | 0,6639 → 1,9336 |
| Automatique · Windows · SVD variable | 0,3267 → 0,4163 | +7,3 % | 0,5574 → 0,6664 | +18,4 % | +14,5 % | 1,1144 → 1,0333 |
| Automatique · Windows · SVD et rang | 0,3218 → 0,4581 | +28,5 % | 0,5845 → 0,7572 | +29,6 % | +46,1 % | 1,1516 → 4,1803 |
| Windows x64 · Produit 128 × 128 | 0,1621 → 0,0358 | -74,0 % | 0,5351 → 0,1426 | -73,6 % | -61,2 % | 0,7861 → 0,2833 |
| Windows x64 · Produit 256 × 256 | 0,2745 → 0,0315 | -86,3 % | 0,618 → 0,0577 | -91,1 % | -87,1 % | 0,8369 → 0,1648 |
| Windows x64 · Puissance matricielle | 0,1975 → 0,03 | -80,8 % | 0,4739 → 0,1567 | -69,3 % | -71,5 % | 0,7795 → 0,7341 |
| Windows x64 · FFT fixe | 0,572 → 0,5771 | +10,4 % | 0,7903 → 0,8051 | +10,8 % | +6,0 % | 0,8668 → 3,3349 |
| Windows x64 · Filtrage | 0,9909 → 1,1235 | +20,4 % | 1,3858 → 1,3119 | +14,0 % | +17,7 % | 1,9899 → 4,3774 |
| Windows x64 · SVD fixe | 0,1889 → 0,0828 | -68,4 % | 0,4752 → 0,1632 | -66,0 % | -67,3 % | 0,847 → 13,952 |
| Windows x64 · Réponse indicielle | 0,3192 → 0,2784 | +4,6 % | 0,5073 → 0,5178 | +7,1 % | -18,6 % | 0,8889 → 5,8632 |
| Windows x64 · Boucle de rétroaction MDL | 0,1686 → 0,1606 | -1,2 % | 0,4289 → 0,5085 | +32,6 % | +5,1 % | 0,7346 → 0,7984 |
| Windows x64 · Produit variable | 0,5822 → 0,6888 | +30,9 % | 0,7927 → 0,8405 | +6,0 % | +8,4 % | 1,109 → 1,8936 |
| Windows x64 · FFT à une fréquence variable | 0,574 → 0,5589 | +5,4 % | 0,8428 → 0,7615 | -9,6 % | -6,6 % | 1,4669 → 2,4403 |
| Windows x64 · Système linéaire | 0,1992 → 0,1665 | -25,5 % | 0,545 → 0,4348 | -20,2 % | +0,8 % | 0,952 → 3,7796 |
| Windows x64 · Produits vectoriels | 0,1615 → 0,1877 | +16,2 % | 0,4616 → 0,5136 | +11,3 % | +26,8 % | 0,7723 → 5,8305 |
| Windows x64 · FFT à deux fréquences variables | 0,5066 → 0,4477 | -11,6 % | 0,7956 → 0,7289 | -3,1 % | +9,9 % | 1,4841 → 10,1261 |
| Windows x64 · FFT complexe 997 | 0,2222 → 0,1944 | -19,9 % | 0,5215 → 0,5452 | +46,9 % | -6,9 % | 1,0253 → 1,3344 |
| Windows x64 · SVD variable | 0,2558 → 0,4262 | +20,7 % | 0,577 → 0,6523 | +13,1 % | +17,4 % | 0,9745 → 9,3292 |
| Windows x64 · SVD et rang | 0,2597 → 0,3247 | +16,6 % | 0,5132 → 0,6126 | +18,2 % | +28,4 % | 0,7912 → 7,0402 |
| WebAssembly SIMD · Produit 128 × 128 | 0,1855 → 0,0347 | -76,3 % | 0,3203 → 0,0933 | -71,5 % | -59,7 % | 0,3698 → 0,1645 |
| WebAssembly SIMD · Produit 256 × 256 | 0,2834 → 0,0506 | -85,1 % | 0,4916 → 0,1399 | -71,5 % | -67,0 % | 0,602 → 0,2506 |
| WebAssembly SIMD · Puissance matricielle | 0,141 → 0,0293 | -79,6 % | 0,293 → 0,0509 | -80,2 % | -81,8 % | 0,4481 → 0,1637 |
| WebAssembly SIMD · FFT fixe | 0,3952 → 0,4381 | +10,9 % | 0,6132 → 0,664 | +12,5 % | +6,0 % | 1,1315 → 3,3782 |
| WebAssembly SIMD · Filtrage | 0,5176 → 0,4905 | -4,3 % | 0,8414 → 0,8943 | +0,6 % | +15,9 % | 0,9758 → 2,8699 |
| WebAssembly SIMD · SVD fixe | 0,0702 → 0,0727 | -4,0 % | 0,2515 → 0,1792 | -28,7 % | -40,3 % | 0,3358 → 0,281 |
| WebAssembly SIMD · Réponse indicielle | 0,1691 → 0,1657 | -3,6 % | 0,2971 → 0,2388 | -22,9 % | -22,7 % | 0,4918 → 0,8803 |
| WebAssembly SIMD · Boucle de rétroaction MDL | 0,0816 → 0,0668 | -18,1 % | 0,3217 → 0,3728 | +15,9 % | -14,1 % | 0,7769 → 0,9288 |
| WebAssembly SIMD · Produit variable | 0,3001 → 0,3666 | +43,1 % | 0,5135 → 0,5738 | +45,4 % | +37,6 % | 0,7118 → 1,1951 |
| WebAssembly SIMD · FFT à une fréquence variable | 0,4085 → 0,3925 | +5,0 % | 0,6788 → 0,6939 | -16,0 % | -11,2 % | 1,1258 → 1,7966 |
| WebAssembly SIMD · Système linéaire | 0,1305 → 0,1759 | +34,8 % | 0,2141 → 0,3859 | +80,2 % | +34,1 % | 0,3991 → 0,6204 |
| WebAssembly SIMD · Produits vectoriels | 0,1055 → 0,1513 | +77,2 % | 0,2953 → 0,3868 | +31,0 % | +37,6 % | 0,4551 → 0,6227 |
| WebAssembly SIMD · FFT à deux fréquences variables | 0,4417 → 0,475 | +11,0 % | 0,6078 → 0,6879 | +15,7 % | -7,7 % | 1,058 → 1,1568 |
| WebAssembly SIMD · FFT complexe 997 | 0,2003 → 0,2046 | +2,1 % | 0,4247 → 0,3571 | -20,6 % | -21,4 % | 1,0329 → 0,6909 |
| WebAssembly SIMD · SVD variable | 0,4483 → 0,3522 | -21,4 % | 0,6085 → 0,5287 | -13,1 % | -5,0 % | 0,766 → 1,2703 |
| WebAssembly SIMD · SVD et rang | 0,3988 → 0,4008 | -8,4 % | 0,6751 → 0,6728 | -19,1 % | -19,8 % | 1,2284 → 2,6363 |

## VS Code et rendu · millisecondes

Trois installations isolées par version et moteur. Le premier passage a lieu pendant les tests Rust, les deux derniers après les autres bancs. Ordres des versions en portable AB, AB, BA et en natif BA, BA, AB. Après cinq préchauffages, 31 appels à la commande runSection sur le même carré de 128, silencieux ou avec affichage. La fenêtre inclut le retour de la commande et exclut le démarrage du logiciel. Le contrôle final vérifie la première valeur du produit. Ces profils ne permettent pas de conclure à un gain reproductible.

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · Section silencieuse | 0,9914 → 1,0357 | +4,5 % | 2,5402 → 5,4284 | +113,7 % | +20,7 % | 18,7125 → 13,0009 |
| Windows x64 · Section avec affichage | 1,786 → 1,5862 | -7,8 % | 8,6886 → 3,4746 | -38,8 % | -60,4 % | 29,5454 → 137,0023 |
| WebAssembly SIMD · Section silencieuse | 0,8891 → 0,8889 | -5,8 % | 2,5868 → 2,2867 | +8,9 % | +51,0 % | 5,0101 → 15,0246 |
| WebAssembly SIMD · Section avec affichage | 5,1033 → 4,1062 | -19,5 % | 13,5959 → 16,2849 | +17,8 % | +64,2 % | 20,1228 → 51,7476 |

| Profil | Cas | Médiane A → B | P95 A → B | Max A → B |
|---|---|---:|---:|---:|
| Profils locaux 1 · Windows x64 | Section silencieuse | 1,1268 → 1,1249 | 6,5221 → 2,0507 | 18,7125 → 5,1535 |
| Profils locaux 1 · Windows x64 | Section avec affichage | 1,9613 → 1,8091 | 10,7753 → 3,4746 | 29,5454 → 3,5144 |
| Profils locaux 2 · Windows x64 | Section silencieuse | 0,9158 → 1,0192 | 1,765 → 6,5069 | 10,7014 → 10,5523 |
| Profils locaux 2 · Windows x64 | Section avec affichage | 1,7188 → 1,5862 | 5,575 → 3,4123 | 17,8791 → 6,6658 |
| Profils locaux 3 · Windows x64 | Section silencieuse | 0,9914 → 1,0357 | 2,5402 → 5,4284 | 7,8244 → 13,0009 |
| Profils locaux 3 · Windows x64 | Section avec affichage | 1,786 → 1,4879 | 8,6886 → 32,9456 | 11,2117 → 137,0023 |
| Profils locaux 1 · WebAssembly SIMD | Section silencieuse | 1,4963 → 1,1262 | 2,5868 → 2,2867 | 2,8677 → 5,0887 |
| Profils locaux 1 · WebAssembly SIMD | Section avec affichage | 2,1567 → 6,6332 | 5,4225 → 25,1459 | 5,5931 → 51,7476 |
| Profils locaux 2 · WebAssembly SIMD | Section silencieuse | 0,8891 → 0,8379 | 3,15 → 5,8223 | 5,0101 → 15,0246 |
| Profils locaux 2 · WebAssembly SIMD | Section avec affichage | 5,1033 → 4,1062 | 13,8285 → 16,2849 | 20,1228 → 22,7014 |
| Profils locaux 3 · WebAssembly SIMD | Section silencieuse | 0,7983 → 0,8889 | 1,1639 → 1,2679 | 1,567 → 1,3077 |
| Profils locaux 3 · WebAssembly SIMD | Section avec affichage | 5,8581 → 2,297 | 13,5959 → 6,9494 | 18,003 → 37,9199 |

Le [banc graphique](../extension/test/render.cjs) réutilise le même adaptateur TypeScript avec les paquets extraits et une fenêtre Edge de 1 300 × 820. Il mesure le traitement synchrone puis le délai jusqu’à deux rappels d’animation, sur 31 répétitions. Une mesure de rendu ne comprend ni le calcul des données ni l’activation du panneau dans VS Code.

| Édition et scénario | Médianes A → B | Δ médiane | P95 A → B | Δ P95 | Δ P99 | Max A → B |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 · curve · sync | 5 → 5,2 | +4,0 % | 6,95 → 6,85 | -1,4 % | -8,7 % | 8 → 7,2 |
| Windows x64 · curve · twoFrames | 13,9 → 13,9 | +0,0 % | 15,2 → 16,3 | +7,2 % | -0,2 % | 16,6 → 16,5 |
| Windows x64 · space · sync | 3,4 → 3,3 | -2,9 % | 4,9 → 4,55 | -7,1 % | -6,6 % | 5 → 4,7 |
| Windows x64 · space · twoFrames | 30,2 → 29,2 | -3,3 % | 35,1 → 32,7 | -6,8 % | -7,3 % | 35,3 → 32,7 |
| Windows x64 · mixed · sync | 8,8 → 9,1 | +3,4 % | 10,8 → 11 | +1,9 % | +2,4 % | 11,2 → 11,5 |
| Windows x64 · mixed · twoFrames | 13,8 → 13,7 | -0,7 % | 16,9 → 17,95 | +6,2 % | +4,2 % | 20,2 → 20,8 |
| Windows x64 · surface · sync | 4,5 → 4,3 | -4,4 % | 5,4 → 5,6 | +3,7 % | +9,0 % | 5,7 → 6,3 |
| Windows x64 · surface · twoFrames | 17 → 16,4 | -3,5 % | 19,7 → 19,1 | -3,0 % | +2,0 % | 20,4 → 20,9 |
| WebAssembly SIMD · curve · sync | 5,5 → 5,7 | +3,6 % | 7,4 → 8,95 | +20,9 % | +33,4 % | 8 → 11 |
| WebAssembly SIMD · curve · twoFrames | 13,8 → 13,8 | -0,0 % | 14,35 → 13,95 | -2,8 % | -9,7 % | 17,3 → 15,2 |
| WebAssembly SIMD · space · sync | 3,6 → 3,1 | -13,9 % | 4,75 → 4,05 | -14,7 % | -8,6 % | 4,9 → 4,6 |
| WebAssembly SIMD · space · twoFrames | 30 → 30 | +0,0 % | 34,75 → 32,7 | -5,9 % | -10,9 % | 40,5 → 35,5 |
| WebAssembly SIMD · mixed · sync | 8,8 → 8,6 | -2,3 % | 10,85 → 11,4 | +5,1 % | +8,9 % | 10,9 → 11,9 |
| WebAssembly SIMD · mixed · twoFrames | 13,9 → 13,8 | -0,7 % | 16,9 → 17,05 | +0,9 % | -0,3 % | 19,1 → 19,1 |
| WebAssembly SIMD · surface · sync | 5 → 4,5 | -10,0 % | 5,95 → 5,35 | -10,1 % | -11,9 % | 6,3 → 5,5 |
| WebAssembly SIMD · surface · twoFrames | 13,9 → 16,4 | +18,0 % | 19,7 → 18,75 | -4,8 % | -9,8 % | 22,1 → 19,6 |

## MATLAB R2025b Update 7

Les résultats Linux de la vue MATLAB sont l’historique **0.55** vérifié dans [les données précédentes](benchmark-055.json). Sur 16 scripts, les nombres de médianes et P95 inférieurs à MATLAB sont 16 et 16 en Rust seul, 14 et 11 en automatique, 13 et 12 en natif avec worker, 14 et 8 en portable avec worker. La 0.56 ne dispose pas ici de nouveau temps MATLAB sur la même machine. Le rejeu des fichiers de référence R2025b sur Windows qualifie la précision, pas une vitesse relative à MATLAB.

## Reproduction

Extraire les VSIX dans deux répertoires conservant extension/out et extension/package.json. Depuis la racine, lancer les [mesures de queue](../test/perf/tails056.cjs), [noyaux](../test/perf/kernels056.cjs), [tubes](../test/perf/pipes051.py), [WASM direct](../test/perf/direct054.cjs) et [paires historiques Windows](../test/perf/compare046.cjs) avec MFV_COMPARE=056. Les scripts stricts s’arrêtent au premier échec. La recette locale a aussi relevé séparément chaque cas en échec avant de poursuivre les cas indépendants. Les séries validées et les noms des rejets figurent dans [le JSON](benchmark-056.json).
