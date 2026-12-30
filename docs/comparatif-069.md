# Exécution MATLAB dans VS Code · comparaison 0.69 · 30 décembre 2026

Les quatre fiches Marketplace ont été consultées pendant la qualification. Les fonctionnalités concurrentes sont déclaratives. Aucun chronométrage ou essai d’installation comparatif des quatre autres extensions n’a été réalisé.

| Extension et fiche | Chemin d’exécution documenté | Édition et inspection | Simulation |
|---|---|---|---|
| [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) | Terminal MATLAB, backend Python proposé sur Windows | Envoi de code, vue des variables et ouverture de l’éditeur MATLAB | Aucune exécution SLX autonome documentée dans la fiche |
| [Matlab in VSCode Fixed](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) | Même dépendance au moteur MATLAB | Correctifs annoncés pour l’inspection Windows et les chemins | Même réserve |
| [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) | Exécutable MATLAB dans le PATH | Sorties non graphiques dans VS Code | Pas de solveur embarqué documenté |
| [MathWorks](https://marketplace.visualstudio.com/items?itemName=MathWorks.language-matlab) | MATLAB R2021b ou ultérieur pour exécuter | Édition de base sans installation, exécution et débogage avec MATLAB | Accès tributaire des produits installés et de leurs licences |
| [MATLAB Free](version-069.md) | Rust local, édition portable SIMD et cinq éditions natives | Scripts et sections, exploration des variables, débogage partiel, figures, Scope, cycles et seuils | Sous-ensemble de SLX et MDL, boucles saturées ciblées, projections de bus et sources de chaleur |

La 0.69 ajoute la calibration à groupes d’options, le calcul sur des pages de matrices et des scénarios de contrôle avec retour non linéaire et flux de chaleur. Les essais dans VS Code Windows et les références MathWorks sont détaillés dans le [bilan](version-069.md). L’avantage vérifiable tient à l’exécution locale de ces exemples sans installation MathWorks. Pour les classes spécialisées, les toolboxes complètes, le débogage général et l’exécution de projets MATLAB sans adaptation, la référence reste MATLAB avec les produits concernés. Le tableau ne classe pas la vitesse des extensions.
