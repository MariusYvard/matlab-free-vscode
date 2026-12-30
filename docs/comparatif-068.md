# Exécution MATLAB dans VS Code · comparaison 0.68

Les quatre fiches Marketplace ont été consultées pendant la qualification. Les fonctionnalités concurrentes sont déclaratives. Aucun chronométrage ou essai d’installation comparatif des quatre autres extensions n’a été réalisé.

| Extension et fiche | Chemin d’exécution documenté | Édition et inspection | Simulation |
|---|---|---|---|
| [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) | Terminal MATLAB, backend Python proposé sur Windows | Envoi de code, vue des variables et ouverture de l’éditeur MATLAB | Aucune exécution SLX autonome documentée dans la fiche |
| [Matlab in VSCode Fixed](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) | Même dépendance au moteur MATLAB | Correctifs annoncés pour l’inspection Windows et les chemins | Même réserve |
| [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) | Exécutable MATLAB dans le PATH | Sorties non graphiques dans VS Code | Pas de solveur embarqué documenté |
| [MathWorks](https://marketplace.visualstudio.com/items?itemName=MathWorks.language-matlab) | MATLAB R2021b ou ultérieur pour exécuter | Édition de base sans installation, exécution et débogage avec MATLAB | Accès tributaire des produits installés et de leurs licences |
| [MATLAB Free](version-068.md) | Rust local, édition portable SIMD et cinq éditions natives | Scripts et sections, exploration des variables, débogage partiel, figures, Scope et seuils | Sous-ensemble de SLX et MDL, boucles affines et jonctions thermiques ciblées |

L’intérêt de la 0.68 est de pouvoir étudier les exemples de signal et de simulation hors ligne dans VS Code. La capacité à exécuter les bibliothèques MathWorks générales, les objets spécialisés et les projets utilisant des extensions binaires reste plus large avec un environnement MATLAB équipé des produits correspondants. Aucune conclusion de vitesse face à une autre extension ne découle des mesures de MATLAB Free.
