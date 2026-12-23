# MATLAB Free 0.63.0 · Résultats et vérifications

[Révision testée](https://github.com/MariusYvard/matlab-free-vscode/commit/35bc688f1cddada1a604f39bf029cadb899ea303) · [Base 0.62](https://github.com/MariusYvard/matlab-free-vscode/commit/bae3ee5b37399d9cb79f53faddd4eb4983c07dfd) · [Rapport interactif](performances-063.html) · [Données brutes](benchmark-063.json)

[Compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51355515536) · [MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51355515321) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51364546819) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51364564611) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51364586074) · [Contre-compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51355513626) · [Architecture](architecture-063.md) · [Comparatif](comparatif-063.md) · [Guide](version-063.md)

Les six paquets sont issus du build sur main. Le paquet Apple Silicon a été compilé et exécuté sur ARM. La contre-compilation sur Intel est réservée au diagnostic. La livraison reste hors Marketplace.

| Famille | P50 en baisse | P95 en baisse | P99 en baisse | Maximum en baisse |
|---|---:|---:|---:|---:|
| Worker, 6 cas par édition | 18/36 | 25/36 | 23/36 | 22/36 |
| Matrices et FFT, 60 cas par édition | 187/360 | 168/360 | 196/360 | 184/360 |
| Worker instrumenté, 6 cas par édition | 31/36 | 27/36 | 23/36 | 28/36 |

La commande de FFT variable à 997 points réduit son P95 sur les six éditions. Après 1 320 commandes, les trois sessions Windows de la 0.63 restent natives. En calcul direct, moins de la moitié des cas améliorent leur P95. Les régressions les plus nettes concernent certaines dimensions matricielles, les FFT réelles non binaires et le coût de l'affichage sous Windows. Les gains sont propres aux scénarios mesurés.

## Comparer les six éditions

Les fractions comptent les cas plus rapides par rapport à la 0.62. Pour chaque cas, on calcule le quantile de chaque série puis le rapport B/A sur la même machine. Le signe retenu est celui de la médiane des trois variations. Les colonnes de durée présentent les médianes de chaque version séparément. Leurs rapports peuvent donc différer des variations affichées. Les maxima conservent les observations extrêmes. Aucune pause mémoire n’a été retirée. Les quantiles sont interpolés sur le rang (n − 1) × p. Une petite variation du même signe trois fois ne démontre pas à elle seule un gain reproductible.

| Édition | Worker P50 | P95 | P99 | Profil P95 | Direct P50 | P95 | FFT P95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 2/6 | 5/6 | 3/6 | 5/6 | 50/60 | 42/60 | 5/16 |
| Windows x64 | 3/6 | 3/6 | 3/6 | 4/6 | 23/60 | 31/60 | 10/16 |
| Linux x64 | 2/6 | 3/6 | 4/6 | 6/6 | 25/60 | 23/60 | 4/16 |
| Linux ARM64 | 4/6 | 6/6 | 6/6 | 4/6 | 26/60 | 18/60 | 2/16 |
| macOS Intel | 3/6 | 5/6 | 5/6 | 5/6 | 34/60 | 30/60 | 10/16 |
| macOS Apple Silicon | 4/6 | 3/6 | 2/6 | 3/6 | 29/60 | 24/60 | 5/16 |

### Workers avec 1 000 mesures par version et par campagne

| Édition | P50 | P90 | P95 | P99 | Max | P95 en hausse 3 fois | P95 en baisse 3 fois |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 2/6 | 4/6 | 5/6 | 3/6 | 3/6 | 1 | 3 |
| Windows x64 | 3/6 | 4/6 | 3/6 | 3/6 | 2/6 | 1 | 1 |
| Linux x64 | 2/6 | 3/6 | 3/6 | 4/6 | 5/6 | 1 | 1 |
| Linux ARM64 | 4/6 | 3/6 | 6/6 | 6/6 | 4/6 | 0 | 2 |
| macOS Intel | 3/6 | 6/6 | 5/6 | 5/6 | 5/6 | 0 | 2 |
| macOS Apple Silicon | 4/6 | 4/6 | 3/6 | 2/6 | 3/6 | 1 | 1 |

### Produits et FFT directs avec 120 mesures par version et par campagne

| Édition | P50 | P90 | P95 | P99 | Max | P95 en hausse 3 fois | P95 en baisse 3 fois |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 50/60 | 43/60 | 42/60 | 44/60 | 39/60 | 4 | 23 |
| Windows x64 | 23/60 | 30/60 | 31/60 | 34/60 | 26/60 | 13 | 7 |
| Linux x64 | 25/60 | 23/60 | 23/60 | 29/60 | 28/60 | 12 | 5 |
| Linux ARM64 | 26/60 | 30/60 | 18/60 | 28/60 | 35/60 | 9 | 3 |
| macOS Intel | 34/60 | 35/60 | 30/60 | 31/60 | 30/60 | 8 | 9 |
| macOS Apple Silicon | 29/60 | 24/60 | 24/60 | 30/60 | 26/60 | 13 | 7 |

### Détail des P95

Les trois premières colonnes concernent le worker, les trois suivantes les noyaux directs. La simulation variable est mesurée par le banc historique Windows.

| Édition | 3 lignes | 3 colonnes | FFT 997 | A et B | Axe 2 | FFT complexe 4 096 | Simulation variable |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | −8,6 % | −5,9 % | −0,4 % | −11,1 % | −2,3 % | +11,8 % | −16,6 % |
| Windows x64 | −0,7 % | +2,2 % | −1,6 % | +2,5 % | +2,4 % | +4,0 % | −4,1 % |
| Linux x64 | +1,5 % | −6,3 % | −2,2 % | −0,8 % | +6,3 % | +2,7 % | — |
| Linux ARM64 | −2,1 % | −3,9 % | −4,1 % | +7,4 % | +0,4 % | −5,5 % | — |
| macOS Intel | −2,3 % | −3,1 % | −4,1 % | −13,4 % | +3,6 % | +1,2 % | — |
| macOS Apple Silicon | −8,8 % | −1,6 % | −3,7 % | +8,9 % | −1,1 % | −6,5 % | — |

### Régressions corrigées ou encore ouvertes

- **Produits.** Sur les deux opérandes modifiés, le P95 baisse de 11,1 % en WASM, de 13,4 % sur Mac Intel et de 0,8 % sur Linux x64. Il augmente de 2,5 % sous Windows, de 7,4 % sur Linux ARM64 et de 8,9 % sur Mac ARM. Sur ce dernier, les trois hausses sont de 8,5 %, 25,5 % et 8,9 %. Le nouveau choix des lignes à recalculer reste à isoler dans un essai à stratégie imposée.
- **Dimensions sensibles.** Linux x64 augmente de 83,7 % au P95 sur 384 × 64 × 32, avec des hausses de 83,7 %, 84,9 % et 1,1 % malgré une médiane à +2,0 %. Le même cas baisse de 8,4 % sur Apple Silicon. Sur ce Mac, le produit 32 × 32 × 32 augmente de 27,6 % au P95. Ces résultats ne justifient pas un seuil unique pour toutes les machines.
- **FFT.** Sur Linux x64, les 4 096 valeurs complexes donnent +2,7 % dans la série complète de 120 appels, −53,6 % sur 120 paires isolées et −0,9 % sur 1 200 paires isolées à ordre tournant. La hausse de 64,6 % du banc court en 0.62 ne se reproduit pas avec la même ampleur. Le cas réel 1 025 reste en hausse sur les trois passages sur Linux x64 et Mac ARM. Les mesures de pauses Node, d'allocations et de temps interne permettent de séparer les observations. Elles n'identifient pas une cause unique.
- **Bascule native.** La limite du journal expliquait le passage à WASM en 0.62. Un état canonique borné permet de rester en natif sur le scénario testé. Les historiques d'objets non représentables restent dépendants du rejeu.
- **Cadences.** Un calcul de l'instant par multiplication du pas lent pouvait différer d'une unité de dernier rang du compteur de base. La remise à zéro à 1,20 s apparaissait à 1,25 s. Elle tombe désormais sur le bon échantillon et les anciennes références de filtres passent.
- **Compilateurs Apple.** Les deux binaires ARM diffèrent par leur empreinte. À 997 points, 1 793 809 composantes diffèrent dans chaque campagne, amorçages compris, avec un maximum de 1,14 × 10⁻¹². À 4 096 points, les réponses sont identiques bit à bit. Cela ne change pas les contrôles stricts entre versions sur une même cible.

### Les dix évolutions de P95 les moins favorables dans chaque famille

Les temps worker sont en microsecondes. Les temps directs sont en millisecondes.

| Cible | Cas | P95 A → B | Écart | Passages en hausse |
|---|---:|---:|---:|---:|
| WebAssembly SIMD | Produit 256 × 256 | 69 → 73 | 5,797 % | 3/3 |
| macOS Apple Silicon | SVD fixe | 50,05 → 55 | 4,348 % | 3/3 |
| Windows x64 | Puissance matricielle | 68 → 66 | 2,632 % | 2/3 |
| Linux x64 | Produit 256 × 256 | 45 → 46 | 2,222 % | 2/3 |
| Windows x64 | Trois colonnes variables à droite | 450 → 460 | 2,211 % | 3/3 |
| Windows x64 | SVD fixe | 78 → 81 | 1,989 % | 2/3 |
| macOS Apple Silicon | Puissance matricielle | 68 → 69,05 | 1,544 % | 2/3 |
| Linux x64 | Produit à trois bandes variables | 331 → 336 | 1,495 % | 3/3 |
| macOS Intel | Produit 256 × 256 | 296 → 297 | 0,3209 % | 2/3 |
| macOS Apple Silicon | Produit 256 × 256 | 43,05 → 43 | 0,125 % | 2/3 |

| Cible | Cas | P95 A → B | Écart | Passages en hausse |
|---|---:|---:|---:|---:|
| Linux x64 | shape-384x64x32 | 0,104 → 0,1409 | 83,73 % | 3/3 |
| macOS Apple Silicon | shape-32x32x32 | 0,08055 → 0,1027 | 27,55 % | 3/3 |
| Linux ARM64 | shape-384x64x32 | 0,15 → 0,1709 | 25,05 % | 2/3 |
| macOS Apple Silicon | fft-1025-real | 0,09683 → 0,1302 | 24,76 % | 3/3 |
| Linux ARM64 | shape-64x64x64 | 0,1029 → 0,1493 | 23,07 % | 3/3 |
| macOS Apple Silicon | fft-2048-real | 0,06007 → 0,08615 | 21,57 % | 2/3 |
| Linux x64 | fft-1025-real | 0,04724 → 0,05708 | 20,83 % | 3/3 |
| Linux x64 | fft-315-real | 0,04013 → 0,04811 | 19,08 % | 3/3 |
| Windows x64 | seed-56 | 0,2259 → 0,2114 | 18,15 % | 2/3 |
| WebAssembly SIMD | fft-315-real | 0,03243 → 0,04302 | 16,56 % | 2/3 |

