# MAT v7.3 et propriétés des classes en 0.58

## Conserver une matrice creuse

1. Dans un dossier de confiance, lancer **MATLAB: Explorer un fichier MAT par pages** et choisir [data057.mat](../test/fixtures/data057.mat). La commande accepte aussi des fichiers de moins de 32 Mio.
2. Sur `Z057`, cliquer sur **Exporter la variable creuse (.mat v7.3)**. La sélection des lignes et colonnes sert à la pagination et à l’import dense. L’export prend la variable entière.
3. Choisir un **nouveau fichier local** avec l’extension `.mat`. Ouvrir la copie avec la même commande. À la ligne 10 et à la colonne 7, on doit lire `7-7i`.

La [lecture CSC](../extension/src/HdfSparse.ts) valide les pointeurs de colonnes et les indices de lignes avant l’écriture. L’[écrivain](../extension/src/MatSparseWriter.ts) conserve le nom, les dimensions, les indices et les valeurs de la variable choisie. Il produit un fichier non compressé contenant une seule matrice. La mémoire de ce chemin dépend du nombre de colonnes et de coefficients stockés. Aucune matrice dense ni variable de session n’est créée. Le bouton d’import en double précision conserve le comportement de la [0.57](donnees-057.md).

La boîte de dialogue native fournit le chemin de destination. La création exclusive refuse un fichier existant, y compris si l’utilisateur sélectionne la source. Une modification détectée de la source, une annulation avant écriture ou une perte de confiance avant l’enregistrement interrompent l’export. Une panne pendant l’écriture peut laisser un nouveau fichier incomplet. Les fichiers d’origine sont ouverts en lecture seule.

### Périmètre

- Groupes creux CSC reconnus par le lecteur v7.3, doubles réels ou complexes et logiques. La sélection est limitée à une variable, 65 535 colonnes, 65 536 coefficients stockés et au budget global de lecture de 2 Mio. Le budget peut être atteint avant l’un des autres plafonds.
- Le format de sortie utilise un bloc utilisateur de 512 octets, un superbloc HDF5 v0, des groupes avec tables de symboles v1 et des vecteurs contigus. Les indices `ir` et les pointeurs `jc` sont des entiers non signés de 64 bits. Les complexes utilisent deux champs `real` et `imag`. Les matrices entièrement nulles conservent uniquement `jc`. Voir la [spécification HDF5](https://support.hdfgroup.org/documentation/hdf5/latest/_f_m_t11.html) et les [versions de fichiers MAT](https://www.mathworks.com/help/matlab/import_export/mat-file-versions.html).
- L’export reste limité aux matrices creuses compatibles. Il n’archive ni les autres variables ni les attributs personnalisés du fichier source. L’écriture générale de structures, cellules et tableaux multidimensionnels reste hors périmètre. L’import en mémoire de calcul comme objet creux n’est pas proposé par cette commande.

### Contrôles

Le 22 décembre 2026 sous Windows, le lecteur HDF5 indépendant h5py a relu cinq exports, dont un tableau logique, une matrice complexe, une source gzip et la matrice nulle synthétique de 1 000 000 000 × 3. La dernière est stockée avec quatre pointeurs nuls. Le contrôle a examiné les attributs et les vecteurs, sans allocation d’un tableau dense.

La [copie complexe](../test/fixtures/sparse058.mat) de 3 248 octets provient de la variable `Z057` du fichier `data057.mat` créé par [MATLAB R2025b en 0.57](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51038226842). Le test [data048.cjs](../extension/test/data048.cjs) la reproduit à l’octet près depuis le jeu synthétique indépendant. SHA-256 `f08417a61cbb77b158e7df823a547a9178099a15fcecd28e2331026ce18d18e9`. Le [script de référence](../test/parity/reference.m) demande à MATLAB de la charger et de vérifier `issparse`, la présence du plan imaginaire et l’égalité exacte. Le [contrôle 0.58](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51058692309) a réussi sous MATLAB R2025b Update 7. Le chargement de cette copie complexe y est vérifié. Les quatre autres variantes examinées avec h5py restent à tester dans MATLAB.

## Propriétés de classes

Ouvrir [main058.m](../examples/project058/main058.m) dans le dossier du projet. F12 et le survol de `probe.Gain` ciblent [Probe058.m](../examples/project058/Probe058.m). Cette propriété possède un accès public en lecture et un accès privé en écriture. La complétion après `probe.` inclut les propriétés lisibles et les constantes. Après `Probe058.`, seule la constante `Unit` de cet exemple est proposée. Les propriétés protégées ou masquées sont exclues.

La navigation reprend l’inférence linéaire et l’héritage simple de la [0.56](donnees-056.md). Les classes doivent être résolues dans les dossiers de recherche pris en charge. La lecture porte sur des déclarations simples, une par ligne. Le fournisseur ne valide pas les affectations aux propriétés, ne renomme pas les membres et ne donne pas de sémantique d’exécution générale à `classdef`.

L’analyse statique de trois fichiers réels de Chebfun a retrouvé huit propriétés publiques. Les préfixes des SHA Git des fichiers consultés sont `bf12e75d` pour [deltafun](https://github.com/chebfun/chebfun/blob/master/@deltafun/deltafun.m), `939442c2` pour [classicfun](https://github.com/chebfun/chebfun/blob/master/@classicfun/classicfun.m) et `7b218349` pour [singfun](https://github.com/chebfun/chebfun/blob/master/@singfun/singfun.m). Seul `classOutline` a été exécuté sur les textes. Le code tiers n’est ni exécuté ni distribué. La résolution des dossiers `@classe` et le fonctionnement du projet Chebfun complet restent à qualifier.

Dans `extension`, la commande suivante a réussi 58 tests locaux, avec une doublure VS Code pour les fournisseurs de navigation et la sélection du fichier de destination.

```sh
node --test test/navigation.cjs test/data048.cjs test/hdf049.cjs test/mat049.cjs
```
