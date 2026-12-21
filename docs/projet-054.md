# Navigation dans les classes MATLAB en 0.54.0

## Parcours de navigation

Ouvrir [project054](../examples/project054) dans un dossier local de confiance. Dans [main054.m](../examples/project054/main054.m), utiliser F12 sur `Sensor054` à l’appel du constructeur puis sur `gain`. Le premier curseur cible le constructeur et le second la méthode statique publique dans [Sensor054.m](../examples/project054/+lab054/Sensor054.m). Le survol de gain propose la signature et le commentaire d’aide.

Après `lab054.Sensor054.`, le fournisseur de complétion de projet propose `gain`. Il écarte la méthode d’instance `read` et la méthode privée `hidden`. Dans le fichier de classe, la vue Plan regroupe les méthodes sous la classe. Les méthodes privées y restent visibles pour faciliter la lecture du fichier.

## Ce qui reste limité

- Cette démonstration porte sur l’éditeur. Elle ne valide pas l’exécution des classes de package ou des méthodes statiques par le moteur.
- Les fichiers doivent suivre la forme `classdef Nom` dans Nom.m, avec des blocs methods, des en-têtes sur une ligne et des fins de bloc isolées. Les attributs reconnus pour la navigation statique sont Static, Access public et Sealed. Les classes sans constructeur explicite renvoient à leur déclaration.
- Les noms de classe peuvent être qualifiés ou importés en tête de script. Pas d’inférence des types d’instances, d’héritage, de dossiers @classe, de surcharge ni de renommage F2 de méthodes. Les formats complexes ou incomplets peuvent retrouver l’ancien plan à plat. Les limites sont de 1 Mio, 50 000 lignes et 256 méthodes.

Dans extension, lancer `node --test --test-name-pattern "classes •" test/navigation.cjs`. Les contrôles utilisent une doublure de VS Code. Ils vérifient les positions CRLF, le classement des méthodes, les imports, les noms masqués et la complétion statique.
