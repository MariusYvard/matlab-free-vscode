<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/banner-dark.svg">
    <img src="docs/banner.svg" alt="matlab-free-vscode" width="100%">
  </picture>
</p>

# matlab-free-vscode

Par **Marius Yvard**.

**Ouvrez vos fichiers MATLAB dans VS Code.** Installez un seul VSIX puis ouvrez un fichier `.m` depuis l’explorateur. Si un autre langage est sélectionné, faites un clic droit sur le fichier et choisissez **MATLAB: Ouvrir un fichier MATLAB, Simulink ou Simscape**. Cette commande est aussi disponible avec Ctrl+Maj+P (Cmd+Maj+P sur Mac). [Guide des formats](docs/ouverture.md).

## Version 0.45.0

**Suivez les commutations d’un relais.** Dans [relais_hysteresis.mdl](examples/relais_hysteresis.mdl), choisissez TR-BDF2 et simulez 2 s avec un pas de sortie de 0,001 s. Le premier changement de pente tombe entre deux points, à 0,3735 s. L’état final vaut 0,241. Dans [chaine_thermique.mdl](examples/chaine_thermique.mdl), quatre masses partagent trois températures. Vérifiez le bilan d’énergie avec les [équations des deux modèles](docs/physique-045.md).

**Comparez deux jours de mesures.** Le script [reductions.m](examples/reductions.m) regroupe deux capteurs et deux journées en une seule opération. Malgré une mesure manquante, il retrouve les trois moyennes horaires de 19, 21 et 23 °C. [Axes et options disponibles](docs/matlab-045.md).

**Inspectez un nuage de points.** Passez le pointeur sur la figure puis changez l’angle. La [sonde 3D](docs/gpu-045.md) réutilise la projection tant que la caméra reste fixe. Canvas reste le mode initial et WebGL 2 expérimental.

Le calcul des valeurs singulières reconnaît les blocs diagonaux indépendants. Les [mesures interactives à ouvrir localement](docs/performances-0.45.0.html) distinguent les matrices variables, la réutilisation d’une réponse et les rotations. Voir le [protocole](docs/performances.md) et la [matrice de compatibilité](docs/compatibilite.md).

## Version 0.44.0

**Suivez les livraisons d’eau jour après jour.** Ouvrez [cumuls.m](examples/cumuls.m) et lancez le fichier. Les deux courbes montrent combien de litres ont été livrés et combien restent à livrer à partir du jour choisi. Deux relevés manquent. Le total des valeurs connues atteint 27 litres, dans les deux sens. [Cumuls, axes et données manquantes](docs/matlab-044.md).

**Comparez deux décroissances.** Ouvrez la [boucle avec retour négatif](examples/retour_inverse.mdl) ou le [modèle de refroidissement](examples/refroidissement_compact.mdl). Simulez 2 s avec le solveur raide TR-BDF2 et un pas de 0,001 s. L’état descend à 0,135335 et la température à 297,358 K. [Équations, blocs et unités pris en charge](docs/physique-044.md).

**Faites pivoter une surface.** Dans [grille_gpu.m](examples/grille_gpu.m), activez **WebGL 2**. La grille régulière envoie 63 339 octets de géométrie et de palette, contre 271 029 en 0.43.0. Survolez un sommet pour retrouver les coordonnées d’origine. Canvas reste le mode initial. [Précision et limites du rendu](docs/gpu-044.md).

Le moteur réutilise la factorisation d’une matrice inchangée et regroupe le transfert des variables scalaires avec la première commande matricielle. Consultez le [rapport interactif à ouvrir localement](docs/performances-0.44.0.html), le [protocole](docs/performances.md) et la [matrice de compatibilité](docs/compatibilite.md).

## Version 0.43.0

**Remettez des mesures dans le bon ordre.** Ouvrez [orientation.m](examples/orientation.m) et exécutez le fichier. Les deux courbes montrent le signal avant et après correction. Le script vérifie que les 24 mesures ont retrouvé leur place. [Inversions, décalages circulaires et permutations](docs/matlab-043.md).

**Essayez les deux nouveaux modèles.** Choisissez le solveur raide TR-BDF2 avec un pas de 0,001 s pendant 2 s. La [population](examples/croissance.mdl) atteint environ 0,88636 et la [résistance chauffante](examples/joule_variable.mdl) atteint 303,18 K. Les [équations et limites](docs/physique-043.md) permettent de contrôler chaque résultat.

**Faites pivoter une grille.** Dans [grille_gpu.m](examples/grille_gpu.m), activez **WebGL 2** pour essayer le [rendu expérimental](docs/gpu-043.md). La grille de test utilise 74,55 % d’octets en moins lors du premier envoi à WebGL. La fluidité dépend du pilote. Canvas reste disponible par défaut.

Les expressions scalaires simples peuvent s’exécuter directement dans le moteur WebAssembly. Le [rapport interactif](docs/performances-0.43.0.html) distingue les calculs répétés, les entrées variables et le coût des transferts. Voir aussi la [matrice de compatibilité](docs/compatibilite.md).

## Version 0.42.0

**Comparez deux rendus d’une même surface.** Ouvrez [grille_gpu.m](examples/grille_gpu.m), exécutez le fichier et faites pivoter le maillage. Cliquez sur **WebGL 2** pour essayer le rendu accéléré. Canvas reste le choix par défaut. Si le navigateur utilise un rendu logiciel, WebGL peut ralentir la rotation. [Essais sur Intel et SwiftShader](docs/gpu-042.md).

**Résolvez un système et vérifiez les résultats.** [resolution.m](examples/resolution.m) ajuste une droite à quatre mesures avec `linsolve`, puis calcule une solution de norme minimale avec `lsqminnorm`. [Cas acceptés et limites](docs/matlab-042.md).

**Simulez une entrée variable ou un échange thermique.** Essayez la [boucle avec rampe](examples/asservissement_rampe.mdl) et la [paroi cylindrique](examples/tube_table.mdl). Les [équations et réglages](docs/physique-042.md) permettent de comparer les sorties à des valeurs attendues.

Le moteur stocke directement les scalaires et regroupe les petits calculs des sections. Consultez le [rapport interactif à ouvrir localement](docs/performances-0.42.0.html), le [protocole de mesure](docs/performances.md) et la [matrice de compatibilité](docs/compatibilite.md).

La [compilation de la 0.42.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50045099319) produit un VSIX portable et cinq éditions natives. Les [contrôles MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50045099317) couvrent 284 sorties sur 88 572 valeurs. Le moteur de simulation physique reste expérimental.

## Version 0.41.0

**Faites pivoter un nuage de points avec WebGL 2.** Exécutez ces deux lignes dans un fichier `.m`, puis activez **WebGL 2** au-dessus du nuage. Le rendu est expérimental. Canvas reste disponible si la webview refuse WebGL ou si le contexte est perdu. [Rendu, navigation et limites](docs/gpu-041.md).

```matlab
t = 1:8192;
scatter3(sin(t / 81), cos(t / 83), sin(t / 101))
```

- Le moteur réutilise les grilles régulières et évite une copie pour les petites sources WebAssembly. Le [choix automatique](docs/rust.md) tient davantage compte des dimensions explicites des matrices. Une session conserve son moteur tant qu’elle contient vos variables.
- Dix-huit fonctions supplémentaires pour les angles et les [coordonnées polaires et sphériques](test/parity/coordinates.m), avec complétion dans les fichiers `.m`. [Trajectoire d’une sonde sur une sphère avec plot3](examples/coordonnees.m).
- Deux démonstrations de simulation pour [comparer modulo et reste](examples/modulo.mdl) et [étudier le refroidissement d’une paroi](examples/conduction_table.mdl). [Valeurs attendues et limites](docs/physique-041.md).

Les [six VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50031453668) ont passé les contrôles de paquet. Les comparaisons avec MATLAB R2025b portent sur 267 sorties et 88 474 valeurs par configuration. Sur cinq campagnes Linux, les produits matriciels répétés accélèrent. Le petit calcul variable avec affichage et les séquences de scripts restent en recul en mode portable.

[Matrice de compatibilité](docs/compatibilite.md) · [Mesures et protocole](docs/performances.md) · [Rapport interactif hors ligne](docs/performances-0.41.0.html)

## Version 0.40.0

**Formatez un fichier `.m` entier ou seulement les lignes sélectionnées.** Sous Windows, utilisez **Maj+Alt+F**. Pour choisir le formateur ou l’activer à l’enregistrement uniquement pour MATLAB, consultez le [guide du formatage](docs/formatage.md). Essayez [formatage.m](examples/formatage.m) et comparez la sortie avant et après. Le résultat attendu reste 30.

- Les vues `scatter3`, `mesh` et `surf` évitent de dessiner les éléments entièrement hors champ lors du zoom et du déplacement.
- [Dérivées et primitives](examples/derivees.m) avec `gradient`, `polyder` et `polyint`.
- [Trigonométrie](examples/trigonometrie.mdl) avec treize fonctions réelles et [refroidissement à travers un tube](examples/conduction_tube.mdl) pour le profil thermique à conductivité constante. [Procédure et limites](docs/physique-040.md).

### Validation de la 0.40.0

Les contrôles couvrent 241 sorties et 88 277 valeurs de référence, y compris après formatage des scripts. À fort zoom dans Chromium, le dessin de la surface testée passe de 6,8 à 1,2 ms. Les résultats varient selon le cadrage. Des reculs subsistent sur de petits calculs portables et sur la rotation de l’hélice. [Résultats et protocole](docs/performances.md) · [Rapport interactif à ouvrir localement](docs/performances-0.40.0.html).

## Version 0.39.0

- Édition de scripts MATLAB et de composants Simscape, aperçu des archives de bibliothèques sans activation et tracé 3D adapté à l’écran.
- [Normalisation de mesures](examples/normalisation.m) avec `normalize` et [cache SVD](docs/svd-039.md) pour 32 matrices de taille 64 × 64.
- [Système raide](examples/raide.mdl) avec deux constantes de temps et [zéros et pôles discrets](examples/zero_pole_discret.mdl). Voir le [guide du solveur](docs/solveur-raide.md).
- [Corps chauffé et boîtier](examples/joule_boitier.mdl) avec deux masses thermiques et [bilan énergétique expérimental](docs/joule-boitier.md).

### Édition et validation

Dans un fichier `.m` en mode MATLAB, la coloration et les règles d’indentation sont actives. Pour réaligner un script existant, ouvrez la palette de commandes et choisissez **Réindenter les lignes**. Cette commande laisse les opérateurs et les espaces internes tels quels. [Détails et limites](docs/ouverture.md).

Les [comparaisons avec MATLAB R2025b](docs/performances.md) couvrent 227 sorties et 88 146 valeurs. Face à la 0.38.0, les trois cas raides en WebAssembly gagnent un facteur de 4,21 à 5,11. La rotation de surface passe de 21,9 à 19,1 ms dans la webview portable testée. Les gains sont moins réguliers pour l’hélice 3D et les petits scripts natifs. [Rapport interactif à ouvrir localement](docs/performances-0.39.0.html).

## Version 0.38.0

