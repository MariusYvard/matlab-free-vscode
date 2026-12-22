# Architecture et reprise · audit 0.59.0

| Indicateur | [0.58.0](architecture-058.md) | [0.59.0](https://github.com/MariusYvard/matlab-free-vscode/tree/3b74a472fe8b77e7cf04e05c89f146c740c55b50) |
|---|---:|---:|
| Modules distincts dans les trois assemblages | 48 | 49 |
| Imports internes retenus | 95 | 96 |
| Cycles statiques | 0 | 0 |
| Identifiants du protocole natif et WASM | 36 | 36 |
| Extension minifiée en octets | 283 230 | 291 908 |
| Worker minifié en octets | 5 801 | 5 801 |
| Lecteur de figures minifié en octets | 90 747 | 96 822 |
| Fichiers suivis au commit fonctionnel | 898 | 930 |
| Octets suivis, rapports compris | 120 740 787 | 150 427 283 |

Depuis la racine, exécuter `node test/bundles.cjs` et `python test/protocol.py` puis additionner les tailles de `git ls-tree -rl 3b74a47`. Le contrôle des cycles porte sur les imports retenus par esbuild. Il exclut Rust, les types effacés et les appels asynchrones. Le stockage des anciennes mesures brutes dans le dépôt pèse beaucoup plus que la croissance des trois assemblages. Prévoir un stockage durable avec empreintes et une synthèse versionnée avant de déplacer les séries historiques.

## Du script à la figure

```mermaid
flowchart LR
  A[Éditeur VS Code] --> B[Session et validation]
  B --> C{Même section éligible ?}
  C -->|oui| D[Réponse en mémoire]
  C -->|non| E[Worker Node]
  E --> F[Rust natif par tubes]
  E --> G[Rust WebAssembly]
  F --> H[Résultat]
  G --> H
  D --> H
  H --> I[Sortie texte]
  H --> J[Panneau des variables]
  H --> K[Figures et Scope]
  L[Fichier MAT] --> M[Lecteur de colonnes CSC]
  M --> N[Statistiques]
  M --> O[Nouveau fichier MAT]
```

| Chemin | En 0.58 | En 0.59 | Risque ou limite |
|---|---|---|---|
| Section avec affichage | Retour au moteur pour un `disp` final | [Analyse différée](../extension/src/Repeat.ts) des affectations sans entrée libre, puis réutilisation possible du texte | Le coût de peinture du panneau de sortie reste inconnu |
| Variables | Rafraîchissement par notification | [Regroupement sur 24 ms](../extension/src/VariableExplorerPanel.ts) après initialisation, invalidation immédiate des éditions obsolètes | L’utilisateur peut voir brièvement une valeur antérieure |
| Transport natif | Tampon de 16 Kio | [Tampon de 66 Kio](../core/src/bin/mfv-worker.rs) pour une trame de 64 Kio et ses en-têtes | Le système peut encore fractionner une écriture |
| Produit 128 × 128 avec 32 lignes et 16 colonnes modifiées | 256 Kio de préparations | 128 Kio et mises à jour par groupes de lignes | Le gain de capacité ne garantit aucune baisse de la mémoire résidente |
| FFT réelle | Zone de travail du plan | [Demi-sortie réutilisée](calcul-059.md) sous conditions de taille et d’usage | Les alias et capacités de réserve imposent des limites |
| Matrice creuse | Inspection et export | [Statistiques](../extension/src/MatSparseStats.ts) sur les colonnes, avec compensation des sommes | L’import pour un calcul général peut encore densifier la matrice |
| Simulation | Résultat courant | Une référence supplémentaire, filtrée sur les instants et les voies | Deux résultats décodés peuvent rester en mémoire |

## Persistance, erreurs et reprise

- La [session](../extension/src/RustSession.ts) conserve au plus une réponse pour ce mécanisme. Le premier calcul passe par Rust. Pour le nouvel affichage, la source est limitée à 512 caractères et la réponse JSON à 8 192 caractères. Un graphique, une dépendance libre, un nom masqué ou une instruction non reconnue excluent cette réutilisation. Une mutation invalide la réponse. Chaque invocation écrit son texte.
- Un arrêt du moteur interrompt le travail en cours. Les contrôles de reprise distinguent une interruption suivie d’une nouvelle commande, un point de reprise en mémoire et une restauration explicite depuis le disque. Les modifications postérieures à la dernière sauvegarde restent exposées. Le [bilan des tests](performances-059.md) détaille les cas rejoués.
- Les unités et repères sont attachés à la vue. La caméra mémorisée disparaît avec la galerie. Le [Scope](../extension/src/Scope.ts) refuse la superposition si les échantillons divergent. Changer de système ou éditer le schéma libère la référence. Conserver les scripts, paramètres, solveurs et sorties utiles pour reproduire une mesure.
- Le lecteur MAT calcule les statistiques sans créer la matrice dense. L’export vise un nouveau fichier. Les huit variantes et les limites de format sont décrites dans le [guide des données](donnees-059.md).
- Les compteurs de pas relèvent du [pilote de simulation](simulation-059.md). Ils sont facultatifs, accessibles par API, sans ajout de commande ni de panneau.

## Risques à suivre

Mesurer séparément la réception d’une réponse et sa présentation à l’écran. Suivre la mémoire d’une grande référence de simulation et le temps de recherche d’un sommet dans une surface dense. Vérifier la navigation avec un lecteur d’écran et multiplier les pilotes graphiques. Conserver les témoins sans extension dans les essais de fermeture de VS Code avant d’attribuer un avertissement au code de l’extension.

### Contrôle des panneaux installés

Deux profils VS Code supplémentaires ont chargé séparément le VSIX Windows natif et le portable. Dans chaque panneau réel, le test a suivi la vitesse à l’abscisse du déplacement, posé un repère spatial, rappelé une caméra et mesuré le même écart maximal de 0,0006132337354 entre RK4 et TR-BDF2. Changer le pas à 0,05 s a désactivé la superposition avec la référence à 0,1 s. Les 84 boutons et autres commandes contrôlés dans l’arbre d’accessibilité des trois démonstrations Edge possèdent un nom. La qualité des annonces d’un lecteur d’écran reste à qualifier.

Les 17 autres parcours installés incluent l’explorateur de tests, la navigation et la reprise. Un avertissement de fermeture mentionne DisposableStore lors du renommage. Quatre profils témoins sur cinq sans MATLAB Free signalent une erreur différente, MessagePortProtocolServer. Conserver cette distinction dans le suivi des fermetures.
