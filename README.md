<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/banner-dark.svg">
    <img src="docs/banner.svg" alt="matlab-free-vscode" width="100%">
  </picture>
</p>

# matlab-free-vscode

**Ouvrez des scripts MATLAB et des fichiers de données dans VS Code.** La version 0.8.0 embarque un moteur numérique écrit en Rust et compilé en WebAssembly. Le VSIX peut exécuter un sous-ensemble de scripts sans installer MATLAB, Octave, Rust ou Python. L'intégration GNU Octave reste disponible pour les usages avancés.

## Essayer en deux minutes

1. Installez le VSIX puis ouvrez [examples/signal.m](examples/signal.m) dans un dossier de confiance.
2. Lancez **MATLAB: Exécuter le fichier en Rust**. Une courbe de 201 points s'ouvre à côté du script. Le système linéaire donne `x = [2; 3]` et un résidu nul.
3. Lancez **MATLAB: Enregistrer les variables Rust en MAT**. Choisissez un nouveau fichier, puis ouvrez-le pour voir les noms, dimensions et premières valeurs.
4. Utilisez **MATLAB: Importer un fichier MAT dans Rust** pour charger ses variables compatibles. L'extension annonce les variables retenues avant de remplacer la session Rust. Calculez ensuite `disp(A*x)` dans la même session pour retrouver `[9; 8]`.

Dans les réglages, `"matlab-free.engine": "auto"` utilise Octave lorsqu'il est détecté et Rust sinon. Choisissez `"rust"` ou `"octave"` et rechargez la fenêtre pour imposer un moteur. La barre d'état indique celui des raccourcis. Les deux espaces de variables sont distincts et les erreurs ne déclenchent aucune réexécution dans l'autre moteur.

| Fichier | Accès avec le moteur embarqué |
|---|---|
| `.m` | Fichier, sélection, ligne et section `%%` via Ctrl+Alt+Entrée. Les modifications en mémoire sont incluses. |
| `.mat` v4, v6, v7 | Aperçu en lecture seule. Matrices doubles réelles et complexes. En Level 5, texte, cellules et structures scalaires, y compris les blocs zlib. Sauvegarde des données compatibles en Level 5. |
| `.mat` v7.3 | Import partiel de jeux de données HDF5 numériques racine portant `MATLAB_class`. Certains anciens stockages restent en aperçu de métadonnées. |
| `.mlx` | Aperçu et extraction des paragraphes de code vers un nouveau document MATLAB. Vérifiez le résultat avant exécution. Le texte enrichi, les contrôles et les sorties sont omis. |

## Filtrer des mesures

Dans [filter.m](examples/filter.m), le masque retient les positions 2 et 5. La fonction anonyme conserve le gain de 2 même après modification de la variable. L'énergie calculée vaut 100.

```matlab
samples = [-2 3 NaN 0 4 Inf];
valid = isfinite(samples) & samples > 0;
gain = 2;
scale = @(x) gain*x;
gain = 10;
power = sum(arrayfun(scale, samples(valid)).^2)
clear scale
```

## Analyser un signal complexe

Ouvrez [spectrum.m](examples/spectrum.m) et lancez **MATLAB: Exécuter le fichier en Rust**. Une fonction locale renvoie un rapport et le signal reconstruit. Le rapport est stocké dans un tableau de cellules. Le maximum du spectre se situe à **5 Hz**.

```matlab
fs = 64;
t = (0:63)/fs;
x = exp(2i*pi*5*t);
[report, recovered] = analyse(x,fs);
history = {'entrée', x; 'spectre', report};
peak = history{2,2}.frequency
errorNorm = norm(x - recovered)

function [s, reconstructed] = analyse(x,fs)
    s.spectrum = fft(x);
    [amplitude, index] = max(abs(s.spectrum));
    s.frequency = (index-1)*fs/numel(x);
    reconstructed = ifft(s.spectrum);
end
```

[measure.m](examples/measure.m) illustre un projet réparti sur deux fichiers. Conservez [bandPower.m](examples/bandPower.m) dans le même dossier. Après l'exécution, enregistrez les variables en MAT puis réimportez-les dans Rust pour retrouver `record.channels{2}`.

**Limites** — Le moteur cible le calcul 2D et les fonctions MATLAB courantes. Les tableaux de structures, les classes, les fonctions imbriquées et les toolboxes propriétaires restent hors périmètre. Octave reste disponible pour les usages avancés. Consultez [le contrat de compatibilité et les tests](docs/rust.md).

## Avec GNU Octave

Vous écrivez un fichier `.m` normal. Vous appuyez sur `Ctrl+Enter`. Octave exécute le code en arrière-plan et le résultat apparaît :

