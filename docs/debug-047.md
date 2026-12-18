# Déboguer les boucles et les conditions en 0.47.0

Ouvrir [debug047.m](../examples/debug047.m) dans un dossier de confiance. Placer un point d’arrêt à la ligne 6 sur `total=total+k;`. Lancer **MATLAB: Déboguer le script avec MATLAB Free**. Le premier arrêt précède l’initialisation. Ajouter `k` et `total` à Espion, puis appuyer sur F5 pour continuer.

| Arrêt à la ligne 6 | Valeur de k | Total avant l’addition |
|---|---:|---:|
| Premier | 1 | 0 |
| Deuxième | 3 | 1 |
| Troisième | 4 | 4 |

Le deuxième tour exécute `continue`. Le point d’arrêt à la ligne 6 est donc ignoré pour `k=2`. F5 après le dernier arrêt affiche 8 dans la console de débogage. Pour suivre chaque étape, relancer et utiliser F10 dès la première ligne.

## Comportement

- Les lignes exécutables des blocs multilignes `for`, `while`, `if`, `elseif` et `else` peuvent recevoir des points d’arrêt. F10 entre dans le corps sélectionné. Les mots `else` et `end` seuls sont ignorés. Une condition `elseif` n’est évaluée que si les conditions précédentes sont fausses.
- `break` et `continue` ciblent la boucle la plus proche. Un arrêt sur l’en-tête `for` précède l’affectation de l’itérateur. Pour lire sa valeur actuelle, placer l’arrêt sur la première instruction du corps.
- L’adaptateur conserve la position entre les étapes. Rust calcule les conditions scalaires et évalue le vecteur ligne de chaque `for` une fois à l’entrée. L’adaptateur conserve les valeurs numériques par transfert binaire, même si le corps modifie le vecteur initial ou efface des variables. Une variable temporaire est créée puis retirée du moteur avant l’arrêt suivant.
- Avec F5, un bloc de premier niveau abordé depuis le début et dépourvu de point d’arrêt interne s’exécute en une requête Rust. La pause prend alors effet à la prochaine frontière du script. Utiliser F10 ou poser un point d’arrêt interne avant d’entrer dans le bloc pour le détailler.

## Limites

Une structure mêlant un en-tête de contrôle et des instructions sur une même ligne conserve son exécution en bloc, y compris dans une boucle englobante. Les lignes avec plusieurs commandes ordinaires et les expressions continuées restent groupées. Les corps de fonctions ne sont pas parcourus. La pile conserve un seul cadre. Les points d’arrêt conditionnels et les expressions arbitraires dans Espion restent indisponibles.

Le pas à pas vise les vecteurs lignes numériques denses non vides jusqu’à 10 000 éléments et les conditions scalaires réelles. La profondeur de découpage est limitée à 16 blocs. Une session est bornée à 100 000 étapes et chaque boucle `while` à 10 000 évaluations. Les limites de mémoire du moteur s’appliquent aussi au stockage temporaire du vecteur. Chaque étape est validée séparément. Comme en [0.46.0](debug-046.md), le regroupement des figures et les commandes agissant sur les sorties peuvent différer de l’exécution intégrale.

Les [tests du débogueur](../extension/test/debugger.cjs) couvrent les arrêts, la reprise, les branches imbriquées, les erreurs, les changements du fichier et le passage de valeurs complexes avec un hôte simulé et un vrai moteur. Depuis le répertoire `extension`, après compilation, exécuter `node --test test/debugger.cjs`.
