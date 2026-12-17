# MATLAB Free

Par **Marius Yvard**.

Exécutez un fichier `.m`, vérifiez les données d'un fichier `.mat` ou récupérez le code d'un Live Script `.mlx` dans VS Code. Le moteur Rust est inclus et fonctionne localement sur la version bureau de VS Code.

## Version 0.45.0

Essayez les [réductions de tableaux](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/reductions.m) avec plusieurs axes et des données manquantes. La SVD à une sortie sait traiter séparément certains blocs indépendants. Une session peut éviter un nouvel appel au moteur pour un calcul identique dont toutes les entrées sont définies par le script.

Ouvrez [l’oscillateur à relais et le réseau thermique](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/physique-045.md) avec TR-BDF2, une durée de 2 s et un pas de 0,001 s. Le premier modèle permet de suivre des changements de pente entre deux échantillons. Le second présente quatre masses thermiques réparties sur trois nœuds.

Sur les grands nuages de points, déplacez le pointeur pour lire les coordonnées d’origine. La sonde réutilise un index des points projetés. WebGL 2 reste expérimental et Canvas est sélectionné par défaut.

## Version 0.44.0

Suivez les extrema d’une série de mesures avec `cummax` et `cummin`. Le [script de démonstration](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/cumuls.m) illustre aussi les cumuls en sens inverse.

Le moteur réutilise la factorisation d’une matrice inchangée et transfère les variables scalaires avec la première commande matricielle. Les [grilles régulières](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/gpu-044.md) envoient moins de données à WebGL 2. Le rendu reste expérimental et Canvas est sélectionné par défaut.

Essayez les deux [modèles de décroissance](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/physique-044.md) avec le solveur raide TR-BDF2.

## Version 0.43.0

Retournez et réorganisez vos matrices avec `fliplr`, `flipud`, `flip`, `circshift`, `permute` et `ipermute`. [Exemple MATLAB](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/orientation.m).

Les petits calculs scalaires compatibles peuvent utiliser directement le moteur WebAssembly. Le rendu WebGL 2 réutilise les sommets des surfaces. Canvas reste le choix initial. Essayez aussi les simulations de [croissance logistique](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/croissance.mdl) et de [résistance à température variable](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/joule_variable.mdl).

## Version 0.42.0

Essayez le bouton **WebGL 2** au-dessus des figures `surf`, `mesh` et `scatter3`. La profondeur et l’anticrénelage peuvent différer de Canvas, qui reste le rendu initial. Les tracés `plot3` et `scatter3` acceptent désormais jusqu’à 32 768 points chacun.

Le moteur stocke les scalaires sans allouer un vecteur pour chaque nombre. Les petites séquences utilisent un message compact. Pour résoudre des systèmes linéaires, ouvrez [resolution.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/resolution.m). Les modèles [asservissement_rampe.mdl](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/asservissement_rampe.mdl) et [tube_table.mdl](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/tube_table.mdl) illustrent les extensions du solveur et du profil thermique.

## Version 0.41.0

