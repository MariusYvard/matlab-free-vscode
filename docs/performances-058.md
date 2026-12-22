# MATLAB Free 0.58.0 · Mesures du 22 décembre 2026

[Explorer les distributions hors ligne](performances-058.html) · [Données JSON](benchmark-058.json) · [Guide des figures](version-058.md) · [Audit](architecture-058.md) · [Concurrents](comparatif-058.md)

## Ce que change la version

Les six éditions accélèrent les produits de matrices de 128 × 128 avec 24 ou 32 lignes modifiées. La FFT de 997 points à entrée variable gagne aussi au P95 du worker sur les six plateformes. À 4 096 points, les temps de calcul isolé et ceux des commandes divergent. Sous Windows, les sections sans affichage terminent plus vite au P95, mais l’affichage répété avec `disp` reste un point faible. Côté figures, on peut mesurer un écart, comparer les vues de profil d’une surface et lire les statistiques d’une plage de signal.

Les valeurs de chaque paire proviennent d’une même machine. Une variation négative désigne une durée plus courte. Les temps de synthèse sont des médianes de quantiles. Les pourcentages sont calculés dans chaque campagne avant de prendre leur médiane. Le signe peut donc différer du rapport des deux temps affichés. Les maxima retiennent le pire appel observé. Les quantiles utilisent l’interpolation linéaire au rang (n − 1) × p. Aucun extrême n’a été retiré.

## Six éditions face à la 0.57.0

Chaque fraction compte les scénarios accélérés. Le worker mesure six scénarios de 1 000 demandes après échauffement. Trois sources fixes peuvent profiter d’un résultat mémorisé. Les trois autres modifient les lignes, les colonnes ou le signal. Le profil de 300 appels comporte une instrumentation et un mode de modification de la source distincts. Le calcul direct mesure 60 scénarios variables de 120 appels, dont 16 FFT vectorielles. Les éditions natives incluent encore le passage dans les tubes du processus Rust. Le portable SIMD est mesuré sur Windows.

| Édition | Worker P50 | P95 | P99 | Profil P95 | Direct P50 | P95 | FFT P95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 2/6 | 5/6 | 4/6 | 4/6 | 43/60 | 38/60 | 9/16 |
| Windows x64 | 3/6 | 3/6 | 5/6 | 3/6 | 33/60 | 33/60 | 9/16 |
| Linux x64 | 2/6 | 3/6 | 4/6 | 5/6 | 41/60 | 44/60 | 13/16 |
| Linux ARM64 | 3/6 | 4/6 | 4/6 | 5/6 | 30/60 | 31/60 | 8/16 |
| macOS Intel | 5/6 | 2/6 | 4/6 | 5/6 | 41/60 | 41/60 | 12/16 |
| macOS Apple Silicon | 3/6 | 4/6 | 4/6 | 5/6 | 48/60 | 36/60 | 7/16 |

Sur les 36 couples édition et scénario du worker, 18 progressent en médiane, 21 au P95 et 25 au P99. Le profil instrumenté compte 27 gains au P95. Le plus long appel du worker passe de 32,492 à 38,969 ms sur macOS Intel, sur deux scénarios différents. Le plus fort ralentissement au P95 de ce banc atteint 5,8 % sur `singular` sur cette même plateforme.

En calcul direct, 236 couples sur 360 progressent en médiane, 223 au P95 et 184 au P99. Le maximum toutes séries confondues passe de 126,77 à 64,02 ms. Parmi les 96 couples avec FFT vectorielle, 56 sont plus rapides en médiane et 58 au P95. Ces décomptes donnent le même poids à chaque scénario, quelle que soit sa durée.

### Écarts du P95 sur les cas suivis

| Édition | 3 lignes | 3 colonnes | FFT 997 | A et B | Axe 2 | FFT complexe 4 096 | Simulation variable |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | −0,3 % | −0,7 % | −2,4 % | −4,5 % | −7,1 % | +19,9 % | +3,7 % |
| Windows x64 | −11,2 % | −11,7 % | −1,3 % | −5,3 % | +3,0 % | +85,1 % | +3,7 % |
| Linux x64 | −1,5 % | −4,7 % | −1,6 % | −2,9 % | −1,1 % | +127,3 % | — |
| Linux ARM64 | −0,0 % | −2,3 % | −1,6 % | −2,5 % | +0,9 % | −41,7 % | — |
| macOS Intel | −4,2 % | +0,5 % | −3,9 % | +8,1 % | −1,7 % | −24,3 % | — |
| macOS Apple Silicon | −1,9 % | −4,0 % | −2,0 % | −4,9 % | −2,0 % | +14,9 % | — |

La colonne « Simulation variable » utilise le banc historique de Windows. Le [cas varysim](../test/perf/direct054.cjs) fait varier la durée d’un modèle au repos avant 0,5 s. Le worker historique mesure 93 appels à chaud par campagne. Le P95 de ce cas monte de 3,7 % en natif et en portable, tandis que son P99 baisse respectivement de 5,6 % et 8,1 %. Le chemin de repos RK4 ne suffit donc pas à garantir une amélioration de bout en bout.

### Produits incrémentaux

Les colonnes 24, 32 et 48 indiquent les variations de P95 du produit 128 × 128 avec le nombre correspondant de lignes modifiées. Les deux dernières colonnes comparent le chemin automatique 0.58 au recalcul complet forcé de cette même version. Une valeur inférieure à 1 favorise la mise à jour automatique. Les empreintes des résultats doivent coïncider avant de comparer les temps. Les FFT de ce tableau portent sur 4 096 valeurs.

