# Produits et FFT · MATLAB Free 0.57.0

## Point de départ vérifié

Ces pourcentages décrivent **la 0.56 face à la 0.55**, sur les trois campagnes GitHub du commit `5e3fa63`. Ils servent à sélectionner les cas de contrôle de la 0.57.

| Édition | A et B variables | Trois colonnes de B | FFT complexe 4 096 |
|---|---:|---:|---:|
| Linux x64 | +19,1 / +24,5 % | −30,9 / −31,7 % | −7,8 / −60,0 % |
| Linux ARM64 | −31,9 / −26,9 % | −28,1 / −22,1 % | +0,5 / +41,4 % |
| Windows x64 | −46,5 / −49,4 % | −26,8 / −21,3 % | +3,2 / +79,9 % |
| macOS Intel | +8,8 / +0,7 % | −24,5 / −21,7 % | −3,4 / −23,6 % |
| macOS Apple Silicon | −18,9 / −18,2 % | −24,7 / −9,5 % | −13,3 / −18,7 % |
| Portable sur Windows | −39,0 / −36,5 % | −29,9 / −26,6 % | +3,2 / +4,6 % |

Chaque cellule donne la médiane des variations de la médiane puis du P95. Une baisse indique un temps plus court. Pour chaque campagne et chaque quantile, calculer `100 × (temps056 / temps055 − 1)` dans la même paire. Les séries comprennent cinq préchauffages puis 40 mesures alternées par version. Le temps natif inclut les tubes. Le portable utilise directement l’ABI WebAssembly. Le [banc](../test/perf/kernels056.cjs) lit et compare les matrices de sortie hors chrono. L’affichage et les files du worker Node sont hors périmètre.

Les trois campagnes [1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51031114746), [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51031182096) et [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51031258620) sont regroupées dans `Verification/mesures-github-056.zip` du lot 0.56. Les valeurs proviennent des clés `both`, `columns` et `fft-4096-complex` dans `pairN/profile-<cible>/kernels.json`, ou `pairN/profile-win32-x64/spectral.json` pour le portable.

Le produit à deux entrées variables sur Linux x64 ralentit dans chaque campagne, de 18,5 à 24,6 % en médiane. Le P95 de la FFT complexe sous Linux ARM64 monte de 26,5 %, 41,4 % puis 64,7 %, avec une médiane presque stable. Le P95 Windows varie de −34,4 % à +102,1 % sur trois processeurs différents. Ces séries courtes incluent la communication avec le processus. Elles ne permettent pas d’isoler une cause système.

## Produit à deux entrées variables

Pour `C=A*B`, seules les lignes touchées de A et les colonnes touchées de B peuvent modifier C. Le [chemin précédent](matrices-056.md) commençait par les colonnes, avec une préparation temporaire de A. Il recommençait ensuite la validation des lignes et préparait intégralement la nouvelle matrice de droite à chaque modification simultanée.

Le [noyau 0.57](../core/src/matrix/product.rs) change l’ordre des opérations pour conserver la même allocation de B préparée.

1. Repérer par comparaison bit à bit les colonnes modifiées. Refuser les formes non admissibles, plus de huit colonnes ou de nouvelles valeurs non réelles ou non finies.
2. Valider les lignes, puis les recalculer avec la **nouvelle A et l’ancienne B**. La première mise à jour vérifie tous les coefficients nécessaires. Les suivantes s’appuient sur les instantanés déjà validés. Tous les refus interviennent avant la première écriture.
3. Recalculer les colonnes en entier avec **la nouvelle A et la nouvelle B**. Ce passage remplace aussi les intersections. Chaque produit scalaire utilise tous les coefficients de la ligne et de la colonne.
4. Recopier ces seules colonnes dans B préparée. Le [cache](../core/src/cache.rs) actualise les deux instantanés et invalide A préparée. Un alias existant conserve ses données par copie à l’écriture.

Pour trois colonnes d’un carré de 128, une fois B préparée, ce dernier passage écrit 384 doubles au lieu de reconstruire les 16 384 doubles de B. La détection lit toujours les entrées et le calcul des colonnes nécessite encore une conversion complète de A. Le budget d’admission, le plafond de seize lignes dispersées et le repli vers le produit général restent inchangés.

Le panneau de colonnes rassemble désormais uniquement les colonnes utiles et complète par des zéros. Le noyau SIMD128 par blocs de quatre utilise un panneau de quatre quand une à quatre colonnes changent et que le nombre de lignes de A est multiple de quatre. Le natif garde huit colonnes afin d’éviter un changement d’algorithme de réduction pour les panneaux étroits. Aucun seuil de parallélisme n’est déplacé.

## Transformées spectrales

Pour les vecteurs partagés de longueur puissance de deux entre 1 024 et 32 768, la [voie complexe et inverse](../core/src/fourier.rs) transmet directement les données en lecture seule au plan RustFFT. À 4 096 points, cela retire une copie explicite de 64 Kio avant la transformée. La bibliothèque peut utiliser sa propre mémoire temporaire. Le plan conserve cet espace pour les appels suivants. La voie réelle directe garde sa décomposition par paires et les tailles impaires conservent le choix de la 0.56, notamment sur ARM64.

Sur un axe non contigu, l’IFFT divise désormais les groupes de quatre séries dans le tampon de travail après transformation. Pour les séries unitaires restantes, la division se fait lors de l’écriture de la sortie. Il n’y a plus de passe de normalisation sur le tableau complet dans ce cas. L’ordre de division par axe reste inchangé.

## Contrôles reproductibles

Depuis `core`, exécuter les tests suivants.

```sh
cargo test --lib paired_edits_preserve_verified_rhs_even_on_rejection
cargo test --lib simultaneous_edits
cargo test --lib prepared_left
cargo test --lib power_of_two_immutable_matches_in_place_bits
cargo test --lib strided_inverse_preserves_division_order_across_pages
cargo test --lib grouped_rows_and_tail_match_dft_on_each_page
```

Le test des deux opérandes compare six mises à jour successives à un produit complet rectangulaire. Il contrôle l’adresse et le contenu du tampon de droite ainsi que les refus après modification complexe de A ou NaN dans B. Les tests FFT comparent les bits de chaque composante au chemin en place, vérifient la conservation des données source et couvrent des axes de plusieurs pages avec et sans groupes complets. La DFT indépendante de longueur 19 complète la vérification de l’algorithme.

Les réductions de copies et les seuils décrits ici sont des propriétés du code. Leur effet sur les latences doit être vérifié par édition, sur les mêmes scénarios et les mêmes quantiles, avec les paquets extraits de la 0.56 et de la 0.57.
