# Tester des fonctions MATLAB dans VS Code

La version 0.48.0 ajoute la découverte individuelle des cas déclarés par `functiontests(localfunctions)`. Les [scripts avec assert](tests-047.md) conservent leur fonctionnement. Dans le panneau Tests, chaque fonction reçoit sa propre ligne, une durée et un résultat. Le moteur Rust intégré assure les calculs sans installation externe.

## Essayer la suite de démonstration

1. Dans un dossier de confiance, ouvrir [testStructured048.m](../examples/tests/testStructured048.m). Conserver le nom du fichier et enregistrer les modifications.
2. Actualiser le panneau Tests. Les trois cas s’appellent `testCalibration`, `testTolerance` et `signalTest`.
3. Exécuter un seul cas ou les trois. Le premier vérifie le signal et sa somme, le second compare deux scalaires à une tolérance près et le troisième contrôle deux conditions logiques.
4. Dans une copie conservant le même nom, remplacer `24` par `25` à la ligne 9. Relancer la suite. Seul `testCalibration` doit échouer à cette ligne. Remettre ensuite `24`.

La détection n’exécute aucun fichier. Les vérifications sont traduites en mémoire en instructions du moteur. Les originaux restent inchangés. Chaque cas est exécuté à la demande dans une nouvelle session. Les arguments sont évalués une seule fois. La première vérification en échec arrête le cas en cours, y compris pour `verify...`. Les cas suivants restent indépendants. MATLAB peut poursuivre un même cas après une vérification non fatale.

## Périmètre

| Forme | Prise en charge |
|---|---|
| Fichier | Nom commençant ou finissant par test. La fonction principale porte le nom du fichier et affecte le résultat de `functiontests(localfunctions)` à sa sortie. |
| Fonctions locales | Nom commençant ou finissant par test, un argument servant de récepteur. Les fonctions doivent toutes utiliser `end` ou l’omettre systématiquement. |
| Corps | Affectations simples et appels de vérification directs. Une instruction tient sur une ligne physique. Plusieurs instructions séparées par un point-virgule sont admises. |
| Vérifications | Syntaxe `verifyEqual(tc,x,y)` ou `tc.verifyEqual(x,y)`. Les variantes `assert...` sont également reconnues. Message facultatif sous forme de texte littéral entre apostrophes. |
| Equal | Matrices 2D et scalaires réels finis non vides. Taille identique et même nature numérique ou logique. Tolérance absolue possible pour les nombres avec `'AbsTol',1e-12`. Le seuil doit être un littéral numérique fini et positif ou nul. |
| True, False | Scalaire logique. Une valeur numérique 1 ne remplace pas un booléen vrai. |
| Size | Comparaison des dimensions renvoyées par `size` avec le vecteur attendu. |
| GreaterThan, LessThan, GreaterThanOrEqual, LessThanOrEqual | Deux scalaires numériques réels finis. |

L’adaptateur couvre un sous-ensemble des [tests MATLAB par fonctions](https://www.mathworks.com/help/matlab/ref/functiontests.html). Les classes `matlab.unittest.TestCase`, la préparation et le nettoyage de suite ou de cas, les fonctions auxiliaires locales, les boucles et branches dans les cas, les vérifications personnalisées et les tolérances relatives restent hors périmètre. Une suite reconnue avec une préparation ou une déclaration incompatible est signalée en erreur. Une instruction incompatible ou une absence de vérification dans un cas empêche son exécution. Une classe de test n’est pas découverte.

Les contrôles de confiance, de chemins et de taille des scripts s’appliquent aussi aux suites. La découverte couvre au maximum 256 fichiers de 256 Kio chacun, 8 Mio au total, 128 fonctions et 1 024 instructions par suite et 1 024 entrées dans le panneau. Le fichier enregistré est relu à la demande avant l’exécution de ses cas. Actualiser après une modification de la liste des fonctions.

## Vérification

Depuis le dossier `extension`, après compilation, exécuter `node --test test/script-tests.cjs`. Les [tests automatisés](../extension/test/script-tests.cjs) utilisent le vrai moteur et une doublure de l’API Tests. Ils vérifient la sélection, l’isolation, les messages d’échec et leur emplacement d’origine, les cas exclus et les limites de découverte.

Dans une installation MATLAB de référence, depuis la racine du dépôt, contrôler séparément la démonstration avec les commandes suivantes.

```matlab
results = runtests(fullfile('examples','tests','testStructured048.m'));
assert(numel(results)==3 && all([results.Passed]));
```