- Un `plot(x, sin(x))` ouvre un panneau SVG interactif à côté de l'éditeur, avec zoom molette et export SVG.
- Un `surf(peaks(30))` ouvre un panneau 3D Three.js : rotation libre, bascule perspective/orthographique, wireframe à la volée.
- Un `patch('Vertices', V, 'Faces', F, 'CData', C)` affiche un maillage coloré avec la colormap choisie et une colorbar optionnelle.
- L'autocomplétion (`.` ou `(`) interroge Octave en live via `completion_matches`.
- Survoler une fonction affiche sa doc Octave dans une infobulle.
- F12 sur un nom de fonction navigue vers le fichier source `.m` via `which`.

---

## Fonctionnalités

| Fonctionnalité | État |
|---|---|
| Coloration syntaxique `.m` complète | ✅ |
| Exécuter sélection / ligne (`Ctrl+Enter`) | ✅ |
| Exécuter tout le fichier (`Ctrl+Shift+Enter`) | ✅ |
| Figures 2D inline (plot, bar, scatter, histogram, imagesc) | ✅ |
| Figures 3D interactives (surf, mesh, patch, scatter3, plot3) | ✅ |
| Colormaps (jet, hot, gray, cool, viridis, parula) + colorbar | ✅ |
| Chargement VRML `.wrl` (maillages scannés, robots…) | ✅ |
| Éclairage 3D (camlight, lighting phong/flat/none) | ✅ |
| Complétion automatique | ✅ |
| Hover / doc inline | ✅ |
| Go-to-definition | ✅ |
| Diagnostics syntaxiques à la sauvegarde | ✅ |
| Correctifs compatibilité MATLAB→Octave automatiques | ✅ |
| Débogueur | ⚠️ via [vscOctaveDebugger](https://github.com/paulo-fernando-silva/vscOctaveDebugger) |
| Simulink / Toolboxes MathWorks propriétaires | ❌ |

---

## Prérequis

Pour le moteur Octave uniquement, installez **GNU Octave ≥ 7.0** et rendez-le accessible dans le PATH.

```bash
# Windows
winget install GNU.Octave

# macOS
brew install octave

# Ubuntu / Debian
sudo apt install octave
```

Vérifiez l'installation : `octave --version` doit retourner quelque chose.

---

## Installation

Le [guide Marketplace](docs/marketplace.md) décrit le compte éditeur et la publication manuelle depuis GitHub Actions. Un VSIX produit par la CI peut être installé localement avant son référencement dans VS Code.

### Option A — VSIX pré-compilé (recommandé)

1. Si la version souhaitée est publiée, allez sur la page [Releases](https://github.com/MariusYvard/matlab-free-vscode/releases)
2. Téléchargez le fichier `matlab-free-vscode-x.x.x.vsix`
3. Dans VS Code ou Antigravity : `Ctrl+Shift+P` → **Extensions: Install from VSIX** → sélectionnez le fichier
4. Redémarrez l'éditeur si demandé

### Option B — Depuis les sources

```bash
# Depuis la racine de cette version, avec Node 24 et Rust stable
rustup target add wasm32-unknown-unknown
cd extension
npm ci
npm run compile
npm run package          # → génère matlab-free-vscode-x.x.x.vsix
```

Installez ensuite le `.vsix` généré comme décrit ci-dessus.

---

## Configuration

Par défaut, l'extension cherche `octave` dans le PATH système. Si Octave est installé à un endroit non standard, ajoutez dans votre `settings.json` :

```json
{
  "matlab-free.octavePath": "/usr/local/bin/octave"
}
```

Exemples courants :

| Système | Chemin typique |
|---|---|
| Windows (installeur officiel) | `C:\Program Files\GNU Octave\Octave-9.x.x\mingw64\bin\octave-cli.exe` |
| macOS (Homebrew) | `/opt/homebrew/bin/octave` |
| Linux (apt) | `/usr/bin/octave` |

---

## Utilisation

### Raccourcis clavier

| Action | Windows / Linux | macOS |
|---|---|---|
| Exécuter ligne ou sélection | `Ctrl+Enter` | `Cmd+Enter` |
| Exécuter tout le fichier | `Ctrl+Shift+Enter` | `Cmd+Shift+Enter` |
| Redémarrer le moteur | `Ctrl+Shift+P` → *MATLAB: Redémarrer* | idem |

### Workflow avec Octave

1. Ouvrez un dossier contenant vos fichiers `.m`
2. Ouvrez un fichier `.m` — Octave démarre automatiquement en arrière-plan
3. Placez le curseur sur une ligne et appuyez sur `Ctrl+Enter`
4. Le résultat s'affiche dans le terminal intégré ; les figures s'ouvrent dans des panneaux à droite

### Figures 2D

Les fonctions `plot`, `bar`, `histogram`, `scatter`, `imagesc`, `plot3`, `scatter3` génèrent une figure SVG dans un panneau dédié. Chaque numéro de figure (`figure(1)`, `figure(2)`…) correspond à un panneau distinct. Les panneaux se mettent à jour à chaque ré-exécution sans se fermer.

Contrôles disponibles dans le panneau figure :
- **Zoom +/-** : boutons ou `Ctrl+Molette`
- **Reset** : revient à la taille initiale
- **⬇ SVG** : télécharge la figure en SVG vectoriel

### Figures 3D

Les fonctions `surf`, `mesh` et `patch` ouvrent un panneau Three.js interactif.

| Geste | Effet |
|---|---|
| Clic + drag | Rotation |
| Scroll | Zoom |
| Shift + drag | Translation |
| Bouton *Wireframe* | Bascule l'affichage filaire |
| Bouton *Ortho* | Bascule perspective / orthographique |
| Bouton *Reset* | Recentre la caméra |

Exemple complet :

```matlab
[X, Y] = meshgrid(-3:0.15:3);
Z = sin(X) .* cos(Y);
colormap('viridis');
colorbar;
surf(X, Y, Z);
lighting('phong');
camlight;
```

### Colormaps disponibles

`jet` (défaut), `hot`, `cool`, `gray`, `viridis`, `parula`

---

## Compatibilité MATLAB → Octave

La grande majorité du code MATLAB scientifique fonctionne directement. Quelques différences à connaître :

| Construct | Statut |
|---|---|
| `textscan`, `regexp`, `strsplit`, `strtrim` | ✅ identique |
| `sparse`, `speye`, `svd`, `eig`, `fft` | ✅ identique |
| `norm2(A)` (minuscule) | ✅ alias créé automatiquement par l'extension |
| `norme_vecteur(A)` | ✅ fonction ajoutée automatiquement |
| `distance_points(A, B)` | ✅ fonction ajoutée automatiquement |
| `error(message('stats:...'))` | ⚠️ patché automatiquement dans `my_procrustes.m` si présent |
| `isstr` | ✅ alias de `ischar` dans Octave |
| Toolboxes MathWorks (Statistics, Signal…) | ❌ non disponibles |
| Simulink | ❌ non supporté |

L'extension applique ces correctifs au démarrage via `octave_compat.m`, dans le répertoire du runtime.

---

## Architecture interne

```
matlab-free-vscode/
├── core/                 Moteur Rust, CLI et WebAssembly
├── runtime/
│   ├── bootstrap.m        Surcharge plot/surf/patch/colormap/… → notifications JSON
│   ├── lsp_loop.m         Serveur LSP JSON-RPC (complétion, hover, définition, diagnostics)
│   ├── octave_compat.m    Correctifs compatibilité MATLAB→Octave (idempotent)
│   └── startup.m          Point d'entrée : charge bootstrap + lsp_loop
├── extension/
│   └── src/
│       ├── extension.ts      Activation VS Code, commandes, configuration
│       ├── OctaveSession.ts  Spawn Octave, pipe stdin/stdout, routage messages
│       ├── MsgParser.ts      Décodage UTF-8 et appels au décodeur MFV Rust
│       ├── FigurePanel.ts    Webview figures 2D (SVG inline, zoom, export)
│       └── ThreeDPanel.ts    Webview 3D Three.js (patch, surf, VRML, OrbitControls)
└── .github/workflows/
    └── build-vsix.yml     CI : compile TypeScript + package VSIX + GitHub Release sur tag
```

### Protocole de communication MFV

Le serveur LSP dispose de son propre processus. Le moteur Octave envoie les notifications JSON encadrées par `__MFV__` sur TCP local ou sur sa sortie standard. Le décodeur Rust conserve les fragments de délimiteur entre deux lectures. Le protocole ne prévoit pas d'échappement d'un délimiteur littéral dans le texte.

---

## Contribuer

Les PRs sont bienvenues sur ces axes en priorité :

1. **`bootstrap.m`** : couvrir davantage de fonctions MATLAB (`contour`, `quiver`, `streamline`…)
2. **`lsp_loop.m`** : améliorer la précision des diagnostics et la résolution des symboles
3. **Tests** : suite de tests automatisés sur les fonctions interceptées
4. **Grammaire** : améliorer la coloration pour les classes MATLAB (`classdef`)

---

## Licence

MIT — voir [LICENSE](LICENSE)

## Crédits

- [mathworks/MATLAB-language-server](https://github.com/mathworks/MATLAB-language-server) — architecture LSP de référence
- [mathworks/MATLAB-extension-for-vscode](https://github.com/mathworks/MATLAB-extension-for-vscode) — base de l'extension officielle
- [Calysto/octave_kernel](https://github.com/Calysto/octave_kernel) — stratégie de capture SVG
- [K3D-tools/K3D-jupyter](https://github.com/K3D-tools/K3D-jupyter) — pipeline 3D WebGL
- [s-kajita/uOpenHRP](https://github.com/s-kajita/uOpenHRP) — pipeline VRML/patch
- [paulo-fernando-silva/vscOctaveDebugger](https://github.com/paulo-fernando-silva/vscOctaveDebugger) — protocole stdin/stdout Octave
- [Three.js](https://threejs.org) — rendu 3D WebGL
