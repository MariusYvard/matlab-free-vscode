# Produits denses en 0.56.0

## Deux opérandes variables

Pour un produit `C=A*B`, modifier la ligne *i* de A et la colonne *j* de B change au plus la ligne *i* et la colonne *j* de C. Leur intersection doit inclure les deux modifications. La 0.55 repassait au calcul complet lorsque les deux entrées changeaient.

Le [cache de session](../core/src/cache.rs) prépare désormais une copie détachée du résultat précédent. Le premier passage recalcule les colonnes touchées avec **les deux nouvelles entrées**. Le second recalcule les lignes touchées avec B actualisée, y compris les intersections. Chaque produit scalaire est refait en entier, avec le noyau réel habituel. Aucun écart d'arrondi ne s'accumule par addition d'incréments successifs. Le résultat précédent reste intact si un passage refuse ses entrées. Le cache ne retient la nouvelle version préparée de B qu'en cas de succès.

Lorsque seule B change, A peut être un autre tampon de contenu identique. Après contrôle des dimensions et du type logique, le cache accepte deux références au même tampon vivant ou compare les bits des coefficients. La mutation d'un alias détache sa copie.

Après une première modification admissible des colonnes, le moteur conserve la version réelle préparée de A. Tant que A est identique, la comparaison de B permet de ne revalider que les colonnes modifiées. L’ancienne matrice de droite et A ont déjà été contrôlées dans leur intégralité. Un changement de ligne ou un nouveau produit complet invalide cette préparation. Les deux côtés préparés ne sont jamais conservés ensemble entre deux appels. La copie de gauche occupe huit octets par coefficient tant qu’elle reste admissible. Le test Rust `prepared_left_is_invalidated_by_row_edits_and_nonfinite_columns` vérifie la réutilisation de la même allocation, le changement de sens et le retour au calcul général pour Inf et NaN.

## Domaine des noyaux

| Condition | 0.55 | 0.56 |
|---|---|---|
| Lignes isolées de A, B fixe | Jusqu'à huit bandes disjointes | Jusqu'à seize bandes disjointes, deux panneaux de huit lignes au maximum pour les lignes dispersées |
| Bandes entières de huit lignes | Quatre bandes au plus, au plus la moitié de A | Inchangé |
| Colonnes de B | Huit au plus, même tampon de A | Huit au plus, A identique ou mise à jour des lignes admissible |
| Changements simultanés | Produit complet | Copie de travail puis deux passages, sinon produit complet |

Les [noyaux](../core/src/matrix/product.rs) exigent des valeurs finies et réelles. Les chemins combinés demandent au moins 64 lignes de A, une dimension intérieure et un nombre de colonnes de B d'au moins 32, tous multiples de huit. Le contrôle par blocs conserve les zéros signés. Un changement de forme, des valeurs complexes ou non finies peuvent obliger à repasser au produit général. Le cache dense borne l'admission par la somme des longueurs de A, de B et de `max(lignes(A),colonnes(A))*colonnes(B)`, limitée à 196 608 coefficients pour un produit. Les carrés de plus de 256 lignes sortent donc de ce cache.

Le noyau natif délègue le produit réel à nalgebra. Pour les produits de 64 colonnes ou plus, il peut utiliser jusqu'à quatre tâches à partir de 12 millions de multiplications sous Windows et 24 millions ailleurs. Le portable garde le noyau SIMD128 par blocs de quatre quand les dimensions conviennent. Aucun nouveau seuil de parallélisme, chemin GPU ou changement pour la SVD, les solveurs et les matrices creuses n'est induit par les panneaux.

## Vérification et point de bascule

Depuis `core`, exécuter `cargo test --lib simultaneous_edits`, `cargo test --lib sparse_edits` et `cargo test --lib dense_edits`. Le nouveau cas couvre seize bandes sur un produit 136 × 72 par 72 × 80, puis des mises à jour successives, les alias, Inf, NaN, une composante imaginaire et un changement de dimensions.

Depuis la racine, utiliser deux répertoires extraits contenant chacun `extension/out`, sur la même machine.

```sh
node test/perf/kernels056.cjs native vsix055 vsix056 100 > native.json
node test/perf/kernels056.cjs wasm vsix055 vsix056 100 > wasm.json
```

Le [banc indépendant](../test/perf/kernels056.cjs) alterne l'ordre des versions à chaque tour et garde les mesures après cinq préchauffages. Les chronos en millisecondes incluent l'interpréteur, les écritures et le retour de la commande, avec les tubes en natif et l'ABI directe en WebAssembly. La récupération de la matrice, le contrôle du format, des valeurs finies et de l'égalité intégrale entre versions se font hors chrono. Un échec interrompt le banc. Les séries comprennent les quantiles interpolés P50, P90, P95, P99, le maximum et les temps bruts. Un P99 sur peu de tours reste descriptif.

Les paires `rows-N-auto` et `rows-N-full` modifient N lignes dispersées d'un carré de 128, avec les mêmes affectations. Le témoin calcule un produit de 16 × 16 hors chrono avant chaque tour pour évincer l'unique entrée dense. Les deux séries doivent rendre le même condensat. L'éviction modifie aussi le partage des tampons et la pression mémoire. La comparaison porte donc sur deux parcours de session complets. Les séries sont successives et le renversement de leur ordre n'est pas automatique. Le plafond de seize lignes dispersées est un choix de mémoire et de travail borné. À partir de 24 lignes dispersées sur seize bandes, les deux parcours du banc refont le produit entier. Un écart à ces tailles ne prouve aucun avantage incrémental.

Les autres témoins sont `position-*`, `seed-56`, `column`, `columns`, `both`, `dense` et `shape-*`. Le produit général conserve la barrière de 50 millions de multiplications. Les tailles 384, 512 et 1024 sont mesurées en N × 64 par 64 × 32. Elles ne constituent pas une mesure de carrés de même ordre.


## Contrôle de sensibilité

Le premier lot de la 0.56 sans conservation de A préparée a donné des médianes plus lentes sur les trois colonnes dans les 18 comparaisons directes de 1 000 mesures. La médiane des deltas était de +5,6 % avec les tubes Windows, +6,1 % avec WebAssembly et +8,0 % avec les tubes à compilation GNU identique. Ce constat a motivé la correction. Les résultats du dernier lot sont dans le [bilan des performances](performances-056.md).

Pour refaire ce contrôle hors CI, définir `MFV_COLUMN_TRIAL=1` pour les seuls processus [Python](../test/perf/pipes051.py) et [Node](../test/perf/direct054.cjs). Passer les deux répertoires extraits, puis permuter leur ordre au passage suivant. Ce mode utilise seulement les cas à trois bandes et trois colonnes. Le banc complet et ses comparaisons strictes restent le mode par défaut.
