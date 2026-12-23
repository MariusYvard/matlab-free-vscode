# Audit d’architecture · 0.61

## Changements issus de la revue 0.60

| Risque observé | Modification | Contrôle reproductible |
|---|---|---|
| Petites amplitudes et calcul d’indices mêlés au Canvas | [ScopeGeometry](../extension/src/ScopeGeometry.ts) isole la recherche temporelle et la transformation des ordonnées | [Tests numériques](../extension/test/core.test.cjs) et [parcours navigateur](../extension/test/scope.cjs) |
| Table CSV entièrement construite et recopiée à travers la webview | Le générateur produit environ 64 K caractères par envoi. L’hôte demande la suite après écriture. Un temporaire exclusif est publié par lien physique puis retiré | [Protocole](../extension/src/Measurements.ts), [récepteur](../extension/src/SaveMeasurements.ts). Vérifier l’annulation, la collision et la fermeture du panneau |
| Duplication d’un tableau pour une petite affectation | Résoudre la [sélection](../core/src/script/selection.rs), lire le membre droit, valider la forme, détacher uniquement si le tampon reste partagé | [Oracle NumPy](../test/parity/blocks061.py) et [cas MATLAB](../test/parity/calcul061_cases.m) |
| Traitement ligne par ligne des données binaires | Le worker utilise un descripteur dupliqué. Le banc [MFV2](../test/perf/profile061.cjs) alterne deux versions puis deux chemins du même binaire. Les octets de chaque résultat FFT sont comparés | Durées Rust, appel aller-retour, lectures, octets et empreinte des résultats. Les commutations de contexte concernent le processus Node entier et peuvent être indisponibles selon l’OS |
| Interpréteur et importeurs difficiles à faire évoluer ensemble | [Classes](../core/src/script/classes.rs), [sources de projet](../core/src/project_sources.rs), [filtres](../core/src/simulation/filter.rs) et [sondes](../core/src/electrical/joule/probes.rs) isolés | Tests des fichiers et validation séparée des valeurs. Le résolveur VS Code conserve les contrôles d’accès du projet |

## Taille et dépendances

| Assemblage local | [0.60](architecture-060.md) | 0.61 |
|---|---:|---:|
| Modules distincts | 52 | 53 |
| Liens statiques | 104 | 105 |
| Cycles statiques | 0 | 0 |
| Identifiants d’opérations Rust et TypeScript | 36 | 36 |
| Extension minifiée en octets | 301 383 | 307 792 |
| Worker en octets | 6 020 | 6 265 |
| Vue en octets | 103 341 | 106 068 |

Les commandes `node test/bundles.cjs` et `python test/protocol.py` reproduisent ces contrôles depuis la racine. Core, Repeat et SessionPolicy restent communs à plusieurs assemblages. Le graphe statique ne mesure pas la mémoire retenue à l’exécution.

## De la source à la reprise de session

```mermaid
flowchart TD
    A["Script, classe ou SLX"] --> B["Hôte VS Code et résolution du projet"]
    B --> C["Worker de session"]
    C -->|MFV1| D["Processus Rust natif"]
    C -->|Portable| E["Rust compilé en WASM"]
    D -->|Mutation réussie| J["Journal en mémoire"]
    J -->|Rejeu après panne ou limite| E
    D --> R["Séries et métadonnées"]
    E --> R
    R --> V["Figures et Scope"]
    V -->|Blocs de texte| H["SaveMeasurements"]
    H -->|Demande du bloc suivant| V
    H --> T["Temporaire local"]
    T -->|Lien physique après fermeture| F["Nouveau CSV"]
```

Le [worker](../extension/src/worker.ts) garde en mémoire les requêtes de mutation réussies et autonomes, sources de projet résolues comprises. Avant de dépasser 1 024 requêtes ou 32 Mio, ou après une interruption native, il reconstitue un moteur WASM depuis le journal, puis traite la requête en cours. Si une dépendance manque pendant le rejeu, la restauration échoue explicitement. Les [tests de reprise](../extension/test/core.test.cjs) couvrent le démarrage sans binaire, l’interruption native et le seuil du journal. Un arrêt complet de VS Code perd ce journal.

