# MATLAB Free 0.61.0 · Vérification et performances

[Rapport interactif à télécharger](performances-061.html) · [Données](benchmark-061.json) · [Guide](version-061.md) · [Audit](architecture-061.md) · [Comparatif](comparatif-061.md)

La [version fonctionnelle](https://github.com/MariusYvard/matlab-free-vscode/commit/db1f707248ba2ffa54b8e992eb6ed715412770e5) part de la [0.60.0](https://github.com/MariusYvard/matlab-free-vscode/commit/34771e92d00cff9e2cdf67e5f5deaa036d1bc3cd). Le [premier lot](https://github.com/MariusYvard/matlab-free-vscode/commit/a14a630) introduit les objets, les calculs, les modèles et les vues. Une [correction](https://github.com/MariusYvard/matlab-free-vscode/commit/b0ca03b) restaure la priorité de la fonction voisine dans les projets. Le [réglage de la sortie](https://github.com/MariusYvard/matlab-free-vscode/commit/bde1fac) accélère les premiers lots. La [modification des workflows](https://github.com/MariusYvard/matlab-free-vscode/commit/db1f707) ajoute une compilation de secours pour Apple Silicon sur Mac Intel et un essai du paquet sur ARM avant les mesures. La livraison est limitée aux VSIX.

[Paquets](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51320476380) · [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51320476079) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51323135101) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51323149780) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51323163590)

## Bilan comparé

Les chiffres donnent le nombre de scénarios plus rapides. Chaque paire partage une machine, chaque cible effectue trois campagnes indépendantes. Pour chaque cas et quantile, on retient la médiane des trois écarts relatifs de la 0.61 face à la 0.60. Une baisse est favorable. Un faible écart peut varier d’un passage à l’autre.

- Workers sur six éditions, dans l’ordre P50, P95 et P99 — **16/36 · 23/36 · 21/36**.
- Matrices et transformées en accès direct, dans le même ordre — **130/360 · 166/360 · 180/360**.
- Le [rapport brut](benchmark-061.json) contient 4283 séries comparées, soit 4214104 observations, étapes et compteurs compris. Un même appel peut contribuer à plusieurs colonnes.

| Édition | Worker P50 | P95 | P99 | Profil P95 | Direct P50 | P95 | FFT P95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | 3/6 | 5/6 | 4/6 | 6/6 | 16/60 | 28/60 | 9/16 |
| Windows x64 | 2/6 | 3/6 | 3/6 | 5/6 | 21/60 | 25/60 | 12/16 |
| Linux x64 | 3/6 | 4/6 | 4/6 | 5/6 | 25/60 | 33/60 | 8/16 |
| Linux ARM64 | 3/6 | 4/6 | 4/6 | 5/6 | 14/60 | 22/60 | 4/16 |
| macOS Intel | 3/6 | 4/6 | 2/6 | 5/6 | 31/60 | 31/60 | 6/16 |
| macOS Apple Silicon | 2/6 | 3/6 | 4/6 | 6/6 | 23/60 | 27/60 | 5/16 |

Les six cas worker regroupent trois expressions fixes susceptibles de réutiliser un résultat et trois entrées variables. Les profils forcent une nouvelle source. Chaque campagne comprend 1 000 mesures chaudes par cas et version, 300 pour le profil détaillé. Les 60 cas directs utilisent chacun 120 mesures par version et par campagne. Le worker natif et la liaison directe au processus Rust comprennent les communications nécessaires. Seule la durée instrumentée dans Rust en isole le calcul.

### Évolution des P95 face à la 0.60

| Édition | 3 lignes | 3 colonnes | FFT 997 | A et B | Axe 2 | FFT complexe 4 096 | Simulation variable |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD | −1,6 % | −3,5 % | −2,1 % | +0,7 % | +0,1 % | −1,1 % | +0,2 % |
| Windows x64 | +2,5 % | −1,5 % | −4,6 % | +1,6 % | +0,6 % | −52,2 % | +1,6 % |
| Linux x64 | −1,6 % | −2,0 % | −4,7 % | +4,3 % | +4,1 % | +143,7 % | — |
| Linux ARM64 | −2,8 % | −6,2 % | −1,5 % | +0,9 % | +0,5 % | +77,4 % | — |
| macOS Intel | +0,1 % | −2,3 % | −1,7 % | +3,1 % | −4,4 % | −22,0 % | — |
| macOS Apple Silicon | −5,4 % | −5,4 % | +2,2 % | +5,4 % | −6,1 % | +37,2 % | — |

## Interprétation et limites

Sur 36 comparaisons de workers, 23 P95 baissent et seulement 16 médianes baissent. Les P95 du produit à trois colonnes modifiées diminuent pour les six éditions. Le produit à trois lignes gagne sur quatre éditions, mais perd 2,5 % sous Windows x64 et 0,1 % sur Mac Intel. La FFT de 997 points s’améliore sur cinq cibles en P95 et perd 2,2 % sur Apple Silicon. Le profil instrumenté à source modifiée donne 32 P95 en baisse sur 36. La sonde change le coût des appels, ses résultats sont donc séparés des mesures usuelles.

Sur le banc direct, le P95 de l’édition simultanée des deux opérandes augmente sur les six éditions, de 0,7 à 5,4 %. Les nouvelles règles de copie par blocs ne suffisent pas à accélérer ce chemin incrémental. Sur Linux ARM64, le produit 384 × 64 × 32 ralentit en P95 dans les trois campagnes. Le cas 64 × 64 × 64 présente des variations de signes opposés. Sa hausse de 120,6 % est la médiane des écarts appariés, alors que le rapport des deux P95 médians baisse.

La FFT complexe de 4 096 points montre le plus fort écart de P95 sous Linux x64, de 61,86 à 150,8 µs, soit +143,7 % en variation appariée. Le P50 apparié baisse de 0,6 %. Dans les 1 000 mesures instrumentées sur cette cible, le P95 Rust augmente de 3,5 %, l’aller-retour de 3,1 % et la lecture du tableau diminue de 6,5 %. Le test court inclut les communications côté client et la commande d’affectation. Le profil long et la contre-épreuve ci-dessous invitent à séparer les ralentissements de calcul et les pauses du client avant de modifier le noyau FFT. Les deux tests utilisent des enveloppes et des répétitions différentes.

### Cas vérifiés et régressions restantes

Les [écritures par blocs](calcul-061.md) utilisent les plages contiguës, détachent un tampon partagé à la première écriture et lisent les sources avant mutation. La copie avec chevauchement gagne 56,2 % en P95 portable et 42,3 % en natif Windows. Les écritures par pages gagnent respectivement 59,4 % et 56,2 %. Le recentrage d’un cube partagé rassemble directement les données au lieu de déplacer la totalité des pages axe après axe. Son P95 baisse de 29,1 % et 30,1 %. Ces séries ne chronomètrent pas une multiplication dense générale.

La recherche d’une fonction pouvait sélectionner un homonyme hors du dossier du script. Le projet de test a révélé cette régression. La résolution vérifie désormais la fonction voisine en priorité. Les scénarios de reprise, d’import sélectif MAT et de refus de collision ont aussi été rejoués.

Les deux premiers regroupements de sortie passent à 8 ms, puis le flux soutenu revient à 24 ms. Dans VS Code, le P95 jusqu’au dernier caractère baisse de 3,4 % en natif et augmente de 2,2 % en portable. Les maxima diminuent de 339 à 63 ms et de 335 à 67 ms respectivement. La durée de retour de la dernière commande native augmente de 32,5 % en P95 apparié. Le maximum de la commande native fixe sans affichage monte à 67,1 ms. Les séries incluent l’ordonnancement de VS Code et la charge du poste. Les tests de parité et de rendu ont également utilisé ce poste pendant une partie des mesures.

