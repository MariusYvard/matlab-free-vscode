# MATLAB Free 0.62.0 · Résultats et vérifications

[Révision testée](https://github.com/MariusYvard/matlab-free-vscode/commit/bae3ee5b37399d9cb79f53faddd4eb4983c07dfd) · [Base 0.61](https://github.com/MariusYvard/matlab-free-vscode/commit/db1f707248ba2ffa54b8e992eb6ed715412770e5) · [Rapport interactif](performances-062.html) · [Données brutes](benchmark-062.json)

[Compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51335121867) · [MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51335121850) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51340942416) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51340961634) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51340982052)

Le P95 des workers diminue sur **27 des 36 couples scénario et édition**. La médiane diminue sur 17 et le P99 sur 19. Les 360 couples de calcul direct montrent 203 baisses de P95. Les améliorations se concentrent sur les produits après édition et certains cas FFT, avec des hausses mesurées sur d’autres formes. Les trois campagnes utilisent les mêmes VSIX de la révision livrée.

Les [références numériques](couverture-062.md) couvrent des appels précis. L’exécution autonome de toutes les fonctions MATLAB et l’import de tout réseau Simscape restent incomplets. La livraison est limitée aux six VSIX, sans publication Marketplace.

## Comparer les six éditions

Les fractions comptent les cas plus rapides par rapport à la 0.61. Pour chaque cas, on calcule le quantile de chaque série puis le rapport B/A sur la même machine. Le signe retenu est celui de la médiane des trois variations. Les colonnes de durée présentent les médianes de chaque version séparément. Leurs rapports peuvent donc différer des variations affichées. Les maxima conservent les observations extrêmes. Aucune pause mémoire n’a été retirée. Les quantiles sont interpolés sur le rang (n − 1) × p. Une petite variation du même signe trois fois ne démontre pas à elle seule un gain reproductible.

| Édition | Worker P50 | P95 | P99 | Profil P95 | Direct P50 | P95 | FFT P95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 2/6 | 5/6 | 3/6 | 5/6 | 29/60 | 45/60 | 10/16 |
| Windows x64 | 3/6 | 5/6 | 3/6 | 5/6 | 35/60 | 25/60 | 5/16 |
| Linux x64 | 2/6 | 3/6 | 3/6 | 4/6 | 34/60 | 26/60 | 7/16 |
| Linux ARM64 | 4/6 | 4/6 | 3/6 | 6/6 | 34/60 | 37/60 | 9/16 |
| macOS Intel | 3/6 | 4/6 | 2/6 | 5/6 | 36/60 | 34/60 | 9/16 |
| macOS Apple Silicon | 3/6 | 6/6 | 5/6 | 5/6 | 35/60 | 36/60 | 8/16 |

### Workers avec 1 000 mesures par version et par campagne

| Édition | P50 | P90 | P95 | P99 | Max | P95 en hausse 3 fois | P95 en baisse 3 fois |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 2/6 | 4/6 | 5/6 | 3/6 | 3/6 | 0 | 2 |
| Windows x64 | 3/6 | 4/6 | 5/6 | 3/6 | 4/6 | 1 | 0 |
| Linux x64 | 2/6 | 2/6 | 3/6 | 3/6 | 5/6 | 0 | 2 |
| Linux ARM64 | 4/6 | 4/6 | 4/6 | 3/6 | 4/6 | 0 | 1 |
| macOS Intel | 3/6 | 4/6 | 4/6 | 2/6 | 6/6 | 0 | 1 |
| macOS Apple Silicon | 3/6 | 3/6 | 6/6 | 5/6 | 3/6 | 0 | 4 |

### Produits et FFT directs avec 120 mesures par version et par campagne

| Édition | P50 | P90 | P95 | P99 | Max | P95 en hausse 3 fois | P95 en baisse 3 fois |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 29/60 | 40/60 | 45/60 | 44/60 | 38/60 | 4 | 26 |
| Windows x64 | 35/60 | 28/60 | 25/60 | 35/60 | 34/60 | 12 | 7 |
| Linux x64 | 34/60 | 33/60 | 26/60 | 26/60 | 27/60 | 7 | 9 |
| Linux ARM64 | 34/60 | 43/60 | 37/60 | 27/60 | 28/60 | 5 | 12 |
| macOS Intel | 36/60 | 34/60 | 34/60 | 27/60 | 30/60 | 9 | 10 |
| macOS Apple Silicon | 35/60 | 35/60 | 36/60 | 35/60 | 35/60 | 3 | 5 |

### Détail des P95

Les trois premières colonnes concernent le worker, les trois suivantes les noyaux directs. La simulation variable est mesurée par le banc historique Windows.

| Édition | 3 lignes | 3 colonnes | FFT 997 | A et B | Axe 2 | FFT complexe 4 096 | Simulation variable |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | −6,1 % | −1,9 % | −0,8 % | −21,8 % | +2,4 % | −3,7 % | +11,4 % |
| Windows x64 | −2,2 % | −1,4 % | −1,1 % | −9,8 % | −1,7 % | +0,4 % | −1,2 % |
| Linux x64 | +1,0 % | −5,5 % | −5,0 % | −9,1 % | +5,6 % | +64,6 % | — |
| Linux ARM64 | −2,4 % | −3,4 % | −1,9 % | −6,2 % | −0,2 % | +0,8 % | — |
| macOS Intel | −1,8 % | −4,0 % | −2,9 % | −4,5 % | +2,5 % | −5,9 % | — |
| macOS Apple Silicon | −3,5 % | −2,2 % | −10,3 % | +0,4 % | +5,2 % | −12,1 % | — |

## Corrections et limites observées

- **Produit après modifications de A et B.** Le P95 augmentait sur les six éditions en 0.61. La [trace des deux opérandes](calcul-062.md) évite le balayage complet des colonnes lorsque les écritures sont connues et bornées. Le P95 baisse sur cinq éditions. Sur Apple Silicon, la médiane baisse de 18,5 % mais le P95 reste à +0,4 % avec des variations de −19,5 % à +20,0 %. Le seuil de sélection du calcul complet reste à étudier.
- **Worker.** Les trois colonnes modifiées et la FFT de 997 points ont un P95 plus court sur les six cibles. Les trois bandes sont plus rapides sur cinq cibles. Le worker Windows x64 présente une hausse de 3,4 % au P95 sur la décomposition en valeurs singulières avec une hausse lors des trois passages. Les données ne permettent pas d’en attribuer la cause à une opération Rust précise.
- **FFT complexe sur Linux x64.** Les 120 mesures directes par passage donnent +64,6 % de P95, avec trois hausses. Sur la première campagne de 1 200 mesures, 164 appels A et 3 appels B chevauchent une collecte de mémoire en ordre AB. Les nombres passent à 2 et 164 en ordre BA, puis à 83 et 83 avec l’inversion de phase. Le premier ordre pénalise A et le deuxième B. Les trois séries longues à phase variable ont chacune un P95 plus court en 0.62. Elles ne reproduisent donc pas le fort écart de la série courte. La distribution des pauses peut fausser l’attribution d’une cause, y compris si le calcul interne change peu. L’écart court reste publié et à investiguer.
- **Simulation et blocs.** Le scénario historique à horizon variable présente un P95 de +11,4 % en WASM et −1,2 % en natif Windows. Sur les blocs et décalages de spectre en local, sept médianes sur huit diminuent mais seulement deux P95. Le traitement des queues de latence reste prioritaire.
- **Reproductibilité.** Le premier job Apple Silicon du build et certains passages des comparaisons ont été retardés faute de capacité. Les relances sur la même révision ont abouti. La [compilation de secours sur Intel](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51337972821) est archivée comme diagnostic. Le paquet livré et mesuré provient du build exécuté sur ARM. Voir [l’audit](architecture-062.md) pour les différences binaires.

### Les dix évolutions de P95 les moins favorables dans chaque famille

Les temps worker sont en microsecondes. Les temps directs sont en millisecondes.

| Cible | Cas | P95 A → B | Écart | Passages en hausse |
|---|---:|---:|---:|---:|
| macOS Intel | SVD fixe | 359 → 376,4 | 4,846 % | 2/3 |
| Windows x64 | SVD fixe | 78,05 → 79 | 3,375 % | 3/3 |
| Linux ARM64 | Produit 256 × 256 | 61,05 → 64 | 2,667 % | 2/3 |
| macOS Intel | Puissance matricielle | 340 → 348 | 2,338 % | 2/3 |
| Linux x64 | SVD fixe | 45 → 45 | 2,174 % | 2/3 |
| Linux x64 | Produit à trois bandes variables | 310,1 → 310 | 0,9645 % | 2/3 |
| Linux x64 | Produit 256 × 256 | 43 → 45 | 0,102 % | 2/3 |
| WebAssembly SIMD | SVD fixe | 68,05 → 69 | 0 % | 1/3 |
| Linux ARM64 | Puissance matricielle | 57 → 57 | 0 % | 1/3 |
| WebAssembly SIMD | FFT complexe 997 | 251 → 249,1 | -0,7767 % | 1/3 |

