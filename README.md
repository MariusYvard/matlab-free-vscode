# MATLAB Free

**0.73.0** · [Run the five-file project](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project073) by opening its root folder and executing main073.m. The sensor inherits its recorder across packages. Look for 3, 8, 15, 3, 15 and 31. See the [shifted clocks](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/sim073.mdl) and [mechanical coupling](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/mechanical073.mdl) examples for the supported model subsets.

**0.73.0** · [Ouvrez le dossier complet](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project073) et exécutez main073.m. Le capteur hérite de son enregistreur dans un autre paquet. Vérifiez la suite 3, 8, 15, 3, 15 et 31. Les exemples de [cadences déphasées](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/sim073.mdl) et de [couplage mécanique](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/mechanical073.mdl) illustrent les modèles pris en charge.

**0.72.0 · Hors Marketplace** · [Bilan et empreintes](docs/version-072.md) · [Calcul](docs/calcul-072.md) · [Classes et reprise](docs/objets-072.md) · [Simulink et Simscape](docs/simulation-072.md) · [Mesures](docs/performances-072.md) · [Régressions](docs/regressions-072.md) · [Couverture](docs/couverture-072.md)

**0.72.0** · [Run the multi-file project](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project072) by opening its folder and running main072.m. Three class files share a sensor, its recorder and a calibration. The last line should display 3, 8, 15, 3, 15 and 31.

**0.72.0** · [Ouvrez le dossier du projet](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples/project072) et lancez main072.m. Le capteur hérite de l’enregistreur et conserve une copie de son étalonnage. Les deux variables qui désignent le capteur partagent le même total. La dernière ligne affiche 3, 8, 15, 3, 15 et 31.

**0.71.0 · Télémétrie, calcul et simulation hors Marketplace** · [Exemple de décodage](examples/telemetry071.m) · [Bilan](docs/version-071.md) · [Compatibilité](docs/couverture-071.md) · [Mesures](docs/performances-071.html) · [Fonctions et toolboxes](docs/produits-071.md) · [Parcours VS Code](docs/interface-071.md) · [Régressions](docs/regressions-071.md)

