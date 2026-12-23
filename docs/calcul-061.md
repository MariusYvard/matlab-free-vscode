# Blocs numériques, spectres et fenêtres · MATLAB Free 0.61.0

L’[exemple exécutable](../examples/calcul061.m) modifie des pages adjacentes d’un tableau, reconstruit un bloc à partir de ses coefficients cosinus de basse fréquence et trace un spectre centré en décibels.

## Écritures par blocs et par pages

La [0.60](calcul-060.md) avait supprimé la copie systématique de toute la matrice avant chaque édition scalaire 2D. La [sélection numérique](../core/src/script/selection.rs) applique désormais le même principe aux tableaux multidimensionnels. Le moteur résout les indices, évalue le membre droit puis valide sa forme avant de modifier la cible. Une expression peut donc lire les valeurs qu’elle s’apprête à remplacer.

```matlab
A = reshape(1:360,6,5,4,3);
B = A;
B(:,:,2:4,1) = B(:,:,1:3,1);
B(2,:,[2 4],3) = reshape(101:110,5,2);
C = B(:,end);
```

Le deuxième tableau conserve l’ordre d’origine des pages pendant la copie avec recouvrement. Le dernier indice de `B(:,end)` regroupe toutes les dimensions restantes. Les écritures avec indices répétés suivent l’ordre des colonnes et la dernière écriture à une position l’emporte.