| Cible | Cas | P95 A → B | Écart | Passages en hausse |
|---|---:|---:|---:|---:|
| Linux x64 | fft-4096-complex | 0,07384 → 0,1215 | 64,6 % | 3/3 |
| macOS Intel | shape-128x128x128 | 1,956 → 2,689 | 37,42 % | 2/3 |
| Linux x64 | rows-16-auto | 0,1558 → 0,2015 | 32,04 % | 2/3 |
| Linux x64 | spare-2048-held | 0,05145 → 0,06105 | 31,47 % | 2/3 |
| macOS Apple Silicon | spare-997-held | 0,09829 → 0,1267 | 28,85 % | 3/3 |
| Linux x64 | rows-1-full | 0,1925 → 0,2441 | 25,92 % | 2/3 |
| macOS Apple Silicon | rows-12-auto | 0,1472 → 0,1911 | 23,34 % | 2/3 |
| WebAssembly SIMD | fft-4096-real | 0,05226 → 0,07052 | 23,09 % | 3/3 |
| Linux x64 | fft-1000-real | 0,0456 → 0,05189 | 21,67 % | 3/3 |
| Linux x64 | fft-1024-real | 0,04249 → 0,05007 | 17,83 % | 3/3 |

## Validation scientifique

Les contrôles locaux comptent 437 tests Rust réussis, avec le profil de durée joué séparément, et 213 tests JavaScript réussis en portable. Les trois contrôles de secours natif ignorés dans cette série passent séparément. Le formatage, Clippy, TypeScript, ESLint, le registre du protocole et le graphe des imports sont contrôlés. Les VSIX installés dans des profils VS Code temporaires ont exécuté le projet à deux classes et le navigateur MAT avec import de plage, page creuse et refus des doublons.

Sur les VSIX Windows et portable, les trois modes ont chacun reproduit les 412 sorties historiques et leurs 95 978 éléments. Les tests supplémentaires vérifient 28 résultats d’objets, 232 appels élémentaires, 36 tableaux de calcul, 402 valeurs du filtre, 11 011 valeurs du réseau et 4 000 calculs de bilan. L’écart d’énergie résiduel maximal du réseau à trois masses atteint 7,08 × 10⁻⁸ J au plus. Les [264 expressions](signatures-062.md) indiquent les écarts par appel. La [couverture](couverture-062.md) distingue les noms, les cas comparés et les refus.

## Face à MATLAB R2025b

Nombre de scénarios plus rapides que MATLAB sur le même hôte Linux x64. La 0.61 a utilisé un Xeon Platinum 8573C et la 0.62 un Xeon 6973P-C. Comparer les deux colonnes mesure un changement de résultat relatif à MATLAB dans chaque environnement. Pour attribuer un changement au logiciel, utiliser les campagnes appariées.

| Moteur | 0.61 P50 | P95 | P99 | 0.62 P50 | P95 | P99 |
|---|---:|---:|---:|---:|---:|---:|
| Rust seul | 16/16 | 16/16 | 16/16 | 16/16 | 16/16 | 16/16 |
| Worker natif | 14/16 | 13/16 | 13/16 | 13/16 | 13/16 | 11/16 |
| Automatique | 14/16 | 13/16 | 13/16 | 14/16 | 13/16 | 10/16 |
| Worker WASM | 14/16 | 8/16 | 6/16 | 14/16 | 7/16 | 5/16 |

<details>
<summary>Temps en millisecondes des seize scénarios, MATLAB puis MATLAB Free 0.62</summary>

