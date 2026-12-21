# Mesures 0.54.0 contre 0.53.0

[Rapport interactif hors ligne](performances-054.html) · [Résultats MATLAB](performances.md) · [Contrôles scientifiques](controle-054.md)

## Changements mesurés

Les [six chantiers](version-054.md) concernent les mêmes sources Rust. Le banc couvre les modifications dispersées de matrices, la FFT de taille première et la simulation à durée fixe ou variable. L’horizon variable empêche la réutilisation de trame. Les séries mesurent la version complète, elles ne permettent pas d’attribuer chaque écart à une optimisation isolée. Les chronométrages préliminaires et les contrôles complémentaires sont séparés dans le [journal de contrôle](controle-054.md).

[Compilation 0.53](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50812786164) · [Compilation 0.54](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50827318322) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50829244942) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50829507344) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50832839191)

## Lecture des résultats

Sur les 15 paires natives GitHub (cinq cibles, trois campagnes par cible), la médiane des écarts du produit à trois bandes atteint **−10,5 %**, avec 14 baisses sur 15. Une ligne modifiée donne −3,6 % avec 13 baisses. La FFT complexe 997 reste à **+0,6 %**, seulement cinq baisses. Les deux cibles ARM64 gagnent légèrement en médiane sur cette FFT, avec des P95 légèrement en hausse. Sur Windows local, le complément portant sur quatre tailles FFT variables donne +4,4 % à +6,8 % en natif. Le poste était saturé. Il faudra répéter sur des machines au repos.

Le banc des workers Windows hébergés montre des baisses de médiane sur 17 des 21 cas à chaud en natif et 15 en portable. Au P95, on compte respectivement 12 et 14 baisses. Pour la FFT 997, le gain médian du worker natif de 1,3 % accompagne une hausse de 5,2 % au P95. La SVD fixe portable présente une hausse de 59,8 % au P95. Le produit 128 × 128 ralentit légèrement en médiane, mais son P95 baisse dans les deux modes.

| Simulation | WebAssembly direct local | Worker WebAssembly hébergé | Worker natif hébergé |
|---|---:|---:|---:|
| Même demande, médiane / P95 | −90,2 % / −87,1 % | −51,3 % / −49,9 % | −30,7 % / −29,4 % |
| Horizon variable, médiane / P95 | +13,0 % / +21,0 % | +3,2 % / +0,1 % | −1,0 % / +1,6 % |

Le [profil des étapes](controle-054.md) montre que le temps médian dans Rust portable passe de 205,9 à 10,0 µs sur une demande identique et de 195,7 à 223,3 µs à horizon variable. L’aller-retour avec le natif passe de 454,3 à 284,8 µs puis de 469,1 à 497,4 µs respectivement. Les étapes sont mesurées sur le poste local. L’augmentation de durée en cas de recalcul justifie de mesurer séparément l’effet des copies du cache et celui du chemin RK4 spécialisé.

Les trois campagnes hébergées sont incluses. Dans la deuxième, la première tentative de tâche Apple Silicon a été annulée en file. Seule cette tâche a été relancée. Le [journal de livraison](version-054.md) décrit également le premier essai Windows local interrompu lors d’un repli de moteur.

## Moteurs extraits

La première valeur de chaque cellule indique l’évolution de la médiane, la seconde celle du P95. Chaque évolution est la médiane des trois écarts relatifs mesurés sur des paires alternées. Un signe négatif signifie un temps plus court. Pour chaque version et scénario, 30 passages de chauffe puis 300 chronométrés par campagne. Le [banc natif](../test/perf/pipes051.py) inclut les tubes entre Python et Rust. Le banc portable appelle directement le moteur dans Node. Chaque paire partage la même machine. Les cibles natives GitHub et le Windows local sont présentés séparément. La charge de fond du poste n’est pas maîtrisée. Les compilations et les essais graphiques locaux ont été séparés des mesures.

| Moteur | FFT 997 | Trois bandes | Une ligne | SVD variable | Solveur |
|---|---:|---:|---:|---:|---:|
| Windows local | +1.3 % / +5.3 % | -10.1 % / -14.0 % | -3.1 % / +8.9 % | -0.3 % / -4.3 % | -3.7 % / -2.8 % |
| darwin-arm64 | -0.4 % / +0.2 % | -17.8 % / -19.0 % | -5.4 % / -7.7 % | -0.8 % / +0.5 % | -1.7 % / -5.3 % |
| darwin-x64 | +0.6 % / +3.2 % | -10.2 % / +0.1 % | -4.0 % / -0.6 % | -0.3 % / -2.4 % | +0.2 % / -0.5 % |
| linux-arm64 | -0.5 % / +0.6 % | -11.2 % / -16.4 % | +0.7 % / -10.2 % | +0.5 % / +1.6 % | -0.4 % / -2.6 % |
| linux-x64 | +0.9 % / +2.7 % | -18.0 % / -14.8 % | -6.6 % / -5.7 % | -2.5 % / -3.1 % | -4.4 % / -12.6 % |
| win32-x64 | +1.6 % / +1.0 % | -6.9 % / -13.4 % | -2.1 % / -3.3 % | -1.0 % / -1.7 % | -1.5 % / -5.7 % |
| WebAssembly local | -2.8 % / +22.0 % | -16.5 % / -30.0 % | +0.8 % / +7.7 % | +0.6 % / +6.4 % | -1.7 % / +35.2 % |

