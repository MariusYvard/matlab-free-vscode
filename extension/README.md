# MATLAB Free

**0.73.0** · [Run the five-file project](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project073) by opening its root folder and executing main073.m. The sensor inherits its recorder across packages. Look for 3, 8, 15, 3, 15 and 31. See the [shifted clocks](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/sim073.mdl) and [mechanical coupling](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/mechanical073.mdl) examples for the supported model subsets.

**0.73.0** · [Ouvrez le dossier complet](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project073) et exécutez main073.m. Le capteur hérite de son enregistreur dans un autre paquet. Vérifiez la suite 3, 8, 15, 3, 15 et 31. Les exemples de [cadences déphasées](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/sim073.mdl) et de [couplage mécanique](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/mechanical073.mdl) illustrent les modèles pris en charge.

**0.72.0** · [Run the multi-file project](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project072) by opening its folder and running main072.m. Three class files share a sensor, its recorder and a calibration. The last line should display 3, 8, 15, 3, 15 and 31.

**0.72.0** · [Ouvrez le dossier du projet](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project072) et lancez main072.m. Le capteur hérite de l’enregistreur et conserve une copie de son étalonnage. Les deux variables qui désignent le capteur partagent le même total. La dernière ligne affiche 3, 8, 15, 3, 15 et 31.

**0.71.0** · [Decode sensor frames](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/telemetry071.m) with masks, shifts and individual bit edits on signed and unsigned 8-, 16- and 32-bit arrays. Compare results with the assertions in the script. Full MATLAB and toolbox compatibility remains an open goal.

**0.71.0** · [Décodez des trames de capteurs](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/telemetry071.m) par masquage, décalage et modification de bits sur des entiers signés ou non de 8, 16 et 32 bits. Vérifiez le résultat avec les assertions du script. La prise en charge du langage et des toolboxes reste partielle.

On a heatmap, press Enter to anchor a region and use the arrow keys to select its opposite corner. Inspect the mean or export the selection as CSV. Escape clears the selection. Try the [two-rate example](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/rates071.mdl) and [two-source circuit](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/joule071.mdl) to explore the supported model subset.

Sur une carte de chaleur, appuyez sur Entrée pour fixer le premier coin puis utilisez les flèches pour sélectionner le coin opposé. Consultez la moyenne ou exportez la zone en CSV. Échap annule la sélection. Essayez les [deux cadences](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/rates071.mdl) et le [circuit à deux sources](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/joule071.mdl) pour explorer les modèles pris en charge.

