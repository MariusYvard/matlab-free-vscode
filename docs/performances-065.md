# Performances et qualification 0.65.0 · révision 2 du 29 décembre 2026

[Guide](version-065.md) · [Rapport interactif](performances-065.html) · [Index des mesures](benchmark-065.json) · [Données brutes gzip](benchmark-065.json.gz) · [Référence 0.64](performances-064.md)

[Compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52328662644) · [MathWorks](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52328662630) · [Compilation croisée](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52328661902) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52342923872) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52343035976) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52343055717)

## Périmètre et méthode

Les trois campagnes comparent les VSIX du [build 0.64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51390518676) et de la [révision fonctionnelle 0.65](https://github.com/MariusYvard/matlab-free-vscode/commit/20e59d5fe348d8187284cf8b7295ac58b69d1384). Les trois exécutions utilisant le même identifiant de plateforme peuvent être attribuées à des machines différentes. Chaque paire A et B partage un runner. Les cinq plateformes natives sont mesurées directement. WebAssembly SIMD est mesuré sur Windows. Pour les contrôles historiques [0.63](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51355515536), deux versions de Node sont exécutées sur chacun des trois runners Windows. La branche publique sert à la construction et à la qualification. Aucune publication Marketplace ne fait partie de la livraison.

Le rapport rassemble 8 777 séries comparées et 8 655 880 valeurs de chronométrage ou de télémétrie, certaines réutilisées entre les vues. Les campagnes conservent les maximums et les observations défavorables. Les artefacts sont contrôlés par leur SHA-256, puis les moteurs par leur propre empreinte. Les tests de matrices et FFT vérifient les trames MFM1 hors chronométrage. Une égalité entre versions n’établit pas à elle seule une égalité avec MATLAB. Les profils ne sont pas un test de débit en concurrence. Le protocole et les variantes sont détaillés dans [calcul](calcul-065.md).

Pour un scénario, on calcule le percentile de chaque série par interpolation linéaire entre rangs puis la variation 100 × (B / A − 1) sur chaque paire. Les pourcentages des tableaux sont les médianes de ces variations. Les durées sont les médianes des percentiles de campagne, sauf la colonne Maximum qui retient les deux pointes absolues. Les durées A → B sont dans l’ordre 0.64 puis 0.65 sauf mention contraire. Une variation négative indique une durée plus courte. Les décomptes de gains sur les maxima utilisent les trois ratios par paire. Les tableaux ne donnent pas de seuil de significativité statistique. Les premiers gestes et chargements n'ont qu'une observation par passage.

## Bilan chiffré

Sur les workers, 19 sur 36 médianes et 22 sur 36 P95 diminuent. Le protocole court des matrices et FFT fait ressortir 208 sur 360 P95 et 208 sur 360 P99 plus courts. Sur les contrôles longs, les P95 diminuent dans 36 sur 48 cas. Les comptes incluent les variations faibles. Il est préférable de lire les évolutions par plateforme, par taille et par chemin de calcul.

### Workers

| Édition | Cas | P50 ↓ | P90 ↓ | P95 ↓ | P99 ↓ | Max ↓ | P95 ↓ 3/3 | P95 ↑ 3/3 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 6 | 1 | 3 | 3 | 5 | 1 | 2 | 1 |
| Windows x64 | 6 | 3 | 5 | 3 | 0 | 5 | 2 | 0 |
| Linux x64 | 6 | 2 | 5 | 3 | 2 | 4 | 3 | 0 |
| Linux ARM64 | 6 | 3 | 4 | 3 | 2 | 2 | 2 | 1 |
| macOS Intel | 6 | 6 | 4 | 5 | 5 | 3 | 3 | 0 |
| macOS Apple Silicon | 6 | 4 | 3 | 5 | 4 | 1 | 1 | 1 |

### Produits et FFT · série historique

| Édition | Cas | P50 ↓ | P90 ↓ | P95 ↓ | P99 ↓ | Max ↓ | P95 ↓ 3/3 | P95 ↑ 3/3 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 60 | 29 | 30 | 34 | 39 | 36 | 23 | 16 |
| Windows x64 | 60 | 44 | 33 | 29 | 28 | 29 | 12 | 6 |
| Linux x64 | 60 | 45 | 40 | 41 | 41 | 36 | 14 | 5 |
| Linux ARM64 | 60 | 28 | 33 | 26 | 27 | 32 | 10 | 11 |
| macOS Intel | 60 | 39 | 36 | 40 | 39 | 37 | 17 | 5 |
| macOS Apple Silicon | 60 | 49 | 43 | 38 | 34 | 36 | 21 | 6 |

### Appels directs anciens

| Édition | Cas | P50 ↓ | P90 ↓ | P95 ↓ | P99 ↓ | Max ↓ | P95 ↓ 3/3 | P95 ↑ 3/3 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 13 | 6 | 4 | 6 | 5 | 8 | 2 | 2 |
| Windows x64 | 11 | 6 | 7 | 5 | 6 | 8 | 1 | 1 |
| Linux x64 | 11 | 5 | 7 | 6 | 9 | 7 | 4 | 0 |
| Linux ARM64 | 11 | 6 | 6 | 4 | 6 | 7 | 3 | 2 |
| macOS Intel | 11 | 6 | 8 | 5 | 6 | 7 | 1 | 1 |
| macOS Apple Silicon | 11 | 4 | 4 | 4 | 6 | 2 | 2 | 3 |

### Séries longues

| Édition | Cas | P50 ↓ | P90 ↓ | P95 ↓ | P99 ↓ | Max ↓ | P95 ↓ 3/3 | P95 ↑ 3/3 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 8 | 4 | 5 | 6 | 6 | 6 | 4 | 0 |
| Windows x64 | 8 | 8 | 7 | 8 | 7 | 6 | 6 | 0 |
| Linux x64 | 8 | 7 | 7 | 6 | 6 | 6 | 4 | 0 |
| Linux ARM64 | 8 | 6 | 7 | 4 | 4 | 6 | 3 | 1 |
| macOS Intel | 8 | 7 | 6 | 6 | 8 | 4 | 5 | 0 |
| macOS Apple Silicon | 8 | 7 | 6 | 6 | 5 | 5 | 5 | 0 |



## Références et limites

- **Compilation et tests.** 511 tests Rust contre 479 en 0.64. Les cinq éditions natives passent chacune 219 tests Node. Le portable en passe 216 contre 213, les trois cas supplémentaires étant propres à la reprise native. Les suites Windows rejouées avec Node 26.15.1 sur les moteurs extraits retrouvent ces comptes. Au premier essai isolé, le répertoire interop manquait et les deux tests d’export CSV par lien physique échouaient dans le bac à sable. Le rejeu complet dans les profils de recette Windows avec les fichiers de test requis réussit.
- **Historique.** 412 sorties sur 412 et 95 978 valeurs par mode dans le contrôle de référence. Les paquets extraits rejouent les contrôles en WASM, natif et automatique. Les scripts de reprise incluent 1 100 mutations avec graphes mixtes.
- **Calcul scientifique.** Les 33 sorties de la 0.64 sont conservées. Les 60 nouvelles sorties de [library065](../test/parity/library065_cases.m) représentent 236 valeurs. Sept tableaux de diagonales sont égaux aux références. Les [48 fonctions statistiques et de signal](toolbox-065.md) ajoutent 72 sorties pour 272 valeurs, avec un écart absolu maximal de 9,095 × 10⁻¹³ face à MATLAB R2025b. Le [catalogue](couverture-065.md) distingue les sondes génériques des [477 observations portant sur 336 noms](signatures-065.md).
- **Simulink et Simscape.** Les 603 valeurs du filtre déclenché sont identiques. Les 25 025 valeurs et 6 000 mesures énergétiques de la 0.64 restent contrôlées. Les deux réseaux de joule065 comptent 32 032 valeurs comparées et 11 000 mesures dérivées. Le scénario des 13 blocs Simulink ajoute 910 valeurs identiques dont 65 instants. Les quatre opérateurs de mesure physique ne disposent que de tests Rust dédiés. Voir les [limites de l’inventaire](blocs-065.md).
- **Incidents.** Le [premier essai](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52326049822) utilisait un format d’enregistrement refusé par Simulink. Le [deuxième essai](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52327303212) a révélé la sérialisation de Polynomial sous Polyval avec Coefs. La correction est vérifiée par rejeu du SLX et par le nouveau workflow. Des tâches macOS sans runner disponible ont nécessité une reprise. La compilation croisée ne remplace pas l’exécution sur Apple Silicon.

## Figures et expérience VS Code

Les [bancs graphiques](figures-065.md) mesurent la réception des données, les changements de grille et d’altitude et les gestes sur une et deux vues. Les traitements synchrones et les délais de rafraîchissement du navigateur sont distincts. Trois passages par version et moteur utilisent des profils Windows dédiés de VS Code. S’ajoutent deux profils de vérification scientifique des 72 calculs et des vues. Un signal de non-réponse de l’hôte apparaît au démarrage du premier profil natif 0.65. Le journal signale le retour à l’état réactif avant la vérification du moteur. Les douze profils comparatifs se terminent avec le code 0, sans retrait de ce passage. Le bouton Simuler est contrôlé sur le modèle à deux réseaux dans le profil portable. Le lecteur NVDA ne fait pas partie des contrôles réalisés.

Les variations de P95 du traitement synchrone portent sur une vue, en µs. Les deux contrôles face à la 0.64 conservent leurs trois passages respectifs. Le test face à la première 0.65 isole le changement de version de la galerie. Une paire de rappels de rafraîchissement ne prouve pas l’instant physique d’affichage.

| Plateforme | A | Chargement | Grille XY | Altitude Z | Premier geste | Rotation |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 0.64 | 4,22e+04 → 4,64e+04 (+6,7 %) | 6900 → 2200 (-68,1 %) | 6650 → 2425 (-59,4 %) | 300 → 400 (+33,3 %) | 200 → 200 (+0,0 %) |
| WebAssembly SIMD | 0.64 contrôle | 4,57e+04 → 3,72e+04 (-11,8 %) | 7100 → 2825 (-57,7 %) | 6750 → 2925 (-53,0 %) | 500 → 400 (-20,0 %) | 225 → 200 (+0,0 %) |
| WebAssembly SIMD | 0.65 initiale | 4,09e+04 → 3,73e+04 (-9,6 %) | 8250 → 2775 (-62,6 %) | 2575 → 3425 (+16,5 %) | 600 → 500 (-28,6 %) | 200 → 200 (+0,0 %) |
| Windows x64 | 0.64 | 4,38e+04 → 4,27e+04 (+0,5 %) | 6625 → 2325 (-64,9 %) | 6650 → 2625 (-61,7 %) | 300 → 400 (-0,0 %) | 200 → 200 (+0,0 %) |
| Windows x64 | 0.64 contrôle | 3,75e+04 → 3,86e+04 (+13,1 %) | 6900 → 2775 (-60,9 %) | 6500 → 2950 (-54,4 %) | 400 → 400 (-0,0 %) | 200 → 200 (+0,0 %) |
| Windows x64 | 0.65 initiale | 3,8e+04 → 3,8e+04 (+3,5 %) | 8000 → 2825 (-68,1 %) | 3800 → 3250 (-25,7 %) | 400 → 700 (+75,0 %) | 200 → 200 (-11,1 %) |


## Matrices de 256 lignes après une édition

On modifie A(1,1) à chaque appel et on calcule C=A×B. Le carré 256³ contient 65 536 coefficients par matrice. La [première livraison](https://github.com/MariusYvard/matlab-free-vscode/commit/e9d28943fb3b4edfd79db3b451d3c04f699541fe) acceptait au plus 32 768 coefficients à gauche et 16 384 à droite et en sortie pour le réemploi. La révision 2 accepte 65 536 par tampon, soit au plus 3 Mio au total pour ces réserves contre 1 Mio auparavant. Le coût concerne uniquement une session ayant effectivement mis en réserve les trois tableaux de cette taille. La mémoire des matrices actives, des alias, des panneaux réels et des autres caches est distincte.

Quand la génération est vérifiée et le tampon privé, le moteur répare le coefficient modifié et la ligne de sortie. Il garde l’ordre de sommation, contrôle la capacité réelle de l’allocation et abandonne la réutilisation si un alias détient encore le tampon. La dernière position est 65 535 en indexation à partir de zéro, valeur maximale d’une trace sur 16 bits.

Durées en µs. Les deux premières colonnes chiffrées comparent la 0.64 à la révision 2 sur 120 et 2 000 appels. Les suivantes comparent la première 0.65 à la révision 2 sur 2 000 appels. La mesure exclut la relecture MFM1. Chaque couple de trames complètes est comparé octet par octet.

| Plateforme | Δ P95 court / 64 | Δ P95 long / 64 | P50 / initiale | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | -48,5 % | -51,9 % | 104,7 → 43,7 (-58,3 %) | 115,5 → 49,7 (-57,0 %) | 126,6 → 62,1 (-51,7 %) | 151 → 86,3 (-44,9 %) | 663,1 → 218,9 |
| Windows x64 | -81,1 % | -76,1 % | 609,9 → 108,3 (-86,5 %) | 679,7 → 157,2 (-76,0 %) | 707,2 → 164,9 (-74,8 %) | 740,7 → 217,3 (-70,7 %) | 1363 → 452,7 |
| Linux x64 | -40,7 % | -80,7 % | 628,1 → 128,9 (-80,8 %) | 766,8 → 153,9 (-81,4 %) | 797,9 → 164,7 (-80,3 %) | 859,9 → 206,3 (-76,4 %) | 1719 → 632 |
| Linux ARM64 | -26,5 % | -70,3 % | 536,4 → 168,5 (-68,9 %) | 647,1 → 183,1 (-71,7 %) | 656,4 → 192,5 (-70,7 %) | 680,5 → 223,7 (-68,9 %) | 930,3 → 332,6 |
| macOS Intel | -43,2 % | -41,9 % | 678,1 → 405,9 (-41,8 %) | 809,2 → 493,4 (-42,2 %) | 864,6 → 527,9 (-41,5 %) | 1319 → 652,4 (-45,5 %) | 8715 → 8531 |
| macOS Apple Silicon | -50,7 % | -52,4 % | 366,3 → 160,3 (-55,5 %) | 657,5 → 331,8 (-49,5 %) | 734,9 → 369,5 (-49,7 %) | 1039 → 589,9 (-43,2 %) | 9267 → 2667 |

### Les trois paires Linux, P95 en µs

| Plateforme | Campagne | 0.64 → R2 court | 0.64 → R2 long | 0.65 initiale → R2 long |
|---|---:|---:|---:|---:|
| Linux x64 | 1 | 162,7 → 96,59 (-40,7 %) | 833,9 → 134,5 (-83,9 %) | 727,2 → 116,4 (-84,0 %) |
| Linux x64 | 2 | 337,5 → 157,1 (-53,5 %) | 779,5 → 186,3 (-76,1 %) | 797,9 → 193,1 (-75,8 %) |
| Linux x64 | 3 | 235,9 → 149 (-36,9 %) | 843,6 → 163,2 (-80,7 %) | 835 → 164,7 (-80,3 %) |
| Linux ARM64 | 1 | 257,5 → 189,3 (-26,5 %) | 692 → 223,7 (-67,7 %) | 693,6 → 208,6 (-69,9 %) |
| Linux ARM64 | 2 | 257,2 → 185,4 (-27,9 %) | 660,1 → 189,9 (-71,2 %) | 655,8 → 187,2 (-71,5 %) |
| Linux ARM64 | 3 | 245,7 → 186 (-24,3 %) | 651,8 → 193,7 (-70,3 %) | 656,4 → 192,5 (-70,7 %) |

### Allocations et défauts de page en processus

Deux compilations Rust Linux utilisent la [même sonde](../core/examples/alloc065.rs) sur les sources des deux révisions. Pour chaque série de 500 appels après 20 échauffements, le compteur mesure les requêtes à l’allocateur global pendant Session.run, hors lecture du résultat. Le total demandé inclut les réallocations et diffère de la mémoire résidente. Les défauts mineurs sont les différences du champ minflt de /proc/self/stat, avec les lectures de la sonde. Ce profil séparé ne chronomètre pas les paquets distribués.

| Session | Allocations / appel | Octets / appel | Défauts / 500 | P95 µs |
|---|---:|---:|---:|---:|
| Linux x64 · 32 | 48 → 48 | 19323 → 19323 | 0 → 0 | 5,013 → 4,921 |
| Linux x64 · 128 | 51 → 51 | 160689 → 160689 | 0 → 0 | 16,69 → 16,474 |
| Linux x64 · 192 | 54 → 51 | 1516617 → 336817 | 54000 → 0 | 392,807 → 28,918 |
| Linux x64 · 256 | 54 → 51 | 2675785 → 578481 | 96000 → 0 | 682,491 → 59,662 |
| Linux x64 · FFT 1025 | 38 → 38 | 4659 → 4659 | 0 → 0 | 13,311 → 11,868 |
| Linux ARM64 · 32 | 48 → 48 | 19323 → 19323 | 0 → 0 | 4,44 → 4,456 |
| Linux ARM64 · 128 | 51 → 51 | 160689 → 160689 | 0 → 0 | 20,095 → 20,718 |
| Linux ARM64 · 192 | 54 → 51 | 1516617 → 336817 | 54000 → 0 | 307,3 → 44,509 |
| Linux ARM64 · 256 | 54 → 51 | 2675785 → 578481 | 96000 → 0 | 528,375 → 86,85 |
| Linux ARM64 · FFT 1025 | 38 → 38 | 4659 → 4659 | 0 → 0 | 24,79 → 25,086 |

Les six paires Linux montrent 2 675 785 → 578 481 octets demandés par appel sur 256³, soit 2 Mio et 152 octets de moins. Les défauts mineurs passent de 96 000 à zéro sur 500 appels dans chaque paire. Ces observations coïncident avec la baisse du P95 des VSIX. Le dépassement du plafond explique les copies évitables. La 0.64 possédait déjà ces plafonds. Le seul constat du seuil ne suffit donc pas à expliquer la différence de latence initiale entre 0.64 et 0.65. Les fluctuations du système, le placement des pages et la stratégie de l’allocateur ne sont pas isolés individuellement. Les produits complets sans réemploi et les commandes fixes du worker ne mesurent pas cette édition.
## Node.js 26.15.1

La [version stable](https://nodejs.org/en/download/current) vérifiée les 28 et 29 décembre 2026 est 26.15.1 LTS. Les distributions alpha sont exclues. Variations médianes de P95 de 0.64 à la révision 2 sous cette version, trois paires de 2 000 appels par édition. Le test des fichiers extraits sous Windows contrôle aussi la sélection du worker. La version Node intégrée à VS Code est indépendante.

| Édition | 32³ | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 3 lignes | FFT 1 025 R | FFT 997 C | FFT 4 096 C |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | +5,8 % | -50,6 % | -58,4 % | -78,0 % | -33,5 % | +1,6 % | +1,7 % | +0,0 % |
| Windows x64 | -1,3 % | -76,4 % | +3,9 % | +6,0 % | -6,7 % | -0,4 % | -1,5 % | -18,6 % |
| Linux x64 | -7,2 % | -81,6 % | -3,5 % | -5,1 % | -6,2 % | +3,5 % | -3,5 % | +4,9 % |
| Linux ARM64 | -4,0 % | -70,6 % | -1,2 % | -0,2 % | +1,1 % | +0,7 % | -0,7 % | +7,7 % |
| macOS Intel | +0,4 % | -40,4 % | -18,2 % | -18,8 % | -10,8 % | -0,3 % | -1,8 % | -0,4 % |
| macOS Apple Silicon | -9,0 % | -53,1 % | -21,3 % | -16,9 % | -6,4 % | +1,2 % | -1,3 % | +1,4 % |

## Régressions restantes

Liste des P95 en hausse sur les trois machines ou passages dans les contrôles longs et les workers. Les faibles écarts restent visibles. Une série sans hausse systématique peut comporter un pic isolé.

| Cible | Banc | Cas | Δ P95 | Δ P99 | Pointes µs |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD | Worker | Produit 256 × 256 | +1,6 % | +12,6 % | 2357 → 2299 |
| Linux ARM64 | Long | shape-384x64x32 | +19,1 % | +0,8 % | 360,8 → 284,8 |
| Linux ARM64 | Worker | SVD fixe | +1,7 % | +20,7 % | 603 → 613 |
| macOS Apple Silicon | Worker | Produit 256 × 256 | +3,2 % | +11,5 % | 1359 → 1234 |


### Produit 384 × 64 × 32 sous Linux ARM64

Le P95 des séries longues sous Node 24 augmente de 19,1 % par rapport à la 0.64, malgré une médiane en baisse de 28,5 %. Le comparatif avec la première 0.65 montre aussi une hausse du P95 de 65,8 % sur les trois ratios, avec un gain sur un hôte et deux pertes. Sous Node 26.15.1 le P95 de la paire 0.64 et révision 2 baisse de 1,2 %. Ce résultat ne remplace pas celui de Node 24.

Le [banc](../test/perf/kernels056.cjs) alterne le premier moteur et inverse l’ordre toutes les douze paires. Pour isoler l’effet du rang dans chaque paire, on reprend les temps bruts **après** les 500 appels de chauffe, en conservant la parité et l’inversion depuis le premier appel. Chaque colonne conditionnelle retient les observations du rang indiqué. La durée inclut la communication avec le processus natif et exclut la relecture. Le seuil descriptif de 150 µs permet de situer la masse de la queue par rapport aux 100 observations qui forment les 5 % les plus lents. Il n’intervient dans aucun calcul de percentile.

| Campagne · Node · base | Appels ≥ 150 µs sur 2 000 | P95 si premier (µs) | P95 si second (µs) |
|---|---:|---:|---:|
| 1 · v24.24.0 · 0.64 | 102 → 124 | 211,6 → 214,6 | 119,6 → 95,59 |
| 2 · v24.24.0 · 0.64 | 94 → 103 | 173,9 → 178,3 | 116,4 → 86,69 |
| 3 · v24.24.0 · 0.64 | 98 → 113 | 182,8 → 186 | 122,9 → 92,6 |
| 1 · v26.15.1 · 0.64 | 111 → 113 | 218,2 → 218,9 | 119,5 → 91,9 |
| 2 · v26.15.1 · 0.64 | 116 → 113 | 206,6 → 210,2 | 121,3 → 87,52 |
| 3 · v26.15.1 · 0.64 | 122 → 103 | 202,2 → 206,3 | 117,2 → 85,11 |
| 1 · v24.24.0 · 0.65 initiale | 101 → 100 | 215,3 → 214,3 | 85,72 → 83,94 |
| 2 · v24.24.0 · 0.65 initiale | 91 → 105 | 176,6 → 181 | 81,62 → 85,17 |
| 3 · v24.24.0 · 0.65 initiale | 96 → 108 | 208 → 209,6 | 80,44 → 82,93 |

Dans la comparaison 0.64 et révision 2 sous Node 24, le P95 augmente légèrement au premier rang et baisse nettement au second dans les trois campagnes. Le nombre de durées dépassant 150 µs passe de 94 ou 98 à plus de 100 sur deux hôtes. Le P95 agrégé bascule alors dans la partie lente de la distribution. Ce diagnostic établit une sensibilité au rang. Il ne permet pas de trancher entre ordonnancement du système, réveil des processus, moteur JavaScript et calcul. La régression reste ouverte.
### Contrôles courts en hausse répétée

Tous les P95 en hausse sur les trois passages de 120 appels après cinq échauffements, sans seuil de taille d’effet. Les suffixes full forcent l’éviction du cache, scan invalide la trace et auto conserve le choix automatique. Les délais des workers à commande identique et les carrés réédités à chaque appel mesurent des chemins distincts.

| Plateforme | Cas | Δ P50 | Δ P95 | Δ P99 | Pointes µs |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD | rows-3-full | +0,9 % | +1,8 % | -4,0 % | 534,4 → 555,9 |
| WebAssembly SIMD | rows-8-full | +0,7 % | +0,5 % | +2,5 % | 690,9 → 953,8 |
| WebAssembly SIMD | rows-16-full | +1,9 % | +3,8 % | +15,0 % | 491 → 723,3 |
| WebAssembly SIMD | rows-64-auto | +0,2 % | +0,5 % | -0,9 % | 802,1 → 806,6 |
| WebAssembly SIMD | dense | +0,7 % | +0,6 % | +7,0 % | 724,7 → 938,7 |
| WebAssembly SIMD | fft-315-complex | +2,8 % | +3,3 % | +12,3 % | 1914 → 93,8 |
| WebAssembly SIMD | fft-512-real | +5,0 % | +5,7 % | -1,4 % | 47,2 → 540,7 |
| WebAssembly SIMD | fft-1024-real | +5,8 % | +5,8 % | +4,1 % | 40,2 → 50,3 |
| WebAssembly SIMD | fft-1025-complex | +1,1 % | +1,5 % | -6,7 % | 210 → 94,5 |
| WebAssembly SIMD | fft-2048-real | +2,8 % | +2,8 % | +24,6 % | 34 → 37,1 |
| WebAssembly SIMD | spare-997-free | +3,2 % | +5,3 % | +0,6 % | 61,8 → 69,8 |
| WebAssembly SIMD | spare-997-held | +3,1 % | +2,9 % | -5,7 % | 52,5 → 55,3 |
| WebAssembly SIMD | spare-2048-free | +1,0 % | +2,6 % | +3,2 % | 34,9 → 33 |
| WebAssembly SIMD | spare-2048-held | +3,0 % | +3,5 % | +23,7 % | 36,9 → 37,5 |
| WebAssembly SIMD | axis-1 | +0,9 % | +5,3 % | -1,0 % | 149,6 → 137,5 |
| WebAssembly SIMD | axis-2 | -2,6 % | +1,9 % | +3,1 % | 187,1 → 210,7 |
| Windows x64 | rows-4-full | +4,6 % | +9,3 % | +6,6 % | 580,8 → 604,2 |
| Windows x64 | rows-8-full | +14,9 % | +6,2 % | -2,2 % | 511,6 → 543,5 |
| Windows x64 | rows-16-full | +0,3 % | +3,0 % | +2,3 % | 444,4 → 426,9 |
| Windows x64 | rows-48-full | -0,0 % | +5,4 % | +48,0 % | 375 → 493 |
| Windows x64 | fft-512-real | +0,3 % | +4,9 % | +65,2 % | 336,6 → 327,9 |
| Windows x64 | fft-1025-complex | +0,1 % | +10,3 % | +4,2 % | 153,4 → 170,5 |
| Linux x64 | rows-1-full | +23,2 % | +28,5 % | +25,0 % | 605,2 → 576,5 |
| Linux x64 | rows-4-full | -0,6 % | +2,1 % | +4,0 % | 397,7 → 681,6 |
| Linux x64 | fft-315-real | -0,3 % | +12,3 % | -1,1 % | 206,9 → 132,6 |
| Linux x64 | fft-512-real | +7,8 % | +13,4 % | +26,6 % | 162,3 → 276,3 |
| Linux x64 | fft-997-real | +0,4 % | +9,7 % | +161,8 % | 120 → 278,9 |
| Linux ARM64 | rows-1-auto | -16,5 % | +4,7 % | +3,4 % | 238,8 → 233,8 |
| Linux ARM64 | rows-1-full | +15,7 % | +20,5 % | +21,3 % | 427,6 → 440,5 |
| Linux ARM64 | rows-4-full | +1,4 % | +1,1 % | +3,7 % | 393,5 → 398,9 |
| Linux ARM64 | rows-8-full | +0,4 % | +0,6 % | -0,9 % | 354,4 → 395,4 |
| Linux ARM64 | rows-48-full | +1,0 % | +1,0 % | +4,2 % | 379,4 → 394,2 |
| Linux ARM64 | rows-64-auto | +1,6 % | +0,8 % | +2,5 % | 442,1 → 464,3 |
| Linux ARM64 | rows-64-full | +0,9 % | +0,7 % | +6,5 % | 402,6 → 514,2 |
| Linux ARM64 | fft-315-real | +5,0 % | +5,7 % | -46,9 % | 222,3 → 176,4 |
| Linux ARM64 | fft-315-complex | +5,0 % | +2,1 % | -5,7 % | 188,9 → 180 |
| Linux ARM64 | fft-1000-real | +0,4 % | +1,3 % | +94,3 % | 197,9 → 220,2 |
| Linux ARM64 | spare-997-free | -0,9 % | +2,1 % | +11,0 % | 222,4 → 210,4 |
| macOS Intel | rows-4-full | +3,5 % | +7,3 % | +2,3 % | 1341 → 3090 |
| macOS Intel | rows-16-full | +4,9 % | +5,0 % | -16,1 % | 6837 → 6056 |
| macOS Intel | rows-24-full | +6,9 % | +13,3 % | -11,0 % | 2,622e+04 → 4242 |
| macOS Intel | rows-32-full | +4,6 % | +4,5 % | +8,8 % | 1,698e+04 → 7778 |
| macOS Intel | fft-2048-complex | -1,9 % | +8,4 % | +19,3 % | 666,7 → 1975 |
| macOS Apple Silicon | shape-32x32x32 | -6,3 % | +15,3 % | -25,7 % | 261,8 → 350,6 |
| macOS Apple Silicon | rows-3-full | -0,8 % | +5,7 % | -6,5 % | 817,5 → 904,3 |
| macOS Apple Silicon | rows-64-auto | -0,8 % | +3,7 % | +42,4 % | 3797 → 5079 |
| macOS Apple Silicon | dense | +5,2 % | +6,3 % | -3,3 % | 8359 → 3590 |
| macOS Apple Silicon | fft-1025-complex | -1,3 % | +45,9 % | +0,4 % | 278,1 → 365,6 |
| macOS Apple Silicon | spare-997-free | -0,6 % | +24,3 % | +0,4 % | 207 → 242,3 |

### FFT réelle 1 025 et ramasse-miettes Node

Nombre d’appels parmi les vingt plus longs de chaque série qui chevauchent un événement GC enregistré par Node. Un chevauchement n’établit pas à lui seul une causalité.

| Édition | 0.64 / 60 | Révision 2 / 60 |
|---|---:|---:|
| Windows x64 | 60 | 53 |
| Linux x64 | 59 | 57 |
| Linux ARM64 | 58 | 57 |
| macOS Intel | 55 | 50 |
| macOS Apple Silicon | 44 | 39 |


## Coût des FFT, des workers et du transport

Valeurs en µs. Chaque colonne résume les médianes de campagne de la 0.65. Les tests à 1 200 itérations dans Rust isolent les plans et conservent les mêmes coefficients à l’entrée. Le coût des permutations de quatre voies n’est pas à ajouter au calcul d’un seul vecteur. Les nombres de réservations et d’octets proviennent du compteur d’allocations de l’expérience distincte fft063, qui ne couvre pas 1 025 points. Les essais sur les fenêtres Node conservent les valeurs extrêmes.

| Plateforme · N | Préparation | Dispersion | Collecte | Copie entrée | En place | Immuable | Copie sortie | Session | Alloc. | Octets demandés |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Windows x64 · 997 | 0,3 | 1,5 | 1,4 | 0,3 | 8,7 | 8,3 | 0,3 | 12,3 | 66.0 | 7266.0 |
| Windows x64 · 1025 | 0,3 | 1,6 | 1,4 | 0,2 | 6,5 | 6,4 | 0,3 | 9,5 | — | — |
| Windows x64 · 4096 | 1,4 | 6,3 | 5,7 | 1 | 8 | 8,6 | 1,3 | 13,5 | 71.0 | 7351.0 |
| Linux x64 · 997 | 0,451 | 2,184 | 1,943 | 0,355 | 11,57 | 11,72 | 0,481 | 14,88 | 66.0 | 7266.0 |
| Linux x64 · 1025 | 0,371 | 2,203 | 2,024 | 0,431 | 8,255 | 8,336 | 0,441 | 11,12 | — | — |
| Linux x64 · 4096 | 1,663 | 9,007 | 8,185 | 1,802 | 11,46 | 14,27 | 1,758 | 20,63 | 71.0 | 7351.0 |
| Linux ARM64 · 997 | 0,464 | 1,519 | 2,4 | 0,36 | 31,1 | 31,32 | 0,384 | 35,93 | 66.0 | 7266.0 |
| Linux ARM64 · 1025 | 0,424 | 1,552 | 2,496 | 0,32 | 21,85 | 21,85 | 0,336 | 24,37 | — | — |
| Linux ARM64 · 4096 | 1,816 | 6,576 | 9,608 | 1,904 | 29,57 | 28,86 | 1,648 | 36,99 | 71.0 | 7351.0 |
| macOS Intel · 997 | 0,577 | 3,015 | 4,313 | 0,657 | 13,21 | 13,35 | 1,025 | 20,26 | 66.0 | 7274.0 |
| macOS Intel · 1025 | 0,499 | 2,754 | 4,886 | 0,636 | 13,17 | 13,36 | 0,884 | 19,48 | — | — |
| macOS Intel · 4096 | 2,243 | 12,2 | 19,05 | 2,398 | 10,64 | 12,59 | 3,183 | 19,66 | 71.0 | 7359.0 |
| macOS Apple Silicon · 997 | 0,334 | 1,417 | 1,708 | 0,416 | 17,21 | 17,33 | 0,625 | 19,75 | 66.0 | 7274.0 |
| macOS Apple Silicon · 1025 | 0,6665 | 1,459 | 1,792 | 0,417 | 18,54 | 18,6 | 0,583 | 21,69 | — | — |
| macOS Apple Silicon · 4096 | 2,083 | 6,458 | 7,333 | 1,667 | 16,75 | 15,71 | 2,209 | 19,04 | 71.0 | 7359.0 |


### FFT 997 complexe dans le worker

Les six moteurs répondent à la commande à fréquence variable. Les étapes sont relevées dans 300 appels instrumentés. La dernière colonne représente le P95 des 1 000 commandes ordinaires de chaque campagne. Le trajet WASM reste dans le worker.

| Édition | Envoi | File | Préparation | Rust | IPC | Décodage | Retour | P95 global |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 15 | — | 3 | 61 | — | 3 | 22 | 164 |
| Windows x64 | 17 | 1 | 5 | 35 | 43 | 5 | 22 | 172 |
| Linux x64 | 21 | 1 | 7 | 60 | 49 | 7 | 29 | 221 |
| Linux ARM64 | 36 | 2 | 10 | 78 | 78 | 8 | 49 | 291 |
| macOS Intel | 113 | 4 | 13 | 100,5 | 179 | 13 | 120,5 | 838,3 |
| macOS Apple Silicon | 14 | 1 | 4 | 50 | 36 | 4 | 16 | 376,1 |


### FFT 4 096 complexe et lecture binaire

Protocole MFV2. La mesure de lecture part après le calcul. Chaque cellule compare la 0.64 et la 0.65 sur la même machine. Le temps hors Rust inclut le client, le transport et l’ordonnancement.

| Cible · P95 | Commande | Calcul Rust | Hors Rust | Lecture | Lecture Rust | Hors Rust |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 | 88,3 → 84,51 | 32,6 → 31,01 | 55,51 → 53,23 | 145,8 → 139,8 | 35,4 → 31,7 | 117,4 → 117,1 |
| Linux x64 | 96,35 → 96,46 | 43,82 → 42,56 | 57,57 → 57,33 | 92,07 → 92,97 | 6,05 → 6,434 | 86,76 → 88,32 |
| Linux ARM64 | 122,5 → 119,6 | 50,11 → 48,46 | 74,62 → 74,22 | 111,6 → 109 | 5,794 → 6,839 | 106,8 → 104,9 |
| macOS Intel | 564,3 → 555,1 | 139,9 → 130,7 | 444,7 → 471 | 1138 → 819 | 28,49 → 31,64 | 1110 → 795 |
| macOS Apple Silicon | 182,2 → 194,9 | 102,3 → 108,1 | 87,97 → 91,67 | 153,7 → 154,3 | 9,918 → 9,918 | 150,3 → 141,5 |


### Apple Silicon

Pour chacune des deux FFT sur la même machine ARM64, A est le paquet compilé nativement et livré. B est la compilation croisée depuis Intel. Les écarts d’arrondi sont autorisés pour cette expérience seulement avec une tolérance de 10⁻¹⁰ normalisée par max(1, |A|, |B|).

| N | Δ P50 | Δ P90 | Δ P95 | Δ P99 | Δ max | Écart absolu max | Écart normalisé max |
|---|---:|---:|---:|---:|---:|---:|---:|
| 997 | -0,7 % | -3,2 % | -1,8 % | +7,9 % | -55,0 % | 1,137e-12 | 9,095e-13 |
| 4096 | -1,1 % | -3,1 % | -1,4 % | -5,1 % | -47,5 % | 0 | 0 |


## Démarrage du worker et mémoire sur Windows

Les démarrages à froid correspondent à un worker neuf et à sa première opération. Le RSS représente la mémoire du processus Node. Les chiffres ne couvrent pas la mémoire privée du processus natif, celle du GPU ou toute la session de l’éditeur. Les phases de démarrage de VS Code ne sont pas assimilées à un démarrage à froid du moteur.

| Cible | P50 ms | P95 ms | P99 ms | Maximum ms | Avant Mio | Après 5 produits Mio |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 36,82 → 36,66 | 41,03 → 39,37 | 42,04 → 41,4 | 48,05 → 49,87 | 45,68 → 45,68 | 79,14 → 77,2 |
| Windows x64 | 34,91 → 34,59 | 37,67 → 35,46 | 38,42 → 35,47 | 46,78 → 42,49 | 45,96 → 46 | 60,04 → 59,98 |


## Sensibilité à la charge

Plages observées au début et à la fin de chaque contrôle long. La charge globale est la différence des compteurs CPU du système pendant chaque scénario. Les deux versions alternent dans l’intervalle. La mémoire libre ne renseigne pas sur les défauts de page.

| Cible | CPU % | Libre Gio | RSS Node Mio |
|---|---:|---:|---:|
| WebAssembly SIMD | 24,93 – 80,43 | 12,83 – 13,44 | 48,91 – 91,3 |
| Windows x64 | 23,87 – 61,74 | 13,06 – 13,45 | 44,35 – 69,04 |
| Linux x64 | 21,26 – 53,8 | 13,83 – 14,61 | 63,44 – 119,4 |
| Linux ARM64 | 24,62 – 53,38 | 14,31 – 14,72 | 60,7 – 117,8 |
| macOS Intel | 30,89 – 100 | 3,864 – 5,031 | 50,73 – 86,01 |
| macOS Apple Silicon | 34,82 – 100 | 0,1839 – 1,033 | 58,06 – 127,3 |

Pour les deuxième et troisième passages dans VS Code, les relevés toutes les deux secondes pendant les huit profils donnent une charge médiane de 74,46 % et un minimum de 6,916 Gio libres. Le premier passage ne possède pas cette instrumentation.

## Les huit contrôles à chaud

Les durées en µs correspondent aux médianes de trois percentiles, sauf les maxima qui indiquent les pointes absolues sur les trois séries. Les variations correspondent aux médianes de trois ratios appariés. La première colonne de variations conserve le protocole de 120 appels après cinq échauffements. Les suivantes utilisent 2 000 appels après 500 échauffements. Le portable utilise Node 24.24.0 pour la série longue. Les deux versions sont alternées et la séquence des contrôles longs est inversée entre campagnes.
### WebAssembly SIMD

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 32³ | +4,8 % | 8,9 → 6,7 (+4,5 %) | 13,7 → 14,81 (-1,5 %) | 26,62 → 25,3 (-5,0 %) | 2413 → 1095 |
| 256³ | -48,5 % | 104,3 → 43,3 (-58,2 %) | 121,1 → 58,2 (-51,9 %) | 146,8 → 83,91 (-42,8 %) | 344,9 → 840,7 |
| 384 × 64 × 32 | -60,9 % | 17,8 → 6,9 (-61,2 %) | 19,8 → 7,6 (-61,6 %) | 32,01 → 13,21 (-54,3 %) | 78,3 → 71,4 |
| 512 × 64 × 32 | -70,8 % | 21,8 → 7 (-68,5 %) | 26 → 8,305 (-68,1 %) | 41,11 → 23,3 (-52,9 %) | 319,6 → 75 |
| 3 lignes | -32,4 % | 26 → 16,9 (-36,0 %) | 39,9 → 28,5 (-27,6 %) | 54 → 39,71 (-25,8 %) | 355,2 → 710,2 |
| FFT 1 025 R | -0,7 % | 36,2 → 36,3 (+0,7 %) | 47,64 → 47,5 (+0,0 %) | 56 → 57,7 (+3,0 %) | 203,7 → 117,2 |
| FFT 997 C | -18,0 % | 24,8 → 25 (+0,5 %) | 32,1 → 31,11 (-3,1 %) | 49,3 → 48,2 (+4,0 %) | 105,1 → 109,8 |
| FFT 4 096 C | +3,3 % | 24,2 → 24,3 (+0,4 %) | 26,01 → 26,5 (+0,0 %) | 44,3 → 47,8 (-6,2 %) | 127,8 → 96,4 |

### Windows x64

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 32³ | +5,5 % | 33,2 → 32,5 (-2,1 %) | 55,81 → 54,91 (-1,1 %) | 67,4 → 73,26 (+0,8 %) | 281,8 → 218,6 |
| 256³ | -81,1 % | 569,5 → 107,1 (-86,1 %) | 642,9 → 156,6 (-76,1 %) | 698,7 → 216,7 (-70,7 %) | 1441 → 414,5 |
| 384 × 64 × 32 | -11,7 % | 48,3 → 35,8 (-26,4 %) | 87,22 → 70,41 (-21,8 %) | 116,7 → 112,8 (-1,8 %) | 166,7 → 194,4 |
| 512 × 64 × 32 | +6,2 % | 54,6 → 36,1 (-33,9 %) | 97,34 → 86,75 (-0,9 %) | 139,9 → 131,9 (-5,7 %) | 232,8 → 350,2 |
| 3 lignes | +0,9 % | 58,35 → 47,4 (-18,8 %) | 108,8 → 93,01 (-5,5 %) | 149,9 → 151,3 (-0,5 %) | 662,8 → 514,6 |
| FFT 1 025 R | -4,8 % | 39,1 → 38,9 (-0,5 %) | 52,81 → 52,31 (-1,0 %) | 112,1 → 69,3 (-1,3 %) | 213 → 259,7 |
| FFT 997 C | -8,1 % | 41,2 → 41,5 (-0,7 %) | 55,71 → 55,4 (-1,0 %) | 84,91 → 71,22 (-5,9 %) | 783,5 → 196,6 |
| FFT 4 096 C | -8,4 % | 45,35 → 44,4 (-2,1 %) | 75,1 → 60,01 (-20,1 %) | 153,7 → 73,2 (-45,2 %) | 413,2 → 334,4 |

### Linux x64

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 32³ | -1,8 % | 35,77 → 34,94 (-3,7 %) | 51,03 → 51,51 (-3,5 %) | 76,61 → 67,93 (-14,6 %) | 2903 → 2245 |
| 256³ | -40,7 % | 645,3 → 123,1 (-83,7 %) | 833,9 → 163,2 (-80,7 %) | 894,4 → 209,1 (-77,3 %) | 1926 → 2628 |
| 384 × 64 × 32 | -50,2 % | 64,64 → 42,61 (-30,1 %) | 140,4 → 94,97 (-25,9 %) | 199,4 → 185,1 (-7,2 %) | 384,2 → 899,6 |
| 512 × 64 × 32 | -15,7 % | 81,51 → 42,95 (-39,7 %) | 156,3 → 152,1 (-2,6 %) | 202,8 → 183,7 (-10,2 %) | 396,7 → 260,3 |
| 3 lignes | -9,4 % | 81,12 → 65,97 (-18,7 %) | 145,3 → 118,5 (-6,2 %) | 213 → 209,1 (-1,8 %) | 1394 → 1199 |
| FFT 1 025 R | +2,5 % | 47,21 → 45,3 (-1,8 %) | 70,84 → 71,99 (+1,6 %) | 97,34 → 94,45 (+2,2 %) | 294 → 310,5 |
| FFT 997 C | +4,5 % | 49,93 → 48,47 (+1,4 %) | 69,81 → 67,3 (+0,5 %) | 115,4 → 101,7 (-2,2 %) | 690,8 → 2230 |
| FFT 4 096 C | +14,4 % | 61,69 → 61,94 (-0,2 %) | 92,49 → 92,02 (-0,5 %) | 125,1 → 137,8 (+11,2 %) | 1740 → 340,1 |

### Linux ARM64

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 32³ | -5,8 % | 51,34 → 50,21 (-2,6 %) | 65,74 → 65,46 (-1,6 %) | 88,41 → 92,6 (-4,1 %) | 1238 → 1030 |
| 256³ | -26,5 % | 587,9 → 170,8 (-71,0 %) | 660,1 → 193,7 (-70,3 %) | 718,8 → 212,3 (-70,0 %) | 1134 → 1053 |
| 384 × 64 × 32 | +31,4 % | 100,8 → 74,8 (-28,5 %) | 136,5 → 174,8 (+19,1 %) | 212,4 → 214,2 (+0,8 %) | 360,8 → 284,8 |
| 512 × 64 × 32 | -1,7 % | 112,1 → 76,78 (-31,6 %) | 178,4 → 179,8 (+0,8 %) | 212 → 220,1 (-0,1 %) | 704,3 → 429,2 |
| 3 lignes | -6,0 % | 123,7 → 100,2 (-19,1 %) | 193,7 → 196,4 (+1,1 %) | 218,1 → 215,7 (+0,7 %) | 1216 → 855,2 |
| FFT 1 025 R | +8,5 % | 70,08 → 70,47 (+1,0 %) | 85,57 → 84,85 (+0,7 %) | 101,2 → 98,08 (+1,0 %) | 337,7 → 337,5 |
| FFT 997 C | -1,3 % | 80,25 → 81,23 (+0,2 %) | 98,09 → 96,79 (-1,4 %) | 112,5 → 127,6 (+13,4 %) | 295 → 315,2 |
| FFT 4 096 C | +0,6 % | 95,77 → 95,69 (-1,9 %) | 119,6 → 110,7 (-7,4 %) | 222,4 → 119,5 (-46,3 %) | 1173 → 753,7 |

### macOS Intel

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 32³ | -6,9 % | 124,8 → 124,4 (-1,2 %) | 198,2 → 199,8 (+1,1 %) | 300,5 → 269,8 (-5,7 %) | 2072 → 7904 |
| 256³ | -43,2 % | 563,5 → 320,6 (-43,1 %) | 776,8 → 470,6 (-41,9 %) | 1113 → 555,3 (-40,3 %) | 8499 → 1,042e+04 |
| 384 × 64 × 32 | -5,7 % | 271,5 → 199,3 (-26,9 %) | 391,9 → 342,5 (-20,0 %) | 560,6 → 459,2 (-19,9 %) | 1,874e+04 → 4217 |
| 512 × 64 × 32 | -22,8 % | 286,1 → 195,8 (-31,8 %) | 408,7 → 320 (-21,7 %) | 490,2 → 387,8 (-24,6 %) | 1930 → 686 |
| 3 lignes | -3,0 % | 188,7 → 164,9 (-14,2 %) | 310,6 → 264,4 (-14,9 %) | 398,3 → 397,8 (-11,5 %) | 1,419e+04 → 1,514e+04 |
| FFT 1 025 R | +10,4 % | 182,6 → 186,4 (+2,0 %) | 287,5 → 287,5 (-0,0 %) | 367,5 → 345,3 (-1,2 %) | 2144 → 7061 |
| FFT 997 C | -18,7 % | 206,9 → 203,6 (-0,3 %) | 328,9 → 324,1 (+4,7 %) | 638,2 → 630,8 (-16,5 %) | 2,091e+04 → 6,309e+04 |
| FFT 4 096 C | -5,9 % | 231,1 → 226,6 (-2,0 %) | 349,6 → 347,4 (-2,1 %) | 476,9 → 466,3 (-3,0 %) | 1367 → 2120 |

### macOS Apple Silicon

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 32³ | +15,3 % | 30,96 → 29,56 (-4,5 %) | 86,81 → 84,77 (-1,0 %) | 133 → 135,5 (+2,2 %) | 537,8 → 609,7 |
| 256³ | -50,7 % | 395,2 → 153,9 (-60,9 %) | 746,9 → 355,8 (-52,4 %) | 967,5 → 435,5 (-52,8 %) | 3015 → 2002 |
| 384 × 64 × 32 | -18,3 % | 63,81 → 46,88 (-26,5 %) | 187,9 → 152,1 (-16,9 %) | 287,2 → 300,5 (-9,0 %) | 3837 → 1012 |
| 512 × 64 × 32 | -17,4 % | 74,27 → 54,25 (-27,0 %) | 202,3 → 148 (-26,8 %) | 288,6 → 276,2 (-15,4 %) | 1681 → 2102 |
| 3 lignes | -6,0 % | 76,08 → 64,6 (-15,1 %) | 219,8 → 196,5 (-8,7 %) | 294,5 → 276,8 (-5,6 %) | 955,8 → 1308 |
| FFT 1 025 R | -11,4 % | 56,56 → 56,27 (-0,4 %) | 167,8 → 169,1 (+0,8 %) | 242,9 → 232,8 (+6,3 %) | 991,6 → 2218 |
| FFT 997 C | -12,1 % | 54,44 → 53,77 (+0,3 %) | 150,3 → 145,3 (-1,9 %) | 216,2 → 202,3 (-4,5 %) | 1120 → 951,1 |
| FFT 4 096 C | -5,5 % | 68,94 → 67,83 (-2,1 %) | 208,2 → 214,6 (+3,5 %) | 307,7 → 283,2 (+4,7 %) | 1666 → 1010 |


## Rôle de la compilation et de l’ordre des essais

Les colonnes indiquent les variations de P95, en pourcentage. Les scénarios courts couvrent les 60 chemins historiques. Les scénarios longs ne gardent que les huit contrôles et changent la durée d’échauffement. Lire chaque comparaison dans sa colonne. Node et les options de V8 sont modifiés sur le même runner Windows dans chaque campagne.

| Série | 32³ | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 3 lignes | FFT 1 025 R | FFT 997 C | FFT 4 096 C |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Linux x64 · 0.63 → 0.64 · 120 standard | -9,6 % | -72,3 % | +8,5 % | +5,1 % | +2,0 % | +13,4 % | +5,5 % | +3,6 % |
| Linux x64 · 0.63 → 0.64 · 2 000 standard | -12,9 % | +0,5 % | -29,1 % | -0,6 % | -32,6 % | -1,7 % | -0,1 % | -2,5 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.22.2 120 standard | -58,5 % | -7,9 % | -10,0 % | -12,2 % | -2,9 % | -2,3 % | -1,6 % | +6,1 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.22.2 2 000 standard | -49,0 % | +0,3 % | -14,2 % | -16,0 % | -3,2 % | +0,4 % | -2,3 % | -3,8 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 120 --liftoff-only | -59,6 % | +0,4 % | -55,2 % | -52,6 % | -32,7 % | -1,9 % | -1,6 % | -2,5 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 120 --no-liftoff | -49,5 % | +7,2 % | -2,0 % | -11,8 % | -10,0 % | +2,5 % | -1,3 % | -6,4 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 120 standard | -51,4 % | -9,1 % | -10,9 % | -16,0 % | -2,4 % | -2,1 % | -1,9 % | -6,3 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 2 000 --liftoff-only | -66,7 % | +0,1 % | -56,3 % | -63,2 % | -35,8 % | -0,8 % | -0,5 % | -8,6 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 2 000 --no-liftoff | -48,3 % | +3,7 % | -15,2 % | -19,8 % | -8,9 % | +1,5 % | +2,4 % | -4,2 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 2 000 standard | -49,6 % | +3,9 % | -13,6 % | -14,1 % | -7,5 % | +3,2 % | +1,4 % | +1,0 % |
| Linux x64 · 0.64 → 0.65 · 2 000 standard | -3,5 % | -80,7 % | -25,9 % | -2,6 % | -6,2 % | +1,6 % | +0,5 % | -0,5 % |
| WebAssembly SIMD · 0.64 → 0.65 · Node v24.22.2 120 standard | +0,7 % | -50,0 % | -60,7 % | -81,7 % | -24,2 % | -7,4 % | -5,0 % | +3,5 % |
| WebAssembly SIMD · 0.64 → 0.65 · Node v24.22.2 2 000 standard | -2,6 % | -47,2 % | -54,9 % | -69,8 % | -28,9 % | -0,3 % | -1,2 % | +2,0 % |
| WebAssembly SIMD · 0.64 → 0.65 · Node v24.24.0 120 standard | -1,2 % | -52,4 % | -57,1 % | -68,2 % | -23,1 % | -6,6 % | -2,2 % | +0,6 % |
| WebAssembly SIMD · 0.64 → 0.65 · Node v24.24.0 2 000 standard | -1,5 % | -51,9 % | -61,6 % | -68,1 % | -27,6 % | +0,0 % | -3,1 % | +0,0 % |
| WebAssembly SIMD · 0.64 → 0.65 · Node v26.15.1 2 000 standard | +5,8 % | -50,6 % | -58,4 % | -78,0 % | -33,5 % | +1,6 % | +1,7 % | +0,0 % |
| Linux x64 · 0.64 → 0.65 · Node v26.15.1 2 000 standard | -7,2 % | -81,6 % | -3,5 % | -5,1 % | -6,2 % | +3,5 % | -3,5 % | +4,9 % |
| Linux x64 · 0.65 initiale → révision 2 · 2 000 standard | +1,6 % | -80,3 % | +7,1 % | -0,3 % | -1,8 % | -1,9 % | +2,1 % | +29,3 % |
| WebAssembly SIMD · 0.65 initiale → révision 2 · Node v24.24.0 2 000 standard | -2,8 % | -51,7 % | +2,8 % | +1,4 % | +2,7 % | +1,2 % | -0,6 % | +0,4 % |

## Workers · 1 000 commandes par campagne

| Cas en µs | P50 | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 32 → 32 | 42 → 43 | 53 → 53,05 (+1,6 %) | 79,17 → 89,12 (+12,6 %) | 2357 → 2299 |
| WebAssembly SIMD · Puissance matricielle | 30 → 30 | 40,1 → 42 | 48 → 48 (-4,0 %) | 80,02 → 73,03 (-9,8 %) | 1121 → 605 |
| WebAssembly SIMD · SVD fixe | 30 → 30 | 37 → 38 | 46,05 → 50 (+2,0 %) | 76 → 77,01 (-1,8 %) | 623 → 684 |
| WebAssembly SIMD · Produit à trois bandes variables | 107 → 103 | 166 → 161,1 | 190 → 185,1 (-2,6 %) | 255 → 240,1 (-5,9 %) | 2782 → 4652 |
| WebAssembly SIMD · FFT complexe 997 | 90,5 → 92 | 147 → 148 | 167,1 → 164 (-1,8 %) | 243 → 227 (-0,4 %) | 3513 → 1,003e+04 |
| WebAssembly SIMD · Trois colonnes variables à droite | 82 → 84 | 131 → 132 | 145,1 → 147 (+1,3 %) | 251 → 209 (-16,7 %) | 3577 → 1,382e+04 |
| Windows x64 · Produit 256 × 256 | 32 → 32 | 42 → 41 | 54,05 → 52 (-3,8 %) | 79,02 → 84,02 (+1,6 %) | 1412 → 1428 |
| Windows x64 · Puissance matricielle | 31,5 → 32 | 42 → 40,1 | 48 → 49 (+1,9 %) | 71,07 → 71 (+0,0 %) | 1511 → 532 |
| Windows x64 · SVD fixe | 32 → 32 | 43 → 42 | 50,05 → 50 (+0,0 %) | 81,04 → 78,05 (+2,4 %) | 540 → 490 |
| Windows x64 · Produit à trois bandes variables | 244 → 244 | 308 → 300 | 340 → 319 (-2,9 %) | 383,2 → 365 (+2,2 %) | 1883 → 3171 |
| Windows x64 · FFT complexe 997 | 106,5 → 105 | 159 → 149,1 | 177 → 172 (+0,0 %) | 230 → 247,1 (+4,9 %) | 854 → 657 |
| Windows x64 · Trois colonnes variables à droite | 203 → 199 | 258 → 248 | 282 → 271 (-0,7 %) | 357 → 364,1 (+2,0 %) | 4632 → 4463 |
| Linux x64 · Produit 256 × 256 | 41 → 41 | 58 → 57 | 68 → 66 (-7,0 %) | 101 → 103 (+6,1 %) | 2463 → 2393 |
| Linux x64 · Puissance matricielle | 45 → 48 | 60 → 59,1 | 65 → 68,05 (+4,7 %) | 92,01 → 91 (+16,5 %) | 521 → 1122 |
| Linux x64 · SVD fixe | 40 → 40 | 51 → 54 | 59 → 60 (+1,7 %) | 92,05 → 94,02 (+2,1 %) | 701 → 764 |
| Linux x64 · Produit à trois bandes variables | 321 → 290 | 389 → 346 | 404,1 → 377 (-7,6 %) | 465,1 → 456,1 (-1,9 %) | 8642 → 6356 |
| Linux x64 · FFT complexe 997 | 149 → 145 | 201 → 190,1 | 237 → 221 (-6,8 %) | 312 → 339 (+6,0 %) | 1860 → 1895 |
| Linux x64 · Trois colonnes variables à droite | 182 → 172 | 240 → 230 | 263,1 → 256 (+1,3 %) | 372 → 365 (-0,4 %) | 2889 → 2649 |
| Linux ARM64 · Produit 256 × 256 | 52 → 52 | 62 → 62 | 68,05 → 68 (+1,4 %) | 98,05 → 119 (+21,4 %) | 1741 → 1763 |
| Linux ARM64 · Puissance matricielle | 52 → 52 | 59 → 58 | 64 → 63,05 (-1,5 %) | 99,13 → 114,1 (+15,1 %) | 622 → 623 |
| Linux ARM64 · SVD fixe | 51 → 51 | 57 → 56 | 63 → 64 (+1,7 %) | 96,08 → 113 (+20,7 %) | 603 → 613 |
| Linux ARM64 · Produit à trois bandes variables | 360 → 332 | 407 → 399,1 | 421 → 413 (-3,8 %) | 469 → 444 (-6,0 %) | 4728 → 1357 |
| Linux ARM64 · FFT complexe 997 | 236 → 233 | 275 → 276 | 289 → 291 (+0,3 %) | 351 → 364 (+3,7 %) | 1240 → 864 |
| Linux ARM64 · Trois colonnes variables à droite | 266 → 260 | 308 → 297,1 | 326 → 313 (-4,0 %) | 390 → 367,1 (-5,8 %) | 4244 → 6089 |
| macOS Intel · Produit 256 × 256 | 201 → 197 | 279 → 280 | 325 → 326 (+0,3 %) | 455 → 524 (-6,8 %) | 1,072e+04 → 1,224e+04 |
| macOS Intel · Puissance matricielle | 236 → 233 | 341,1 → 326,2 | 412,3 → 403 (-1,0 %) | 2163 → 1154 (-1,8 %) | 8630 → 5727 |
| macOS Intel · SVD fixe | 253 → 252 | 372 → 364,1 | 408 → 407 (-2,2 %) | 605,4 → 575,9 (+3,8 %) | 9286 → 4954 |
| macOS Intel · Produit à trois bandes variables | 779,5 → 727 | 1055 → 982,2 | 1246 → 1252 (-1,9 %) | 2846 → 2326 (-9,9 %) | 7813 → 1,718e+04 |
| macOS Intel · FFT complexe 997 | 503,5 → 492,5 | 727,4 → 701,4 | 884,1 → 838,3 (-4,5 %) | 2433 → 2309 (-6,1 %) | 1,316e+04 → 8202 |
| macOS Intel · Trois colonnes variables à droite | 697 → 681 | 896,2 → 885 | 991 → 973,1 (-1,9 %) | 1355 → 1168 (-13,8 %) | 6,094e+04 → 9,873e+04 |
| macOS Apple Silicon · Produit 256 × 256 | 31 → 31 | 80 → 82 | 91,05 → 94 (+3,2 %) | 155 → 135 (+11,5 %) | 1359 → 1234 |
| macOS Apple Silicon · Puissance matricielle | 30 → 30 | 70,1 → 73 | 88 → 85 (-3,4 %) | 122 → 124 (+4,1 %) | 851 → 2234 |
| macOS Apple Silicon · SVD fixe | 29 → 28 | 65 → 61 | 83,05 → 84,05 (-2,3 %) | 128,1 → 124,1 (-3,1 %) | 819 → 1108 |
| macOS Apple Silicon · Produit à trois bandes variables | 195 → 185 | 463,1 → 452 | 591 → 554,1 (-6,2 %) | 802 → 709 (-3,6 %) | 6412 → 4886 |
| macOS Apple Silicon · FFT complexe 997 | 131 → 130,5 | 327,2 → 309,1 | 372 → 376,1 (-5,6 %) | 478 → 471,1 (-11,7 %) | 1811 → 6315 |
| macOS Apple Silicon · Trois colonnes variables à droite | 140 → 139 | 279,1 → 280 | 376,4 → 372,1 (-0,7 %) | 591,1 → 537,2 (-2,6 %) | 6056 → 2,61e+04 |

## Évolution de 0.55 à 0.65 sur le même PC

| Cas en µs | P50 | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 133,5 → 22 | 312,2 → 84,2 | 414 → 118,1 (-71,5 %) | 591,1 → 225,3 (-61,9 %) | 1175 → 2582 |
| WebAssembly SIMD · Puissance matricielle | 40 → 22 | 146,1 → 74 | 232,2 → 113 (-51,7 %) | 371 → 215 (-42,0 %) | 889 → 947 |
| WebAssembly SIMD · SVD fixe | 35 → 23 | 127 → 79 | 224 → 110 (-48,6 %) | 353,2 → 214,1 (-34,4 %) | 1149 → 1082 |
| WebAssembly SIMD · Produit à trois bandes variables | 150 → 114 | 271 → 220 | 386,2 → 317,2 (-17,0 %) | 620,1 → 496 (-18,4 %) | 9505 → 2617 |
| WebAssembly SIMD · FFT complexe 997 | 73 → 73 | 170,1 → 163 | 257,5 → 258,2 (-7,8 %) | 464 → 475,3 (-12,5 %) | 8916 → 1,137e+04 |
| WebAssembly SIMD · Trois colonnes variables à droite | 149,5 → 108 | 385,1 → 328 | 477,1 → 417,1 (-12,6 %) | 702 → 615,2 (-2,8 %) | 1812 → 6288 |
| Windows x64 · Produit 256 × 256 | 169 → 26 | 422 → 97 | 508,1 → 134 (-77,7 %) | 743,5 → 231,4 (-68,9 %) | 1458 → 2495 |
| Windows x64 · Puissance matricielle | 94 → 23 | 268,5 → 55,1 | 383 → 103,1 (-70,3 %) | 527 → 220,1 (-58,4 %) | 1540 → 1226 |
| Windows x64 · SVD fixe | 56 → 22 | 181,4 → 51 | 310,2 → 109 (-67,5 %) | 507 → 187,1 (-67,5 %) | 1136 → 693 |
| Windows x64 · Produit à trois bandes variables | 556 → 420,5 | 936,2 → 721,1 | 1085 → 789 (-17,8 %) | 1244 → 912,2 (-24,6 %) | 3675 → 3934 |
| Windows x64 · FFT complexe 997 | 184 → 159,5 | 466,1 → 422,4 | 570,6 → 517,1 (-8,5 %) | 766 → 721,1 (-5,9 %) | 2169 → 1592 |
| Windows x64 · Trois colonnes variables à droite | 531,5 → 358 | 915,1 → 653,4 | 1056 → 762,1 (-27,8 %) | 1321 → 1006 (-22,5 %) | 1,001e+04 → 5001 |

## VS Code installé · 1 000 commandes par campagne

| Cas en ms | P50 | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit sans affichage | 0,3295 → 0,2285 | 0,6188 → 0,6033 | 0,7268 → 0,7401 (+21,2 %) | 1,34 → 1,401 (+44,2 %) | 37,91 → 12,8 |
| WebAssembly SIMD · Produit avec disp | 0,1677 → 0,1902 | 0,4025 → 0,4514 | 0,5356 → 0,5909 (+5,0 %) | 0,9754 → 0,8745 (-13,6 %) | 23,83 → 2,8 |
| Windows x64 · Produit sans affichage | 0,3021 → 0,2027 | 0,5434 → 0,4248 | 0,6273 → 0,5537 (-0,2 %) | 0,7755 → 0,7907 (+10,7 %) | 38,06 → 4,934 |
| Windows x64 · Produit avec disp | 0,1931 → 0,1857 | 0,4351 → 0,4342 | 0,5441 → 0,5776 (+7,7 %) | 0,9444 → 0,949 (-16,5 %) | 8,261 → 22,93 |

## VS Code · 120 lots

| Cas en ms | P50 | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 32,34 → 25,09 | 43,89 → 41,88 | 45,77 → 46,5 (-0,8 %) | 53,52 → 51,67 (-3,5 %) | 121,2 → 83,53 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 41,06 → 38,14 | 55,83 → 54,33 | 58,75 → 58,18 (-2,4 %) | 61,81 → 64,91 (+4,3 %) | 133,3 → 93,83 |
| WebAssembly SIMD · Dernière commande → retour | 0,6874 → 0,5695 | 1,178 → 1,181 | 1,485 → 1,473 (-0,9 %) | 2,61 → 2,139 (+15,3 %) | 28,12 → 9,415 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 52,34 → 48,84 | 66,31 → 65,53 | 72,25 → 69,66 (-4,4 %) | 80,43 → 85,63 (+6,9 %) | 152,6 → 106,3 |
| Windows x64 · Dernière commande → texte dans le panneau | 28,79 → 34,46 | 45,2 → 45,41 | 46,49 → 47,51 (+2,3 %) | 55,94 → 58,78 (-0,7 %) | 64,04 → 63,7 |
| Windows x64 · Dernière commande → deux rafraîchissements | 39,78 → 46,94 | 56,02 → 56,97 | 59,85 → 59,88 (+0,0 %) | 67,77 → 74,31 (+0,3 %) | 78,64 → 77,7 |
| Windows x64 · Dernière commande → retour | 0,8193 → 0,76 | 1,657 → 1,351 | 2,262 → 1,576 (-30,3 %) | 3,375 → 2,332 (-29,2 %) | 26,87 → 8,698 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 54,8 → 59,02 | 72,66 → 68,27 | 76,31 → 70,25 (-9,3 %) | 81,52 → 84 (-9,4 %) | 95,1 → 88,1 |

## VS Code · 40 derniers lots

| Cas en ms | P50 | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 29,24 → 27,95 | 47,05 → 42,76 | 52,07 → 43,52 (-16,4 %) | 55,96 → 46,96 (-16,1 %) | 82,41 → 50,23 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 40,46 → 38,88 | 59,08 → 54,65 | 63,85 → 55,28 (-13,4 %) | 65,55 → 59,15 (-7,5 %) | 91,11 → 61,82 |
| WebAssembly SIMD · Dernière commande → retour | 0,642 → 0,6504 | 1,082 → 1,098 | 1,37 → 1,219 (+0,1 %) | 1,438 → 1,47 (+2,2 %) | 10,16 → 1,916 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 51,66 → 50,86 | 69,67 → 66,13 | 72,97 → 66,85 (-9,3 %) | 98,56 → 70,22 (-28,8 %) | 134,3 → 72,16 |
| Windows x64 · Dernière commande → texte dans le panneau | 31,74 → 36,97 | 44,84 → 45,47 | 46,31 → 50,47 (+9,0 %) | 51,07 → 54,65 (+7,0 %) | 62 → 58,74 |
| Windows x64 · Dernière commande → deux rafraîchissements | 43,64 → 48,87 | 55,8 → 57,92 | 59,17 → 60,6 (+2,1 %) | 64,18 → 65,23 (+1,6 %) | 73,3 → 66,94 |
| Windows x64 · Dernière commande → retour | 0,8311 → 0,7136 | 1,103 → 1,214 | 1,143 → 1,306 (+13,0 %) | 1,659 → 1,523 (-8,2 %) | 2,43 → 1,639 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 57,27 → 58,74 | 70,4 → 67,72 | 71,87 → 70,35 (-1,0 %) | 75,68 → 75,1 (-0,8 %) | 86,17 → 83,55 |

## Historique six cibles depuis la 0.55

Les archives [0.55](benchmark-055.json) et 0.65 ne partagent pas nécessairement le même processeur ni les mêmes versions des outils. Ces nombres décrivent le nombre de durées plus courtes par scénario commun, sans attribution causale. Seules les séries Windows ci-dessus rejouent les deux versions ensemble.

| Plateforme | Cas communs | P50 ↓ | P95 ↓ | P99 ↓ |
|---|---:|---:|---:|---:|
| WebAssembly SIMD | 13 | 13 | 13 | 12 |
| Windows x64 | 11 | 11 | 11 | 11 |
| Linux x64 | 11 | 2 | 2 | 4 |
| Linux ARM64 | 11 | 6 | 5 | 6 |
| macOS Intel | 11 | 4 | 7 | 6 |
| macOS Apple Silicon | 11 | 9 | 0 | 0 |

## MATLAB R2025b · Linux x64

Médianes en ms. La référence MATLAB et les quatre modes de la 0.65 proviennent de la même machine. Le CLI et les workers Linux de cette expérience sont reconstruits dans le workflow de référence. Ils ont une provenance distincte des six VSIX distribués.

| Calcul | MATLAB | Rust seul | Worker WASM | Worker natif | Automatique |
|---|---:|---:|---:|---:|---:|
| Produit 128 × 128 | 0,394 | 0,01486 | 0,03314 | 0,03334 | 0,03186 |
| Produit 256 × 256 | 1,833 | 0,04727 | 0,03143 | 0,02762 | 0,03673 |
| Puissance matricielle | 0,11 | 0,00659 | 0,03117 | 0,02666 | 0,03963 |
| FFT fixe | 0,188 | 0,04397 | 0,2291 | 0,1247 | 0,1577 |
| Filtrage | 0,426 | 0,1236 | 0,2115 | 0,3469 | 0,362 |
| SVD fixe | 0,104 | 0,002824 | 0,02845 | 0,02762 | 0,03112 |
| Réponse indicielle | 1,081 | 0,04992 | 0,1158 | 0,1078 | 0,139 |
| Boucle de rétroaction MDL | 61,01 | 0,01719 | 0,07241 | 0,08645 | 0,1317 |
| Produit variable | 0,69 | 0,02875 | 0,1386 | 0,1824 | 0,2268 |
| FFT à une fréquence variable | 0,541 | 0,06903 | 0,1668 | 0,1386 | 0,1743 |
| Système linéaire | 0,363 | 0,01243 | 0,09027 | 0,09742 | 0,09057 |
| Produits vectoriels | 0,046 | 0,008163 | 0,09097 | 0,08851 | 0,1107 |
| FFT à deux fréquences variables | 0,549 | 0,07901 | 0,2528 | 0,1743 | 0,2075 |
| FFT complexe 997 | 0,377 | 0,02032 | 0,1291 | 0,1023 | 0,1015 |
| SVD variable | 0,425 | 0,08135 | 0,2688 | 0,1584 | 0,1912 |
| SVD et rang | 0,553 | 0,08265 | 0,2844 | 0,1831 | 0,1892 |


| Plus court que MATLAB sur 16 | P50 | P90 | P95 | P99 | Max |
|---|---:|---:|---:|---:|---:|
| Rust seul | 16 | 16 | 16 | 16 | 16 |
| Worker WASM | 14 | 12 | 9 | 7 | 6 |
| Worker natif | 15 | 14 | 14 | 10 | 10 |
| Automatique | 15 | 13 | 13 | 10 | 8 |