| Édition | 24 lignes | 32 lignes | 48 lignes | Colonnes | A et B | FFT réelle | FFT complexe | Auto/complet 24 | Auto/complet 32 |
|---|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | −45,0 % | −37,6 % | +0,9 % | +3,0 % | −4,5 % | +1,9 % | +19,9 % | 0,5615 | 0,6713 |
| Windows x64 | −35,1 % | −34,3 % | +7,3 % | +7,7 % | −5,3 % | −33,9 % | +85,1 % | 0,7164 | 0,8025 |
| Linux x64 | −35,9 % | −34,6 % | +19,5 % | −7,0 % | −2,9 % | −49,0 % | +127,3 % | 0,5045 | 0,5576 |
| Linux ARM64 | −39,7 % | −34,7 % | +20,4 % | −5,3 % | −2,5 % | +102,6 % | −41,7 % | 0,5249 | 0,586 |
| macOS Intel | −27,8 % | −21,8 % | −3,1 % | −4,8 % | +8,1 % | +20,7 % | −24,3 % | 1,076 | 0,6327 |
| macOS Apple Silicon | −34,4 % | −29,0 % | −2,9 % | −6,7 % | −4,9 % | −8,1 % | +14,9 % | 0,6129 | 1,34 |

Par rapport à la 0.57, le P95 baisse de 27,8 à 45,0 % avec 24 lignes modifiées et de 21,8 à 37,6 % avec 32 lignes. À 48 lignes, le seuil est dépassé et quatre éditions ralentissent, de 0,9 à 20,4 %. Dans la 0.58, la mise à jour automatique bat le recalcul forcé au P95 dans 10 comparaisons sur 12. Elle coûte 7,6 % de plus sur Mac Intel à 24 lignes et 34 % de plus sur Apple Silicon à 32 lignes.

### Mémoire du processus enfant

Sur Windows x64, chaque paire de processus natifs effectue 200 produits modifiant 32 lignes et 16 colonnes. Les 600 réponses binaires sont identiques entre versions. Trois séries indépendantes donnent les médianes suivantes. Les libellés correspondent à la mémoire résidente, aux octets privés et au pic résident du processus Rust.

| Version | Mio | Initialisation | 1 | 5 | 50 | 100 | 200 |
|---|---|---|---|---|---|---|---|
| 0.57 | rss | 5,609 | 5,785 | 5,789 | 5,836 | 5,836 | 5,836 |
| 0.57 | private | 1,703 | 2,156 | 1,965 | 1,93 | 1,93 | 1,93 |
| 0.57 | peak | 5,758 | 6,789 | 6,867 | 6,902 | 6,902 | 6,902 |
| 0.58 | rss | 5,602 | 5,934 | 6,059 | 6,414 | 6,426 | 6,426 |
| 0.58 | private | 1,707 | 1,969 | 2,219 | 2,711 | 2,711 | 2,711 |
| 0.58 | peak | 5,777 | 6,824 | 6,824 | 7,168 | 7,18 | 7,18 |

Le maintien de panneaux préparés réduit le travail de reconstruction mais conserve davantage de données. À 200 appels, le processus résident médian occupe 0,59 Mio de plus. Le plateau observé entre 100 et 200 appels ne démontre pas l’absence de fuite sur des sessions longues. La [borne théorique des copies](calcul-058.md) exclut l’allocateur et les autres objets vivants.

## FFT isolées et effet des transferts

Le [banc Rust](../core/examples/fft058.rs) alterne deux stratégies dans le même binaire. A et B désignent ici des variantes de la 0.58. Pour les données réelles, A sépare les étapes et B regroupe les valeurs pendant le contrôle. Pour les données complexes, A lit directement la source et B la recopie. Le produit livré utilise B pour le réel à 4 096 points et A pour le complexe. Chaque paire doit coïncider bit à bit. Trois campagnes par cible native et trois séries GNU locales couvrent six longueurs, deux types d’entrée et 1 000 mesures par chemin.

| Hôte | 4 096 | P50 en µs | Δ P50 | P95 en µs | Δ P95 | Δ P99 | Maxima en µs |
|---|---|---|---|---|---|---|---|
| win32-x64 | Réelle | 12 → 11,8 | −2,5 % | 12,5 → 12 | −4,0 % | +1,9 % | 83,9 → 46 |
| win32-x64 | Complexe | 10,6 → 12,8 | +20,8 % | 11,1 → 13,7 | +12,6 % | +16,4 % | 47,3 → 133,5 |
| linux-x64 | Réelle | 12,17 → 11,29 | −7,3 % | 12,48 → 11,48 | −6,7 % | −3,0 % | 43,44 → 29,61 |
| linux-x64 | Complexe | 11,64 → 11,95 | +2,7 % | 11,87 → 12,14 | +2,3 % | +10,2 % | 41,96 → 31,97 |
| linux-arm64 | Réelle | 20,57 → 19,84 | −3,5 % | 20,73 → 19,91 | −3,9 % | −3,2 % | 26,2 → 30,35 |
| linux-arm64 | Complexe | 27,79 → 29,86 | +7,4 % | 27,9 → 30,01 | +7,5 % | +6,5 % | 124,5 → 69,08 |
| darwin-x64 | Réelle | 13,63 → 13,38 | −1,8 % | 20,41 → 20,92 | +2,5 % | +1,6 % | 108,3 → 275,6 |
| darwin-x64 | Complexe | 13,69 → 14,04 | +2,7 % | 17,38 → 19,17 | +10,3 % | +3,5 % | 230,6 → 306,6 |
| darwin-arm64 | Réelle | 13,12 → 13,25 | +1,0 % | 39,42 → 39,62 | +0,6 % | +1,2 % | 901,5 → 137,8 |
| darwin-arm64 | Complexe | 14,75 → 17,38 | +17,9 % | 54,17 → 58,79 | +8,5 % | +6,3 % | 600,5 → 804,2 |
| local | Réelle | 13,5 → 13,1 | −3,4 % | 17,6 → 16,5 | −4,6 % | −16,6 % | 410 → 571,1 |
| local | Complexe | 17,9 → 19,5 | +8,9 % | 21,9 → 24,2 | +10,5 % | +6,2 % | 1280 → 919,8 |

