# Dépendances et données en 0.48.0

## Analyser un projet

Lancer **MATLAB: Analyser la compatibilité du dossier** sur une copie de [project047](../examples/project047). Ajouter lib aux dossiers de fonctions comme indiqué dans le [guide des chemins](projet-047.md), puis relancer. Le panneau Sortie donne les fichiers candidats qui correspondent aux appels directs. L’analyse ne modifie aucun chemin. Les fichiers sont rapprochés par nom, sans évaluer les paramètres.

Sur [dependencies048.m](../examples/dependencies048.m), les noms tf, feedback et step évoquent Control System Toolbox, et hann évoque Signal Processing Toolbox. La mention « catalogue partiel » indique une fonction connue de MATLAB Free. « À vérifier » signale une signature à examiner. La détection repose sur un [catalogue de noms](../extension/src/Dependencies.ts) et un [masquage lexical](../extension/src/CompatibilityScan.ts). Une fonction ou une variable homonyme peut fausser le diagnostic. Ce rapport ne vérifie aucune licence et ne garantit ni la présence d’une bibliothèque ni l’exécution. Il est limité à 1 000 lignes de dépendances en plus des [limites de l’analyse](analyse-046.md). Les appels dynamiques, les méthodes et les packages restent partiels.

## Parcourir une matrice

Exécuter `A=reshape(1:240,20,12);` puis ouvrir les variables Rust et sélectionner **A**. La première page montre les lignes 1 à 12 et les colonnes 1 à 6. Passer aux lignes et colonnes suivantes pour atteindre la valeur 240. Les indices commencent à 1.

Seules les matrices double 2D non vides dont la taille déclarée ne dépasse pas 8 Mio sont visées. La première requête lit la matrice via le protocole binaire du moteur. L’hôte conserve la dernière matrice consultée jusqu’au prochain changement de variables. La webview reçoit uniquement la page demandée. Les valeurs sont en lecture seule. La sélection des autres types et la modification des cellules restent hors périmètre.

## Ouvrir un MAT volumineux

Dans l’éditeur de fichiers MATLAB Free, un MAT local de plus de 32 Mio emprunte une voie distincte. Le lecteur parcourt les en-têtes de niveau 5, sans charger le fichier entier. Pour les 128 premières entrées, il peut afficher le coin supérieur gauche des matrices numériques 2D non compressées, au plus 8 lignes et 6 colonnes, avec les deux plans des nombres complexes. Il lit les deux ordres d’octets. Les autres entrées admissibles conservent leurs métadonnées.

Le rapport indique les blocs compressés sautés, les blocs inconnus et le nombre d’octets lus. Le parcours s’arrête après 1 024 blocs ou au franchissement de 2 Mio de lectures. Un changement de taille ou de date du fichier pendant la lecture invalide le résultat. Les éléments tronqués sont refusés. Une prévisualisation n’importe et ne modifie aucune variable. L’import complet garde la limite de 32 Mio. Ni les grands MAT v4 ni les fichiers HDF5 v7.3 ne sont pris en charge par cet aperçu.

Une contre-vérification Windows avec SciPy a porté sur un fichier de 33 587 504 octets produit par savemat en niveau 5 sans compression. La première matrice contient les nombres de 0 à 4 198 400 en ordre colonne, sur 2 049 lignes et 2 049 colonnes. La seconde contient 3+4i et −5+2i. Le lecteur a lu 675 octets, avec vérification des 48 valeurs de la première page et lecture des deux nombres complexes.

[Tests de structure, de pagination et de dépendances](../extension/test/data048.cjs) · [Lecteur borné](../extension/src/LargeMat.ts) · [Test Playwright du tri, du filtre et des pages en français et anglais](../extension/test/variables-ui.cjs)
