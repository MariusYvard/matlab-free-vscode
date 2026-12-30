# Figures, oscilloscope et diagrammes en 0.66

> Rectificatif R2 · La durée `paint-last` mesure la sortie texte de `disp` après `runSection`. Les écarts de +36,3 % et +4,6 % ne renseignent pas sur la rotation. Les rotations R2 dans Chromium sont une série distincte. Voir les [mesures corrigées et le comparatif R3](performances-066-r3.md).

## Comparer deux champs de hauteurs

Exécuter [coupes065.m](../examples/coupes065.m) en une section. Ouvrir **Carte ΔZ**, choisir le champ de référence pour A et la perturbation gaussienne pour B. Une tolérance de 0,1 isole les 193 points sur 1 681 pour lesquels la valeur absolue de B − A dépasse strictement 0,1. La commande **Hors tolérance** grise les autres points. Le bouton **Pic |ΔZ|** ou la touche H place la sonde au centre de la bosse, ligne 21 et colonne 21, à X = Y = 0. La différence vaut 0,4. Permuter les surfaces donne −0,4.

La carte associe les valeurs négatives au bleu, les positives au rouge et le zéro à une teinte neutre. L’échelle symétrique reprend la plus grande différence absolue. La lecture chiffrée indique aussi le dépassement du seuil. Les flèches parcourent les sommets, Début et Fin rejoignent les deux extrémités. Les deux sondes et les coupes déjà ouvertes suivent le point choisi. Le biais est la moyenne des différences signées. La RMS est la racine de la moyenne de leurs carrés. Chaque sommet compte une fois, sans pondération par l’aire. Le premier maximum absolu en ordre colonne l’emporte.

**CSV des écarts** écrit tous les points en ordre colonne, même quand un masque est actif. Chaque ligne donne les indices à partir de 1, X, Y, Z de A et de B, leur différence, la tolérance et un indicateur de dépassement égal à 0 ou 1. Les nombres proviennent des doubles d’origine. Le navigateur peut réduire la carte affichée quand la grille dépasse la taille du panneau.

La [comparaison](../extension/src/SurfaceDifference.ts) exige deux surfaces ou maillages distincts de même forme. Chaque paire X, Y doit coïncider dans le même ordre. Les unités reconnues des trois axes doivent correspondre. Deux unités inconnues sont traitées comme des valeurs brutes. Vérifier la grandeur et l’échelle avant toute interprétation. La carte représente des indices de grille, y compris si le maillage est déformé. Elle accepte au maximum 8 192 lignes ou colonnes et 4 194 304 points, sans interpolation spatiale. Les écarts non finis empêchent la comparaison.

Les rotations conservent le regroupement des caméras de la [0.65](figures-065.md). Le visualiseur reporte la mise à jour des curseurs d’angle masqués jusqu’à l’ouverture du volet, compare le libellé arrondi avant de le réécrire et ne termine un glissement que pour le pointeur qui l’a engagé. Les sondes liées demandent la projection des points de chaque vue, y compris lorsque le rendu WebGL expérimental l’avait différée.

## Mesures temporelles dans le Scope

Ouvrir [feedback.mdl](../examples/feedback.mdl) et lancer la simulation. Activer **Bilan temporel**. Le calcul porte sur la fenêtre visible. La touche M passe en mode A et B. Utiliser les flèches pour déplacer B et Maj avec les flèches pour déplacer A. Le bilan conserve les deux bornes même si A sort du cadrage. La commande **CSV de l’intervalle** exporte les échantillons des voies visibles dans l’ordre chronologique. Les horodatages du bilan et du CSV restent en secondes, y compris lorsque les graduations sont en millisecondes.

Pour deux échantillons successifs de hauteurs $u$ et $v$ séparés d’une durée $h$, [le calcul](../extension/src/ScopeInterval.ts) traite le signal comme le segment dessiné entre les deux points. Sa contribution à l’intégrale est $h(u+v)/2$. Sa contribution à l’intégrale du carré est $h(u^2+uv+v^2)/3$. La division de ces deux intégrales par la durée totale donne respectivement la moyenne temporelle et le carré de la RMS temporelle. La pente affichée est celle de la sécante entre les deux bornes. Les amplitudes sont normalisées avant élévation au carré afin de traiter aussi des valeurs très grandes ou très petites.

