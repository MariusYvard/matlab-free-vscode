# Mesures 0.57.0 · 22 décembre 2026

[Rapport HTML autonome](performances-057.html) · [Données brutes](benchmark-057.json) · [Version](version-057.md) · [Calcul](calcul-057.md) · [Architecture](architecture-057.md) · [Comparatif](comparatif-057.md)

Télécharger le HTML et l’ouvrir dans un navigateur récent. Il embarque les séries complètes. Choisir la famille de mesures, l’édition, la campagne et le quantile, puis cliquer sur un scénario pour voir la distribution. Les exports CSV et JSON correspondent à la sélection. Les vues **Archives** montrent les mesures 0.55 → 0.56 des mêmes familles historiques. Les machines diffèrent entre les deux séries de campagnes. Les pourcentages ne s’additionnent pas.

**Les trois scénarios variables progressent sur les six éditions.** La médiane et le P95 reculent dans 18 combinaisons sur 18. Le produit à deux matrices variables gagne entre 21,1 % et 46,8 % au P95 en direct. Les résultats restent contrastés sur les FFT de longueur 4 096 et la commande VS Code avec affichage.

Sur les 36 combinaisons du worker, 21 médianes baissent, 14 sont inchangées à la précision du banc et une augmente. Le P95 baisse dans 26 cas, reste stable dans un cas et augmente dans neuf. Le P99 baisse dans 27 cas. Le pire appel observé passe de 74,0 ms à 39,255 ms, dans deux scénarios distincts sur macOS Intel. La médiane des écarts de maximum baisse dans 23 cas. Sur les 360 combinaisons en direct, 210 médianes et 207 P95 baissent. Les campagnes locales Windows GNU et portable donnent six P95 en baisse sur douze.

## Comparaison des six éditions

Les deux VSIX de chaque paire partagent une machine. Une baisse indique un temps plus court. Pour chaque cas et chaque quantile, calculer `100 × (temps057 / temps056 − 1)` dans chacune des trois campagnes. Les tableaux prennent la médiane des trois écarts. Un gain compte une fois, quelle que soit sa taille. De petits écarts ou des maxima isolés ne démontrent pas un changement reproductible.

| Édition | Worker P50 | P95 | P99 | Profil P95 | Direct P50 | P95 | FFT P95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 3/6 | 4/6 | 5/6 | 5/6 | 20/60 | 29/60 | 8/16 |
| Windows x64 | 3/6 | 4/6 | 1/6 | 5/6 | 33/60 | 38/60 | 10/16 |
| Linux x64 | 4/6 | 5/6 | 6/6 | 6/6 | 36/60 | 35/60 | 8/16 |
| Linux ARM64 | 3/6 | 4/6 | 4/6 | 6/6 | 51/60 | 40/60 | 10/16 |
| macOS Intel | 5/6 | 4/6 | 6/6 | 6/6 | 33/60 | 38/60 | 7/16 |
| macOS Apple Silicon | 3/6 | 5/6 | 5/6 | 6/6 | 37/60 | 27/60 | 8/16 |

Le worker utilise 1 000 mesures après échauffement. Les trois sources fixes peuvent profiter du cache de la 0.56. Les trois entrées variables modifient les lignes, les colonnes ou le signal. Le profil de 300 appels renouvelle le texte, avec instrumentation supplémentaire. Le calcul direct comporte 60 cas de 120 mesures, dont 16 FFT vectorielles. Les mesures directes natives incluent la communication par tubes. Les mesures WebAssembly directes utilisent l’ABI du module.

## Régressions suivies

Les trois premières colonnes chiffrées indiquent la variation du P95 dans le worker, les trois suivantes en direct. La dernière indique le cas `varysim` à horizon variable du banc historique des workers, disponible pour Windows et le portable. L’édition portable s’exécute sous Windows x64.

