# MATLAB Free 0.52.0 · mesures du 21 décembre 2026

[Rapport interactif](performances-052.html) · [Données avec worker](benchmark-052.json) · [Données directes](benchmark-052-native.json) · [Reprise et contrôles](benchmark-052-extra.json) · [MATLAB sur Linux](performances.md)

## SVD variable et FFT de taille première

La médiane du script SVD baisse sur les quinze comparaisons natives, le P95 sur quatorze. La médiane du script FFT 997 baisse dans treize cas et son P95 dans huit. En WebAssembly direct les deux médianes et les deux P95 diminuent aussi. Les gains portent sur la préparation des entrées et le calcul réunis. Les deux versions gardent RustFFT comme bibliothèque de transformation. Cette campagne ne permet pas de déclarer les régressions entièrement corrigées sur chaque machine par rapport à la 0.50.0.

La comparaison [0.50 et 0.51](performances-051.md) signalait notamment une hausse de la SVD sur les deux macOS et Linux. Voici les changements de durée entre la 0.51 et la 0.52. Chaque valeur native hébergée indique la médiane des trois variations de médiane, puis leur étendue. Un signe négatif signifie un temps plus court. Les deux lignes locales représentent un seul banc par moteur.

| Plateforme | SVD variable | FFT 997 |
|---|---:|---:|
| win32-x64 | -6,1 % (-7,1 à -6,0 %) | -1,6 % (-1,7 à -1,0 %) |
| linux-x64 | -7,1 % (-8,9 à -2,5 %) | -2,1 % (-2,3 à +17,4 %) |
| linux-arm64 | -7,0 % (-7,6 à -6,8 %) | -0,9 % (-0,9 à -0,5 %) |
| darwin-x64 | -3,5 % (-4,0 à -1,3 %) | -0,4 % (-0,5 à +1,9 %) |
| darwin-arm64 | -5,0 % (-5,0 à -4,4 %) | -2,3 % (-2,5 à -2,2 %) |
| Windows local | -8,7 % | -0,3 % |
| WebAssembly local | -8,0 % | -4,5 % |

Sur macOS Intel et Linux x64, la deuxième campagne montre une hausse de médiane pour la FFT, de 1,9 et 17,4 % respectivement. Le P95 de la première FFT macOS Intel augmente de 46 %. Le P95 de la SVD augmente de 13,8 % sur le premier macOS ARM64. Les bandes de lignes, qui avaient progressé en 0.51, ralentissent souvent sur les deux macOS et Linux ARM64. Il faut conserver ces contrôles lors des prochains changements.

### Ce qui change

- La [réduction de Householder](../core/src/linalg/real.rs) accumule jusqu’à quatre colonnes par passage en conservant l’ordre des additions. Les mises à jour des vecteurs contigus utilisent une boucle simple. La sélection AVX2 reste active sur x64 compatible.
- Les [opérations sur une grille partagée](../core/src/matrix.rs) écrivent directement décalages et mises à l’échelle dans un tampon neuf, sans copier la grille pour la réécrire ensuite. Pour certaines entrées non régulières, les fonctions sinus et cosinus évitent l’appel indirect par coefficient. Cela concerne aussi le coût de préparation des signaux du banc FFT. Aucun changement de tolérance ni de bibliothèque de calcul.
- Les modifications sont mesurées ensemble. Elles n’isolent pas le gain de chaque opération. Les P95 restent sensibles à la charge.

### Protocole et vérification

Le [workflow de comparaison](../.github/workflows/native-pairs.yml) récupère les [VSIX 0.51](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50787219677) et [VSIX 0.52](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50804642185). Les SHA-256 des exécutables extraits sont rapprochés de ceux des deux distributions. Chaque paire alterne l’ordre sur une même machine. Les trois campagnes utilisent potentiellement des machines virtuelles différentes. [Première](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50806531878) · [Deuxième](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50806657513) · [Troisième](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50806777476).