Dans Chromium, la trajectoire 3D après deux rafraîchissements passe en P95 de 42,25 à 49,95 ms sur les fichiers du paquet Windows et de 41,95 à 44,35 ms sur les fichiers portables. Le navigateur mesure ici le traitement et l’affichage après réception des données. Les séries de 31 mesures rendent les P99 particulièrement sensibles à une seule image tardive. Aucun de ces chronométrages n’isole l’effet d’une option d’interface, du pilote ou du moteur Rust.

### Contre-épreuve sur la FFT complexe de 4 096 points

La série principale de 120 mesures présente des pointes périodiques. Dans les campagnes Linux x64 2 et 3, six des plus fortes pointes de la version 0.61 reviennent aux indices 6, 18, 30, 54, 66 et 102, en numérotant à partir de zéro. Dans les campagnes Windows 1 et 3, les huit plus longues durées de la 0.60 se situent toutes à un indice congru à 9 modulo 12. Après chaque commande, le [banc direct](../test/perf/kernels056.cjs) lit toute la matrice en dehors du chronomètre. Les allocations et les récupérations mémoire de Node peuvent cependant perturber la commande suivante.

Sur le poste Windows, le script `fft-gc.cjs` fourni avec les mesures reprend le même test et observe les événements GC de Node. Neuf paires de 1 200 calculs alternés ont produit la même empreinte du résultat complet. Chaque essai commence par cinq échauffements. Le dernier mode inverse la phase de l’alternance tous les douze tours. Les deux tableaux incluent tous les temps, y compris les pauses. Une intersection temporelle indique un chevauchement, sans imputer la durée entière de l’appel au ramasse-miettes.

| Commande de départ avant échauffement | Appels recouvrant un GC 0.60 sur 3 600 | 0.61 sur 3 600 |
|---|---:|---:|
| 0.60 | 498 | 6 |
| 0.61 | 4 | 500 |
| Phase alternée tous les douze tours | 254 | 251 |

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · Ordre initial | 77,45 → 72,95 | 265,5 → 128,7 | −51,2 % | 340,9 → 213 | 787,9 → 591,3 |
| Windows x64 · Ordre inversé | 71,3 → 76,55 | 130,8 → 272,2 | +106,0 % | 214,1 → 336,2 | 463,1 → 599,9 |
| Windows x64 · Inversion tous les 12 tours | 70,6 → 69,5 | 235,9 → 231,3 | −2,0 % | 317 → 311,2 | 516,1 → 533,1 |

Le changement d’ordre inverse le classement P95 sur les mêmes exécutables. Cette contre-épreuve confirme un biais de mesure sur ce poste avec Node 24.22.2. Les séries GitHub restent intégrales. Le profil de récupération mémoire des machines distantes reste à mesurer.

### Les dix écarts les moins favorables par famille

Les temps du premier tableau sont en microsecondes, ceux du second en millisecondes. La dernière colonne compte les passages dont le P95 a augmenté. Le rapport permet de retrouver les autres cas et les séries individuelles. Les temps affichés sont les médianes de chaque quantile par version. Leur rapport peut différer de la médiane des trois variations appariées.

| Cible | Cas | P95 A → B | Écart | Passages en hausse |
|---|---:|---:|---:|---:|
| Linux x64 | SVD fixe | 46,05 → 53 | 3,922 % | 2/3 |
| Windows x64 | Puissance matricielle | 36 → 38 | 3,846 % | 3/3 |
| macOS Intel | Produit 256 × 256 | 286 → 289 | 3,817 % | 3/3 |
| macOS Apple Silicon | Produit 256 × 256 | 114 → 106 | 2,692 % | 2/3 |
| Windows x64 | Produit à trois bandes variables | 318 → 326 | 2,515 % | 3/3 |
| macOS Apple Silicon | SVD fixe | 85,05 → 91 | 2,439 % | 2/3 |
| macOS Apple Silicon | FFT complexe 997 | 574 → 569 | 2,157 % | 2/3 |
| WebAssembly SIMD | SVD fixe | 48 → 46 | 1,937 % | 2/3 |
| Windows x64 | SVD fixe | 36 → 39,1 | 1,923 % | 2/3 |
| macOS Intel | Produit à trois bandes variables | 1357 → 1505 | 0,06522 % | 2/3 |

| Cible | Cas | P95 A → B | Écart | Passages en hausse |
|---|---:|---:|---:|---:|
| Linux x64 | fft-4096-complex | 0,06186 → 0,1508 | 143,7 % | 3/3 |
| Linux ARM64 | shape-64x64x64 | 0,0787 → 0,0716 | 120,6 % | 2/3 |
| Windows x64 | fft-4096-real | 0,05621 → 0,1184 | 90,03 % | 3/3 |
| Linux ARM64 | shape-384x64x32 | 0,04719 → 0,09043 | 78,8 % | 3/3 |
| Linux ARM64 | fft-4096-complex | 0,05454 → 0,1112 | 77,43 % | 3/3 |
| Windows x64 | shape-384x64x32 | 0,1087 → 0,1313 | 44,98 % | 2/3 |
| macOS Intel | fft-4096-real | 0,3191 → 0,4416 | 43,26 % | 3/3 |
| macOS Apple Silicon | fft-4096-complex | 0,2359 → 0,248 | 37,24 % | 2/3 |
| macOS Apple Silicon | fft-4096-real | 0,2545 → 0,4011 | 23,77 % | 2/3 |
| macOS Apple Silicon | fft-2048-complex | 0,1649 → 0,1417 | 23,12 % | 2/3 |

## Validation scientifique

Les [références MathWorks](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51320476079) proviennent de MATLAB R2025b avec Simulink, Simscape et les toolboxes installées par le workflow. La CLI Linux, le portable WASM, le moteur natif Linux et le routage automatique passent la suite. Sous Windows, les workers extraits du portable et du VSIX natif, avec sélection explicite puis automatique, rejouent les cas historiques et les ajouts ci-dessous.

| Cas | Résultat par parcours |
|---|---|
| Suite historique | 412 sorties, 95 978 éléments dans les tolérances |
| [Classes](objets-061.md) | 15 résultats exacts. Propriétés, copie, héritage simple, méthodes et opérateurs |
| [Tableaux et transformées](calcul-061.md) | 32 tableaux, 2 419 éléments, comparaison MATLAB et oracle NumPy/SciPy |
| Affectations supplémentaires | 300 opérations de rangs 2 à 5. Les 3 200 valeurs finales sont identiques à NumPy |
| [Simulink](simulation-061.md) | 402 valeurs pour le filtre à deux ports de coefficients et entrée de remise à zéro |
| [Simscape](simulation-061.md) | Import direct de deux SLX instrumentés. Les 9 009 valeurs incluent le temps |
| MAT v7.3 | 8 exports CSC, 10 produits par vecteur et 5 blocs à deux colonnes comparés aux résultats MATLAB |

407 tests Rust sous Windows GNU, Clippy et formatage contrôlés. Les 210 tests de l’extension en mode portable sont complétés par les trois scénarios natifs de reprise sur les fichiers extraits. Dans deux profils VS Code distincts, exécution de la classe imbriquée et contrôle interactif du navigateur de données MAT. Les épreuves de navigation ne sont pas ajoutées une seconde fois au total de l’extension.

## MATLAB R2025b

Sur 16 problèmes de calcul sous Linux x64, nombre de durées inférieures au témoin MATLAB du même passage. Chaque version est comparée à sa propre exécution MATLAB. Les quatre séries ne représentent pas quatre licences ou quatre machines. Les fonctions déjà chargées, les caches et le coût de transfert modifient ces résultats. Aucun facteur général de vitesse ou de couverture n’en découle.

