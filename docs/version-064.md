# MATLAB Free 0.64.0

## Essayer la version

Depuis un dossier de confiance, ouvrir le fichier de son choix et exécuter une section. Le [script de référence](../test/parity/library064_cases.m) regroupe les exemples numériques. Cette version vise les calculs en double précision dans les deux moteurs.

```matlab
%% Comparer des probabilités très petites
p = betainc(0.999,4,10,'upper')
q = gammainc([1 50 1000],3,'scaledupper')
d = psi(1,[0.125 1 3 10])
J = besselj(0.5,[1+2i 2-3i],1)
I = besseli(1.5,[3 50 1000],1)

%% Perçage intérieur et îlot
P = polyshape([0 6 6 0 NaN 1 3 3 1 NaN 8 9 9 8],[0 0 4 4 NaN 1 1 3 3 NaN 0 0 1 1]);
disp([area(P) perimeter(P) P.NumRegions P.NumHoles])
```

La dernière ligne donne 21, 32, 2 et 1. Deux NaN à la même position marquent une séparation entre contours dans les vecteurs X et Y. La profondeur d'imbrication détermine si une boucle délimite un trou. La géométrie refuse les contours qui se touchent ou se croisent, les sommets colinéaires consécutifs et les entrées dépassant 2 048 points avec séparateurs ou 1 024 sommets par contour. Les deux sorties de `isinterior` sont des colonnes logiques, y compris si les deux vecteurs de points sont en ligne. Le moteur ne répare pas automatiquement les frontières. [Référence polyshape](https://www.mathworks.com/help/matlab/ref/polyshape.html).

## Domaine numérique

| Fonction | Cas pris en charge | Limites |
|---|---|---|
| [betainc](https://www.mathworks.com/help/matlab/ref/betainc.html) | Queues inférieure et supérieure, fraction continue et symétrie | x de 0 à 1, paramètres strictement positifs finis |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | lower, upper, scaledlower, scaledupper | x et a réels non négatifs, a fini |
| [psi](https://www.mathworks.com/help/matlab/ref/psi.html) | Récurrence et développement asymptotique de la dérivée d'ordre k | x réel non négatif, k entier scalaire de 0 à 16 |
| [besselj](https://www.mathworks.com/help/matlab/ref/besselj.html) et [besseli](https://www.mathworks.com/help/matlab/ref/besseli.html) | Arguments complexes, ordres entiers ou fractionnaires positifs, option de mise à l'échelle 0 ou 1 | Module de l'ordre limité à 1 024. Pour les séries, partie oscillante de module au plus 10, partie de croissance au plus 512. Chemin supplémentaire pour I à grand argument réel positif et J d'ordre entier réel. |

Les tableaux doivent être de même taille ou scalaires. Les cas vides vérifiés utilisent la forme 0 × 0. Les contrôles portent sur les [33 résultats du script](../test/parity/library064.py), leurs dimensions, leurs types, leur caractère réel ou complexe et leurs valeurs. Les petites queues sont comparées en erreur relative seule. Les ordres et paramètres extrêmes restent à qualifier. Les fonctions de Bessel de seconde espèce à argument complexe et le calcul symbolique restent hors périmètre.

## De la commande à la figure

- Dans le Scope, presser M, déplacer B avec les flèches et A avec Maj et les flèches. R redemande une lecture des temps et des écarts sans déplacer les curseurs. Le lecteur d'écran reste responsable de la restitution vocale.
- Les figures 3D préparent leurs coordonnées normalisées au premier usage. Les sondes numériques utilisent les coordonnées originales. Les vues de face, de dessus et de côté restent synchronisables.
- La commande diffère la recherche des sources du projet jusqu'à la première dépendance. En rafale, le canal de sortie regroupe le texte après les deux premières fenêtres de 8 ms. Le canal local Node diagnostics_channel nommé `matlab-free.section` permet de distinguer entrée, démarrage du calcul, retour, présentation et écriture différée. Les événements ne contiennent ni chemin, ni code, ni valeur calculée. L'ajout au canal VS Code et la peinture de la fenêtre sont deux étapes distinctes.

## Autres parcours et preuves

- [Calcul, matrices et FFT](calcul-064.md)
- [Graphes d'objets, accès et redémarrage](objets-064.md)
- [Pont électrothermique et filtre déclenché](simulation-064.md)

Le moteur local couvre un sous-ensemble des langages et bibliothèques MathWorks. Les comparaisons avec MATLAB R2025b nécessitent une installation distincte pour produire les références, puis les scripts Python les relisent sans charger MATLAB.
