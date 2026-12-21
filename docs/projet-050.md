# Références et renommage des fonctions de package en 0.50.0

## Parcours sur une copie de projet

1. Copier [project049](../examples/project049) dans un nouveau dossier et ouvrir la copie dans VS Code. La recherche multifichier suppose un dossier local de confiance. Enregistrer les fichiers avant F2.
2. Dans [main049.m](../examples/project049/main049.m), placer le curseur sur `apply049` dans `lab049.signal049.apply049(6)`. Le survol affiche la signature et, quand elle existe, la première ligne d’aide commentée. F12 rejoint la déclaration.
3. Utiliser Maj+F12 sur le nom dans l’appel ou dans la déclaration. Vérifier les correspondances avant F2. Le nom proposé `multiply050` remplace le dernier segment, le nom de la déclaration et celui du fichier dans `+lab049/+signal049`. Les deux fichiers `private/gain049.m` restent distincts.
4. Ouvrir `multiply050.m`, vérifier que la déclaration porte le nouveau nom, enregistrer ce document et enregistrer les autres modifications. Vérifier le résultat du script (42).
5. Annuler le renommage dans VS Code. Ouvrir `apply049.m` à son emplacement initial et enregistrer la déclaration restaurée ainsi que le script appelant. Vérifier les deux fichiers sur disque.

Sous VS Code 1.151.1, une sauvegarde globale immédiate a pu laisser sur disque une déclaration différente du nom de fichier. Le contrôle automatisé ouvre et enregistre explicitement la fonction après le déplacement et après son annulation.

## Portée et limites

Le fournisseur utilise le dossier de l’appelant et les [dossiers configurés](projet-047.md). Il compare le fichier résolu et la position de la déclaration. Les noms qualifiés directs avec parenthèses et les poignées explicites telles que `@lab.signal.gain` sont recherchés. Les commentaires, chaînes et appels liés à une autre déclaration sont exclus. L’édition est renvoyée à VS Code sous forme d’un seul `WorkspaceEdit` avec déplacement sans écrasement.

F2 refuse notamment les classes, les fonctions privées, les collisions de noms, les documents modifiés, les résolutions qualifiées incertaines, certains usages dynamiques et les imports potentiellement concernés. Les dossiers de package comportent au plus quatre niveaux. La recherche reste bornée à 256 fichiers MATLAB, 1 Mio par fichier, 8 Mio en tout et 1 000 correspondances. Une analyse incomplète peut limiter les références et bloque le renommage. Les dépendances hors du dossier, les liens symboliques, les sources générées, les appels construits à l’exécution et les modifications simultanées demandent une vérification manuelle.

La navigation reconnaît jusqu’à 32 imports explicites en tête d’un script simple, un par ligne, sans fonction locale. Par exemple, après `import lab.signal.gain`, F12 sur `gain(x)` recherche le fichier du package. La complétion suggère aussi ce nom court. Les imports génériques, la portée par fonction et l’exécution de `import` restent hors de ce périmètre. La détection des variables qui masquent un package repose sur l’analyse du texte. Elle peut refuser un cas valide et ne constitue pas un typage complet des objets MATLAB. Les [limites du moteur 0.49](projet-049.md) restent à prendre en compte, notamment lorsqu’une fonction publique a déjà été chargée.

## Contrôles reproductibles

Depuis `extension`, après compilation, exécuter `node --test test/navigation.cjs`. Les [tests](../extension/test/navigation.cjs) couvrent les deux points d’entrée de F2, les homonymes, les poignées et les refus. Un test recopie le projet dans un nouveau répertoire temporaire, applique les modifications produites par le fournisseur, exécute le renommage inverse et vérifie tous les fichiers octet par octet. Ce test utilise une doublure de l’API VS Code.

Le [scénario pour l’hôte VS Code](../extension/test/host-project050.cjs) vérifie séparément la commande native d’annulation. Le lancer exclusivement dans un profil de test isolé sur une copie fraîche de `project049` contenant un fichier marqueur vide `.mfv-test-copy` à sa racine. Il écrit sur disque et peut déclencher une demande de confirmation de l’éditeur pour l’annulation multifichier.
