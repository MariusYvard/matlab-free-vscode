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

## Révision 3 · durée de vie des données

- **Traces de modification.** L’identité d’un tampon dense est allouée au premier besoin. Une trace conserve un jeton et un numéro de révision. Une mutation passe par `Dense::write`, une copie détachée reçoit sa propre identité et la saturation du compteur invalide le jeton. L’ancienne référence faible obligeait `Arc::make_mut` à renouveler l’en-tête du tampon recyclé. Les alias et les instantanés gardent leurs coefficients.
- **Produits.** Un seul panneau de droite est conservé par session, au plus 256 × 256 doubles, soit 512 Kio. Les bandes de 16 colonnes alimentent AVX2/FMA, NEON ou SIMD128. Le calcul incrémental requiert des entrées réelles admissibles, une matrice de droite vérifiée, une trace de gauche utilisable et au plus quatre lignes modifiées. L’accumulation reste en ordre croissant de l’indice intérieur. Le noyau WebAssembly sépare multiplication et addition. Le chemin standard prend le relais quand les préconditions échouent. Un changement de la matrice de droite invalide le panneau. Le premier recalcul paie sa préparation.
- **FFT.** Le cache des plans conserve les coefficients propres à chaque taille et à chaque direction. Le plan actif emprunte le même espace temporaire et le même tampon de regroupement sur un fil. Les plans de plus de 32 768 points restent éphémères. Les tests alternent les longueurs 997, 1 025 et 4 096 et contrôlent les axes non contigus. La taille maximale observée peut rester réservée tant que le fil existe.
- **Transport.** `Responses` appartient à un seul client. La réponse est valide jusqu’à la demande suivante. Les descripteurs de session et les données MFM1 occupent deux emplacements réutilisables, chacun plafonné à 1 Mio de capacité conservée. Une réponse plus grande est libérée à la commande suivante. Un troisième emplacement temporaire reçoit les autres opérations. Le descripteur est sérialisé directement, sans liste intermédiaire de toutes les variables. Les trames gardent leur signe, leur alignement et leur représentation. Les tests entrelacent erreurs, raccourcissement des noms, matrices complexes et retour arrière.
- **Rendu.** Le tri des faces répartit les profondeurs puis conserve l’ordre des égalités, avec retour au tri général si nécessaire. Les vues liées dessinent avant la synchronisation des contrôles. Les rappels d’animation s’observent dans la webview. Le temps de mise à jour du texte en sortie de commande appartient à un autre parcours.

Les hypothèses d’arrondi numérique dépendent des noyaux de produit et des tailles de bloc de la dépendance actuelle. Une évolution de ces noyaux impose de reprendre les contrôles différentiels sur chaque architecture. Le rendu matériel, les modèles physiques hors périmètre et la restitution avec un lecteur d’écran ne peuvent être qualifiés par des comparaisons de pixels.
