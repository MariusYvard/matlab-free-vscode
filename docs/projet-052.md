# Résolution des appels en 0.52.0

## Essayer la collision de noms

Ouvrir une copie de [project052](../examples/project052) dans un dossier local de confiance. Exécuter tout le fichier [main052.m](../examples/project052/main052.m). Le premier appel de gain052 utilise la [fonction publique](../examples/project052/gain052.m) et retourne 12. L’appel importé de [apply052](../examples/project052/+lab052/apply052.m) utilise sa [fonction privée](../examples/project052/+lab052/private/gain052.m) et retourne 30. La somme attendue vaut 42. Répéter en inversant les deux affectations.

Une fonction publique déjà résolue ne confirme son emploi que pour son appelant. Lorsqu’un autre fichier la demande, le moteur vérifie une éventuelle fonction privée auprès de l’extension. Les appels suivants du même fichier réutilisent cette décision pendant l’exécution. Le journal de reprise conserve les décisions et les sources résolues. Les anciens appels directs au moteur avec marqueur vide conservent le comportement précédent.

## Périmètre

- Au début d’un script simple sans fonctions locales, jusqu’à 32 imports explicites distincts, un par ligne. Un import porte sur un appel direct avec parenthèses. Le code importé se résout à la demande. Les imports restent limités à cette exécution du script. Relancer la ligne d’import avec la sélection ou la section le cas échéant.
- Deux imports exposant le même nom court sont refusés. Les imports génériques, les imports de classes, les imports au sein de fonctions et la persistance de ces alias dans la console restent exclus. La résolution des noms internes, des méthodes et des variables homonymes comporte encore des limites.
- Le moteur de projet accepte jusqu’à seize sources externes et 64 décisions de repli public sur 64 Kio. Les [contraintes de fichiers](projet-049.md) et les [précautions de renommage](projet-050.md) restent applicables. Un import peut empêcher un renommage F2 sûr. Le débogueur ligne par ligne ne partage pas automatiquement les imports du script.

## Contrôles

Exécuter `cargo test --test project052` depuis core et `node --test test/navigation.cjs` depuis extension après reconstruction des moteurs et du worker. Les tests de navigation utilisent une doublure de VS Code et un worker réel. Ils vérifient les deux ordres de résolution, les importations explicites et le chemin commun sans fichier privé.
