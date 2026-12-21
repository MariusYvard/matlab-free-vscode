# MATLAB Free 0.54.0 · données manquantes

Une donnée absente, une chaîne vide et le texte littéral "<missing>" ont trois significations distinctes. Sur une série de mesures, utiliser [ismissing](https://www.mathworks.com/help/matlab/ref/ismissing.html) pour localiser les absences. Le [remplacement par une constante](https://www.mathworks.com/help/matlab/ref/fillmissing.html) renvoie une copie et conserve la source.

```matlab
labels = ["rpm", string(missing), "", "<missing>"];
disp(ismissing(labels));
clean = fillmissing(labels,'constant',"Hz");
disp(strlength(clean));
samples = [1 NaN 3];
disp(fillmissing(samples,'constant',-1));
```

Le masque vaut [0 1 0 0]. Les longueurs après remplacement sont [3 2 0 9]. La série de sortie devient [1 -1 3]. Choisir une constante qui a un sens dans le domaine étudié. Une mesure absente ne justifie pas à elle seule une correction par zéro.

## Règles et limites

- Le marqueur [missing](https://www.mathworks.com/help/matlab/ref/missing.html) peut remplacer un élément existant d’un tableau string ou d’une matrice double 2D. En double, la valeur stockée est NaN. string(missing) et string(NaN) produisent une chaîne manquante. Les limites de conversion des autres valeurs numériques restent celles du [guide précédent](types-053.md).
- ismissing donne le masque logique de même forme. anymissing fournit un booléen scalaire. Le périmètre couvre les tableaux string et les matrices numériques denses non vides. Les valeurs infinies ne sont pas marquées.
- Deux chaînes manquantes ne sont pas égales par ==. Utiliser ismissing pour vérifier leur présence. L’addition de chaînes et les transformations upper, lower et strtrim propagent l’absence. strlength et str2double renvoient NaN aux positions manquantes. La conversion en cellstr perd cette distinction en produisant du texte vide.
- Seule la forme fillmissing(A,'constant',valeurScalaire) est gérée sur les chaînes et matrices réelles double, avec une seule sortie. Interpolation, indicateurs personnalisés, tables, dates, tableaux N-D et autres options ne sont pas disponibles ici. Le remplacement de texte respecte les budgets de l’espace de travail.
- L’export MAT des variables missing et string reste indisponible. Pour conserver l’information, sauvegarder séparément le masque numérique et les données converties. Le script de parité retire ses variables intermédiaires avant l’export des quatre résultats numériques.

[Exemple de capteurs et sorties de référence](../test/parity/scripts054.m) · [Classe de tests](../examples/tests/testMissing054.m) · [Tests Rust](../core/tests/types054.rs)
