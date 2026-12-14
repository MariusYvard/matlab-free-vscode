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
- Le langage inclut les commentaires `%`, les continuations `...`, la suppression d'affichage par point-virgule, les blocs matriciels, `break`, `continue`, `for` sur un vecteur ligne, `while`, `if/elseif/else` à condition scalaire et `clear` (espace complet ou variables nommées). Une erreur annule les affectations du bloc soumis. Le numéro de ligne est relatif au texte exécuté.
- Le calcul comprend les quatre opérations, les divisions gauche et droite sur matrices carrées, les puissances matricielles entières de −64 à 64, les opérateurs élément par élément, la transposition, les comparaisons numériques et l'expansion des dimensions unitaires.
- Fonctions disponibles selon leur signature courante dans [matrix.rs](../core/src/matrix.rs) — `linspace`, `zeros`, `ones`, `eye`, `reshape`, `size`, `length`, `numel`, `inv`, `transpose`, `sum`, `mean`, `prod`, `std`, `min`, `max`, `norm` vectorielle, `norm2`, `distance_points`, `sin`, `cos`, `tan`, `exp`, `sqrt`, `abs`, `log`, `log10`, `round`, `floor`, `ceil`. Les deux fonctions géométriques reprennent le comportement des helpers du dépôt.
- `disp` affiche un aperçu de 12 lignes et 10 colonnes. `plot(y)` et `plot(x,y)` produisent des séries de points, tracées par VS Code. La CLI affiche uniquement la sortie texte.
### Fonctions et données composées

