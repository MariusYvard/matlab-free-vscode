# MATLAB Free et les autres parcours VS Code

Relevé des fiches Marketplace le 22 décembre 2026. La [comparaison précédente](comparatif-059.md) et les [versions relevées](comparatif-058.md) donnent le contexte. Les autres extensions n’ont pas été installées pour ce bilan. Aucun classement de vitesse, de fiabilité ou de couverture n’en découle.

| Parcours documenté par l'éditeur | Ce que change la 0.60 de MATLAB Free |
|---|---|
| [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) présente les variables dans une webview à partir d’un CSV temporaire. | Le lecteur de fichiers MAT v7.3 peut calculer un produit creux, le prévisualiser puis importer le résultat seul sous conditions. Le CSV des graphiques est enregistré à la demande. |
| [Matlab in VSCode Fixed](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) documente la gestion des fichiers auxiliaires et la fiabilité de lecture du CSV sous Windows. | L'exemple [project060](../examples/project060) vérifie la navigation dans les dossiers de classes répartis sur deux racines. Cette navigation statique ne valide pas l’exécution complète des objets. |
| [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) affiche les résultats dans le terminal et les graphiques dans une fenêtre séparée. | Le zoom X lié, les angles de caméra et les voies synchronisées du Scope donnent un parcours de mesure dans l’éditeur. [Exemples](version-060.md). |
| [MATLAB par MathWorks](https://marketplace.visualstudio.com/items?itemName=MathWorks.language-matlab) demande une installation de MATLAB pour exécuter le code et accéder aux fonctions avancées. | Le moteur embarqué progresse sur les interpolations, les FFT inverses, les filtres et les résistances thermiques. Un modèle exigeant d’autres blocs, les produits complets ou un solveur non pris en charge doit encore être validé dans son environnement d’origine. |

Le [bilan](performances-060.md) distingue les références MATLAB, les modèles Simulink importés, les circuits comparés par les sorties, et les mesures de temps de l’extension. Les essais locaux de l’extension ne permettent pas d’inférer la vitesse des outils concurrents.
