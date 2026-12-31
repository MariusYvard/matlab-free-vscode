# Performances de la 0.71.0 face à la 0.70.0

[Rapport hors ligne](performances-071.html) · [Données et machines](benchmark-071.json) · [Historique](historique-071.md) · [FFT et ordre](fft-071.md) · [Plans Rust](runtime-071.md) · [Interface](interface-071.md)

Chaque triplet se lit **baisses / égalités / hausses** de durée. Une baisse est favorable. Chaque édition conserve huit scénarios critiques de 5 000 appels, quatre séries longues de 20 000 et six scénarios de worker de 1 000. Les mesures de chaque version proviennent du même hôte dans une paire. Les cinq passages suivent les ordres AB, BA, AB, BA, AB avec alternance interne. Les valeurs sont des médianes de variations relatives appariées. Les scénarios récurrents dans deux séries restent deux observations distinctes du protocole.

| Édition | P50 | P90 | P95 | P99 | P99,9 | Maximum |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| darwin-arm64 | 9 / 2 / 7 | 10 / 1 / 7 | 8 / 0 / 10 | 11 / 0 / 7 | 8 / 0 / 10 | 12 / 0 / 6 |
| darwin-x64 | 10 / 0 / 8 | 14 / 0 / 4 | 13 / 0 / 5 | 8 / 0 / 10 | 9 / 0 / 9 | 8 / 0 / 10 |
| linux-arm64 | 5 / 2 / 11 | 6 / 2 / 10 | 6 / 2 / 10 | 9 / 0 / 9 | 7 / 0 / 11 | 6 / 0 / 12 |
| linux-x64 | 10 / 2 / 6 | 6 / 3 / 9 | 10 / 0 / 8 | 8 / 0 / 10 | 9 / 0 / 9 | 9 / 0 / 9 |
| wasm | 3 / 9 / 6 | 6 / 2 / 10 | 5 / 4 / 9 | 10 / 0 / 8 | 7 / 0 / 11 | 9 / 0 / 9 |
| win32-x64 | 3 / 4 / 11 | 6 / 2 / 10 | 7 / 1 / 10 | 14 / 0 / 4 | 10 / 0 / 8 | 11 / 0 / 7 |
| Ensemble | 40 / 19 / 49 | 48 / 10 / 50 | 49 / 7 / 52 | 60 / 0 / 48 | 50 / 0 / 58 | 55 / 0 / 53 |

## Effet du passage et de la machine

| Campagne | Ordre | P50 | P90 | P95 | P99 | P99,9 | Maximum |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943552702) | AB | 54 / 23 / 31 | 60 / 5 / 43 | 54 / 2 / 52 | 59 / 0 / 49 | 54 / 0 / 54 | 59 / 0 / 49 |
| [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943557931) | BA | 47 / 14 / 47 | 54 / 8 / 46 | 53 / 7 / 48 | 54 / 0 / 54 | 53 / 0 / 55 | 59 / 0 / 49 |
| [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943563839) | AB | 44 / 17 / 47 | 49 / 11 / 48 | 49 / 9 / 50 | 52 / 0 / 56 | 50 / 0 / 58 | 50 / 0 / 58 |
| [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943570692) | BA | 40 / 12 / 56 | 37 / 6 / 65 | 47 / 2 / 59 | 47 / 0 / 61 | 51 / 0 / 57 | 49 / 0 / 59 |
| [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943576461) | AB | 44 / 13 / 51 | 50 / 3 / 55 | 49 / 5 / 54 | 68 / 0 / 40 | 60 / 0 / 48 | 50 / 0 / 58 |

Les quantiles sont interpolés sur les observations triées. La colonne Maximum compare les cinq maxima par paire. Les valeurs absolues des maxima présentées ailleurs sont les pires des cinq passages, qui peuvent être distincts. Le P99,9 des séries courtes et le maximum servent au diagnostic. Avec cinq paires, même cinq signes concordants donnent une probabilité bilatérale de 0,0625 au test des signes sous indépendance et sans égalité. L’étendue observée ne constitue donc pas un intervalle de confiance à 95 %.

| Édition | Processeur et système relevés | RAM libre avant (Gio) | P50 série critique (µs)¹ | P50 worker (µs)¹ | Pics ≥ 1 ms | Pics ≥ 10 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| darwin-arm64 | Apple M1 (Virtual) · darwin 25.6.0 | 0,24–0,43 | 64,90 | 91,50 | 899 → 881 | 29 → 17 |
| darwin-x64 | Intel(R) Core(TM) i7-8700B CPU @ 3.20GHz · darwin 24.6.0 | 7,18–7,43 | 221,40 | 365,00 | 5298 → 5278 | 198 → 199 |
| linux-arm64 | unknown · linux 7.0.0-1020-azure | 14,44–14,49 | 71,91 | 130,50 | 28 → 31 | 0 → 0 |
| linux-x64 | AMD EPYC 7763 64-Core Processor · linux 7.0.0-1020-azure / AMD EPYC 9V45 96-Core Processor · linux 7.0.0-1020-azure / INTEL(R) XEON(R) PLATINUM 8573C · linux 7.0.0-1020-azure / Intel(R) Xeon(R) 6975P-C · linux 7.0.0-1018-aws | 13,99–14,36 | 37,61 | 70,50 | 80 → 76 | 0 → 0 |
| wasm | AMD EPYC 7763 64-Core Processor · win32 10.0.26100 / AMD EPYC 9V45 96-Core Processor · win32 10.0.26100 / AMD EPYC 9V74 80-Core Processor · win32 10.0.26100 | 13,40–13,49 | 11,30 | 65,00 | 45 → 68 | 2 → 3 |
| win32-x64 | AMD EPYC 7763 64-Core Processor · win32 10.0.26100 / AMD EPYC 9V45 96-Core Processor · win32 10.0.26100 / AMD EPYC 9V74 80-Core Processor · win32 10.0.26100 | 13,16–13,24 | 41,35 | 79,50 | 45 → 34 | 0 → 0 |

