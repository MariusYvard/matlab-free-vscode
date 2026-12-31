# MATLAB Free 0.72.0 · Du script à la simulation

## Installer et vérifier

Dans VS Code, ouvrez Extensions, puis le menu … et choisissez Installer à partir d’un VSIX. Le [tableau des empreintes](version-072.md) permet de contrôler le fichier avant de l’installer. Utilisez l’édition de votre système ou la version portable WebAssembly SIMD. Le paquet natif inclut un moteur de secours. Contrôlez le moteur actif avant toute comparaison de temps, notamment après une reprise de session.

## Un premier projet avec trois classes

Ouvrez le dossier [project072](../examples/project072) comme espace de travail. Exécutez [main072.m](../examples/project072/main072.m) dans ce dossier. Le programme charge une fonction et trois classes. Il ne faut ni concaténer les définitions ni exécuter chaque classe. Le résultat attendu est le suivant.

    3    8    15    3    15    31

La suite des sommes vient de 2 × 1 + 1, puis 2 × 2 + 1, puis 2 × 3 + 1. Le capteur et son alias désignent le même objet. La modification du gain initial à 10 après construction n’altère pas la copie stockée dans le capteur. Le calcul effectué directement avec ce gain vaut 31. Voir les [preuves de résolution, d’accès et de reprise](objets-072.md).

## Tester les cas scientifiques

Exécutez les trois lignes suivantes. La première conserve les dimensions 0 × 3. La suivante porte sur la saturation d’une somme de deux voisins de classe int8. La dernière vérifie la propagation des valeurs non finies dans un spectre singulier.

    disp(size(zeros(0,3)))
    disp(cumtrapz(int8([100 100 100])))
    disp(isnan(svd([NaN 0;0 1])))

Les sorties attendues sont la ligne 0, 3, puis 0, 64, 64 et une colonne de deux valeurs vraies. Depuis R2021b, la [documentation de svd](https://www.mathworks.com/help/matlab/ref/double.svd.html) indique une sortie NaN pour les données non finies. L’essai couvre ici une sortie. Les [résultats numériques](calcul-072.md) signalent les limites restantes.

## Ouvrir les deux modèles

- [sim072.mdl](../examples/sim072.mdl) fait varier une entrée toutes les 0,5 s sur une grille de 0,125 s. Sur quatre secondes, le retard déclenche un événement à 1,5 s, puis le détecteur revient à zéro à 2 s. Les autres voies montrent une boucle avec zone morte.
- [joule072.mdl](../examples/joule072.mdl) associe deux résistances et une masse thermique. Utilisez 0,05 s avec un pas de 0,00005 s. La température est commune, les puissances se calculent séparément. Consultez le [bilan physique](simulation-072.md) pour les unités et les contraintes.

Pour reproduire la qualification, consultez les [campagnes appariées](performances-072.md), le [catalogue](couverture-072.md) et les [parcours de VS Code](interface-072.md). Les mesures MathWorks requièrent un environnement distinct équipé des produits correspondants. Aucun de ces produits n’est requis pour exécuter les exemples du dépôt avec le moteur embarqué.
