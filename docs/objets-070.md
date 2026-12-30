# Classes MATLAB et introspection · 0.70.0

Dans [le projet de mesure](../examples/project070/reflect070.m), une classe dérivée surcharge la méthode publique de sa mère. Elle utilise l’implémentation parente et applique un facteur privé. Le test vérifie la valeur obtenue, la visibilité des méthodes et la forme du résultat pour un tableau de deux objets.

- [isprop](https://www.mathworks.com/help/matlab/ref/isprop.html) recherche une déclaration dans la chaîne des classes. Une propriété protégée ou privée peut exister même si sa lecture est interdite. La recherche ne déclenche aucun accesseur. Sur un tableau homogène accepté par le moteur, le résultat logique reprend les deux dimensions du tableau.
- [ismethod](https://www.mathworks.com/help/matlab/ref/ismethod.html) retient la première déclaration applicable et exige une méthode publique visible. La recherche ignore les constructeurs des ancêtres.
- Le répartiteur résout les membres à partir de la classe de l’objet. La consultation du catalogue n’accorde aucun droit de lecture ou d’exécution supplémentaire.

Les [tests de session](../core/tests/reflection070.rs) tentent une lecture protégée, une lecture privée et un appel privé puis recalculent la mesure sur l’objet existant. L’exemple fourni teste dix résultats dans MATLAB et dans le moteur. Ces contrôles s’ajoutent aux essais de restauration et aux 21 refus du projet 0.67.

## Limites

Ces prédicats ciblent les classes chargées par le projet et les déclarations comprises par le moteur. Les classes intégrées propriétaires, les méthodes héritées implicitement de toutes les classes système, les métaclasses dynamiques, les tableaux hétérogènes et l’héritage multiple ne sont pas couverts. La profondeur d’héritage reste bornée à huit classes. Le format d’instantané n’a pas changé.
