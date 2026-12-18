# Tester un script MATLAB dans VS Code

Dans MATLAB Free 0.47.0, l’explorateur de tests de VS Code regroupe les scripts de vérification du projet. Chaque fichier forme un test. Le moteur Rust local exécute le fichier entier à la demande dans une session neuve, sans partager les variables de la session interactive ou du test précédent.

## Essai en une minute

1. Ouvrez un dossier local de confiance contenant [testSignal.m](../examples/tests/testSignal.m). Ouvrez le fichier pour activer MATLAB Free si nécessaire.
2. Ouvrez la vue **Tests** dans la barre d’activité. Utilisez **Actualiser les tests** après avoir ajouté, renommé ou retiré un script.
3. Lancez le test associé à `testSignal.m`. Le moteur vérifie une somme de 24 et une moyenne de 6. La sortie du test contient `Signal OK`.
4. Dans une copie, remplacez `24` par `25`, enregistrez puis relancez. La première assertion échoue avec le message `Unexpected sum`. Cliquez sur la ligne signalée pour la corriger.

## Écrire ses propres vérifications

Choisissez un nom de la forme `test*.m` ou `*Test.m`. Pour faciliter la détection, écrivez un appel direct à `assert` au niveau principal du script, avant tout `return` éventuel et avant les fonctions locales. La condition doit être un scalaire logique. Le script peut utiliser les mêmes [sources supplémentaires](../extension/package.json) que la commande d’exécution, selon le réglage `matlabFree.sourceFolders`. Enregistrez aussi vos dépendances pour rendre le résultat reproductible.

```matlab
x = [1 2 3 4];
assert(sum(x) == 10, 'Unexpected sum');
assert(abs(mean(x) - 2.5) < 1e-12);
```

La découverte lit le code sans l’exécuter. Elle ignore les commentaires et les chaînes de caractères. Le profil **Exécuter les scripts MATLAB** respecte les inclusions, exclusions et annulations du panneau Tests. Une erreur de script ou une assertion non satisfaite fait échouer le test. Un script modifié sans enregistrement, devenu inaccessible ou dépourvu de vérification reconnue est signalé en erreur avant le lancement. Un succès indique que le script s’est terminé sans erreur remontée par le moteur. Il ne garantit ni la couverture de toutes ses branches ni la parité avec MATLAB.

## Périmètre et limites

- Espace de travail local approuvé, fichiers ordinaires UTF-8. Les chemins symboliques de test sont écartés. Les répertoires de dépendances et de génération courants sont exclus de la recherche.
- Au plus 256 candidats par recherche, 256 Kio par fichier, 8 Mio cumulés. Une découverte partielle est signalée dans la barre d’état. La sortie texte est limitée aux 16 384 premiers caractères par test. Les figures ne sont pas affichées pendant les tests.
- Détection lexicale volontairement restrictive. Les assertions uniquement dans des branches conditionnelles ou des fonctions auxiliaires ne suffisent pas. Pas de prise en charge des classes `matlab.unittest`, des suites `functiontests`, de la couverture ni du débogage depuis le volet Tests. Le débogueur de scripts reste disponible séparément.
- Interface du contrôleur en français ou en anglais. Les messages des assertions et du moteur sont transmis dans leur langue d’origine.

## Contrôle reproductible

Dans `extension`, après compilation, lancez `node --test test/script-tests.cjs`. Le test emploie une doublure de l’API Tests de VS Code et le véritable worker du moteur. Pour contrôler un VSIX extrait, définissez `MFV_TEST_OUT` sur son dossier `extension/out`. Les vérifications couvrent la confiance, la découverte, une dépendance voisine, l’isolation des variables, un échec avec numéro de ligne, l’exclusion et les modifications non enregistrées.
