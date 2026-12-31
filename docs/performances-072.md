# Performances de la 0.72.0 face à la 0.71.0

[Rapport hors ligne](performances-072.html) · [Données et machines](benchmark-072.json) · [Historique](historique-072.md) · [FFT et ordre](fft-072.md) · [Plans Rust](runtime-072.md) · [Interface](interface-072.md)

Chaque triplet se lit **baisses / égalités / hausses** de durée. Une baisse est favorable. Chaque édition conserve huit scénarios critiques de 5 000 appels, quatre séries longues de 20 000 et six scénarios de worker de 1 000. Les mesures de chaque version proviennent du même hôte dans une paire. Les cinq passages suivent les ordres AB, BA, AB, BA, AB avec alternance interne. Les valeurs sont des médianes de variations relatives appariées. Les scénarios récurrents dans deux séries restent deux observations distinctes du protocole.

| Édition | P50 | P90 | P95 | P99 | P99,9 | Maximum |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| darwin-arm64 | 15 / 3 / 0 | 14 / 2 / 2 | 16 / 1 / 1 | 9 / 0 / 9 | 7 / 0 / 11 | 11 / 0 / 7 |
| darwin-x64 | 16 / 1 / 1 | 17 / 0 / 1 | 16 / 0 / 2 | 16 / 0 / 2 | 12 / 0 / 6 | 8 / 0 / 10 |
| linux-arm64 | 15 / 3 / 0 | 15 / 3 / 0 | 15 / 1 / 2 | 12 / 0 / 6 | 9 / 0 / 9 | 13 / 0 / 5 |
| linux-x64 | 15 / 1 / 2 | 16 / 1 / 1 | 15 / 1 / 2 | 13 / 0 / 5 | 12 / 0 / 6 | 13 / 0 / 5 |
| wasm | 15 / 3 / 0 | 16 / 0 / 2 | 15 / 1 / 2 | 16 / 0 / 2 | 13 / 0 / 5 | 11 / 0 / 7 |
| win32-x64 | 15 / 3 / 0 | 16 / 2 / 0 | 16 / 1 / 1 | 13 / 0 / 5 | 11 / 0 / 7 | 10 / 0 / 8 |
| Ensemble | 91 / 14 / 3 | 94 / 8 / 6 | 93 / 5 / 10 | 79 / 0 / 29 | 64 / 0 / 44 | 66 / 0 / 42 |

## Effet du passage et de la machine

| Campagne | Ordre | P50 | P90 | P95 | P99 | P99,9 | Maximum |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960599723) | AB | 89 / 10 / 9 | 89 / 5 / 14 | 89 / 2 / 17 | 70 / 0 / 38 | 64 / 0 / 44 | 62 / 0 / 46 |
| [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960610156) | BA | 88 / 9 / 11 | 89 / 7 / 12 | 84 / 3 / 21 | 77 / 1 / 30 | 51 / 0 / 57 | 53 / 0 / 55 |
| [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960618258) | AB | 85 / 11 / 12 | 89 / 5 / 14 | 88 / 1 / 19 | 64 / 0 / 44 | 64 / 0 / 44 | 64 / 0 / 44 |
| [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960625323) | BA | 88 / 10 / 10 | 88 / 7 / 13 | 79 / 3 / 26 | 69 / 0 / 39 | 56 / 0 / 52 | 56 / 0 / 52 |
| [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960631668) | AB | 90 / 11 / 7 | 95 / 2 / 11 | 87 / 3 / 18 | 66 / 0 / 42 | 58 / 0 / 50 | 59 / 0 / 49 |

Les quantiles sont interpolés sur les observations triées. La colonne Maximum compare les cinq maxima par paire. Les valeurs absolues des maxima présentées ailleurs sont les pires des cinq passages, qui peuvent être distincts. Le P99,9 des séries courtes et le maximum servent au diagnostic. Avec cinq paires, même cinq signes concordants donnent une probabilité bilatérale de 0,0625 au test des signes sous indépendance et sans égalité. L’étendue observée ne constitue donc pas un intervalle de confiance à 95 %.

| Édition | Processeur et système relevés | RAM libre avant (Gio) | P50 série critique (µs)¹ | P50 worker (µs)¹ | Pics ≥ 1 ms | Pics ≥ 10 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| darwin-arm64 | Apple M1 (Virtual) · darwin 25.6.0 | 0,15–0,54 | 49,89 | 80,50 | 388 → 399 | 10 → 8 |
| darwin-x64 | Intel(R) Core(TM) i7-8700B CPU @ 3.20GHz · darwin 24.6.0 | 7,26–7,49 | 198,70 | 339,00 | 5664 → 5340 | 209 → 193 |
| linux-arm64 | unknown · linux 7.0.0-1020-azure | 14,45–14,49 | 66,45 | 132,50 | 31 → 24 | 0 → 0 |
| linux-x64 | AMD EPYC 7763 64-Core Processor · linux 7.0.0-1020-azure / AMD EPYC 9V45 96-Core Processor · linux 7.0.0-1020-azure / AMD EPYC 9V74 80-Core Processor · linux 7.0.0-1020-azure | 14,01–14,30 | 49,94 | 96,00 | 73 → 54 | 0 → 0 |
| wasm | AMD EPYC 7763 64-Core Processor · win32 10.0.26100 / AMD EPYC 9V45 96-Core Processor · win32 10.0.26100 / AMD EPYC 9V74 80-Core Processor · win32 10.0.26100 | 13,41–13,44 | 10,00 | 60,50 | 53 → 50 | 5 → 0 |
| win32-x64 | AMD EPYC 7763 64-Core Processor · win32 10.0.26100 / AMD EPYC 9V45 96-Core Processor · win32 10.0.26100 / AMD EPYC 9V74 80-Core Processor · win32 10.0.26100 | 13,19–13,44 | 41,60 | 84,50 | 30 → 22 | 0 → 0 |

