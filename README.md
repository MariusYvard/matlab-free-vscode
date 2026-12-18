# MATLAB Free

**Run MATLAB scripts offline in VS Code with a built-in Rust engine.** [English guide](extension/README.md#english) · [Guide en français](#installation) · [Install from the Marketplace](https://marketplace.visualstudio.com/items?itemName=MariusYvard.matlab-free-vscode)

**Calcul scientifique, figures interactives et simulation de systèmes dans VS Code.**

Ouvrez un fichier `.m`, exécutez une section et inspectez le résultat dans la même fenêtre. Le moteur Rust embarqué fonctionne hors ligne. Aucune installation de MATLAB, de Python ou de Rust n’est nécessaire pour utiliser l’extension.

[Installation](#installation) · [Premier script](#premier-script) · [Benchmarks](#benchmarks) · [Compatibilité](docs/compatibilite.md) · [Exemples](examples) · [Nouveautés](extension/CHANGELOG.md)

![Galerie de figures avec une hélice, un nuage de points, une surface et son maillage dans VS Code](docs/figures.png)

*Le script [figures.m](examples/figures.m) crée ces quatre vues. Faites pivoter la surface, activez **Synchroniser** et comparez-la à son maillage sous le même angle.*

## Version 0.46.0 · Vérifier, déboguer et adapter un projet

- [Analyser un fichier ou un dossier](docs/analyse-046.md) sans exécuter de code. Le panneau Problèmes distingue les avertissements des appels à vérifier.
- [Déboguer un script](docs/debug-046.md) avec points d’arrêt et variables dans une session Rust isolée. Les boucles et les fonctions restent des étapes indivisibles.
- [Réutiliser des scripts](docs/scripts-046.md) avec commentaires de bloc, nettoyage sélectif des variables et paramètres facultatifs. Essayer [la calibration](examples/scripts046.m).
- [Comparer les performances à la 0.45.2](docs/performances-046.md). Les mesures Linux ci-dessous utilisent MATLAB R2025b Update 7.

La publication Marketplace est distincte de la construction des VSIX. Pour tester précisément cette version, vérifier son numéro dans VS Code.

## Installation

MATLAB Free fonctionne avec **VS Code bureau 1.85 ou ultérieur**. Les différentes éditions partagent le même identifiant. Installez-en une seule.

| Édition | Quand la choisir |
|---|---|
| **Portable** | Pour utiliser le moteur WebAssembly SIMD sur les différentes plateformes, sans exécutable natif. |
| **Native** | Pour laisser le mode automatique choisir entre le moteur Rust natif et WebAssembly sur Windows x64, Linux x64 ou ARM64, macOS Intel ou Apple Silicon. |

Dans le panneau **Extensions**, recherchez `@id:MariusYvard.matlab-free-vscode` ou ouvrez [MATLAB Free sur le Marketplace](https://marketplace.visualstudio.com/items?itemName=MariusYvard.matlab-free-vscode). Cliquez sur **Installer**. VS Code choisit automatiquement l’édition native compatible lorsqu’elle existe et utilise le portable sur les autres plateformes. Pour choisir une édition spécifique ou installer hors ligne, utilisez la procédure ci-dessous.

1. Téléchargez le VSIX depuis les [versions publiées](https://github.com/MariusYvard/matlab-free-vscode/releases) ou les [compilations GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/build-vsix.yml?query=branch%3Amain). Dans **Artifacts**, l’archive sans suffixe de plateforme contient les fichiers portable et Linux x64. Le VSIX portable porte le nom `matlab-free-vscode-0.46.0.vsix`.
2. Décompressez l’archive si nécessaire. Dans VS Code, ouvrez **Extensions → … → Installer à partir d’un VSIX** et sélectionnez le fichier.
3. Ouvrez un dossier de confiance. La commande **MATLAB: Afficher le moteur actif** indique le moteur de la session.

## Premier script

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

Le fichier, les sections et les sélections partagent les mêmes variables. Pour examiner `signal`, lancez **MATLAB: Afficher les variables Rust**. Pour mettre en forme le code, faites un clic droit et choisissez **Mettre en forme le document** ou **Mettre en forme la sélection**.

[Ouvrir un fichier avec le bon éditeur](docs/ouverture.md) · [Configurer le formatage à l’enregistrement](docs/formatage.md)

## Benchmarks

**Version 0.46.0 · MATLAB R2025b Update 7 · Linux x64 · AMD EPYC 9V74**

Chaque cellule indique le nombre de scénarios où le temps de MATLAB Free est inférieur à celui de MATLAB. Le 95ᵉ percentile indique le temps que 95 % des exécutions ne dépassent pas.

| Configuration | Médiane | 95ᵉ percentile |
|---|---:|---:|
| VSIX portable, WebAssembly SIMD | **15/16** | 8/16 |
| VSIX natif, choix automatique | **14/16** | 11/16 |
| VSIX natif, Rust imposé | **13/16** | 11/16 |
| Moteur Rust seul | **16/16** | 16/16 |

Les trois premières lignes incluent les échanges entre TypeScript et le moteur. La dernière isole le calcul Rust. Les mesures excluent l’ouverture de VS Code et le dessin des figures. Elles portent sur une seule machine et 31 exécutions à chaud par scénario.

### Temps médians sur cinq scripts

| Script | Portable | MATLAB |
|---|---:|---:|
| Produit matriciel variable, 128 × 128 | 0,6933 ms | 0,9110 ms |
| FFT variable, 8 192 points | 0,3549 ms | 0,6460 ms |
| SVD variable, 40 × 40 | 0,3844 ms | 0,4660 ms |
| FFT à entrée fixe, 8 192 points | 0,2275 ms | 0,2420 ms |
| Produits vectoriels, 1 024 paires | 0,1108 ms | 0,0610 ms |

MATLAB conserve la meilleure médiane sur les produits vectoriels. Pour la SVD fixe, le mode automatique est plus lent que MATLAB et le portable est plus rapide. La comparaison ne couvre ni les extensions concurrentes ni l’ensemble des projets MATLAB.

**Contrôle numérique.** Les quatre configurations ont chacune validé 360 sorties sur 89 311 valeurs. Les six sorties supplémentaires de la version 0.46.0 portent sur les variables de session et les arguments facultatifs. Le banc de performances contrôle séparément 149 800 valeurs finales.

[Les 16 scénarios et les temps détaillés](docs/performances.md) · [Données JSON](docs/benchmark-0.46.0.json) · [Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50262855396) · [Rapport interactif Windows face à la 0.45.2](docs/performances-046.html)

### Résultats historiques de la 0.45.0 face à la 0.44.0

- **SVD sur données variables.** Pour une matrice diagonale par blocs de 64 × 64 composée de huit blocs indépendants, l’accélération médiane atteint 2,07× en portable et 1,81× en natif sur cinq comparaisons Linux. Le témoin dense de même taille évolue peu.
- **Inspection 3D.** Sur 32 768 points dans Chromium avec un Intel Arc 140V, le survol à chaud passe de 1,145 à 0,265 ms. Le premier survol passe de 2,7 à 4,2 ms sur cette série. Les rotations varient entre les essais. [Détails du rendu](docs/gpu-045.md)

## Du signal au modèle

| Objectif | Exemple à ouvrir | Résultat à observer |
|---|---|---|
| Regrouper les relevés de deux capteurs sur deux jours | [reductions.m](examples/reductions.m) | Trois moyennes horaires de 19, 21 et 23 °C malgré une mesure manquante. |
| Comparer deux rendus 3D | [grille_gpu.m](examples/grille_gpu.m) | La même grille en maillage et en surface. Canvas est actif par défaut, WebGL 2 reste expérimental. |
| Localiser les commutations d’un relais | [relais_hysteresis.mdl](examples/relais_hysteresis.mdl) | Premier changement de pente à 0,3735 s et état final de 0,241 à 2 s. |
| Suivre un bilan thermique | [chaine_thermique.mdl](examples/chaine_thermique.mdl) | Quatre masses partagent trois températures. Le centre reste à 300 K. |

Pour les deux modèles, choisissez **TR-BDF2**, une durée de **2 s** et un pas de **0,001 s**. [Équations et solutions de référence](docs/physique-045.md)

![Éditeur de diagrammes avec bibliothèque de blocs, boucle de commande et oscilloscope intégré](docs/editor.png)

La commande **MATLAB: Nouveau diagramme de blocs** ouvre l’éditeur. Pour modifier un modèle importé, utilisez **MATLAB: Créer une copie modifiable du diagramme**. Les propriétés inconnues peuvent être perdues lors de la conversion.

## Compatibilité et limites

- **Scripts et données** — Fonctions locales et voisines, matrices réelles et complexes, FFT, SVD, calcul numérique et [réductions multidimensionnelles](docs/matlab-045.md). La couverture du langage, des classes et des toolboxes reste partielle.
- **Fichiers** — Inspection de données MAT, extraction du code des Live Scripts, récupération de séries FIG, échanges CSV et XLSX. La lecture MAT v7.3 est partielle. Les fichiers MEX et P-code sont identifiés sans être exécutés.
- **Simulink et Simscape** — Import de modèles SLX et MDL compatibles, simulation de blocs et de certains réseaux physiques. Les callbacks, la restitution fidèle de tous les modèles et les réseaux multiphysiques généraux restent hors périmètre.

[Matrice de compatibilité et tests](docs/compatibilite.md) · [Fonctions, blocs et API VS Code](docs/integration.md) · [Solveurs](docs/solveur-raide.md) · [Oscilloscope](docs/scope.md)

## Compiler et tester

Pour le développement, utilisez Node.js 24 et Rust stable. Depuis la racine du dépôt, lancez les commandes suivantes.

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked --manifest-path core/Cargo.toml
cd extension
npm ci
npm test
npm run package
```

La commande `npm run package:native` produit l’édition de la plateforme de compilation si elle est prise en charge. La [CI](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/build-vsix.yml) vérifie les VSIX extraits. Les [tests de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/numerical.yml) utilisent MATLAB uniquement pour les comparaisons.

[Architecture Rust](docs/rust.md) · [Publication Marketplace](docs/marketplace.md) · [Historique des versions](extension/CHANGELOG.md) · [Anciennes notes de version détaillées](https://github.com/MariusYvard/matlab-free-vscode/blob/cb1924c505618f54bc90040605341f9dd09f4476/README.md) · [Signaler un problème](https://github.com/MariusYvard/matlab-free-vscode/issues)

---

**Marius Yvard** · [Licence MIT](LICENSE) · Extension indépendante, sans affiliation avec MathWorks. Les notices des dépendances sont incluses dans chaque VSIX.