| Moteur | 0.60 P50 | P95 | P99 | 0.61 P50 | P95 | P99 |
|---|---:|---:|---:|---:|---:|---:|
| Rust seul | 16/16 | 16/16 | 16/16 | 16/16 | 16/16 | 16/16 |
| Worker natif | 13/16 | 13/16 | 11/16 | 14/16 | 13/16 | 13/16 |
| Automatique | 13/16 | 13/16 | 10/16 | 14/16 | 13/16 | 13/16 |
| Worker WASM | 13/16 | 6/16 | 5/16 | 14/16 | 8/16 | 6/16 |

<details><summary>Détail des 16 problèmes par mode, en millisecondes</summary>

| MATLAB → extension en ms | P50 | P95 | P99 | Maxima |
|---|---:|---:|---:|---:|
| Rust seul · Produit 128 × 128 | 0,432 → 0,02423 | 0,455 → 0,03144 | 0,4714 → 0,03929 | 0,478 → 0,04079 |
| Rust seul · Produit 256 × 256 | 1,708 → 0,1643 | 1,94 → 0,1794 | 1,972 → 0,1861 | 1,981 → 0,1888 |
| Rust seul · Puissance matricielle | 0,078 → 0,009303 | 0,0915 → 0,009476 | 0,0961 → 0,009534 | 0,097 → 0,009558 |
| Rust seul · FFT fixe | 0,215 → 0,05774 | 0,2465 → 0,06262 | 0,261 → 0,06822 | 0,264 → 0,06923 |
| Rust seul · Filtrage | 0,422 → 0,1663 | 0,4515 → 0,1993 | 0,4666 → 0,2064 | 0,469 → 0,2084 |
| Rust seul · SVD fixe | 0,136 → 0,003803 | 0,154 → 0,004065 | 0,1685 → 0,004149 | 0,173 → 0,004169 |
| Rust seul · Réponse indicielle | 1,736 → 0,0616 | 1,994 → 0,06514 | 2,336 → 0,0708 | 2,48 → 0,07207 |
| Rust seul · Boucle de rétroaction MDL | 52,86 → 0,02009 | 57,8 → 0,02064 | 58,06 → 0,02082 | 58,14 → 0,02089 |
| Rust seul · Produit variable | 0,852 → 0,0625 | 0,909 → 0,07156 | 0,9487 → 0,07944 | 0,955 → 0,08235 |
| Rust seul · FFT à une fréquence variable | 0,801 → 0,08875 | 0,871 → 0,09756 | 0,893 → 0,1026 | 0,896 → 0,1038 |
| Rust seul · Système linéaire | 0,538 → 0,0152 | 0,586 → 0,01556 | 0,6094 → 0,01561 | 0,619 → 0,01563 |
| Rust seul · Produits vectoriels | 0,054 → 0,01146 | 0,0705 → 0,01166 | 0,0841 → 0,01172 | 0,088 → 0,01175 |
| Rust seul · FFT à deux fréquences variables | 0,833 → 0,1031 | 0,945 → 0,1105 | 1,032 → 0,1236 | 1,067 → 0,1289 |
| Rust seul · FFT complexe 997 | 0,576 → 0,02759 | 0,6485 → 0,0281 | 0,6826 → 0,02823 | 0,697 → 0,02827 |
| Rust seul · SVD variable | 0,53 → 0,09365 | 0,5925 → 0,1001 | 0,6003 → 0,1019 | 0,603 → 0,1026 |
| Rust seul · SVD et rang | 0,729 → 0,09411 | 0,8315 → 0,1015 | 0,8657 → 0,1158 | 0,875 → 0,1216 |
| Worker natif · Produit 128 × 128 | 0,432 → 0,03692 | 0,455 → 0,07685 | 0,4714 → 0,1081 | 0,478 → 0,1213 |
| Worker natif · Produit 256 × 256 | 1,708 → 0,04869 | 1,94 → 0,054 | 1,972 → 0,07016 | 1,981 → 0,07663 |
| Worker natif · Puissance matricielle | 0,078 → 0,04852 | 0,0915 → 0,05867 | 0,0961 → 0,07383 | 0,097 → 0,0799 |
| Worker natif · FFT fixe | 0,215 → 0,2175 | 0,2465 → 0,4535 | 0,261 → 0,6462 | 0,264 → 0,7279 |
| Worker natif · Filtrage | 0,422 → 0,4106 | 0,4515 → 0,5271 | 0,4666 → 0,6579 | 0,469 → 0,7084 |
| Worker natif · SVD fixe | 0,136 → 0,0373 | 0,154 → 0,06288 | 0,1685 → 0,0657 | 0,173 → 0,06667 |
| Worker natif · Réponse indicielle | 1,736 → 0,1569 | 1,994 → 0,2629 | 2,336 → 0,5399 | 2,48 → 0,6511 |
| Worker natif · Boucle de rétroaction MDL | 52,86 → 0,1107 | 57,8 → 0,2821 | 58,06 → 0,5863 | 58,14 → 0,705 |
| Worker natif · Produit variable | 0,852 → 0,2091 | 0,909 → 0,3511 | 0,9487 → 0,6014 | 0,955 → 0,7082 |
| Worker natif · FFT à une fréquence variable | 0,801 → 0,1918 | 0,871 → 0,4247 | 0,893 → 0,5839 | 0,896 → 0,6468 |
| Worker natif · Système linéaire | 0,538 → 0,1127 | 0,586 → 0,2891 | 0,6094 → 0,5188 | 0,619 → 0,6169 |
| Worker natif · Produits vectoriels | 0,054 → 0,1298 | 0,0705 → 0,3626 | 0,0841 → 0,5528 | 0,088 → 0,6295 |
| Worker natif · FFT à deux fréquences variables | 0,833 → 0,2519 | 0,945 → 0,3715 | 1,032 → 0,5863 | 1,067 → 0,6697 |
| Worker natif · FFT complexe 997 | 0,576 → 0,1647 | 0,6485 → 0,2758 | 0,6826 → 0,529 | 0,697 → 0,6299 |
| Worker natif · SVD variable | 0,53 → 0,2117 | 0,5925 → 0,3066 | 0,6003 → 0,5315 | 0,603 → 0,6276 |
| Worker natif · SVD et rang | 0,729 → 0,2372 | 0,8315 → 0,3593 | 0,8657 → 0,5943 | 0,875 → 0,6764 |
| Automatique · Produit 128 × 128 | 0,432 → 0,04621 | 0,455 → 0,0903 | 0,4714 → 0,1238 | 0,478 → 0,1346 |
| Automatique · Produit 256 × 256 | 1,708 → 0,06172 | 1,94 → 0,07147 | 1,972 → 0,08026 | 1,981 → 0,08391 |
| Automatique · Puissance matricielle | 0,078 → 0,04622 | 0,0915 → 0,07777 | 0,0961 → 0,09012 | 0,097 → 0,09089 |
| Automatique · FFT fixe | 0,215 → 0,2224 | 0,2465 → 0,405 | 0,261 → 0,6194 | 0,264 → 0,692 |
| Automatique · Filtrage | 0,422 → 0,3989 | 0,4515 → 0,5657 | 0,4666 → 0,6513 | 0,469 → 0,6832 |
| Automatique · SVD fixe | 0,136 → 0,03651 | 0,154 → 0,0684 | 0,1685 → 0,06925 | 0,173 → 0,06929 |
| Automatique · Réponse indicielle | 1,736 → 0,1625 | 1,994 → 0,2814 | 2,336 → 0,5038 | 2,48 → 0,5964 |
| Automatique · Boucle de rétroaction MDL | 52,86 → 0,1684 | 57,8 → 0,3522 | 58,06 → 0,6429 | 58,14 → 0,7574 |
| Automatique · Produit variable | 0,852 → 0,1917 | 0,909 → 0,3001 | 0,9487 → 0,5433 | 0,955 → 0,6451 |
| Automatique · FFT à une fréquence variable | 0,801 → 0,1887 | 0,871 → 0,3629 | 0,893 → 0,5687 | 0,896 → 0,6466 |
| Automatique · Système linéaire | 0,538 → 0,1112 | 0,586 → 0,2972 | 0,6094 → 0,5373 | 0,619 → 0,6232 |
| Automatique · Produits vectoriels | 0,054 → 0,1385 | 0,0705 → 0,2996 | 0,0841 → 0,6888 | 0,088 → 0,8224 |
| Automatique · FFT à deux fréquences variables | 0,833 → 0,1838 | 0,945 → 0,359 | 1,032 → 0,7377 | 1,067 → 0,8985 |
| Automatique · FFT complexe 997 | 0,576 → 0,1117 | 0,6485 → 0,2181 | 0,6826 → 0,5232 | 0,697 → 0,6532 |
| Automatique · SVD variable | 0,53 → 0,2 | 0,5925 → 0,3313 | 0,6003 → 0,5461 | 0,603 → 0,6375 |
| Automatique · SVD et rang | 0,729 → 0,2199 | 0,8315 → 0,4143 | 0,8657 → 0,6028 | 0,875 → 0,6679 |
| Worker WASM · Produit 128 × 128 | 0,432 → 0,04914 | 0,455 → 0,07286 | 0,4714 → 0,08937 | 0,478 → 0,09555 |
| Worker WASM · Produit 256 × 256 | 1,708 → 0,0496 | 1,94 → 0,0648 | 1,972 → 0,06971 | 1,981 → 0,07012 |
| Worker WASM · Puissance matricielle | 0,078 → 0,04831 | 0,0915 → 0,05469 | 0,0961 → 0,055 | 0,097 → 0,05503 |
| Worker WASM · FFT fixe | 0,215 → 0,3408 | 0,2465 → 0,9007 | 0,261 → 2,511 | 0,264 → 3,073 |
| Worker WASM · Filtrage | 0,422 → 0,3483 | 0,4515 → 0,7544 | 0,4666 → 0,8308 | 0,469 → 0,8584 |
| Worker WASM · SVD fixe | 0,136 → 0,04102 | 0,154 → 0,06789 | 0,1685 → 0,09303 | 0,173 → 0,1018 |
| Worker WASM · Réponse indicielle | 1,736 → 0,1359 | 1,994 → 0,3989 | 2,336 → 1,035 | 2,48 → 1,248 |
| Worker WASM · Boucle de rétroaction MDL | 52,86 → 0,1119 | 57,8 → 0,2125 | 58,06 → 0,2733 | 58,14 → 0,2957 |
| Worker WASM · Produit variable | 0,852 → 0,282 | 0,909 → 1,437 | 0,9487 → 2,7 | 0,955 → 3,094 |
| Worker WASM · FFT à une fréquence variable | 0,801 → 0,3422 | 0,871 → 0,6092 | 0,893 → 1,113 | 0,896 → 1,325 |
| Worker WASM · Système linéaire | 0,538 → 0,1381 | 0,586 → 1,027 | 0,6094 → 2,253 | 0,619 → 2,464 |
| Worker WASM · Produits vectoriels | 0,054 → 0,1459 | 0,0705 → 0,9992 | 0,0841 → 2,534 | 0,088 → 3,192 |
| Worker WASM · FFT à deux fréquences variables | 0,833 → 0,36 | 0,945 → 1,675 | 1,032 → 2,95 | 1,067 → 3,393 |
| Worker WASM · FFT complexe 997 | 0,576 → 0,2511 | 0,6485 → 1,07 | 0,6826 → 2,276 | 0,697 → 2,765 |
| Worker WASM · SVD variable | 0,53 → 0,3787 | 0,5925 → 0,9188 | 0,6003 → 1,334 | 0,603 → 1,444 |
| Worker WASM · SVD et rang | 0,729 → 0,4122 | 0,8315 → 0,609 | 0,8657 → 1,378 | 0,875 → 1,706 |

