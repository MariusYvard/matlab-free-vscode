# Compatibilité de MATLAB Free 0.34.0

Les preuves portent sur les cas indiqués. Conserver les originaux et enregistrer les résultats dans de nouveaux fichiers. Une conversion peut omettre des propriétés inconnues.

| Domaine | État et limites | Vérification |
|---|---|---|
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

1. Réduire les copies vers la webview et le retour JSON des blocs To Workspace. Mesurer séparément le coût du dessin et la mémoire de l’hôte et du processus natif.
2. Étendre le corpus sur données variables aux systèmes mal conditionnés, FFT de tailles premières, SVD et scripts multifichiers de robotique.
3. Qualifier les conversions avec des inventaires de métadonnées et signaler toute perte avant export.
4. Ajouter des références de bilans énergétiques et d’événements hybrides avant d’étendre les réseaux physiques.
