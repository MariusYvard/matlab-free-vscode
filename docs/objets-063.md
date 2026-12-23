# Héritage et tableaux d’objets en 0.63

## Essai dans VS Code

Ouvrir [project063](../examples/project063) comme dossier de confiance. Exécuter [main063.m](../examples/project063/main063.m) pour obtenir trois lignes.

```text
16   29   15   55
99    3    7    5   11   88
22   21   18   25
```

Le projet représente quatre voies de mesure. Chaque [Channel063](../examples/project063/+lab063/@Channel063/Channel063.m) initialise la partie héritée de [Measure063](../examples/project063/+lab063/@Measure063/Measure063.m) avec une valeur, puis écrit le gain protégé. La méthode `reading` appelle la méthode parente pour multiplier cette valeur par le gain. Elle ajoute ensuite la correction. Seule la classe de la voie et la classe [Calibration063](../examples/project063/+lab063/@Calibration063/Calibration063.m) peuvent écrire la correction dans cet exemple.

La première lecture vaut donc `3 × 2 + 10 = 16`. La deuxième ligne montre les quatre valeurs initiales dans l’ordre des colonnes. Les deux bornes 99 et 88 viennent de l’appel à [pack063](../examples/project063/pack063.m). La méthode externe [batch](../examples/project063/+lab063/@Channel063/batch.m) redistribue les arguments vers les propriétés des quatre voies. Les alias reflètent tous les changements de valeur. La dernière lecture de la première voie vaut `6 × 2 + 10 = 22`.

## Observer l’annulation d’une sélection

Exécuter séparément chacun de ces blocs dans le même dossier.

```matlab
a = lab063.Channel063(3,2);
b = lab063.Channel063(7,3);
v = [a b];
alias = v;
v.batch(6,7);
```

Le deuxième mutateur refuse la valeur négative dans cette sélection.

```matlab
alias.batch(9,-1);
```

Les deux valeurs de départ sont conservées. La commande suivante affiche `6 7`.

```matlab
disp([v.Value])
```

Une deuxième erreur possible est `v.batch(11,12); a.Offset=7;`. Le droit d’écriture de `Offset` interdit cette modification depuis le script. Là encore, aucune écriture de cette sélection n’est validée. Cette annulation par sélection appartient au moteur MATLAB Free. La [gestion des références de la version 0.62](objets-062.md) s’applique aussi aux appels parents, aux méthodes externes et aux chargements de sources à la demande.

## Syntaxes et limites

| Expression | Résultat et limites |
|---|---|
| `obj = obj@lab063.Measure063(initial)` | Le constructeur de la classe mère directe intervient avant toute autre mention de la variable de sortie. L’appel est unique, en dehors des branches et des boucles. Les instructions de préparation des arguments peuvent le précéder. En son absence, une classe ayant un constructeur explicite appelle son parent sans argument. |
| `reading@lab063.Measure063(obj)` | Une méthode d’instance appelle la méthode homonyme de la classe mère directe. Le premier argument doit être une instance de la classe dérivée ou d’une sous-classe. Les appels sans sortie et à sorties multiples sont également acceptés. |
| `SetAccess=?lab063.Calibration063` | Le droit porte sur la classe qui définit la propriété, les classes nommées et leurs sous-classes. Les listes littérales telles que `Access={?Writer,?Admin}` acceptent au plus 32 classes. La recherche utilise les noms complets, y compris les packages. |
| `methods (Sealed)`, `classdef (Sealed)` | Une méthode scellée ne peut être redéfinie. Une classe scellée ne peut servir de classe mère. La construction contrôle aussi la compatibilité des attributs de redéfinition. |
| `properties (Hidden)`, `methods (Hidden)` | Le membre disparaît des listes publiques. Les droits d’accès continuent à déterminer si un accès direct est permis. |
| `pack063(v.Value)`, `{v.Value}`, `[v.Value]` | Une liste de propriétés fournit respectivement des arguments séparés, des cellules séparées et une concaténation horizontale. Les valeurs vectorielles conservent leur forme dans les deux premiers cas. Des sélections telles que `v(:,2).Value` et `c{end:-1:1}` sont admises. |
| `[v(:,1).Value]=deal(4,5)` | Le moteur évalue les sorties avant la première écriture. Un argument unique de `deal` est répliqué. Sinon, le nombre d’arguments doit correspondre au nombre de destinations. La limite est de 64 arguments ou sorties. Le membre gauche peut aussi être une sélection de cellules. |
| `rack(2,3)=lab063.Channel063(4,2)` | L’extension du tableau conserve les éléments existants à leurs coordonnées. Les cases manquantes reçoivent des copies d’un unique appel au constructeur sans argument. Chaque nouvel élément handle possède une identité distincte. En revanche, `repmat(h,2,3)` répète la même référence. |
| `reshape(v,[],2)`, `repmat(v,[2 1])` | Deux dimensions positives, une dimension déduite possible pour `reshape`. La limite est de 16 384 éléments et 4 096 instances handle enregistrées simultanément. |
| `for colonne=v`, `arrayfun(@(x)x.reading(),v)` | La boucle parcourt les colonnes. Le premier argument de la fonction anonyme est un élément du tableau. Les sorties de `arrayfun` doivent être des scalaires numériques ou logiques. La limite est de 10 000 colonnes ou appels. |

L’héritage reste simple et limité à huit classes. Les classes abstraites, les événements, les destructeurs personnalisés, les tableaux vides ou hétérogènes, les suppressions par affectation de `[]`, l’extension linéaire ambiguë d’une matrice, les cibles multiples combinant différentes propriétés, les expressions de métaclasse hors listes d’accès et l’export MAT des objets restent hors périmètre. L’exemple supprime les objets après calcul pour enregistrer seulement les résultats numériques et logiques.

Les règles de référence viennent des pages MathWorks sur les [constructeurs de sous-classes](https://www.mathworks.com/help/matlab/matlab_oop/subclass-constructors.html), les [appels aux méthodes parentes](https://www.mathworks.com/help/matlab/matlab_oop/calling-superclass-methods-on-subclass-objects.html), les [droits d’accès](https://www.mathworks.com/help/matlab/matlab_oop/selective-access-to-class-methods.html), la [création de tableaux d’objets](https://www.mathworks.com/help/matlab/matlab_oop/creating-object-arrays.html), les [listes séparées par des virgules](https://www.mathworks.com/help/matlab/matlab_prog/comma-separated-lists.html) et [deal](https://www.mathworks.com/help/matlab/ref/deal.html).

## Reproduction

Depuis la racine du dépôt, après avoir compilé le CLI et installé les dépendances Python, définir `MFV_CLI` si l’exécutable se trouve ailleurs qu’à son emplacement par défaut.

```sh
cargo test --locked --manifest-path core/Cargo.toml --test objects063 --test objects062 --test objects061 --test projects
python test/parity/objects063.py --local
```

Le mode local utilise les valeurs calculées à la main. Pour comparer à MATLAB, exécuter [objects063](../test/parity/objects063.m) depuis `test/parity` avec MATLAB. Lancer ensuite `python test/parity/objects063.py` depuis la racine. Le [comparateur](../test/parity/objects063.py) vérifie le type, la forme et les 33 valeurs de sept variables. Avec `MFV_VSIX` pointant sur un paquet, le [test d’intégration](../extension/test/objects061.cjs) contrôle aussi les cinq sources chargées, les échecs transactionnels et la réutilisation des alias après arrêt forcé du worker.