¹ Médiane des médianes des scénarios par famille. Les machines diffèrent selon les architectures. Le portable de ces cinq comparaisons tourne sur le runner Windows. Les passages entre versions utilisent Node 24.24.0, les essais courts sont rejoués sous [Node 26.15.1](https://nodejs.org/en/download/current). Les valeurs de mémoire instantanée du processus et du tas figurent dans records. Elles ne mesurent pas les copies. Les [sources du protocole](../.github/workflows/qualify-071.yml) distinguent le chemin du noyau, les appels du worker et les essais graphiques.

## Hausses reproductibles et sensibilité à l’ordre

Le [relevé complet](regressions-071.md) conserve toutes les hausses, leur plage et le sens des cinq passages. Ici seules les hausses cinq fois sur cinq aux P50, P95 ou P99 sont détaillées. La coïncidence avec une étape lente, un changement de machine ou un ordre ne démontre pas sa causalité.

| Édition | Série | Scénario | Indicateur | µs | Variation | Étendue | Observation |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | critical | fft-4096-complex | P50 | 10,80 → 11,10 | +2,6 % | +0,6 % à +2,8 % | FFT, voir rejeu isolé Linux, hausse sur 5/6 |
| wasm | critical | fft-997-complex | P50 | 26,20 → 26,90 | +2,4 % | +0,6 % à +4,7 % | FFT, voir rejeu isolé Linux, hausse sur 4/6 |
| linux-arm64 | critical | rows-3-auto | P50 | 90,31 → 91,37 | +1,2 % | +0,0 % à +3,1 % | Matrice, voie dense, hausse sur 3/6 |
| darwin-arm64 | tails | shape-384x64x32 | P50 | 53,08 → 53,65 | +1,1 % | +0,8 % à +1,8 % | Matrice, voie dense, hausse sur 5/6 |
| win32-x64 | tails | fft-4096-complex | P50 | 39,60 → 39,70 | +0,9 % | +0,3 % à +1,4 % | FFT, voir rejeu isolé Linux, hausse sur 3/6 |
| win32-x64 | critical | fft-1025-real | P50 | 38,90 → 39,10 | +0,6 % | +0,3 % à +1,1 % | FFT, voir rejeu isolé Linux, hausse sur 2/6 |
| wasm | critical | fft-4096-complex | P95 | 17,50 → 18,40 | +2,7 % | +1,4 % à +5,1 % | FFT, voir rejeu isolé Linux, hausse sur 3/6 |
| darwin-arm64 | critical | shape-512x64x32 | P95 | 187,75 → 203,13 | +1,6 % | +0,2 % à +8,2 % | Matrice, voie dense, hausse sur 5/6 |
| linux-arm64 | critical | shape-512x64x32 | P95 | 98,08 → 100,79 | +1,0 % | +0,2 % à +2,8 % | Matrice, voie dense, hausse sur 5/6 |
| win32-x64 | critical | rows-3-auto | P95 | 119,22 → 120,11 | +0,8 % | +0,3 % à +5,0 % | Matrice, voie dense, hausse sur 5/6 |
| win32-x64 | tails | fft-4096-complex | P95 | 61,80 → 61,90 | +0,7 % | +0,2 % à +0,9 % | FFT, voir rejeu isolé Linux, hausse sur 4/6 |
| win32-x64 | tails | fft-997-complex | P95 | 65,60 → 65,90 | +0,6 % | +0,5 % à +1,8 % | FFT, voir rejeu isolé Linux, hausse sur 4/6 |
| wasm | critical | rows-3-auto | P99 | 37,30 → 40,32 | +8,6 % | +3,7 % à +11,0 % | Matrice, voie dense, hausse sur 3/6 |
| wasm | tails | shape-384x64x32 | P99 | 22,70 → 23,40 | +3,1 % | +0,5 % à +6,1 % | Matrice, voie dense, hausse sur 3/6 |
| linux-arm64 | critical | shape-384x64x32 | P99 | 232,68 → 239,07 | +1,1 % | +0,3 % à +2,7 % | Matrice, voie dense, hausse sur 4/6 |

### Interprétation et incidents

**Le bilan dépend du percentile.** Parmi les 108 séries, 49 augmentent au P50 et 58 au P99,9. Six hausses du P50 sont communes aux cinq essais. Trois hausses du P99 sont communes aux cinq essais. La préparation des petites commandes ne traite pas la plupart des calculs matriciels de ces séries. Le [détail instrumenté](segments-071.md) mesure les étapes évitées sur une sélection admissible seulement.

- **FFT complexe de 4 096 points.** Sur Linux x64, le P95 monte de 45,6 % dans les séries de 5 000 et baisse de 0,1 % sur 20 000 appels. Sur Linux ARM64, le P99 monte de 10,8 % puis de 0,5 % dans ces deux régimes. Les [essais avec horodatage du GC](fft-071.md) montrent une forte sensibilité à l’ordre et la présence de collectes parmi les appels les plus lents. En portable, le P50 s’allonge dans les cinq séries critiques, avec une variation médiane de 2,6 %. Le phénomène reste à traiter.
- **Bandes variables.** Sur les workers, les cinq maxima appariés augmentent sous Linux ARM64 et Windows x64, avec des variations médianes de +763,5 % et +434,9 %. Les pires valeurs passent de 1,124 à 8,633 ms et de 2,340 à 8,178 ms. Les P95 baissent sur les deux plateformes. En portable, le P99,9 augmente de 242,3 % sur 1 000 appels, tandis que le P99 baisse de 7,4 %. Les deux versions franchissent 10 ms une fois chacune en cinq séries. La [sonde complémentaire](bandes-071.md) conserve les mêmes données avec et sans instrumentation. Les pointes isolées restent à reproduire sous charge contrôlée.
- **macOS Intel.** La plus longue observation de ces 108 séries en 0.71 atteint 536,659 ms dans la multiplication 384 × 64 × 32, contre un maximum de 166,203 ms en 0.70 pour le même cas long. Les observations d’au moins 10 ms passent de 48 à 41. Le maximum de la série longue de FFT 4 096 atteint 482,408 ms. Les pics extrêmes ne décrivent donc pas la fréquence des ralentissements. Ces mesures n’enregistrent pas les interruptions de l’hyperviseur.
- **Affichage.** La médiane des trois P95 Windows de section avec affichage augmente de 52,9 % en natif et de 19,2 % en portable. Les variations changent de signe selon la paire. Le dernier rappel de rendu évolue différemment. La [recette détaillée](interface-071.md) indique la charge et les répétitions. Une accélération du noyau ne suffit pas à conclure sur l’interaction.

### Essai interrompu sur macOS Intel

L’[essai initial de la quatrième campagne](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943570692/job/163915510557) s’arrête au contrôle de la réponse 256 × 256 × 256 à l’indice 3 698, échauffements compris. Le [banc](../test/perf/kernels056.cjs#L214) vérifie simultanément la longueur minimale de la première trame et l’égalité binaire. Les octets de l’incident ne sont pas enregistrés. La nature numérique, la taille et la cause de la différence restent indéterminées. Le fichier du test critique est vide. Le ZIP interruption-macos-071.zip conserve ce constat et la série courte antérieure. GitHub a également annulé la tâche Apple Silicon avant démarrage, faute de capacité.

Le [rejeu Intel](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943570692/job/163926418589) reprend les mêmes paquets, le même ordre inverse et le même test. Les cinq séries complètes sur Intel Core i7-8700B, Darwin 24.6.0, dont deux en ordre inverse, donnent la même empreinte des 5 500 trames du cas critique, `83e1aba2c2c9b237595b1d6091c8bc8573e1994609ed4cfbe0e611a53b729392`. Les cinq essais terminés entrent dans le bilan. L’interruption reste un incident non reproduit. Conserver les deux trames dès le premier désaccord lors du prochain diagnostic.


## Ce que coûte le worker

La sonde détaillée utilise 300 requêtes par scénario et par passage. Les P50 de chaque étape sont indépendants. La colonne « total » provient de la mesure de bout en bout instrumentée. L’aller et le retour incluent l’ordonnancement entre threads. En natif, la mesure interne de Rust est séparée du temps de communication interprocessus estimé sur la même requête. Aucun P50 ne doit être obtenu en soustrayant deux percentiles. Les autres cas et les latences extrêmes sont filtrables dans le rapport interactif.

| Édition · profil large | Aller µs | File | Encodage | Rust | IPC | Décodage | Retour | Total 0.70 → 0.71 | Sans sonde¹ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| darwin-arm64 | 36,00 | 2,00 | 14,00 | 176,00 | 79,00 | 13,00 | 50,00 | 407,00 → 388,50 | 30,00 |
| darwin-x64 | 117,50 | 3,00 | 22,00 | 372,50 | 204,00 | 19,00 | 145,00 | 936,00 → 913,50 | 192,00 |
| linux-arm64 | 50,00 | 1,00 | 9,00 | 124,00 | 82,50 | 9,00 | 61,00 | 338,00 → 339,00 | 50,00 |
| linux-x64 | 23,00 | 1,00 | 7,00 | 152,50 | 47,00 | 7,00 | 30,00 | 272,00 → 271,00 | 36,00 |
| wasm | 22,00 | — | 6,00 | 126,00 | — | 6,00 | 29,00 | 194,00 → 193,50 | 31,00 |
| win32-x64 | 23,00 | 1,00 | 6,00 | 98,00 | 45,00 | 6,00 | 28,00 | 218,00 → 210,00 | 30,00 |

¹ La répétition sans profilage autorise des raccourcis différents et ne suffit pas à isoler le coût de la sonde. Les canaux compacts sont mesurés séparément ci-dessous.

## Canal texte de RustSession

Le scénario répété recalcule une première fois une matrice 256 × 256 et réutilise la réponse silencieuse admissible. Le second modifie à chaque tour un vecteur de 64 sinus. Cinq séries de 5 000 commandes par édition et scénario suivent 500 appels de chauffe. Les réponses JSON reconstruites sont identiques entre versions à chaque appel. Pour le vecteur variable, la trame des 64 valeurs est comparée après chaque commande. Pour la matrice, les confrontations ont lieu de part et d’autre de la série. Ces mesures supplémentaires sont séparées des 108 couples historiques.

Les temps sont en µs. Les changements sont les médianes de cinq variations appariées. Les octets désignent le contenu UTF-8 des réponses, sans l’enveloppe du port. Une chaîne vide a un coût de transmission non nul.

| Cible | Entrée | P50 | P95 | P99 | P99,9 | Max absolu | Références courtes | Octets UTF-8 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| wasm | repeat | -0,0 % | +0,0 % | -2,7 % | -8,7 % | 3382.7 → 3332.6 | 25000 / 25000 | 0 → 0 |
| wasm | changing | -1,3 % | -0,2 % | -0,4 % | +0,3 % | 1330.9 → 2262.6 | 25000 / 25000 | 0 → 0 |
| wasm | matrix | -2,5 % | -3,9 % | -0,5 % | +35,1 % | 3240.3 → 6817.0 | — | — |
| wasm | nd | -8,3 % | -11,0 % | -7,9 % | +8,4 % | 3046.1 → 9201.3 | — | — |
| wasm | unique | +0,8 % | +0,6 % | +1,7 % | +13,0 % | 5209.5 → 4992.5 | — | — |
| linux-x64 | repeat | +0,1 % | +0,3 % | -2,3 % | +7,9 % | 2167.9 → 2179.9 | 25000 / 25000 | 0 → 0 |
| linux-x64 | changing | +1,4 % | -0,1 % | -4,1 % | -19,5 % | 3624.8 → 1735.9 | 25000 / 25000 | 0 → 0 |
| linux-x64 | matrix | -2,1 % | -1,8 % | -2,6 % | -18,8 % | 1331.3 → 1808.6 | — | — |
| linux-x64 | nd | -2,0 % | -4,1 % | -3,8 % | -0,5 % | 1200.1 → 1696.3 | — | — |
| linux-x64 | unique | +0,8 % | -0,2 % | +2,1 % | -8,3 % | 1506.1 → 1691.9 | — | — |
| darwin-arm64 | repeat | +1,3 % | +0,4 % | -3,5 % | -14,9 % | 3566.5 → 3961.7 | 25000 / 25000 | 0 → 0 |
| darwin-arm64 | changing | -5,9 % | -2,6 % | -2,0 % | -26,3 % | 7025.0 → 5746.2 | 25000 / 25000 | 0 → 0 |
| darwin-arm64 | matrix | -3,4 % | -3,2 % | -5,3 % | +28,3 % | 41295.9 → 27840.3 | — | — |
| darwin-arm64 | nd | -9,2 % | -5,2 % | -1,9 % | -28,8 % | 36109.8 → 34303.3 | — | — |
| darwin-arm64 | unique | +0,4 % | -1,6 % | -2,3 % | +31,5 % | 11889.0 → 22409.9 | — | — |
| darwin-x64 | repeat | -0,5 % | -0,4 % | -0,8 % | +15,1 % | 3306.2 → 5302.3 | 25000 / 25000 | 0 → 0 |
| darwin-x64 | changing | -2,2 % | -1,6 % | -1,2 % | +2,0 % | 13189.9 → 8945.4 | 25000 / 25000 | 0 → 0 |
| darwin-x64 | matrix | -1,2 % | -1,2 % | -1,7 % | -5,2 % | 16641.4 → 12177.5 | — | — |
| darwin-x64 | nd | -2,1 % | -3,1 % | +0,0 % | +20,1 % | 15664.2 → 14368.5 | — | — |
| darwin-x64 | unique | -0,1 % | +0,1 % | -0,2 % | -1,7 % | 11216.5 → 13890.5 | — | — |
| linux-arm64 | repeat | -0,2 % | -0,3 % | -0,7 % | -0,2 % | 1842.3 → 1868.3 | 25000 / 25000 | 0 → 0 |
| linux-arm64 | changing | -4,0 % | -4,1 % | -4,4 % | +2,6 % | 2819.6 → 2687.4 | 25000 / 25000 | 0 → 0 |
| linux-arm64 | matrix | -0,8 % | -2,6 % | -2,3 % | +3,9 % | 1506.6 → 1681.6 | — | — |
| linux-arm64 | nd | -6,6 % | -6,7 % | -4,3 % | +2,0 % | 1554.0 → 1160.0 | — | — |
| linux-arm64 | unique | -0,4 % | +0,1 % | +0,6 % | -2,9 % | 1344.6 → 2405.6 | — | — |
| win32-x64 | repeat | +0,0 % | -0,5 % | -1,4 % | +3,8 % | 1543.2 → 1556.7 | 25000 / 25000 | 0 → 0 |
| win32-x64 | changing | -1,6 % | -1,4 % | -1,9 % | -16,7 % | 2975.0 → 2498.2 | 25000 / 25000 | 0 → 0 |
| win32-x64 | matrix | -1,5 % | -2,1 % | +2,0 % | +7,2 % | 1645.7 → 1438.3 | — | — |
| win32-x64 | nd | -4,7 % | -4,8 % | -5,9 % | +7,2 % | 1367.6 → 1540.3 | — | — |
| win32-x64 | unique | +1,0 % | +0,0 % | +0,0 % | -8,8 % | 1131.5 → 1326.7 | — | — |

Les lignes matrix et nd alternent les cibles de sortie de commandes répétées. La ligne unique renouvelle un coefficient à chaque appel. Les cinq séries comportent des contrôles de contenu et de forme. Les lignes sans volumes ne mesurent pas la taille du message.

## Affichage dans VS Code Windows

Les deux éditions ont été ouvertes dans des profils isolés. Les médianes des trois quantiles de chaque groupe sont exprimées en millisecondes. Une section répétée avec affichage peut réutiliser une réponse. Le rappel graphique est un repère logiciel, sans mesure du balayage physique de l’écran.

| Édition | Repère | P50 | P90 | P95 | P99 | Médiane des maxima |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| native | Section fixe | 0,405 → 0,430 | 0,688 → 0,768 | 0,808 → 0,936 | 1,238 → 1,414 | 3,085 → 12,448 |
| native | Section avec affichage | 0,423 → 0,519 | 0,698 → 0,929 | 0,797 → 1,219 | 1,281 → 3,687 | 23,995 → 66,494 |
| native | Dernière commande → rendu | 37,846 → 34,816 | 62,021 → 57,428 | 66,501 → 63,138 | 74,805 → 74,614 | 77,185 → 92,033 |
| native | Rendu tardif | 37,008 → 36,781 | 58,880 → 54,662 | 66,583 → 57,201 | 72,869 → 62,092 | 75,490 → 64,999 |
| wasm | Section fixe | 0,423 → 0,489 | 0,765 → 0,840 | 0,888 → 1,082 | 1,354 → 2,872 | 13,756 → 22,556 |
| wasm | Section avec affichage | 0,350 → 0,333 | 0,637 → 0,732 | 0,727 → 0,866 | 1,159 → 1,275 | 18,041 → 10,263 |
| wasm | Dernière commande → rendu | 35,642 → 35,969 | 53,605 → 55,863 | 62,036 → 62,518 | 68,908 → 72,983 | 95,289 → 83,444 |
| wasm | Rendu tardif | 35,693 → 35,440 | 54,633 → 57,427 | 62,813 → 64,030 | 69,103 → 65,803 | 70,564 → 66,754 |

### Vues liées dans Chromium · millisecondes

| Hôte Chromium | Mesure | Ouverture | Premier geste | P50 | P95 | P99 | Max |
|---|---|---:|---:|---:|---:|---:|---:|
| linux-x64 | frame | 44,90 → 47,40 | 20,70 → 21,00 | 19,20 → 19,30 | 19,50 → 19,50 | 19,96 → 20,08 | 21,00 → 21,00 |
| linux-x64 | sync | 33,70 → 36,10 | 0,10 → 0,10 | 0,10 → 0,10 | 0,20 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 |
| linux-x64 | twoFrames | 54,80 → 59,30 | 33,40 → 33,50 | 33,30 → 33,30 | 33,50 → 33,50 | 33,50 → 33,60 | 33,50 → 33,70 |
| darwin-x64 | frame | 159,60 → 205,20 | 55,30 → 26,20 | 31,00 → 28,65 | 117,82 → 111,62 | 137,65 → 124,88 | 146,00 → 135,00 |
| darwin-x64 | sync | 99,30 → 129,10 | 0,20 → 0,10 | 0,10 → 0,10 | 0,20 → 0,21 | 0,30 → 0,30 | 0,40 → 0,40 |
| darwin-x64 | twoFrames | 181,80 → 237,40 | 124,90 → 53,80 | 91,50 → 61,35 | 173,72 → 153,07 | 210,53 → 202,33 | 217,60 → 203,80 |
| darwin-arm64 | frame | 120,90 → 128,20 | 30,50 → 33,30 | 28,75 → 28,10 | 70,32 → 64,11 | 81,36 → 79,43 | 84,90 → 87,30 |
| darwin-arm64 | sync | 90,30 → 89,70 | 0,20 → 0,10 | 0,10 → 0,10 | 0,20 → 0,20 | 0,30 → 0,46 | 0,30 → 0,60 |
| darwin-arm64 | twoFrames | 136,10 → 153,00 | 40,00 → 60,10 | 49,35 → 50,65 | 97,22 → 97,50 | 116,71 → 112,82 | 132,30 → 136,30 |

## Scripts et simulation sur le runner de référence

La campagne scientifique Linux x64 sur AMD EPYC 7763 64-Core Processor mesure MATLAB R2025b ou Simulink, la session Rust release sans Node et les workers recompilés pour ce contrôle. Le temps Rust inclut le traitement de la source ou la simulation. Les entrées variables et la répétition de scripts sont [décrites dans le banc](../core/examples/timings.rs). Chaque cellule donne P50 / P95 en ms, sur 31 appels après cinq échauffements. L’export des résultats a lieu hors chronomètre. Le coût de Simulink inclut ses propres étapes de lancement du modèle.

Correspondance SHA-256 du VSIX de cette campagne avec le paquet livré · wasm distinct, linux-x64 distinct. Les deux passages par expression ci-dessous utilisent directement les paquets livrés.

| Script | Valeurs | MathWorks | Rust | Worker natif | Worker WASM | Mode auto |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| matrix | 16384 | 0,6830 / 0,7420 | 0,0319 / 0,0368 | 0,0685 / 0,1207 | 0,0654 / 0,1068 | 0,0673 / 0,1042 |
| large | 65536 | 3,1200 / 3,1895 | 0,1031 / 0,1178 | 0,0531 / 0,0801 | 0,0823 / 0,1046 | 0,0657 / 0,1024 |
| power | 4096 | 0,1790 / 0,2020 | 0,0102 / 0,0105 | 0,0490 / 0,0702 | 0,0812 / 0,0943 | 0,0709 / 0,1025 |
| fourier | 8192 | 0,3230 / 0,3495 | 0,0704 / 0,0859 | 0,2772 / 0,4340 | 0,4926 / 0,7342 | 0,3154 / 0,4407 |
| filtering | 16384 | 0,6890 / 0,6980 | 0,1902 / 0,2126 | 0,4194 / 0,5361 | 0,4596 / 0,9209 | 0,4248 / 0,5681 |
| singular | 40 | 0,1710 / 0,2150 | 0,0052 / 0,0053 | 0,0612 / 0,1014 | 0,0668 / 0,1107 | 0,0607 / 0,1036 |
| response | 2001 | 2,0080 / 2,5610 | 0,0680 / 0,0730 | 0,2497 / 0,3782 | 0,2017 / 0,7970 | 0,2588 / 0,3669 |
| simulation | 201 | 81,3070 / 85,1145 | 0,0295 / 0,0305 | 0,2149 / 0,3883 | 0,1858 / 0,2927 | 0,2701 / 0,4360 |
| drift | 16384 | 1,2170 / 1,2495 | 0,0327 / 0,0356 | 0,2022 / 0,3447 | 0,1877 / 0,5298 | 0,2082 / 0,3795 |
| sweep | 8192 | 0,8640 / 0,8885 | 0,1056 / 0,1209 | 0,2885 / 0,5017 | 0,4895 / 2,0081 | 0,2796 / 0,5248 |
| solve | 48 | 0,6090 / 0,6460 | 0,0197 / 0,0200 | 0,1920 / 0,3792 | 0,2345 / 1,5508 | 0,1923 / 0,3935 |
| vector | 3072 | 0,0910 / 0,1275 | 0,0148 / 0,0151 | 0,2466 / 0,4183 | 0,1961 / 0,4452 | 0,2198 / 0,4539 |
| changing | 8192 | 0,8970 / 0,9665 | 0,1254 / 0,1364 | 0,3003 / 0,5190 | 0,4690 / 1,2359 | 0,3089 / 0,5007 |
| primefft | 997 | 0,6260 / 0,8845 | 0,0351 / 0,0377 | 0,2046 / 0,3565 | 0,2874 / 0,9021 | 0,2353 / 0,3891 |
| varysvd | 40 | 0,7820 / 0,8045 | 0,1094 / 0,1158 | 0,2997 / 0,4571 | 0,4539 / 0,7800 | 0,3122 / 0,4822 |
| rankpair | 41 | 0,8540 / 0,9270 | 0,1107 / 0,1215 | 0,3036 / 0,4646 | 0,4889 / 0,6283 | 0,3092 / 0,4687 |

| Démarrage | Création et requête (11) | Requête chaude (31) |
| --- | ---: | ---: |
| WASM | 52,9591 / 64,4251 | 0,0491 / 0,0675 |
| Natif | 34,5619 / 38,2195 | 0,0456 / 0,0681 |
| Auto | 54,1053 / 65,9485 | 0,0519 / 0,0718 |
## Deux passages de 11 116 expressions chacun

### Passage 1
Le [rejeu sur le même runner Linux x64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943597654) utilise les deux VSIX contrôlés du build 52941387695. Le script régénère les expressions du dépôt puis les compare à la liste de référence. Sur les 11116 expressions acceptées par MATLAB, 11116 ont passé les vérifications de type, dimensions et valeurs dans le corpus et dans les deux workers après chronométrage. Seules celles-ci participent au classement.

Chaque expression est affectée alternativement à deux variables, sans affichage. Cinq échauffements précèdent 31 observations. MATLAB exécute la commande avec eval et une horloge tic/toc. Les workers Node 24.24.0 chronomètrent la requête run jusqu’au retour du message structuré, transport inclus. Les deux moteurs de l’extension passent dans un ordre alterné après MATLAB. Les sessions restent ouvertes. Les écritures MAT de contrôle sont hors chronomètre. L’alternance évite le raccourci de réponse répétée, les caches de calcul restent actifs.

Les chiffres ci-dessous comptent les expressions dont le temps est inférieur à celui de MATLAB. Le ratio est la médiane des rapports individuels moteur / MATLAB. Une valeur supérieure à 1 indique une durée plus longue. Les temps sont en microsecondes.

| Moteur | P50 inférieur | P95 inférieur | Médiane des ratios P50 | Médiane des ratios P95 |
|---|---:|---:|---:|---:|
| Natif Linux x64 | 231 | 9424 | 3.52 | 0.65 |
| WASM SIMD | 833 | 11044 | 1.86 | 0.33 |

Médiane des P50 individuels, en µs · MATLAB 16.00 · natif 55.09 · WASM 27.91.

Le corpus contient beaucoup de petites entrées et de tableaux vides. Les durées incluent l’interpréteur, la gestion de session et, côté extension, le passage par le worker. Le classement ne mesure pas uniquement les noyaux numériques. Une seule machine a été utilisée pour cette comparaison, distincte des cinq campagnes interversions. Les mesures détaillées, les refus et les divergences figurent dans expressions-071.html et expressions-071.zip dans la livraison.

### Sensibilité à la mise en régime

Après les cinq échauffements, les observations 4 et 5 sous MATLAB ont des médianes de 190 et 169 µs, contre 15 µs à la dernière. Ces deux pics pèsent sur le P95 des 31 appels. Leur origine interne reste à confirmer. Le tableau suivant est un diagnostic a posteriori sur les 21 dernières observations des mêmes séries, sans modifier la mesure principale. Le P95 correspond alors à la deuxième plus grande durée, avec une précision limitée.

| Moteur | P50 médian (µs) | P95 médian (µs) | P50 inférieur à MATLAB | P95 inférieur à MATLAB |
|---|---:|---:|---:|---:|
| MATLAB | 15.00 | 16.00 | - | - |
| Natif Linux x64 | 55.04 | 62.47 | 219 | 249 |
| WASM SIMD | 27.87 | 32.24 | 798 | 883 |

Sur ces petites expressions, MATLAB reste généralement plus rapide en régime établi. Le P95 initial ne suffit donc pas pour conclure à un avantage durable de latence des workers.

### Passage 2
Le [rejeu sur le même runner Linux x64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943606430) utilise les deux VSIX contrôlés du build 52941387695. Le script régénère les expressions du dépôt puis les compare à la liste de référence. Sur les 11116 expressions acceptées par MATLAB, 11116 ont passé les vérifications de type, dimensions et valeurs dans le corpus et dans les deux workers après chronométrage. Seules celles-ci participent au classement.

Chaque expression est affectée alternativement à deux variables, sans affichage. Cinq échauffements précèdent 31 observations. MATLAB exécute la commande avec eval et une horloge tic/toc. Les workers Node 24.24.0 chronomètrent la requête run jusqu’au retour du message structuré, transport inclus. Les deux moteurs de l’extension passent dans un ordre alterné après MATLAB. Les sessions restent ouvertes. Les écritures MAT de contrôle sont hors chronomètre. L’alternance évite le raccourci de réponse répétée, les caches de calcul restent actifs.

Les chiffres ci-dessous comptent les expressions dont le temps est inférieur à celui de MATLAB. Le ratio est la médiane des rapports individuels moteur / MATLAB. Une valeur supérieure à 1 indique une durée plus longue. Les temps sont en microsecondes.

| Moteur | P50 inférieur | P95 inférieur | Médiane des ratios P50 | Médiane des ratios P95 |
|---|---:|---:|---:|---:|
| Natif Linux x64 | 255 | 9548 | 3.44 | 0.64 |
| WASM SIMD | 825 | 11059 | 1.85 | 0.32 |

Médiane des P50 individuels, en µs · MATLAB 17.00 · natif 59.72 · WASM 32.03.

Le corpus contient beaucoup de petites entrées et de tableaux vides. Les durées incluent l’interpréteur, la gestion de session et, côté extension, le passage par le worker. Le classement ne mesure pas uniquement les noyaux numériques. Une seule machine a été utilisée pour cette comparaison, distincte des cinq campagnes interversions. Les mesures détaillées, les refus et les divergences figurent dans expressions-071-bis.html et expressions-071-bis.zip dans la livraison.

### Sensibilité à la mise en régime

Après les cinq échauffements, les observations 4 et 5 sous MATLAB ont des médianes de 210 et 186 µs, contre 17 µs à la dernière. Ces deux pics pèsent sur le P95 des 31 appels. Leur origine interne reste à confirmer. Le tableau suivant est un diagnostic a posteriori sur les 21 dernières observations des mêmes séries, sans modifier la mesure principale. Le P95 correspond alors à la deuxième plus grande durée, avec une précision limitée.

| Moteur | P50 médian (µs) | P95 médian (µs) | P50 inférieur à MATLAB | P95 inférieur à MATLAB |
|---|---:|---:|---:|---:|
| MATLAB | 17.00 | 18.00 | - | - |
| Natif Linux x64 | 59.66 | 69.28 | 247 | 281 |
| WASM SIMD | 31.99 | 35.84 | 793 | 937 |

Sur ces petites expressions, MATLAB reste généralement plus rapide en régime établi. Le P95 initial ne suffit donc pas pour conclure à un avantage durable de latence des workers.

## Stabilité des résultats par expression

Les comparaisons portent sur les 11116 accords communs aux deux passages et aux trois moteurs. Le groupe mixte inclut les égalités sur un seul passage. Un rapport inférieur à 1 est favorable à MATLAB Free. Dans la [ventilation par fonction](ratios-071.md), chaque expression a le même poids. Les [observations brutes](benchmark-expressions-071.json.gz) permettent de refaire les deux analyses.

### 31 dernières observations

| Mode | Mesure | Plus rapide 2 fois | Plus lent 2 fois | Égal 2 fois | Mixte | Rapports 1 / 2 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| NATIVE | P50 | 192 | 10822 | 0 | 102 | 3,52 / 3,44 |
| WASM | P50 | 658 | 10116 | 0 | 342 | 1,86 / 1,85 |
| NATIVE | P95 | 8738 | 881 | 0 | 1497 | 0,65 / 0,64 |
| WASM | P95 | 11010 | 23 | 0 | 83 | 0,33 / 0,32 |

| Sélection | Cas | P50 natif inférieur deux fois | P50 WASM inférieur deux fois | P95 natif inférieur deux fois | P95 WASM inférieur deux fois |
|---|---:|---:|---:|---:|---:|
| ensemble | 11116 | 192 | 658 | 8738 | 11010 |
| double | 2696 | 44 | 128 | 1641 | 2623 |
| scalar | 1785 | 26 | 61 | 1045 | 1721 |
| row | 1706 | 18 | 88 | 1353 | 1695 |
| column | 1699 | 25 | 89 | 1355 | 1696 |
| square | 1701 | 31 | 107 | 1367 | 1698 |
| rect | 1658 | 36 | 113 | 1293 | 1640 |
| nd | 1520 | 46 | 149 | 1514 | 1520 |
| empty | 1047 | 10 | 51 | 811 | 1040 |
| single | 2696 | 40 | 170 | 2291 | 2687 |
| complex | 1910 | 38 | 94 | 1275 | 1890 |
| logical | 1904 | 30 | 145 | 1735 | 1901 |
| complexSingle | 1910 | 40 | 121 | 1796 | 1909 |

### 21 dernières observations

| Mode | Mesure | Plus rapide 2 fois | Plus lent 2 fois | Égal 2 fois | Mixte | Rapports 1 / 2 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| NATIVE | P50 | 186 | 10836 | 0 | 94 | 3,57 / 3,48 |
| WASM | P50 | 633 | 10158 | 0 | 325 | 1,89 / 1,87 |
| NATIVE | P95 | 191 | 10777 | 0 | 148 | 3,82 / 3,75 |
| WASM | P95 | 651 | 9947 | 0 | 518 | 1,98 / 1,95 |

| Sélection | Cas | P50 natif inférieur deux fois | P50 WASM inférieur deux fois | P95 natif inférieur deux fois | P95 WASM inférieur deux fois |
|---|---:|---:|---:|---:|---:|
| ensemble | 11116 | 186 | 633 | 191 | 651 |
| double | 2696 | 40 | 127 | 42 | 137 |
| scalar | 1785 | 22 | 58 | 28 | 58 |
| row | 1706 | 19 | 85 | 22 | 90 |
| column | 1699 | 25 | 85 | 24 | 92 |
| square | 1701 | 30 | 107 | 26 | 105 |
| rect | 1658 | 34 | 105 | 34 | 112 |
| nd | 1520 | 46 | 143 | 48 | 141 |
| empty | 1047 | 10 | 50 | 9 | 53 |
| single | 2696 | 39 | 164 | 40 | 158 |
| complex | 1910 | 37 | 88 | 35 | 92 |
| logical | 1904 | 30 | 138 | 27 | 143 |
| complexSingle | 1910 | 40 | 116 | 47 | 121 |

### Deux passages sur la révision livrée

Les [premier](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943597654) et [second](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943606430) passages ont tous deux relevé un AMD EPYC 9V74. Les 11 116 références sont restées stables dans les deux sessions. Les 11 116 réponses finales de chacun des deux workers ont concordé à chaque passage. La variation de cinq références detrend sur Intel lors de la première candidate demeure une limite de reproductibilité. Les deux nouveaux passages sur AMD ne la lèvent pas.

Sur les 31 observations, le P50 est inférieur à celui de MATLAB deux fois pour 192 expressions en natif et 658 en WebAssembly. Sur les 21 dernières, les nombres passent à 186 et 633. Le P95 favorable deux fois tombe de 8 738 à 191 en natif, de 11 010 à 651 en portable. Les premières observations pèsent donc beaucoup sur le P95 de la série complète. Cette comparaison ne mesure pas directement une phase du JIT.

La [0.70](performances-070.md) comptait respectivement 93 et 517 P50 inférieurs deux fois sur 11 102 cas. La première candidate 0.71 comptait 203 et 722 sur 11 111 cas stables. Les populations et les machines diffèrent. Comparer les totaux de victoires ne suffit pas pour isoler l’effet du changement de code.

## Séries longues face à MATLAB

Le [passage 52943592824](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943592824) utilise les deux paquets Linux x64 et portable du build 52941387695, vérifiés par empreinte. Même machine Intel(R) Xeon(R) 6975P-C sous Node v24.24.0 et V8 13.6.233.17-node.66. Les 500 premiers appels et les 5 000 suivants figurent dans steady-071.zip. Les durées ci-dessous en µs excluent les 500 premiers. L’ordre des workers alterne entre scénarios. MATLAB passe en premier. La construction de la commande et la validation finale des deux variables sont hors chronomètre.

Les appels directs laissent MATLAB optimiser les constantes. Ils incluent la sélection de la cible d’affectation et peuvent tomber sous la résolution du chronomètre. Les colonnes eval et worker incluent l’exécution dynamique. Les deux tailles variables renouvellent la commande et les données à chaque itération. Les identifiants a et b alternent dans tous les cas. Les maxima incluent les interruptions système et ne mesurent pas une durée garantie.

| Cas | Voie | P50 | P90 | P95 | P99 | P99,9 | Max | ≥ 1 ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| abs scalaire | direct | 0,000 | 1,000 | 1,000 | 1,000 | 1,000 | 5,000 | 0 |
| abs scalaire | dynamic | 8,000 | 8,000 | 9,000 | 14,010 | 34,000 | 41,000 | 0 |
| abs scalaire | native | 47,834 | 70,890 | 78,413 | 166,574 | 1191,025 | 3033,684 | 9 |
| abs scalaire | wasm | 36,451 | 41,082 | 45,320 | 59,887 | 234,706 | 1938,751 | 1 |
| sin matrice 2 × 2 | direct | 0,000 | 1,000 | 1,000 | 1,000 | 1,000 | 14,000 | 0 |
| sin matrice 2 × 2 | dynamic | 9,000 | 10,000 | 10,000 | 19,000 | 31,000 | 34,000 | 0 |
| sin matrice 2 × 2 | wasm | 29,626 | 38,364 | 42,540 | 51,945 | 121,539 | 902,110 | 0 |
| sin matrice 2 × 2 | native | 48,507 | 73,917 | 78,824 | 98,792 | 428,408 | 1151,753 | 1 |
| sum 3D | direct | 1,000 | 1,000 | 1,000 | 2,000 | 16,002 | 54,000 | 0 |
| sum 3D | dynamic | 11,000 | 12,000 | 12,000 | 22,000 | 35,000 | 37,000 | 0 |
| sum 3D | native | 47,566 | 71,508 | 75,650 | 86,973 | 225,086 | 304,850 | 0 |
| sum 3D | wasm | 36,800 | 39,443 | 43,876 | 50,999 | 94,502 | 148,332 | 0 |
| sin variable 64 | direct | 1,000 | 2,000 | 2,000 | 2,000 | 16,001 | 20,000 | 0 |
| sin variable 64 | dynamic | 86,000 | 120,000 | 139,000 | 226,010 | 263,001 | 22432,000 | 1 |
| sin variable 64 | wasm | 17,043 | 36,182 | 38,783 | 46,766 | 150,989 | 1604,752 | 1 |
| sin variable 64 | native | 47,438 | 70,802 | 72,041 | 85,199 | 137,946 | 295,745 | 0 |
| somme de 4 096 sinus variables | direct | 37,000 | 47,000 | 52,000 | 63,000 | 71,000 | 82,000 | 0 |
| somme de 4 096 sinus variables | dynamic | 164,000 | 209,000 | 238,000 | 320,010 | 383,000 | 26613,000 | 1 |
| somme de 4 096 sinus variables | native | 60,309 | 84,835 | 85,872 | 99,136 | 197,752 | 381,098 | 0 |
| somme de 4 096 sinus variables | wasm | 37,125 | 58,877 | 60,337 | 72,805 | 132,498 | 219,312 | 0 |

Sur cette machine, la somme de 4 096 sinus variables prend 37 µs au P50 en MATLAB direct et 164 µs via eval. Le portable prend 37,125 µs et le natif 60,309 µs. Les deux workers devancent eval sur les deux scénarios à données variables. Ils restent derrière sur les trois petits appels fixes. Un P50 nul sur deux appels directs signifie que la durée est sous la résolution observée.

Les données du [premier essai](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52937698598) sont également conservées dans premiere-candidate.zip, sous steady-071-first.zip. Le premier comparateur comparait la largeur du stockage MAT au lieu de la classe MATLAB. La somme 3D de classe double était stockée sur huit bits. La lecture de la classe déclarée a permis de revérifier les deux affectations sur les cinq cas et les deux moteurs, puis de relancer la campagne sans changer les tolérances.

## Limites d’attribution

La comparaison par expression chronomètre eval et les commandes des workers. Elle ne donne pas le coût d’un appel MATLAB compilé sans eval. Ni les 31 valeurs ni les 21 dernières ne suffisent à qualifier le P99. Le [microbanc local](runtime-071.md) mesure les allocations et la commande Rust. Les mesures de bout en bout ne séparent pas chaque lecture de symbole, chaque copie mémoire, le temps de compilation du JIT MATLAB ou le réveil exact du système. Le regroupement des notifications et les réponses réutilisables modifient le travail effectué. Les cinq séries longues renseignent des appels directs sur un hôte. Il reste à isoler le coût des compteurs.
