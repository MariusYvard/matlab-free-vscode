# Architecture et reprise · audit 0.58.0

| Mesure | [0.56](architecture-056.md) | [0.57](architecture-057.md) | [0.58](https://github.com/MariusYvard/matlab-free-vscode/commit/afdd5d7e84479fb70660d41cab985291db4a95df) |
|---|---:|---:|---:|
| Modules des trois points d’entrée | 45 | 46 | 48 |
| Liens internes retenus par esbuild | 90 | 92 | 95 |
| Cycles statiques | 0 | 0 | 0 |
| Identifiants de protocole | 36 | 36 | 36 |
| Fichiers dans l’arbre de code | — | 877 | 898 |
| Octets des fichiers suivis, rapports compris | — | 95 263 169 | 120 740 787 |

Les contrôles `node test/bundles.cjs` et `python test/protocol.py` mesurent les imports retenus et les identifiants. Le premier donne en local 283 230 octets pour l’extension, 5 801 pour le worker et 90 747 pour le lecteur de figures minifiés. Les dépendances de types, les communications asynchrones et le moteur Rust échappent au graphe des imports. L’arbre Git inclut les historiques de performances. À terme, déplacer ces gros fichiers vers des archives immuables avec empreinte et conserver une synthèse consultable hors ligne.

## Du script à la mesure

```mermaid
flowchart LR
  CMD[Section ou fichier] --> RT[RustTools]
  RT --> W[Worker Node]
  W -->|MFV1 ou profil MFV2| N[Processus Rust]
  W -->|portable ou reprise| A[WebAssembly]
  W --> J[Journal en mémoire]
  W -->|résultats| RT
  RT --> V[Variables]
  RT --> O[Canal de sortie]
  RT -->|coordonnées et métadonnées| F[Figures]
  F --> X[Axes 2D et SVG]
  F --> C[Canvas ou WebGL 2]
  M[Éditeur de blocs] --> W
  M --> S[Scope et statistiques]
  H[MAT local] --> P[Lecteur par pages]
  P -->|sélection dense| RT
  P -->|variable CSC complète| E[MatSparseWriter]
  E -->|création exclusive| D[Nouveau fichier MAT]
```

Le calcul et le rendu ont des états séparés. Le [module Axes](../extension/src/Axes.ts) garde le repère et les limites dans la vue. La fermeture de la vue les libère. La mesure sur un nuage ou une surface utilise les coordonnées d’origine, même avec des sommets compactés pour WebGL. [GpuScatter](../extension/src/GpuScatter.ts) actualise le mode filaire pendant le dessin. Une perte de contexte permet de revenir à Canvas. Les [statistiques du Scope](../extension/src/Scope.ts) sont calculées sur les échantillons visibles et recalculées quand leur plage ou les voies changent.

## Ce qui persiste et ce qui peut être perdu

- **Sortie.** [RustTools](../extension/src/RustTools.ts) transmet la première chaîne, regroupe les suivantes pendant 24 ms et vide le tampon avant de franchir 65 536 unités UTF-16. Les demandes de mise au premier plan du panneau sont espacées de 250 ms. Une erreur, un redémarrage normal ou la libération de l’objet provoque un vidage. Un arrêt brutal de l’hôte peut perdre le texte en attente. L’affichage ne décide pas du succès d’un calcul.
- **Session.** [Les bornes précédentes](workers-056.md) restent en vigueur. Le journal de mutations est en mémoire, avec au plus 1 024 entrées ou 32 Mio. Le repli sur WebAssembly dépend d’un historique rejouable. Le point de reprise écrit sur disque est distinct et reste borné. Ni le rapport de calcul ni les panneaux préparés des matrices ne constituent une sauvegarde.
- **Débogage.** [Debugger](../extension/src/Debugger.ts) ignore les messages après libération. Le [test hôte](../extension/test/host057.cjs) attend la terminaison de la session suivie avant de recommencer. Trois cycles sur le même hôte contrôlent arrêt, modification d’un scalaire et d’une cellule, pas suivant, valeur 5,5 et fermeture. Cette protection ne contrôle pas les services internes AgentHost de VS Code.
- **Données.** [MatSparseWriter](../extension/src/MatSparseWriter.ts) reçoit une variable CSC validée et bornée. L’ouverture exclusive empêche l’écrasement et l’écriture reste séparée du journal. Un incident d’écriture peut laisser un nouveau fichier incomplet. Vérifier sa réouverture avant de l’utiliser. Les plafonds et le périmètre figurent dans [le guide MAT](donnees-058.md).

## Choix techniques et limites

La [comparaison isolée des FFT](calcul-058.md) reprend deux idées utiles pour tester un remplacement progressif, vérifier les sorties à chaque étape comme le propose [rust-anything](https://github.com/erkamyaman/rust-anything) et mesurer aussi le coût mémoire comme le propose [fast-anything](https://github.com/EL4CTEO/fast-anything). Ces outils n’ont pas été installés. Le chemin réel conserve RustFFT et le chemin complexe évite une copie. Le banc interne vérifie l’égalité bit à bit des deux stratégies. Une comparaison MATLAB indépendante reste nécessaire pour détecter les erreurs partagées.

Le code maintient une frontière entre le décodage HDF5 et le petit écrivain CSC. Cette séparation limite le nombre de nouveaux formats produits, au prix d’un deuxième composant à entretenir. Les dépendances de développement ESLint et l’analyseur TypeScript sont verrouillés. La liste blanche des fichiers du VSIX exclut les outils de développement. Le contrôle de publication n’a pas été modifié.

### Contrôle de fermeture sous Windows

Avec les VSIX installés dans des profils jetables, les 15 parcours ont atteint leurs assertions après correction de la [vérification de version](https://github.com/MariusYvard/matlab-free-vscode/commit/0cd5a7bb5e3bf036f0753ca8aea121561b0d2285). Deux premières tentatives avaient échoué dans le scénario de section, car le test attendait 0.57.0. Leur hôte rapportait malgré tout le code de sortie zéro. Les contrôles exigent donc aussi les marqueurs de succès des scénarios.

Trois des 15 exécutions réussies ont signalé `DisposableStore` lors de la fermeture. Une quatrième a signalé `AgentHostStarter`. Pendant le premier essai portable interrompu par la version attendue, `MessagePortProtocolServer is disposed` apparaît 135 ms après la sortie de l’hôte. Dans cinq profils de contrôle sans MATLAB Free, un test compagnon ouvre `main056.m` et vérifie l’absence de l’extension. Deux fermetures reproduisent `MessagePortProtocolServer` et une autre `AgentHostStarter`. Ce témoin établit que ces deux messages peuvent survenir indépendamment de MATLAB Free. Il n’explique pas `DisposableStore`. Un audit de fuite demanderait des mesures de ressources après plusieurs cycles et l’examen des objets encore retenus.

Le [bilan des tests et des mesures](performances-058.md) documente la dispersion des résultats, les conditions de rendu et les messages de fermeture. Les cas de navigation dans les projets fournis et les circuits de référence ne qualifient pas un projet industriel tiers.
