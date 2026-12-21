# Imports de packages en 0.53.0

## Parcours de démonstration

1. Ouvrir une copie de [project053](../examples/project053) dans un dossier local de confiance. Exécuter tout le script [main053.m](../examples/project053/main053.m). Le motif `import lab053.signal053.*` donne accès à deux fonctions voisines. Le script affiche 45.
2. Placer le curseur sur `gain053`. F12 doit ouvrir [la fonction du package imbriqué](../examples/project053/+lab053/+signal053/gain053.m). La complétion après `ga` propose le nom court et précise le package dans le détail.
3. Ajouter `import other053.*` juste après la ligne d’import et exécuter le script modifié. Les deux packages exposent une fonction `gain053`. Le moteur signale une ambiguïté au moment de l’appel et indique les deux noms qualifiés. Le fournisseur de navigation ne choisit aucune définition et écarte cette suggestion.
4. Exécuter [explicit053.m](../examples/project053/explicit053.m). L’import explicite `import other053.gain053` privilégie [la seconde fonction](../examples/project053/+other053/gain053.m). L’autre appel reste résolu par le premier package. Le résultat vaut 15.

## Portée et limites

Les scripts simples peuvent commencer par des commentaires, des lignes vides et jusqu’à 32 imports, dont huit génériques. Un import par ligne, quatre niveaux de package au maximum. Une variable du même nom prise en indexation garde la priorité. Les alias ne persistent pas après le script. Inclure les imports dans la sélection ou la section à exécuter.

L’extension demande la liste des fichiers directs des packages dans le dossier du script et les dossiers configurés. Seuls les noms MATLAB ASCII valides terminés par `.m` sont retenus. Les sous-dossiers, les liens symboliques signalés comme tels, les fichiers MEX ou P-code et les noms non valides restent exclus. Deux noms qualifiés identiques à plusieurs endroits suivent l’ordre des dossiers configurés. Une ambiguïté entre deux packages distincts peut être levée en qualifiant l’appel ou par un import explicite.

L’inventaire est limité à 4 096 entrées cumulées et à 256 noms qualifiés. Au-delà, ou si un package est introuvable, le calcul est refusé pour éviter un choix sur liste tronquée. Le plafond de 64 Kio du protocole inclut les noms et les décisions de repli public. Le contenu des fichiers n’est chargé qu’à la demande, dans les [limites de la résolution par appelant](projet-052.md). Une reprise en mémoire conserve l’inventaire et les dépendances effectivement chargées.

Ce sous-ensemble concerne les appels directs de fonctions de projet depuis VS Code. L’import générique exige un projet de confiance et ne fonctionne pas dans le moteur isolé. Les fonctions locales, les méthodes, les classes et l’ensemble des règles de priorité des fonctions internes ne sont pas couverts. Le débogueur ligne par ligne ne partage pas automatiquement ces imports. Les règles prudentes de refus de F2 en présence d’imports sont conservées.

## Tests

Dans core, `cargo test --test project052 --test project053` contrôle les deux modes d’import et le refus du mode générique hors projet. Dans extension après reconstruction, `node --test test/navigation.cjs` couvre les suggestions, les définitions, les budgets, la confiance et les ambiguïtés. Les tests de navigation simulent l’API de l’éditeur. Le scénario nommé « packaged worker » nécessite le moteur compilé.