## Validation scientifique

Les contrôles locaux comptent 460 tests Rust réussis, avec le profil de durée joué séparément, et 213 tests JavaScript portables. Les trois contrôles de secours natif passent séparément. Formatage, Clippy, TypeScript et ESLint passent. Dans VS Code, les paquets Windows et portable ouvrent le navigateur MAT et exécutent le projet de classes. La vérification du clavier et des noms accessibles sous Chromium ne couvre pas la restitution vocale par NVDA.

Les trois modes (WASM, natif Windows et automatique) reproduisent chacun les 412 sorties historiques et leurs 95 978 éléments. Voir les [contrôles par sortie](signatures-063.md) et les [limites de l’inventaire](couverture-063.md). Les 35 sorties de bibliothèque respectent leurs formes et types sur 138 éléments avec un écart absolu maximal de 1,78 × 10⁻¹⁵. Le projet de classes donne 33 valeurs exactes. Les filtres à 20 et 50 Hz donnent 603 valeurs et le réseau Simscape à seize voies reproduit 17 017 valeurs, temps compris, et 6 000 valeurs de bilan. Sur ce réseau le résidu énergétique maximal est de 3,28 × 10⁻⁸ J. Ces contrôles s’ajoutent aux modèles et fonctions des versions précédentes.

## Face à MATLAB R2025b

Nombre de scénarios plus rapides que MATLAB sur seize, par moteur et par quantile. Chaque paire partage l’hôte Linux x64 de sa campagne. Les hôtes diffèrent entre versions, un Xeon 6973P-C en 0.62 et un AMD EPYC 9V74 en 0.63. Les résultats relatifs à MATLAB restent propres à chaque hôte. Les trois autres campagnes comparent directement les deux versions sans faire intervenir MATLAB.

| Moteur | 0.62 P50 | P95 | P99 | 0.63 P50 | P95 | P99 |
|---|---:|---:|---:|---:|---:|---:|
| Rust seul | 16/16 | 16/16 | 16/16 | 16/16 | 16/16 | 16/16 |
| Worker natif | 13/16 | 13/16 | 11/16 | 15/16 | 13/16 | 10/16 |
| Automatique | 14/16 | 13/16 | 10/16 | 15/16 | 13/16 | 11/16 |
| Worker WASM | 14/16 | 7/16 | 5/16 | 14/16 | 7/16 | 6/16 |

<details>
<summary>Temps en millisecondes des seize scénarios, MATLAB puis MATLAB Free 0.63</summary>

| MATLAB → extension en ms | P50 | P95 | P99 | Maxima |
|---|---:|---:|---:|---:|
| Rust seul · Produit 128 × 128 | 0,513 → 0,0234 | 0,5435 → 0,02436 | 0,5748 → 0,03273 | 0,588 → 0,03628 |
| Rust seul · Produit 256 × 256 | 2,367 → 0,08153 | 2,399 → 0,0868 | 2,422 → 0,09563 | 2,427 → 0,09783 |
| Rust seul · Puissance matricielle | 0,144 → 0,008102 | 0,158 → 0,008278 | 0,1649 → 0,008289 | 0,167 → 0,008292 |
| Rust seul · FFT fixe | 0,241 → 0,05259 | 0,2525 → 0,05372 | 0,2806 → 0,05913 | 0,292 → 0,0614 |
| Rust seul · Filtrage | 0,526 → 0,1412 | 0,54 → 0,1499 | 0,5583 → 0,1507 | 0,564 → 0,151 |
| Rust seul · SVD fixe | 0,123 → 0,003855 | 0,1395 → 0,004076 | 0,1751 → 0,004107 | 0,188 → 0,004116 |
| Rust seul · Réponse indicielle | 1,371 → 0,05929 | 1,528 → 0,06301 | 1,886 → 0,06693 | 2,031 → 0,06732 |
| Rust seul · Boucle de rétroaction MDL | 64,31 → 0,02257 | 66,92 → 0,02309 | 68,1 → 0,03025 | 68,56 → 0,0333 |
| Rust seul · Produit variable | 0,927 → 0,0504 | 0,9495 → 0,05419 | 0,9531 → 0,0581 | 0,954 → 0,05898 |
| Rust seul · FFT à une fréquence variable | 0,658 → 0,08296 | 0,6755 → 0,09142 | 0,6781 → 0,09654 | 0,679 → 0,09865 |
| Rust seul · Système linéaire | 0,457 → 0,0145 | 0,4955 → 0,0148 | 0,5086 → 0,02232 | 0,514 → 0,02551 |
| Rust seul · Produits vectoriels | 0,062 → 0,01145 | 0,077 → 0,01165 | 0,1021 → 0,0117 | 0,112 → 0,01172 |
| Rust seul · FFT à deux fréquences variables | 0,681 → 0,09631 | 0,7095 → 0,1061 | 0,723 → 0,1076 | 0,726 → 0,1078 |
| Rust seul · FFT complexe 997 | 0,466 → 0,02794 | 0,4945 → 0,02842 | 0,4987 → 0,02911 | 0,499 → 0,02939 |
| Rust seul · SVD variable | 0,47 → 0,09356 | 0,4975 → 0,1021 | 0,5114 → 0,111 | 0,515 → 0,1136 |
| Rust seul · SVD et rang | 0,633 → 0,09263 | 0,6575 → 0,0991 | 0,6696 → 0,1035 | 0,672 → 0,1051 |
| Worker natif · Produit 128 × 128 | 0,513 → 0,03762 | 0,5435 → 0,0639 | 0,5748 → 0,07946 | 0,588 → 0,08587 |
| Worker natif · Produit 256 × 256 | 2,367 → 0,03058 | 2,399 → 0,04524 | 2,422 → 0,04776 | 2,427 → 0,04854 |
| Worker natif · Puissance matricielle | 0,144 → 0,0395 | 0,158 → 0,05695 | 0,1649 → 0,05965 | 0,167 → 0,06059 |
| Worker natif · FFT fixe | 0,241 → 0,1822 | 0,2525 → 0,3147 | 0,2806 → 0,6219 | 0,292 → 0,7535 |
| Worker natif · Filtrage | 0,526 → 0,4179 | 0,54 → 0,5803 | 0,5583 → 0,7094 | 0,564 → 0,7602 |
| Worker natif · SVD fixe | 0,123 → 0,03562 | 0,1395 → 0,07018 | 0,1751 → 0,1181 | 0,188 → 0,1386 |
| Worker natif · Réponse indicielle | 1,371 → 0,1558 | 1,528 → 0,2747 | 1,886 → 0,3029 | 2,031 → 0,3144 |
| Worker natif · Boucle de rétroaction MDL | 64,31 → 0,1738 | 66,92 → 0,2955 | 68,1 → 0,5483 | 68,56 → 0,6458 |
| Worker natif · Produit variable | 0,927 → 0,1733 | 0,9495 → 0,2855 | 0,9531 → 0,6138 | 0,954 → 0,7538 |
| Worker natif · FFT à une fréquence variable | 0,658 → 0,1931 | 0,6755 → 0,348 | 0,6781 → 0,545 | 0,679 → 0,6131 |
| Worker natif · Système linéaire | 0,457 → 0,1351 | 0,4955 → 0,2845 | 0,5086 → 0,5217 | 0,514 → 0,6122 |
| Worker natif · Produits vectoriels | 0,062 → 0,1805 | 0,077 → 0,3013 | 0,1021 → 0,5552 | 0,112 → 0,6539 |
| Worker natif · FFT à deux fréquences variables | 0,681 → 0,202 | 0,7095 → 0,3309 | 0,723 → 0,5251 | 0,726 → 0,6046 |
| Worker natif · FFT complexe 997 | 0,466 → 0,1323 | 0,4945 → 0,2696 | 0,4987 → 0,527 | 0,499 → 0,6328 |
| Worker natif · SVD variable | 0,47 → 0,2579 | 0,4975 → 0,366 | 0,5114 → 0,6092 | 0,515 → 0,7113 |
| Worker natif · SVD et rang | 0,633 → 0,2664 | 0,6575 → 0,3461 | 0,6696 → 0,5916 | 0,672 → 0,6939 |
| Automatique · Produit 128 × 128 | 0,513 → 0,04597 | 0,5435 → 0,07012 | 0,5748 → 0,08241 | 0,588 → 0,0862 |
| Automatique · Produit 256 × 256 | 2,367 → 0,03751 | 2,399 → 0,05428 | 2,422 → 0,05615 | 2,427 → 0,05631 |
| Automatique · Puissance matricielle | 0,144 → 0,04305 | 0,158 → 0,05932 | 0,1649 → 0,06685 | 0,167 → 0,06988 |
| Automatique · FFT fixe | 0,241 → 0,2033 | 0,2525 → 0,3269 | 0,2806 → 0,5883 | 0,292 → 0,7001 |
| Automatique · Filtrage | 0,526 → 0,4122 | 0,54 → 0,5749 | 0,5583 → 0,6972 | 0,564 → 0,7494 |
| Automatique · SVD fixe | 0,123 → 0,03904 | 0,1395 → 0,07674 | 0,1751 → 0,08802 | 0,188 → 0,08827 |
| Automatique · Réponse indicielle | 1,371 → 0,1599 | 1,528 → 0,2958 | 1,886 → 0,5362 | 2,031 → 0,6349 |
| Automatique · Boucle de rétroaction MDL | 64,31 → 0,1956 | 66,92 → 0,3087 | 68,1 → 0,3548 | 68,56 → 0,3732 |
| Automatique · Produit variable | 0,927 → 0,1747 | 0,9495 → 0,2929 | 0,9531 → 0,5306 | 0,954 → 0,6314 |
| Automatique · FFT à une fréquence variable | 0,658 → 0,2114 | 0,6755 → 0,3741 | 0,6781 → 0,5511 | 0,679 → 0,6236 |
| Automatique · Système linéaire | 0,457 → 0,1169 | 0,4955 → 0,2927 | 0,5086 → 0,5042 | 0,514 → 0,594 |
| Automatique · Produits vectoriels | 0,062 → 0,1537 | 0,077 → 0,3277 | 0,1021 → 2,05 | 0,112 → 2,771 |
| Automatique · FFT à deux fréquences variables | 0,681 → 0,2227 | 0,7095 → 0,3321 | 0,723 → 0,5135 | 0,726 → 0,5908 |
| Automatique · FFT complexe 997 | 0,466 → 0,1367 | 0,4945 → 0,2563 | 0,4987 → 0,5577 | 0,499 → 0,685 |
| Automatique · SVD variable | 0,47 → 0,2188 | 0,4975 → 0,3436 | 0,5114 → 0,6241 | 0,515 → 0,7432 |
| Automatique · SVD et rang | 0,633 → 0,2135 | 0,6575 → 0,3509 | 0,6696 → 0,5428 | 0,672 → 0,6226 |
| Worker WASM · Produit 128 × 128 | 0,513 → 0,0451 | 0,5435 → 0,06435 | 0,5748 → 0,06826 | 0,588 → 0,06909 |
| Worker WASM · Produit 256 × 256 | 2,367 → 0,03467 | 2,399 → 0,06171 | 2,422 → 0,07397 | 2,427 → 0,07798 |
| Worker WASM · Puissance matricielle | 0,144 → 0,04128 | 0,158 → 0,05298 | 0,1649 → 0,07502 | 0,167 → 0,08443 |
| Worker WASM · FFT fixe | 0,241 → 0,3103 | 0,2525 → 0,5304 | 0,2806 → 0,599 | 0,292 → 0,6086 |
| Worker WASM · Filtrage | 0,526 → 0,2936 | 0,54 → 0,5845 | 0,5583 → 0,6347 | 0,564 → 0,6531 |
| Worker WASM · SVD fixe | 0,123 → 0,03197 | 0,1395 → 0,05642 | 0,1751 → 0,07185 | 0,188 → 0,07582 |
| Worker WASM · Réponse indicielle | 1,371 → 0,1462 | 1,528 → 0,3869 | 1,886 → 0,6068 | 2,031 → 0,6259 |
| Worker WASM · Boucle de rétroaction MDL | 64,31 → 0,0929 | 66,92 → 0,2041 | 68,1 → 0,3162 | 68,56 → 0,3561 |
| Worker WASM · Produit variable | 0,927 → 0,2326 | 0,9495 → 0,941 | 0,9531 → 2,092 | 0,954 → 2,564 |
| Worker WASM · FFT à une fréquence variable | 0,658 → 0,314 | 0,6755 → 0,8607 | 0,6781 → 2,497 | 0,679 → 3,111 |
| Worker WASM · Système linéaire | 0,457 → 0,1508 | 0,4955 → 1,042 | 0,5086 → 2,14 | 0,514 → 2,595 |
| Worker WASM · Produits vectoriels | 0,062 → 0,1565 | 0,077 → 0,9998 | 0,1021 → 1,869 | 0,112 → 2,242 |
| Worker WASM · FFT à deux fréquences variables | 0,681 → 0,3195 | 0,7095 → 0,9349 | 0,723 → 1,439 | 0,726 → 1,608 |
| Worker WASM · FFT complexe 997 | 0,466 → 0,2001 | 0,4945 → 1,093 | 0,4987 → 2,25 | 0,499 → 2,704 |
| Worker WASM · SVD variable | 0,47 → 0,3661 | 0,4975 → 0,5829 | 0,5114 → 0,7592 | 0,515 → 0,8073 |
| Worker WASM · SVD et rang | 0,633 → 0,3868 | 0,6575 → 0,872 | 0,6696 → 2,226 | 0,672 → 2,727 |

