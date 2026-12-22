# Choisir son environnement MATLAB dans VS Code · 22 décembre 2026

## Trois concurrents directs et la référence officielle

Le catalogue public du Marketplace et les quatre manifestes distribués ont été consultés séparément. La branche principale du dépôt de shinyypig décrit désormais **Fixed**. La mention « shinyypig 0.5.5 » du [bilan précédent](comparatif-057.md) désignait ce code. La fiche historique reste en 0.5.4. Les deux extensions déclarent les mêmes neuf identifiants de commandes. Les installer ensemble ne fait donc pas partie du scénario proposé.

| Fiche | Version distribuée | Mise à jour UTC | Notes agrégées accessibles | Parcours caractéristique |
|---|---|---|---|---|
| [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) | 0.5.4 | 19 juin 2025 | 5/5 sur 6 | Lancer une cellule et observer les variables via un CSV temporaire dans le dossier ouvert |
| [Matlab in VSCode (Fixed)](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) | 0.5.5 | 16 août 2025 | Aucun agrégat retourné | Même parcours, correctifs Windows annoncés sur le chemin de la fonction d’inspection et la lecture du CSV, copie automatique de fichiers auxiliaires |
| [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) | 1.0.2 | 29 mars 2019 | 4,67/5 sur 3 | Lancer un fichier depuis la palette, lire le terminal et ouvrir les graphes dans une fenêtre séparée |
| [MATLAB par MathWorks](https://marketplace.visualstudio.com/items?itemName=MathWorks.language-matlab) | 1.3.17 | 14 décembre 2026 | 4,52/5 sur 33 | Éditer sans MATLAB, exécuter avec R2021b ou ultérieur et inspecter le Workspace à partir de R2023a |

Les notes reposent sur de petits effectifs. Les commentaires individuels et le déroulement des démonstrations n’ont pas été vérifiés. Les comparaisons concurrentielles portent sur les fiches, manifestes, dépôts et tickets. Aucune exécution chronométrée des quatre extensions. Le [banc MATLAB](performances-058.md) mesure les moteurs et les workers indépendamment de ces extensions.

## Évolution par parcours

Les [versions 0.55 et 0.56](comparatif-056.md) et la [0.57](comparatif-057.md) détaillent le point de départ. Dans la colonne commune aux deux variantes shinyypig, « les deux » couvre les deux fiches, « Fixed » signale la différence documentée. ND signifie que les sources examinées ne permettent pas de conclure. Une possibilité offerte par MATLAB peut dépendre d’un produit installé et de sa licence.

| Parcours | 0.57 | 0.58 et limite vérifiable | shinyypig 0.5.4 / Fixed 0.5.5 | Code Run | MathWorks | Difficulté / priorité |
|---|---|---|---|---|---|---|
| Installation et calcul hors ligne | Rust local | [Six VSIX](../test/check_vsix.py), sous-ensemble embarqué | MATLAB, moteur Python conseillé sous Windows | MATLAB dans le PATH, macOS testé par l’auteur | Édition autonome, calcul MATLAB | Haute / P1 |
| Script, ligne et section | Ligne avec avance, section, fichier | [Commandes locales](../extension/src/extension.ts) | Les deux, ligne avec avance et cellule | Commande fichier | Fichier, sélection, section | Moyenne / P2 |
| Console, historique et arrêt | Session locale | [Sorties groupées](../extension/src/RustTools.ts), interruption et reprise sous conditions | Terminal MATLAB et arrêt, historique intégré ND | Terminal | Fenêtre de commandes MATLAB | Haute / P1 |
| Variables et Workspace | Inspecteur paginé | [Édition, annulation et refus des états périmés](../extension/test/variables-ui.cjs) | CSV pour les deux, reprises de lecture annoncées par Fixed | ND | Trier, renommer, supprimer | Haute / P1 |
| Matrices | Édition de doubles | [Cellule de la trame active](../extension/test/host057.cjs) | Détails et Workspace MATLAB | ND | Édition en ligne limitée, grille ouverte en lecture seule | Haute / P1 |
| Données MAT | Lecture CSC | [Nouvelle copie creuse](donnees-058.md), une variable bornée | Via MATLAB | Via script | Via MATLAB | Haute / P1 |
| Figures | Vues 3D liées | [Écarts, zoom et plans](version-058.md), pas de modèle complet des objets graphiques | Figures MATLAB et réglages au démarrage | Fenêtre séparée | Figures MATLAB | Haute / P1 |
| Débogage | Édition à l’arrêt | [Fermeture de session](../extension/src/Debugger.ts), pas à pas partiel | Ouvrir dans MATLAB | Non selon l’auteur | Débogueur MATLAB | Haute / P1 |
| Complétion, signatures et définition | Méthodes simples | [Propriétés héritées](../extension/test/navigation.cjs), résolution statique | Documentation et coloration, déduction ND | ND | Serveur de langage | Haute / P1 |
| Renommage, classes et packages | Portée locale | [Cas ambigus refusés](../extension/src/Navigation.ts), objets non généraux | MATLAB pour l’exécution | Via script | Intégration de langage | Haute / P1 |
| Tests unitaires | Sous-ensemble de TestCase | [Découverte et exécution](../examples/tests), assertions partielles | Via MATLAB | Via script | Test Explorer MATLAB | Moyenne / P2 |
| Formatage et diagnostics | Locaux | [Formatage](../extension/test/format.cjs) et diagnostics limités | Coloration annoncée | ND | Analyseur MATLAB | Moyenne / P2 |
| Projets et Live Scripts | Chemins et extraction | [Exemple de classe](../examples/project058), pas d’édition MLX complète | Dossier courant, ouverture MATLAB | Fichier | Projets, aperçu de Live Scripts | Haute / P1 |
| Simulink et Simscape | Deux cadences | [Événements, Scope, RC et RL](simulation-058.md), modèles ciblés | Selon installation MATLAB | Via script | Selon installation MATLAB | Haute / P1 |
| Reprise de session | Journal et point de reprise | [Conditions et risques](architecture-058.md) | Session MATLAB | ND | Session MATLAB | Haute / P1 |
| Accessibilité et langues | Variables FR/EN | [Repères au clavier](../extension/test/viewer.cjs), figures en français, lecteur d’écran non audité | Ressources traduites du dépôt, accessibilité ND | ND | ND pour ces parcours | Moyenne / P2 |

## Ce que les tickets changent pour les essais

- **shinyypig.** La [fusion du 16 août 2025](https://github.com/shinyypig/matlab-in-vscode/commit/cc9bff5a53) intègre les travaux sur la vue des variables. Le [ticket 53](https://github.com/shinyypig/matlab-in-vscode/issues/53) est clos. Les signalements [52](https://github.com/shinyypig/matlab-in-vscode/issues/52), [54](https://github.com/shinyypig/matlab-in-vscode/issues/54) et [55](https://github.com/shinyypig/matlab-in-vscode/issues/55) restent ouverts. Pour distinguer les variantes, tester sur deux dossiers neufs les chemins accentués, une variable complexe, une erreur puis une seconde lecture. Vérifier les fichiers laissés dans chaque dossier. MATLAB Free transporte les pages de variables en mémoire. Les deux variantes restent préférables pour piloter une installation MATLAB et retrouver ses fonctions et boîtes à outils.
- **Bram Vanbilsen.** La [dernière fusion observée](https://github.com/bramvbilsen/Matlab-Code-Run-for-VS-Code/commit/2e2ad95b4f) concerne une dépendance. Le [ticket 23](https://github.com/bramvbilsen/Matlab-Code-Run-for-VS-Code/issues/23) est clos. Les demandes de [cellule seule](https://github.com/bramvbilsen/Matlab-Code-Run-for-VS-Code/issues/25) et de [ligne ou sélection](https://github.com/bramvbilsen/Matlab-Code-Run-for-VS-Code/issues/20) ainsi que le [second lancement](https://github.com/bramvbilsen/Matlab-Code-Run-for-VS-Code/issues/11) sont ouverts. Rejouer deux fois le fichier, puis sa dernière section. Code Run privilégie un lancement simple avec une fenêtre de figure indépendante.
- **MathWorks.** La [1.3.17](https://github.com/mathworks/MATLAB-extension-for-vscode/commit/88677bb62a) conserve l’avantage des projets, tests et bibliothèques MATLAB existants. La [sortie au démarrage](https://github.com/mathworks/MATLAB-extension-for-vscode/issues/358) est close. Les tickets [347](https://github.com/mathworks/MATLAB-extension-for-vscode/issues/347), [350](https://github.com/mathworks/MATLAB-extension-for-vscode/issues/350) et [362](https://github.com/mathworks/MATLAB-extension-for-vscode/issues/362) suggèrent trois contrôles distincts sur les propriétés statiques, le rafraîchissement du Workspace et les noms de colonnes de tables.

Un ticket ouvert décrit un signalement. Il ne prouve ni sa reproduction sur la version distribuée ni son absence chez MATLAB Free. Le gain concret de cette itération est de pouvoir comparer deux points et mesurer un signal dans VS Code sans lancer MATLAB. Le coût d’installation, la vitesse d’affichage et la compatibilité des projets tiers restent à mesurer sur les mêmes machines avec les extensions installées séparément.
