# Architecture et reprise · MATLAB Free 0.72

```mermaid
flowchart LR
  UI[Commande ou sélection] --> S[RustSession]
  S --> J[Journal des opérations validées]
  S --> W[File FIFO du worker]
  W --> N[MFV1 ou MFV2 natif]
  W --> B[WebAssembly SIMD]
  N --> T[Transaction Rust]
  B --> T
  T --> P{Plan valide}
  P -->|oui| F[Résolution actuelle]
  P -->|non| A[Analyse et contrôle des arguments]
  A --> F
  F --> K[Calcul, types et diagnostics]
  K --> R[Résultat et validation]
  R --> W
  W --> V[Variables, figures et Scope]
```

## Ce qui circule pour une commande courte

Le [contrôle de répétition](../extension/src/Repeat.ts) compare une source déjà validée et recherche les dépendances avant toute réutilisation. Dans une matrice, le point-virgule sépare des lignes. En dehors de la matrice il termine une affectation. Lire une variable libre ou masquer un nom de fonction change le résultat possible et interdit ce raccourci. Les [tests de l’hôte](../extension/test/runtime072.test.cjs) couvrent aussi les sources non admissibles.

Sur une entrée modifiée, le [plan d’appel](../core/src/script/prepared.rs) peut retenir les nombres et résoudre à nouveau les variables, y compris pour un appel comme reshape(x,2,2). Cela économise l’analyse de la source. Une opération avec un argument ou un nombre de sorties incompatible reprend le parcours de l’interpréteur. Le calcul reste transactionnel. Le projet peut demander au résolveur un fichier manquant avant de terminer l’appel.

Le [protocole](../core/src/wire.rs) conserve le résumé d’un espace compatible pour les commandes silencieuses. Comparer les attributs des variables suffit à savoir si les octets du résumé sont encore valides. Une matrice peut changer de valeurs sans changer de résumé. Le calcul et les lectures de matrice doivent donc rester indépendants de ce cache. Le résumé sérialisé réutilisable reste borné à 16 Kio. Les figures, textes et variables incompatibles suivent leurs chemins dédiés.

## Durée de vie des données

| Objet | Réutilisation | Condition de sortie |
|---|---|---|
| Résultat d’un produit | Les lignes et colonnes touchées sont recalculées depuis les opérandes, puis réécrites dans un tampon privé. Une seule ligne se parcourt désormais à pas constant. | Trace absente ou coûteuse, valeur non finie, dimensions ou processeur incompatibles |
| FFT SIMD et NEON | La première admission compare chaque composante à la transformée complète. Les étages réutilisés contrôlent ensuite les seuls échantillons édités. | Une édition non finie ou excessive révoque la réutilisation, y compris sur une autre branche. Un changement de plan ou une perte de trace exige une nouvelle admission. |
| FFT x64 | Le calcul fusionné sur Windows GNU évite le double arrondi d’un chemin scalaire constaté en développement. | Les paquets Windows MSVC et les autres cibles restent soumis à leur propre comparaison. |
| Signal analytique | Les colonnes finies conservent les échantillons réels après troncature ou remplissage. | Cette précision coûte un tampon temporaire de huit octets par échantillon. Voir la définition de [hilbert](https://www.mathworks.com/help/signal/ref/hilbert.html). |
| Session | Le journal conserve les opérations validées et peut être compacté par [instantané](../core/src/checkpoint.rs). Les zéros imaginaires de signe négatif passent par le format interne capable de conserver leurs bits. | Un état non représentable ne doit pas être restauré partiellement. Les anciens formats et les limites de taille persistent. |

Le [parcours objet](objets-072.md) détaille les essais après interruption. Les [mesures de segments](segments-072.md) renseignent les coûts internes. La comparaison de la [durée des commandes](performances-072.md) distingue cinq architectures natives, le moteur WebAssembly et le travail de VS Code sous Windows.

## Horloges et contraintes

La [propagation des périodes](../core/src/simulation/clocks.rs) précède l’évaluation temporelle. Les opérateurs à état avancent sur leurs instants d’échantillonnage. La résolution d’une boucle de zone morte doit déterminer une branche cohérente avant de modifier les états. Côté physique, les températures communes imposent une contrainte d’égalité pendant l’intégration. Les puissances de chaque source et les capacités de chaque élément contribuent au bilan de leur jonction. Les [modèles de contrôle](simulation-072.md) ne couvrent pas les équations implicites arbitraires.

## Structure mesurée sur e171eed7

| Ensemble | Fichiers | Lignes | Cinq plus grands fichiers |
|---|---:|---:|---|
| core/src/ | 155 | 51544 | script.rs (1892), simulation.rs (1404), fourier.rs (1401), linalg.rs (1230), value.rs (1195) |
| core/src/script/ | 20 | 6391 | classes.rs (983), functions.rs (932), text.rs (567), validation.rs (384), science.rs (374) |
| core/src/value/ | 23 | 6231 | empty.rs (567), observations.rs (423), geometry.rs (412), elementary.rs (366), measurements.rs (366) |
| core/src/simulation/ | 18 | 5187 | blocks.rs (998), vectors.rs (505), operators.rs (478), filter.rs (458), routes.rs (405) |
| extension/src/ | 63 | 14781 | viewer.ts (968), Debugger.ts (775), RustTools.ts (651), Scope.ts (589), Navigation.ts (584) |

Lignes physiques des fichiers suivis, tests internes et commentaires inclus. Les sous-dossiers Rust sont déjà compris dans le total. La taille seule ne démontre aucun défaut.

- .ts · 138 liens distincts, 1 groupe de fichiers à accès réciproque. Le plus grand relie 3 fichiers dont HdfSparse.ts, LargeHdf.ts, LargeMat.ts.
- .rs · 111 liens distincts, 2 groupes de plusieurs fichiers à accès réciproque. Le plus grand relie 2 fichiers dont kernel.rs, script.rs.

Ce relevé lexical suit les imports relatifs TypeScript et les chemins Rust explicites depuis la racine crate. Il peut inclure des types, des tests ou des commentaires. Les imports dynamiques, les alias et les références Rust via super ou une réexportation limitent sa portée. Une dépendance réciproque de fichiers ne prouve ni récursion à l’exécution ni cycle entre paquets Cargo. Revoir en priorité les frontières entre types, exécution de script et sérialisation avant de déplacer les fonctions.
