# Interpolation, produits creux et navigation en 0.60

## Rééchantillonner une ou plusieurs séries

Le [script de démonstration](../examples/interpolation060.m) rééchantillonne deux séries de six mesures sur une grille de 89 points. Voici le cas minimal à saisir dans un fichier MATLAB.

```matlab
x = [-2 -0.25 1 1.2 3 7];
y = [2 -1 -1 4 0 1];
q = [-3 -0.5 0 1.1 2 8];
disp(interp1(x,y,q,'pchip'))
disp(interp1(x,y,q,'spline',-42))
```

Le premier appel conserve le palier à −1 entre −0,25 et 1. Le second renvoie −42 aux deux extrémités de la requête, situées hors de la grille. Sans dernier argument, les règles dépendent de la méthode, conformément à la [documentation MATLAB de interp1](https://www.mathworks.com/help/matlab/ref/double.interp1.html).

| Méthode | Entre deux échantillons | Hors grille par défaut |
|---|---|---|
| `linear` ou méthode omise | Segment de droite | `NaN` |
| `nearest` | Voisin le plus proche, à droite en cas d’égalité | `NaN` |
| `previous`, `next` | Échantillon précédent ou suivant | `NaN` |
| `pchip` | Cubique d’Hermite préservant la monotonie locale | Prolongement du polynôme de bord |
| `makima` | Cubique d’Hermite avec pondération d’Akima modifiée | Prolongement du polynôme de bord |
| `spline` | Spline cubique avec conditions *not-a-knot* | Prolongement du polynôme de bord |

Un scalaire réel impose la valeur de remplacement. L’option `'extrap'` prolonge la méthode. La forme courte `interp1(y,q)` utilise les indices à partir de 1. Les abscisses explicites sont réelles, finies, distinctes et d’étendue finie. Le [moteur Rust](../core/src/signal/interpolation.rs) trie si nécessaire les abscisses et applique la même permutation aux séries. Il réutilise la recherche d’intervalles pour toutes les colonnes. Une requête croissante suffisamment dense prend un seul parcours de grille. Les autres requêtes utilisent une recherche binaire.

Les vecteurs conservent la forme de la requête. Avec plusieurs séries, la première dimension porte les échantillons. Une requête vectorielle de longueur `m` sur deux séries donne un tableau `m × 2`. Une requête matricielle conserve ses dimensions devant celles des séries. Les parties réelle et imaginaire sont interpolées séparément. La spline résout un système tridiagonal de pentes en temps linéaire par série. Elle utilise une droite pour deux points et une parabole pour trois.

**Limites.** Le périmètre couvre les tableaux numériques denses de 1 à 1 000 000 d’éléments et au plus 16 dimensions au résultat. Il faut au moins deux échantillons, quatre pour `pchip`. Les méthodes cubiques exigent des échantillons et des pentes finis. Les dates, les durées, les entrées vides, les objets polynomiaux `pp`, `cubic` et `v5cubic` restent hors périmètre. Une extrapolation très éloignée ou des intervalles d’échelles extrêmes peuvent amplifier les erreurs d’arrondi ou dépasser la capacité du double.

## Multiplier une matrice creuse MAT v7.3

1. Dans un dossier de confiance, lancer **MATLAB: Explorer un fichier MAT par pages** et choisir [data057.mat](../test/fixtures/data057.mat).
2. Sous `Z057`, déplier **Multiplier par un vecteur**. Saisir `[1+i; 2; 3; 4; 5; 6; 7]` et cliquer sur **Aperçu du produit creux**.
3. Le résultat a dix lignes et quatre valeurs non nulles. Les lignes 1, 2, 3 et 10 contiennent respectivement `8`, `15-15i`, `-4` et `49-49i`. Les numéros commencent à 1. L’aperçu affiche au plus huit valeurs non nulles.
4. **Exporter le produit creux (.mat v7.3)** écrit une colonne creuse dans un nouveau fichier. **Importer le résultat dense** transfère uniquement la colonne résultat vers une variable libre de la session lorsque sa hauteur est comprise entre 1 et 8 192.

Le champ accepte les nombres décimaux, les exposants et les complexes écrits sans espace interne avec `i` ou `j`. Les séparateurs sont l’espace, la virgule et le point-virgule. Utiliser `ones` pour remplir le vecteur de 1 et `[]` si la matrice a zéro colonne. La saisie est limitée à 1 048 576 caractères. Aucune expression MATLAB n’est exécutée à partir de ce champ.

Le [produit TypeScript](../extension/src/MatSparseProduct.ts) lit les colonnes CSC validées de la variable entière, indépendamment de la page visible. Il accepte les matrices réelles, complexes et logiques. Deux sommes compensées accumulent les contributions complexes par ligne touchée. Les annulations exactes disparaissent avant l’export en double précision. Un vecteur sans partie imaginaire non nulle est exporté réel. Le calcul refuse les coefficients et résultats non finis.

Avec `n` colonnes, `k` coefficients stockés et `r` lignes touchées, le calcul et le tri coûtent `O(n + k + r log r)`. La mémoire ne dépend pas de la hauteur de la matrice. Les [plafonds de lecture](donnees-058.md) restent de 65 535 colonnes, 65 536 coefficients et 2 Mio lus. Le fichier source est contrôlé à nouveau à chaque opération. Une destination existante est refusée.

## Parcourir des classes réparties sur deux dossiers

Ouvrir [project060.code-workspace](../examples/project060/project060.code-workspace) et [main060.m](../examples/project060/main060.m). Les chemins relatifs `models` et `shared` figurent dans `matlabFree.sourceFolders`. Après `import lab060.*`, F12 suit les cibles ci-dessous.

| Expression | Fichier de définition |
|---|---|
| `Gauge060(6)` | [Constructeur dans models](../examples/project060/models/+lab060/@Gauge060/Gauge060.m) |
| `gauge.Reading` | [Accesseur hérité dans shared](../examples/project060/shared/+sensors060/@Sensor060/Sensor060.m) |
| `gauge.scale(7)` | [Méthode d’instance externe](../examples/project060/shared/+sensors060/@Sensor060/scale.m) |
| `Gauge060.zeroShift(sample,1)` | [Méthode statique externe](../examples/project060/shared/+sensors060/@Sensor060/zeroShift.m) |

La complétion après `gauge.` propose `Reading` et `scale`. Le membre protégé `Raw` est masqué. En cas d’homonymie entre deux imports génériques, un import explicite peut lever l’ambiguïté. La navigation analyse au plus 16 dossiers `@classe` par inventaire générique et abandonne cet inventaire en cas de dépassement. Les [limites d’inférence](donnees-059.md) restent applicables. L’inventaire d’exécution des imports génériques reste limité aux fichiers de fonctions.

## Reproduire les contrôles

Depuis la racine du dépôt, après installation des dépendances et compilation du CLI et de l’extension, lancer les commandes suivantes. Le contrôle SciPy s’appuie sur le CLI de release ou le chemin donné par `MFV_CLI`.

```sh
cargo test --locked --manifest-path core/Cargo.toml --test interp060
python test/parity/interp060.py --scipy
cd extension
node --test test/navigation.cjs test/data048.cjs test/hdf049.cjs test/mat049.cjs
```

Le 22 décembre 2026 sous Windows, les [cinq tests Rust](../core/tests/interp060.rs) ont réussi. Avec le CLI de débogage et SciPy 1.18.1, [13 tableaux et 1 173 valeurs](../test/parity/interp060.py) concordent, avec un écart absolu maximal de 5,69 × 10⁻¹⁴ après arrondi supérieur. Les [tests du produit](../extension/test/data060.cjs) couvrent notamment 48 systèmes et un aller-retour sur une colonne de 4 294 967 303 lignes contenant une seule valeur non nulle. Les neuf [fichiers tiers facultatifs](donnees-059.md) ont été présentés aux fournisseurs de navigation dans deux dossiers sources distincts avec une doublure VS Code.

Pour la comparaison indépendante dans MATLAB, exécuter `sparse059` puis `interp060` depuis `test/parity`. Le [générateur de matrices](../test/parity/sparse060.m) écrit `products060.mat`, complète `sparse059.json` et exécute le projet de classes. La [référence d’interpolation](../test/parity/interp060.m) enregistre `interp060.mat`. Revenir à la racine pour lancer les contrôles suivants.

```sh
node extension/test/data059.cjs test/parity
python test/parity/interp060.py
```

Les dix produits utilisent des nombres représentables exactement et comparent les deux plans sans tolérance. Pour `interp1`, les formes doivent coïncider et les écarts rester sous `2e-12 + 2e-11 × abs(référence)`. Les résultats locaux SciPy et les tests Node ne suffisent pas à établir le verdict MATLAB.
