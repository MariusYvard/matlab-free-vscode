# Architecture et reprise — 0.66.0

## Exécution

```mermaid
flowchart LR
  A[VS Code] --> B[RustSession]
  B --> C[Worker]
  C --> D[WASM SIMD]
  C --> E[Processus natif]
  D --> F[Session Rust]
  E --> F
  F --> G[Interpréteur]
  G --> H[Compilation locale de récurrences]
  G --> I[Valeurs et classes]
  F --> J[Simulation]
  J --> K[Chaînes vectorielles]
  J --> L[Jonctions thermiques]
```

La sélection du moteur et les échanges binaires restent communs à la 0.65 R3. Aucun nouveau processus scientifique ni résolveur MATLAB n'est nécessaire sur le poste. Le code à registres est temporaire, propre à l'invocation et exclu des instantanés. Il ne contient aucun pointeur vers des tampons réutilisés. Le compteur de pas est débité par instruction MATLAB, avec les mêmes limites de profondeur. Le corps reste interprété si la vérification échoue. La version ne change pas le format des instantanés.

Les familles scientifiques se répartissent dans les modules de construction de matrices, ajustement, observations, prédiction, réponses et fenêtres glissantes sous [value](../core/src/value). Les contrôles de propriétés restent dans [classes.rs](../core/src/script/classes.rs). Un échec après mutation d'un handle fait partie du test de restauration [objects066.rs](../core/tests/objects066.rs).

## Risques à suivre

- Conserver les comparaisons différentielles pour chaque élargissement du programme à registres. Les tableaux indexés, appels et branchements restent interprétés.
- La propagation de largeur des vecteurs précède la simulation. Une largeur dynamique, une boucle algébrique générale ou des lois physiques arbitraires ne sont pas couvertes par ce mécanisme.
- Les modules de dispatch et de classes restent volumineux. Extraire les déclarations, contraintes et résolutions dans des modules indépendants en conservant la transaction de session.
- L'historique de 477 exemples est une photographie de la R3. Son chargement et son attribution à une révision font partie du coût du paquet. Une mise à jour nécessite de reproduire les contrôles des expressions.
- Le contrôle local `node test/bundles.cjs` sur le premier candidat a relevé 61 modules et 121 dépendances, sans cycle dans les trois graphes groupés par esbuild. Il ne couvre ni les dépendances de compilation Rust ni le couplage logique entre opérations.

## Non-régression des valeurs

Les [contrats archivés](../test/parity/contracts066.py) proviennent du premier candidat et de ses données MATLAB. Les 6 441 cas constituent un test Rust d’ensemble. Le [contrôle binaire](../test/parity/frames066.cjs) se limite aux 2 749 réponses matricielles réelles double, en deux dimensions et non vides. Les échantillons par cible restent des rejeux de la même population.

Pour les prochaines versions, séparer le type et la forme des buffers numériques pour les matrices vides, puis conserver ce contrat lors de la sérialisation des sessions. Une étape de comparaison des erreurs et des avertissements reste nécessaire. Les entrées rejetées des deux côtés ne valident pas la sémantique du diagnostic.
