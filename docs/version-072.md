# MATLAB Free 0.72.0 · Résultats de qualification

[Essayer le projet](moteur-072.md) · [Six éditions](six-072.md) · [Catalogue](couverture-072.md) · [Signatures](signatures-072.md) · [142 rubriques](produits-072.md) · [Performances](performances-072.md) · [Rapport interactif](performances-072.html) · [Version précédente](version-071.md)

**807 des 815 écarts traités satisfont désormais le contrôle initial.** Les trois grilles ont été rejouées sur MATLAB R2025b. La colonne des écarts inclut les acceptations indues. Les doubles refus ne valident pas le diagnostic. Le dénominateur de conformité est le nombre de sorties retenues par MATLAB.

| Jeu | Cas | Sorties MATLAB | Accords | Conformité | Doubles refus | Écarts |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Grille historique | 13 827 | 11 116 | 11 116 | 100,00 % | 2 711 | 0 |
| Extension de la 0.71 | 20 996 | 11 373 | 11 365 | 99,93 % | 9 623 | 8 |
| Découverte de la 0.72 | 12 322 | 11 188 | 11 181 | 99,94 % | 1 134 | 7 |

Les comparaisons portent sur les dimensions, le type, le caractère complexe et les deux composantes numériques avec les [tolérances inchangées](../test/parity/compare_sweep066.py). Une permutation des racines reste une différence. Les corrections, le détail des cas limites et les contrôles complémentaires figurent dans [Calcul](calcul-072.md). Le [détail des quinze écarts](residus-072.md) donne chaque expression et l’incidence sur les scripts. Les décomptes de ces grilles ne quantifient pas la compatibilité avec tout MATLAB.

## Évolution par objectif

| Objectif | Résultat et preuve | Limites |
|---|---|---|
| Calcul scientifique | [Classes entières, tableaux vides et statistiques](calcul-072.md), distinction entre dimensions vides et absence de canaux. Rang et pseudo-inverse tiennent compte de la précision. | Ordre des racines et arrondis aux grandes amplitudes. |
| Commandes courtes | [Plans et transport](runtime-072.md), comparaison du résumé sérialisé, réutilisation des affectations fermées et plans mêlant variables et constantes. | Les calculs ouverts dépendent du contenu courant et certains appels restent interprétés. |
| FFT et produits | [Admission et invalidation](architecture-072.md), contrôle des seules éditions admissibles, mise à jour d’une seule ligne à pas constant. [Ordre des FFT](fft-072.md) et [produits par bandes](bandes-072.md). | Mesures sensibles à la plateforme et aux latences extrêmes. |
| Affichage | [Parcours et mesures](interface-072.md), sélection au clavier et valeur efficace du rectangle inspecté. | Les temps internes de VS Code viennent de Windows. |
| Projets et sessions | [Capteur et enregistreur](objets-072.md) répartis dans trois fichiers de classe. Résolution de fonction, partage de références et reprise après interruption. [Projets tiers](projets-072.md). | Les scripts isolés ne prouvent pas le fonctionnement complet d’un dépôt. |
| Simulink | [Cadence héritée, retard, détecteur et zone morte en rétroaction](simulation-072.md). | Pas de garantie pour des décalages arbitraires ou des événements continus. |
| Simscape | [Contrainte de température, courants et bilan énergétique](simulation-072.md) avec deux sources et une masse. | Réduction de contraintes d’un sous-ensemble électrothermique. Pas de résolution générale des DAE. |

## Vers la parité complète

Sur 18 427 noms simples inventoriés, 512 ont au moins un indice de reconnaissance, 420 une preuve d’exécution et 268 une preuve d’accord. Sur les trois grilles, 2 753 signatures typées ont au moins une valeur conforme parmi 3 941 signatures sondées. Les [niveaux de qualification](signatures-072.md) gardent séparées présence, exécution et conformité. Le nombre de fonctions complètement implémentées reste inconnu. Aucun pourcentage global par toolbox ou par produit de simulation n’est déduit de ces échantillons.

## Durées mesurées

Une diminution de durée est favorable. Chaque cellule donne les nombres de baisses / égalités / hausses de la variation relative médiane sur cinq passages appariés par rapport à la 0.71.0. Les maxima sont descriptifs.

