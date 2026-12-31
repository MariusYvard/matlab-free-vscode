# Historique

## 0.73.0

- Run classes across nested packages, preserve handle aliases when properties change and resume from a checkpoint.
- Reuse small native response frames and gathered FFT samples. Compare shifted sample times, relay events and a mechanical network with switched damping.
- Exécutez des classes réparties entre paquets et reprenez les objets partagés après modification d’une propriété. Les réponses natives répétées et les calculs incrémentaux réutilisent davantage de données.
- Testez des horloges déphasées, un relais à seuil et un réseau mécanique à amortissement commuté. La couverture des outils MathWorks reste partielle.

## 0.72.0

- Run a multi-file sensor project with a value object, a shared handle, inheritance and protected setters. Restore signed zeros in durable session snapshots.
- Preserve integer classes and empty shapes in more scientific expressions. Check nonfinite inputs and extreme arguments.
- Reduce repeated command traffic and specialize single-row product updates and sparse FFT refreshes.
- Propagate inherited sample times in supported block graphs and solve additional constrained electrothermal circuits.

## 0.71.0

- Select a rectangular heatmap region with Enter and the arrow keys, inspect finite samples and export their coordinates to CSV. Press Escape to return to the whole matrix.
- Run the two-rate enabled subsystem and the two-source electrothermal examples within the supported simulation subset.
- Prepare recurring numeric calls while rechecking variable bindings. Preserve tensor-only workspaces during native worker recovery.
- Scale extreme inputs in linear detrending and complex solves, replay pivot warnings and honor project overrides of geometry functions.

- Decode, update and combine fixed-width words with bitget, bitset, bitshift, bitcmp, bitand, bitor and bitxor.
- Extend differential checks for numerical types, repeated commands and multirate simulation. Keep the historical expression corpus separate.

## 0.70.0

- Add signed and unsigned 8-, 16- and 32-bit conversions, rectangular solves, matrix functions and page-wise reductions.
- Preserve empty floating-point and logical arrays through MAT files and session recovery.
- Extend moving windows, detrend, hilbert, combinations, statistical moments and probability functions.
- Keep the Linux x64 package on the same minimum GLIBC symbol version as 0.69.

- Extend broadcasting and reductions on multidimensional arrays, complex scientific functions, sorting and statistical distributions.
- Query inherited class properties and public methods with isprop and ismethod.
- Solve supported loops with multiple saturation blocks and electrothermal circuits with stacked voltage sources.
- Reuse FFT stages, group large native replies on Unix and compress repeated JSON over the negotiated worker channel.
- Collect surface depth bounds in the projection pipeline and preserve exact painter order.

## 0.69.0

- Integrate arrays along a selected dimension, including nonuniform grids and complex signals. Extend Weibull calls and support logical observations in selected probability distributions.
- Validate named options in multiple structures and call unary local validators on inputs and outputs.
- Infer vector feedback widths from connected lanes and solve small affine loops with one saturation and a unique monotone solution.
- Add fixed and controlled heat flow sources to the electrothermal solver. See examples/thermal069.mdl.
- Reuse small IPC frames and avoid creating strings for unchanged variable reports. Reuse FFT stages on supported sparse changes, with a full transform fallback.
- Measure full cycles and duty in Scope. Use J/K for crossings, Shift+J/K for complete cycles and R to read the 3D view angles.

## 0.68.0

- Accept a trailing options structure, name-value pairs and literal membership validators. Try the calibration script in examples/options068.m.
- Compile small affine feedback components before integration. Route vector channels through virtual buses and allow feedback through vector Unit Delay blocks of known width.
- Solve massless thermal junctions with nonlinear radiation and tabulated heat transport in the electrothermal solver.
- Reuse stages of eligible sparse-edit FFTs after an exact check on admission. Share XY projection on linked surfaces and report interpolated threshold crossings and time above threshold in Scope.
- Extend digital filter coefficient conversions. Scope and limitations are documented in the repository.

## 0.67.0

- Parse positional input and output validation blocks for local functions, project files and class methods. Evaluate defaults in the callee and validate requested outputs on normal and early returns.
- Share validation between properties and arguments. Support numeric precision conversion and typed scalar properties. Repeating inputs are grouped into validated cell arrays. Named options, repeating output declarations and arbitrary custom validators remain unsupported.
- Execute nested switch statements with lazy case evaluation and cell alternatives. Return a variable number of outputs and grow cell arrays on indexed writes.
- Add a MATLAB reference project covering typed methods, validation failures, dispatch, outputs and recovery.

## 0.66.1