Le [script natif](../test/perf/pipes051.py) inclut les tubes entre Python et le processus Rust. Le portable direct utilise Core dans Node. Chaque script passe 30 fois en chauffe, puis 300 fois chronométré par version. La lecture de la matrice de contrôle est hors chronomètre. Les trames concordent octet par octet pour les 34 650 paires des trois campagnes natives, les 2 310 paires natives Windows locales et les 2 640 paires WebAssembly locales. Pour reproduire la partie directe, suivre les [commandes et le script de la 0.51](performances-051.md#reproduction) en remplaçant les dossiers 50 et 51 par 51 et 52. Le démarrage de VS Code et le dessin ne sont pas inclus.

Le [fichier supplémentaire](benchmark-052-extra.json) conserve le contrôle préalable 0.50 / 0.51 et le passage Windows anticipé hors du banc principal. Les conditions ont varié entre passages. Comparer les membres d’une même paire uniquement.



### Contrôle local supplémentaire contre la 0.50.0

Pour examiner le retour au niveau antérieur aux régressions, les deux anciens moteurs Windows et portable sont directement appariés avec la 0.52.0, après les recettes graphiques. Même protocole et résultats binaires identiques à chaque passage. Le PC était à 100 % d’utilisation CPU juste avant cette série. Ces mesures n’établissent pas une accélération au repos. Les valeurs sont exprimées en millisecondes.

| Mode | Scénario | Médiane 0.50 → 0.52 | P95 0.50 → 0.52 |
|---|---|---:|---:|
| WebAssembly | FFT 997 | 0,14110 → 0,13845 | 1,22486 → 1,30087 |
| WebAssembly | SVD variable | 0,29935 → 0,29805 | 2,90216 → 2,63940 |
| Windows natif | FFT 997 | 0,08530 → 0,08590 | 0,16441 → 0,17697 |
| Windows natif | SVD variable | 0,19770 → 0,19180 | 0,32492 → 0,27752 |

## Windows avec worker

Sur les cinq produits 256 × 256 du test mémoire, le RSS instantané de Node après calcul passe de 79,92 à 79,68 Mio en natif et de 98,32 à 98,74 Mio en portable. Les mesures excluent le processus Rust et VS Code.

Le PC local a atteint 100 % d’utilisation CPU pendant le banc. Une activité Node extérieure au banc a été observée et laissée intacte. Aucune compilation locale lourde ou recette graphique n’a été lancée simultanément. Les chiffres ci-dessous documentent ce passage sous charge et ne permettent pas de prédire une latence au repos.

Le [banc Windows](../test/perf/compare046.cjs) utilise MFV_COMPARE=052, les quatre racines extraites dans l’ordre portable 51, portable 52, Windows 51 et Windows 52, puis le chemin du rapport. Onze démarrages, trois séries de cinq chauffes et 31 mesures par cas chaud. Les entrées fixes peuvent être mises en cache. Les traces de simulation sont décodées dans l’intervalle mesuré. Les résultats matriciels de contrôle sont récupérés ensuite. Les 6 751 595 composantes par mode concordent exactement. Médiane en baisse sur 11/20 en natif et 10/20 en portable. P95 en baisse sur 11/20 et 13/20 respectivement.

Temps en ms, médiane puis P95, dans l’ordre 0.51 → 0.52.

| Scénario | Natif avec worker | WebAssembly avec worker |
|---|---:|---:|
| Démarrage et premier scalaire | 119,8418 → 125,5311 / 162,2208 → 156,5296 | 84,0993 → 90,9549 / 149,5242 → 117,6130 |
| Scalaire à chaud | 0,4588 → 0,4589 / 1,9547 → 1,7351 | 1,4410 → 1,2285 / 8,8368 → 11,8557 |
| Boucle et condition | 0,2781 → 0,2441 / 3,0971 → 3,9237 | 3,9211 → 3,1272 / 17,6535 → 19,5934 |
| Produit 128 × 128 | 0,5689 → 0,6854 / 3,7905 → 3,2958 | 15,2581 → 15,2635 / 50,4515 → 37,9826 |
| Produit 256 × 256 | 0,7438 → 0,7625 / 2,1328 → 2,4800 | 11,7494 → 12,2008 / 23,6935 → 22,1224 |
| Puissance matricielle | 0,3614 → 0,3957 / 0,7930 → 0,9606 | 4,2260 → 4,7624 / 11,6741 → 12,1221 |
| FFT fixe | 1,0702 → 1,0184 / 3,0969 → 2,8582 | 3,0070 → 2,9109 / 8,0289 → 12,3723 |
| Filtrage | 4,2784 → 4,3800 / 10,0277 → 11,0356 | 2,3399 → 2,2245 / 7,7953 → 6,2619 |
| SVD fixe | 2,8432 → 2,5038 / 7,7385 → 6,3583 | 3,7453 → 4,2399 / 12,8172 → 11,7156 |
| Réponse indicielle | 1,6055 → 1,3987 / 3,8039 → 3,6542 | 4,3987 → 5,2308 / 16,3415 → 17,9866 |
| Boucle de rétroaction MDL | 0,3778 → 0,3757 / 0,6087 → 0,6601 | 2,5959 → 0,6024 / 8,1735 → 4,6321 |
| Produit variable | 1,4067 → 1,7653 / 5,0857 → 5,5875 | 5,7094 → 4,7484 / 19,2997 → 16,4262 |
| FFT à une fréquence variable | 3,3366 → 3,3235 / 7,9192 → 9,4438 | 5,1634 → 3,7771 / 20,6541 → 18,5265 |
| Système linéaire | 0,3629 → 0,3460 / 1,8081 → 1,4341 | 4,1906 → 4,3369 / 10,3998 → 9,7701 |
| Produits vectoriels | 3,5986 → 3,6779 / 10,2112 → 8,3686 | 12,0239 → 10,8544 / 37,4809 → 39,4625 |
| FFT à deux fréquences variables | 4,3532 → 4,6830 / 14,7048 → 12,6428 | 13,6453 → 17,4655 / 33,4931 → 32,2577 |
| FFT complexe 997 | 2,8301 → 2,7155 / 9,9071 → 8,0179 | 18,4564 → 19,5883 / 38,1769 → 35,6044 |
| SVD variable | 0,5054 → 0,4496 / 3,8929 → 3,4602 | 6,4472 → 6,4279 / 19,2860 → 16,4147 |
| SVD et rang | 0,9802 → 1,0987 / 8,6222 → 9,0548 | 2,7852 → 2,9902 / 8,5591 → 7,6911 |
| Produit à trois bandes variables | 3,1787 → 2,6835 / 9,8969 → 7,1732 | 2,2065 → 1,4588 / 8,5881 → 6,2753 |
| Diffusion périodique | 3,0914 → 2,7530 / 9,2166 → 9,7261 | 2,9422 → 2,9670 / 7,5192 → 9,0381 |

## Reprise après interruption

Le banc utilise les sources RustSession de chaque version et les workers réellement extraits. Dans chaque session, créer M = [1 2; 3 4], puis effectuer 255 écritures de k et de M(1,1). Interrompre la commande suivante avant sa validation, chronométrer la première relecture de M, puis contrôler ses quatre valeurs et k. En 0.51, 256 commandes sont rejouées. En 0.52, un instantané validé et une commande suffisent. Le coût des instantanés est inclus dans la colonne de préparation. Les premiers essais du protocole ont permis de rectifier le compte attendu, car une entrée reste après le deuxième instantané.

Les deux versions alternent en premier sur douze paires par mode. Mesures en ms, médiane puis P95. Les durées incluent la création des workers. Les effets de la charge sont particulièrement importants sur ce petit échantillon.

| Moteur | Version | 256 écritures | Reprise et relecture |
|---|---|---:|---:|
| native | 0.51.0 | 248,5738 / 2092,5700 | 256,2673 / 2144,8691 |
| native | 0.52.0 | 343,5269 / 3235,7579 | 156,0839 / 378,8321 |
| wasm | 0.51.0 | 533,7910 / 8915,8620 | 1703,9276 / 6293,0847 |
| wasm | 0.52.0 | 702,5302 / 3508,3987 | 86,1632 / 133,1583 |
