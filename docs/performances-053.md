# Mesures 0.53.0 contre 0.52.0

[Rapport interactif hors ligne](performances-053.html) · [Résultats MATLAB](performances.md) · [Contrôles scientifiques](controle-053.md)

## Ce qui progresse et ce qui reste à corriger

- Les produits avec une seule ligne variable prennent moins de temps dans les 15 comparaisons natives, tant pour la médiane que pour le P95. Trois bandes changées donnent 13 médianes et 12 P95 en baisse sur 15. Sous Windows natif par tubes, les trois variations de médiane sont +15,5 %, −2,6 % et +8,9 %. La régression ne se reproduit pas avec le worker Windows ni sur toutes les tailles de matrice. Voir les [dix scénarios supplémentaires](controle-053.md#essais-complémentaires-sur-windows-natif).
- Pour la FFT complexe 997, seules 9 médianes et 6 P95 diminuent sur les 15 comparaisons natives. La durée médiane augmente de 1,4 % sur Apple Silicon. Les deux workers Windows hébergés progressent en médiane sur cette FFT. Le changement de stratégie de copie ne suffit pas à rétablir les performances partout.
- Les workers Windows hébergés améliorent la médiane de 17 scénarios chauds sur 20 en natif et de 11 sur 20 en portable. Les comptes P95 sont respectivement de 13 et 9. Attention à la simulation portable (+27,3 % en P95), aux produits vectoriels et à la SVD fixe. La mesure du worker englobe les communications et ne permet pas de désigner une cause unique.
- Le passage d’une version à l’autre ne présente aucun écart sur les sorties des six campagnes des workers (6 751 595 valeurs par moteur et par campagne). Les vérifications contre MATLAB et les calculs directs sont documentés [séparément](version-053.md).

## Changements mesurés

Les six éditions utilisent le même code Rust. Pour le produit variable, la première mise à jour vérifie des coefficients réels finis. Les suivantes comparent leurs bits par groupes de huit, puis contrôlent les bandes modifiées. Au-delà des limites de taille, le moteur recalcule le produit complet. Pour les FFT impaires de 257 à 32 768 points sur un vecteur partagé, la transformation peut lire directement l’entrée immuable et réutiliser l’espace de travail du plan. La validation des grilles trigonométriques groupe les comparaisons. Les mesures comparent ces changements ensemble. Elles n’isolent pas le coût de chaque modification.

[Compilation 0.52](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50804642185) · [Compilation 0.53](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50812786164) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50814585839) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50814796559) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50815138055)

## Moteurs extraits

La première valeur de chaque cellule indique l’évolution de la médiane, la seconde celle du P95. Chaque évolution est la médiane des trois écarts relatifs mesurés sur des paires alternées. Un signe négatif signifie un temps plus court. Pour chaque version et scénario, 30 passages de chauffe puis 300 chronométrés par campagne. Le [banc natif](../test/perf/pipes051.py) inclut les tubes entre Python et Rust. Le banc portable appelle directement le moteur dans Node. Chaque paire partage la même machine. Les cibles natives GitHub et le Windows local sont présentés séparément. La charge du poste a atteint 96 à 100 % lors des contrôles préalables.

| Moteur | FFT 997 | Trois bandes | Une ligne | SVD variable | Solveur |
|---|---:|---:|---:|---:|---:|
| Windows local | -0.3 % / +0.4 % | -3.2 % / -5.3 % | -7.0 % / -4.3 % | -0.3 % / -0.9 % | -0.8 % / -0.1 % |
| darwin-arm64 | +1.4 % / +1.5 % | -11.3 % / -9.2 % | -11.3 % / -12.5 % | -0.1 % / -3.6 % | +1.0 % / -1.2 % |
| darwin-x64 | -0.5 % / +3.3 % | -12.7 % / -12.9 % | -14.8 % / -17.5 % | -1.2 % / +4.0 % | +0.6 % / +4.4 % |
| linux-arm64 | +0.2 % / -0.7 % | -10.6 % / -14.3 % | -11.1 % / -13.6 % | -1.0 % / -0.2 % | -5.4 % / -8.8 % |
| linux-x64 | -0.3 % / -0.3 % | -11.3 % / -8.2 % | -10.9 % / -9.1 % | +0.4 % / +0.9 % | +0.2 % / +2.7 % |
| win32-x64 | -1.0 % / +2.8 % | +8.9 % / +18.8 % | -7.0 % / -7.0 % | -0.3 % / -1.2 % | -0.3 % / -3.9 % |
| WebAssembly local | +0.1 % / -4.4 % | -7.4 % / +0.9 % | -6.5 % / -1.4 % | -0.2 % / -1.8 % | +0.9 % / -0.9 % |