</details>

## VS Code installé sous Windows

Les commandes sont exécutées 1 020 fois par scénario avec 20 amorçages écartés. Le deuxième scénario affiche une valeur qui est vérifiée. Le test du panneau mesure 165 lots de huit commandes dont les cinq premiers lots servent d’amorçage. La capture par observateur du DOM repère la sortie attendue puis attend deux rappels de rafraîchissement. Ces rappels ne datent pas l’émission effective des pixels par le moniteur. Le tableau des lots retient les lots 6 à 125. Les 40 autres apparaissent séparément ci-dessous. Les trois campagnes locales utilisent des profils neufs et alternent l’ordre des versions.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit sans affichage | 0,3337 → 0,3981 | 0,8063 → 1,372 | +20,5 % | 3,087 → 2,668 | 29,75 → 35,25 |
| WebAssembly SIMD · Produit avec disp | 0,2857 → 0,3267 | 0,6956 → 0,679 | −1,0 % | 1,88 → 0,9967 | 11,4 → 9,152 |
| Windows x64 · Produit sans affichage | 0,33 → 0,3383 | 0,7676 → 0,8257 | +30,3 % | 1,514 → 4,266 | 8,418 → 30,48 |
| Windows x64 · Produit avec disp | 0,2599 → 0,3218 | 0,6229 → 0,7694 | +50,6 % | 0,8738 → 1,321 | 9,339 → 24,88 |

### Contre-épreuve sur six paires supplémentaires

Les commandes isolées sont sensibles à la charge de l’éditeur. Pour tester cet effet, les deux versions sont installées successivement dans des profils temporaires. Sur chaque moteur, trois paires commencent par la 0.62 et trois par la 0.63. Les six paires sont analysées séparément des trois premières. Le protocole, les deux scripts, les vingt amorçages et les mille mesures restent identiques.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit sans affichage | 0,3322 → 0,3602 | 0,9272 → 1 | +1,8 % | 2,701 → 3,037 | 46,25 → 56,36 |
| WebAssembly SIMD · Produit avec disp | 0,3399 → 0,3382 | 1,039 → 0,9208 | −8,2 % | 3,198 → 4,948 | 16,94 → 55,72 |
| Windows x64 · Produit sans affichage | 0,3754 → 0,3639 | 1,023 → 0,9991 | +4,6 % | 4,633 → 4,131 | 22,49 → 72,51 |
| Windows x64 · Produit avec disp | 0,3388 → 0,3918 | 0,9199 → 1,135 | +22,5 % | 1,875 → 2,595 | 41,66 → 95,51 |

Sur les six paires, le P95 natif avec affichage monte cinq fois, avec une variation médiane de +22,5 %. Le produit silencieux varie de −67 % à +426 % en natif et de −32 % à +795 % en portable. Les observations extrêmes sont conservées.

Pour isoler la chaîne d’exécution, le test complémentaire sessions.cjs charge RustSession depuis les deux révisions fonctionnelles, avec les workers extraits des VSIX. Il soumet les mêmes expressions en alternance, six fois 1 020 appels par cas. Dans chaque session, les 1 020 soumissions ne provoquent qu'un envoi au worker. Les suivantes utilisent la réponse mémorisée. Les médianes de P95 de ce chemin isolé restent entre 0,65 et 1,05 µs pour les deux versions. Cette contre-épreuve écarte un recalcul matriciel systématique comme explication du coût de ces répétitions. La part exacte de la communication VS Code, du panneau de sortie et de l’ordonnancement reste à isoler.

### Rafales et panneau de sortie

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 28,18 → 27,23 | 44,86 → 44,94 | +3,4 % | 52,4 → 48,13 | 336,1 → 350,2 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 38,54 → 38,32 | 58,51 → 55,91 | −4,4 % | 67,95 → 63,23 | 347,2 → 362,9 |
| WebAssembly SIMD · Dernière commande → retour | 0,8879 → 1,12 | 2,007 → 2,348 | +17,0 % | 5,864 → 4,744 | 30,79 → 9,111 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 53,96 → 53,66 | 74,48 → 74,93 | +1,4 % | 101,2 → 83,62 | 366 → 378 |
| Windows x64 · Dernière commande → texte dans le panneau | 28,15 → 27,79 | 41,54 → 42,85 | +1,0 % | 53,31 → 52,97 | 58,87 → 339,6 |
| Windows x64 · Dernière commande → deux rafraîchissements | 39,44 → 38,54 | 54,47 → 57,46 | +0,9 % | 64,42 → 61,75 | 71,77 → 349,7 |
| Windows x64 · Dernière commande → retour | 1,119 → 1,151 | 1,79 → 1,785 | −0,4 % | 2,357 → 2,526 | 4,08 → 14,28 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 54,86 → 55,45 | 71,78 → 74,93 | −2,2 % | 81,97 → 83,3 | 151,1 → 363,9 |

### Les 40 derniers lots après 1 000 commandes

Le libellé Windows x64 désigne le paquet installé. Après 1 320 commandes, les trois sessions Windows de la 0.62 terminent en WASM à la limite du journal. Les trois de la 0.63 terminent sur le moteur natif. Le test séparé de 2 060 écritures numériques et texte relève le moteur avant et après le seuil. À la commande 1 025 la médiane des trois mesures passe de 46,47 ms à 0,896 ms. La 0.63 maintient le natif jusqu’à la fin du test. Cette économie au seuil ne prédit pas la latence de toutes les commandes.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 30,35 → 28,85 | 41,11 → 40,74 | −0,9 % | 44,16 → 55,11 | 57,05 → 337,2 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 39,25 → 40,33 | 53,46 → 57,08 | +7,3 % | 58,83 → 66,15 | 68,85 → 347,8 |
| WebAssembly SIMD · Dernière commande → retour | 0,8622 → 0,9874 | 1,384 → 1,889 | +36,5 % | 1,572 → 2,564 | 3,327 → 5,465 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 52,71 → 53,98 | 68,05 → 69,87 | +0,8 % | 78,53 → 81,87 | 84,72 → 360 |
| Windows x64 · Dernière commande → texte dans le panneau | 29,7 → 30,35 | 46,64 → 42,71 | −8,4 % | 51,39 → 45,96 | 54,91 → 50,6 |
| Windows x64 · Dernière commande → deux rafraîchissements | 40,02 → 40,64 | 59,05 → 57,65 | −2,4 % | 62,26 → 60,88 | 70,71 → 68,06 |
| Windows x64 · Dernière commande → retour | 1,02 → 0,9753 | 2,084 → 1,621 | −9,1 % | 4,724 → 2,171 | 6,057 → 2,538 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 54,29 → 55,02 | 75,5 → 74,24 | −0,5 % | 81,63 → 77,37 | 86,48 → 83,65 |

### Vues et exports

