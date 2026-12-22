# Architecture et reprise · audit 0.56

Les deux versions suivent la séparation entre [extension VS Code](../extension/src/extension.ts), [moteur Rust](../core/src/lib.rs) et compatibilité historique hors paquets. Les mesures de la 0.55 viennent du [bilan précédent](architecture-055.md). Pour la 0.56, l’arbre fonctionnel initial est 9ee6ed6, suivi du correctif de reprise a99675c et de la préparation de A dans f22fb04. Les rapports finaux ne sont pas inclus dans le poids de cet arbre.

| Contrôle | 0.55 | 0.56 |
|---|---:|---:|
| Fichiers suivis avant rapport | 824 | 849 |
| Octets des blobs de l’arbre fonctionnel | 78 262 910 | 82 519 031 |
| Modules TypeScript des trois entrées | 44 | 45 |
| Liens internes | 88 | 90 |
| Cycles d’exécution statiques | 0 | 0 |
| Numéros acceptés par le tube natif | 0 à 34 | 0 à 35 |
| Trames de réponse natives | MFV1 | MFV1 et profil facultatif MFV2 |
| Compactage du journal interactif | Numérique | Numérique et mixte sous conditions |

Le [contrôle des bundles](../test/bundles.cjs) s’exécute avec Node depuis la racine après installation des dépendances de développement. Il construit les trois entrées en mémoire et échoue sur une composante cyclique ou un import de soi-même. Les types effacés, les dépendances dynamiques et les messages ne figurent pas dans ce graphe. Le workflow [checks](../.github/workflows/checks.yml) le lance après npm test. Le contrôle [des opérations](../test/protocol.py) impose désormais aussi la borne du lecteur natif. Aucun changement de droit ou de déclencheur du workflow de publication.

## Flux de données

```mermaid
flowchart TD
  V[Commande VS Code] --> T[RustTools et résolution des fichiers]
  T --> S[RustSession · file FIFO]
  S --> R[Repeat · seule réponse admissible]
  S --> L[ScalarSession locale]
  L -->|transfert de session| W[Worker et sélection]
  S --> W
  W --> R
  W -->|MFV1 ou profil MFV2| N[Native · processus persistant]
  W --> C[Core · ABI WASM SIMD]
  N --> H[handle · 36 opérations]
  C --> H
  H --> I[Interpréteur et caches privés]
  H --> B[Simulation et réseaux]
  I --> P[Produits et FFT]
  B --> O[Rapport JSON ou trame binaire]
  P --> O
  O --> U[Variables, figures et diagrammes]
  S --> J[Journal interactif borné]
  J -->|rejeu après arrêt| W
  S -->|sauvegarde explicite| D[(Stockage local du projet)]
  D -->|contrôle puis commit| H
  N -->|interruption| A[Rejeu du journal natif]
  A --> C
```

Le choix automatique conserve le moteur des variables. Une simulation isolée peut choisir un autre chemin. Les valeurs scalaires quittent la session locale par import confirmé. Les matrices utilisent des tampons binaires dédiés. La vue ne reçoit qu’une page de la matrice, mais le transfert initial du moteur vers l’hôte peut encore porter sur toute la matrice admissible. Le saut à une cellule ne réduit donc pas le premier transfert.

## Persistance et reprise

| État | Où et combien | En cas de panne |
|---|---|---|
| Session active | Mémoire privée Rust, caches locaux, pas de synchronisation distante | Une seule requête en vol par session |
| Journal du worker natif | 1 024 requêtes ou 32 Mio | Rejeu validé dans une instance portable distincte, puis bascule |
| Journal interactif | 512 requêtes ou 16 Mio, tentative de compactage tous les 128 enregistrements | Un arrêt inattendu conserve les écritures acquittées. Une perte non rejouable impose un redémarrage explicite |
| Copie de reprise | 2 Mio au maximum, 128 variables, validation par reconstruction | MAT canonique pour les nombres, MFVS0002 pour le mélange pris en charge. La restauration explicite refuse un état déjà rempli |
| Fichier utilisateur | Sauvegarde volontaire dans le stockage local du projet VS Code, en clair | Ancienne copie numérique lisible. Pas de sauvegarde automatique sur disque ni de récupération générale après perte du profil |

