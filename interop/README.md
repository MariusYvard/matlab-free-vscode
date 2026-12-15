# Exécuter un P-code ou un MEX dans MATLAB

Le VSIX autonome n’appelle jamais MATLAB. Le relais `mfv_call.m` se lance séparément dans une installation MATLAB compatible avec la version du fichier et, pour les MEX, avec son système, son architecture et ses bibliothèques. Il appelle une fonction avec 1 à 16 sorties. Les scripts et les applications sont exclus.

Utilisez uniquement des entrées MAT et des fonctions de confiance. Un MEX s’exécute en code natif avec les droits de votre compte. Le relais n’est pas un bac à sable.

1. Dans MATLAB Free, exécutez `args = {3,4};` dans un espace vide. Enregistrez les variables dans `inputs.mat`.
2. Placez le fichier de confiance, par exemple `distance.p`, et `inputs.mat` dans un dossier de travail. Depuis MATLAB dans ce dossier, ajoutez le chemin du répertoire `interop` du dépôt, puis appelez le relais.

```matlab
addpath('C:/chemin/vers/matlab-free-vscode/interop')
mfv_call(fullfile(pwd,'distance.p'), 'inputs.mat', 'outputs.mat', 1)
```

Pour une fonction MEX, remplacez le premier argument par `fullfile(pwd, ['distance.' mexext])`. Le relais vérifie le fichier résolu par MATLAB avant l’appel et refuse de remplacer un fichier de sortie existant. En présence de plusieurs variantes du même nom, isolez la fonction souhaitée.

3. Ouvrez `outputs.mat` dans VS Code pour consulter `out1`, `out2`, etc. Seuls les tableaux numériques pleins, logiques et de caractères sont exportés. Les limites du lecteur MAT s’appliquent.

Ce relais expérimental reste à valider avec MATLAB et des fichiers natifs de confiance. L’activation d’une toolbox ne déclenche jamais cette procédure.

### Essai reproductible dans une installation MATLAB

Après avoir ajouté le chemin absolu du dossier `interop` dans MATLAB, exécutez `check_mfv_call(false)` pour créer une fonction de test et sa version P-code dans un nouveau dossier temporaire. Avec un compilateur MEX configuré, `check_mfv_call(true)` ajoute un test de la passerelle `hypot2.c` avec deux doubles scalaires et une sortie. Le résultat attendu est 5 dans les deux cas. Le dossier temporaire indiqué en fin de test conserve les fichiers produits. Ces tests sont fournis sans résultat d’exécution MATLAB.
