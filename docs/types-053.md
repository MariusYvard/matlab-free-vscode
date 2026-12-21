# MATLAB Free 0.53.0 · char et string

Une apostrophe délimite un vecteur de caractères. Les guillemets doubles créent désormais un scalaire de type [string](https://www.mathworks.com/help/matlab/ref/string.html). Cette distinction change le résultat de class, size, numel et ischar pour les textes entre guillemets doubles. Pour retrouver un vecteur de caractères, utiliser des apostrophes ou convertir le scalaire avec char.

```matlab
s = ["rpm","in";"out","T"];
assert(isstring(s));
assert(ischar(s{1}));
assert(isstring(s(1)));
disp(strlength(s));
disp(upper(s) == "IN");
labels = string([1,2]) + " Hz";
disp(join(labels,", "));
```

[Script de parité](../test/parity/scripts053.m) · [Tests Rust](../core/tests/types053.rs) · [Tests VS Code](../extension/test/script-tests.cjs)

## Opérations prises en charge

- Littéraux 2D homogènes, guillemets doubles échappés par doublement et construction par strings avec dimensions strictement positives. La chaîne vide reste un scalaire. Les tailles comptent les éléments, strlength mesure les unités de code UTF-16 du contenu.
- Lecture linéaire en ordre colonne, ligne et colonne, plages et end. Les parenthèses conservent le type string. Les accolades extraient le contenu char d’un élément. Une affectation entre parenthèses remplace un seul élément existant.
- Opérateurs +, == et ~= entre tableaux de même taille ou avec un texte scalaire. Les textes scalaires peuvent être des vecteurs char quand l’autre opérande est de type string.
- Détection par ischar, isstring, isStringScalar, class et isa. Dans les tests, assertClass et verifyClass acceptent le nom de classe littéral 'string'.
- Conversion string de char, de cellules de vecteurs char, de matrices logiques et d’entiers réels de cinq chiffres au plus. [cellstr](https://www.mathworks.com/help/matlab/ref/cellstr.html) conserve la forme des tableaux string. char prend un seul scalaire texte. str2double accepte les décimaux réels pris en charge.
- lower, upper, strtrim, strlength, strcat, recherche avec motif scalaire, split d’un scalaire et join d’un vecteur. Les options textuelles des calculs et des figures restent utilisables avec les deux types de guillemets.

## Limites

Maximum de 16 384 éléments par tableau et application des budgets de l’espace de travail. Pas de données manquantes string, de matrices char multiligne, de tableaux string de dimension supérieure à deux, de croissance par affectation ni de formatage numérique général. Les signatures des fonctions de texte restent partielles. Les formats internes MATLAB des objets string ne sont pas exportés en MAT. Convertir explicitement avec cellstr ou char et retirer les variables string avant l’enregistrement. Le script de parité retire sa variable temporaire après avoir mesuré les quatre sorties numériques.
