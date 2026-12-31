# Compatibilité de MATLAB Free

## Ajouts de la 0.72.0

| Domaine | Contrat contrôlé | Limite principale |
|---|---|---|
| [Entiers, tableaux vides et statistiques](calcul-072.md) | 804 nouveaux accords et trois refus rétablis sur les 815 écarts | [Huit écarts historiques et sept nouveaux](residus-072.md) sur les six éditions |
| [Algèbre et signal](svd-072.md) | SVD sur les mêmes matrices dans les deux versions, gestion des entrées non finies et des grands angles | Arrondis des fonctions trigonométriques et ordre des racines |
| [Commandes brèves](runtime-072.md) | Plans d’exécution, métadonnées et réutilisation des réponses silencieuses | Coûts IPC et appels dépendant du contexte |
| [FFT](fft-072.md) et [produits](bandes-072.md) | Modification partielle des calculs et reprise d’une session de 20 020 commandes | [Hausses persistantes](regressions-072.md) sur certains quantiles et scénarios |
| [Objets et projets](objets-072.md) | Trois classes sur disque, héritage, composition, alias et reprise après erreur et interruption | Aucun [dépôt tiers](projets-072.md) qualifié intégralement |
| [Affichage](interface-072.md) | Sélection au clavier, valeur efficace d’une région et inspection des vues 3D | Profilage de VS Code sous Windows, régression sur la section fixe native |
| [Simulink](simulation-072.md) | Cadences héritées, événement et rétroaction algébrique avec zone morte | Périodes commensurables et topologie bornée |
| [Simscape](simulation-072.md) | Deux sources, température commune, bilan d’énergie et deux tensions | Modèles électrothermiques précis, sans solveur DAE général |

Le [rejeu sur les six éditions](six-072.md) vérifie les trois grilles et les modèles. Le [catalogue](couverture-072.md) et la [matrice par produit](produits-072.md) distinguent reconnaissance, exécution et accords. La couverture globale de MATLAB et des toolboxes reste indéterminée.

## Ajouts de la 0.71.0

| Domaine | Contrat contrôlé | Limite principale |
|---|---|---|
| [Entiers et bits](moteur-071.md) | Masques, décalages et écritures, réorganisation et scans typés | Stockage entier 8 à 32 bits, diffusion selon l’opérateur |
| [Calcul](calcul-071.md) | QR pivotée, tendances et divisions singulières, loi de Rayleigh | Sensibilité à l’arrondi, avertissements partiels |
| [Exécution](runtime-071.md) | Préparation réversible de petits appels numériques en session | Repli interprété pour les projets et expressions non admissibles |
| [Inspection](interface-071.md) | Région de matrice, coordonnées et statistiques, CSV | Parcours Windows et navigateur à distinguer |
| [Simulation](simulation-071.md) | Horloges en sous-système activé et deux sources variables | Topologies et solveurs bornés |

Consulter le [catalogue](couverture-071.md), les [signatures](signatures-071.md) et les [résultats sur projets](projets-071.md). Les limites indiquées ci-dessous sont datées de chaque version.

## Ajouts de la 0.70.0

| Domaine | Cas pris en charge | Limite principale |
|---|---|---|
| [Tableaux et entiers](calcul-070.md) | Expansion par axe, conversions 8 à 32 bits, formes vides, plans complexes MAT | Les calculs généraux sur entiers et les vides N-D ne sont pas tous couverts |
| [Algèbre et signal](signatures-070.md) | QR rectangulaire, Cholesky, Padé, fonctions de Schur, fenêtres et retrait de tendance | Tailles et options bornées, refus des systèmes carrés singuliers |
| [Classes](objets-070.md) | isprop, ismethod, visibilité des membres hérités | Classes de projet chargées dans le moteur |
| [Simulink et Simscape](simulation-070.md) | Boucles affines à saturations multiples, sources en série et retours électriques déportés | Topologies et composants décrits dans la documentation du solveur |

Voir le [catalogue des accords et divergences](couverture-070.md) et les [contrôles de la 0.69](version-069.md).

## Ajouts de la 0.68.0

| Domaine | Cas pris en charge | Limite principale |
|---|---|---|
| [MATLAB](objets-068.md) | Options nommées, paires, listes numériques et textuelles | Une structure finale après les entrées obligatoires |
| [Signal](calcul-068.md) | sos2tf, sos2zp, zp2tf, isstable et calcul single dans sosfilt | Sections normalisées et signatures ciblées |
| [Simulink](simulation-068.md) | Boucles affines directes, bus contenant des voies vectorielles, retard à état initial vectoriel | 32 inconnues par boucle, sans généralisation aux cycles non linéaires |
| [Simscape](simulation-068.md) | Jonctions thermiques sans masse, radiation, conduction et résistance | Lois passives dans le solveur électrothermique |
| Figures et Scope | Projection partagée, franchissements, temps au-dessus du seuil | Interpolation linéaire entre deux mesures |

## Fonctions et objets en 0.67.0

| Domaine | Cas pris en charge | Limite principale |
| --- | --- | --- |
| [Déclarations](moteur-067.md) | Entrées positionnelles, valeurs par défaut dépendantes, groupes répétés, sorties demandées | Un bloc par catégorie, sans options nom-valeur ni validateurs personnalisés |
| Classes | Propriétés scalaires typées, conversion single, validation des paramètres des méthodes | Dimensions déclarées sur deux axes, conversion de classe limitée |
| Aiguillage | switch, cellules de cas, otherwise, imbrication et premier cas compatible | Sélecteur scalaire ou texte |
| Sorties | varargout, transfert des sorties et croissance des cellules par accolades | 64 sorties, cellules sur deux axes |
| [Références et mesures](version-067.md) | Contrôles de types, valeurs, refus, reprise du worker et instantanés | Pas d’équivalence des messages ni de progression revendiquée sur les bibliothèques propriétaires |