- **Figures** — les [trajectoires 3D](examples/spirales.m) conservent leurs coordonnées sous forme de doubles dans Rust. En édition portable, le panneau reçoit un tampon distinct du texte et du résumé des variables.
- **Analyse numérique** — [normes de capteurs](examples/normes_capteurs.m) utilise `vecnorm` pour réduire les données par axe. Le [cache SVD](docs/svd-038.md) conserve jusqu’à 32 spectres selon les dimensions et la capacité des tampons.
- **Simulation** — comparez une [boucle position-vitesse](examples/asservissement.mdl) au [bloc Zero-Pole](examples/zero_pole.mdl). Les [courbes analytiques](docs/asservissement.md) permettent de vérifier les résultats.
- **Thermique** — étudiez la température d’une [résistance en charge](examples/joule_mixte.mdl) et les flux de chaleur. Le [profil électrothermique](docs/joule-mixte.md) reste expérimental.

### Résultats de la 0.38.0

Sur cinq campagnes Linux x64 face à la 0.37, le calcul et la préparation des quatre figures 3D portables sont **1,90 à 3,96 fois plus rapides** en médiane. Le dessin dans le panneau reste le principal coût mesuré. Les cycles de cinq SVD de taille 64 × 64 gagnent un facteur de 5,95 en portable et de 3,16 en natif. La boucle de position à pas fixe gagne un facteur de 2,15 en WebAssembly direct.

Les quatre configurations du [banc MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49871723367) respectent les tolérances sur **215 sorties et 88 024 valeurs**. Le [rapport interactif](docs/performances-0.38.0.html) s’ouvre localement après téléchargement. Le [protocole](docs/performances.md) détaille les ralentissements observés et la [matrice de compatibilité](docs/compatibilite.md) indique les limites de chaque fonction.

## Version 0.37.0

- **Figures 3D** — ouvrez [les deux trajectoires](examples/spirales.m), faites pivoter les vues et inspectez les points. Les courbes denses à trait plein se dessinent par segments. Les coordonnées restent disponibles à leur résolution initiale.
- **Petits calculs** — la session garde ses écouteurs pendant la vie du worker et décode une seule fois les réponses courtes des scripts.
- **Calcul matriciel** — [spectres alternés](examples/spectres_alternes.m) illustre la réutilisation de quatre spectres au maximum et les [nouvelles formes de norm et cond](docs/svd-037.md).
- **Simulation** — le solveur RK4 réutilise ses espaces de travail. [Moteur CC en charge](docs/moteur-charge.md) montre comment appliquer un couple résistant. [Rayonnement](docs/rayonnement.md) décrit le profil thermique non linéaire expérimental.

### Résultats de la 0.37.0

Dans Chromium, l’hélice de 8 192 points passe de 250,5 à 72,1 ms jusqu’au deuxième rappel de trame. Sur cinq comparaisons Linux avec la 0.36, l’alternance de deux matrices accélère la SVD d’un facteur médian de 5,27 en portable et 2,77 en natif. Le gain disparaît avec cinq matrices. Le retour des figures 3D portables à l’hôte ralentit au 95ᵉ percentile.

Les quatre configurations testées respectent les tolérances de MATLAB R2025b sur 203 sorties et 87 846 valeurs. [Mesures et limites](docs/performances.md) · [Rapport à ouvrir localement](docs/performances-0.37.0.html) · [Compatibilité](docs/compatibilite.md)

## Version 0.36.0

- **Figures** — [Oscillation et trajectoire 3D](examples/trajectoire.m) illustre la transmission binaire des coordonnées et la réutilisation du panneau. La visionneuse garde le zoom, les sondes et la rotation.
- **Algèbre linéaire** — essayez [les normes matricielles](examples/norme_spectrale.m). La [voie native des valeurs singulières](docs/svd-036.md) traite les matrices réelles et conserve une solution de repli.
- **Modèles** — [les tables à paliers](examples/paliers.mdl) complètent les [tables d’étalonnage](docs/etalonnage.md) avec deux modes d’interpolation supplémentaires.
- **Thermique** — [le modèle de convection](examples/convection.mdl) illustre la [conversion des températures absolues et des écarts](docs/convection.md) sur un réseau expérimental.

### Résultats de la 0.36.0

Sur cinq campagnes Linux appariées face à la 0.35, le calcul et le retour au processus hôte d’une figure de 8 192 points sont entre 2,71 et 3,75 fois plus rapides selon le moteur et la dimension. Ces mesures excluent le dessin. La FFT portable de 997 points et la SVD native sur matrice renouvelée progressent. La SVD native répétée et la simulation longue portable ralentissent.

Les quatre configurations Linux valident 193 sorties et 87 762 valeurs face à MATLAB R2025b Update 7. Le banc de performances vérifie séparément 149 800 valeurs. Sur les sept scripts historiques, Rust seul obtient sept médianes inférieures à MATLAB et le mode automatique en obtient cinq, échanges avec le worker compris.

[VSIX dans GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49836307887) · [Rapport interactif à ouvrir localement](docs/performances-0.36.0.html) · [Échantillons JSON](docs/benchmark-0.36.0.json) · [Méthode](docs/performances.md) · [Compatibilité](docs/compatibilite.md)

## Version 0.35.0

- **Simulation** — le moteur envoie les traces binaires à l’oscilloscope et à l’éditeur. Pour importer les sorties dans la session, essayez [atelier.m](examples/atelier.m) avec [atelier.mdl](examples/atelier.mdl).
- **Analyse numérique** — le moteur vectorise la préparation des grilles trigonométriques en WebAssembly. [conditionnement.m](examples/conditionnement.m) illustre la [SVD et le conditionnement](docs/svd-035.md).
- **Éditeur** — deux nouvelles [tables d’interpolation](docs/etalonnage.md) portent la palette à 58 blocs. Ouvrez [etalonnage.mdl](examples/etalonnage.mdl) pour comparer les sorties.
- **Mécanique en rotation** — simulez [bilan_rotation.mdl](examples/bilan_rotation.mdl) pour examiner les composantes du [bilan d’énergie](docs/bilan-rotation.md) expérimental.

### Résultats de la 0.35.0

Dans VS Code sous Windows, le trajet aller-retour d’une courbe de 20 001 points prend environ 5 ms en binaire, contre 23 à 32 ms avec les tableaux, en médiane sur les deux profils testés. Le dessin est exclu. Sur cinq comparaisons Linux avec la 0.34, la FFT à deux fréquences variables progresse dans les cinq cas. La SVD suivie du rang est environ 1,38 fois plus rapide en natif. La SVD native isolée sur une matrice renouvelée prend environ 3,5 % de temps en plus.

Les quatre configurations de calcul respectent les tolérances sur **181 sorties et 87 660 valeurs** de référence MATLAB R2025b et Simulink. Le banc de performances contrôle séparément 149 800 valeurs. Ces essais couvrent un sous-ensemble des fonctions.

[Installer les VSIX depuis GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49825732764) · [Rapport interactif hors ligne](docs/performances-0.35.0.html) · [Données brutes](docs/benchmark-0.35.0.json) · [Méthode](docs/performances.md) · [Compatibilité](docs/compatibilite.md)

## Version 0.34.0

- **Transferts binaires** — les traces de simulation passent par des colonnes de doubles. L’API de session propose aussi la lecture et l’écriture directe de matrices réelles et complexes.
- **Analyse du signal** — exécutez [temps_frequence.m](examples/temps_frequence.m) pour suivre une fréquence croissante dans un [spectrogramme](docs/signal-034.md). Le moteur vérifie les entrées de sinus et cosinus répétés avant de réutiliser un résultat.
- **Diagrammes blocs** — ouvrez [quantification.mdl](examples/quantification.mdl) et superposez la rampe et les deux sorties dans l’oscilloscope. La [palette de 56 blocs](docs/quantification.md) comprend six ajouts.
- **Mécanique** — simulez [torsion.mdl](examples/torsion.mdl) pour suivre la vitesse d’un arbre amorti. Les [réseaux en rotation](docs/rotation.md) sont expérimentaux.

### Résultats de la 0.34.0

Sur [Linux x64 avec MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49807893262), **166 sorties sur 87 511 valeurs** respectent les tolérances dans les quatre configurations. Douze scénarios chronométrés vérifient 140 530 autres valeurs. Sur les sept scripts historiques, la médiane de Rust seul est inférieure à celle de MATLAB dans sept cas et celle du worker automatique dans cinq. Les calculs répétés peuvent utiliser le cache. Ces essais excluent le rendu dans VS Code.

Le balayage FFT portable précédemment ralenti devance la 0.32 dans les trois comparaisons directes Linux. Lorsque les deux fréquences changent, l’amélioration n’est pas systématique. Pour 20 001 points de simulation, les médianes de la 0.33 divisées par celles de la 0.34 donnent 1,68 à 1,83 avec les tableaux habituels et 1,96 à 2,24 avec les vues typées.

[Installer depuis GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/build-vsix.yml) · [Rapport HTML à ouvrir localement](docs/performances-0.34.0.html) · [Échantillons JSON](docs/benchmark-0.34.0.json) · [Méthode](docs/performances.md) · [API](docs/rust.md) · [Compatibilité](docs/compatibilite.md)

## Version 0.33.0

Ouvrez [sections_liees.m](examples/sections_liees.m) et choisissez **MATLAB: Enchaîner les sections dans la session**. Les trois sections construisent un signal, affichent 42 et tracent la courbe. Pour les sections indépendantes, la commande parallèle reste disponible.

- **Calculs en série.** L’[API de session](docs/rust.md) permet d’enchaîner jusqu’à 32 scripts dépendants en une requête binaire et d’annuler leurs affectations si une étape échoue.
- **Calculs répétés.** La session réutilise le dernier résultat de certaines opérations d’algèbre linéaire et de Fourier lorsque les entrées sont identiques. Les essais sur données changeantes figurent séparément dans le [protocole](docs/performances.md).
- **Mesures.** Ouvrez [feedback.mdl](examples/feedback.mdl), simulez le modèle et activez **Mesurer**. Les [deux curseurs](docs/scope.md) donnent les écarts de temps et de signal.
- **Images.** Cherchez un motif dans [correlation_image.m](examples/correlation_image.m). L’exemple présente les [fonctions de filtrage et de corrélation](docs/imaging.md).
- **Robotique.** La fonction `cross` calcule le produit vectoriel sur un axe de longueur trois. Voir les [cas du projet Modern Robotics](docs/recherche-0.33.md).

La compatibilité MATLAB, Simulink et Simscape reste partielle. Consultez la [matrice de compatibilité](docs/compatibilite.md) avant de travailler sur une copie de votre projet.

### Résultats de la 0.33.0

Sur [Linux x64 avec MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49782924896), **147 sorties sur 86 532 valeurs** respectent les tolérances. Les 12 scénarios chronométrés contrôlent séparément 140 530 valeurs. Sur les sept scripts historiques, Rust seul obtient une médiane inférieure à MATLAB dans 7 cas et le worker automatique dans 2 cas. Ces résultats incluent la réutilisation de calculs identiques. Ils excluent l’affichage dans VS Code.

