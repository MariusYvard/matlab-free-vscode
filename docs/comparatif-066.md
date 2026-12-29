# Comparatif VS Code — 29 décembre 2026

La comparaison des autres extensions repose sur leurs fiches publiques. Aucun chronométrage concurrent ni test croisé de leurs versions n’a été réalisé. Les performances comparées dans ce dépôt concernent seulement les moteurs MATLAB Free identifiés dans les campagnes.

| Extension et fiche consultée | Exécution | Inspection et environnement |
|---|---|---|
| [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) | Pilotage de MATLAB. La fiche signale des prérequis possibles pour l’API Engine Python sous Windows. | Vue de l’espace de travail dans une webview. |
| [Matlab in VSCode Fixed](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) | Même modèle d’exécution, avec modifications du parcours de configuration. | Inspection des variables avec gestion de fichiers auxiliaires dans le dossier du projet. |
| [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) | La commande MATLAB doit être disponible dans le chemin système. | La fiche décrit le lancement de code. Les parcours industriels n’ont pas été évalués. |
| [MathWorks](https://marketplace.visualstudio.com/items?itemName=MathWorks.language-matlab) | Édition de base autonome. Exécution et fonctionnalités avancées à partir de MATLAB R2021b installé. | Points d’arrêt et projets, explorateur de tests. Consultation interactive du workspace à partir de R2023a. |
| [MATLAB Free](version-066.md) | Scripts et sections sur le sous-ensemble Rust, hors ligne, avec sélection de moteur local. | Exemples vérifiés accessibles hors ligne, inspection de variables, différence de surfaces, suivi de signaux et mesures d'intervalle. |

La 0.66 élargit l’usage autonome en calcul statistique et traitement du signal. Elle ajoute des scénarios de réseaux thermiques et de signaux vectoriels. Le coût d’adaptation reste important pour les projets qui dépendent de comportements propriétaires, de classes avancées, de blocs masqués ou de bibliothèques compilées. Une extension connectée à MATLAB accède aux produits effectivement installés et autorisés sur cette machine. L’exécution locale de MATLAB Free demeure limitée aux contrats implémentés. Les fiches ci-dessus ne suffisent pas à établir une équivalence avec Simulink ou Simscape.
