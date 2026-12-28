# Figures et mesures scientifiques 0.65

## Comparer deux surfaces en un point

Exécuter [coupes065.m](../examples/coupes065.m) en une section dans VS Code. Sur les deux grilles de 41 × 41 points, le champ de droite ajoute une bosse gaussienne au champ de gauche. Les deux palettes et les deux échelles de hauteur restent indépendantes.

1. Activer **Synchroniser** pour lier les caméras, puis **Sondes** pour lier les mesures. Les deux commandes peuvent fonctionner séparément.
2. Choisir **Coupe** sur chaque vue. Déplacer le curseur de la première jusqu'à la ligne 21 et cliquer au centre du profil. La sonde de droite indique **ΔZ source 0,4**, soit la hauteur de droite moins celle de gauche au point X = 0, Y = 0. En changeant de source, on inverse le signe de cet écart.
3. Choisir **Colonne** pour lire la coupe orthogonale. L’abscisse du profil est l’indice dans la coupe. La hauteur du profil suit les extrema locaux indiqués à droite du curseur. Il faut lire les valeurs pour comparer deux amplitudes. **CSV** exporte tous les échantillons de la coupe avec ligne, colonne, X, Y et Z en précision d’origine.
4. Dans la vue 3D, **H** et **B** recherchent le maximum et le minimum de Z sur l’ensemble de la série. En cas d’égalité, le premier indice en ordre colonne l’emporte. Les crochets parcourent les sommets, Maj avec les crochets change de colonne sur la même ligne. Entrée fixe un repère A local. Les écarts à A et à la surface source ont deux libellés différents.
5. Les flèches tournent la caméra. Maj et les flèches déplacent la vue. Les touches + et − règlent le zoom. La touche 0 rétablit le cadrage initial. Chaque surface propose trois palettes, Océan, Chaleur et Glacier. L’échelle de couleur couvre les valeurs de Z de cette surface. Les commandes de maillage et de couleur sont indépendantes.

La liaison des [sondes et coupes](../extension/src/ScientificInspection.ts) demande la même taille, les mêmes coordonnées X et Y dans le même ordre et les mêmes unités reconnues sur ces axes. Aucune interpolation. L’écart de hauteur demande aussi la même unité Z détectée. Deux axes sans unité reconnue sont comparés comme des valeurs brutes. Vérifier la compatibilité physique des grandeurs. Une surface déformée reste parcourue selon ses indices. Les valeurs sont lues dans les doubles originaux, même en mode WebGL expérimental. Les exports utilisent le flux CSV commun à l’extension.

## Matrices et diagrammes

Dans une carte produite par `imagesc` ou `heatmap`, survoler une cellule ou parcourir la matrice avec les flèches. Début et Fin rejoignent les deux extrémités, H et B les extrema. Le bouton CSV exporte les indices à partir de 1 et les valeurs en ordre colonne. La sélection respecte l’ordre visuel du SVG, différent de l’ordre des données. Les courbes de niveau restent distinctes de cet inspecteur.

Dans la vue d’un modèle, survoler un bloc ou utiliser Tab pour lire ses paramètres dans la zone de statut du diagramme, y compris sur les petits schémas. La description réutilise les attributs importés. Elle ne modifie ni les équations ni la simulation.

## Réaffichage et invalidation

