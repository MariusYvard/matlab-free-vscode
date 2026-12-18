# Ouvrir un script existant dans MATLAB Free 0.46.0

Dans un dossier de confiance, exécuter [scripts046.m](../examples/scripts046.m) en entier. Dans une session neuve, la sortie attendue est `1 3 7 5 3` avec une courbe de cinq points. Exécuter ensuite `sensorGain = 3;` en sélection et relancer le fichier. Le script détecte le réglage existant et produit `2 5 11 8 5`.

## Préambule et arrêt

| Forme | Effet dans le moteur Rust |
|---|---|
| `%{` et `%}` sur des lignes distinctes | Ignore le texte désactivé, même imbriqué, en conservant les numéros de ligne. Seuls les espaces et les tabulations peuvent entourer un marqueur. |
| `clearvars`, `clearvars a b`, `clearvars -except a b` | Efface les variables du contexte courant, celles désignées ou toutes sauf les noms indiqués. La forme `clearvars a b -except b` conserve `b`. Une fonction agit sur ses variables locales. |
| `clearvars('a','b')` | Accepte les noms littéraux et `'-except'`. Les jokers, les expressions régulières et les variables globales sont hors périmètre. |
| `exist('gain','var')` | Renvoie 1 si la variable est présente dans le contexte courant, sinon 0. Aucun accès aux fichiers ni recherche de fonctions installées. |
| `clc`, `close all` | Effacent respectivement le texte et les graphiques produits dans la requête en cours. Les sorties et vues déjà publiées dans VS Code restent ouvertes. |
| `return` | Interrompt un script, y compris depuis une boucle ou une condition. Dans une fonction, rend la main à l’appelant. |

Attention aux anciens préambules. `clearvars` sans nom supprime les variables de la session lorsque le script réussit. Pour essayer un script inconnu, lire son code avant toute exécution et privilégier une session séparée. Une erreur de calcul annule les affectations et les suppressions de la requête.

## Appels de fonctions

Les fonctions locales et les fonctions de projet peuvent recevoir un dernier paramètre `varargin`. Le moteur regroupe les arguments supplémentaires dans un tableau de cellules. Utiliser `isempty(varargin)`, `numel(varargin)`, `varargin{1}` ou transmettre les valeurs à une autre fonction par `f(x, varargin{:})`. Une liste `C{:}` directement passée comme argument se déroule dans l’ordre des colonnes. La limite reste de 64 arguments après expansion.

Les signatures nommées et anonymes acceptent des entrées ignorées telles que `@(~,x) x.^2`. Une entrée ignorée compte dans le nombre d’arguments. Les gardes `narginchk(min,max)` et `nargoutchk(min,max)` contrôlent les appels dans les fonctions nommées. La borne supérieure peut être `inf`.

Ce profil vise les appels avec sorties explicites et les fonctions déclarées sans sortie. Lorsqu’une fonction déclare des sorties, un appel isolé traité comme expression demande encore la première sortie implicite au moteur. Les listes de sorties variables `varargout`, les blocs `arguments`, les listes de cellules générales dans les expressions et les fonctions imbriquées restent hors périmètre.

## Vérification

- [Tests du moteur](../core/tests/scripts046.rs) avec noms protégés, arrêt anticipé, fichiers séparés, erreurs sans modification de la session et conservation des réglages.
- [Cas de comparaison numérique](../test/parity/scripts046.m) sur six sorties et 22 valeurs. Inclure la comparaison MATLAB dans la validation de la version.
- Sémantique de référence chez MathWorks pour [clearvars](https://www.mathworks.com/help/matlab/ref/clearvars.html), [exist](https://www.mathworks.com/help/matlab/ref/exist.html), [return](https://www.mathworks.com/help/matlab/ref/return.html), [varargin](https://www.mathworks.com/help/matlab/ref/varargin.html), [narginchk](https://www.mathworks.com/help/matlab/ref/narginchk.html) et [nargoutchk](https://www.mathworks.com/help/matlab/ref/nargoutchk.html).
