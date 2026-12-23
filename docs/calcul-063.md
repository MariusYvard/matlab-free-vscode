# FFT, produits incrémentaux et écritures de blocs · MATLAB Free 0.63

Le [bilan 0.62](performances-062.md) signale un écart sur les FFT de 4 096 points dont le sens change selon l’ordre des appels Node. Il relève aussi des P95 plus longs pour les écritures de blocs WebAssembly et une petite hausse sur le produit après édition simultanée des deux opérandes sur Apple Silicon. Les changements et les mesures ci-dessous séparent le calcul, les copies de tableaux et la conservation des résultats.

## FFT et sorties conservées

Une session peut exécuter une boucle où le résultat précédent sert de témoin.

```matlab
t = 0:4095;
x = sin(t/31) + 1i*cos(t/17);
answer = fft(x);
saved = answer;
x(1) = 2;
answer = fft(x);
```

Pendant une nouvelle affectation, l’espace de travail publié peut encore détenir les deux résultats précédents. Le [cache de session](../core/src/cache.rs) accorde un tour supplémentaire au plus ancien tampon, afin de le récupérer quand cette référence disparaît. Il réemploie exclusivement une sortie détenue par le cache seul, après vérification de sa capacité. Un alias externe, une entrée qui est elle-même un ancien spectre ou une taille incompatible empêchent sa réutilisation.

Le cache conserve jusqu’à deux sorties retirées pour une capacité cumulée maximale de 32 768 coefficients complexes, soit 512 Kio de données. Le plafond de la 0.62 reste inchangé. Pour deux résultats à 16 385 coefficients, le second emplacement est donc indisponible. Le résultat courant et les espaces de travail des plans FFT sont comptés séparément.

* Une mise à jour réelle sur un vecteur court déjà classé réel conserve ce classement. Les longueurs de 256 à 2 047 en bénéficient, dont 997. Elles restent hors du mécanisme de trace des produits.
* Quand le [noyau](../core/src/fourier/kernel.rs) connaît le caractère réel du tampon partagé, il assemble les paires en contrôlant toujours la finitude. Les valeurs complexes tardives invalident ce classement. Dès 1 024 points, le [chemin vectoriel](../core/src/fourier.rs) peut utiliser la moitié libre de la sortie comme espace temporaire et écrire les composantes symétriques pendant la recombinaison.
* Un nouveau tampon pour une FFT complexe nécessitant une entrée mutable peut partir directement d’une copie des échantillons. Ce chemin concerne notamment le plan de longueur impaire sur ARM64. Les choix de plans immuables et la normalisation de la transformée inverse restent inchangés.

## Produits après modification