- Reuse unchanged branches of eligible ARM64 complex forward FFTs after an exact check against the full transform. Fall back on missing edit history.
- Track edits to reconstructed operands and update small sets of rows or columns without overwriting aliases.
- Reuse native request storage and dispatch queued worker calls in arrival order. Flush isolated text after a quiet interval.
- Support literal numeric bounds on class properties with mustBeGreaterThan, mustBeGreaterThanOrEqual, mustBeLessThan, mustBeLessThanOrEqual and mustBeInRange.

## 0.66.0

- R3 reuses FFT scratch space and binary responses, repacks unchanged right operands for incremental row updates and batches linked 3D view updates.

- Preserve single precision across more operations, align scalar FFT padding and quantile endpoints, and support dense set operations and numeric membership.

- Run scalar recurrences with a guarded register program and iterate over matrix columns and cells.
- Check class property dimensions and numeric validators before updating shared handles.
- Browse archived MATLAB examples offline. Add structured matrices, sliding statistics, polynomial fits and signal analysis.
- Inspect surface differences, trace signals and measure time-weighted Scope intervals.
- Extend vector Simulink paths and thermal networks with junctions. See the supported subsets in the 0.66 notes.

## 0.65.0

- Recompute a single edited row directly on ARM64 and WASM SIMD for short dense products. Group large Unix pipe responses.
- Retain more small FFT plans and avoid redundant input copies on medium odd ARM64 transforms.
- Batch linked surface rotations and redraw local height edits within the affected area.

- Reuse matrix storage for incremental products through 65,536 coefficients per buffer. Reproject surface heights on unchanged XY grids.
- Add 48 statistical and signal functions, sampled transition detectors, interval tests and physical signal conditioning on supported sensor paths.

- Synchronize surface probes, inspect sections and export their samples. Explore matrix cells from the keyboard.
- Import independent electrothermal networks with shared controls. Stream up to 64 measurement channels in supported binary views.
- Add signed Pascal matrices, single-precision conversions, new Bessel and probability functions, and sparse diagonal construction and extraction.
- Restore sparse matrices and single-precision values in local object snapshots. Keep the existing readers and data limits.
- Repair retired buffers from verified edits, including product rows, and separate replay policy from worker transport.

## 0.64.0

- Recover supported object graphs across restarts, including aliases, cycles and deleted handles. Check abstract class implementations.
- Add betainc, gammainc, besseli, psi, complex and fractional Bessel cases, and disjoint or nested polygon boundaries.
- Run a thermally coupled bridge and a triggered discrete filter. Press R to repeat Scope readouts.
- Track writes to smaller matrix panels, reuse private FFT buffers and defer project lookup until needed.

## 0.63.0

- Run selected handle subclasses, restricted methods, object lists and deal. Recover repeated committed changes after worker loss.
- Evaluate real special functions, complete elliptic integrals, Pascal and Hilbert matrices and simple polygon geometry.
- Simulate coupled electrical heating and multirate direct-form filters. Fix a one-sample reset delay.
- Navigate Scope peaks with N and P. Reuse viewport paths and orthographic depth order. Checkpoint eligible native sessions.
- Reuse FFT outputs and refine incremental dense products. Add separate allocation, GC and Apple Silicon diagnostics.

## 0.62.0

- Run supported handle objects and homogeneous object arrays. Preserve aliases and restore committed changes after a worker restart.
- Apply elementary operations, concatenate dense arrays across dimensions, multiply pages and resample signals. Reuse verified edit traces in incremental products.
- Simulate branched thermal networks and discrete filters with variable coefficients. Inspect voltage and heat flow on supported SLX models.
- Jump to visible Scope extrema, navigate long signals and trajectories by keyboard, and defer plot3 probe geometry until needed.
- Show focused examples and links to official documentation for 230 function names. A passing example covers only its tested inputs.

## 0.61.0

- Run scalar value classes in nested packages, including simple inheritance and external methods. Compute sparse products with multiple right-hand sides.
- Assign numerical blocks across dimensions. Use cosine transforms, Fourier interpolation and seven more signal windows.
- Read supported instrumented electrothermal SLX models, run two thermal masses and reset discrete filters with coefficient inputs.
- Link vertical axes by unit and group, select a reference channel in Scope and stream CSV measurements into new local files.
- Reduce worker copies and separate signal geometry from drawing.

## 0.60.0

- Link horizontal limits between compatible plots and export numeric measurements to a new CSV. Adjust the 3D camera in degrees.
- Separate signals into synchronized Scope lanes. Plot signed differences, jump to the largest visible absolute difference and inspect active and idle steps when available.
- Extend interp1 to piecewise cubic methods, handle symmetric multidimensional inverse FFTs and avoid full copies on eligible matrix edits.
- Multiply a sparse MAT v7.3 variable by a vector without expanding the matrix. Resolve class folders across project paths.
- Simulate direct form II discrete filters and electrothermal resistors with internal thermal capacity on supported models.
- Reuse short WASM memory views and the native timeout between adjacent calls. Add opt-in transport diagnostics.

