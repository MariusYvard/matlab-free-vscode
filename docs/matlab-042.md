# Résolution de systèmes denses dans MATLAB Free 0.42.0

Ouvrez [resolution.m](../examples/resolution.m) et exécutez le fichier. Les quatre mesures donnent une matrice de rang 2. La droite ajustée a une ordonnée à l’origine et une pente de 2,1. Le script affiche ces deux coefficients multipliés par dix et arrondis, puis trace les écarts entre les mesures et la droite. Dans le second exemple, deux contraintes portent sur trois actionneurs. Les efforts de norme minimale sont 0, 1 et 1. Le script affiche les valeurs absolues après multiplication par trois et arrondi.

## Choisir une fonction

| Appel | Comportement couvert |
|---|---|
| `X = linsolve(A,B)` | Système carré inversible ou système surdéterminé dont les colonnes sont indépendantes. Chaque colonne de B définit un second membre. |
| `[X,r] = linsolve(A,B)` | Pour une matrice ayant plus de lignes que de colonnes et de rang colonne plein, r donne ce rang. La sortie de conditionnement réciproque pour une matrice carrée reste indisponible. |
| `X = linsolve(A,B,opts)` | Champs booléens `LT` pour une matrice triangulaire inférieure, `UT` pour une supérieure et `TRANSA` pour résoudre avec la transposée conjuguée. MATLAB Free contrôle la structure déclarée avant la résolution. |
| `X = lsqminnorm(A,B)` | Minimise la norme de chaque résidu, puis la norme de la solution correspondante. Accepte les systèmes sous-déterminés et de rang déficient. |
| `X = lsqminnorm(A,B,tol)` | Applique un seuil de rang absolu réel, fini et non négatif. |
| `tril(A,k)`, `triu(A,k)` | Conserve la partie sous la diagonale k ou au-dessus, diagonale incluse. Le décalage entier est facultatif. Pour k égal à 0, il s’agit de la diagonale principale. |
| `istril(A)`, `istriu(A)` | Vérifie que tous les coefficients hors de la partie triangulaire considérée sont exactement nuls. |

Pour résoudre un système triangulaire complexe avec plusieurs seconds membres, on peut écrire ce script.

~~~matlab
A = [1+2i 0; 3 4];
B = [1 2; 3 4];
opts = struct('LT', true, 'TRANSA', true);
X = linsolve(A, B, opts);
disp(norm(A' * X - B, 'fro'))
~~~

## Méthodes et limites

Le [module Rust](../core/src/linalg/systems.rs) réutilise la dépendance nalgebra du moteur. Il met à l’échelle la matrice et les seconds membres ensemble, puis effectue une substitution triangulaire ou une factorisation LU pour les systèmes carrés traités par `linsolve`. Pour les moindres carrés, il applique une factorisation QR avec permutation de colonnes. Si le rang numérique est inférieur au nombre de colonnes, une deuxième factorisation QR sur la transposée conjuguée des lignes retenues de R permet de travailler dans l’espace orthogonal au noyau. La même factorisation sert à toutes les colonnes de B dans un appel.

Le rang retenu s’arrête au premier pivot de module inférieur ou égal au seuil. Sans seuil explicite, le moteur utilise `max(m,n) × eps × abs(R(1,1))` sur la matrice mise à l’échelle. Le pivotage et le seuil peuvent donner un rang différent de MATLAB près d’une singularité. Les options de régularisation et d’avertissement de `lsqminnorm` restent hors couverture. Le moteur renvoie une erreur pour un système singulier traité par `linsolve`, pour un champ d’option inconnu ou pour deux indications triangulaires contradictoires.

Les deux solveurs acceptent des matrices denses finies à coefficients réels ou complexes, de dimensions au plus 512 × 512 pour A. Le produit du nombre de lignes, du nombre de colonnes de A et du nombre de seconds membres est plafonné à 50 millions. La sortie respecte la limite d’un million d’éléments. Les tableaux vides, les matrices creuses et les entrées de plus de deux dimensions ne sont pas pris en charge par ces nouvelles fonctions. Les opérateurs de division matricielle existants restent inchangés.

## Vérification

Les [tests Rust](../core/tests/systems.rs) vérifient les résidus, l’orthogonalité au noyau, les entrées invalides et la démonstration. Le [scénario de parité](../test/parity/systems.m) ajoute 17 sorties et 98 valeurs. Il inclut des coefficients complexes, un changement de rang par la tolérance et plusieurs seconds membres. Le [contrôle indépendant](../test/parity/check_systems.py) utilise SciPy et NumPy sur les résultats MAT du CLI. Les commandes suivantes s’exécutent à la racine du dépôt avec le CLI de développement compilé et les bibliothèques de test disponibles.

~~~sh
cargo test --manifest-path core/Cargo.toml --test systems
python test/parity/check_systems.py
~~~

Les signatures de référence sont décrites par MathWorks pour [linsolve](https://www.mathworks.com/help/matlab/ref/linsolve.html), [lsqminnorm](https://www.mathworks.com/help/matlab/ref/lsqminnorm.html), [triu](https://www.mathworks.com/help/matlab/ref/triu.html) et [istril](https://www.mathworks.com/help/matlab/ref/istril.html).
