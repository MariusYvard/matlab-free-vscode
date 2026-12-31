# Calcul numérique · 0.71.0

## Rejeu des quatorze écarts de la 0.70

Le moteur Rust local de développement sous Windows a satisfait les **14 tests individuels** sur les données MATLAB R2025b du [run 52809439042](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52809439042). Les [références extraites des MAT](../test/parity/contracts071.json) conservent les deux composantes en ordre colonne, la classe et toutes les dimensions. Chaque numéro désigne une ligne du [corpus fixe généré](../test/parity/sweep066.py), en partant de 1. Ces résultats portent sur les références archivées. Une nouvelle exécution MATLAB peut produire des résidus différents.

| Ligne | Expression ou entrée | Écart 0.70 | Contrôle satisfait |
|---:|---|---|---|
| 4753 | `detrend`, matrice single 2 × 3 | Valeurs | Résidus réels de la droite ajustée |
| 4812 | `mldivide`, deux matrices single 2 × 3 | Valeurs | Solution de base 3 × 3 |
| 5172 | `detrend`, single 2 × 3 × 2 | Valeurs | Résidus des six colonnes sur deux pages |
| 6429 | `detrend`, ligne complexe double | Type | Résultat réel 1 × 3 |
| 6848 | `detrend`, colonne complexe double | Type | Résultat réel 3 × 1 |
| 7326 | `mldivide`, matrices complexes double 2 × 2 | Type | Résultat complexe, y compris le faible résidu hors diagonale |
| 8286 | `raylcdf`, complexes double 2 × 3 × 2 | Type | Résultat complexe, dimensions conservées |
| 9838 | `mrdivide`, matrices logiques singulières | Refus | Quatre NaN réels double |
| 9840 | `mldivide`, matrices logiques singulières | Refus | Quatre NaN réels double |
| 12714 | `detrend`, complexe single 2 × 2 | Type | Résultat réel single |
| 13133 | `detrend`, complexe single 2 × 3 | Type | Résultat réel single et résidus vérifiés |
| 13192 | `mldivide`, complexes single 2 × 3 | Valeurs | Solution complexe de base 3 × 3 |
| 13552 | `detrend`, complexe single 2 × 3 × 2 | Type | Résultat réel single et résidus vérifiés |
| 13733 | `raylcdf`, complexes single 2 × 3 × 2 | Type | Résultat complexe single |

Depuis la racine du dépôt, exécuter `cargo test --locked --manifest-path core/Cargo.toml --lib contracts066`. Les [tests Rust](../core/src/contracts066.rs) emploient le même comparateur pour les nouveaux cas et pour les 6 441 contrats antérieurs, eux aussi réussis. Chaque composante finie satisfait `|obtenu − référence| ≤ ε × (0,1 + |référence|)`, avec ε égal à 3 × 10⁻⁶ en simple et 2 × 10⁻¹¹ en double. Un NaN doit correspondre à un NaN. Les deux groupes couvrent une partie de la grille historique. Les additionner aux résultats de la grille compterait deux fois les mêmes expressions.

Deux régressions supplémentaires ont été détectées pendant le [premier essai de la 0.71](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932389371). Les lignes 11876 et 12295 concernent les vecteurs complexes single en ligne et en colonne. Deux tests individuels ont rejoint les 14 premiers. La formation du réflecteur sépare désormais la norme de la queue et la composante de tête. Cette réorganisation modifie l'ordre des arrondis sans changer les tolérances. Les 16 tests individuels réussissent sur le moteur Rust local révisé. Le [tableau des références successives](couverture-071.md) indique les décisions de chaque essai.

## Origine des écarts

### Résolution rectangulaire et tendance

Le [noyau QR](../core/src/matrix/householder.rs) pivote les colonnes selon leurs normes restantes. Chaque réflecteur de Householder conserve sa queue sous la diagonale de R et un coefficient complexe. Le solveur applique les réflecteurs directement aux seconds membres puis effectue une substitution triangulaire. Les coordonnées libres restent nulles dans l'ordre des pivots. Une solution de base peut différer de la solution de norme minimale.

La [division rectangulaire](../core/src/matrix/solve.rs) en simple précision arrondit les étapes intermédiaires en simple. Pour les amplitudes extrêmes, elle conserve le chemin redimensionné en double. Le cas 4812 illustre la différence. Le premier coefficient du troisième second membre vaut mathématiquement zéro. Le fichier MATLAB contient environ −5,33 × 10⁻⁷, au-delà de la tolérance absolue de 3 × 10⁻⁷. Les [contrôles de résidu](../core/tests/linalg070.rs) vérifient également la qualité de la solution au regard du système initial.