</details>

## VS Code et visualisation

Les essais en profils temporaires installent les VSIX par la CLI de VS Code. Pour chaque version et moteur, trois séries de 1 000 commandes par expression après 20 échauffements. Le temps de retour de la commande peut précéder la dernière mise à jour visuelle. Les expressions sont identiques à chaque répétition.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit sans affichage | 0,3673 → 0,3184 | 0,9054 → 0,7819 | −14,9 % | 3,952 → 2,314 | 28,95 → 23,74 |
| WebAssembly SIMD · Produit avec disp | 0,3544 → 0,2837 | 0,8435 → 0,7049 | −36,4 % | 2,145 → 2,214 | 53,53 → 9,842 |
| Windows x64 · Produit sans affichage | 0,3158 → 0,3236 | 0,8091 → 0,8287 | −19,4 % | 5,757 → 6,555 | 24,44 → 67,14 |
| Windows x64 · Produit avec disp | 0,2875 → 0,2641 | 0,6337 → 0,5355 | −7,9 % | 1,87 → 0,8294 | 21,14 → 24,87 |

Chaque lot commence par une commande puis six commandes répétées. La dernière source change et affiche un identifiant unique. L’observateur vérifie le dernier caractère dans le panneau de sortie, puis attend deux rappels de rafraîchissement. Ces rappels ne datent pas la lumière émise par la dalle. Cinq lots d’échauffement sont suivis de 100 lots par passage. Le chronomètre du lot exclut sa commande initiale. La collecte est locale et sensible à la charge de la machine.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Dernière commande → texte dans le panneau | 29,36 → 28,4 | 43,87 → 44,87 | +2,2 % | 49,31 → 49,86 | 334,9 → 67,42 |
| WebAssembly SIMD · Dernière commande → deux rafraîchissements | 39,86 → 40,08 | 55,32 → 57,58 | +2,3 % | 64,2 → 65,06 | 345,5 → 76,82 |
| WebAssembly SIMD · Dernière commande → retour | 0,886 → 1,011 | 2,884 → 2,644 | +4,8 % | 5,4 → 5,095 | 39,64 → 8,828 |
| WebAssembly SIMD · Rafale après amorçage → deux rafraîchissements | 56,64 → 55,37 | 75,28 → 76,64 | +1,1 % | 80,83 → 97,71 | 361,3 → 128,7 |
| Windows x64 · Dernière commande → texte dans le panneau | 29,1 → 27,86 | 45,92 → 43,8 | −3,4 % | 54,97 → 50,63 | 339,2 → 63,45 |
| Windows x64 · Dernière commande → deux rafraîchissements | 39,73 → 38,68 | 58,36 → 56,16 | −3,8 % | 65,18 → 61,08 | 351,3 → 78,95 |
| Windows x64 · Dernière commande → retour | 0,9302 → 1,047 | 1,513 → 1,704 | +32,5 % | 2,497 → 2,695 | 4,932 → 9,478 |
| Windows x64 · Rafale après amorçage → deux rafraîchissements | 55,45 → 55,22 | 75,52 → 71,97 | −4,7 % | 89,26 → 83,38 | 366,8 → 107,2 |

Les figures sont chargées depuis les VSIX dans Chromium sans fenêtre, avec le même adaptateur. Pour chaque figure, 31 mesures après cinq échauffements. Les simulations, le calcul du script et le chargement du navigateur sont exclus de ce délai. Les contrôles clavier ont été exercés et les 109 commandes des trois vues examinées dans l’arbre Chromium possèdent un nom accessible. Une écoute avec NVDA reste à faire.