Deux points au même instant apportent une durée nulle. Un intervalle entier de durée nulle ou une suite d’instants décroissante ne fournit aucun bilan. Une intégrale hors plage du format numérique est signalée. Le bouton **Statistiques** existant continue de donner les statistiques par échantillon. Les résultats peuvent donc différer même à pas fixe. Pour un signal discret maintenu entre deux points, le bilan linéaire peut différer de l’intégrale d’un maintien d’ordre zéro. En mode **Écart seul**, les calculs et l’export de l’intervalle portent sur les résidus.

## Inspecter les liaisons

Dans le lecteur de modèles, ouvrir **Parcourir les connexions** ou presser Espace sur un bloc. Chercher par nom, type affiché ou identifiant. Le menu de direction remonte vers les entrées, descend vers les sorties ou suit les liaisons physiques dans les deux sens. La profondeur peut être bornée à une, deux ou trois liaisons. Le sélecteur des blocs atteints donne la distance minimale et permet de repartir du bloc choisi. Refermer le volet restaure le contraste normal.

Dans l’éditeur de blocs, sélectionner un bloc puis choisir **Tout en amont** ou **Tout en aval** dans le panneau de propriétés. Le [parcours en largeur](../extension/src/SignalPath.ts) marque les branches et les retours de boucle sans modifier le modèle ni son historique. Son coût est linéaire dans le nombre de blocs et de liaisons du niveau courant. Les liaisons non résolues restent exclues. Une connexion physique indique une continuité topologique entre blocs et ne préjuge ni du sens d’un flux, ni de l’équipotentialité de leurs bornes. Ce parcours n’infère pas les dépendances internes d’un bloc ou d’un bus et ne traverse pas les frontières de sous-systèmes. Entrer dans le sous-système pour examiner son propre schéma.

## Recette reproductible

Depuis `extension`, avec Playwright, Chromium headless et esbuild, créer un dossier vide `destination`. Renseigner `MFV_TEST_OUT` avec le chemin absolu du dossier `extension/out` du VSIX portable extrait. Si nécessaire, indiquer l’exécutable Chromium par `MFV_CHROMIUM`.

```sh
node --test test/visual066.test.cjs
node test/demo065.cjs destination 066
node test/inspection066.cjs destination
node test/scope.cjs
node test/surface-refresh065.cjs chemin_vers_out destination/refresh.json
```

Les quatre pages autonomes utilisent des trames enregistrées par le moteur portable. Les outils de mesure, de navigation et d’export y restent interactifs. La page Scope superpose deux calculs enregistrés de cinq secondes au pas de 0,1 s. Les pages ne lancent pas le solveur dans le navigateur.

Le [parcours graphique](../extension/test/inspection066.cjs) contrôle notamment le signe, le seuil, les exports CSV, les flèches, une largeur de 390 pixels, la réouverture des angles synchronisés, la pente entre curseurs, les écarts entre simulations et la boucle de rétroaction. Les [tests numériques et topologiques](../extension/test/visual066.test.cjs) couvrent les temps irréguliers et répétés, les amplitudes extrêmes, les cycles et les liaisons physiques, ainsi que l’incompatibilité des grilles. Le contrôle automatique des noms accessibles dans Chromium ne qualifie ni la restitution NVDA ni les performances de l’hôte VS Code.

## Repères documentaires

