# Données et projets MATLAB en 0.56

## Méthodes héritées

Ouvrir [project056](../examples/project056) comme dossier de confiance. Dans [main056.m](../examples/project056/main056.m), F12 sur `convert` ou `coefficient` ouvre [Transducer056.m](../examples/project056/+lab056/Transducer056.m). La méthode `zero` reste déclarée dans [Probe056.m](../examples/project056/+lab056/Probe056.m). Le survol et l’aide à la signature de `probe.convert` présentent les paramètres `samples, gain`. La complétion après `probe.` exclut la méthode protégée `correction`.

Le parcours lit au plus huit classes et s’arrête à la première URI déjà vue. Il suit une seule classe mère par en-tête, sur une ligne. Pour les packages, utiliser un nom qualifié comme `lab056.Transducer056`. Les imports du script appelant ne s’appliquent pas au nom de la classe mère. Chaque classe masque les homonymes de ses ancêtres, y compris si la déclaration locale est privée, protégée ou ambiguë. Un constructeur explicitement privé interdit l’inférence sur une construction directe depuis un script.

Les limites de l’[inférence des instances](donnees-055.md) restent applicables. L’héritage multiple, les définitions de méthodes dans des fichiers séparés, le renommage et la recherche des références des méthodes ne sont pas couverts. Cet exemple est destiné à la navigation et à MATLAB. Le moteur autonome ne sait pas instancier ces classes.

## Panneau Tests

[testLength056.m](../examples/tests/testLength056.m) vérifie que la longueur d’un tableau de 2 × 3 vaut 3 et que son nombre d’éléments vaut 6. Le deuxième cas porte sur un tableau vide. La traduction locale de [verifyLength](https://www.mathworks.com/help/matlab/ref/matlab.unittest.qualifications.verifiable.verifylength.html) et [assertLength](https://www.mathworks.com/help/matlab/ref/matlab.unittest.qualifications.assertable-class.html) évalue chaque argument une seule fois. La longueur attendue doit être un scalaire numérique réel. Un diagnostic littéral entre apostrophes est accepté. Les deux formes interrompent localement le corps du test à la première erreur. MATLAB peut poursuivre après une vérification qui échoue.

## Grandes données MAT v7.3

Dans la vue locale des MAT de plus de 32 Mio, une cellule peut maintenant détailler une sous-cellule. Chaque tableau imbriqué affiche au maximum deux lignes et deux colonnes depuis son origine. Les virgules séparent les colonnes, les points-virgules séparent les lignes. Le lecteur suit au plus deux niveaux de sous-cellules après la racine. Il arrête un cycle sur le type et les dimensions de l’ancêtre et signale une lecture partielle. Deux références sœurs au même objet sont valides. Une référence nulle donne ∅ et une expansion limitée donne … .

Les [budgets du lecteur](hdf-051.md) restent partagés entre les objets. Le cache conserve au plus 128 descriptions et le lecteur développe au plus 64 sous-cellules par requête. Seules les références HDF5 d’objets v1 sur huit octets et les tableaux 2D reconnus sont suivis. Une matrice numérique référencée fournit son type et sa taille. Le lecteur ne parcourt pas ses valeurs.

Un tableau `char` stocké en entiers non signés de 16 bits affiche une unité UTF-16 par case. Les tabulations, sauts de ligne et demi-paires de substitution apparaissent sous forme de codes comme `U+0009`. Les cellules et caractères restent en lecture seule. Les structures HDF5, tableaux `string`, matrices creuses et tableaux de rang supérieur ne sont pas développés par ce lecteur.

## Vérifications

- Dans `extension`, exécuter `node --test --test-name-pattern "classes •|distinguishes length|MAT 7.3" test/navigation.cjs test/script-tests.cjs test/data048.cjs test/hdf049.cjs`. Douze cas réussis sous Windows. Les fournisseurs de navigation sont testés avec une doublure VS Code. Le contrôle des assertions utilise une session du moteur.
- Le [générateur h5py](../test/fixtures/nested056.py) produit le [jeu synthétique](../test/fixtures/nested056.mat) dans un emplacement vierge. Il couvre un tableau gzip référencé deux fois, un cycle à deux objets, une référence nulle, des caractères en grand-boutiste, la pagination et le refus d’import.
- Sur les fichiers du [run MATLAB R2025b précédent](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50848157355), le lecteur retrouve les quatre descriptions de `cells055.mat` en 3 300 octets et les fenêtres 8 × 6 de `large050.mat` et `chunks050.mat` en 68 775 et 16 821 octets. L’empreinte de `cells055.mat` reste identique.
- Contrôle local supplémentaire avec h5py, tableau contigu de 1 048 576 lignes × 32 colonnes de doubles consécutifs depuis zéro, fichier de 268 438 016 octets. La lecture depuis la position MATLAB (1 048 574, 32) renvoie 33 554 429, 33 554 430 et 33 554 431 en lisant 692 octets. Ce contrôle concerne le lecteur TypeScript.
- Le [générateur MATLAB](../test/parity/reference.m) crée `nested056.mat` et lance les deux tests de longueur. Depuis la racine, `node extension/test/nested056.cjs test/parity` contrôle ce fichier, les fenêtres partielles et son empreinte avant et après lecture. La preuve MATLAB dépend du résultat de la [CI numérique](../.github/workflows/numerical.yml).