Pour une [tendance linéaire](../core/src/signal/detrend.rs) sans rupture sur grille uniforme et données finies, le moteur ajuste une constante et une pente sur des abscisses normalisées entre 0 et 1. Toutes les colonnes partagent la factorisation. Le moteur soustrait ensuite la droite reconstruite. Il utilise la précision des données pour la factorisation et les coefficients, sous réserve de la garde sur les grandes amplitudes en simple. Les tendances polynomiales plus générales, les points fournis et les données manquantes conservent la projection antérieure. Les cas 4753 et 5172 restent sensibles à l'ordre des arrondis. Aucun seuil de suppression des petites parties imaginaires n'a été ajouté. Voir la [définition MathWorks de detrend](https://www.mathworks.com/help/matlab/ref/detrend.html).

### Division carrée

Sur un pivot nul, les opérateurs de division matricielle dense et les fonctions associées poursuivent la substitution avec les valeurs IEEE. Les colonnes dépendantes et les seconds membres incompatibles peuvent ainsi donner des NaN ou des infinis. Les puissances négatives et le cache de factorisations restent stricts. Le [parcours de commande](../core/src/script.rs) rejoue une factorisation singulière refusée par le cache pour émettre le diagnostic à chaque appel.

Le texte émis contient `MATLAB:singularMatrix` sur un pivot nul. Un rapport extrême entre pivots peut aussi produire `MATLAB:nearlySingularMatrix`. Cette heuristique ne calcule pas le conditionnement réciproque. Les fichiers MAT ne valident ni les identifiants, ni les messages, ni la gestion de `lastwarn`. Les limites de taille des systèmes carrés et rectangulaires restent en vigueur. Voir [mldivide chez MathWorks](https://www.mathworks.com/help/matlab/ref/double.mldivide.html).

### Division complexe et loi de Rayleigh

La [division par rapport de composantes](../core/src/matrix.rs) évite de former directement le carré du module du dénominateur. Elle intervient dans les multiplicateurs de la factorisation complexe gauche en double et dans la [fonction de répartition complexe](../core/src/value/probability.rs). Pour cette dernière, le moteur évalue le quotient des carrés avant de calculer la queue exponentielle, avec un chemin de repli aux amplitudes extrêmes. Une annulation imparfaite peut conserver une composante imaginaire, même quand les entrées sont égales. Les deux précisions font l'objet de tests distincts. La [loi de Rayleigh documentée](https://www.mathworks.com/help/stats/raylcdf.html) porte sur des données réelles. Le prolongement complexe testé correspond à un comportement observé sur le corpus.

## Contre-exemples de la revue indépendante

Le [premier paquet](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52935015248) a été comparé au portable 0.70 sur trente cas hors grille. Les [contrôles de la seconde candidate](../core/tests/review071.rs) distinguent ces vérifications analytiques d’une mesure MATLAB.

- La tendance de deux valeurs constantes de 10³⁰⁸ produisait deux NaN complexes. Une somme lors de la transformation de Householder débordait avant la reconstruction. La correction normalise séparément chaque canal double extrême et restaure son échelle après soustraction. Pour les canaux ordinaires, le chemin précédent est conservé.
- Dans la division par une diagonale complexe très grande ou très petite, former le carré du module pouvait déborder ou s’annuler. L’élimination et la substitution divisent les deux termes par la plus grande composante du pivot dans cette zone. Le cas diagonal avec des composantes de 10²⁰⁰ ou de 10⁻²⁰⁰ doit rendre 0,5 − 0,5i. Sur un système singulier, les coefficients rigoureusement nuls ne transmettent plus les infinis d’une composante indépendante dans la somme triangulaire.
- Pour une matrice single et un second membre double de 10⁻⁴⁹, convertir le second membre avant de le mettre à l’échelle supprimait le signal. Le solveur conserve son chemin redimensionné quand une composante non nulle du second membre est inférieure au minimum normal simple.
- En division gauche double, l’ancienne réponse mise en cache pouvait omettre le diagnostic de quasi-singularité. Le contrôle réutilise désormais les pivots de la factorisation, y compris au retour d’un résultat mémorisé. Modifier le coefficient vérifie aussi la disparition du diagnostic.

La détermination du rang demeure sensible à la précision. Une matrice rectangulaire de trois lignes dont les deux pivots valent 1 et 10⁻⁷ peut être classée de rang un en simple et deux en double. La réduction de rang ne déclenche pas systématiquement d’avertissement. Ces essais ne garantissent pas la stabilité sur toutes les matrices mal conditionnées.

## Entiers et grilles étendues

La 0.71 traite les sept opérateurs binaires du [guide](moteur-071.md). Les réorganisations, les scans cumulatifs et les réductions prises en charge conservent la classe requise par leur contrat. La saturation des cumuls entiers intervient à chaque étape. Les indices du tri et des extrema restent en double. Les règles de division et de puissance ne s’étendent pas à tous les mélanges de classes.

Le [rejeu R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387729) retrouve les 14 accords et valide les deux vecteurs supplémentaires. Les 11 116 cas acceptés dans la grille historique concordent, y compris les types et les dimensions. Les refus communs ne qualifient pas les diagnostics.

Les 815 écarts du nouveau corpus sont ventilés ci-dessous. Les exemples sont les premières lignes observées. Les [résultats détaillés](benchmark-signatures-071.json.gz) conservent le classement de chaque ligne. Les noms servent à localiser les corrections, sans attribuer une cause interne à partir d’un seul compteur.

| Écart | Nombre | Concentrations principales | Exemple |
| --- | ---: | ---: | ---: |
| Refus du moteur | 733 | poisspdf (60), harmmean (56), iqr (55), unwrap (55), cumtrapz (55), poisscdf (54) | `iqr(int8(0.75))` |
| Classe ou complexité | 48 | tiedrank (24), trapz (6), cos (1), cot (1), cotd (1), csc (1) | `tiedrank(int8([0.75 0.25;0.25 0.5]))` |
| Valeur | 30 | trapz (9), hilbert (5), xcorr (4), log1p (2), log2 (2), roots (1) | `trapz(int8([-Inf -257 -1 0 1 255 256 Inf NaN]))` |
| Forme | 1 | poly (1) | `poly([NaN Inf -Inf 0])` |
| Refus MATLAB seul | 3 | not (1), gammaln (1), geomean (1) | `not([NaN Inf -Inf 0])` |

Les cas tiedrank concentrent la moitié des écarts de type. Les dividendes entiers vides de deconv, acceptés à tort dans la première candidate, font partie des contrôles de refus de la seconde. Une prochaine modification doit vérifier les entrées vides et saturées ainsi que les valeurs non finies, sans élargir globalement la conversion des entiers en double.