| Édition | 3 lignes | 3 colonnes | FFT 997 | A et B | Axe 2 | FFT complexe 4 096 | Simulation variable |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | −2,3 % | −4,3 % | −4,8 % | −24,2 % | +2,3 % | −4,7 % | +2,9 % |
| Windows x64 | −3,1 % | −3,0 % | −0,8 % | −28,5 % | −6,1 % | −33,3 % | +2,9 % |
| Linux x64 | −2,9 % | −6,3 % | −4,6 % | −46,8 % | +4,4 % | −46,8 % | — |
| Linux ARM64 | −1,2 % | −0,8 % | −2,9 % | −35,0 % | −0,2 % | +55,5 % | — |
| macOS Intel | −4,9 % | −4,3 % | −4,4 % | −21,1 % | −4,4 % | +22,1 % | — |
| macOS Apple Silicon | −5,5 % | −4,1 % | −8,8 % | −32,2 % | −5,6 % | −24,4 % | — |

- **Produits à deux opérandes variables.** Sur Linux x64, les trois variations du P95 sont de −45,9 %, −51,9 % et −46,8 %. Le cas qui régressait en 0.56 s’améliore face à cette version. Le [noyau](calcul-057.md) réutilise la préparation de B. Pour trois colonnes sur 128, il réécrit 384 doubles au lieu de 16 384 après préparation. L’essai inclut aussi le transport. Il ne chiffre pas la part du gain imputable à cette seule modification.
- **Colonnes variables.** Le P95 du worker sur Linux x64 recule de 6,3 % et sur Linux ARM64 de 0,8 %. Le P95 de décodage instrumenté recule respectivement de 42,9 % et 36,4 %. Celui du calcul Rust varie de +0,5 % et −1,6 %. La comparaison exacte du rapport silencieux évite des décodages quand les métadonnées sont identiques. Les trois sources variables conservent leurs contrôles de contenu.
- **FFT.** Sur Linux ARM64, la médiane de la FFT complexe de longueur 4 096 baisse de 6,9 % mais le P95 augmente de 55,5 %. Les écarts de P95 sont +97,3 %, −48,6 % et +55,5 %. Sur Linux x64, la médiane de la même FFT augmente de 27,9 %, avec trois hausses, malgré une baisse médiane du P95. Le P95 de la FFT réelle de même taille augmente de 132,6 % sous Linux x64 et de 44,9 % sous Windows, où les trois campagnes ralentissent. La FFT complexe gagne 33,3 % au P95 sous Windows, contrairement au résultat local GNU. L’ordre de lecture, la taille et la réutilisation des tampons ont changé. Une mesure directe incluant les tubes ne permet pas de départager les effets du noyau, du processeur et de l’ordonnancement.
- **Simulation à horizon variable.** Sur Windows et dans l’édition portable, la variation médiane du P95 atteint +2,9 %. Le P99 baisse de 71,3 % en portable et augmente de 0,2 % en natif. Les résultats portent sur le scénario historique et ne mesurent pas la nouvelle quadrature d’énergie.

## Coût du transport et de la mémoire

Les temps par étape sont les médianes des P95 des trois campagnes instrumentées, en microsecondes. Les quantiles de plusieurs étapes ne s’additionnent pas. Les tirets indiquent une étape sans mesure pour ce moteur.

