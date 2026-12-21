# Architecture et organisation 0.55.0

Point de départ · [audit 0.54](audit-architecture-054.md). Arbre mesuré · [9142f24](https://github.com/MariusYvard/matlab-free-vscode/tree/9142f24). Les six distributions restent dans le même dépôt et utilisent le même moteur Rust. Les anciens modes restent dans legacy.

## Répartition des responsabilités

| Risque constaté | Modification | Contrôle et limites |
|---|---|---|
| Règles de rejeu dupliquées | [SessionPolicy.ts](../extension/src/SessionPolicy.ts) classe chaque opération dans un groupe et définit les conditions de réinitialisation. | La compilation refuse un identifiant sans groupe. Le test Node compare les trois listes au registre et détecte aussi les doublons. Les budgets des deux journaux restent distincts. |
| Sauvegarde couplée au répartiteur | [checkpoint.rs](../core/src/checkpoint.rs) gère le format et la restauration transactionnelle. Le numéro 35 est conservé. | Lecture des sauvegardes numériques v1, marqueur MFVS0002 pour les sauvegardes mixtes, test de troncature et de collision. Les protocoles historiques ne sont pas tous versionnés. |
| Démarrage natif instable sous charge | [Native.ts](../extension/src/Native.ts) distingue l’expiration de la poignée de main du refus immédiat. Le délai initial passe de 2,5 s à 5 s. | La limite du calcul reste distincte. Un binaire qui ne répond plus peut donc retarder le repli de 2,5 s supplémentaires. |
| Analyse du modèle répétée à chaque calcul | [frames.rs](../core/src/simulation/frames.rs) gère les demandes binaires. [blocks.rs](../core/src/simulation/blocks.rs) construit les blocs. [driver.rs](../core/src/simulation/driver.rs) prépare le réseau et pilote l’intégration. | Nouveau calcul des états à chaque changement de durée, invalidation sur les autres paramètres. Voir [conditions d’éligibilité](simulation-055.md). |
| Solveur mêlé aux opérations élémentaires | [solve.rs](../core/src/matrix/solve.rs) regroupe l’élimination et les pivots. | Le contrôle des copies partagées reste séparé des noyaux de produit. |
| Suites Node répétées dans les workflows | Le script npm test:engines énumère les tests communs. Les workflows de compilation et npm test l’appellent. | Les entrées historiques de mesure restent disponibles. Les nouveaux cas partagent [un inventaire](../test/perf/extra055.json). |
| Accumulation des séries dans Git | Un seul JSON par version pour la nouvelle campagne et une copie gzip embarquée dans la vue hors connexion. | Les archives existantes sont conservées. Aucune réécriture de l’historique ni externalisation sans stockage durable. |

## Mesures reproductibles

L’[audit précédent](audit-architecture-054.md#reproduire-les-constats) contient le script de mesure à rejouer sur ce commit. Les tailles ci-dessous précèdent l’ajout de ce rapport et des données de la 0.55.

| Mesure | 0.54 | 0.55 |
|---|---:|---:|
| Fichiers suivis | 791 | 824 |
| Octets des blobs de l’arbre | 75 341 177 | 78 262 910 |
| Modules TypeScript des trois bundles | 43 | 44 |
| Liens internes | 86 | 88 |
| Cycles dans ce graphe | 0 | 0 |
| Lignes de simulation.rs | 2 373 | 1 299 |
| Lignes de matrix.rs | 1 123 | 1 017 |

Le code déplacé reste comptabilisé dans les modules de construction des blocs (815 lignes), de pilotage (334) et de résolution (115). Les modules partagés entre les bundles de l’extension et du worker sont Core et SessionPolicy. Aucun fichier TypeScript de extension/src n’est resté à l’écart des trois entrées. Ce graphe ne décrit pas les appels dynamiques ni le graphe Rust.

## Travail restant

La centralisation du catalogue de tests ne remplace pas la qualification séparée des nouvelles versions des actions GitHub. Les permissions de publication restent inchangées. Le répartiteur du langage, la gestion des transferts et les grands modules de visualisation justifient un découpage ultérieur. Mesurer les coûts de démarrage et le taux de repli sur une machine isolée avant toute nouvelle modification du délai.
