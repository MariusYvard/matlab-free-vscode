# Tables d’étalonnage à une et deux dimensions

Ouvrir [etalonnage.mdl](../examples/etalonnage.mdl) dans l’éditeur de blocs.
Régler la durée sur 5 s et le pas sur 0,125 s, puis cliquer sur **Simuler**.
La rampe va de −1 à 4. La première courbe plafonne à 4 dès la quatrième seconde. La seconde continue à monter jusqu’à 6,5.

| Temps (s) | Entrée de la rampe | Table 1D | Table 2D |
|---:|---:|---:|---:|
| 0 | −1 | 0 | −1 |
| 1 | 0 | 0 | 0,5 |
| 2 | 1 | 2 | 2 |
| 3 | 2 | 3 | 3,5 |
| 4 | 3 | 4 | 5 |
| 5 | 4 | 4 | 6,5 |

## Modifier la calibration

La bibliothèque **Calcul** propose deux blocs. Les axes doivent être strictement croissants. Les nombres décimaux dans les matrices s’écrivent avec un point.

- **Table 1D** associe un vecteur de valeurs à un axe de même longueur. Ici, les nœuds `[0 1 3]` correspondent aux valeurs `[0 2 4]`.
- **Table 2D** utilise le premier signal pour les lignes et le deuxième pour les colonnes. Avec les axes `[0 1 3]` et `[0 2]`, la matrice `[0 2; 1 5; 3 11]` représente la fonction `x + y + xy`. Dans le modèle, la constante fixe `y` à 0,5.

Le moteur Rust recherche par dichotomie les deux nœuds entourant chaque entrée. Il interpole en premier sur les lignes et ensuite sur les colonnes. **Linear point-slope** utilise une pente et **Linear Lagrange** pondère les deux valeurs voisines. Aux nœuds, le moteur reprend la valeur stockée.

Hors de la plage de chaque axe, **Clip** maintient la valeur de bord et **Linear** prolonge le dernier segment. La palette privilégie **Clip**. Pour une interpolation linéaire importée sans `ExtrapMethod`, le moteur et la copie modifiable choisissent **Linear**. Pour comparer, passer la table 2D de **Linear** à **Clip** puis relancer la simulation. À 5 s sa sortie vaut alors 5.

## Comparer deux lois par paliers

Ouvrir [paliers.mdl](../examples/paliers.mdl) avec une durée de 5 s et un pas de 0,25 s. Les deux tables reçoivent la même rampe. Les méthodes suivent les [règles de sélection des points décrites par MathWorks](https://www.mathworks.com/help/simulink/ug/methods-for-estimating-missing-points.html).

- **Flat** choisit le dernier nœud atteint sur chaque axe. La table 1D renvoie 0 avant 2 s, 2 de 2 s à moins de 4 s, puis 4.
- **Nearest** choisit le nœud le plus proche sur chaque axe et le plus grand indice en cas d’égalité. La deuxième entrée de la table 2D vaut 0,5, à mi-distance de 0 et 1. La deuxième colonne est donc retenue. La sortie passe de 1 à 3 à 1,75 s, puis à 5 à 3,25 s.

Les deux modes utilisent **Clip**. La sélection dans l’éditeur active automatiquement cette option. Un fichier importé qui demande explicitement une extrapolation linéaire avec ces modes est refusé pour la simulation et la copie. Si le paramètre est absent, les valeurs de bord sont conservées.

### Définir un axe régulier

La propriété **Définition des axes** accepte **Explicit values** pour les listes de points et **Even spacing** pour les axes de pas constant. Changer de mode dans l’inspecteur réinitialise les champs des axes et conserve les valeurs de table. Utiliser **Annuler** pour retrouver la définition précédente.

En mode régulier, renseigner l’origine et le pas strictement positif de chaque axe. La taille de la table détermine le nombre de points. Par exemple, la table de trois lignes et deux colonnes du modèle utilise l’origine 0 sur les deux axes. Les pas de 1,5 et 1 donnent les axes `[0 1.5 3]` et `[0 1]`. Le moteur construit ces vecteurs au chargement du modèle. En l’absence d’un premier point ou d’un pas, la valeur utilisée pour le champ manquant est 1. Les quatre méthodes d’interpolation acceptent les axes réguliers.

## Compatibilité et contrôles

Le sous-ensemble implémenté utilise les paramètres publics des blocs [1-D Lookup Table](https://www.mathworks.com/help/simulink/slref/1dlookuptable.html) et [2-D Lookup Table](https://www.mathworks.com/help/simulink/slref/2dlookuptable.html). La lecture MDL et SLX attend un bloc `Lookup_n-D` avec `NumberOfTableDimensions` explicite et `Table`. Les axes explicites utilisent `BreakpointsForDimension1` et, en 2D, `BreakpointsForDimension2`. Lorsque `BreakpointsSpecification` vaut `Even spacing`, les paramètres de chaque axe portent les suffixes `FirstPoint` et `Spacing`. Chaque entrée et la sortie sont des scalaires réels. La simulation utilise le pas hérité ou continu.

Les vecteurs acceptent les valeurs numériques explicites et les plages entières simples comme `[0:2:10]`. Compter de 2 à 256 points par axe, dans la limite de 1 024 caractères par champ de l’éditeur, de 1 024 octets par ligne numérique et de 8 192 octets par matrice dans le moteur. En lecture seule, les axes et la table peuvent aussi désigner des variables matricielles de la session, limitées à 16 lignes et 16 colonnes. La copie éditable demande des valeurs littérales.

Les axes fournis par des ports, les objets de calibration, les types à virgule fixe, les splines et les dimensions supérieures restent hors couverture. Le code rejette notamment les axes dupliqués, les dimensions incohérentes et les méthodes d’interpolation inconnues. L’export SLX est expérimental. Les contrôles internes ne prouvent ni l’ouverture dans Simulink ni une équivalence avec l’ensemble de ses options.

- Dans `core/`, lancer `cargo test --locked --test lookup` pour les cas analytiques, les variables de session, les entrées invalides et le retour depuis SLX.
- Dans `extension/` après compilation, lancer `node --test --test-name-pattern="scalar lookup" test/core.test.cjs` pour vérifier l’édition, la copie et les deux courbes de 41 échantillons.
- Lancer `node --test --test-name-pattern="stepped lookup" test/core.test.cjs` pour vérifier les deux courbes de 21 échantillons par paliers sur le MDL, le SLX exporté et sa copie modifiable.