| Édition | P50 | P90 | P95 | P99 | P99,9 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| darwin-arm64 | 15 / 3 / 0 | 14 / 2 / 2 | 16 / 1 / 1 | 9 / 0 / 9 | 7 / 0 / 11 | 11 / 0 / 7 |
| darwin-x64 | 16 / 1 / 1 | 17 / 0 / 1 | 16 / 0 / 2 | 16 / 0 / 2 | 12 / 0 / 6 | 8 / 0 / 10 |
| linux-arm64 | 15 / 3 / 0 | 15 / 3 / 0 | 15 / 1 / 2 | 12 / 0 / 6 | 9 / 0 / 9 | 13 / 0 / 5 |
| linux-x64 | 15 / 1 / 2 | 16 / 1 / 1 | 15 / 1 / 2 | 13 / 0 / 5 | 12 / 0 / 6 | 13 / 0 / 5 |
| wasm | 15 / 3 / 0 | 16 / 0 / 2 | 15 / 1 / 2 | 16 / 0 / 2 | 13 / 0 / 5 | 11 / 0 / 7 |
| win32-x64 | 15 / 3 / 0 | 16 / 2 / 0 | 16 / 1 / 1 | 13 / 0 / 5 | 11 / 0 / 7 | 10 / 0 / 8 |
| Ensemble | 91 / 14 / 3 | 94 / 8 / 6 | 93 / 5 / 10 | 79 / 0 / 29 | 64 / 0 / 44 | 66 / 0 / 42 |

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

Les [données complètes](benchmark-072.json) conservent les CPU, séquences et empreintes. Le [rapport de performance](performances-072.md) compare également la session Rust, le trajet des workers et les commandes de VS Code. Voir les [22 postes de coût](segments-072.md), les [hausses par scénario](regressions-072.md), [l’évolution depuis la 0.55](historique-072.md) et la [comparaison avec shinyypig et les autres solutions](comparatif-072.md).

### Expressions face à MATLAB

Les chiffres ci-dessous comptent les expressions dont la médiane des **21 dernières mesures sur 31** est plus faible, égale ou plus élevée que celle de MATLAB dans le même passage. Seuls les résultats conformes sur les trois moteurs et les deux passages sont retenus. Les appels dynamiques de MATLAB incluent eval. Les cinq séries longues avec appels directs constituent une autre expérience.

| Passage | Édition | Plus rapide | Égalité | Plus lente |
| --- | ---: | ---: | ---: | ---: |
| 1 | native | 91 | 0 | 11 020 |
| 1 | wasm | 622 | 0 | 10 489 |
| 2 | native | 572 | 0 | 10 539 |
| 2 | wasm | 3 643 | 0 | 7 468 |

Au deuxième passage, MATLAB varie sur cinq appels à detrend en simple précision réelle ou complexe (identifiants 4753, 5172, 12714, 13133 et 13552). Les cinq lignes restent dans les archives brutes et sont exclues des décomptes croisés. [Ratios par fonction](ratios-072.md) et [données brutes](benchmark-expressions-072.json.gz). Les fenêtres de 31 et 21 appels sont toutes les deux disponibles.

## Qualification des paquets et du banc de mesure

Le [rejeu des six éditions](six-072.md) et la [vérification de la SVD](svd-072.md) utilisent les paquets du candidat e171eed7. Le banc de mesure corrigé conserve les différences de résultat entre versions. Celles-ci empêchent de déclarer une identité binaire générale.

## Vérifications et révisions

- Rust sur Linux x64, 761 réussites et 2 tests ignorés. Node, windows 254 réussites et 0 ignorés, Native linux-arm64 254 réussites et 0 ignorés, Native darwin-arm64 254 réussites et 0 ignorés, Native darwin-x64 254 réussites et 0 ignorés, checks / build 251 réussites et 3 ignorés, checks / build 254 réussites et 0 ignorés.
- Références, [52957273028](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273028) dont 412 sorties et 95 978 éléments par voie de contrôle, avec fichier source de chaque simulation. Les paquets reconstruits pour le contrôle numérique sont distingués des six VSIX du build ci-dessous.
- Les cinq comparaisons [52960599723](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960599723), [52960610156](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960610156), [52960618258](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960618258), [52960625323](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960625323), [52960631668](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960631668) portent sur les mêmes paquets. Les essais FFT [52959397822](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52959397822) et [52959405525](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52959405525) isolent les effets d’ordre. Les mesures MATLAB utilisent [52959415772](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52959415772), [52959419911](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52959419911) et [52959410893](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52959410893).

