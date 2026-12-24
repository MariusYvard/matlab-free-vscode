# Audit d’architecture 0.64

## De la section au panneau de sortie

```mermaid
flowchart LR
  A[Commande VS Code] --> B[RustTools]
  B --> C[RustSession]
  C -->|Dépendance demandée| R[Résolution du projet]
  C --> W[Worker Node]
  W -->|MFV2| N[Processus Rust]
  W -->|Appel en mémoire| P[WASM]
  N --> H[Réponse]
  P --> H
  H --> B
  B --> T[Canal de sortie]
  B --> F[Vue des figures]
  C --> J[Journal de la session]
  W --> K[Journal du worker]
  J --> O[Instantané borné]
  K --> O
  O -->|Reprise| C
```

La commande enregistre des temps locaux quand un abonné au canal de diagnostic est présent. La reprise du texte dans le panneau est mesurée séparément dans un profil de test. L'extension ne peut pas déduire le moment où le panneau devient visible à partir du seul retour du worker. Les affichages en rafale conservent les deux délais initiaux de 8 ms et le délai de 24 ms en régime continu. Un essai à 32 ms dépassait le délai vérifié par le [test d’ordre des sorties](../extension/test/core.test.cjs).

## Changements et risques

| Décision | Contrôle reproductible | Limite à surveiller |
|---|---|---|
| Différer [la recherche des sources](../extension/src/RustSession.ts) et séparer les temps de [présentation](../extension/src/RustTools.ts) | Projets avec dépendances, lectures annulées, exécution de sections et diagnostic en hôte installé | Les chemins qui relisent le disque dépendent du stockage et de l’éditeur |
| Isoler le [format de graphe](../core/src/checkpoint/objects.rs) et conserver les anciens formats | [Tests de reprise](../extension/test/objects061.cjs), troncatures, cycles, membres privés, référence supprimée | La sauvegarde explicite reste locale, en clair et limitée à 2 Mio. Les fichiers de classes doivent être disponibles à la reprise |
| Séparer [les intégrales et séries](../core/src/value/integrals.rs), [les moments de polygones](../core/src/value/geometry.rs) et les contrôles du [comparateur MAT](../test/parity/library064.py) | Types MATLAB déclarés indépendants du codage de stockage, groupes de points ligne et colonne, domaines invalides | Les intersections restent quadratiques et bornées. Les séries tronquées ne couvrent pas tous les arguments |
| Conserver les écritures matricielles validées et recycler certains tampons privés | [Tests d’alias et d’annulation](../core/src/cache/recycle064.rs) et calcul intégral comparé par bits | Jusqu’à 1 Mio de réserve supplémentaire par session. Les phases internes de RustFFT restent agrégées dans le temps du noyau |
| Reconnaître les commandes de [sous-systèmes](../core/src/hierarchy.rs) et distribuer les [mesures physiques](../core/src/electrical/joule/probes.rs) | [Déclencheur SLX](../test/parity/filter064.py), bilan d’énergie et vérification des dérivations | Capacités limitées aux schémas reconnus. Une connexion comportant plusieurs pilotes ou des unités incompatibles est rejetée |

## Frontières à conserver

Le [contrôle statique](../test/bundles.cjs) recense 55 modules et 107 dépendances internes, sans cycle détecté. L’hôte et le worker partagent Core, Repeat et SessionPolicy. Le [contrôle du protocole](../test/protocol.py) vérifie 36 identifiants. Le format de graphe étend une opération existante. Il ne rend pas les objets exportables dans les fichiers MAT.

Pour la suite, isoler la politique de reprise de la circulation des messages dans RustSession et séparer les intégrales des fonctions cylindriques si de nouvelles familles apparaissent. Conserver un test par version antérieure d’instantané, un contrôle sur perte de processus et la vérification des résultats après annulation. Les profils par plateforme permettent de réviser les seuils de calcul sans imposer une optimisation uniforme aux architectures différentes.

[Résultats et mesures](performances-064.md) · [Audit précédent](architecture-063.md)