Pour le réel, B réduit le P95 isolé de 3,9 à 6,7 % sous Linux et Windows sur GitHub. Il le relève de 2,5 % sur Mac Intel et de 0,6 % sur Apple Silicon. En complexe, la copie B ajoute de 2,3 à 12,6 % au P95 sur les cinq hôtes. Le chemin A reste justifié sur ce banc. Entre les versions, le P95 de la commande complexe à 4 096 points baisse sur Linux ARM64 et Mac Intel mais augmente sur les quatre autres éditions, jusqu’à +127,3 % sur Linux x64. La commande réelle augmente de 102,6 % sur Linux ARM64. Les mesures isolées ne suffisent pas à expliquer ces écarts.

Sur Windows, un second témoin lance les deux versions intactes à tour de rôle et chronomètre la commande de FFT. Le mode `all` lit et compare les deux tableaux après chaque appel, hors chronomètre. Le mode `last` contrôle seulement le dernier tableau, également confronté au dernier du mode complet. Chaque série comporte 30 échauffements et 1 000 mesures. La colonne GC indique les appels au-delà du P95 dont le chronométrage chevauche un événement de récupération mémoire Node, sur trois séries. Ce recoupement ne prouve pas une causalité.

| Mode | Entrée et lecture | P50 en µs | P95 en µs | P99 en µs | Δ P95 par série (%) | GC |
|---|---|---|---|---|---|---|
| native | real-all | 139,7 → 132,4 | 269 → 264,4 | 368,7 → 326,4 | -13,2 / -1,706 / -0,8852 | 12 → 10 |
| native | real-last | 123,2 → 118,3 | 244,6 → 246,7 | 348,9 → 364,7 | 0,8544 / 2,088 / -1,855 | 10 → 10 |
| native | complex-all | 137,5 → 128,8 | 258,4 → 266,2 | 321,7 → 380,7 | 4,22 / 2,574 / -12,56 | 12 → 12 |
| native | complex-last | 111,3 → 110,4 | 236,6 → 230,6 | 333,7 → 310,3 | -0,5891 / -0,6746 / -2,542 | 8 → 10 |
| wasm | real-all | 42 → 42,55 | 102,2 → 107,8 | 266,7 → 251 | 5,489 / 3,468 / 5,534 | 2 → 0 |
| wasm | real-last | 32,9 → 33,5 | 61,81 → 59,9 | 130,4 → 134,3 | 3,899 / 6,225 / -3,074 | 0 → 1 |
| wasm | complex-all | 42,5 → 42,2 | 84,52 → 80,81 | 142,4 → 165,4 | -4,384 / -0,7762 / 4,411 | 0 → 1 |
| wasm | complex-last | 39,4 → 39,5 | 76,21 → 70,31 | 197,4 → 143,1 | 0,4214 / -7,38 / -9,782 | 3 → 0 |

Sur les entrées réelles portables, le P95 0.58 passe de 107,8 µs avec lecture à chaque tour à 59,9 µs avec lecture finale. En complexe natif, les trois variations du P95 deviennent négatives avec la seule lecture finale. Le comportement dépend donc du protocole de mesure. Le chevauchement avec les pauses Node n’explique qu’une minorité des appels lents. La fréquence des transferts, l’allocation et l’ordonnancement restent à séparer expérimentalement.

## Commandes VS Code et rendu sous Windows

Sept campagnes ont utilisé 28 profils VS Code distincts, deux versions et deux modes. L’ordre des versions alterne. Chaque série contient 31 appels après cinq échauffements. La commande exécute la section qui calcule B = A × A avec A de taille 128 × 128, puis une version affichant B(1,1). Le test contrôle le résultat dans la session. Trois paires de 1 000 appels par mode complètent ces mesures au niveau du worker et de `chartSource`. Trois autres paires de 31 mesures utilisent Edge 159 à 1 300 × 820 avec les scripts des VSIX et un adaptateur commun. Deux rafraîchissements englobent la cadence du navigateur et ne représentent pas uniquement le temps de calcul.