Sur trois serveurs Linux, le passage de 16 appels séparés à une seule séquence dépendante réduit la durée médiane d’un facteur **6,47 à 7,54 en natif** et **4,35 à 6,10 en portable**. Le gain varie selon les données. La FFT portable sur signal modifié a ralenti de 3 à 10 % sur ces essais.

[Installer un VSIX depuis GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/build-vsix.yml) · [Mesures et réserves](docs/performances.md) · [Rapport interactif hors ligne](docs/performances-0.33.0.html) · [Résultats bruts](docs/benchmark-0.33.0.json)

## Version 0.32.0

- **Choix du moteur.** Dans un VSIX natif, `matlabFree.engine` vaut `auto` par défaut. Un calcul simple comme `a=42` démarre en WebAssembly. Une nouvelle session qui commence par `svd(eye(64))` privilégie le natif. La commande **MATLAB: Afficher le moteur actif** indique le choix effectué.
- **Continuité du travail.** Les commandes qui partagent les variables restent sur le même moteur. Un `clear` seul libère ce choix en supprimant les variables. Une simulation indépendante peut utiliser le natif sans modifier la session de calcul.
- **Plateformes.** Les éditions natives ciblent Windows x64, Linux x64 et ARM64, macOS Intel et Apple Silicon. Chaque paquet contient aussi le moteur WebAssembly. L’édition portable et les espaces de travail non approuvés utilisent uniquement WebAssembly.

Le choix automatique repose sur des indices dans la première commande, le type d’opération et la taille des données. Il ne garantit pas le meilleur temps. Pour comparer un même script, réglez `matlabFree.engine` sur `native` ou `wasm` puis ouvrez une nouvelle session. Sauvegardez vos variables avant de la redémarrer.

### Mesures et installation de la 0.32.0

Sur le [banc Linux avec MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49777616548), le **mode automatique** obtient une médiane inférieure à MATLAB sur **1 script sur 7**. Le natif forcé obtient le même score. Le moteur Rust seul devance MATLAB sur 6 scripts sur 7. La simulation est mesurée séparément. Ces résultats portent sur les scripts et le matériel testés.

Les **133 sorties de référence** respectent les tolérances sur **86 237 valeurs**. Le contrôle porte sur le moteur en ligne de commande, l’édition portable, le mode natif et le mode automatique sous Linux x64 et Windows x64. Les huit scénarios chronométrés vérifient séparément 112 834 valeurs.

Sur Windows x64, le mode automatique choisit le moteur le plus rapide en mode fixe pour **les huit scénarios mesurés**. Ce banc a servi au réglage, ce qui limite la portée du résultat. Le produit 256 × 256 prend 4,196 ms en mode automatique contre 4,865 ms en portable. La FFT utilise WebAssembly et prend 0,670 ms en mode automatique contre 0,837 ms en natif forcé. Les médianes incluent les échanges avec le moteur, hors affichage.

[Installer depuis les artefacts GitHub](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49777616711) · [Résultats et protocole](docs/performances.md) · [Rapport HTML à ouvrir localement](docs/performances-0.32.0.html) · [Mesures JSON](docs/benchmark-0.32.0.json)

## Version 0.31.0

- **Calcul matriciel.** Les produits réels compatibles utilisent des blocs SIMD de 4 × 4 en WebAssembly. Les puissances entières peuvent conserver leurs matrices intermédiaires au format réel.
- **Sous-systèmes imbriqués.** Dans `examples/cascade_active.mdl`, un parent activable contient un retard déclenché sur front montant. Simulez 12 s par pas de 1 s. Le front de la quatrième seconde est ignoré pendant la pause.
- **Électromécanique.** La bibliothèque propose une machine synchrone triphasée à aimants permanents et deux convertisseurs PWM idéaux. Ouvrez `examples/triphase.mdl` sur 0,5 s ou `examples/decoupage.mdl` sur 0,02 s avec un pas de 0,0005 s.
- **Traitement d’image.** Exécutez `examples/segmentation.m` pour afficher quatre vues dans VS Code. L’exemple normalise les intensités, lisse le bruit, calcule un masque par seuillage automatique et réduit l’image.

La machine et les deux convertisseurs sont des blocs locaux à signaux scalaires. Les fonctions d’image traitent des tableaux en mémoire. La compatibilité avec les bibliothèques MATLAB, Simulink et Simscape reste partielle.

### Mesures de la 0.31.0

Sous Windows, les quatre appels à l’API de la 0.31 prennent les durées médianes suivantes en millisecondes, démarrage inclus. Les scripts sont identiques dans les deux cas.

| Édition Windows | Quatre démarrages | Une session | Facteur |
|---|---:|---:|---:|
| Native | 628,476 | 158,272 | 3,97 × |
| Portable | 276,786 | 68,601 | 4,03 × |

Sous Windows, le rapport entre les temps médians de la 0.30 et de la 0.31 donne les facteurs suivants. Une valeur supérieure à 1 indique un calcul plus rapide sur cette campagne.

| VSIX Windows | Produit 128 × 128 | Produit 256 × 256 | Puissance 32 |
|---|---:|---:|---:|
| Portable | 1,30 × | 1,43 × | 1,52 × |
| Natif | 1,00 × | 0,97 × | 1,43 × |

Chaque comparaison alterne cinq séries de 31 appels par version après échauffement. Le poste n’était pas réservé au benchmark. La vérification d’installation de VS Code se poursuivait en arrière-plan. En natif, le produit 256 × 256 prend 4,752 ms contre 4,626 ms. La SVD portable sur entrée modifiée passe de 0,373 à 0,461 ms lors d’une première campagne, puis de 0,499 à 0,503 ms lors de la seconde. La première baisse de performances ne se répète donc pas avec la même amplitude.

Sur ce serveur Linux, Rust seul obtient une médiane inférieure à MATLAB sur les sept scripts. Avec les échanges du VSIX natif, les deux produits matriciels, le filtrage et la réponse à un échelon restent plus rapides (4 sur 7). MATLAB devance le VSIX natif sur la puissance, la FFT et la SVD. La SVD répétée peut réutiliser les valeurs singulières. Le serveur de la 0.31 utilise un AMD EPYC, celui de la 0.30 utilisait un Intel Xeon. Les durées Linux ne permettent donc pas d’isoler l’effet de la mise à jour entre les deux campagnes. Ce classement ne démontre aucune supériorité générale.

Sur les références MATLAB R2025b, Simulink et Simscape, 133 sorties totalisant 86 237 valeurs respectent les tolérances. Les huit scénarios de performance contrôlent séparément 112 834 valeurs. Les contrôles locaux couvrent également 40 opérations d’image comparées à SciPy et NumPy, six sorties du moteur sur 1 001 instants face à un modèle indépendant, le découpage PWM et les séquences d’activation imbriquées. Ces essais ne couvrent qu’une partie des modèles et des toolboxes.

[Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49768220365) · [Mesures et régressions](docs/performances.md) · [Rapport hors ligne](docs/performances-0.31.0.html) · [Données](docs/benchmark-0.31.0.json)

## Version 0.30.0

- **Filtrage.** Essayez `examples/filtrage_zero_phase.m` pour comparer le signal brut et le résultat de `fir1` puis `filtfilt`. La FFT portable utilise SIMD128 pour reconstituer le spectre des signaux réels.
- **Sous-systèmes.** Ouvrez `examples/activation.mdl` et simulez 8 secondes avec un pas de 1 seconde. Le retard avance seulement quand la commande est positive. Le moteur accepte aussi le déclenchement discret sur front montant, descendant ou les deux.
- **Éditeur de diagrammes.** Dans la catégorie *Électromécanique*, reliez une constante à un pont en H moyenné, puis à un moteur CC et à un oscilloscope. `examples/moteur.mdl` fournit ce montage avec une alimentation de 24 V. Choisissez `speed` pour la vitesse en rad/s ou `current` pour le courant en A. Un abaisseur moyenné est également disponible.

Les commandes sont échantillonnées sur la grille de simulation. Le moteur et les convertisseurs sont des blocs locaux à signaux scalaires. La commutation détaillée et l’import général des réseaux Simscape restent à développer.

### Mesures de la 0.30.0

Sous Windows, les quatre appels à l’API de la 0.30 prennent les durées médianes suivantes en millisecondes, démarrage inclus. Les scripts sont identiques dans les deux cas.

| Édition Windows | Quatre démarrages | Une session | Facteur |
|---|---:|---:|---:|
| Native | 381,070 | 102,334 | 3,72 × |
| Portable | 194,821 | 50,135 | 3,89 × |

Sur la FFT de 8 192 points avec un échantillon modifié à chaque appel, le VSIX portable passe de 0,273 à 0,204 ms (1,34 ×) puis de 0,226 à 0,172 ms (1,32 ×) sous Windows. Chaque campagne comporte cinq séries de 31 appels par version. Pour 64 FFT de 1 000 points, les facteurs atteignent 2,77 × et 2,88 ×. Le gain est plus faible en natif sur le signal modifié (1,07 × puis 1,05 ×).

Sur le serveur Linux, Rust seul obtient une médiane inférieure à MATLAB sur 2 des sept scripts. Le VSIX natif, échanges compris, devance MATLAB sur la réponse à un échelon (0,310 ms contre 1,477 ms). MATLAB est plus rapide sur les six autres scripts, dont la FFT (0,168 ms contre 0,307 ms pour le VSIX natif). La SVD répétée peut réutiliser les valeurs singulières. Les conditions du serveur diffèrent d’une exécution à l’autre. Ce classement ne démontre aucune supériorité générale.

Sur les références MATLAB R2025b, Simulink et Simscape, 122 sorties totalisant 84 032 valeurs respectent les tolérances. Les huit scénarios de performance contrôlent séparément 112 834 valeurs. Les contrôles locaux couvrent également quatre filtres FIR et deux cas de filtrage aller-retour comparés à SciPy, la réponse analytique du moteur et les séquences d’activation et de déclenchement. Ces essais ne couvrent qu’une partie des modèles et des toolboxes.

[Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49758531090) · [Mesures et régressions](docs/performances.md) · [Rapport hors ligne](docs/performances-0.30.0.html) · [Données](docs/benchmark-0.30.0.json)

## Version 0.29.0

Ajustez une courbe à des mesures avec `lsqnonlin`. Dans cet exemple, le moteur estime une amplitude et un taux de décroissance à partir de neuf observations.

```matlab
t = (0:0.25:2)';
y = 3*exp(-0.7*t);
[p,cout,residu,etat] = lsqnonlin(@(u) u(1)*exp(-u(2)*t)-y,[1;1],[0;0],[5;3]);
disp(p)
disp(etat)
```

- Le résultat attendu est `[3;0.7]`. Le solveur traite des vecteurs réels de 1 à 32 inconnues et jusqu’à 4 096 résidus, avec ou sans bornes.
- Les signaux `Goto` et `From` traversent les sous-systèmes virtuels par étiquette globale ou par zone déclarée avec `GotoTagVisibility`. Les modèles référencés et les sous-systèmes atomiques conservent leurs propres étiquettes.
- Le profil MOSFET accepte une capacité drain-source, une tension initiale et une diode interne à seuil. Les effets thermiques et le modèle complet du semi-conducteur restent hors périmètre.
- Les extensions VS Code peuvent garder un espace de travail Rust avec `api.createSession()`. Les appels existants à `api.evaluate` restent indépendants.
- La FFT réelle regroupe les échantillons par paires et reconstitue les fréquences conjuguées à partir du demi-spectre. Les colonnes contiguës partagent le même plan de calcul.