## 0.59.0

- Follow X across plots and label the units of readings. Pin a sample in 3D, measure XYZ differences, and recall a saved camera view.
- Overlay a reference run on matching Scope channels and time grids. Read pointwise differences, visible peak error and times in seconds, milliseconds or microseconds.
- Coalesce variable list updates and replay bounded closed assignments with a final deterministic display. Keep the output of each invocation.
- Reduce retained storage in selected incremental products and reuse scratch space for eligible real FFTs.
- Inspect sparse data without expansion and navigate class folders and accessors.
- Explore interrupted control clocks and coupled thermal networks.

## 0.58.0

- Inspect 2D series with a pinned reference, crosshairs, zoom, pan and live differences. Switch 3D surfaces to wireframe and align the camera with XY, XZ or YZ.
- Inspect visible samples in the scope with a dark display, peak-to-peak, mean and RMS. Recognize diagram blocks by their symbols.
- Preserve supported sparse variables when saving a new MAT v7.3 file. Follow inherited properties in class definitions.
- Batch bursts of output, guard debug session teardown, update more matrix rows and columns incrementally and pack long real FFTs in one pass.
- Insert or skip multirate events and inspect energy balances in RC and RL examples.

## 0.57.0

- Edit a finite real scalar or matrix cell while the debugger is paused. Refresh previews and reject stale matrix references after resuming.
- Inspect MAT v7.3 structures and sparse matrices with bounded reads. Import selected sparse ranges as dense arrays.
- Follow class constructors with nested arguments in simple assignments.
- Reuse prepared matrix panels across simultaneous edits. Read eligible power-of-two FFT inputs directly.
- Encode short native requests into their pipe frames. Preserve recovery with UTF-8 input.
- Offset two discrete feedback clocks and inspect energy, dissipation and residuals in supported electrical circuits.

## 0.56.0

- Recompute intersecting edits to both operands of eligible dense products. Reuse FFT storage across eligible batches.
- Reuse the last silent, self-contained script in the worker. Measure fresh calculations separately with optional native timing frames.
- Keep mixed checkpoint restoration on the native engine. Recover committed changes on interactive worker exit and report incomplete journals.
- Jump to a matrix cell by row and column. Follow inherited public methods in simple cases, inspect nested MAT cell references and run length assertions.
- Explore connected blocks, sample a feedback loop at multiple periods and check compatible parallel capacitor constraints.

## 0.55.0

- Reuse compiled simulation plans across horizon sweeps while resetting initial state, and specialize two-state RK4.
- Recycle unaliased FFT vector outputs, handle up to eight changed matrix bands and selected right-hand column updates, and consolidate real SVD validation.
- Inspect supported top-level HDF5 cell references and navigate public methods of directly constructed instances.
- Restore bounded mixed numeric and text sessions, including missing string elements. Keep numeric v1 checkpoints readable.
- Share operation policy across recovery journals, diagnose native startup timeouts and split the solver and simulation modules.

## 0.54.0

- Group sparse matrix edits into a single panel, reuse strided FFT storage and handle contiguous odd-length batches.
- Specialize single-state RK4, cache one bounded standalone binary simulation and support dynamic MIMO feedback.
- Cancel pending dependency resolution while retaining the current worker and committed session.
- Navigate class constructors and public static methods. Handle missing numeric samples and string labels in supported operations and TestCase scenarios.
- Preview and import supported real/imag compound HDF5 matrices.

## 0.53.0

- Save, restore and delete an opt-in, workspace-local numeric snapshot with pre-commit verification.
- Edit real matrix entries with guarded undo. Resolve wildcard package imports and flag collisions.
- Distinguish string arrays from character data for a documented subset of operations.
- Cascade small MIMO state-space systems and close loops with a static gain matrix.
- Reduce copying for shared odd-length transforms and compare cached matrix regions by blocks on native and portable engines.

## 0.52.0

- Compact eligible numeric histories into checked in-memory snapshots for faster recovery.
- Import a bounded MAT selection into a new variable. Existing names are protected by a single Rust transaction.
- Resolve private and explicit imported functions in more scripts, navigate nested fields and exercise parameter pairs in TestCase.
- Stream groups of columns during real SVD, avoid redundant grid copies and specialize trigonometric loops used by spectral scripts.

## 0.51.0

- Interrupt a running workspace request and replay committed inputs on the next request, within a bounded in-memory history.
- Inspect matrix slices, resolve private references and test selected classes and array inequalities.
- Add field access and removal, text extraction and cell string checks.
- Reuse the packed right operand for sparse row edits, specialize real triangular solves and dispatch real SVD to AVX2 on supported x64 processors.

## 0.50.0

- Run and advance with Shift+Enter. Optionally bind Ctrl+Enter or Cmd+Enter to the current section. Access local hover help from the editor menu.