Les scénarios de rendu utilisent trois passages et 31 observations par vue après cinq amorçages. Tous utilisent Chromium sous Windows. Les deux éditions partagent le code de rendu. Le travail de l’hôte qui prépare les données est hors chronomètre. Les tests du Scope et des figures contrôlent le clavier, les unités, les axes et les exports CSV. Les contrôles d’accessibilité portent sur Chromium et le clavier, sans validation auditive avec NVDA.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Courbe · traitement synchrone | 4,4 → 4,9 | 5,8 → 6,4 | −18,3 % | 6,35 → 7,61 | 12,8 → 9 |
| WebAssembly SIMD · Courbe · deux rafraîchissements | 33,7 → 33,6 | 34,45 → 34,6 | +0,4 % | 34,86 → 34,97 | 35,1 → 35 |
| WebAssembly SIMD · Trajectoire 3D · traitement synchrone | 3,3 → 4,2 | 3,9 → 4,95 | −17,1 % | 4,7 → 5,28 | 6,8 → 5,8 |
| WebAssembly SIMD · Trajectoire 3D · deux rafraîchissements | 33,6 → 33,8 | 35,75 → 46,55 | +0,6 % | 38,74 → 49,41 | 59,8 → 66,4 |
| WebAssembly SIMD · Composition · traitement synchrone | 8,3 → 9,2 | 9,6 → 10,55 | +9,9 % | 9,7 → 10,98 | 19,4 → 12,1 |
| WebAssembly SIMD · Composition · deux rafraîchissements | 33,4 → 33,2 | 34,7 → 34,4 | −1,0 % | 34,87 → 34,95 | 50,1 → 35,1 |
| WebAssembly SIMD · Surface · traitement synchrone | 5,1 → 6 | 6,2 → 7,4 | +19,4 % | 7,25 → 7,7 | 15,3 → 8,8 |
| WebAssembly SIMD · Surface · deux rafraîchissements | 33,5 → 33,5 | 34,6 → 35 | −1,3 % | 34,95 → 38,04 | 49,8 → 40,5 |
| Windows x64 · Courbe · traitement synchrone | 4,7 → 4,7 | 6,15 → 6,25 | +3,2 % | 6,41 → 6,78 | 8,3 → 7,6 |
| Windows x64 · Courbe · deux rafraîchissements | 33,6 → 33,3 | 34,45 → 34,45 | +0,9 % | 34,88 → 34,8 | 35,1 → 35,3 |
| Windows x64 · Trajectoire 3D · traitement synchrone | 3,9 → 4 | 4,7 → 4,85 | +7,4 % | 4,94 → 5,04 | 21,1 → 5,6 |
| Windows x64 · Trajectoire 3D · deux rafraîchissements | 33,3 → 33,5 | 40,1 → 41,4 | +9,5 % | 45,1 → 43,77 | 50,8 → 50 |
| Windows x64 · Composition · traitement synchrone | 8,5 → 8,3 | 10,65 → 9,5 | −3,3 % | 10,7 → 11,02 | 11,7 → 11,7 |
| Windows x64 · Composition · deux rafraîchissements | 33,4 → 33,5 | 34,1 → 34,25 | +0,4 % | 34,24 → 34,75 | 38,1 → 35 |
| Windows x64 · Surface · traitement synchrone | 5,1 → 5,3 | 6,55 → 6,1 | −0,0 % | 7,14 → 7,04 | 7,4 → 7,4 |
| Windows x64 · Surface · deux rafraîchissements | 33,1 → 33,2 | 34,3 → 34,2 | −0,3 % | 35,17 → 34,4 | 35,7 → 34,8 |

Pour le portable, le P95 de traitement synchrone de la courbe baisse de 18,3 %, celui de la surface augmente de 19,4 %. Après deux rafraîchissements les variations respectives sont de +0,4 % et −1,3 %. Ce test mesure un renouvellement de la figure. La réutilisation de l’ordre des faces concerne les changements d’échelle et de position à orientation constante. Une nouvelle figure doit établir cet ordre.

La sonde d’export CSV sous Node a produit 100,672,826 octets. L’accroissement de la mémoire résidente observé est de 57.2 Mio. Les tests de copie et de parcours utilisent des données synthétiques. Le laboratoire hors ligne permet de comparer quatre réseaux calculés par le WASM avec les sorties Simscape enregistrées.

## Blocs et spectres

Ces mesures locales comprennent 1 000 appels par série, avec 1 020 vérifications incluant les amorçages. La comparaison des valeurs a lieu après la mesure.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Remplissage 2D | 217 → 217 | 427 → 430,3 | +0,8 % | 628,5 → 587,3 | 3518 → 2777 |
| WebAssembly SIMD · Copie avec recouvrement | 174 → 172 | 344 → 367 | +6,9 % | 464 → 473,4 | 4123 → 2516 |
| WebAssembly SIMD · Écritures par pages | 125 → 115,5 | 290 → 276,1 | −6,8 % | 375 → 451,1 | 4378 → 2212 |
| WebAssembly SIMD · fftshift 3D | 223 → 220 | 451 → 438,2 | −1,0 % | 588,2 → 604,1 | 1,003e+04 → 1,188e+04 |
| Windows x64 · Remplissage 2D | 423 → 295 | 654,1 → 643,2 | −1,7 % | 909,2 → 838,1 | 5737 → 8652 |
| Windows x64 · Copie avec recouvrement | 256 → 250 | 543,1 → 501,2 | −5,3 % | 748 → 730 | 1507 → 2955 |
| Windows x64 · Écritures par pages | 321,5 → 297 | 526 → 488 | −4,9 % | 624,1 → 619 | 2648 → 3402 |
| Windows x64 · fftshift 3D | 796,5 → 808 | 1175 → 1125 | −0,9 % | 1482 → 1538 | 3,758e+04 → 4,07e+04 |

## Détection des modifications de matrices

Le [profil Rust](../core/src/matrix/product/profile062.rs) compare les stratégies du même binaire. Chaque machine native produit 1 440 enregistrements par campagne. Les lignes et colonnes isolent la détection. Pour A seul ou A et B, la base est le balayage, remplacé par le produit intégral dans les deux lignes « Complet ». La seconde stratégie exploite la trace des écritures. Les appels JS, le transport et la préparation de session sont exclus.

| Édition | Variante | P50 plus court | P95 plus court | Δ P95 médian | Cas le moins favorable | Δ P95 |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 | Lignes | 6/6 | 6/6 | −99,7 % | 64×64×64 · 1 modif. | −98,4 % |
| Windows x64 | Colonnes | 6/6 | 6/6 | −97,8 % | 384×64×32 · 3 modif. | −97,5 % |
| Windows x64 | A seul | 4/6 | 5/6 | −37,6 % | 1024×64×32 · 1 modif. | +75,2 % |
| Windows x64 | A et B | 6/6 | 6/6 | −22,2 % | 64×64×64 · 1 modif. | −4,1 % |
| Windows x64 | Complet vs trace A et B | 6/6 | 6/6 | −63,2 % | 64×64×64 · 1 modif. | −50,4 % |
| Windows x64 | Complet vs trace A | 6/6 | 6/6 | −79,9 % | 128×128×128 · 3 modif. | −59,3 % |
| Linux x64 | Lignes | 6/6 | 6/6 | −99,7 % | 64×64×64 · 1 modif. | −98,5 % |
| Linux x64 | Colonnes | 6/6 | 6/6 | −98,1 % | 1024×64×32 · 1 modif. | −93,6 % |
| Linux x64 | A seul | 0/6 | 6/6 | −18,2 % | 128×128×128 · 3 modif. | −5,5 % |
| Linux x64 | A et B | 6/6 | 6/6 | −16,9 % | 128×128×128 · 3 modif. | −12,8 % |
| Linux x64 | Complet vs trace A et B | 6/6 | 6/6 | −60,2 % | 64×64×64 · 1 modif. | −49,0 % |
| Linux x64 | Complet vs trace A | 6/6 | 6/6 | −56,6 % | 64×64×64 · 1 modif. | −50,9 % |
| Linux ARM64 | Lignes | 6/6 | 6/6 | −99,8 % | 64×64×64 · 1 modif. | −98,7 % |
| Linux ARM64 | Colonnes | 6/6 | 6/6 | −98,1 % | 384×64×32 · 3 modif. | −97,8 % |
| Linux ARM64 | A seul | 0/6 | 6/6 | −22,2 % | 128×128×128 · 3 modif. | −5,2 % |
| Linux ARM64 | A et B | 6/6 | 6/6 | −19,3 % | 128×128×128 · 3 modif. | −13,1 % |
| Linux ARM64 | Complet vs trace A et B | 6/6 | 6/6 | −62,6 % | 64×64×64 · 1 modif. | −54,5 % |
| Linux ARM64 | Complet vs trace A | 6/6 | 6/6 | −67,3 % | 64×64×64 · 1 modif. | −56,8 % |
| macOS Intel | Lignes | 6/6 | 6/6 | −99,6 % | 64×64×64 · 1 modif. | −97,9 % |
| macOS Intel | Colonnes | 6/6 | 6/6 | −97,3 % | 384×64×32 · 3 modif. | −96,2 % |
| macOS Intel | A seul | 6/6 | 6/6 | −50,6 % | 64×64×64 · 1 modif. | −37,4 % |
| macOS Intel | A et B | 6/6 | 6/6 | −42,1 % | 384×64×32 · 1 modif. | −39,3 % |
| macOS Intel | Complet vs trace A et B | 6/6 | 6/6 | −70,0 % | 1024×64×32 · 1 modif. | −68,3 % |
| macOS Intel | Complet vs trace A | 6/6 | 6/6 | −82,1 % | 64×64×64 · 1 modif. | −79,8 % |
| macOS Apple Silicon | Lignes | 6/6 | 6/6 | −99,7 % | 64×64×64 · 1 modif. | −99,0 % |
| macOS Apple Silicon | Colonnes | 6/6 | 6/6 | −98,5 % | 384×64×32 · 3 modif. | −97,9 % |
| macOS Apple Silicon | A seul | 6/6 | 6/6 | −49,0 % | 128×128×128 · 3 modif. | −26,1 % |
| macOS Apple Silicon | A et B | 6/6 | 6/6 | −34,3 % | 128×128×128 · 3 modif. | −31,3 % |
| macOS Apple Silicon | Complet vs trace A et B | 6/6 | 6/6 | −62,3 % | 1024×64×32 · 1 modif. | −57,6 % |
| macOS Apple Silicon | Complet vs trace A | 6/6 | 6/6 | −83,3 % | 128×128×128 · 3 modif. | −80,5 % |

## FFT complexes, allocations et compilateurs

Le banc principal alterne les deux versions et inverse sa phase tous les douze tours. Trois variantes complémentaires conservent les pauses du ramasse-miettes Node. Chaque ordre totalise 3 600 chronométrages par version et par machine sur les trois campagnes. Les chevauchements mesurent la présence d’un événement pendant l’appel et ne suffisent pas à établir une causalité.

| Édition | Ordre | Chevauchements A | B | P95 en µs | Δ P95 | Δ P99 |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 | AB | 327 | 177 | 332,7 → 187,7 | −51,4 % | −51,0 % |
| Windows x64 | BA | 334 | 171 | 216,7 → 200,7 | −52,2 % | −52,4 % |
| Windows x64 | rotate | 247 | 255 | 293,1 → 305,1 | +4,1 % | −1,0 % |
| Linux x64 | AB | 324 | 167 | 242,3 → 96,08 | −62,5 % | −56,7 % |
| Linux x64 | BA | 165 | 324 | 93,62 → 240,8 | +184,8 % | +130,5 % |
| Linux x64 | rotate | 251 | 243 | 225,4 → 223,4 | −0,9 % | −3,9 % |
| Linux ARM64 | AB | 176 | 336 | 141 → 340,3 | +158,1 % | +65,8 % |
| Linux ARM64 | BA | 498 | 16 | 354,7 → 133,1 | −61,7 % | −57,9 % |
| Linux ARM64 | rotate | 256 | 260 | 317,9 → 314,7 | −1,0 % | +1,4 % |
| macOS Intel | AB | 334 | 175 | 831,7 → 391,8 | −53,3 % | −3,9 % |
| macOS Intel | BA | 176 | 333 | 367,5 → 712,6 | +129,6 % | +19,2 % |
| macOS Intel | rotate | 246 | 256 | 681 → 701,4 | +3,0 % | +4,0 % |
| macOS Apple Silicon | AB | 331 | 175 | 224,6 → 206,2 | −39,1 % | −50,8 % |
| macOS Apple Silicon | BA | 179 | 333 | 202,5 → 269,9 | +54,4 % | +90,7 % |
| macOS Apple Silicon | rotate | 251 | 256 | 241,6 → 238 | −2,6 % | −3,4 % |