Essayez [l’ajustement exponentiel](examples/ajustement.m), [le routage entre sous-systèmes](examples/routage.mdl) et [le MOSFET avec charge capacitive](examples/mosfet_rc.mdl). Consultez les [signatures et limites](docs/rust.md) avant de transposer un modèle.

### Mesures de la 0.29.0

Sous Windows, les quatre appels à l’API de la 0.29 prennent les durées médianes suivantes en millisecondes, démarrage inclus. Les scripts sont identiques dans les deux cas.

| Édition Windows | Quatre démarrages | Une session | Facteur |
|---|---:|---:|---:|
| Native | 731,600 | 166,475 | 4,39 × |
| Portable | 807,801 | 193,774 | 4,17 × |

Sur un signal modifié, la FFT portable passe de 0,363 à 0,365 ms sur la première campagne et de 0,445 à 0,609 ms sur la seconde. Les écarts de temps changent de sens entre les mesures directes WebAssembly. Aucun gain stable n’est établi sur ce scénario.

Sur le serveur Linux, Rust seul obtient une médiane inférieure à MATLAB sur 6 des sept scripts. Avec les échanges du VSIX natif, 3 scripts sur 7 restent plus rapides, à savoir le produit 256 × 256, le filtrage et la réponse à un échelon. La SVD répétée bénéficie de la réutilisation des valeurs singulières. Les conditions du serveur diffèrent d’une exécution à l’autre. Ce classement ne prouve ni une accélération générale ni une progression par rapport au classement de la 0.28.

Sur les références MATLAB R2025b, Simulink et Simscape, 120 sorties totalisant 82 944 valeurs respectent les tolérances. Les huit scénarios de performance contrôlent séparément 112 834 valeurs. Les tests complémentaires portent sur [12 ajustements comparés à SciPy](docs/check-fit.py), une charge RC, la diode interne et le routage des signaux. Ces derniers cas ne constituent pas une validation complète des modèles Simscape et Simulink.

[Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49599752205) · [Mesures et régressions](docs/performances.md) · [Rapport hors ligne](docs/performances-0.29.0.html) · [Données](docs/benchmark-0.29.0.json)

## Version 0.28.0

Résolvez un système non linéaire et concevez un filtre numérique à deux fréquences de coupure directement dans un fichier `.m`.

```matlab
[x,residu,etat,info] = fsolve(@(u) [u(1)^2+u(2)-5;u(1)+u(2)^2-3],[1;1]);
disp(x)
disp(etat)
[b,a] = butter(3,[0.2 0.6],'stop');
plot(filter(b,a,[1 zeros(1,63)]))
```

- La solution proche du point initial est `[2;1]`. Vérifiez le résidu et `etat` avant de l’utiliser. Cette version de `fsolve` traite les systèmes réels carrés de 1 à 32 inconnues avec un Newton amorti.
- `butter` accepte deux fréquences normalisées croissantes entre 0 et 1. Choisissez `'bandpass'` par défaut ou `'stop'` pour rejeter cette bande. Un ordre de prototype de 1 à 6 donne un filtre d’ordre 2 à 12.
- Les circuits électriques peuvent commander un MOSFET idéal N ou P par une tension de grille. Le profil local utilise deux états résistifs et ne modélise ni la diode interne ni les pertes de commutation.
- Pour les extensions VS Code, `evaluateBatch` exécute jusqu’à 32 scripts indépendants en une requête. `simulateProject` regroupe la lecture du modèle, l’exécution du script, les paramètres, la simulation et l’import des traces.
- La FFT réelle réduit les copies de données. `svd(A)` peut réutiliser les valeurs singulières du dernier tableau dense si tous les coefficients et les dimensions sont identiques.

Essayez [le solveur et les filtres](examples/non_lineaire.m) ou ouvrez le [circuit à grille sinusoïdale](examples/mosfet.mdl). Les [limites du moteur](docs/rust.md) précisent les hypothèses du modèle.

### Mesures de la 0.28.0

Sous Windows, chaque ligne compare la médiane de la 0.27 puis celle de la 0.28, en millisecondes après démarrage du moteur.

| Scénario | 0.27 → 0.28 | Facteur |
|---|---:|---:|
| 16 scripts indépendants, natif | 11,287 → 0,473 | 23,87 × |
| Simulation avec import des traces, natif | 4,600 → 1,202 | 3,83 × |
| FFT isolée, natif | 0,366 → 0,472 | 0,78 × |
| FFT avec signal modifié, natif | 0,713 → 0,676 | 1,05 × |
| SVD portable, matrice identique | 0,541 → 0,363 | 1,49 × |
| SVD portable, matrice modifiée | 0,579 → 0,617 | 0,94 × |

La FFT isolée donne des résultats variables lors d’une deuxième campagne. La FFT portable avec modification du signal ralentit sur les deux campagnes. La SVD accélère surtout lorsque les coefficients sont identiques.

Sur le serveur Linux, Rust seul devance MATLAB sur quatre des sept scripts en temps médian. En incluant les échanges du VSIX natif, seule la réponse à un échelon reste plus rapide que dans MATLAB. Ces mesures ne permettent pas de conclure à une supériorité générale.

Sur les références MATLAB R2025b, Simulink et Simscape, 117 sorties totalisant 82 938 valeurs respectent les tolérances. Les huit scénarios de performance contrôlent séparément 112 834 valeurs. Le MOSFET est vérifié sur un circuit analytique local. Un [test complémentaire](docs/check-nonlinear.py) contrôle le solveur sur 12 systèmes réels jusqu’à 32 inconnues.

[Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49589843247) · [Mesures et régressions](docs/performances.md) · [Rapport hors ligne](docs/performances-0.28.0.html) · [Données](docs/benchmark-0.28.0.json)

## Version 0.27.0

Résolvez un système creux sans créer de matrice dense. Le solveur direct accepte des coefficients réels ou complexes, un ou plusieurs seconds membres denses et un pivotage partiel. Pour une matrice hermitienne définie positive, `pcg` fournit aussi le résidu et le nombre d’itérations.

```matlab
A = sparse([4 -1 0; -1 4 -1; 0 -1 3]);
b = [1; 2; 3];
x = A\b
[y,flag,relres,iter,resvec] = pcg(A,b,1e-10,15)
```

- Utilisez `A\B`, `B/A`, `mldivide` ou `mrdivide` pour un système carré inversible. Le préconditionneur optionnel de `pcg` doit être diagonal et positif. Les systèmes rectangulaires creux et les affectations indexées restent hors du périmètre.
- Concevez un filtre numérique Butterworth passe-bas ou passe-haut avec `[b,a] = butter(4,0.3,'low')`. Appliquez-le avec `filter` ou vérifiez sa réponse avec `freqz`. Les ordres 1 à 12 sont acceptés avec une fréquence de coupure normalisée entre 0 et 1, bornes exclues.
- La diode de la bibliothèque Foundation de Simscape utilise deux régimes linéaires. Les paramètres `Vf`, `Ron` et `Goff` définissent le seuil, la résistance en conduction et la fuite en blocage. Cette prise en charge concerne les réseaux électriques compatibles, sans effets thermiques ni capacité de jonction.
- Le moteur natif traite les FFT par colonnes en lot. Sous Windows, les produits réels de taille intermédiaire peuvent à nouveau utiliser plusieurs threads. L’édition portable conserve les FFT réelles compactées.

### Mesures de la 0.27.0

Essayez [solveurs.m](examples/solveurs.m) et [butterworth.m](examples/butterworth.m) dans VS Code ou ouvrez le [circuit à diode](examples/diode.mdl). Le [banc MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49580833005) vérifie **111 sorties et 82 880 valeurs** pour la CLI et chacune des deux éditions. Il couvre onze modèles Simulink et Simscape. L’écart maximal de tension sur le modèle de diode Foundation est de 1,45 × 10⁻¹⁵ V au plus. Les huit scénarios chronométrés vérifient séparément 112 834 valeurs.

Sur le même serveur Linux, Rust seul obtient un temps médian inférieur à celui de MATLAB pour **6 scripts sur 7**. Avec le coût des échanges du worker, le VSIX natif obtient ce résultat pour **1 seul script sur 7**, la réponse à un échelon. La simulation est mesurée séparément. Ces résultats ne démontrent aucune supériorité générale.

Sous Windows, entre les versions 0.26 et 0.27, le produit 256 × 256 passe de 5,107 à 5,057 ms en natif et les 64 FFT de 1 000 points passent de 0,810 à 0,738 ms. L’écart sur le produit est trop faible pour conclure à un gain durable. Sur cette série, la FFT native isolée recule de 0,305 à 0,407 ms et la SVD portable de 1,545 à 2,186 ms. Consultez les [gains et régressions par scénario](docs/performances.md), le [rapport interactif hors ligne](docs/performances-0.27.0.html) et les [mesures](docs/benchmark-0.27.0.json).

## Version 0.26.0

Construisez une matrice creuse avec `sparse` ou `speye`. Les doublons numériques s’additionnent. Les coefficients nuls ne prennent aucune place dans la liste des valeurs. Le moteur conserve cette représentation pour les produits entre matrices creuses et les échanges MAT niveau 5.

```matlab
S = sparse([3 2 1 2 3],[2 1 1 1 2],[1+2i 7 4 -7 2],3,3);
K = S'*S + speye(3);
y = K*[1;2;3]
[i,j,v] = find(K);
disp(full(K))
```

- Utilisez `issparse`, `nnz`, `find`, l’indexation en lecture, les transposées et les produits mixtes. `full` reste limité à un million d’éléments. La division matricielle creuse arrive en 0.27.0.
- Dans l’oscilloscope, choisissez **Raide · implicite** pour intégrer un réseau RLC linéaire compatible avec TR-BDF2. Le pas fixe conserve Euler implicite. Les autres domaines physiques gardent leurs propres méthodes.
- Les FFT réelles traitent davantage de longueurs paires et de colonnes. `pwelch` et `periodogram` réutilisent les plans et calculent directement les fréquences utiles.
- Le premier envoi d’un script au moteur évite l’encodage JSON. Si une fonction manque, VS Code résout ses fichiers à la demande.

### Mesures de la 0.26.0

Essayez [creuses.m](examples/creuses.m) pour assembler une matrice complexe et en extraire les coefficients. Le [banc MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49572494130) vérifie **97 sorties et 82 784 valeurs** par moteur, dont huit sorties sur les matrices creuses et les traces de dix modèles Simulink et Simscape. Les scénarios chronométrés vérifient séparément 112 834 valeurs.

Sur le serveur Linux, Rust seul obtient un temps médian inférieur à celui de MATLAB pour **5 scripts sur 7**. Avec les échanges du worker, le VSIX natif obtient ce résultat pour **3 sur 7** avec le produit 256 × 256, le filtrage et la réponse à un échelon. La simulation est mesurée séparément. Ces résultats ne démontrent aucune supériorité générale.

