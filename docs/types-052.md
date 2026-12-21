# MATLAB Free 0.52.0 · capteurs et tests paramétrés

## Suivre une calibration imbriquée

Exécuter [scripts052.m](../test/parity/scripts052.m). Le script construit une structure de capteur, corrige une valeur de la matrice des échantillons, puis compare les paramètres de deux versions du même appareil.

```matlab
unit = struct('sensor',struct('samples',[1 2; 3 4]));
edited = setfield(unit,'sensor','samples',{2,1},13);
assert(getfield(edited,'sensor','samples',{2}) == 13);
assert(getfield(unit,'sensor','samples',{2}) == 3);
```

Les chemins de [getfield](https://www.mathworks.com/help/matlab/ref/getfield.html) et [setfield](https://www.mathworks.com/help/matlab/ref/setfield.html) acceptent jusqu’à 16 noms de champ, sous réserve du budget de profondeur de la valeur. Un nom est un identifiant ASCII de 63 caractères au plus. Les indices dans une cellule sont scalaires, entiers et positifs. Un indice parcourt les colonnes, deux indices désignent une ligne et une colonne.

- Une lecture sur un tableau de structures sans indice prend le premier élément. Pour écrire dans ce tableau, fournir l’indice et choisir un champ existant. Les structures scalaires acceptent la création de champs intermédiaires sans indice. La valeur de retour contient la modification. La source conserve ses données.
- Une sélection finale sur une matrice dense 2D extrait ou remplace un scalaire. Sur un tableau de cellules, elle correspond aux parenthèses. La lecture renvoie une cellule 1 × 1 et l’affectation attend une cellule 1 × 1. Une lecture sur un tableau de structures peut également rendre une structure scalaire.
- `isfield` applique le contrôle à un tableau 2D non vide de noms en cellules et renvoie un masque logique de même forme. Les noms manquants produisent une valeur fausse.
- Pas de croissance des tableaux par indexation, de sélection par plage ou masque, ni de passage direct dans le contenu d’une cellule au milieu du chemin. Les exemples utilisent des vecteurs de caractères. La distinction générale entre char et string reste incomplète.

## Paramétrer une campagne

Ouvrir [testTypes052.m](../examples/tests/testTypes052.m) dans un dossier de confiance. Quatre combinaisons gain × offset et un contrôle de dérive apparaissent dans le panneau Tests. Pour isoler une dérive, lancer une combinaison en cliquant sur son nom puis relancer toute la classe.

Un test de classe peut demander un ou deux paramètres numériques déclarés avec TestParameter. Les combinaisons sont exhaustives. Chaque paramètre accepte jusqu’à 32 nombres finis littéraux et la classe jusqu’à 128 cas développés, sous réserve des limites de taille de la suite. Les expressions calculées, noms inconnus et paramètres dupliqués entraînent un diagnostic. La découverte n’évalue aucun code utilisateur. Les modes séquentiel et pairwise ne sont pas gérés.

Pour [verifyEqual](https://www.mathworks.com/help/matlab/ref/matlab.unittest.qualifications.verifiable.verifyequal.html) et assertEqual, chaque composante doit satisfaire la tolérance absolue ou la tolérance relative à la valeur attendue lorsque les deux sont présentes. La tolérance relative seule impose donc une égalité exacte si la référence vaut zéro. Les options utilisent des scalaires littéraux finis non négatifs. Les opérandes couverts sont des matrices numériques réelles finies 2D, non vides et de dimensions identiques. Les tests de non-régression couvrent les erreurs de forme, l’ordre des options, les paramètres en trop et les tolérances invalides.

[Tests Rust](../core/tests/types052.rs) · [Tests du contrôleur VS Code](../extension/test/script-tests.cjs)
