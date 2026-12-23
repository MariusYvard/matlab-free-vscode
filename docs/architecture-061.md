# Audit d’architecture · 0.61

## Changements issus de la revue 0.60

| Risque observé | Modification | Contrôle reproductible |
|---|---|---|
| Petites amplitudes et calcul d’indices mêlés au Canvas | [ScopeGeometry](../extension/src/ScopeGeometry.ts) isole la recherche temporelle et la transformation des ordonnées | [Tests numériques](../extension/test/core.test.cjs) et [parcours navigateur](../extension/test/scope.cjs) |
| Table CSV entièrement construite et recopiée à travers la webview | Le générateur produit environ 64 K caractères par envoi. L’hôte demande la suite après écriture. Un temporaire exclusif est publié par lien physique puis retiré | [Protocole](../extension/src/Measurements.ts), [récepteur](../extension/src/SaveMeasurements.ts). Vérifier l’annulation, la collision et la fermeture du panneau |
| Duplication d’un tableau pour une petite affectation | Résoudre la [sélection](../core/src/script/selection.rs), lire le membre droit, valider la forme, détacher uniquement si le tampon reste partagé | [Oracle NumPy](../test/parity/blocks061.py) et [cas MATLAB](../test/parity/calcul061_cases.m) |
| Traitement ligne par ligne des données binaires | Le worker utilise un descripteur dupliqué. Le banc [MFV2](../test/perf/profile061.cjs) alterne deux versions puis deux chemins du même binaire. Les octets de chaque résultat FFT sont comparés | Durées Rust, appel aller-retour, lectures, octets et empreinte des résultats. Les commutations de contexte concernent le processus Node entier et peuvent être indisponibles selon l’OS |
| Interpréteur et importeurs difficiles à faire évoluer ensemble | [Classes](../core/src/script/classes.rs), [sources de projet](../core/src/project_sources.rs), [filtres](../core/src/simulation/filter.rs) et [sondes](../core/src/electrical/joule/probes.rs) isolés | Tests des fichiers et validation séparée des valeurs. Le résolveur VS Code conserve les contrôles d’accès du projet |

## Affichage des résultats

Les petites rafales de sortie passent par deux fenêtres de 8 ms après la première écriture immédiate. Le délai de 24 ms reprend pour un flux continu. Un test à horloge contrôlée vérifie les échéances, le regroupement des fragments et la reprise immédiate après un silence. La durée jusqu’au rendu dépend aussi du panneau de sortie, du processus d’extension et du système.

## Limites et suivi

Le CSV local exige un volume compatible et une destination nouvelle. Le plafond de 128 Mio en unités de texte ne garantit pas la même taille en octets UTF-8. L’aperçu autonome utilise toujours un Blob. Séparer ensuite les interactions clavier et le dessin du Scope. Mesurer la mémoire sur les très grandes sélections.

Le transport MFV1 reste le chemin du produit. Le protocole instrumenté MFV2 permet de distinguer la durée interne et le complément de l’aller-retour. Ce complément inclut le client, le transport et les attentes. Seuls des compteurs système plus fins permettraient d’attribuer une attente à la saturation d’un tube. Conserver les mesures de rendu de l’hôte VS Code à part.

Le chemin standard construit et teste le worker sur l’architecture cible. Si [GitHub](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) manque de machines Apple Silicon, le lancement manuel de Build & Release VSIX avec cross_apple active une compilation Rust aarch64-apple-darwin sur Mac Intel. Ce chemin vérifie le Mach-O, la signature locale et le manifeste. Il exclut la publication par tag. Le workflow de comparaison exige le même commit pour le candidat manuel et exécute les tests du VSIX Apple sur une vraie machine ARM avant toute mesure. La vérification statique ne prouve ni l’exécution sur Apple Silicon ni une notarisation Apple.