Sous Windows, entre les versions 0.25 et 0.26, le temps médian natif du calcul de Welch passe de 0,828 à 0,776 ms. Celui du script FFT complet passe de 1,058 à 1,015 ms. En portable, Welch est 2,02× plus rapide. Deux reculs en natif concernent le produit 256 × 256, de 4,283 à 4,729 ms, et les FFT par colonnes, de 0,645 à 0,722 ms. Consultez les [gains et régressions par scénario](docs/performances.md), le [rapport interactif hors ligne](docs/performances-0.26.0.html) et les [mesures](docs/benchmark-0.26.0.json).

## Version 0.25.0

- `movmin` et `movmax` calculent les extrema glissants des vecteurs et matrices réels. Les fenêtres centrées ou asymétriques acceptent les axes 1 et 2, `omitnan` et `includenan`, ainsi que les bords `shrink` et `discard`.
- Le bloc **Zone morte** applique deux seuils fixes à une entrée scalaire. Cherchez « zone morte » dans la bibliothèque. Le bloc dynamique reste disponible pour des seuils pilotés par deux signaux.
- Le moteur calcule les puissances matricielles entières par élévation au carré. La version native peut employer AVX pour la FFT et répartir les grands produits réels sur quatre threads au maximum.
- Les deux éditions transfèrent les exports binaires au lieu de les recopier entre le worker et l’extension.

```matlab
x = [4 1 3 8 2 5];
bas = movmin(x,[2 0])
haut = movmax(x,3,'Endpoints','discard')
A = [1 1; 0 1];
B = A^32
```

### Mesures de la 0.25.0

Ouvrez le [diagramme de zone morte](examples/zone-morte.mdl) pour simuler une rampe traversant deux seuils asymétriques et comparer sa trace aux données du banc.

Sur le [banc MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49563225473), le moteur en ligne de commande et les deux VSIX valident chacun **89 sorties et 82 747 valeurs**, dont les traces de dix modèles Simulink et Simscape. Les huit scénarios chronométrés vérifient séparément 112 834 valeurs.

Sur le même serveur Linux, avec les échanges du worker, le VSIX natif obtient une médiane inférieure à celle de MATLAB pour **un script sur sept**, la réponse à un échelon (0,254 ms contre 1,515 ms). La simulation est mesurée séparément. Le banc inclut désormais un produit de matrices 256 × 256 et une puissance matricielle d’ordre 32. Le périmètre et le matériel influencent fortement les résultats.

Sous Windows, le calcul de la puissance 32 d’une matrice 64 × 64 passe de 2,063 à 1,286 ms en natif et de 3,441 à 0,864 ms en portable. L’export MAT de 131 072 doubles est 1,26 fois plus rapide en natif et 1,93 fois plus rapide en portable. La FFT native recule de 0,766 à 0,814 ms dans cette série. Les gains et ralentissements figurent dans les [mesures par scénario](docs/performances.md), le [rapport interactif hors ligne](docs/performances-0.25.0.html) et les [données du banc](docs/benchmark-0.25.0.json).

## Version 0.24.0

### Choisir le moteur dans VS Code

| Édition | Quand la choisir |
|---|---|
| `win32-x64` | Windows x64 |
| `linux-x64` ou `linux-arm64` | Linux avec glibc, selon l’architecture de l’hôte d’extension |
| `darwin-x64` ou `darwin-arm64` | macOS Intel ou Apple Silicon |
| Portable | Sur les autres plateformes ou pour utiliser uniquement WebAssembly. |

Installez une seule édition. Ouvrez un fichier `.m`, exécutez une section puis lancez **MATLAB: Afficher le moteur actif** dans la palette de commandes. Le réglage `matlabFree.engine` vaut `auto` par défaut. Pour imposer WebAssembly aux nouvelles sessions, choisissez `wasm`. Enregistrez vos variables avant de redémarrer la session, car un redémarrage volontaire les efface.

Le moteur natif partage les 26 opérations du moteur WebAssembly, y compris les imports MAT et les simulations de diagrammes. Si le binaire manque ou ne démarre pas, WebAssembly prend le relais. En cas d’interruption du processus natif, le worker tente de reconstituer la session en mémoire à partir des entrées validées, fichiers résolus compris. Il passe aussi à WebAssembly avant de dépasser 1 024 requêtes mémorisées ou 32 Mio. Le journal disparaît à la fermeture. Un calcul qui dépasse le délai global de 10 secondes peut réinitialiser la session. Pensez à sauvegarder les résultats importants au format MAT.

### Mesures de la 0.24.0

Sur le [banc Linux avec MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49556484698), les deux VSIX valident les **76 sorties de référence** sur 29 140 valeurs. Avec les échanges du worker, le VSIX natif obtient un temps médian inférieur à celui de MATLAB sur **deux des cinq scripts**. Le filtrage passe de 0,619 à 0,526 ms et la réponse à un échelon de 2,122 à 0,414 ms. MATLAB conserve l’avantage sur le produit matriciel, la FFT et la SVD. La simulation est mesurée séparément. Ces résultats portent sur les scénarios testés.

Sur le poste Windows x64, le natif réduit la médiane de la SVD de 0,461 à 0,417 ms et celle de la simulation de 0,369 à 0,285 ms. Le portable démarre plus vite et reste devant sur les scripts de produit matriciel, FFT, filtrage et réponse à un échelon. Pour ces tâches, le réglage `wasm` permet de garder le même VSIX natif et d’utiliser le moteur portable à la prochaine session.

Consultez les [mesures et limites](docs/performances.md), le [rapport interactif à télécharger](docs/performances-0.24.0.html) ou les [données du banc](docs/benchmark-0.24.0.json).

## Version 0.23.0

### Fenêtres glissantes et filtrage

```matlab
t = 0:4095;
x = cos(0.01*t) + 0.2*sin(0.1*t);
moyenne = movmean(x,16);
energie = movsum(x.^2,[31 0]);
variation = diff(moyenne,2,2);
[y,etat] = filter([0.1 0.2 0.1],[1 -0.5 0.25],x);
plot(t,y)
```

`movmean` et `movsum` traitent des vecteurs et matrices réels ou complexes sur les axes 1 et 2. La fenêtre peut être centrée ou définie par `[avant après]`. Par défaut, elle se réduit aux bords. Les options `'Endpoints','discard'` et `'omitnan'` permettent de supprimer les bords incomplets et d’ignorer les valeurs manquantes. `diff(X,n,dim)` accepte les ordres supérieurs sur ces deux axes.

Sur les longues grilles régulières, `sin` et `cos` réutilisent les angles par groupes de 32 points. Le filtre réel du second ordre traite les colonnes contiguës avec deux variables d’état. Les autres filtres conservent le calcul général.

Essayer le [script de filtrage](examples/fenetres.m) ou ouvrir le [diagramme d’impulsions et son intégrateur](examples/impulsions.mdl). Sur deux secondes, l’intégrale atteint 1,5 pour cinq impulsions de 0,1 seconde et d’amplitude 3.

### Impulsions et circuits commandés

Dans **Sources**, ajoutez **Impulsions périodiques**. En mode `Time based`, la période et le délai sont en secondes et la largeur en pourcentage. En mode `Sample based`, ces trois paramètres sont des nombres d’échantillons. Le simulateur découpe les pas d’intégration aux fronts du signal.

Les réseaux électriques linéaires pris en charge acceptent plusieurs sources commandées en tension ou en courant. Chaque commande scalaire passe par son propre convertisseur Simulink-PS. Elle peut provenir d’une rampe, d’une sinusoïde temporelle, d’un générateur d’impulsions, d’un échelon, d’une constante ou d’une entrée. Le moteur Rust accepte aussi les amplitudes en microvolts et microampères. Pour échanger une source de tension alternative avec Simscape R2025b, préférez `V` ou `kV`, car cette version refuse `uV` sur ce bloc.

Les scripts, fichiers FIG, blocs et composants physiques restent partiellement compatibles. Les MEX binaires, le P-code et les bibliothèques propriétaires arbitraires ne sont pas exécutables par le seul moteur Rust.

### Résultats de la 0.23.0

Sur Windows, le moteur WebAssembly seul exécute le script de filtrage **2,05 fois plus vite** et le script FFT **1,40 fois plus vite** que la 0.22.0. Pour une opération scalaire avec 262 144 valeurs en mémoire, la durée médiane passe de 9,85 à 4,92 µs. Ces mesures excluent les échanges avec le Worker. Avec les échanges du Worker, le filtrage passe de 2,620 à 1,763 ms, tandis que le script FFT ralentit de 1,351 à 1,620 ms. Ces mesures sur 310 passages par version sont sensibles à la charge du poste.

Le [banc de référence MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49549406966) vérifie **76 sorties sur 76 et 29 140 valeurs** dans le moteur natif et le VSIX. Les nouveaux cas couvrent les fenêtres glissantes, les différences successives, les états d’un filtre, un train d’impulsions et un circuit alimenté en kilovolts avec sortie en millivolts. Les six scénarios chronométrés contrôlent séparément 43 202 valeurs.

| Script complet sur le même serveur Linux | MATLAB | Rust natif | VSIX |
|---|---:|---:|---:|
| Produit de matrices 128 × 128 | 0,689 ms | 0,511 ms | 1,275 ms |
| FFT de 8 192 points | 0,299 ms | 0,186 ms | 0,591 ms |
| Filtre sur 16 384 points | 0,621 ms | 0,336 ms | 0,630 ms |
| Valeurs singulières 40 × 40 | 0,170 ms | 0,135 ms | 0,479 ms |
| Réponse à un échelon de 2 001 points | 2,052 ms | 0,230 ms | 0,444 ms |

Les temps sont des médianes de 31 exécutions après cinq passages de chauffe. Dans cette campagne, le moteur Rust natif obtient une médiane inférieure à celle de MATLAB sur les cinq scripts. Le VSIX est 4,62 fois plus rapide sur la réponse à un échelon et reste derrière MATLAB sur les quatre autres scripts. Le filtrage est proche, à 0,630 ms contre 0,621 ms. Ces résultats ne s’étendent pas à l’ensemble de MATLAB. Le [rapport détaillé](docs/performances.md) donne les résultats par version, les ralentissements et les limites de la comparaison. Pour explorer les mesures hors ligne, téléchargez le [rapport interactif](docs/performances-0.23.0.html) et ouvrez-le dans un navigateur.

## Version 0.22.0

### Analyse de signaux et d’images

Le moteur accélère la FFT directe des vecteurs réels finis de 256 à 65 536 points dont la longueur est une puissance de deux. Les autres tailles et les entrées complexes conservent le chemin général. Pour obtenir uniquement les valeurs singulières avec `svd(A)`, les matrices réelles sont traitées en arithmétique réelle. Le calcul des petits produits 2 × 2 et la lecture des matrices littérales ont également été revus.

