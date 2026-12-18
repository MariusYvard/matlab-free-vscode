# Déboguer un script avec MATLAB Free 0.46.0

Dans un espace de travail de confiance, ouvrir le fichier local [debug046.m](../examples/debug046.m). Placer un point d’arrêt dans la marge à la ligne 5. Lancer **MATLAB: Déboguer le script avec MATLAB Free**. Cette commande enregistre les modifications du script avant de démarrer. Dans un projet comprenant plusieurs débogueurs MATLAB, choisir explicitement **MATLAB Free**.

1. Le premier arrêt précède la ligne 2. Les commentaires et les titres de section sont ignorés.
2. Appuyer sur F5. À la ligne 5, ajouter `frequency` à Espion. La valeur attendue est 3 et `peak` n’existe pas encore.
3. Appuyer sur F10. Dans Variables, `peak` vaut 1. Le signal est affiché avec ses dimensions et un aperçu limité.
4. Appuyer sur F5. La console de débogage affiche 201 et la figure s’ouvre dans VS Code.

Pour reprendre directement jusqu’au premier point d’arrêt, ajouter cette configuration à la liste `configurations` de `.vscode/launch.json`.

```json
{
  "type": "matlab-free",
  "name": "MATLAB Free",
  "request": "launch",
  "program": "${file}",
  "stopOnEntry": false
}
```

## Frontières d’exécution

Une session Rust isolée est créée par lancement et libérée à la fin. Les variables de l’exécution normale ne sont ni lues ni remplacées. Chaque étape envoie une fois une unité de code au moteur. Une ligne avec plusieurs commandes, une expression avec continuation ou un bloc de contrôle complet compte pour une seule étape. Un arrêt dans un bloc ou sur une ligne non exécutable reste non vérifié. La pause prend effet entre deux étapes. Les modifications du script imposent une relance.

Les appels peuvent utiliser les fonctions voisines du projet et les déclarations locales explicites terminées par `end` en fin de script. Les corps de fonctions ne sont pas parcourus en pas à pas. La pile contient le seul cadre du script. Les classes, les fonctions comme point d’entrée, les fonctions imbriquées dans les déclarations, `return` au niveau script, les points d’arrêt conditionnels et les expressions libres dans Espion restent hors périmètre.

La vue Variables donne le type et les dimensions. Les 64 premières entrées d’une demande peuvent aussi avoir un aperçu numérique, jusqu’à 4 096 octets par matrice dense double réelle ou complexe. Espion, survol et console acceptent un nom de variable en lecture seule. La console n’exécute pas de commandes arbitraires.

Une erreur du moteur suspend le script à l’entrée de l’unité concernée. Les variables des étapes validées restent accessibles. Continuer termine la session. Les numéros de ligne contenus dans le texte d’une erreur peuvent être relatifs à l’unité. Les figures, le texte et les commandes de nettoyage sont traités par requête. Plusieurs appels graphiques séparés ne reproduisent donc pas forcément le rendu du fichier lancé en entier.

## Vérification

Les [tests du protocole](../extension/test/debugger.cjs) utilisent le vrai moteur avec un adaptateur d’hôte minimal. Le [scénario VS Code](../extension/test/host046.cjs) vérifie séparément le parcours avec le débogueur intégré. Il attend un dossier de test contenant l’exemple et un fichier `check046.m` reprenant [l’exemple d’incompatibilité](analyse-046.md).

Architecture fondée sur [l’API de débogage de VS Code](https://code.visualstudio.com/api/extension-guides/debugger-extension) et le [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/specification). L’adaptateur s’exécute dans l’hôte de l’extension. Il n’ouvre aucun port réseau.