La sélection, les limites des axes et la référence du Scope appartiennent au panneau. L’hôte recueille la destination auprès de l’utilisateur. Le panneau ne connaît aucun chemin. Un seul export à la fois peut écrire par panneau. Le [récepteur](../extension/src/SaveMeasurements.ts) attend la fermeture du temporaire avant de créer le lien final. Annulation, fichier existant et fermeture du panneau sont gérés sans remplacer le fichier choisi. Un arrêt brutal du processus peut laisser un temporaire dans le dossier ciblé.

## Affichage des résultats

Les petites rafales de sortie passent par deux fenêtres de 8 ms après la première écriture immédiate. Le délai de 24 ms reprend pour un flux continu. Un test à horloge contrôlée vérifie les échéances, le regroupement des fragments et la reprise immédiate après un silence. La durée jusqu’au rendu dépend aussi du panneau de sortie, du processus d’extension et du système.

## Limites et suivi

Le CSV local exige un volume compatible et une destination nouvelle. Le plafond de 128 Mio en unités de texte ne garantit pas la même taille en octets UTF-8. L’aperçu autonome utilise toujours un Blob. Séparer ensuite les interactions clavier et le dessin du Scope. Mesurer la mémoire sur les très grandes sélections.

Le transport MFV1 reste le chemin du produit. Le protocole instrumenté MFV2 permet de distinguer la durée interne et le complément de l’aller-retour. Ce complément inclut le client, le transport et les attentes. Le [contre-essai FFT](performances-061.md) montre que des pauses de récupération mémoire du client peuvent favoriser systématiquement une version malgré l’alternance. Un contrôle reproductible consiste à observer les événements `gc` de `node:perf_hooks`, à relever les intervalles chronométrés et à compter leurs intersections avec ces pauses. Le rapport conserve tous les temps et compare deux phases opposées puis une inversion tous les douze tours. Seuls des compteurs système plus fins permettraient d’attribuer une attente à la saturation d’un tube. Conserver les mesures de rendu de l’hôte VS Code à part.

Le chemin standard construit et teste le worker sur l’architecture cible. Si [GitHub](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) manque de machines Apple Silicon, le lancement manuel de Build & Release VSIX avec cross_apple active une compilation Rust aarch64-apple-darwin sur Mac Intel. Ce chemin vérifie le Mach-O, la signature locale et le manifeste. Il exclut la publication par tag. Le workflow de comparaison exige le même commit pour le candidat manuel et exécute les tests du VSIX Apple sur une vraie machine ARM avant toute mesure. La vérification statique ne prouve ni l’exécution sur Apple Silicon ni une notarisation Apple.

### Décision de livraison Apple Silicon

La [compilation de secours](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51320520266) a passé le démarrage et les essais de moteur sur ARM. La [comparaison avec la 0.60](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51322920903/job/158550426638) a ensuite détecté une différence binaire dès la première FFT complexe de 997 points. Le test porte sur la sortie entière. Il ne chiffre pas la différence numérique et ne permet pas de l’attribuer au compilateur ou à une bibliothèque particulière. Deux autres campagnes de secours ont été arrêtées, dont une après la même alerte.

Seul le [lot standard](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51320476380) compilé sur chaque architecture est retenu. Les six empreintes et les campagnes correspondantes figurent dans le [bilan](performances-061.md). Les archives Apple Silicon diffèrent par le worker Rust et le module WASM. Dans la livraison locale, `Verification/compilations-apple.json` fournit les empreintes des fichiers internes des deux constructions et `Verification/moteurs-061.json` rapproche les exécutables mesurés des six VSIX. Conserver la comparaison stricte avant de réemployer le chemin de secours.