Les usages étudiés comprennent les [angles de vue](https://www.mathworks.com/help/matlab/ref/view.html), les [curseurs de mesure](https://www.mathworks.com/help/simulink/ug/cursor-measurements-panel.html), les [statistiques du Scope](https://www.mathworks.com/help/simulink/ug/signal-statistics-panel.html) et le [suivi des sources et destinations](https://www.mathworks.com/help/simulink/ug/displaying-signal-sources-and-destinations.html). Ces outils sont développés indépendamment dans le visualiseur local. Les calculs et limites indiqués ici décrivent MATLAB Free. Aucune parité générale des interfaces ou des méthodes de mesure avec MathWorks n’est établie.

## Résultats de la qualification 0.66 R2

Les parcours de VS Code 1.151.1 sur Windows ont utilisé des profils isolés. Le premier lot de sorties texte de chaque profil fait partie de l’échauffement. Le tableau donne sa médiane sur trois profils et la charge relevée pendant l’essai. Le [rapport](performances-066.html) permet de consulter les profils individuels. Les variations de charge empêchent d’attribuer les écarts à une modification précise du code.

| Moteur | Version | Premier lot en ms | CPU médian en % | Mémoire libre min. en Mio |
|---|---|---:|---:|---:|
| native | 0.65.0 | 45,74 | 82,96 | 7733 |
| native | 0.66.0 | 61,8 | 100 | 5363 |
| wasm | 0.65.0 | 75,74 | 83,44 | 4806 |
| wasm | 0.66.0 | 61,08 | 92,58 | 3644 |

### Chromium 160.0.8195.19 isolé

Cinq séries appariées avec inversion de l’ordre aux séries paires. Chaque page charge le viewer du VSIX extrait et le style de sa révision. Les données générées par le moteur demandé sont vérifiées par empreinte. Les mesures vont jusqu’au rappel de la première trame. Elles excluent la création du navigateur et ne se substituent pas aux résultats du processus VS Code. Le chargement initial et le premier geste ont une seule observation par série. Les autres cas en ont 36. Les colonnes donnent les médianes de cinq percentiles en millisecondes et les variations appariées de la R3 vers la R2. Le fichier surfaces066.json conserve aussi le temps synchrone et la deuxième trame.

| Mode | Surfaces | Opération | P50 | Variation | P95 | Variation |
|---|---:|---|---|---:|---|---:|
| native | 1 | Initial | 72,8 → 48,5 | -18,2 % | — | — |
| native | 1 | Premier geste | 18,5 → 19 | +2,2 % | — | — |
| native | 1 | Rotation | 19,4 → 18,75 | 0,0 % | 20,5 → 20,15 | -1,3 % |
| native | 1 | Identique | 16,5 → 16,4 | +0,9 % | 17,65 → 17,72 | +0,6 % |
| native | 1 | Modifiée | 16,5 → 16,65 | +0,9 % | 17,93 → 17,8 | -0,6 % |
| native | 1 | Création | 16,55 → 16,65 | -0,0 % | 17,72 → 17,55 | -1,1 % |
| native | 1 | Autre grille | 16,55 → 16,6 | +0,6 % | 17,85 → 17,9 | -0,1 % |
| native | 2 | Initial | 74,5 → 79,6 | +6,8 % | — | — |
| native | 2 | Premier geste | 20,7 → 21 | -1,8 % | — | — |
| native | 2 | Rotation | 20,5 → 20,9 | +2,0 % | 21,95 → 22,73 | +1,4 % |
| native | 2 | Identique | 16,65 → 16,55 | -0,9 % | 17,92 → 17,77 | -0,4 % |
| native | 2 | Modifiée | 16,6 → 16,6 | +0,3 % | 17,7 → 17,65 | -0,7 % |
| native | 2 | Création | 16,55 → 16,55 | +0,9 % | 18 → 17,68 | -0,4 % |
| native | 2 | Autre grille | 16,55 → 16,85 | +0,9 % | 17,63 → 17,95 | -0,0 % |
| wasm | 1 | Initial | 62,5 → 68,2 | +8,2 % | — | — |
| wasm | 1 | Premier geste | 18,7 → 19,9 | +2,1 % | — | — |
| wasm | 1 | Rotation | 19,1 → 19,3 | -1,3 % | 20,7 → 20,52 | -1,7 % |
| wasm | 1 | Identique | 16,6 → 16,6 | -0,0 % | 17,63 → 17,7 | -1,1 % |
| wasm | 1 | Modifiée | 16,65 → 16,7 | +0,3 % | 17,95 → 17,72 | -0,8 % |
| wasm | 1 | Création | 16,6 → 16,55 | -0,9 % | 17,65 → 17,68 | -0,4 % |
| wasm | 1 | Autre grille | 16,85 → 16,75 | -0,6 % | 18 → 18 | -0,1 % |
| wasm | 2 | Initial | 95,3 → 68,2 | -20,2 % | — | — |
| wasm | 2 | Premier geste | 21,5 → 20,9 | -3,8 % | — | — |
| wasm | 2 | Rotation | 21,45 → 20,7 | -1,9 % | 22,9 → 22,65 | -2,6 % |
| wasm | 2 | Identique | 16,6 → 16,55 | -0,0 % | 17,6 → 17,93 | +1,1 % |
| wasm | 2 | Modifiée | 16,55 → 16,7 | +0,6 % | 17,87 → 17,77 | 0,0 % |
| wasm | 2 | Création | 16,6 → 16,7 | +0,6 % | 17,77 → 18 | +0,0 % |
| wasm | 2 | Autre grille | 16,65 → 16,6 | -0,3 % | 18 → 17,93 | -1,2 % |