- Step into supported package and private calls. Inspect matrix elements, watch indexed values and use hit counts and logpoints.
- Find qualified references and rename unambiguous package functions across files. Recognize selected explicit imports in scripts.
- Run a subset of parameterized TestCase methods, suite fixtures and expected assertion errors.
- Add character-vector split, cell joins, decimal conversion and limited scalar formatting. Recompute up to four changed row bands of dense products.
- Read larger origin chunks in selected HDF5 previews. Add optional worker timings for diagnostics.

## 0.49.0

- Debug supported multi-output calls and stop on scalar conditions. Navigate and execute qualified packages and private helpers in trusted local projects.
- Run a subset of TestCase methods and function-based tests with per-test setup and teardown. Use strcat and strsplit on character vectors.
- Preview selected compressed Level 5 variables and numeric HDF5 v7.3 arrays in large local files. Reuse unchanged product rows and the first RK4 stage on eligible fixed steps.
- En français, le débogueur accepte plusieurs sorties et des conditions scalaires. Les projets locaux peuvent résoudre des fonctions dans +nom et private. Le panneau Tests reconnaît certaines classes et étapes de préparation et de nettoyage. Les grands fichiers MAT bénéficient de nouveaux aperçus en lecture seule.

## 0.48.0

- Step into supported local and neighboring MATLAB functions, inspect each stack frame and return to the caller.
- Find references in closed files and preview function renames. Compatibility reports identify likely toolbox APIs and resolved project calls.
- Discover individual function-based tests in Test Explorer. Inspect double matrices in pages and preview large uncompressed Level 5 MAT arrays without importing them.
- Specialize the small continuous SISO response calculation while preserving the RK4 stages.
- En français, F11 entre dans les fonctions admissibles et F2 prépare le renommage. Le panneau Tests distingue les fonctions de test. L’analyse indique les dépendances possibles et la vue des données propose des aperçus bornés.

## 0.47.0

- Navigate to function definitions, find calls in open documents and inspect parameter hints. Configure project folders with matlabFree.sourceFolders.
- Step into supported multiline loops and branches, set breakpoints and inspect each iteration. Function bodies remain atomic.
- Run saved MATLAB assertion scripts from Test Explorer in separate sessions. This covers script tests only.
- Sort numeric arrays and rows with stable indices. Search and transform text and cell arrays within the documented subset.
- En français, F12 ouvre une fonction, Maj + F12 retrouve les appels dans les fichiers ouverts et le débogueur suit les boucles. L’explorateur de tests exécute les scripts avec assert à la demande. Le moteur ajoute le tri et des fonctions de texte.

## 0.46.0

- Check .m files or folders before running. Review uncertain calls, MEX and P-code dependencies and simple matrix product mismatches in the Problems panel.
- Debug a saved script with breakpoints, step over a block, inspect numeric variables and follow output in an isolated session. No stepping inside functions or loops.
- Analyze optional arguments and run more existing scripts with block comments, clearvars, exist for variables, varargin and argument count checks.
- En français, l’analyse des fichiers et dossiers signale les incompatibilités probables et les appels à vérifier. Le débogueur s’arrête au début des instructions du script. Les corps de boucle et les appels restent indivisibles. Le moteur reconnaît davantage de commandes d’initialisation et de fonctions à arguments facultatifs.

## 0.45.2

- English and French Marketplace guide. VS Code now localizes the extension description, command titles, engine setting and block editor name. The computation engine is unchanged.
- Guide Marketplace en anglais et en français. VS Code adapte la description, les titres des commandes, le réglage du moteur et le nom de l’éditeur de blocs à la langue choisie. Le moteur de calcul reste inchangé.

## 0.45.1

- Nouvelle icône de MATLAB Free avec une surface 3D orange et une bulle « FREE » sur le Marketplace et dans VS Code. Les six éditions partagent la même icône.

## 0.45.0

- Calcul des valeurs singulières de matrices carrées par blocs diagonaux indépendants, avec prise en charge des coefficients complexes.
- Réutilisation de la réponse des affectations numériques autonomes et silencieuses. Une écriture dans la session invalide la réponse.
- Réemploi des axes divisés par un scalaire et des tableaux trigonométriques. Indexation des sondes 3D et réduction des synchronisations WebGL 2.
- Localisation des seuils du bloc Relay entre deux sorties avec RK4, RK4 adaptatif et TR-BDF2. Prise en charge de plusieurs masses thermiques compatibles sur un même nœud.
- Réductions multidimensionnelles avec `sum`, `prod`, `mean`, `any` et `all`.

## 0.44.0

