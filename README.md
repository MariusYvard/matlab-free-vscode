<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/banner-dark.svg">
    <img src="docs/banner.svg" alt="matlab-free-vscode" width="100%">
  </picture>
</p>

# matlab-free-vscode

Par **Marius Yvard**.

**Ouvrez des scripts MATLAB et des fichiers de données dans VS Code.** La version 0.8.1 embarque un moteur numérique écrit en Rust et compilé en WebAssembly. Le VSIX peut exécuter un sous-ensemble de scripts sans installer de moteur externe.

## Essayer en deux minutes

1. Installez le VSIX puis ouvrez [examples/signal.m](examples/signal.m) dans un dossier de confiance.
2. Lancez **MATLAB: Exécuter le fichier en Rust**. Une courbe de 201 points s'ouvre à côté du script. Le système linéaire donne `x = [2; 3]` et un résidu nul.
3. Lancez **MATLAB: Enregistrer les variables Rust en MAT**. Choisissez un nouveau fichier, puis ouvrez-le pour voir les noms, dimensions et premières valeurs.
4. Utilisez **MATLAB: Importer un fichier MAT dans Rust** pour charger ses variables compatibles. L'extension annonce les variables retenues avant de remplacer la session Rust. Calculez ensuite `disp(A*x)` dans la même session pour retrouver `[9; 8]`.

Les raccourcis et les commandes partagent la même session Rust. Les [sources de l'ancienne édition](legacy/) restent disponibles séparément.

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

**Limites** — Le moteur cible le calcul 2D et les fonctions MATLAB courantes. Les tableaux de structures, les classes, les fonctions imbriquées et les toolboxes propriétaires restent hors périmètre. Consultez [le contrat de compatibilité et les tests](docs/rust.md).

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

### Raccourcis clavier

| Action | Windows / Linux | macOS |
|---|---|---|
| Exécuter ligne ou sélection | `Ctrl+Enter` | `Cmd+Enter` |
| Exécuter tout le fichier | `Ctrl+Shift+Enter` | `Cmd+Shift+Enter` |
| Redémarrer le moteur | `Ctrl+Shift+P` → *MATLAB: Redémarrer* | idem |

## Licence

Le projet est distribué sous [licence MIT](LICENSE). Les notices des composants distribués sont incluses dans le VSIX.
