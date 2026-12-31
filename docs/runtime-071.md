# Plans d’appels numériques et coût d’une commande Rust en 0.71.0

## Ce que le moteur réutilise

Le [plan d’appel](../core/src/script/prepared.rs) couvre une affectation silencieuse du type `y=f(...);` sur une ligne. La première rencontre conserve la source. À la deuxième, l’interpréteur lit les arguments et peut préparer le prochain appel. Dès la troisième, une correspondance exacte permet d’éviter l’analyse lexicale et syntaxique. Le moteur appelle toujours la fonction, vérifie le budget de l’espace de travail et sérialise la réponse.

- Les arguments numériques simples tels que `sum(x)` sont relus dans l’espace de travail courant. Le type et les dimensions peuvent changer entre deux appels. La disparition d’un nom ou un type non admis rétablit l’interprétation.
- Pour les littéraux fermés, le moteur conserve les arguments préparés, y compris certaines constructions avec `single`, `double`, `logical`, `reshape` et `complex`. Les divisions, les lectures de variables dans des sous-expressions et les appels arbitraires imbriqués ne sont pas repliés.
- Si une variable masque la fonction ou un constructeur concerné, l’interpréteur reprend la main. Les projets fournissant des fichiers de fonctions suivent aussi le chemin normal. La commande `clear;` réinitialise les plans avec le cache numérique.
- La session conserve quatre sources de 512 octets au maximum. Chaque plan admet jusqu’à huit arguments. Les constantes conservées sont limitées à 128 éléments chacune. Dépasser ces seuils conserve le comportement de l’interpréteur.

Les cinq tests unitaires couvrent le masquage, les changements de type et de forme, les projets, les erreurs, les alias et le retour arrière. Le premier essai supposait que `rand` était disponible. Le moteur a refusé cette fonction. La sonde corrigée exerce l’indexation d’une variable, sans attribuer de couverture à `rand`.

## Mesure locale du 31 décembre 2026

Le [microbanc](../core/examples/expressions071.rs) chronomètre la requête Rust `Responses::process` en session persistante, de la réception des octets jusqu’à la réponse JSON. La mesure inclut les allocations, l’interprétation, le noyau numérique, la transaction et la sérialisation. Elle exclut le transport, le worker Node et le rendu VS Code. Le compteur de l’allocateur relève les requêtes et les octets demandés, y compris les réallocations. Ce volume ne mesure ni les copies ni la mémoire résidente.

Deux compilations locales instrumentées, avant et après intégration du plan, ont tourné sur le même Intel Core Ultra 7 258V sous Windows x64 GNU avec Rust 1.100.1 et LLVM 23.1.5 en mode release. Ce sont des compilations de développement pendant les travaux parallèles du moteur. Les résultats des VSIX définitifs sont à lire séparément.

Chaque scénario conserve les 500 appels de chauffe puis 5 000 appels mesurés. Les affectations alternent entre `a` et `b`, sauf l’incrément et les sources distinctes. Les chiffres ci-dessous sont les médianes de cinq passages appariés AB, BA, AB, BA, AB. La première paire exploratoire est conservée à part.

| Scénario | P50 avant → après (µs) | P95 avant → après (µs) | Allocations par appel | Octets demandés |
|---|---:|---:|---:|---:|
| Scalaire `abs(0.75)` | 1,6 → 1,2 | 2,4 → 1,7 | 8 → 7 | 1 820 → 1 267 |
| Matrice littérale seule | 1,6 → 1,5 | 2,1 → 2,0 | 9 → 9 | 1 988 → 1 988 |
| Sinus d’une matrice 2 × 2 | 2,1 → 1,4 | 2,8 → 1,8 | 11 → 9 | 2 508 → 1 411 |
| Somme complexe single | 3,1 → 1,5 | 3,7 → 1,8 | 17 → 8 | 3 348 → 1 403 |
| Lecture de `sum(x)` | 1,9 → 1,4 | 2,4 → 1,6 | 10 → 9 | 1 852 → 1 395 |
| Incrément `x=x+1;` | 1,1 → 1,1 | 1,4 → 1,3 | 7 → 7 | 1 826 → 1 826 |
| Module complexe single en 3D | 3,9 → 1,8 | 5,5 → 2,1 | 21 → 12 | 3 900 → 1 611 |
| Source distincte à chaque sinus | 1,3 → 1,4 | 2,1 → 1,6 | 7 → 7 | 1 819 → 1 819 |

L’économie d’allocations est surtout visible sur les constructions complexes. La médiane des sources uniques augmente de 0,1 µs, soit un pas de l’horloge observée. Le contrôle vide donne 0 µs au P50 et 0,1 µs au P95. Il ne chiffre pas le coût des compteurs atomiques par allocation. Le P99 de l’incrément passe de 1,7 à 1,8 µs. Les pointes et les variations des témoins invitent à ne pas attribuer tous les écarts de temps au plan. Aucun temps de calcul isolé, gain de bout en bout ou résultat sur une autre architecture ne se déduit de ces séries.

## Reproduction

Depuis `core`, exécuter `cargo test --locked --lib script::prepared::tests`, puis `cargo run --locked --release --example expressions071 > probe.csv`. Pour le témoin, utiliser une copie distincte des sources de référence et y ajouter le même microbanc. Les CSV ont une ligne par observation. L’indice `n` commence à zéro et les mesures stabilisées commencent à 500. Le rapport utilise le rang supérieur pour les percentiles. Le fichier local `runtime-071.zip` regroupe les douze séries, leurs empreintes, celles des deux exécutables de sonde, les percentiles, les maxima et le script d’agrégation.