- Réutilisation des pivots et des coefficients d’élimination pour un système carré dont seul le second membre change.
- Transmission des variables et de la première commande matricielle en un seul message. Réinitialisation de l’instance scalaire avant réemploi.
- Calcul des valeurs singulières réelles par réduction de Householder et itérations QR en WebAssembly avec reprise par le solveur général en cas de difficulté numérique.
- Positions 3D quantifiées sur 16 bits et reconstruction des axes des grilles régulières dans WebGL 2. Les sondes conservent les coordonnées d’origine.
- Ajout de `cummax` et `cummin`. Extension des cumuls aux axes multidimensionnels, au parcours inverse et aux valeurs manquantes.
- Améliorations de TR-BDF2 pour les systèmes linéaires, des blocs scalaires et des conversions d’unités thermiques.

## 0.43.0

- Partage de la classification réelle ou complexe des matrices et réemploi du dernier produit élément par élément lorsque les deux tampons restent identiques.
- Exécution directe des expressions scalaires bornées en WebAssembly et transfert de session vers le worker pour les autres calculs.
- Sommets partagés et couleurs indexées sur GPU pour les maillages et surfaces. Réduction des octets transférés pour les nuages de points.
- Six fonctions de réorganisation des tableaux et rotation des cellules et structures 2D.
- Newton amorti, systèmes non linéaires à un ou deux états et conversions d’unités thermiques supplémentaires.

## 0.42.0

- Stockage direct des scalaires réels et complexes, transfert compact des séquences courtes et récupération des résultats en une seule analyse JSON.
- Rendu WebGL 2 expérimental pour les maillages et surfaces, avec retour à Canvas. Les nuages de points et les lignes 3D peuvent atteindre 32 768 points par tracé.
- Résolution de systèmes denses avec `linsolve` et `lsqminnorm`, extraction et détection de matrices triangulaires.
- Extension du solveur TR-BDF2 pour les systèmes couplés et les entrées variables, conduction cylindrique à conductivité tabulée.

## 0.41.0

- Écriture UTF-8 directe des petites sources dans WebAssembly, réutilisation des grilles et des affectations arithmétiques constantes consécutives.
- Choix automatique affiné pour les petites matrices et les FFT courtes sous Linux x64.
- WebGL 2 expérimental pour les nuages de points 3D avec retour à Canvas.
- Trigonométrie en degrés et conversions cartésiennes, polaires et sphériques.
- Blocs Math et Sqrt, conduction plane à conductivité tabulée.

## 0.40.0

- Formatage local des fichiers MATLAB, du document ou des lignes sélectionnées. Intégration à l’enregistrement sur demande via VS Code.
- Affichage 3D optimisé pour les nuages de points, maillages et surfaces en partie hors champ, sans modifier les coordonnées inspectées.
- Gradient de tableaux, dérivée et primitive de polynômes avec `gradient`, `polyder` et `polyint`.
- Bloc Trigonométrie à treize opérateurs et conduction thermique plane ou cylindrique à conductivité constante.

## 0.39.0

- Commande d’ouverture des fichiers, association MATLAB pour les scripts .m, coloration Simscape pour .ssc et inventaire passif des archives .mltbx et .mlappinstall.
- Rendu 3D adapté à la densité de pixels, réutilisation des faces et simplification des traits continus avec conservation de chaque point pour la sonde.
- Transfert texte des petites commandes, réutilisation de la réponse aux affectations littérales identiques et cache SVD étendu à 32 matrices de taille 64 × 64.
- Normalisation selon une dimension, bloc Zéros et pôles discrets, réutilisation des factorisations pour les systèmes linéaires raides et modèle électrothermique à deux masses.

## 0.38.0

- Fermeture implicite d’une fonction externe unique en fin de fichier, constante `eps` et assertions logiques scalaires.
- Colonnes de coordonnées Rust pour les courbes et surfaces, avec transfert séparé des métadonnées en WebAssembly.
- Cache SVD de 32 entrées maximum, limité par la mémoire, et calcul des normes par axe avec `vecnorm`.
- Calcul RK4 spécialisé pour certaines boucles continues et bloc Zero-Pole à coefficients réels pour une entrée et une sortie.
- Couplage expérimental de l’effet Joule, de la conduction thermique, de la convection et du rayonnement.

## 0.37.0

- Tracé par segments des courbes 3D continues et réutilisation des points projetés pendant la rotation.
- Réponses compactes pour les petits calculs et écouteurs persistants par session.
- Cache de quatre spectres au maximum, normes vectorielles généralisées et conditionnement en normes 1, infinie et de Frobenius.
- Réutilisation des tampons en intégration RK4, moteur CC avec charge et rayonnement thermique expérimental.

## 0.36.0

- Les courbes, nuages de points, maillages et surfaces passent par un tampon binaire. Le panneau se réutilise entre deux calculs.
- La première commande démarre le worker directement. Le moteur accélère le décalage et la mise à l’échelle des signaux et ajoute un calcul natif des valeurs singulières réelles.
- Normes matricielles, tables à paliers et au plus proche voisin, convection thermique expérimentale avec conversion de températures.