| MATLAB → extension en ms | P50 | P95 | P99 | Maxima |
|---|---:|---:|---:|---:|
| Rust seul · Produit 128 × 128 | 0,379 → 0,02148 | 0,427 → 0,02388 | 0,4406 → 0,02858 | 0,443 → 0,03054 |
| Rust seul · Produit 256 × 256 | 1,653 → 0,1445 | 1,706 → 0,1601 | 1,733 → 0,1653 | 1,743 → 0,1672 |
| Rust seul · Puissance matricielle | 0,093 → 0,00893 | 0,1065 → 0,009163 | 0,1119 → 0,009843 | 0,114 → 0,01013 |
| Rust seul · FFT fixe | 0,192 → 0,05569 | 0,22 → 0,06593 | 0,2252 → 0,07081 | 0,227 → 0,07179 |
| Rust seul · Filtrage | 0,381 → 0,1449 | 0,3985 → 0,1609 | 0,4104 → 0,1743 | 0,414 → 0,179 |
| Rust seul · SVD fixe | 0,116 → 0,003128 | 0,14 → 0,003805 | 0,1552 → 0,0181 | 0,16 → 0,02405 |
| Rust seul · Réponse indicielle | 1,546 → 0,04972 | 1,674 → 0,05575 | 2,134 → 0,05848 | 2,331 → 0,05908 |
| Rust seul · Boucle de rétroaction MDL | 65,96 → 0,01735 | 69,11 → 0,0177 | 70,09 → 0,02319 | 70,13 → 0,02552 |
| Rust seul · Produit variable | 0,748 → 0,06062 | 0,7875 → 0,06607 | 0,8176 → 0,072 | 0,826 → 0,07454 |
| Rust seul · FFT à une fréquence variable | 0,665 → 0,07763 | 0,715 → 0,09232 | 0,7627 → 0,09651 | 0,775 → 0,09728 |
| Rust seul · Système linéaire | 0,458 → 0,01395 | 0,509 → 0,01438 | 0,5243 → 0,021 | 0,53 → 0,02383 |
| Rust seul · Produits vectoriels | 0,048 → 0,01014 | 0,075 → 0,01138 | 0,1036 → 0,01157 | 0,115 → 0,01163 |
| Rust seul · FFT à deux fréquences variables | 0,668 → 0,08943 | 0,698 → 0,09949 | 0,707 → 0,1066 | 0,71 → 0,1086 |
| Rust seul · FFT complexe 997 | 0,506 → 0,02415 | 0,569 → 0,02935 | 0,5717 → 0,03359 | 0,572 → 0,0341 |
| Rust seul · SVD variable | 0,499 → 0,08111 | 0,5615 → 0,09186 | 0,5685 → 0,1006 | 0,57 → 0,1012 |
| Rust seul · SVD et rang | 0,66 → 0,08183 | 0,6905 → 0,09202 | 0,7015 → 0,09663 | 0,703 → 0,09818 |
| Worker natif · Produit 128 × 128 | 0,379 → 0,05161 | 0,427 → 0,07197 | 0,4406 → 0,1002 | 0,443 → 0,1082 |
| Worker natif · Produit 256 × 256 | 1,653 → 0,03627 | 1,706 → 0,04505 | 1,733 → 0,04834 | 1,743 → 0,0497 |
| Worker natif · Puissance matricielle | 0,093 → 0,03401 | 0,1065 → 0,0405 | 0,1119 → 0,0465 | 0,114 → 0,04892 |
| Worker natif · FFT fixe | 0,192 → 0,218 | 0,22 → 0,3764 | 0,2252 → 0,6196 | 0,227 → 0,7175 |
| Worker natif · Filtrage | 0,381 → 0,4132 | 0,3985 → 0,5639 | 0,4104 → 0,695 | 0,414 → 0,7472 |
| Worker natif · SVD fixe | 0,116 → 0,04806 | 0,14 → 0,06816 | 0,1552 → 0,1029 | 0,16 → 0,1162 |
| Worker natif · Réponse indicielle | 1,546 → 0,1532 | 1,674 → 0,2399 | 2,134 → 0,2616 | 2,331 → 0,2663 |
| Worker natif · Boucle de rétroaction MDL | 65,96 → 0,132 | 69,11 → 0,3061 | 70,09 → 0,6154 | 70,13 → 0,7311 |
| Worker natif · Produit variable | 0,748 → 0,2011 | 0,7875 → 0,339 | 0,8176 → 0,6552 | 0,826 → 0,782 |
| Worker natif · FFT à une fréquence variable | 0,665 → 0,2268 | 0,715 → 0,4331 | 0,7627 → 0,7301 | 0,775 → 0,8298 |
| Worker natif · Système linéaire | 0,458 → 0,1257 | 0,509 → 0,2767 | 0,5243 → 0,5478 | 0,53 → 0,6634 |
| Worker natif · Produits vectoriels | 0,048 → 0,1429 | 0,075 → 0,3158 | 0,1036 → 0,5697 | 0,115 → 0,6767 |
| Worker natif · FFT à deux fréquences variables | 0,668 → 0,2095 | 0,698 → 0,4092 | 0,707 → 0,6345 | 0,71 → 0,7129 |
| Worker natif · FFT complexe 997 | 0,506 → 0,1312 | 0,569 → 0,2497 | 0,5717 → 0,5336 | 0,572 → 0,6519 |
| Worker natif · SVD variable | 0,499 → 0,2074 | 0,5615 → 0,3021 | 0,5685 → 0,6584 | 0,57 → 0,8079 |
| Worker natif · SVD et rang | 0,66 → 0,1959 | 0,6905 → 0,2851 | 0,7015 → 0,5856 | 0,703 → 0,7101 |
| Automatique · Produit 128 × 128 | 0,379 → 0,05912 | 0,427 → 0,07946 | 0,4406 → 0,09071 | 0,443 → 0,09493 |
| Automatique · Produit 256 × 256 | 1,653 → 0,06176 | 1,706 → 0,07338 | 1,733 → 0,07725 | 1,743 → 0,07785 |
| Automatique · Puissance matricielle | 0,093 → 0,05605 | 0,1065 → 0,07234 | 0,1119 → 0,07352 | 0,114 → 0,074 |
| Automatique · FFT fixe | 0,192 → 0,1749 | 0,22 → 0,343 | 0,2252 → 0,5582 | 0,227 → 0,6433 |
| Automatique · Filtrage | 0,381 → 0,4065 | 0,3985 → 0,6206 | 0,4104 → 0,8488 | 0,414 → 0,931 |
| Automatique · SVD fixe | 0,116 → 0,03257 | 0,14 → 0,05399 | 0,1552 → 0,07031 | 0,16 → 0,07319 |
| Automatique · Réponse indicielle | 1,546 → 0,1785 | 1,674 → 0,2749 | 2,134 → 0,592 | 2,331 → 0,726 |
| Automatique · Boucle de rétroaction MDL | 65,96 → 0,161 | 69,11 → 0,302 | 70,09 → 0,3153 | 70,13 → 0,3186 |
| Automatique · Produit variable | 0,748 → 0,2046 | 0,7875 → 0,2972 | 0,8176 → 0,5561 | 0,826 → 0,6637 |
| Automatique · FFT à une fréquence variable | 0,665 → 0,2018 | 0,715 → 0,3599 | 0,7627 → 0,5875 | 0,775 → 0,6689 |
| Automatique · Système linéaire | 0,458 → 0,1194 | 0,509 → 0,2612 | 0,5243 → 0,5453 | 0,53 → 0,6582 |
| Automatique · Produits vectoriels | 0,048 → 0,09858 | 0,075 → 0,3175 | 0,1036 → 1,614 | 0,115 → 2,113 |
| Automatique · FFT à deux fréquences variables | 0,668 → 0,2068 | 0,698 → 0,3349 | 0,707 → 0,7016 | 0,71 → 0,8579 |
| Automatique · FFT complexe 997 | 0,506 → 0,1042 | 0,569 → 0,2257 | 0,5717 → 0,6025 | 0,572 → 0,7614 |
| Automatique · SVD variable | 0,499 → 0,2015 | 0,5615 → 0,3185 | 0,5685 → 0,6021 | 0,57 → 0,7228 |
| Automatique · SVD et rang | 0,66 → 0,2045 | 0,6905 → 0,3315 | 0,7015 → 0,618 | 0,703 → 0,7356 |
| Worker WASM · Produit 128 × 128 | 0,379 → 0,04701 | 0,427 → 0,08018 | 0,4406 → 0,1001 | 0,443 → 0,1006 |
| Worker WASM · Produit 256 × 256 | 1,653 → 0,05079 | 1,706 → 0,06568 | 1,733 → 0,08119 | 1,743 → 0,08754 |
| Worker WASM · Puissance matricielle | 0,093 → 0,04969 | 0,1065 → 0,06234 | 0,1119 → 0,07083 | 0,114 → 0,07316 |
| Worker WASM · FFT fixe | 0,192 → 0,2306 | 0,22 → 0,797 | 0,2252 → 1,212 | 0,227 → 1,276 |
| Worker WASM · Filtrage | 0,381 → 0,3486 | 0,3985 → 0,7022 | 0,4104 → 0,734 | 0,414 → 0,7439 |
| Worker WASM · SVD fixe | 0,116 → 0,04783 | 0,14 → 0,06981 | 0,1552 → 0,0792 | 0,16 → 0,08176 |
| Worker WASM · Réponse indicielle | 1,546 → 0,1343 | 1,674 → 1,269 | 2,134 → 2,758 | 2,331 → 2,969 |
| Worker WASM · Boucle de rétroaction MDL | 65,96 → 0,06444 | 69,11 → 0,1936 | 70,09 → 0,3247 | 70,13 → 0,372 |
| Worker WASM · Produit variable | 0,748 → 0,2407 | 0,7875 → 0,9043 | 0,8176 → 2,3 | 0,826 → 2,879 |
| Worker WASM · FFT à une fréquence variable | 0,665 → 0,3316 | 0,715 → 1,528 | 0,7627 → 2,539 | 0,775 → 2,823 |
| Worker WASM · Système linéaire | 0,458 → 0,1414 | 0,509 → 1,79 | 0,5243 → 2,412 | 0,53 → 2,665 |
| Worker WASM · Produits vectoriels | 0,048 → 0,1271 | 0,075 → 1,046 | 0,1036 → 2,414 | 0,115 → 2,99 |
| Worker WASM · FFT à deux fréquences variables | 0,668 → 0,2812 | 0,698 → 1,417 | 0,707 → 2,682 | 0,71 → 3,132 |
| Worker WASM · FFT complexe 997 | 0,506 → 0,1335 | 0,569 → 1,222 | 0,5717 → 2,471 | 0,572 → 3,001 |
| Worker WASM · SVD variable | 0,499 → 0,3172 | 0,5615 → 0,8157 | 0,5685 → 1,567 | 0,57 → 1,78 |
| Worker WASM · SVD et rang | 0,66 → 0,3394 | 0,6905 → 0,6379 | 0,7015 → 1,251 | 0,703 → 1,468 |

</details>

## VS Code installé sous Windows

Les commandes sont exécutées 1 020 fois par scénario avec 20 amorçages écartés. Le deuxième scénario affiche une valeur qui est vérifiée. Le test du panneau mesure 165 lots de huit commandes dont les cinq premiers lots servent d’amorçage. La capture par observateur du DOM repère la sortie attendue puis attend deux rappels de rafraîchissement. Ces rappels ne datent pas l’émission effective des pixels par le moniteur. Le tableau des lots retient les lots 6 à 125. Les 40 autres apparaissent séparément ci-dessous. La seconde campagne est séquencée après les mesures locales de rendu et de calcul.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit sans affichage | 0,3536 → 0,3692 | 1,553 → 4,309 | +177,5 % | 8,132 → 18,64 | 50,87 → 150,7 |
| WebAssembly SIMD · Produit avec disp | 0,4297 → 0,3288 | 5,931 → 0,7691 | −80,9 % | 13,3 → 5,773 | 74,94 → 51,13 |
| Windows x64 · Produit sans affichage | 0,3725 → 0,3726 | 1,242 → 0,7067 | −43,1 % | 3,847 → 3,849 | 49,67 → 14,24 |
| Windows x64 · Produit avec disp | 0,5438 → 0,3443 | 6,966 → 0,8246 | −88,2 % | 16,36 → 3,331 | 189,9 → 36,56 |

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 32,61 → 37,88 | 54,67 → 61,06 | +3,9 % | 65,14 → 86,69 | 93,42 → 126,1 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 44,1 → 49,2 | 66,57 → 73,84 | +4,7 % | 73,4 → 97,84 | 114 → 246,1 |
| WebAssembly SIMD · Dernière commande → retour | 1,649 → 3,876 | 8,611 → 23,98 | +9,1 % | 24,68 → 36,13 | 67,71 → 105,4 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 65,58 → 78,83 | 110,2 → 162,7 | −22,6 % | 166,5 → 213,5 | 336,4 → 589,1 |
| Windows x64 · Dernière commande → texte dans le panneau | 30,19 → 30,9 | 49,18 → 50,83 | −3,3 % | 60,12 → 67,16 | 328,5 → 359,9 |
| Windows x64 · Dernière commande → deux rafraîchissements | 41,17 → 41,57 | 60,18 → 61,69 | +0,6 % | 75,48 → 79,31 | 335,3 → 367,8 |
| Windows x64 · Dernière commande → retour | 1,211 → 1,286 | 2,059 → 7,415 | +68,5 % | 5,343 → 18,25 | 119 → 81,37 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 58,71 → 59,07 | 77,18 → 83,31 | +1,4 % | 93,65 → 248,8 | 481,4 → 397,9 |