- Les définitions locales suivent le corps du script. Chaque fonction se termine par `end`. La CLI et VS Code cherchent aussi une fonction appelée dans le fichier voisin homonyme, avec un maximum de 16 fichiers de 1 Mio chacun. Les fichiers externes doivent contenir uniquement des définitions. Aucun parcours du PATH MATLAB. Exécuter le fichier entier pour inclure ses définitions locales.
- Arguments positionnels, sorties simples et multiples, `nargin`, `nargout`, `return` et récursion jusqu'à 24 appels. Les variables locales ne modifient pas les variables de l'appelant. Un fichier définissant uniquement des fonctions ne produit pas de résultat à lui seul.
- Les structures scalaires acceptent `struct('nom',valeur)`, les champs imbriqués et `fieldnames`, `isfield`, `isstruct`. Les tableaux de cellules acceptent `cell(m,n)`, `{a,b;c,d}`, la sélection `C(:,1)`, l'accès au contenu `C{1,2}` et l'affectation dans les dimensions existantes. `cell2mat` concatène des blocs numériques compatibles. Les littéraux textuels simples et doubles sont représentés en caractères, sans classe string distincte.
- Les suffixes `i` et `j` restent imaginaires si une variable masque la constante. Utiliser `complex`, `real`, `imag`, `angle`, `abs`, `conj`, `isreal`. La transposition `'` conjugue les valeurs et `.'` les conserve. Les fonctions élémentaires, les produits et les systèmes carrés acceptent les complexes. Pour un graphique utiliser les parties réelles, imaginaires ou le module.
- [RustFFT](https://github.com/ejmahler/RustFFT) fournit les transformées. `fft` et `ifft` travaillent sur la première dimension non singleton. `fft(A,[],2)` traite chaque ligne. Un nombre de points explicite tronque ou complète par des zéros. `fft2`, `ifft2`, `fftshift` et `ifftshift` traitent les deux dimensions. L'inverse divise par la longueur de chaque axe. [Référence MATLAB](https://www.mathworks.com/help/matlab/ref/fft.html).
- Les tableaux de structures, les classes, les fonctions imbriquées, les dimensions supérieures à deux, les listes de valeurs de plusieurs cellules, les toolboxes et les tableaux vides de dimensions arbitraires restent hors périmètre. Les tests comparent des comportements précis. Les valeurs non finies et systèmes mal conditionnés peuvent diverger de MATLAB.

### Fonctions anonymes et filtrage

- `f = @(x,y) x.^2+y` capture les variables référencées par valeur. Un seul résultat, une expression et un nombre exact d'arguments sont attendus. Les références nommées comme `@sin` sont résolues dans le projet de l'appel. `feval` accepte ces fonctions. `arrayfun` et `cellfun` traitent un tableau de 10 000 éléments maximum avec des résultats numériques ou logiques scalaires de même classe. Les options supplémentaires telles que `UniformOutput` sont exclues.
- Un handle reste disponible dans la session. Si un handle subsiste, même dans une structure ou une cellule, l'export MAT échoue explicitement. Retirez la variable concernée avec `clear f` avant export.
- Les comparaisons, `true`, `false`, `logical`, `islogical`, `isfinite`, `isnan`, `isinf`, `~`, `&`, `|`, `xor`, `any` et `all` renvoient des logiques. Les opérateurs scalaires `&&` et `||` évitent l'évaluation du second opérande lorsque le premier suffit. Utilisez `double` pour convertir un masque en valeurs numériques.
- `A(A<0)=0`, `A(mask,:)` et `A(:,mask)` fonctionnent dans les dimensions existantes. Une sélection linéaire de matrice suit l'ordre des colonnes. Les sélections numériques vides sont ramenées à `[]` sans conserver leur orientation. `find` accepte jusqu'à trois sorties, une limite et la direction `first` ou `last`. `nnz` compte les valeurs non nulles. La suppression de lignes avec `A(mask,:)=[]` reste hors périmètre.

## Formats

| Fonction | Périmètre |
|---|---|
| MAT v4 | Stockages IEEE little et big endian. Matrices numériques réelles et complexes, métadonnées partielles des autres tableaux. |
| MAT Level 5 | Lecture v6 et v7, éléments compacts et blocs zlib. Matrices numériques réelles et complexes, masques logiques conservés, texte sur une ligne, cellules et structures scalaires jusqu'à 16 niveaux. Un champ illisible exclut le conteneur entier de l'import. Les entiers 64 bits au-delà de ±2⁵³ sont écartés. |
| MAT v7.3 | [hdf5-pure](https://github.com/CramBL/hdf5-pure) lit les jeux numériques à la racine, simples, doubles, logiques et entiers jusqu'à 32 bits. Les nombres complexes simples et doubles sont lus avec les deux champs HDF5 `real` et `imag`. Les dimensions HDF5 sont inversées pour retrouver celles de MATLAB. Les groupes, références, attributs complexes et anciens layouts demandent un traitement distinct. |
| Export | Nouvelle représentation Level 5 sans compression. Les matrices sont écrites en double. Les champs et cellules sont sérialisés récursivement, le texte en UTF-8. Aucun type ou champ exclu de l'import ne sera restauré par un export. Choisir un autre nom que le fichier source. |
| Live Script | L'archive ZIP reste en mémoire. Seul le texte des paragraphes de style `code` dans `matlab/document.xml` est extrait. Pas de rendu des contrôles, de réécriture du MLX ou d'exécution à l'ouverture. Voir les [formats décrits par MathWorks](https://www.mathworks.com/help/matlab/matlab_prog/file-format-for-live-scripts.html). |

Les limites du moteur sont de 32 Mio en entrée, 64 Mio de blocs MAT zlib décompressés, 8 Mio pour le XML du Live Script, 1 million d'éléments par matrice, 2 millions par session, 256 variables, 256 champs par structure, 16 384 cellules par tableau, 512 lignes pour la résolution carrée et 10 000 tours par boucle. Les courbes acceptent jusqu'à 20 000 points finis et 8 figures par appel. Au-delà de 10 secondes de calcul dans VS Code, le worker est arrêté et son espace de travail perdu. L'extension réserve l'exécution aux dossiers de confiance.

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

### Vérifications 0.8.0

- [Scénarios Rust](../core/tests/filter.rs) et [exemple](../examples/filter.m) pour les masques, la recherche d'indices, les fonctions anonymes, les branches et les boucles. Le scénario vérifie aussi la lecture après export d'un masque dans une cellule et une structure.
- Dix comparaisons supplémentaires avec NumPy et SciPy contrôlent les valeurs, l'ordre des indices et les classes logiques MAT. Les tests Node exécutent le même script dans le worker WebAssembly.
- [Contrôle du paquet](../test/check_vsix.py) après compilation avec `python test/check_vsix.py 0.8.0` depuis la racine.

### Vérifications 0.7.0 du 14 décembre 2026

- Windows, Rust 1.100.1 et Node 24. Les 15 tests Rust et les 3 tests Node passent. Le lancement du VSIX décompressé dans un profil de test VS Code vérifie les sections, sélections, courbes et appels de fonctions locales et voisines.
- [Comparaisons indépendantes](../test/interop.py) avec NumPy, SciPy et h5py. Les 168 comparaisons réelles et 72 comparaisons complexes et spectrales passent avec une tolérance absolue et relative de 1e-10 pour les calculs. Le test vérifie aussi les champs imbriqués dans des cellules et les valeurs complexes de fichiers HDF5 compressés en simple et double précision.
- Dans le corpus de SciPy 1.18.1, 93 fichiers sur 93 fournissent un inventaire et 60 contiennent au moins une variable importée, réexportée et comparée. Les 33 autres fournissent uniquement des métadonnées. Les essais ne couvrent pas tous les fichiers produits par MATLAB.
- [Signal complexe](../examples/spectrum.m) à 5 Hz. Le pic est à 5 Hz et la norme du résidu après reconstruction est inférieure à 1e-12. [Projet avec fonction séparée](../examples/measure.m) vérifié avec [bandPower.m](../examples/bandPower.m).

### Référence historique 0.6.0 du 14 décembre 2026

- [Rust Anything](https://github.com/erkamyaman/rust-anything) 6.0.0 a analysé les six modules TypeScript de la révision `2c12a1f`. Les cinq modules liés à l'interface et aux processus restent en TypeScript. Le décodage des trames MFV a été isolé en Rust. Le [rejeu différentiel](../extension/test/differential.cjs) utilise directement le parseur Git de référence et le module compilé. Sur 379 découpages, 339 donnent le même résultat et 40 corrigent une coupure UTF-8 ou de délimiteur. Le test suppose un historique Git complet. Aucun score de parité MATLAB ne découle de cette analyse.
- [Interopérabilité](../test/interop.py) avec SciPy 1.18.1, NumPy 2.5.5 et h5py 3.16.0 sur Windows. Les 168 comparaisons numériques couvrent 24 paires de matrices. Sur les 93 fichiers `test*.mat` de SciPy, le lecteur renvoie un inventaire pour 93 et réexporte des valeurs vérifiées pour 22. Les autres inventaires comprennent notamment des structures, tableaux complexes et chaînes. Le fichier historique `testhdf5_7.4_GLNX86.mat` permet de voir le nom et les dimensions uniquement. Une matrice HDF5 compressée produite par h5py a été importée séparément.
- Extraction contrôlée sur [numericalErrors.mlx](https://github.com/MathWorks-Teaching-Resources/Computational-Fluid-Dynamics/blob/HEAD/FiniteDifferenceMethods/numericalErrors.mlx) et refus explicite d'un document sans code. Le code extrait peut nécessiter un autre moteur.
- Aucun test de cette version sous MATLAB propriétaire. Les comparaisons numériques n'établissent ni une compatibilité générale ni une fidélité bit à bit.