| Scénario | Envoi | File | Préparation | Rust | Tubes | Décodage | Retour |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · columns055 | 50,1 → 48,05 | — | 10 → 9 | 173,2 → 159 | — | 17 → 18 | 67,05 → 63 |
| WebAssembly SIMD · bands | 48 → 46 | — | 10 → 9 | 243,1 → 251 | — | 19 → 17,05 | 76,05 → 68,1 |
| WebAssembly SIMD · primefft | 49,05 → 38 | — | 10 → 9,05 | 142,2 → 141,1 | — | 18 → 18 | 66,1 → 68 |
| Windows x64 · columns055 | 67 → 62 | 4 → 3 | 13 → 12 | 365,2 → 336,2 | 151 → 153,2 | 21 → 13 | 77,25 → 69,05 |
| Windows x64 · bands | 53 → 58,05 | 3 → 3 | 14 → 13 | 455,3 → 460,1 | 124 → 118,2 | 19 → 12 | 60 → 61 |
| Windows x64 · primefft | 48,1 → 42,15 | 3 → 3 | 12 → 11,05 | 71,05 → 67 | 102,2 → 108,1 | 19 → 10 | 47,05 → 51,05 |
| Linux x64 · columns055 | 41,05 → 39,05 | 2 → 2 | 11 → 10,05 | 172,1 → 173 | 89,05 → 90,05 | 16 → 9 | 44,05 → 44 |
| Linux x64 · bands | 48 → 35,1 | 2 → 2 | 10,05 → 10 | 100,1 → 101 | 85 → 86 | 14 → 9 | 39,05 → 41,05 |
| Linux x64 · primefft | 46 → 44,05 | 2 → 2 | 9 → 9,05 | 63 → 61,05 | 87,15 → 88,1 | 15 → 8 | 38,1 → 39 |
| Linux ARM64 · columns055 | 64 → 65,05 | 4 → 4,05 | 15,05 → 15 | 190 → 180 | 146,1 → 143,1 | 21 → 14 | 83 → 82,05 |
| Linux ARM64 · bands | 71,2 → 68 | 4 → 4 | 16 → 14 | 133 → 135 | 137,2 → 124 | 20 → 14 | 77 → 81 |
| Linux ARM64 · primefft | 60 → 58,1 | 4 → 3 | 15,05 → 16 | 86,05 → 85,05 | 132,2 → 125,1 | 20 → 13 | 67 → 66 |
| macOS Intel · columns055 | 349,4 → 314,1 | 17,15 → 19,05 | 66,05 → 59,4 | 524 → 515,2 | 628,1 → 536 | 88,15 → 44,2 | 338,3 → 351,1 |
| macOS Intel · bands | 285,5 → 283,3 | 21 → 20 | 62,1 → 68,2 | 706,5 → 685,2 | 471,1 → 468,3 | 107 → 65,1 | 358,1 → 272,3 |
| macOS Intel · primefft | 402,3 → 268,5 | 12 → 10 | 42,25 → 40,25 | 231,1 → 257 | 533,1 → 430,6 | 58 → 35,1 | 319,1 → 312,3 |
| macOS Apple Silicon · columns055 | 51,05 → 47,05 | 7,05 → 5,05 | 19,05 → 19 | 184 → 180,2 | 132 → 135,1 | 33 → 16 | 72 → 73,1 |
| macOS Apple Silicon · bands | 50,05 → 56 | 7,05 → 8 | 18 → 24,05 | 236,2 → 240,4 | 141,5 → 168,2 | 32,05 → 23,05 | 64,1 → 69,05 |
| macOS Apple Silicon · primefft | 53 → 48 | 5 → 5 | 16 → 18,05 | 148,1 → 154,1 | 148 → 124,3 | 34,05 → 16,05 | 73,05 → 58,05 |

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,69 → 45,66 | 77,59 → 77,56 | 44,84 → 43,52 |
| Windows x64 | 46,06 → 46,02 | 60 → 60,09 | 43,48 → 41,4 |ory

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,69 → 45,66 | 77,59 → 77,56 | 44,84 → 43,52 |
| Windows x64 | 46,06 → 46,02 | 60 → 60,09 | 43,48 → 41,4 |

La RSS est celle de Node et exclut le processus Rust séparé. Le démarrage correspond à onze créations de worker avec première commande par campagne. La croissance de la mémoire linéaire WebAssembly ne mesure pas toutes les allocations. Les campagnes locales Windows GNU sont distinctes des VSIX distribués. Elles ont coïncidé en partie avec les tests Rust sur le poste, ce qui limite l’interprétation des extrêmes.

## Comparaison MATLAB R2025b Update 7

Chaque cellule donne le nombre de temps inférieurs à MATLAB pour la médiane puis le P95, sur 16 scripts de 31 mesures. Les versions ont été testées séparément. Chaque mode utilise le MATLAB de sa campagne comme référence.

| Mode | 0.55 | 0.56 | 0.57 |
|---|---:|---:|---:|
| Rust seul | 16 / 16 | 16 / 16 | 16 / 16 |
| Automatique | 14 / 11 | 15 / 13 | 15 / 13 |
| Worker natif | 13 / 12 | 15 / 13 | 15 / 14 |
| Worker WebAssembly | 14 / 8 | 14 / 9 | 14 / 10 |