| Édition | Étape | Cas | Unité | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---|---|---|---|---|---|---|---|---|
| WebAssembly SIMD | commande | Produit sans affichage | ms | 0,8544 → 0,5023 | −38,4 % | 2,325 → 0,993 | −34,8 % | −2,9 % | 8,705 → 37,7 |
| WebAssembly SIMD | commande | Produit avec disp | ms | 5,707 → 5,394 | +34,0 % | 12,05 → 14,88 | +18,1 % | +26,3 % | 29,04 → 379,5 |
| Windows x64 | commande | Produit sans affichage | ms | 1,032 → 0,4465 | −56,7 % | 4,517 → 0,7298 | −83,8 % | −84,5 % | 24,26 → 2,637 |
| Windows x64 | commande | Produit avec disp | ms | 1,732 → 1,146 | −32,1 % | 4,098 → 5,836 | +73,8 % | −19,7 % | 69,41 → 23,67 |
| WebAssembly SIMD | worker seul | Produit sans affichage | µs | 42,45 → 42,1 | +0,0 % | 128,3 → 142,3 | +14,4 % | +23,1 % | 1740 → 2129 |
| WebAssembly SIMD | worker seul | Produit avec disp | µs | 152,6 → 159,8 | +4,0 % | 662,1 → 735,7 | +11,1 % | +20,7 % | 2,267e+04 → 1,335e+04 |
| Windows x64 | worker seul | Produit sans affichage | µs | 41,9 → 41,4 | −0,7 % | 140,7 → 123,6 | −12,2 % | −14,3 % | 2033 → 2224 |
| Windows x64 | worker seul | Produit avec disp | µs | 239,3 → 241,2 | −0,3 % | 591,5 → 592,4 | +0,1 % | −3,9 % | 2,25e+04 → 8889 |
| WebAssembly SIMD | chartSource | Produit sans affichage | µs | 133 → 131,1 | −2,9 % | 542,4 → 530 | +10,5 % | +24,5 % | 4645 → 8048 |
| WebAssembly SIMD | chartSource | Produit avec disp | µs | 155,6 → 156,5 | −1,1 % | 466,5 → 450,4 | +7,1 % | +28,9 % | 5059 → 8219 |
| Windows x64 | chartSource | Produit sans affichage | µs | 198,7 → 200,7 | +1,0 % | 553,7 → 579,5 | +0,7 % | −7,2 % | 6764 → 4568 |
| Windows x64 | chartSource | Produit avec disp | µs | 215,3 → 215,5 | +0,1 % | 754,9 → 706,1 | +0,9 % | +0,5 % | 1,003e+04 → 1,049e+04 |
| WebAssembly SIMD | rendu | Courbe · deux rafraîchissements | ms | 14 → 13,9 | −0,7 % | 15,15 → 15,05 | −0,3 % | −3,0 % | 20,8 → 16,4 |
| WebAssembly SIMD | rendu | Trajectoire 3D · deux rafraîchissements | ms | 28,4 → 26,6 | −11,4 % | 29,85 → 29,4 | −5,0 % | +0,8 % | 32,4 → 32 |
| WebAssembly SIMD | rendu | Composition · deux rafraîchissements | ms | 13,8 → 13,8 | +0,0 % | 15,05 → 15,5 | +3,0 % | +3,0 % | 18,7 → 18,4 |
| WebAssembly SIMD | rendu | Surface · deux rafraîchissements | ms | 16,3 → 16,5 | +0,0 % | 18,4 → 17,8 | −2,2 % | −8,3 % | 20,9 → 20,9 |
| Windows x64 | rendu | Courbe · deux rafraîchissements | ms | 13,9 → 13,9 | −0,0 % | 15,25 → 15,25 | −0,6 % | −5,5 % | 20,8 → 20,9 |
| Windows x64 | rendu | Trajectoire 3D · deux rafraîchissements | ms | 27,9 → 28,1 | +0,7 % | 30,05 → 31 | +4,4 % | +6,3 % | 31,9 → 34,1 |
| Windows x64 | rendu | Composition · deux rafraîchissements | ms | 13,8 → 13,8 | +0,0 % | 14,6 → 15,25 | +8,2 % | +7,7 % | 20,8 → 16,6 |
| Windows x64 | rendu | Surface · deux rafraîchissements | ms | 15,8 → 15,9 | +1,9 % | 17,35 → 17,55 | +1,2 % | +1,0 % | 21 → 19,7 |

Les sept séries natives sans affichage ont un meilleur P95. Avec `disp`, quatre des sept s’allongent. Le P95 natif de la première étape de trois campagnes paraissait meilleur de 68,2 %. Sur sept, la variation médiane passe à +73,8 %. Le septième passage portable atteint 379,5 ms sur un appel avec affichage, avec un P95 de 221,6 ms sur cette série. Ces valeurs sont conservées. Les résultats d’un poste interactif ne permettent pas d’attribuer tous les ralentissements à l’extension.

### Coût du canal de sortie

Un essai distinct ajoute des compteurs à des copies isolées des extensions installées. Chaque série vérifie 200 résultats et compte 200 lignes dans le texte transmis. Les trois dernières colonnes sont les temps synchrones cumulés par commande en µs. Les délais de peinture, de transport vers la fenêtre et d’actualisation asynchrone du panneau ne sont pas inclus. Le panneau des variables n’est pas épinglé dans ce scénario. Les chronométrages de commandes ci-dessus utilisent les paquets intacts.

| Mode | Version | Lignes | Affichages | Écritures | Afficher | Écrire | Variables |
|---|---|---|---|---|---|---|---|
| native | 0.57 | 200 | 200 | 200 | 2,989 | 2,169 | 2,015 |
| native | 0.58 | 200 | 3 | 22 | 0,158 | 0,811 | 1,954 |
| wasm | 0.57 | 200 | 200 | 200 | 2,984 | 2,634 | 1,985 |
| wasm | 0.58 | 200 | 4 | 49 | 0,2895 | 1,201 | 2,139 |

Le regroupement réduit les appels à afficher et à écrire. La mise à jour des variables reste appelée à chaque résultat. Le temps synchrone économisé se compte en microsecondes. Le P95 avec affichage varie de plusieurs millisecondes et reste une régression. Le budget de 24 ms peut aussi différer la visibilité des lignes groupées.

### Mesures et contrôles graphiques

La [galerie](../extension/test/viewer.cjs), le [Scope](../extension/test/scope.cjs) et l’[éditeur de blocs](../extension/test/studio.cjs) couvrent le clavier, le zoom, le déplacement, la mesure, la grille, les vues liées et les petits écrans. La barre du Scope débordait initialement à 320 px. Son retour à la ligne est corrigé. Les trois démonstrations HTML locales reprennent les résultats précalculés de `figures.m`, `trajectoire.m` et `feedback.mdl`. Les interactions de lecture ont été vérifiées dans Edge hors ligne à 320, 390 et 1 440 px.

Les premiers tests de stricte identité des pixels avant et après deux basculements du maillage ont trouvé des différences au premier affichage. Avec un contexte adapté aux lectures répétées, après le chargement des polices et un recadrage initial, deux allers-retours sur chacune des surfaces testées restaurent les pixels à l’identique. Le contrôle couvre Canvas et WebGL 2 sur Intel Arc 140V via Direct3D 11 et sur SwiftShader. L’origine exacte des écarts initiaux demeure ouverte. L’accélération 3D reste expérimentale. Le calcul scientifique s’exécute sur CPU.

## MATLAB, Simulink et Simscape

