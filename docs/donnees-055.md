# Explorer les instances et les cellules en 0.55

## Navigation des méthodes d’instance

Ouvrir [main055.m](../examples/project055/main055.m) dans un dossier de confiance. F12 sur `measure` ouvre sa déclaration dans [Probe055.m](../examples/project055/+lab055/Probe055.m). Dans le script, le survol et l’aide à la saisie donnent `y = measure(input, bias)`. La notation pointée fournit déjà le premier argument `obj`. Après `probe.`, la complétion propose `measure` et écarte la méthode privée `calibration`.

L’éditeur reconnaît un appel direct de constructeur sur une ligne, avec des arguments simples sans appels imbriqués. Le nom peut être qualifié ou importé en tête de script. L’analyse se limite aux scripts linéaires ayant une seule affectation explicite du récepteur avant la position interrogée. Les changements de type, les branches, les imports ambigus et certaines opérations modifiant l’espace de travail suspendent la résolution. Un appel de script externe peut encore modifier les variables à l’insu de l’éditeur.

Les méthodes publiques doivent être déclarées dans la classe elle-même. La résolution des instances n’autorise ni renommage F2 ni recherche de références de méthodes. L’héritage, les surcharges et l’analyse générale des types ne sont pas couverts. Cet exemple est destiné à la navigation. Son exécution avec MATLAB donne 42 et l’exécution générale des objets reste hors périmètre du moteur autonome. Voir aussi les [constructeurs et méthodes statiques](projet-054.md).

## Cellules MATLAB v7.3

Dans l’aperçu des fichiers MAT de plus de 32 Mio, une cellule peut maintenant afficher le type et les dimensions de son contenu. Ainsi `double complex [2×3]` désigne une matrice complexe de deux lignes et trois colonnes. La pagination utilise les coordonnées MATLAB dans l’interface et respecte l’ordre colonne. Une référence nulle est indiquée par ∅, un type inconnu par ? et la limite d’inspection par … .

Le lecteur accepte les tableaux `cell` 2D utilisant le type HDF5 référence d’objet v1 sur huit octets. L’inspection suit un seul niveau de références, lit les en-têtes sans charger les matrices cibles et conserve au plus 128 descriptions distinctes par requête. Une référence circulaire ne provoque aucune récursion. Les références hors fichier sont rejetées. Les [budgets de lecture](hdf-051.md) s’appliquent également aux en-têtes référencés. Les groupes de structures, références de régions, liens externes et cellules imbriquées ne sont pas développés. Le contenu d’une cellule ne peut pas être importé comme un tableau de doubles. Seules les métadonnées sont affichées.

Pour créer un exemple de grande taille dans MATLAB, choisir un nom de sortie libre et ne pas réutiliser un original.

```matlab
assert(~isfile('cells055.mat'))
C = {reshape(1:6,2,3), complex(1,2); single(7), logical(1)};
padding = rand(5000,1000);
save('cells055.mat','C','padding','-v7.3')
```

## Contrôles reproductibles

Dans `extension`, exécuter `node --test --test-name-pattern "classes •|MAT 7.3" test/navigation.cjs test/data048.cjs test/hdf049.cjs`. Les tests de navigation utilisent une doublure VS Code. Le [fichier de cellules](../test/fixtures/cells055.mat) provient d’un [générateur h5py](../test/fixtures/cells055.py), à lancer dans un répertoire vierge avec une copie du script. Le générateur utilise la création exclusive et ne remplace aucun fichier. Les essais couvrent les références contiguës et gzip, l’ordre des dimensions, les pages, les références nulles, circulaires et invalides ainsi que le refus d’import. Ces données synthétiques ne démontrent pas la couverture générale des MAT produits par MATLAB.

## Contrôle sur un fichier MATLAB réel

Le [script de référence](../test/parity/reference.m) exécuté avec [MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50848157355) a créé cells055.mat. Sur une copie Windows, inspectLargeMat a lu 3 300 octets pour rendre le tableau suivant.

| Colonne 1 | Colonne 2 |
|---|---|
| double [2×3] | single [1×1] |
| logical [1×1] | double complex [10×8] |

La fenêtre démarrant en (2,2) a lu 2 380 octets et renvoyé la dernière description. Le contrôle a comparé les empreintes des fichiers. Il appelle directement le lecteur TypeScript. La petite taille du fichier ne déclenche pas automatiquement la vue réservée aux grands MAT dans VS Code.