| Révision | Changement | Construction | Références |
|---|---|---|
| [1a1a13af](https://github.com/MariusYvard/matlab-free-vscode/commit/1a1a13af8850f1dd63f0263129a84db68a881bf0) | Première série. Deux anciennes assertions ne correspondent plus aux contrats de la SVD et de la jonction thermique. La grille de découverte fait apparaître 42 écarts. | [52954538945](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52954538945) | [52954538902](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52954538902) |
| [4ba4f61d](https://github.com/MariusYvard/matlab-free-vscode/commit/4ba4f61dce7a557dd48e7b40ef1d00c734061f1c) | SVD non finie et distinction des températures contraintes et courts-circuits. Révision intermédiaire. | [52955798030](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52955798030) | [52955797991](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52955797991) |
| [e171eed7](https://github.com/MariusYvard/matlab-free-vscode/commit/e171eed7f35ae8adb402ba71689fa1a278fc2f36) | Candidat livré. Seuils spectraux, rangs et dimensions vides, déflation des racines nulles et contrôles supplémentaires. | [52957273087](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273087) | [52957273028](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273028) |

Le [contrôle numérique des six paquets](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52960122262) utilise le [programme de rejeu](https://github.com/MariusYvard/matlab-free-vscode/commit/0c32a74023eefb532a0cdcc47ca91475472f9c48). Les [cinq campagnes finales](performances-072.md) utilisent le [contrôle croisé de la SVD](https://github.com/MariusYvard/matlab-free-vscode/commit/4a1c4fa345e20e4aa85793eec3cd888db854e8b3). Ces deux révisions modifient uniquement les outils de vérification par rapport aux paquets.

## Six paquets hors Marketplace

Dans la livraison, le nom du fichier identifie l’édition. Le [workflow de construction](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273087) fournit les artefacts d’origine pendant leur durée de rétention. Aucune publication Marketplace et aucun tag. Vérifier les empreintes avec SHA256SUMS.txt.

| Édition | Fichier | Mio | SHA-256 |
| --- | ---: | ---: | ---: |
| darwin-arm64 | matlab-free-vscode-darwin-arm64-0.72.0.vsix | 5,31 | b5c81559ef5c22b256acd11241fc679caaaa1a78fdc15c9a29682e1d7c75e97c |
| darwin-x64 | matlab-free-vscode-darwin-x64-0.72.0.vsix | 5,77 | 6079840aef374fe65f0108021e6ecb7a197c517db218b903bb72cf3e9022fd2d |
| linux-arm64 | matlab-free-vscode-linux-arm64-0.72.0.vsix | 5,52 | 89aad682b7410b8a4e2dbdc4ae942d9e6e359843abc2d626af3b581057989752 |
| linux-x64 | matlab-free-vscode-linux-x64-0.72.0.vsix | 5,52 | 0e646f35a0bf83e8ddb39db4ad3758079058cf6b5a5af0cc84f8ad2fd336df1e |
| wasm | matlab-free-vscode-0.72.0.vsix | 2,33 | 00357b8bf5d517b06157e1110699c8ca85a03a63ea77a6c28111c69d7015a44e |
| win32-x64 | matlab-free-vscode-win32-x64-0.72.0.vsix | 5,59 | 75f43adedd0279df1e15a4280462582fe03dcbf1a0bd41f96df5763db246ea53 |

## Six priorités proposées pour la 0.73

1. Isoler les sept permutations de racines, les sept différences de signal à grande amplitude et le cas de conditionnement singulier. Vérifier plusieurs tailles, précisions et ordres sur de nouvelles entrées avant tout changement d’algorithme.
2. Mesurer sous faible charge le temps d’entrée et de retour des commandes de VS Code. Réduire les copies et échanges de petites réponses dans les deux sens, y compris pour les affectations dépendantes.
3. Rejouer les produits 32 × 32 et 256 × 256, les éditions de plusieurs lignes et les longues FFT macOS ARM64 avec traces d’ordonnancement. Prioriser les pointes répétées et confronter le calcul isolé à l’affichage.
4. Qualifier des dépôts de bout en bout avec dépendances, héritage réparti entre paquets, évolution des classes et reprise depuis un instantané antérieur. Suivre les huit appels de fonctions tiers en échec.
5. Pour Simulink, étendre les cadences à déphasage non nul et la localisation temporelle des événements continus. Comparer les instants de commutation au solveur de référence.
6. Pour Simscape, généraliser le traitement des contraintes couplées à une topologie variable et à des domaines mécaniques. Contrôler l’initialisation, les résidus et la conservation d’énergie avec des modèles de référence indépendants.
