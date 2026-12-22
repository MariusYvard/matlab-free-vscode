# MATLAB Free 0.59.0 · Comparer deux mesures

## Lire deux courbes sur le même axe X

Exécuter [compare059.m](../examples/compare059.m) et activer **Curseur X**. Survoler le maximum du déplacement. Vérifier que la vitesse est proche de zéro au même instant. Les flèches gauche et droite parcourent les points. Entrée fixe un repère A, Échap l’efface. La règle ouvre les champs d’unités. Saisir par exemple « s » dans les deux champs X, puis « m » et « m/s » pour les ordonnées.

Chaque courbe suit le point visible le plus proche de l’abscisse dans son propre domaine. La bulle affiche la coordonnée de l’échantillon choisi, sans interpolation. Des libellés X différents empêchent le suivi commun. Les champs n’effectuent aucune conversion. Le suivi exclut les données spatiales, les histogrammes et les diagrammes de Nyquist. Les axes et les échantillons restent indépendants.

## Retrouver un angle et mesurer en trois dimensions

Dans [figures.m](../examples/figures.m), orienter la surface puis cliquer sur la disquette pour mémoriser le cadrage. Choisir XY ou XZ. La flèche de rappel restaure la rotation, le déplacement et le zoom. Chaque figure possède un emplacement en mémoire pour la galerie courante. Une nouvelle exécution remplace la galerie.

Survoler un sommet puis appuyer sur Entrée dans le canevas pour fixer A. Le bouton **Repère** fixe aussi le dernier sommet survolé. Le point suit la rotation, y compris sur une surface en mode filaire. Les crochets [ et ] parcourent les sommets dans l’ordre des données. La bulle donne les écarts X, Y et Z dans les unités du modèle, même si A sort du cadre. La sélection porte sur les sommets projetés et peut inclure des points masqués. WebGL 2 reste expérimental.

## Superposer les réponses de deux solveurs

Ouvrir [feedback.mdl](../examples/feedback.mdl), régler la durée à 5 s et le pas à 0,01 s. Simuler à pas fixe, cliquer sur **Garder la référence**, puis relancer avec une autre intégration. Le trait en tirets conserve la première réponse. Le trait plein représente le dernier calcul. L’écart au curseur vaut la valeur courante moins la référence. Dans **Statistiques**, le maximum de la valeur absolue de cet écart porte sur la plage visible. Le choix s, ms ou µs convertit les lectures temporelles, y compris Δt.

Les deux résultats doivent avoir exactement les mêmes instants et les mêmes voies dans le même ordre. En cas d’écart, le panneau l’indique et affiche seulement le résultat courant. Le changement de système ou la modification du schéma dans le studio libère la référence. Une seule réponse décodée est conservée en plus du résultat courant, dans la fenêtre. Un changement de paramètre peut aussi expliquer l’écart.

## Autres parcours

- [Calcul numérique et mémoire](calcul-059.md)
- [Calcul creux et propriétés de classes](donnees-059.md)
- [Trois horloges, interruptions et réseaux électrothermiques](simulation-059.md)
- [Compatibilité du moteur](compatibilite.md)
