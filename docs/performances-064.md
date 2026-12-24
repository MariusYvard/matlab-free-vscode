# Performances et qualification 0.64.0

[Révision testée](https://github.com/MariusYvard/matlab-free-vscode/commit/4be92360798e65f0896b4030cd22de05b18e0c91) · [Base 0.63](https://github.com/MariusYvard/matlab-free-vscode/commit/35bc688f1cddada1a604f39bf029cadb899ea303) · [Données brutes](benchmark-064.json) · [Rapport interactif](performances-064.html)

[Compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51390518676) · [MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51390518451) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51553911777) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51553933202) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51553951793) · [Compilation croisée](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51390520736) · [Architecture](architecture-064.md) · [Comparatif](comparatif-064.md) · [Guide](version-064.md)

## Ce qui change pour les utilisateurs

Quand une seule ligne change dans un produit 32 × 32 × 32, le moteur peut maintenant recalculer la bande concernée. Le P95 baisse dans les six éditions sur le test direct. Les mêmes optimisations ne suffisent pas à stabiliser les produits rectangulaires sous Linux x64 et WebAssembly.

Pour les commandes passant par le worker, 27 des 36 comparaisons ont un P95 plus court. Les six cas de Windows natif et de Linux ARM64 progressent selon cette mesure. Le seul P95 de worker en hausse lors des trois campagnes est le cas large sur Apple Silicon, avec une hausse médiane de 2,1 %. Les pointes isolées restent sensibles à la machine.

Le [guide](version-064.md) propose des scripts et les limites de chaque domaine. La [matrice de mesures](signatures-064.md) précise les expressions, les dimensions et les types contrôlés. Le [catalogue](couverture-064.md) distingue les noms documentés des résultats effectivement vérifiés.

## Comparer les six éditions

A désigne la 0.63.0 et B la 0.64.0, sauf indication contraire. Dans chaque campagne, les versions partagent la machine et alternent leur ordre de passage. Les trois campagnes utilisent des machines GitHub qui peuvent différer. Les comptes indiquent combien de scénarios ont une médiane des écarts relatifs négative. Les paires de temps sont les médianes des centiles par campagne. Les maxima sont les valeurs extrêmes observées. Ces deux calculs peuvent conduire à des classements différents.

| Édition | Worker P50 | P95 | P99 | Profil P95 | Direct P50 | P95 | FFT P95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 3/6 | 2/6 | 2/6 | 4/6 | 29/60 | 28/60 | 9/16 |
| Windows x64 | 3/6 | 6/6 | 5/6 | 4/6 | 38/60 | 38/60 | 11/16 |
| Linux x64 | 3/6 | 4/6 | 4/6 | 5/6 | 36/60 | 31/60 | 7/16 |
| Linux ARM64 | 4/6 | 6/6 | 3/6 | 5/6 | 24/60 | 26/60 | 7/16 |
| macOS Intel | 5/6 | 5/6 | 5/6 | 6/6 | 47/60 | 44/60 | 9/16 |
| macOS Apple Silicon | 3/6 | 4/6 | 5/6 | 5/6 | 28/60 | 38/60 | 12/16 |

### Workers avec 1 000 mesures par version et par campagne

| Édition | P50 | P90 | P95 | P99 | Max | P95 en hausse 3 fois | P95 en baisse 3 fois |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 3/6 | 3/6 | 2/6 | 2/6 | 5/6 | 0 | 0 |
| Windows x64 | 3/6 | 5/6 | 6/6 | 5/6 | 4/6 | 0 | 5 |
| Linux x64 | 3/6 | 4/6 | 4/6 | 4/6 | 4/6 | 0 | 1 |
| Linux ARM64 | 4/6 | 5/6 | 6/6 | 3/6 | 4/6 | 0 | 4 |
| macOS Intel | 5/6 | 4/6 | 5/6 | 5/6 | 2/6 | 0 | 3 |
| macOS Apple Silicon | 3/6 | 4/6 | 4/6 | 5/6 | 3/6 | 1 | 3 |

### Produits et FFT directs avec 120 mesures par version et par campagne

| Édition | P50 | P90 | P95 | P99 | Max | P95 en hausse 3 fois | P95 en baisse 3 fois |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 29/60 | 33/60 | 28/60 | 24/60 | 29/60 | 14 | 14 |
| Windows x64 | 38/60 | 36/60 | 38/60 | 33/60 | 27/60 | 9 | 17 |
| Linux x64 | 36/60 | 35/60 | 31/60 | 29/60 | 24/60 | 4 | 15 |
| Linux ARM64 | 24/60 | 30/60 | 26/60 | 26/60 | 32/60 | 13 | 11 |
| macOS Intel | 47/60 | 49/60 | 44/60 | 41/60 | 44/60 | 2 | 19 |
| macOS Apple Silicon | 28/60 | 34/60 | 38/60 | 34/60 | 28/60 | 9 | 13 |

### Détail des écarts de P95

| Édition | 3 lignes | 3 colonnes | FFT 997 | A et B | Axe 2 | FFT complexe 4 096 | Simulation variable |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | −2,1 % | −1,2 % | +0,0 % | −4,7 % | +10,5 % | −4,3 % | −0,9 % |
| Windows x64 | −15,4 % | −7,1 % | −2,4 % | −10,0 % | −4,3 % | +5,6 % | −2,1 % |
| Linux x64 | −12,6 % | +2,1 % | −1,1 % | +9,6 % | −1,6 % | +20,9 % | — |
| Linux ARM64 | −7,9 % | −2,1 % | −4,3 % | +4,1 % | +1,5 % | −3,5 % | — |
| macOS Intel | +0,1 % | −1,8 % | −1,1 % | +4,1 % | −4,5 % | +0,1 % | — |
| macOS Apple Silicon | −4,4 % | −5,1 % | +0,7 % | −7,1 % | +0,6 % | −0,5 % | — |

### Interpréter les écarts

Sur Apple Silicon, le P95 recule de 9,7 % sur le produit 32 × 32 × 32, de 7,1 % quand les deux opérandes changent et de 3,7 % sur la FFT réelle de 1 025 points. Le P99 augmente encore de 36,7 % pour le premier de ces cas. Le contrôle indépendant du petit produit, avec une seule écriture, donne aussi un P95 en hausse de 10,6 %. L’économie de calcul liée aux bandes est établie, la régularité des temps reste à améliorer.

Sur Linux x64, la hausse de 79,4 % du P95 sur 384 × 64 × 32 se reproduit dans les trois campagnes. Le P50 monte de 3,6 %. En contrôlant les chemins séparément avec une écriture, la hausse du P95 est de 8,8 % en sélection automatique et de 6,8 % après balayage. Le recalcul complet recule de 0,6 %. L’ordre des cas et l’état du cache diffèrent entre les protocoles. Ces résultats ne permettent pas d’attribuer tout l’écart à la copie des coefficients.

La FFT réelle de 1 025 points sous Linux x64 gagne 17,1 % au P50 et 1,3 % au P95. Le P99 augmente de 119,4 %. À 997 points complexes sur Apple Silicon, le P95 augmente de 3,7 %. Le passage de la compilation locale à la compilation croisée de la même révision change le P95 médian des écarts de −1,4 % et le P99 de +10,4 %. Aucun avantage général de compilation ne se dégage.

### Produits WebAssembly sous Windows

Les écarts ci-dessous donnent le P95 de la 0.64 par rapport à la 0.63, en pourcentage. Chaque colonne résume trois passages. Les neuf séries locales de 120 appels reprennent les 60 cas de la campagne GitHub. Les empreintes des moteurs et des résultats des 60 cas sont identiques d’une machine à l’autre. Le dernier contrôle cible quatre cas et compare chaque sortie des deux versions sur 2 000 appels, dont les 1 500 derniers servent au calcul.

| Cas | GitHub, 120 | PC, 120 | PC, compilation optimisée dès le départ | PC, Liftoff seul | PC, 1 500 à chaud |
|---|---:|---:|---:|---:|---:|
| 32 × 32 × 32 | −45,5 | −42,5 | −16,3 | −46,1 | −29,2 |
| Trois lignes modifiées | +130,6 | +4,1 | +0,1 | −14,7 | +1,2 |
| 384 × 64 × 32 | +325,5 | +0,7 | −8,9 | −17,8 | +1,2 |
| 512 × 64 × 32 | +435,0 | +4,1 | +7,5 | −24,0 | −0,8 |

Le poste Intel exécute Node 24.22.2 et les machines GitHub AMD EPYC exécutent Node 24.24.0. Les fortes hausses de la campagne courte restent visibles dans les résultats publiés. Le contrôle 384 × 64 × 32 avec trois écritures les retrouve partiellement sur GitHub en automatique (+164,9 %) et après balayage (+54,5 %), avec un coût de recalcul complet voisin (+0,4 %). Les essais locaux ne reproduisent pas l’amplitude du problème. Les options de compilation sont réservées au diagnostic. Il faudrait rejouer les séries longues sur le même processeur et la même version de Node pour isoler leur rôle.

### Dix évolutions de P95 les moins favorables par famille

Les temps de ces deux tableaux sont en millisecondes.

| Cible | Cas | P95 A → B | Écart | Passages en hausse |
|---|---:|---:|---:|---:|
| Linux x64 | Trois colonnes variables à droite | 176 → 174 | 2,112 % | 2/3 |
| macOS Apple Silicon | Produit 256 × 256 | 92,1 → 94 | 2,063 % | 3/3 |
| WebAssembly SIMD | Puissance matricielle | 72 → 75 | 1,265 % | 2/3 |
| WebAssembly SIMD | SVD fixe | 69 → 71 | 1,162 % | 2/3 |
| macOS Apple Silicon | FFT complexe 997 | 295 → 298,1 | 0,7193 % | 2/3 |
| macOS Intel | Produit à trois bandes variables | 1232 → 1233 | 0,08117 % | 2/3 |
| WebAssembly SIMD | Produit 256 × 256 | 85,05 → 87,1 | 0 % | 1/3 |
| WebAssembly SIMD | FFT complexe 997 | 255 → 255 | 0 % | 1/3 |
| Linux x64 | Produit 256 × 256 | 45 → 45 | 0 % | 1/3 |
| Linux ARM64 | SVD fixe | 64 → 64 | -0,0793 % | 1/3 |

| Cible | Cas | P95 A → B | Écart | Passages en hausse |
|---|---:|---:|---:|---:|
| WebAssembly SIMD | shape-512x64x32 | 0,0471 → 0,252 | 435 % | 3/3 |
| WebAssembly SIMD | shape-384x64x32 | 0,04041 → 0,182 | 325,5 % | 3/3 |
| WebAssembly SIMD | rows-3-auto | 0,09135 → 0,2171 | 130,6 % | 3/3 |
| Linux x64 | shape-384x64x32 | 0,08555 → 0,1581 | 79,39 % | 3/3 |
| Windows x64 | rows-4-full | 0,4292 → 0,5986 | 53,33 % | 3/3 |
| WebAssembly SIMD | rows-12-auto | 0,1111 → 0,1885 | 50,06 % | 3/3 |
| Windows x64 | rows-8-full | 0,3698 → 0,5359 | 44,91 % | 3/3 |
| Windows x64 | rows-3-full | 0,4603 → 0,6474 | 40,72 % | 3/3 |
| Windows x64 | rows-1-full | 0,5748 → 0,7026 | 31,6 % | 3/3 |
| Windows x64 | rows-12-full | 0,3833 → 0,4339 | 24,53 % | 3/3 |

## Validation scientifique

Le [workflow de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51390518451) produit les MAT et SLX avec MATLAB R2025b. La suite historique de 412 sorties comporte 95 978 éléments par mode. Les contrôles complémentaires ciblent notamment 33 sorties de fonctions spéciales et géométrie, 603 valeurs de filtre, 25 025 valeurs du pont et 6 000 valeurs d'énergie dérivées. Les contrôles se chevauchent. Ces totaux ne représentent pas des nombres de fonctions distinctes.

