# Performances et qualification 0.65.0

[Guide](version-065.md) · [Rapport interactif](performances-065.html) · [Index des mesures](benchmark-065.json) · [Données brutes gzip](benchmark-065.json.gz) · [Référence 0.64](performances-064.md)

[Compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52264549651) · [MathWorks](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52264549546) · [Compilation croisée](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52264548776) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52302895674) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52302904175) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52302913772)

## Périmètre et méthode

Les trois campagnes comparent les VSIX du [build 0.64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51390518676) et de la [révision fonctionnelle 0.65](https://github.com/MariusYvard/matlab-free-vscode/commit/e9d28943fb3b4edfd79db3b451d3c04f699541fe). Les trois exécutions utilisant le même identifiant de plateforme peuvent être attribuées à des machines différentes. Chaque paire A et B partage un runner. Les cinq plateformes natives sont mesurées directement. WebAssembly SIMD est mesuré sur Windows. Pour les contrôles historiques [0.63](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51355515536), deux versions de Node sont exécutées sur chacun des trois runners Windows. La branche publique sert à la construction et à la qualification. Aucune publication Marketplace ne fait partie de la livraison.

Le rapport rassemble 8 165 séries comparées et 7 202 776 valeurs de chronométrage ou de télémétrie, certaines réutilisées entre les vues. Les campagnes conservent les maximums et les observations défavorables. Les artefacts sont contrôlés par leur SHA-256, puis les moteurs par leur propre empreinte. Les tests de matrices et FFT vérifient les trames MFM1 hors chronométrage. Une égalité entre versions n’établit pas à elle seule une égalité avec MATLAB. Les profils ne sont pas un test de débit en concurrence. Le protocole et les variantes sont détaillés dans [calcul](calcul-065.md).

Pour un scénario, on calcule le percentile de chaque série par interpolation linéaire entre rangs puis la variation 100 × (B / A − 1) sur chaque paire. Les pourcentages des tableaux sont les médianes de ces variations. Les durées sont les médianes des percentiles de campagne, sauf la colonne Maximum qui retient les deux pointes absolues. Les durées A → B sont dans l’ordre 0.64 puis 0.65 sauf mention contraire. Une variation négative indique une durée plus courte. Les décomptes de gains sur les maxima utilisent les trois ratios par paire. Les tableaux ne donnent pas de seuil de significativité statistique. Les premiers gestes et chargements n'ont qu'une observation par passage.

## Bilan chiffré

Sur les workers, 21 sur 36 médianes et 22 sur 36 P95 diminuent. Le protocole court des matrices et FFT fait ressortir 226 sur 360 P95 et 205 sur 360 P99 plus courts. Sur les contrôles longs, les P95 diminuent dans 30 cas sur 36. Les comptes incluent les variations faibles. Il est préférable de lire les évolutions par plateforme, par taille et par chemin de calcul.


### Points de vigilance pour la livraison

Les deux premières colonnes utilisent les 120 mesures historiques et les autres les 2 000 appels à chaud. Une variation proche de zéro, notamment sur 512 lignes sous Linux ARM64, ne démontre aucun gain pratique. Les cinq cibles natives et le moteur portable sont traités séparément.


| Édition | P95 32³ court | P95 256³ court | P95 384 | P95 512 | P95 3 lignes | P95 FFT 1 025 R | P99 FFT 1 025 R |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | -24,1 % | +8,4 % | -79,6 % | -61,2 % | -78,1 % | +2,4 % | +2,7 % |
| Windows x64 | -4,8 % | -4,3 % | -2,4 % | -7,4 % | -6,3 % | -1,8 % | -2,6 % |
| Linux x64 | -1,6 % | +243,4 % | -3,0 % | -3,1 % | -16,3 % | +1,9 % | +8,3 % |
| Linux ARM64 | -13,4 % | +145,4 % | -2,6 % | ≈ 0 % | -16,1 % | +1,1 % | +0,3 % |
| macOS Intel | +7,0 % | +3,5 % | -16,0 % | -16,9 % | -13,7 % | +1,7 % | +4,6 % |
| macOS Apple Silicon | -8,2 % | -13,4 % | -17,3 % | -18,7 % | -7,2 % | -5,4 % | -0,6 % |


- **Produit carré 256³ avec modification scalaire.** Les trois P95 Linux x64 passent respectivement de 269 à 831, de 272 à 936 et de 186 à 640 µs environ. Linux ARM64 confirme la hausse sur les trois hôtes. Le volume de 65 536 coefficients dépasse les seuils de réemploi du [cache](../core/src/cache.rs) pour l’opérande gauche (32 768) et le résultat (16 384). Ces plafonds existaient déjà en 0.64. Cette voie conserve des copies sur écriture. L’origine exacte de l’écart entre versions n’est pas établie. Il faudrait instrumenter les allocations de 1 Mio, les défauts de page et le nombre de copies, puis tester une politique bornée au même budget mémoire. Le banc long ne couvre pas ce carré. La commande fixe 256³ du worker a un autre profil de cache.
- **Autres régressions.** Le P95 du carré 32³ augmente de 7,0 % sur Intel macOS dans le protocole court. Deux P95 de workers augmentent sur chacun des trois passages, la puissance matricielle sur Intel macOS (+4,2 %) et le grand produit répété sur Apple Silicon (+4,7 %). Le contrôle WASM du 384 avec invalidation volontaire de la trace augmente de 84,9 % quand le chemin automatique diminue de 64,0 %. Le maintien d’une trace exploitable est important.
- **Pointes isolées.** La comparaison locale depuis 0.55 présente un maximum de 24,667 s sur la FFT variable de 997 points en natif 0.65 au premier passage. Ce maximum d’un appel de worker ne mesure pas un temps du noyau Rust isolé. Le P95 médian des écarts est de −10,4 %. Dans la comparaison GitHub 0.64 → 0.65, le pire maximum du worker sur les six cas ordinaires atteint 56,599 ms en 0.65 sur la puissance matricielle en macOS Intel contre un pire maximum de 38,042 ms sur les bandes en 0.64. Les maxima proviennent de scénarios différents.
- **Compilation croisée.** Le P95 change de −4,3 % à 997 points et de +0,2 % à 4 096 points. Les maxima augmentent de 16,9 % et 56,9 %. La compilation native reste celle du VSIX Apple Silicon livré.

### Workers

| Édition | Cas | P50 ↓ | P90 ↓ | P95 ↓ | P99 ↓ | Max ↓ | P95 ↓ 3/3 | P95 ↑ 3/3 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 6 | 3 | 6 | 4 | 4 | 3 | 1 | 0 |
| Windows x64 | 6 | 3 | 4 | 5 | 6 | 5 | 4 | 0 |
| Linux x64 | 6 | 3 | 3 | 3 | 3 | 2 | 2 | 0 |
| Linux ARM64 | 6 | 4 | 4 | 4 | 4 | 5 | 2 | 0 |
| macOS Intel | 6 | 5 | 4 | 3 | 6 | 4 | 2 | 1 |
| macOS Apple Silicon | 6 | 3 | 2 | 3 | 5 | 4 | 1 | 1 |

### Produits et FFT · série historique

| Édition | Cas | P50 ↓ | P90 ↓ | P95 ↓ | P99 ↓ | Max ↓ | P95 ↓ 3/3 | P95 ↑ 3/3 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 60 | 41 | 40 | 44 | 40 | 41 | 25 | 2 |
| Windows x64 | 60 | 46 | 39 | 39 | 37 | 31 | 11 | 6 |
| Linux x64 | 60 | 52 | 46 | 44 | 40 | 34 | 19 | 6 |
| Linux ARM64 | 60 | 47 | 35 | 26 | 28 | 29 | 6 | 12 |
| macOS Intel | 60 | 47 | 35 | 35 | 34 | 30 | 12 | 4 |
| macOS Apple Silicon | 60 | 49 | 42 | 38 | 26 | 28 | 12 | 3 |

### Appels directs anciens

| Édition | Cas | P50 ↓ | P90 ↓ | P95 ↓ | P99 ↓ | Max ↓ | P95 ↓ 3/3 | P95 ↑ 3/3 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 13 | 6 | 7 | 6 | 8 | 7 | 2 | 1 |
| Windows x64 | 11 | 5 | 6 | 9 | 5 | 5 | 2 | 0 |
| Linux x64 | 11 | 6 | 4 | 4 | 4 | 4 | 3 | 4 |
| Linux ARM64 | 11 | 7 | 6 | 8 | 6 | 6 | 5 | 1 |
| macOS Intel | 11 | 5 | 6 | 6 | 3 | 6 | 3 | 1 |
| macOS Apple Silicon | 11 | 7 | 6 | 7 | 7 | 5 | 2 | 1 |

### Séries longues

| Édition | Cas | P50 ↓ | P90 ↓ | P95 ↓ | P99 ↓ | Max ↓ | P95 ↓ 3/3 | P95 ↑ 3/3 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 6 | 5 | 4 | 5 | 5 | 4 | 5 | 1 |
| Windows x64 | 6 | 6 | 6 | 6 | 5 | 4 | 4 | 0 |
| Linux x64 | 6 | 6 | 6 | 5 | 3 | 1 | 2 | 0 |
| Linux ARM64 | 6 | 6 | 4 | 4 | 4 | 4 | 1 | 0 |
| macOS Intel | 6 | 6 | 4 | 4 | 3 | 3 | 3 | 1 |
| macOS Apple Silicon | 6 | 5 | 5 | 6 | 5 | 2 | 3 | 0 |


## Références et limites

- **Compilation et tests.** 498 tests Rust réussis, contre 479 en 0.64. Le mode portable passe 216 tests Node, contre 213, avec trois tests de reprise natifs réservés. Chacune des cinq cibles natives passe les 219 tests. Les vérifications de formatage, de typage, de protocole et de lint figurent dans les journaux du build.
- **Échantillons historiques.** 412 sorties sur 412, soit 95 978 valeurs par mode dans le contrôle de référence. Les VSIX finaux extraits sur Windows rejouent les références en WASM, natif et automatique. Les scripts de reprise vérifient deux interruptions du worker et 1 100 mutations avec graphes mixtes. Les résultats d’un worker forcé et ceux d’un moteur sélectionné automatiquement sont conservés séparément.
- **Bibliothèque numérique.** Les 33 sorties de la 0.64 sont conservées. Les 60 nouvelles sorties de [library065](../test/parity/library065_cases.m) représentent 236 valeurs. L’écart absolu maximal face à MATLAB R2025b atteint 1,42 × 10⁻¹⁴. Les sept tableaux de diagonales sont égaux aux références. Le [catalogue](couverture-065.md) distingue les 311 réponses de la sonde générique des [405 observations](signatures-065.md) renseignant 288 noms.
- **Simulink et Simscape.** Les 603 valeurs du filtre déclenché sont identiques. Les 25 025 valeurs et 6 000 mesures énergétiques de la 0.64 restent contrôlées. Le [double réseau](simulation-065.md) donne 32 032 valeurs comparées et 11 000 mesures énergétiques dérivées. Le résidu maximal vaut 3,998155 × 10⁻⁸ J. L’écart énergétique maximal par rapport à la simulation instrumentée atteint 4,073406 × 10⁻⁸ J. Les séries se recouvrent, on ne doit pas les additionner. La vérification ne porte pas sur un solveur DAE général.
- **Échecs et corrections.** [Premier essai](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52259635821) avec cinq écarts de représentation pour des valeurs correctes. La comparaison de classes repose désormais sur la classe MATLAB déclarée, indépendamment du stockage compact dans MAT. Le [second essai](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52261709286) a révélé l’absence d’égalité numérique dans la restauration du graphe mixte. Le [rejeu](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52264153318) puis le workflow de la révision retenue ont réussi. L’ordre inversé du banc de mesure est vérifié après collecte de tous les témoins. Les relances macOS font suite à l’indisponibilité des runners signalée par GitHub.

## Figures et expérience VS Code

Les [deux séries graphiques](figures-065.md) portent chacune sur trois passages des deux éditions Windows et des deux versions dans Chromium isolé. Le délai jusqu’au retour du gestionnaire diffère du délai jusqu'au premier puis au second rappel de rafraîchissement. Les pics et la discontinuité de l’horloge du poste sont conservés. Dans la contre-épreuve à une vue, le P95 synchrone après survol baisse de 94,8 % avec les données WASM et de 95,2 % avec les données natives. Lorsque Z change, la baisse est respectivement de 51,2 % et de 52,2 %. Une nouvelle grille XY coûte 11,4 % et 9,4 % de plus. Le rendu utilise le même visualiseur dans les deux cas. Les 161 occurrences de commandes examinées sous Chromium possèdent un nom accessible. Aucune restitution vocale NVDA n’a été validée.

Trois passages de chaque version et moteur ont utilisé des profils Windows dédiés de VS Code, avec le VSIX installé et un compagnon de test. Chaque passage mesure deux fois 1 000 commandes après 20 échauffements par série, puis 165 lots de huit commandes dont cinq lots d’amorçage. Le panneau de sortie est observé depuis la dernière commande du lot jusqu’à la présence du texte dans le DOM puis après deux rappels de rafraîchissement. Le tableau sépare 120 lots et les 40 derniers. Le P95 jusqu’aux deux rappels diminue de 1,0 % en WASM et de 8,9 % en natif sur les 120 lots. Le maximum WASM de 2 269 ms au premier passage ne se reproduit pas aux deux suivants. Le P99 natif augmente de 10,1 % et le P95 de la commande avec affichage de 4,0 %. Le premier profil natif de la 0.65 a signalé deux absences de réponse temporaires de l’hôte. L’activation de l’extension était parfois déjà réalisée par VS Code, ce qui empêche d’utiliser ce délai comme mesure de démarrage à froid.

Les premiers essais de mise au point avaient rencontré un délai de démarrage du profil 0.64 et une résolution de Playwright absente du chemin Node. Les sessions retenues pour les tableaux comprennent un accusé de démarrage du moteur, une vérification numérique et une sortie de l’hôte avec le code zéro. Les graphiques intégrés de VS Code ont également été exercés séparément sur les fichiers d’exemple, avec un clic réel sur Simuler dans le profil portable.
## Diagnostic des régressions

### Matrices

Le [changement de stockage](calcul-065.md) évite le recopiage de matrices inchangées à l’exception de quelques coefficients. La 0.64 réutilisait déjà l’allocation, en la remplissant entièrement. La 0.65 vérifie l’origine des deux générations avant de restaurer les seules différences. Dans la boucle 384 × 64 × 32 stabilisée avec une écriture, le volume de réparation passe de 589 824 à 528 octets. Cela n’inclut ni les lectures nécessaires au produit, ni les copies de sortie hors du temps mesuré. Les trames produites sont comparées en entier, y compris durant l’échauffement.

Le rejeu GitHub sur trois AMD EPYC 7763 sous Windows sépare plusieurs facteurs.

- **Version de Node.** Le témoin 0.63 → 0.64 sur la série courte reproduit une forte hausse de P95 pour 384 et 512 lignes sous Node 24.22.2 (+237,5 % et +454,3 %) comme sous 24.24.0 (+235,8 % et +446,6 %). Le changement de version n’est pas une explication suffisante.
- **Niveau de compilation.** Sur les mêmes cas en 24.24.0, les hausses atteignent +51,9 % et +100,7 % en Liftoff seul, +289,5 % et +476,1 % en désactivant Liftoff. La compilation optimisée amplifie l’écart. Une compilation progressive en cours de chronométrage ne suffit pas à l’expliquer.
- **Historique des appels.** Sur la série longue en ordre initial, le P95 de 0.64 pour 512 lignes vaut 56,5 et 53,8 µs aux passages 1 et 3 contre 245,3 µs en ordre inversé au passage 2. Pour 384 lignes, il passe de 118,5 et 126,0 à 42,8 µs. Les 500 appels de chauffe ne garantissent pas le même état du moteur. L’ordre est confondu avec le changement de runner entre campagnes. Les adresses de l’allocateur et les défauts de cache matériels ne sont pas instrumentés.
- **Résultat de la correction.** Dans la paire 0.64 → 0.65 sur la série longue, les trois P95 WASM de 0.65 pour 512 lignes restent entre 22,4 et 22,8 µs, et pour 384 lignes entre 20,9 et 24,3 µs. Les essais ne permettent pas d’attribuer un pourcentage précis à chaque cause. Les résultats du [PC Intel en 0.64](performances-064.md) ne sont pas appliqués aux AMD.

Sous Linux x64, les CPU diffèrent d’une campagne à l’autre (EPYC 9V74, 7763 et 9V45). La hausse de +79,4 % de la 0.64 sur 384 lignes n’est pas reproduite de façon stable. Sur le rejeu 0.63 → 0.64, le P95 médian des écarts est de −34,8 % en court et −1,1 % en long. La paire 0.64 → 0.65 gagne 34,0 % au P50 sur la série longue. Au P95, le deuxième passage passe de 116,9 à 186,2 µs malgré le gain médian des trois campagnes. Le P95 de ce cas reste à surveiller.

### FFT et latences extrêmes

Pour la FFT réelle de 1 025 points sous Linux x64, le rejeu 0.63 → 0.64 donne +57,0 % au P99 court et +3,3 % en long, contre +119,4 % auparavant. La 0.65 face à 0.64 donne −6,5 % en court, +8,3 % en long et −3,3 % dans le contrôle de 2 000 appels avec observation GC. Ce dernier contrôle est une autre série avec cinq échauffements. Il ne faut pas soustraire sa durée de celle des autres séries.

En 0.64, 128 appels sur 6 000 recoupent un événement de récupération mémoire de Node. Parmi les 60 appels aux durées les plus longues (20 par campagne, égalités incluses), 55 présentent ce recoupement.
En 0.65, 129 appels sur 6 000 recoupent un événement de récupération mémoire de Node. Parmi les 60 appels aux durées les plus longues (20 par campagne, égalités incluses), 47 présentent ce recoupement.

Les temps incluent l’attente du processus natif et la remise de la réponse. Le recoupement temporel ne suffit pas à expliquer les autres pointes ni à attribuer au GC la durée totale de l’appel. Le protocole ne modifie pas les seuils du moteur d’exécution Node. Les contrôles de plans, de copies et de permutations sont des expériences différentes, leurs percentiles ne sont pas additifs.

### Contrôle des chemins matriciels

La colonne balayage inclut une affectation identique de 65 valeurs invalidant la trace. Le recalcul complet évince le produit préalablement au chronométrage. La variation de P95 est mesurée séparément sur chaque chemin entre 0.64 et 0.65, pas entre les colonnes.

| Cible | Taille et nombre de modifications | Automatique | Balayage | Complet |
|---|---:|---:|---:|---:|
| win32-x64 | 384x64x32-1 | -9,1 % | +1,5 % | -9,4 % |
| win32-x64 | 128x128x128-3 | -4,3 % | -0,5 % | -15,9 % |
| linux-x64 | 384x64x32-1 | -0,1 % | +2,0 % | +1,8 % |
| linux-x64 | 128x128x128-3 | -1,9 % | -3,4 % | -4,8 % |
| linux-arm64 | 384x64x32-1 | +5,4 % | -2,4 % | -0,5 % |
| linux-arm64 | 128x128x128-3 | +5,8 % | -0,8 % | -0,1 % |
| darwin-x64 | 384x64x32-1 | -15,0 % | +3,0 % | -5,5 % |
| darwin-x64 | 128x128x128-3 | -8,2 % | -6,3 % | +2,5 % |
| darwin-arm64 | 384x64x32-1 | -13,3 % | +8,1 % | +11,2 % |
| darwin-arm64 | 128x128x128-3 | -2,3 % | -2,2 % | +15,9 % |
| wasm | 384x64x32-1 | -64,0 % | +84,9 % | -1,6 % |
| wasm | 128x128x128-3 | -39,8 % | +66,2 % | -1,3 % |


## Coût des FFT, des workers et du transport

Valeurs en µs. Chaque colonne résume les médianes de campagne de la 0.65. Les tests à 1 200 itérations dans Rust isolent les plans et conservent les mêmes coefficients à l’entrée. Le coût des permutations de quatre voies n’est pas à ajouter au calcul d’un seul vecteur. Les nombres de réservations et d’octets proviennent du compteur d’allocations de l’expérience distincte fft063, qui ne couvre pas 1 025 points. Les essais sur les fenêtres Node conservent les valeurs extrêmes.

| Plateforme · N | Préparation | Dispersion | Collecte | Copie entrée | En place | Immuable | Copie sortie | Session | Alloc. | Octets demandés |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Windows x64 · 997 | 0,4 | 2,2 | 1,9 | 0,4 | 11,9 | 13,4 | 0,5 | 17,3 | 66 | 7266 |
| Windows x64 · 1025 | 0,4 | 2,3 | 2 | 0,4 | 8,5 | 8,5 | 0,5 | 13,4 | — | — |
| Windows x64 · 4096 | 1,5 | 9 | 8,5 | 2,3 | 10,5 | 12,5 | 2 | 24,6 | 71 | 7351.0 |
| Linux x64 · 997 | 0,331 | 2,204 | 1,873 | 0,341 | 9,695 | 9,494 | 0,361 | 12,28 | 66 | 7266 |
| Linux x64 · 1025 | 0,311 | 2,243 | 1,913 | 0,351 | 6,55 | 6,33 | 0,35 | 8,557 | — | — |
| Linux x64 · 4096 | 1,452 | 7,832 | 6,785 | 1,532 | 9,374 | 12,62 | 1,462 | 22,85 | 71 | 7351.0 |
| Linux ARM64 · 997 | 0,472 | 1,512 | 2,4 | 0,344 | 31,26 | 31,26 | 0,4 | 36,02 | 66 | 7266 |
| Linux ARM64 · 1025 | 0,432 | 1,552 | 2,496 | 0,328 | 21,79 | 21,85 | 0,336 | 24,54 | — | — |
| Linux ARM64 · 4096 | 1,856 | 6,568 | 9,784 | 1,992 | 29,62 | 29 | 1,712 | 37,69 | 71 | 7351.0 |
| macOS Intel · 997 | 0,529 | 2,769 | 3,966 | 0,6375 | 12,1 | 12,3 | 0,951 | 18,51 | 66 | 7274 |
| macOS Intel · 1025 | 0,511 | 2,87 | 5,098 | 0,6865 | 13,65 | 13,82 | 0,912 | 20,98 | — | — |
| macOS Intel · 4096 | 2,153 | 12,62 | 19,58 | 2,535 | 10,9 | 12,96 | 3,373 | 19,87 | 71 | 7359 |
| macOS Apple Silicon · 997 | 0,334 | 1,417 | 1,667 | 0,375 | 17,04 | 17,21 | 0,625 | 19,5 | 66 | 7274 |
| macOS Apple Silicon · 1025 | 0,584 | 1,5 | 1,792 | 0,417 | 18,67 | 18,71 | 0,583 | 21,17 | — | — |
| macOS Apple Silicon · 4096 | 1,959 | 6,166 | 7,167 | 1,562 | 16,17 | 15,29 | 2,375 | 18,5 | 71 | 7359 |


### FFT 997 complexe dans le worker

Les six moteurs répondent à la commande à fréquence variable. Les étapes sont relevées dans 300 appels instrumentés. La dernière colonne représente le P95 des 1 000 commandes ordinaires de chaque campagne. Le trajet WASM reste dans le worker.

| Édition | Envoi | File | Préparation | Rust | IPC | Décodage | Retour | P95 global |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 33 | — | 7 | 91 | — | 7 | 43,5 | 254 |
| Windows x64 | 35 | 2 | 8 | 56 | 83 | 9 | 46 | 299 |
| Linux x64 | 18 | 1 | 6 | 44 | 45 | 6 | 23 | 169 |
| Linux ARM64 | 37 | 2 | 10 | 76 | 80 | 8 | 48 | 290,1 |
| macOS Intel | 128 | 5 | 17 | 127 | 212 | 17 | 144 | 2521 |
| macOS Apple Silicon | 15 | 1 | 7 | 54 | 42 | 4 | 18 | 405 |


### FFT 4 096 complexe et lecture binaire

Protocole MFV2. La mesure de lecture part après le calcul. Chaque cellule compare la 0.64 et la 0.65 sur la même machine. Le temps hors Rust inclut le client, le transport et l’ordonnancement.

| Cible · P95 | Commande | Calcul Rust | Hors Rust | Lecture | Lecture Rust | Hors Rust |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 | 145,8 → 143,1 | 49,3 → 46,7 | 100,2 → 98,4 | 224,9 → 223,5 | 41,6 → 45,81 | 187,6 → 184,7 |
| Linux x64 | 82,04 → 79,4 | 34,57 → 31,91 | 50,09 → 53,5 | 86,34 → 81,24 | 4,386 → 4,356 | 82,09 → 77,36 |
| Linux ARM64 | 127,7 → 122,6 | 51,13 → 48,36 | 77,12 → 76,79 | 120,2 → 114,6 | 6,808 → 6,929 | 114,3 → 109,3 |
| macOS Intel | 585,8 → 622,3 | 167,5 → 155,8 | 442 → 483,8 | 912,3 → 995,8 | 25,11 → 33,97 | 852,3 → 940,3 |
| macOS Apple Silicon | 166,2 → 161,1 | 95,27 → 95,32 | 75,53 → 74,64 | 141 → 147,7 | 7,938 → 8,918 | 133,9 → 138,1 |


### Apple Silicon

Pour chacune des deux FFT sur la même machine ARM64, A est le paquet compilé nativement et livré. B est la compilation croisée depuis Intel. Les écarts d’arrondi sont autorisés pour cette expérience seulement avec une tolérance de 10⁻¹⁰ normalisée par max(1, |A|, |B|).

| N | Δ P50 | Δ P90 | Δ P95 | Δ P99 | Δ max | Écart absolu max | Écart normalisé max |
|---|---:|---:|---:|---:|---:|---:|---:|
| 997 | -0,4 % | -7,1 % | -4,3 % | -4,1 % | +16,9 % | 1,137e-12 | 9,095e-13 |
| 4096 | +0,3 % | -2,1 % | +0,2 % | -5,6 % | +56,9 % | 0 | 0 |


## Démarrage du worker et mémoire sur Windows

Les démarrages à froid correspondent à un worker neuf et à sa première opération. Le RSS représente la mémoire du processus Node. Les chiffres ne couvrent pas la mémoire privée du processus natif, celle du GPU ou toute la session de l’éditeur. Les phases de démarrage de VS Code ne sont pas assimilées à un démarrage à froid du moteur.

| Cible | P50 ms | P95 ms | P99 ms | Maximum ms | Avant Mio | Après 5 produits Mio |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 47,13 → 46,66 | 50,58 → 49,75 | 51,13 → 50,11 | 54,38 → 54,99 | 45,65 → 45,68 | 79,11 → 77,16 |
| Windows x64 | 44,96 → 45,05 | 47,26 → 46,73 | 47,41 → 47,47 | 48,46 → 49,02 | 46,05 → 46,11 | 60,27 → 60,01 |


## Sensibilité à la charge

Plages observées au début et à la fin de chaque contrôle long. La charge globale est la différence des compteurs CPU du système pendant chaque scénario. Les deux versions alternent dans l’intervalle. La mémoire libre ne renseigne pas sur les défauts de page.

| Cible | CPU % | Libre Gio | RSS Node Mio |
|---|---:|---:|---:|
| WebAssembly SIMD | 25,03 – 72,71 | 13,12 – 13,3 | 49,81 – 78,33 |
| Windows x64 | 30,16 – 66,73 | 13,21 – 13,29 | 45,35 – 66,91 |
| Linux x64 | 24,63 – 55,4 | 14,11 – 14,71 | 63,41 – 124,6 |
| Linux ARM64 | 25,36 – 51,78 | 14,53 – 14,7 | 60,43 – 124,6 |
| macOS Intel | 31,33 – 68,72 | 4,776 – 5,052 | 50,58 – 71,61 |
| macOS Apple Silicon | 64,94 – 100 | 0,5498 – 1,378 | 57,83 – 132,9 |

Pour les deuxième et troisième passages dans VS Code, les relevés toutes les deux secondes pendant les huit profils donnent une charge médiane de 77,73 % et un minimum de 2,955 Gio libres. Le premier passage ne possède pas cette instrumentation.

## Les six contrôles à chaud

Les durées en µs correspondent aux médianes de trois percentiles, sauf les maxima qui indiquent les pointes absolues sur les trois séries. Les variations correspondent aux médianes de trois ratios appariés. La première colonne de variations conserve le protocole de 120 appels après cinq échauffements. Les suivantes utilisent 2 000 appels après 500 échauffements. Le portable utilise Node 24.24.0 pour la série longue. Les deux versions sont alternées et la séquence des contrôles longs est inversée entre campagnes.
### WebAssembly SIMD

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 384 × 64 × 32 | -87,9 % | 90,4 → 12 (-86,7 %) | 105,8 → 21,8 (-79,6 %) | 142,8 → 41,6 (-70,2 %) | 1135 → 152,3 |
| 512 × 64 × 32 | -93,9 % | 43,2 → 12,5 (-71,1 %) | 58,81 → 22,6 (-61,2 %) | 84,92 → 43,01 (-48,1 %) | 430 → 126,1 |
| 3 lignes | -66,8 % | 163,7 → 28 (-82,8 %) | 247,1 → 46 (-78,1 %) | 272,7 → 73,41 (-73,1 %) | 1140 → 1451 |
| FFT 1 025 R | -4,9 % | 50,2 → 51,9 (+3,4 %) | 72,41 → 74,13 (+2,4 %) | 95,8 → 98,8 (+2,7 %) | 772,3 → 233,8 |
| FFT 997 C | -3,7 % | 40,6 → 40,5 (-0,5 %) | 69 → 68,6 (-0,7 %) | 84,4 → 84,11 (-0,1 %) | 333,8 → 313,6 |
| FFT 4 096 C | -3,9 % | 58,5 → 37,1 (-36,6 %) | 80,11 → 63,7 (-28,3 %) | 114,1 → 79,61 (-30,2 %) | 228,6 → 256,8 |

### Windows x64

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 384 × 64 × 32 | -11,7 % | 95,1 → 71,7 (-24,6 %) | 163,8 → 157,3 (-2,4 %) | 211 → 206,5 (-5,7 %) | 1972 → 1099 |
| 512 × 64 × 32 | -7,3 % | 105,2 → 72,6 (-29,2 %) | 187,2 → 173,4 (-7,4 %) | 261,1 → 232 (-9,9 %) | 1901 → 1582 |
| 3 lignes | -9,0 % | 116 → 97,3 (-16,1 %) | 177,4 → 162,7 (-6,3 %) | 238 → 223,1 (-3,8 %) | 683 → 365,5 |
| FFT 1 025 R | -3,9 % | 78,5 → 77,9 (-0,6 %) | 119,1 → 116,9 (-1,8 %) | 199,5 → 192,7 (-2,6 %) | 929,2 → 809,1 |
| FFT 997 C | -0,2 % | 85,3 → 84,8 (-0,1 %) | 126 → 124,6 (-1,6 %) | 191,3 → 198,5 (-0,7 %) | 422,4 → 511,4 |
| FFT 4 096 C | +0,3 % | 90,8 → 88,35 (-1,7 %) | 149,7 → 150 (-1,1 %) | 201,8 → 195,8 (+0,7 %) | 676 → 893,6 |

### Linux x64

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 384 × 64 × 32 | -1,3 % | 59,44 → 34,3 (-34,0 %) | 116,9 → 135,9 (-3,0 %) | 163,3 → 153,2 (-5,1 %) | 443,4 → 998 |
| 512 × 64 × 32 | -7,2 % | 68,35 → 34,81 (-36,3 %) | 155,1 → 152,1 (-3,1 %) | 190,7 → 187,3 (-3,9 %) | 1024 → 1039 |
| 3 lignes | -1,8 % | 67,6 → 46,27 (-21,4 %) | 89,68 → 75,08 (-16,3 %) | 147 → 98,34 (-26,9 %) | 1206 → 1176 |
| FFT 1 025 R | -3,3 % | 43,27 → 42,69 (-1,4 %) | 54,39 → 52,57 (+1,9 %) | 162 → 177,4 (+8,3 %) | 1159 → 1133 |
| FFT 997 C | -0,5 % | 42,1 → 47,98 (-1,0 %) | 56,87 → 56,66 (-0,4 %) | 155,3 → 164,2 (+1,0 %) | 262,7 → 268,3 |
| FFT 4 096 C | +9,8 % | 61,57 → 56,92 (-7,1 %) | 83,99 → 80,73 (-3,9 %) | 179,8 → 174,1 (+0,2 %) | 1425 → 2967 |

### Linux ARM64

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 384 × 64 × 32 | -28,0 % | 104,5 → 75 (-28,7 %) | 204,5 → 199,2 (-2,6 %) | 227,6 → 224,2 (-1,5 %) | 402 → 587,7 |
| 512 × 64 × 32 | -2,0 % | 116,4 → 80,65 (-31,5 %) | 181,1 → 183,7 (-0,0 %) | 226,4 → 223,5 (-1,3 %) | 633,1 → 407,5 |
| 3 lignes | +4,4 % | 126,8 → 103,8 (-18,8 %) | 167,8 → 140,8 (-16,1 %) | 217,2 → 199,5 (-7,0 %) | 1567 → 1146 |
| FFT 1 025 R | +4,0 % | 74,47 → 71,85 (-0,1 %) | 86,82 → 87,8 (+1,1 %) | 222,5 → 192,5 (+0,3 %) | 322,5 → 569,9 |
| FFT 997 C | -2,0 % | 86,98 → 85,52 (-0,6 %) | 103,3 → 103,2 (+2,2 %) | 205,2 → 210,1 (+2,4 %) | 784,7 → 302,3 |
| FFT 4 096 C | -5,3 % | 101,5 → 99,01 (-0,9 %) | 128,4 → 119,7 (-1,3 %) | 210,6 → 209,2 (-0,1 %) | 1198 → 782,5 |

### macOS Intel

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 384 × 64 × 32 | -8,7 % | 220,1 → 161,8 (-27,3 %) | 419,9 → 354,6 (-16,0 %) | 580,5 → 508,3 (-17,8 %) | 1744 → 2269 |
| 512 × 64 × 32 | -3,6 % | 226 → 156,1 (-34,1 %) | 329,6 → 294,4 (-16,9 %) | 407,9 → 372,3 (-19,2 %) | 920,7 → 1029 |
| 3 lignes | -20,3 % | 230,8 → 193,4 (-14,1 %) | 416,1 → 359,1 (-13,7 %) | 515,2 → 476 (-10,0 %) | 6580 → 9070 |
| FFT 1 025 R | +2,7 % | 147,2 → 146,9 (-0,3 %) | 189,5 → 189,6 (+1,7 %) | 259,1 → 272,4 (+4,6 %) | 932,9 → 517,4 |
| FFT 997 C | -4,8 % | 150,8 → 150,7 (-0,5 %) | 179,4 → 175,4 (+0,5 %) | 261,6 → 262,5 (+0,3 %) | 655,6 → 598,7 |
| FFT 4 096 C | +9,9 % | 154,3 → 153,6 (-1,0 %) | 326,6 → 317,7 (-2,7 %) | 546,6 → 463,4 (+2,9 %) | 8936 → 1,057e+04 |

### macOS Apple Silicon

| Cas | Δ P95 court | P50 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| 384 × 64 × 32 | -1,2 % | 72,6 → 50,29 (-27,2 %) | 180,5 → 145,2 (-17,3 %) | 275,9 → 264,8 (-4,0 %) | 991,2 → 2613 |
| 512 × 64 × 32 | -2,6 % | 74,15 → 53,02 (-29,0 %) | 193,4 → 153,7 (-18,7 %) | 275,7 → 267,8 (-16,0 %) | 2,847e+04 → 5933 |
| 3 lignes | -22,0 % | 81,71 → 74,35 (-13,6 %) | 210,4 → 195,3 (-7,2 %) | 277 → 266,8 (-8,3 %) | 1659 → 4091 |
| FFT 1 025 R | -10,1 % | 60,54 → 60,17 (-0,7 %) | 113,9 → 107,8 (-5,4 %) | 196,6 → 195,4 (-0,6 %) | 3720 → 2927 |
| FFT 997 C | -3,3 % | 59,5 → 59,62 (+0,2 %) | 187,3 → 184,1 (-0,7 %) | 223,7 → 230 (+0,4 %) | 2484 → 1188 |
| FFT 4 096 C | +12,6 % | 61,67 → 60,88 (-2,8 %) | 116,4 → 114,3 (-0,5 %) | 201,6 → 182,9 (-9,3 %) | 3889 → 4284 |


## Rôle de la compilation et de l’ordre des essais

Les colonnes indiquent les variations de P95, en pourcentage. Les scénarios courts couvrent les 60 chemins historiques. Les scénarios longs ne gardent que les six contrôles et changent la durée d’échauffement. Lire chaque comparaison dans sa colonne. Node et les options de V8 sont modifiés sur le même runner Windows dans chaque campagne.

| Série | 384 × 64 × 32 | 512 × 64 × 32 | 3 lignes | FFT 1 025 R | FFT 997 C | FFT 4 096 C |
|---|---:|---:|---:|---:|---:|---:|
| Linux x64 · 0.63 → 0.64 · 120 standard | -34,8 % | +9,4 % | +8,2 % | +12,5 % | -1,6 % | +8,2 % |
| Linux x64 · 0.63 → 0.64 · 2 000 standard | -1,1 % | +0,4 % | -0,4 % | -3,3 % | +0,2 % | +2,4 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.22.2 120 standard | +237,5 % | +454,3 % | +89,0 % | -1,9 % | -3,5 % | +1,8 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.22.2 2 000 standard | +128,6 % | -6,8 % | +223,3 % | -1,9 % | +1,5 % | +31,2 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 120 --liftoff-only | +51,9 % | +100,7 % | +8,5 % | -0,3 % | -1,0 % | -9,0 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 120 --no-liftoff | +289,5 % | +476,1 % | +132,0 % | +13,8 % | +4,0 % | -4,1 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 120 standard | +235,8 % | +446,6 % | +101,1 % | +4,5 % | -11,0 % | +1,9 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 2 000 --liftoff-only | -4,8 % | -50,0 % | +67,5 % | -2,6 % | -6,1 % | +6,8 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 2 000 --no-liftoff | +115,5 % | -2,2 % | +251,3 % | -2,5 % | -2,3 % | +32,7 % |
| WebAssembly SIMD · 0.63 → 0.64 · Node v24.24.0 2 000 standard | +120,3 % | -5,8 % | +207,5 % | -8,4 % | +0,7 % | +29,3 % |
| Linux x64 · 0.64 → 0.65 · 2 000 standard | -3,0 % | -3,1 % | -16,3 % | +1,9 % | -0,4 % | -3,9 % |
| WebAssembly SIMD · 0.64 → 0.65 · Node v24.22.2 120 standard | -87,5 % | -93,2 % | -64,8 % | -2,1 % | -3,8 % | +0,4 % |
| WebAssembly SIMD · 0.64 → 0.65 · Node v24.22.2 2 000 standard | -79,6 % | -62,9 % | -77,7 % | +7,5 % | +0,6 % | -31,1 % |
| WebAssembly SIMD · 0.64 → 0.65 · Node v24.24.0 120 standard | -87,3 % | -92,7 % | -70,3 % | -1,7 % | -8,8 % | -2,0 % |
| WebAssembly SIMD · 0.64 → 0.65 · Node v24.24.0 2 000 standard | -79,6 % | -61,2 % | -78,1 % | +2,4 % | -0,7 % | -28,3 % |

## Workers · 1 000 commandes par campagne

| Cas en µs | P50 | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 57 → 57 | 85 → 85 | 96 → 96 (+0,0 %) | 131 → 143 (-3,0 %) | 3442 → 3283 |
| WebAssembly SIMD · Puissance matricielle | 56 → 56 | 76,1 → 73 | 87 → 86 (-1,1 %) | 123 → 131 (+0,9 %) | 882 → 821 |
| WebAssembly SIMD · SVD fixe | 57 → 57 | 68 → 71,1 | 83 → 83,05 (-2,2 %) | 130 → 119,1 (-6,9 %) | 878 → 833 |
| WebAssembly SIMD · Produit à trois bandes variables | 189 → 179 | 257,1 → 251 | 282 → 278 (-1,4 %) | 342 → 328 (-4,9 %) | 4312 → 5262 |
| WebAssembly SIMD · FFT complexe 997 | 165 → 162 | 234 → 233 | 262 → 254 (-2,7 %) | 327 → 326 (+0,3 %) | 8926 → 8289 |
| WebAssembly SIMD · Trois colonnes variables à droite | 157 → 154 | 219,1 → 217,1 | 242 → 244 (+0,0 %) | 295,1 → 307,1 (-4,9 %) | 2817 → 3030 |
| Windows x64 · Produit 256 × 256 | 59 → 59 | 80 → 80 | 98,1 → 94 (-6,2 %) | 148 → 139,1 (-7,3 %) | 1,425e+04 → 1970 |
| Windows x64 · Puissance matricielle | 58 → 57 | 79,1 → 75,1 | 91,05 → 89,05 (-2,2 %) | 129 → 130 (-5,0 %) | 2050 → 4847 |
| Windows x64 · SVD fixe | 57 → 59 | 79 → 79 | 90 → 91 (+1,1 %) | 133 → 126 (-5,3 %) | 748 → 513 |
| Windows x64 · Produit à trois bandes variables | 351 → 337 | 415,1 → 404 | 448 → 428 (-4,5 %) | 528 → 510,1 (-3,4 %) | 3,108e+04 → 4526 |
| Windows x64 · FFT complexe 997 | 224 → 225 | 279,1 → 282 | 305 → 299 (-2,0 %) | 387,1 → 378,1 (-1,7 %) | 2616 → 3051 |
| Windows x64 · Trois colonnes variables à droite | 342 → 339 | 406,1 → 401 | 435,2 → 429,1 (-1,4 %) | 532 → 530 (-1,5 %) | 4135 → 6344 |
| Linux x64 · Produit 256 × 256 | 25 → 25 | 32 → 33 | 39 → 43 (+3,0 %) | 67,04 → 94 (+16,6 %) | 2043 → 4,839e+04 |
| Linux x64 · Puissance matricielle | 25 → 24 | 33 → 31,1 | 37 → 38 (+2,6 %) | 52,01 → 68 (-11,7 %) | 670 → 668 |
| Linux x64 · SVD fixe | 31 → 32 | 34 → 34 | 43 → 44 (+2,3 %) | 67,03 → 60,09 (+3,9 %) | 705 → 719 |
| Linux x64 · Produit à trois bandes variables | 238 → 224 | 288 → 266 | 299 → 282 (-4,7 %) | 352,1 → 342 (-4,8 %) | 4010 → 5372 |
| Linux x64 · FFT complexe 997 | 137 → 118 | 165 → 159 | 175 → 169 (-3,4 %) | 231 → 261 (+2,4 %) | 1752 → 726 |
| Linux x64 · Trois colonnes variables à droite | 134 → 131 | 169,1 → 159 | 187 → 174 (-5,1 %) | 227 → 226 (-1,7 %) | 1666 → 3910 |
| Linux ARM64 · Produit 256 × 256 | 54 → 54 | 66 → 65 | 72 → 72 (-1,4 %) | 111 → 117 (+5,4 %) | 1891 → 1813 |
| Linux ARM64 · Puissance matricielle | 53 → 53 | 59,1 → 59 | 64 → 65 (+1,6 %) | 95,03 → 109 (+10,5 %) | 750 → 670 |
| Linux ARM64 · SVD fixe | 52 → 52 | 57 → 58 | 63 → 63 (+0,0 %) | 113 → 115 (-5,3 %) | 979 → 586 |
| Linux ARM64 · Produit à trois bandes variables | 367 → 351 | 435 → 414 | 452 → 428 (-3,5 %) | 473 → 467 (-4,3 %) | 4879 → 5088 |
| Linux ARM64 · FFT complexe 997 | 246 → 234 | 290 → 274 | 303 → 290,1 (-2,6 %) | 357 → 338 (-2,5 %) | 1335 → 904 |
| Linux ARM64 · Trois colonnes variables à droite | 272 → 259 | 309 → 317 | 325 → 330 (-4,0 %) | 400 → 393,1 (-5,9 %) | 7505 → 4374 |
| macOS Intel · Produit 256 × 256 | 258 → 257 | 464,1 → 395 | 779,4 → 727,4 (-10,9 %) | 2916 → 2942 (-6,0 %) | 1,608e+04 → 1,579e+04 |
| macOS Intel · Puissance matricielle | 239 → 239 | 314 → 317 | 349,1 → 362,1 (+4,2 %) | 758,3 → 732,8 (-3,4 %) | 3,466e+04 → 5,66e+04 |
| macOS Intel · SVD fixe | 239 → 239 | 305,1 → 309 | 365,1 → 379,1 (+1,9 %) | 2538 → 2444 (-3,7 %) | 9203 → 6969 |
| macOS Intel · Produit à trois bandes variables | 857 → 802 | 1298 → 1195 | 1739 → 1561 (-10,2 %) | 2948 → 2988 (-3,2 %) | 3,804e+04 → 1,927e+04 |
| macOS Intel · FFT complexe 997 | 652 → 634 | 1730 → 1662 | 2477 → 2521 (+1,8 %) | 4894 → 4462 (-10,6 %) | 3,358e+04 → 1,643e+04 |
| macOS Intel · Trois colonnes variables à droite | 761,5 → 736,5 | 1192 → 1179 | 1624 → 1447 (-5,9 %) | 2904 → 2829 (-2,6 %) | 2,774e+04 → 1,084e+04 |
| macOS Apple Silicon · Produit 256 × 256 | 27 → 28 | 44 → 47 | 58 → 62,1 (+4,7 %) | 104 → 101 (-2,9 %) | 2689 → 1641 |
| macOS Apple Silicon · Puissance matricielle | 28 → 29 | 78 → 79 | 93,05 → 97 (+0,0 %) | 154 → 127 (-11,0 %) | 615 → 1483 |
| macOS Apple Silicon · SVD fixe | 27 → 26 | 73,1 → 67 | 96 → 91,05 (+0,0 %) | 165 → 133 (-24,0 %) | 813 → 688 |
| macOS Apple Silicon · Produit à trois bandes variables | 214 → 197 | 487 → 482 | 593 → 569 (-5,8 %) | 982,5 → 853,3 (-9,3 %) | 1,721e+04 → 1,072e+04 |
| macOS Apple Silicon · FFT complexe 997 | 142 → 139,5 | 338,1 → 344 | 396 → 405 (-6,1 %) | 721,3 → 523 (-27,4 %) | 5096 → 2065 |
| macOS Apple Silicon · Trois colonnes variables à droite | 161 → 155 | 284 → 260 | 372 → 373 (-0,6 %) | 521,1 → 518,2 (+0,5 %) | 1,314e+04 → 8744 |

## Évolution de 0.55 à 0.65 sur le même PC

| Cas en µs | P50 | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 214 → 47 | 387,1 → 142,1 | 493 → 185 (-62,5 %) | 838,1 → 377 (-59,3 %) | 2191 → 5138 |
| WebAssembly SIMD · Puissance matricielle | 80 → 40 | 276,5 → 153 | 392,1 → 222,1 (-43,4 %) | 881,1 → 649,3 (-26,3 %) | 5568 → 1960 |
| WebAssembly SIMD · SVD fixe | 130 → 71 | 283 → 157 | 341,1 → 193,1 (-43,4 %) | 735 → 370,1 (-47,8 %) | 1,133e+04 → 3,16e+04 |
| WebAssembly SIMD · Produit à trois bandes variables | 273 → 212 | 499,3 → 418,2 | 610,1 → 499 (-8,4 %) | 932,1 → 912 (-2,2 %) | 5811 → 7014 |
| WebAssembly SIMD · FFT complexe 997 | 122 → 121 | 283,3 → 272 | 386,2 → 372 (-3,7 %) | 815,3 → 711,3 (-9,3 %) | 3108 → 4864 |
| WebAssembly SIMD · Trois colonnes variables à droite | 215 → 165 | 357,2 → 286,1 | 464 → 358 (-22,0 %) | 846 → 723,4 (-19,1 %) | 3040 → 5238 |
| Windows x64 · Produit 256 × 256 | 325 → 67,5 | 553 → 152,1 | 646 → 186,1 (-71,2 %) | 833,1 → 307 (-63,1 %) | 5499 → 3013 |
| Windows x64 · Puissance matricielle | 199 → 49 | 497,1 → 157,1 | 620,1 → 206 (-66,8 %) | 822,1 → 446,3 (-52,6 %) | 8152 → 5149 |
| Windows x64 · SVD fixe | 130 → 39 | 358,4 → 127,2 | 483,1 → 176 (-64,6 %) | 774,3 → 292,2 (-60,7 %) | 5542 → 2488 |
| Windows x64 · Produit à trois bandes variables | 541 → 417,5 | 900 → 697,3 | 998,4 → 794,2 (-20,5 %) | 1295 → 1065 (-17,8 %) | 1,096e+04 → 3,226e+06 |
| Windows x64 · FFT complexe 997 | 170 → 155 | 412 → 367,4 | 502,2 → 433,2 (-10,4 %) | 675,1 → 640,3 (-5,1 %) | 5,756e+04 → 2,467e+07 |
| Windows x64 · Trois colonnes variables à droite | 551 → 387,5 | 895,2 → 621,2 | 1044 → 740 (-27,6 %) | 1254 → 1213 (-3,2 %) | 4137 → 6490 |

## VS Code installé · 1 000 commandes par campagne

| Cas en ms | P50 | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit sans affichage | 0,4843 → 0,4595 | 1,019 → 0,783 | 1,401 → 0,8932 (-43,9 %) | 4,269 → 1,701 (-45,7 %) | 68,75 → 14,89 |
| WebAssembly SIMD · Produit avec disp | 0,4564 → 0,5095 | 0,8902 → 0,8071 | 1,292 → 0,9286 (-28,1 %) | 2,483 → 1,245 (-49,9 %) | 306,4 → 44,21 |
| Windows x64 · Produit sans affichage | 0,4038 → 0,3577 | 0,692 → 0,6112 | 0,7859 → 0,6896 (-12,3 %) | 1,379 → 0,8909 (-15,0 %) | 11,38 → 19,58 |
| Windows x64 · Produit avec disp | 0,3895 → 0,3526 | 0,6566 → 0,6449 | 0,7804 → 0,7415 (+4,0 %) | 1,048 → 1,242 (+41,2 %) | 24,15 → 20,05 |

## VS Code · 120 lots

| Cas en ms | P50 | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 32,32 → 35,79 | 47,23 → 47,58 | 49,24 → 53,15 (-0,5 %) | 63,47 → 55,31 (-15,1 %) | 342,2 → 2257 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 42,51 → 47,55 | 58,49 → 60,78 | 60,03 → 62,83 (-1,0 %) | 77,06 → 67,51 (-15,0 %) | 350,9 → 2269 |
| WebAssembly SIMD · Dernière commande → retour | 1,102 → 1,052 | 1,688 → 1,917 | 1,889 → 2,271 (+18,6 %) | 5,575 → 4,503 (+3,3 %) | 15,98 → 12,03 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 59,7 → 59,28 | 75,27 → 78,97 | 82,71 → 81,54 (-5,1 %) | 103,8 → 87,28 (-23,9 %) | 368,8 → 2285 |
| Windows x64 · Dernière commande → texte dans le panneau | 28,39 → 30,43 | 47,78 → 45,83 | 49,88 → 49,05 (-5,4 %) | 58,56 → 68,57 (+13,3 %) | 189,2 → 123,6 |
| Windows x64 · Dernière commande → deux rafraîchissements | 39,45 → 38,45 | 58,85 → 57,19 | 62 → 58,46 (-8,9 %) | 71,88 → 77,93 (+10,1 %) | 200,3 → 133,5 |
| Windows x64 · Dernière commande → retour | 1,071 → 1,048 | 1,567 → 1,598 | 1,678 → 1,883 (-2,7 %) | 3,018 → 2,781 (+9,7 %) | 7,266 → 22,1 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 54,2 → 52,34 | 71,78 → 68,75 | 76,36 → 75,03 (-1,7 %) | 86,02 → 91,72 (+8,3 %) | 211 → 146,3 |

## VS Code · 40 derniers lots

| Cas en ms | P50 | P90 | P95 | P99 | Maximum |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 29,3 → 37,27 | 45,61 → 48,63 | 48,07 → 53,8 (+3,4 %) | 56,92 → 59,63 (+3,1 %) | 70,7 → 67,02 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 40,8 → 48,15 | 56,51 → 60,06 | 61,92 → 62,14 (-2,1 %) | 70,47 → 73,04 (+0,7 %) | 80,6 → 85,69 |
| WebAssembly SIMD · Dernière commande → retour | 1,021 → 0,9086 | 1,614 → 1,531 | 1,928 → 1,729 (+0,6 %) | 2,175 → 2,033 (-10,3 %) | 3,354 → 28,77 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 55,24 → 59,23 | 69,23 → 73,05 | 82,38 → 78,35 (-1,5 %) | 87,56 → 88,08 (-5,3 %) | 99,99 → 182,2 |
| Windows x64 · Dernière commande → texte dans le panneau | 28,45 → 28,36 | 44,75 → 45,77 | 45,98 → 51,88 (+20,0 %) | 51,9 → 56,63 (-8,7 %) | 79,33 → 78,75 |
| Windows x64 · Dernière commande → deux rafraîchissements | 40,43 → 38,56 | 57,5 → 56,3 | 58,21 → 62,37 (+14,7 %) | 64,53 → 67,7 (-4,1 %) | 89,93 → 88,25 |
| Windows x64 · Dernière commande → retour | 0,9518 → 1,145 | 1,41 → 1,608 | 1,461 → 1,717 (+24,2 %) | 2,034 → 12,47 (+551,4 %) | 4,602 → 29,46 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 55,4 → 54,99 | 67,82 → 68,73 | 72,94 → 81,69 (+16,7 %) | 87,37 → 89,65 (-2,2 %) | 102,8 → 97,17 |

## Historique six cibles depuis la 0.55

Les archives [0.55](benchmark-055.json) et 0.65 ne partagent pas nécessairement le même processeur ni les mêmes versions des outils. Ces nombres décrivent le nombre de durées plus courtes par scénario commun, sans attribution causale. Seules les séries Windows ci-dessus rejouent les deux versions ensemble.

| Plateforme | Cas communs | P50 ↓ | P95 ↓ | P99 ↓ |
|---|---:|---:|---:|---:|
| WebAssembly SIMD | 13 | 4 | 4 | 3 |
| Windows x64 | 11 | 3 | 3 | 3 |
| Linux x64 | 11 | 4 | 5 | 5 |
| Linux ARM64 | 11 | 6 | 3 | 3 |
| macOS Intel | 11 | 5 | 5 | 8 |
| macOS Apple Silicon | 11 | 6 | 0 | 0 |

## MATLAB R2025b · Linux x64

Médianes en ms. La référence MATLAB et les quatre modes de la 0.65 proviennent de la même machine. Le CLI et les workers Linux de cette expérience sont reconstruits dans le workflow de référence. Ils ont une provenance distincte des six VSIX distribués.

| Calcul | MATLAB | Rust seul | Worker WASM | Worker natif | Automatique |
|---|---:|---:|---:|---:|---:|
| Produit 128 × 128 | 0,676 | 0,02691 | 0,06778 | 0,07779 | 0,06632 |
| Produit 256 × 256 | 3,062 | 0,09186 | 0,06155 | 0,05462 | 0,08971 |
| Puissance matricielle | 0,178 | 0,01006 | 0,08152 | 0,05194 | 0,07653 |
| FFT fixe | 0,32 | 0,06628 | 0,4774 | 0,2662 | 0,2668 |
| Filtrage | 0,685 | 0,2172 | 0,383 | 0,5177 | 0,509 |
| SVD fixe | 0,168 | 0,004779 | 0,0692 | 0,06497 | 0,06284 |
| Réponse indicielle | 1,959 | 0,07491 | 0,2039 | 0,2499 | 0,2294 |
| Boucle de rétroaction MDL | 69,94 | 0,03145 | 0,1412 | 0,2044 | 0,234 |
| Produit variable | 1,192 | 0,05617 | 0,2875 | 0,3249 | 0,3574 |
| FFT à une fréquence variable | 0,851 | 0,1002 | 0,4264 | 0,2771 | 0,3017 |
| Système linéaire | 0,603 | 0,01824 | 0,209 | 0,1869 | 0,2028 |
| Produits vectoriels | 0,089 | 0,01395 | 0,1903 | 0,206 | 0,2131 |
| FFT à deux fréquences variables | 0,88 | 0,1181 | 0,455 | 0,2997 | 0,3301 |
| FFT complexe 997 | 0,6 | 0,0339 | 0,2705 | 0,1952 | 0,2095 |
| SVD variable | 0,606 | 0,1074 | 0,4692 | 0,3177 | 0,3106 |
| SVD et rang | 0,827 | 0,1088 | 0,474 | 0,3053 | 0,3213 |


| Plus court que MATLAB sur 16 | P50 | P90 | P95 | P99 | Max |
|---|---:|---:|---:|---:|---:|
| Rust seul | 16 | 16 | 16 | 16 | 16 |
| Worker WASM | 14 | 11 | 9 | 6 | 6 |
| Worker natif | 15 | 14 | 14 | 13 | 10 |
| Automatique | 15 | 14 | 14 | 12 | 10 |

## Six priorités proposées pour la 0.66

1. **Cache 256³ sous Linux.** Vérifier les copies et défauts de page, puis qualifier un réemploi des grands tampons à mémoire plafonnée sur les six éditions. Inclure les pertes de trace et les alias dans les 2 000 appels.
2. **Pointes des FFT.** Instrumenter la FFT réelle de 1 025 points avec compteurs d’allocation, GC, attente IPC et changements de contexte par appel. Rejouer les longueurs 997, 1 000 et 4 096 avec des variantes isolées.
3. **Figures.** Accélérer la reconstruction après modification de la grille, contrôler le premier geste et les doubles rafraîchissements en présence de plusieurs vues, puis tester la lecture réelle avec NVDA.
4. **Compatibilité de projets.** Prioriser les formes de fullfile, fileparts et exist observées dans les dépôts, les tableaux hétérogènes, les tables et des signatures single et complexes supplémentaires. Constituer des oracles d’erreurs et d’avertissements.
5. **Simulation.** Étendre les équations aux réseaux physiques couplés, aux contraintes algébriques, aux bus multirates, aux convertisseurs et aux réinitialisations asynchrones. Comparer les résidus et trajectoires aux modèles MathWorks.
6. **Reprise et hôte.** Tester le journal avec mutations groupées et exceptions sur des graphes de grande taille, extraire les autres politiques de session et instrumenter le rendu dans VS Code sur Linux et macOS.