Les [mesures 0.62](performances-062.md#détection-des-modifications-de-matrices) placent la trace devant le balayage et le calcul complet sur les six formes testées par machine native. La version 0.63 conserve la priorité de la trace quand elle est exhaustive et que le cache connaît les valeurs précédentes comme réelles et finies.

Pour les lignes de A, la [sélection du produit](../core/src/matrix/product.rs) contrôle désormais chaque coefficient indiqué par la trace. Une ancienne lecture de huit voisins pouvait être répétée jusqu’à huit fois pour des écritures contiguës. Les masques comptent une seule fois les lignes modifiées. Le contrôle des parties imaginaires, des zéros signés et des valeurs non finies continue pour chaque écriture, même dans une ligne déjà marquée. En cas de provenance insuffisante, le moteur balaie les blocs de huit coefficients.

Le choix entre bandes contiguës et lignes rassemblées tient compte du remplissage. Si au moins la moitié d’un panneau peut être complétée par des zéros, seules les lignes demandées sont chargées et restituées, même quand les deux méthodes occupent autant de bandes. La dimension intérieure est parcourue en entier. Au-delà de 32 lignes distinctes ou de 16 colonnes, le produit complet reste nécessaire. Les bornes relatives à la forme peuvent l’imposer plus tôt.

En [WebAssembly SIMD](../core/src/matrix/tiles.rs), un produit de largeur ou de hauteur quatre lit les deux opérandes directement. Pour une seule bande de quatre colonnes sur une matrice gauche 384 × 64, cela évite de réorganiser 24 576 doubles, soit 192 Kio, et de créer le tampon de droite de 2 Kio. Les quatre accumulateurs suivent le même ordre de multiplication et d’addition que dans le noyau général.

## Écritures par blocs

Lorsqu’un tableau partagé reçoit de grands blocs disjoints et croissants, le [moteur d’affectation](../core/src/script/selection.rs) construit la copie détachée en alternant les portions inchangées avec les nouvelles valeurs. Il évite la copie préalable des éléments à écraser. Ce choix s’applique à des blocs d’au moins 16 coefficients couvrant au moins un quart de la cible, après les écritures courtes de 64 coefficients au plus. Les indices inversés ou répétés suivent l’ordre d’affectation normal. Les [tampons](../core/src/matrix/buffer.rs) privés restent modifiables sur place.

## Reproduire les mesures

Depuis la racine du dépôt, ces commandes exécutent les tests, le profil des produits et le nouveau banc FFT.

```sh
cargo test --locked --manifest-path core/Cargo.toml --lib -- cache::tests matrix:: script::selection fourier::
cargo test --locked --manifest-path core/Cargo.toml --release --lib profile_plans_062 -- --ignored --nocapture
cargo run --locked --manifest-path core/Cargo.toml --release --example fft063 -- 1200 > fft063.csv
```

Le [banc Rust](../core/examples/fft063.rs) utilise les plans du moteur et l’API publique de session. Le script peut aussi être compilé dans la révision 0.62 en y copiant ce seul exemple. Les longueurs 997 et 4 096 sont testées avec des données réelles puis complexes. Chaque scénario comporte 30 échauffements puis 1 200 mesures par mode. Le premier mode tourne à chaque passage. Le CSV contient 14 400 lignes de données.

| Mode | Travail chronométré |
|---|---|
| `kernel` | Transformation seule, entrées et sorties déjà allouées, plan réutilisé. Le signal réel de 4 096 points est validé pendant le regroupement des paires. |
| `session` | Appel Rust à `Session::run` avec `saved=keep`, modification de la première valeur, FFT, affectation et construction de la réponse. |
| `held` | Même séquence avec `saved=answer`. Le résultat précédent reste disponible et le témoin est contrôlé à chaque passage. |

Le champ `ns` contient la durée en nanosecondes. L’allocateur de l’exemple compte toutes les demandes d’allocation ou réallocation du processus dans l’intervalle et additionne les tailles demandées dans `requested_bytes`. Une réallocation compte pour sa nouvelle taille complète. Ces nombres ne donnent ni la mémoire résidente ni la mémoire encore vivante. L’instrumentation ajoute un coût aux allocations. Le chargement, la préparation des chaînes et les lectures binaires des réponses restent hors chronomètre.

Chaque passage compare les bits des parties réelles et imaginaires des deux réponses avec ceux du noyau direct et vérifie le témoin précédent. Une différence arrête le banc. La comparaison entre paquets, les pauses de Node et le délai d’affichage dans VS Code relèvent des campagnes distinctes.

Le 23 décembre 2026, 63 tests Rust ciblés ont réussi en mode debug Windows GNU x64, avec le profil de durée exclu de la suite ordinaire. Le contrôle court du banc FFT a produit 60 lignes après échauffement, soit cinq passages pour chaque combinaison, sans divergence bit à bit. Le noyau direct n’a demandé aucune allocation mesurée. Les deux modes de session ont demandé 67 allocations à 997 points et 73 à 4 096 points. Dans ces essais, conserver le résultat précédent ajoute 64 octets demandés. Ces vérifications en mode debug ne permettent pas de conclure sur l’évolution des temps entre versions.