Essayez les conversions de coordonnées de [coordonnees.m](https://github.com/MariusYvard/matlab-free-vscode/blob/main/examples/coordonnees.m). Sur les nuages de points 3D compatibles, le bouton **WebGL 2** active un rendu expérimental. Canvas reste disponible sans accélération graphique. Les axes et la lecture des coordonnées utilisent toujours les données originales.

Le mode automatique privilégie davantage WebAssembly pour les petits calculs. Pour changer de moteur sans mélanger les variables de deux sessions, enregistrez d’abord vos données avant d’utiliser `clear`. Les blocs Math et Sqrt et la conduction plane à conductivité tabulée étendent les modèles pris en charge.

### Mise en forme

Ouvrez un fichier `.m`, puis choisissez **Mettre en forme le document** ou **Mettre en forme la sélection**. Si plusieurs extensions proposent cette action, utilisez **Mettre en forme le document avec… → MATLAB Free**. Le formateur local respecte les tabulations ou les espaces configurés dans VS Code. L’option **Editor: Format On Save** reste facultative. Vérifiez le résultat avant de l’enregistrer, notamment sur une syntaxe incomplète. [Guide et limites](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/formatage.md).

Explorez les grandes surfaces en zoomant, calculez des dérivées avec `gradient` et `polyder`, ou une primitive avec `polyint`. L’éditeur de modèles ajoute treize opérations trigonométriques. Le profil thermique expérimental accepte des parois planes et cylindriques à conductivité constante.

## Version 0.39.0

Ouvrez directement les fichiers `.m` et `.ssc` depuis l’explorateur de VS Code. En cas de conflit avec un autre langage, choisissez **MATLAB: Ouvrir un fichier MATLAB, Simulink ou Simscape** dans la palette de commandes. Votre fichier reste inchangé à l’ouverture. Les archives `.mltbx` et `.mlappinstall` affichent les éléments reconnus sans installer de bibliothèque.

Utilisez `normalize(A)` pour centrer et réduire les colonnes d’une matrice. Explorez les vues 3D, les blocs à pôles et zéros discrets et les modèles électrothermiques à deux masses. La prise en charge reste partielle. Consultez le [guide des formats](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/ouverture.md).

## Version 0.38.0

Les scripts conservent leurs coordonnées sous forme de colonnes numériques jusqu’à la visionneuse. Essayez `vecnorm(A,2,2)` pour mesurer la norme de chaque ligne. Le cache des valeurs singulières s’adapte à la taille des matrices. Le simulateur accélère certaines boucles continues, accepte des modèles à pôles et zéros réels et permet d’étudier le refroidissement d’une résistance par convection et rayonnement.

## Version 0.37.0

La visionneuse accélère le dessin des courbes 3D denses tout en gardant les points pour l’inspection. Le moteur réutilise jusqu’à quatre spectres de matrices et accepte de nouvelles formes de `norm` et `cond`. Le simulateur propose un moteur à courant continu avec couple de charge et un modèle expérimental de transfert thermique par rayonnement.

## Version 0.36.0

Les figures 2D et 3D partagent un panneau réutilisable. Les données numériques arrivent en binaire et les commandes de zoom, de rotation et d’inspection restent disponibles. Essayez `norm(A,2)` pour calculer la norme spectrale. Les blocs de calibration proposent aussi les interpolations Flat et Nearest. Le moteur thermique expérimental distingue température absolue et écart de température.

## Version 0.35.0

L’oscilloscope et l’éditeur de blocs reçoivent directement les traces binaires. Pour récupérer des sorties dans la session, reliez un bloc To Workspace puis choisissez l’import dans la visionneuse. Les variables de même nom sont protégées.

La palette comprend des tables d’interpolation 1D et 2D. Le simulateur expérimental de rotation peut afficher le bilan énergétique. Pour analyser une matrice dense, utilisez `cond(A)` ou `[U,s,V] = svd(A,'econ','vector')`.

## Version 0.34.0

Utilisez `[S,f,t,P] = spectrogram(x,tukeywin(64,0.5),48,128,512)` pour examiner un signal échantillonné à 512 Hz. Le calcul accepte les signaux réels ou complexes. Les vecteurs de fréquences et de temps correspondent aux lignes et aux colonnes de S.

Dans l’éditeur de modèles, recherchez **Quantificateur** ou **Arrondi**. La palette comprend aussi le relais à hystérésis, le jeu mécanique, le retard de transport et le limiteur de pente. Le simulateur reconnaît un sous-ensemble de réseaux mécaniques en rotation.

Les traces passent par un format binaire interne. L’API de session propose `setMatrix`, `getMatrix` et `simulateTraces` aux extensions partenaires.

## Version 0.33.0

Ouvrez un fichier contenant entre deux et 32 sections délimitées par `%%`. Dans la palette, choisissez **MATLAB: Enchaîner les sections dans la session**. Les sections se partagent les variables. Les figures et les sorties apparaissent après la dernière étape. Si un calcul échoue, aucune affectation du lot n’est conservée. Chaque section doit être complète. Pour résoudre des fonctions dans d’autres fichiers, utilisez **Exécuter le fichier**.

- **Calculs en série.** Les extensions VS Code peuvent appeler `session.evaluateSequence(['x=6;', 'disp(x*7)'])` pour enchaîner des scripts en un seul échange. Une erreur annule toutes les affectations de la séquence.
- **Réutilisation des calculs.** Pour certaines matrices de taille bornée, le moteur conserve en session le dernier produit, la dernière puissance ou la dernière résolution, ainsi que la dernière FFT ou FFT inverse. Les entrées doivent correspondre exactement.
- **Images et vecteurs.** Essayez `cross([1 0 0],[0 1 0])`, `rot90`, `filter2` et `xcorr2`. Le filtrage d’image accepte aussi les noyaux pairs et la sortie complète.
- **Oscilloscope.** Mesurez les écarts entre deux échantillons, à la souris ou au clavier.

## Version 0.32.0

- **Choix du moteur.** Dans un VSIX natif, `matlabFree.engine` vaut `auto` par défaut. Un calcul simple comme `a=42` démarre en WebAssembly. Une nouvelle session qui commence par `svd(eye(64))` privilégie le natif. La commande **MATLAB: Afficher le moteur actif** indique le choix effectué.
- **Continuité du travail.** Les commandes qui partagent les variables restent sur le même moteur. Un `clear` seul libère ce choix en supprimant les variables. Une simulation indépendante peut utiliser le natif sans modifier la session de calcul.
- **Plateformes.** Les éditions natives ciblent Windows x64, Linux x64 et ARM64, macOS Intel et Apple Silicon. Chaque paquet contient aussi le moteur WebAssembly. L’édition portable et les espaces de travail non approuvés utilisent uniquement WebAssembly.

Le choix automatique repose sur des indices dans la première commande, le type d’opération et la taille des données. Il ne garantit pas le meilleur temps. Pour comparer un même script, réglez `matlabFree.engine` sur `native` ou `wasm` puis ouvrez une nouvelle session. Sauvegardez vos variables avant de la redémarrer.

## Version 0.31.0

- **Calcul matriciel.** Les produits réels compatibles utilisent des blocs SIMD de 4 × 4 en WebAssembly. Les puissances entières peuvent conserver leurs matrices intermédiaires au format réel.
- **Sous-systèmes imbriqués.** Dans `examples/cascade_active.mdl`, un parent activable contient un retard déclenché sur front montant. Simulez 12 s par pas de 1 s. Le front de la quatrième seconde est ignoré pendant la pause.
- **Électromécanique.** La bibliothèque propose une machine synchrone triphasée à aimants permanents et deux convertisseurs PWM idéaux. Ouvrez `examples/triphase.mdl` sur 0,5 s ou `examples/decoupage.mdl` sur 0,02 s avec un pas de 0,0005 s.
- **Traitement d’image.** Exécutez `examples/segmentation.m` pour afficher quatre vues dans VS Code. L’exemple normalise les intensités, lisse le bruit, calcule un masque par seuillage automatique et réduit l’image.

La machine et les deux convertisseurs sont des blocs locaux à signaux scalaires. Les fonctions d’image traitent des tableaux en mémoire. La compatibilité avec les bibliothèques MATLAB, Simulink et Simscape reste partielle.

## Version 0.30.0

- **Filtrage.** Essayez `examples/filtrage_zero_phase.m` pour comparer le signal brut et le résultat de `fir1` puis `filtfilt`. La FFT portable utilise SIMD128 pour reconstituer le spectre des signaux réels.
- **Sous-systèmes.** Ouvrez `examples/activation.mdl` et simulez 8 secondes avec un pas de 1 seconde. Le retard avance seulement quand la commande est positive. Le moteur accepte aussi le déclenchement discret sur front montant, descendant ou les deux.
- **Éditeur de diagrammes.** Dans la catégorie *Électromécanique*, reliez une constante à un pont en H moyenné, puis à un moteur CC et à un oscilloscope. `examples/moteur.mdl` fournit ce montage avec une alimentation de 24 V. Choisissez `speed` pour la vitesse en rad/s ou `current` pour le courant en A. Un abaisseur moyenné est également disponible.

Les commandes sont échantillonnées sur la grille de simulation. Le moteur et les convertisseurs sont des blocs locaux à signaux scalaires. La commutation détaillée et l’import général des réseaux Simscape restent à développer.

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

### Impulsions et circuits commandés

Dans **Sources**, ajoutez **Impulsions périodiques**. En mode `Time based`, la période et le délai sont en secondes et la largeur en pourcentage. En mode `Sample based`, ces trois paramètres sont des nombres d’échantillons. Le simulateur découpe les pas d’intégration aux fronts du signal.

Les réseaux électriques linéaires pris en charge acceptent plusieurs sources commandées en tension ou en courant. Chaque commande scalaire passe par son propre convertisseur Simulink-PS. Elle peut provenir d’une rampe, d’une sinusoïde temporelle, d’un générateur d’impulsions, d’un échelon, d’une constante ou d’une entrée. Les sources alternatives acceptent aussi les amplitudes en microvolts et microampères.

Les scripts, fichiers FIG, blocs et composants physiques restent partiellement compatibles. Les MEX binaires, le P-code et les bibliothèques propriétaires arbitraires ne sont pas exécutables par le seul moteur Rust.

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

## Version 0.20.1

Le moteur accélère le produit de matrices réelles denses et les fonctions `sin` et `cos` sur les réels. Les opérations entre tableaux de même taille ou avec un scalaire réutilisent la mémoire d’une entrée. Les matrices complexes et les produits contenant des valeurs non finies conservent le calcul général.

## Version 0.20.0

### Comparaison avec MATLAB et Simulink

Le [premier essai direct avec MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49508944621) a vérifié **35 sorties et 2 975 valeurs**. Il couvre des calculs matriciels, la FFT, des filtres, des réponses temporelles et la simulation d’un fichier SLX créé par Simulink. Les 35 sorties respectent la tolérance testée. La validation porte sur ces cas précis. MATLAB s’exécute uniquement sur le serveur de test.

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

Les exemples se trouvent dans le [dossier examples](https://github.com/MariusYvard/matlab-free-vscode/tree/main/examples).

1. Dans un espace de travail de confiance, exécutez `atelier.m` avec **MATLAB: Exécuter le fichier en Rust**. Il définit une consigne triangulaire et trois paramètres.
2. Ouvrez `atelier.mdl` en lecture et cliquez sur **Lire les variables**. Vérifiez que les quatre paramètres sont renseignés. Réglez la durée sur 2 secondes et le pas sur 0,01 seconde.
3. Cliquez sur **Simuler**, puis **Importer les sorties**. Exécutez `disp(mesures(101,:))` dans la même session. À une seconde, la consigne vaut 1 et le carré du signal amplifié vaut 4. La ligne obtenue est `[1 1 4]`.

Chaque bloc `To Workspace` produit une matrice réelle qui contient le temps puis une colonne par voie. La période et la décimation déterminent les lignes conservées à l’import. L’import préserve les variables existantes. Pour recommencer avec le même nom, exécutez `clear mesures`. Les formats MATLAB `timeseries` et `Structure With Time` ne sont pas reproduits.

La visionneuse accepte désormais des signaux `From Workspace`, certains transferts continus `tf`, les expressions de gain, les étiquettes locales `Goto/From` et des groupes `Mux` imbriqués. Le simulateur gère aussi des retards de transport, le jeu mécanique, les relais à hystérésis et les limitations de pente sur la grille de calcul.

Les actions numériques App Designer peuvent enchaîner des écritures, relire un champ, tester une condition et appeler `round(x,n)`. Une erreur de calcul annule les mises à jour de l’action. La compatibilité MATLAB, FIG, Simulink et Simscape reste partielle.

### Ce que vous pouvez réutiliser

| Fichier ou bloc | Dans VS Code | Limites |
|---|---|---|
| Source MEX `.c` | Activez le dossier ou la toolbox puis appelez le nom du fichier depuis un script. Le moteur Rust interprète une passerelle scalaire ou une boucle élément par élément. | Une ou deux entrées scalaires, une matrice réelle seule ou avec un scalaire, ou deux matrices réelles de même taille. Une sortie. Les sources doivent respecter les formes documentées. |
| MEX natif et P-code `.p` | Utilisez **MATLAB: Identifier un fichier P-code ou MEX**. Une source compatible de même nom peut fournir le calcul. | Le VSIX ne charge aucun binaire MEX et ne décode pas le P-code. Le relais facultatif `interop/mfv_call.m` du dépôt exige MATLAB et reste à valider dans ce logiciel. |
| App Designer | Ouvrez un `.mlapp` ou choisissez **MATLAB: Prévisualiser une application (.mlapp ou classe .m)**. Modifiez une valeur puis cliquez sur une action reconnue. | Vue simplifiée, calculs numériques et tracés 2D. Le démarrage automatique, les interfaces complexes et les autres actions restent désactivés. |
| Blocs personnalisés | Dans la bibliothèque, cherchez **Fonction** et saisissez par exemple `sin(u) + u^2`. Enregistrez le diagramme puis simulez-le. | Une entrée et une sortie scalaires. Les S-Functions natives restent exclues. |
| Simscape `.ssc` | Activez une bibliothèque de composants avant d’ouvrir un modèle qui les référence. | Composants linéaires à deux bornes, dont les conductances électrique et thermique, résistances, condensateurs, inductances et amortisseurs en translation. |

Les archives `.mlappinstall` compatibles se consultent comme des bibliothèques. Aucune installation automatique. Les résultats d’une application restent dans son panneau. Une action inconnue ne donne jamais au fichier le droit d’exécuter du code natif.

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

## Créer un diagramme de blocs

Ouvrez la palette de commandes et choisissez **MATLAB: Nouveau diagramme de blocs**. Partez d’un diagramme vide ou d’un exemple prêt à simuler, puis choisissez un nouveau fichier local `.mdl`.

- Glissez un bloc depuis la **Bibliothèque**, cliquez sur son symbole ou double-cliquez sur la grille pour choisir le point d’insertion. Le raccourci `/` ouvre la recherche. Essayez `somme`, `Sum`, `PID discret` ou `scope`. Utilisez les flèches et Entrée pour choisir un résultat. Sélectionnez-le pour régler ses propriétés. Utilisez **Ajuster** pour faire tenir le schéma dans le panneau.
- Cliquez sur la sortie droite puis sur l’entrée gauche. Une entrée accepte un fil, une sortie peut alimenter plusieurs blocs. Cliquez sur un fil pour le retirer. Un oscilloscope affiche jusqu’à quatre entrées.
- Cliquez sur **Simuler** puis sur **Enregistrer**. Pour modifier à nouveau le fichier, utilisez **MATLAB: Modifier un diagramme de blocs** dans le menu contextuel de l’explorateur.

La bibliothèque réunit **42 blocs en sept familles**. Essayez le modèle **Boucle PID** ou recherchez `commutateur`, `abs`, `produit` ou `horloge`. Avec un bloc sélectionné, **Dupliquer** (`Ctrl+D`) reprend ses réglages sans ses fils. **Disposer** réorganise le schéma. Les boutons **Annuler** et **Rétablir** conservent jusqu’à 80 modifications dans la vue.

Pour partir d’un fichier existant, faites un clic droit sur un `.mdl` ou un `.slx` puis choisissez **MATLAB: Créer une copie modifiable du diagramme**. Choisissez le système à reprendre et un nouveau fichier `.mdl`. La copie conserve les sous-systèmes compatibles ayant chacun 1 à 4 entrées et 1 à 4 sorties. Si la hiérarchie ne peut pas être reprise, l’éditeur peut proposer une copie aplatie des calculs reconnus. Elle laisse les styles, annotations, scripts et réglages du solveur dans le fichier original. Les paramètres externes et les blocs hors catalogue peuvent empêcher la conversion.

L’ouverture ordinaire reste en lecture seule. La compatibilité des fichiers produits avec l’éditeur Simulink d’origine n’a pas été vérifiée.

Dans la visionneuse, un scénario **Signal Editor** scalaire peut être fourni manuellement. Saisissez des couples temps et valeur séparés par des espaces, par exemple `0:0 1:0 1:1 5:1` pour un échelon à 1 seconde. Le fichier MAT du scénario n’est pas chargé automatiquement.

## Autres fonctions de l’éditeur et du moteur

- Choisissez **Sous-systèmes imbriqués**, ouvrez **Commande**, réglez le gain sur 4 et lancez la simulation. À 5 secondes, la sortie du modèle complet est proche de 3,956. Ouvrez **Procédé** pour modifier le transfert et utilisez le fil d’Ariane pour revenir au modèle.
- Dans **Routage**, combinez deux signaux avec Mux ou Bus Creator, puis séparez les voies avec Demux ou Bus Selector. Le bouton **Exporter SLX** crée une archive expérimentale distincte du document MDL.
- Sélectionnez l’intégration **Adaptative** pour affiner les calculs entre deux mesures. La cadence des échantillons reste inchangée. Certains circuits RLC acceptent désormais une source de courant ou de tension continue ou commandée.
- Le lecteur SLX reconnaît certains automates Stateflow hiérarchiques à deux ports scalaires, avec fronts et temporisations en nombre de pas.
- Les scripts peuvent lisser un signal avec `conv` et `hann`, calculer son énergie avec `cumtrapz` et interpoler des mesures avec `interp1`. La visionneuse FIG restitue aussi certains histogrammes à classes inégales et convertit les séries polaires numériques en coordonnées cartésiennes.

## Autres exemples depuis la version 0.12.0

- Utilisez `ss(A,B,C,D)` pour les systèmes multivariables et `step(G,t)` pour tracer la réponse de chaque sortie à chaque entrée. Pour `lsim`, fournissez une ligne de commande par instant et une colonne par entrée.
- Un script peut instancier une classe valeur définie dans le fichier voisin du même nom. Les propriétés publiques simples et les méthodes d’instance sont disponibles. Avant l’export MAT, retirez les instances de la session avec `clear nom`.
- `errorbar(x,y,bas,haut)` affiche des écarts verticaux asymétriques. Le lecteur FIG reconnaît également les écarts verticaux numériques de certaines séries.
- Pour charger un modèle référencé, ouvrez le dossier local de confiance contenant le parent et son fichier `.mdl` ou `.slx`. Un clic sur le bloc ouvre le schéma lié. Relancez le calcul depuis la racine pour simuler l’ensemble. Rouvrez l’éditeur après une modification des fichiers.
- Un modèle BLDC en étoile à vide peut afficher la tension induite avec une vitesse constante imposée, un neutre à la masse et un profil de flux trapézoïdal. Vérifiez la convention d’angle avant toute comparaison.

## Premier essai

Dans un dossier de confiance, créez un fichier `mesures.m`. Collez ce script puis lancez **MATLAB: Exécuter le fichier en Rust** dans la palette de commandes.

```matlab
samples = [-2 3 NaN 0 4 Inf];
valid = isfinite(samples) & samples > 0;
kept = samples(valid);
power = sum(kept.^2)
plot(kept)
```

La sortie indique `power = 25`. La courbe relie les deux mesures retenues, 3 et 4. Utilisez **MATLAB: Afficher les variables Rust** pour inspecter les résultats.

| Action | Windows et Linux | macOS |
|---|---|---|
| Exécuter la sélection ou la ligne | Ctrl+Entrée | Cmd+Entrée |
| Exécuter la section délimitée par `%%` | Ctrl+Alt+Entrée | Cmd+Alt+Entrée |
| Exécuter le fichier | Ctrl+Maj+Entrée | Cmd+Maj+Entrée |

## Comparer des figures

Dans le panneau **Figures · Rust**, passez de la grille à une colonne ou agrandissez une figure avec le bouton en haut à droite. Échap rétablit la galerie. La disposition s’adapte à la largeur du volet et reprend les couleurs de VS Code.

Survolez un point en 3D pour lire ses coordonnées. Activez **Synchroniser** pour appliquer la même rotation, le même déplacement et le même zoom aux autres vues 3D. Si la galerie défile, cliquez sur la vue pour activer le zoom à la molette. Le bouton **?** rassemble les commandes.

## Simuler un modèle

Ouvrez un fichier `.slx` ou `.mdl`, sélectionnez un système et réglez la durée et le pas en secondes. **Simuler** calcule les signaux des blocs Scope et Outport. Dans l’oscilloscope, cliquez sur la légende pour masquer une voie, faites glisser pour sélectionner une période et cliquez pour fixer le curseur. Les flèches changent d’échantillon.

Sélectionnez le système racine pour simuler aussi ses sous-systèmes virtuels. Le moteur utilise par défaut RK4 pour les états continus et met à jour les états discrets à leurs instants d’échantillonnage. Pour les intégrateurs, PID, fonctions de transfert et représentations d’état compatibles, utilisez des signaux scalaires et un pas qui divise chaque période. Un solveur électrique distinct traite certains circuits RLC simples par Euler arrière.

Pour une analyse fréquentielle, lancez par exemple ce script et utilisez les flèches du clavier sur les graphiques.

```matlab
G = tf([1],[1 2 1]);
w = logspace(-2,2,201);
bode(G,w)
nyquist(G,w)
```

Renseignez les champs des paramètres nommés, par exemple R pour un gain `1/R`. Le moteur n’évalue aucun script du modèle. Le pas est fixe. Répétez le calcul avec un pas plus petit pour vérifier la convergence. Le moteur ignore les réglages du solveur d’origine et n’exécute aucun callback.

Pour comparer avec une fonction de transfert, lancez ce script.

```matlab
t = 0:0.01:5;
H = feedback(tf(2,[1 0]),1);
step(H,t)
```

## Moteur intégré

Les fichiers, les sections et les sélections partagent la même session locale.

- **Rust** prend en charge les matrices 2D, le calcul complexe, les FFT, les masques logiques, les cellules, les tableaux de structures, les fonctions locales, voisines et anonymes simples.
- **Calcul scientifique**. Essayez `eig`, `svd`, `rank`, `det`, `pinv`, `integral`, `fzero` et `ode45`. Les décompositions acceptent les matrices finies jusqu'à 256 × 256.
- **Tableaux**. Créez et découpez des tableaux numériques de 2 à 16 dimensions avec `reshape`, `size` et l’indexation par page. La plupart des calculs demandent une matrice 2D.
- **Figures**. Combinez `plot`, `scatter`, `surf` et `mesh` dans une grille avec `subplot`. Dans les vues 3D (`surf`, `mesh`, `plot3`, `scatter3`), faites glisser pour tourner, utilisez la molette pour zoomer et Maj + glisser pour déplacer la vue. Au clavier, utilisez les flèches, +, − et 0. Des graphiques supplémentaires comprennent `bar`, `stem`, `stairs`, `area`, `histogram`, `imagesc`, `heatmap` et `contour`.
- **Figures enregistrées**. Ouvrez un fichier `.fig` contenant un arbre graphique HG lisible pour retrouver ses séries numériques. Chaque série est présentée séparément avec les libellés et les styles simples récupérables.
- **Schémas Simulink**. Les fichiers `.slx` et les modèles texte `.mdl` compatibles s’ouvrent en lecture seule. Déplacez le schéma, zoomez et sélectionnez un sous-système. Les liaisons sont simplifiées. La simulation du système sélectionné se lance à la demande.
- **CSV et Excel**. Les commandes **MATLAB: Importer une matrice CSV ou Excel** et **MATLAB: Exporter une matrice en CSV ou Excel** traitent des tableaux numériques sans en-tête. Pour les fichiers XLSX, seule la première feuille est lue.
- **Éditeur**. Les suggestions de fonctions et de variables, les signatures au survol et les diagnostics de délimiteurs et de blocs fonctionnent localement.
- **Fichiers MAT**. Ouvrez un fichier pour l'inspecter. L'import remplace la session Rust après confirmation. L'écriture utilise le format Level 5. La lecture v7.3 est partielle. Pour exporter des résultats sans les fonctions anonymes, retirez les variables concernées avec `clear nom`.
- **Live Scripts**. L'extension extrait les paragraphes de code dans un nouveau document. Relisez le code avant de l'exécuter.

Exécutez uniquement des scripts et des fonctions de confiance. Le moteur embarqué couvre un sous-ensemble du langage. L’héritage, les classes handle, les réseaux physiques multidomaines généraux, la couverture complète des toolboxes et les calculs généraux sur tableaux multidimensionnels restent hors périmètre.

Extension indépendante et non officielle.

[Code source et exemples](https://github.com/MariusYvard/matlab-free-vscode) · [Signaler un problème](https://github.com/MariusYvard/matlab-free-vscode/issues)