### Les 40 derniers lots après 1 000 commandes

Le libellé Windows x64 désigne ici le paquet installé. Pour les deux versions, à la fin de chaque session Windows x64 de 1 320 commandes modifiant l’état, l’extension signale le passage à WASM pour limite du journal de session. Le [worker](../extension/src/worker.ts) déclenche une reprise au-delà de 1 024 écritures ou 32 Mio. La partie tardive mélange donc moteur initial, transition et mode de secours. Elle ne mesure pas un worker natif continu. Toutes les valeurs et toutes les sorties attendues restent vérifiées.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 37,45 → 43,02 | 57,59 → 59,33 | −4,3 % | 63,8 → 65,59 | 94,32 → 101,8 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 49,69 → 54,01 | 69,85 → 71,25 | −4,8 % | 93,09 → 77,65 | 219,9 → 118,7 |
| WebAssembly SIMD · Dernière commande → retour | 1,506 → 3,549 | 10,18 → 20,53 | +22,5 % | 24,1 → 25,12 | 68,45 → 115,7 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 69,71 → 85,79 | 120,5 → 135,9 | +12,8 % | 191,3 → 166,5 | 288,2 → 233,2 |
| Windows x64 · Dernière commande → texte dans le panneau | 33,85 → 37,8 | 66,81 → 56,29 | −6,9 % | 103,1 → 65,74 | 160,4 → 121,4 |
| Windows x64 · Dernière commande → deux rafraîchissements | 43,76 → 47,85 | 75,78 → 67,88 | −2,1 % | 112,6 → 76,54 | 172,7 → 133 |
| Windows x64 · Dernière commande → retour | 1,205 → 1,613 | 9,1 → 12,12 | +33,2 % | 26,63 → 33,31 | 83,78 → 46,37 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 59,7 → 69,15 | 105,2 → 140,6 | +33,7 % | 158,2 → 249,6 | 760,3 → 385,4 |

<details>
<summary>Premier passage pendant les autres vérifications, 105 lots dont 5 écartés</summary>

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit sans affichage | 0,3843 → 0,3692 | 1,749 → 0,8871 | −12,6 % | 5,865 → 15,19 | 34,98 → 40,72 |
| WebAssembly SIMD · Produit avec disp | 0,3722 → 0,3545 | 0,782 → 1,055 | +29,4 % | 4,26 → 11,83 | 55,87 → 55,73 |
| Windows x64 · Produit sans affichage | 0,3759 → 0,3788 | 1,975 → 0,7833 | −35,9 % | 12,46 → 9,579 | 51,12 → 44,59 |
| Windows x64 · Produit avec disp | 0,3818 → 0,3537 | 3,28 → 2,623 | −42,4 % | 10,33 → 5,276 | 61,98 → 47,84 |

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 35,75 → 36,32 | 53,5 → 54,47 | +8,6 % | 64,65 → 66,45 | 129,6 → 331,3 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 47,64 → 46,59 | 65,76 → 66,56 | +4,9 % | 75,36 → 77,37 | 140 → 342,5 |
| WebAssembly SIMD · Dernière commande → retour | 3,12 → 3,133 | 9,476 → 17,93 | −20,6 % | 22,73 → 22,75 | 71,05 → 103 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 75,43 → 81,33 | 113,4 → 154,2 | −6,4 % | 135,7 → 192,7 | 299,3 → 382,9 |
| Windows x64 · Dernière commande → texte dans le panneau | 29,84 → 30,12 | 54,49 → 49,59 | −12,8 % | 76,52 → 57,92 | 348,5 → 333,5 |
| Windows x64 · Dernière commande → deux rafraîchissements | 40,72 → 40,96 | 65,56 → 60,91 | −8,9 % | 90,71 → 68,91 | 361 → 342,6 |
| Windows x64 · Dernière commande → retour | 1,278 → 1,375 | 18,6 → 4,597 | +15,2 % | 32,34 → 13,4 | 63,52 → 58,45 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 59,73 → 60,67 | 108 → 81,73 | −8,7 % | 152,7 → 91,72 | 434,4 → 367,8 |

</details>

### Vues et exports

Les scénarios de rendu utilisent trois passages et 31 observations par vue après cinq amorçages. Tous utilisent Chromium sous Windows. Les deux éditions partagent le code de rendu. Le travail de l’hôte qui prépare les données est hors chronomètre. Les tests du Scope et des figures contrôlent le clavier, les unités, les axes et les exports CSV. Les contrôles d’accessibilité portent sur Chromium et le clavier, sans validation auditive avec NVDA.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Courbe · traitement synchrone | 4,9 → 4,9 | 6,1 → 6,7 | +9,8 % | 7,08 → 7,44 | 7,7 → 8,2 |
| WebAssembly SIMD · Courbe · deux rafraîchissements | 33,3 → 33,2 | 34,5 → 34,2 | −1,0 % | 34,57 → 34,34 | 35,1 → 35,4 |
| WebAssembly SIMD · Trajectoire 3D · traitement synchrone | 4,2 → 4 | 5,35 → 4,5 | −15,9 % | 5,61 → 4,78 | 9,3 → 5,3 |
| WebAssembly SIMD · Trajectoire 3D · deux rafraîchissements | 33,6 → 33,9 | 44,15 → 41,9 | −5,1 % | 48,36 → 46,2 | 56,4 → 49,5 |
| WebAssembly SIMD · Composition · traitement synchrone | 9,3 → 9,8 | 11,05 → 10,7 | −5,9 % | 11,45 → 11,33 | 12,7 → 11,6 |
| WebAssembly SIMD · Composition · deux rafraîchissements | 33,3 → 33,1 | 34,7 → 34,15 | −1,4 % | 35,35 → 34,72 | 50,2 → 35 |
| WebAssembly SIMD · Surface · traitement synchrone | 6 → 5,8 | 6,95 → 6,7 | −3,6 % | 7,63 → 6,91 | 8,3 → 10,5 |
| WebAssembly SIMD · Surface · deux rafraîchissements | 33,5 → 33,2 | 34,6 → 34,55 | −1,1 % | 35,51 → 35,27 | 36,2 → 36,5 |
| Windows x64 · Courbe · traitement synchrone | 4,8 → 4,9 | 6,05 → 6,25 | −2,5 % | 7,12 → 6,67 | 7,7 → 7,5 |
| Windows x64 · Courbe · deux rafraîchissements | 33,5 → 33,4 | 34,65 → 34,2 | −1,3 % | 35,36 → 34,55 | 38,3 → 35 |
| Windows x64 · Trajectoire 3D · traitement synchrone | 3,9 → 4 | 5,15 → 4,7 | −20,8 % | 5,57 → 4,8 | 6,2 → 4,9 |
| Windows x64 · Trajectoire 3D · deux rafraîchissements | 33,7 → 34 | 50 → 43,7 | −13,7 % | 50,34 → 48,45 | 51,4 → 50,4 |
| Windows x64 · Composition · traitement synchrone | 8,8 → 9,2 | 11 → 10,25 | +2,8 % | 11,74 → 11,73 | 13,3 → 13,5 |
| Windows x64 · Composition · deux rafraîchissements | 33,3 → 33,5 | 34,15 → 34,45 | +1,0 % | 34,32 → 34,57 | 34,9 → 49,8 |
| Windows x64 · Surface · traitement synchrone | 5,4 → 5,7 | 6,15 → 6,9 | +11,2 % | 6,37 → 7,97 | 11 → 164,8 |
| Windows x64 · Surface · deux rafraîchissements | 33,4 → 33,3 | 34,35 → 34,3 | +0,4 % | 34,57 → 34,81 | 50,2 → 197,6 |

La trajectoire 3D de 8 192 points bénéficie du stockage contigu et de la création différée des points de mesure. Le P95 médian de traitement synchrone passe de 5,35 à 4,50 ms en portable et de 5,15 à 4,70 ms en natif Windows. Les trois passages de la courbe 2D côté portable et de la surface côté natif augmentent. Les deux éditions partagent le rendu et cette expérience n’isole pas la cause de ces deux hausses. Les mesures de deux rafraîchissements restent distinctes du coût de calcul du tracé.

