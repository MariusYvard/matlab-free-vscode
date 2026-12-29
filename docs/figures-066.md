# Figures, oscilloscope et diagrammes en 0.66

## Comparer deux champs de hauteurs

Exécuter [coupes065.m](../examples/coupes065.m) en une section. Ouvrir **Carte ΔZ**, choisir le champ de référence pour A et la perturbation gaussienne pour B. Une tolérance de 0,1 isole les 193 points sur 1 681 pour lesquels la valeur absolue de B − A dépasse strictement 0,1. La commande **Hors tolérance** grise les autres points. Le bouton **Pic |ΔZ|** ou la touche H place la sonde au centre de la bosse, ligne 21 et colonne 21, à X = Y = 0. La différence vaut 0,4. Permuter les surfaces donne −0,4.

La carte associe les valeurs négatives au bleu, les positives au rouge et le zéro à une teinte neutre. L’échelle symétrique reprend la plus grande différence absolue. La lecture chiffrée indique aussi le dépassement du seuil. Les flèches parcourent les sommets, Début et Fin rejoignent les deux extrémités. Les deux sondes et les coupes déjà ouvertes suivent le point choisi. Le biais est la moyenne des différences signées. La RMS est la racine de la moyenne de leurs carrés. Chaque sommet compte une fois, sans pondération par l’aire. Le premier maximum absolu en ordre colonne l’emporte.

**CSV des écarts** écrit tous les points en ordre colonne, même quand un masque est actif. Chaque ligne donne les indices à partir de 1, X, Y, Z de A et de B, leur différence, la tolérance et un indicateur de dépassement égal à 0 ou 1. Les nombres proviennent des doubles d’origine. Le navigateur peut réduire la carte affichée quand la grille dépasse la taille du panneau.

La [comparaison](../extension/src/SurfaceDifference.ts) exige deux surfaces ou maillages distincts de même forme. Chaque paire X, Y doit coïncider dans le même ordre. Les unités reconnues des trois axes doivent correspondre. Deux unités inconnues sont traitées comme des valeurs brutes. Vérifier la grandeur et l’échelle avant toute interprétation. La carte représente des indices de grille, y compris si le maillage est déformé. Elle accepte au maximum 8 192 lignes ou colonnes et 4 194 304 points, sans interpolation spatiale. Les écarts non finis empêchent la comparaison.

Les rotations conservent le regroupement des caméras de la [0.65](figures-065.md). Le visualiseur reporte la mise à jour des curseurs d’angle masqués jusqu’à l’ouverture du volet, compare le libellé arrondi avant de le réécrire et ne termine un glissement que pour le pointeur qui l’a engagé. Les sondes liées demandent la projection des points de chaque vue, y compris lorsque le rendu WebGL expérimental l’avait différée.

## Mesures temporelles dans le Scope

Ouvrir [feedback.mdl](../examples/feedback.mdl) et lancer la simulation. Activer **Bilan temporel**. Le calcul porte sur la fenêtre visible. La touche M passe en mode A et B. Utiliser les flèches pour déplacer B et Maj avec les flèches pour déplacer A. Le bilan conserve les deux bornes même si A sort du cadrage. La commande **CSV de l’intervalle** exporte les échantillons des voies visibles dans l’ordre chronologique. Les horodatages du bilan et du CSV restent en secondes, y compris lorsque les graduations sont en millisecondes.

Pour deux échantillons successifs de hauteurs (u) et (v) séparés d’une durée (h), [le calcul](../extension/src/ScopeInterval.ts) traite le signal comme le segment dessiné entre les deux points. Sa contribution à l’intégrale est (h(u+v)/2). Sa contribution à l’intégrale du carré est (h(u^2+uv+v^2)/3). La division de ces deux intégrales par la durée totale donne respectivement la moyenne temporelle et le carré de la RMS temporelle. La pente affichée est celle de la sécante entre les deux bornes. Les amplitudes sont normalisées avant élévation au carré afin de traiter aussi des valeurs très grandes ou très petites.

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