La [première tentative](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51387920736) a révélé le codage compact de certains doubles MAT. Les fichiers récupérés ont aussi montré la forme colonne des masques et le port SLX sans indice. [La correction](https://github.com/MariusYvard/matlab-free-vscode/commit/4be92360798e65f0896b4030cd22de05b18e0c91) conserve les contrôles de classe, de dimensions et de valeurs. [Détail des appels](signatures-064.md) · [Inventaire et limites](couverture-064.md) · [Simulation](simulation-064.md).

Sur Windows, 479 tests Rust réussis, Clippy strict et formatage. Les 213 tests Node exécutés en portable sont complétés par les trois tests natifs de reprise. Les essais sur les VSIX installés comportent des parcours MAT et classes. La vérification d'accessibilité porte sur le clavier et l'arbre Chromium. La restitution vocale par NVDA reste à vérifier.

## Face à MATLAB R2025b

Nombre de temps plus courts que MATLAB sur les 16 cas Linux de chaque version. Les résultats des différentes campagnes MATLAB ne proviennent pas nécessairement du même processeur. Comparer les moteurs avec le témoin de leur campagne.

| Moteur | 0.63 P50 | P95 | P99 | 0.64 P50 | P95 | P99 |
|---|---:|---:|---:|---:|---:|---:|
| Rust seul | 16/16 | 16/16 | 16/16 | 16/16 | 16/16 | 16/16 |
| Worker natif | 15/16 | 13/16 | 10/16 | 15/16 | 13/16 | 10/16 |
| Automatique | 15/16 | 13/16 | 11/16 | 14/16 | 13/16 | 12/16 |
| Worker WASM | 14/16 | 7/16 | 6/16 | 13/16 | 7/16 | 6/16 |

Les temps ci-dessous comparent MATLAB à la 0.64 dans la même exécution.

| MATLAB → extension en ms | P50 | P95 | P99 | Maxima |
|---|---:|---:|---:|---:|
| Rust seul · Produit 128 × 128 | 0,343 → 0,02005 | 0,372 → 0,02498 | 0,3859 → 0,03536 | 0,391 → 0,03973 |
| Rust seul · Produit 256 × 256 | 1,511 → 0,1457 | 1,55 → 0,1631 | 1,575 → 0,169 | 1,585 → 0,1701 |
| Rust seul · Puissance matricielle | 0,075 → 0,008344 | 0,0935 → 0,008685 | 0,0996 → 0,009483 | 0,102 → 0,009807 |
| Rust seul · FFT fixe | 0,181 → 0,05302 | 0,199 → 0,0612 | 0,2223 → 0,06981 | 0,231 → 0,07065 |
| Rust seul · Filtrage | 0,375 → 0,1543 | 0,391 → 0,1739 | 0,3947 → 0,1751 | 0,395 → 0,1756 |
| Rust seul · SVD fixe | 0,11 → 0,003381 | 0,1385 → 0,004313 | 0,1653 → 0,005006 | 0,174 → 0,005022 |
| Rust seul · Réponse indicielle | 1,525 → 0,05228 | 1,598 → 0,06056 | 1,971 → 0,06469 | 2,119 → 0,06529 |
| Rust seul · Boucle de rétroaction MDL | 55,74 → 0,01826 | 61,21 → 0,01858 | 61,76 → 0,01881 | 61,92 → 0,0189 |
| Rust seul · Produit variable | 0,758 → 0,05939 | 0,789 → 0,06951 | 0,8003 → 0,07732 | 0,803 → 0,08023 |
| Rust seul · FFT à une fréquence variable | 0,659 → 0,08169 | 0,694 → 0,0931 | 0,7016 → 0,09538 | 0,704 → 0,09629 |
| Rust seul · Système linéaire | 0,455 → 0,01471 | 0,486 → 0,015 | 0,4954 → 0,02041 | 0,499 → 0,0227 |
| Rust seul · Produits vectoriels | 0,048 → 0,00999 | 0,0655 → 0,01134 | 0,0761 → 0,01148 | 0,08 → 0,01152 |
| Rust seul · FFT à deux fréquences variables | 0,678 → 0,09507 | 0,7245 → 0,1056 | 0,7515 → 0,1135 | 0,762 → 0,1165 |
| Rust seul · FFT complexe 997 | 0,497 → 0,02629 | 0,532 → 0,02677 | 0,5644 → 0,03527 | 0,577 → 0,0389 |
| Rust seul · SVD variable | 0,489 → 0,08585 | 0,5215 → 0,09523 | 0,5296 → 0,09702 | 0,532 → 0,09754 |
| Rust seul · SVD et rang | 0,653 → 0,08537 | 0,699 → 0,09177 | 0,7025 → 0,09532 | 0,704 → 0,09588 |
| Worker natif · Produit 128 × 128 | 0,343 → 0,03913 | 0,372 → 0,05614 | 0,3859 → 0,06619 | 0,391 → 0,06863 |
| Worker natif · Produit 256 × 256 | 1,511 → 0,01802 | 1,55 → 0,02904 | 1,575 → 0,0364 | 1,585 → 0,03726 |
| Worker natif · Puissance matricielle | 0,075 → 0,03912 | 0,0935 → 0,04955 | 0,0996 → 0,0539 | 0,102 → 0,05484 |
| Worker natif · FFT fixe | 0,181 → 0,1767 | 0,199 → 0,4244 | 0,2223 → 0,5877 | 0,231 → 0,6564 |
| Worker natif · Filtrage | 0,375 → 0,3696 | 0,391 → 0,6106 | 0,3947 → 0,6976 | 0,395 → 0,6982 |
| Worker natif · SVD fixe | 0,11 → 0,03648 | 0,1385 → 0,06094 | 0,1653 → 0,07685 | 0,174 → 0,0832 |
| Worker natif · Réponse indicielle | 1,525 → 0,1154 | 1,598 → 0,2257 | 1,971 → 0,5053 | 2,119 → 0,618 |
| Worker natif · Boucle de rétroaction MDL | 55,74 → 0,1138 | 61,21 → 0,2714 | 61,76 → 0,5022 | 61,92 → 0,6008 |
| Worker natif · Produit variable | 0,758 → 0,2052 | 0,789 → 0,34 | 0,8003 → 0,5805 | 0,803 → 0,6825 |
| Worker natif · FFT à une fréquence variable | 0,659 → 0,1959 | 0,694 → 0,5298 | 0,7016 → 0,6917 | 0,704 → 0,7194 |
| Worker natif · Système linéaire | 0,455 → 0,09876 | 0,486 → 0,2959 | 0,4954 → 0,5465 | 0,499 → 0,6506 |
| Worker natif · Produits vectoriels | 0,048 → 0,07028 | 0,0655 → 0,3032 | 0,0761 → 0,5758 | 0,08 → 0,675 |
| Worker natif · FFT à deux fréquences variables | 0,678 → 0,181 | 0,7245 → 0,3339 | 0,7515 → 0,5537 | 0,762 → 0,6473 |
| Worker natif · FFT complexe 997 | 0,497 → 0,1068 | 0,532 → 0,2313 | 0,5644 → 0,5771 | 0,577 → 0,7246 |
| Worker natif · SVD variable | 0,489 → 0,1808 | 0,5215 → 0,2946 | 0,5296 → 0,6232 | 0,532 → 0,7579 |
| Worker natif · SVD et rang | 0,653 → 0,1806 | 0,699 → 0,2878 | 0,7025 → 0,5305 | 0,704 → 0,6271 |
| Automatique · Produit 128 × 128 | 0,343 → 0,01978 | 0,372 → 0,05564 | 0,3859 → 0,07903 | 0,391 → 0,08644 |
| Automatique · Produit 256 × 256 | 1,511 → 0,02168 | 1,55 → 0,0521 | 1,575 → 0,06299 | 1,585 → 0,0662 |
| Automatique · Puissance matricielle | 0,075 → 0,02286 | 0,0935 → 0,03981 | 0,0996 → 0,04661 | 0,102 → 0,04702 |
| Automatique · FFT fixe | 0,181 → 0,1667 | 0,199 → 0,2739 | 0,2223 → 0,592 | 0,231 → 0,7259 |
| Automatique · Filtrage | 0,375 → 0,3844 | 0,391 → 0,5291 | 0,3947 → 0,6728 | 0,395 → 0,731 |
| Automatique · SVD fixe | 0,11 → 0,01582 | 0,1385 → 0,03606 | 0,1653 → 0,05312 | 0,174 → 0,05861 |
| Automatique · Réponse indicielle | 1,525 → 0,1399 | 1,598 → 0,2016 | 1,971 → 0,5291 | 2,119 → 0,6694 |
| Automatique · Boucle de rétroaction MDL | 55,74 → 0,1111 | 61,21 → 0,2719 | 61,76 → 0,2746 | 61,92 → 0,2753 |
| Automatique · Produit variable | 0,758 → 0,1956 | 0,789 → 0,3133 | 0,8003 → 0,5039 | 0,803 → 0,5847 |
| Automatique · FFT à une fréquence variable | 0,659 → 0,1733 | 0,694 → 0,3254 | 0,7016 → 0,5885 | 0,704 → 0,6913 |
| Automatique · Système linéaire | 0,455 → 0,09688 | 0,486 → 0,2073 | 0,4954 → 0,5085 | 0,499 → 0,6377 |
| Automatique · Produits vectoriels | 0,048 → 0,1247 | 0,0655 → 0,6228 | 0,0761 → 0,9833 | 0,08 → 1,019 |
| Automatique · FFT à deux fréquences variables | 0,678 → 0,1828 | 0,7245 → 0,3364 | 0,7515 → 0,565 | 0,762 → 0,6555 |
| Automatique · FFT complexe 997 | 0,497 → 0,1058 | 0,532 → 0,1995 | 0,5644 → 0,556 | 0,577 → 0,6989 |
| Automatique · SVD variable | 0,489 → 0,1949 | 0,5215 → 0,2922 | 0,5296 → 0,5016 | 0,532 → 0,5902 |
| Automatique · SVD et rang | 0,653 → 0,1902 | 0,699 → 0,3069 | 0,7025 → 0,535 | 0,704 → 0,6266 |
| Worker WASM · Produit 128 × 128 | 0,343 → 0,01862 | 0,372 → 0,04885 | 0,3859 → 0,06939 | 0,391 → 0,07767 |
| Worker WASM · Produit 256 × 256 | 1,511 → 0,01852 | 1,55 → 0,03811 | 1,575 → 0,06361 | 1,585 → 0,07299 |
| Worker WASM · Puissance matricielle | 0,075 → 0,03858 | 0,0935 → 0,05031 | 0,0996 → 0,055 | 0,102 → 0,05506 |
| Worker WASM · FFT fixe | 0,181 → 0,2353 | 0,199 → 0,5499 | 0,2223 → 0,9086 | 0,231 → 1,028 |
| Worker WASM · Filtrage | 0,375 → 0,3879 | 0,391 → 0,5997 | 0,3947 → 1,298 | 0,395 → 1,584 |
| Worker WASM · SVD fixe | 0,11 → 0,03643 | 0,1385 → 0,06848 | 0,1653 → 0,07489 | 0,174 → 0,07692 |
| Worker WASM · Réponse indicielle | 1,525 → 0,1096 | 1,598 → 0,4534 | 1,971 → 0,8047 | 2,119 → 0,8654 |
| Worker WASM · Boucle de rétroaction MDL | 55,74 → 0,06754 | 61,21 → 0,1363 | 61,76 → 0,2422 | 61,92 → 0,2823 |
| Worker WASM · Produit variable | 0,758 → 0,2086 | 0,789 → 0,8085 | 0,8003 → 1,169 | 0,803 → 1,299 |
| Worker WASM · FFT à une fréquence variable | 0,659 → 0,2974 | 0,694 → 0,9372 | 0,7016 → 1,846 | 0,704 → 2,141 |
| Worker WASM · Système linéaire | 0,455 → 0,1036 | 0,486 → 1,796 | 0,4954 → 2,976 | 0,499 → 3,069 |
| Worker WASM · Produits vectoriels | 0,048 → 0,1047 | 0,0655 → 0,5827 | 0,0761 → 1,825 | 0,08 → 2,289 |
| Worker WASM · FFT à deux fréquences variables | 0,678 → 0,3556 | 0,7245 → 1,496 | 0,7515 → 2,467 | 0,762 → 2,842 |
| Worker WASM · FFT complexe 997 | 0,497 → 0,1647 | 0,532 → 1,145 | 0,5644 → 2,361 | 0,577 → 2,844 |
| Worker WASM · SVD variable | 0,489 → 0,3201 | 0,5215 → 0,4813 | 0,5296 → 0,7024 | 0,532 → 0,7892 |
| Worker WASM · SVD et rang | 0,653 → 0,3424 | 0,699 → 0,7808 | 0,7025 → 1,264 | 0,704 → 1,355 |

## VS Code installé sous Windows

Les trois premières paires par moteur mesurent la commande. Les six paires suivantes alternent les versions et l'ordre des moteurs. Les profils sont isolés. Le poste était utilisé en parallèle, avec des pointes de charge et des fermetures de processus très lentes. Les temps de lancement et de fermeture du navigateur sont exclus. Les résultats décrivent ce poste et ne constituent pas une garantie de latence.

La première mesure portable 0.63 n'a pas confirmé la présence de B. Deux captures 0.64 se sont interrompues à 153 et 83 lots, sur les 165 attendus. Ces séries ont été rejouées en entier, avec vérification de l’éditeur actif et des délais d’attente de test allongés. Le rapport exige une fin normale, le moteur demandé, les valeurs attendues et la série complète. Il conserve les pointes des séries valides.

### Trois paires par moteur

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit sans affichage | 0,3956 → 0,4141 | 0,9681 → 5,111 | +428,0 % | 6,218 → 15,41 | 65,31 → 63,57 |
| WebAssembly SIMD · Produit avec disp | 0,4369 → 0,4446 | 7,065 → 4,94 | −30,1 % | 14,98 → 12,41 | 58,64 → 80,8 |
| Windows x64 · Produit sans affichage | 0,4052 → 0,4526 | 1,053 → 2,574 | +13,3 % | 8,044 → 12,11 | 281,3 → 48,24 |
| Windows x64 · Produit avec disp | 0,4788 → 0,4027 | 3,468 → 3,533 | +56,5 % | 6,682 → 12,82 | 96,05 → 62,32 |

Les commandes fixes réexécutent une section fermée. Après sa première exécution, la session peut recopier une réponse reproductible. Les entrées modifiées des essais de calcul évitent ce raccourci.

### Six paires alternées par moteur

Le P95 de la commande avec affichage baisse sur les deux moteurs dans les six paires prises ensemble. Le résultat sans affichage en WebAssembly reste préoccupant, avec un P95 médian qui passe de 1,07 à 2,14 ms malgré une médiane proche de 0,375 ms. Sur le scénario distinct des rafales, le P95 jusqu'au texte visible sur les 120 premiers lots baisse de 8,5 % en WebAssembly et augmente de 7,3 % en natif. Mesurer seulement le retour de la commande donnerait une lecture incomplète du délai ressenti.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit sans affichage | 0,3752 → 0,3742 | 1,069 → 2,142 | +78,8 % | 10,58 → 7,591 | 69,26 → 47,36 |
| WebAssembly SIMD · Produit avec disp | 0,3593 → 0,3866 | 1,172 → 0,7649 | −18,7 % | 4,543 → 3,917 | 68,23 → 38 |
| Windows x64 · Produit sans affichage | 0,3766 → 0,3546 | 0,8945 → 0,7412 | −4,9 % | 7,569 → 2,838 | 39,61 → 57,76 |
| Windows x64 · Produit avec disp | 0,3747 → 0,3292 | 0,8375 → 0,7434 | −15,3 % | 4,391 → 2,699 | 38,08 → 42,25 |

### Décomposition dans l'hôte 0.64

Un passage instrumenté supplémentaire décompose 1 000 commandes par cas, en microsecondes. Le cas fixed ne contient pas disp. Le cas recalc affiche un coefficient du produit. Le temps de présentation comprend l'ajout ou la mise en attente du texte et la mise à jour des variables. Le temps de session couvre le passage dans RustSession, y compris si sa réponse est mémorisée. Les quantiles de colonnes ne s'additionnent pas.

| Cible | Cas | Centile | Avant entrée | Préparation | Session | Présentation | Retour | Total |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Windows natif | fixed | P50 | 345,1 | 1 | 14,75 | 3,9 | 323,2 | 748,1 |
| Windows natif | fixed | P95 | 3217 | 1,7 | 63,76 | 8,3 | 4424 | 6926 |
| Windows natif | recalc | P50 | 395,5 | 0,9 | 17,6 | 2,25 | 381,2 | 868,9 |
| Windows natif | recalc | P95 | 2238 | 1,8 | 58,41 | 3,8 | 3017 | 4739 |
| WASM | fixed | P50 | 311,2 | 1 | 14,1 | 3,8 | 299,4 | 674,7 |
| WASM | fixed | P95 | 2133 | 1,7 | 42,1 | 8,3 | 1921 | 4259 |
| WASM | recalc | P50 | 368,5 | 0,9 | 12,3 | 2 | 339,1 | 789,6 |
| WASM | recalc | P95 | 2527 | 1,6 | 47,61 | 3,905 | 2334 | 4534 |

### Rafales et panneau de sortie

Le test modifie la section et attend la valeur attendue dans le panneau. Le second repère attend deux rappels de rafraîchissement. Les 120 premiers lots et les 40 derniers suivent cinq lots d'amorçage. Le moteur demandé est contrôlé après 1 320 commandes.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 37,08 → 38,47 | 59,12 → 55,16 | −8,5 % | 76,75 → 60,72 | 1,446e+04 → 73,92 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 48,33 → 50,74 | 71,8 → 66,57 | −10,2 % | 87,18 → 77,27 | 1,448e+04 → 88,92 |
| WebAssembly SIMD · Dernière commande → retour | 5,352 → 2,921 | 27,94 → 8,81 | −64,8 % | 38,01 → 12,8 | 119,6 → 20,21 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 95,86 → 77,75 | 156 → 103,2 | −33,8 % | 191,8 → 133,5 | 1,461e+04 → 159,6 |
| Windows x64 · Dernière commande → texte dans le panneau | 30,15 → 30,01 | 53,74 → 55,12 | +7,3 % | 62,41 → 79,47 | 5490 → 349,8 |
| Windows x64 · Dernière commande → deux rafraîchissements | 40,86 → 40,28 | 64,34 → 67,55 | +7,9 % | 74,33 → 90,7 | 5499 → 359,5 |
| Windows x64 · Dernière commande → retour | 1,378 → 1,342 | 4,318 → 7,992 | +85,1 % | 12,78 → 27,93 | 59,85 → 57,28 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 60,52 → 57,76 | 87,65 → 94,86 | +3,5 % | 122,2 → 120,2 | 5508 → 371,7 |

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 46,75 → 40,97 | 85,11 → 55,48 | −37,1 % | 97,55 → 71,84 | 5566 → 79,62 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 56,28 → 52,83 | 97,65 → 67,54 | −34,2 % | 106,5 → 86,53 | 5578 → 93,62 |
| WebAssembly SIMD · Dernière commande → retour | 12,53 → 4,214 | 36,69 → 8,587 | −73,3 % | 58,72 → 11,24 | 75,54 → 15,74 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 145,8 → 86,27 | 202,2 → 112,7 | −55,0 % | 321,3 → 114,6 | 5629 → 144,4 |
| Windows x64 · Dernière commande → texte dans le panneau | 34,78 → 29,88 | 54,95 → 52,78 | +3,2 % | 72,52 → 58,15 | 101,5 → 94,42 |
| Windows x64 · Dernière commande → deux rafraîchissements | 45,62 → 40,43 | 67,74 → 66,71 | +1,2 % | 85,74 → 70,33 | 108,7 → 102,8 |
| Windows x64 · Dernière commande → retour | 1,275 → 1,163 | 3,607 → 5,256 | +86,3 % | 5,188 → 8,565 | 45,21 → 23,95 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 61,48 → 59,74 | 86,41 → 82,73 | −0,4 % | 111,2 → 99,99 | 124,4 → 128,6 |

### Vues et exports

La préparation différée des coordonnées 3D ne démontre pas de gain sur la création des surfaces. Le P95 du traitement synchrone augmente de 13,0 % en portable et de 10,7 % en natif. En rotation, le P95 médian du traitement synchrone reste voisin de 0,2 ms sur les deux moteurs. La résolution des mesures limite l'interprétation de très petits écarts.

Le rendu et la rotation de surface sont mesurés séparément dans Chromium isolé. Les 31 passages suivent cinq échauffements. Deux rappels de rafraîchissement donnent un repère temporel, sans garantir le moment où le périphérique physique présente l’image.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Courbe · traitement synchrone | 5,2 → 5 | 7,75 → 6,6 | −14,8 % | 8,88 → 6,9 | 9,4 → 7,6 |
| WebAssembly SIMD · Courbe · deux rafraîchissements | 33,3 → 33,4 | 34,65 → 34,35 | −0,4 % | 34,7 → 34,54 | 35,5 → 35 |
| WebAssembly SIMD · Trajectoire 3D · traitement synchrone | 3,9 → 4,4 | 5,6 → 5,45 | +0,9 % | 5,6 → 5,84 | 5,8 → 6,2 |
| WebAssembly SIMD · Trajectoire 3D · deux rafraîchissements | 34 → 37,5 | 50,5 → 50,6 | +0,9 % | 51,4 → 51,12 | 51,6 → 51,5 |
| WebAssembly SIMD · Composition · traitement synchrone | 7,9 → 9,4 | 10,7 → 11,35 | +6,6 % | 11,01 → 13,5 | 17,5 → 14,4 |
| WebAssembly SIMD · Composition · deux rafraîchissements | 33,3 → 33,2 | 34,35 → 34,4 | −0,7 % | 35,52 → 34,84 | 50,6 → 49,4 |
| WebAssembly SIMD · Surface · traitement synchrone | 5,2 → 6,1 | 6,75 → 7,75 | +13,0 % | 9,12 → 8,11 | 10,6 → 8,7 |
| WebAssembly SIMD · Surface · deux rafraîchissements | 33,1 → 33,2 | 34,35 → 34,65 | +1,0 % | 34,81 → 34,98 | 35 → 48,8 |
| WebAssembly SIMD · Rotation de surface · traitement synchrone | 0,1 → 0,1 | 0,2 → 0,2 | +25,0 % | 0,2 → 0,27 | 0,2 → 0,3 |
| WebAssembly SIMD · Rotation de surface · deux rafraîchissements | 33 → 33,3 | 34,1 → 34,3 | +0,6 % | 34,31 → 34,51 | 34,7 → 35,1 |
| Windows x64 · Courbe · traitement synchrone | 5 → 5,4 | 6,85 → 8 | +13,5 % | 7,25 → 8,42 | 7,4 → 8,9 |
| Windows x64 · Courbe · deux rafraîchissements | 33,6 → 33,3 | 34,55 → 34,35 | +0,6 % | 34,88 → 34,78 | 35,2 → 35 |
| Windows x64 · Trajectoire 3D · traitement synchrone | 4 → 4,3 | 5,5 → 5,6 | +0,9 % | 6,63 → 5,98 | 12,7 → 6,2 |
| Windows x64 · Trajectoire 3D · deux rafraîchissements | 34 → 34,2 | 50,6 → 50,2 | −1,0 % | 50,97 → 50,65 | 51,5 → 51,2 |
| Windows x64 · Composition · traitement synchrone | 8,7 → 9,1 | 11,6 → 11,7 | +0,9 % | 12,64 → 11,87 | 15,5 → 13,1 |
| Windows x64 · Composition · deux rafraîchissements | 33,2 → 33 | 34,05 → 34,15 | +0,3 % | 34,49 → 34,69 | 34,8 → 34,9 |
| Windows x64 · Surface · traitement synchrone | 5,6 → 6 | 7,3 → 7,55 | +10,7 % | 7,64 → 7,9 | 8,2 → 8,6 |
| Windows x64 · Surface · deux rafraîchissements | 33,5 → 33,5 | 34,5 → 35 | +1,4 % | 34,78 → 35,77 | 44 → 40,3 |
| Windows x64 · Rotation de surface · traitement synchrone | 0,1 → 0,1 | 0,2 → 0,2 | +0,0 % | 0,27 → 0,2 | 0,3 → 0,3 |
| Windows x64 · Rotation de surface · deux rafraîchissements | 33,2 → 33,4 | 34,5 → 34,25 | −0,0 % | 34,74 → 34,79 | 35 → 35 |

## Blocs et spectres

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Remplissage 2D | 223 → 224 | 771,5 → 749,7 | −2,6 % | 1823 → 1468 | 7982 → 5398 |
| WebAssembly SIMD · Copie avec recouvrement | 309 → 304 | 1589 → 1398 | +8,5 % | 3823 → 4192 | 1,312e+04 → 1,028e+04 |
| WebAssembly SIMD · Écritures par pages | 347 → 333,5 | 2361 → 2590 | +9,7 % | 6899 → 6479 | 1,964e+05 → 3,71e+04 |
| WebAssembly SIMD · fftshift 3D | 452 → 442 | 2659 → 2934 | −3,1 % | 6217 → 7563 | 5,659e+04 → 5,163e+04 |
| Windows x64 · Remplissage 2D | 663 → 646 | 2272 → 2737 | −8,3 % | 5920 → 6566 | 7,897e+04 → 1,049e+05 |
| Windows x64 · Copie avec recouvrement | 748,5 → 716 | 4392 → 4529 | +1,2 % | 9346 → 9452 | 2,081e+05 → 1,957e+05 |
| Windows x64 · Écritures par pages | 761,5 → 738 | 4989 → 5098 | +2,2 % | 2,263e+04 → 1,251e+04 | 1,526e+05 → 4,971e+05 |
| Windows x64 · fftshift 3D | 2206 → 2167 | 1,506e+04 → 1,502e+04 | −0,2 % | 2,1e+04 → 2,777e+04 | 1,486e+05 → 3,629e+05 |

## Produits après écriture

La [méthode](calcul-064.md) distingue les temps du noyau et de la session. Les P95 ci-dessous sont en millisecondes. Le balayage inclut une affectation identique de 65 valeurs qui invalide la trace. Le calcul complet évince le produit précédent avant de chronométrer. Le témoin automatique peut choisir un autre chemin selon les dimensions. Les trois réponses complètes doivent avoir la même empreinte sur les deux versions.

| Cible | Dimensions | Écritures | Auto P95 | Balayage P95 | Complet P95 | Écart auto |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 32x32x32 | 1 | 0,1494 → 0,08291 | 0,1265 → 0,09712 | 0,06089 → 0,07967 | −44,5 % |
| WebAssembly SIMD | 32x32x32 | 3 | 0,06382 → 0,05128 | 0,08727 → 0,06696 | 0,0486 → 0,05927 | −19,8 % |
| WebAssembly SIMD | 384x64x32 | 1 | 0,06289 → 0,0607 | 0,1088 → 0,1203 | 0,2453 → 0,2565 | −0,1 % |
| WebAssembly SIMD | 384x64x32 | 3 | 0,04316 → 0,1072 | 0,1043 → 0,1823 | 0,2477 → 0,2474 | +164,9 % |
| WebAssembly SIMD | 128x128x128 | 1 | 0,09752 → 0,3643 | 0,1295 → 0,2067 | 0,4182 → 0,4298 | +229,2 % |
| WebAssembly SIMD | 128x128x128 | 3 | 0,0634 → 0,06145 | 0,1177 → 0,1323 | 0,4348 → 0,4337 | −8,7 % |
| Windows x64 | 32x32x32 | 1 | 0,2653 → 0,2466 | 0,1761 → 0,1394 | 0,1901 → 0,1826 | −12,3 % |
| Windows x64 | 32x32x32 | 3 | 0,154 → 0,1501 | 0,1545 → 0,1465 | 0,1194 → 0,1682 | −10,3 % |
| Windows x64 | 384x64x32 | 1 | 0,2575 → 0,2555 | 0,2811 → 0,2711 | 0,3342 → 0,3861 | −0,8 % |
| Windows x64 | 384x64x32 | 3 | 0,2314 → 0,1878 | 0,2475 → 0,2068 | 0,3112 → 0,3698 | +1,1 % |
| Windows x64 | 128x128x128 | 1 | 0,4043 → 0,2968 | 0,4144 → 0,285 | 0,7497 → 0,8215 | −26,6 % |
| Windows x64 | 128x128x128 | 3 | 0,2937 → 0,2765 | 0,289 → 0,2471 | 0,5588 → 0,6912 | −5,9 % |
| Linux x64 | 32x32x32 | 1 | 0,08689 → 0,1004 | 0,07354 → 0,07118 | 0,05724 → 0,05292 | +4,0 % |
| Linux x64 | 32x32x32 | 3 | 0,06254 → 0,05595 | 0,06353 → 0,06348 | 0,04733 → 0,05216 | −1,1 % |
| Linux x64 | 384x64x32 | 1 | 0,1284 → 0,1398 | 0,1299 → 0,1329 | 0,1533 → 0,1404 | +8,8 % |
| Linux x64 | 384x64x32 | 3 | 0,1105 → 0,1313 | 0,1277 → 0,1307 | 0,1413 → 0,1402 | −0,3 % |
| Linux x64 | 128x128x128 | 1 | 0,2776 → 0,1776 | 0,2531 → 0,1428 | 0,2054 → 0,2107 | −37,4 % |
| Linux x64 | 128x128x128 | 3 | 0,1537 → 0,1365 | 0,1584 → 0,1573 | 0,1975 → 0,2087 | −11,2 % |
| Linux ARM64 | 32x32x32 | 1 | 0,1483 → 0,1233 | 0,09741 → 0,08618 | 0,07012 → 0,06801 | −18,1 % |
| Linux ARM64 | 32x32x32 | 3 | 0,08751 → 0,07639 | 0,09425 → 0,08806 | 0,06875 → 0,07116 | −12,6 % |
| Linux ARM64 | 384x64x32 | 1 | 0,1955 → 0,1932 | 0,2133 → 0,2029 | 0,2304 → 0,2221 | −0,7 % |
| Linux ARM64 | 384x64x32 | 3 | 0,2125 → 0,2114 | 0,2008 → 0,2061 | 0,2211 → 0,2243 | −0,5 % |
| Linux ARM64 | 128x128x128 | 1 | 0,2862 → 0,2189 | 0,2959 → 0,2086 | 0,3428 → 0,3428 | −21,5 % |
| Linux ARM64 | 128x128x128 | 3 | 0,1989 → 0,2132 | 0,2103 → 0,1965 | 0,3413 → 0,3393 | −0,8 % |
| macOS Intel | 32x32x32 | 1 | 0,4594 → 0,4033 | 0,3456 → 0,3481 | 0,287 → 0,3217 | −3,1 % |
| macOS Intel | 32x32x32 | 3 | 0,3737 → 0,3581 | 0,3492 → 0,3776 | 0,3622 → 0,3832 | −6,0 % |
| macOS Intel | 384x64x32 | 1 | 0,4334 → 0,3794 | 0,5515 → 0,5111 | 0,6883 → 0,6414 | −4,7 % |
| macOS Intel | 384x64x32 | 3 | 0,4594 → 0,4274 | 0,5759 → 0,6339 | 0,7165 → 0,6415 | −7,0 % |
| macOS Intel | 128x128x128 | 1 | 0,5098 → 0,5052 | 0,5892 → 0,5411 | 0,7242 → 0,6938 | −2,4 % |
| macOS Intel | 128x128x128 | 3 | 0,4361 → 0,4068 | 0,5081 → 0,4841 | 0,7066 → 0,6569 | −8,4 % |
| macOS Apple Silicon | 32x32x32 | 1 | 0,214 → 0,2205 | 0,1361 → 0,1353 | 0,1429 → 0,1299 | +10,6 % |
| macOS Apple Silicon | 32x32x32 | 3 | 0,1396 → 0,1407 | 0,1561 → 0,1434 | 0,1282 → 0,1583 | −9,7 % |
| macOS Apple Silicon | 384x64x32 | 1 | 0,2796 → 0,2009 | 0,2887 → 0,2734 | 0,4239 → 0,4144 | −4,5 % |
| macOS Apple Silicon | 384x64x32 | 3 | 0,2249 → 0,2109 | 0,3273 → 0,2637 | 0,3001 → 0,3759 | −11,0 % |
| macOS Apple Silicon | 128x128x128 | 1 | 0,2723 → 0,2474 | 0,1318 → 0,1266 | 0,5293 → 0,5837 | −9,1 % |
| macOS Apple Silicon | 128x128x128 | 3 | 0,2736 → 0,2409 | 0,2952 → 0,2517 | 0,6574 → 0,5773 | −11,9 % |

Les profils Rust imposent chaque chemin sans coût de l'affectation de 65 valeurs. Le tableau historique compte les cas en faveur de la trace dans le binaire 0.64. Les six configurations du profil supplémentaire figurent dans les rubriques « Plans matriciels · 064 » du rapport interactif.

| Édition | Variante | P50 plus court | P95 plus court | Δ P95 médian | Cas le moins favorable | Δ P95 |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 | Lignes | 6/6 | 6/6 | −99,7 % | 64×64×64 · 1 modif. | −98,4 % |
| Windows x64 | Colonnes | 6/6 | 6/6 | −98,2 % | 1024×64×32 · 1 modif. | −97,6 % |
| Windows x64 | A seul | 4/6 | 5/6 | −18,1 % | 1024×64×32 · 1 modif. | +53,7 % |
| Windows x64 | A et B | 6/6 | 6/6 | −19,5 % | 64×64×64 · 1 modif. | −0,3 % |
| Windows x64 | Complet vs trace A et B | 6/6 | 6/6 | −60,8 % | 64×64×64 · 1 modif. | −54,8 % |
| Windows x64 | Complet vs trace A | 6/6 | 6/6 | −69,5 % | 128×128×128 · 3 modif. | −62,5 % |
| Linux x64 | Lignes | 6/6 | 6/6 | −99,7 % | 64×64×64 · 1 modif. | −98,2 % |
| Linux x64 | Colonnes | 6/6 | 6/6 | −98,0 % | 384×64×32 · 3 modif. | −97,7 % |
| Linux x64 | A seul | 0/6 | 6/6 | −9,4 % | 128×128×128 · 3 modif. | −5,0 % |
| Linux x64 | A et B | 5/6 | 6/6 | −11,7 % | 128×128×128 · 3 modif. | −10,8 % |
| Linux x64 | Complet vs trace A et B | 6/6 | 6/6 | −59,8 % | 64×64×64 · 1 modif. | −47,1 % |
| Linux x64 | Complet vs trace A | 6/6 | 6/6 | −51,9 % | 64×64×64 · 1 modif. | −45,9 % |
| Linux ARM64 | Lignes | 6/6 | 6/6 | −99,7 % | 64×64×64 · 1 modif. | −98,6 % |
| Linux ARM64 | Colonnes | 6/6 | 6/6 | −98,0 % | 384×64×32 · 3 modif. | −97,6 % |
| Linux ARM64 | A seul | 0/6 | 6/6 | −22,9 % | 128×128×128 · 3 modif. | −7,5 % |
| Linux ARM64 | A et B | 6/6 | 6/6 | −19,5 % | 128×128×128 · 3 modif. | −14,5 % |
| Linux ARM64 | Complet vs trace A et B | 6/6 | 6/6 | −62,4 % | 64×64×64 · 1 modif. | −54,8 % |
| Linux ARM64 | Complet vs trace A | 6/6 | 6/6 | −67,2 % | 64×64×64 · 1 modif. | −56,7 % |
| macOS Intel | Lignes | 6/6 | 6/6 | −99,6 % | 64×64×64 · 1 modif. | −98,2 % |
| macOS Intel | Colonnes | 6/6 | 6/6 | −97,2 % | 384×64×32 · 3 modif. | −96,0 % |
| macOS Intel | A seul | 6/6 | 6/6 | −55,3 % | 64×64×64 · 1 modif. | −39,3 % |
| macOS Intel | A et B | 6/6 | 6/6 | −44,7 % | 64×64×64 · 1 modif. | −32,1 % |
| macOS Intel | Complet vs trace A et B | 6/6 | 6/6 | −69,2 % | 64×64×64 · 1 modif. | −65,0 % |
| macOS Intel | Complet vs trace A | 6/6 | 6/6 | −83,7 % | 64×64×64 · 1 modif. | −76,6 % |
| macOS Apple Silicon | Lignes | 6/6 | 6/6 | −99,8 % | 64×64×64 · 1 modif. | −98,8 % |
| macOS Apple Silicon | Colonnes | 6/6 | 6/6 | −98,4 % | 1024×64×32 · 1 modif. | −97,9 % |
| macOS Apple Silicon | A seul | 6/6 | 6/6 | −43,7 % | 128×128×128 · 3 modif. | −26,3 % |
| macOS Apple Silicon | A et B | 6/6 | 6/6 | −36,1 % | 128×128×128 · 3 modif. | −29,1 % |
| macOS Apple Silicon | Complet vs trace A et B | 6/6 | 6/6 | −67,2 % | 1024×64×32 · 1 modif. | −60,0 % |
| macOS Apple Silicon | Complet vs trace A | 6/6 | 6/6 | −83,4 % | 1024×64×32 · 1 modif. | −80,7 % |

## FFT et allocations

Médianes en µs sur 1 200 mesures, après 30 échauffements. La dispersion et le regroupement des voies espacées sont des contre-épreuves distinctes. Les permutations internes à RustFFT restent incluses dans le temps du noyau. La colonne session comprend la commande, les préparations et la réponse. Les colonnes ne sont pas additives.

| Cible | FFT | Préparation | Dispersion | Regroupement | Copie entrée | En place | Immuable | Copie sortie | Session |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Windows x64 | 1025 real | 0,4 | 2,3 | 2 | 0,4 | 8,3 | 8,3 | 0,5 | 12,8 |
| Windows x64 | 997 complex | 0,4 | 2,3 | 2 | 0,4 | 12,3 | 14,2 | 0,4 | 17,6 |
| Linux x64 | 1025 real | 0,331 | 1,963 | 1,693 | 0,33 | 6,299 | 6,38 | 0,35 | 9,113 |
| Linux x64 | 997 complex | 0,301 | 2,204 | 1,934 | 0,34 | 9,494 | 9,584 | 0,351 | 12,68 |
| Linux ARM64 | 1025 real | 0,44 | 1,552 | 2,504 | 0,327 | 21,87 | 21,9 | 0,336 | 24,99 |
| Linux ARM64 | 997 complex | 0,456 | 1,52 | 2,352 | 0,352 | 30,91 | 31,42 | 0,4 | 35,58 |
| macOS Intel | 1025 real | 0,665 | 3,577 | 6,299 | 0,785 | 16,87 | 16,92 | 1,087 | 25,56 |
| macOS Intel | 997 complex | 0,636 | 3,443 | 4,847 | 0,749 | 14,95 | 15,27 | 1,138 | 23,71 |
| macOS Apple Silicon | 1025 real | 0,541 | 1,459 | 1,791 | 0,375 | 18,42 | 18,5 | 0,583 | 21,46 |
| macOS Apple Silicon | 997 complex | 0,334 | 1,417 | 1,708 | 0,375 | 17 | 17,21 | 0,584 | 19,88 |

Le profil de session suivant compte les allocations et les octets demandés sur le chemin habituel puis lorsque le résultat précédent reste vivant. Les temps sont en µs.

| Édition | Points | Entrée | Noyau | Session | Alias | Allocations | Avec alias | Octets | Avec alias |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Windows x64 | 997 | real | 11,7 | 18,8 | 18,3 | 65.0 | 65.0 | 7202.0 | 7266.0 |
| Windows x64 | 997 | complex | 12,3 | 18,7 | 18,1 | 65.0 | 65.0 | 7210.0 | 7274.0 |
| Windows x64 | 4096 | real | 11,4 | 20,5 | 19,7 | 71.0 | 71.0 | 7343.0 | 7407.0 |
| Windows x64 | 4096 | complex | 12,7 | 23,4 | 23,7 | 71.0 | 71.0 | 7351.0 | 7415.0 |
| Linux x64 | 997 | real | 11 | 14,49 | 14,6 | 65.0 | 65.0 | 7202.0 | 7266.0 |
| Linux x64 | 997 | complex | 10,88 | 14,51 | 14,53 | 65.0 | 65.0 | 7210.0 | 7274.0 |
| Linux x64 | 4096 | real | 9,103 | 14,58 | 14,61 | 71.0 | 71.0 | 7343.0 | 7407.0 |
| Linux x64 | 4096 | complex | 11,29 | 25,27 | 16,06 | 71.0 | 71.0 | 7351.0 | 7415.0 |
| Linux ARM64 | 997 | real | 31,26 | 35,97 | 35,74 | 65.0 | 65.0 | 7202.0 | 7266.0 |
| Linux ARM64 | 997 | complex | 31,3 | 35,77 | 35,78 | 65.0 | 65.0 | 7210.0 | 7274.0 |
| Linux ARM64 | 4096 | real | 19,62 | 27,19 | 26,84 | 71.0 | 71.0 | 7343.0 | 7407.0 |
| Linux ARM64 | 4096 | complex | 28,25 | 36,15 | 35,72 | 71.0 | 71.0 | 7351.0 | 7415.0 |
| macOS Intel | 997 | real | 15,61 | 29,18 | 28,88 | 65.0 | 65.0 | 7202.0 | 7266.0 |
| macOS Intel | 997 | complex | 15,63 | 29,47 | 29,1 | 65.0 | 65.0 | 7210.0 | 7274.0 |
| macOS Intel | 4096 | real | 16,46 | 32,4 | 31,97 | 71.0 | 71.0 | 7351.0 | 7415.0 |
| macOS Intel | 4096 | complex | 17 | 33,62 | 33,2 | 71.0 | 71.0 | 7359.0 | 7423.0 |
| macOS Apple Silicon | 997 | real | 18,25 | 22,58 | 22,33 | 65.0 | 65.0 | 7202.0 | 7266.0 |
| macOS Apple Silicon | 997 | complex | 17,96 | 22,46 | 21,92 | 65.0 | 65.0 | 7210.0 | 7274.0 |
| macOS Apple Silicon | 4096 | real | 13,58 | 16,62 | 16,71 | 71.0 | 71.0 | 7351.0 | 7415.0 |
| macOS Apple Silicon | 4096 | complex | 15,21 | 21,5 | 21,71 | 71.0 | 71.0 | 7359.0 | 7423.0 |

### Apple Silicon et compilations croisées

La comparaison porte sur deux compilations de la même révision, l'une sur Apple Silicon et l'autre sur Intel. Les deux moteurs sont exécutés sur le même Mac ARM. Les différences de composantes sont comptées sur les trois campagnes. Le contrôle des comparaisons entre versions reste bit à bit.

| Points | P50 µs | P95 µs | P99 µs | Composantes distinctes | Maximum absolu |
|---|---:|---:|---:|---:|---:|
| 997 | 66,02 → 66,75 | 259,6 → 262,4 | 429,4 → 474,2 | 5381427 | 1,137e-12 |
| 4096 | 64,04 → 64,31 | 234,3 → 233,7 | 329,3 → 339,3 | 0 | 0 |

### Effet de la durée du test et du ramasse-miettes Node

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · 997 points · 120 appels | 109,9 → 106 | 218,9 → 194,3 | −4,3 % | 444 → 326,1 | 2054 → 4215 |
| Windows x64 · 997 points · 1200 appels | 86,2 → 86,4 | 152,8 → 147,3 | −3,6 % | 340,9 → 308,9 | 2136 → 1376 |
| Windows x64 · 4096 points · 120 appels | 158,4 → 126 | 308,8 → 444,2 | +43,8 % | 503,5 → 574,2 | 837,8 → 1761 |
| Linux x64 · 997 points · 120 appels | 63,52 → 69,32 | 106,9 → 115,8 | +20,4 % | 328,6 → 350,7 | 519,2 → 494,5 |
| Linux x64 · 997 points · 1200 appels | 52,43 → 44,17 | 82,15 → 78,63 | −0,7 % | 245,6 → 242,2 | 466,7 → 1130 |
| Linux x64 · 4096 points · 120 appels | 76,3 → 75,78 | 295,4 → 166,1 | −49,4 % | 632,8 → 320,8 | 869,7 → 490,7 |
| Linux ARM64 · 997 points · 120 appels | 115 → 115,5 | 173,5 → 201,9 | +16,4 % | 389,7 → 374,4 | 615,8 → 559,2 |
| Linux ARM64 · 997 points · 1200 appels | 95,81 → 93,76 | 134,7 → 133,1 | +1,8 % | 400,8 → 376,7 | 2465 → 1057 |
| Linux ARM64 · 4096 points · 120 appels | 129,9 → 132,3 | 349,2 → 371,4 | +4,3 % | 529,1 → 488 | 2929 → 769 |
| macOS Intel · 997 points · 120 appels | 292,5 → 285,5 | 582,9 → 673,8 | +15,6 % | 726,8 → 1195 | 923,2 → 1787 |
| macOS Intel · 997 points · 1200 appels | 233,9 → 235 | 340,8 → 341 | +0,0 % | 659,2 → 640,2 | 3478 → 3267 |
| macOS Intel · 4096 points · 120 appels | 244,5 → 248,4 | 698,7 → 764,6 | +9,5 % | 1128 → 953,4 | 3,249e+04 → 9422 |
| macOS Apple Silicon · 997 points · 120 appels | 71,9 → 72,46 | 150,8 → 114,3 | +0,6 % | 270,9 → 330,6 | 366,7 → 501,5 |
| macOS Apple Silicon · 997 points · 1200 appels | 55,17 → 55,54 | 179,5 → 164,6 | −4,2 % | 275,9 → 260,2 | 585,6 → 625,4 |
| macOS Apple Silicon · 4096 points · 120 appels | 71,94 → 70,48 | 256,3 → 211 | −15,2 % | 483,8 → 258,3 | 1386 → 426,5 |

| Édition | Ordre | Chevauchements A | B | P95 en µs | Δ P95 | Δ P99 |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 | AB | 329 | 170 | 310,1 → 287,3 | −40,2 % | −36,1 % |
| Windows x64 | BA | 12 | 488 | 187,9 → 332,7 | +77,0 % | +80,8 % |
| Windows x64 | rotate | 252 | 246 | 302,6 → 297,2 | −1,8 % | −6,4 % |
| Linux x64 | AB | 170 | 325 | 117,3 → 239,5 | +143,8 % | +124,6 % |
| Linux x64 | BA | 323 | 167 | 207,1 → 87,61 | −62,8 % | −60,8 % |
| Linux x64 | rotate | 248 | 242 | 210,6 → 211,8 | −3,1 % | −4,6 % |
| Linux ARM64 | AB | 335 | 176 | 334,9 → 132,6 | −60,4 % | −55,2 % |
| Linux ARM64 | BA | 338 | 175 | 330,1 → 139,6 | −60,0 % | −53,7 % |
| Linux ARM64 | rotate | 253 | 259 | 322,7 → 318,2 | −0,2 % | +0,9 % |
| macOS Intel | AB | 178 | 331 | 1347 → 856,2 | +32,5 % | +45,1 % |
| macOS Intel | BA | 496 | 13 | 930,8 → 406,9 | −56,3 % | −52,6 % |
| macOS Intel | rotate | 256 | 254 | 886,1 → 858,4 | −3,1 % | +2,3 % |
| macOS Apple Silicon | AB | 172 | 334 | 161 → 267,2 | +66,0 % | +82,7 % |
| macOS Apple Silicon | BA | 173 | 335 | 157,8 → 241,2 | +73,8 % | +96,6 % |
| macOS Apple Silicon | rotate | 246 | 258 | 199,8 → 202,7 | −0,1 % | +11,6 % |

Les chevauchements désignent des intervalles de mesure où un événement du ramasse-miettes a été observé. Ils ne suffisent pas à établir qu’un ralentissement vient de cet événement.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · Ordre initial | 126,3 → 97,05 | 310,1 → 287,3 | −40,2 % | 383,2 → 450,9 | 2527 → 2589 |
| Windows x64 · Ordre inversé | 128,1 → 97,6 | 187,9 → 332,7 | +77,0 % | 244,4 → 442 | 2468 → 1963 |
| Windows x64 · Inversion tous les 12 tours | 127,5 → 95,8 | 302,6 → 297,2 | −1,8 % | 409,9 → 383,6 | 2671 → 4845 |
| Linux x64 · Ordre initial | 53,16 → 60,17 | 117,3 → 239,5 | +143,8 % | 139,2 → 284,1 | 1282 → 3728 |
| Linux x64 · Ordre inversé | 55,17 → 52,29 | 207,1 → 87,61 | −62,8 % | 276,6 → 108,5 | 1056 → 536,8 |
| Linux x64 · Inversion tous les 12 tours | 53,82 → 54,11 | 210,6 → 211,8 | −3,1 % | 315,6 → 277,5 | 1025 → 738,4 |
| Linux ARM64 · Ordre initial | 106,3 → 106,4 | 334,9 → 132,6 | −60,4 % | 402,6 → 185,7 | 2120 → 2350 |
| Linux ARM64 · Ordre inversé | 105,3 → 105,6 | 330,1 → 139,6 | −60,0 % | 374,2 → 174,4 | 1986 → 1203 |
| Linux ARM64 · Inversion tous les 12 tours | 108,4 → 108,1 | 322,7 → 318,2 | −0,2 % | 389,9 → 407,9 | 1294 → 599,6 |
| macOS Intel · Ordre initial | 316,5 → 297,3 | 1347 → 856,2 | +32,5 % | 3744 → 3508 | 1,432e+04 → 1,647e+04 |
| macOS Intel · Ordre inversé | 317,7 → 306,7 | 930,8 → 406,9 | −56,3 % | 1536 → 537,7 | 7209 → 4509 |
| macOS Intel · Inversion tous les 12 tours | 332,2 → 323,7 | 886,1 → 858,4 | −3,1 % | 1129 → 1153 | 1,021e+04 → 1,692e+04 |
| macOS Apple Silicon · Ordre initial | 57,23 → 58,85 | 161 → 267,2 | +66,0 % | 233,6 → 426,8 | 623,2 → 1039 |
| macOS Apple Silicon · Ordre inversé | 57,27 → 57,85 | 157,8 → 241,2 | +73,8 % | 244,6 → 365 | 910,2 → 1122 |
| macOS Apple Silicon · Inversion tous les 12 tours | 57,9 → 58,46 | 199,8 → 202,7 | −0,1 % | 277 → 315,8 | 986,1 → 5674 |

## Workers et transport

| Worker en µs | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 41 → 40 | +0,0 % | 85,05 → 87,1 | +0,0 % | +5,2 % | 2901 → 2806 |
| WebAssembly SIMD · Puissance matricielle | 37 → 37 | +0,0 % | 72 → 75 | +1,3 % | +3,2 % | 1700 → 918 |
| WebAssembly SIMD · SVD fixe | 38 → 38 | +0,0 % | 69 → 71 | +1,2 % | −9,3 % | 1928 → 985 |
| WebAssembly SIMD · Produit à trois bandes variables | 178 → 175 | −1,7 % | 291 → 285 | −2,1 % | −7,6 % | 5466 → 3789 |
| WebAssembly SIMD · FFT complexe 997 | 146 → 144 | −1,8 % | 255 → 255 | +0,0 % | +3,3 % | 1,468e+04 → 6080 |
| WebAssembly SIMD · Trois colonnes variables à droite | 147 → 146 | −0,7 % | 248 → 245 | −1,2 % | +4,6 % | 5002 → 4985 |
| Windows x64 · Produit 256 × 256 | 38,5 → 39 | +0,0 % | 80,05 → 72,05 | −1,5 % | −0,8 % | 1675 → 1547 |
| Windows x64 · Puissance matricielle | 39 → 39 | +0,0 % | 77 → 75 | −2,6 % | −3,3 % | 559 → 2009 |
| Windows x64 · SVD fixe | 39 → 39 | +0,0 % | 78 → 74 | −1,7 % | −9,6 % | 1752 → 608 |
| Windows x64 · Produit à trois bandes variables | 380 → 312 | −17,9 % | 509,1 → 416 | −15,4 % | −14,2 % | 4900 → 3027 |
| Windows x64 · FFT complexe 997 | 171 → 168 | −1,8 % | 295 → 289 | −2,4 % | +1,5 % | 1595 → 2432 |
| Windows x64 · Trois colonnes variables à droite | 360,5 → 323 | −10,4 % | 481,1 → 433 | −7,1 % | −7,5 % | 6510 → 7902 |
| Linux x64 · Produit 256 × 256 | 31 → 31 | +0,0 % | 45 → 45 | +0,0 % | −0,9 % | 1982 → 3772 |
| Linux x64 · Puissance matricielle | 24 → 24 | +0,0 % | 38 → 37,05 | −2,5 % | −3,5 % | 660 → 845 |
| Linux x64 · SVD fixe | 25 → 24 | −4,0 % | 37 → 34,05 | −3,3 % | +1,6 % | 671 → 693 |
| Linux x64 · Produit à trois bandes variables | 265 → 230 | −13,2 % | 333 → 291 | −12,6 % | −14,7 % | 2590 → 705 |
| Linux x64 · FFT complexe 997 | 126 → 121 | −4,0 % | 177 → 175 | −1,1 % | −0,3 % | 1866 → 629 |
| Linux x64 · Trois colonnes variables à droite | 135 → 127 | +4,6 % | 176 → 174 | +2,1 % | +3,9 % | 5992 → 3907 |
| Linux ARM64 · Produit 256 × 256 | 53 → 53 | +0,0 % | 72 → 70 | −2,8 % | +2,8 % | 1865 → 1878 |
| Linux ARM64 · Puissance matricielle | 52 → 51 | −1,9 % | 64 → 64,05 | −1,6 % | −7,8 % | 567 → 678 |
| Linux ARM64 · SVD fixe | 52 → 52 | +0,0 % | 64 → 64 | −0,1 % | +6,0 % | 689 → 691 |
| Linux ARM64 · Produit à trois bandes variables | 383 → 356 | −6,3 % | 470 → 429 | −7,9 % | −6,4 % | 3573 → 4942 |
| Linux ARM64 · FFT complexe 997 | 239 → 238 | −1,8 % | 301 → 288 | −4,3 % | −5,0 % | 1937 → 2506 |
| Linux ARM64 · Trois colonnes variables à droite | 264 → 262 | −1,3 % | 336 → 324 | −2,1 % | +0,5 % | 5442 → 3302 |
| macOS Intel · Produit 256 × 256 | 288 → 283 | −1,7 % | 392 → 382 | −3,1 % | −3,7 % | 1,817e+04 → 8519 |
| macOS Intel · Puissance matricielle | 283 → 282 | −0,5 % | 424 → 431 | −1,3 % | −4,5 % | 3880 → 6708 |
| macOS Intel · SVD fixe | 238 → 240 | +0,8 % | 334 → 332 | −0,6 % | +0,2 % | 4776 → 5704 |
| macOS Intel · Produit à trois bandes variables | 948 → 904,5 | −4,6 % | 1232 → 1233 | +0,1 % | −3,1 % | 1,825e+04 → 1,137e+04 |
| macOS Intel · FFT complexe 997 | 706 → 688 | −2,5 % | 923 → 913,1 | −1,1 % | −4,1 % | 3914 → 3335 |
| macOS Intel · Trois colonnes variables à droite | 835,5 → 823 | −3,4 % | 1106 → 1086 | −1,8 % | −11,3 % | 7342 → 1,568e+04 |
| macOS Apple Silicon · Produit 256 × 256 | 25 → 26 | +3,6 % | 92,1 → 94 | +2,1 % | −19,2 % | 1355 → 1941 |
| macOS Apple Silicon · Puissance matricielle | 25 → 25 | +0,0 % | 94,05 → 89 | −5,4 % | +0,8 % | 1512 → 835 |
| macOS Apple Silicon · SVD fixe | 28 → 28 | +3,6 % | 86,05 → 85 | −1,2 % | −17,9 % | 718 → 1092 |
| macOS Apple Silicon · Produit à trois bandes variables | 190 → 182,5 | −4,0 % | 471,3 → 465,1 | −4,4 % | −6,6 % | 1,665e+04 → 4497 |
| macOS Apple Silicon · FFT complexe 997 | 119 → 115 | −3,4 % | 295 → 298,1 | +0,7 % | −2,3 % | 1395 → 3147 |
| macOS Apple Silicon · Trois colonnes variables à droite | 158 → 155 | −1,9 % | 395 → 374 | −5,1 % | −17,0 % | 1,555e+04 → 2,702e+04 |

| Scénario | Envoi | File | Préparation | Rust | Tubes | Décodage | Retour |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · columns055 | 64,05 → 49,05 | — | 11 → 10 | 146,2 → 140,1 | — | 12 → 12 | 68,05 → 69 |
| WebAssembly SIMD · bands | 57,05 → 51,15 | — | 11 → 10 | 181 → 185,1 | — | 12 → 13 | 74,1 → 69,1 |
| WebAssembly SIMD · primefft | 57,1 → 50 | — | 11 → 10 | 168 → 167,3 | — | 12 → 13 | 74 → 71 |
| Windows x64 · columns055 | 56,3 → 54,05 | 3 → 3 | 13 → 16 | 256,3 → 200,2 | 146,1 → 142,2 | 14,05 → 13 | 73 → 69,1 |
| Windows x64 · bands | 66,05 → 58,05 | 4 → 3 | 16 → 14 | 352,1 → 262 | 110,2 → 113,1 | 13 → 12 | 68,1 → 65,05 |
| Windows x64 · primefft | 68,05 → 60,05 | 3 → 3 | 14,25 → 15,1 | 84 → 87 | 122,1 → 112 | 11 → 12 | 69 → 72,25 |
| Linux x64 · columns055 | 32 → 32 | 2 → 2 | 11 → 10,05 | 67 → 62 | 75 → 71 | 9 → 8 | 38 → 36 |
| Linux x64 · bands | 49,05 → 32,1 | 2 → 2 | 11 → 10 | 112,1 → 234,1 | 93,1 → 94,1 | 9,05 → 13,05 | 39,05 → 40,3 |
| Linux x64 · primefft | 31 → 29 | 2 → 2 | 10 → 9 | 59 → 58,15 | 72 → 68,05 | 9 → 8,05 | 39,05 → 37,05 |
| Linux ARM64 · columns055 | 68,1 → 64 | 5 → 4 | 17 → 17 | 89,1 → 90 | 129,2 → 122,2 | 13,05 → 14 | 80,05 → 79,05 |
| Linux ARM64 · bands | 67 → 64,05 | 3 → 3 | 16 → 15,05 | 114 → 212,1 | 121 → 109,1 | 14 → 13 | 80,05 → 83 |
| Linux ARM64 · primefft | 57 → 54 | 3 → 3 | 15,05 → 14 | 91 → 92 | 112,1 → 107,1 | 13 → 13,05 | 65 → 67,1 |
| macOS Intel · columns055 | 250,2 → 229 | 11 → 10 | 36,1 → 36,05 | 289,4 → 268,1 | 380,1 → 363 | 32 → 30,1 | 240 → 237,1 |
| macOS Intel · bands | 299,6 → 269,1 | 12 → 11 | 39 → 53,2 | 387 → 368,2 | 410 → 398,9 | 39 → 40,05 | 261,1 → 293,3 |
| macOS Intel · primefft | 227,6 → 215,3 | 10 → 9,05 | 33 → 31 | 187,5 → 186,3 | 349,1 → 344,1 | 28 → 27 | 236,4 → 240,1 |
| macOS Apple Silicon · columns055 | 61,05 → 63,1 | 8,05 → 9 | 27,1 → 26,05 | 184,2 → 191,3 | 161,2 → 151,2 | 24 → 22 | 79,6 → 77,15 |
| macOS Apple Silicon · bands | 67,05 → 65,05 | 9 → 9 | 26 → 28 | 246,1 → 245,1 | 167,1 → 143,1 | 29,1 → 28 | 88 → 84,1 |
| macOS Apple Silicon · primefft | 53,05 → 53 | 5,05 → 5 | 19,05 → 19,05 | 156,1 → 157,1 | 149,1 → 130,2 | 20,05 → 16,05 | 82,05 → 67,1 |

### Calcul et lecture dans les paquets natifs

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · FFT complexe · aller-retour | 100,9 → 74,3 | 167,1 → 131,3 | −21,5 % | 238,8 → 246 | 3846 → 4268 |
| Windows x64 · FFT complexe · Rust | 59,9 → 27,5 | 87,91 → 47,2 | −47,2 % | 111 → 70,41 | 238 → 2390 |
| Windows x64 · FFT complexe · hors Rust | 45,6 → 44,5 | 91,3 → 89,8 | −1,6 % | 152,9 → 168,4 | 3769 → 4215 |
| Windows x64 · Lecture complexe · aller-retour | 125,6 → 118,7 | 195,3 → 177,9 | −4,7 % | 350 → 305,7 | 990,7 → 6,834e+04 |
| Linux x64 · FFT complexe · aller-retour | 59,26 → 59,7 | 80,5 → 82,59 | +2,6 % | 110,3 → 163,2 | 360,2 → 2490 |
| Linux x64 · FFT complexe · Rust | 26,91 → 26,97 | 34,34 → 36,96 | +2,5 % | 40,2 → 46,37 | 171,8 → 137,7 |
| Linux x64 · FFT complexe · hors Rust | 32,71 → 32,87 | 50,06 → 50,89 | +3,0 % | 81,39 → 117,2 | 320,8 → 2451 |
| Linux x64 · Lecture complexe · aller-retour | 51,18 → 51,41 | 80,13 → 76,32 | −3,6 % | 146,9 → 146,7 | 599,3 → 1,486e+04 |
| Linux ARM64 · FFT complexe · aller-retour | 98,15 → 99,4 | 125,9 → 124,3 | −1,3 % | 175 → 162,4 | 502,3 → 732 |
| Linux ARM64 · FFT complexe · Rust | 39,15 → 40,13 | 52,69 → 51,15 | −2,9 % | 60,36 → 60,36 | 140 → 147,5 |
| Linux ARM64 · FFT complexe · hors Rust | 56,03 → 56,72 | 76,62 → 77,59 | −0,4 % | 127,5 → 110,9 | 453,6 → 632,2 |
| Linux ARM64 · Lecture complexe · aller-retour | 75,59 → 75,46 | 114,9 → 114,7 | −4,1 % | 176,4 → 173,6 | 717,7 → 939,4 |
| macOS Intel · FFT complexe · aller-retour | 307,3 → 303,1 | 578,4 → 532,2 | −1,0 % | 4678 → 3793 | 4,45e+04 → 1,253e+05 |
| macOS Intel · FFT complexe · Rust | 86,85 → 82,33 | 128,6 → 121,6 | −1,7 % | 202,1 → 193,8 | 1501 → 1373 |
| macOS Intel · FFT complexe · hors Rust | 218,7 → 217,2 | 449,9 → 424,2 | +0,8 % | 4139 → 3704 | 4,441e+04 → 1,252e+05 |
| macOS Intel · Lecture complexe · aller-retour | 439,1 → 440,5 | 945,4 → 894,1 | −5,4 % | 7662 → 5138 | 1,261e+05 → 1,08e+05 |
| macOS Apple Silicon · FFT complexe · aller-retour | 59,37 → 59,56 | 192,4 → 197,1 | +2,5 % | 283,6 → 296,7 | 3201 → 1955 |
| macOS Apple Silicon · FFT complexe · Rust | 30,25 → 30,94 | 103,7 → 108,8 | +4,3 % | 141,7 → 141,4 | 2271 → 1784 |
| macOS Apple Silicon · FFT complexe · hors Rust | 28,37 → 27,85 | 94,22 → 93,71 | −0,5 % | 152,8 → 166,2 | 3162 → 1713 |
| macOS Apple Silicon · Lecture complexe · aller-retour | 56,21 → 59,21 | 154 → 165,3 | +7,2 % | 259,5 → 247,2 | 4095 → 9065 |

La comparaison suivante utilise les deux transports du seul moteur 0.64.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · FFT complexe · aller-retour | 65,4 → 65,5 | 127,3 → 125,7 | −1,2 % | 148,5 → 159,9 | 1487 → 1841 |
| Windows x64 · Lecture complexe · aller-retour | 92,45 → 103,2 | 177,9 → 202,5 | +13,8 % | 268,8 → 254,1 | 1483 → 2686 |
| Linux x64 · FFT complexe · aller-retour | 49,63 → 47,75 | 67,69 → 65,01 | −4,0 % | 87,91 → 83,46 | 1044 → 1346 |
| Linux x64 · Lecture complexe · aller-retour | 41,86 → 45,19 | 62,95 → 63,95 | −0,6 % | 91,05 → 83,74 | 435,8 → 1635 |
| Linux ARM64 · FFT complexe · aller-retour | 95,23 → 93,81 | 115,2 → 113,9 | −1,1 % | 156 → 152,3 | 3389 → 1573 |
| Linux ARM64 · Lecture complexe · aller-retour | 72,74 → 71,18 | 101,8 → 98,81 | −2,9 % | 153,5 → 131,6 | 1383 → 451,8 |
| macOS Intel · FFT complexe · aller-retour | 234,1 → 237,2 | 416,6 → 412,3 | −0,1 % | 563,4 → 557,9 | 5509 → 5533 |
| macOS Intel · Lecture complexe · aller-retour | 307,2 → 293,5 | 522,7 → 521,1 | −0,3 % | 843,9 → 802,6 | 2,163e+04 → 8689 |
| macOS Apple Silicon · FFT complexe · aller-retour | 57,58 → 56,46 | 194,9 → 187,6 | −3,1 % | 324,2 → 330,4 | 2478 → 2028 |
| macOS Apple Silicon · Lecture complexe · aller-retour | 57,92 → 57,85 | 167,9 → 162,1 | −3,5 % | 393,2 → 313,5 | 6322 → 4188 |

### Mémoire et démarrage à froid

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,74 → 45,71 | 78,77 → 79,34 | 51,12 → 47,66 |
| Windows x64 | 46,1 → 46,02 | 60,07 → 60,13 | 48,97 → 51,79 |

## Depuis la 0.55

Les douze médianes de ces scénarios sont plus courtes en 0.64. Le P95 baisse dans huit cas. Les exceptions concernent les bandes, la FFT première et les colonnes en portable, ainsi que le scénario singular en natif. Une tentative de mesure native a signalé un passage en WebAssembly au démarrage. Elle a été rejetée puis rejouée avec contrôle du moteur. La version ayant déclenché ce repli initial n'a pas pu être établie.

Les mesures Windows suivantes exécutent les paquets 0.55 et 0.64 sur la même machine, en alternance.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 315 → 74 | 1186 → 295,1 | −65,4 % | 2263 → 955,1 | 5,19e+04 → 5,594e+04 |
| WebAssembly SIMD · Puissance matricielle | 167 → 75 | 3301 → 1688 | −48,9 % | 2,199e+04 → 2,568e+04 | 4,005e+05 → 1,037e+05 |
| WebAssembly SIMD · SVD fixe | 9901 → 9803 | 2,426e+04 → 2,425e+04 | −3,3 % | 3,257e+04 → 3,264e+04 | 3,057e+05 → 2,925e+05 |
| WebAssembly SIMD · Produit à trois bandes variables | 1078 → 962 | 6484 → 7872 | +4,5 % | 1,272e+04 → 1,454e+04 | 1,049e+05 → 8,599e+04 |
| WebAssembly SIMD · FFT complexe 997 | 1130 → 966,5 | 9069 → 9118 | +9,0 % | 1,401e+04 → 1,429e+04 | 4,996e+04 → 8,985e+04 |
| WebAssembly SIMD · Trois colonnes variables à droite | 2890 → 2896 | 2,035e+04 → 2,097e+04 | +2,0 % | 2,896e+04 → 2,998e+04 | 7,305e+05 → 1,107e+05 |
| Windows x64 · Produit 256 × 256 | 741,5 → 155 | 3027 → 2117 | −30,0 % | 6553 → 6289 | 2,681e+04 → 4,108e+04 |
| Windows x64 · Puissance matricielle | 857 → 290 | 4965 → 3707 | −13,7 % | 8811 → 9028 | 2,286e+04 → 3,807e+04 |
| Windows x64 · SVD fixe | 916,5 → 676,5 | 4210 → 5016 | +19,1 % | 7390 → 8169 | 8,112e+04 → 1,191e+05 |
| Windows x64 · Produit à trois bandes variables | 7342 → 7016 | 1,89e+04 → 1,809e+04 | −4,3 % | 2,881e+04 → 2,87e+04 | 3,256e+05 → 2,999e+05 |
| Windows x64 · FFT complexe 997 | 1250 → 1302 | 1,208e+04 → 1,107e+04 | −2,9 % | 2,219e+04 → 2,195e+04 | 2,418e+05 → 7,973e+05 |
| Windows x64 · Trois colonnes variables à droite | 1200 → 785 | 4774 → 3722 | −9,6 % | 9418 → 7352 | 9,251e+04 → 4,465e+04 |

Les six éditions ci-dessous sont rapprochées des [séries archivées de la 0.55](benchmark-055.json), sur les scénarios communs. Les machines et les dates diffèrent. On ne peut pas attribuer l'écart à la seule évolution du code.

| Édition | Cas | P50 | P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD | bands | 0,1539 → 0,1112 | 0,2596 → 0,1745 | 0,2927 → 0,2181 | 0,3955 → 0,5483 |
| WebAssembly SIMD | columns055 | 0,1138 → 0,07005 | 0,1501 → 0,1086 | 0,1689 → 0,1276 | 0,2049 → 0,7156 |
| WebAssembly SIMD | diffusion | 0,1876 → 0,1999 | 0,2479 → 0,3277 | 0,3371 → 0,4894 | 0,4045 → 3,159 |
| WebAssembly SIMD | drift | 0,1986 → 0,1169 | 0,254 → 0,2024 | 0,292 → 0,2495 | 0,3628 → 6,693 |
| WebAssembly SIMD | fft1025v | 0,072 → 0,0682 | 0,1123 → 0,1126 | 0,1383 → 0,1344 | 0,4892 → 0,2256 |
| WebAssembly SIMD | fft2048v | 0,0514 → 0,0475 | 0,07967 → 0,07687 | 0,0952 → 0,09401 | 0,1529 → 0,185 |
| WebAssembly SIMD | fft315v | 0,0287 → 0,03075 | 0,05901 → 0,06061 | 0,08211 → 0,08846 | 0,4189 → 2,296 |
| WebAssembly SIMD | matrix | 0,0498 → 0,0546 | 0,08161 → 0,09271 | 0,106 → 0,1078 | 0,2359 → 0,1766 |
| WebAssembly SIMD | primefft | 0,0835 → 0,07795 | 0,1503 → 0,1507 | 0,1796 → 0,1943 | 1,031 → 1,274 |
| WebAssembly SIMD | simulation | 0,0075 → 0,0071 | 0,03494 → 0,03438 | 0,09319 → 0,07524 | 0,3391 → 0,2569 |
| WebAssembly SIMD | solve | 0,0371 → 0,0346 | 0,0709 → 0,06914 | 0,08551 → 0,08972 | 0,1101 → 0,1565 |
| WebAssembly SIMD | varysim | 0,1075 → 0,0845 | 0,1692 → 0,1799 | 0,247 → 0,4279 | 0,767 → 2,505 |
| WebAssembly SIMD | varysvd | 0,1974 → 0,2077 | 0,2516 → 0,2908 | 0,2968 → 0,3217 | 0,5003 → 1,156 |
| Windows x64 | bands | 0,3575 → 0,2367 | 0,4597 → 0,3316 | 0,4829 → 0,4018 | 0,8582 → 3,31 |
| Windows x64 | columns055 | 0,1676 → 0,1091 | 0,2669 → 0,1832 | 0,3105 → 0,2862 | 0,4411 → 0,8239 |
| Windows x64 | diffusion | 0,1823 → 0,1792 | 0,2189 → 0,2183 | 0,2377 → 0,3157 | 0,3842 → 2,351 |
| Windows x64 | drift | 0,2971 → 0,227 | 0,3532 → 0,343 | 0,4044 → 0,7235 | 0,4385 → 2,109 |
| Windows x64 | fft1025v | 0,0735 → 0,0791 | 0,09395 → 0,1029 | 0,1148 → 0,1336 | 0,1776 → 0,3052 |
| Windows x64 | fft2048v | 0,08275 → 0,08315 | 0,1017 → 0,1251 | 0,1166 → 0,1541 | 0,1782 → 0,3789 |
| Windows x64 | fft315v | 0,05905 → 0,048 | 0,07151 → 0,07888 | 0,0918 → 0,1003 | 0,1227 → 0,1649 |
| Windows x64 | oscillator051 | 0,0574 → 0,0459 | 0,07224 → 0,0773 | 0,08894 → 0,09944 | 0,1573 → 0,4741 |
| Windows x64 | primefft | 0,0883 → 0,09135 | 0,1202 → 0,1227 | 0,129 → 0,1505 | 0,1617 → 0,8836 |
| Windows x64 | solve | 0,0707 → 0,0577 | 0,08424 → 0,08711 | 0,1019 → 0,1114 | 0,4397 → 1,966 |
| Windows x64 | varysvd | 0,1574 → 0,1525 | 0,1845 → 0,1977 | 0,2058 → 0,225 | 0,3604 → 0,9004 |
| Linux x64 | bands | 0,1826 → 0,1487 | 0,2409 → 0,1897 | 0,2539 → 0,2291 | 0,3076 → 0,2924 |
| Linux x64 | columns055 | 0,08841 → 0,05399 | 0,1031 → 0,06715 | 0,1123 → 0,07207 | 0,3554 → 0,1605 |
| Linux x64 | diffusion | 0,1273 → 0,1195 | 0,1473 → 0,1297 | 0,1558 → 0,1417 | 0,4852 → 0,3194 |
| Linux x64 | drift | 0,1743 → 0,1565 | 0,2348 → 0,1832 | 0,2473 → 0,1937 | 0,6046 → 0,3362 |
| Linux x64 | fft1025v | 0,03619 → 0,03644 | 0,04218 → 0,04139 | 0,05123 → 0,05214 | 0,06462 → 0,1233 |
| Linux x64 | fft2048v | 0,04171 → 0,04492 | 0,04695 → 0,05157 | 0,07775 → 0,05787 | 0,2413 → 0,0951 |
| Linux x64 | fft315v | 0,02473 → 0,02544 | 0,02791 → 0,02721 | 0,0333 → 0,03867 | 0,05103 → 0,148 |
| Linux x64 | oscillator051 | 0,02521 → 0,02536 | 0,0273 → 0,02796 | 0,03908 → 0,03606 | 0,05092 → 0,07367 |
| Linux x64 | primefft | 0,05815 → 0,056 | 0,06729 → 0,06418 | 0,07954 → 0,07899 | 0,08642 → 0,1136 |
| Linux x64 | solve | 0,03181 → 0,0353 | 0,03609 → 0,04278 | 0,0484 → 0,0508 | 0,06545 → 0,0866 |
| Linux x64 | varysvd | 0,1113 → 0,1114 | 0,1276 → 0,1273 | 0,1314 → 0,131 | 0,2487 → 0,2049 |
| Linux ARM64 | bands | 0,2049 → 0,1786 | 0,232 → 0,206 | 0,2481 → 0,217 | 0,2978 → 0,2356 |
| Linux ARM64 | columns055 | 0,1166 → 0,0848 | 0,1403 → 0,1042 | 0,1518 → 0,1193 | 0,194 → 0,138 |
| Linux ARM64 | diffusion | 0,1203 → 0,1251 | 0,1255 → 0,1413 | 0,1347 → 0,146 | 0,2821 → 0,2648 |
| Linux ARM64 | drift | 0,1963 → 0,1758 | 0,2232 → 0,1983 | 0,2402 → 0,2126 | 0,2616 → 0,395 |
| Linux ARM64 | fft1025v | 0,05753 → 0,05422 | 0,07327 → 0,06239 | 0,08435 → 0,08555 | 0,1145 → 0,1349 |
| Linux ARM64 | fft2048v | 0,05984 → 0,06158 | 0,07514 → 0,07407 | 0,08933 → 0,0863 | 0,1131 → 0,1213 |
| Linux ARM64 | fft315v | 0,0275 → 0,02759 | 0,04065 → 0,03428 | 0,05216 → 0,04859 | 0,06243 → 0,1083 |
| Linux ARM64 | oscillator051 | 0,03114 → 0,02704 | 0,03751 → 0,03793 | 0,04194 → 0,04268 | 0,07094 → 0,09242 |
| Linux ARM64 | primefft | 0,08196 → 0,09098 | 0,09689 → 0,1025 | 0,1097 → 0,1147 | 0,1262 → 0,1592 |
| Linux ARM64 | solve | 0,04856 → 0,03474 | 0,05287 → 0,05355 | 0,0646 → 0,06513 | 0,0701 → 0,1148 |
| Linux ARM64 | varysvd | 0,1314 → 0,1267 | 0,1488 → 0,1453 | 0,1558 → 0,1589 | 0,1913 → 0,1759 |
| macOS Intel | bands | 0,352 → 0,3245 | 0,4479 → 0,4144 | 0,5835 → 0,4617 | 18,86 → 1,789 |
| macOS Intel | columns055 | 0,2869 → 0,3357 | 0,4491 → 0,4788 | 0,5801 → 0,5692 | 2,872 → 1,294 |
| macOS Intel | diffusion | 0,3982 → 0,5413 | 0,7586 → 0,708 | 1,32 → 0,8178 | 8,657 → 22,29 |
| macOS Intel | drift | 0,4012 → 0,3343 | 0,812 → 0,4438 | 1,912 → 0,5392 | 7,022 → 0,7708 |
| macOS Intel | fft1025v | 0,1427 → 0,1936 | 0,1796 → 0,3033 | 0,2134 → 0,4023 | 2,011 → 1,198 |
| macOS Intel | fft2048v | 0,1471 → 0,2227 | 0,2094 → 0,3329 | 0,3566 → 0,4544 | 0,9317 → 1,207 |
| macOS Intel | fft315v | 0,1129 → 0,1581 | 0,2002 → 0,2471 | 0,343 → 0,3097 | 2,601 → 0,6143 |
| macOS Intel | oscillator051 | 0,1299 → 0,1462 | 0,2255 → 0,2025 | 0,2926 → 0,2619 | 0,3682 → 0,5582 |
| macOS Intel | primefft | 0,1532 → 0,1674 | 0,3491 → 0,2393 | 0,4492 → 0,3541 | 2,075 → 0,5433 |
| macOS Intel | solve | 0,1449 → 0,1862 | 0,1936 → 0,3154 | 1,031 → 0,4203 | 8,421 → 1,158 |
| macOS Intel | varysvd | 0,2613 → 0,3257 | 0,4108 → 0,5184 | 0,4824 → 0,639 | 5,811 → 78,82 |
| macOS Apple Silicon | bands | 0,1005 → 0,08438 | 0,1264 → 0,1387 | 0,2326 → 0,2481 | 0,4197 → 0,5613 |
| macOS Apple Silicon | columns055 | 0,09204 → 0,06685 | 0,1376 → 0,1377 | 0,1529 → 0,2834 | 0,2752 → 50,19 |
| macOS Apple Silicon | diffusion | 0,09692 → 0,1006 | 0,1119 → 0,3045 | 0,1386 → 0,3665 | 0,2965 → 3,727 |
| macOS Apple Silicon | drift | 0,08633 → 0,08233 | 0,1085 → 0,132 | 0,1173 → 0,1737 | 0,359 → 0,5274 |
| macOS Apple Silicon | fft1025v | 0,05333 → 0,04754 | 0,06651 → 0,1426 | 0,09602 → 0,1659 | 0,1872 → 0,2134 |
| macOS Apple Silicon | fft2048v | 0,04713 → 0,04704 | 0,07784 → 0,06877 | 0,1624 → 0,1775 | 0,2617 → 2,484 |
| macOS Apple Silicon | fft315v | 0,0299 → 0,02404 | 0,0375 → 0,08451 | 0,03871 → 0,1509 | 0,4137 → 0,3372 |
| macOS Apple Silicon | oscillator051 | 0,02717 → 0,02373 | 0,03217 → 0,06569 | 0,03888 → 0,09755 | 0,1204 → 0,1785 |
| macOS Apple Silicon | primefft | 0,05144 → 0,05404 | 0,07114 → 0,1514 | 0,08775 → 0,2019 | 0,229 → 0,5188 |
| macOS Apple Silicon | solve | 0,03229 → 0,02719 | 0,03969 → 0,04399 | 0,05518 → 0,08201 | 0,1399 → 0,3393 |
| macOS Apple Silicon | varysvd | 0,1136 → 0,117 | 0,133 → 0,2223 | 0,1703 → 0,2894 | 0,3524 → 0,4622 |

## Intégrité

Les six VSIX proviennent du build sur push. Leurs empreintes ont été rapprochées du journal de compilation, celles des moteurs avec les trois campagnes. L’archive hors ligne contient les deux listes de hachages et les mesures brutes. Aucune publication Marketplace pour cette version.

| VSIX | SHA-256 |
|---|---:|
| matlab-free-vscode-0.64.0.vsix | 6334fa408086f860aa97b65e47e1e495b003d8017c49f3a3becf1fe2eb687ed1 |
| matlab-free-vscode-darwin-arm64-0.64.0.vsix | f082320f7543cf13c0b7e984352e31d9b907442da154d0ea9ac20ff66bf9ed8e |
| matlab-free-vscode-darwin-x64-0.64.0.vsix | cc1a4a91a4cd33a0205bb9a06dc42b563851e348a7882908447dd91a8f32e0d2 |
| matlab-free-vscode-linux-arm64-0.64.0.vsix | 5febeada525c4ea8c34191d6b6989f4c627052932e5fb292c7387f54ac253013 |
| matlab-free-vscode-linux-x64-0.64.0.vsix | a414bb11a59083ae6d9e849f97268ed63061d41d41b810f9bc1c48dc05caa4ea |
| matlab-free-vscode-win32-x64-0.64.0.vsix | d85bc22dc4ae52784e9eef7c611d1734b211ea8c547e1193e6da72aec135bc7a |

## Six priorités proposées pour la 0.65

1. Rejouer les formes 384 et 512 × 64 × 32 sur les mêmes machines AMD que le test court, avec les deux versions de Node, les deux niveaux de compilation et au moins 2 000 appels. Mesurer aussi trois lignes modifiées. Tester chaque stratégie de mise à jour avant de changer les seuils sur les six éditions.
2. Analyser les P99 des FFT réelles de 1 025 points sous Linux, la FFT complexe de 997 points et les pics du worker sur Apple Silicon. Conserver les séries courtes et longues, les contrôles d’alias et les digests. Relier les pics aux allocations, à la copie ou au transport seulement si le profil le confirme.
3. Vérifier la restitution des mesures de Scope avec NVDA. Ajouter un scénario de navigation 3D synchronisée sur plusieurs surfaces et mesurer le premier geste, les gestes suivants et le délai jusqu’à l’affichage du dernier résultat dans VS Code.
4. Isoler la reprise du protocole de messages dans RustSession. Étendre les instantanés aux matrices creuses et aux graphes contenant des propriétés de types mixtes. Contrôler leur identité, les accès polymorphes, les restaurations incomplètes et le retour arrière après exception.
5. Étendre la matrice MATLAB à des signatures absentes, dont pascal(n,2), aux types single et aux domaines complexes ou négatifs des fonctions spéciales. Séparer les familles d’intégrales et de fonctions cylindriques. Comparer type, forme, valeurs et erreurs avec des fichiers MAT produits par MATLAB.
6. Importer plusieurs réseaux physiques instrumentés dans le même SLX. Tester conversions d’unités, dérivations, capteurs partagés, boucles et réinitialisations asynchrones. Comparer chaque sortie et les bilans d’énergie avec plusieurs configurations de solveur.