Sur le produit répété sans affichage en WASM, le P95 se dégrade de 177,5 % selon la médiane des rapports appariés. Les trois variations sont −65,6 %, +651,3 % et +177,5 %. Le changement de signe et l’amplitude interdisent d’attribuer l’écart au seul moteur. Pour le même produit avec affichage, le P95 de retour de la commande diminue lors des trois passages. Une commande terminée ne garantit pas encore un résultat visible. Le P95 de la dernière commande jusqu’aux deux rafraîchissements varie de +4,7 % en portable et de +0,6 % avec le VSIX Windows sur les lots 6 à 125.

Pendant la vérification initiale des 165 lots, le script d’observation limitait ses identifiants à 104. La série incomplète a été remplacée par une exécution intégrale sur un nouveau profil après correction de cette borne. Les tests de la version précédente et de la nouvelle utilisent les mêmes limites. Le [bilan d’architecture](architecture-062.md) précise les mesures de mémoire et de fermeture du fichier pendant un export interrompu.

## Blocs et spectres

Ces mesures locales comprennent 1 000 appels par série, avec 1 020 vérifications incluant les amorçages. La comparaison des valeurs a lieu après la mesure.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Remplissage 2D | 287,5 → 277 | 619,1 → 605,1 | +8,6 % | 1573 → 1461 | 7244 → 8439 |
| WebAssembly SIMD · Copie avec recouvrement | 297 → 288,5 | 1506 → 1847 | +1,1 % | 3498 → 3353 | 1,66e+04 → 1,338e+04 |
| WebAssembly SIMD · Écritures par pages | 244 → 241 | 558,3 → 596 | +5,5 % | 991,9 → 1150 | 5205 → 2560 |
| WebAssembly SIMD · fftshift 3D | 382 → 378 | 697 → 722 | +3,6 % | 1369 → 1295 | 2,594e+04 → 3,724e+04 |
| Windows x64 · Remplissage 2D | 483 → 459 | 848,1 → 796 | −4,1 % | 1141 → 1174 | 1,299e+04 → 3,474e+04 |
| Windows x64 · Copie avec recouvrement | 531,5 → 517 | 955 → 978,3 | +1,8 % | 1694 → 1544 | 1,26e+04 → 1,699e+04 |
| Windows x64 · Écritures par pages | 610 → 554 | 1634 → 1741 | −2,2 % | 2639 → 3063 | 1,428e+05 → 1,286e+04 |
| Windows x64 · fftshift 3D | 1038 → 1020 | 1404 → 1437 | +1,2 % | 1929 → 2296 | 7076 → 7151 |

## Détection des modifications de matrices

Le [profil Rust](../core/src/matrix/product/profile062.rs) compare les stratégies du même binaire. Chaque machine native produit 1 440 enregistrements par campagne. Les lignes et colonnes isolent la détection. Pour A seul ou A et B, la base est le balayage, remplacé par le produit intégral dans les deux lignes « Complet ». La seconde stratégie exploite la trace des écritures. Les appels JS, le transport et la préparation de session sont exclus.

| Édition | Variante | P50 plus court | P95 plus court | Δ P95 médian | Cas le moins favorable | Δ P95 |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 | Lignes | 6/6 | 6/6 | −99,5 % | 64×64×64 · 1 modif. | −98,3 % |
| Windows x64 | Colonnes | 6/6 | 6/6 | −97,7 % | 1024×64×32 · 1 modif. | −97,2 % |
| Windows x64 | A seul | 4/6 | 4/6 | −5,5 % | 512×64×32 · 1 modif. | +125,2 % |
| Windows x64 | A et B | 6/6 | 6/6 | −23,9 % | 64×64×64 · 1 modif. | −4,5 % |
| Windows x64 | Complet vs trace A et B | 6/6 | 6/6 | −59,0 % | 64×64×64 · 1 modif. | −47,3 % |
| Windows x64 | Complet vs trace A | 6/6 | 6/6 | −68,0 % | 128×128×128 · 3 modif. | −55,4 % |
| Linux x64 | Lignes | 6/6 | 6/6 | −99,6 % | 64×64×64 · 1 modif. | −98,5 % |
| Linux x64 | Colonnes | 6/6 | 6/6 | −98,1 % | 1024×64×32 · 1 modif. | −97,2 % |
| Linux x64 | A seul | 0/6 | 6/6 | −21,3 % | 128×128×128 · 3 modif. | −2,7 % |
| Linux x64 | A et B | 6/6 | 6/6 | −24,0 % | 128×128×128 · 3 modif. | −15,5 % |
| Linux x64 | Complet vs trace A et B | 6/6 | 6/6 | −60,6 % | 64×64×64 · 1 modif. | −53,8 % |
| Linux x64 | Complet vs trace A | 6/6 | 6/6 | −58,0 % | 128×128×128 · 3 modif. | −54,7 % |
| Linux ARM64 | Lignes | 6/6 | 6/6 | −99,7 % | 64×64×64 · 1 modif. | −98,7 % |
| Linux ARM64 | Colonnes | 6/6 | 6/6 | −97,7 % | 1024×64×32 · 1 modif. | −97,4 % |
| Linux ARM64 | A seul | 0/6 | 6/6 | −23,0 % | 128×128×128 · 3 modif. | −11,1 % |
| Linux ARM64 | A et B | 6/6 | 6/6 | −19,0 % | 128×128×128 · 3 modif. | −12,9 % |
| Linux ARM64 | Complet vs trace A et B | 6/6 | 6/6 | −63,1 % | 64×64×64 · 1 modif. | −54,2 % |
| Linux ARM64 | Complet vs trace A | 6/6 | 6/6 | −67,8 % | 64×64×64 · 1 modif. | −56,7 % |
| macOS Intel | Lignes | 6/6 | 6/6 | −99,4 % | 64×64×64 · 1 modif. | −97,2 % |
| macOS Intel | Colonnes | 6/6 | 6/6 | −97,2 % | 384×64×32 · 3 modif. | −96,4 % |
| macOS Intel | A seul | 6/6 | 6/6 | −54,3 % | 128×128×128 · 3 modif. | −40,0 % |
| macOS Intel | A et B | 6/6 | 6/6 | −44,1 % | 64×64×64 · 1 modif. | −39,5 % |
| macOS Intel | Complet vs trace A et B | 6/6 | 6/6 | −67,4 % | 1024×64×32 · 1 modif. | −65,2 % |
| macOS Intel | Complet vs trace A | 6/6 | 6/6 | −82,0 % | 128×128×128 · 3 modif. | −75,5 % |
| macOS Apple Silicon | Lignes | 6/6 | 6/6 | −99,6 % | 64×64×64 · 1 modif. | −98,6 % |
| macOS Apple Silicon | Colonnes | 6/6 | 6/6 | −98,5 % | 1024×64×32 · 1 modif. | −98,2 % |
| macOS Apple Silicon | A seul | 6/6 | 6/6 | −44,0 % | 128×128×128 · 3 modif. | −30,6 % |
| macOS Apple Silicon | A et B | 6/6 | 6/6 | −34,0 % | 512×64×32 · 1 modif. | −29,6 % |
| macOS Apple Silicon | Complet vs trace A et B | 6/6 | 6/6 | −66,4 % | 1024×64×32 · 1 modif. | −59,1 % |
| macOS Apple Silicon | Complet vs trace A | 6/6 | 6/6 | −82,5 % | 128×128×128 · 3 modif. | −80,5 % |

## FFT complexe de 4 096 valeurs

Le banc principal alterne les deux versions et inverse sa phase tous les douze tours. Trois variantes complémentaires conservent les pauses du ramasse-miettes Node. Chaque ordre totalise 3 600 chronométrages par version et par machine sur les trois campagnes. Les chevauchements mesurent la présence d’un événement pendant l’appel et ne suffisent pas à établir une causalité.

