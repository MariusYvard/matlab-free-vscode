# Architecture et reprise · MATLAB Free 0.71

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

## Frontières et risques

| Composant | Changement ou invariant | Risque à contrôler |
|---|---|---|
| [Appels](../core/src/script/prepared.rs) | Interprétation à la première rencontre, préparation après répétition, relecture des arguments variables | Ne jamais figer un effet de bord, un constructeur masqué ou une fonction de projet |
| [Répartiteur](../core/src/script/functions.rs) | Les tris et extrema restituent la classe des échantillons et laissent les indices en double | Des chemins précèdent le répartiteur générique, ce que le premier essai de tri a mis en évidence |
| [Mots binaires](../core/src/value/bits.rs) | Masque de largeur fixe, extension du signe et dimensions colonne par colonne | Les tampons de travail de mots et la conversion finale augmentent la mémoire temporaire |
| [Factorisation](../core/src/matrix/householder.rs) | Même représentation de réflecteurs en simple et double précision | Rang, sensibilité des résidus, pivots ex æquo et état complexe |
| [Systèmes conditionnels](../core/src/simulation/conditional.rs) | Horloge absolue et conservation d’état | Les blocs héritant de leur période nécessitent une propagation de graphe plus large |
| [Interface](../extension/src/ScientificInspection.ts) | Coordonnées du rectangle fixées au début de l’export, consultation de la matrice d’origine | Le calcul descriptif est linéaire en nombre de cellules sélectionnées à chaque déplacement |

Les contrats [MFV1, MFV2 et canal compact](architecture-070.md) sont inchangés. Le canal texte peut référencer la dernière réponse JSON sur la même paire de ports. Ce mécanisme reste distinct des [plans du moteur](runtime-071.md) et de [la répétition de scripts fermés](../extension/src/Repeat.ts). Le résultat d’un script variable doit être recalculé même si ses seules métadonnées sont identiques.

## Interruption et persistance

```mermaid
sequenceDiagram
    participant H as Hôte
    participant J as Journal
    participant W as Worker
    H->>W: Commande
    W-->>H: Résultat validé
    H->>J: Enregistrement ou instantané
    H->>W: Commande suivante
    H--xW: Interruption
    H->>W: Nouveau worker et dictionnaire vide
    alt Journal rejouable
        J->>W: Instantané et opérations validées
        W-->>H: État restauré
    else Journal incomplet
        H->>H: Signaler le redémarrage explicite
    end
```

La commande interrompue ne doit pas intégrer le journal. L’instantané conserve [les données et identités prises en charge](objets-071.md). Les clés de plan, les caches FFT et les références de transport sont reconstruits à la demande. Les fichiers MAT constituent un export distinct de la restauration de session.

## Choix de compilation et bibliothèques

Le profil release optimise la taille par défaut, le moteur au niveau 2 et RustFFT au niveau 3. Le chemin partagé conserve une compilation anticipée native et WebAssembly. Aucun JIT ni chargement de code machine produit par un script. Les observations sur les petites expressions justifient d’abord de réduire les analyses répétées. Le gain sur une commande variable unique reste à démontrer.

Le [manifeste](../core/Cargo.toml) reste identique. [RustFFT](https://docs.rs/rustfft/latest/rustfft/) propose les voies SIMD déjà sélectionnées. [RealFFT](https://docs.rs/realfft/latest/realfft/) mérite une mesure sur les entrées réelles longues. [faer](https://faer.veganb.tw/) et [ndarray](https://github.com/rust-ndarray/ndarray) demanderaient une validation du stockage, de la taille et de la parité entre cibles avant toute intégration. [IDA](https://sundials.readthedocs.io/en/latest/ida/Introduction_link.html) documente une voie vers des systèmes différentiels et algébriques génériques. [OpenModelica](https://github.com/OpenModelica/OpenModelica) fournit une autre architecture à étudier. Aucun de ces candidats supplémentaires n’a été incorporé ou chronométré. Aucun code propriétaire ou runtime externe ajouté.

Les modules de script, de coordination des workers, de simulation et de rendu restent volumineux. La prochaine séparation utile concerne la décision de réutilisation et les invalidations du cache. Les contrôles de chemins ne constituent pas une preuve d’absence de dépendances circulaires.

Le [relevé des 22 postes](segments-071.md) précise les frontières des chronomètres et les étapes encore imbriquées.

## Structure mesurée sur 40516744

| Ensemble | Fichiers | Lignes | Cinq plus grands fichiers |
|---|---:|---:|---|
| core/src/ | 153 | 50596 | script.rs (1892), simulation.rs (1392), fourier.rs (1359), value.rs (1195), cache.rs (1152) |
| core/src/script/ | 20 | 6344 | classes.rs (983), functions.rs (932), text.rs (567), validation.rs (384), science.rs (374) |
| core/src/value/ | 22 | 5909 | empty.rs (460), geometry.rs (412), observations.rs (410), measurements.rs (357), elementary.rs (352) |
| core/src/simulation/ | 17 | 5056 | blocks.rs (998), vectors.rs (505), operators.rs (478), filter.rs (458), routes.rs (405) |
| extension/src/ | 62 | 14645 | viewer.ts (967), Debugger.ts (775), RustTools.ts (640), Scope.ts (589), Navigation.ts (584) |

Lignes physiques des fichiers suivis, tests internes et commentaires inclus. Les sous-dossiers Rust sont déjà compris dans le total. La taille seule ne démontre aucun défaut.

- .ts · 137 liens distincts, 1 groupe de plusieurs fichiers à accès réciproque. Le plus grand relie 3 fichiers dont HdfSparse.ts, LargeHdf.ts, LargeMat.ts.
- .rs · 109 liens distincts, 2 groupes de plusieurs fichiers à accès réciproque. Le plus grand relie 2 fichiers dont kernel.rs, script.rs.

Ce relevé lexical suit les imports relatifs TypeScript et les chemins Rust explicites depuis la racine crate. Il peut inclure des types, des tests ou des commentaires. Les imports dynamiques, les alias et les références Rust via super ou une réexportation limitent sa portée. Une dépendance réciproque de fichiers ne prouve ni récursion à l’exécution ni cycle entre paquets Cargo. Revoir en priorité les frontières entre types, exécution de script et sérialisation avant de déplacer les fonctions.
