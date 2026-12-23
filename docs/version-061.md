# MATLAB Free 0.61.0 · Du modèle aux mesures

## Comparer des signaux

Exécuter [compare061.m](../examples/compare061.m) en entier. Sous **Unités**, garder les deux tensions dans le groupe A. **Axes Y** applique la même plage verticale au groupe. Utiliser + sur la première tension, puis activer **Axes X** pour suivre le même intervalle de temps sur les trois courbes. Le courant garde son échelle verticale. Le zoom partagé est borné au domaine de chaque série. Une courbe incompatible conserve sa vue. Un groupe vide désactive le partage vertical pour la courbe.

Les unités entre parenthèses ou crochets en fin de libellé renseignent les champs de mesure. La saisie manuelle change le libellé, sans convertir les données. Un CSV contient la sélection visible au moment du clic. Dans VS Code, choisir un nom de fichier local inédit sur un volume acceptant les liens physiques.

Dans le Scope, choisir une voie de référence pour comparer des signaux de même grandeur sur la grille courante, ou mémoriser une exécution et relancer une simulation sur la même grille. Vérifier la voie sélectionnée avant d’interpréter un écart. La référence enregistrée exige que les noms et les instants concordent. Les [filtres et réseaux d’essai](simulation-061.md) détaillent les paramètres physiques et les erreurs mesurées.

## Calculer sur des données de projet

- Ouvrir [project061](../examples/project061) comme dossier de confiance puis exécuter main061.m. La [procédure](objets-061.md) détaille les méthodes et les surcharges exécutables.
- Utiliser [calcul061.m](../examples/calcul061.m) pour explorer les [transformées et les tableaux multidimensionnels](calcul-061.md).
- Dans l’explorateur MAT, sélectionner un produit avec une matrice creuse. Séparer les colonnes du second membre par une barre verticale, par exemple `1;2 | 3;4` pour deux colonnes de longueur deux. Les colonnes doivent avoir la même longueur. Le produit admet au plus 16 colonnes et limite la taille des données denses. L’insertion et la prévisualisation sont bornées séparément.

[Compatibilité](compatibilite.md) · [Architecture](architecture-061.md) · [Comparatif](comparatif-061.md)
