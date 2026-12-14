# Moteur Rust de MATLAB Free

Le moteur est une implémentation indépendante de calcul matriciel. Le même code Rust s'exécute dans le binaire `mfv-core` et dans le module WebAssembly du VSIX. Le module reçoit du texte ou des octets et renvoie des données. Dans VS Code, les calculs sont sérialisés dans un worker Node. Les sessions Rust et Octave ne partagent aucune variable.

## Scripts

```matlab
A = [3 1; 1 2];
b = [9; 8];
x = A\b
disp(A(:,end))
v = zeros(1,5);
for k = 1:5
    v(k) = k^2;
end
plot(v)
```

- Les tableaux denses non vides sont stockés en colonnes. Les indices commencent à 1. Les sélections comprennent `A(:)`, `A(i,j)`, `end`, les vecteurs d'indices et les intervalles décroissants. Les affectations indexées nécessitent une matrice déjà dimensionnée.
- Le langage inclut les commentaires `%`, les continuations `...`, la suppression d'affichage par point-virgule, les blocs matriciels, `for` sur un vecteur ligne, `while`, `if/else` à condition scalaire et `clear`. Une erreur annule les affectations du bloc soumis. Le numéro de ligne est relatif au texte exécuté.
- Le calcul comprend les quatre opérations, les divisions gauche et droite sur matrices carrées, les puissances matricielles entières de −64 à 64, les opérateurs élément par élément, la transposition, les comparaisons numériques et l'expansion des dimensions unitaires.
- Fonctions disponibles selon leur signature courante dans [matrix.rs](../core/src/matrix.rs) — `linspace`, `zeros`, `ones`, `eye`, `reshape`, `size`, `length`, `numel`, `inv`, `transpose`, `sum`, `mean`, `prod`, `std`, `min`, `max`, `norm` vectorielle, `norm2`, `distance_points`, `sin`, `cos`, `tan`, `exp`, `sqrt`, `abs`, `log`, `log10`, `round`, `floor`, `ceil`. Les deux fonctions géométriques reprennent le comportement des helpers du dépôt.
- `disp` affiche un aperçu de 12 lignes et 10 colonnes. `plot(y)` et `plot(x,y)` produisent des séries de points, tracées par VS Code. La CLI affiche uniquement la sortie texte.
- Limites actuelles — chaînes de caractères, fonctions définies par l'utilisateur, classes, tableaux vides, indexation logique, nombres complexes, scripts multi-fichiers, appels de fichiers depuis le langage et opérations propres aux toolboxes. Les comparaisons renvoient des nombres. Les erreurs numériques et les matrices mal conditionnées peuvent donner des résultats différents de MATLAB. Pour les données importantes, conservez vos originaux et vérifiez les résultats.

## Formats

| Fonction | Périmètre |
|---|---|
| MAT v4 | Stockages IEEE little et big endian. Matrices numériques réelles, métadonnées partielles des autres tableaux. |
| MAT Level 5 | Lecture v6 et v7, éléments compacts et blocs zlib. Matrices numériques et logiques converties en double. Les entiers 64 bits au-delà de ±2⁵³ sont écartés. |
| MAT v7.3 | [hdf5-pure](https://github.com/CramBL/hdf5-pure) lit les jeux numériques à la racine, simples, doubles, logiques et entiers jusqu'à 32 bits. Les dimensions HDF5 sont inversées pour retrouver celles de MATLAB. Les groupes, références, attributs complexes et anciens layouts demandent un traitement distinct. |
| Export | Nouvelle représentation Level 5 sans compression. Seules les matrices de la session Rust sont écrites. Aucun type ou champ exclu de l'import ne sera restauré par un export. Choisir un autre nom que le fichier source. |
| Live Script | L'archive ZIP reste en mémoire. Seul le texte des paragraphes de style `code` dans `matlab/document.xml` est extrait. Pas de rendu des contrôles, de réécriture du MLX ou d'exécution à l'ouverture. Voir les [formats décrits par MathWorks](https://www.mathworks.com/help/matlab/matlab_prog/file-format-for-live-scripts.html). |

Les limites du moteur sont de 32 Mio en entrée, 64 Mio de blocs MAT zlib décompressés, 8 Mio pour le XML du Live Script, 1 million d'éléments par matrice, 2 millions par session, 256 variables, 512 lignes pour la résolution carrée et 10 000 tours par boucle. Les courbes acceptent jusqu'à 20 000 points finis et 8 figures par appel. Au-delà de 10 secondes de calcul dans VS Code, le worker est arrêté et son espace de travail perdu. L'extension réserve l'exécution aux dossiers de confiance.

## Vérification locale

Depuis la racine, avec Rust stable, Node 24 et un Python disposant de NumPy, SciPy et h5py, exécuter les commandes suivantes.

```sh
rustup target add wasm32-unknown-unknown
cd core
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
cd ..
core/target/release/mfv-core run examples/signal.m --save sortie.mat
core/target/release/mfv-core inspect sortie.mat
python test/interop.py
cd extension
npm ci
npm test
node test/differential.cjs
npm run package
```

La commande `run` accepte aussi `--load entree.mat` et refuse d'écraser une sortie existante. Pour lire un Live Script, exécuter `mfv-core extract cours.mlx`. Pour tester les commandes VS Code, indiquer le dossier `extension` comme `--extensionDevelopmentPath` et le chemin absolu de [test/vscode.cjs](../extension/test/vscode.cjs) comme `--extensionTestsPath`, dans un profil de test sans Octave.

### Résultats locaux du 14 décembre 2026

- [Rust Anything](https://github.com/erkamyaman/rust-anything) 6.0.0 a analysé les six modules TypeScript de la révision `2c12a1f`. Les cinq modules liés à l'interface et aux processus restent en TypeScript. Le décodage des trames MFV a été isolé en Rust. Le [rejeu différentiel](../extension/test/differential.cjs) utilise directement le parseur Git de référence et le module compilé. Sur 379 découpages, 339 donnent le même résultat et 40 corrigent une coupure UTF-8 ou de délimiteur. Le test suppose un historique Git complet. Aucun score de parité MATLAB ne découle de cette analyse.
- [Interopérabilité](../test/interop.py) avec SciPy 1.18.1, NumPy 2.5.5 et h5py 3.16.0 sur Windows. Les 168 comparaisons numériques couvrent 24 paires de matrices. Sur les 93 fichiers `test*.mat` de SciPy, le lecteur renvoie un inventaire pour 93 et réexporte des valeurs vérifiées pour 22. Les autres inventaires comprennent notamment des structures, tableaux complexes et chaînes. Le fichier historique `testhdf5_7.4_GLNX86.mat` permet de voir le nom et les dimensions uniquement. Une matrice HDF5 compressée produite par h5py a été importée séparément.
- Extraction contrôlée sur [numericalErrors.mlx](https://github.com/MathWorks-Teaching-Resources/Computational-Fluid-Dynamics/blob/HEAD/FiniteDifferenceMethods/numericalErrors.mlx) et refus explicite d'un document sans code. Le code extrait peut nécessiter un autre moteur.
- Aucun test de cette version sous MATLAB propriétaire. Les comparaisons numériques n'établissent ni une compatibilité générale ni une fidélité bit à bit.