### Fenêtres courtes et longues

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · 997 points · 120 appels | 89,35 → 87,5 | 177,6 → 177,6 | −12,0 % | 385,7 → 271,1 | 483 → 583 |
| Windows x64 · 997 points · 1200 appels | 63,8 → 64 | 128,1 → 136,5 | +1,0 % | 300,9 → 360,3 | 2154 → 2909 |
| Windows x64 · 4096 points · 120 appels | 150 → 158,5 | 486,8 → 416,1 | −6,6 % | 684,3 → 518,3 | 2650 → 1508 |
| Linux x64 · 997 points · 120 appels | 65,94 → 62,26 | 100,2 → 117 | −8,8 % | 247,9 → 287,6 | 739,9 → 342 |
| Linux x64 · 997 points · 1200 appels | 50,99 → 48,73 | 79,38 → 84,48 | +1,7 % | 248,9 → 243,5 | 485,5 → 1270 |
| Linux x64 · 4096 points · 120 appels | 74,98 → 74,49 | 252,9 → 146,1 | −53,6 % | 401 → 289 | 1236 → 662 |
| Linux ARM64 · 997 points · 120 appels | 113,3 → 113,1 | 164,2 → 177,8 | +8,2 % | 337,8 → 425,4 | 610 → 594,2 |
| Linux ARM64 · 997 points · 1200 appels | 91,43 → 89,04 | 133,7 → 133,3 | −2,3 % | 374 → 370,3 | 1204 → 521 |
| Linux ARM64 · 4096 points · 120 appels | 129 → 127,3 | 325,2 → 349 | +7,3 % | 432,1 → 399,2 | 1065 → 518,8 |
| macOS Intel · 997 points · 120 appels | 220,2 → 223,5 | 346,7 → 344,2 | −0,7 % | 633,3 → 640,9 | 1530 → 889,3 |
| macOS Intel · 997 points · 1200 appels | 221,4 → 221,7 | 330,7 → 354,7 | +7,3 % | 2432 → 812,8 | 4,734e+04 → 1,262e+04 |
| macOS Intel · 4096 points · 120 appels | 240,5 → 259,9 | 741,4 → 608,5 | −17,9 % | 2028 → 1483 | 5,505e+04 → 1,268e+05 |
| macOS Apple Silicon · 997 points · 120 appels | 70,92 → 70,46 | 268,2 → 201,1 | −9,9 % | 362,6 → 343,9 | 1308 → 616,7 |
| macOS Apple Silicon · 997 points · 1200 appels | 53,75 → 53,65 | 129,9 → 117,3 | +3,7 % | 260,8 → 287,5 | 3779 → 1605 |
| macOS Apple Silicon · 4096 points · 120 appels | 84,85 → 84,4 | 265,5 → 292,7 | +10,3 % | 470,3 → 576,1 | 655,7 → 681,3 |

Chaque ligne conserve toutes les observations. La présence d’une collecte Node pendant un appel n’établit pas à elle seule une cause de ralentissement. Les deux tailles courtes comportent 120 paires. La fenêtre longue de 997 points comporte 1 200 paires.

### Coût dans le processus Rust

Le banc instrumenté de la 0.63 mesure 1 200 appels après 30 amorçages dans chacun des trois modes. Les colonnes donnent les médianes de durée en µs puis les allocations et les octets demandés par la session sans et avec alias. Chaque résultat est relu hors chronomètre.

| Édition | Points | Entrée | Noyau | Session | Alias | Allocations | Avec alias | Octets | Avec alias |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Windows x64 | 997 | real | 11,9 | 19,1 | 18,6 | 67.0 | 67.0 | 23210.0 | 23274.0 |
| Windows x64 | 997 | complex | 12,3 | 18,9 | 18,3 | 67.0 | 67.0 | 23218.0 | 23282.0 |
| Windows x64 | 4096 | real | 11,1 | 21,3 | 20,1 | 73.0 | 73.0 | 73023.0 | 73087.0 |
| Windows x64 | 4096 | complex | 12,9 | 22,8 | 22,1 | 73.0 | 73.0 | 73031.0 | 73095.0 |
| Linux x64 | 997 | real | 10,92 | 14,32 | 14,5 | 67.0 | 67.0 | 23210.0 | 23274.0 |
| Linux x64 | 997 | complex | 10,75 | 14,38 | 14,53 | 67.0 | 67.0 | 23218.0 | 23282.0 |
| Linux x64 | 4096 | real | 8,979 | 14,55 | 13,94 | 73.0 | 73.0 | 73023.0 | 73087.0 |
| Linux x64 | 4096 | complex | 9,784 | 16,16 | 16,06 | 73.0 | 73.0 | 73031.0 | 73095.0 |
| Linux ARM64 | 997 | real | 31,15 | 35,74 | 35,72 | 67.0 | 67.0 | 23210.0 | 23274.0 |
| Linux ARM64 | 997 | complex | 31,23 | 35,96 | 35,79 | 67.0 | 67.0 | 23218.0 | 23282.0 |
| Linux ARM64 | 4096 | real | 19,58 | 26,11 | 25,9 | 73.0 | 73.0 | 73023.0 | 73087.0 |
| Linux ARM64 | 4096 | complex | 28,18 | 35,93 | 35,42 | 73.0 | 73.0 | 73031.0 | 73095.0 |
| macOS Intel | 997 | real | 12,49 | 22,88 | 22,55 | 67.0 | 67.0 | 23218.0 | 23282.0 |
| macOS Intel | 997 | complex | 12,43 | 22,74 | 22,25 | 67.0 | 67.0 | 23226.0 | 23290.0 |
| macOS Intel | 4096 | real | 12,98 | 26,24 | 25,62 | 73.0 | 73.0 | 73031.0 | 73095.0 |
| macOS Intel | 4096 | complex | 13,11 | 26,33 | 26,02 | 73.0 | 73.0 | 73039.0 | 73103.0 |
| macOS Apple Silicon | 997 | real | 17,38 | 20,96 | 20,75 | 67.0 | 67.0 | 23218.0 | 23282.0 |
| macOS Apple Silicon | 997 | complex | 17,83 | 21,25 | 21,21 | 67.0 | 67.0 | 23226.0 | 23290.0 |
| macOS Apple Silicon | 4096 | real | 12 | 16,04 | 15,92 | 73.0 | 73.0 | 73031.0 | 73095.0 |
| macOS Apple Silicon | 4096 | complex | 14,92 | 21,04 | 20,79 | 73.0 | 73.0 | 73039.0 | 73103.0 |

### Apple Silicon

Le même Mac exécute la compilation native A et la contre-compilation Intel B de la 0.63. Les colonnes d’écart comptent les composantes distinctes et donnent le maximum absolu sur les trois campagnes. Le paquet livré provient de la compilation native.

| Points | P50 µs | P95 µs | P99 µs | Composantes distinctes | Maximum absolu |
|---|---:|---:|---:|---:|---:|
| 997 | 62,19 → 62,17 | 238,1 → 230 | 339 → 296,3 | 5381427 | 1,137e-12 |
| 4096 | 57,96 → 57,33 | 234,1 → 226,9 | 474,8 → 477,5 | 0 | 0 |

<details>
<summary>Temps détaillés des trois ordres de passage</summary>

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · Ordre initial | 116,2 → 107,1 | 332,7 → 187,7 | −51,4 % | 432,6 → 252,6 | 745,7 → 4833 |
| Windows x64 · Ordre inversé | 113,1 → 114 | 216,7 → 200,7 | −52,2 % | 297,1 → 248,3 | 868,9 → 3612 |
| Windows x64 · Inversion tous les 12 tours | 110,8 → 110,1 | 293,1 → 305,1 | +4,1 % | 402,7 → 462,5 | 6627 → 871,7 |
| Linux x64 · Ordre initial | 63,32 → 59,79 | 242,3 → 96,08 | −62,5 % | 285,6 → 141,9 | 1082 → 980,7 |
| Linux x64 · Ordre inversé | 60,56 → 61,91 | 93,62 → 240,8 | +184,8 % | 119,5 → 273,8 | 798,6 → 724,1 |
| Linux x64 · Inversion tous les 12 tours | 58,28 → 55,02 | 225,4 → 223,4 | −0,9 % | 323,9 → 274,5 | 1820 → 892,1 |
| Linux ARM64 · Ordre initial | 106,5 → 108 | 141 → 340,3 | +158,1 % | 249,7 → 414,1 | 1680 → 577,4 |
| Linux ARM64 · Ordre inversé | 106,3 → 105,9 | 354,7 → 133,1 | −61,7 % | 421,9 → 175,1 | 1191 → 493 |
| Linux ARM64 · Inversion tous les 12 tours | 105,2 → 105,8 | 317,9 → 314,7 | −1,0 % | 398,8 → 413,7 | 1062 → 541,2 |
| macOS Intel · Ordre initial | 256,8 → 246,1 | 831,7 → 391,8 | −53,3 % | 1616 → 1552 | 2,183e+04 → 2,464e+04 |
| macOS Intel · Ordre inversé | 260,5 → 252,5 | 367,5 → 712,6 | +129,6 % | 1297 → 904,6 | 4,649e+04 → 1,291e+04 |
| macOS Intel · Inversion tous les 12 tours | 240,1 → 239,9 | 681 → 701,4 | +3,0 % | 989,8 → 1029 | 9150 → 2,414e+04 |
| macOS Apple Silicon · Ordre initial | 69,46 → 70,42 | 224,6 → 206,2 | −39,1 % | 475,2 → 272,9 | 1230 → 2754 |
| macOS Apple Silicon · Ordre inversé | 60,56 → 60,33 | 202,5 → 269,9 | +54,4 % | 290,5 → 550 | 2574 → 1447 |
| macOS Apple Silicon · Inversion tous les 12 tours | 62,19 → 62,52 | 241,6 → 238 | −2,6 % | 479,1 → 446,5 | 1465 → 1075 |

</details>

## Workers et transport