| Édition | Ordre | Chevauchements A | B | P95 en µs | Δ P95 | Δ P99 |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 | AB | 175 | 341 | 185,9 → 371,6 | +112,7 % | +66,5 % |
| Windows x64 | BA | 506 | 8 | 354,3 → 167,5 | −50,9 % | −50,4 % |
| Windows x64 | rotate | 258 | 257 | 303,1 → 307,6 | +1,5 % | −7,4 % |
| Linux x64 | AB | 169 | 332 | 70,2 → 229,8 | +227,3 % | +75,2 % |
| Linux x64 | BA | 331 | 168 | 220,1 → 70,67 | −67,9 % | −50,1 % |
| Linux x64 | rotate | 248 | 250 | 209,7 → 202,7 | −3,4 % | −5,6 % |
| Linux ARM64 | AB | 176 | 343 | 136,8 → 305,6 | +159,1 % | +128,0 % |
| Linux ARM64 | BA | 344 | 177 | 151,4 → 137,3 | −59,1 % | −50,7 % |
| Linux ARM64 | rotate | 259 | 263 | 280,4 → 278,4 | +0,2 % | −2,3 % |
| macOS Intel | AB | 176 | 342 | 418 → 679,8 | +125,4 % | +37,8 % |
| macOS Intel | BA | 177 | 345 | 411,2 → 696,4 | +91,3 % | +8,9 % |
| macOS Intel | rotate | 263 | 251 | 848 → 820,8 | +1,5 % | +26,9 % |
| macOS Apple Silicon | AB | 175 | 341 | 177,7 → 287,3 | +66,6 % | +8,5 % |
| macOS Apple Silicon | BA | 179 | 339 | 172,1 → 271 | +69,7 % | +50,1 % |
| macOS Apple Silicon | rotate | 258 | 261 | 231,6 → 237,9 | +2,5 % | −0,1 % |

<details>
<summary>Temps détaillés des trois ordres de passage</summary>

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · Ordre initial | 105,8 → 120,9 | 185,9 → 371,6 | +112,7 % | 300,4 → 498,6 | 1212 → 1108 |
| Windows x64 · Ordre inversé | 113 → 114,6 | 354,3 → 167,5 | −50,9 % | 460,6 → 212,8 | 770,3 → 651,5 |
| Windows x64 · Inversion tous les 12 tours | 114,1 → 114,7 | 303,1 → 307,6 | +1,5 % | 387,6 → 374,7 | 681,3 → 584,3 |
| Linux x64 · Ordre initial | 48,25 → 49,04 | 70,2 → 229,8 | +227,3 % | 170,7 → 277,3 | 1461 → 3459 |
| Linux x64 · Ordre inversé | 48,46 → 49,27 | 220,1 → 70,67 | −67,9 % | 280,2 → 139,7 | 1339 → 3914 |
| Linux x64 · Inversion tous les 12 tours | 44,58 → 46 | 209,7 → 202,7 | −3,4 % | 302,7 → 264,8 | 1700 → 832,1 |
| Linux ARM64 · Ordre initial | 95,18 → 97,19 | 136,8 → 305,6 | +159,1 % | 164,8 → 335,3 | 896,7 → 687,5 |
| Linux ARM64 · Ordre inversé | 98,65 → 101,3 | 151,4 → 137,3 | −59,1 % | 175,5 → 162,3 | 1152 → 575,9 |
| Linux ARM64 · Inversion tous les 12 tours | 100,5 → 101 | 280,4 → 278,4 | +0,2 % | 344,1 → 325,4 | 1436 → 774,3 |
| macOS Intel · Ordre initial | 210,4 → 213,4 | 418 → 679,8 | +125,4 % | 997,9 → 1375 | 9,858e+04 → 1,294e+04 |
| macOS Intel · Ordre inversé | 206,7 → 217,7 | 411,2 → 696,4 | +91,3 % | 1855 → 1807 | 6,26e+04 → 2,08e+04 |
| macOS Intel · Inversion tous les 12 tours | 234,9 → 236,4 | 848 → 820,8 | +1,5 % | 2369 → 3007 | 1,715e+04 → 7,713e+04 |
| macOS Apple Silicon · Ordre initial | 57,21 → 59,04 | 177,7 → 287,3 | +66,6 % | 467,1 → 472,8 | 1145 → 3111 |
| macOS Apple Silicon · Ordre inversé | 59,9 → 61,48 | 172,1 → 271 | +69,7 % | 263 → 394,8 | 3032 → 607,6 |
| macOS Apple Silicon · Inversion tous les 12 tours | 59 → 58,6 | 231,6 → 237,9 | +2,5 % | 455,1 → 485 | 5450 → 3810 |

</details>

## Workers et transport

| Worker en µs | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 49 → 49 | +0,0 % | 75,05 → 73,05 | −2,7 % | +7,2 % | 3246 → 3102 |
| WebAssembly SIMD · Puissance matricielle | 49 → 49 | +0,0 % | 69,05 → 66 | −4,4 % | −5,5 % | 890 → 773 |
| WebAssembly SIMD · SVD fixe | 50 → 50 | +0,0 % | 68,05 → 69 | +0,0 % | +1,1 % | 853 → 784 |
| WebAssembly SIMD · Produit à trois bandes variables | 227 → 209 | −6,8 % | 346 → 325 | −6,1 % | −7,1 % | 5598 → 5251 |
| WebAssembly SIMD · FFT complexe 997 | 134 → 134 | +0,0 % | 251 → 249,1 | −0,8 % | −3,1 % | 7522 → 4675 |
| WebAssembly SIMD · Trois colonnes variables à droite | 166 → 160 | −1,2 % | 262 → 257 | −1,9 % | +4,3 % | 2072 → 4889 |
| Windows x64 · Produit 256 × 256 | 51 → 51 | +0,0 % | 95 → 94 | −1,1 % | −1,4 % | 3090 → 2084 |
| Windows x64 · Puissance matricielle | 48 → 48 | +0,0 % | 77 → 80 | −1,8 % | +5,4 % | 2576 → 678 |
| Windows x64 · SVD fixe | 49 → 49 | +0,0 % | 78,05 → 79 | +3,4 % | +12,1 % | 713 → 719 |
| Windows x64 · Produit à trois bandes variables | 469 → 464 | −1,5 % | 580,1 → 595 | −2,2 % | −0,6 % | 4594 → 2951 |
| Windows x64 · FFT complexe 997 | 153 → 150 | −1,0 % | 262 → 251,1 | −1,1 % | −6,0 % | 1559 → 687 |
| Windows x64 · Trois colonnes variables à droite | 351 → 341 | −1,9 % | 442 → 436 | −1,4 % | +0,0 % | 3944 → 6159 |
| Linux x64 · Produit 256 × 256 | 27 → 34 | +0,0 % | 43 → 45 | +0,1 % | +5,9 % | 1759 → 1762 |
| Linux x64 · Puissance matricielle | 14 → 14 | +0,0 % | 42 → 41 | −2,4 % | +6,5 % | 518 → 519 |
| Linux x64 · SVD fixe | 35 → 35 | +0,0 % | 45 → 45 | +2,2 % | +14,8 % | 494 → 534 |
| Linux x64 · Produit à trois bandes variables | 230 → 224 | −2,6 % | 310,1 → 310 | +1,0 % | −3,1 % | 2979 → 5960 |
| Linux x64 · FFT complexe 997 | 103 → 102 | +0,0 % | 142 → 135 | −5,0 % | −12,1 % | 1527 → 567 |
| Linux x64 · Trois colonnes variables à droite | 134 → 130 | −5,1 % | 199 → 186,1 | −5,5 % | −5,0 % | 4301 → 676 |
| Linux ARM64 · Produit 256 × 256 | 49 → 48 | −2,0 % | 61,05 → 64 | +2,7 % | +14,2 % | 1926 → 1913 |
| Linux ARM64 · Puissance matricielle | 48 → 48 | +0,0 % | 57 → 57 | +0,0 % | +2,8 % | 667 → 729 |
| Linux ARM64 · SVD fixe | 48 → 48 | +0,0 % | 58 → 55,05 | −3,0 % | +3,5 % | 495 → 717 |
| Linux ARM64 · Produit à trois bandes variables | 350 → 338 | −2,4 % | 435 → 410 | −2,4 % | −0,9 % | 4449 → 4946 |
| Linux ARM64 · FFT complexe 997 | 217 → 208 | −1,6 % | 258 → 253 | −1,9 % | −0,0 % | 1919 → 579 |
| Linux ARM64 · Trois colonnes variables à droite | 254 → 246 | −3,1 % | 295 → 285 | −3,4 % | −0,0 % | 6034 → 969 |
| macOS Intel · Produit 256 × 256 | 174 → 177,5 | +0,2 % | 268,1 → 259 | −3,4 % | +9,6 % | 5,743e+04 → 3,82e+04 |
| macOS Intel · Puissance matricielle | 225 → 225,5 | +0,2 % | 340 → 348 | +2,3 % | −5,2 % | 7711 → 7003 |
| macOS Intel · SVD fixe | 244 → 244 | +0,0 % | 359 → 376,4 | +4,8 % | +2,6 % | 1991 → 1565 |
| macOS Intel · Produit à trois bandes variables | 803,5 → 746 | −6,6 % | 1510 → 1482 | −1,8 % | +3,8 % | 2,435e+04 → 3,03e+04 |
| macOS Intel · FFT complexe 997 | 518 → 509,5 | −2,7 % | 705 → 682,1 | −2,9 % | +9,5 % | 1,011e+04 → 5012 |
| macOS Intel · Trois colonnes variables à droite | 639 → 612 | −3,5 % | 1103 → 1050 | −4,0 % | −10,1 % | 1,498e+04 → 1,225e+04 |
| macOS Apple Silicon · Produit 256 × 256 | 23 → 23 | +0,0 % | 77,05 → 76 | −2,8 % | −8,2 % | 1074 → 1137 |
| macOS Apple Silicon · Puissance matricielle | 23 → 23 | +0,0 % | 87 → 82 | −5,7 % | −12,4 % | 1760 → 1095 |
| macOS Apple Silicon · SVD fixe | 26 → 25 | +0,0 % | 70 → 67 | −4,3 % | +8,3 % | 573 → 586 |
| macOS Apple Silicon · Produit à trois bandes variables | 156 → 151 | −3,9 % | 365 → 352 | −3,5 % | −6,9 % | 2557 → 1979 |
| macOS Apple Silicon · FFT complexe 997 | 111 → 107 | −4,5 % | 261 → 234 | −10,3 % | −11,8 % | 3639 → 5533 |
| macOS Apple Silicon · Trois colonnes variables à droite | 129 → 126 | −3,1 % | 355,1 → 363,1 | −2,2 % | −1,7 % | 1,666e+04 → 4615 |

