# Audit d’architecture · 0.69.0

```mermaid
flowchart TD
    V[VS Code] --> S[RustSession]
    S --> W[Worker et politique de session]
    W -->|message admissible| H[Réponse silencieuse vérifiée]
    W -->|portable| P[Core WASM SIMD]
    W -->|natif| I[Native et trames MFV1 ou MFV2]
    I --> R[Processus Rust]
    I -->|interruption| J[Instantané et journal validé]
    J --> P
    P --> E[Session Rust commune]
    R --> E
    E --> F[Plans et branches FFT]
    E --> B[Contrats et fonctions]
    E --> D[Bus, largeurs, composantes et équations physiques]
    E --> G[Données de figures]
    G --> C[Webview, grille, projection et mesures]
```

## Propriété des données et reprise

Une requête native attend l’acquittement du processus avant la réutilisation de son tampon. Seize emplacements indexés par taille modulo 16 conservent au plus 4 104 octets chacun hors surcoûts du pool. Le contenu est réécrit à chaque envoi. Un message binaire volumineux reste séparé de son en-tête. Le journal conserve la source ou les octets reçus, indépendamment de ces emplacements temporaires.

Un seul résumé silencieux de variables de 8 Kio au plus est conservé côté worker natif. L’égalité exacte des octets dispense de reconstruire la chaîne et de reparcourir le JSON. Les scripts variables sont exécutés. Pour un script strictement identique que la politique précédente a déjà reconnu comme fermé et silencieux, le worker inactif peut répondre sans créer de promesse. Les requêtes en file, les imports d’état, les erreurs, les sessions interrompues et les profils détaillés conservent leur chemin normal. Les réponses remises au port sont clonées ou transférées selon la propriété de leur tampon.

Les [tests de trames](../extension/test/ipc069.test.cjs) couvrent en-têtes fragmentés, UTF-8, longueur changeante, modification de la source après décodage et maintien de l’ordre des écritures. Les 36 identifiants natifs et portables ont été contrôlés par [le test du protocole](../test/protocol.py). Aucun nouveau format d’instantané. Le moteur conserve la politique de reprise et les limites de représentabilité antérieures.

## Découpage et risques

| Domaine | Changement | Risque résiduel et contrôle |
|---|---|---|
| FFT | Étages de calcul locaux à la session | Mémoire résidente supplémentaire et dépendance aux arrondis SIMD. Comparaison exacte puis repli sur la FFT complète. |
| Langage | Résolution des validateurs après lecture des déclarations | Pas de registre général des classes des toolboxes. Les noms inconnus sont refusés avant le corps. |
| Simulation | Contrôle du type des sources de bus et réduction affine avec limiteur | Dimensions inconnues, singularités et types non pris en charge doivent produire un diagnostic. |
| Physique | Ports normalisés puis assemblage par topologie | Les métadonnées manquantes ne doivent pas conduire à inférer une direction à partir du seul dessin. |
| Graphisme | Projection partagée et cache de grille | Changement d’octant, d’échelle ou de vue. Comparaisons des canevas et mesures du premier geste. |
| Transport | Trames réutilisées et cache de métadonnées | La sérialisation des gros résultats, la collecte Node et la planification OS subsistent. |

Le dispatcher de valeurs, la coordination du worker et le solveur de réseau restent volumineux. Les prochaines extractions devraient isoler la sélection de moteur et les règles de reconstruction, puis les familles de lois et les adaptateurs de ports. La 0.69 ne crée aucune dépendance d’exécution externe.