## Workers sur trois hôtes Windows GitHub

Les CPU annoncés par les trois campagnes sont AMD EPYC 9V45 96-Core Processor, AMD EPYC 7763 64-Core Processor, Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Les machines sont virtuelles, leur charge de fond reste inconnue. Le [banc de bout en bout du worker](../test/perf/compare046.cjs) inclut l’ordonnancement, les échanges et le calcul, sans l’activation ni le rendu de VS Code. Trois séries de 31 passages après cinq chauffes, 11 démarrages à froid par version et par campagne. Les sorties sont comparées avant publication des temps. Le tableau utilise la même convention médiane / P95 que ci-dessus.

| Scénario | WebAssembly | Natif |
|---|---:|---:|
| Démarrage et premier scalaire | -1.0 % / -3.1 % | +0.2 % / +7.0 % |
| Scalaire à chaud | -2.7 % / -3.5 % | -0.5 % / +1.3 % |
| Boucle et condition | -2.0 % / +7.3 % | -0.8 % / -5.3 % |
| Produit 128 × 128 | -4.1 % / +5.5 % | -1.9 % / -4.6 % |
| Produit 256 × 256 | -3.1 % / -7.7 % | -0.4 % / -2.9 % |
| Puissance matricielle | +1.0 % / +17.0 % | -0.4 % / -2.4 % |
| FFT fixe | +0.6 % / -4.9 % | -0.2 % / -3.4 % |
| Filtrage | -3.3 % / -13.4 % | -4.7 % / -2.8 % |
| SVD fixe | +1.7 % / +23.8 % | -0.3 % / +5.3 % |
| Réponse indicielle | -0.3 % / +10.0 % | -1.3 % / +0.2 % |
| Boucle de rétroaction MDL | +1.6 % / +27.3 % | +0.5 % / +4.7 % |
| Produit variable | -8.2 % / -0.8 % | -7.3 % / -5.8 % |
| FFT à une fréquence variable | -1.1 % / +4.4 % | +1.6 % / -1.2 % |
| Système linéaire | +0.6 % / -7.5 % | -4.3 % / +3.5 % |
| Produits vectoriels | +5.8 % / +23.8 % | -1.2 % / -3.1 % |
| FFT à deux fréquences variables | -2.4 % / +3.6 % | -5.0 % / -7.7 % |
| FFT complexe 997 | -3.9 % / -4.9 % | -1.8 % / -2.4 % |
| SVD variable | +0.1 % / +0.8 % | -3.5 % / -1.4 % |
| SVD et rang | +0.1 % / -34.8 % | -2.1 % / +0.7 % |
| Produit à trois bandes variables | -9.1 % / -14.1 % | -6.7 % / -6.7 % |
| Diffusion périodique | +1.3 % / +0.6 % | +1.7 % / +0.2 % |

## Démarrage et mémoire

Médianes des trois campagnes. Le démarrage regroupe la création du worker et le premier scalaire. La mémoire est le RSS de Node après cinq grands produits dans un processus neuf. Il s’agit d’un relevé ponctuel qui exclut le processus Rust séparé, donc comparer les versions pour un même moteur.

| Hôtes GitHub | Démarrage médian (ms) | Démarrage P95 (ms) | RSS après calcul (Mio) |
|---|---:|---:|---:|
| WebAssembly | 53.24 → 52.71 | 61.90 → 59.75 | 78.16 → 78.24 |
| Natif | 52.23 → 50.89 | 58.48 → 54.59 | 59.99 → 59.93 |

| Poste local | Démarrage médian (ms) | Démarrage P95 (ms) | RSS après calcul (Mio) |
|---|---:|---:|---:|
| WebAssembly | 42.96 → 43.02 | 46.24 → 44.52 | 98.64 → 98.76 |
| Natif | 66.45 → 67.90 | 70.71 → 71.49 | 80.22 → 80.12 |

## Données

- [Mesures directes, 21 séries](benchmark-053-native.json), dont les deux cas indépendants de diffusion et d’oscillateur pour les cibles natives.
- [Workers Windows GitHub](benchmark-053-hosted.json) et [trois campagnes locales](benchmark-053-local.json). La [première campagne locale](benchmark-053.json) alimente le graphique détaillé. Les valeurs extrêmes sont conservées.
- [MATLAB R2025b Update 7 sur Linux x64](benchmark-0.53.0.json). Les 16 scénarios sont distincts des tests de régression. L’avance sur ces cas ne prédit pas la vitesse d’un projet complet.