| Cas en ms | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Courbe · traitement synchrone | 4,7 → 4,9 | 6,05 → 6,35 | +5,0 % | 6,47 → 7,36 | 7,1 → 8,3 |
| WebAssembly SIMD · Courbe · deux rafraîchissements | 33,3 → 33,5 | 34,35 → 34,35 | +0,1 % | 34,6 → 34,58 | 34,7 → 34,7 |
| WebAssembly SIMD · Trajectoire 3D · traitement synchrone | 4 → 3,9 | 4,95 → 5,4 | +9,1 % | 5,3 → 5,66 | 5,7 → 6 |
| WebAssembly SIMD · Trajectoire 3D · deux rafraîchissements | 33,5 → 33,5 | 41,95 → 44,35 | +4,8 % | 44,27 → 45,17 | 50,9 → 50,5 |
| WebAssembly SIMD · Composition · traitement synchrone | 9,8 → 9,2 | 11,15 → 11,2 | +0,4 % | 11,71 → 12,18 | 12,5 → 13,6 |
| WebAssembly SIMD · Composition · deux rafraîchissements | 33,3 → 32,9 | 34,2 → 34,4 | +0,0 % | 34,48 → 44,5 | 34,7 → 50,3 |
| WebAssembly SIMD · Surface · traitement synchrone | 6,1 → 5,7 | 6,95 → 6,65 | −4,3 % | 7,86 → 6,94 | 8,1 → 7,3 |
| WebAssembly SIMD · Surface · deux rafraîchissements | 33,2 → 33,4 | 34,2 → 34,1 | −0,3 % | 34,44 → 34,41 | 35,2 → 34,8 |
| Windows x64 · Courbe · traitement synchrone | 4,7 → 4,8 | 6,4 → 6,6 | +2,3 % | 6,92 → 6,98 | 8,2 → 7,7 |
| Windows x64 · Courbe · deux rafraîchissements | 33,3 → 33,5 | 34,05 → 34,45 | +1,2 % | 34,57 → 34,77 | 34,9 → 34,9 |
| Windows x64 · Trajectoire 3D · traitement synchrone | 3,9 → 4,4 | 4,95 → 5,7 | +12,9 % | 5,37 → 6,15 | 5,7 → 6,6 |
| Windows x64 · Trajectoire 3D · deux rafraîchissements | 33,6 → 34,1 | 42,25 → 49,95 | +14,7 % | 47,13 → 50,2 | 50,5 → 53 |
| Windows x64 · Composition · traitement synchrone | 8,8 → 9,2 | 10,7 → 11,3 | +7,9 % | 11,42 → 12,48 | 11,9 → 13,5 |
| Windows x64 · Composition · deux rafraîchissements | 33,4 → 33,4 | 34,15 → 34,4 | +0,7 % | 34,34 → 35,34 | 34,8 → 50 |
| Windows x64 · Surface · traitement synchrone | 5,7 → 5,9 | 6,45 → 7,05 | +1,3 % | 6,92 → 7,5 | 8 → 8,3 |
| Windows x64 · Surface · deux rafraîchissements | 33,2 → 33,4 | 34,2 → 34,15 | −0,7 % | 34,51 → 34,41 | 35,1 → 34,6 |

## Blocs et transformées sur les deux éditions Windows

Chaque paire alterne les deux workers extraits des VSIX sur le même poste. Le paramètre numérique varie à chaque appel pour éviter la réutilisation d’une source identique. Pour chaque cas, chaque moteur et chacun des trois passages, les résultats des 20 échauffements et des 1 000 mesures sont comparés octet par octet après le chronométrage. Les 24 480 comparaisons ont réussi. L’archive brute inclut le pilote `blocks.cjs` et les sources MATLAB.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Remplissage 2D | 167 → 129 | 281,1 → 247,1 | −14,2 % | 420 → 387 | 1826 → 1250 |
| WebAssembly SIMD · Copie avec recouvrement | 392,5 → 123 | 518 → 227,1 | −56,2 % | 639 → 330,1 | 5222 → 2310 |
| WebAssembly SIMD · Écritures par pages | 412 → 98 | 557 → 226 | −59,4 % | 698 → 338,1 | 8551 → 3596 |
| WebAssembly SIMD · fftshift 3D | 439 → 272 | 629 → 434 | −29,1 % | 819 → 521 | 2478 → 3920 |
| Windows x64 · Remplissage 2D | 347 → 329,5 | 502 → 499 | −5,7 % | 599 → 592 | 1645 → 2018 |
| Windows x64 · Copie avec recouvrement | 404 → 203,5 | 863 → 458,1 | −42,3 % | 1033 → 556 | 1342 → 1206 |
| Windows x64 · Écritures par pages | 948 → 341 | 1177 → 515 | −56,2 % | 1278 → 571,1 | 1930 → 1128 |
| Windows x64 · fftshift 3D | 1074 → 764 | 1330 → 1000 | −30,1 % | 1466 → 1094 | 2317 → 2569 |

Le remplissage écrit 16 bandes de cinq colonnes sur 120 lignes. Le deuxième cas recopie huit fois 32 colonnes décalées d’une position. Le troisième remplit puis recopie avec chevauchement les pages d’un tableau 32 × 32 × 16. Le dernier centre les trois axes d’un cube de côté 32 en gardant la source. Ce sont des aller-retours complets du worker, création des tableaux comprise, avec un contrôle distinct des noyaux ci-dessous.

## Workers et matrices

Les durées du premier tableau sont en microsecondes. Les maxima sont les valeurs extrêmes sur les trois passages. Une baisse du P95 ne garantit aucune baisse du maximum.