| Worker en µs | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 39 → 40 | +0,0 % | 69 → 73 | +5,8 % | +5,1 % | 2761 → 2894 |
| WebAssembly SIMD · Puissance matricielle | 38 → 38 | +0,0 % | 65 → 61 | −2,7 % | −6,3 % | 834 → 770 |
| WebAssembly SIMD · SVD fixe | 39 → 39 | +0,0 % | 59 → 57 | −3,5 % | +1,8 % | 810 → 791 |
| WebAssembly SIMD · Produit à trois bandes variables | 199 → 185 | −7,4 % | 302 → 276 | −8,6 % | −10,9 % | 4089 → 4999 |
| WebAssembly SIMD · FFT complexe 997 | 145 → 144 | +0,0 % | 256 → 246 | −0,4 % | −8,5 % | 8455 → 1,38e+04 |
| WebAssembly SIMD · Trois colonnes variables à droite | 158 → 149 | −5,7 % | 239 → 225 | −5,9 % | +0,4 % | 5765 → 4669 |
| Windows x64 · Produit 256 × 256 | 40 → 40 | +0,0 % | 72 → 70 | −2,8 % | −6,2 % | 1844 → 2167 |
| Windows x64 · Puissance matricielle | 40 → 40 | +0,0 % | 68 → 66 | +2,6 % | −11,2 % | 619 → 751 |
| Windows x64 · SVD fixe | 52 → 52 | +0,0 % | 78 → 81 | +2,0 % | +5,9 % | 670 → 513 |
| Windows x64 · Produit à trois bandes variables | 449 → 446 | −0,7 % | 585 → 581 | −0,7 % | +2,0 % | 1797 → 6586 |
| Windows x64 · FFT complexe 997 | 207 → 203,5 | −1,7 % | 318,1 → 313 | −1,6 % | +1,0 % | 1420 → 705 |
| Windows x64 · Trois colonnes variables à droite | 364 → 362,5 | −1,3 % | 450 → 460 | +2,2 % | −5,9 % | 3348 → 4226 |
| Linux x64 · Produit 256 × 256 | 36 → 36 | +0,0 % | 45 → 46 | +2,2 % | +1,8 % | 2139 → 2048 |
| Linux x64 · Puissance matricielle | 26 → 24 | +0,0 % | 43 → 43 | −1,9 % | −8,4 % | 602 → 666 |
| Linux x64 · SVD fixe | 25 → 24 | +0,0 % | 40 → 39 | +0,0 % | −4,7 % | 653 → 838 |
| Linux x64 · Produit à trois bandes variables | 268 → 267 | +0,0 % | 331 → 336 | +1,5 % | −1,0 % | 3840 → 975 |
| Linux x64 · FFT complexe 997 | 127 → 120,5 | −0,8 % | 179 → 175 | −2,2 % | −0,5 % | 2131 → 507 |
| Linux x64 · Trois colonnes variables à droite | 131 → 130 | −0,8 % | 192,1 → 180 | −6,3 % | +5,7 % | 3488 → 632 |
| Linux ARM64 · Produit 256 × 256 | 54 → 54 | +0,0 % | 73 → 72 | −1,4 % | −10,5 % | 1831 → 1784 |
| Linux ARM64 · Puissance matricielle | 53 → 52 | −1,9 % | 66 → 64,05 | −3,0 % | −10,0 % | 1122 → 676 |
| Linux ARM64 · SVD fixe | 52 → 53 | +0,0 % | 63,05 → 65 | −1,6 % | −4,0 % | 3022 → 648 |
| Linux ARM64 · Produit à trois bandes variables | 383 → 377 | −2,1 % | 476 → 473 | −2,1 % | −1,3 % | 4606 → 4607 |
| Linux ARM64 · FFT complexe 997 | 244 → 251 | −0,4 % | 312 → 301 | −4,1 % | −2,7 % | 928 → 870 |
| Linux ARM64 · Trois colonnes variables à droite | 270 → 268 | −0,7 % | 349 → 336,1 | −3,9 % | −2,8 % | 6579 → 854 |
| macOS Intel · Produit 256 × 256 | 227 → 226 | +0,0 % | 296 → 297 | +0,3 % | −1,5 % | 1,626e+04 → 5613 |
| macOS Intel · Puissance matricielle | 219 → 221,5 | +0,0 % | 296,1 → 293,1 | −5,9 % | −12,1 % | 5635 → 1,648e+04 |
| macOS Intel · SVD fixe | 211 → 211 | +0,4 % | 316 → 304 | −1,4 % | −0,3 % | 4831 → 5074 |
| macOS Intel · Produit à trois bandes variables | 756 → 732 | −4,2 % | 1036 → 1043 | −2,3 % | +8,4 % | 1,502e+04 → 2,18e+04 |
| macOS Intel · FFT complexe 997 | 551 → 536 | −3,1 % | 749 → 715,1 | −4,1 % | −2,6 % | 3191 → 2760 |
| macOS Intel · Trois colonnes variables à droite | 717 → 699,5 | −2,4 % | 1730 → 1662 | −3,1 % | −1,9 % | 1,429e+04 → 9300 |
| macOS Apple Silicon · Produit 256 × 256 | 24 → 25 | +4,2 % | 43,05 → 43 | +0,1 % | +10,4 % | 1256 → 1300 |
| macOS Apple Silicon · Puissance matricielle | 26 → 24 | −4,3 % | 68 → 69,05 | +1,5 % | +20,5 % | 689 → 2256 |
| macOS Apple Silicon · SVD fixe | 27 → 26 | +3,6 % | 50,05 → 55 | +4,3 % | +14,8 % | 602 → 4189 |
| macOS Apple Silicon · Produit à trois bandes variables | 157 → 158 | −2,2 % | 317,1 → 322,2 | −8,8 % | −15,0 % | 4431 → 5185 |
| macOS Apple Silicon · FFT complexe 997 | 107 → 104 | −2,8 % | 240 → 215,1 | −3,7 % | −4,1 % | 1672 → 1166 |
| macOS Apple Silicon · Trois colonnes variables à droite | 130 → 131 | −2,1 % | 303 → 318,2 | −1,6 % | +2,8 % | 3009 → 5386 |

Les profils suivants instrumentent 300 exécutions par version pour séparer les étapes. Les P95 par étape ne s’additionnent pas.

| Scénario | Envoi | File | Préparation | Rust | Tubes | Décodage | Retour |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · columns055 | 47,05 → 47,05 | — | 10 → 10 | 153,1 → 137,2 | — | 11,05 → 11 | 65,1 → 68,05 |
| WebAssembly SIMD · bands | 54,05 → 44 | — | 11,05 → 10 | 228,1 → 204,1 | — | 14 → 14 | 70 → 84,05 |
| WebAssembly SIMD · primefft | 49,1 → 46,15 | — | 11 → 9,05 | 171 → 168,1 | — | 13,05 → 12 | 80,05 → 67 |
| Windows x64 · columns055 | 56,2 → 55,1 | 3 → 3 | 12 → 11 | 243,5 → 251,1 | 133,1 → 143 | 12 → 13 | 65 → 65 |
| Windows x64 · bands | 69,05 → 67,05 | 4 → 4 | 17 → 15 | 387 → 387,2 | 131 → 126,1 | 15 → 15 | 76,15 → 74,05 |
| Windows x64 · primefft | 75 → 73 | 4 → 3 | 13 → 13 | 88,05 → 90,2 | 130,1 → 134 | 13 → 13,05 | 71,05 → 70,25 |
| Linux x64 · columns055 | 35,1 → 31,1 | 2 → 2 | 11 → 11 | 80,05 → 78,05 | 76 → 76,05 | 9 → 9 | 40,1 → 42,05 |
| Linux x64 · bands | 43,05 → 33,05 | 2 → 2 | 13 → 12 | 110,1 → 114,1 | 74,1 → 70,05 | 10 → 11 | 39,1 → 45 |
| Linux x64 · primefft | 35 → 32 | 2 → 2 | 10 → 9,05 | 59,05 → 65,05 | 71,05 → 66,05 | 8 → 8 | 35,05 → 36 |
| Linux ARM64 · columns055 | 62 → 58,05 | 4 → 4 | 15,05 → 16 | 86,05 → 93,05 | 121 → 122,1 | 13 → 15 | 78,05 → 79 |
| Linux ARM64 · bands | 72,05 → 69 | 5 → 5 | 17 → 17 | 116,1 → 119 | 124 → 118,1 | 14 → 15,05 | 85,05 → 84 |
| Linux ARM64 · primefft | 63 → 55,05 | 3 → 3,05 | 14,05 → 15 | 93,05 → 89,05 | 115,1 → 110,1 | 12 → 13 | 68 → 68,05 |
| macOS Intel · columns055 | 310,1 → 275 | 15,05 → 10 | 62,2 → 55,1 | 441,6 → 395,3 | 583,1 → 549,1 | 40,05 → 43,05 | 303,1 → 345,3 |
| macOS Intel · bands | 220,1 → 196 | 10 → 9 | 34,05 → 28,05 | 332 → 327,1 | 293,1 → 283,3 | 28 → 30,05 | 192 → 189,1 |
| macOS Intel · primefft | 187 → 177,1 | 9 → 8 | 30 → 29,15 | 163,2 → 167,1 | 274,1 → 278,1 | 23 → 24 | 188,1 → 180,1 |
| macOS Apple Silicon · columns055 | 52 → 38,1 | 5 → 5 | 18,1 → 18 | 126 → 160,4 | 82,05 → 101,2 | 10 → 14 | 47 → 54,05 |
| macOS Apple Silicon · bands | 37 → 44,1 | 7 → 5,05 | 17,05 → 19,05 | 143,4 → 203,2 | 96,2 → 87,05 | 14 → 12 | 52,15 → 42,05 |
| macOS Apple Silicon · primefft | 44 → 44,05 | 4,05 → 4,05 | 19 → 18,05 | 153,1 → 155,1 | 114,1 → 109 | 16,05 → 15 | 52,2 → 53,25 |

### Opérations de calcul et lecture sur les machines natives