Les 412 cas totalisent 95 978 valeurs par mode. L’écart absolu maximal de 5,335 × 10⁻¹⁰ concerne `control.pulse`. Chaque cas respecte sa tolérance. Quatre modes Linux et trois modes Windows ont été contrôlés. Le WebAssembly inclus dans chacun des cinq paquets natifs a aussi été rejoué séparément sous Windows. Ces essais de secours ne sollicitent pas les exécutables macOS ou Linux sous Windows.

Le [comparateur supplémentaire](../test/parity/multirate057.py) contrôle 15 tableaux et 12 054 valeurs par mode. Les maxima absolus sont de 6,67 × 10⁻¹⁶ ou moins pour le circuit RC, de 6,53 × 10⁻¹⁴ pour RL et de 8,89 × 10⁻¹⁶ ou moins pour les quatre nouvelles sorties événementielles. Les [tests d’énergie](simulation-058.md) utilisent également une solution analytique et un contrôle NumPy. Le [fichier MAT complexe](donnees-058.md) est accepté par MATLAB R2025b Update 7. Le lecteur h5py a contrôlé cinq formes d’export.

Sur AMD EPYC 9V74 Linux x64, les cellules indiquent la médiane puis le P95 en millisecondes. Chaque cas contient 31 mesures par moteur. Les deux versions récentes viennent de campagnes séparées.

| Script | MATLAB | Rust | Auto | Natif | WASM |
|---|---|---|---|---|---|
| matrix | 0,513 / 0,534 | 0,02326 / 0,02526 | 0,04659 / 0,06649 | 0,03747 / 0,0668 | 0,04006 / 0,06266 |
| large | 2,382 / 2,454 | 0,08112 / 0,09487 | 0,03676 / 0,05786 | 0,03216 / 0,04567 | 0,03525 / 0,04872 |
| power | 0,145 / 0,1665 | 0,008022 / 0,008122 | 0,04677 / 0,06088 | 0,03059 / 0,04403 | 0,03376 / 0,04429 |
| fourier | 0,241 / 0,2715 | 0,05203 / 0,06131 | 0,2178 / 0,3574 | 0,2082 / 0,3223 | 0,3787 / 0,6466 |
| filtering | 0,527 / 0,5565 | 0,1412 / 0,1544 | 0,4513 / 0,5685 | 0,4054 / 0,554 | 0,3445 / 0,6887 |
| singular | 0,125 / 0,1515 | 0,003615 / 0,003765 | 0,03453 / 0,07141 | 0,03455 / 0,06079 | 0,03733 / 0,06836 |
| response | 1,394 / 1,493 | 0,05928 / 0,06379 | 0,18 / 0,3212 | 0,1901 / 0,3221 | 0,1499 / 0,2069 |
| simulation | 63,26 / 70,31 | 0,02286 / 0,02327 | 0,1713 / 0,3156 | 0,1509 / 0,3163 | 0,09085 / 0,2026 |
| drift | 0,918 / 0,953 | 0,05432 / 0,05543 | 0,1879 / 0,3186 | 0,1903 / 0,3162 | 0,2346 / 0,4276 |
| sweep | 0,656 / 0,6895 | 0,08295 / 0,09176 | 0,2472 / 0,4264 | 0,2577 / 0,4081 | 0,3445 / 0,7288 |
| solve | 0,456 / 0,4895 | 0,0143 / 0,01466 | 0,1285 / 0,298 | 0,123 / 0,3255 | 0,1407 / 0,1938 |
| vector | 0,077 / 0,091 | 0,01125 / 0,01147 | 0,1261 / 0,5207 | 0,1636 / 0,3748 | 0,1481 / 0,633 |
| changing | 0,689 / 0,792 | 0,09644 / 0,1051 | 0,2996 / 0,4159 | 0,3032 / 0,4037 | 0,3657 / 1,167 |
| primefft | 0,46 / 0,497 | 0,02761 / 0,02816 | 0,1767 / 0,2938 | 0,137 / 0,2766 | 0,186 / 0,2894 |
| varysvd | 0,47 / 0,4975 | 0,09119 / 0,09934 | 0,2461 / 0,3885 | 0,2464 / 0,3725 | 0,3747 / 0,5199 |
| rankpair | 0,634 / 0,6675 | 0,09172 / 0,09942 | 0,2752 / 0,3741 | 0,2246 / 0,3729 | 0,3735 / 0,4967 |

Sur ces 16 scripts, Rust seul obtient des durées inférieures à MATLAB dans 16 cas pour la médiane et 16 pour le P95. Le mode automatique atteint 15 et 13, le natif 15 et 14, le portable 14 et 10. Les comptes sont identiques à ceux de la 0.57. Le natif reste derrière MATLAB au P95 sur `fourier` et `vector`. Il s’agit du corpus mesuré sur ce runner. Les extensions concurrentes font l’objet d’un [comparatif documentaire](comparatif-058.md) distinct.

## Étapes des workers et cas détaillés

Les étapes du profil sont exprimées en µs. Une somme de quantiles ne reconstitue pas le quantile de la durée totale. La RSS de Node ci-dessous exclut le processus Rust. Le démarrage à froid n’a que onze observations par campagne et par version.