## 0.35.0

- Transfert direct des traces binaires à la visionneuse, à l’éditeur et aux variables de la session.
- Préparation vectorisée des grilles trigonométriques en WebAssembly et mise à l’échelle exacte par puissances de deux.
- SVD complète ou réduite, valeurs en vecteur ou matrice et conditionnement en norme 2. Réutilisation du spectre compatible entre calculs.
- Tables de calibration 1D et 2D. Bilan énergétique expérimental des réseaux linéaires de rotation.

## 0.34.0

- Transport binaire des traces et API de matrices denses réelles ou complexes. Les anciennes commandes restent disponibles.
- Réutilisation des vecteurs de sinus et cosinus identiques dans les calculs de spectres. Vérification intégrale des entrées avant réutilisation.
- Spectrogrammes et fenêtres de Tukey, Gauss et Blackman-Harris.
- Quantification et arrondi scalaires, six blocs supplémentaires dans la palette, simulation de réseaux linéaires en rotation et reconnaissance d’un profil d’amortisseur visqueux.

## 0.33.0

- Commande **Enchaîner les sections dans la session** avec sorties numérotées et figures dans VS Code.

- API de session avec séquences atomiques de 1 à 32 scripts. Les commandes dépendantes partagent leurs variables et un seul échange binaire.
- Cache par session pour certains produits, puissances, résolutions linéaires et transformées de Fourier. Les données modifiées déclenchent un nouveau calcul.
- Mesures dans l’oscilloscope par deux curseurs, au clavier ou à la souris.
- Calcul vectoriel avec cross, corrélations 2D et rotations de matrices. Extension du filtrage d’image aux noyaux pairs et à la sortie complète.

## 0.32.0

- Sélection automatique du moteur selon le calcul, avec conservation du moteur de la session jusqu’à `clear` et option `native`.
- Paquets Linux ARM64, macOS Intel et Apple Silicon, en complément de Windows x64, Linux x64 et du portable.
- Contrôle de l’architecture et essai des deux moteurs depuis chaque VSIX natif extrait.

## 0.31.0

- Produits matriciels SIMD en WebAssembly et réutilisation des matrices réelles dans les puissances.
- Imbrication des commandes discrètes et propagation des réinitialisations aux descendants.
- Éditeur enrichi d’une machine synchrone triphasée et de deux convertisseurs PWM.
- Neuf fonctions de traitement d’image et exemple de segmentation en quatre vues.

## 0.30.0

- Reconstitution SIMD128 des spectres réels en WebAssembly.
- Conception de filtres FIR par fenêtre de Hamming et filtrage aller-retour sur vecteurs ou colonnes.
- Simulation discrète des sous-systèmes activés ou déclenchés, avec maintien ou réinitialisation.
- Trois blocs électromécaniques dans l’éditeur, avec sélection du courant ou de la vitesse moteur.

## 0.29.0

- Ajustement non linéaire par moindres carrés avec bornes simples.
- Espaces de travail persistants dans l’API v1 des extensions VS Code.
- Étiquettes globales et à visibilité limitée entre sous-systèmes virtuels.
- Capacité drain-source et diode de corps en option sur les MOSFET idéaux.
- Calcul du demi-spectre réel et partage du plan FFT sur les colonnes.

## 0.28.0

- Résolution de systèmes non linéaires réels avec `fsolve`.
- Filtres Butterworth passe-bande et coupe-bande et simulation de MOSFET idéaux N et P.
- Requête groupée pour une simulation de projet et nouvelle API `evaluateBatch`.
- Réduction des copies en FFT réelle et réutilisation des valeurs singulières à données identiques.

## 0.27.0

- Résolution directe de systèmes creux carrés et gradient conjugué avec préconditionnement diagonal optionnel.
- Conception de filtres numériques Butterworth passe-bas et passe-haut.
- Diodes à seuil dans les réseaux électriques Foundation pris en charge.
- FFT natives par lots et retour du parallélisme pour les produits réels intermédiaires sous Windows.

## 0.26.0

- Matrices creuses réelles, complexes et logiques en colonnes compressées, calcul et fichiers MAT niveau 5.
- Réutilisation des plans FFT pour Welch et les périodogrammes. Transformées réelles par colonnes de longueur paire.
- Intégration TR-BDF2 pour les circuits électriques RLC linéaires en mode raide.
- Envoi direct du code des projets et seuil de parallélisation relevé pour les produits réels.

## 0.25.0

- Extrema glissants `movmin` et `movmax`, bloc Zone morte à seuils fixes.
- Puissances matricielles par carrés successifs, FFT native avec AVX si disponible et parallélisme sur les grands produits réels.
- Réduction des copies des échanges binaires et regroupement des petites réponses natives.

