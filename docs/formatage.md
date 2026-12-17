# Mettre en forme un fichier MATLAB

Ouvrir [formatage.m](../examples/formatage.m) puis vérifier que la barre d’état de VS Code affiche **MATLAB**. La commande **Mettre en forme le document** se trouve dans le menu contextuel. Sur Windows, utiliser **Maj+Alt+F**. Sur Mac, utiliser **Maj+Option+F**. Si plusieurs formateurs sont installés, choisir **Mettre en forme le document avec… → MATLAB Free**. Le résultat attendu du script reste 30.

Pour ne modifier que quelques lignes, sélectionner le passage puis utiliser **Mettre en forme la sélection**. Les lignes touchées sont réalignées en tenant compte des blocs précédents. Une sélection qui s’arrête en colonne zéro exclut la dernière ligne. **Annuler** restaure le texte initial.

## À l’enregistrement

L’extension ne change pas les réglages globaux. Pour activer cette fonction uniquement sur les fichiers MATLAB, fusionner les options suivantes dans la section `[matlab]` des paramètres JSON de VS Code. Utiliser un seul bloc par langage.

```json
{
    "[matlab]": {
        "editor.defaultFormatter": "MariusYvard.matlab-free-vscode",
        "editor.formatOnSave": true,
        "editor.insertSpaces": true,
        "editor.tabSize": 4
    }
}
```

Désactiver `editor.detectIndentation` dans cette section si l’indentation détectée sur le fichier doit céder la priorité aux paramètres choisis. Tester sur une copie avant d’activer l’enregistrement automatique sur un projet existant.

## Contrat et limites

Le [formateur TypeScript](../extension/src/MatlabFormat.ts) parcourt les lignes sans démarrer le moteur de calcul. Il utilise les [fournisseurs de mise en forme de VS Code](https://code.visualstudio.com/api/language-extensions/programmatic-language-features). Chaque modification porte sur une ligne existante. Les sauts de ligne et la présence du retour final sont conservés par le fournisseur. Les réglages de sauvegarde de l’éditeur peuvent agir séparément.

- Indentation des fonctions, classes, sections de classe, blocs arguments, boucles, conditions, switch et try/catch. Les continuations et constructions multilignes ont un niveau de retrait supplémentaire.
- Espaces autour des opérations usuelles, après les séparateurs et avant les commentaires. Les chaînes, le texte des commentaires, les signes unaires, les transpositions et les exposants numériques reçoivent un traitement distinct.
- Les espaces entre éléments dans les matrices et cellules peuvent modifier le calcul. Par exemple, `[x -y]` et `[x - y]` restent distincts. Les [appels en syntaxe commande](https://www.mathworks.com/help/matlab/matlab_prog/command-vs-function-syntax.html) détectés conservent leurs arguments.
- Aucun repli automatique des longues lignes, réordonnancement de code ou alignement vertical de colonnes. Les régions entre marqueurs de commentaires de bloc restent intactes. Les syntaxes ambiguës, les commandes personnalisées, les fichiers incomplets et les imbrications inhabituelles nécessitent une relecture. Au-delà de 256 niveaux le formateur renvoie zéro modification.
- Le formateur cible le langage MATLAB. Il ne réécrit pas les cellules d’un Live Script, les fichiers Simscape ou les binaires.

Les [tests de formatage](../extension/test/format.cjs) contrôlent le deuxième passage, les sélections et l’exécution d’un script avant et après modification. Le [test dans VS Code](../extension/test/open-files.cjs) utilise des fichiers temporaires et réserve l’essai de sauvegarde à un profil isolé. Pour reproduire la comparaison numérique, créer un dossier neuf avec `node test/parity/format-replay.cjs dossier`, puis définir `MFV_FORMATTED_SCRIPTS` sur ce chemin absolu lors de l’appel à `test/parity/compare.py` avec les références MATLAB.
