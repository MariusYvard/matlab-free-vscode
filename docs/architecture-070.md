# Audit d’architecture · 0.70.0

```mermaid
flowchart LR
  H[Commandes VS Code] --> S[RustSession et journal]
  S -->|file FIFO| W[Worker]
  W -->|texte complet ou référence| S
  W --> A[Choix automatique]
  A --> P[WebAssembly SIMD]
  A --> T[Trames natives]
  T --> N[Processus Rust]
  P --> E[Session]
  N --> E
  E --> F[FFT et traces]
  E --> M[Tableaux et objets]
  E --> R[Simulation et circuits]
  S --> G[Figures et Scope]
```

## Messages et durée de vie

La négociation du canal compact est limitée aux sessions qui activent les trois options scriptText, shortSource et deltaText. Une chaîne vide référence le dernier document JSON admissible, de 1 à 8 192 unités UTF-16. Les réponses longues, erreurs et trames binaires ne remplacent pas cette référence. Le dictionnaire appartient à une seule paire de ports FIFO. Il est réinitialisé à la création du worker, y compris lors de la reprise. Une référence sans document est une erreur. La reconstruction repasse par JSON.parse pour isoler les modifications faites par les clients.

Le moteur continue à exécuter les scripts variables même si leurs métadonnées sont identiques. La réutilisation d’une réponse sans exécution reste limitée à la politique existante des scripts fermés, silencieux et consécutifs. Le délai des opérations réutilise un minuteur de dix secondes par worker actif, distinct du démarrage. L’interruption libère la référence à ce minuteur. Les tests couvrent les erreurs intercalées, les mutations, les commandes en file et le protocole historique.

Le transport natif conserve MFV1 et MFV2. Sous Unix, une écriture vectorielle groupe l’en-tête et le contenu au-delà de 8 Kio. Les écritures partielles et interruptions sont rejouées sur les octets restants. Windows conserve 66 Kio pour grouper la réponse complexe de 4 096 points. Le cache natif des petits rapports silencieux compare les octets avant le décodage. La copie de référence appartient au worker. Les messages du journal et les instantanés restent séparés de ces tampons.

## Calcul et rendu

Les calculs N-D sont regroupés dans [paged](../core/src/value/paged.rs). Les branches AVX des [FFT](fft-070.md) et les équations des [réseaux physiques](simulation-070.md) restent séparées du transport. Pour la rotation, le calcul des bornes de profondeur se fait pendant la mise à jour des faces. Le tri conserve la profondeur en double précision et départage les égalités par l’indice de cellule.

## Risques à suivre

L’expansion implicite peut matérialiser deux entrées agrandies. La sûreté du protocole compact dépend de la livraison ordonnée et d’une seule requête en vol par session. Les retards de planification, la collecte mémoire de Node et la peinture de la fenêtre restent en dehors du contrôle du noyau. Les prochains découpages utiles concernent la décision de reprise dans RustSession, le routage des fonctions par type et les lois de composants du solveur. Aucune dépendance d’exécution externe supplémentaire.

## Compatibilité du paquet Linux x64

Le premier paquet issu de [0ba3923](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52794464559) réussissait les essais sur son image de compilation Ubuntu 26.04. Sur le [runner Ubuntu 24.04](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52798663413/job/163430181066), le chargeur dynamique échouait avant l’émission de la signature MFV1. Le message « Interrupted native frame » provenait de la fermeture du tube à ce stade. La table de versions ELF du worker associe `atan2f` à `GLIBC_2.43`. La 0.69 exigeait au plus `GLIBC_2.35`.

La [compilation corrigée](../.github/workflows/checks.yml) fixe Ubuntu à 24.04 et relit les versions requises dans le worker extrait du VSIX. Le contrôle échoue si une version de GLIBC supérieure à 2.35 apparaît. Il complète le lancement du paquet en conditions réelles. Il ne garantit pas à lui seul la portabilité à toutes les distributions.

Les cinq premières séries ont été interrompues après l’échec du lancement sous Linux x64. Leurs journaux restent identifiables pour les essais [1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52798663413), [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52798670852), [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52798679227), [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52798688455), [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52798697424) et le [diagnostic FFT](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52798703452). Les campagnes de la révision corrigée repartent des six nouveaux artefacts.

## Reprise des tableaux

Les nouveaux types passent par le chemin étendu MFVS0004. Les tags J et K distinguent les formes vides 2D et N-D. Le tag I ajoute la classe entière à la représentation numérique. La restauration vérifie les bornes, le nombre d’axes et les valeurs des composantes avant de reconstruire la session. Les anciens formats restent lisibles. Un ancien moteur peut refuser un instantané utilisant un nouveau tag. Les tests de reprise MAT et session couvrent notamment les valeurs limites, les composantes complexes et les axes de longueur nulle.
