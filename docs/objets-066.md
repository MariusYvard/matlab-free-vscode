# Objets et exécution — 0.66.0

## Colonnes et récurrences

La règle [for de MATLAB](https://www.mathworks.com/help/matlab/ref/for.html) itère sur les colonnes. Le moteur accepte désormais les matrices denses avec préservation des types logiques et simple précision, les cellules, les chaînes et les enregistrements pris en charge. La limite reste de 10 000 colonnes. Les données creuses et les types arbitraires ne sont pas couverts par cette extension.

[bytecode.rs](../core/src/script/bytecode.rs) traduit des affectations silencieuses avec variables scalaires double déjà présentes, constantes, parenthèses, addition, soustraction et multiplication. La séquence conserve la priorité des opérations et l'ordre des écritures. Elle s'applique à partir de 16 valeurs sur une ligne numérique double. Le nombre de pas, les limites de mémoire et le registre d'indice final restent contrôlés. Les appels, les mutations de l'indice, les sorties et les ruptures sortent de ce sous-ensemble.

## Déclarations

L'[exemple Sensor066](../examples/project066/Sensor066.m) déclare un compteur strictement positif entier et une ligne de mesures réelles finies. Ouvrir le dossier du projet et exécuter [measure066.m](../examples/project066/measure066.m).

Les contraintes de tailles à deux axes acceptent un entier positif ou `:` par axe. La liste de validateurs intégrés comprend `mustBeFinite`, `mustBeReal`, `mustBeNonempty`, `mustBeNonzero`, `mustBeInteger`, `mustBePositive`, `mustBeNegative`, `mustBeNonpositive`, `mustBeNonnegative`, `mustBeNonNan`, `mustBeNumeric`, `mustBeVector` et `mustBeScalarOrEmpty`. Les valeurs complexes sont examinées sur leurs deux composantes pour [mustBeFinite](https://www.mathworks.com/help/matlab/ref/mustbefinite.html). Un validateur inconnu provoque une erreur. Les valeurs initiales restent littérales. Les validateurs paramétrés, les fonctions utilisateur, la conversion systématique vers le type déclaré et les valeurs implicites générales restent à développer.

Les tests [objects066](../core/tests/objects066.rs) vérifient les défauts invalides et le retour arrière après mutation partagée. Les références MATLAB de la version ne certifient pas toutes les combinaisons de contraintes et de classes.