| Scénario | Envoi | File | Préparation | Rust | Tubes | Décodage | Retour |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · columns055 | 57,2 → 48,05 | — | 10 → 9 | 163,2 → 181,1 | — | 17 → 18 | 66,2 → 70 |
| WebAssembly SIMD · bands | 55,1 → 49,05 | — | 10 → 10 | 263,1 → 258 | — | 18 → 17 | 72,05 → 68,1 |
| WebAssembly SIMD · primefft | 62,05 → 50,05 | — | 10 → 10 | 158,1 → 161,1 | — | 19 → 19 | 74,05 → 77,05 |
| Windows x64 · columns055 | 60,05 → 55,05 | 3 → 3 | 11 → 12 | 300,1 → 301,3 | 154,1 → 152,1 | 12,05 → 11 | 63 → 62,1 |
| Windows x64 · bands | 69 → 65,05 | 4 → 4 | 15,05 → 13 | 455 → 457,1 | 142,1 → 134,1 | 12,05 → 12,05 | 79 → 78 |
| Windows x64 · primefft | 68,05 → 67 | 4 → 3 | 12 → 13 | 80,05 → 82,1 | 145,2 → 142,1 | 12 → 12 | 75,05 → 80 |
| Linux x64 · columns055 | 46,05 → 38 | 3 → 2 | 13 → 13 | 189 → 189,1 | 103,1 → 106,2 | 12 → 12 | 59,2 → 59,05 |
| Linux x64 · bands | 45,05 → 41 | 3 → 3 | 12 → 11,05 | 122,1 → 124 | 102 → 100 | 12 → 11 | 51 → 49,05 |
| Linux x64 · primefft | 38,3 → 37 | 3 → 2 | 12,05 → 11 | 68 → 74,05 | 95,1 → 82,05 | 11 → 10 | 49,05 → 47,05 |
| Linux ARM64 · columns055 | 63,1 → 62,05 | 3 → 3 | 15 → 15 | 183,1 → 184,1 | 144,1 → 144 | 14 → 14 | 85 → 86 |
| Linux ARM64 · bands | 70,05 → 68 | 4 → 4 | 17,05 → 17 | 141,1 → 139 | 134,2 → 136,1 | 14 → 15 | 92 → 87,05 |
| Linux ARM64 · primefft | 63,1 → 57,05 | 3 → 3 | 16 → 15 | 88,05 → 88,1 | 133,1 → 127,3 | 13 → 14 | 70 → 66 |
| macOS Intel · columns055 | 222,6 → 206 | 10,1 → 11 | 49,1 → 40,7 | 325,3 → 337,2 | 428 → 428,2 | 41,2 → 44,1 | 236,1 → 213,2 |
| macOS Intel · bands | 283,3 → 200,6 | 11 → 12 | 48,1 → 44,15 | 435,4 → 413,3 | 403,3 → 375,4 | 37,05 → 35,3 | 256,3 → 250,1 |
| macOS Intel · primefft | 242,3 → 216,1 | 10 → 9 | 33,05 → 32 | 172 → 168,1 | 378,2 → 386,1 | 30 → 29,05 | 218 → 219,1 |
| macOS Apple Silicon · columns055 | 58 → 56,05 | 7 → 6 | 19 → 18 | 187,1 → 191,3 | 141,4 → 147,3 | 18 → 19,05 | 88,15 → 90 |
| macOS Apple Silicon · bands | 65 → 54 | 8 → 7 | 23,05 → 23,05 | 260 → 245,1 | 205,1 → 146,2 | 24,05 → 20,1 | 94,35 → 85,3 |
| macOS Apple Silicon · primefft | 46,05 → 39,05 | 4 → 4 | 17 → 16 | 143 → 142 | 113,2 → 108,2 | 13 → 15 | 68,05 → 62,1 |

### Où se concentrent les attentes lors des appels les plus longs ?

Le [profil instrumenté](../test/perf/tails056.cjs) conserve l’ordre des appels et de leurs étapes. Pour chaque série de 300 appels, on trie les durées totales et on compare les 15 appels les plus lents aux 150 appels centraux. On conserve les mêmes indices pour toutes les étapes de cette série. L’écart indiqué est la différence des moyennes des deux groupes, en µs, moyennée sur les trois campagnes. Le contrôle de la somme des étapes accepte 4 µs d’arrondi par appel. Chaque version a son propre classement.

| Édition | Cas | Surcroît 0.57 | Première contribution | Surcroît 0.58 | Première contribution |
|---|---|---:|---|---:|---|
| WebAssembly SIMD | bands | 819,3 | Envoi (+393,6) | 191,2 | Calcul Rust (+109,3) |
| WebAssembly SIMD | columns055 | 469,2 | Calcul Rust (+241,3) | 189,6 | Calcul Rust (+99,0) |
| WebAssembly SIMD | primefft | 918,5 | Calcul Rust (+363,3) | 1370,1 | Calcul Rust (+601,2) |
| Windows x64 | bands | 307,3 | Calcul Rust (+120,7) | 480,7 | Retour (+248,6) |
| Windows x64 | columns055 | 347,9 | Retour (+136,3) | 332,9 | Retour (+145,6) |
| Windows x64 | primefft | 235,3 | Retour (+108,4) | 138,1 | Tubes et attente (+59,9) |
| Linux x64 | bands | 337,5 | Retour (+127,8) | 172,1 | Tubes et attente (+51,2) |
| Linux x64 | columns055 | 210,6 | Tubes et attente (+82,0) | 278,3 | Envoi (+125,9) |
| Linux x64 | primefft | 201,0 | Tubes et attente (+61,0) | 176,3 | Tubes et attente (+65,4) |
| Linux ARM64 | bands | 255,7 | Retour (+149,7) | 152,7 | Envoi (+58,5) |
| Linux ARM64 | columns055 | 180,4 | Retour (+63,2) | 138,1 | Tubes et attente (+69,8) |
| Linux ARM64 | primefft | 165,4 | Tubes et attente (+71,3) | 137,2 | Tubes et attente (+69,1) |
| macOS Intel | bands | 1475,3 | Tubes et attente (+499,5) | 1195,5 | Tubes et attente (+369,7) |
| macOS Intel | columns055 | 1517,1 | Tubes et attente (+554,5) | 1655,6 | Tubes et attente (+745,4) |
| macOS Intel | primefft | 1160,6 | Tubes et attente (+541,8) | 1050,7 | Tubes et attente (+458,1) |
| macOS Apple Silicon | bands | 709,5 | Tubes et attente (+333,3) | 544,0 | Tubes et attente (+208,5) |
| macOS Apple Silicon | columns055 | 608,2 | Tubes et attente (+228,4) | 616,6 | Tubes et attente (+271,4) |
| macOS Apple Silicon | primefft | 440,2 | Tubes et attente (+148,5) | 470,7 | Tubes et attente (+180,7) |

