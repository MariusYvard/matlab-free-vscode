# MATLAB Free

**Écrivez, formatez et exécutez vos scripts `.m` directement dans VS Code.** Inspectez vos variables, comparez des courbes et faites pivoter vos surfaces 3D sans quitter l’éditeur.

Le moteur Rust est inclus. Les calculs s’exécutent localement, même hors ligne, sans installer MATLAB, Python ou Rust. L’extension indépendante prend en charge un [sous-ensemble du langage et des formats MATLAB](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/compatibilite.md).

![Quatre vues interactives dans VS Code avec une hélice, un nuage de points, une surface et son maillage](https://raw.githubusercontent.com/MariusYvard/matlab-free-vscode/main/docs/figures.png)

[Reproduire ces figures](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/figures.m) · [Explorer les exemples](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples) · [Consulter les nouveautés](https://github.com/MariusYvard/matlab-free-vscode/blob/main/extension/CHANGELOG.md)

## Votre première figure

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

## Du fichier source aux résultats

- **Édition** — Repérez les erreurs de délimiteurs et de blocs, consultez les signatures et utilisez **Mettre en forme le document** ou **Mettre en forme la sélection**. Le [formatage à l’enregistrement](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/formatage.md) est facultatif.
- **Calcul** — Manipulez des matrices réelles et complexes, calculez une FFT ou une SVD, résolvez des systèmes linéaires et intégrez des équations différentielles. Essayez les [moyennes sur plusieurs axes](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/reductions.m) avec des mesures manquantes.
- **Visualisation** — Survolez un point pour lire ses coordonnées. Faites glisser la vue pour tourner, utilisez la molette pour zoomer et maintenez Maj pour déplacer la figure. **Synchroniser** applique la même caméra aux autres vues 3D.
- **Simulation** — Lancez **MATLAB: Nouveau diagramme de blocs**, reliez une source à un gain et à un oscilloscope, puis cliquez sur **Simuler**. Le [modèle à relais](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/relais_hysteresis.mdl) permet d’essayer la détection des seuils.

## Quels fichiers pouvez-vous ouvrir ?

| Format | Prise en charge |
|---|---|
| `.m`, `.ssc` | Édition et coloration. Exécution des scripts MATLAB compatibles. |
| `.mat`, CSV, XLSX | Inspection et échange de données numériques. Lecture partielle des fichiers MAT v7.3. |
| `.mlx`, `.fig` | Extraction du code des Live Scripts et reconstruction des séries graphiques reconnues. |
| `.slx`, `.mdl` | Exploration des modèles, simulation des blocs compatibles et création d’une copie modifiable. |

Conservez les fichiers originaux. Les conversions peuvent perdre des propriétés. Les toolboxes, les modèles Simulink et les réseaux Simscape sont partiellement pris en charge. L’extension n’exécute ni les fichiers MEX ni le P-code. [Détail des formats](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/ouverture.md)

## Benchmarks de la version 0.45.0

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

**Marius Yvard** · [Licence MIT](https://github.com/MariusYvard/matlab-free-vscode/blob/main/LICENSE) · [Code source](https://github.com/MariusYvard/matlab-free-vscode) · [Signaler un problème](https://github.com/MariusYvard/matlab-free-vscode/issues)

VS Code bureau 1.85 ou version ultérieure. Ouvrez uniquement des projets de confiance. MATLAB Free est un projet indépendant, sans affiliation avec MathWorks.