Sur Linux x64 AMD EPYC 9V74, `fourier` et `vector` restent derrière MATLAB au P95 natif. Pour `vector`, le P95 est de 0,0755 ms avec MATLAB, 0,0116 ms en Rust seul, 0,3522 ms dans le worker natif et 0,5566 ms dans le portable. Le chemin complet pèse lourd sur ce calcul court. L’automatique perd également sur `filtering`. Le portable perd dans ces trois cas et sur `drift`, `sweep` et `varysvd`. Ces chiffres ne caractérisent ni les projets MATLAB complets ni les extensions concurrentes.

## Commandes et figures sous Windows

Trois campagnes comparent les deux éditions et les deux versions dans douze profils isolés. L’ordre des versions est inversé lors de la deuxième campagne. VS Code est déjà actif. Chaque scénario comporte cinq échauffements puis 31 appels de `matlab-free.runSection`. La section calcule un produit de matrices carrées de taille 128. Un second scénario affiche aussi la première valeur avec `disp`. Un contrôle séparé vérifie cette valeur.

| P95 avec affichage en ms | Campagne 1 | Campagne 2 | Campagne 3 | Médiane des variations |
|---|---:|---:|---:|---:|
| Natif | 4,88 → 8,77 | 2,67 → 5,66 | 6,82 → 61,40 | +112,3 % |
| Portable | 4,19 → 9,80 | 18,15 → 26,64 | 12,09 → 15,21 | +46,7 % |

Le P95 avec affichage augmente dans les six paires. Le pire appel natif atteint 216,5 ms. Sans affichage, les écarts médians au P95 sont de −16,3 % en natif et −7,1 % en portable, avec une forte dispersion. Dans les deux cas, la médiane des temps de commande augmente.

Le même texte a été rejoué directement par les workers extraits des paquets, trois fois 1 000 mesures après vingt échauffements. Avec `disp`, la variation médiane du P95 est de +2,8 % en natif et −4,9 % en portable avec l’opération `run`. Sur le chemin court `chartSource` utilisé pour les sections avec prise en charge des figures, les variations sont de +5,8 % et +2,2 %. L’ampleur de la hausse dans VS Code n’est donc pas reproduite par le worker isolé. Le chemin de commande comprend notamment la résolution du projet, le rafraîchissement du canal de sortie et les notifications des variables. Leurs contributions individuelles restent à mesurer. La taille des échantillons et l’ordonnancement de VS Code limitent la précision des P95 locaux.

Le [test de rendu](../extension/test/render.cjs) utilise les quatre paquets Windows et portable sous Edge 159 à 1 300 × 820 avec un adaptateur commun et une interface VS Code simulée. Il contrôle les figures courbes, trajectoires 3D, compositions et surfaces. Le rapport sépare le traitement synchrone et le délai jusqu’à deux rafraîchissements. Les deux signaux de fermeture `DisposableStore` et `MessagePortProtocolServer` ont aussi été observés après les essais de commande portable 0.56. Voir les [limites de la recette](architecture-057.md).

## Détail des workers

Les flèches indiquent 0.56 → 0.57. Les valeurs sont des médianes de quantiles. Les maxima sont les pires appels observés par version sur les trois campagnes.

