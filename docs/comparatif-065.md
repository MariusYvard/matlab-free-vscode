# Comparatif VS Code du 28 décembre 2026

Les quatre fiches Marketplace ont été consultées. Les concurrents n'ont pas été installés ni chronométrés. Une fonction absente d’une fiche reste indéterminée. Les chronométrages publiés ici comparent des versions de MATLAB Free ou une exécution MATLAB distincte.

| Extension | Exécution, installation | Projets, débogage et données | Visualisation et simulation |
|---|---|---|---|
| [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) | Terminal MATLAB, exécution de fichier et sélection. Possibilité de passer par Python sur Windows | Espace de travail et inspection des variables. Ouverture dans l’éditeur MATLAB pour déboguer | Fonctions disponibles selon l’installation MATLAB. Aucun banc SLX autonome décrit |
| [Matlab in VSCode Fixed](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) | Fichier, cellule ou sélection dans MATLAB | Inspection des variables, gestion des erreurs et nouvelles tentatives | Aucune simulation hors MATLAB établie par cette fiche |
| [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) | Exécution via MATLAB disponible sur le PATH | Sorties texte dans le terminal. Navigation et débogage avancé non établis | Graphiques dans des fenêtres externes |
| [MATLAB par MathWorks](https://marketplace.visualstudio.com/items?itemName=MathWorks.language-matlab) | Édition de base sans installation, exécution avec MATLAB | Analyse, navigation, points d’arrêt, pas à pas, tests, variables selon la version installée | Le calcul dépend du MATLAB et des produits sous licence disponibles |
| [MATLAB Free](https://github.com/MariusYvard/matlab-free-vscode) | VSIX local, moteur Rust natif ou WASM. Scripts, sélections et sections dans le sous-ensemble décrit | Résolution des sources du projet et de classes, débogueur partiel, aperçu matriciel et reprise. Les objets des bibliothèques propriétaires restent à qualifier | Figures, sondes, coupes et Scope dans VS Code. Simulation locale de certains SLX/MDL et réseaux physiques |

**Évolution depuis la 0.64.** Un utilisateur de MATLAB Free peut construire des matrices par diagonales, utiliser sept familles de distributions, enregistrer des objets accompagnés de matrices creuses et comparer des surfaces sur une grille commune. Le nouveau modèle de démonstration comporte deux réseaux indépendants. L’écart fonctionnel avec les variantes de shinyypig se précise pour le travail hors ligne et la reprise autonome. Pour un projet exigeant l’intégralité d’une toolbox ou une classe propriétaire, la possibilité d’exécuter MATLAB installé reste un avantage de ces intégrations. Aucun classement de rapidité entre extensions n’est justifié.

## Références techniques et licences

Les sources publiques orientent la conception. Aucun nouveau code tiers n’est embarqué par cette version. Les licences indiquées sont celles observées dans les métadonnées des dépôts. Les obligations exactes se vérifient par version et dépendance lors d’une intégration.

| Domaine | Sources consultées | Décision |
|---|---|---|
| Langage et projets | [MATLAB](https://www.mathworks.com/products/matlab.html), [documentation](https://www.mathworks.com/help/matlab/), [index](https://www.mathworks.com/help/matlab/referencelist.html), [MathWorks](https://github.com/mathworks), [Octave](https://github.com/gnu-octave/octave) GPL-3.0 | Implémentations Rust indépendantes et confrontation des sorties. Pas de dépendance à Octave |
| FFT et calcul | [RustFFT](https://github.com/ejmahler/RustFFT), [nalgebra](https://github.com/dimforge/nalgebra), [Rayon](https://github.com/rayon-rs/rayon), métadonnées Apache-2.0 | Conserver les plans RustFFT et les noyaux du dépôt. Pas de nouveau pool de threads sur les petites FFT |
| Simulation et formats | [Simulink](https://www.mathworks.com/help/simulink/), [Simscape](https://www.mathworks.com/help/simscape/), [SLX2MDL](https://github.com/mdstepha/SLX2MDL) MIT, [SUNDIALS](https://github.com/LLNL/sundials) BSD-3-Clause, [matio](https://github.com/tbeu/matio) BSD-2-Clause | Conserver le lecteur local et la résolution topologique. Un moteur DAE externe demanderait de qualifier compilation, ABI et WASM |
| Figures et diagrammes | [Plotly.js](https://github.com/plotly/plotly.js), [Cytoscape.js](https://github.com/cytoscape/cytoscape.js), MIT | Conserver les trames binaires et la scène locale. Pas de ressources distantes dans les démonstrations |
| WASM | [V8](https://v8.dev/blog/liftoff), [Wasmtime](https://github.com/bytecodealliance/wasmtime) Apache-2.0 | Tester les niveaux de compilation du moteur intégré à Node. Un autre runtime ne reproduirait pas les conditions de l’hôte VS Code |


### Correctifs de la 0.65

La révision 2 exécute [48 fonctions supplémentaires](toolbox-065.md) dans le moteur autonome et compare un [scénario de 13 blocs](blocs-065.md) au SLX créé par Simulink. Les extensions qui pilotent MATLAB restent dépendantes de la version et des produits effectivement installés pour ce scénario. La portée du moteur Rust sur un projet utilisant une toolbox complète reste à vérifier fonction par fonction. Les comparaisons de latence de la [qualification](performances-065.md) portent sur MATLAB Free et sur les calculs MATLAB de référence. Elles ne mesurent pas les autres extensions.