## Correctif 0.66.1

| Domaine | Cas pris en charge | Limite principale |
| --- | --- | --- |
| [Classes et propriétés](objets-066.md) | Comparaisons à une borne numérique et intervalles sur des propriétés de classes | Premier argument égal au nom de la propriété, bornes littérales |
| [FFT complexes](architecture-066.md) | Chemin incrémental pour quatre longueurs de vecteurs sur ARM64 | Dépend de la trace d’édition, repli sur la FFT générale |
| [Produits denses](performances-0661.md) | Réemploi des matrices reconstruites depuis une même révision | Les recalculs denses et à froid restent distincts |
| [Simulink et Simscape](simulation-066.md) | Rejeu du périmètre de la 0.66 | Pas de nouvelle famille physique dans le correctif |

Le [catalogue](benchmark-signatures-0661.json.gz) enregistre des expressions, leur exécution et la décision de comparaison. Les validateurs des déclarations de propriétés sont suivis séparément. Les [résultats du correctif](version-0661.md) distinguent les mesures des objectifs de compatibilité. Les sections historiques qui suivent se rapportent aux versions indiquées.

## Extension du périmètre en 0.65.0

La révision 2 étend le réemploi des matrices jusqu’à 65 536 coefficients par tampon. Essayez les [48 fonctions de statistiques et de traitement du signal](toolbox-065.md) ou consultez les [blocs Simulink et Simscape](blocs-065.md). Le moteur Rust exécute localement les signatures indiquées. Il ne charge pas les bibliothèques binaires propriétaires.

| Domaine | Cas à essayer | Limite |
|---|---|---|
| [Calcul](numerique-065.md) | `pascal(6,2,'single')`, probabilités, fonctions inverses et cylindriques | Précision et domaines par signature. Les calculs internes utilisent aussi des doubles |
| [Diagonales](calcul-065.md) | Construction, remplacement, extraction avec indices explicites ou deux sorties | Matrices doubles, offsets entiers, limites de stockage |
| [Sessions](objets-065.md) | Instantanés avec matrices creuses et single | Format privé de 2 Mio. Pas de sérialisation des méthodes |
| [Simulation](simulation-065.md) | Plusieurs réseaux physiques indépendants | Topologies et composants contrôlés. Pas de solveur universel Simscape |
| [Visualisation](figures-065.md) | Coupes de surfaces et curseurs synchronisés | Les sondes dépendent de la grille |

[Contrôles par expression](signatures-065.md) · [Sondes par nom](couverture-065.md)


Voir [l’inventaire par fonction et bloc](couverture-062.md), les [tableaux d’objets et références handle](objets-062.md), le [calcul par pages et les signaux](calcul-062.md), le [graphe thermique et les filtres](simulation-062.md) et les [limitations par domaine](version-062.md).

Les compléments 0.61 précisent les limites des versions précédentes dans le tableau historique. Voir les [objets valeur scalaires](objets-061.md), les [transformées et écritures nD](calcul-061.md), les [réseaux instrumentés et filtres](simulation-061.md) et les [figures et produits creux](version-061.md).

Les preuves portent sur les cas indiqués. Conserver les originaux et enregistrer les résultats dans de nouveaux fichiers. Une conversion peut omettre des propriétés inconnues.

