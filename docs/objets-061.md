# Exécuter des classes valeur en 0.61

## Essai dans VS Code

Ouvrir le dossier [project061](../examples/project061) comme dossier de confiance. Exécuter le fichier [main061.m](../examples/project061/main061.m) entier. Le script affiche deux lignes.

```text
12    20    60    10    10    32
-10   36    80    42    2
```

Le constructeur statique `Sensor061.create(12)` produit une instance dont le numéro de série est 42. L’affectation `second = first` copie la valeur. Après `second.Value = 20`, la première lecture vaut toujours 12. Une mesure de la seconde instance avec le gain 3 renvoie à la fois 60 et la valeur brute 10.

| Expression du script | Comportement vérifiable |
|---|---|
| `Sensor061.create(12)` | La [méthode statique](../examples/project061/+lab061/+devices/@Sensor061/Sensor061.m) appelle le constructeur de la classe du package imbriqué. |
| `second.Value = 20` | Le [mutateur hérité](../examples/project061/+lab061/+shared/@Reading061/Reading061.m) divise par la constante `Factor`. Le lecteur multiplie par cette même constante. |
| `[scaled,raw] = second.measure(3)` | [measure.m](../examples/project061/+lab061/+shared/@Reading061/measure.m) accède au membre protégé `Raw` et renvoie deux sorties. |
| `first.offset(-2)` | [offset.m](../examples/project061/+lab061/+devices/@Sensor061/offset.m) appelle la méthode privée `shifted` et renvoie une copie modifiée. |
| `first + second`, `-shifted`, `3 * first`, `second * 4` | Le moteur appelle `plus`, `uminus` et `mtimes` dans l’ordre des opérandes. |
| `first == second` | La méthode `eq` compare les deux mesures. La variable `flags061` contient les quatre indicateurs `[1 1 0 1]`. |

Pour inspecter les objets, exécuter la sélection depuis le début du script jusqu’avant la ligne `clear`. Les appels `properties(first)` et `methods(first)` listent les membres publics. Essayer ensuite `first.Raw`, `first.Serial = 3` ou `first.shifted(1)`. Ces trois accès sont refusés. Les sélections qui échouent ne valident aucune affectation intermédiaire. Réexécuter le script entier pour ne garder que les sorties numériques et logiques enregistrables au format MAT.

## Résolution des sources

Le [résolveur de projets](../extension/src/ProjectPath.ts) utilise les répertoires locaux, les packages `+nom`, les dossiers de classe `@Nom` et le réglage `matlabFree.sourceFolders`. Un appel statique peut provoquer le chargement de la classe avant toute construction d’instance. Les méthodes externes déclarées par une signature dans la classe sont chargées à la demande dans son dossier. Une signature externe doit avoir le même nom et le même nombre de paramètres et de sorties que le prototype.

Deux exemples des versions précédentes sont désormais exécutables avec le worker de l’extension.

- [project059](../examples/project059/main059.m) exerce le lecteur, le mutateur et la méthode externe privée.
- [project060.code-workspace](../examples/project060/project060.code-workspace) configure deux racines sources. [main060.m](../examples/project060/main060.m) utilise `import lab060.*`, une classe dérivée et deux méthodes externes héritées.

Les imports génériques sont inventoriés dans les projets locaux de confiance. La recherche d’un nom court ambigu s’arrête. Le [CLI](../core/src/project_sources.rs) part du dossier du script et suit les packages explicites et les dossiers de classes. Il ne lit pas la configuration VS Code ni les inventaires génériques.

## Périmètre du moteur Rust

Le [module des classes](../core/src/script/classes.rs) traite des objets valeur scalaires. Les méthodes utilisent les cadres d’exécution habituels des fonctions MATLAB. La définition propriétaire contrôle l’accès aux membres privés et protégés. Les objets munis de restrictions ou d’accesseurs redemandent leur définition lors d’une nouvelle sélection. Leur résumé générique masque les valeurs stockées.

- Les propriétés acceptent une valeur initiale scalaire littérale, logique, textuelle ou `[]`. Les déclarations `(1,1)` et `double` sont prises en charge avec vérification de la forme ou du type. La lecture d’une propriété `Dependent` exige un lecteur, son écriture exige un mutateur renvoyant l’objet. Les constantes sont en lecture seule.
- Les attributs reconnus incluent `Access`, `GetAccess`, `SetAccess`, `Dependent`, `Constant` et `Static`. Les contrôles portent sur les formes explicites `public`, `protected` et `private`. Les accès réservés à une liste d’autres classes sont exclus.
- Les méthodes d’instance peuvent être appelées par point ou avec l’objet comme argument. Les appels par point acceptent plusieurs sorties et les appels directs d’instance sans sortie. Les surcharges couvrent notamment les opérateurs arithmétiques, les comparaisons, les transpositions et les opérateurs logiques élémentaires. Deux classes différentes dans une même opération sont refusées. La priorité générale des classes MATLAB n’est pas reproduite.
- L’héritage simple est limité à huit classes sans cycle. Un constructeur parent explicite doit être accessible et sans argument. Les appels explicites à un constructeur parent avec paramètres, les objets `handle`, l’héritage multiple, les tableaux d’objets, les événements, les énumérations, les classes locales dans les scripts, les surcharges d’indexation et la sérialisation des objets au format MAT restent hors périmètre.
- Le budget d’un projet est de 16 fichiers et 100 000 jetons avec au plus 24 appels imbriqués. Chaque classe accepte 256 propriétés et 256 méthodes, accesseurs compris. L’extension borne les fichiers à 1 Mio et la recherche par import générique à 16 dossiers de classe.

## Contrôles reproductibles

Depuis la racine du dépôt, après installation des dépendances de l’extension et compilation du CLI et du worker, lancer les commandes suivantes. Pour un autre exécutable, définir `MFV_CLI` avec son chemin.

```sh
cargo test --locked --manifest-path core/Cargo.toml --test objects061 --test project049 --test projects
python test/parity/objects061.py --local
cd extension
node --test test/navigation.cjs
cd ..
```

Le [test Rust](../core/tests/objects061.rs) couvre les demandes de sources successives, la copie, les écritures indexées, le refus des accès interdits, les appels sans sortie, les erreurs de déclaration et le maintien de la session après échec. La comparaison locale utilise 15 valeurs calculées à la main. Le 23 décembre 2026 sous Windows, le CLI de débogage les a retrouvées exactement. Le [test du worker](../extension/test/objects061.cjs) a exécuté les trois projets avec les fichiers réels et une doublure de l’API de fichiers VS Code.

Pour la référence indépendante, exécuter [objects061](../test/parity/objects061.m) dans MATLAB depuis `test/parity`. Le script enregistre `objects061.mat`. Depuis la racine, lancer `python test/parity/objects061.py` sans l’option `--local`. Le [comparateur](../test/parity/objects061.py) vérifie les formes et les valeurs exactes. Avec `MFV_VSIX` pointant sur une archive locale de confiance, il extrait le worker et utilise le résolveur du dépôt. `MFV_EXPECT` sélectionne `wasm`, `native` ou `auto`. Le [contrôle avec MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51320476079) a validé les 15 résultats. Les [essais Windows](performances-061.md) ont aussi exécuté le projet dans deux profils VS Code avec le VSIX natif et le portable.
