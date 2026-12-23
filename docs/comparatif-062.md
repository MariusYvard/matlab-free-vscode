# MATLAB Free et les extensions d’exécution · 23 décembre 2026

Les trois fiches Marketplace ont été consultées. Les comparaisons de temps portent sur le moteur MATLAB et MATLAB Free. Aucun temps de démarrage, d’éditeur ou de rendu n’a été mesuré chez ces concurrents.

| Extension | Utilisation indiquée par son auteur | Évolution de MATLAB Free depuis la 0.61 |
|---|---|---|
| [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) | Cellule ou ligne, terminal MATLAB, option Python, inspection des variables, interruption | Les objets partagés avec alias, les tableaux d’objets valeur et les produits par pages permettent d’exécuter davantage de projets sans session MATLAB. Les classes avancées et les bibliothèques installées dans MATLAB gardent un avantage pour le pilotage du logiciel original. |
| [Matlab in VSCode Fixed](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) | Exécution de fichier et de cellule, espace de travail MATLAB et moteur Python en option | L’éditeur autonome propose 230 exemples ou signatures documentés. Un survol et une comparaison numérique ne fournissent aucune garantie pour les autres signatures du même nom. |
| [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) | Sortie textuelle dans le terminal VS Code et graphiques dans une autre fenêtre | Dans les vues intégrées, on peut parcourir une trajectoire 3D par grands sauts, viser les extrema du Scope et étudier les dix sorties du modèle électrothermique. |

L’[extension officielle](https://github.com/mathworks/MATLAB-extension-for-vscode), le [serveur de langage](https://github.com/mathworks/MATLAB-language-server), la [grammaire](https://github.com/mathworks/MATLAB-Language-grammar) et le [moteur Python](https://github.com/mathworks/matlab-engine-for-python) illustrent des couches différentes de l’écosystème. Un nom reconnu par une grammaire ne démontre pas son exécution. Le [modèle de véhicule électrique](https://github.com/mathworks/Simscape-Battery-Electric-Vehicle-Model) fournit un exemple de projet externe dont l’import complet reste à qualifier.

Pour choisir un environnement, exécuter d’abord le calcul représentatif du projet et contrôler les types, les dimensions, les unités, les changements d’état et la précision recherchée. Les [cas mesurés](couverture-062.md) et les [bornes de l’import](simulation-062.md) permettent d’identifier les dépendances à vérifier avant migration.

[Comparatif 0.61](comparatif-061.md) · [Guide 0.62](version-062.md)