Les profils suivants instrumentent 300 exécutions par version pour séparer les étapes. Les P95 par étape ne s’additionnent pas.

| Scénario | Envoi | File | Préparation | Rust | Tubes | Décodage | Retour |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · columns055 | 61 → 48 | — | 11 → 10 | 168,1 → 163 | — | 12 → 12 | 69,05 → 89,2 |
| WebAssembly SIMD · bands | 55,05 → 49 | — | 10 → 10 | 234,1 → 221,1 | — | 12,05 → 13 | 74,05 → 77,1 |
| WebAssembly SIMD · primefft | 64,05 → 48 | — | 11 → 11 | 162,1 → 158,1 | — | 14 → 13 | 75,05 → 64 |
| Windows x64 · columns055 | 50 → 51,1 | 3 → 3 | 11 → 11 | 245 → 219,1 | 137 → 133,1 | 11 → 10 | 58,05 → 59,05 |
| Windows x64 · bands | 56,05 → 53,5 | 3 → 3 | 16 → 16 | 346,1 → 401,4 | 110,1 → 109 | 14 → 13 | 65,05 → 62,15 |
| Windows x64 · primefft | 53,1 → 47 | 3 → 3 | 10 → 11 | 69,1 → 73 | 98,05 → 107,4 | 10 → 10,05 | 52 → 52 |
| Linux x64 · columns055 | 36 → 29 | 2 → 2 | 13 → 11,05 | 84,05 → 80,05 | 76 → 67 | 8 → 9 | 38 → 37 |
| Linux x64 · bands | 35,05 → 33 | 2 → 2 | 13 → 12 | 117 → 113 | 71,05 → 71,05 | 10 → 10 | 42,05 → 43,05 |
| Linux x64 · primefft | 30,05 → 27 | 2 → 1 | 9,05 → 8 | 63 → 58,05 | 60,1 → 54 | 7 → 7 | 32 → 30,05 |
| Linux ARM64 · columns055 | 50 → 50 | 3 → 3 | 13 → 13,05 | 78,1 → 82,05 | 101,1 → 100 | 11 → 11 | 60,05 → 60 |
| Linux ARM64 · bands | 57,05 → 53 | 3 → 3 | 14 → 13 | 104,1 → 108,3 | 97,1 → 101,1 | 12 → 11 | 67 → 66 |
| Linux ARM64 · primefft | 49 → 49,05 | 3 → 2,05 | 14 → 12 | 82 → 83 | 97,15 → 96,1 | 12 → 10 | 58,05 → 56 |
| macOS Intel · columns055 | 254,1 → 241,5 | 10,05 → 10 | 53,1 → 46,2 | 316,1 → 299,1 | 418,3 → 427 | 36,05 → 32,05 | 223,4 → 244,2 |
| macOS Intel · bands | 193,1 → 183,2 | 9 → 8 | 33,1 → 39 | 352,2 → 336,1 | 280,1 → 259,2 | 27 → 25 | 188,4 → 189,6 |
| macOS Intel · primefft | 183,5 → 169,2 | 7 → 7 | 27 → 25,05 | 137,1 → 144 | 304,4 → 271,1 | 22 → 20 | 193 → 171,1 |
| macOS Apple Silicon · columns055 | 53,05 → 49,1 | 7 → 8 | 22,1 → 24,05 | 174,1 → 170,1 | 129,1 → 112,4 | 18 → 17 | 60,45 → 49,1 |
| macOS Apple Silicon · bands | 50 → 42,05 | 7,05 → 6,05 | 18,05 → 19 | 199 → 189,2 | 100,2 → 98,05 | 16 → 15,05 | 52,25 → 67,15 |
| macOS Apple Silicon · primefft | 42,05 → 31 | 5,05 → 2 | 16,05 → 15,05 | 114,1 → 126,8 | 93 → 95,2 | 10 → 12 | 42,05 → 39,05 |

### Opérations de calcul et lecture sur les machines natives

MFV2 est un outil de mesure. Le complément du temps interne comprend les échanges, le client et les attentes.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · FFT complexe · aller-retour | 107,8 → 110,5 | 167,8 → 186,3 | +0,9 % | 243,9 → 219,3 | 3942 → 779,3 |
| Windows x64 · FFT complexe · Rust | 62,05 → 63,5 | 91,3 → 96,31 | +1,7 % | 108,8 → 119,7 | 190,4 → 692 |
| Windows x64 · FFT complexe · hors Rust | 45,5 → 45,4 | 83,65 → 87,32 | −3,8 % | 133 → 129,1 | 3889 → 362,1 |
| Windows x64 · Lecture complexe · aller-retour | 140,4 → 141 | 212,6 → 215,5 | −1,0 % | 321,1 → 292,5 | 655,5 → 4750 |
| Linux x64 · FFT complexe · aller-retour | 45,31 → 43,22 | 66,21 → 63,85 | +1,0 % | 200,2 → 111,7 | 759,7 → 3397 |
| Linux x64 · FFT complexe · Rust | 19,52 → 19,49 | 32,81 → 34,07 | +2,8 % | 40,23 → 46,15 | 81,22 → 119,6 |
| Linux x64 · FFT complexe · hors Rust | 22,83 → 21,64 | 41,35 → 36,94 | −3,8 % | 165,1 → 64,67 | 725,1 → 3380 |
| Linux x64 · Lecture complexe · aller-retour | 49,36 → 48,19 | 84,91 → 85,57 | −1,0 % | 106,4 → 102,8 | 3421 → 365,8 |
| Linux ARM64 · FFT complexe · aller-retour | 93,21 → 94,14 | 112,3 → 112,9 | +0,5 % | 139,6 → 135,7 | 406,9 → 1242 |
| Linux ARM64 · FFT complexe · Rust | 38,2 → 38,38 | 46,06 → 46,39 | +0,7 % | 54,66 → 55,92 | 67,82 → 86,93 |
| Linux ARM64 · FFT complexe · hors Rust | 52,8 → 53,45 | 69,42 → 67,81 | −0,4 % | 89,31 → 90,56 | 368,2 → 1188 |
| Linux ARM64 · Lecture complexe · aller-retour | 72,21 → 72,79 | 106,7 → 103,1 | −1,6 % | 180 → 177,9 | 4020 → 2639 |
| macOS Intel · FFT complexe · aller-retour | 229,9 → 232,9 | 456 → 452,3 | +0,7 % | 1503 → 1957 | 1,515e+04 → 3,821e+04 |
| macOS Intel · FFT complexe · Rust | 73,5 → 74,17 | 142 → 138,4 | −2,5 % | 205 → 181,7 | 5677 → 1,113e+04 |
| macOS Intel · FFT complexe · hors Rust | 152,2 → 157,4 | 349,8 → 353,8 | +1,1 % | 970,1 → 806,6 | 1,502e+04 → 3,814e+04 |
| macOS Intel · Lecture complexe · aller-retour | 309,9 → 311,5 | 591,3 → 639 | +4,4 % | 3218 → 5996 | 5,332e+04 → 7,54e+04 |
| macOS Apple Silicon · FFT complexe · aller-retour | 59,1 → 59,71 | 142,2 → 142 | +4,8 % | 211,6 → 211,9 | 1,1e+04 → 4966 |
| macOS Apple Silicon · FFT complexe · Rust | 32 → 32,12 | 69,01 → 72,3 | +3,0 % | 110 → 119,3 | 983,5 → 1557 |
| macOS Apple Silicon · FFT complexe · hors Rust | 25,06 → 27 | 83,75 → 74,64 | −2,1 % | 132,9 → 116,5 | 1,097e+04 → 4897 |
| macOS Apple Silicon · Lecture complexe · aller-retour | 54,71 → 56,21 | 134,5 → 141,2 | +0,4 % | 208,8 → 206,1 | 4469 → 1734 |