MFV2 est un outil de mesure. Le complément du temps interne comprend les échanges, le client et les attentes.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · FFT complexe · aller-retour | 106,1 → 110,1 | 168,4 → 168,3 | −3,7 % | 213,1 → 197,2 | 723,3 → 582,4 |
| Windows x64 · FFT complexe · Rust | 61,15 → 62,55 | 91,01 → 91,51 | −5,1 % | 109,4 → 108,4 | 202,6 → 546 |
| Windows x64 · FFT complexe · hors Rust | 44,5 → 44,6 | 82,1 → 81,81 | −0,4 % | 110,7 → 108,3 | 648 → 435,8 |
| Windows x64 · Lecture complexe · aller-retour | 130,7 → 130,1 | 207,3 → 200,4 | −3,4 % | 277,3 → 325,4 | 675,9 → 5997 |
| Linux x64 · FFT complexe · aller-retour | 60,25 → 59,41 | 81,53 → 81,17 | +6,8 % | 131,2 → 199 | 722,3 → 1752 |
| Linux x64 · FFT complexe · Rust | 26,58 → 25,26 | 34,96 → 36,64 | +4,4 % | 46,33 → 46,79 | 73,25 → 95,83 |
| Linux x64 · FFT complexe · hors Rust | 32,68 → 32,8 | 47,66 → 47,69 | +6,9 % | 94,15 → 164,8 | 683,4 → 1714 |
| Linux x64 · Lecture complexe · aller-retour | 51,28 → 53,38 | 86,6 → 80,52 | −3,8 % | 114,9 → 108,8 | 433,7 → 397,8 |
| Linux ARM64 · FFT complexe · aller-retour | 97,08 → 98,25 | 125,3 → 127,8 | +2,0 % | 170,2 → 171,7 | 2615 → 2287 |
| Linux ARM64 · FFT complexe · Rust | 38,67 → 39 | 51,78 → 53,18 | +2,7 % | 60,87 → 60,39 | 76,72 → 106,2 |
| Linux ARM64 · FFT complexe · hors Rust | 56,1 → 56,83 | 78,52 → 77,43 | −1,4 % | 110,6 → 122,4 | 2565 → 2232 |
| Linux ARM64 · Lecture complexe · aller-retour | 74,78 → 74,8 | 112,7 → 110,3 | −3,4 % | 235,1 → 211,3 | 1613 → 1001 |
| macOS Intel · FFT complexe · aller-retour | 217,3 → 218,5 | 357 → 354,1 | −0,5 % | 747,8 → 788,6 | 3387 → 4384 |
| macOS Intel · FFT complexe · Rust | 75,21 → 74,92 | 116,3 → 118,7 | +2,1 % | 162,1 → 169,2 | 314 → 260,4 |
| macOS Intel · FFT complexe · hors Rust | 137,3 → 139,3 | 265,6 → 256,9 | −2,0 % | 664,3 → 706,7 | 3319 → 4310 |
| macOS Intel · Lecture complexe · aller-retour | 269,1 → 258,9 | 493,5 → 507,2 | +2,8 % | 1127 → 1133 | 8,581e+04 → 6337 |
| macOS Apple Silicon · FFT complexe · aller-retour | 54,4 → 55 | 181,9 → 167 | +0,5 % | 294,1 → 256,7 | 1626 → 1783 |
| macOS Apple Silicon · FFT complexe · Rust | 29,67 → 29,52 | 96,97 → 83,23 | −0,1 % | 122,1 → 126,6 | 940,3 → 822,5 |
| macOS Apple Silicon · FFT complexe · hors Rust | 23,27 → 24,08 | 89,31 → 85,7 | −0,5 % | 209,3 → 148 | 1456 → 1746 |
| macOS Apple Silicon · Lecture complexe · aller-retour | 48,9 → 48,52 | 158 → 164,6 | +1,3 % | 277,5 → 261,2 | 4331 → 3114 |

La comparaison suivante utilise la même version 0.63 pour la sortie ligne puis le flux binaire.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · FFT complexe · aller-retour | 70,5 → 82,95 | 132,3 → 135,4 | +2,4 % | 165,8 → 161,8 | 897,1 → 1757 |
| Windows x64 · Lecture complexe · aller-retour | 99 → 107,5 | 167,7 → 169,9 | +1,3 % | 257 → 235,6 | 1809 → 734,9 |
| Linux x64 · FFT complexe · aller-retour | 47,39 → 46,71 | 66,62 → 65,17 | −2,2 % | 87,31 → 86,13 | 651,3 → 1180 |
| Linux x64 · Lecture complexe · aller-retour | 51,34 → 50,56 | 74,86 → 74,38 | −0,6 % | 99,85 → 96,01 | 1841 → 993,3 |
| Linux ARM64 · FFT complexe · aller-retour | 93,96 → 91,85 | 110,5 → 108,8 | −1,4 % | 135,8 → 141,5 | 2843 → 1069 |
| Linux ARM64 · Lecture complexe · aller-retour | 71,88 → 69,69 | 98,42 → 98,49 | −3,0 % | 143,2 → 121,5 | 1122 → 1442 |
| macOS Intel · FFT complexe · aller-retour | 218,3 → 214,5 | 315 → 309 | −0,6 % | 459,4 → 473,6 | 3,957e+04 → 9,609e+04 |
| macOS Intel · Lecture complexe · aller-retour | 323,3 → 321,7 | 469,3 → 469,9 | +6,9 % | 724,8 → 765,9 | 1,145e+05 → 3,716e+04 |
| macOS Apple Silicon · FFT complexe · aller-retour | 46,08 → 45,75 | 64,31 → 61,72 | −2,7 % | 115,6 → 104 | 930,6 → 483,8 |
| macOS Apple Silicon · Lecture complexe · aller-retour | 41,12 → 39,17 | 65,21 → 68,16 | −2,6 % | 109,1 → 102,7 | 1204 → 2554 |

### Mémoire et démarrage à froid

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,64 → 45,67 | 78,31 → 78,86 | 52,92 → 51,54 |
| Windows x64 | 46,04 → 46,03 | 60,05 → 60,07 | 45,18 → 52,32 |

## Depuis la 0.55

Les paquets portable et Windows ont été rejoués localement contre les paquets publics 0.55 sur la même machine. Le tableau complémentaire des six éditions utilise les [archives de la 0.55](benchmark-055.json) et les mesures actuelles. Les machines et compilateurs des archives peuvent différer. Les temps historiques sont descriptifs.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 221 → 44 | 457,3 → 145 | −69,8 % | 575,4 → 261,6 | 2196 → 2925 |
| WebAssembly SIMD · Puissance matricielle | 55 → 30,5 | 169,2 → 90,1 | −46,9 % | 328,2 → 171 | 1508 → 742 |
| WebAssembly SIMD · SVD fixe | 63 → 38 | 242 → 136,1 | −41,7 % | 402,2 → 212,1 | 1239 → 854 |
| WebAssembly SIMD · Produit à trois bandes variables | 330 → 267,5 | 575,2 → 482,2 | −15,8 % | 914,4 → 811,8 | 9687 → 4054 |
| WebAssembly SIMD · FFT complexe 997 | 230 → 221 | 402,1 → 388,1 | −3,5 % | 542,4 → 584,2 | 1250 → 3391 |
| WebAssembly SIMD · Trois colonnes variables à droite | 287 → 219 | 451 → 379 | −15,9 % | 590,2 → 552,1 | 2257 → 1743 |
| Windows x64 · Produit 256 × 256 | 211 → 34 | 473 → 117,1 | −73,7 % | 588 → 170 | 2296 → 1954 |
| Windows x64 · Puissance matricielle | 142 → 32 | 349 → 99,05 | −71,6 % | 435 → 145 | 1243 → 614 |
| Windows x64 · SVD fixe | 121,5 → 41 | 308,1 → 131 | −62,4 % | 506,1 → 198,1 | 1109 → 1678 |
| Windows x64 · Produit à trois bandes variables | 705 → 688 | 987 → 933,1 | −5,5 % | 1113 → 1057 | 2981 → 2463 |
| Windows x64 · FFT complexe 997 | 303 → 272 | 490 → 440,1 | −10,2 % | 584 → 530,1 | 1363 → 1606 |
| Windows x64 · Trois colonnes variables à droite | 647 → 433,5 | 1026 → 697 | −22,6 % | 1159 → 807 | 2727 → 3273 |

<details>
<summary>Six éditions, scénarios directs communs aux archives 0.55 et 0.63 en millisecondes</summary>

