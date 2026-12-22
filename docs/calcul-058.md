# Calcul numérique · MATLAB Free 0.58.0

## FFT à 4 096 points dans le processus Rust

Le [bilan 0.57](performances-057.md) relevait un P95 de FFT complexe plus élevé sous Linux ARM64 et macOS Intel. Sous Linux x64, la médiane ralentissait malgré un P95 plus bas. Sur les entrées réelles de même longueur, le P95 montait sous Linux x64 et Windows. Les mesures natives incluaient les tubes.

Le [nouveau banc Rust](../core/examples/fft058.rs) appelle le [même noyau](../core/src/fourier/kernel.rs) que le moteur. Il compare deux stratégies sur une entrée commune, modifiée à chaque paire. Il exclut l’interpréteur, la communication, l’allocation initiale des sorties, la création du plan et le contrôle des résultats. Il alterne AB et BA, préchauffe 50 fois puis conserve chaque mesure en nanosecondes. Chaque paire doit donner deux sorties finies, identiques bit à bit sur les deux composantes de chaque fréquence. Un écart arrête le banc.

| Entrée | Chemin A | Chemin B | Choix à 4 096 |
|---|---|---|---|
| Réelle | Classification puis regroupement par paires | Classification, contrôle des valeurs finies et regroupement en une passe | B |
| Complexe | Lecture directe du vecteur partagé par RustFFT | Copie vers la sortie puis transformation en place | A |

### Contrôle local du 22 décembre 2026

Trois séries de 1 000 mesures par chemin sur Intel Core Ultra 7 258V sous Windows x64, Rust 1.100.1 GNU, RustFFT 6.4.1. Le banc a été compilé directement avec `rustc`, optimisation 2 et LTO complet, en réutilisant la bibliothèque RustFFT optimisée de la cible GNU. Des compilations de tests ont pu se poursuivre pendant les séries 2 et 3. Les maxima sont conservés.

| Taille | Réel, variation médiane / P95 | Complexe, variation médiane / P95 |
|---|---:|---:|
| 512 | 0,0 / 0,0 % | +14,3 / +12,5 % |
| 1 024 | 0,0 / 0,0 % | +4,2 / +10,8 % |
| 2 048 | +2,0 / −2,6 % | +5,5 / +10,8 % |
| 4 096 | −3,4 / −4,6 % | +8,9 / +10,5 % |
| 8 192 | −4,8 / −11,3 % | +7,1 / +3,4 % |
| 16 384 | −7,2 / −15,5 % | +2,3 / −8,0 % |

Pour chaque série et chaque quantile, calculer `100 × (B / A − 1)`, puis prendre la médiane des trois écarts. Les quantiles utilisent l’interpolation linéaire au rang `(n − 1) × p`. Une valeur négative favorise B. Ces deltas comparent les deux chemins du même binaire. Ils ne mesurent pas la différence de temps entre les extensions 0.57 et 0.58.

| Série à 4 096 points | Réel A → B, P50 en µs | Réel A → B, P95 en µs | Complexe A → B, P50 en µs | Complexe A → B, P95 en µs |
|---|---:|---:|---:|---:|
| 1 | 13,5 → 13,1 | 15,1 → 14,4 | 16,9 → 18,2 | 19,0 → 20,4 |
| 2 | 14,7 → 14,2 | 18,210 → 17,525 | 17,9 → 19,5 | 31,685 → 47,920 |
| 3 | 13,0 → 12,5 | 17,605 → 16,505 | 18,3 → 20,1 | 21,905 → 24,205 |

À 4 096 points, les variations médianes de P99 sont de −16,6 % en réel et +6,2 % en complexe. Les maxima A et B atteignent respectivement 410 et 571,1 µs en réel, 1 279,7 et 919,8 µs en complexe. Le classement du pire appel ne suit donc pas toujours celui des quantiles.

Dans le répertoire `core`, le banc se reproduit sur une cible native avec la commande suivante. Répéter en changeant le nom de sortie pour conserver toutes les séries. Les CSV locaux sont nommés `fft-1.csv`, `fft-2.csv` et `fft-3.csv`.

```sh
cargo run --locked --release --example fft058 -- 1000 > fft-1.csv
```

Le [routage vectoriel](../core/src/fourier.rs) fusionne la lecture des signaux réels pairs à partir de 4 096 points quand une sortie privée de longueur adaptée est disponible. Un échantillon imaginaire non nul dans la première paire suffit à orienter vers le calcul complexe. À défaut, le regroupement vérifie tout le signal, y compris les derniers coefficients d’une longueur non multiple de huit. Un signal réel non fini reprend le traitement général. La voie complexe écrase tous les coefficients si une composante imaginaire est découverte tardivement. Une sortie partagée reste intacte.

La lecture directe des puissances de deux complexes de 1 024 à 32 768 est conservée. Le seuil descend à 512 sur x86-64. Les autres architectures gardent leur seuil complexe initial. Le choix du seuil réel commun est une hypothèse à vérifier sur ARM64 et WebAssembly. Le banc natif ne qualifie ni leur temps d’exécution ni les latences de VS Code.

## Produits incrémentaux

Le [cache dense](../core/src/cache.rs) conserve désormais les deux matrices réelles préparées après une modification admissible des deux opérandes. Le [noyau](../core/src/matrix/product.rs) contrôle les colonnes de B puis les lignes de A. Après ces contrôles, il copie les lignes déjà regroupées dans la préparation de A et remet à jour celle de B sur les seules colonnes touchées. La dernière passe recalcule entièrement les colonnes, intersections comprises. Pour trois lignes dispersées dans un carré de 128, il réécrit 384 doubles de A au lieu d’en convertir 16 384. Une seule bande dense peut conduire à recopier huit lignes.

Les panneaux dispersés peuvent couvrir jusqu’à 32 lignes de A, avec arrondi à huit et plafond d’un quart des lignes. Les bandes entières conservent leur limite de quatre bandes de huit et d’une moitié de A. B admet jusqu’à 16 colonnes, au maximum un quart de ses colonnes. Les conditions de dimensions et de valeurs réelles finies de la [0.57](calcul-057.md) restent applicables. Un refus intervient avant toute modification des préparations, puis le répartiteur essaie le produit général. Une modification unilatérale réussie libère la préparation devenue inutile.

Pour un carré de 128, chaque copie préparée occupe 128 Kio de coefficients. Le surcoût persistant du chemin simultané est donc de 128 Kio par rapport à la 0.57 dans ce cas. Le critère d’admission existant borne la somme des deux entrées à moins de 196 608 coefficients, donc leurs préparations à moins de 1,5 Mio. Cette borne exclut les données originales, les alias, le résultat, les panneaux temporaires et l’allocateur. Elle ne constitue pas une mesure de la mémoire résidente du processus.

### Non-régression

Les 25 tests ciblés ont réussi le 22 décembre 2026 sous Windows GNU x64, avec 51 autres tests exclus par le filtre. Pour les reproduire depuis `core`, exécuter la commande suivante.

```sh
cargo test --lib -- cache::tests fourier::
```

Les tests vérifient les mises à jour successives de 24 et 32 lignes puis de 12 et 16 colonnes, les refus à 33 lignes ou 17 colonnes dispersées, la conservation de l’adresse et du contenu de A préparée, les instantanés partagés et les refus sur données complexes ou non finies. Les transformées couvrent les queues de blocs, les zéros signés et les composantes imaginaires tardives. Les mesures des produits réels doivent être confrontées aux témoins `rows-24-full`, `rows-32-full`, `columns` et `both` du [banc des VSIX](../test/perf/kernels056.cjs).