| Worker en µs | P50 | Δ P50 | P95 | Δ P95 | Δ P99 | Maxima |
|---|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 26 → 26 | +0,0 % | 44 → 43 | −3,6 % | +3,4 % | 2111 → 2176 |
| WebAssembly SIMD · Puissance matricielle | 24 → 25 | +0,0 % | 48,05 → 43 | −2,9 % | −9,0 % | 561 → 621 |
| WebAssembly SIMD · SVD fixe | 25 → 25 | +0,0 % | 48 → 46 | +1,9 % | −5,0 % | 601 → 605 |
| WebAssembly SIMD · Produit à trois bandes variables | 110 → 108 | −3,0 % | 213 → 219 | −1,6 % | +11,6 % | 1523 → 3924 |
| WebAssembly SIMD · FFT complexe 997 | 78 → 76 | −2,6 % | 143 → 140 | −2,1 % | −4,3 % | 9482 → 8971 |
| WebAssembly SIMD · Trois colonnes variables à droite | 81 → 80 | −2,8 % | 141 → 134 | −3,5 % | −5,6 % | 4662 → 2771 |
| Windows x64 · Produit 256 × 256 | 25 → 25 | +0,0 % | 41 → 41,05 | −1,7 % | +2,9 % | 5662 → 5114 |
| Windows x64 · Puissance matricielle | 25 → 25 | +0,0 % | 36 → 38 | +3,8 % | −10,2 % | 921 → 836 |
| Windows x64 · SVD fixe | 26 → 26 | +0,0 % | 36 → 39,1 | +1,9 % | +3,7 % | 462 → 437 |
| Windows x64 · Produit à trois bandes variables | 234 → 235,5 | +0,0 % | 318 → 326 | +2,5 % | +3,7 % | 4360 → 4362 |
| Windows x64 · FFT complexe 997 | 93 → 89 | −2,4 % | 155 → 149 | −4,6 % | −3,5 % | 1211 → 920 |
| Windows x64 · Trois colonnes variables à droite | 195 → 192 | −1,5 % | 267 → 275 | −1,5 % | −1,4 % | 2885 → 4922 |
| Linux x64 · Produit 256 × 256 | 39 → 39 | +0,0 % | 56,05 → 56 | −0,1 % | +0,0 % | 4986 → 4304 |
| Linux x64 · Puissance matricielle | 38 → 38 | +0,0 % | 51 → 49 | +0,0 % | −23,0 % | 803 → 722 |
| Linux x64 · SVD fixe | 33 → 32 | +0,0 % | 46,05 → 53 | +3,9 % | +2,3 % | 715 → 644 |
| Linux x64 · Produit à trois bandes variables | 304 → 304 | −0,5 % | 421 → 427 | −1,6 % | −7,1 % | 4684 → 7042 |
| Linux x64 · FFT complexe 997 | 151 → 145 | −2,8 % | 219 → 209 | −4,7 % | −5,0 % | 1528 → 1677 |
| Linux x64 · Trois colonnes variables à droite | 165 → 161 | −2,4 % | 236 → 233 | −2,0 % | −3,7 % | 3758 → 1599 |
| Linux ARM64 · Produit 256 × 256 | 23 → 23 | +0,0 % | 29 → 29 | +0,0 % | +11,0 % | 1809 → 1761 |
| Linux ARM64 · Puissance matricielle | 22 → 22 | +0,0 % | 26,05 → 26 | −0,2 % | −4,5 % | 568 → 704 |
| Linux ARM64 · SVD fixe | 23 → 23 | +0,0 % | 27 → 27 | +0,0 % | −14,8 % | 681 → 688 |
| Linux ARM64 · Produit à trois bandes variables | 166 → 158 | −3,4 % | 213 → 206 | −2,8 % | −2,8 % | 3694 → 2924 |
| Linux ARM64 · FFT complexe 997 | 103 → 102 | −1,0 % | 133 → 131 | −1,5 % | +2,6 % | 1933 → 797 |
| Linux ARM64 · Trois colonnes variables à droite | 91 → 88 | −3,3 % | 129 → 121 | −6,2 % | −7,0 % | 4525 → 576 |
| macOS Intel · Produit 256 × 256 | 194 → 199 | +0,0 % | 286 → 289 | +3,8 % | +4,9 % | 7384 → 9380 |
| macOS Intel · Puissance matricielle | 270 → 269 | +0,0 % | 438,1 → 431,1 | −0,8 % | +1,2 % | 4,571e+04 → 2,212e+04 |
| macOS Intel · SVD fixe | 243 → 247 | +0,4 % | 364 → 371 | −3,3 % | +19,3 % | 1,148e+04 → 3,484e+04 |
| macOS Intel · Produit à trois bandes variables | 898 → 866 | −3,0 % | 1357 → 1505 | +0,1 % | +2,5 % | 1,245e+04 → 2,41e+04 |
| macOS Intel · FFT complexe 997 | 657 → 632 | −3,1 % | 982 → 918,1 | −1,7 % | −12,9 % | 1,276e+04 → 8668 |
| macOS Intel · Trois colonnes variables à droite | 776 → 764 | −2,4 % | 1100 → 1075 | −2,3 % | −4,2 % | 1,068e+04 → 8220 |
| macOS Apple Silicon · Produit 256 × 256 | 28 → 29 | +3,6 % | 114 → 106 | +2,7 % | +0,1 % | 2976 → 2791 |
| macOS Apple Silicon · Puissance matricielle | 26 → 26 | +0,0 % | 105 → 100 | −4,8 % | −2,0 % | 3151 → 1719 |
| macOS Apple Silicon · SVD fixe | 28 → 28 | +0,0 % | 85,05 → 91 | +2,4 % | −1,6 % | 2603 → 2853 |
| macOS Apple Silicon · Produit à trois bandes variables | 235 → 220 | −4,8 % | 598,4 → 576 | −5,4 % | −4,7 % | 7236 → 1,515e+04 |
| macOS Apple Silicon · FFT complexe 997 | 182 → 171,5 | +0,0 % | 574 → 569 | +2,2 % | +14,5 % | 3466 → 5102 |
| macOS Apple Silicon · Trois colonnes variables à droite | 210,5 → 207 | −1,7 % | 619,2 → 586 | −5,4 % | −13,5 % | 2867 → 4855 |

<details><summary>Décomposition des P95 par étape en microsecondes</summary>

Les étapes peuvent se chevaucher. La somme des P95 n’est pas le P95 total. Le profil impose une source nouvelle et n’a pas le même coût que la mesure ordinaire.

| Scénario | Envoi | File | Préparation | Rust | Tubes | Décodage | Retour |
|---|---:|---:|---:|---:|---:|---:|---:|
| WebAssembly SIMD · columns055 | 28,1 → 27 | — | 8 → 8 | 101,1 → 91 | — | 14 → 8 | 47,3 → 47 |
| WebAssembly SIMD · bands | 33 → 31,05 | — | 8 → 7,05 | 133,1 → 131 | — | 14 → 8 | 47 → 48,05 |
| WebAssembly SIMD · primefft | 30,05 → 27,05 | — | 8 → 6 | 98,15 → 102,1 | — | 14 → 8 | 44 → 39 |
| Windows x64 · columns055 | 31,05 → 29,05 | 2 → 2 | 9 → 9 | 146,1 → 154,1 | 92 → 91,15 | 9 → 8 | 37,05 → 32 |
| Windows x64 · bands | 40,05 → 32,05 | 2 → 2 | 11 → 10,05 | 218 → 213,1 | 72,05 → 70,15 | 9 → 9 | 35,05 → 33 |
| Windows x64 · primefft | 34,05 → 30,05 | 2 → 2 | 9 → 8 | 53 → 51 | 68,15 → 67 | 8,05 → 8,05 | 34 → 33 |
| Linux x64 · columns055 | 44 → 38,05 | 3 → 2 | 13 → 12 | 80 → 78,05 | 96,05 → 86,05 | 11 → 10 | 52 → 51 |
| Linux x64 · bands | 49 → 40,1 | 3 → 2,05 | 15,05 → 13 | 110 → 113 | 89,15 → 87,05 | 11 → 11 | 50 → 46,05 |
| Linux x64 · primefft | 39 → 38 | 3 → 2 | 13,05 → 12 | 79,05 → 75 | 78,15 → 78,35 | 11 → 10 | 46,05 → 45,05 |
| Linux ARM64 · columns055 | 20 → 18 | 1 → 1 | 5 → 4 | 61,05 → 55,05 | 43,1 → 38 | 4,05 → 3,05 | 21 → 20 |
| Linux ARM64 · bands | 21 → 20 | 1 → 1 | 5 → 4 | 82,05 → 80,05 | 38,05 → 38 | 4 → 4,05 | 21 → 21,05 |
| Linux ARM64 · primefft | 20 → 19,05 | 1 → 1 | 4 → 4 | 70 → 69,05 | 46 → 43,1 | 4 → 4 | 22,05 → 21,05 |
| macOS Intel · columns055 | 246,3 → 213,2 | 9,05 → 9 | 40,1 → 34,1 | 263 → 255,1 | 345,4 → 337,6 | 28 → 27 | 219 → 214 |
| macOS Intel · bands | 213,3 → 212,1 | 10 → 10 | 46,05 → 38 | 377 → 388,4 | 331,1 → 304,4 | 30 → 31,05 | 219 → 216,1 |
| macOS Intel · primefft | 225 → 209,2 | 9 → 8 | 34,05 → 32 | 227,3 → 198,1 | 323,1 → 314,2 | 26 → 26,05 | 260,2 → 219,2 |
| macOS Apple Silicon · columns055 | 72,1 → 65,1 | 9 → 9 | 30,05 → 29 | 217,1 → 221 | 201,1 → 162,1 | 23,05 → 24,05 | 100 → 89,2 |
| macOS Apple Silicon · bands | 93 → 80 | 11 → 10 | 40 → 34 | 323,3 → 328,3 | 226,1 → 222,1 | 40,05 → 33,1 | 120,3 → 136,1 |
| macOS Apple Silicon · primefft | 95,2 → 83,1 | 10 → 9 | 39 → 36 | 204,1 → 208,1 | 227,2 → 223,4 | 30,05 → 29 | 114,4 → 121,2 |