| Édition | Cas | P50 | P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD | bands | 0,1539 → 0,1167 | 0,2596 → 0,1804 | 0,2927 → 0,1992 | 0,3955 → 0,9136 |
| WebAssembly SIMD | columns055 | 0,1138 → 0,0693 | 0,1501 → 0,09277 | 0,1689 → 0,1188 | 0,2049 → 1,427 |
| WebAssembly SIMD | diffusion | 0,1876 → 0,1998 | 0,2479 → 0,3343 | 0,3371 → 0,4267 | 0,4045 → 0,9725 |
| WebAssembly SIMD | drift | 0,1986 → 0,1154 | 0,254 → 0,1966 | 0,292 → 0,2268 | 0,3628 → 0,3663 |
| WebAssembly SIMD | fft1025v | 0,072 → 0,0706 | 0,1123 → 0,121 | 0,1383 → 0,1558 | 0,4892 → 0,201 |
| WebAssembly SIMD | fft2048v | 0,0514 → 0,048 | 0,07967 → 0,09317 | 0,0952 → 0,1162 | 0,1529 → 0,2779 |
| WebAssembly SIMD | fft315v | 0,0287 → 0,0235 | 0,05901 → 0,05098 | 0,08211 → 0,07704 | 0,4189 → 0,6793 |
| WebAssembly SIMD | matrix | 0,0498 → 0,0543 | 0,08161 → 0,09404 | 0,106 → 0,1137 | 0,2359 → 0,252 |
| WebAssembly SIMD | primefft | 0,0835 → 0,0859 | 0,1503 → 0,1571 | 0,1796 → 0,1788 | 1,031 → 1,328 |
| WebAssembly SIMD | simulation | 0,0075 → 0,0097 | 0,03494 → 0,04438 | 0,09319 → 0,1258 | 0,3391 → 0,3967 |
| WebAssembly SIMD | solve | 0,0371 → 0,03405 | 0,0709 → 0,0758 | 0,08551 → 0,1042 | 0,1101 → 1,266 |
| WebAssembly SIMD | varysim | 0,1075 → 0,08335 | 0,1692 → 0,1401 | 0,247 → 0,3796 | 0,767 → 2,665 |
| WebAssembly SIMD | varysvd | 0,1974 → 0,2049 | 0,2516 → 0,2976 | 0,2968 → 0,3288 | 0,5003 → 0,3694 |
| Windows x64 | bands | 0,3575 → 0,3217 | 0,4597 → 0,3605 | 0,4829 → 0,39 | 0,8582 → 0,5629 |
| Windows x64 | columns055 | 0,1676 → 0,1106 | 0,2669 → 0,2316 | 0,3105 → 0,2485 | 0,4411 → 0,7211 |
| Windows x64 | diffusion | 0,1823 → 0,1919 | 0,2189 → 0,3011 | 0,2377 → 0,3932 | 0,3842 → 0,5409 |
| Windows x64 | drift | 0,2971 → 0,318 | 0,3532 → 0,3776 | 0,4044 → 0,4383 | 0,4385 → 1,585 |
| Windows x64 | fft1025v | 0,0735 → 0,07375 | 0,09395 → 0,08481 | 0,1148 → 0,09531 | 0,1776 → 0,1423 |
| Windows x64 | fft2048v | 0,08275 → 0,08815 | 0,1017 → 0,1095 | 0,1166 → 0,1298 | 0,1782 → 0,2104 |
| Windows x64 | fft315v | 0,05905 → 0,0476 | 0,07151 → 0,06154 | 0,0918 → 0,09082 | 0,1227 → 0,1133 |
| Windows x64 | oscillator051 | 0,0574 → 0,0457 | 0,07224 → 0,06017 | 0,08894 → 0,08433 | 0,1573 → 0,1507 |
| Windows x64 | primefft | 0,0883 → 0,08785 | 0,1202 → 0,1045 | 0,129 → 0,121 | 0,1617 → 0,1652 |
| Windows x64 | solve | 0,0707 → 0,0596 | 0,08424 → 0,07694 | 0,1019 → 0,1094 | 0,4397 → 0,1298 |
| Windows x64 | varysvd | 0,1574 → 0,1547 | 0,1845 → 0,188 | 0,2058 → 0,2329 | 0,3604 → 0,4395 |
| Linux x64 | bands | 0,1826 → 0,1768 | 0,2409 → 0,2367 | 0,2539 → 0,2399 | 0,3076 → 0,386 |
| Linux x64 | columns055 | 0,08841 → 0,05895 | 0,1031 → 0,08077 | 0,1123 → 0,1048 | 0,3554 → 0,2805 |
| Linux x64 | diffusion | 0,1273 → 0,1307 | 0,1473 → 0,1492 | 0,1558 → 0,1531 | 0,4852 → 0,2069 |
| Linux x64 | drift | 0,1743 → 0,1717 | 0,2348 → 0,2329 | 0,2473 → 0,2603 | 0,6046 → 0,3423 |
| Linux x64 | fft1025v | 0,03619 → 0,04367 | 0,04218 → 0,04999 | 0,05123 → 0,05907 | 0,06462 → 0,06875 |
| Linux x64 | fft2048v | 0,04171 → 0,04318 | 0,04695 → 0,05211 | 0,07775 → 0,06003 | 0,2413 → 0,09873 |
| Linux x64 | fft315v | 0,02473 → 0,03389 | 0,02791 → 0,04211 | 0,0333 → 0,04932 | 0,05103 → 0,07142 |
| Linux x64 | oscillator051 | 0,02521 → 0,03566 | 0,0273 → 0,04292 | 0,03908 → 0,04826 | 0,05092 → 0,07478 |
| Linux x64 | primefft | 0,05815 → 0,05496 | 0,06729 → 0,06614 | 0,07954 → 0,07326 | 0,08642 → 0,1023 |
| Linux x64 | solve | 0,03181 → 0,04318 | 0,03609 → 0,04763 | 0,0484 → 0,05751 | 0,06545 → 0,07939 |
| Linux x64 | varysvd | 0,1113 → 0,1196 | 0,1276 → 0,1577 | 0,1314 → 0,1729 | 0,2487 → 0,3986 |
| Linux ARM64 | bands | 0,2049 → 0,201 | 0,232 → 0,2522 | 0,2481 → 0,2687 | 0,2978 → 1,17 |
| Linux ARM64 | columns055 | 0,1166 → 0,09724 | 0,1403 → 0,1034 | 0,1518 → 0,1187 | 0,194 → 0,1394 |
| Linux ARM64 | diffusion | 0,1203 → 0,1219 | 0,1255 → 0,1379 | 0,1347 → 0,1478 | 0,2821 → 0,2521 |
| Linux ARM64 | drift | 0,1963 → 0,1972 | 0,2232 → 0,2499 | 0,2402 → 0,2647 | 0,2616 → 0,2995 |
| Linux ARM64 | fft1025v | 0,05753 → 0,05561 | 0,07327 → 0,05945 | 0,08435 → 0,065 | 0,1145 → 0,1058 |
| Linux ARM64 | fft2048v | 0,05984 → 0,06782 | 0,07514 → 0,0768 | 0,08933 → 0,09261 | 0,1131 → 0,4986 |
| Linux ARM64 | fft315v | 0,0275 → 0,02939 | 0,04065 → 0,03058 | 0,05216 → 0,03527 | 0,06243 → 0,09565 |
| Linux ARM64 | oscillator051 | 0,03114 → 0,02695 | 0,03751 → 0,02846 | 0,04194 → 0,03371 | 0,07094 → 0,071 |
| Linux ARM64 | primefft | 0,08196 → 0,08195 | 0,09689 → 0,1001 | 0,1097 → 0,1093 | 0,1262 → 1,031 |
| Linux ARM64 | solve | 0,04856 → 0,03825 | 0,05287 → 0,05381 | 0,0646 → 0,06722 | 0,0701 → 0,08327 |
| Linux ARM64 | varysvd | 0,1314 → 0,1281 | 0,1488 → 0,1473 | 0,1558 → 0,1579 | 0,1913 → 0,188 |
| macOS Intel | bands | 0,352 → 0,3508 | 0,4479 → 0,4894 | 0,5835 → 0,7401 | 18,86 → 5,284 |
| macOS Intel | columns055 | 0,2869 → 0,2501 | 0,4491 → 0,3613 | 0,5801 → 0,4303 | 2,872 → 4,601 |
| macOS Intel | diffusion | 0,3982 → 0,5039 | 0,7586 → 0,6928 | 1,32 → 1,192 | 8,657 → 21,75 |
| macOS Intel | drift | 0,4012 → 0,3387 | 0,812 → 0,4656 | 1,912 → 0,8196 | 7,022 → 6,031 |
| macOS Intel | fft1025v | 0,1427 → 0,1577 | 0,1796 → 0,2428 | 0,2134 → 0,3627 | 2,011 → 1,071 |
| macOS Intel | fft2048v | 0,1471 → 0,1591 | 0,2094 → 0,2787 | 0,3566 → 0,3412 | 0,9317 → 5,231 |
| macOS Intel | fft315v | 0,1129 → 0,1196 | 0,2002 → 0,1831 | 0,343 → 0,228 | 2,601 → 0,4709 |
| macOS Intel | oscillator051 | 0,1299 → 0,1204 | 0,2255 → 0,1717 | 0,2926 → 0,2019 | 0,3682 → 0,4745 |
| macOS Intel | primefft | 0,1532 → 0,1956 | 0,3491 → 0,285 | 0,4492 → 0,3435 | 2,075 → 1,02 |
| macOS Intel | solve | 0,1449 → 0,1606 | 0,1936 → 0,267 | 1,031 → 0,4355 | 8,421 → 4,46 |
| macOS Intel | varysvd | 0,2613 → 0,3005 | 0,4108 → 0,4427 | 0,4824 → 0,6596 | 5,811 → 1,333 |
| macOS Apple Silicon | bands | 0,1005 → 0,08165 | 0,1264 → 0,1045 | 0,2326 → 0,1164 | 0,4197 → 0,5305 |
| macOS Apple Silicon | columns055 | 0,09204 → 0,06427 | 0,1376 → 0,2009 | 0,1529 → 0,248 | 0,2752 → 0,3053 |
| macOS Apple Silicon | diffusion | 0,09692 → 0,102 | 0,1119 → 0,1252 | 0,1386 → 0,1401 | 0,2965 → 1,493 |
| macOS Apple Silicon | drift | 0,08633 → 0,07929 | 0,1085 → 0,1088 | 0,1173 → 0,1579 | 0,359 → 0,3066 |
| macOS Apple Silicon | fft1025v | 0,05333 → 0,04731 | 0,06651 → 0,08227 | 0,09602 → 0,1254 | 0,1872 → 0,9449 |
| macOS Apple Silicon | fft2048v | 0,04713 → 0,04377 | 0,07784 → 0,07155 | 0,1624 → 0,1692 | 0,2617 → 0,6968 |
| macOS Apple Silicon | fft315v | 0,0299 → 0,02498 | 0,0375 → 0,03217 | 0,03871 → 0,04005 | 0,4137 → 0,1477 |
| macOS Apple Silicon | oscillator051 | 0,02717 → 0,02423 | 0,03217 → 0,03863 | 0,03888 → 0,05333 | 0,1204 → 0,1316 |
| macOS Apple Silicon | primefft | 0,05144 → 0,05087 | 0,07114 → 0,06488 | 0,08775 → 0,09454 | 0,229 → 0,2923 |
| macOS Apple Silicon | solve | 0,03229 → 0,02898 | 0,03969 → 0,045 | 0,05518 → 0,0647 | 0,1399 → 0,1634 |
| macOS Apple Silicon | varysvd | 0,1136 → 0,1104 | 0,133 → 0,1344 | 0,1703 → 0,1462 | 0,3524 → 0,4262 |

</details>

Depuis la 0.55, les [0.56](version-056.md) et [0.57](version-057.md) ont travaillé les produits et les FFT. Les [0.58](version-058.md), [0.59](version-059.md) et [0.60](version-060.md) ont étendu le calcul, les figures, les formats et les modèles autonomes. La [0.61](version-061.md) a ajouté les projets à classes valeur, les mesures liées et les modèles instrumentés à deux masses. La [0.62](version-062.md) introduit notamment les références partagées, les produits par pages et les graphes thermiques ramifiés.

## Intégrité

Les archives de build sont contrôlées par leur SHA-256 GitHub. Les empreintes des six VSIX sont également vérifiées contre le journal de construction. Les six moteurs utilisés par les trois campagnes sont comparés aux fichiers extraits des deux versions. Le [rapport brut](benchmark-063.json) réunit 5 078 séries comparatives et 4 956 184 observations en comptant les variantes et sous-mesures. Ces observations ne sont pas indépendantes.

| VSIX | SHA-256 |
|---|---:|
| matlab-free-vscode-0.63.0.vsix | d3bba992ad749c7302c97ac32b8c5ee7a4e4a1d0e4af0feb83af632a60b3a453 |
| matlab-free-vscode-darwin-arm64-0.63.0.vsix | a2ccf6f307b19efc067df8bd3d58a5d760e56f74cdd66514ec7e51f1553574d3 |
| matlab-free-vscode-darwin-x64-0.63.0.vsix | 8e712171960b8483b228c5a60d25036a999d5303723a474a702dfd0f5af69367 |
| matlab-free-vscode-linux-arm64-0.63.0.vsix | ba5e4cc8b01c625d0229791ffba49bb53e1e2c48eed50da702ae6b060a42a78b |
| matlab-free-vscode-linux-x64-0.63.0.vsix | 7a7eeda6401240fb532778451e2a44069b9f59d7922e21643089381535e7759b |
| matlab-free-vscode-win32-x64-0.63.0.vsix | 9507907fdc65de59063318232735075a7df831fa94849811450660f8dce455c8 |

## Six priorités proposées pour la 0.64

1. Rejouer 384 × 64 × 32 sur Linux x64 et 32 × 32 × 32 sur Apple Silicon en imposant séparément les chemins de balayage, de trace et de recalcul complet. Conserver les vérifications coefficient par coefficient et comparer le coût sur les six cibles.
2. Isoler la FFT réelle de 1 025 points. Mesurer par étape la préparation, les permutations et la copie des résultats. Vérifier les écarts entre compilateurs Apple à 997 points avec les mêmes versions des outils.
3. Décomposer le temps entre commande VS Code, extension, publication du texte et rendu. Mesurer séparément la création des surfaces et leur navigation. Tester la lecture des deux curseurs avec NVDA.
4. Étendre les instantanés aux graphes d'objets en préservant l'identité, les alias et les suppressions après plus de 512 mutations distinctes. Étendre les appels polymorphes et les règles d'accès.
5. Commencer par betainc, gammainc, besseli et psi. Ajouter les ordres fractionnaires et les arguments complexes, les contours multiples et les tableaux vides avec références typées et contrôles d'erreur.
6. Généraliser la lecture des réseaux Simscape connectés aux convertisseurs et aux capteurs. Vérifier des boucles physiques plus grandes et les filtres à échantillonnage variable avec bilans énergétiques et tests de redémarrage.