Une contribution élevée peut correspondre à un seul appel très long. Le temps attribué aux tubes inclut les attentes autour du processus natif. Une interruption système peut affecter toute étape, y compris le calcul. Ces montants ne sont donc pas une estimation du temps CPU ni une explication causale de la variation du P95 entre versions.

### Mémoire de Node et démarrage à froid

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,61 → 45,66 | 77,52 → 77,55 | 46,55 → 46,57 |
| Windows x64 | 46,03 → 45,99 | 60,16 → 60,15 | 47,86 → 45,41 |

### Latences par scénario du worker

| Worker en µs | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 56 → 56 | +0,0 % | 89 → 88 | −2,0 % | −3,3 % | 3131 → 2781 |
| WebAssembly SIMD · Puissance matricielle | 55 → 55 | +0,0 % | 84 → 85,05 | +1,8 % | −4,6 % | 822 → 1347 |
| WebAssembly SIMD · SVD fixe | 59 → 59 | +0,0 % | 96 → 93,05 | −1,9 % | +7,3 % | 1513 → 1074 |
| WebAssembly SIMD · Produit à trois bandes variables | 235 → 236 | +0,4 % | 351 → 352 | −0,3 % | −5,6 % | 6893 → 4983 |
| WebAssembly SIMD · FFT complexe 997 | 162 → 160 | −1,2 % | 259 → 252 | −2,4 % | −5,6 % | 1,356e+04 → 1,114e+04 |
| WebAssembly SIMD · Trois colonnes variables à droite | 175 → 171 | −1,7 % | 273 → 271 | −0,7 % | +5,5 % | 7367 → 5372 |
| Windows x64 · Produit 256 × 256 | 58 → 58 | +0,0 % | 95 → 96 | +1,2 % | +7,9 % | 5923 → 3995 |
| Windows x64 · Puissance matricielle | 58 → 57 | +0,0 % | 90 → 92,05 | +2,3 % | −2,5 % | 579 → 539 |
| Windows x64 · SVD fixe | 61 → 61 | +0,0 % | 103 → 110 | +0,8 % | −1,3 % | 603 → 588 |
| Windows x64 · Produit à trois bandes variables | 448 → 443,5 | −2,1 % | 680 → 604 | −11,2 % | −10,3 % | 4307 → 1,061e+04 |
| Windows x64 · FFT complexe 997 | 231 → 230 | −0,8 % | 310 → 309 | −1,3 % | −0,8 % | 1766 → 1026 |
| Windows x64 · Trois colonnes variables à droite | 368 → 368 | −0,4 % | 591,2 → 522,1 | −11,7 % | −10,1 % | 2677 → 3192 |
| Linux x64 · Produit 256 × 256 | 43 → 43 | +0,0 % | 69 → 69 | +5,5 % | +6,0 % | 1970 → 1990 |
| Linux x64 · Puissance matricielle | 35 → 35 | +0,0 % | 49 → 51 | +4,1 % | −10,2 % | 872 → 667 |
| Linux x64 · SVD fixe | 38 → 37 | +1,9 % | 59 → 59 | +2,7 % | −1,1 % | 636 → 585 |
| Linux x64 · Produit à trois bandes variables | 303 → 299 | −1,7 % | 406 → 400,1 | −1,5 % | −6,9 % | 5476 → 2998 |
| Linux x64 · FFT complexe 997 | 135 → 122 | −5,1 % | 214 → 197 | −1,6 % | +1,7 % | 1863 → 894 |
| Linux x64 · Trois colonnes variables à droite | 218,5 → 224 | +0,9 % | 336 → 320 | −4,7 % | −3,4 % | 1,122e+04 → 4198 |
| Linux ARM64 · Produit 256 × 256 | 55 → 54 | +0,0 % | 74 → 75 | +2,7 % | −7,8 % | 1821 → 1758 |
| Linux ARM64 · Puissance matricielle | 54 → 54 | +1,9 % | 68 → 67 | −1,5 % | −2,6 % | 729 → 750 |
| Linux ARM64 · SVD fixe | 54 → 54 | +0,0 % | 66 → 66 | +0,0 % | +13,6 % | 809 → 781 |
| Linux ARM64 · Produit à trois bandes variables | 399 → 397,5 | −0,4 % | 488,1 → 486 | −0,0 % | −4,7 % | 1322 → 822 |
| Linux ARM64 · FFT complexe 997 | 256 → 250 | −2,5 % | 310 → 306 | −1,6 % | −0,5 % | 2892 → 942 |
| Linux ARM64 · Trois colonnes variables à droite | 351 → 343 | −2,3 % | 420 → 418 | −2,3 % | +0,4 % | 2969 → 5668 |
| macOS Intel · Produit 256 × 256 | 207 → 210 | −0,4 % | 304 → 302,1 | +0,3 % | −4,9 % | 3,249e+04 → 1,781e+04 |
| macOS Intel · Puissance matricielle | 222 → 223,5 | +0,7 % | 401,5 → 406 | +1,1 % | −8,8 % | 1,633e+04 → 1,062e+04 |
| macOS Intel · SVD fixe | 212 → 217 | −0,4 % | 429,1 → 454 | +5,8 % | +9,7 % | 2907 → 2110 |
| macOS Intel · Produit à trois bandes variables | 792,5 → 764 | −3,5 % | 1483 → 1421 | −4,2 % | −5,9 % | 2,312e+04 → 3,897e+04 |
| macOS Intel · FFT complexe 997 | 586 → 573 | −3,8 % | 1009 → 1005 | −3,9 % | −9,7 % | 1,21e+04 → 1,305e+04 |
| macOS Intel · Trois colonnes variables à droite | 754,5 → 722 | −2,1 % | 1400 → 1407 | +0,5 % | +6,8 % | 1,854e+04 → 1,755e+04 |
| macOS Apple Silicon · Produit 256 × 256 | 31 → 32 | +0,0 % | 100 → 101 | −0,9 % | −22,4 % | 2373 → 1743 |
| macOS Apple Silicon · Puissance matricielle | 23 → 23 | +0,0 % | 95 → 97 | +2,1 % | +0,0 % | 1504 → 1837 |
| macOS Apple Silicon · SVD fixe | 26 → 26 | +3,8 % | 95 → 96 | +1,1 % | +1,1 % | 806 → 813 |
| macOS Apple Silicon · Produit à trois bandes variables | 209 → 207,5 | −2,2 % | 625,1 → 613,2 | −1,9 % | −11,8 % | 4135 → 4431 |
| macOS Apple Silicon · FFT complexe 997 | 113 → 112 | −1,0 % | 345 → 338 | −2,0 % | −6,1 % | 1963 → 932 |
| macOS Apple Silicon · Trois colonnes variables à droite | 140 → 138 | −2,2 % | 438 → 428,2 | −4,0 % | −10,4 % | 6368 → 8135 |

