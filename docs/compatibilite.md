# Compatibilité de MATLAB Free 0.42.0

Les preuves portent sur les cas indiqués. Conserver les originaux et enregistrer les résultats dans de nouveaux fichiers. Une conversion peut omettre des propriétés inconnues.

| Domaine | État et limites | Vérification |
|---|---|---|
| Systèmes denses | `linsolve` carré inversible et surdéterminé de rang colonne plein. Options LT, UT et TRANSA. Seconde sortie de rang pour les systèmes surdéterminés couverts. `lsqminnorm` réel ou complexe avec seuil absolu facultatif. Pas de conditionnement réciproque en seconde sortie carrée. | [Guide](matlab-042.md), [cas MATLAB](../test/parity/systems.m), [SciPy](../test/parity/check_systems.py) |
| Matrices triangulaires | `tril`, `triu` avec décalage entier, `istril` et `istriu` sur matrices denses. | [Tests](../core/tests/systems.rs) |
| Systèmes couplés affines | Sources Ramp et Sin, décalage Bias évalués aux étapes RK4 et TR-BDF2. Matrice constante. Le modèle général reste nécessaire pour les non-linéarités. | [Rampe](../examples/asservissement_rampe.mdl), [contrôles analytiques](physique-042.md) |
| Trigonométrie | Tableaux denses. `deg2rad`, `rad2deg`, `sind`, `cosd`, `tand`, `asin`, `acos`, `atan`, `asind`, `acosd`, `atand`, `atan2`, `atan2d`, `hypot`. Couverture partielle du complexe et des valeurs non finies. | [Tests Rust](../core/tests/coordinates.rs), [contrôle indépendant](../test/parity/check_coordinates.py) |
| Coordonnées | `cart2pol`, `pol2cart`, `cart2sph`, `sph2cart`. Angles en radians, élévation depuis le plan xy, expansion implicite ciblée. | [Cas MATLAB](../test/parity/coordinates.m) |
| Rendu 3D | WebGL 2 expérimental sur `scatter3`, `mesh` et `surf`. Canvas par défaut et pour `plot3`. Jusqu’à 32 768 points ou sommets par appel depuis un script. Transparence et visibilité des facettes parfois différentes. | [Intel et SwiftShader](gpu-042.md), [Playwright](../extension/test/gpu.cjs) |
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
| Scripts et projets .m | Partiel. Sélections, boucles, fonctions locales, anonymes et fichiers de fonctions. Classes valeur limitées. Résolution complète des packages, événements et débogage pas à pas absents. | [Projets](../core/tests/projects.rs), [hôte VS Code](../extension/test/vscode.cjs) |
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

## Priorités suivantes

1. Réduire le p95 des petits appels isolés et des transferts de figures. Séparer la file du worker, le calcul et le décodage lors des mesures, en gardant les entrées variables.
2. Comparer les surfaces repliées et semi-transparentes sur plusieurs pilotes et densités de pixels. Mesurer le coût du premier envoi de la grille et la rotation après redimensionnement.
3. Vérifier les systèmes raides non linéaires avec événements sur des références externes et étendre les réseaux thermiques au-delà de deux masses.
4. Vérifier les tables sur des modèles Simulink externes. Inventorier les métadonnées et signaler les pertes avant export.
5. Étendre le [formatage](formatage.md) aux cas ambigus de syntaxe commande et tester davantage de projets externes en comparant leur exécution avant et après modification.
6. Vérifier la détection de rang à proximité du seuil et les options de conditionnement des systèmes denses avant d’étendre les signatures de `linsolve`.