La première 0.65 de travail, révision `e9d2894`, remplaçait toute la galerie au moindre changement de X ou Y. Cette décision supprimait les canevas, les contrôles et les observateurs de taille, y compris ceux des figures restées identiques. Une modification de Z avec de nouvelles limites affichées pouvait aussi provoquer ce remplacement. Les résultats des deux séries initiales restent disponibles dans la [section historique](#historique-des-paquets-e9d2894).

La correction sépare la [mise à jour des coordonnées](../extension/src/SurfaceFrame.ts) de la [gestion des vues](../extension/src/viewer.ts). Le chemin rapide concerne une galerie composée exclusivement de surfaces ou de maillages rectangulaires, avec un tampon de données de 2 Mio au maximum. Chaque axe est conservé dans un tableau indépendant pour qu’une modification du tampon d’entrée entre deux messages ne change pas la scène publiée.

| Changement | Traitement |
|---|---|
| Même forme, mêmes données, caméra au repos | Comparaison exacte des échantillons, signes des zéros compris. Aucun nouveau tracé. |
| X ou Y modifié, même nombre de lignes et colonnes | Nouvelle plage et renormalisation de tout axe modifié, même si un seul sommet change. Les faces gardent leurs quatre indices et leur couleur. Le moteur reprojette tous les points de la surface concernée et trie les faces selon leur nouvelle profondeur. |
| Z modifié | Même mise à jour des coordonnées, puis calcul des couleurs à partir des quatre hauteurs. La légende de couleur et les limites des axes suivent les nouvelles valeurs. |
| Rotation, déplacement ou zoom avant réexécution | Retour au cadrage initial, suppression de la sonde transitoire et annulation de tout tracé en attente. L’ordre de profondeur reste valable lors d’un zoom ou d’une translation sans rotation ni changement de coordonnées. |
| Changement de dimensions, de titre, de légende d’axe, de disposition ou de type de vue | Reconstruction complète. Modifier un réglage, activer une liaison ou épingler une mesure invalide également la scène réutilisable. |

L’affichage met à jour les champs des angles quand ils changent. Deux faces consécutives de même couleur évitent une réaffectation du style Canvas, tout en conservant leurs tracés et leur ordre. Le rendu ne remplace aucun échantillon par une approximation. Le changement de coordonnées d’un maillage de forme stable et la reconstruction après un changement de dimensions sont deux scénarios distincts.

## Contrôles reproductibles

Dans le dossier `extension`, utiliser Playwright et Chromium installés séparément. Chaque argument de moteur désigne le sous-dossier `extension/out` d’un VSIX de confiance extrait. Sélectionner la version portable pour `MFV_TEST_OUT` lors de la génération des démonstrations. La variable `MFV_CHROMIUM` peut préciser le chemin de l’exécutable headless. Créer le dossier destination avant de lancer les commandes.

```sh
node test/demo065.cjs destination
node test/inspection065.cjs destination
node test/surface-refresh065.cjs wasm065 destination/refresh.json
node test/surfaces065.cjs destination wasm064 win064 wasm065 win065
```

Le [générateur](../extension/test/demo065.cjs) produit quatre pages hors ligne à partir des réponses du moteur. La page Coupes active les sondes, les caméras liées et les deux profils pour montrer la comparaison dès l’ouverture. Dans l’extension, ces commandes restent optionnelles. L’oscilloscope compare deux simulations préenregistrées de `feedback.mdl`. Les démos de figures et de Scope ne recalculent aucun script dans le navigateur.

Le [parcours automatisé](../extension/test/inspection065.cjs) vérifie les palettes Canvas et leur retour à l’image initiale, les deux caméras, la coupe, le changement de direction, le CSV, la différence de 0,4, la navigation clavier et le panneau de 390 pixels. Il injecte aussi des trames synthétiques pour contrôler une grille incompatible, un tampon modifié en place, le retour après rotation déjà peinte ou encore en attente, l’invalidation sur modification de réglage et les indices d’une matrice rectangulaire. La démo des coupes active des réglages dès réception. Un premier essai d’invalidation dans cette page a donc déclenché une reconstruction. Le test des trames isolées utilise désormais la page de figures sans activation automatique.

Le [contrôle de fidélité](../extension/test/surface-refresh065.cjs) réutilise le même tampon mutable sur des grilles 2 × 9, 7 × 4 et 33 × 41. Il vérifie une surface et un maillage après rotation et zoom, notamment avec extrema nouveaux, axes constants, coordonnées déformées et sommets superposés. Pour chaque changement, une seconde réception après épinglage force une reconstruction complète. Les quatre composantes de chaque pixel et les libellés de limites doivent correspondre exactement. Les changements de titre et de dimensions doivent remplacer les canevas. Ce test contrôle l’image en mémoire dans Chromium. Il ne mesure pas le délai d’affichage.

## Choix de conception

Les comportements de [liaison de propriétés](https://www.mathworks.com/help/matlab/ref/linkprop.html), de [lecture des données](https://www.mathworks.com/help/matlab/ref/datacursormode.html) et de [palettes](https://www.mathworks.com/help/matlab/ref/colormap.html) servent de repères ergonomiques. Ces commandes visuelles ne constituent pas une implémentation générale des API MATLAB correspondantes. [Plotly.js](https://github.com/plotly/plotly.js) et [Three.js](https://github.com/mrdoob/three.js) proposent des rendus sous licence MIT. Cette itération conserve les moteurs Canvas et WebGL 2 déjà embarqués et la même trame binaire. Les deux palettes supplémentaires partagent leurs tables interpolées et leurs 256 niveaux entre Canvas et WebGL. La recette automatisée de couleur décrite ici couvre Canvas.

## Rapports de rendu

Le [banc de surfaces](../extension/test/surfaces065.cjs) décode les mêmes scripts avec chacun des deux moteurs puis exige les mêmes empreintes des données entre versions. Il ouvre un contexte Chromium hors ligne par scénario. Le passage 1 exécute le portable puis le natif, chaque fois en commençant par la 0.64. Le passage 2 inverse les deux ordres, le passage 3 reprend le premier. Le script contrôle le moteur et conserve les empreintes des exécutables, workers, visualiseurs, styles et données. L’horloge de rendu démarre après calcul et transfert des valeurs. Le HTML de test utilise le style de chaque révision et un pont local en place de l’hôte VS Code.

Chaque série comprend 36 observations brutes. Les tableaux retiennent les 31 dernières comme en 0.64. Les mesures de la première réception et du premier geste ont une seule observation par passage, d’où les seules médianes et pointes sur trois passages. Le premier geste intervient après les réaffichages. Le banc compare une et deux surfaces et contrôle la rotation de chaque image et l’accord des angles. Les délais « 1 RAF » et « 2 RAF » s’arrêtent au premier et au deuxième rappel de rafraîchissement. Ces rappels ne datent pas la présentation physique de l’image. Pour une rotation, le temps synchrone ne comprend que la remise de la commande, le tracé est différé.

Le premier candidat local réutilisait une surface seulement avant toute interaction. Les trois comparaisons du 28 décembre 2026 à 09 h 40 sur Intel Core Ultra 7 258V ont isolé un défaut. En une vue après simple survol, le P95 synchrone augmentait de 21,7 % en portable et de 20,1 % en Windows natif. Le déplacement du pointeur supprimait le droit de réutiliser la scène sans changer les données. Le survol figure donc toujours dans le banc final, avec un cas distinct de changement de X. Celui-ci forçait la reconstruction dans les premiers paquets. Les premières mesures ont utilisé les moteurs 0.64 dans les deux bras pour isoler le visualiseur. Le taux d’activité moyen sur chaque passage variait de 73 à 89 % et la mémoire libre de départ de 1,9 à 3,7 Gio. Les données intermédiaires sont conservées séparément.

## Historique des paquets e9d2894

Les données de calcul des quatre pages ont été régénérées depuis le VSIX portable de [la révision e9d2894](https://github.com/MariusYvard/matlab-free-vscode/commit/e9d28943fb3b4edfd79db3b451d3c04f699541fe). L’égalité des pages contrôlées avant cette révision et de celles de cette révision a été vérifiée octet par octet en neutralisant uniquement le nonce de sécurité aléatoire du document. La vérification inclut les données, le style et le code des vues. Les captures portent sur ces mêmes vues en Chromium headless 160.0.8195.19 à 1 440 × 900. Le parcours des deux coupes confirme ΔZ = 0,4 au point (21, 21). Les deux exports contrôlés sont la colonne centrale de 41 sommets et une matrice de deux lignes sur trois colonnes. Un contrôle supplémentaire des trois palettes en WebGL 2 logiciel SwiftShader donne trois empreintes d’image distinctes et reproduit exactement l’empreinte initiale au retour à Océan. Aucune conclusion sur un GPU matériel à partir de cette vérification.

Dans l’arbre d’accessibilité Chromium, les boutons, listes, cases, commutateurs et curseurs examinés possèdent un nom accessible. Les 161 occurrences se répartissent en 70 sur les figures 3D, 27 sur les mesures 2D, 17 sur le Scope et 47 sur les coupes. Le périmètre a changé depuis les 109 observations de la 0.64. Ces occurrences peuvent répéter une même commande. NVDA n’a pas été trouvé à son emplacement usuel et aucune restitution vocale n’a été vérifiée.

### Première série de trois comparaisons

Le 28 décembre 2026 à 10 h 28, sous Windows, le banc Playwright sur les VSIX 0.64.0 et 0.65.0 a confirmé les deux moteurs réels et l’égalité des trames entre versions. Sur une surface, au P95 du traitement synchrone, la réémission du même résultat baisse de 95,3 % en portable et de 96,6 % avec les données natives. Après survol, les baisses sont de 95,0 % et 95,4 %. En variant un Z intérieur, elles atteignent 57,3 % et 55,1 %. Cela réduit du travail dans la vue. L’économie de temps jusqu’au second rappel de rafraîchissement est bien moindre. Quand les X changent et forcent une reconstruction complète, le P95 synchrone augmente de 2,8 % et 6,9 % en vue simple, de 3,4 % et 32,5 % en vue double.

La charge moyenne estimée par passage atteint 67 à 88 % et la mémoire libre au début de chaque passage varie de 1,6 à 2,6 Gio. Trois pointes de plus d’une seconde pendant les changements de Z sont conservées. En portable 0.65, une mesure de 5 597,2 ms atteint le premier rappel en 17 ms. En natif 0.64 sur deux vues, une mesure de 13 044 ms atteint le premier rappel en 18,9 ms. En natif 0.65 sur deux vues, une mesure de 4 092,3 ms atteint le premier rappel en 4 088,4 ms. Les gestionnaires synchrones prennent respectivement 1,9, 7,2 et 4 ms. Les pointes surviennent donc après ce traitement. Leur cause système exacte reste indéterminée. Le dernier passage a débuté à 10 h 32 min 39 s et le fichier final a été écrit à 14 h 14 min 14 s. Les compteurs CPU donnent l’équivalent de 36,8 s par cœur pour ce passage. Cette discontinuité de l’horloge murale limite la portée des conclusions.


### Contre-épreuve sur trois passages supplémentaires

Le second groupe a démarré à 14 h 37. Les douze empreintes de lots (moteur, worker, visualiseur, style et données) concordent avec celles des douze lots correspondants du matin. La charge estimée sur chaque passage varie de 60 à 77 % avec 3,4 à 6 Gio disponibles au début de chaque passage. Le maximum de deux rappels, échauffements compris, descend à 351 ms sur la 0.64 portable après survol en vue double. Les pointes de plusieurs secondes n’ont pas été reproduites.

| Scénario | Vues | P95 synchrone en portable, ms | Écart apparié | P95 synchrone en Windows, ms | Écart apparié |
|---|---:|---:|---:|---:|---:|
| Même trame | 1 | 7,80 → 0,25 | −97,2 % | 7,85 → 0,30 | −96,2 % |
| Même trame | 2 | 12,10 → 0,40 | −97,1 % | 12,40 → 0,30 | −97,4 % |
| Après survol | 1 | 7,40 → 0,40 | −94,8 % | 7,25 → 0,40 | −95,2 % |
| Après survol | 2 | 16,95 → 0,50 | −96,7 % | 12,30 → 0,40 | −96,9 % |
| Z modifié | 1 | 7,70 → 3,60 | −51,2 % | 7,35 → 3,45 | −52,2 % |
| Z modifié | 2 | 12,00 → 3,70 | −68,9 % | 11,85 → 3,95 | −67,2 % |
| Nouvelle grille XY | 1 | 7,65 → 8,35 | +11,4 % | 7,45 → 7,90 | +9,4 % |
| Nouvelle grille XY | 2 | 11,65 → 12,60 | +8,2 % | 12,15 → 12,50 | +0,8 % |

Les durées sont les médianes des centiles par version, 0.64 puis 0.65 sur la révision e9d2894. Les pourcentages sont les médianes des variations relatives calculées par paire. La différence de deux médianes ne reproduit donc pas nécessairement le pourcentage.

**Résultat pour la création de surface.** Le coût de réception en série de la même trame, scénario répété en 0.64, baisse avec les deux moteurs. Les changements de Z sur une grille stable bénéficient aussi du travail évité. La première réception en vue simple donne des médianes synchrones de 60,9 → 48,1 ms en portable et 56,1 → 55,7 ms en natif sur cette seconde série. Avec trois premières réceptions par version et par moteur, on ne peut pas garantir un gain de démarrage. Changer les X ou les Y exige une reconstruction qui reste plus coûteuse dans les deux séries. L’optimisation de réception ne couvre donc pas tous les modes de création.

**Résultat de navigation.** En double vue, le premier geste atteint le second rappel en 32,8 → 33,3 ms et 33,5 → 32,9 ms en médiane, respectivement en portable et Windows. Sur les rotations suivantes, le P95 apparié au second rappel augmente de 6,5 % et 2,4 %. Les deux caméras restent synchronisées. La prochaine optimisation devrait isoler le coût de la construction du DOM et des contrôles, puis celui du tri et du tracé simultané des deux maillages. Le banc utilise Chromium isolé sous Windows. Il ne prouve ni le délai en hôte VS Code complet, ni les performances de la vue sur d’autres systèmes.

### Détail des mesures

Les deux tableaux donnent les temps en millisecondes avec les maxima observés sur les séries retenues. Les données brutes incluent les cinq échauffements, les trois pointes, les horodatages et les compteurs d’activité CPU de début et fin. Les deux séries restent séparées.

<details>
<summary>Groupe du matin</summary>

| Moteur des données | Vues | Scénario | P50 | P90 | P95 | P99 | Max | Δ P95 |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| WASM | 1 | Première réception · traitement | 45,20 → 54,60 | — | — | — | 109,60 → 57,20 | — |
| WASM | 1 | Première réception · 1 RAF | 52,50 → 67,10 | — | — | — | 133,80 → 70,20 | — |
| WASM | 1 | Première réception · 2 RAF | 67,30 → 81,70 | — | — | — | 139,90 → 83,20 | — |
| WASM | 1 | Après survol · traitement | 5,70 → 0,20 | 6,80 → 0,30 | 7,00 → 0,35 | 7,21 → 0,40 | 7,80 → 0,50 | -95,0 % |
| WASM | 1 | Après survol · 1 RAF | 16,90 → 16,80 | 18,20 → 17,70 | 20,90 → 18,00 | 24,06 → 18,24 | 25,20 → 18,70 | -13,9 % |
| WASM | 1 | Après survol · 2 RAF | 33,10 → 33,30 | 34,10 → 34,10 | 34,20 → 34,25 | 34,41 → 34,47 | 34,90 → 34,80 | -0,4 % |
| WASM | 1 | Nouvelle grille · traitement | 5,80 → 5,50 | 6,80 → 7,10 | 7,05 → 7,25 | 7,59 → 7,47 | 8,40 → 10,10 | +2,8 % |
| WASM | 1 | Nouvelle grille · 1 RAF | 17,00 → 16,70 | 18,00 → 23,10 | 21,35 → 23,55 | 25,28 → 29,43 | 27,90 → 33,30 | +10,6 % |
| WASM | 1 | Nouvelle grille · 2 RAF | 33,10 → 33,30 | 34,10 → 34,20 | 34,20 → 34,50 | 34,69 → 34,91 | 36,40 → 50,10 | +0,3 % |
| WASM | 1 | Même trame · traitement | 5,20 → 0,20 | 7,10 → 0,30 | 7,40 → 0,35 | 8,03 → 0,40 | 9,80 → 0,40 | -95,3 % |
| WASM | 1 | Même trame · 1 RAF | 17,00 → 16,70 | 19,00 → 17,80 | 21,00 → 18,00 | 28,29 → 18,08 | 36,50 → 18,20 | -15,7 % |
| WASM | 1 | Même trame · 2 RAF | 33,00 → 33,20 | 34,10 → 34,20 | 34,50 → 34,30 | 43,34 → 34,51 | 49,10 → 35,30 | -0,1 % |
| WASM | 1 | Z modifié · traitement | 5,50 → 2,40 | 6,80 → 3,00 | 7,15 → 3,10 | 7,27 → 3,34 | 9,40 → 4,50 | -57,3 % |
| WASM | 1 | Z modifié · 1 RAF | 16,80 → 16,90 | 19,60 → 17,40 | 21,45 → 17,90 | 25,21 → 18,00 | 27,20 → 18,20 | -16,6 % |
| WASM | 1 | Z modifié · 2 RAF | 33,40 → 33,30 | 34,20 → 34,00 | 34,45 → 34,40 | 34,50 → 34,77 | 40,00 → 5597,20 | -0,1 % |
| WASM | 1 | Premier geste · traitement | 0,40 → 0,40 | — | — | — | 0,60 → 0,70 | — |
| WASM | 1 | Premier geste · 1 RAF | 17,50 → 19,50 | — | — | — | 18,80 → 20,70 | — |
| WASM | 1 | Premier geste · 2 RAF | 32,80 → 32,10 | — | — | — | 33,60 → 34,20 | — |
| WASM | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,25 → 0,20 | 0,30 → 0,20 | 0,30 → 0,30 | -20,0 % |
| WASM | 1 | Rotations · 1 RAF | 18,90 → 19,10 | 20,10 → 19,90 | 20,10 → 20,30 | 20,17 → 20,68 | 20,90 → 21,40 | +2,0 % |
| WASM | 1 | Rotations · 2 RAF | 33,40 → 33,50 | 34,00 → 34,00 | 34,25 → 34,40 | 34,44 → 34,84 | 34,80 → 35,00 | -0,6 % |
| WASM | 2 | Première réception · traitement | 63,60 → 63,70 | — | — | — | 71,40 → 75,40 | — |
| WASM | 2 | Première réception · 1 RAF | 77,50 → 79,10 | — | — | — | 86,60 → 89,40 | — |
| WASM | 2 | Première réception · 2 RAF | 87,40 → 84,20 | — | — | — | 91,30 → 100,40 | — |
| WASM | 2 | Après survol · traitement | 8,70 → 0,30 | 11,10 → 0,40 | 11,55 → 0,40 | 12,02 → 0,47 | 13,70 → 0,50 | -96,5 % |
| WASM | 2 | Après survol · 1 RAF | 21,20 → 16,90 | 27,30 → 17,20 | 28,00 → 17,65 | 29,22 → 17,97 | 31,80 → 18,10 | -37,0 % |
| WASM | 2 | Après survol · 2 RAF | 33,40 → 33,10 | 34,80 → 34,10 | 35,65 → 34,20 | 39,39 → 34,41 | 49,70 → 34,60 | -4,1 % |
| WASM | 2 | Nouvelle grille · traitement | 10,10 → 9,00 | 11,70 → 12,00 | 12,00 → 12,95 | 13,79 → 13,85 | 18,90 → 15,30 | +3,4 % |
| WASM | 2 | Nouvelle grille · 1 RAF | 26,00 → 20,30 | 28,80 → 27,90 | 29,70 → 28,15 | 31,61 → 28,92 | 32,50 → 33,90 | -3,7 % |
| WASM | 2 | Nouvelle grille · 2 RAF | 33,90 → 33,70 | 40,80 → 36,60 | 42,20 → 39,25 | 47,28 → 41,99 | 51,50 → 49,00 | -7,0 % |
| WASM | 2 | Même trame · traitement | 10,10 → 0,20 | 11,90 → 0,30 | 12,20 → 0,30 | 13,07 → 0,37 | 15,30 → 0,50 | -97,5 % |
| WASM | 2 | Même trame · 1 RAF | 25,30 → 16,50 | 27,60 → 17,40 | 29,15 → 17,90 | 30,40 → 18,04 | 30,80 → 18,10 | -39,8 % |
| WASM | 2 | Même trame · 2 RAF | 33,20 → 33,50 | 36,10 → 34,10 | 37,80 → 34,30 | 47,66 → 34,37 | 52,70 → 34,90 | -9,2 % |
| WASM | 2 | Z modifié · traitement | 8,90 → 2,60 | 10,80 → 3,70 | 11,25 → 3,85 | 11,84 → 4,07 | 13,00 → 4,30 | -67,5 % |
| WASM | 2 | Z modifié · 1 RAF | 22,50 → 16,80 | 25,80 → 17,80 | 26,60 → 17,85 | 27,57 → 18,04 | 30,00 → 18,30 | -33,6 % |
| WASM | 2 | Z modifié · 2 RAF | 33,10 → 33,30 | 35,00 → 34,00 | 35,85 → 34,20 | 38,92 → 34,69 | 43,50 → 34,90 | -4,6 % |
| WASM | 2 | Premier geste · traitement | 0,40 → 0,70 | — | — | — | 0,60 → 0,90 | — |
| WASM | 2 | Premier geste · 1 RAF | 21,60 → 21,00 | — | — | — | 21,80 → 22,10 | — |
| WASM | 2 | Premier geste · 2 RAF | 33,30 → 32,60 | — | — | — | 34,10 → 33,50 | — |
| WASM | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,30 → 0,25 | 0,30 → 0,37 | 0,30 → 0,40 | -0,0 % |
| WASM | 2 | Rotations · 1 RAF | 21,20 → 21,30 | 22,40 → 23,00 | 22,70 → 23,15 | 23,28 → 23,34 | 23,80 → 26,40 | +2,0 % |
| WASM | 2 | Rotations · 2 RAF | 33,60 → 33,70 | 35,10 → 34,90 | 35,90 → 36,15 | 36,84 → 38,98 | 37,60 → 68,60 | +3,9 % |
| Windows | 1 | Première réception · traitement | 48,00 → 46,70 | — | — | — | 63,90 → 63,10 | — |
| Windows | 1 | Première réception · 1 RAF | 55,90 → 59,00 | — | — | — | 71,80 → 75,20 | — |
| Windows | 1 | Première réception · 2 RAF | 67,70 → 66,90 | — | — | — | 83,20 → 78,80 | — |
| Windows | 1 | Après survol · traitement | 5,10 → 0,20 | 6,30 → 0,30 | 6,70 → 0,40 | 7,83 → 0,40 | 10,50 → 0,60 | -95,4 % |
| Windows | 1 | Après survol · 1 RAF | 17,00 → 16,70 | 22,40 → 17,70 | 24,35 → 17,85 | 25,75 → 18,07 | 26,20 → 18,10 | -26,9 % |
| Windows | 1 | Après survol · 2 RAF | 33,10 → 33,40 | 34,10 → 34,20 | 34,20 → 34,25 | 34,69 → 34,65 | 37,20 → 34,80 | +0,1 % |
| Windows | 1 | Nouvelle grille · traitement | 6,00 → 6,50 | 7,20 → 7,70 | 7,25 → 8,05 | 8,51 → 8,66 | 13,80 → 30,80 | +6,9 % |
| Windows | 1 | Nouvelle grille · 1 RAF | 17,40 → 17,10 | 19,00 → 17,80 | 23,80 → 17,95 | 25,21 → 23,60 | 33,90 → 108,60 | -24,6 % |
| Windows | 1 | Nouvelle grille · 2 RAF | 33,40 → 33,50 | 34,40 → 34,30 | 34,90 → 34,45 | 35,66 → 38,03 | 51,30 → 186,30 | +0,3 % |
| Windows | 1 | Même trame · traitement | 5,50 → 0,10 | 6,80 → 0,20 | 7,45 → 0,25 | 7,81 → 0,30 | 8,10 → 0,50 | -96,6 % |
| Windows | 1 | Même trame · 1 RAF | 16,90 → 16,60 | 19,70 → 17,20 | 23,95 → 17,80 | 33,43 → 17,90 | 38,60 → 18,00 | -25,5 % |
| Windows | 1 | Même trame · 2 RAF | 33,50 → 33,40 | 34,50 → 34,00 | 34,95 → 34,15 | 37,95 → 34,41 | 40,90 → 35,00 | -1,9 % |
| Windows | 1 | Z modifié · traitement | 4,80 → 2,10 | 6,50 → 2,90 | 6,90 → 3,10 | 7,17 → 3,45 | 8,10 → 4,00 | -55,1 % |
| Windows | 1 | Z modifié · 1 RAF | 16,80 → 16,60 | 21,60 → 17,60 | 22,75 → 17,95 | 24,69 → 18,17 | 26,40 → 18,30 | -21,1 % |
| Windows | 1 | Z modifié · 2 RAF | 33,20 → 33,30 | 34,00 → 34,20 | 34,25 → 34,55 | 34,69 → 34,77 | 34,90 → 35,10 | +0,9 % |
| Windows | 1 | Premier geste · traitement | 0,30 → 0,40 | — | — | — | 0,40 → 0,50 | — |
| Windows | 1 | Premier geste · 1 RAF | 19,60 → 20,00 | — | — | — | 20,60 → 21,20 | — |
| Windows | 1 | Premier geste · 2 RAF | 33,50 → 33,70 | — | — | — | 33,90 → 33,80 | — |
| Windows | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,34 → 0,27 | 0,70 → 0,30 | -0,0 % |
| Windows | 1 | Rotations · 1 RAF | 19,20 → 18,60 | 20,10 → 19,60 | 20,45 → 20,20 | 20,78 → 21,13 | 21,40 → 95,30 | -3,7 % |
| Windows | 1 | Rotations · 2 RAF | 33,30 → 33,20 | 34,40 → 34,10 | 34,50 → 34,40 | 35,04 → 34,74 | 54,90 → 112,30 | -0,3 % |
| Windows | 2 | Première réception · traitement | 65,00 → 71,50 | — | — | — | 101,80 → 80,40 | — |
| Windows | 2 | Première réception · 1 RAF | 79,50 → 83,50 | — | — | — | 114,30 → 100,90 | — |
| Windows | 2 | Première réception · 2 RAF | 93,10 → 91,40 | — | — | — | 132,10 → 108,50 | — |
| Windows | 2 | Après survol · traitement | 9,00 → 0,30 | 11,10 → 0,40 | 13,00 → 0,45 | 13,99 → 0,50 | 17,90 → 0,60 | -96,5 % |
| Windows | 2 | Après survol · 1 RAF | 20,70 → 16,80 | 29,20 → 17,60 | 31,20 → 17,90 | 32,54 → 18,00 | 63,70 → 18,30 | -42,3 % |
| Windows | 2 | Après survol · 2 RAF | 33,50 → 33,30 | 35,60 → 34,10 | 37,90 → 34,50 | 45,56 → 34,87 | 67,50 → 35,10 | -8,7 % |
| Windows | 2 | Nouvelle grille · traitement | 8,60 → 9,50 | 10,80 → 12,10 | 11,55 → 13,80 | 11,95 → 14,39 | 30,90 → 20,40 | +32,5 % |
| Windows | 2 | Nouvelle grille · 1 RAF | 20,50 → 23,90 | 27,40 → 28,70 | 27,80 → 31,75 | 29,12 → 32,55 | 48,30 → 36,80 | +14,2 % |
| Windows | 2 | Nouvelle grille · 2 RAF | 33,50 → 33,50 | 34,90 → 39,80 | 35,80 → 49,60 | 41,26 → 51,05 | 66,50 → 51,50 | +39,1 % |
| Windows | 2 | Même trame · traitement | 9,70 → 0,20 | 11,00 → 0,30 | 11,50 → 0,30 | 12,68 → 0,30 | 36,20 → 0,50 | -97,3 % |
| Windows | 2 | Même trame · 1 RAF | 23,40 → 16,60 | 26,00 → 17,60 | 26,85 → 17,95 | 28,00 → 18,07 | 66,90 → 18,20 | -34,5 % |
| Windows | 2 | Même trame · 2 RAF | 33,50 → 33,30 | 36,10 → 34,00 | 36,95 → 34,15 | 39,99 → 34,90 | 221,70 → 35,20 | -7,6 % |
| Windows | 2 | Z modifié · traitement | 8,90 → 2,40 | 12,30 → 3,60 | 12,55 → 3,90 | 12,95 → 4,42 | 13,60 → 5,90 | -66,3 % |
| Windows | 2 | Z modifié · 1 RAF | 22,60 → 16,60 | 29,10 → 17,60 | 30,50 → 17,65 | 32,55 → 17,91 | 33,00 → 4088,40 | -40,5 % |
| Windows | 2 | Z modifié · 2 RAF | 33,80 → 33,30 | 43,30 → 34,20 | 46,55 → 34,25 | 50,61 → 34,69 | 13044,00 → 4092,30 | -25,2 % |
| Windows | 2 | Premier geste · traitement | 0,40 → 0,40 | — | — | — | 0,40 → 0,70 | — |
| Windows | 2 | Premier geste · 1 RAF | 20,80 → 20,50 | — | — | — | 21,70 → 22,80 | — |
| Windows | 2 | Premier geste · 2 RAF | 32,90 → 32,70 | — | — | — | 33,80 → 33,90 | — |
| Windows | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,20 | 0,30 → 0,40 | +25,0 % |
| Windows | 2 | Rotations · 1 RAF | 21,00 → 20,80 | 22,70 → 22,90 | 22,90 → 23,15 | 23,28 → 23,55 | 25,20 → 26,60 | +2,5 % |
| Windows | 2 | Rotations · 2 RAF | 33,80 → 33,40 | 36,60 → 36,10 | 37,25 → 36,15 | 37,47 → 39,47 | 40,20 → 50,30 | +2,4 % |

</details>

<details>
<summary>Contre-épreuve de l’après-midi</summary>

| Moteur des données | Vues | Scénario | P50 | P90 | P95 | P99 | Max | Δ P95 |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| WASM | 1 | Première réception · traitement | 60,90 → 48,10 | — | — | — | 140,50 → 84,00 | — |
| WASM | 1 | Première réception · 1 RAF | 71,20 → 59,40 | — | — | — | 174,40 → 98,70 | — |
| WASM | 1 | Première réception · 2 RAF | 79,00 → 66,60 | — | — | — | 185,20 → 103,20 | — |
| WASM | 1 | Après survol · traitement | 6,00 → 0,20 | 7,20 → 0,30 | 7,40 → 0,40 | 7,54 → 0,47 | 8,90 → 0,50 | -94,8 % |
| WASM | 1 | Après survol · 1 RAF | 16,90 → 16,80 | 18,80 → 17,60 | 21,90 → 17,60 | 25,58 → 17,92 | 26,90 → 18,50 | -18,9 % |
| WASM | 1 | Après survol · 2 RAF | 33,70 → 33,40 | 34,40 → 34,20 | 34,45 → 34,35 | 35,14 → 34,80 | 39,00 → 35,20 | +0,3 % |
| WASM | 1 | Nouvelle grille · traitement | 5,70 → 6,30 | 7,30 → 8,10 | 7,65 → 8,35 | 8,11 → 8,92 | 9,60 → 11,50 | +11,4 % |
| WASM | 1 | Nouvelle grille · 1 RAF | 16,90 → 17,00 | 21,10 → 22,00 | 22,60 → 23,75 | 25,19 → 23,94 | 27,20 → 29,00 | +2,2 % |
| WASM | 1 | Nouvelle grille · 2 RAF | 33,50 → 33,30 | 34,40 → 34,30 | 34,65 → 34,85 | 34,87 → 39,27 | 37,40 → 49,40 | +1,8 % |
| WASM | 1 | Même trame · traitement | 6,40 → 0,20 | 7,40 → 0,20 | 7,80 → 0,25 | 9,39 → 0,37 | 13,20 → 0,50 | -97,2 % |
| WASM | 1 | Même trame · 1 RAF | 17,50 → 16,70 | 19,00 → 17,70 | 24,70 → 17,90 | 31,49 → 18,14 | 34,10 → 18,50 | -27,1 % |
| WASM | 1 | Même trame · 2 RAF | 33,30 → 33,30 | 34,50 → 34,20 | 40,60 → 34,20 | 48,82 → 34,48 | 58,80 → 34,80 | -15,8 % |
| WASM | 1 | Z modifié · traitement | 4,90 → 2,70 | 7,40 → 3,40 | 7,70 → 3,60 | 8,46 → 3,67 | 9,10 → 5,10 | -51,2 % |
| WASM | 1 | Z modifié · 1 RAF | 17,10 → 16,60 | 20,40 → 17,60 | 21,75 → 17,85 | 23,99 → 18,17 | 24,50 → 33,60 | -16,8 % |
| WASM | 1 | Z modifié · 2 RAF | 33,30 → 33,40 | 34,00 → 34,20 | 34,50 → 34,45 | 34,70 → 34,91 | 41,00 → 50,70 | +0,1 % |
| WASM | 1 | Premier geste · traitement | 0,30 → 0,60 | — | — | — | 0,60 → 0,80 | — |
| WASM | 1 | Premier geste · 1 RAF | 19,10 → 19,60 | — | — | — | 19,90 → 21,00 | — |
| WASM | 1 | Premier geste · 2 RAF | 32,80 → 33,30 | — | — | — | 34,00 → 33,50 | — |
| WASM | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,27 → 0,27 | 0,30 → 0,40 | +0,0 % |
| WASM | 1 | Rotations · 1 RAF | 19,10 → 19,00 | 20,00 → 20,00 | 20,50 → 20,35 | 20,77 → 21,06 | 21,70 → 21,90 | -0,7 % |
| WASM | 1 | Rotations · 2 RAF | 33,30 → 33,30 | 34,00 → 34,00 | 34,20 → 34,35 | 34,34 → 34,47 | 34,50 → 34,90 | +0,0 % |
| WASM | 2 | Première réception · traitement | 58,20 → 70,60 | — | — | — | 79,20 → 97,20 | — |
| WASM | 2 | Première réception · 1 RAF | 70,20 → 86,80 | — | — | — | 98,00 → 115,50 | — |
| WASM | 2 | Première réception · 2 RAF | 82,40 → 100,00 | — | — | — | 111,50 → 120,90 | — |
| WASM | 2 | Après survol · traitement | 10,90 → 0,30 | 15,30 → 0,40 | 16,95 → 0,50 | 19,06 → 0,57 | 41,70 → 0,70 | -96,7 % |
| WASM | 2 | Après survol · 1 RAF | 25,80 → 16,50 | 37,50 → 17,40 | 40,70 → 17,80 | 43,07 → 17,97 | 80,60 → 18,10 | -56,1 % |
| WASM | 2 | Après survol · 2 RAF | 33,90 → 33,40 | 50,50 → 34,00 | 50,70 → 34,25 | 53,18 → 34,60 | 351,00 → 34,80 | -32,4 % |
| WASM | 2 | Nouvelle grille · traitement | 8,10 → 9,40 | 10,00 → 12,10 | 11,65 → 12,60 | 12,58 → 12,67 | 19,20 → 24,60 | +8,2 % |
| WASM | 2 | Nouvelle grille · 1 RAF | 20,40 → 22,90 | 25,20 → 26,80 | 26,95 → 28,70 | 30,26 → 30,53 | 43,70 → 42,50 | +6,5 % |
| WASM | 2 | Nouvelle grille · 2 RAF | 33,40 → 33,70 | 35,10 → 35,10 | 36,65 → 39,05 | 47,51 → 47,58 | 54,90 → 49,80 | +3,6 % |
| WASM | 2 | Même trame · traitement | 9,40 → 0,20 | 11,50 → 0,30 | 12,10 → 0,40 | 12,57 → 0,40 | 14,90 → 0,50 | -97,1 % |
| WASM | 2 | Même trame · 1 RAF | 22,50 → 16,70 | 27,30 → 17,50 | 29,70 → 17,90 | 30,46 → 18,00 | 33,60 → 18,20 | -39,6 % |
| WASM | 2 | Même trame · 2 RAF | 33,60 → 33,20 | 35,00 → 34,20 | 40,30 → 34,40 | 47,44 → 34,50 | 50,20 → 35,30 | -14,5 % |
| WASM | 2 | Z modifié · traitement | 9,00 → 2,70 | 11,60 → 3,40 | 12,00 → 3,70 | 12,59 → 5,23 | 20,30 → 20,30 | -68,9 % |
| WASM | 2 | Z modifié · 1 RAF | 21,80 → 16,70 | 27,90 → 18,10 | 28,70 → 18,10 | 29,90 → 18,17 | 43,20 → 29,90 | -35,4 % |
| WASM | 2 | Z modifié · 2 RAF | 34,00 → 33,60 | 36,70 → 34,40 | 39,60 → 34,65 | 42,56 → 35,01 | 54,30 → 60,60 | -9,1 % |
| WASM | 2 | Premier geste · traitement | 0,30 → 0,50 | — | — | — | 0,50 → 0,60 | — |
| WASM | 2 | Premier geste · 1 RAF | 20,80 → 20,40 | — | — | — | 21,10 → 21,70 | — |
| WASM | 2 | Premier geste · 2 RAF | 32,80 → 33,30 | — | — | — | 33,90 → 33,90 | — |
| WASM | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,30 | 0,20 → 0,30 | 0,30 → 0,40 | +50,0 % |
| WASM | 2 | Rotations · 1 RAF | 21,00 → 21,20 | 22,90 → 23,20 | 23,30 → 24,10 | 23,96 → 25,98 | 24,20 → 30,30 | +6,6 % |
| WASM | 2 | Rotations · 2 RAF | 33,70 → 33,70 | 35,60 → 36,80 | 36,10 → 40,00 | 36,76 → 47,76 | 40,20 → 51,00 | +6,5 % |
| Windows | 1 | Première réception · traitement | 56,10 → 55,70 | — | — | — | 63,50 → 58,80 | — |
| Windows | 1 | Première réception · 1 RAF | 68,60 → 67,00 | — | — | — | 77,00 → 69,40 | — |
| Windows | 1 | Première réception · 2 RAF | 77,40 → 82,90 | — | — | — | 86,40 → 84,20 | — |
| Windows | 1 | Après survol · traitement | 6,00 → 0,20 | 7,00 → 0,40 | 7,25 → 0,40 | 7,44 → 0,47 | 8,70 → 0,70 | -95,2 % |
| Windows | 1 | Après survol · 1 RAF | 17,00 → 16,50 | 18,60 → 17,40 | 22,45 → 17,60 | 25,98 → 17,88 | 26,70 → 18,60 | -21,6 % |
| Windows | 1 | Après survol · 2 RAF | 33,20 → 33,40 | 34,00 → 34,00 | 34,30 → 34,45 | 34,54 → 34,64 | 34,90 → 35,20 | +0,4 % |
| Windows | 1 | Nouvelle grille · traitement | 5,90 → 6,60 | 7,00 → 7,60 | 7,45 → 7,90 | 7,78 → 8,29 | 8,20 → 8,50 | +9,4 % |
| Windows | 1 | Nouvelle grille · 1 RAF | 16,60 → 17,10 | 18,10 → 18,00 | 18,55 → 21,40 | 24,26 → 29,74 | 26,60 → 34,70 | +4,4 % |
| Windows | 1 | Nouvelle grille · 2 RAF | 33,30 → 33,40 | 34,20 → 34,30 | 34,70 → 34,90 | 34,90 → 40,39 | 38,90 → 50,60 | +2,2 % |
| Windows | 1 | Même trame · traitement | 6,00 → 0,20 | 7,70 → 0,30 | 7,85 → 0,30 | 8,25 → 0,37 | 9,40 → 0,40 | -96,2 % |
| Windows | 1 | Même trame · 1 RAF | 17,00 → 16,60 | 19,10 → 17,20 | 21,60 → 17,50 | 33,62 → 17,85 | 44,40 → 18,60 | -19,7 % |
| Windows | 1 | Même trame · 2 RAF | 33,30 → 33,30 | 34,00 → 34,00 | 34,45 → 34,20 | 39,16 → 34,48 | 47,50 → 35,20 | -0,7 % |
| Windows | 1 | Z modifié · traitement | 5,50 → 2,30 | 7,10 → 3,40 | 7,35 → 3,45 | 7,81 → 3,97 | 7,90 → 4,20 | -52,2 % |
| Windows | 1 | Z modifié · 1 RAF | 17,10 → 16,50 | 18,50 → 17,60 | 21,35 → 17,80 | 24,46 → 18,04 | 27,10 → 18,20 | -16,4 % |
| Windows | 1 | Z modifié · 2 RAF | 33,50 → 33,10 | 34,30 → 34,30 | 34,60 → 34,60 | 34,98 → 34,84 | 35,20 → 35,60 | +0,0 % |
| Windows | 1 | Premier geste · traitement | 0,40 → 0,30 | — | — | — | 0,60 → 0,60 | — |
| Windows | 1 | Premier geste · 1 RAF | 20,70 → 19,10 | — | — | — | 21,40 → 19,20 | — |
| Windows | 1 | Premier geste · 2 RAF | 33,60 → 32,70 | — | — | — | 34,20 → 33,90 | — |
| Windows | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,27 | 0,30 → 0,30 | +0,0 % |
| Windows | 1 | Rotations · 1 RAF | 18,90 → 19,10 | 20,00 → 19,90 | 20,35 → 19,95 | 20,40 → 20,77 | 21,00 → 21,20 | -2,2 % |
| Windows | 1 | Rotations · 2 RAF | 33,30 → 33,30 | 34,20 → 34,30 | 34,25 → 34,45 | 34,37 → 34,64 | 34,60 → 34,90 | +0,6 % |
| Windows | 2 | Première réception · traitement | 57,80 → 57,00 | — | — | — | 61,10 → 69,00 | — |
| Windows | 2 | Première réception · 1 RAF | 68,90 → 72,20 | — | — | — | 74,60 → 85,00 | — |
| Windows | 2 | Première réception · 2 RAF | 74,80 → 79,30 | — | — | — | 79,50 → 99,80 | — |
| Windows | 2 | Après survol · traitement | 10,40 → 0,30 | 12,10 → 0,40 | 12,30 → 0,40 | 12,82 → 0,47 | 13,70 → 0,50 | -96,9 % |
| Windows | 2 | Après survol · 1 RAF | 26,60 → 16,70 | 28,70 → 17,70 | 29,05 → 17,90 | 29,86 → 17,97 | 30,90 → 18,10 | -38,4 % |
| Windows | 2 | Après survol · 2 RAF | 34,00 → 33,40 | 40,40 → 34,10 | 40,55 → 34,15 | 41,33 → 34,35 | 49,60 → 34,90 | -14,8 % |
| Windows | 2 | Nouvelle grille · traitement | 10,10 → 9,50 | 11,60 → 11,70 | 12,15 → 12,50 | 12,82 → 13,36 | 13,70 → 14,10 | +0,8 % |
| Windows | 2 | Nouvelle grille · 1 RAF | 25,60 → 22,70 | 28,10 → 28,10 | 28,55 → 29,30 | 30,44 → 31,29 | 32,40 → 32,60 | -1,1 % |
| Windows | 2 | Nouvelle grille · 2 RAF | 34,00 → 33,60 | 38,80 → 38,50 | 39,70 → 46,70 | 45,40 → 47,99 | 49,30 → 50,20 | +15,3 % |
| Windows | 2 | Même trame · traitement | 9,30 → 0,20 | 11,80 → 0,30 | 12,40 → 0,30 | 12,57 → 0,37 | 14,20 → 0,40 | -97,4 % |
| Windows | 2 | Même trame · 1 RAF | 22,70 → 16,60 | 27,10 → 17,00 | 29,05 → 17,25 | 30,77 → 17,96 | 51,90 → 18,20 | -38,9 % |
| Windows | 2 | Même trame · 2 RAF | 33,60 → 33,40 | 38,30 → 34,10 | 41,05 → 34,20 | 50,55 → 34,62 | 55,30 → 34,90 | -16,3 % |
| Windows | 2 | Z modifié · traitement | 9,70 → 2,70 | 11,30 → 3,70 | 11,85 → 3,95 | 12,45 → 4,24 | 14,00 → 4,30 | -67,2 % |
| Windows | 2 | Z modifié · 1 RAF | 24,70 → 16,90 | 27,50 → 17,70 | 28,75 → 17,90 | 29,38 → 18,04 | 31,80 → 18,10 | -37,7 % |
| Windows | 2 | Z modifié · 2 RAF | 33,70 → 33,20 | 36,60 → 34,30 | 38,45 → 34,50 | 41,26 → 34,50 | 49,60 → 34,90 | -10,3 % |
| Windows | 2 | Premier geste · traitement | 0,30 → 0,30 | — | — | — | 0,50 → 0,50 | — |
| Windows | 2 | Premier geste · 1 RAF | 20,30 → 21,30 | — | — | — | 22,30 → 21,60 | — |
| Windows | 2 | Premier geste · 2 RAF | 33,50 → 32,90 | — | — | — | 33,70 → 33,60 | — |
| Windows | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,27 | 0,30 → 0,50 | +0,0 % |
| Windows | 2 | Rotations · 1 RAF | 21,60 → 21,60 | 23,30 → 23,20 | 23,50 → 23,50 | 24,13 → 24,11 | 24,50 → 24,60 | +0,4 % |
| Windows | 2 | Rotations · 2 RAF | 34,50 → 33,80 | 36,50 → 36,00 | 36,65 → 36,95 | 37,48 → 38,79 | 40,20 → 49,50 | +2,4 % |

</details>
