# Objets et exécution — 0.66.0

## Colonnes et récurrences

La règle [for de MATLAB](https://www.mathworks.com/help/matlab/ref/for.html) itère sur les colonnes. Le moteur accepte désormais les matrices denses avec préservation des types logiques et simple précision, les cellules, les chaînes et les enregistrements pris en charge. La limite reste de 10 000 colonnes. Les données creuses et les types arbitraires ne sont pas couverts par cette extension.

[bytecode.rs](../core/src/script/bytecode.rs) traduit des affectations silencieuses avec variables scalaires double déjà présentes, constantes, parenthèses, addition, soustraction et multiplication. La séquence conserve la priorité des opérations et l'ordre des écritures. Elle s'applique à partir de 16 valeurs sur une ligne numérique double. Le nombre de pas, les limites de mémoire et le registre d'indice final restent contrôlés. Les appels, les mutations de l'indice, les sorties et les ruptures sortent de ce sous-ensemble.

## Déclarations

L'[exemple Sensor066](../examples/project066/Sensor066.m) déclare un compteur strictement positif entier et une ligne de mesures réelles finies. Ouvrir le dossier du projet et exécuter [measure066.m](../examples/project066/measure066.m).

Les contraintes de tailles à deux axes acceptent un entier positif ou `:` par axe. La liste de validateurs intégrés comprend `mustBeFinite`, `mustBeReal`, `mustBeNonempty`, `mustBeNonzero`, `mustBeInteger`, `mustBePositive`, `mustBeNegative`, `mustBeNonpositive`, `mustBeNonnegative`, `mustBeNonNan`, `mustBeNumeric`, `mustBeVector` et `mustBeScalarOrEmpty`. Les valeurs complexes sont examinées sur leurs deux composantes pour [mustBeFinite](https://www.mathworks.com/help/matlab/ref/mustbefinite.html). Un validateur inconnu provoque une erreur. Les valeurs initiales restent littérales. Les validateurs paramétrés, les fonctions utilisateur, la conversion systématique vers le type déclaré et les valeurs implicites générales restent à développer.

Les tests [objects066](../core/tests/objects066.rs) vérifient les défauts invalides et le retour arrière après mutation partagée. Les références MATLAB de la version ne certifient pas toutes les combinaisons de contraintes et de classes.

## Bornes littérales depuis la 0.66.1

Ouvrir [project066](../examples/project066) et exécuter [demoLimits066.m](../examples/project066/demoLimits066.m). Les objets de [Limits066](../examples/project066/Limits066.m) sont partagés. La phase accepte 0 et refuse 360. L’affectation du tableau entier échoue si un seul élément est invalide.

Dans une déclaration de propriété, le premier argument doit être la propriété. Les quatre comparaisons **mustBeGreaterThan**, **mustBeGreaterThanOrEqual**, **mustBeLessThan** et **mustBeLessThanOrEqual** acceptent un scalaire réel littéral comme borne. **mustBeInRange** accepte deux bornes et les options d’exclusion `exclude-lower` et `exclude-upper`. Les opérandes complexes non réels, les bornes calculées et les fonctions de validation personnalisées restent hors de ce périmètre. Ces règles concernent le chargement de classes et les affectations. Elles ne rendent pas les validateurs directement appelables dans un script.

Le banc [de référence](../test/parity/bounds_reference066.m) mesure les décisions sur [24 affectations](../test/parity/limits066.txt). Les tests du worker vérifient en plus la restauration après une erreur et un redémarrage. Ils ne valident pas l’identité des messages d’erreur de MATLAB. Les états des autres propriétés après une exception dans une commande MATLAB ne sont pas assimilés au mécanisme transactionnel de MATLAB Free.

Documentation consultée · [bornes d’intervalle](https://www.mathworks.com/help/matlab/ref/mustbeinrange.html) et [borne supérieure inclusive](https://www.mathworks.com/help/matlab/ref/mustbelessthanorequal.html). La référence ciblée est R2025b.