```matlab
t = 0:8191;
x = cos(2*pi*37*t/8192) + 0.4*sin(2*pi*133*t/8192);
enveloppe = abs(hilbert(x));
signal = ifft(fft(x),'symmetric');
image = reshape(1:20,4,5);
contours = conv2(image,[1 0 -1; 2 0 -2; 1 0 -1],'same');
disp(contours)
```

- `hilbert(x,n)` traite un vecteur réel ou les colonnes d’une matrice réelle. La longueur facultative `n` permet de tronquer le signal ou de le compléter avec des zéros.
- `ifft(...,'symmetric')` reconstruit les fréquences négatives par symétrie conjuguée et renvoie des valeurs réelles. Réservez cette option aux signaux réels.
- `conv2` accepte un noyau 2D ou deux vecteurs séparables, des coefficients complexes et les formes `full`, `same` et `valid`. La convolution directe est limitée à 50 millions de produits potentiels.

### Diagrammes et circuits

Dans l’éditeur, recherchez **Rampe** parmi les sources. Réglez la pente, l’instant de départ et la valeur initiale. Le simulateur découpe le pas d’intégration au départ de la rampe, y compris entre deux échantillons.

Les convertisseurs Simulink-PS et PS-Simulink des circuits électriques pris en charge acceptent les volts et les ampères avec les préfixes nano, micro, milli et kilo. Le calcul interne reste en unités SI. Une incompatibilité entre tension et courant provoque une erreur.

La couverture reste partielle pour les scripts, les bibliothèques de blocs, les réseaux physiques et les formats propriétaires. Ces ajouts ne permettent pas d’exécuter arbitrairement un MEX, du P-code ou une application App Designer.

### Résultats de la 0.22.0

Sur Windows, par rapport à la 0.21.0, le script complet de FFT passe de **1,603 à 1,215 ms** en médiane et un lot de 256 produits 2 × 2 de **0,705 à 0,487 ms**. Pour un seul produit 2 × 2, le temps passe de 0,221 à 0,201 ms. Les échanges avec le Worker et la charge du poste pèsent sur ces petites durées.

Le [banc de référence MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49531278814) vérifie **65 sorties sur 65 et 20 648 valeurs** dans le moteur natif et le VSIX. Il couvre notamment la FFT, la SVD, les produits complexes, une rampe intégrée sous Simulink et une tension mesurée en millivolts sous Simscape. Les six scénarios chronométrés contrôlent séparément 43 202 valeurs.

| Script complet sur le même serveur Linux | MATLAB | Rust natif | VSIX |
|---|---:|---:|---:|
| Produit de matrices 128 × 128 | 0,344 ms | 0,459 ms | 1,093 ms |
| FFT de 8 192 points | 0,182 ms | 0,219 ms | 0,639 ms |
| Filtre sur 16 384 points | 0,370 ms | 0,531 ms | 0,767 ms |
| Valeurs singulières 40 × 40 | 0,110 ms | 0,105 ms | 0,460 ms |
| Réponse à un échelon de 2 001 points | 1,543 ms | 0,164 ms | 0,297 ms |

Les temps sont des médianes de 31 exécutions après cinq passages de chauffe. Sur ces mesures, le VSIX exécute la réponse à un échelon environ 5,2 fois plus vite que MATLAB. Le moteur Rust natif a aussi une médiane légèrement inférieure sur la SVD. MATLAB garde l’avantage sur le produit matriciel, la FFT et le filtre, ainsi que sur la SVD face au VSIX. Ces résultats ne démontrent pas une supériorité générale. Le [rapport détaillé](docs/performances.md) donne les résultats par version, les ralentissements et les limites de la comparaison. Pour explorer les mesures hors ligne, téléchargez le [rapport interactif](docs/performances-0.22.0.html) et ouvrez-le dans un navigateur.

## Version 0.21.0

### Calcul spectral et exécution parallèle

Les affectations comme `b = a` partagent désormais les données du tableau jusqu’à la première modification. Une erreur laisse les valeurs de la session intactes.

Le moteur WebAssembly utilise les instructions SIMD pour la FFT. Il conserve jusqu’à quatre plans de transformation par thread pour les longueurs jusqu’à 32 768. Les vecteurs lignes et les colonnes contiguës sont transformés en place. Le moteur natif peut répartir de grands lots de colonnes indépendantes sur quatre threads au maximum.

Dans un fichier MATLAB actif, lancez **MATLAB: Exécuter les sections indépendantes en parallèle** pour traiter 2 à 32 sections délimitées par `%%`. Chaque section dispose de sa propre session, avec quatre calculs simultanés au maximum. La sortie textuelle et les erreurs apparaissent dans l’ordre du fichier. Incluez les entrées dans chaque section. Les variables de la session interactive, les fichiers de fonctions voisins et les figures ne sont pas partagés. Pour les sections dépendantes ou graphiques, utilisez l’exécution habituelle.

```matlab
%% Transformée en trois dimensions
cube = reshape(1:24,2,3,4);
spectre = fftn(cube);
disp(size(ifftn(spectre)))

%% Transformée par page avec ajustement de taille
cube = reshape(1:24,2,3,4);
disp(size(fft2(cube,3,4)))
```

`fft`, `ifft`, `fftshift` et `ifftshift` acceptent les axes d’un tableau numérique. `fftn` et `ifftn` acceptent un vecteur de longueurs. Les limites restent de 16 dimensions et un million d’éléments par tableau.

### Diagrammes et réseaux électriques

Dans la catégorie **Calcul**, les blocs **Saturation dynamique** et **Zone morte dynamique** reçoivent la borne haute, le signal et la borne basse sur leurs trois entrées. Le solveur électrique prend en charge les sources sinusoïdales de tension ou de courant dans les circuits linéaires compatibles, avec amplitude crête, fréquence et déphasage.

### Résultats de la 0.21.0

Sur Windows, l’affectation `b = a` d’un tableau de 131 072 valeurs passe de **1,758 à 0,276 ms** en médiane par rapport à la 0.20.1. Une instruction scalaire avec 262 144 valeurs en mémoire passe de 1,365 à 0,286 ms. Ces mesures portent sur 155 exécutions par version et par scénario. Le script FFT complet ralentit légèrement, de 1,441 à 1,483 ms. Le produit 2 × 2 passe de 0,202 à 0,233 ms.

Le [banc MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49523287194) vérifie **46 sorties sur 46 et 3 422 valeurs** dans le moteur natif et le VSIX. Les références incluent les tableaux 3D, une saturation dynamique Simulink sur 201 instants et un diviseur de tension en alternatif Simscape. Les six scénarios de performance contrôlent séparément 43 202 valeurs.

| Script complet sur le même serveur Linux | MATLAB | Rust natif | VSIX |
|---|---:|---:|---:|
| Produit de matrices 128 × 128 | 0,344 ms | 0,449 ms | 1,102 ms |
| FFT de 8 192 points | 0,182 ms | 0,245 ms | 0,971 ms |
| Filtre sur 16 384 points | 0,373 ms | 0,576 ms | 0,922 ms |
| Valeurs singulières 40 × 40 | 0,112 ms | 0,183 ms | 0,358 ms |
| Réponse à un échelon de 2 001 points | 1,520 ms | 0,159 ms | 0,334 ms |

Les temps sont des médianes de 31 passages à chaud. Le [rapport détaillé](docs/performances.md) précise les scénarios, les tolérances et les limites. Ces tests ne garantissent pas la compatibilité des autres scripts, bibliothèques ou réseaux physiques.

## Version 0.20.1

Le moteur accélère le produit de matrices réelles denses et les fonctions `sin` et `cos` sur les réels. Les opérations entre tableaux de même taille ou avec un scalaire réutilisent la mémoire d’une entrée. Les matrices complexes et les produits contenant des valeurs non finies conservent le calcul général.

### Performances de la 0.20.1

Sur Windows, le produit seul de matrices réelles 128 × 128 passe de **6,746 à 1,528 ms** en médiane par rapport à la 0.20.0. Le script complet, génération des matrices comprise, passe de **10,348 à 3,182 ms**. Ces résultats portent sur 155 mesures par version et par scénario. Les dix fichiers MAT comparés sont identiques entre versions.

Le [banc de référence Linux](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49516091388) compare MATLAB R2025b, Rust natif et le moteur livré dans le VSIX sur la même machine. Les six scénarios respectent les tolérances sur **43 202 valeurs**. Voici les médianes de 31 exécutions après cinq passages de chauffe, génération des données comprise.

| Scénario | MATLAB | VSIX |
|---|---:|---:|
| Produit de matrices 128 × 128 | 0,344 ms | 1,226 ms |
| FFT de 8 192 points | 0,183 ms | 1,041 ms |
| Filtre sur 16 384 points | 0,375 ms | 1,126 ms |
| Réponse à un échelon de 2 001 points | 1,548 ms | 0,371 ms |

Le [rapport complet](docs/performances.md) détaille les mesures brutes, les écarts entre exécutions et les limites de comparaison des simulations.

## Version 0.20.0

### Comparaison avec MATLAB, Simulink et Simscape

Le [banc de référence MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49510193360) vérifie **36 sorties et 2 996 valeurs**. MATLAB, Simulink et Simscape produisent les références sur le serveur de test. L’extension fonctionne ensuite de façon autonome.

| Essai | Résultat dans le VSIX 0.20.0 |
|---|---|
| Matrices, calcul scientifique, FFT, filtres et commande | 33 sorties conformes, écart absolu maximal de 5,34 × 10⁻¹⁰ ou moins |
| Réponse d’un transfert exporté par Simulink | 201 instants identiques, écart maximal de 2,23 × 10⁻¹⁶ ou moins sur le signal |
| Diviseur de tension Simscape | 8 V sur les 21 échantillons, sans écart observé |

