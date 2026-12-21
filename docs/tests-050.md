# Suites et cas paramétrés dans le panneau Tests · 0.50.0

Ouvrir des copies de [testCoefficients050.m](../examples/tests/testCoefficients050.m) et [testSuite050.m](../examples/tests/testSuite050.m) dans un dossier local de confiance. Actualiser le panneau Tests. Les deux valeurs de gain donnent deux entrées distinctes. La classe contient aussi un contrôle indépendant et le fichier de fonctions apporte deux autres cas.

1. Lancer les cinq cas, puis seulement la seconde valeur de gain.
2. Dans la copie de la classe, remplacer le membre droit de la comparaison dans `scale` par `[-2 0 2]`. Enregistrer et exécuter les cinq cas. Seul le gain 4 doit échouer.
3. Suivre le lien vers la ligne de la comparaison, rétablir le calcul attendu et enregistrer. Utiliser la commande native de VS Code pour relancer les tests échoués. Actualiser la découverte si le nom ou la liste des paramètres change.

## Cycle d’exécution

Pour chaque fichier et chaque sélection, une méthode `TestClassSetup` ou une fonction `setupOnce` peut initialiser des propriétés ou des champs directs de `TestData`. Le moteur Rust conserve un instantané des valeurs affectées. Avant chaque cas, il efface les variables locales et restaure cet instantané. Le cas peut ensuite exécuter la [préparation et le nettoyage individuels](tests-049.md). À la fin de la sélection, `TestClassTeardown` ou `teardownOnce` retrouve les valeurs initiales. Les suites qui utilisent ces étapes partagent une session Rust par fichier et par exécution. Cette isolation concerne les variables et ne garantit pas la remise à zéro de tout état externe ou persistant.

Une erreur de préparation commune bloque les cas et le nettoyage commun. Une erreur de nettoyage commun fait échouer tous les cas exécutés du fichier, en conservant le premier diagnostic de chaque cas et sa ligne. L’annulation interrompt le travail et libère la session. Une seule méthode par rôle est acceptée. Une instruction incompatible produit un diagnostic.

## Périmètre

- Une méthode `Test` peut recevoir, après le récepteur, un paramètre portant le nom déclaré dans `properties (TestParameter)`. Une cellule littérale de 1 à 32 nombres réels finis séparés par des virgules est acceptée. La découverte borne les déclarations à 32, le total à 128 cas par classe et l’expansion à 4 096 instructions et 1 048 576 caractères de corps. Les expressions calculées, produits cartésiens et paramètres de préparation restent exclus.
- Les variantes `verify` et `assert` de `Empty`, `NotEmpty` et `NumElements` utilisent `numel`. Les variantes de `Error` acceptent uniquement une fonction anonyme sans argument appelant directement `assert(condition,'Composant:Code','message')` et un identifiant attendu littéral. Le moteur doit lever cette erreur avec cet identifiant exact. Une assertion réussie ou une autre erreur fait échouer le contrôle. Les exceptions arbitraires et les identifiants internes de MATLAB restent hors périmètre.
- Les autres bornes de [découverte](tests-048.md) s’appliquent toujours. Cette traduction vise le panneau Tests et ne fournit pas de moteur général de classes, de méthodes auxiliaires, de contraintes ni de reprise après une vérification non fatale.

## Reproduction

Depuis `extension` compilée, lancer `node --test test/script-tests.cjs`. Le contrôleur utilise une doublure de l’API VS Code, les workers compilés et des fichiers temporaires. Pour la comparaison indépendante dans MATLAB depuis la racine du dépôt, exécuter les mêmes fichiers.

```matlab
a = runtests(fullfile('examples','tests','testCoefficients050.m'));
b = runtests(fullfile('examples','tests','testSuite050.m'));
assert(numel(a)==3 && all([a.Passed]));
assert(numel(b)==2 && all([b.Passed]));
```

Les conventions de référence sont décrites par MathWorks pour les [fonctions de test](https://www.mathworks.com/help/matlab/matlab_prog/function-based-unit-tests.html) et les [classes de test](https://www.mathworks.com/help/matlab/matlab_prog/class-based-unit-tests.html).
