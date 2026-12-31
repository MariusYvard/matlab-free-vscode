# Projets MATLAB publics · 0.71

Le moteur portable livré a été essayé sur du code inchangé provenant de **139 dépôts distincts**. Dans 35 dépôts, au moins un script a produit une variable ou un tracé, ou une fonction a donné le résultat attendu. Le banc n’a qualifié aucun dépôt de bout en bout.

| Contrôle | 0.70 | 0.71 | Unité de comparaison |
|---|---:|---:|---|
| Scripts avec sortie observable | 63/419 | 63/419 | Script isolé dans 124 dépôts |
| Appels avec forme et valeurs attendues | 44/52 | 44/52 | Premier résultat d’une fonction dans 26 dépôts |
| Noms cibles avec au moins un accord | 37/45 | 37/45 | Fonctions tierces, hors catalogue MathWorks |
| Dépôts avec au moins un appel conforme | 21/26 | 21/26 | Dépôts de la sélection de fonctions |

Les mêmes scripts et les mêmes appels réussissent dans les deux versions. Les deux sélections partagent 11 dépôts. Les résultats restent propres aux scénarios étudiés.

## Inventaire et sélection

L’[index public](../test/corpus/index066.json) fixe les révisions Git et les empreintes des licences MIT racines de 1 000 dépôts. Les [relevés lexicaux](../test/corpus/scan066.py) de la campagne 0.66 ont été agrégés de nouveau par dépôt et recoupés avec les identifiants de l’index. Sur 30 459 fichiers `.m`, il reste après déduplication globale 5 804 scripts, 20 628 fonctions et 1 231 classes. La fréquence d’un nom suivi d’une parenthèse peut inclure des indexations ou des définitions. La seule présence du nom n’établit ni son exécution ni une dépendance obligatoire à une toolbox.

Les 419 scripts correspondent à la sélection historique autorisée par les filtres de contenu et de ressources. Les fonctions ciblées complètent cette sélection sur la base de calculs vérifiables indépendamment, y compris les rotations entre repères et la dérivation de polynômes sur deux fichiers. Les archives ciblées ont été relues depuis GitHub et contrôlées par révision, licence et SHA-256 des fichiers. Les répertoires tiers identifiés dans la sélection des fonctions sont écartés. Le code téléchargé reste hors du rapport et de l’archive de preuves.

Les scénarios de fonctions concernent 51 appels sur des fichiers de forme MATLAB et un appel supplémentaire sur `lagrange_poly` utilisant les terminaisons Octave `endif` et `endfunction`. Son refus est inclus dans les huit erreurs du tableau. Sur les 51 autres appels, 44 produisent les valeurs attendues. Certains dépôts contiennent des implémentations dans plusieurs langages. Seuls les fichiers `.m` listés dans les preuves interviennent.

## Essais ciblés par dépôt

Les liens pointent vers les révisions contrôlées. La dernière colonne indique la partie étudiée et les dépendances identifiées pour ce parcours.