**0.70.0 · calcul multidimensionnel, FFT et réseaux couplés, hors Marketplace** · [Prise en main](docs/moteur-070.md) · [Bilan et empreintes](docs/version-070.md) · [Mesures](docs/performances-070.md) · [Rapport interactif hors ligne](docs/performances-070.html) · [Temps face à MATLAB](docs/performances-070.md#temps-des-expressions-face-à-matlab-r2025b) · [Compatibilité](docs/couverture-070.md) · [Simulation](docs/simulation-070.md)

**0.69.0 · calcul sur tableaux, rétroaction et mesures de cycles, hors Marketplace** · [Prise en main](docs/moteur-069.md) · [Bilan et empreintes](docs/version-069.md) · [Performances par édition](docs/performances-069.md) · [Signatures MATLAB](docs/signatures-069.md) · [Simulation](docs/simulation-069.md)

**0.68.0 · simulation et signal, hors Marketplace** · [Exemples et prise en main](docs/moteur-068.md) · [Bilan et empreintes](docs/version-068.md) · [Mesures par édition](docs/performances-068.md) · [Rapport interactif hors ligne](docs/performances-068.html).

**0.67.0 · fonctions et objets, hors Marketplace** · [Projet de calibration](examples/project067/main067.m) · [Guide du moteur](docs/moteur-067.md) · [Bilan et empreintes](docs/version-067.md) · [Mesures par édition](docs/performances-067.md) · [Rapport interactif hors ligne](docs/performances-067.html).

**0.66.1 · correctif hors Marketplace** · [Bilan et empreintes](docs/version-0661.md) · [Temps et latences](docs/performances-0661.md) · [Rapport interactif hors ligne](docs/performances-0661.html) · [Bornes numériques des propriétés](examples/project066/Limits066.m).

**0.66.0 R3 · six éditions publiées sur le [Marketplace](https://marketplace.visualstudio.com/items?itemName=MariusYvard.matlab-free-vscode)** · [Publication vérifiée](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52712409542) · [Bilan et empreintes](docs/version-066-r3.md) · [Mesures sur les six éditions](docs/performances-066-r3.md) · [Rapport interactif à ouvrir localement](docs/performances-066-r3.html). Les cinq campagnes R2/R3 montrent une baisse du P95 de 23,5 % à 53,2 % sur le 256³ après modification d’une ligne. Les résultats FFT dépendent de la longueur et de la série. La mesure des rotations liées est désormais distincte de l’affichage du texte.

**Historique 0.66.0 R2** · [Nouveautés et limites](docs/version-066.md) · [Exemple de projet](examples/project066/measure066.m) · [Simulation](docs/simulation-066.md) · [Figures](docs/figures-066.md). [Performances par édition](docs/performances-066.md) · [Grille de 13 827 appels](docs/signatures-066.md) · [Blocs des 25 modèles SLX](docs/blocs-066.md). Les limites et les mesures défavorables sont détaillées dans les rapports.


**Run MATLAB scripts offline in VS Code with a built-in Rust engine.** [English guide](extension/README.md#english) · [Guide en français](#installation) · [Install from the Marketplace](https://marketplace.visualstudio.com/items?itemName=MariusYvard.matlab-free-vscode)

**Calcul scientifique, figures interactives et simulation de systèmes dans VS Code.**

Ouvrez un fichier `.m`, exécutez une section et inspectez le résultat dans la même fenêtre. Le moteur Rust embarqué fonctionne hors ligne. Aucune installation de MATLAB, de Python ou de Rust n’est nécessaire pour utiliser l’extension.

[Installation](#installation) · [Premier script](#premier-script) · [Benchmarks](#benchmarks) · [Compatibilité](docs/compatibilite.md) · [Exemples](examples) · [Nouveautés](extension/CHANGELOG.md)

![Galerie de figures avec une hélice, un nuage de points, une surface et son maillage dans VS Code](docs/figures.png)

*Le script [figures.m](examples/figures.m) crée ces quatre vues. Faites pivoter la surface, activez **Synchroniser** et comparez-la à son maillage sous le même angle.*

## Version 0.65.0 · Calcul creux, surfaces et réseaux multiples

La révision 3 cible les mises à jour d’une ligne sur ARM64 et WebAssembly SIMD, la réutilisation des [plans FFT](docs/fft-065.md) et les rotations de plusieurs surfaces. Les [mesures par plateforme](docs/performances-065.md) séparent les comparaisons avec la 0.64 et la première correction 0.65 du 29 décembre.

La révision 2 étend le réemploi des matrices jusqu’à 65 536 coefficients par tampon. Essayez les [48 fonctions de statistiques et de traitement du signal](docs/toolbox-065.md) ou consultez les [blocs Simulink et Simscape](docs/blocs-065.md). Le moteur Rust exécute localement les signatures indiquées. Il ne charge pas les bibliothèques binaires propriétaires.

[Guide de la version](docs/version-065.md) · [Mesures](docs/performances-065.md) · [Rapport interactif](docs/performances-065.html) · [Compatibilité](docs/couverture-065.md)

Comparez des [coupes de surfaces](examples/coupes065.m), simulez [deux réseaux électrothermiques](examples/joule065.mdl) et restaurez les graphes contenant des matrices creuses. Les exemples [numériques](test/parity/library065_cases.m) et [de diagonales](test/parity/diagonals065_cases.m) détaillent les signatures à essayer. Les paquets 0.65.0 se chargent avec **Extensions → Install from VSIX**. Le Marketplace distribue encore la 0.64.0.

## Version 0.64.0 · Reprise, fonctions spéciales et mesures

Découvrez les [nouveautés et limites](docs/version-064.md), le [pont électrothermique et le filtre sur front](docs/simulation-064.md), les [graphes d’objets](docs/objets-064.md) et les [contrôles matriciels et FFT](docs/calcul-064.md).

[Résultats par édition](docs/performances-064.md) · [Rapport interactif à télécharger](docs/performances-064.html) · [Données brutes](docs/benchmark-064.json) · [Couverture](docs/couverture-064.md) · [Appels testés](docs/signatures-064.md) · [Architecture](docs/architecture-064.md) · [Comparatif](docs/comparatif-064.md)

## Version 0.63.0 · Mesures, polygones et simulation

Exécutez un projet avec héritage de classes handle, analysez un polygone simple et comparez deux circuits de chauffage couplés. Dans le Scope, utilisez **N** et **P** pour parcourir les pics. Les longues sessions numériques disposent de points de reprise natifs.

[Guide et limites](docs/version-063.md) · [Calcul](docs/calcul-063.md) · [Objets](docs/objets-063.md) · [Simulation](docs/simulation-063.md)

## Version 0.62.0 · Objets partagés et réseaux à plusieurs branches

Modifiez un objet `handle` par deux références, comparez les températures de trois masses et utilisez **H** ou **B** dans le Scope pour retrouver les extrêmes visibles. Survolez une fonction pour consulter un exemple ciblé et la page correspondante chez MathWorks. Distribution en VSIX.

[Guide 0.62](docs/version-062.md) · [Résultats](docs/performances-062.md) · [Rapport interactif](docs/performances-062.html) · [264 expressions vérifiées](docs/signatures-062.md) · [Comparatif](docs/comparatif-062.md) · [Inventaire et méthode](docs/couverture-062.md) · [Objets](docs/objets-062.md) · [Calcul](docs/calcul-062.md) · [Simulation](docs/simulation-062.md) · [Architecture](docs/architecture-062.md)

## Version 0.61.0 · Des objets aux réseaux instrumentés

Essayez les classes valeur dans les projets à packages imbriqués. Comparez deux tensions sur des axes liés. Exécutez les montages électrothermiques documentés à partir des fichiers SLX instrumentés. Cette version est distribuée en VSIX.

[Guide 0.61](docs/version-061.md) · [Mesures et contrôles](docs/performances-061.md) · [Rapport interactif à télécharger](docs/performances-061.html) · [Classes](docs/objets-061.md) · [Calcul](docs/calcul-061.md) · [Simulation](docs/simulation-061.md) · [Audit](docs/architecture-061.md) · [Comparatif](docs/comparatif-061.md)

## Version 0.60.0 · Mesurer et comparer des systèmes

Ouvrir [compare060.m](examples/compare060.m) et lancer la section. Activer **Axes X** et **Curseur X** pour suivre deux interpolations de température et l’écart entre elles. Sur les surfaces 3D, **Angles** règle le point de vue au degré près. Le Scope propose des voies séparées, une vue de l’écart seul, un accès au pic et un export CSV des mesures.

[Guide 0.60](docs/version-060.md) · [Calcul](docs/calcul-060.md) · [Données et classes](docs/donnees-060.md) · [Simulation](docs/simulation-060.md) · [Audit](docs/architecture-060.md) · [Comparatif](docs/comparatif-060.md) · [Mesures](docs/performances-060.md) · [Rapport interactif à télécharger](docs/performances-060.html) · [JSON](docs/benchmark-060.json)

Le [contrôle R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51113427810) compare désormais les résultats de deux filtres discrets importés depuis Simulink et ceux d’un circuit avec une résistance thermique. Le contrôle Simscape compare deux câblages indépendants. Les [limites de compatibilité](docs/compatibilite.md) restent applicables aux projets et modèles non couverts.

## Version 0.59.0 · Comparer des courbes et des simulations

Exécutez [compare059.m](examples/compare059.m) et activez **Curseur X** pour suivre le déplacement et la vitesse au même instant. Sur une surface, fixez un sommet avec Entrée et faites pivoter la vue pour mesurer les écarts en X, Y et Z. Dans l’oscilloscope, gardez la première simulation comme référence et relancez le calcul avec un autre solveur sur la même grille temporelle.

[Guide 0.59](docs/version-059.md) · [Matrices creuses MAT v7.3](docs/donnees-059.md) · [Simulation](docs/simulation-059.md) · [Calcul](docs/calcul-059.md)

[Télécharger les six éditions depuis GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51082092226) · [SHA-256 et résultats](docs/performances-059.md) · [Banc interactif à télécharger](docs/performances-059.html) · [Comparaison des extensions](docs/comparatif-059.md) · [Architecture](docs/architecture-059.md)

Les [références MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51082092257) couvrent ici 412 cas ainsi que 22 tableaux de simulation complémentaires. La version 0.59.0 se distribue en VSIX. Le lien Marketplace mène à la version publiée précédemment.

## Version 0.58.0 · Mesurer sur les figures

Dans une courbe, cliquez sur un point puis survolez le suivant pour lire ΔX et ΔY. En 3D, basculez entre surface et maillage ou alignez la vue sur un plan. Dans l’oscilloscope, zoomez sur un transitoire et affichez les statistiques des échantillons visibles.

[Guide 0.58](docs/version-058.md) · [Matrices creuses MAT v7.3](docs/donnees-058.md) · [Simulation](docs/simulation-058.md) · [Calcul](docs/calcul-058.md)

[Télécharger les six éditions depuis GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51058689844) · [SHA-256 et résultats](docs/performances-058.md) · [Banc interactif à télécharger](docs/performances-058.html) · [Comparaison des extensions](docs/comparatif-058.md) · [Architecture](docs/architecture-058.md)

Les [références MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51058692309) couvrent ici 412 cas ainsi que 15 tableaux de simulation complémentaires. La version 0.58.0 se distribue en VSIX. Le lien Marketplace mène à la version publiée précédemment.

## Version 0.57.0 · Modifier une valeur pendant un arrêt

Dans [debug057.m](examples/debug057.m), posez un point d’arrêt sur la ligne de calcul de `result`. Dans le panneau de débogage, passez `gain` à 10 et la cellule (2,1) de A à −4,5 en saisissant `-4.5`. Après un pas, `result` vaut 5,5. Le fichier source reste inchangé.

La 0.57 étend aussi la lecture des [structures et matrices creuses MAT v7.3](docs/donnees-057.md). Les [produits de matrices et FFT](docs/calcul-057.md) réutilisent davantage de données préparées. Les [horloges décalées](examples/multirate057.m) et le [circuit RLC](examples/rlc057.mdl) disposent de contrôles numériques dédiés.

[Guide de la version](docs/version-057.md) · [Résultats des six éditions](docs/performances-057.md) · [Rapport HTML à télécharger](docs/performances-057.html) · [Simulation](docs/simulation-057.md) · [Compatibilité](docs/compatibilite.md)

La 0.57.0 se teste depuis les VSIX de la [compilation GitHub](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51038226922). Le [contrôle MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51038226842) couvre 412 cas et neuf tableaux supplémentaires de simulation. Le Marketplace conserve la version précédemment publiée.

## Version 0.56.0 · Explorer et reprendre un calcul

La [compilation des six éditions](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51028188713) et le [contrôle MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51028188817) ont abouti pour la 0.56.0. Le [bilan local](docs/version-056.md) est antérieur à ces contrôles.

Ouvrez une matrice dans Variables pour atteindre une cellule par ses coordonnées. Essayez la [boucle à plusieurs périodes](examples/multirate056.m), le [circuit de condensateurs](examples/parallel056.mdl) et les [assertions de longueur](examples/tests/testLength056.m). Les produits denses acceptent des changements simultanés sous conditions. La reprise de sessions mixtes reste sur le moteur natif.

[Bilan](docs/version-056.md) · [Mesures](docs/performances-056.md) · [Rapport interactif hors ligne](docs/performances-056.html) · [Données](docs/benchmark-056.json) · [Comparaison des extensions](docs/comparatif-056.md)

## Version 0.55.0 · Reprendre et comparer une expérience

Avec un dossier local approuvé, lancez le script ci-dessous, enregistrez la session avec la palette de commandes et redémarrez le moteur. Restaurez la sauvegarde dans une session vide puis exécutez `disp(ismissing(labels))`. La deuxième position est la seule manquante.

```matlab
labels = ["vitesse", "", "<missing>"];
labels(2) = missing;
mesures = [12 14; 15 18];
```

[Explorer une méthode d’instance](examples/project055/main055.m) · [Simuler deux canaux en boucle fermée](examples/feedback055.m) · [Nouveautés et limites](docs/version-055.md) · [Architecture](docs/architecture-055.md)

## Version 0.54.0 · Explorer et fiabiliser les mesures

- [Ouvrez le projet de démonstration](examples/project054/main054.m) et utilisez F12 sur le constructeur puis sur la méthode statique `gain`. La navigation fonctionne sans exécuter la classe.
- [Repérez les mesures manquantes](docs/types-054.md), [importez une fenêtre complexe](docs/mat-054.md) ou [simulez un retour multivariable dynamique](test/parity/feedback054.m).
- Consultez le [bilan de la version](docs/version-054.md), les [mesures des six éditions](docs/performances-054.md), le [rapport interactif à télécharger](docs/performances-054.html) et l’[audit de l’architecture](docs/audit-architecture-054.md).

## Version 0.53.0 · Modifier, sauvegarder et reprendre

[Ouvrez la démonstration](examples/project053/main053.m) et exécutez le script. Les deux fonctions de `lab053.signal053` produisent **45**. Créez ensuite `A = [scaled 7];`, [modifiez une valeur dans Variables](docs/variables-053.md) et annulez la saisie. Dans un espace local approuvé, la palette permet de [sauvegarder la session numérique](docs/version-053.md) puis de la restaurer dans un moteur vide.

- [Distinguer caractères et chaînes](docs/types-053.md) et [résoudre les collisions entre packages](docs/projet-053.md).
- [Relier deux systèmes multivariables et fermer une boucle](test/parity/loops053.m).
- [Comparer les six éditions](docs/performances-053.md) ou [ouvrir le rapport interactif téléchargé](docs/performances-053.html).

## Version 0.52.0 · Du fichier MAT au test paramétré

[Importez une sélection](docs/mat-052.md) dans une nouvelle variable, puis [vérifiez les données d’un capteur](docs/types-052.md) avec deux paramètres et des tolérances combinées. Le moteur vérifie l’absence de conflit avant d’ajouter une matrice à la session.

- [Ouvrir un script avec un import et deux fonctions homonymes](examples/project052/main052.m).
- [Comprendre la reprise d’une longue session numérique](docs/version-052.md).
- [Comparer les six éditions](docs/performances-052.md) et [ouvrir le rapport interactif hors ligne](docs/performances-052.html).

## Version 0.51.0 · Reprendre un calcul et explorer ses résultats

Utilisez le bouton d’arrêt dans l’éditeur MATLAB pendant un calcul de la session principale. Au prochain appel, le moteur rejoue les entrées validées dans la limite de 512 opérations et 16 Mio. Les détails et exceptions figurent dans le [guide 0.51](docs/version-051.md).

- [Surveiller une tranche de matrice](docs/debug-051.md) et renommer des fonctions privées sous conditions.
- [Explorer les grands MAT](docs/hdf-051.md) à partir d’une ligne et d’une colonne.
- [Manipuler des champs de capteurs](examples/sensors051.m) et [vérifier les types](examples/tests/testTypes051.m).
- [Comparer les performances](docs/performances-051.md) et [consulter les mesures interactives](docs/performances-051.html).

## Version 0.50.0 · Suivre et modifier un calcul multifichier

**Maj+Entrée** exécute une ligne ou une sélection et avance. Pour retrouver Ctrl+Entrée sur les cellules %% (Cmd+Entrée sur Mac), activer `matlabFree.cellShortcut`. Le [comparatif avec Matlab in VSCode](docs/comparatif-050.md) précise les écarts avec le moteur MATLAB installé.

- [Entrer dans une fonction privée, surveiller une matrice et journaliser un passage](docs/debug-050.md).
- [Rechercher les références qualifiées et renommer une fonction de package](docs/projet-050.md).
- [Exécuter des tests paramétrés et préparer une suite](docs/tests-050.md).
- [Exemple de conversion et d’assemblage de texte](examples/labels050.m) et [limites du moteur](docs/compatibilite.md).
- [Mesures 0.49 / 0.50](docs/performances-050.md) et [comparatif des outils VS Code](docs/comparatif-050.md).

Les cinq éditions natives et WebAssembly peuvent recalculer jusqu’à quatre bandes d’un produit matriciel réel. Le worker natif évite aussi une copie de certaines réponses binaires fragmentées. Sous Windows, trois bandes modifiées sont plus rapides en médiane sur les deux moteurs avec worker. Une seule bande et le solveur ralentissent dans la même campagne.

[Six VSIX et tests par plateforme](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50774796521) · [Contrôle Marketplace sans envoi](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50776257253)

## Version 0.49.0 · Reprendre un projet MATLAB

- [Déboguer plusieurs sorties](docs/debug-049.md) avec un point d’arrêt conditionnel et inspecter les résultats dans le script appelant.
- [Naviguer dans les packages et dossiers privés](docs/projet-049.md) et essayer le [projet de démonstration](examples/project049/main049.m).
- [Tester une classe](docs/tests-049.md) avec préparation et nettoyage de chaque cas.
- [Assembler et découper du texte](docs/texte-049.md) avec `strcat` et `strsplit`.
- [Prévisualiser de grands MAT compressés](docs/donnees-049.md) et certaines [matrices v7.3 HDF5](docs/hdf-049.md) en lecture seule.

### Autres outils du projet

- [Déboguer les fonctions](docs/debug-048.md) avec F11, inspecter les variables de chaque appel et revenir au script avec Maj+F11.
- [Rechercher les références dans les fichiers fermés et préparer un renommage](docs/navigation-048.md) avec Maj+F12 et F2.
- [Repérer les dépendances possibles](docs/donnees-048.md) dans le rapport de compatibilité et vérifier les dossiers de fonctions.
- [Lancer des tests structurés](docs/tests-048.md) depuis le panneau Tests de VS Code.
- [Parcourir une matrice et prévisualiser les grands MAT](docs/donnees-048.md) sans remplacer les variables de session.

## Installation

MATLAB Free fonctionne avec **VS Code bureau 1.85 ou ultérieur**. Les différentes éditions partagent le même identifiant. Installez-en une seule.

| Édition | Quand la choisir |
|---|---|
| **Portable** | Pour utiliser le moteur WebAssembly SIMD sur les différentes plateformes, sans exécutable natif. |
| **Native** | Pour laisser le mode automatique choisir entre le moteur Rust natif et WebAssembly sur Windows x64, Linux x64 ou ARM64, macOS Intel ou Apple Silicon. |

Dans le panneau **Extensions**, recherchez `@id:MariusYvard.matlab-free-vscode` ou ouvrez [MATLAB Free sur le Marketplace](https://marketplace.visualstudio.com/items?itemName=MariusYvard.matlab-free-vscode). Cliquez sur **Installer**. VS Code choisit automatiquement l’édition native compatible lorsqu’elle existe et utilise le portable sur les autres plateformes. Pour choisir une édition spécifique ou installer hors ligne, utilisez la procédure ci-dessous.

1. Téléchargez le VSIX depuis les [versions publiées](https://github.com/MariusYvard/matlab-free-vscode/releases) ou les [compilations GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/build-vsix.yml?query=branch%3Amain). Dans **Artifacts**, l’archive sans suffixe de plateforme contient les fichiers portable et Linux x64. Le VSIX portable porte le nom `matlab-free-vscode-0.50.0.vsix`.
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

**Version 0.63.0 · MATLAB R2025b · Linux x64**

Sur seize scénarios, le calcul Rust seul obtient seize médianes et seize P95 inférieurs à MATLAB. Le worker natif et le mode automatique en obtiennent chacun quinze et treize, le worker WASM quatorze et sept. Face à la 0.62 sur les six éditions, le P95 baisse pour 25 des 36 cas du worker et 168 des 360 cas directs de calcul. Les résultats varient selon les tailles et les machines.

[Résultats et régressions](docs/performances-063.md) · [Rapport interactif à télécharger](docs/performances-063.html) · [Séries brutes](docs/benchmark-063.json) · [304 contrôles](docs/signatures-063.md) · [Couverture](docs/couverture-063.md) · [Audit](docs/architecture-063.md) · [Comparatif](docs/comparatif-063.md)

**Version 0.62.0 · MATLAB R2025b · Linux x64**

Sur les 16 scénarios du banc de référence, le moteur Rust seul réalise 16 médianes et 16 P95 inférieurs à MATLAB. Le mode automatique en obtient 14 et 13, le worker natif 13 et 13 et le worker WASM 14 et 7. Les mesures de bout en bout dans VS Code, les changements de moteur en session longue et les régressions sont détaillés séparément.

[Comparaison des six éditions](docs/performances-062.md) · [Rapport interactif à télécharger](docs/performances-062.html) · [Données brutes](docs/benchmark-062.json) · [Bilan 0.61](docs/performances-061.md)

**Version 0.55.0 · MATLAB R2025b · Linux x64**

[Comparaison des six éditions](docs/performances-055.md) · [Rapport interactif à télécharger](docs/performances-055.html) · [Données brutes](docs/benchmark-055.json)

**Version 0.54.0 · MATLAB R2025b Update 7 · Linux x64**

[Résultats et périmètre](docs/performances.md) · [Données de référence](docs/benchmark-0.54.0.json) · [Régressions et gains par plateforme](docs/performances-054.md)

**Version 0.53.0 · MATLAB R2025b Update 7 · Linux x64**

Sur 16 scénarios et 149 800 valeurs de contrôle, le moteur Rust seul a obtenu 16 médianes et 16 P95 inférieurs à MATLAB. Le mode automatique et le worker natif obtiennent chacun 15 médianes et 11 P95 inférieurs. WebAssembly avec worker en obtient 14 et 9. Les calculs répétés peuvent utiliser les caches. Ces mesures excluent l’activation et le rendu de VS Code.

[398 sorties vérifiées par mode](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50812786040) · [Données Linux](docs/benchmark-0.53.0.json) · [Comparaisons par paire](docs/performances-053.md)

**Version 0.52.0 · MATLAB R2025b Update 7 · Linux x64**

Sur [16 scénarios](docs/performances.md), le calcul Rust seul a une médiane et un P95 plus bas que MATLAB dans les 16 cas. En incluant les échanges, chacun des trois modes a une médiane plus basse dans 14 cas. Activation de VS Code et dessin exclus. Les scripts fixes peuvent profiter des caches.

[Parité sur 390 sorties](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50804642274) · [Mesures Linux](docs/benchmark-0.52.0.json) · [Comparaisons 0.51 et 0.52](docs/performances-052.md)

**Version 0.51.0 · MATLAB R2025b Update 7 · Linux x64**

Sur [16 scénarios](docs/performances.md), le calcul Rust seul a une médiane et un P95 plus bas que MATLAB dans les 16 cas. En incluant les échanges, les trois modes ont une médiane plus basse dans 15 cas. Ce banc exclut le démarrage de VS Code et le dessin. Les scripts fixes peuvent profiter des caches.

[Parité sur 383 sorties](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50787219664) · [Données Linux](docs/benchmark-0.51.0.json) · [Rapport à ouvrir localement](docs/performances-051.html)

**Version 0.50.0 · MATLAB R2025b Update 7 · Linux x64**

Sur les [16 scénarios mesurés](docs/performances.md), le calcul Rust seul est plus rapide en médiane dans 16 cas. Avec les échanges du worker, le portable et le natif sont plus rapides dans 14 cas chacun et le mode automatique dans 13 cas. Les p95 sont inférieurs à MATLAB dans 6 cas en portable et 11 en natif comme en automatique. Les scripts fixes peuvent profiter des caches. Ces chiffres excluent le lancement de VS Code et le dessin. Les machines diffèrent entre les deux campagnes Linux.

[Parité et données MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50764875283) · [Données Linux](docs/benchmark-0.50.0.json) · [Comparaison alternée Windows 0.49 / 0.50](docs/performances-050.md) · [Rapport interactif à ouvrir localement](docs/performances-050.html)

**Version 0.49.0 · MATLAB R2025b Update 7 · Linux x64 · AMD EPYC 9V45 96-Core Processor**

Nombre de scénarios sur 16 où le temps de MATLAB Free est inférieur à celui de MATLAB. Le 95ᵉ percentile rend visibles les ralentissements ponctuels.

| Configuration | Médiane | 95ᵉ percentile |
|---|---:|---:|
| VSIX portable, WebAssembly SIMD | **14/16** | 8/16 |
| VSIX natif, choix automatique | **15/16** | 12/16 |
| VSIX natif, Rust imposé | **15/16** | 11/16 |
| Moteur Rust seul | **16/16** | 16/16 |

Les trois premières lignes incluent les échanges entre TypeScript et le moteur. La dernière isole le calcul Rust. Les mesures excluent l’ouverture de VS Code et le dessin des figures. Elles portent sur une seule machine et 31 exécutions à chaud par scénario.

### Temps médians sur cinq scripts

| Script | Portable | MATLAB |
|---|---:|---:|
| Produit matriciel variable, 128 × 128 | 0,2415 ms | 0,6700 ms |
| FFT variable, 8 192 points | 0,2294 ms | 0,5190 ms |
| SVD variable, 40 × 40 | 0,2720 ms | 0,3850 ms |
| FFT à entrée fixe, 8 192 points | 0,2123 ms | 0,1760 ms |
| Produits vectoriels, 1 024 paires | 0,0856 ms | 0,0450 ms |

MATLAB garde l’avantage sur les produits vectoriels face aux trois workers et sur la FFT fixe face au portable. Les résultats se limitent aux scripts indiqués.

**Contrôle numérique.** Les quatre configurations ont chacune validé 374 sorties sur 89 373 valeurs. MATLAB R2025b a également exécuté les quatre nouveaux cas de test 0.49.0. Le banc de performances contrôle séparément 149 800 valeurs finales.

[Les 16 scénarios et les temps détaillés](docs/performances.md) · [Données JSON](docs/benchmark-0.49.0.json) · [Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50299612040) · [Rapport interactif Windows face à la 0.48.0](docs/performances-049.html)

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
