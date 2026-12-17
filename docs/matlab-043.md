# Réorganiser des mesures et des volumes dans MATLAB Free 0.43.0

## Exemple de capteur

Ouvrir [orientation.m](../examples/orientation.m) et exécuter le fichier. Les trois canaux du capteur sont branchés en ordre inverse et les huit échantillons de chaque canal ont subi un décalage circulaire de deux positions. La correction décale les lignes de −2 et inverse les colonnes. Le script affiche un écart de Frobenius nul, puis les dimensions 3 × 8 × 2 du tableau qui rassemble les deux acquisitions. Les deux graphiques comparent le premier canal brut et le premier canal corrigé.

Une permutation circulaire conserve tous les échantillons. Elle convient à un tampon circulaire. Un retard physique avec perte des premiers échantillons requiert un autre traitement.

## Signatures couvertes

| Appel | Résultat |
|---|---|
| `fliplr(A)` | Inverse les colonnes, sur chaque page. Un vecteur colonne reste inchangé. |
| `flipud(A)` | Inverse les lignes, sur chaque page. Un vecteur ligne reste inchangé. |
| `flip(A)`, `flip(A,dim)` | Inverse le premier axe de taille différente de 1 ou l’axe indiqué. |
| `circshift(A,K)` | Avec un scalaire, décale le premier axe de taille différente de 1. Avec un vecteur, applique chaque décalage à l’axe correspondant. |
| `circshift(A,k,dim)` | Décale l’axe choisi de k positions. Un entier positif déplace les éléments vers les indices croissants, avec retour au début. |
| `permute(A,ordre)` | L’axe i du résultat correspond à l’axe ordre(i) de A. Les dimensions supplémentaires de taille 1 permettent par exemple de transformer 3 × 4 en 3 × 1 × 4 avec `[1 3 2]`. |
| `ipermute(B,ordre)` | Restaure les dimensions et les valeurs de A pour `B = permute(A,ordre)`. |
| `rot90(A,k)` | La rotation par quarts de tour existe déjà sur les matrices et pages numériques. Cette version l’étend aux cellules et structures 2D. Par défaut, un quart de tour dans le sens antihoraire. |

Les axes sont numérotés à partir de 1. La dimension explicite doit être un entier positif. Un axe supplémentaire de taille 1 ne modifie pas les données lors d’une inversion ou d’un décalage. Le vecteur de permutation doit couvrir tous les axes et employer chaque indice une seule fois.

## Portée et limites

- Tableaux denses réels, complexes ou logiques dans les limites du moteur, jusqu’à 16 dimensions. Les dimensions terminales de taille 1 sont supprimées au-delà de la deuxième. Les valeurs complexes sont déplacées sans conjugaison.
- Cellules et tableaux de structures limités à des sorties 2D. Les déplacements d’axes produisant un volume de cellules ou de structures sont refusés.
- Les matrices creuses, chaînes et objets ne sont pas couverts par ces fonctions. Les formes distinctes des tableaux vides restent hors du modèle de données.
- Les inversions et décalages travaillent sur des groupes contigus dans l’ordre colonne. La copie à la première écriture protège les variables partagées. Une permutation non triviale construit le résultat en suivant les indices source, sans allouer un tableau d’indices de la taille des données.

## Vérification

Les [tests Rust](../core/tests/orientations.rs) couvrent notamment les axes de taille 1, les décalages signés, les cellules, les structures, les alias et les entrées invalides. Le [scénario de parité MATLAB](../test/parity/orientations.m) ajoute 22 sorties sur 320 valeurs. Le [contrôle NumPy](../test/parity/check_orientations.py) vérifie séparément les dimensions et les valeurs exactes de ces sorties après export MAT. Depuis la racine du dépôt avec les dépendances de développement installées, exécuter les commandes suivantes.

~~~sh
cargo test --locked --manifest-path core/Cargo.toml --test orientations
cargo build --locked --release --manifest-path core/Cargo.toml --bin mfv-core
python test/parity/check_orientations.py
~~~

Les signatures suivent les références publiques MathWorks pour [flip](https://www.mathworks.com/help/matlab/ref/flip.html), [fliplr](https://www.mathworks.com/help/matlab/ref/fliplr.html), [flipud](https://www.mathworks.com/help/matlab/ref/flipud.html), [circshift](https://www.mathworks.com/help/matlab/ref/circshift.html), [permute](https://www.mathworks.com/help/matlab/ref/permute.html), [ipermute](https://www.mathworks.com/help/matlab/ref/ipermute.html) et [rot90](https://www.mathworks.com/help/matlab/ref/rot90.html).
