# Audit d’architecture 0.63

## Parcours d’une commande

```mermaid
flowchart LR
   VS[Éditeur VS Code] --> Host[RustSession]
   Host -->|commande et sources résolues| W[Worker Node]
   W -->|MFV1 ou MFV2| N[Processus Rust]
   W -->|mémoire locale| P[WASM]
   Host --> H[Journal hôte]
   W --> J[Journal natif]
   H -->|perte du worker| W
   J -->|perte du processus| P
   W -->|résultats validés| Host
   Host --> V[Figures et Scope]
```

| Décision mise en œuvre | Contrôle associé | Limite |
|---|---|---|
| [Politique de journal commune](../extension/src/SessionPolicy.ts), compression des répétitions et instantanés vérifiés en mémoire | [Perte du processus, rejet d’écriture et reprise](../extension/test/core.test.cjs) et [1 100 mutations avec alias](../extension/test/objects061.cjs) | Deux budgets distincts. Aucune persistance après la fermeture normale de VS Code. Pas de sérialisation des objets dans MAT. |
| [Résolution des classes](../core/src/script/classes.rs), [tableaux](../core/src/script/object_arrays.rs) et [références](../core/src/script/handles.rs) séparés | [Projet multi-fichiers](../examples/project063) et [annulations](../core/tests/objects063.rs) | Les sous-classes et l’indexation acceptées sont limitées. Les copies transactionnelles restent à profiler sur les grands tableaux. |
| [Fonctions réelles](../core/src/value/special.rs) et [géométrie](../core/src/value/geometry.rs) extraites du répartiteur | [Tests de domaines et de formes](../core/tests/special063.rs) et [comparateur typé](../test/parity/library063.py) | Le polygone est un objet interne à contour unique. La détection des croisements est quadratique et bornée. |
| [Résolution du circuit](../core/src/electrical/joule/circuit.rs) séparée de la lecture du modèle et du calcul des sondes | [Bilan électrothermique](../test/parity/joule063.py) et [cadences de reset](../test/parity/filter063.py) | Le calcul physique prend en charge les composants décrits dans le [guide](simulation-063.md). Les boucles et composants arbitraires restent exclus. |
| [Plans de produit](../core/src/matrix/product.rs) et [banc FFT](../core/examples/fft063.rs) avec vérification hors chronomètre | [Frontières des plans](../core/src/matrix/product/strict063.rs) et [campagnes réelles](../.github/workflows/native-pairs.yml) | Les allocations instrumentées concernent le processus Rust. Les pauses du client Node sont observées indépendamment. |
| Réutilisation des tracés [Scope](../extension/src/Scope.ts) et du tri des [surfaces Canvas](../extension/src/viewer.ts) | Tests de navigation, de changement de référence et de rendu sur paquets | L’amélioration d’une action interactive donnée ne garantit pas celle du rendu initial. Le rendu WebGL possède un chemin séparé. |

## Risques à suivre

- Lors d’une reprise, le journal ne doit retenir que des opérations validées. Une erreur de méthode ou une résolution de fichier incomplète doit laisser intact le dernier état validé. Pour un instantané non représentable, conserver le rejeu intégral tant que les limites le permettent.
- Les portées d'accès, la sélection des méthodes et le stockage des objets restent couplés au moteur de script. Ajouter des tests de compatibilité interversions avant de faire évoluer leur représentation.
- Le lecteur et le simulateur doivent refuser explicitement un modèle insuffisamment déterminé. Vérifier les unités et le sens des mesures avant de comparer les bilans.
- Un changement de compilateur peut modifier les résultats flottants. Les artefacts de contre-compilation sont identifiés séparément. Conserver les empreintes des binaires lors de chaque comparaison.