Ces mesures portent sur les [cas et tolérances documentés](docs/rust.md#comparer-les-résultats-à-matlab). Elles ne garantissent pas la compatibilité des autres fichiers ou des autres solveurs.

### Filtrage par segments

Pour filtrer deux signaux en conservant l’état de chaque voie, exécutez ce script dans VS Code.

```matlab
x = [1 2; 3 4];
[y, etat] = filter([2 1], [2 -1], x, [], 2);
disp(y)
suite = filter([2 1], [2 -1], [5 6; 7 8], etat, 2);
disp(suite)
```

Le premier résultat vaut `[1 3; 3 7]`. La seconde opération reprend le calcul avec l’état final de chaque ligne. Les signaux et coefficients complexes sont également acceptés.

Les blocs `State-Space` à une entrée et une sortie lisent les matrices et le vecteur initial depuis la session Rust. Les intégrateurs acceptent une saturation et une condition initiale externe. Le PI continu borné prend en charge le blocage de l’intégration et la rétroaction de l’écart de saturation.

### Simuler un modèle avec les variables d’un script

1. Dans un espace de travail de confiance, exécutez [atelier.m](examples/atelier.m) avec **MATLAB: Exécuter le fichier en Rust**. Il définit une consigne triangulaire et trois paramètres.
2. Ouvrez [atelier.mdl](examples/atelier.mdl) en lecture et cliquez sur **Lire les variables**. Vérifiez que les quatre paramètres sont renseignés. Réglez la durée sur 2 secondes et le pas sur 0,01 seconde.
3. Cliquez sur **Simuler**, puis **Importer les sorties**. Exécutez `disp(mesures(101,:))` dans la même session. À une seconde, la consigne vaut 1 et le carré du signal amplifié vaut 4. La ligne obtenue est `[1 1 4]`.

Chaque bloc `To Workspace` produit une matrice réelle qui contient le temps puis une colonne par voie. La période et la décimation déterminent les lignes conservées à l’import. L’import préserve les variables existantes. Pour recommencer avec le même nom, exécutez `clear mesures`. Les formats MATLAB `timeseries` et `Structure With Time` ne sont pas reproduits.

La visionneuse accepte désormais des signaux `From Workspace`, certains transferts continus `tf`, les expressions de gain, les étiquettes locales `Goto/From` et des groupes `Mux` imbriqués. Le simulateur gère aussi des retards de transport, le jeu mécanique, les relais à hystérésis et les limitations de pente sur la grille de calcul.

Les actions numériques App Designer peuvent enchaîner des écritures, relire un champ, tester une condition et appeler `round(x,n)`. Une erreur de calcul annule les mises à jour de l’action. La compatibilité MATLAB, FIG, Simulink et Simscape reste partielle.

### Essai sur des fichiers réels

Le [protocole reproductible](docs/rust.md#essai-de-compatibilité-0190) distingue la lecture des fichiers, le calcul avec des données d’essai et la validation numérique. Sur un corpus externe de 63 modèles SLX, un modèle termine sans paramètres fournis et 43 terminent avec des paramètres d’essai, premier modèle inclus. Sur 51 applications, 114 des 525 actions associées à des contrôles passent l’analyse statique. Ces chiffres ne mesurent pas la fidélité des résultats à MATLAB.

### Ce que vous pouvez réutiliser

| Fichier ou bloc | Dans VS Code | Limites |
|---|---|---|
| Source MEX `.c` | Activez le dossier ou la toolbox puis appelez le nom du fichier depuis un script. Le moteur Rust interprète une passerelle scalaire ou une boucle élément par élément. | Une ou deux entrées scalaires, une matrice réelle seule ou avec un scalaire, ou deux matrices réelles de même taille. Une sortie. Les sources doivent respecter les formes documentées. |
| MEX natif et P-code `.p` | Utilisez **MATLAB: Identifier un fichier P-code ou MEX**. Une source compatible de même nom peut fournir le calcul. | Le VSIX ne charge aucun binaire MEX et ne décode pas le P-code. Le relais facultatif `interop/mfv_call.m` du dépôt exige MATLAB et reste à valider dans ce logiciel. |
| App Designer | Ouvrez un `.mlapp` ou choisissez **MATLAB: Prévisualiser une application (.mlapp ou classe .m)**. Modifiez une valeur puis cliquez sur une action reconnue. | Vue simplifiée, calculs numériques et tracés 2D. Le démarrage automatique, les interfaces complexes et les autres actions restent désactivés. |
| Blocs personnalisés | Dans la bibliothèque, cherchez **Fonction** et saisissez par exemple `sin(u) + u^2`. Enregistrez le diagramme puis simulez-le. | Une entrée et une sortie scalaires. Les S-Functions natives restent exclues. |
| Simscape `.ssc` | Activez une bibliothèque de composants avant d’ouvrir un modèle qui les référence. | Composants linéaires à deux bornes, dont les conductances électrique et thermique, résistances, condensateurs, inductances et amortisseurs en translation. |

Les archives `.mlappinstall` compatibles se consultent comme des bibliothèques. Aucune installation automatique. Les résultats d’une application restent dans son panneau. Une action inconnue ne donne jamais au fichier le droit d’exécuter du code natif.

### Essai avec les fichiers du dépôt

1. Activez le [dossier de démonstration](examples/extensions) dans VS Code, puis exécutez [portable.m](examples/portable.m). Vous devez obtenir `[0 1 4 9]` et `5`. Ouvrez ensuite [isolant.mdl](examples/extensions/isolant.mdl) et simulez quatre secondes avec un pas de 0,01 s. La température approche 297,36 K.
2. Prévisualisez [Amplifier.m](examples/Amplifier.m), réglez **Input** sur 4 et **Gain** sur 3 puis cliquez sur **Calculer**. Le résultat vaut 12 et la courbe apparaît dans le panneau.
3. Ouvrez [formule.mdl](examples/formule.mdl) dans l’éditeur de blocs pour modifier la loi `u^2+2*u`.

Consultez les [formes acceptées et leurs tests](docs/rust.md#extensions-portables-0180) et la [procédure pour les fichiers natifs avec MATLAB](interop/README.md).

### Réutiliser des fonctions et des blocs

1. Dans un espace de travail de confiance, ouvrez la palette de commandes et choisissez **MATLAB: Activer une toolbox (.mltbx, .mlappinstall ou .zip)** ou **MATLAB: Activer un dossier de fonctions et de blocs**. Sélectionnez une source locale de confiance et vérifiez le bilan avant de confirmer.
2. **MATLAB: Parcourir la toolbox active** ouvre une source ou un modèle. Dans un script, appelez une fonction par son nom. Par exemple, placez le code ci-dessous dans `triple.m` dans un dossier séparé, activez ce dossier et lancez `a = triple(7)` dans un autre fichier. Le résultat attendu est 21.
3. Dans l’éditeur de diagrammes, **+ Bloc externe** propose les blocs et sous-systèmes modifiables d’un fichier `.mdl` ou `.slx`. Choisissez le modèle dans la bibliothèque active ou sur disque, puis branchez la copie. Le modèle d’origine reste intact. La copie ne suit pas les changements de la bibliothèque.
4. **MATLAB: Désactiver la toolbox** retire les sources disponibles. Une seule bibliothèque reste active en mémoire par fenêtre. Les fonctions du dossier du script ont priorité.

```matlab
function y = triple(x)
    y = 3*x;
end
```

Le bilan compte des **candidats**. Ouvrir un modèle ne garantit ni son import dans l’éditeur ni sa simulation. Les installateurs, MEX natifs, fichiers P-code, scripts de démarrage et callbacks de masque ne sont pas exécutés. Les blocs physiques pris en charge se simulent dans la visionneuse.

### Connecter une autre extension VS Code

Les contributions ciblant le langage `matlab` peuvent utiliser le même document. Pour intégrer le moteur, déclarez `"extensionDependencies": ["MariusYvard.matlab-free-vscode"]` dans votre manifeste et appelez l’API depuis votre extension de bureau.

```js
const api = await vscode.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
if (api.apiVersion === 1) {
    const result = await api.evaluate('answer = 6 * 7')
    console.log(result.text)
}
```

Chaque appel utilise une session indépendante. L’API expose aussi `inspectMat`, `readDiagram` et `simulate`. Les extensions qui exigent un service, une licence ou une API propriétaire conservent ces dépendances.

### Calculs et visualisations

| À essayer | Parcours dans VS Code |
|---|---|
| Bus virtuels | Nommez les entrées de deux créateurs de bus et sélectionnez des voies telles que `moteur.vitesse,frein`. |
| Régions Stateflow | Simulez deux à huit régions parallèles indépendantes avec une entrée commune et une sortie par région. |
| Effet Joule | Suivez la température d’une résistance alimentée en continu et reliée à une masse thermique. |
| Équations implicites | Résolvez un résidu `F(t,y,yp) = 0` avec `ode15i` et des conditions initiales cohérentes. |
| Densité spectrale | Comparez `pwelch(x,hann(32),16,64,100)` et `periodogram(x,[],128,100)`. |
| Champs de vecteurs | Utilisez `quiver(X,Y,U,V)` ou ouvrez un FIG compatible. Explorez les composantes au survol ou avec les flèches. |
| Diagramme multiport | Créez un **Mélangeur à deux voies**, puis lancez la simulation. À partir de 0,5 s les deux courbes valent 1,25 et 0,75. Sélectionnez **Mélangeur** pour régler les ports ou ouvrir le sous-système. |
| Système raide | Dans un diagramme continu, sélectionnez **Raide · implicite** pour utiliser TR-BDF2. Dans un script, essayez `[t,y] = ode23tb(@(t,y) -1000*y, [0 0.01 0.1 1], 1);`. |
| Réseau physique | Ouvrez un modèle compatible de translation ou de transfert thermique et choisissez **Adaptative** pour affiner la résolution par Euler implicite. |
| Automate Stateflow | Ouvrez le sous-système du diagramme SLX pour lire les états exclusifs, les enfants initiaux et les conditions de transition reconnues. |
| Analyse du signal | Appelez `[H,f] = freqz(b,a,256,1000);` et `[h,t] = impz(b,a,40,1000);` pour un filtre échantillonné à 1 kHz. |
| Navigation | Dans le panneau **Plan**, sélectionnez une section `%%`, une fonction ou une classe. Dans les fichiers MAT, filtrez par nom, dimensions, type ou possibilité de lecture. Dans les tracés 2D, survolez un point ou utilisez les flèches. |

**Compatibilité partielle.** L’éditeur conserve 1 à 4 entrées et 1 à 4 sorties par sous-système. Un port encore relié doit être débranché avant sa suppression. Le couplage électrothermique couvre un circuit précis. Les actions Stateflow générales, les autres couplages physiques et certaines données MAT et FIG restent à prendre en charge. L’export SLX est expérimental et sa réouverture dans Simulink reste à vérifier.

### Exemples prêts à ouvrir

- [Chauffage par effet Joule](examples/joule.mdl) avec 10 V et 5 Ω. Au bout de 4 secondes, le capteur indique environ 315,28 K.
- [Contrainte algébrique](examples/contraintes.m), [densité spectrale](examples/spectre.m) et [champ de rotation](examples/vecteurs.m).
- [Détails de l’API, des formats de bibliothèques et des limites](docs/rust.md#bibliothèques-et-extensions).

- [Mélangeur](examples/melangeur.mdl) avec deux entrées et deux sorties. Dans l’explorateur, choisissez **MATLAB: Modifier un diagramme de blocs**.
- [Masse, ressort et amortisseur](examples/ressort.mdl) et [refroidissement d’une masse](examples/thermique.mdl). Ouvrez les fichiers en lecture seule et cliquez sur **Simuler**.
- [Équation différentielle raide](examples/raide.m) avec comparaison analytique et [filtre numérique](examples/filtre.m) avec réponse fréquentielle et impulsionnelle. Lancez **MATLAB: Exécuter le fichier en Rust**.

![Mélangeur à deux voies et signaux de sortie](docs/multiports.png)

## Créer un diagramme de blocs dans VS Code

Dans la palette de commandes, choisissez **MATLAB: Nouveau diagramme de blocs**. Sélectionnez un système de départ ou un diagramme vide et choisissez un nouveau fichier local `.mdl`. Vous pouvez aussi télécharger [le schéma de départ](examples/diagramme.mdl) et utiliser **MATLAB: Modifier un diagramme de blocs**.

1. Glissez un bloc depuis la bibliothèque vers la grille ou double-cliquez sur une zone vide pour y insérer un bloc. Appuyez sur `/` pour chercher un nom français ou un type anglais, puis sur Entrée pour le placer. Sélectionnez le bloc pour régler ses propriétés.
2. Cliquez sur une sortie à droite, puis sur une entrée à gauche. Un clic sur un fil le retire. Plusieurs fils peuvent partir d’une même sortie. Un nouveau fil sur une entrée remplace le précédent.
3. Reliez un oscilloscope, choisissez la durée et le pas, puis cliquez sur **Simuler**. Dans l’exemple, avec un gain de 2, la sortie à 5 s est proche de 1,978.
4. Cliquez sur **Enregistrer**. Pour reprendre le travail, faites un clic droit sur le fichier dans l’explorateur et choisissez **MATLAB: Modifier un diagramme de blocs**.

![Éditeur de blocs et simulation intégrée](docs/editor.png)

La bibliothèque réunit **42 blocs en sept familles**. Essayez le modèle **Boucle PID** ou recherchez `commutateur`, `abs`, `produit` ou `horloge`. Avec un bloc sélectionné, **Dupliquer** (`Ctrl+D`) reprend ses réglages sans ses fils. **Disposer** réorganise le schéma. Les boutons **Annuler** et **Rétablir** conservent jusqu’à 80 modifications dans la vue.

Pour partir d’un fichier existant, faites un clic droit sur un `.mdl` ou un `.slx` puis choisissez **MATLAB: Créer une copie modifiable du diagramme**. Choisissez le système à reprendre et un nouveau fichier `.mdl`. La copie conserve les sous-systèmes compatibles ayant chacun 1 à 4 entrées et 1 à 4 sorties. Si la hiérarchie ne peut pas être reprise, l’éditeur peut proposer une copie aplatie des calculs reconnus. Elle laisse les styles, annotations, scripts et réglages du solveur dans le fichier original. Les paramètres externes et les blocs hors catalogue peuvent empêcher la conversion. Essayez avec [une boucle de régulation](examples/feedback.mdl) ou [deux sous-systèmes imbriqués](examples/hierarchie.mdl).

L’ouverture ordinaire reste en lecture seule. La compatibilité des fichiers produits avec l’éditeur Simulink d’origine n’a pas été vérifiée.

## Autres fonctions de l’éditeur et du moteur

- Choisissez **Sous-systèmes imbriqués**, ouvrez **Commande**, réglez le gain sur 4 et lancez la simulation. À 5 secondes, la sortie du modèle complet est proche de 3,956. Ouvrez **Procédé** pour modifier le transfert et utilisez le fil d’Ariane pour revenir au modèle.
- Dans **Routage**, combinez deux signaux avec Mux ou Bus Creator, puis séparez les voies avec Demux ou Bus Selector. Le bouton **Exporter SLX** crée une archive expérimentale distincte du document MDL.
- Sélectionnez l’intégration **Adaptative** pour affiner les calculs entre deux mesures. La cadence des échantillons reste inchangée. Certains circuits RLC acceptent désormais une source de courant ou de tension continue ou commandée.
- Le lecteur SLX reconnaît certains automates Stateflow hiérarchiques à deux ports scalaires, avec fronts et temporisations en nombre de pas.
- Les scripts peuvent lisser un signal avec `conv` et `hann`, calculer son énergie avec `cumtrapz` et interpoler des mesures avec `interp1`. La visionneuse FIG restitue aussi certains histogrammes à classes inégales et convertit les séries polaires numériques en coordonnées cartésiennes.

## Autres exemples depuis la version 0.12.0

- [Réponse de deux sorties à deux commandes](examples/mimo.m) avec `ss`, `c2d`, `step` et `freqresp`.
- [Mesures avec barres d’erreur](examples/calibration.m) et [classe Capteur](examples/Capteur.m). Gardez les deux fichiers dans le même dossier.
- [Boucle de commande](examples/assembly.mdl) avec [régulateur externe](examples/Regulateur.mdl). Ouvrez le dossier dans un espace de confiance, puis simulez la racine à 0,01 s. Le bloc Commande ouvre le régulateur.
- Lecture des écarts verticaux dans les FIG compatibles et tension induite d’un moteur BLDC à vide à vitesse imposée.

![Oscilloscope et boucle de commande avec régulateur externe](docs/assembly.png)

## Essayer en deux minutes

1. Installez le VSIX puis ouvrez [examples/signal.m](examples/signal.m) dans un dossier de confiance.
2. Lancez **MATLAB: Exécuter le fichier en Rust**. Une courbe de 201 points s'ouvre à côté du script. Le système linéaire donne `x = [2; 3]` et un résidu nul.
3. Lancez **MATLAB: Enregistrer les variables Rust en MAT**. Choisissez un nouveau fichier, puis ouvrez-le pour voir les noms, dimensions et premières valeurs.
4. Utilisez **MATLAB: Importer un fichier MAT dans Rust** pour charger ses variables compatibles. L'extension annonce les variables retenues avant de remplacer la session Rust. Calculez ensuite `disp(A*x)` dans la même session pour retrouver `[9; 8]`.

Les raccourcis et les commandes partagent la même session Rust. Les [sources de l'ancienne édition](legacy/) restent disponibles séparément.

| Fichier | Accès avec le moteur embarqué |
|---|---|
| `.m` | Fichier, sélection, ligne et section `%%` via Ctrl+Alt+Entrée. Les modifications en mémoire sont incluses. |
| `.mat` v4, v6, v7 | Aperçu en lecture seule. Matrices doubles réelles et complexes. En Level 5, texte, cellules, matrices N-D et tableaux de structures, y compris les blocs zlib. Sauvegarde des données compatibles en Level 5. |
| `.mat` v7.3 | Import partiel de jeux de données HDF5 numériques racine portant `MATLAB_class`. Certains anciens stockages restent en aperçu de métadonnées. |
| `.mlx` | Aperçu et extraction des paragraphes de code vers un nouveau document MATLAB. Vérifiez le résultat avant exécution. Le texte enrichi, les contrôles et les sorties sont omis. |
| `.csv`, `.xlsx` | Commandes d'import et d'export de matrices numériques. Première feuille Excel. |
| `.fig` | Séries numériques HG compatibles, colonnes, titres, libellés, couleurs et styles simples. |
| `.slx`, `.mdl` | Visualisation, copie modifiable des graphes compatibles et simulation de blocs continus et discrets, sous-systèmes virtuels et circuits RLC compatibles avec oscilloscope. |

## Simuler une boucle de régulation

Ouvrez [feedback.mdl](examples/feedback.mdl) avec l’éditeur de modèles de l’extension et cliquez sur **Simuler**. Le modèle compare une boucle à gain 2 et intégrateur avec le système équivalent `2/(s+2)`. Les courbes se superposent. À 1,5 s, après la consigne appliquée à 0,5 s, les deux sorties valent environ 0,86466.

Pour les schémas avec des paramètres nommés, renseignez les champs affichés, par exemple `R` et `C` pour les gains `1/R` et `1/C`. Les valeurs restent locales au panneau.

Cliquez sur une légende pour masquer un signal, faites glisser le pointeur sur la courbe pour agrandir une période et cliquez pour fixer le curseur. Les flèches avancent d’un échantillon. **Tout voir** rétablit la durée complète.

![Simulation Rust de la boucle et des trois signaux dans VS Code](docs/simulation.png)

Le [script de commande](examples/control.m) illustre `tf`, `feedback`, `dcgain`, `step`, `impulse`, `lsim` et `filter`. Le moteur utilise des coefficients numériques et un vecteur de temps explicite. Consultez le [périmètre du solveur](docs/rust.md#simulation-et-automatique) avant d’interpréter un résultat.

Pour explorer les nouveaux calculs, ouvrez [la représentation d’état échantillonnée](examples/sampled.m) ou [les diagrammes de Bode et de Nyquist](examples/frequency.m) et lancez le script dans VS Code. Dans [le modèle à deux niveaux](examples/nested.mdl), sélectionnez la racine et lancez la simulation avec un pas de 0,01 s pour observer les signaux du régulateur et du procédé.

![Gain, phase et lieu de Nyquist dans la galerie de VS Code](docs/frequency.png)

## Explorer les résultats dans VS Code

Dans **Figures · Rust**, utilisez **Synchroniser** pour comparer plusieurs vues 3D sous le même angle. Survolez un point pour lire ses coordonnées. Agrandissez une figure avec le bouton en haut à droite et revenez à la galerie avec Échap. Dans un volet étroit, les figures passent en colonne. Cliquez sur une vue pour y activer le zoom à la molette quand la galerie défile.

![Galerie des quatre vues 3D du script figures.m](docs/figures.png)

- [Calcul scientifique](examples/science.m) combine les décompositions matricielles, une intégrale, une racine et un système différentiel dans une même session.
- [Figures 3D](examples/figures.m) présente une hélice, un nuage de points, une surface et un maillage. Dans **Figures · Rust**, glissez pour tourner, utilisez la molette pour zoomer ou maintenez Maj pour déplacer. Au clavier, utilisez les flèches, +, − et 0.
- [Graphiques 2D](examples/charts.m) réunit barres, escaliers, tiges, histogramme, contours et carte de valeurs. Utilisez **MATLAB: Afficher les variables** pour ouvrir le tableau des résultats.
- Les suggestions et les diagnostics structurels restent dans l'éditeur et n'exécutent pas votre code.

## Filtrer des mesures

Essayez le [lissage et le calcul d’énergie](examples/traitement.m) avec trois tracés.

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

**Limites** — Les décompositions ciblent les matrices 2D. Les modèles d’état prennent en charge plusieurs entrées et sorties. Les transferts et interconnexions restent scalaires. Les bus virtuels regroupent des voies scalaires. La grille de sortie reste régulière. Seule une partie du langage et des formats MATLAB est implémentée. Les classes handle, les fonctions imbriquées, les réseaux physiques multidomaines généraux et la couverture complète des toolboxes restent hors périmètre. Consultez [le contrat de compatibilité et les tests](docs/rust.md).

## Installation

Le [guide Marketplace](docs/marketplace.md) décrit le compte éditeur et la publication manuelle depuis GitHub Actions. Un VSIX produit par la CI peut être installé localement avant son référencement dans VS Code.

### Option A — VSIX pré-compilé (recommandé)

1. Ouvrez [GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/build-vsix.yml?query=branch%3Amain) avec votre compte GitHub et sélectionnez une exécution réussie de `main`.
2. Dans **Artifacts**, choisissez l’archive de votre plateforme. L’archive sans suffixe de plateforme contient le VSIX portable et Linux x64. La durée de conservation des artefacts est de 14 jours. Les versions publiées séparément apparaissent dans [Releases](https://github.com/MariusYvard/matlab-free-vscode/releases).
3. Dans VS Code ou Antigravity : `Ctrl+Shift+P` → **Extensions: Install from VSIX** → sélectionnez le fichier
4. Redémarrez l'éditeur si demandé

### Option B — Depuis les sources

```bash
# Depuis la racine de cette version, avec Node 24 et Rust stable
rustup target add wasm32-unknown-unknown
cd extension
npm ci
npm run compile
npm run package          # édition portable
npm run package:native   # édition native pour le système de compilation x64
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