| Worker en µs | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 46 → 46 | +0,0 % | 71 → 66 | −2,4 % | −0,6 % | 3036 → 2951 |
| WebAssembly SIMD · Puissance matricielle | 43 → 43 | +0,0 % | 65 → 62,05 | +2,4 % | −8,5 % | 749 → 775 |
| WebAssembly SIMD · SVD fixe | 45 → 45 | +0,0 % | 66,05 → 67 | +0,0 % | +3,6 % | 778 → 966 |
| WebAssembly SIMD · Produit à trois bandes variables | 246 → 235,5 | −0,9 % | 358 → 347 | −2,3 % | −8,7 % | 5688 → 5415 |
| WebAssembly SIMD · FFT complexe 997 | 119 → 118 | −0,6 % | 234,1 → 222 | −4,8 % | −8,7 % | 8363 → 1,361e+04 |
| WebAssembly SIMD · Trois colonnes variables à droite | 182 → 168,5 | −5,2 % | 279 → 261 | −4,3 % | −7,0 % | 5453 → 2768 |
| Windows x64 · Produit 256 × 256 | 46 → 47 | +0,0 % | 76 → 74 | +0,0 % | +2,8 % | 6184 → 6358 |
| Windows x64 · Puissance matricielle | 46 → 46 | +0,0 % | 68 → 68,05 | +0,1 % | +3,1 % | 1797 → 757 |
| Windows x64 · SVD fixe | 45 → 45 | +0,0 % | 70 → 65 | −5,2 % | +1,9 % | 584 → 470 |
| Windows x64 · Produit à trois bandes variables | 417,5 → 404 | −3,2 % | 559 → 552 | −3,1 % | +1,1 % | 4734 → 4190 |
| Windows x64 · FFT complexe 997 | 146 → 142 | −2,7 % | 240,1 → 234 | −0,8 % | −1,6 % | 2044 → 5609 |
| Windows x64 · Trois colonnes variables à droite | 415 → 403,5 | −2,5 % | 587 → 579,1 | −3,0 % | +4,3 % | 5635 → 1,228e+04 |
| Linux x64 · Produit 256 × 256 | 28 → 27 | −4,2 % | 57 → 56 | −1,8 % | −11,0 % | 1790 → 1745 |
| Linux x64 · Puissance matricielle | 31 → 31 | +0,0 % | 50 → 48,05 | −3,9 % | −9,5 % | 581 → 610 |
| Linux x64 · SVD fixe | 25 → 31 | +0,0 % | 46,05 → 48 | +0,2 % | −7,0 % | 619 → 531 |
| Linux x64 · Produit à trois bandes variables | 282 → 276,5 | −2,0 % | 351 → 341 | −2,9 % | −1,3 % | 2187 → 1579 |
| Linux x64 · FFT complexe 997 | 143 → 139 | −5,1 % | 196 → 187 | −4,6 % | −7,7 % | 2638 → 1205 |
| Linux x64 · Trois colonnes variables à droite | 229 → 218 | −4,8 % | 293 → 274 | −6,3 % | −8,0 % | 8502 → 6184 |
| Linux ARM64 · Produit 256 × 256 | 54 → 54 | +0,0 % | 72 → 75 | +4,2 % | +19,2 % | 1973 → 1767 |
| Linux ARM64 · Puissance matricielle | 55 → 54 | +0,0 % | 69 → 67 | −2,9 % | −6,7 % | 1317 → 1238 |
| Linux ARM64 · SVD fixe | 53 → 53 | +0,0 % | 65 → 65,05 | +0,1 % | −2,5 % | 671 → 544 |
| Linux ARM64 · Produit à trois bandes variables | 406 → 388 | −4,5 % | 494 → 488 | −1,2 % | +0,2 % | 1690 → 2544 |
| Linux ARM64 · FFT complexe 997 | 251 → 242 | −4,2 % | 312 → 303 | −2,9 % | −6,1 % | 1850 → 1239 |
| Linux ARM64 · Trois colonnes variables à droite | 332,5 → 331 | −1,7 % | 411 → 405 | −0,8 % | −0,5 % | 5401 → 3644 |
| macOS Intel · Produit 256 × 256 | 161 → 163 | −0,7 % | 248 → 246 | −0,8 % | −3,6 % | 8474 → 1,526e+04 |
| macOS Intel · Puissance matricielle | 198 → 194,5 | −0,9 % | 485,3 → 465 | +0,9 % | −9,4 % | 2,249e+04 → 2,34e+04 |
| macOS Intel · SVD fixe | 197,5 → 195 | +0,6 % | 458,1 → 460,3 | +4,1 % | −2,0 % | 7,4e+04 → 1,616e+04 |
| macOS Intel · Produit à trois bandes variables | 806 → 771 | −4,8 % | 1359 → 1325 | −4,9 % | −2,3 % | 1,878e+04 → 8066 |
| macOS Intel · FFT complexe 997 | 629 → 592 | −5,4 % | 924,1 → 878,4 | −4,4 % | −12,3 % | 8295 → 5483 |
| macOS Intel · Trois colonnes variables à droite | 861 → 807 | −5,7 % | 1491 → 1371 | −4,3 % | −5,6 % | 7,31e+04 → 3,926e+04 |
| macOS Apple Silicon · Produit 256 × 256 | 24 → 24 | +0,0 % | 106 → 92 | −0,9 % | −12,1 % | 1270 → 2307 |
| macOS Apple Silicon · Puissance matricielle | 26 → 26 | +0,0 % | 87 → 88,05 | −4,0 % | +5,2 % | 2444 → 989 |
| macOS Apple Silicon · SVD fixe | 25 → 24 | +0,0 % | 64 → 66 | +2,4 % | −5,0 % | 2251 → 593 |
| macOS Apple Silicon · Produit à trois bandes variables | 184 → 181 | −2,8 % | 613 → 574,2 | −5,5 % | −1,7 % | 3430 → 2928 |
| macOS Apple Silicon · FFT complexe 997 | 117 → 109 | −8,0 % | 324 → 284 | −8,8 % | −6,3 % | 1940 → 1586 |
| macOS Apple Silicon · Trois colonnes variables à droite | 149 → 143 | −4,0 % | 467,2 → 448 | −4,1 % | −4,8 % | 2430 → 6251 |

