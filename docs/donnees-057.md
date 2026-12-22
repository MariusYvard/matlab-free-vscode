# Données MATLAB et navigation en 0.57

## Explorer les structures

Faites un clic droit sur un fichier local dans l’explorateur de VS Code et choisissez **MATLAB: Explorer un fichier MAT par pages**. La commande accepte aussi les petits fichiers et ne charge rien dans la session avant une demande d’import. Pour les fichiers de plus de 32 Mio, l’éditeur ouvre directement ce navigateur. Si le fichier change pendant sa consultation, ouvrez-le à nouveau avant de demander une autre page.

Le navigateur local des MAT de plus de 32 Mio reconnaît les groupes HDF5 v1 de type MATLAB `struct`. Une structure scalaire décrit ses champs par nom, type et dimensions. Par exemple, `{config {gain single [1×1]}, samples double [2×3]}` indique un réglage imbriqué et une matrice de mesures. Un champ inconnu est signalé par `?`. Pour un tableau de structures, chaque emplacement de la grille décrit les cibles des références HDF5 des champs. Les champs doivent partager la même forme 2D. Les structures sont en lecture seule.

Les limites des [cellules de la 0.56](donnees-056.md) restent applicables. Le lecteur accepte jusqu’à huit zones d’en-tête sans chevauchement, quatre niveaux de groupes et 128 champs cumulés par requête. Les cycles de groupes sont rejetés. Aucun lien externe n’est suivi. Les types opaques, les classes MATLAB générales, les références de régions et les groupes HDF5 récents sans table de symboles v1 restent hors couverture.

## Lire une fenêtre de matrice creuse

Les groupes CSC pris en charge ont un attribut `MATLAB_sparse` uint64, des pointeurs de colonnes `jc`, des indices de lignes `ir` et un vecteur `data`. Les valeurs reconnues sont les doubles réels ou complexes et les logiques. Pour les matrices nulles, MATLAB peut n’écrire que `jc`. Les vecteurs 1D peuvent être compacts, contigus ou découpés en blocs, y compris DEFLATE simple.

Le lecteur vérifie les extrémités de `jc`, la monotonie de la fenêtre demandée et les indices strictement croissants dans chaque colonne lue. La vérification est locale aux colonnes demandées. L’import crée une **matrice dense** de la taille demandée. Il conserve les deux plans des données complexes. Les valeurs logiques deviennent des doubles. Les formulaires refusent un nom déjà pris et les structures ne proposent pas de commande d’import.

La matrice complète n’est jamais densifiée pour produire un aperçu. Une requête traite au plus 65 536 coefficients stockés dans les colonnes choisies, même si les lignes demandées sont moins nombreuses. Les plafonds de la sélection sont de 8 192 lignes, 512 colonnes et 65 536 cases, avec 2 Mio de lectures cumulées, 64 Kio par lecture et 2 Mio de blocs décompressés. Si une colonne trop dense dépasse le budget, la fenêtre reste indisponible.

## Reproduire les contrôles

Depuis la racine, après installation des dépendances de développement de l’extension, lancer les commandes suivantes.

```sh
node extension/test/data057.cjs test/fixtures
cd extension
node --test --test-name-pattern "classes •|MAT 7.3" test/navigation.cjs test/data048.cjs test/hdf049.cjs
```

Le 22 décembre 2026 sous Windows, les 14 cas ciblés ont réussi. Les [données synthétiques CSC](../test/fixtures/data057.py) couvrent notamment les valeurs réelles, complexes et logiques, les blocs gzip, l’import d’une plage et les indices corrompus. Les [structures et la matrice nulle synthétiques](../test/fixtures/arrays057.py) couvrent la pagination, y compris la dernière case d’une matrice de 1 000 000 000 × 3, avec moins de 8 Kio lus. Les générateurs h5py utilisent la création exclusive. Pour régénérer les données, copier les scripts dans un dossier vierge.

Le [générateur MATLAB](../test/parity/reference.m) crée indépendamment `data057.mat`. Le contrôle `node extension/test/data057.cjs test/parity` vérifie les champs, les valeurs finales, les deux plans des plages importées et l’empreinte du fichier. La [CI MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51038226842) et sa relecture Windows ont réussi sur le même fichier, SHA-256 `583ce938fd374818774d88753cbd3c2f919fdc231ed84d630cb5ed39db2f35d7`. Dans VS Code sous Windows, le navigateur du VSIX natif a affiché les structures imbriquées, lu la page creuse et importé une plage 2 × 1 après lecture de 2 196 octets. La deuxième tentative sous le même nom a été refusée.

Trois fichiers publics [mat7.3](https://github.com/skjerns/mat7.3/tree/master/tests) ont également été lus localement avec le lecteur TypeScript. Les en-têtes indiquent MATLAB PCWIN64. Les données tierces ne sont pas redistribuées. Les mesures couvrent la lecture initiale et ne démontrent pas la fidélité de tous les champs.

| Fichier et préfixe du SHA Git du blob | Octets lus | Observation |
|---|---:|---|
| testfile1.mat · f0c33cb0 | 18 244 | Structure imbriquée et champ creux 10 × 8, champ manquant inconnu |
| testfile2.mat · f0d04bc7 | 37 908 | Tableau de structures et champ complexe 49 × 4, champ label inconnu |
| testfile13.mat · 51c70cb0 | 1 052 | Matrice creuse nulle 2 × 3 reconnue avec le seul vecteur jc |

## Navigation

Dans un script linéaire, l’inférence du récepteur accepte des arguments imbriqués sur une ligne, par exemple `s = lab.Sensor(max([1;2]),f(g(3)));`. La recherche de définition sur `s.read(4)` utilise les règles de visibilité et d’héritage de la 0.56. Le parcours équilibre les délimiteurs sur au plus 4 096 caractères et 32 niveaux. Une indexation, une opération arithmétique ou un accès à un champ sur le résultat du constructeur suspend l’inférence. Ces contrôles utilisent une doublure VS Code et ne prouvent pas l’exécution des classes.
