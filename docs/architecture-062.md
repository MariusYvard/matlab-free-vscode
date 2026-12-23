# Architecture et contrôles 0.62

| Domaine | Changement depuis la 0.61 | Risque résiduel |
|---|---|---|
| Objets | [Registre de références](../core/src/script/references.rs) de la session et [indexation](../core/src/script/object_arrays.rs) séparée. Une mutation refusée ne doit modifier aucun alias | Coût du clonage de l’état vivant. Un fichier MAT ne conserve pas les alias |
| Calcul | [Opérations élémentaires](../core/src/value/elementary.rs) et [bibliothèque de signal](../core/src/signal/library.rs) autonomes | La prise en charge d’une signature ne valide pas ses surcharges |
| Produits | [Profil de mise à jour des panneaux](../core/src/matrix/product/profile062.rs) avec et sans trace des écritures et recalcul complet | Le profil isolé ne comprend pas les transferts de la session |
| Réseaux | [Graphe électrothermique](../core/src/electrical/joule/graph.rs) distinct de la résolution des sondes | Topologies et composants soumis aux bornes documentées |
| Vues | [Touches du Scope](../extension/src/ScopeKeys.ts) séparées du dessin. Les trajectoires utilisent un tableau contigu de coordonnées avec calcul des points détaillés à la demande | Le premier survol reconstruit les profondeurs. La projection simplifiée est vérifiée contre la géométrie complète |
| Documentation | L’[index statique](../extension/src/ReferenceExamples.ts) alimente les survols et la complétion. Les sondes numériques tournent à part | Les références publiques et la version de comparaison peuvent différer |

```mermaid
flowchart LR
    A["Script ou modèle"] --> B["Hôte VS Code"]
    B --> C["Worker"]
    C --> D["Rust natif ou WASM"]
    D --> E["Espace de travail et références"]
    E -->|Succès| F["Validation de la session"]
    E -->|Erreur| G["État antérieur"]
    F --> H["Figures et Scope"]
    F --> I["Journal natif"]
    I -->|Panne| J["Rejeu en WASM"]
    H --> K["Blocs CSV vers un nouveau fichier"]
    L["Index local"] -->|Survol| B
```

Le [journal borné et la sauvegarde CSV](architecture-061.md) gardent leurs règles. Deux arrêts forcés du worker dans le [test d’objets](../extension/test/objects061.cjs) contrôlent le rejeu, la suppression d’une instance et le rejet d’écritures non validées. La reprise suppose une session de l’hôte encore active.

## Mesurer sans masquer les pauses de Node

Le [banc de calcul](../test/perf/kernels056.cjs) alterne les versions et inverse la phase tous les douze tours en mode équilibré. Trois essais supplémentaires du cas complexe 4 096 maintiennent les entrées identiques et enregistrent les intervalles des événements de récupération mémoire dans Node. Les percentiles gardent les pauses. Les [appels binaires](../test/perf/pipes051.py) signalent le premier élément divergent et les erreurs maximales quand les en-têtes sont comparables. L’égalité octet par octet reste obligatoire.

## Coûts et dépendances observés

Le 23 décembre 2026, [le contrôle des paquets JavaScript](../test/bundles.cjs) relève 55 modules et 107 relations d’import, sans cycle détecté. L’hôte et le worker partagent Core, Repeat et SessionPolicy. Le [contrôle de protocole](../test/protocol.py) valide les 36 identifiants d’opérations des moteurs natif et WASM. La taille mesurée ici est celle du code minifié par le test, avant compression du VSIX.

| Point d’entrée | Modules atteignables | Octets |
|---|---:|---:|
| Extension | 44 | 324 087 |
| Worker | 5 | 6 265 |
| Vues | 15 | 106 988 |

### Projection et mémoire

Dans des processus Node 24.22.2 distincts, un essai sur 262 144 points compare les coordonnées projetées matérialisées sous forme d’objets et leur stockage contigu. La médiane de trois différences de mémoire après collecte explicite, tas JS et tampons réunis, passe de 21,0 à 4,0 Mio. Les parcours utilisent la même tolérance et donnent la même somme d’indices. Les tests de géométrie vérifient séparément les extrémités des segments. Le coût de la scène, le canevas, la mémoire vidéo et la création des points au premier survol ne sont pas inclus.

### Export CSV interrompu

Le générateur et le récepteur compilés depuis la révision livrée ont échangé 1 536 blocs totalisant 100 672 826 caractères ASCII vers un fichier temporaire Windows. Le dialogue de destination et le canal du panneau étaient simulés. Le fichier a été écrit sur disque, sa taille contrôlée puis le panneau fermé. Après fermeture, aucun fichier temporaire et aucune destination publiée ne subsistaient. Le maximum de RSS échantillonné après chaque bloc atteint 138,5 Mio, soit 57,6 Mio au-dessus du début. Cette différence inclut les allocations de Node, avec un pic entre deux mesures toujours possible. Le cas ne mesure pas un export Blob en aperçu autonome.

### Points à poursuivre

La [matrice de signatures](signatures-062.md) doit suivre le moteur et les survols pour éviter les écarts entre l’aide et les calculs. Le graphe thermique reste limité à une résistance chauffante. Le registre d’objets reste local à la session. Les vérifications clavier et l’arbre d’accessibilité Chromium ne prouvent pas la qualité de l’annonce sonore par un lecteur d’écran.

## Reproductibilité et sessions longues

La [compilation native](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51335121867) produit le jeu livré. Après un premier défaut de capacité macOS ARM64, la reprise de ce job a réussi sur ARM. La [compilation de secours](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51337972821) utilise un Mac Intel pour produire le paquet Apple Silicon. Les deux livraisons du même code ont des archives distinctes. Les workers natifs Windows et Apple Silicon diffèrent octet par octet entre les deux constructions. Les trois autres workers natifs et les six scripts worker.js ont conservé la même empreinte. Le fichier compilations-apple.json dans la livraison donne chaque SHA-256. Cette comparaison ne démontre ni l’équivalence numérique ni une divergence de résultats du binaire Apple de secours.

Dans les six VSIX livrés, cinq empreintes distinctes identifient le WASM. Le VSIX portable et Linux x64 partagent leur fichier. Sous Windows, chaque variante extraite a reproduit la même liste de résultats aux 18 427 sondes et passé les cinq nouvelles suites de référence MATLAB, Simulink et Simscape. Les paquets natifs des autres systèmes sont testés sur leurs plateformes respectives par GitHub Actions.

Les [règles de reprise](../extension/src/worker.ts) bornent le journal natif à 1 024 écritures ou 32 Mio. Le test des 165 lots de huit commandes confirme le basculement des sessions Windows en WASM, dans les deux versions. Préserver une exécution native plus longue nécessitera une reprise de l’état vivant, y compris les identités partagées. L’export MAT ne conserve pas ces références.
