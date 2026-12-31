# Exécution MATLAB dans VS Code · comparaison 0.72 · 31 décembre 2026

Les cinq fiches Marketplace ont été consultées pendant la qualification. Les fonctionnalités concurrentes sont déclaratives. Aucun chronométrage ou essai d’installation comparatif des cinq autres extensions n’a été réalisé.

| Extension et fiche | Chemin d’exécution documenté | Édition et inspection | Simulation |
|---|---|---|---|
| [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) | Terminal MATLAB, backend Python proposé sur Windows | Envoi de code, vue des variables et ouverture de l’éditeur MATLAB | Aucune exécution SLX autonome documentée dans la fiche |
| [Matlab in VSCode Fixed](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) | Même dépendance au moteur MATLAB | Correctifs annoncés pour l’inspection Windows et les chemins | Même réserve |
| [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) | Exécutable MATLAB dans le PATH | Sorties non graphiques dans VS Code | Pas de solveur embarqué documenté |
| [MathWorks](https://marketplace.visualstudio.com/items?itemName=MathWorks.language-matlab) | MATLAB R2021b ou ultérieur pour exécuter | Édition de base sans installation, exécution et débogage avec MATLAB | Accès tributaire des produits installés et de leurs licences |
| [Octave Execution](https://marketplace.visualstudio.com/items?itemName=LucasFA.octaveexecution) | Octave installé et accessible dans le terminal | Document ou ligne, terminal persistant, extraits de code, tracés dans le terminal | Couverture de modèles non établie |
| [RunMat](https://runmat.com/matlab-online) | Runtime indépendant, navigateur, bureau hors ligne et CLI | Console, fichiers .m, graphiques 3D, vérification de projet annoncée | Simulink indiqué comme non pris en charge |
| [MATLAB Free](version-072.md) | VSIX local, Rust compilé en WebAssembly SIMD ou pour cinq cibles natives | Fichiers, sections, sélection, console, exploration, débogage partiel, figures, matrice avec mesure et export de région | Import d’un sous-ensemble de SLX et MDL, cadences héritées, rétroaction avec zone morte et plaque commune à deux sources de chaleur |

## Choisir pour un projet

- **Code adossé aux produits MathWorks.** La fidélité des fonctions et des toolboxes dépend de la version et des licences du moteur installé. L’extension officielle documente la navigation et la complétion. Conserver MATLAB pour vérifier les classes complexes, les points d’arrêt avancés, les types spécialisés, les bibliothèques et les modèles hors périmètre. Une absence de précision sur une fiche reste indéterminée.
- **Calcul sans installation MATLAB.** Octave Execution demande une installation séparée. RunMat documente un environnement complet distinct de VS Code. Son nombre de fonctions annoncé ne mesure pas la conformité par signature. MATLAB Free embarque ses moteurs, lit des formats scientifiques dont un sous-ensemble de MAT et permet de confronter les résultats aux références de la livraison sans compte en ligne. Les chemins de fichiers, les plugins de projet et les formats ne sont pas universels.
- **Inspection dans VS Code.** La 0.72 étend la sélection au clavier et mesure la valeur efficace des échantillons finis. Le [projet capteur](../examples/project072/main072.m) illustre la résolution de quatre dépendances, dont trois classes, depuis un même dossier. Ces essais réduisent le nombre de cas nécessitant un aller-retour vers MATLAB. Les fonctions de navigation, de complétion et de débogage de MATLAB Free restent partielles. Aucun gain relatif d’ergonomie n’a été mesuré.

Le [bilan des paquets](version-072.md) donne les tailles et les plateformes réellement testées. Les [mesures](performances-072.md) séparent démarrage, calcul et affichage. Les essais de MATLAB R2025b n’utilisent aucune extension concurrente. Il manque des installations comparables pour classer taille totale avec dépendances, latence, autonomie en cas de licence hors ligne et facilité de prise en main. Aucune conclusion de vitesse relative à shinyypig ne découle du seul temps de MATLAB.