Un premier essai de compactage envoyait aussi les sauvegardes numériques à restoreCheckpoint. La suite historique a détecté le changement d’opération après 515 écritures. Le correctif conserve load pour ces sauvegardes et vérifie la reprise d’une session mixte après sortie effective du worker. Les [tests de reprise](../extension/test/core.test.cjs) couvrent aussi interruption, source tardive, délai initial et journal incomplet. [Détails du protocole et des mesures](workers-056.md).

## Risques et choix techniques

- Les calculs de FFT conservent le planificateur [RustFFT](https://docs.rs/rustfft/6.4.1/rustfft/) avec les fonctionnalités AVX, SSE, NEON et SIMD WASM sélectionnées dans [Cargo](../core/Cargo.toml). La disponibilité d’une fonctionnalité de compilation ne prouve pas l’instruction effectivement exécutée. Le profil de secours CPU reste disponible. Pas de nouveau chemin AVX-512, de pool Rayon, d’obligation WebGPU ni de changement du format de stockage.
- Le stockage de matrices reste celui du moteur. nalgebra et matrixmultiply sont déjà utilisés. Un changement vers faer, ndarray, realfft, Pulp ou wide demanderait de chiffrer conversion, scratch, taille des binaires et coût de compilation sur les six éditions. Arrow n’éliminerait pas automatiquement la copie entre la mémoire linéaire et la vue. Ni wgpu, Vulkan ou Metal pour le calcul, ni la rentabilité d’un transfert GPU ne sont établis. La visualisation WebGL reste distincte.
- [Rust Anything](https://github.com/erkamyaman/rust-anything) et [Fast Anything](https://github.com/EL4CTEO/fast-anything) ont été revus comme pistes documentaires, respectivement MIT et Apache-2.0 selon GitHub. Aucun code importé. Aucun ajout de bibliothèque pour ces travaux. Le packaging conserve les notices produites à partir des dépendances Cargo.
- Les modules de rendu et le répartiteur MATLAB restent volumineux. Le contrat des messages de Webview ne bénéficie pas du contrôle des 36 opérations. Les extensions futures devraient valider les formes et budgets de chaque trame à ses deux extrémités. Les données brutes restent dans un JSON unique, avec une copie compressée incorporée dans le rapport hors ligne. Aucune réécriture des archives antérieures.

## Fermeture de VS Code

Sur le premier lot de douze profils isolés, le journal de session portable contient une erreur DisposableStore dans agentHostMain.js 32 ms après la sortie de l’Extension Host avec le code 0. Le profil de navigation Windows a aussi signalé un MessagePortProtocolServer déjà fermé après la fin des tests. Trois profils témoins sans MATLAB Free sont sortis avec le code 0 sans ces deux messages. Ces témoins plus courts n’excluent pas un effet de durée ou d’ordre de fermeture. Les traces ne désignent pas une ligne de MATLAB Free. Aucun masquage de l’avertissement. Reproduire sur la même durée et comparer les versions de VS Code avant d’attribuer une cause.

### Contrôle après reconstruction

Sur les copies neuves du projet de navigation, la dernière construction a reproduit les deux familles de messages. Le profil Windows a signalé DisposableStore 590 ms après la sortie de l’hôte, et le portable MessagePortProtocolServer environ 690 ms après. Dans les deux cas, la navigation s’était terminée avec succès. Ces symptômes restent ouverts.

Un autre incident concerne le débogueur. Au premier passage du [parcours complet](../extension/test/host050.cjs) sur le dernier VSIX Windows, une requête a échoué entre la vérification des définitions et la fin du [test de point d’arrêt conditionnel](../extension/test/host049.cjs). Le journal de rendu mentionne « custom request failed ». Le code de sortie de l’hôte était pourtant nul. Deux reprises sans modification du test, sur des copies et profils neufs, ont réussi jusqu’à la fin du parcours. Le scénario avancé avec compteur, expression indexée et entrée dans une fonction privée a aussi réussi. Le journal disponible ne permet pas de désigner une opération précise du protocole de débogage. Il faut donc exiger les marqueurs fonctionnels en complément du code de sortie et journaliser les identifiants de requête lors d’un prochain incident.