* Une sélection conserve les indices de chaque axe. Le signe `:` se résume à la longueur de l’axe. Les dimensions contiguës se regroupent en blocs copiés ou remplis directement. Les pages de `B(:,:,2:4,1)` forment ainsi un bloc de 90 coefficients, sans tableau de 90 adresses.
* Un tableau privé conserve son allocation entre les écritures partielles. Les alias et l’instantané de la transaction restent protégés par copie à la première mutation. Une couverture intégrale ordonnée avec type inchangé peut partager le tampon du membre droit. Une lecture complète comme `B(:)` peut également conserver le tampon.
* Les petites écritures gardent les contrôles du [cache](../core/src/cache.rs), avec au plus 64 indices mémorisés. Les mises à jour plus longues invalident cet historique avant la première écriture. Un produit ultérieur retrouve alors les changements par comparaison générale.
* Un scalaire remplit toute la sélection. Pour plusieurs indices, les dimensions non unitaires doivent coïncider dans l’ordre, suivant les [règles d’affectation MATLAB](https://www.mathworks.com/help/matlab/math/detailed-rules-about-indexed-assignment.html). L’indexation linéaire accepte aussi un membre droit de même nombre d’éléments. Une erreur de sélection ou d’évaluation laisse la transaction précédente intacte.

Les limites restent de 16 dimensions et un million de coefficients par tableau. Cette version ne crée pas de dimensions par écriture au-delà des bornes et ne supprime pas de lignes par affectation de `[]`.

## Bibliothèque de calcul

| Fonctions | Usage et portée |
|---|---|
| [dct](https://www.mathworks.com/help/signal/ref/dct.html), [idct](https://www.mathworks.com/help/signal/ref/idct.html) | Transformées cosinus orthonormées, types I à IV, signaux réels ou complexes et tableaux nD. Type II par défaut. Par exemple `dct(X,[],3,'Type',4)`. La syntaxe par paire de paramètres est prise en charge. |
| [dct2](https://www.mathworks.com/help/images/ref/dct2.html), [idct2](https://www.mathworks.com/help/images/ref/idct2.html) | Matrices 2D, avec dimensions initiales ou explicites sous la forme `m,n` ou `[m n]`. Les axes trop longs sont tronqués avant le remplissage par zéros. |
| [dctmtx](https://www.mathworks.com/help/images/ref/dctmtx.html), [dftmtx](https://www.mathworks.com/help/signal/ref/dftmtx.html) | Matrices des transformées cosinus et Fourier obtenues en transformant les colonnes de l’identité. Le plafond de taille limite leur ordre à 1 000. |
| [interpft](https://www.mathworks.com/help/matlab/ref/interpft.html) | Interpolation d’échantillons périodiques régulièrement espacés. Axe explicite ou première dimension non unitaire. Le coefficient de Nyquist d’une longueur paire se partage entre fréquences opposées. |
| [fftshift](https://www.mathworks.com/help/matlab/ref/fftshift.html), [ifftshift](https://www.mathworks.com/help/matlab/ref/ifftshift.html) | La copie d’une entrée partagée place chaque bloc directement à sa position finale. Une entrée privée conserve les rotations sur place. |
| [kaiser](https://www.mathworks.com/help/signal/ref/kaiser.html), [flattopwin](https://www.mathworks.com/help/signal/ref/flattopwin.html), [nuttallwin](https://www.mathworks.com/help/signal/ref/nuttallwin.html) | Vecteurs colonnes. Le facteur de Kaiser vaut 0,5 par défaut. Les deux autres acceptent `'symmetric'` ou `'periodic'`. |
| [barthannwin](https://www.mathworks.com/help/signal/ref/barthannwin.html), [bohmanwin](https://www.mathworks.com/help/signal/ref/bohmanwin.html), [parzenwin](https://www.mathworks.com/help/signal/ref/parzenwin.html), [triang](https://www.mathworks.com/help/signal/ref/triang.html) | Fenêtres symétriques de longueur entière positive. |
| [mag2db](https://www.mathworks.com/help/signal/ref/mag2db.html), [db2mag](https://www.mathworks.com/help/signal/ref/db2mag.html), [pow2db](https://www.mathworks.com/help/signal/ref/pow2db.html), [db2pow](https://www.mathworks.com/help/signal/ref/db2pow.html) | Les conversions d’amplitude et de puissance en décibels s’appliquent aussi aux tableaux réels nD et conservent leurs dimensions. |

Le [noyau cosinus](../core/src/fourier/cosine.rs) réutilise un plan FFT et une zone de travail pour toutes les lignes d’un axe. Les types II et III se déduisent d’une permutation et de rotations complexes sur une FFT de longueur N. Le type I réfléchit les valeurs intérieures sur une longueur 2(N−1), et requiert au moins deux valeurs. Le type IV extrait les fréquences impaires d’une transformée de longueur 2N. Les calculs utilisent des doubles. Les fonctions de fenêtre ne proposent pas le paramètre de précision du résultat.

## Reproduire les contrôles

Depuis la racine du dépôt, en indiquant le chemin de la CLI dans `MFV_CLI` pour la comparaison locale.

```sh
cargo test --locked --manifest-path core/Cargo.toml --lib -- script::selection cache::tests matrix:: fourier:: signal::windows
python test/parity/blocks061.py
python test/parity/calcul061.py --numpy
```

Dans MATLAB, lancer `calcul061` depuis `test/parity` avec Signal Processing Toolbox et Image Processing Toolbox. La fonction écrit `calcul061.mat`. Ensuite, `python test/parity/calcul061.py` depuis la racine contrôle MATLAB avec NumPy et SciPy puis compare le moteur avec MATLAB. Pour rejouer le [même script](../test/parity/calcul061_cases.m) dans le worker, définir `MFV_VSIX` et le mode `MFV_EXPECT` parmi `wasm`, `native` et `auto`.

Le 23 décembre 2026, 56 tests Rust ciblés ont réussi en mode debug Windows GNU x64. Ils contrôlent notamment les adresses des tampons réutilisés, les alias, le retour arrière, les sommes cosinus indépendantes, les fréquences négatives et les valeurs de Kaiser à grand facteur. Ces contrôles ne chronomètrent ni l’interface ni le transport du worker.

Le [test des blocs](../test/parity/blocks061.py) a exécuté 300 écritures sur des tableaux de deux à cinq dimensions avec la graine 610061. NumPy applique les affectations élément par élément en ordre colonne, y compris les indices répétés. Les 3 200 valeurs finales sont identiques à celles de la CLI locale.

La CLI locale a réussi la [comparaison avec NumPy et SciPy](../test/parity/calcul061.py) sur 32 tableaux et 2 419 valeurs. L’écart absolu maximal observé est de 1,42 × 10⁻¹³. Les masques doivent coïncider exactement. Les autres sorties ont des tolérances absolue et relative de 2 × 10⁻¹¹. L’exemple a renvoyé une norme de reconstruction de 8,700345275940716. Le [contrôle MathWorks séparé](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51320476079) et les [relectures des VSIX](performances-061.md) comparent ces 2 419 éléments à MATLAB R2025b. Sous Windows, l’écart maximal sur les chemins natif, portable et automatique est de 1,279 × 10⁻¹³, arrondi par excès. La comparaison MATLAB avec NumPy et SciPy atteint 1,137 × 10⁻¹³. Ces valeurs concernent les calculs, indépendamment de la vérification des figures.
