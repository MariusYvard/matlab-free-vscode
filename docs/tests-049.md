# Tester des classes et préparer chaque cas en 0.49.0

Dans un dossier local de confiance, ouvrir le panneau **Tests** de VS Code et actualiser la liste. Une méthode de test produit une entrée sélectionnable. La découverte lit les sources enregistrées et ne crée aucun objet MATLAB.

## Essayer les quatre cas

| Exemple | Cas | État partagé pendant un cas |
|---|---|---|
| [testCalibration049.m](../examples/tests/testCalibration049.m) | scalesSamples et averagesSamples | Les propriétés Gain et Samples sont préparées avant chaque méthode. Le nettoyage contrôle les dimensions puis vide Samples. |
| [testFixtures049.m](../examples/tests/testFixtures049.m) | testTotal et testCenter | La préparation initialise testCase.TestData.Values. Le nettoyage vérifie les dimensions puis vide le champ. |

1. Enregistrer ces deux fichiers sous leur nom d’origine dans un dossier de confiance. Actualiser le panneau.
2. Exécuter un seul cas puis les quatre. Chaque cas est indépendant et dispose d’une session Rust neuve.
3. Dans une copie de la classe, remplacer la valeur attendue 42 par 41. Seul scalesSamples doit échouer. Un clic sur le diagnostic permet de revenir à la vérification.
4. Remplacer aussi la taille attendue dans finish par `[1 4]`. Les deux cas doivent échouer. La première méthode conserve les deux motifs, avec la vérification initiale puis l’échec du nettoyage. Rétablir les valeurs de départ.

## Ce que l’adaptateur prend en charge

- Une classe dont le nom correspond au fichier et qui hérite directement de `matlab.unittest.TestCase`. Chaque bloc `methods (Test)` contient des méthodes sans sortie avec un argument qui représente le cas. La méthode peut porter un nom quelconque. Les propriétés ordinaires sont déclarées par nom, sans valeur initiale, type ou attribut. Il faut affecter chaque propriété avant de la lire.
- Une méthode de préparation `TestMethodSetup` et une de nettoyage `TestMethodTeardown` au plus par classe. Seules les références directes aux propriétés déclarées sont traduites.
- Les [suites par fonctions](tests-048.md) acceptent désormais une fonction `setup` et une fonction `teardown` par fichier, appelées pour chaque cas. L’état partagé passe par des champs directs de `testCase.TestData`.
- Les affectations simples et les [huit familles de contrôles](tests-048.md#périmètre) sont traduites en instructions Rust en mémoire. Au moins une vérification prise en charge est requise dans le corps du cas. Les variables locales ne traversent pas les étapes. Les champs et propriétés sont conservés dans des variables internes réservées.
- La première vérification en échec interrompt l’étape, y compris pour `verify...`. Une préparation en échec empêche l’exécution du corps. Le nettoyage est tenté même après une erreur de préparation ou de test. Il voit les affectations précédemment réussies. Une erreur de nettoyage fait échouer le cas. En cas d’annulation, la session est supprimée et aucune nouvelle étape n’est lancée.

## Limites

Ce fonctionnement concerne le panneau Tests. Il ne rend pas les objets du framework de tests disponibles dans les scripts. Les fichiers admissibles commencent ou finissent par test. Les [bornes de découverte](tests-048.md) restent applicables, avec au plus 128 méthodes ou fonctions locales, préparation et nettoyage compris, et 128 propriétés ou champs dans la suite.

Les préparations et nettoyages partagés par toute la suite, les classes de base personnalisées, constructeurs, paramètres de tests, méthodes auxiliaires, `addTeardown`, conditions, boucles et instructions sur plusieurs lignes sont hors périmètre. Une structure non reconnue dans une suite identifiée produit une erreur. Les opérations incompatibles dans un cas sont signalées avant exécution. MATLAB peut poursuivre un même cas après une vérification non fatale.

## Reproduire les contrôles

Depuis le dossier extension compilé, lancer `node --test test/script-tests.cjs`. Les [tests du contrôleur](../extension/test/script-tests.cjs) utilisent le moteur compilé et une doublure de l’API VS Code. Dans MATLAB de référence, lancer depuis la racine du dépôt les commandes suivantes.

```matlab
a = runtests(fullfile('examples','tests','testCalibration049.m'));
b = runtests(fullfile('examples','tests','testFixtures049.m'));
assert(numel(a)==2 && all([a.Passed]));
assert(numel(b)==2 && all([b.Passed]));
```

Conventions de référence MathWorks pour les [classes de tests](https://www.mathworks.com/help/matlab/matlab_prog/class-based-unit-tests.html) et les [suites par fonctions](https://www.mathworks.com/help/matlab/matlab_prog/write-function-based-unit-tests.html).