[English](#english) · [Français](#guide-fr) · [Examples / Exemples](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples)

**0.70.0** · [Inspect inherited members](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project070), calculate on multidimensional arrays and [simulate two interacting limiters](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/loop070.mdl). The electrical network solver accepts series voltage sources in supported thermal circuits. Process complex moving windows, remove polynomial trends and preserve empty arrays in MAT files. Convert data to 8-, 16- or 32-bit integers and solve rectangular systems using pivoted QR.

**0.70.0** · [Inspectez les membres hérités](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project070), calculez sur plusieurs dimensions et [simulez deux limiteurs en interaction](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/loop070.mdl). Le solveur électrique accepte des sources de tension en série dans les circuits thermiques pris en charge. Traitez des fenêtres glissantes complexes, retirez les tendances polynomiales et conservez les tableaux vides dans les fichiers MAT. Convertissez les données en entiers de 8, 16 ou 32 bits et résolvez des systèmes rectangulaires par QR avec pivotage.

**0.69.0** · [Validate several option groups](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/options069.m), simulate delayed vector feedback and [explore a saturated control loop](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/loop069.mdl). The physical network solver now accepts fixed and commanded heat flow sources.

**0.69.0** · [Validez plusieurs groupes d’options](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/options069.m), simulez une rétroaction vectorielle retardée et [explorez une boucle avec saturation](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/loop069.mdl). Le solveur physique accepte désormais des sources de flux thermique fixes et commandées.

**Run and format MATLAB scripts in VS Code, even offline.** Open a `.m` file, run a section and inspect variables and plots in the editor. The built-in Rust engine runs a [subset of MATLAB](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/compatibilite.md) without a separate MATLAB, Python or Rust installation.

**Exécutez et formatez des scripts MATLAB hors ligne dans VS Code.** Le moteur Rust est inclus. [Accéder au guide en français](#guide-fr)

![Interactive MATLAB Free plots in VS Code / Figures interactives dans VS Code](https://raw.githubusercontent.com/MariusYvard/matlab-free-vscode/main/docs/figures.png)

## English

**0.66** · Use **MATLAB: Browse Calls Compared with MATLAB** for offline examples from 0.65 R3. Inspect ΔZ between surfaces and measure a Scope interval. Try [validated properties and matrix columns](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project066). Support varies by signature.

**0.66** · Ouvrez **MATLAB : Parcourir les appels comparés à MATLAB** pour consulter hors ligne les exemples de la 0.65 R3. Explorez la différence ΔZ entre surfaces, mesurez un intervalle dans le Scope et essayez les [propriétés validées](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project066). La compatibilité dépend de la signature.

### 0.65.0 · Compare surfaces and physical networks

Try `binocdf(8,200,0.02,'upper')` or `sgolayfilt([1 3 8 3 2 1 4],2,5)`. Inspect [sampled events](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/events065.mdl) in Scope. These Rust implementations cover selected signatures. They do not load MathWorks toolboxes.

Try [linked surfaces](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/coupes065.m), inspect a cross-section and export its samples. Open [two connected experiments](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/joule065.mdl) to compare currents and temperatures. Run `A=spdiags(1,[-1 0 1],1000,1000); disp(nnz(A))` to build a sparse band matrix with 2,998 nonzeros. Local snapshots can now include sparse and single-precision data. Keep the matching class files and protect these unencrypted snapshots. [Scope and limits](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-065.md).

### 0.64.0 · Resume an experiment

Save supported object graphs in trusted local workspaces. The unencrypted snapshot is limited to 2 MiB. Try the thermal bridge, measure a time interval with M and press R for an accessible readout. [Numerical examples and limits](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-064.md).

### 0.63.0 · Measure peaks and explore coupled heating

Use N and P in the Scope to move between local maxima. Try simple polygons, real special functions, handle subclasses and the two new simulation models. [Examples and limits](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-063.md).

### 0.62.0 · Explore objects, pages and instrumented networks

Run supported handle classes and object arrays. Use page matrix products and resampling. In Scope, press H or B to reach the highest or lowest visible sample on the first visible channel. Hover over a documented function for a targeted example and a MathWorks link. [Guide and limits](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-062.md)

### 0.61.0 · Compare measurements and run value classes

Link vertical axes by group and unit. Choose a reference channel in Scope. Try the [value classes, cosine transforms and supported instrumented models](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-061.md).

### 0.60.0 · Measure and compare signals

Use **Axes X** for linked horizontal zoom or set 3D angles with the keyboard. In Scope, choose **Voies séparées** for individual scales, save a reference and select **Écart seul** to inspect signed differences. Export the visible data to a new CSV. Try [interpolation, discrete filters and electrothermal simulation](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-060.md). Only documented model subsets run locally.

### 0.59.0 · Compare runs and inspect figures

Use **Curseur X** to follow a shared X value across plots. In 3D, press Enter to pin a sample and compare coordinates while rotating the view. Save a camera angle and recall it from the axes toolbar. In Scope, keep one simulation as a reference and compare signals on matching time grids. [Examples and limits](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-059.md).

### 0.57.0 · Change a value while paused

Set a breakpoint on the result line of [debug057.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/debug057.m). In the debugger's Variables view, set `gain` to 10 and A's (2,1) element to `-4.5`. Step once to get 5.5. Only finite real doubles in the active frame can be edited. The source file stays intact.

Preview selected MAT v7.3 structures and sparse arrays. Inspect a shifted multirate feedback loop or the energy balance of a [series RLC circuit](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/rlc057.mdl). [Limits and examples](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-057.md).

### 0.56.0 · Inspect and resume

Open a numeric matrix in Variables. Enter a one-based row and column, then select **Go to cell** to jump across pages. Follow simple inherited public methods with F12 and run tests using `verifyLength` or `assertLength`. Mixed checkpoints now restore through the native pipe. Interactive recovery needs a complete journal. A change to either matrix operand may trigger a partial or full product.

Try the [multirate feedback example](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/multirate056.m). The `mfv_multirate` function is specific to MATLAB Free. [Scope and limitations](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-056.md).

### 0.55.0 · Resume an experiment

Save and restore supported numeric and text variables together, including missing string labels, in a trusted local workspace. The snapshot is unencrypted. Use Go to Definition on a public method after a simple constructor assignment or preview supported MATLAB v7.3 cell references. The standalone simulator reuses a compiled model when only the duration changes. Each simulation starts from its initial state.

### 0.54.0 · Inspect scientific projects

Explore public static methods and constructors with Go to Definition, signature help and hover. Inspect supported HDF5 complex arrays. Test missing sensor values with `ismissing`, `anymissing` and constant `fillmissing`. Connect two small state-space models with dynamic `feedback`.

All six editions share the updated matrix and FFT kernels. Standalone binary simulations reuse one bounded result only on an identical request. Interrupting a pending project file lookup leaves the engine and workspace intact. Class navigation does not imply class execution.

### 0.53.0 · Work across sessions

In a trusted local workspace use **MATLAB: Save Numeric Session** and **Restore Numeric Session** after restart. Each save replaces the previous local snapshot (1–128 numeric variables, 65,536 values total). Restore requires an empty session. Delete the saved session from the Command Palette. Snapshots are unencrypted and exclude scripts, figures and breakpoints.

Edit individual real matrix values in Variables and undo recent edits. Resolve unambiguous wildcard package imports, index 2-D string arrays and connect small state-space models with `series` and static matrix `feedback`.

### 0.52.0 · Select data and resume work

Import a bounded rectangle from supported large MAT files into a new double matrix. Existing variables are protected. Eligible numeric workspaces now use verified in-memory checkpoints during long sessions. Explore [nested fields](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/types-052.md) and [private functions](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/projet-052.md).

### 0.51.0 · Stop and resume

Use the stop icon in a MATLAB editor to interrupt an active workspace computation. On the next command, the extension replays committed inputs from memory (up to 512 operations and 16 MiB). It refuses unsafe interruption beyond that limit. This does not save a session across VS Code restarts. Inspect matrix slices in Watch and try [sensor records and text fields](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/sensors051.m).

### 0.50.0 · Follow a calculation across files

Press **Shift+Enter** to run a line or selection and advance after success. Enable `matlabFree.cellShortcut` to run a **%% section** with Ctrl+Enter (Cmd+Enter on macOS). The default shortcut still runs the line or selection. Right-click for local hover help at the cursor.

Open [debug050](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/debug050) in a trusted folder. Set a breakpoint in the script and step into a package with F11. Expand a double matrix or watch `A(k)`. Use a hit count to stop on a specific iteration. F2 can rename a uniquely resolved package function and its file. Review references first. Dynamic calls are outside the search.

The Testing view supports selected suite fixtures and numeric parameters. [Try the examples](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/tests). Character vectors now support literal splitting, joining and limited scalar formatting. General string arrays and arbitrary test classes remain unsupported.

### Explore an existing project · 0.49.0

Set a conditional breakpoint on line 3 of [debug049.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/debug049.m) with **k == 2**. Press F11 to enter the function and Shift+F11 to inspect both outputs. Try the [package example](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/project049/main049.m) in a trusted folder or run the [TestCase example](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/tests/testCalibration049.m) in Testing. These features cover [specific MATLAB patterns](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/compatibilite.md).

Open [debug048.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/debug048.m), start the MATLAB Free debugger, press F10 and then F11. Inspect **gain** in the function frame and use Shift+F11 to return. Only direct calls in the [supported subset](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/debug-048.md) can be entered.

Use Shift+F12 for references across open and closed files. F2 proposes a function rename when the search is unambiguous. Folder analysis lists likely toolbox APIs. Try [three function tests](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/tests/testStructured048.m) in the Testing panel.

Select a double matrix up to 8 MiB in Variables to browse pages. For local MAT files over 32 MiB, the editor can preview uncompressed numeric Level 5 arrays in read-only mode. Bounded previews also cover selected compressed Level 5 blocks and numeric [HDF5 v7.3 datasets](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/hdf-049.md).

### Check and debug a script

Open a saved .m file. Run **MATLAB: Analyze File Compatibility** and inspect the Problems panel. Right-click a folder in Explorer to analyze multiple scripts. Unresolved calls need review. A clean report cannot guarantee execution.

Open [debug046.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/debug046.m), set a breakpoint on the peak calculation and run **MATLAB: Debug Script with MATLAB Free**. Press F5 to continue and F10 to step. The session is isolated. Use [debug047.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/debug047.m) to step through a multiline loop. Use F11 for supported function calls.

Use F12 to open a function, Shift+F12 to find calls in the project, and Ctrl+Shift+Space to see parameters. Set **matlabFree.sourceFolders** to include folders such as lib. Run [assertion scripts](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/tests/testSignal.m) in Test Explorer. Each test has its own session. MATLAB unit test classes are not supported.

### Plot a damped oscillation

Create `oscillation.m` in a trusted folder and paste these five lines.

```matlab
t = 0:0.01:2;
signal = exp(-t).*cos(2*pi*3*t);
plot(t, signal)
title('Damped oscillation')
disp(numel(signal))
```

Press **Ctrl+Shift+Enter** on Windows or Linux, or **Cmd+Shift+Enter** on macOS. Expect six oscillations and the number `201`. Change `3` to `6` in the cosine and rerun the file to double the frequency.

| Run | Windows and Linux | macOS |
|---|---|---|
| Line or selection | Ctrl+Enter | Cmd+Enter |
| Current `%%` section | Ctrl+Alt+Enter | Cmd+Option+Enter |
| File | Ctrl+Shift+Enter | Cmd+Shift+Enter |

Choose **MATLAB: Show Rust Variables** in the Command Palette to inspect `t` and `signal`. Commands share a session. If VS Code opens your file in another language, select **MATLAB** in the status bar.

### Work with code, data and models

- **Write and format** — Use **Format Document** or **Format Selection** for MATLAB code. Check block boundaries, delimiters and function signatures as you edit.
- **Compute** — Work with real and complex matrices, FFT, SVD, linear systems and differential equations. Try the [multidimensional reductions](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/reductions.m) example.
- **Plot** — Run [figures.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/figures.m). Hover for coordinates, drag to rotate a surface, scroll to zoom and Shift-drag to pan.
- **Simulate** — Use **MATLAB: New Block Diagram** to connect a source, gain and scope. Try the [relay model](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/relais_hysteresis.mdl) to explore threshold crossings.

| Files | What you can do |
|---|---|
| `.m`, `.ssc` | Edit with syntax highlighting. Run supported MATLAB scripts. |
| `.mat`, CSV, XLSX | Inspect and exchange numeric data. MAT v7.3 reading is partial. |
| `.mlx`, `.fig` | Extract Live Script code and reconstruct supported plot series. |
| `.slx`, `.mdl` | Inspect Simulink models, simulate supported blocks and create editable copies. |

Keep your originals. Conversion can lose properties. Toolbox, Simulink and Simscape support is partial. MEX binaries and P-code cannot be executed. Some dialogs, views and linked documentation remain in French.

### Benchmarks for 0.45.0

On one Linux x64 Intel Xeon 6975P-C, the portable WebAssembly SIMD edition had a lower median time than MATLAB R2025b in **14 of 16 scenarios** and a lower 95th percentile in **8 of 16**. MATLAB had lower medians for the fixed-input FFT and vector products. The comparison covers 31 warm runs per scenario, including engine communication and excluding VS Code startup and rendering. Performance varies by machine and script.

All 354 outputs in the numerical suite met tolerance across 89,289 values. [All 16 scenarios and methodology](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/performances.md) · [Reference run](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50073278185)

Requires VS Code desktop 1.85 or later. Open trusted projects only. MATLAB Free is an independent project with no affiliation with MathWorks.

---

## Guide FR

### 0.65.0 · Comparer des surfaces et des réseaux physiques

Essayez `binocdf(8,200,0.02,'upper')` ou `sgolayfilt([1 3 8 3 2 1 4],2,5)`. Examinez les [événements échantillonnés](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/events065.mdl) dans le Scope. Ces implémentations Rust couvrent certaines signatures sans charger les bibliothèques MathWorks.

Exécutez les [surfaces synchronisées](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/coupes065.m), inspectez une coupe et exportez les mesures. Ouvrez [deux réseaux indépendants](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/joule065.mdl) pour comparer les courants et les températures. La commande `A=spdiags(1,[-1 0 1],1000,1000); disp(nnz(A))` construit une matrice creuse à 2 998 coefficients non nuls. Les instantanés acceptent aussi des matrices creuses et des données en simple précision. Protégez ces fichiers en clair et gardez les classes associées. [Détails et limites](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-065.md).

### 0.64.0 · Reprendre une expérience

Dans un espace local de confiance, sauvegardez les graphes d’objets pris en charge. La sauvegarde en clair est limitée à 2 Mio. Essayez le pont électrothermique, mesurez un intervalle avec M et relisez les valeurs avec R. [Exemples et limites](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-064.md).

### 0.63.0 · Pics et chauffages couplés

Parcourez les maxima locaux dans le Scope avec N et P. Essayez les polygones simples, les fonctions spéciales réelles, les sous-classes handle et deux nouveaux modèles. [Exemples et limites](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-063.md).

### 0.62.0 · Objets partagés, pages et réseaux instrumentés

Parcourez les tableaux d’objets, testez les classes handle prises en charge et multipliez des matrices par pages. Dans le Scope, H et B sélectionnent le maximum et le minimum de la première voie visible. Survolez une fonction documentée pour retrouver un cas ciblé et sa référence MathWorks. [Guide et limites](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-062.md)

### 0.61.0 · Comparer des mesures et exécuter des classes

Liez les axes Y par groupe et par unité. Choisissez une voie de référence dans le Scope. Essayez les [objets valeur, les transformées cosinus et les modèles instrumentés compatibles](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-061.md).

### 0.60.0 · Mesurer et comparer les signaux

**Axes X** synchronise le zoom horizontal des graphiques compatibles. **Angles** règle la caméra 3D au clavier. Dans le Scope, choisir **Voies séparées** pour conserver les petites variations, puis **Écart seul** après avoir enregistré une référence. Exporter les données visibles vers un nouveau CSV. [Essayer les interpolations, les filtres discrets et le réseau électrothermique](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-060.md).

### 0.59.0 · Comparer deux simulations et explorer les figures

Activez **Curseur X** pour suivre une même abscisse sur plusieurs courbes. En 3D, appuyez sur Entrée pour fixer un repère. Comparez les coordonnées tout en tournant la vue et mémorisez le cadrage. Dans l’oscilloscope, gardez une simulation comme référence puis comparez les signaux aux mêmes instants. [Exemples et limites](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-059.md).

### 0.57.0 · Modifier une valeur à l’arrêt

Placez un point d’arrêt sur le calcul de `result` dans [debug057.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/debug057.m). Dans les variables du débogueur, passez `gain` à 10 et la cellule (2,1) de A à `-4.5`. Un pas donne 5,5. Seuls les doubles réels finis de la trame active sont modifiables. Le fichier reste intact.

Consultez des structures et matrices creuses MAT v7.3, essayez une boucle à deux périodes décalées ou inspectez le bilan énergétique d’un [circuit RLC série](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/rlc057.mdl). [Limites et exemples](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-057.md).

### 0.56.0 · Inspecter et reprendre

Dans Variables, ouvrez une matrice numérique, indiquez une ligne et une colonne à partir de 1 et choisissez **Aller à la cellule**. F12 suit certaines méthodes publiques héritées. Le panneau Tests reconnaît `verifyLength` et `assertLength`. Le moteur natif restaure les sauvegardes mixtes et une reprise interactive exige un journal complet. Une modification des deux opérandes peut déclencher un recalcul partiel du produit.

Essayez la [boucle à plusieurs périodes](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/multirate056.m). La fonction `mfv_multirate` est propre à MATLAB Free. [Périmètre et limites](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-056.md).

### 0.55.0 · Reprendre une expérience

Dans un espace local approuvé, enregistrez ensemble variables numériques et textuelles compatibles, y compris les chaînes manquantes. La sauvegarde reste en clair. Utilisez F12 sur une méthode publique après une affectation simple du constructeur. Explorez certaines références de cellules MAT v7.3. Lors d’un balayage de durée, le simulateur autonome peut réutiliser le modèle compilé en repartant de l’état initial.

### 0.54.0 · Explorer les projets scientifiques

Accédez aux méthodes statiques publiques et aux constructeurs avec F12, le survol et l’aide à la signature. Inspectez les matrices complexes HDF5 prises en charge. Traitez les données de capteurs manquantes avec `ismissing`, `anymissing` et `fillmissing` par constante. Reliez deux petits modèles d’état par retour dynamique avec `feedback`.

Les six éditions bénéficient des évolutions matricielles et FFT. Le moteur peut réutiliser le dernier résultat borné d’une simulation binaire autonome si la requête est identique. Un arrêt pendant la recherche d’un fichier de projet conserve le moteur et la session. L’exécution générale des classes reste à développer.

### 0.53.0 · Reprendre sa session

Dans un espace local approuvé, lancez **MATLAB: Enregistrer la session numérique**, puis **Restaurer la session numérique** après redémarrage. Chaque sauvegarde remplace la précédente (1 à 128 variables numériques, 65 536 valeurs au total). La restauration exige une session vide. La palette permet de supprimer la sauvegarde locale. Elle est en clair et exclut scripts, figures et points d’arrêt.

Modifiez une valeur de matrice réelle dans Variables et annulez les dernières saisies. Utilisez les imports génériques de packages sans ambiguïté, indexez des tableaux de chaînes 2D et reliez de petits modèles d’état avec `series` et un retour matriciel statique `feedback`.

### 0.52.0 · Importer une sélection et reprendre son travail

Importez une zone admissible d’un grand fichier MAT dans une nouvelle matrice double précision. Le moteur protège les variables existantes. Pour certaines sessions numériques longues, il vérifie des points de reprise en mémoire. Découvrez les [champs imbriqués](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/types-052.md) et les [fonctions privées](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/projet-052.md).

### 0.51.0 · Interrompre et reprendre

Dans un éditeur MATLAB, utilisez le bouton d’arrêt pendant un calcul de la session principale. Au prochain appel, le moteur rejoue les entrées validées en mémoire (512 opérations et 16 Mio au maximum). Au-delà, l’arrêt est refusé pour préserver la session. La reprise ne persiste pas après fermeture de VS Code. Surveillez des tranches de matrices et essayez les [structures de capteurs et champs texte](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/sensors051.m).

### 0.50.0 · Suivre un calcul entre plusieurs fichiers

**Maj+Entrée** exécute la ligne ou la sélection et avance après réussite. Activez `matlabFree.cellShortcut` pour exécuter une **section %%** avec Ctrl+Entrée (Cmd+Entrée sur macOS). Par défaut ce raccourci conserve la ligne ou la sélection. Le menu contextuel propose l’aide locale au curseur.

Ouvrez [debug050](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/debug050) dans un dossier de confiance. Posez un point d’arrêt dans le script, entrez dans un package avec F11, puis dépliez une matrice double ou surveillez `A(k)`. Utilisez un compteur pour vous arrêter à une itération donnée. F2 peut renommer une fonction de package résolue sans ambiguïté et son fichier. Vérifiez les références avant validation. Les appels dynamiques échappent à la recherche.

Le panneau Tests accepte certains paramètres numériques et préparatifs de suite. [Essayer les exemples](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/tests). Les nouvelles opérations de découpage, assemblage et formatage scalaire ciblent les vecteurs de caractères. Les tableaux string et les classes de tests générales restent hors périmètre.

### Explorer un projet existant · 0.49.0

Posez un point d’arrêt conditionnel **k == 2** ligne 3 de [debug049.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/debug049.m). Entrez dans la fonction avec F11, puis revenez avec Maj+F11 pour retrouver les deux sorties. Essayez le [projet avec packages](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/project049/main049.m) dans un dossier de confiance ou lancez la [classe de tests](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/tests/testCalibration049.m) dans le panneau Tests.

Ouvrez [debug048.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/debug048.m), lancez le débogueur, puis appuyez sur F10 et F11. Inspectez **gain** dans le cadre de la fonction et revenez au script avec Maj+F11. Seuls certains appels directs sont pris en charge.

Maj+F12 inclut les fichiers fermés. F2 propose un renommage lorsque les références sont suffisamment claires. L’analyse indique les familles de fonctions susceptibles de dépendre d’une toolbox. Essayez les [trois tests structurés](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/tests/testStructured048.m) dans le panneau Tests.

Cliquez sur une matrice double de 8 Mio au plus pour la parcourir par pages. Au-delà de 32 Mio, l’éditeur MAT local propose un aperçu en lecture seule des matrices numériques de niveau 5 non compressées. L’aperçu couvre aussi certains blocs compressés et certaines matrices numériques [HDF5 v7.3](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/hdf-049.md).

### Vérifier et déboguer un script

Lancez **MATLAB: Analyser la compatibilité du fichier** ou utilisez le menu contextuel d’un dossier. Consultez **Problèmes** avant d’exécuter le code. L’analyse peut manquer des incompatibilités.

Ouvrez [debug046.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/debug046.m), posez un point d’arrêt sur le calcul du maximum et lancez **MATLAB: Déboguer le script avec MATLAB Free**. F5 reprend le calcul et F10 avance dans une session isolée. [debug047.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/debug047.m) permet de suivre une boucle tour par tour. F11 permet de détailler certains appels. [Guide et limites](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/debug-047.md)

F12 ouvre une fonction, Maj + F12 trouve les appels dans le projet et Ctrl + Maj + Espace affiche les paramètres. Configurez les [dossiers du projet](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/projet-047.md) avec **matlabFree.sourceFolders**. Lancez les scripts avec assert dans le panneau Tests. Chaque test dispose de sa propre session. Les classes de tests MATLAB restent hors périmètre.

[English](#english) · [Reproduire les figures](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/figures.m) · [Exemples](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples) · [Nouveautés](https://github.com/MariusYvard/matlab-free-vscode/blob/main/extension/CHANGELOG.md)

**Écrivez, formatez et exécutez vos scripts `.m` directement dans VS Code.** Inspectez vos variables, comparez des courbes et faites pivoter vos surfaces 3D sans quitter l’éditeur.

Le moteur Rust est inclus. Les calculs s’exécutent localement, même hors ligne, sans installer MATLAB, Python ou Rust. L’extension indépendante prend en charge un [sous-ensemble du langage et des formats MATLAB](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/compatibilite.md).

### Votre première figure

Dans un dossier de confiance, créez `oscillation.m` et collez ces cinq lignes.

```matlab
t = 0:0.01:2;
signal = exp(-t).*cos(2*pi*3*t);
plot(t, signal)
title('Oscillation amortie')
disp(numel(signal))
```

Lancez le fichier avec **Ctrl+Maj+Entrée** ou **Cmd+Maj+Entrée** sur Mac. La sortie affiche `201` et la figure montre six oscillations d’amplitude décroissante. Remplacez `3` par `6` dans le cosinus et relancez le fichier pour doubler la fréquence.

| Action | Windows et Linux | macOS |
|---|---|---|
| Exécuter la ligne ou la sélection | Ctrl+Entrée | Cmd+Entrée |
| Exécuter la section `%%` | Ctrl+Alt+Entrée | Cmd+Option+Entrée |
| Exécuter le fichier | Ctrl+Maj+Entrée | Cmd+Maj+Entrée |

Les commandes partagent la même session. Ouvrez la palette et choisissez **MATLAB: Afficher les variables Rust** pour retrouver `t` et `signal`. Si le fichier s’ouvre dans un autre langage, cliquez sur le mode de langage dans la barre d’état et choisissez **MATLAB**.

### Du fichier source aux résultats

- **Édition** — Repérez les erreurs de délimiteurs et de blocs, consultez les signatures et utilisez **Mettre en forme le document** ou **Mettre en forme la sélection**. Le [formatage à l’enregistrement](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/formatage.md) est facultatif.
- **Calcul** — Manipulez des matrices réelles et complexes, calculez une FFT ou une SVD, résolvez des systèmes linéaires et intégrez des équations différentielles. Essayez les [moyennes sur plusieurs axes](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/reductions.m) avec des mesures manquantes.
- **Visualisation** — Survolez un point pour lire ses coordonnées. Faites glisser la vue pour tourner, utilisez la molette pour zoomer et maintenez Maj pour déplacer la figure. **Synchroniser** applique la même caméra aux autres vues 3D.
- **Simulation** — Lancez **MATLAB: Nouveau diagramme de blocs**, reliez une source à un gain et à un oscilloscope, puis cliquez sur **Simuler**. Le [modèle à relais](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/relais_hysteresis.mdl) permet d’essayer la détection des seuils.

### Quels fichiers pouvez-vous ouvrir ?

| Format | Prise en charge |
|---|---|
| `.m`, `.ssc` | Édition et coloration. Exécution des scripts MATLAB compatibles. |
| `.mat`, CSV, XLSX | Inspection et échange de données numériques. Lecture partielle des fichiers MAT v7.3. |
| `.mlx`, `.fig` | Extraction du code des Live Scripts et reconstruction des séries graphiques reconnues. |
| `.slx`, `.mdl` | Exploration des modèles, simulation des blocs compatibles et création d’une copie modifiable. |

Conservez les fichiers originaux. Les conversions peuvent perdre des propriétés. Les toolboxes, les modèles Simulink et les réseaux Simscape sont partiellement pris en charge. L’extension n’exécute ni les fichiers MEX ni le P-code. [Détail des formats](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/ouverture.md)

### Benchmarks de la version 0.45.0

L’édition portable utilise **WebAssembly SIMD**. Sur un même ordinateur Linux x64, elle a obtenu une médiane inférieure à celle de MATLAB R2025b dans **14 des 16 scénarios**. Au 95ᵉ percentile, elle a été plus rapide dans **8 scénarios sur 16**.

| Script | Portable | MATLAB |
|---|---:|---:|
| Produit matriciel variable, 128 × 128 | 0,448 ms | 0,770 ms |
| FFT variable, 8 192 points | 0,277 ms | 0,686 ms |
| SVD variable, 40 × 40 | 0,265 ms | 0,491 ms |
| FFT à entrée fixe, 8 192 points | 0,309 ms | 0,181 ms |
| Produits vectoriels, 1 024 paires | 0,082 ms | 0,048 ms |

Ces médianes portent sur 31 exécutions à chaud par scénario sur un Intel Xeon 6975P-C. Le temps inclut les échanges entre l’extension et le moteur, hors lancement de VS Code et affichage. Les deux dernières lignes montrent les deux cas où MATLAB a la meilleure médiane. Les résultats varient selon le matériel et le script.

Pour le contrôle numérique, **354 sorties sur 354** ont respecté les tolérances sur **89 289 valeurs**. Ce test couvre les exemples du banc uniquement.

[Les 16 scénarios et le protocole](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/performances.md) · [Résultats MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50073278185) · [Éditions natives](https://github.com/MariusYvard/matlab-free-vscode)

---

[English](#english) · [Français](#guide-fr)

**Marius Yvard** · [Licence MIT](https://github.com/MariusYvard/matlab-free-vscode/blob/main/LICENSE) · [Code source](https://github.com/MariusYvard/matlab-free-vscode) · [Signaler un problème](https://github.com/MariusYvard/matlab-free-vscode/issues)

VS Code bureau 1.85 ou version ultérieure. Ouvrez uniquement des projets de confiance. MATLAB Free est un projet indépendant, sans affiliation avec MathWorks.
