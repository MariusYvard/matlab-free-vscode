# Références et renommage des fonctions en 0.48.0

## Essayer sur un projet

1. Ouvrir une copie de [project047](../examples/project047) comme dossier de confiance dans VS Code. Dans les paramètres du dossier, ajouter `lib` à `matlabFree.sourceFolders`.
2. Vérifier le contenu de [other048.m](../examples/project047/other048.m) puis fermer son onglet.

   ```matlab
   other = calibrate047(2,3);
   % calibrate047(5,6)
   ```

3. Dans `main047.m`, placer le curseur sur `calibrate047`. Utiliser **Maj + F12**. Le premier appel de `other048.m` doit apparaître, même si ce fichier est fermé. Le commentaire est ignoré. **F12** ouvre la déclaration.
4. Enregistrer les fichiers. Utiliser **F2** sur la fonction, saisir `multiply048` et examiner les modifications dans l’aperçu de renommage de VS Code. La déclaration, les deux appels et le nom du fichier de fonction doivent changer ensemble. Le commentaire reste intact.
5. Après application, enregistrer les changements et relancer `main047.m`. Le résultat attendu est 42. Utiliser **Annuler** dans VS Code pour revenir au nom initial.

## Périmètre

Le fournisseur de références recherche les appels explicites avec parenthèses et les poignées simples comme `@calibrate047`. Il vérifie la définition selon les [chemins du projet](projet-047.md). Une fonction locale du même nom ou une source prioritaire dans le dossier du script peut masquer celle du projet. Les chaînes de texte, les commentaires et les appels qualifiés comme `obj.calibrate047(x)` sont exclus. Les positions respectent les fins de ligne et les indices UTF-16 de VS Code.

Les appels d’une fonction locale au script ou d’une sous-fonction sont recherchés dans son fichier uniquement. Pour une fonction principale, le périmètre est le dossier racine de l’espace de travail contenant sa définition. Le parcours des fichiers fermés nécessite un projet local approuvé. Les répertoires de métadonnées Git, Mercurial et Subversion, node_modules, target, slprj et codegen sont ignorés, ainsi que les répertoires liés symboliquement. Les autres projets et les appelants externes restent hors analyse.

Les limites du parcours sont de 256 fichiers .m, 512 dossiers, 20 000 entrées, 1 Mio par fichier, 8 Mio cumulés et 1 000 emplacements. La liste des références peut être partielle. F2 refuse un renommage de projet si les limites sont atteintes avant la fin de l’analyse ou si une source du périmètre est illisible. Le nom proposé doit être un identifiant simple de 63 caractères au plus. Les noms réservés, les conflits détectés avec des fonctions ou des fichiers et les changements de casse seuls sont refusés.

Le renommage utilise une seule opération `WorkspaceEdit` confiée à VS Code. Pour une fonction principale dont le nom correspond au fichier .m, elle inclut le renommage du fichier sans écrasement. Une fonction locale ne déplace aucun fichier. Les documents modifiés du périmètre doivent être enregistrés. Les sources concernées sont vérifiées une dernière fois avant de retourner les modifications. Aucune écriture directe ni exécution des scripts pendant la recherche.

L’analyse reste lexicale. Certains cas ambigus d’indexation, de syntaxe commande, d’appel dynamique ou de classes provoquent un refus. Les chaînes construites à l’exécution, les classes, les packages, les fonctions privées, les espaces de noms imbriqués et les fichiers binaires ne sont pas couverts de manière générale. Examiner l’aperçu et relancer les tests du projet après l’opération.

[Tests automatisés](../extension/test/navigation.cjs) · Depuis le dossier `extension`, exécuter `node --test test/navigation.cjs`. Les cas de navigation emploient une doublure de l’API VS Code et vérifient les modifications proposées en mémoire.