| Domaine | État et limites | Vérification |
|---|---|---|
| Figures et Scope 0.60 | Zoom X lié sur domaines compatibles, caméra en degrés, CSV, voies séparées, écarts signés et pic sur une grille identique. Unités saisies sans conversion des valeurs de courbe. | [Guide](version-060.md) |
| Données et classes 0.60 | Produit matrice-vecteur creux sur fichier et navigation entre dossiers de classes. Pas d’exécution générale des objets. | [Cas vérifiés](donnees-060.md) |
| Calcul 0.60 | Sept méthodes interp1, options de symétrie des FFT inverses 2D et nD, réduction des copies sur les écritures matricielles admissibles. | [Données](donnees-060.md) et [moteur](calcul-060.md) |
| Simulation 0.60 | Filtre discret en forme directe II à coefficients fixes et résistance électrothermique à capacité interne. Comparaison numérique sur deux tensions. | [Import, réseaux et limites](simulation-060.md) |
| Workers 0.60 | Vues WASM réutilisables, délai natif réarmé, instrumentation optionnelle des transferts. | [Audit](architecture-060.md) et [mesures](performances-060.md) |
| Figures 0.59 | Curseur lié aux échantillons de courbes compatibles, unités saisies, repère XYZ et mémorisation du cadrage par figure. | [Guide](version-059.md) |
| Scope 0.59 | Superposition de deux simulations de même système, voies et instants identiques. Maximum des écarts sur la plage visible. | [Scénario](version-059.md#superposer-les-réponses-de-deux-solveurs) |
| Données et projets 0.59 | Statistiques directes sur colonnes creuses. Huit exports et navigation statique dans des dossiers de classes. | [Périmètre](donnees-059.md) |
| Calcul 0.59 | Stockage réduit pour certains produits et FFT réelles. Rejeu borné des sections fermées à affichage terminal simple. | [Architecture](architecture-059.md) et [mesures](performances-059.md) |
| Simulation 0.59 | Trois horloges, interruptions et deux masses thermiques. Compteurs de pas par API sur le pilote ordinaire. | [Exemples et limites](simulation-059.md) |
| Figures 0.58 | Mesures sur les courbes éligibles, vues orthographiques et mode filaire des surfaces, statistiques des voies visibles du Scope. | [Guide](version-058.md) |
| Données et projets 0.58 | Export d’une variable creuse MAT v7.3 vers un nouveau fichier et propriétés de classes résolues statiquement. | [Périmètre](donnees-058.md) |
| Calcul 0.58 | Mise à jour sélective de 32 lignes ou 16 colonnes sous conditions, préparation des FFT réelles en une passe. | [Mesures](calcul-058.md) |
| Simulation 0.58 | Événements supplémentaires ou ignorés, références RC et RL à tension inversée. | [Exemples](simulation-058.md) |
| Débogage 0.57 | Modification de doubles réels finis à l’arrêt, trame active, jusqu’à 65 536 cellules. Aucune évaluation de code dans la saisie. | [Parcours](version-057.md) |
| Calcul 0.57 | Préparation de B réutilisable quand A et B évoluent. FFT de puissances de deux en lecture directe sous conditions. | [Produits et FFT](calcul-057.md) |
| Données 0.57 | Aperçus bornés de structures v7.3 et de matrices creuses CSC. La plage importée devient dense. | [Formats](donnees-057.md) |
| Simulation 0.57 | Deux déphasages sur grille, retour positif ou négatif. Bilan électrique sur réseaux admissibles. | [Horloges et énergie](simulation-057.md) |
| Algèbre 0.56 | Actualisation partielle d’un produit dense réel après modification des deux opérandes, sous conditions. FFT par axe, sous-ensemble des formes MATLAB. | [Matrices](matrices-056.md) et [FFT](fft-056.md) |
| Sessions 0.56 | Restauration mixte via le protocole natif, reprise interactive sur journal complet. La saisie en cours peut être perdue. | [Worker](workers-056.md) |
| Exploration 0.56 | Accès par coordonnées aux pages de matrices numériques admissibles. Références de cellules imbriquées et caractères v7.3 sur formats bornés. Méthodes publiques héritées simples et assertions de longueur. | [Cas et limites](donnees-056.md) |
| Simulation 0.56 | Fonction spécifique mfv_multirate et condensateurs parallèles compatibles. Aucune équivalence générale avec Simscape. | [Hypothèses](simulation-056.md) |
| Classes | F12 sur constructeur, méthode statique publique et [méthode d’instance résolue](donnees-055.md), survol, complétion et plan dans les cas résolus. Pas d’exécution générale des objets. | [Parcours](projet-054.md) |
| Absences | `missing`, `ismissing`, `anymissing`, `fillmissing` constant sur les cas numériques et chaînes documentés. Sauvegarde locale de chaînes manquantes avec la [session v2](version-055.md). Export MAT général des chaînes manquantes non couvert. | [Types](types-054.md), [parité](../test/parity/scripts054.m) |
| Simulation autonome | Réutilisation du dernier résultat binaire et de certains [modèles compilés](simulation-055.md) sur variation de durée. RK4 spécialisé à un ou deux états. L’arrêt de la résolution de fichiers ne préempte pas le code Rust synchrone. | [Mesures](performances-054.md) |
| Session locale | Enregistrement manuel en clair des nombres, caractères et chaînes compatibles. Restauration dans une session vide, 128 variables et 65 536 éléments numériques ou de tableaux de chaînes. [Format et budgets](version-055.md). | [Contrat](version-053.md), [tests](../extension/test/core.test.cjs) |
| Édition de matrices | Doubles réels finis 2D, 65 536 cellules, annulation des 20 dernières modifications sur la matrice active. | [Scénario](variables-053.md), [tests](../extension/test/variables053.cjs) |
| Packages | Imports génériques locaux au script, noms courts, F12 et complétion sous conditions. Collision non résolue refusée. | [Règles](projet-053.md), [tests](../core/tests/project053.rs) |
| Bouclage MIMO | Cascade de deux modèles ss de même période, 16 états cumulés au plus. Retour statique ou dynamique entre modèles ss compatibles, sans résolution générale des boucles singulières. [Retour dynamique](../test/parity/feedback054.m). | [Cas de parité](../test/parity/loops053.m), [tests](../core/src/control/mimo.rs) |
| Reprise | Interruption de la demande active de la session interactive. Journal en mémoire limité à 512 entrées et 16 Mio, avec [points de reprise numériques](version-052.md) sous conditions. Les requêtes en attente restent dans la file. | [Règles et limites](version-051.md), [tests](../extension/test/core.test.cjs) |
| Structures et cellules | [getfield et setfield imbriqués sous conditions](types-052.md), rmfield, cellstr, iscellstr et extraction avant ou après un motif littéral non vide. Pas de distinction complète des types de texte. | [Cas de parité](../test/parity/scripts051.m) |
| Navigation | Déclarations, références et F2 sur les fonctions ordinaires, y compris les fichiers fermés. F12 et exécution de certains appels qualifiés +nom et private. [Repli public par appelant](projet-052.md) et imports explicites en tête de script simple. Les appels dynamiques restent limités. F2 privé et qualifié sous conditions, certains imports explicites pour la navigation. | [Guide](projet-050.md), [tests](../extension/test/navigation.cjs) |
| Tests VS Code | Scripts assert, cas de functiontests(localfunctions), sous-ensemble des classes matlab.unittest.TestCase, préparation et nettoyage par cas. Préparation de suite et de classe, paramétrage numérique limité. Class et NotEqual pour certaines assertions. [Deux paramètres numériques, tolérances absolue et relative](types-052.md). | [Guide](tests-050.md), [tests](../extension/test/script-tests.cjs) |
| Tri et texte | Tri stable avec indices. strcat et strsplit pour les vecteurs de caractères et certaines cellules. [split](../test/parity/scripts050.m) avec délimiteur texte, join et strjoin sur vecteurs de cellules, str2double sur décimaux réels, sprintf scalaire (%s, %d entier, %f et %.nf pour n de 0 à 16, %%). Séparateurs littéraux, sans expressions régulières. Tri complexe absent. [Distinction char et string](types-053.md) partielle pour les tableaux 2D. | [Périmètre](texte-049.md), [parité](../test/parity/scripts049.m) |
| Analyse préalable | Diagnostic lexical de fichiers .m, dépendances candidates et indices sur 14 familles de produits. Les appels dynamiques, signatures et licences ne sont pas validés. | [Méthode](donnees-048.md), [tests](../extension/test/data048.cjs) |
| Débogage | F11, Maj + F11, pile et variables locales. Huit cadres, jusqu’à 16 sorties nommées pour certains appels directs. [Tranches, end et dimensions](debug-051.md) en lecture seule sous conditions, compteurs, journalisation, certains appels privés et qualifiés. | [Guide](debug-050.md), [scénario VS Code](../extension/test/host049.cjs) |
| Variables | Matrices double 2D admissibles jusqu’à 8 Mio en lecture seule, affichage par pages de 12 × 6, tri et filtre. | [Périmètre](donnees-048.md), [Playwright](../extension/test/variables-ui.cjs) |
| Grands MAT | Au-delà de 32 Mio, inventaire local borné et aperçu de 8 × 6 valeurs au maximum. Niveau 5 brut ou zlib et certaines matrices 2D v7.3 dont les [complexes real/imag](mat-054.md) et [métadonnées de cellules](donnees-055.md) en lecture seule. [Lecture par fenêtre](hdf-051.md), blocs HDF5 bruts ou deflate jusqu’à 1 Mio, lectures de 64 Kio, 2 Mio cumulés de lecture et 2 Mio de blocs dépliés. [Import sélectif](mat-052.md) en double dans une nouvelle variable, plafonné à 65 536 cellules. Le fichier reste en lecture seule. | [Niveau 5](donnees-049.md), [HDF5](hdf-049.md) |
| Produit variable et simulation | Réutilisation partielle du produit dense après une modification locale. Réutilisation du premier étage RK4 sur certaines boucles continues à pas fixe. | [Limites et mesures](performances-049.md), [test analytique](../core/tests/feedback049.rs) |
| Réponse temporelle | Intégration RK4 spécialisée pour certains systèmes continus à une entrée et une sortie, d’ordre 1 ou 2, sans demande de trajectoire des états. | [Moteur](../core/src/control.rs), [mesures](performances-048.md) |
| Scripts | Commentaires de bloc, clearvars, exist pour les variables, varargin et contrôle des arguments dans les profils couverts. | [Limites](scripts-046.md), [référence](../test/parity/scripts046.m) |
| Réductions | `sum`, `prod`, `mean`, `any`, `all` sur tableaux numériques et logiques denses jusqu’à 16 dimensions. Vecteurs d’axes et `'all'`. Options de données manquantes pour les trois premières fonctions. | [Limites](matlab-045.md), [cas MATLAB](../test/parity/reductions.m), [NumPy](../test/parity/check_reductions.py) |
| SVD | Valeurs seules par blocs diagonaux contigus sur matrice carrée dense réelle ou complexe de 16 à 256 lignes. Le calcul des vecteurs reste général. | [Tests Rust](../core/src/linalg.rs), [spectres connus](bench-spectrum-045.cjs) |
| Événements | Localisation des seuils encadrés de Relay avec RK4, RK4 adaptatif et TR-BDF2. Les franchissements multiples à l’intérieur d’un pas ne sont pas tous détectables. | [Limites et conventions](physique-045.md), [oscillateur](../examples/relais_hysteresis.mdl) |
| Thermique | Masses constantes à température initiale compatible sur un même nœud. Commandes de flux par rampe, impulsions ou sinusoïde dans le profil testé. Pas de transport de matière. | [Quatre masses](../examples/chaine_thermique.mdl), [bilan et diagnostics](../core/tests/relay_thermal.rs) |
| Sonde 3D | Mesures sur les données initiales avec index spatial des projections. WebGL 2 expérimental pour `scatter3`, `mesh` et `surf`. `plot3` reste en Canvas. | [Limites](gpu-045.md), [test de sélection](../extension/test/gpu-probe.cjs) |
| Cumuls | `cummax`, `cummin`, `cumsum`, `cumprod` sur tableaux numériques et logiques denses jusqu’à 16 dimensions, sens inverse et traitement des valeurs manquantes. Types entiers spécialisés, creux et tables exclus. | [Guide](matlab-044.md), [cas MATLAB](../test/parity/cumulative.m), [NumPy](../test/parity/check_cumulative.py) |
| Résolution répétée | Réutilisation des facteurs pour une matrice carrée dense de 16 à 256 lignes sous les limites mémoire du cache. Seconds membres multiples et complexes. Pas d’objet MATLAB `decomposition`. | [Algorithme et conditions](rust.md), [tests](../core/src/cache.rs) |
| Signaux scalaires | `UnaryMinus`, `Sum` et `MinMax` à une entrée dans les profils MDL et SLX vérifiés. Les réductions vectorielles et l’édition de toutes les variantes ne sont pas couvertes. | [Exemple](../examples/retour_inverse.mdl), [tests](../core/tests/held_linear.rs) |
| Unités thermiques | Résistances en K/kW, mK/W et K/mW, sources de flux en kW et mW sur les profils locaux documentés. | [Conversions](physique-044.md), [refroidissement](../examples/refroidissement_compact.mdl) |
| Ordre des données | `flip`, `fliplr`, `flipud`, `circshift`, `permute`, `ipermute` sur tableaux numériques et logiques denses jusqu’à 16 dimensions. Cellules et structures en 2D seulement, y compris pour `rot90`. | [Signatures](matlab-043.md), [22 sorties](../test/parity/orientations.m), [NumPy](../test/parity/check_orientations.py) |
| Calculs scalaires | Exécution locale WebAssembly bornée en début de session. Transfert des variables au worker au premier calcul non admis. Le mode natif forcé avec binaire garde le worker. | [Architecture](rust.md), [tests d’intégration](../extension/test/core.test.cjs) |
| Boucles non linéaires | Newton amorti dans TR-BDF2, résolution directe de la correction à un ou deux états. Product à une entrée scalaire. Pas de réduction vectorielle dans ce bloc. | [Croissance et conversion SLX](../core/tests/nonlinear_thermal.rs), [banc direct](bench-nonlinear-043.cjs) |
| Capacité thermique | Masse en g et mg, capacité massique en kJ/(kg·K) ou J/(g·K) dans les profils pris en charge. La simulation de réseaux Simscape généraux reste absente. | [Modèle électrothermique](../examples/joule_variable.mdl), [équations](physique-043.md) |
| Systèmes denses | `linsolve` carré inversible et surdéterminé de rang colonne plein. Options LT, UT et TRANSA. Seconde sortie de rang pour les systèmes surdéterminés couverts. `lsqminnorm` réel ou complexe avec seuil absolu facultatif. Pas de conditionnement réciproque en seconde sortie carrée. | [Guide](matlab-042.md), [cas MATLAB](../test/parity/systems.m), [SciPy](../test/parity/check_systems.py) |
| Matrices triangulaires | `tril`, `triu` avec décalage entier, `istril` et `istriu` sur matrices denses. | [Tests](../core/tests/systems.rs) |
| Systèmes couplés affines | Sources Ramp et Sin, décalage Bias évalués aux étapes RK4 et TR-BDF2. Matrice constante. Le modèle général reste nécessaire pour les non-linéarités. | [Rampe](../examples/asservissement_rampe.mdl), [contrôles analytiques](physique-042.md) |
| Trigonométrie | Tableaux denses. `deg2rad`, `rad2deg`, `sind`, `cosd`, `tand`, `asin`, `acos`, `atan`, `asind`, `acosd`, `atand`, `atan2`, `atan2d`, `hypot`. Couverture partielle du complexe et des valeurs non finies. | [Tests Rust](../core/tests/coordinates.rs), [contrôle indépendant](../test/parity/check_coordinates.py) |
| Coordonnées | `cart2pol`, `pol2cart`, `cart2sph`, `sph2cart`. Angles en radians, élévation depuis le plan xy, expansion implicite ciblée. | [Cas MATLAB](../test/parity/coordinates.m) |
| Rendu 3D | WebGL 2 expérimental sur `scatter3`, `mesh` et `surf`. Positions sur 16 bits, axes reconstruits sur grille régulière croissante. Sonde sur les données d’origine. Canvas par défaut et pour `plot3`. Jusqu’à 32 768 points ou sommets par appel depuis un script. Transparence et facettes proches parfois différentes. | [Intel et SwiftShader](gpu-044.md), [Playwright](../extension/test/gpu.cjs) |
| Modèles de blocs | Math et Sqrt avec sélection de l’opérateur pour signaux réels scalaires. La conversion MDL vers SLX est limitée au sous-ensemble importé. | [Parcours Rust](../core/tests/math_blocks.rs), [exemple](../examples/modulo.mdl) |
| Conduction tabulée | Expérimentale. Paroi plane ou cylindrique à deux bornes dans les profils thermique et Joule. Interpolation linéaire et maintien des valeurs aux extrémités. Port K absent. | [Paroi plane](physique-041.md), [tube](physique-042.md), [tests](../core/tests/forced_thermal.rs) |
| Formatage .m | Document, lignes sélectionnées et enregistrement optionnel. Préserve les espaces significatifs reconnus. Alignement des colonnes et repli des longues lignes non implémentés. | [Guide](formatage.md), [tests](../extension/test/format.cjs) |
| Calcul de dérivées | `gradient` sur tableaux numériques denses réels ou complexes. Colonnes en x, lignes en y, puis dimensions suivantes. Pas réel fini non nul ou coordonnées strictement monotones. Différences centrées à l’intérieur et unilatérales aux bords. | [Exemple](../examples/derivees.m), [tests](../core/tests/calculus.rs) |
| Polynômes | `polyder` pour dériver un polynôme, un produit ou un quotient avec deux sorties. `polyint` avec constante facultative. Vecteurs de coefficients, sans calcul symbolique. | [NumPy et SciPy](../test/parity/check_derivatives.py), [référence MATLAB](../test/parity/derivatives.m) |
| Bloc Trigonométrie | Treize opérateurs réels, dont atan2 avec deux entrées. Pas de prise en charge générale de CORDIC, du complexe ou de la virgule fixe. | [Test MDL et SLX](../core/tests/trigonometry.rs) |
| Conduction thermique | Paroi plane ou cylindrique à conductivité constante pour les profils thermique et Joule. Expérimental, sans équivalence générale avec Simscape. | [Guide](physique-040.md), [tests](../core/tests/conduction.rs) |
| Zoom 3D | Élimination des éléments entièrement hors cadre pour scatter3, mesh et surf. Tracé complet pour plot3. | [Comparaison des canevas dans Chromium](../extension/test/zoom.cjs) |
| Lecture depuis l’explorateur | Édition .m et .ssc. Inspection des archives de bibliothèques sans activation. P-code et MEX identifiés seulement. | [Formats](ouverture.md), [profil VS Code](../extension/test/open-files.cjs) |
| Normalisation | Sous-ensemble de `normalize`, un à trois résultats et réutilisation des paramètres. | [Contrat](svd-039.md), [test](../test/parity/norm_scale.m) |
| Zéros et pôles discrets | Entrée et sortie uniques, racines réelles, période explicite. TR-BDF2 spécialisé sur graphes linéaires continus admissibles. | [Guide](solveur-raide.md), [tests](../core/tests/stiff_linear.rs) |
| Boîtier thermique | Une charge sous courant continu, une ou deux masses et une ambiance. | [Profil expérimental](joule-boitier.md), [tests](../core/tests/joule_two.rs) |
| Fonctions externes | Fin de fichier acceptée pour une seule fonction autonome. Les fonctions locales d’un script conservent leur délimiteur. Constante `eps` en double et assertions logiques scalaires sans formatage. | [Tests](../core/tests/function_files.rs), [syntaxe de référence](https://www.mathworks.com/help/matlab/ref/function.html) |
| Courbes et surfaces de scripts | Coordonnées x, y et z en double dans Rust. Transfert séparé en WebAssembly pour la visionneuse. Les appels JSON et l’ancien protocole binaire restent disponibles. | [Sonde du worker](bench-figures-038.cjs), [intégration](../extension/test/core.test.cjs) |
| Normes par axe | `vecnorm` sur tableaux denses réels et complexes. Cache des valeurs singulières limité en taille et en nombre. | [Contrat](svd-038.md), [parité](../test/parity/norm_lanes.m) |
| Boucles continues et Zero-Pole | Ordonnancement spécialisé pour un sous-ensemble de boucles RK4. Bloc continu à entrée et sortie uniques, pôles et zéros réels. | [Cas analytique](asservissement.md), [tests](../core/tests/coupled.rs) |
| Résistance en courant continu | Profil électrothermique expérimental avec plusieurs chemins de refroidissement. | [Limites](joule-mixte.md), [bilan de puissance](../core/tests/joule_coupling.rs) |
| Courbes 3D denses | Tracé continu par segments, coordonnées conservées. Tirets et pointillés en une passe. | [Sonde Chromium](../extension/test/render.cjs), [exemple](../examples/spirales.m) |
| Normes et conditionnement | Ordres positifs réels et −Inf sur vecteurs, conditionnement en normes 1, infinie et Frobenius sur matrices carrées. | [Profils](svd-037.md), [SciPy](../test/parity/check_spectral_cycle.py) |
| Moteur CC en charge | Deux entrées et une sortie sélectionnable. Modèle local, sans validation de la réouverture sous Simulink. | [Profil](moteur-charge.md), [tests](../core/tests/loaded_drive.rs) |
| Rayonnement | Jusqu’à huit branches à coefficient constant dans un réseau thermique expérimental. | [Profil](rayonnement.md), [tests](../core/tests/radiation.rs) |
| Figures 2D et 3D | Transport binaire des coordonnées des scripts, projets et FIG vers la visionneuse. HTML intégré historique des applications conservé. | [Protocole MFP1](rust.md), [visionneuse](../extension/test/viewer.cjs) |
| Normes matricielles | Normes 1, 2, infinie et de Frobenius. Calcul natif spécialisé des valeurs singulières réelles. | [Limites et tests](svd-036.md) |
| Convection | Réseau thermique expérimental à coefficient constant. | [Exemple et limites](convection.md) |
| Traces binaires | Simulation dans la visionneuse et l’éditeur, import explicite des sorties dans la session. | [Transport](rust.md), [sonde VS Code](../extension/test/webview-roundtrip.cjs), [visionneuse](../extension/test/viewer.cjs) |
| Décomposition en valeurs singulières | Matrices denses réelles ou complexes jusqu’à 256 × 256, facteurs complets ou réduits, conditionnement en norme 2. | [Formes](svd-035.md), [MATLAB](../test/parity/svd_forms.m), [SciPy](../test/parity/check_svd_forms.py) |
| Tables d’étalonnage | Modes linéaire, Flat et Nearest 1D et 2D sur axes strictement croissants. Pas de splines, de tables à plus de deux axes ni de certification de l’export dans Simulink. | [Profil](etalonnage.md), [tests](../core/tests/lookup.rs) |
| Bilan de rotation | Option expérimentale propre au moteur. Travail, stockage, dissipation et résidu pour des réseaux linéaires. | [Conventions](bilan-rotation.md), [comparaison analytique](../core/tests/rotation_energy.rs) |
| Matrices binaires | API de session v1, doubles réels ou complexes non vides en colonnes, un million d’éléments au maximum. Pas de matrices creuses ni de tenseurs dans ce protocole. | [Contrat](rust.md), [hôte VS Code](../extension/test/vscode.cjs), [reprise](../extension/test/core.test.cjs) |
| Temps et fréquence | `spectrogram` sur vecteurs avec cinq arguments explicites et choix de plage facultatif. Fenêtres Tukey, Gauss et Blackman-Harris. Pas de réassignation. | [Périmètre](signal-034.md), [SciPy](../test/parity/check_timefreq.py), [MATLAB](../test/parity/timefreq.m) |
| Blocs scalaires | Quantification et arrondi. Édition de six blocs supplémentaires. Export SLX expérimental. | [Exemple et limites](quantification.md), [contrôles](../core/tests/quantization.rs) |
| Mécanique en rotation | Profil expérimental linéaire avec référence, inertie, ressort, amortisseur, couple et capteurs. Pas de réseau multicorps général. | [Conventions](rotation.md), [solutions analytiques](../core/tests/rotation.rs) |
| Scripts et projets .m | Partiel. Sélections, boucles, fonctions locales, anonymes et fichiers de fonctions. Classes valeur limitées. Résolution complète des packages et gestion générale des événements absentes. | [Projets](../core/tests/projects.rs), [hôte VS Code](../extension/test/vscode.cjs) |
| Calcul scientifique | Partiel. Matrices denses et creuses, tenseurs, solveurs et DSP. Pas de parité générale des types ni des toolboxes. | [Références](../test/parity/compare.py), [matrices creuses](../core/tests/sparse.rs) |
| Vecteurs et images | Produit vectoriel dense de même forme. Rotation, filtrage et corrélation sur tableaux. Pas de décodage PNG ou JPEG. | [Robotique](recherche-0.33.md), [images](imaging.md) |
| Sessions | Séquences transactionnelles, reprise bornée sur incident natif. Aucun résolveur de fichier dans une séquence. | [Transactions](../core/tests/sequence.rs), [worker](../extension/test/core.test.cjs) |
| MAT, CSV, Excel | Lecture et écriture partielles. Import v7.3 HDF5 limité. Pas de restitution générale des objets, formules, styles ou métadonnées. | [Allers-retours](../test/interop.py), [formats](rust.md#formats) |
| MLX, FIG | Extraction de code et affichage d’un sous-ensemble des figures. Pas d’édition fidèle. | [Extraction](../core/src/mlx.rs), [figures](../core/src/figures.rs) |
| SLX, MDL | Import partiel, copie modifiable et export limité au profil pris en charge. Blocs, connexions, sous-systèmes et simulation locale. Stateflow général absent. | [Contrat](rust.md), [éditeur](../extension/test/studio.cjs), [mesures](scope.md) |
| Physique, SSC | Expérimental. Composants et réseaux bornés. Aucun solveur général de réseaux multiphysiques. | [Réseaux](../core/tests/networks.rs), [références électriques](../test/parity/divider.m) |
| MLAPP, MLAPPINSTALL, MLTBX | Aperçu et activation explicite de sources reconnues. Les applications et installateurs arbitraires restent hors couverture. | [Extensions](../core/tests/addons.rs), [App Designer](../extension/src/AppDesigner.ts) |
| MEX et P-code | Identification des binaires. Interprétation limitée de certaines sources C. Aucun chargement de binaire ou déchiffrement. | [Noyaux](../core/src/kernel.rs) |
| GPU, calcul symbolique, parallélisme | Aucun moteur GPU ou symbolique général. Quelques produits parallèles natifs et sections isolées, sans équivalence générale avec le calcul distribué. | [Pistes et licences](recherche-0.33.md) |

## Vérifications du 21 décembre 2026

[Parité 0.50](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50764875283) sur b8fe33b avec MATLAB R2025b Update 7. Les quatre modes Linux couvrent chacun 379 sorties et 89 383 valeurs. Les cinq nouveaux cas des deux fichiers de tests ont passé les assertions MATLAB. Les matrices de 524 289 × 8 produites par MATLAB en v7.3 ont fourni 48 valeurs correctes par aperçu. Le lecteur a lu 66 215 octets du fichier non compressé et 14 261 du compressé. Le second fichier fait moins de 32 Mio sur disque, sa sonde appelle directement le lecteur des grands fichiers.

Les changements ultérieurs concernent les raccourcis, le renommage dans l’éditeur et les contrôles d’intégration. [Comparaison des gestes et limites](comparatif-050.md).

Les [six paquets de c4d6531](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50774796521) ont été contrôlés par SHA-256. 318 tests Rust, 135 tests sur chaque cible native, 132 tests WebAssembly et trois réservés au natif. Chaque rejeu Windows (portable, natif et automatique) a retrouvé les 379 sorties et 89 383 valeurs de la référence. [Vérification Marketplace](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50776257253) avec publish=false. Aucun déploiement.

Le [contrôle anticipé](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50775746053) a refusé la compilation encore en cours. Les contrôles de publication ont ensuite été rejoués sur les six empreintes de c4d6531. Les premières tentatives de la sonde de fin de fichier ont rencontré des erreurs de synchronisation de sélection. Avec ciblage explicite du document dans VS Code 1.151.1, le profil portable vierge a passé le parcours complet, dont les points d’arrêt, la conservation de la session, la section et la dernière ligne. Les tests de contrôleur utilisent une doublure VS Code. Ils ne valident pas à eux seuls les interactions graphiques.

### Recette VS Code et Playwright sous Windows

- Sur la [compilation 346eac6](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50774284802), le [test de renommage](projet-050.md) corrigé a contrôlé sur disque les deux fichiers avant le renommage, après celui-ci et après son annulation en portable. L’édition Windows a passé le parcours de débogage, de session, de sélection et de fin de fichier. La première recette avait révélé une déclaration éditée à l’ancien emplacement. La modification vise désormais le fichier déplacé. Le JavaScript de l’extension est identique dans les six paquets correspondants de 346eac6 et c4d6531.
- Sur c4d6531, installation des VSIX portable et Windows dans deux profils vierges de VS Code 1.151.1, chacun sur sa propre copie du projet. Playwright a observé **13/13** dans les deux panneaux Tests. Les passages précédents ont affiché entre 2 et 11 succès sur 13, avec notamment deux échecs dans testSuite050 sous Windows. La première observation du dernier panneau Windows a expiré sur le clic de l’onglet. Une nouvelle observation du même panneau a confirmé les 13 succès. Les temps de démarrage restent irréguliers. Le [scénario de débogage 0.50](debug-050.md) passe sur le VSIX Windows livré.
- Avec un adaptateur d’hôte, la grille de variables en français et anglais a passé tri, filtre et pagination sur les deux moteurs de 717fdca. La rotation, le zoom, le déplacement, le clavier, la sonde, les modèles et l’oscilloscope ont passé le parcours portable sur 717fdca. Le premier essai Windows a dépassé le délai de calcul de dix secondes. Le parcours a réussi sur c4d6531. Certaines fenêtres de recette ont nécessité une fermeture explicite après les assertions.
- Les paquets Linux et macOS ont été exercés sur leurs runners respectifs. Leur installation dans l’interface graphique de VS Code n’a pas été vérifiée.

## Vérifications du 18 décembre 2026

Les [compilations du commit c80fba7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50301441755) couvrent 316 tests Rust, 124 tests par cible native et 121 en portable avec trois cas réservés au natif. Les empreintes SHA-256 des six VSIX correspondent aux journaux de compilation. Le [contrôle de publication](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50303908150) a réussi avec publish=false. Aucun envoi au Marketplace.

Le [scénario VS Code](../extension/test/host049.cjs) vérifie F12 dans un package et un dossier privé. La condition k == 2 interrompt la boucle. Le pas entrant retrouve y égal à 2. Au retour, total vaut 12 et gap vaut 8. Le panneau Tests affiche huit succès dans un profil portable local isolé. Les VSIX portable et Windows x64 ont été testés dans des profils VS Code distincts. Playwright contrôle aussi les figures, la grille de variables et le studio de modèles avec un adaptateur d’hôte. Sous charge, le premier essai local du formatage a dépassé le délai de 10 secondes et un essai du débogueur a expiré en attendant la fin de session. Le formatage seul puis les 124 tests natifs en série ont réussi. Le parcours complet du débogueur a réussi dans deux profils neufs. Utiliser une copie de projet vierge par passage, car le test enregistre lib dans les paramètres du dossier après avoir contrôlé le diagnostic de dépendance manquante.

La [référence MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50299612040) exécute les quatre cas de test 0.49. Les quatre modes Linux vérifient chacun 374 sorties et 89 373 valeurs. Le rejeu Windows couvre le portable, le natif et la sélection automatique. Les deux fichiers MAT v7 et v7.3 générés par MATLAB ont été contrôlés séparément. Les modèles Simulink et Simscape restent limités aux cas couverts.

## Priorités historiques de la 0.49

- Séparer calcul, ordonnancement et transfert sur les cas instables. Vérifier les produits où plusieurs bandes changent et les simulations longues.
- Permettre le pas à pas dans les packages, puis étendre les conditions à l’indexation en lecture seule.
- Résoudre les collisions entre homonymes privés et publics, puis suivre les références qualifiées avant d’autoriser F2.
- Étendre la prise en charge des valeurs manquantes aux opérations restantes et à la persistance MAT.
- Ajouter les préparations de suite ou de classe et préciser la localisation des échecs.
- Étendre les contrôles sur des MAT MATLAB volumineux et couvrir davantage de dispositions HDF5 sans dépasser le budget de lecture.

## Autres priorités

1. Réduire le p95 de la trajectoire portable et de la galerie native. Isoler l’ordonnancement du worker, le décodage et le dessin. Mesurer les lectures après transition matricielle et la SVD en cas de réutilisation du cache.
2. Comparer les surfaces repliées et semi-transparentes sur plusieurs pilotes et densités de pixels. Mesurer le coût du premier envoi de la grille et la rotation après redimensionnement.
3. Vérifier les systèmes raides non linéaires avec événements sur des références externes et étendre les réseaux thermiques au-delà de deux masses.
4. Vérifier les tables sur des modèles Simulink externes. Inventorier les métadonnées et signaler les pertes avant export.
5. Étendre le [formatage](formatage.md) aux cas ambigus de syntaxe commande et tester davantage de projets externes en comparant leur exécution avant et après modification.
6. Vérifier la détection de rang à proximité du seuil et les options de conditionnement des systèmes denses avant d’étendre les signatures de `linsolve`.