</details>

### FFT variable de 4 096 valeurs complexes

Le [banc MFV2](../test/perf/profile061.cjs) modifie un échantillon à chaque appel, alterne l’ordre des versions puis vérifie la sortie binaire, coefficient par coefficient, sur 1 000 répétitions après 30 échauffements. La lecture du tableau est séparée de la commande FFT. Les commutations de contexte concernent Node pendant le test entier. La durée hors Rust englobe aussi le client et l’ordonnanceur. Les tailles en octets et les fragments de réponse ne donnent pas l’occupation instantanée du tube.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · FFT complexe · aller-retour | 58,4 → 57,7 | 84,71 → 85,1 | +0,6 % | 115,3 → 131,1 | 3846 → 3710 |
| Windows x64 · FFT complexe · Rust | 34,6 → 34 | 48,4 → 50,41 | +4,2 % | 57,51 → 61,8 | 116,8 → 165,6 |
| Windows x64 · FFT complexe · hors Rust | 24,2 → 24,15 | 41,11 → 42,9 | +6,6 % | 64,22 → 88,77 | 3801 → 3671 |
| Windows x64 · Lecture complexe · aller-retour | 81,6 → 76,65 | 124,1 → 117 | −5,7 % | 232,8 → 187,4 | 8798 → 4766 |
| Linux x64 · FFT complexe · aller-retour | 57,1 → 62,23 | 92,82 → 95,66 | +3,1 % | 136,8 → 121,9 | 7130 → 5598 |
| Linux x64 · FFT complexe · Rust | 22,72 → 26,61 | 42,69 → 44,21 | +3,5 % | 52,23 → 54,46 | 71,77 → 86,88 |
| Linux x64 · FFT complexe · hors Rust | 33,22 → 33,81 | 53,29 → 51,49 | −3,1 % | 96,49 → 77,82 | 7086 → 5567 |
| Linux x64 · Lecture complexe · aller-retour | 65,6 → 60,37 | 99,3 → 89,67 | −6,5 % | 155,1 → 118,8 | 1009 → 454 |
| Linux ARM64 · FFT complexe · aller-retour | 50,51 → 50,55 | 62,3 → 61,63 | +1,0 % | 93,72 → 92,61 | 303,1 → 1144 |
| Linux ARM64 · FFT complexe · Rust | 30,84 → 30,89 | 36,96 → 36,5 | +1,4 % | 50,6 → 51,27 | 68,33 → 68,75 |
| Linux ARM64 · FFT complexe · hors Rust | 19,51 → 19,45 | 26,69 → 26,89 | +3,7 % | 58,01 → 53,14 | 263,5 → 1092 |
| Linux ARM64 · Lecture complexe · aller-retour | 35,92 → 31,87 | 54,46 → 50,48 | −6,4 % | 130,5 → 160,5 | 563,2 → 498,2 |
| macOS Intel · FFT complexe · aller-retour | 271,4 → 270,6 | 502 → 521,3 | +3,8 % | 1111 → 1070 | 2,305e+04 → 5,131e+04 |
| macOS Intel · FFT complexe · Rust | 82,46 → 83,38 | 147,7 → 147,2 | −0,3 % | 224,2 → 203,9 | 3565 → 1487 |
| macOS Intel · FFT complexe · hors Rust | 179 → 178,2 | 383,3 → 393,3 | −0,9 % | 1034 → 890 | 2,29e+04 → 5,123e+04 |
| macOS Intel · Lecture complexe · aller-retour | 348,6 → 339,9 | 673,1 → 693,4 | +3,0 % | 1737 → 1393 | 1,685e+04 → 3,422e+04 |
| macOS Apple Silicon · FFT complexe · aller-retour | 72,77 → 73,06 | 250,1 → 232,2 | +2,4 % | 487,6 → 464,6 | 1554 → 2476 |
| macOS Apple Silicon · FFT complexe · Rust | 36,46 → 35,94 | 126 → 119,2 | +0,1 % | 253,6 → 240,6 | 1447 → 1837 |
| macOS Apple Silicon · FFT complexe · hors Rust | 35,17 → 36,75 | 113,7 → 116,1 | +2,2 % | 236,5 → 279,5 | 1066 → 2443 |
| macOS Apple Silicon · Lecture complexe · aller-retour | 102,8 → 72,02 | 245,7 → 227,1 | −10,5 % | 533,2 → 477,3 | 2985 → 1533 |

Dans le tableau suivant uniquement, A et B sont deux sorties du même binaire 0.61. A utilise le flux par ligne, B le descripteur binaire. Les octets de chaque résultat complet sont identiques. Les séries à tampons de 8 et 66 Kio apparaissent dans le rapport interactif.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| Windows x64 · FFT complexe · aller-retour | 36,4 → 43,5 | 64,41 → 73,1 | +7,6 % | 84,32 → 99,51 | 435,8 → 305,5 |
| Windows x64 · Lecture complexe · aller-retour | 59,2 → 61,95 | 97,33 → 104,4 | −2,5 % | 151,4 → 171,1 | 823,2 → 562,9 |
| Linux x64 · FFT complexe · aller-retour | 50,5 → 49 | 76,02 → 75,55 | −0,6 % | 97,09 → 109,4 | 1341 → 525,8 |
| Linux x64 · Lecture complexe · aller-retour | 53,4 → 51,7 | 75,11 → 75,24 | +0,2 % | 102,9 → 96,26 | 1291 → 467 |
| Linux ARM64 · FFT complexe · aller-retour | 49,62 → 49,55 | 56,91 → 56,54 | −2,5 % | 123 → 91,24 | 1492 → 1396 |
| Linux ARM64 · Lecture complexe · aller-retour | 31,31 → 30,92 | 46,24 → 46,36 | +0,3 % | 72,09 → 90,31 | 814,3 → 711,6 |
| macOS Intel · FFT complexe · aller-retour | 225,1 → 231,5 | 412,3 → 418,3 | −1,4 % | 714,9 → 651,9 | 5344 → 6468 |
| macOS Intel · Lecture complexe · aller-retour | 351,9 → 346,7 | 615 → 664,2 | +0,4 % | 1012 → 1258 | 2,609e+04 → 1,133e+04 |
| macOS Apple Silicon · FFT complexe · aller-retour | 68,67 → 68,58 | 220,8 → 219,5 | −1,3 % | 349,9 → 295 | 2977 → 2753 |
| macOS Apple Silicon · Lecture complexe · aller-retour | 80 → 73,48 | 192,5 → 186 | −3,4 % | 320,3 → 328,5 | 2528 → 2885 |

### Mémoire et démarrage sous Windows

La mémoire est celle de Node. Elle exclut le processus Rust séparé et la mémoire du GPU.

| Édition | RSS initiale en Mio | Après 5 produits | Démarrage à froid P95 en ms |
|---|---:|---:|---:|
| WebAssembly SIMD | 45,62 → 45,65 | 77,81 → 78,09 | 35,9 → 36,06 |
| Windows x64 | 45,95 → 46,03 | 59,92 → 59,99 | 37,18 → 38,91 |

## Évolution depuis la 0.55

