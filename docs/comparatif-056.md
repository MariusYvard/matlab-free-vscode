# Ouvrir un projet MATLAB dans VS Code · 22 décembre 2026

Ce relevé compare les fonctions décrites par les éditeurs et les parcours testés de MATLAB Free. Aucun chronométrage croisé avec MATLAB lancé par les deux autres extensions. Les versions concurrentes correspondent aux manifestes de leurs dépôts. Les avis Marketplace, les versions réellement installées chez les utilisateurs et les démonstrations vidéo n’ont pas été vérifiés indépendamment. « ND » indique une fonction non établie par les sources consultées.

- [shinyypig, fiche et démonstration](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) · [manifeste 0.5.5](https://github.com/shinyypig/matlab-in-vscode/blob/cc9bff5a/package.json). Dernier commit principal observé le 16 août 2025, [fusion de la correction 56](https://github.com/shinyypig/matlab-in-vscode/pull/56). Le [ticket 55](https://github.com/shinyypig/matlab-in-vscode/issues/55) sur l’affichage des variables reste ouvert malgré ce correctif. Les [caractères illisibles](https://github.com/shinyypig/matlab-in-vscode/issues/54) et [pause](https://github.com/shinyypig/matlab-in-vscode/issues/51) sont signalés. Les tickets [49](https://github.com/shinyypig/matlab-in-vscode/issues/49) sur le lancement et [53](https://github.com/shinyypig/matlab-in-vscode/issues/53) sur les variables sont clos. Les signalements ne prouvent pas la présence d’un défaut aujourd’hui.
- [MathWorks, fiche](https://marketplace.visualstudio.com/items?itemName=MathWorks.language-matlab) · [manifeste 1.3.17](https://github.com/mathworks/MATLAB-extension-for-vscode/blob/88677bb6/package.json), [fusion du 14 décembre 2026](https://github.com/mathworks/MATLAB-extension-for-vscode/pull/360). Tickets ouverts sur les [colonnes de tables](https://github.com/mathworks/MATLAB-extension-for-vscode/issues/362), les [projets et mises à jour du Workspace](https://github.com/mathworks/MATLAB-extension-for-vscode/issues/350) et la [navigation dans les classes](https://github.com/mathworks/MATLAB-extension-for-vscode/issues/347). Les tickets de [complétion dans le terminal](https://github.com/mathworks/MATLAB-extension-for-vscode/issues/351) et de [sortie au démarrage](https://github.com/mathworks/MATLAB-extension-for-vscode/issues/358) sont clos.

## Lecture par parcours

La difficulté et la priorité concernent le travail restant dans MATLAB Free. P1 bloque certaines reprises de projets, P2 touche le confort ou la couverture courante, P3 élargit l’offre.

| Fonctionnalité | MATLAB Free 0.55 | MATLAB Free 0.56 | shinyypig | MathWorks | Compatibilité 0.56 | Preuve ou source | Difficulté | Priorité |
|---|---|---|---|---|---|---|---|---|
| Installation et calcul hors ligne | Rust embarqué | Idem | MATLAB local, option Python sous Windows | Édition seule possible, MATLAB R2021b+ pour exécuter | Sous-ensemble | Fiches ci-dessus et [contrôle](../test/check_vsix.py) | Haute | P1 |
| Fichier, section, ligne et avance | Oui | Idem | Oui, terminal MATLAB | Fichier et section | Partielle | [Commandes](../extension/src/extension.ts) | Moyenne | P2 |
| Console, historique et interruption | Locaux | Reprise après sortie imprévue sous conditions | Terminal et arrêt | Terminal MATLAB | Partielle | [Session](workers-056.md) | Haute | P1 |
| Répertoire actif et éditeur MATLAB | Résolution locale | Idem | Commandes directes MATLAB | Projet MATLAB | Pas de synchronisation MATLAB | [Recherche](../extension/src/ProjectPath.ts) | Haute | P2 |
| Variables et grandes matrices | Pagination, édition, annulation | Saut ligne et colonne au clavier | Vue des variables et Workspace MATLAB | Vue Workspace | Doubles 2D sous limites | [Test bilingue](../extension/test/variables-ui.cjs) | Moyenne | P1 |
| MAT v7.3 | Cellules simples | Cellules imbriquées et caractères | Lecture via MATLAB | Lecture via MATLAB | Bornée | [Données](donnees-056.md) | Haute | P1 |
| Figures 2D et 3D | Webviews | Idem | Moteur MATLAB | Moteur MATLAB | Partielle | [Rendu](../extension/test/render.cjs) | Haute | P2 |
| Débogage, points d’arrêt | Pile et conditions | Idem | Ouverture dans l’éditeur MATLAB | Intégré | Partielle | [Tests](../extension/test/debugger.cjs) | Haute | P1 |
| Complétion, signatures, F12 | Méthodes directes | Héritage simple public | ND pour héritage | Serveur de langage | Statique | [Tests](../extension/test/navigation.cjs) | Haute | P1 |
| F2, références, packages | Fonctions résolues | Renommage hérité absent | ND | Langage et projets | Partielle | [Navigation](../extension/src/Navigation.ts) | Haute | P1 |
| Classes, objets au calcul | Non général | Non général | Avec MATLAB | Avec MATLAB | Navigation seulement sur la démo | [Exemple](../examples/project056) | Haute | P1 |
| Tests unitaires | Sous-ensemble TestCase | Deux assertions de longueur | Via MATLAB, panneau ND | Tests MATLAB | Partielle | [Suite](../examples/tests/testLength056.m) | Moyenne | P2 |
| Formatage, diagnostics | Locaux | Idem | Coloration annoncée | Analyse de code | Partielle | [Formatage](../extension/test/format.cjs) | Moyenne | P2 |
| Live Scripts, projets | Extraction, chemins locaux | Idem | ND pour édition MLX | Projets et notebooks documentés | Pas d’éditeur MLX complet | [Limites](compatibilite.md) | Haute | P2 |
| Simulink, Simscape | Sous-ensemble | MIMO à deux périodes, condensateurs parallèles | Selon produits MATLAB disponibles | Selon produits disponibles | Pas d’équivalence de bibliothèques | [Simulation](simulation-056.md) | Haute | P1 |
| Reprise de session | Sauvegarde mixte | Restauration native corrigée | Session MATLAB | Session MATLAB | 2 Mio pour le point de reprise | [Contrat](../core/src/checkpoint.rs) | Haute | P1 |
| Accessibilité, localisation | FR et EN partielles | Accès direct par coordonnées, focus | ND | ND | Pas d’audit lecteur d’écran | [Vue](../extension/src/VariableExplorerPanel.ts) | Moyenne | P2 |

**Avantage qui subsiste pour shinyypig.** Pour un projet nécessitant les objets MATLAB, ses toolboxes ou l’éditeur MATLAB, l’exécution dans une installation compatible conserve l’environnement attendu. La 0.56 améliore l’inspection et la reprise autonome. Elle ne démontre ni une couverture équivalente de ces projets ni une supériorité de vitesse sur une extension concurrente.

## Ce qui change pour une personne qui travaille sur un projet

| Situation | Démarche documentée | Ce que permet le parcours local |
|---|---|---|
| Ouvrir MATLAB depuis VS Code | [shinyypig](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) peut démarrer le terminal au premier clic et demander de relancer la commande. Sous Windows, sa documentation conseille le moteur Python de MATLAB. | Installer le VSIX seul et exécuter une section compatible. Les applications et toolboxes non prises en charge restent une raison de conserver MATLAB. |
| Inspecter après une exécution | La [vue de shinyypig](https://github.com/shinyypig/matlab-in-vscode#view-workspace) demande un dossier ouvert et passe par un CSV temporaire qui peut subsister après une erreur. | La page de matrice utilise les données de la session via une trame binaire. Le test vérifie l’accès par coordonnées, l’édition, l’annulation et le refus d’une page périmée. |
| Modifier une valeur | [MathWorks](https://github.com/mathworks/MATLAB-extension-for-vscode#view-matlab-workspace-content) décrit une grille en lecture seule pour les matrices et les tables avec MATLAB R2023a ou ultérieur. Certaines modifications en ligne existent dans le Workspace. | Le cas testé de MATLAB Free concerne une matrice réelle de taille bornée. La grille de tables et l’édition générale des structures manquent. |
| Tester une base de code | [MathWorks](https://github.com/mathworks/MATLAB-extension-for-vscode) intègre les projets et le panneau Tests avec MATLAB R2021b ou ultérieur. | Les assertions locales couvrent aussi la longueur. La traduction des tests reste limitée et peut interrompre le cas plus tôt que MATLAB. |

Les liens vers les captures et animations de la fiche shinyypig étaient présents. Leur contenu visuel n’a pas pu être examiné de façon fiable. Aucun classement ergonomique n’est déduit de ces liens.

## Autres pistes

[MATLAB Language Server](https://github.com/mathworks/MATLAB-language-server), [MISS_HIT](https://github.com/florianschanda/miss_hit), [Interactive Terminal](https://marketplace.visualstudio.com/items?itemName=apommel.matlab-interactive-terminal) et [H5 Viewer](https://marketplace.visualstudio.com/items?itemName=meijiahao.vscode-h5-viewer) donnent des points de comparaison pour les symboles, diagnostics, terminaux et données. Le [module public Fourier Analysis](https://github.com/MathWorks-Teaching-Resources/Fourier-Analysis) propose un corpus pédagogique avec une édition MLX historique et des exercices utilisant le calcul symbolique. Sa licence affichée est BSD-3-Clause. Aucune exécution de ce corpus ni reprise de son code dans cette version.

[Consulter le comparatif historique par usage et par format](comparatif-050.md).