¹ Médiane des médianes des scénarios par famille. Les machines diffèrent selon les architectures. Le portable de ces cinq comparaisons tourne sur le runner Windows. Les passages entre versions utilisent Node 24.24.0, les essais courts sont rejoués sous [Node 26.15.1](https://nodejs.org/en/download/current). Les valeurs de mémoire instantanée du processus et du tas figurent dans records. Elles ne mesurent pas les copies. Les [sources du protocole](../.github/workflows/qualify-072.yml) distinguent le chemin du noyau, les appels du worker et les essais graphiques.

## Hausses reproductibles et sensibilité à l’ordre

Le [relevé complet](regressions-072.md) conserve toutes les hausses, leur plage et le sens des cinq passages. Ici seules les hausses cinq fois sur cinq aux P50, P95 ou P99 sont détaillées. La coïncidence avec une étape lente, un changement de machine ou un ordre ne démontre pas sa causalité.

| Édition | Série | Scénario | Indicateur | µs | Variation | Étendue | Observation |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| win32-x64 | critical | shape-256x256x256 | P99 | 203,00 → 204,20 | +0,8 % | +0,1 % à +2,3 % | Matrice, voie dense, hausse sur 2/6 |

## Suivi des régressions reproductibles de la 0.71

Pour chaque indicateur, seules les hausses constatées dans les cinq paires de la 0.71 sont suivies ici. Une baisse actuelle dans les cinq nouvelles paires confirme une amélioration face à la 0.71 sur les machines de cette campagne. Elle ne démontre pas à elle seule un retour au niveau absolu de la 0.70. Les séries mixtes et les nouvelles hausses restent dans les annexes.

| Indicateur | Hausses 5/5 précédentes | Paires toutes en baisse | Résultat mixte ou égalité | Paires toutes en hausse |
|---|---:|---:|---:|---:|
| p50 | 6 | 3 | 3 | 0 |
| p90 | 6 | 3 | 3 | 0 |
| p95 | 6 | 3 | 3 | 0 |
| p99 | 3 | 1 | 2 | 0 |
| p999 | 4 | 0 | 4 | 0 |
| max | 5 | 0 | 5 | 0 |

### FFT et produits sous charge

Pour les FFT et les produits, une hausse de queue peut coïncider avec une collecte mémoire, un changement de fréquence ou l’attente d’un processus. Les diagnostics d’ordre ne permettent pas d’attribuer tous les pics à l’algorithme. Les mises à jour d’une seule ligne bénéficient d’une écriture directe, tandis que la préparation du panneau, le contrôle d’alias et les copies éventuelles restent inclus.

| Scénario critique | P50 médian des six variations | P95 médian | P99 médian | Hausses P95 dans cinq paires |
|---|---:|---:|---:|---|
| fft-1025-real | -2,1 % | -1,7 % | -2,1 % | — |
| fft-4096-complex | -3,1 % | -5,8 % | -9,8 % | — |
| fft-997-complex | -2,2 % | -1,6 % | -1,7 % | — |
| rows-3-auto | -2,1 % | -0,4 % | -2,3 % | — |
| shape-256x256x256 | -2,4 % | -2,2 % | -0,8 % | — |
| shape-32x32x32 | -2,7 % | -3,5 % | -5,2 % | — |
| shape-384x64x32 | -3,3 % | -2,6 % | -0,2 % | — |
| shape-512x64x32 | -3,0 % | -2,3 % | -1,1 % | — |

### Ce qui change selon l’édition

- **WebAssembly.** Sur 5 000 appels, la FFT complexe de 4 096 points baisse dans les cinq passages au P50 et au P95, avec des variations appariées médianes de −15,79 % et −12,86 %. Pour 997 points, le P50 baisse de 8,27 % et le P95 de 7,65 %. Sur 20 000 appels, les P99 reculent respectivement de 10,54 % et 6,41 %. Les répétitions côté worker restent sensibles au transport. Le P95 de repeat-singular monte de 2,56 %.
- **Windows x64.** Le P95 de la FFT complexe de 997 points sur 20 000 appels baisse à chaque passage. Le produit 256 × 256 est le seul des 108 couples dont le P99 monte cinq fois, de 0,84 % en médiane appariée. Les médianes de P99 passent de 203,0 à 204,2 µs. Le P50 de la même opération baisse de 1,11 %. Le P99,9 du produit 32 × 32 monte de 7,37 %.
- **Linux x64.** Le produit 32 × 32 a la plus forte hausse médiane au P50, +7,17 %. Son P95 recule de 0,73 %. Pour rows-3-auto, le P99,9 et le maximum montent aux cinq passages. Le nombre de lignes éditées distingue ce cas du chemin optimisé pour une seule ligne.
- **Linux ARM64.** Le P95 du produit 512 × 64 par 64 × 32 baisse de 3,04 %. Le P99,9 du cas 384 × 64 par 64 × 32 augmente de 5,02 % sur la série critique. Le P99 de cette dernière, en hausse systématique sur la 0.71, est désormais mixte et proche de zéro en variation.
- **macOS ARM64.** Le produit 384 × 64 par 64 × 32 progresse au P50 des séries longues de 4,08 % mais son maximum monte de 26,24 %. Sur 20 000 FFT complexes de 4 096 points, les variations sont de −4,06 % au P50, +3,29 % au P95 et +15,90 % au P99. Le maximum monte à chaque passage.
- **macOS Intel.** La répétition du grand produit affiche +0,65 % au P50, +3,98 % au P95 et +14,51 % au P99. Sur les 18 scénarios, 16 P95 baissent et deux montent. Les durées de calcul et les [temps de manipulation du graphique](performances-072.md) sont indépendants.

Les 108 couples ne montrent aucune hausse sur les cinq passages au P50, au P90 ou au P95. On en compte une au P99, six au P99,9 et quatre au maximum. Ce critère de répétition ne remplace ni les variations médianes ni une estimation statistique de la probabilité d’un extrême. Voir le [détail par indicateur](regressions-072.md) et les [écarts de sinus sur la SVD](svd-072.md).

### VS Code et commandes brèves

Sur les [profils de Windows](interface-072.md), le P95 de la section fixe native passe de 0,836 à 1,876 ms, en hausse sur les trois passages. Sur quinze pointes instrumentées dans une expérience distincte, onze ont été dominées par le retour de la commande et quatre par son entrée. La charge système médiane de 85,5 à 100 % et la séparation des expériences empêchent d’attribuer ces quinze pointes à la cause du ralentissement initial. Les sections avec affichage progressent au P95 de 13,6 % en natif et de 8,1 % en portable. Deux rappels du navigateur indiquent un délai de rendu et ne datent pas le rafraîchissement physique du moniteur.

Le passage d’une commande par le worker reste un coût important face à MATLAB, particulièrement pour les petits tableaux. Sur 11 111 cas conformes aux deux passages et sur les 21 dernières mesures, 82 médianes natives et 516 médianes portables sont inférieures deux fois à celles de MATLAB avec eval. Les cinq lignes de référence instables proviennent de detrend en simple précision. Le détail des groupes et les chronomètres directs figurent dans les [mesures par expression](ratios-072.md) et le [bilan des campagnes](performances-072.md).


## Ce que coûte le worker

La sonde détaillée utilise 300 requêtes par scénario et par passage. Les P50 de chaque étape sont indépendants. La colonne « total » provient de la mesure de bout en bout instrumentée. L’aller et le retour incluent l’ordonnancement entre threads. En natif, la mesure interne de Rust est séparée du temps de communication interprocessus estimé sur la même requête. Aucun P50 ne doit être obtenu en soustrayant deux percentiles. Les autres cas et les latences extrêmes sont filtrables dans le rapport interactif.

| Édition · profil large | Aller µs | File | Encodage | Rust | IPC | Décodage | Retour | Total 0.71 → 0.72 | Sans sonde¹ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| darwin-arm64 | 34,00 | 2,00 | 13,00 | 160,00 | 71,00 | 11,00 | 46,00 | 386,50 → 352,50 | 30,00 |
| darwin-x64 | 104,00 | 2,00 | 19,00 | 358,00 | 182,00 | 15,00 | 128,50 | 839,50 → 824,50 | 194,00 |
| linux-arm64 | 52,00 | 1,00 | 10,00 | 121,50 | 86,00 | 8,00 | 53,00 | 346,00 → 339,00 | 49,00 |
| linux-x64 | 30,00 | 1,00 | 7,00 | 108,00 | 57,50 | 7,00 | 38,00 | 267,00 → 257,50 | 39,00 |
| wasm | 26,00 | — | 6,00 | 126,00 | — | 6,00 | 39,00 | 210,00 → 206,00 | 31,00 |
| win32-x64 | 26,00 | 1,00 | 6,00 | 124,00 | 52,00 | 7,00 | 32,00 | 256,00 → 252,50 | 40,00 |

¹ La répétition sans profilage autorise des raccourcis différents et ne suffit pas à isoler le coût de la sonde. Les canaux compacts sont mesurés séparément ci-dessous.

## Canal texte de RustSession

Le scénario répété recalcule une première fois une matrice 256 × 256 et réutilise la réponse silencieuse admissible. Le second modifie à chaque tour un vecteur de 64 sinus. Cinq séries de 5 000 commandes par édition et scénario suivent 500 appels de chauffe. Les réponses JSON reconstruites sont identiques entre versions à chaque appel. Pour le vecteur variable, la trame des 64 valeurs est comparée après chaque commande. Pour la matrice, les confrontations ont lieu de part et d’autre de la série. Ces mesures supplémentaires sont séparées des 108 couples historiques.

Les temps sont en µs. Les changements sont les médianes de cinq variations appariées. Les octets désignent le contenu UTF-8 des réponses, sans l’enveloppe du port. Une chaîne vide a un coût de transmission non nul.

| Cible | Entrée | P50 | P95 | P99 | P99,9 | Max absolu | Références courtes | Octets UTF-8 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| darwin-arm64 | repeat | +0,2 % | -1,1 % | -0,8 % | +12,3 % | 2273.0 → 2208.1 | 25000 / 25000 | 0 → 0 |
| darwin-arm64 | changing | -3,6 % | -4,8 % | -3,2 % | +44,8 % | 11815.5 → 12520.7 | 25000 / 25000 | 0 → 0 |
| darwin-arm64 | matrix | -1,4 % | -1,4 % | -0,5 % | +0,5 % | 3561.4 → 1142.3 | — | — |
| darwin-arm64 | nd | -1,2 % | -2,8 % | +0,0 % | -14,3 % | 4284.3 → 3408.3 | — | — |
| darwin-arm64 | unique | -1,4 % | -3,1 % | +0,3 % | -8,3 % | 5884.5 → 66916.4 | — | — |
| darwin-x64 | repeat | +0,4 % | +0,7 % | -0,1 % | +25,9 % | 12115.9 → 27213.4 | 25000 / 25000 | 0 → 0 |
| darwin-x64 | changing | -2,3 % | -2,5 % | -3,0 % | +7,6 % | 79483.0 → 103057.1 | 25000 / 25000 | 0 → 0 |
| darwin-x64 | matrix | -0,5 % | -1,2 % | +0,4 % | -9,6 % | 39967.0 → 21591.6 | — | — |
| darwin-x64 | nd | -1,2 % | -1,0 % | +1,4 % | +23,0 % | 21848.2 → 10222.2 | — | — |
| darwin-x64 | unique | -0,8 % | -0,7 % | -2,4 % | +4,9 % | 104536.5 → 58103.9 | — | — |
| wasm | repeat | +0,0 % | +0,7 % | +10,0 % | +8,6 % | 3037.3 → 3567.6 | 25000 / 25000 | 0 → 0 |
| wasm | changing | -5,9 % | -5,4 % | -4,4 % | -7,5 % | 963.2 → 1052.8 | 25000 / 25000 | 0 → 0 |
| wasm | matrix | -3,1 % | -5,0 % | -3,0 % | +41,5 % | 733.8 → 2875.4 | — | — |
| wasm | nd | -3,8 % | -3,3 % | -1,3 % | +20,4 % | 2559.7 → 2229.6 | — | — |
| wasm | unique | -4,6 % | -5,2 % | -6,7 % | -12,4 % | 1414.8 → 2692.7 | — | — |
| linux-x64 | repeat | -0,1 % | -0,1 % | -0,2 % | +0,6 % | 2083.8 → 2032.2 | 25000 / 25000 | 0 → 0 |
| linux-x64 | changing | -5,1 % | -2,5 % | -3,8 % | -11,2 % | 1922.8 → 2987.7 | 25000 / 25000 | 0 → 0 |
| linux-x64 | matrix | -1,3 % | -1,7 % | +0,7 % | -1,1 % | 1723.5 → 1755.2 | — | — |
| linux-x64 | nd | +1,3 % | -0,1 % | +0,5 % | +10,6 % | 1688.9 → 1206.9 | — | — |
| linux-x64 | unique | -2,0 % | -0,9 % | -0,1 % | -0,6 % | 2246.1 → 1516.7 | — | — |
| linux-arm64 | repeat | -0,5 % | -0,8 % | -0,2 % | -13,3 % | 1975.3 → 1911.5 | 25000 / 25000 | 0 → 0 |
| linux-arm64 | changing | -5,0 % | -4,1 % | -6,7 % | +4,3 % | 1336.5 → 1765.5 | 25000 / 25000 | 0 → 0 |
| linux-arm64 | matrix | -1,8 % | -1,6 % | +2,1 % | -1,7 % | 1242.6 → 1260.4 | — | — |
| linux-arm64 | nd | -1,1 % | -0,5 % | -2,0 % | +7,4 % | 1228.9 → 1013.5 | — | — |
| linux-arm64 | unique | -1,1 % | -1,6 % | -2,6 % | -11,7 % | 1082.4 → 1084.8 | — | — |
| win32-x64 | repeat | +0,4 % | -0,3 % | +0,1 % | +8,3 % | 1413.5 → 1389.9 | 25000 / 25000 | 0 → 0 |
| win32-x64 | changing | -3,0 % | -2,1 % | +0,1 % | -10,8 % | 1185.7 → 1057.3 | 25000 / 25000 | 0 → 0 |
| win32-x64 | matrix | -0,9 % | -1,0 % | -1,1 % | -9,2 % | 1074.8 → 1475.7 | — | — |
| win32-x64 | nd | -1,0 % | -1,5 % | -0,1 % | +5,3 % | 1096.3 → 1537.0 | — | — |
| win32-x64 | unique | -0,4 % | -0,5 % | -0,7 % | +4,7 % | 1147.0 → 1232.1 | — | — |

Les lignes matrix et nd alternent les cibles de sortie de commandes répétées. La ligne unique renouvelle un coefficient à chaque appel. Les cinq séries comportent des contrôles de contenu et de forme. Les lignes sans volumes ne mesurent pas la taille du message.

## Affichage dans VS Code Windows

Les deux éditions ont été ouvertes dans des profils isolés. Les médianes des trois quantiles de chaque groupe sont exprimées en millisecondes. Une section répétée avec affichage peut réutiliser une réponse. Le rappel graphique est un repère logiciel, sans mesure du balayage physique de l’écran.

| Édition | Repère | P50 | P90 | P95 | P99 | Médiane des maxima |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| native | Section fixe | 0,339 → 0,397 | 0,648 → 0,783 | 0,836 → 1,876 | 4,354 → 9,582 | 16,632 → 50,719 |
| native | Section avec affichage | 0,345 → 0,359 | 0,735 → 0,670 | 1,008 → 0,871 | 2,569 → 3,547 | 36,188 → 20,026 |
| native | Dernière commande → rendu | 32,655 → 32,287 | 50,745 → 41,129 | 51,921 → 45,161 | 57,796 → 55,345 | 354,133 → 60,149 |
| native | Rendu tardif | 33,726 → 32,302 | 51,157 → 44,729 | 53,140 → 47,005 | 62,959 → 50,028 | 67,102 → 50,355 |
| wasm | Section fixe | 0,360 → 0,339 | 0,682 → 0,592 | 1,759 → 0,764 | 15,441 → 16,968 | 28,152 → 51,749 |
| wasm | Section avec affichage | 0,353 → 0,330 | 0,655 → 0,658 | 0,886 → 0,815 | 4,835 → 1,475 | 32,873 → 20,764 |
| wasm | Dernière commande → rendu | 37,479 → 31,133 | 57,550 → 39,445 | 60,715 → 45,229 | 68,512 → 57,441 | 73,383 → 59,394 |
| wasm | Rendu tardif | 34,978 → 31,184 | 51,489 → 41,227 | 58,098 → 42,543 | 63,979 → 50,278 | 65,078 → 50,571 |

### Vues liées dans Chromium · millisecondes

| Hôte Chromium | Mesure | Ouverture | Premier geste | P50 | P95 | P99 | Max |
|---|---|---:|---:|---:|---:|---:|---:|
| linux-x64 | frame | 56,00 → 59,10 | 20,80 → 21,10 | 19,90 → 20,00 | 20,30 → 20,21 | 21,56 → 21,34 | 22,10 → 22,00 |
| linux-x64 | sync | 41,50 → 44,80 | 0,10 → 0,00 | 0,10 → 0,10 | 0,10 → 0,20 | 0,20 → 0,20 | 0,20 → 0,20 |
| linux-x64 | twoFrames | 65,90 → 67,80 | 33,40 → 33,30 | 33,30 → 33,30 | 33,40 → 33,40 | 33,50 → 33,48 | 33,70 → 35,50 |
| darwin-x64 | frame | 150,70 → 165,80 | 41,50 → 16,90 | 27,40 → 23,20 | 114,10 → 106,90 | 135,18 → 123,68 | 141,90 → 134,90 |
| darwin-x64 | sync | 97,60 → 89,90 | 0,20 → 0,10 | 0,10 → 0,10 | 0,20 → 0,20 | 0,30 → 0,30 | 0,40 → 0,40 |
| darwin-x64 | twoFrames | 178,10 → 199,10 | 114,50 → 100,10 | 58,90 → 55,70 | 157,54 → 150,86 | 199,75 → 202,04 | 221,30 → 228,40 |
| darwin-arm64 | frame | 91,60 → 68,10 | 59,50 → 33,30 | 31,00 → 28,30 | 72,08 → 57,73 | 81,64 → 77,14 | 84,60 → 93,10 |
| darwin-arm64 | sync | 65,00 → 49,40 | 0,10 → 0,10 | 0,10 → 0,10 | 0,20 → 0,20 | 0,30 → 0,28 | 0,50 → 0,30 |
| darwin-arm64 | twoFrames | 104,40 → 89,30 | 77,20 → 62,20 | 56,70 → 52,15 | 114,28 → 96,96 | 132,08 → 131,33 | 141,20 → 158,20 |

## Scripts et simulation sur le runner de référence

La campagne scientifique Linux x64 sur AMD EPYC 9V45 96-Core Processor mesure MATLAB R2025b ou Simulink, la session Rust release sans Node et les workers recompilés pour ce contrôle. Le temps Rust inclut le traitement de la source ou la simulation. Les entrées variables et la répétition de scripts sont [décrites dans le banc](../core/examples/timings.rs). Chaque cellule donne P50 / P95 en ms, sur 31 appels après cinq échauffements. L’export des résultats a lieu hors chronomètre. Le coût de Simulink inclut ses propres étapes de lancement du modèle.

Correspondance SHA-256 du VSIX de cette campagne avec le paquet livré · wasm distinct, linux-x64 distinct. Les deux passages par expression ci-dessous utilisent directement les paquets livrés.

| Script | Valeurs | MathWorks | Rust | Worker natif | Worker WASM | Mode auto |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| matrix | 16384 | 0,3440 / 0,3620 | 0,0128 / 0,0150 | 0,0267 / 0,0416 | 0,0304 / 0,0595 | 0,0281 / 0,0543 |
| large | 65536 | 1,6280 / 1,6505 | 0,0437 / 0,0512 | 0,0228 / 0,0337 | 0,0270 / 0,0478 | 0,0265 / 0,0373 |
| power | 4096 | 0,0970 / 0,1090 | 0,0054 / 0,0056 | 0,0262 / 0,0310 | 0,0272 / 0,0407 | 0,0328 / 0,0396 |
| fourier | 8192 | 0,1640 / 0,1870 | 0,0370 / 0,0517 | 0,1213 / 0,2046 | 0,1613 / 0,7657 | 0,1191 / 0,2020 |
| filtering | 16384 | 0,3740 / 0,3900 | 0,1012 / 0,1159 | 0,1973 / 0,3088 | 0,2866 / 0,7876 | 0,2095 / 0,3252 |
| singular | 40 | 0,0910 / 0,1020 | 0,0036 / 0,0038 | 0,0254 / 0,0461 | 0,0265 / 0,0444 | 0,0251 / 0,0512 |
| response | 2001 | 0,9750 / 1,0820 | 0,0433 / 0,0495 | 0,0931 / 0,1745 | 0,0923 / 0,1725 | 0,0960 / 0,1764 |
| simulation | 201 | 48,6380 / 52,8440 | 0,0160 / 0,0164 | 0,0750 / 0,2148 | 0,0773 / 0,1580 | 0,1007 / 0,2459 |
| drift | 16384 | 0,6330 / 0,6775 | 0,0137 / 0,0141 | 0,0698 / 0,1592 | 0,0758 / 1,3787 | 0,0706 / 0,1548 |
| sweep | 8192 | 0,5000 / 0,6645 | 0,0586 / 0,0687 | 0,1614 / 0,3873 | 0,2609 / 1,0750 | 0,1631 / 0,2749 |
| solve | 48 | 0,3880 / 0,4545 | 0,0113 / 0,0115 | 0,0603 / 0,1681 | 0,0907 / 0,9987 | 0,0611 / 0,1594 |
| vector | 3072 | 0,0430 / 0,0565 | 0,0076 / 0,0119 | 0,0801 / 0,2446 | 0,0800 / 0,4320 | 0,0809 / 0,1777 |
| changing | 8192 | 0,5240 / 0,6970 | 0,0698 / 0,0781 | 0,1602 / 0,2285 | 0,2785 / 0,6355 | 0,1624 / 0,2226 |
| primefft | 997 | 0,3610 / 0,4000 | 0,0186 / 0,0187 | 0,0707 / 0,1874 | 0,1147 / 0,6997 | 0,0697 / 0,1524 |
| varysvd | 40 | 0,3730 / 0,4085 | 0,0996 / 0,1064 | 0,1698 / 0,2478 | 0,2798 / 0,4208 | 0,1625 / 0,2547 |
| rankpair | 41 | 0,5040 / 0,5335 | 0,0993 / 0,1055 | 0,1740 / 0,2473 | 0,2938 / 0,6286 | 0,1676 / 0,2525 |

| Démarrage | Création et requête (11) | Requête chaude (31) |
| --- | ---: | ---: |
| WASM | 33,2273 / 40,6271 | 0,0248 / 0,0278 |
| Natif | 21,5543 / 23,6900 | 0,0248 / 0,0292 |
| Auto | 32,8515 / 39,3269 | 0,0246 / 0,0298 |
## Deux passages de 11 116 expressions chacun

### Passage 1
Le [rejeu sur le même runner Linux x64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52959415772) utilise les deux VSIX contrôlés du build 52957273087. Le script régénère les expressions du dépôt puis les compare à la liste de référence. Sur les 11116 expressions acceptées par MATLAB, 11116 ont passé les vérifications de type, dimensions et valeurs dans le corpus et dans les deux workers après chronométrage. Seules celles-ci participent au classement.

Chaque expression est affectée alternativement à deux variables, sans affichage. Cinq échauffements précèdent 31 observations. MATLAB exécute la commande avec eval et une horloge tic/toc. Les workers Node 24.24.0 chronomètrent la requête run jusqu’au retour du message structuré, transport inclus. Les deux moteurs de l’extension passent dans un ordre alterné après MATLAB. Les sessions restent ouvertes. Les écritures MAT de contrôle sont hors chronomètre. L’alternance évite le raccourci de réponse répétée, les caches de calcul restent actifs.

Les chiffres ci-dessous comptent les expressions dont le temps est inférieur à celui de MATLAB. Le ratio est la médiane des rapports individuels moteur / MATLAB. Une valeur supérieure à 1 indique une durée plus longue. Les temps sont en microsecondes.

| Moteur | P50 inférieur | P95 inférieur | Médiane des ratios P50 | Médiane des ratios P95 |
|---|---:|---:|---:|---:|
| Natif Linux x64 | 98 | 7194 | 3.59 | 0.84 |
| WASM SIMD | 653 | 10891 | 1.89 | 0.44 |

Médiane des P50 individuels, en µs · MATLAB 12.00 · natif 43.89 · WASM 22.73.

Le corpus contient beaucoup de petites entrées et de tableaux vides. Les durées incluent l’interpréteur, la gestion de session et, côté extension, le passage par le worker. Le classement ne mesure pas uniquement les noyaux numériques. Une seule machine a été utilisée pour cette comparaison, distincte des cinq campagnes interversions. Les mesures détaillées, les refus et les divergences figurent dans expressions-072.html et expressions-072.zip dans la livraison.

### Sensibilité à la mise en régime

Après les cinq échauffements, les observations 4 et 5 sous MATLAB ont des médianes de 142 et 100 µs, contre 12 µs à la dernière. Ces deux pics pèsent sur le P95 des 31 appels. Leur origine interne reste à confirmer. Le tableau suivant est un diagnostic a posteriori sur les 21 dernières observations des mêmes séries, sans modifier la mesure principale. Le P95 correspond alors à la deuxième plus grande durée, avec une précision limitée.

| Moteur | P50 médian (µs) | P95 médian (µs) | P50 inférieur à MATLAB | P95 inférieur à MATLAB |
|---|---:|---:|---:|---:|
| MATLAB | 12.00 | 12.00 | - | - |
| Natif Linux x64 | 43.86 | 51.55 | 91 | 187 |
| WASM SIMD | 22.72 | 26.12 | 626 | 671 |

Sur ces petites expressions, MATLAB reste généralement plus rapide en régime établi. Le P95 initial ne suffit donc pas pour conclure à un avantage durable de latence des workers.

### Passage 2
Le [rejeu sur le même runner Linux x64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52959419911) utilise les deux VSIX contrôlés du build 52957273087. Le script régénère les expressions du dépôt puis les compare à la liste de référence. Sur les 11116 expressions acceptées par MATLAB, 11111 ont passé les vérifications de type, dimensions et valeurs dans le corpus et dans les deux workers après chronométrage. Seules celles-ci participent au classement.

Chaque expression est affectée alternativement à deux variables, sans affichage. Cinq échauffements précèdent 31 observations. MATLAB exécute la commande avec eval et une horloge tic/toc. Les workers Node 24.24.0 chronomètrent la requête run jusqu’au retour du message structuré, transport inclus. Les deux moteurs de l’extension passent dans un ordre alterné après MATLAB. Les sessions restent ouvertes. Les écritures MAT de contrôle sont hors chronomètre. L’alternance évite le raccourci de réponse répétée, les caches de calcul restent actifs.

Les chiffres ci-dessous comptent les expressions dont le temps est inférieur à celui de MATLAB. Le ratio est la médiane des rapports individuels moteur / MATLAB. Une valeur supérieure à 1 indique une durée plus longue. Les temps sont en microsecondes.

| Moteur | P50 inférieur | P95 inférieur | Médiane des ratios P50 | Médiane des ratios P95 |
|---|---:|---:|---:|---:|
| Natif Linux x64 | 602 | 9390 | 2.22 | 0.52 |
| WASM SIMD | 3785 | 10997 | 1.16 | 0.28 |

Médiane des P50 individuels, en µs · MATLAB 14.00 · natif 43.41 · WASM 16.67.

Le corpus contient beaucoup de petites entrées et de tableaux vides. Les durées incluent l’interpréteur, la gestion de session et, côté extension, le passage par le worker. Le classement ne mesure pas uniquement les noyaux numériques. Une seule machine a été utilisée pour cette comparaison, distincte des cinq campagnes interversions. Les mesures détaillées, les refus et les divergences figurent dans expressions-072-bis.html et expressions-072-bis.zip dans la livraison.

### Sensibilité à la mise en régime

Après les cinq échauffements, les observations 4 et 5 sous MATLAB ont des médianes de 177 et 138 µs, contre 14 µs à la dernière. Ces deux pics pèsent sur le P95 des 31 appels. Leur origine interne reste à confirmer. Le tableau suivant est un diagnostic a posteriori sur les 21 dernières observations des mêmes séries, sans modifier la mesure principale. Le P95 correspond alors à la deuxième plus grande durée, avec une précision limitée.

| Moteur | P50 médian (µs) | P95 médian (µs) | P50 inférieur à MATLAB | P95 inférieur à MATLAB |
|---|---:|---:|---:|---:|
| MATLAB | 14.00 | 16.00 | - | - |
| Natif Linux x64 | 43.42 | 48.89 | 572 | 660 |
| WASM SIMD | 16.54 | 31.13 | 3643 | 3549 |

Sur ces petites expressions, MATLAB reste généralement plus rapide en régime établi. Le P95 initial ne suffit donc pas pour conclure à un avantage durable de latence des workers.

## Stabilité des résultats par expression

Les comparaisons portent sur les 11111 accords communs aux deux passages et aux trois moteurs. Le groupe mixte inclut les égalités sur un seul passage. Un rapport inférieur à 1 est favorable à MATLAB Free. Dans la [ventilation par fonction](ratios-072.md), chaque expression a le même poids. Les [observations brutes](benchmark-expressions-072.json.gz) permettent de refaire les deux analyses.

### 31 dernières observations

| Mode | Mesure | Plus rapide 2 fois | Plus lent 2 fois | Égal 2 fois | Mixte | Rapports 1 / 2 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| NATIVE | P50 | 91 | 10502 | 0 | 518 | 3,59 / 2,22 |
| WASM | P50 | 541 | 7217 | 0 | 3353 | 1,89 / 1,16 |
| NATIVE | P95 | 6797 | 1329 | 0 | 2985 | 0,84 / 0,52 |
| WASM | P95 | 10815 | 43 | 0 | 253 | 0,44 / 0,28 |

| Sélection | Cas | P50 natif inférieur deux fois | P50 WASM inférieur deux fois | P95 natif inférieur deux fois | P95 WASM inférieur deux fois |
|---|---:|---:|---:|---:|---:|
| ensemble | 11111 | 91 | 541 | 6797 | 10815 |
| double | 2696 | 20 | 100 | 1156 | 2505 |
| scalar | 1785 | 14 | 56 | 702 | 1624 |
| row | 1706 | 11 | 73 | 967 | 1661 |
| column | 1699 | 11 | 64 | 956 | 1674 |
| square | 1700 | 12 | 71 | 1000 | 1669 |
| rect | 1656 | 17 | 112 | 1069 | 1644 |
| nd | 1518 | 21 | 133 | 1505 | 1515 |
| empty | 1047 | 5 | 32 | 598 | 1028 |
| single | 2694 | 19 | 112 | 1859 | 2676 |
| complex | 1910 | 12 | 103 | 824 | 1830 |
| logical | 1904 | 27 | 113 | 1374 | 1899 |
| complexSingle | 1907 | 13 | 113 | 1584 | 1905 |

### 21 dernières observations

| Mode | Mesure | Plus rapide 2 fois | Plus lent 2 fois | Égal 2 fois | Mixte | Rapports 1 / 2 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| NATIVE | P50 | 82 | 10530 | 0 | 499 | 3,66 / 2,28 |
| WASM | P50 | 516 | 7362 | 0 | 3233 | 1,94 / 1,19 |
| NATIVE | P95 | 109 | 10373 | 0 | 629 | 4,04 / 2,66 |
| WASM | P95 | 520 | 7413 | 0 | 3178 | 2,08 / 1,35 |

| Sélection | Cas | P50 natif inférieur deux fois | P50 WASM inférieur deux fois | P95 natif inférieur deux fois | P95 WASM inférieur deux fois |
|---|---:|---:|---:|---:|---:|
| ensemble | 11111 | 82 | 516 | 109 | 520 |
| double | 2696 | 18 | 98 | 23 | 103 |
| scalar | 1785 | 14 | 53 | 15 | 49 |
| row | 1706 | 10 | 73 | 14 | 63 |
| column | 1699 | 11 | 59 | 11 | 55 |
| square | 1700 | 12 | 68 | 12 | 64 |
| rect | 1656 | 16 | 108 | 20 | 112 |
| nd | 1518 | 16 | 124 | 32 | 145 |
| empty | 1047 | 3 | 31 | 5 | 32 |
| single | 2694 | 18 | 106 | 26 | 133 |
| complex | 1910 | 10 | 100 | 16 | 91 |
| logical | 1904 | 25 | 102 | 24 | 93 |
| complexSingle | 1907 | 11 | 110 | 20 | 100 |

## Séries longues face à MATLAB

Le [passage 52959410893](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52959410893) utilise les deux paquets Linux x64 et portable du build 52957273087, vérifiés par empreinte. Même machine AMD EPYC 7763 64-Core Processor sous Node v24.24.0 et V8 13.6.233.17-node.66. Les 500 premiers appels et les 5 000 suivants figurent dans steady-072.zip. Les durées ci-dessous en µs excluent les 500 premiers. L’ordre des workers alterne entre scénarios. MATLAB passe en premier. La construction de la commande et la validation finale des deux variables sont hors chronomètre.

Les appels directs laissent MATLAB optimiser les constantes. Ils incluent la sélection de la cible d’affectation et peuvent tomber sous la résolution du chronomètre. Les colonnes eval et worker incluent l’exécution dynamique. Les deux tailles variables renouvellent la commande et les données à chaque itération. Les identifiants a et b alternent dans tous les cas. Les maxima incluent les interruptions système et ne mesurent pas une durée garantie.

| Cas | Voie | P50 | P90 | P95 | P99 | P99,9 | Max | ≥ 1 ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| abs scalaire | direct | 0,000 | 1,000 | 1,000 | 1,000 | 1,000 | 21,000 | 0 |
| abs scalaire | dynamic | 8,000 | 16,000 | 17,000 | 24,000 | 46,000 | 53,000 | 0 |
| abs scalaire | native | 108,578 | 135,987 | 148,357 | 202,590 | 838,540 | 3762,154 | 4 |
| abs scalaire | wasm | 63,939 | 81,855 | 92,324 | 114,316 | 389,107 | 1167,362 | 1 |
| sin matrice 2 × 2 | direct | 0,000 | 1,000 | 1,000 | 1,000 | 1,000 | 1,000 | 0 |
| sin matrice 2 × 2 | dynamic | 16,000 | 20,000 | 21,000 | 41,000 | 51,000 | 93,000 | 0 |
| sin matrice 2 × 2 | wasm | 51,316 | 70,023 | 73,833 | 93,058 | 220,005 | 290,333 | 0 |
| sin matrice 2 × 2 | native | 108,522 | 134,100 | 145,467 | 174,244 | 496,419 | 2175,299 | 2 |
| sum 3D | direct | 2,000 | 2,000 | 2,000 | 3,000 | 19,001 | 25,000 | 0 |
| sum 3D | dynamic | 12,000 | 24,000 | 27,000 | 40,020 | 57,001 | 61,000 | 0 |
| sum 3D | native | 92,298 | 120,810 | 124,256 | 146,696 | 276,750 | 630,890 | 0 |
| sum 3D | wasm | 48,952 | 71,134 | 72,486 | 91,080 | 182,836 | 234,518 | 0 |
| sin variable 64 | direct | 1,000 | 2,000 | 2,000 | 2,000 | 9,000 | 21,000 | 0 |
| sin variable 64 | dynamic | 202,000 | 225,000 | 236,000 | 291,000 | 1548,414 | 41830,000 | 7 |
| sin variable 64 | wasm | 56,235 | 79,328 | 84,378 | 103,778 | 263,951 | 399,176 | 0 |
| sin variable 64 | native | 107,521 | 131,097 | 139,420 | 172,347 | 508,225 | 1565,166 | 4 |
| somme de 4 096 sinus variables | direct | 62,000 | 69,000 | 71,000 | 123,000 | 144,003 | 151,000 | 0 |
| somme de 4 096 sinus variables | dynamic | 296,000 | 319,000 | 326,000 | 360,000 | 418,027 | 47784,000 | 1 |
| somme de 4 096 sinus variables | native | 142,095 | 160,693 | 168,185 | 183,823 | 528,921 | 1625,171 | 2 |
| somme de 4 096 sinus variables | wasm | 105,747 | 119,637 | 131,789 | 139,131 | 247,915 | 398,155 | 0 |

## Lecture des séries longues

Les 5 000 appels chronométrés après chauffe permettent de comparer séparément les coûts d’un calcul direct et d’une commande interprétée. Les chronomètres peuvent afficher zéro pour une petite opération. Aucun ratio n’est calculé avec un dénominateur nul.

Sur le sinus de la matrice 2 × 2, les P50 sont de 0,000 µs en MATLAB direct, 16,000 µs avec eval, 108,522 µs en natif, 51,316 µs en portable.

Sur la somme de 4 096 sinus variables, les P50 sont de 62,000 µs en MATLAB direct, 296,000 µs avec eval, 142,095 µs en natif, 105,747 µs en portable.

## Limites d’attribution

La comparaison par expression chronomètre eval et les commandes des workers. Elle ne donne pas le coût d’un appel MATLAB compilé sans eval. Ni les 31 valeurs ni les 21 dernières ne suffisent à qualifier le P99. Le [microbanc local](runtime-072.md) mesure les allocations et la commande Rust. Les mesures de bout en bout ne séparent pas chaque lecture de symbole, chaque copie mémoire, le temps de compilation du JIT MATLAB ou le réveil exact du système. Le regroupement des notifications et les réponses réutilisables modifient le travail effectué. Les cinq séries longues renseignent des appels directs sur un hôte. Il reste à isoler le coût des compteurs.