Les mesures historiques des workers entre 0.55 et 0.61 ont été rejouées sur le poste Windows avec les deux types de paquets. Les quatre autres plateformes sont comparées à la 0.60. Les [mesures 0.55](performances-055.md) restent disponibles pour étudier le point de départ. Le [guide 0.61](version-061.md) et les guides [0.56](version-056.md), [0.57](version-057.md), [0.58](version-058.md), [0.59](version-059.md) et [0.60](version-060.md) retracent les ajouts intermédiaires.

| Cas en µs | P50 | P95 | Δ P95 | P99 | Maxima |
|---|---:|---:|---:|---:|---:|
| WebAssembly SIMD · Produit 256 × 256 | 318,5 → 66 | 714,5 → 214 | −70,0 % | 1311 → 514,9 | 2,359e+04 → 3,796e+04 |
| WebAssembly SIMD · Puissance matricielle | 77 → 39 | 296,1 → 146 | −48,2 % | 640,1 → 267,1 | 4699 → 1441 |
| WebAssembly SIMD · SVD fixe | 72 → 43,5 | 276,2 → 152 | −45,0 % | 468,2 → 273,3 | 4859 → 3485 |
| WebAssembly SIMD · Produit à trois bandes variables | 421 → 382 | 860,1 → 809,4 | −3,6 % | 1836 → 1642 | 3,362e+04 → 1,144e+04 |
| WebAssembly SIMD · FFT complexe 997 | 248 → 229 | 569,4 → 545,3 | −4,2 % | 1274 → 1287 | 2,528e+04 → 1,994e+04 |
| WebAssembly SIMD · Trois colonnes variables à droite | 367 → 305 | 885,7 → 717,8 | −17,3 % | 1704 → 1550 | 1,669e+04 → 2,82e+04 |
| Windows x64 · Produit 256 × 256 | 378 → 68 | 704 → 211,3 | −70,0 % | 1387 → 826,3 | 4180 → 4661 |
| Windows x64 · Puissance matricielle | 238 → 58 | 516,2 → 174 | −65,7 % | 775,1 → 465,5 | 1,455e+04 → 1,049e+04 |
| Windows x64 · SVD fixe | 249,5 → 71 | 535,1 → 223 | −57,7 % | 1106 → 747,1 | 4601 → 7652 |
| Windows x64 · Produit à trois bandes variables | 841 → 772 | 1379 → 1202 | −12,8 % | 2540 → 2421 | 2,489e+04 → 1,915e+04 |
| Windows x64 · FFT complexe 997 | 321 → 281 | 976,4 → 1160 | −5,8 % | 2821 → 2919 | 1,387e+04 → 7993 |
| Windows x64 · Trois colonnes variables à droite | 773 → 568 | 2781 → 2766 | −6,7 % | 5212 → 5399 | 1,91e+04 → 1,993e+04 |

Les douze médianes et les douze P95 appariés baissent par rapport à la 0.55 sur ce poste. Les P99 de trois colonnes augmentent légèrement sur les deux éditions. Le maximum portable du gros produit fixe passe de 23,6 à 38,0 ms. Le worker peut réutiliser une exécution identique déterministe. Le gain de 70 % du P95 du gros produit répété ne prédit donc pas celui d’une matrice qui change à chaque appel.

| Depuis la version publique 0.55 | Évolution vérifiée par étape |
|---|---|
| Calcul et exécution | Les versions 0.56 et 0.57 introduisent les corrections croisées du produit et réemploient les panneaux préparés. Les versions 0.58 à 0.60 réduisent les copies et réemploient les exécutions éligibles. La 0.61 étend les blocs et les transformées. |
| Données et projets | La lecture partielle des structures et des matrices creuses en 0.57 progresse vers leur sauvegarde en 0.58, puis les produits creux à plusieurs colonnes en 0.61. La résolution des constructeurs et des propriétés précède l’exécution des classes valeur. |
| Visualisation | Les curseurs et la navigation 3D de la 0.58 évoluent vers les références et les écarts en 0.59, puis les abscisses liées et l’export en 0.60. La 0.61 ajoute les ordonnées par groupe, les unités et le choix d’une voie de référence. |
| Simulation | Les boucles multirates, bilans et couplages thermiques des versions intermédiaires préparent le filtre et le réseau électrothermique de la 0.60. Les SLX instrumentés couverts en 0.61 entrent directement dans le lecteur local. |

## Intégrité

Les six VSIX proviennent du même commit fonctionnel. Le [lot de secours écarté](architecture-061.md) produit une différence binaire sur le cas primefft avec le worker Apple Silicon compilé depuis Intel. Les mesures de ce rapport utilisent exclusivement le lot standard. Les empreintes des six moteurs comparés sont vérifiées dans les trois campagnes pour les deux versions. La vérification locale couvre les empreintes des archives GitHub, les SHA-256 des fichiers VSIX annoncés par les jobs, les manifestes, les cibles et les contrôles ZIP.

| VSIX | SHA-256 |
|---|---:|
| matlab-free-vscode-0.61.0.vsix | aee5ff6820768f2894488e6df6a841ac33d5a35c92308d3e5e3702b2f3618b22 |
| matlab-free-vscode-darwin-arm64-0.61.0.vsix | e4bc22b884adc62009aba214efda7f9b7f0ce5204dd396234150fcf1e4185f91 |
| matlab-free-vscode-darwin-x64-0.61.0.vsix | 36645b5e8030399030ec0898410b37828a90f28a4979dc9beabb9b7e0290d3b5 |
| matlab-free-vscode-linux-arm64-0.61.0.vsix | 42f5956bf2c3662409d0aa2a873d0e1fcf3d842a599787f908776a2ec684f44a |
| matlab-free-vscode-linux-x64-0.61.0.vsix | fa5888f35b67ba382644c531ff85b3e90e1f55a3d0322a2db94cc4aa258d5eb5 |
| matlab-free-vscode-win32-x64-0.61.0.vsix | 259fc0cbdd1522201f0c8cbe913212b57e5900cc0a6dbc64b3885e10c73fc786 |

## Six priorités proposées pour la 0.62

1. **Reproductibilité et FFT.** Faire varier la phase de mesure sur les cinq machines natives et journaliser les pauses de Node. Exporter la première valeur complexe divergente, son indice et le maximum absolu et relatif en cas d’écart entre deux binaires. Conserver l’échec strict et le cas de 997 points. Isoler la génération des coefficients puis comparer les deux compilations Apple sur la même machine.
2. **Produits matriciels.** Isoler le coût de détection des lignes et colonnes modifiées sur les deux opérandes. Rejouer les tailles défavorables sur chaque architecture avec le même jeu de données et comparer les plans de calcul avant de changer les seuils.
3. **VS Code et figures.** Séparer les événements clavier du dessin du Scope. Profiler les allocations de la vue 3D et les rafraîchissements au-delà de 1 000 commandes. Contrôler les annonces de valeurs avec NVDA et mesurer le pic de mémoire pendant un grand export interrompu.
4. **Objets MATLAB.** Introduire les tableaux d’objets valeur puis une identité explicite pour les objets handle. Couvrir les alias, l’héritage, les accès et la restauration de session dans des projets exécutés aussi dans MATLAB.
5. **Bibliothèques scientifiques.** Publier une matrice par fonction, signature et type, avec un exemple de référence et un refus explicite des variantes non couvertes. Commencer par les filtres à coefficients variables, les matrices creuses complexes et les transformées multidimensionnelles.
6. **Simulink et Simscape.** Séparer le graphe physique des sondes et des choix de solveur. Étendre l’import à plusieurs branches et plusieurs corps, comparer chaque sortie à un SLX de référence et vérifier les bilans d’énergie lors des commutations.
