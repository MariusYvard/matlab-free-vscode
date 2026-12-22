# Matrices creuses et dossiers de classes en 0.59

## Calculer sans créer de matrice dense

Dans un dossier de confiance, lancer **MATLAB: Explorer un fichier MAT par pages** et ouvrir [data057.mat](../test/fixtures/data057.mat). Sur `Z057`, cliquer sur **Calculer sur la matrice creuse**. Les quatre coefficients non nuls ont pour somme `14-14i`, pour norme de Frobenius `√188` et pour norme 1 `7√2`.

Le calcul porte sur la variable entière, indépendamment de la page affichée. Les [réductions](../extension/src/MatSparseStats.ts) parcourent directement les colonnes CSC validées. Elles comptent les coefficients effectivement non nuls, compensent les additions finies des deux plans, calculent la norme de Frobenius par mise à l’échelle et prennent le maximum des sommes de modules par colonne pour la norme 1. Les zéros implicites ne sont jamais matérialisés. La complexité est proportionnelle au nombre de colonnes et de coefficients stockés. Le poste ne crée aucune variable de session.

Ce calcul est local au navigateur de fichiers MAT en TypeScript. Le bouton d’import en double précision reste dense et ne donne pas au moteur Rust un type creux général. Les [plafonds de la 0.58](donnees-058.md) restent applicables, notamment 65 535 colonnes, 65 536 coefficients et 2 Mio de lectures. La compensation ne prévient pas un dépassement de capacité de la somme intermédiaire.

## Vérifier les exports MAT v7.3

Les [huit copies de contrôle](../test/fixtures/sparse059) sont produites par l’écrivain de l’extension. Leurs sources sont les fichiers synthétiques [data057.mat](../test/fixtures/data057.mat), [arrays057.mat](../test/fixtures/arrays057.mat) et [empty059.mat](../test/fixtures/empty059.mat).

| Variables | Forme | Particularité |
|---|---|---|
| S057, gzip057 | 10 × 7 | Doubles réels, source contiguë ou gzip |
| Z057 | 10 × 7 | Doubles complexes, deux plans |
| L057 | 10 × 7 | Logiques |
| zero | 1 000 000 000 × 3 | Aucun coefficient stocké, dimensions non nulles |
| noRows, noCols, empty059 | 0 × 3, 4 × 0, 0 × 0 | Aucune case adressable |

Une matrice creuse à dimension nulle conserve les deux dimensions et un vecteur `jc` de longueur `colonnes + 1` rempli de zéros. Les commandes de calcul et d’export restent disponibles. La pagination et l’import dense de cette matrice sont masqués. Le lecteur traite ici les groupes portant `MATLAB_sparse` et `jc`, pas toutes les représentations d’objets MATLAB vides.

Depuis la racine du dépôt, ces commandes reproduisent les contrôles locaux. La seconde demande h5py et NumPy uniquement pour la vérification.

```sh
node extension/test/data059.cjs
python test/fixtures/check_sparse059.py
```

Le 22 décembre 2026 sous Windows, le contrôle Node a retrouvé les huit fichiers octet pour octet après régénération dans un dossier temporaire. Le [lecteur indépendant h5py](../test/fixtures/check_sparse059.py) a comparé les dimensions, les classes, les types, les indices et les valeurs des huit fichiers aux sources. Les tests incluent le refus de pointeurs incohérents et les normes de valeurs de l’ordre de 10⁻²⁰⁰ et de 10²⁰⁰.

La [référence MATLAB](../test/parity/sparse059.m) charge chaque copie, vérifie `issparse`, la classe, les dimensions, le nombre de coefficients et les valeurs exactes. Elle enregistre également les variables produites par MATLAB dans `variants059.mat`. Le [contrôle Node](../extension/test/data059.cjs) exécuté avec l’argument `test/parity` compare les quatre réductions au fichier `sparse059.json` produit par MATLAB, avec une tolérance de 10⁻¹³ × max(1, |valeur|) par composante. Le verdict MATLAB dépend de cette campagne. La [preuve 0.58](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51058692309) concernait uniquement le cas complexe.

## Naviguer dans un dossier @classe

Ouvrir [project059](../examples/project059) et suivre [main059.m](../examples/project059/main059.m) avec F12.

| Expression | Cible |
|---|---|
| `lab059.Meter059(6)` | Constructeur dans [@Meter059/Meter059.m](../examples/project059/+lab059/@Meter059/Meter059.m) |
| `meter.scale(7)` | [scale.m](../examples/project059/+lab059/@Meter059/scale.m), avec `factor` en argument explicite |
| `sample = meter.Reading` | `get.Reading`, ligne 12 de la classe |
| `meter.Reading = 8` | `set.Reading`, ligne 15 de la classe |

La complétion après `meter.` propose `Reading` et `scale`. Elle exclut la méthode privée `rawSample`, la propriété privée `Raw` et les pseudo-méthodes `get` et `set`. Les fichiers d’implémentation doivent déclarer une fonction portant le même nom. Le fournisseur distingue les prototypes publics et privés et accepte les méthodes d’instance externes sans prototype dans les classes simples. Voir [Méthodes MATLAB dans des fichiers séparés](https://www.mathworks.com/help/matlab/matlab_oop/methods-in-separate-files.html).

Les restrictions d’inférence des [versions précédentes](donnees-056.md) demeurent. Le fournisseur lit les scripts linéaires et les classes `classdef` locales. Les dossiers symboliques, les constructeurs historiques sans `classdef`, la résolution générale des surcharges, les affectations indexées, le renommage F2 et l’exécution générale des objets restent hors périmètre. Une écriture antérieure sur un membre peut suspendre l’inférence. La complétion examine au plus 16 dossiers de classes et 32 sources de méthodes par requête. La navigation directe cible le fichier demandé.

### Contrôles sur des projets tiers

Sous Windows, les fournisseurs de navigation ont été exercés avec une doublure VS Code et neuf fichiers publics non modifiés. Le [test facultatif](../extension/test/navigation.cjs) vérifie les identifiants Git complets des neuf fichiers avant de les analyser. Aucun de ces fichiers tiers n’est exécuté ou redistribué.

- [Chebfun](https://github.com/chebfun/chebfun). Les dossiers `@classicfun`, `@deltafun` et `@singfun` contiennent chacun le fichier principal et `abs.m`. Trois résolutions de classes et trois résolutions de méthodes externes ont été vérifiées.
- [Robotics Toolbox for MATLAB](https://github.com/petercorke/robotics-toolbox-matlab). Les fichiers `Link.m`, `@SerialLink/SerialLink.m` et `@SerialLink/fkine.m` permettent de vérifier `fkine`, le lecteur et le mutateur de `offset` ainsi que le mutateur de `I`.

Réunir les neuf sources sous une racine hors dépôt, en conservant leurs chemins et leurs octets d’origine. Définir `MFV_CLASS_SAMPLES` avec cette racine et, dans `extension`, exécuter la commande suivante. Les 63 cas ont réussi localement avec les sources tierces. Sans cette variable, le cas supplémentaire n’est pas enregistré.

```sh
node --test test/navigation.cjs test/data048.cjs test/hdf049.cjs test/mat049.cjs
```
