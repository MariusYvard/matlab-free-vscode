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
