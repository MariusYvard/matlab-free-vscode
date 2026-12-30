# Architecture et risques · 0.68.0

## Du modèle au solveur

```mermaid
flowchart LR
  S[SLX ou MDL] --> T[Blocs, fils et paramètres]
  T --> R[Bus et routage des noms]
  R --> V[Largeurs et canaux scalaires]
  V --> K[Ordonnancement]
  K -->|cycle direct| A[Élimination affine]
  A --> E[Évaluation]
  K -->|acyclique| E
  T --> N[Composantes physiques]
  N --> J[Équilibre des jonctions]
  J --> B[Intégration TR-BDF2]
  E --> O[Traces et Scope]
  B --> O
```

Le chemin nominal acyclique conserve le tri par degré entrant. En cas de cycle, [affine.rs](../core/src/simulation/affine.rs) isole les composantes fortement connexes et remplace chaque sortie par une combinaison des entrées extérieures. Le coût de l’élimination est payé une fois, avant les pas et sous-pas. La matrice de joignabilité est quadratique dans le nombre de blocs et réservée aux graphes en échec du premier tri. Chaque système local est limité à 32 inconnues. Le seuil relatif de pivot réduit le risque d’amplification numérique sans fournir d’estimateur complet du conditionnement.

[Les jonctions](../core/src/electrical/joule/graph/junctions.rs) ont une autre sémantique. Les températures algébriques doivent respecter l’équilibre à chaque évaluation. Le calcul du résidu et du Jacobien est isolé du parcours du graphe. Un essai de Newton amorti est suivi si nécessaire d’une direction à conductance gelée. Le résidu exact doit décroître. Une impasse interrompt la simulation. Les lois actives et les systèmes différentiels algébriques généraux restent hors de ce périmètre.

## État, reprise et portabilité

Les deux versions emploient le même contrat de transport. Les plans FFT, les projections et les marqueurs d’édition sont des données de travail reconstructibles. Aucun de ces objets ne fait partie du format d’instantané. Le moteur rejette le réemploi après rupture de la trace. Les tests de la session couvrent notamment une exception suivie d’une restauration, la survie d’un alias et la suppression de la sortie.

Le [module FFT](../core/src/fourier/incremental.rs) sépare l’admission commune des décompositions AVX/FMA et WASM SIMD. Les branches ARM conservent leurs plans propres. Une égalité bit à bit avec le plan complet est exigée lors de l’admission sur le jeu courant. Cette vérification ne démontre pas à elle seule une équivalence universelle.

Le canal texte traite un lot en retard dès que le délai est écoulé. Une mesure de visibilité inclut VS Code, son terminal de sortie et le rendu. Un délai élevé observé dans ce parcours ne peut être attribué au seul noyau Rust. Les règles de reprise, le multiplexage des messages et la politique d’affichage méritent encore des tests de saturation indépendants.

## Risques à suivre

- Garder des contrôles de permutation des blocs et de signaux répétés en élargissant la compilation aux groupes conditionnels.
- Détecter les matrices mal conditionnées par estimation du résidu après résolution, y compris aux échelles mixtes.
- Comparer les coûts à froid des plans FFT et le budget de mémoire retenue pour plusieurs sessions longues simultanées.
- Dissocier progressivement les contrats de déclaration des conversions de valeurs dans l’interpréteur. Les scripts de validation utilisateur nécessiteraient un cadre d’appel et une gestion explicite des effets de bord.
