# Calcul matriciel et FFT impaires · MATLAB Free 0.64

Le [bilan 0.63](performances-063.md) relève une hausse de P95 de 83,7 % pour le produit 384 × 64 × 32 sous Linux x64, de 27,6 % pour 32 × 32 × 32 sur Apple Silicon et de 8,9 % sur ce Mac lorsque les deux opérandes changent. Pour la FFT réelle de 1 025 points, la hausse atteint 20,8 % sous Linux x64 et 24,8 % sur Apple Silicon. Les profils proposés ici isolent le calcul du délai de communication.

## Produits après écriture

Le moteur 0.63 recalculait entièrement le produit 32 × 32 × 32 après chaque modification. Le [sélecteur de panneaux](../core/src/matrix/product.rs) accepte maintenant les matrices à partir de 32 lignes, sous les autres conditions de taille et de finitude existantes. Pour les tampons de 1 024 à 2 047 valeurs, seuls les multiples de huit deviennent admissibles à la trace. Les longueurs FFT 997 et 1 025 évitent ainsi cette allocation.

Une écriture sur une ligne de A dans le produit 32 × 32 × 32 peut se réduire à 8 × 32 × 32 termes dans le noyau natif, ou à 4 × 32 × 32 en WebAssembly SIMD. Le contrôle porte toujours sur les 1 024 valeurs de sortie. Le produit de chaque ligne parcourue garde sa dimension intérieure complète et l’ordre des opérations du noyau habituel.

Lorsque A et B changent ensemble, le moteur recalcule les lignes avec l’ancienne matrice de droite puis les colonnes avec la nouvelle matrice de gauche. Il met à jour les deux matrices réelles préparées en copiant les seules positions de la trace vérifiée, y compris les zéros signés. Sur deux matrices 128 × 128 avec trois écritures chacune dans des lignes et colonnes distinctes, cela réduit les écritures dans les panneaux existants de 768 doubles à six. Les opérations du produit sont distinctes de ces copies. Sans trace complète, le balayage et la copie des bandes restent disponibles. Les indices répétés, les modifications rétablies, les valeurs complexes et les non-finis restent contrôlés.

## Tampons réutilisables

Le [cache](../core/src/cache.rs) peut conserver les anciennes allocations d’une entrée FFT ou d’un opérande gauche, d’un opérande droit et du résultat du produit. Leurs plafonds respectifs sont de 32 768, 16 384 et 16 384 coefficients complexes, soit **1 Mio supplémentaire au maximum par session** pour les données. Les réserves de sortie FFT de la [0.63](calcul-063.md) restent séparées.

Le moteur résout l’indice et le membre droit avant d’emprunter une allocation pour une écriture scalaire. Le [tampon](../core/src/matrix/buffer.rs) vérifie que la réserve a la même longueur et n’a plus aucun autre propriétaire. Il recopie toute la source encore publiée avant d’écrire. Une ancienne référence faible ne peut pas certifier la nouvelle génération. Cette stratégie économise des allocations, tout en conservant la copie requise pour un retour arrière. Un alias externe, une taille incompatible ou le dépassement d’une borne empêchent la réutilisation.

Dans le cas 384 × 64 × 32, les données de A et du résultat occupent respectivement 384 et 192 Kio. Les tests comparent les adresses de deux générations successives et le contenu du produit complet. Ils simulent aussi une erreur après le calcul puis reprennent depuis l’espace publié.

## Profil à stratégie imposée

Depuis la racine du dépôt, ces commandes rejouent les deux profils indépendants des produits. La suite ordinaire ne lance aucun chronométrage.

```sh
cargo test --locked --release --manifest-path core/Cargo.toml --lib profile_plans_062 -- --ignored --nocapture > plans062.log
cargo test --locked --release --manifest-path core/Cargo.toml --lib profile_plans_064 -- --ignored --nocapture > plans064.log
grep -E '^(m,k,n,edits,|[0-9]+,)' plans064.log > plans064.csv
```

Le [profil 064](../core/src/matrix/product/profile062.rs) traite 32 × 32 × 32, 128 × 128 × 128 et 384 × 64 × 32 avec une puis trois écritures. Il conserve 240 passages après 20 échauffements par scénario, soit 1 440 enregistrements. La préparation des panneaux et des données précède le chronomètre. Le champ `first` fait tourner la première stratégie entre le balayage (0), la trace (1) et le recalcul complet (2).