## Reproduction et provenance

Les paquets viennent des builds [0.56](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51028188713) et [0.57](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51038226922). Les cinq jobs natifs ont exécuté les tests du moteur et du repli WebAssembly. GitHub n’a pas attribué de machine à temps au job Apple Silicon de compilation, puis à celui de la campagne 1. Seuls ces deux jobs ont été relancés. Aucun échantillon de performance n’avait été recueilli lors des tentatives annulées. Le [contrôle MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51038226842) utilise ses propres constructions du [même commit](https://github.com/MariusYvard/matlab-free-vscode/commit/702fc1c7861bcdadd9743a983f38841925c5215f).

Le [workflow de comparaison](../.github/workflows/native-pairs.yml) définit les paramètres, les commandes et les versions attendues. Reprendre les artefacts des campagnes [1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51042138011), [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51042217959) et [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51042311016). Les séries brutes, les machines, les identifiants des workflows et les empreintes des fichiers sources sont conservés dans le JSON du rapport. Les quantiles sont interpolés linéairement au rang `(n − 1) × p / 100`. Aucune exclusion de valeur extrême.

| VSIX | SHA-256 |
|---|---:|
| matlab-free-vscode-0.57.0.vsix | f308678e959a145015e30787fde158a0295b7a1c8d9f78ec58602901b2b5f8d0 |
| matlab-free-vscode-darwin-arm64-0.57.0.vsix | 9c16e3dedfbdced8b7b79d26cb1f00161041ac94bd01c0efb87da1d3dc3a2cce |
| matlab-free-vscode-darwin-x64-0.57.0.vsix | a90236f5503330922c00cf41622eeab5c701b7267acc1dfdd53016f459a2e98b |
| matlab-free-vscode-linux-arm64-0.57.0.vsix | 25b384f4a84d3363849bd1c12853ca3557665a39f3d2f11103bad609b8636523 |
| matlab-free-vscode-linux-x64-0.57.0.vsix | 81b80b469350cbb23f8478ef1a16b9d7912839036c6c1a21ebbb45df0c32ff63 |
| matlab-free-vscode-win32-x64-0.57.0.vsix | 5c3cc1e3288379220b7be0dc35737176916d91c92d8032a106cfdd829f768c88 |

## Six priorités proposées pour la 0.58

1. Décomposer la commande avec `disp` dans VS Code, chronométrer le canal de sortie et les mises à jour de variables, puis comparer une sortie groupée à la sortie actuelle sans perdre de lignes.
2. Isoler les FFT 4 096 réelles et complexes dans le processus Rust, alterner les deux chemins sur chaque processeur et fixer le seuil à partir de mesures indépendantes des tubes.
3. Étendre les produits incrémentaux aux changements moins localisés en limitant les préparations de A. Contrôler les cas refusés, les copies et la mémoire du processus enfant.
4. Reproduire les fermetures AgentHost et les échecs intermittents de débogage dans une fenêtre réutilisée. Tester l’ordre des réponses et la libération des ressources.
5. Élargir la lecture et l’écriture MAT v7.3 sans densification obligatoire, puis la résolution de classes et les tests sur projets réels.
6. Mesurer la simulation à horizon variable, étendre les événements multirates et comparer les pertes et résidus à davantage de réseaux de référence.