## 0.24.0

- Deux éditions autonomes, portable WebAssembly et native avec WebAssembly en secours.
- Session Rust persistante pour les scripts, les données, les diagrammes et les simulations.
- Commande « MATLAB: Afficher le moteur actif » et paramètre `matlabFree.engine`.
- Reprise des entrées validées en mémoire après une interruption du processus natif.

## 0.23.0

- Sérialisation directe des métadonnées des variables vers le Worker de VS Code.
- Accélération de `sin` et `cos` sur grilles régulières et des filtres réels d’ordre deux.
- Calculs `movmean`, `movsum` et différences successives par axe.
- Générateur d’impulsions temporel et échantillonné dans l’éditeur et le simulateur.
- Commandes électriques multiples et génération de signaux physiques par branche.

## 0.22.0

- Accélération de la FFT réelle, de la lecture de matrices littérales et du produit 2 × 2.
- Décomposition réelle pour `svd(A)`, parcours des produits complexes par colonnes et optimisation du calcul matriciel dense.
- Ajout de `hilbert`, `conv2` et des options `symmetric` et `nonsymmetric` de `ifft`.
- Bloc Rampe dans la bibliothèque, l’import et la simulation.
- Conversion des tensions et courants avec préfixes SI aux frontières des réseaux électriques.

## 0.21.0

- Copie à l’écriture des tableaux numériques et mise en cache du type réel ou complexe.
- FFT SIMD, plans réutilisés, calcul en place et transformées sur tableaux multidimensionnels.
- Commande d’exécution parallèle de sections indépendantes dans des sessions isolées.
- Blocs de saturation et de zone morte à bornes variables. Sources électriques alternatives.

## 0.20.1

- Multiplication optimisée des matrices réelles denses de taille suffisante.
- Réduction des allocations pour les calculs élément par élément et calcul direct de `sin` et `cos` sur les réels finis.

## 0.20.0

- Comparaison directe des sorties Rust avec MATLAB R2025b et un modèle SLX produit par Simulink, hors de l’extension.
- Filtrage réel et complexe par ligne ou colonne, états initiaux et finaux et traitement par segments.
- Matrices d’état importées depuis un script, saturation et initialisation externe des intégrateurs, PI continu borné et maintien du premier ordre.
- Générateurs carrés ou sinusoïdaux, expressions de deux transferts et échantillonnage des sorties vers la session.

## 0.19.0

- MEX C élément par élément avec deux matrices de même taille ou une matrice et un coefficient scalaire.
- Échanges explicites entre la session Rust et la visionneuse de modèles. L’API v1 ajoute `simulateProject`.
- Signaux temporels, expressions de paramètres, groupes imbriqués, transferts continus, retards, relais et limitations de pente.
- Actions App Designer conditionnelles, mises à jour atomiques et arrondi décimal ou significatif.
- Composants SSC à deux bornes avec identifiants locaux, équations réordonnées et conductances.

## 0.18.0

- Passerelles C MEX pour calculs réels scalaires ou élémentaires, diagnostic P-code et MEX natifs.
- Aperçu des applications App Designer, actions numériques et courbes dans VS Code, lecture de paquets MLAPPINSTALL.
- Bloc Fonction, expressions scalaires et cinq formes de composants SSC dans les bibliothèques actives.
- API v1 enrichie de `evaluateMex`, `extractApp` et `inspectComponent`.

## 0.17.0

- Activation locale de sources et modèles depuis un dossier ou une archive MLTBX ou ZIP, avec confirmation et désactivation.
- Insertion d’une copie de bloc externe, bus virtuels imbriqués et régions Stateflow parallèles indépendantes.
- API VS Code version 1 pour calculer, examiner un fichier MAT, lire un diagramme et simuler.
- Chauffage par effet Joule avec retour thermique, équations implicites avec `ode15i`, densités `pwelch` et `periodogram`, champs 2D `quiver` dans les scripts et FIG compatibles.

## 0.16.0

- Sous-systèmes à 1–4 entrées et 1–4 sorties, mélangeur, noms des ports et protection des liaisons.
- Lecture des états exclusifs imbriqués et vue des transitions Stateflow.
- Réseaux thermiques et mécaniques en translation, méthode TR-BDF2 et fonction `ode23tb`.
- Réponse des filtres avec `freqz` et `impz`, fenêtres, conversions de décibels et statistiques.
- Plan du code, recherche dans les fichiers MAT et lecture des valeurs 2D, polaires et d’histogramme.

## 0.15.0