La comparaison suivante utilise la même version 0.62 pour la sortie ligne puis le flux binaire.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · FFT complexe · aller-retour | 88,05 → 82,75 | 149,2 → 138,7 | −0,7 % | 172,4 → 183,4 | 487,8 → 387,3 |
| Windows x64 · Lecture complexe · aller-retour | 122,4 → 123,1 | 189 → 188,4 | −0,4 % | 247,3 → 258,3 | 665,7 → 640,3 |
| Linux x64 · FFT complexe · aller-retour | 41,97 → 41,26 | 55,68 → 54,11 | −1,2 % | 76,97 → 157,6 | 2515 → 1717 |
| Linux x64 · Lecture complexe · aller-retour | 50,2 → 42,66 | 79,4 → 78,44 | −4,4 % | 89,65 → 97,48 | 501 → 732,1 |
| Linux ARM64 · FFT complexe · aller-retour | 85,74 → 86,98 | 100,4 → 101,5 | +0,7 % | 115,5 → 121,8 | 930,3 → 1061 |
| Linux ARM64 · Lecture complexe · aller-retour | 63,74 → 63,81 | 81,93 → 83,17 | −0,4 % | 95,96 → 103,3 | 590,1 → 402,3 |
| macOS Intel · FFT complexe · aller-retour | 223,2 → 221,3 | 374,4 → 368,3 | +2,5 % | 588,2 → 763,3 | 9561 → 1,141e+04 |
| macOS Intel · Lecture complexe · aller-retour | 296,8 → 286 | 521,9 → 518,6 | −0,6 % | 974,4 → 962,9 | 4,425e+04 → 1,196e+05 |
| macOS Apple Silicon · FFT complexe · aller-retour | 55,94 → 56,56 | 168,4 → 164,2 | −0,3 % | 224,5 → 213,9 | 1742 → 631 |
| macOS Apple Silicon · Lecture complexe · aller-retour | 61,79 → 55,81 | 132,9 → 131,4 | −4,0 % | 204,7 → 211,7 | 2030 → 6202 |

### Mémoire et démarrage à froid

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,66 → 45,69 | 78,05 → 78,41 | 50,89 → 51,15 |
| Windows x64 | 46,09 → 46 | 60,13 → 59,94 | 47,1 → 47,11 |

## Depuis la 0.55

Les VSIX portable et Windows x64 ont été rejoués localement sur la même machine. Les quatre autres éditions sont comparées directement à la 0.61. Le [point de départ](performances-055.md) reste consultable.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 289,5 → 55 | 606,2 → 264,2 | −62,5 % | 1387 → 1483 | 7717 → 5612 |
| WebAssembly SIMD · Puissance matricielle | 234,5 → 97,5 | 3057 → 2414 | −21,0 % | 6408 → 4515 | 1,217e+04 → 1,813e+04 |
| WebAssembly SIMD · SVD fixe | 78 → 45 | 273 → 133 | −41,2 % | 641,3 → 440,1 | 1,849e+04 → 2,079e+04 |
| WebAssembly SIMD · Produit à trois bandes variables | 397 → 352 | 989,6 → 962,5 | −11,9 % | 2231 → 2292 | 4723 → 1,133e+04 |
| WebAssembly SIMD · FFT complexe 997 | 220,5 → 210 | 440 → 439 | −0,2 % | 1075 → 1128 | 1,418e+04 → 5717 |
| WebAssembly SIMD · Trois colonnes variables à droite | 327 → 261 | 515 → 452 | −12,2 % | 784,4 → 843,1 | 5272 → 8163 |
| Windows x64 · Produit 256 × 256 | 252,5 → 41 | 470 → 130 | −72,3 % | 648 → 203,1 | 3452 → 2274 |
| Windows x64 · Puissance matricielle | 189,5 → 47 | 368 → 125 | −66,0 % | 539,7 → 343 | 4816 → 7653 |
| Windows x64 · SVD fixe | 165 → 51 | 575,1 → 269,8 | −53,1 % | 1801 → 1979 | 4573 → 4445 |
| Windows x64 · Produit à trois bandes variables | 770 → 715 | 1698 → 1732 | +2,0 % | 3385 → 3160 | 6850 → 8104 |
| Windows x64 · FFT complexe 997 | 320 → 276 | 711,2 → 655,9 | −7,7 % | 2423 → 2231 | 8105 → 1,03e+04 |
| Windows x64 · Trois colonnes variables à droite | 759 → 516 | 1102 → 768 | −24,4 % | 1938 → 1407 | 7240 → 4762 |

Depuis la 0.55, les [0.56](version-056.md) et [0.57](version-057.md) ont travaillé les produits et les FFT. Les [0.58](version-058.md), [0.59](version-059.md) et [0.60](version-060.md) ont étendu le calcul, les figures, les formats et les modèles autonomes. La [0.61](version-061.md) a ajouté les projets à classes valeur, les mesures liées et les modèles instrumentés à deux masses. La [0.62](version-062.md) introduit notamment les références partagées, les produits par pages et les graphes thermiques ramifiés.

## Intégrité

Les archives de build sont contrôlées par leur SHA-256 GitHub. Les empreintes des six VSIX sont également vérifiées contre le journal de construction. Les six moteurs utilisés par les trois campagnes sont comparés aux fichiers extraits des deux versions. Le [rapport brut](benchmark-062.json) réunit 4 919 séries comparatives et 4 591 384 observations en comptant les variantes et sous-mesures. Ces observations ne sont pas indépendantes.

| VSIX | SHA-256 |
|---|---:|
| matlab-free-vscode-0.62.0.vsix | 57c883fb4c0b5301e8bc407151c5fc4d85e7a74dbd3f5731c8e95df9515d9d38 |
| matlab-free-vscode-darwin-arm64-0.62.0.vsix | 6182d90445c8b06cc1f89f2f7a22ed2255af8d2ebf2b2f4979b7da30146c2f15 |
| matlab-free-vscode-darwin-x64-0.62.0.vsix | 2a3d01692fcdb85d52df8a0dd581955392a20639cf51ed53582adc7b13a77d32 |
| matlab-free-vscode-linux-arm64-0.62.0.vsix | 60c9e40e78d6de55bc82d0cb0b681a7cf1989c28a3f2f5d98215865017a66e74 |
| matlab-free-vscode-linux-x64-0.62.0.vsix | 588407f8d28ed5eee3d01176dd588777009c342252feaedff3e86bd69cd3f5a7 |
| matlab-free-vscode-win32-x64-0.62.0.vsix | a7e056e90433a1b0061e762da3254e4a921a478635bacf4fe4b8422ef3e1abfb |

## Six priorités proposées pour la 0.63

1. Rejouer les FFT 997 et 4 096 dans le processus Rust et avec plusieurs clients Node. Mesurer les allocations et les pauses sur le banc court, en conservant toutes les mesures. Comparer les deux binaires ARM sur le même Mac.
2. Recalibrer le passage entre trace, balayage et recalcul complet pour les mises à jour des deux opérandes. Cibler Apple Silicon et les écritures de blocs WASM, puis vérifier les six éditions.
3. Préserver une session native au-delà de 1 024 écritures à l’aide d’un état restaurable qui conserve les alias. Mesurer la transition exacte et les rafraîchissements après reprise. Isoler les hausses du rendu 2D et des surfaces, puis vérifier les annonces avec NVDA.
4. Étendre les tableaux d’objets, les listes d’arguments, les règles d’accès et l’héritage des classes handle. Vérifier les échecs transactionnels dans des projets à plusieurs fichiers.
5. Commencer par les sept signatures refusées, les types logiques et les plages complexes. Construire des jeux de référence typés par produit, avec arguments optionnels, cas invalides, tableaux vides et diffusion multidimensionnelle.
6. Généraliser le graphe physique à plusieurs sources et composants dissipatifs. Qualifier les unités, les boucles, les conditions initiales et la conservation d’énergie avec des SLX de référence plus grands. Étendre les filtres à d’autres structures et fréquences d’échantillonnage.
