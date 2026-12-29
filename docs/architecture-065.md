# Audit d’architecture 0.65

## Trajet d’une commande et reprise

```mermaid
flowchart LR
  A[Commande VS Code] --> B[RustTools]
  B --> C[RustSession]
  C -->|Copie avant transfert| J[RecoveryJournal]
  C -->|Message| W[Worker Node]
  W -->|MFV2| N[Rust natif]
  W -->|Appel mémoire| P[Rust WASM SIMD]
  N --> H[Réponse]
  P --> H
  H -->|Mutation confirmée| J
  H --> V[Vue ou canal texte]
  W --> K[Journal du worker]
  J -->|Toutes les 128 entrées admissibles| O[Instantané local]
  K -->|Limite du journal| O
  O --> D[Décodage et réécriture canonique]
  D -->|Succès| S[Session reconstruite]
  D -->|Rejet| E[Session inchangée]
```

[RecoveryJournal](../extension/src/SessionPolicy.ts) porte les règles de copie, de validation, de répétition et de remplacement du journal de l’hôte. [RustSession](../extension/src/RustSession.ts) conserve l’ordonnancement, la résolution de fichiers, la transmission, la gestion des temporisations et la reprise effective. Un transfert peut détacher le tableau source. Le journal en garde une copie avant envoi et n’inscrit la mutation qu'après une réponse complète. Le test d'un instantané absent ou inconnu conserve le journal précédent.

| Point audité | Évolution | Contrôle et risque résiduel |
|---|---|---|
| Journaux | Classification des opérations partagée par hôte et worker. Journal interactif de 512 entrées, 16 Mio et 8 192 écritures. Journal natif du worker de 1 024 entrées et 32 Mio | [Test de politique](../extension/test/core.test.cjs) et [reprises](../extension/test/objects061.cjs). Les deux stratégies de compaction ont encore des déclencheurs différents |
| Persistance | [MFVS0004](objets-065.md) pour les nouveaux types. Les formats précédents restent lisibles | Le graphe est borné et validé avant installation. Un instantané en clair doit rester dans un emplacement protégé |
| Calcul | [Aiguillage numérique](../core/src/value/scientific.rs), [probabilités](../core/src/value/probability.rs), [Bessel](../core/src/value/cylindrical.rs) et [diagonales](../core/src/sparse/diagonals.rs) séparés | Les matrices single utilisent encore des composantes élargies. Les conversions, réductions et formats doivent partager une politique de précision explicite |
| Mémoire | Réparation du tampon privé à partir des positions ou lignes dont l’origine est prouvée | Risque de trace obsolète si un futur mutateur expose des coefficients sans l’invalider. Tester générations, écritures répétées et perte de la trace |
| Transport | MFT1 conserve le codage des mesures, plafond relevé à 64. MFM1 reste double | Les anciens consommateurs limités à 16 voies doivent être mis à jour. Un aperçu double ne peut écraser une matrice passée en single |
| Réseaux | [Partition par connexions physiques](../core/src/electrical/networks.rs) avant résolution | Les réseaux couplés restent un seul problème. L’ensemble des composants Simscape ne peut être résolu |
| Rendu | [Outils d’inspection](../extension/src/ScientificInspection.ts) séparés de l’affichage | Le contrôleur principal de la vue demeure volumineux. Garder les contrôles de changement de grille, de révision et de caméra |

`python test/protocol.py` vérifie les 36 identifiants. `node test/bundles.cjs` examine les modules TypeScript, leurs dépendances internes et les cycles statiques. Ces contrôles ne couvrent pas les appels dynamiques ni le comportement complet du moteur. [Base 0.64](architecture-064.md).

### Résultats de l’audit

Le [build de la révision 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52328662644) valide formatage, Clippy tous targets avec avertissements bloquants, 511 tests Rust, 216 tests du mode portable et 219 tests pour chacune des cinq plateformes natives. Les trois tests écartés dans le passage portable portent sur la reprise native. Les mêmes tests répétés sur plusieurs systèmes ne constituent pas autant de fonctionnalités distinctes. Les nouveaux tests sur les générations et les formats binaires complètent les contrôles du protocole. Les fonctions de sélection du moteur et l’administration des ressources restent distribuées entre plusieurs modules.

### Révision 2

- Le plafond de trois tampons de travail passe à 3 Mio par session. Le [contrôle de génération](../core/src/cache/recycle064.rs) couvre les 65 536 coefficients, les dernières positions, les alias et l’annulation après erreur. L’allocation réelle reste contrôlée avant admission. Les sessions concurrentes multiplient ce budget.
- Les modules [distributions](../core/src/value/distributions.rs), [statistiques descriptives](../core/src/value/measurements.rs) et [signal](../core/src/value/waveforms.rs) isolent les nouveaux calculs. Leur sélection reste centralisée dans le moteur. Les [48 exemples](toolbox-065.md) ajoutés à l’aide sont du texte statique.
- Les détecteurs maintiennent le dernier échantillon accepté. Les opérations sur les signaux physiques sont compilées sous forme d’une chaîne de mesure orientée sans rétroaction. Les paramètres du bloc Polynomial sont lus sur les deux représentations MDL et SLX. Ces mécanismes laissent ouverts les événements continus, les réseaux arbitraires et les blocs masqués. Les formats binaires et la restauration des sessions sont inchangés par cette révision.

### Révision 3

- La [mise à jour d’une ligne](../core/src/matrix/product.rs) intervient après les contrôles d’identité, de taille et de finitude. Les coefficients sont lus en ordre croissant de la dimension intérieure. Les huit accumulateurs indépendants correspondent à huit colonnes. Les tableaux temporaires sont bornés à 128 doubles chacun. Les autres cas conservent les panneaux. Le produit complet reste le témoin numérique pour toute évolution du noyau GEMM.
- Le [worker](../core/src/bin/mfv-worker.rs) construit sur la pile les 4, 12 ou 36 octets d’en-tête. Sur Unix, les réponses dépassant 66 Kio utilisent une écriture vectorielle avec reprise en cas de progression partielle ou d’interruption. MFV1, MFV2 et MFV3 conservent leur représentation. Une écriture logique peut toujours nécessiter plusieurs appels système.
- Le [cache de plans FFT](fft-065.md) a huit unités par fil. Les tailles supérieures à 4 096 en consomment deux. Au-delà de 32 768 points le plan reste éphémère. Cette politique borne les tailles admises, sans garantir une quantité fixe de mémoire interne à RustFFT.
- Le [visualiseur](../extension/src/viewer.ts) regroupe les rappels de caméras liées. Une couche temporaire de dessin peut représenter jusqu’à 6 Mio de pixels RGBA, hors ressources internes du navigateur. Les comparaisons de pixels et les délais après rafraîchissement complètent les mesures synchrones. Les anciens formats d’instantané restent inchangés.

La [compilation R3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52487360511) confirme 515 tests Rust. Les quatre nouveaux essais vérifient l’ordre de réduction et les bornes, la reprise des écritures courtes ou interrompues, la normalisation et la conservation des plans. Les suites Node conservent 216 succès en portable et 219 sur chaque cible native.
