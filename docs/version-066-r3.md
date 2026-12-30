# MATLAB Free 0.66.0 R3 · livraison locale du 30 décembre 2026

> Actualisation du 30 décembre 2026 · La [publication de la R3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52712409542) a été autorisée après cette livraison. Les six paquets publics ont été téléchargés et leurs empreintes sont identiques au tableau de cette page. Le [correctif 0.66.1](version-0661.md) reste hors Marketplace.

[Temps et latences](performances-066-r3.md) · [Rapport interactif](performances-066-r3.html) · [Moteurs et séries](benchmark-066-r3.json) · [Historique R2](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-066.md)

Aucune publication Marketplace. La R3 partage le numéro 0.66.0 de la R2. Pour identifier la révision installée, comparer le SHA-256 du VSIX sélectionné au tableau ci-dessous. Dans VS Code, installer un seul VSIX adapté à la machine. Un profil de test séparé permet de conserver la R2.

## Ce qui change

- **Produits réels.** Le recalcul ciblé évite de refaire une bande entière quand une à quatre lignes changent. La matrice de droite doit rester inchangée et les dimensions, traces et capacités SIMD doivent être admissibles. Les cas non couverts utilisent le calcul général.
- **FFT.** Les plans alternés d’un fil réutilisent l’espace auxiliaire et les voies de regroupement. La mutation de la sortie passe une seule fois par le mécanisme de détachement. Les longueurs, les directions et les axes non contigus restent contrôlés.
- **Session et données.** La trace de modification garde une identité indépendante des coefficients. Deux tampons de réponse recyclent les métadonnées et les matrices binaires. Le banc local de développement sur Windows vérifie 320 trames identiques et distingue le coût de la commande de celui de la lecture.
- **Figures.** Le tri des faces respecte les égalités, la géométrie temporaire est réutilisée et la mise à jour des contrôles est regroupée pour les caméras liées. Une nouvelle sonde mesure les rotations dans la vue installée. Les chronométrages R2 de sortie de texte ont été réattribués au bon parcours.
- [Architecture et points de vigilance](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/architecture-066.md) · [Comparaison des sources](https://github.com/MariusYvard/matlab-free-vscode/compare/00662fed17c01abf829f7f07ab6535d1750cf586...d39ad432be3ac46dede6d3efc2bface13b6a3666).

## Bilan comparatif

Le recalcul du produit 256³ avec une seule ligne modifiée réduit le P95 sur les six éditions, de 23,5 % à 53,2 %. Sur Apple M1 virtualisé, les écarts appariés atteignent −33,2 % au P50, −30,0 % au P95 et −28,1 % au P99. Le P95 baisse aussi de 11,5 % pour trois lignes modifiées et de 2,7 % pour le 384 × 64 × 32 sur 20 000 appels. Sur ce dernier cas, la série de 5 000 appels conserve un P99 à +6,8 %.

Sur les 108 séries suivies, 83 P95 baissent, 3 sont stables et 22 augmentent. Le worker Windows qui reconstruit deux matrices 128 × 128 avant les écritures reste à +5,8 % au P95. Le gain obtenu avec les opérandes conservés en session ne s’applique donc pas à tous les scripts.

Sur 20 000 appels, 17 des 18 P95 FFT baissent, parfois de moins de 0,1 %. L’exception est la FFT complexe de 997 points en WebAssembly (+0,6 %). Sur Apple Silicon, la FFT complexe de 4 096 points est proche de l’équilibre sur la série longue (−0,06 % au P95, +0,03 % au P99). Sur 5 000 appels, son P95 monte de 5,2 % et son P99 de 16,9 %. Quatre paires sur cinq y sont défavorables au P95. Les variations individuelles du P95 sont +57,1 %, +5,2 %, −5,2 %, +1,5 % et +7,5 %. Le changement de position du scénario ne suffit pas à expliquer ces écarts. La réduction des allocations ne garantit pas une réduction de toutes les latences.

Dans VS Code sur Windows, le délai jusqu’au premier rappel d’animation pour les rotations liées baisse au P95 de 5,0 % en natif et de 2,0 % en portable. En Chromium isolé, les variations respectives sont −1,9 % et −2,5 %. Pour la sortie texte native, le P95 baisse de 4,7 % mais le P99 monte de 2,9 %. La médiane des trois maxima passe de 84,5 à 338,7 ms. Le plus grand pic observé sur ce parcours atteint 360,1 ms en R2 et 352,2 ms en R3. La charge CPU médiane des profils natifs de commande se situe entre 75,9 % et 96,9 %. Ces résultats ne permettent pas d’attribuer les pics à un unique composant.

| Cible | 32³ | 3 lignes | 256³ | 384 × 64 × 32 | 512 × 64 × 32 | 997 C | 1 025 R | 4 096 C | Worker FFT |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | -10,6 % | -17,3 % | -53,2 % | -5,4 % | -5,1 % | +0,6 % | -0,0 % | -1,8 % | +1,6 % |
| win32-x64 | -5,6 % | -4,6 % | -44,3 % | -6,6 % | -1,7 % | -0,9 % | -1,4 % | -2,7 % | +0,0 % |
| linux-x64 | -2,7 % | -1,3 % | -33,9 % | -4,5 % | -2,7 % | -1,0 % | -0,1 % | -4,1 % | -3,5 % |
| linux-arm64 | -1,1 % | -0,5 % | -28,1 % | -7,5 % | +0,5 % | -1,0 % | -1,2 % | -1,5 % | -1,0 % |
| darwin-x64 | -5,0 % | -6,7 % | -23,5 % | -2,6 % | -3,4 % | -1,4 % | -1,3 % | -3,7 % | -0,0 % |
| darwin-arm64 | -5,7 % | -11,5 % | -30,0 % | -2,7 % | -1,5 % | -0,7 % | -1,0 % | -0,1 % | -1,3 % |

Les écarts sont des médianes de variations appariées du P95. Le [rapport détaillé](performances-066-r3.md) conserve les variations défavorables, les maxima et les conditions de mesure.

## Provenance

Sources du moteur [71ed8a30](https://github.com/MariusYvard/matlab-free-vscode/commit/71ed8a30a7e46c353b81267025a2b7bca5551644), compilation et campagnes [d39ad432](https://github.com/MariusYvard/matlab-free-vscode/commit/d39ad432be3ac46dede6d3efc2bface13b6a3666), [build des six VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52556460662), [références MATLAB et Simulink](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52547219884). Campagnes [52569010818](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52569010818) · [52569018419](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52569018419) · [52569025791](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52569025791) · [52569033247](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52569033247) · [52569040865](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52569040865).

Tous les paquets proviennent de la compilation native. Le worker Apple Silicon a été construit sur ARM64. Les modifications de la CI entre les deux révisions sont limitées à deux workflows et ne changent pas les calculs.

Un [build de secours](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52550201234) a également produit le binaire ARM64 sur Intel. Les contrôles statiques ont réussi mais la [comparaison binaire](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52556712218/job/162636408495) avec R2 s’est arrêtée dès la FFT réelle de 315 points au premier tour. Cette assertion ne quantifie ni l’amplitude ni l’origine de l’écart. Le paquet croisé est écarté. Les autres travaux de ce lot (25 couples vérifiés, cinq éditions) et les contrôles locaux complémentaires sont conservés séparément dans compilation-croisee.zip. Les demandes ARM64 encore en attente pour ce lot ont été arrêtées.

| Cible | Nom | SHA-256 |
| --- | ---: | ---: |
| wasm | matlab-free-vscode-0.66.0.vsix | ee9b7565eb848c68bc9650445fdbdda7320525f52324ad0808177b5ee1c2cca0 |
| win32-x64 | matlab-free-vscode-win32-x64-0.66.0.vsix | a39522667381526b320776fe86d838cbda4eac2cca96ce44d2db4835de16850c |
| linux-x64 | matlab-free-vscode-linux-x64-0.66.0.vsix | 3c9b75b178cd96cce6c39a043a3644a599ccaac180fd49cc230155c83266999d |
| linux-arm64 | matlab-free-vscode-linux-arm64-0.66.0.vsix | 5cf9e2673b60927e12f2e4fd5071d519f9817fc18c396236267c6b21aee164a2 |
| darwin-x64 | matlab-free-vscode-darwin-x64-0.66.0.vsix | 6d4b8e53cd4256d1410371e0b365af16ea41673cc714caacc6c1eb307a7e531a |
| darwin-arm64 | matlab-free-vscode-darwin-arm64-0.66.0.vsix | 5bb439898c68f5a5f6aac73e550ac74ab7ff017e3ba55a93dadfc5442aae597f |

## Contrôles et limites

- **Rust et extension.** La suite locale a compté 568 tests réussis, deux ignorés et aucun échec. La bibliothèque a été rejouée après le dernier changement SIMD. La CI du build confirme 568 tests Rust, cinq suites natives de 225 tests Node et 222 tests portables avec trois exclusions. Le formatage et Clippy passent également. Les VSIX extraits sous Node 26.15.1 passent 225 tests Windows natifs et 222 portables, avec trois exclusions natives en portable.
- **VS Code Windows.** 25 installations isolées, moteur demandé et empreintes des fichiers vérifiés. Douze profils de commandes, douze de rotations et un parcours Scope supplémentaire. Le navigateur hors ligne contrôle 102 images R2/R3 strictement identiques, soit 123 914 880 octets de pixels. Quatre démonstrations et des captures figurent dans la livraison. Ni le matériel graphique des autres plateformes ni la restitution NVDA ne sont qualifiés.
- **Calcul.** 412 sorties historiques sur 412, 95 978 éléments par mode dans la campagne de référence. Les VSIX locaux ont été comparés en portable, natif Windows et sélection automatique sur 97 sorties scientifiques de la 0.66 (827 valeurs), 72 sorties toolbox et 60 sorties library de la 0.65. Les tests de compatibilité vérifient les dimensions, types et valeurs aux tolérances du banc.
- **Couverture.** 389 réponses positives aux sondes simples. Sur 13 827 expressions du balayage, 7 683 s’exécutent et 7 399 correspondent à MATLAB, soit 7 329 couples nom-variante sur 240 noms et 6 486 formes regroupées. Le classement reste inchangé face à R2. Les refus communs ne comptent pas comme accords. 3 608 cas non pris en charge, 2 536 refus communs, 175 acceptations supplémentaires, 82 écarts de dimensions et 27 de type subsistent. Les catalogues de projets et de blocs de la R2 sont fournis comme archives. Aucune parité générale ne découle de cet échantillon.
- **Modèles.** Rejeu des références SLX en portable, Windows natif et automatique. Le modèle vectoriel retrouve 363 valeurs exactes, temps compris. Le réseau thermique fournit 35 035 valeurs comparées et 11 000 valeurs énergétiques dérivées, avec un résidu maximal de 3,998155 × 10⁻⁸ J. Ces deux cas ne couvrent pas les bibliothèques physiques générales.
- **Reproduction.** Le dossier Verification contient les campagnes, les relevés bruts, les profils VS Code, les références scientifiques, les empreintes des paquets, les scripts de contrôle et le diagnostic d’ordre de la FFT. Les comparaisons R2/R3 portent sur les mêmes machines au sein de chaque paire. Les archives de la [0.65](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/performances-065.md) et de la [R2](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/performances-066.md) restent séparées.