## Reproduction et contrôle des paquets

- [Commit fonctionnel](https://github.com/MariusYvard/matlab-free-vscode/commit/afdd5d7e84479fb70660d41cab985291db4a95df) · [Compilation 0.57](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51038226922) · [Compilation 0.58](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51058689844) · [MATLAB et Simulink](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51058692309)
- [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51062620248) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51062723236) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51062832757) · [Paramètres et commandes](../.github/workflows/native-pairs.yml)
- [Correction de l’attendu du test hôte](https://github.com/MariusYvard/matlab-free-vscode/commit/0cd5a7bb5e3bf036f0753ca8aea121561b0d2285) · [Contrôle de cette correction](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51062910873). Les fichiers embarqués sont ceux de la compilation fonctionnelle ci-dessus. La correction concerne seulement le test externe.
- 363 tests Rust réussis localement et sur GitHub. 193 tests du moteur natif réussis par plateforme, 190 réussis en portable et trois spécifiques au natif écartés. ESLint, TypeScript, formatage Rust, Clippy, 48 modules sans cycle et 36 opérations vérifiés. Les cinq éditions natives passent les contrôles du mode automatique, de WebAssembly forcé et du relais à 45 cas par moteur.
- Les 15 parcours VS Code en profils isolés incluent trois cycles successifs de débogage dans une fenêtre par mode et 24 tests du panneau Tests par mode. Voir [l’audit des échecs initiaux et avertissements de fermeture](architecture-058.md). Le contrôle des références de performance valide 149 800 valeurs par moteur et l’oracle indépendant 395 480 valeurs par mode testé. Le banc historique Windows vérifie 6 861 539 valeurs par moteur à chaque campagne.
- Les six empreintes ci-dessous correspondent aux journaux GitHub et aux archives téléchargées. Les paquets locaux GNU servent au contrôle. Les binaires compilés localement diffèrent de ceux de GitHub. Les différences des autres fichiers se limitent aux fins de lignes. Aucun tag, aucune publication Marketplace.

GitHub a signalé un manque de capacité sur les machines macOS ARM64 avant l’exécution des jobs concernés. Après relance ciblée, la compilation a abouti à la deuxième tentative et les campagnes comparatives aux tentatives 1, 3 et 4. Les mesures des autres plateformes ont été conservées. Les 39 archives GitHub de ces cinq workflows ont été contrôlées par SHA-256.

| VSIX | SHA-256 |
|---|---:|
| matlab-free-vscode-0.58.0.vsix | 2512f2a85af8e73d6cb70d941cf3043b2b3cd9bb998924ae7fb959d160a5143e |
| matlab-free-vscode-darwin-arm64-0.58.0.vsix | 1ed9f816c38f43c898282def3a0e867e15958d0c9b5a9e69687b522163c4bc5e |
| matlab-free-vscode-darwin-x64-0.58.0.vsix | 4403978207f93fc0843139ac63eb9d0e27866f4a34d5e13b069ae4b59dc9aa39 |
| matlab-free-vscode-linux-arm64-0.58.0.vsix | 3ea7bc8575058269e026623592ca940203e2645aa603bf0ea0f896e48b966b94 |
| matlab-free-vscode-linux-x64-0.58.0.vsix | 38dc4e6838c1606f5a8743601b7b4ce430333e82fc80ee44d63480920feae065 |
| matlab-free-vscode-win32-x64-0.58.0.vsix | 7b3f62237ab6a8b692f2ba12d4667e96f2a383067f8a360043e8d94466a5483b |

## Six priorités proposées pour la 0.59

1. **Réduire le P95 avec affichage.** Suivre le trajet du texte jusqu’à la peinture de la fenêtre VS Code, tester le rafraîchissement différé des variables et rejouer des séries longues sans perte de ligne.
2. **Isoler les FFT de 4 096 points.** Comparer les lectures de trame systématiques et différées avec des buffers réutilisés, puis relier les pics aux événements mesurés dans le processus Rust, Node et le système.
3. **Réduire la mémoire des produits incrémentaux.** Mesurer les copies et le coût de conservation des panneaux sur de longues sessions, notamment après passage à des mises à jour dispersées dépassant le seuil.
4. **Approfondir la lecture graphique.** Ajouter un curseur commun entre courbes, des unités paramétrables, la mémorisation des angles et des repères 3D. Contrôler le premier rendu et le fonctionnement avec un lecteur d’écran.
5. **Élargir les projets et données.** Tester les dossiers de classes et les accesseurs sur des projets tiers, conserver le format creux jusqu’au calcul et vérifier dans MATLAB les autres variantes d’export, dont les matrices vides.
6. **Étendre la simulation.** Comparer plusieurs horloges, les interruptions et les pertes sur des réseaux couplés. Distinguer les pas au repos des pas actifs et juxtaposer les courbes des solveurs dans le Scope.