Le profil vérifie explicitement la présence de la trace pour le chemin tracé et son absence pour le balayage. Il mesure la détection des lignes et des colonnes par lots de 16 appels. Les colonnes `left_*` traitent A seul et les colonnes `refresh_*` les deux opérandes. Les deux parties de chaque coefficient sont comparées bit à bit au produit complet, échauffements inclus. Ce test isole les noyaux de calcul. L’emprunt des tampons par une session, le passage par Node et l’interface de VS Code ont des coûts distincts.

## Profil des FFT de 997 et 1 025 points

```sh
cargo run --locked --release --manifest-path core/Cargo.toml --example fft064 -- 1200 > fft064.csv
```

Le [banc FFT](../core/examples/fft064.rs) génère des fractions à dénominateur puissance de deux pour éviter que la bibliothèque trigonométrique de l’hôte ne modifie les entrées. Après 30 échauffements, il conserve 1 200 mesures pour chaque longueur et chaque type, réel ou complexe. Le premier mode tourne entre calcul sur place, lecture immuable et exécution dans une session Rust. Les 4 800 lignes de données conservent les temps en nanosecondes.

| Mesure | Interprétation |
|---|---|
| `prepare_ns` | Assemblage des parties réelles et imaginaires dans le vecteur d’entrée. |
| `scatter_ns`, `gather_ns` | Contre-épreuve séparée des [permutations de quatre voies](../core/src/fourier/lanes.rs) employées pour les axes non contigus. La FFT d’un vecteur contigu ne paie pas ces deux coûts. Les permutations internes à RustFFT restent incluses dans ses temps de calcul. |
| `copy_in_ns`, `inplace_ns`, `immutable_ns` | Copie avant calcul sur place, calcul sur place seul et calcul immuable vers un autre tampon. Les plans sont réutilisés et leurs tailles d’espace temporaire sont indiquées en octets. |
| `copy_out_ns` | Séparation du résultat en deux plans réels dans des tableaux préalloués. |
| `session_ns` | Modification scalaire, affectation FFT et production de la réponse par `Session::run`. Ce temps inclut l’interpréteur, indépendamment des autres colonnes. |
| `different_components`, `max_abs_diff` | Nombre de parties réelles ou imaginaires différentes et maximum des écarts absolus entre les deux méthodes RustFFT sur le même hôte. |
| `input_tag`, `output_tag` | Repères déterministes sur les bits des entrées et sorties. Ils facilitent le rapprochement de deux compilations, sans remplacer la comparaison des coefficients. |

Le choix de la 0.63 reste inchangé pour ces longueurs impaires. Sur ARM64, le moteur utilise le plan sur place. Les autres architectures emploient l’entrée immuable. Le banc compare chaque partie de la réponse de session à la méthode sélectionnée. Toute différence de bit interrompt le test. Un éventuel écart avec l’autre méthode est rapporté séparément. La confrontation de deux compilateurs Apple nécessite d’exécuter leurs binaires sur le même Mac et de consigner leurs versions et options respectives.

## Contrôles fonctionnels

```sh
cargo test --locked --manifest-path core/Cargo.toml --lib -- cache:: matrix:: script::selection fourier::
```

Les [tests de réutilisation](../core/src/cache/recycle064.rs) couvrent les trois formes du profil, l’écriture des deux opérandes, les sorties conservées, les entrées FFT impaires, les alias et l’annulation après un calcul. Le [banc 0.63](../core/examples/fft063.rs) reste utilisable pour compter les demandes d’allocation à 997 et 4 096 points.

Le profil matriciel forcé exécuté localement en mode debug a validé les six scénarios, soit 1 440 enregistrements et 120 échauffements. Les produits obtenus par balayage et par trace correspondent bit à bit au calcul complet, pour les modifications de A seul comme pour celles de A et B.

Le 23 décembre 2026, le contrôle court de `fft064` en mode debug Windows GNU x64 a produit 48 enregistrements, soit 12 passages après 30 échauffements par scénario. Les sorties de session concordent bit à bit avec la méthode sélectionnée. Les deux méthodes RustFFT donnent aussi les mêmes composantes sur ces entrées et cette machine. Pour 997 points, chaque plan demande 65 536 octets d’espace temporaire. Pour 1 025 points, le plan sur place demande 16 400 octets et le plan immuable 19 680. Ces chiffres ne préjugent pas des durées en mode optimisé ni des différences entre compilateurs Apple.