| Dépôt | Domaine | Accords / appels | Parcours |
|---|---|---:|---|
| [PRML/PRMLT](https://github.com/PRML/PRMLT/tree/baac49f643db6b39e75307d3b21307b32b29a7a9) | Apprentissage statistique | 2/2 | log1mexp et log1pexp. Le dépôt signale Statistics et Image Processing pour certains autres parcours. |
| [mpariente/pystoi](https://github.com/mpariente/pystoi/tree/74872b000753a7a42ff51aa0868af8c82c7f9053) | Intelligibilité de la parole | 2/2 | Fenêtre de Hann dans les tests Octave. Le logiciel Python complet reste hors périmètre. |
| [baddoo/piDMD](https://github.com/baddoo/piDMD/tree/743d8cbc5267799ed9f32145e2b5854f07960a20) | Modes dynamiques | 2/3 | Palette redblue et moindres carrés totaux avec rq, svd et qr. |
| [philbooks/Kalman-Filter-for-Beginners](https://github.com/philbooks/Kalman-Filter-for-Beginners/tree/1d97522ea4e4ae74ed8633e7f281c5a51861986d) | Filtrage de Kalman | 5/6 | Angles, quaternions, transformation non parfumée et points sigma. |
| [robotarium/robotarium-matlab-simulator](https://github.com/robotarium/robotarium-matlab-simulator/tree/e574a3d9e8f3525997dca56ec180f895ed94f76c) | Robotique mobile | 0/1 | Voisins dans un disque, vecnorm et assertion. |
| [ChangjingLiu/Data_Fusion_Course](https://github.com/ChangjingLiu/Data_Fusion_Course/tree/d310f2b12b8dd9cb2fb0e7deaa8278fe40661e06) | Fusion de données | 2/2 | Estimation linéaire par variance minimale, inversions et produits. |
| [alexanderlerch/ACA-Code](https://github.com/alexanderlerch/ACA-Code/tree/9874ce88bb719c2c2d16bc19dccb47e23b80be03) | Analyse du signal | 4/4 | Sinusoïde, fréquence instantanée, butter, filtfilt et interp1. |
| [HauLiang/Acoustic-Beamforming-Advanced](https://github.com/HauLiang/Acoustic-Beamforming-Advanced/tree/03ae6de96e0627ec03654eb8afa4826f4894895f) | Acoustique | 0/1 | Remplissage par zéros et indices int64. |
| [luwin1127/direct-method-for-optimal-control](https://github.com/luwin1127/direct-method-for-optimal-control/tree/84ca7f29e5f54de0461191da81589a0d3e12446a) | Commande optimale | 0/1 | Nœuds de quadrature et calcul symbolique avec syms. |
| [JcZou/matlab_quadsim](https://github.com/JcZou/matlab_quadsim/tree/b660293968141449345c0074e1e4ed80e9cf1b58) | Dynamique de vol | 5/6 | Rotations, couples et mise à jour des quaternions, dont deux fonctions liées. |
| [MinjieWan/Infrared-image-enhancement-using-adaptive-histogram-partition-and-brightness-correction](https://github.com/MinjieWan/Infrared-image-enhancement-using-adaptive-histogram-partition-and-brightness-correction/tree/d6f7646d040ffbf9535c2c5ae810a5b24b465e25) | Image infrarouge | 1/1 | Pondération par histogramme. |
| [pascal220/PMSM_Control](https://github.com/pascal220/PMSM_Control/tree/cb240eb35acf8238f7eb0b432dd0028dc9c25406) | Machines électriques | 1/1 | Coefficient du correcteur de courant d’une machine synchrone. |
| [vuanhtuan1012/determining-optical-flow](https://github.com/vuanhtuan1012/determining-optical-flow/tree/2000df4fed2e541989660d7aa6a2cb5ff56ac624) | Flux optique | 1/1 | Dérivée horizontale d’une paire d’images par conv2. |
| [jishnurajendran/Numerical-analysis](https://github.com/jishnurajendran/Numerical-analysis/tree/31a6840fdad9687c37d69a472528ea9da36ce216) | Interpolation · Octave | 0/1 | Fichier avec endif et endfunction, distinct de la syntaxe MATLAB. |
| [shengwen-tw/quadrotor-lqr-simulator](https://github.com/shengwen-tw/quadrotor-lqr-simulator/tree/56709c38c135dff628f21e7d4266663fcbc826e6) | Commande LQR | 1/1 | Équation de Riccati scalaire, solution stabilisante. |
| [GKalliatakis/Fourier-Analysis-Digital-Images](https://github.com/GKalliatakis/Fourier-Analysis-Digital-Images/tree/53849ec7170953be09ff95704cb3fba5ef9d6af2) | Analyse d’images | 1/1 | Extraction du centre d’un tableau avec unpadarray. |
| [aparek/LowRankMatrix_ImageDenoising](https://github.com/aparek/LowRankMatrix_ImageDenoising/tree/bf0b844ae4346df667a76b0c14fc02708d07a33c) | Débruitage | 1/1 | Seuillage ferme par morceaux. |
| [Mostafa-sh/numerical-methods](https://github.com/Mostafa-sh/numerical-methods/tree/2886e31b312e2369b81bcccc0863acd31adac0d2) | Méthodes numériques | 2/2 | Grilles périodiques et nœuds de Tchebychev. |
| [aloisiohks/A123_26650_ExtendedKalmanFilter_EKF](https://github.com/aloisiohks/A123_26650_ExtendedKalmanFilter_EKF/tree/951df66e31c996a64ade00232872623c8777c908) | Batteries | 1/1 | Dérivée de tension selon la charge, diff et interp1. |
| [daviddmc/numerical-analysis-toolbox](https://github.com/daviddmc/numerical-analysis-toolbox/tree/aa17a3913143446a7edb12dfbe5a92705ca7ac6f) | Analyse numérique | 7/7 | Polynômes orthogonaux, dérivation et coefficients BDF. |
| [xyyeh/rigid_body_dynamics_matlab](https://github.com/xyyeh/rigid_body_dynamics_matlab/tree/0b1d22b342c4490de43feeadd552d2f0c7bf72f6) | Mécanique du solide | 1/1 | Matrice antisymétrique, fonction du dossier tests. |
| [vibhor98/Image-Compressor](https://github.com/vibhor98/Image-Compressor/tree/f7d261d9c01f6054affb1bc5f676ad6d056a066f) | Compression d’images | 2/2 | Classement et calcul des centroïdes. |
| [polossk/ezpde-solver](https://github.com/polossk/ezpde-solver/tree/3c81198d1a0d7de33497044a606747892c7abba0) | Éléments finis | 1/1 | Maillage 1D d’un intervalle régulier. |
| [giangtle/heat2cool](https://github.com/giangtle/heat2cool/tree/54db4c3f7c2e085718b2ee4e00b50a9966687043) | Thermique | 1/1 | Conversion de débit selon la constante du projet. |
| [alandominguezmontero/rotordynamics](https://github.com/alandominguezmontero/rotordynamics/tree/af8c9f148a3c233de5ea44a66f99368050543c03) | Rotordynamique | 0/1 | Racine carrée entière. Le calcul complet par éléments finis reste à qualifier. |
| [dazedsheep/FEMHelmholtzSolver](https://github.com/dazedsheep/FEMHelmholtzSolver/tree/45be516266626d52f06fd4f81dd1d70fb683f555) | Équation de Helmholtz | 1/1 | Distribution gaussienne sur un nuage de points. |

## Limites observées

Sur les 44 accords, le banc a contrôlé 209 valeurs numériques avec vérification des dimensions et des NaN. Le contrôle utilise une sortie dense double en binaire, dans l’ordre colonne. Les tolérances absolue et relative sont de 10⁻¹². Les résultats attendus viennent des définitions mathématiques et des conventions propres aux projets. Une exécution de MATLAB propriétaire n’est pas incluse dans cette campagne.

| Appel sans accord | Résultat du contrôle |
|---|---|
| `tls([1;2;3],[2;4;6])` | `missing_dependency` · qr |
| `SigmaPoints([0;0],eye(2),2)` | `limit` |
| `delta_disk_neighbors([0 1 4;0 0 0],1,2)` | `other_error` |
| `get_torque([1;2;3;4],struct('L',sqrt(2),'tc',0.25,'airframe','X'))` | `syntax_or_invalid` |
| `zeropad([1 2;3 4])` | `missing_dependency` · int64 |
| `LGR_nodes(2)` | `unsupported_or_missing` |
| `lagrange_poly([0 1 2],2)` | `other_error` |
| `isqrt32(16)` | `syntax_or_invalid` |

Les catégories de refus des scripts proviennent des messages du moteur. Elles ne suffisent pas à déterminer la cause de chaque échec. Les résultats de la 0.71 se répartissent en 265 `unsupported_or_missing`, 63 `observable`, 43 `other_error`, 43 `syntax_or_invalid`, 2 `limit`, 2 `text_only`, 1 `data_or_shape`.

Parmi 57 sondes internes inspirées du corpus, 27 demandent encore la résolution du nom cible par le projet. Les formes non résolues les plus fréquentes sont données ci-dessous. Le nombre de dépôts correspond au nom, pas à l’expression exacte.

| Expression de contrôle | Dépôts citant le nom |
|---|---:|
| `rand(1,2)` | 337 |
| `randn(2,2)` | 263 |
| `randperm(4)` | 160 |
| `randi(3,2,2)` | 158 |
| `bsxfun(@plus,[1;2],[3 4])` | 156 |
| `ind2sub([2 2],2)` | 91 |
| `sub2ind([2 2],1,2)` | 91 |
| `eigs(eye(4),1)` | 55 |
| `qr(eye(2))` | 50 |
| `accumarray([1;2],[3;4])` | 34 |
| `kmeans([0;1;4;5],2)` | 32 |
| `fminsearch(@(x) x.^2,1)` | 31 |
| `quadprog(1,-2)` | 21 |
| `resample(1:10,1,2)` | 20 |
| `knnsearch([0;2],1)` | 17 |
| `histeq(eye(2))` | 16 |
| `pca([1 2;2 3;3 5])` | 16 |
| `convhull([0 1 0],[0 0 1])` | 15 |
| `imrotate(eye(2),90)` | 13 |
| `regress([1;2],[1;2])` | 9 |
| `lqr(1,1,1,1)` | 8 |
| `lsqr(eye(2),[1;2])` | 7 |
| `delaunay([0 1 0],[0 0 1])` | 6 |
| `linprog(1,1,2)` | 6 |
| `fitlm([1;2;3],[1;2;4])` | 4 |
| `care(1,1,1,1)` | 2 |
| `lsqnonneg(eye(2),[1;2])` | 1 |

## Exécution et reproduction

Le banc vérifie les empreintes des VSIX portables et des moteurs extraits. Chaque essai dispose d’une instance WebAssembly neuve, sans import hôte, sous Node v24.22.2 avec permissions restreintes et limites mémoire et temps. Le test d’une fonction commence par retirer son fichier de la résolution virtuelle. Le nom doit alors manquer. Le second appel remet le texte original. Les scripts ne sont pas exécutés par MATLAB, un shell ou le moteur natif. Une sortie observable ne garantit pas la justesse du script.

La livraison contient `Verification/projets-071.html` avec filtres et exports JSON et `Verification/projects-071.zip` avec l’inventaire par dépôt, les résultats appariés par empreinte, les cas et les scripts de reproduction. Le README de cette archive décrit la collecte et le rejeu sous Windows. La lecture du rapport ne nécessite aucune connexion.

Empreinte SHA-256 du moteur WebAssembly 0.71 testé · `0c9d90b5fab45a99c8409882705226e2a9ee77e3ff1bd3402fbd08cc8ecb5b3b`.
