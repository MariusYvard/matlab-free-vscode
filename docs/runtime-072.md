# Commandes, worker et rendu en 0.72.0

## Trois opérations distinctes

- Dans [le moteur Rust](../core/src/wire.rs), les commandes exécutent toujours le calcul. Une réponse silencieuse sans figure ne contient que la description des variables. Le moteur peut reprendre ses octets JSON en vérifiant, dans l’ordre, chaque nom, classe, dimension et nombre d’octets. La mémoire privée contient au plus 128 descriptions numériques et 16 Kio de réponse. Une structure non admise ou une différence impose la sérialisation ordinaire. Le test différentiel compare chaque réponse à la sérialisation de référence, y compris après un échec.
- Dans le [worker](../extension/src/Core.ts), une comparaison exacte des octets précède le décodage des petites réponses silencieuses. Le tampon retenu est indépendant de la mémoire WASM et du flux natif. Quand le worker a confirmé une réponse identique, la session peut dupliquer un modèle privé du compte rendu. L’appelant reçoit toujours sa propre copie modifiable. L’accumulateur et les affectations dépendantes d’une variable continuent à s’exécuter.
- Dans [l’hôte](../extension/src/Repeat.ts), une source identique peut reprendre la dernière réponse validée lorsque toutes ses entrées sont déterminées par cette source. La reconnaissance admet désormais les matrices à plusieurs lignes séparées par des points-virgules et un dernier affichage de texte littéral. Les lectures externes, appels inconnus et noms de fonctions masqués restent exclus. Une répétition ainsi reconnue évite le calcul. Chaque appel produit sa sortie dans VS Code.

Le [plan d’appel](../core/src/script/prepared.rs) peut aussi relire un opérande et conserver seulement ses arguments numériques littéraux, par exemple dans `y=reshape(x,2,2);`. Le moteur relit x et invoque reshape à chaque fois. Un nom absent, un type non admis ou une fonction masquée rétablit l’interpréteur habituel.

## Mesures locales dans le moteur

Les deux exécutables de développement du [microbanc](../core/examples/expressions071.rs) utilisent Rust 1.100.1, Windows x64 GNU et le profil release du projet. Les compilations ont été effectuées pendant des travaux parallèles dans le moteur, avant et après intégration du changement de sérialisation. La seconde compilation a démarré avant l’extension des plans aux arguments mixtes. La comparaison ne permet donc pas d’isoler toutes les causes des écarts. Les temps des paquets finaux et les comparaisons MATLAB sont traités séparément.

Le tableau donne les médianes de cinq passages appariés AB, BA, AB, BA, AB, le 31 décembre 2026. Chaque scénario comprend 500 échauffements puis 5 000 commandes en session persistante. L’horloge couvre la réception de la source dans Responses::process, l’exécution transactionnelle et la réponse JSON. Les affectations alternent entre deux noms, sauf pour l’incrément et les sources uniques. L’instrumentation des allocations reste active pendant chaque passage.

| Scénario | P50 avant → après (µs) | P95 avant → après (µs) | P99 avant → après (µs) |
|---|---:|---:|---:|
| Scalaire | 1,3 → 1,0 | 1,6 → 1,2 | 1,8 → 1,6 |
| Matrice littérale | 1,4 → 1,1 | 1,7 → 1,3 | 2,3 → 1,9 |
| Sinus de matrice | 1,5 → 1,2 | 1,8 → 1,4 | 2,2 → 1,7 |
| Somme complexe single | 1,5 → 1,1 | 1,9 → 1,4 | 2,8 → 1,6 |
| Somme de x | 1,4 → 1,0 | 1,7 → 1,2 | 2,0 → 1,5 |
| Incrément de x | 1,0 → 0,9 | 1,3 → 1,1 | 1,4 → 1,2 |
| Module de tenseur complexe single | 1,8 → 1,3 | 2,1 → 1,5 | 2,5 → 1,8 |
| Sinus à source renouvelée | 1,6 → 1,2 | 1,8 → 1,5 | 2,2 → 1,7 |

Les nombres médians de requêtes d’allocation et d’octets demandés sont inchangés. Les maxima restent instables. La médiane des maxima du cas scalaire augmente de 142,3 à 970 µs et celle de la matrice littérale de 135,6 à 301,7 µs. Le contrôle vide donne 0 au P50 et 0,1 µs au P95. Ces données seules ne permettent pas d’attribuer les pointes à un mécanisme précis.

## Où passe le temps dans VS Code

Une paire exploratoire utilise deux copies isolées de l’installation 0.71.0 Windows x64 avec le même moteur natif. La seconde substitue les scripts JavaScript de développement de l’extension et du worker. Les cinq séries par profil comprennent chacune 100 commandes de chauffe et 1 000 observations. Le canal local de diagnostic matlab-free.section enregistre les étapes de l’hôte, sans contenu des commandes.

Sur la section de produit 128 × 128 avec affichage, le témoin donne 339,5 µs au P50 de la commande complète. Les médianes individuelles sont de 163,7 µs avant l’entrée dans RustTools.run, 8,7 µs dans le traitement du projet et 161,7 µs après présentation jusqu’au retour de executeCommand. Les médianes d’étapes ne sont pas additives. Cette section reste éligible à la reprise de réponse dans les deux versions, et le P50 complet passe à 337,9 µs. Sur une sélection identique, le P50 complet augmente de 344,6 à 372,9 µs.

Sur la répétition de `x=sin([1 2; 3 4]);`, la nouvelle reconnaissance de matrices fermées ramène le P50 du traitement du projet de 318,4 à 9,8 µs et celui de la commande complète de 901,8 à 383,8 µs. Cette mesure porte sur la réutilisation d’une réponse après le premier calcul. Elle ne mesure ni le noyau sinus ni l’apparition des pixels à l’écran. La charge du système et l’ordre des profils limitent la portée de cette paire.

## Interface et reproduction

Le texte d’une sélection est conservé par document, version et plage UTF-16. Un résultat différent après trois lignes identiques peut vider immédiatement la sortie en attente, au plus une fois toutes les 16 ms. Les lignes précédentes restent dans l’ordre. Le tri de profondeur des nuages de points se fait sur des indices réutilisables afin de conserver les identifiants des sondes. Dans une matrice, Maj + flèche démarre la sélection d’une zone. La valeur efficace affichée utilise une somme de carrés mise à l’échelle et exclut les valeurs non finies.

Les tests ciblés sont `cargo test --locked --lib wire::tests` et `cargo test --locked --lib script::prepared::tests` dans core, puis `node --test test/runtime072.test.cjs` dans extension avec les sorties construites. Pour le microbanc, compiler `cargo build --locked --release --example expressions071` dans chaque état de source, conserver les deux exécutables séparément et utiliser le script trials.py de l’archive locale runtime-072.zip. Elle regroupe les dix séries brutes, les empreintes des exécutables et les deux diagnostics VS Code.