- Édition de sous-systèmes imbriqués, navigation par niveau et export expérimental SLX.
- Bibliothèque de 36 blocs avec Mux, Demux, Bus Creator et Bus Selector.
- Lecture de certains automates Stateflow échantillonnés avec mémoire, fronts et temporisation.
- Sous-pas adaptatifs pour RK4 et Euler arrière. Sources de tension et de courant sur circuits RLC.
- Treize fonctions numériques supplémentaires et lecture FIG des classes d’histogramme et des coordonnées polaires.

## 0.14.0

- Bibliothèque de 31 blocs, modèle de boucle PID, duplication, placement automatique et historique de vue.
- Création d’une copie MDL modifiable depuis un schéma MDL ou SLX compatible, avec aplatissement des sous-systèmes.
- Comparaisons, commutateurs, portes logiques, retards entiers, entrées vectorielles constantes avec sélection, PI discret limité et arrêt de simulation.
- Saisie de scénarios scalaires et traduction de certains diagrammes de décision Stateflow sans état.

## 0.13.0

- Bibliothèque illustrée avec cinq familles, recherche bilingue, insertion au clavier et glisser-déposer.
- Création et modification de schémas de blocs plats dans VS Code, avec 17 types de blocs, propriétés, déplacement, câblage et simulation dans le panneau.
- Enregistrement dans un fichier local `.mdl` et réouverture des schémas de l’éditeur. Les documents étrangers restent protégés en lecture seule.
- Bornes distinctes et noms accessibles au clavier dans la visionneuse de schémas physiques.

## 0.12.0

- Modèles d’état à plusieurs entrées et sorties. La galerie sépare les réponses par canal.
- Modèles référencés dans le même dossier, avec navigation et simulation de la boucle complète en espace de confiance.
- Calcul de la force contre-électromotrice d’un moteur BLDC à vide à vitesse imposée.
- Premières classes valeur avec propriétés, constructeur et méthodes publiques dans un fichier voisin.
- Intervalles asymétriques avec `errorbar` et lecture des barres d’erreur verticales de figures FIG compatibles.

## 0.11.0

- Systèmes échantillonnés, PID, représentations d’état et discrétisation par maintien d’ordre zéro.
- Diagrammes de Bode et de Nyquist interactifs avec lecture des valeurs au clavier.
- Simulation de sous-systèmes virtuels imbriqués et de circuits électriques simples avec composants R, L et C.
- Lecture des marqueurs, de l’épaisseur des traits et des axes logarithmiques ou inversés sur les courbes FIG compatibles.

## 0.10.1

- Saisie des paramètres scalaires nommés du modèle avant simulation. Les coefficients simples comme `1/R` et `2*K` sont calculés dans le moteur Rust.
- Les paramètres manquants et les divisions par zéro sont signalés sans modifier le modèle.

## 0.10.0

- Moteur Rust de simulation continue à pas fixe pour les schémas MDL et SLX scalaires compatibles. Prise en charge des boucles avec état, intégrateurs, gains, sommes et fonctions de transfert.
- Oscilloscope multivoie avec sélection temporelle, curseur, navigation au clavier et affichage des valeurs.
- Calculs de commande et de filtrage sur vecteurs réels avec `tf`, `dcgain`, `feedback`, `step`, `impulse`, `lsim` et `filter`.
- Figures HG compatibles enrichies des séries par colonne, couleurs RVB, styles de ligne, titres et noms d’axes accessibles.

## 0.9.1

- Galerie de figures adaptée à la largeur du volet et au thème de VS Code. Affichage en grille, en colonne ou sur une figure agrandie.
- Synchronisation facultative des vues 3D, grille de référence, échelle des hauteurs et lecture des coordonnées au survol.
- Graduations 2D de taille stable et palette commune aux surfaces et cartes de valeurs.

## 0.9.0

- Décompositions matricielles, intégration, recherche de racines et résolution adaptative de systèmes différentiels.
- Indexation de tableaux numériques multidimensionnels et de tableaux de structures. Échange MAT Level 5.
- Figures en grille, graphiques 2D et vues 3D avec rotation, déplacement et zoom.
- Aperçu des séries de fichiers FIG et des schémas SLX et MDL compatibles en lecture seule.
- Import et export de matrices CSV et XLSX.
- Suggestions de fonctions et de variables, signatures au survol et diagnostics de structure dans les fichiers MATLAB.

## 0.8.1

- Le VSIX utilise exclusivement le moteur Rust intégré. Les raccourcis et commandes partagent la même session.

## 0.8.0

- Filtrage par masques logiques, affectations conditionnelles et recherche avec `find`.
- Conservation des tableaux logiques lors des échanges MAT Level 5.
- Fonctions anonymes, appels par référence, `arrayfun` et `cellfun` à sortie scalaire.

## 0.7.0

- Fonctions locales et fichiers voisins, complexes, FFT, structures et cellules.

## 0.6.0

- Moteur Rust embarqué, import et export MAT, extraction MLX et exécution de sections.