## Workers sur trois hôtes Windows GitHub

Les CPU annoncés par les trois campagnes sont AMD EPYC 9V45 96-Core Processor, Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz, AMD EPYC 7763 64-Core Processor. Les machines sont virtuelles, leur charge de fond reste inconnue. Le [banc de bout en bout du worker](../test/perf/compare046.cjs) inclut l’ordonnancement, les échanges et le calcul, sans l’activation ni le rendu de VS Code. Trois séries de 31 passages après cinq chauffes, 11 démarrages à froid par version et par campagne. Les sorties sont comparées avant publication des temps. Le tableau utilise la même convention médiane / P95 que ci-dessus.

| Scénario | WebAssembly | Natif |
|---|---:|---:|
| Démarrage et premier scalaire | +2.3 % / -1.1 % | -1.3 % / -4.3 % |
| Scalaire à chaud | +0.3 % / +4.9 % | +0.6 % / -4.3 % |
| Boucle et condition | -0.9 % / +8.1 % | -0.1 % / +6.5 % |
| Produit 128 × 128 | +0.3 % / -14.5 % | +0.9 % / -6.6 % |
| Produit 256 × 256 | +2.2 % / -37.5 % | -1.5 % / -4.5 % |
| Puissance matricielle | -6.9 % / -41.0 % | -0.1 % / +5.9 % |
| FFT fixe | -1.0 % / -11.1 % | -1.0 % / -2.5 % |
| Filtrage | -6.8 % / -12.9 % | -2.6 % / -2.9 % |
| SVD fixe | +5.2 % / +59.8 % | +0.2 % / +3.2 % |
| Réponse indicielle | -2.5 % / +3.0 % | +2.1 % / -0.1 % |
| Boucle de rétroaction MDL | -51.3 % / -49.9 % | -30.7 % / -29.4 % |
| Produit variable | -9.5 % / -9.9 % | -3.9 % / -1.4 % |
| FFT à une fréquence variable | -3.8 % / -4.6 % | -3.4 % / +4.2 % |
| Système linéaire | -1.3 % / -4.9 % | -2.9 % / -2.8 % |
| Produits vectoriels | -5.3 % / -32.8 % | -0.3 % / -5.5 % |
| FFT à deux fréquences variables | -6.7 % / -17.8 % | -5.0 % / -9.4 % |
| FFT complexe 997 | -1.1 % / -8.2 % | -1.3 % / +5.2 % |
| SVD variable | +1.4 % / +7.8 % | -3.3 % / +9.0 % |
| SVD et rang | -2.5 % / -14.5 % | -3.7 % / +1.5 % |
| Simulation à horizon variable | +3.2 % / +0.1 % | -1.0 % / +1.6 % |
| Produit à trois bandes variables | -19.5 % / -1.9 % | -9.7 % / +3.6 % |
| Diffusion périodique | -2.5 % / +23.2 % | -0.1 % / -6.1 % |

Après l’arrêt du premier passage local, le rejeu hors du bac à sable a validé 6 861 539 valeurs par moteur entre les deux éditions, avec un écart absolu maximal nul. La charge du PC et le changement de contexte d’exécution empêchent de déduire une correction du démarrage natif. La première série interrompue est exclue des ratios.

## Démarrage et mémoire

Médianes des trois campagnes hébergées. Sur le poste local, une campagne complète a été conservée, la charge globale du processeur a atteint 100 % à deux relevés espacés de 53 secondes. Les trois séries directes sont distinctes. Le démarrage regroupe la création du worker et le premier scalaire. La mémoire est le RSS de Node après cinq grands produits dans un processus neuf. Il s’agit d’un relevé ponctuel qui exclut le processus Rust séparé, donc comparer les versions pour un même moteur.

| Hôtes GitHub | Démarrage médian (ms) | Démarrage P95 (ms) | RSS après calcul (Mio) |
|---|---:|---:|---:|
| WebAssembly | 44.68 → 46.15 | 46.94 → 50.24 | 78.34 → 78.55 |
| Natif | 42.82 → 42.29 | 45.02 → 43.78 | 59.91 → 59.84 |

| Poste local | Démarrage médian (ms) | Démarrage P95 (ms) | RSS après calcul (Mio) |
|---|---:|---:|---:|
| WebAssembly | 155.92 → 158.75 | 318.15 → 308.51 | 90.30 → 90.59 |
| Natif | 233.07 → 243.72 | 463.43 → 643.85 | 70.93 → 70.96 |

## Données

- [Mesures directes, 21 séries](benchmark-054-native.json), dont les deux cas indépendants de diffusion et d’oscillateur pour les cibles natives.
- [Workers Windows GitHub](benchmark-054-hosted.json) et [une campagne locale sous charge](benchmark-054-local.json). La campagne locale alimente le graphique détaillé. Les valeurs extrêmes sont conservées.
- [MATLAB R2025b Update 7 sur Linux x64](benchmark-0.54.0.json). Les 16 scénarios sont distincts des tests de régression. L’avance sur ces cas ne prédit pas la vitesse d’un projet complet.
