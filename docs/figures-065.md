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

### Retouches locales de hauteur et rotations liées en R3

Dans la [révision R3](https://github.com/MariusYvard/matlab-free-vscode/commit/f4c1557691c5565b500ea0ae25314d216d7064d0), les deux vues liées se partagent un rappel `requestAnimationFrame`. Les libellés des angles sont mis à jour ensemble avant les lectures de dimensions. Plusieurs gestes arrivés avant la prochaine image s’accumulent dans l’état des caméras. Le rendu ne trace que le dernier état. Cette économie concerne la planification et les accès à la mise en page. Les deux surfaces restent chacune projetées et triées. Les tables de couleurs fournissent les mêmes composantes RVB à Canvas sous forme hexadécimale.

Pour une retouche de Z, la révision R2 redessinait toutes les faces, y compris celles dont aucun pixel ne changeait. La R3 détermine la zone couverte par les faces adjacentes aux sommets modifiés, avant et après projection. Elle y rejoue aussi les faces superposées, dans le même ordre de profondeur. Le premier essai rognait directement le tracé dans Canvas. Une pointe locale sur 33 × 41 points a révélé une différence d’anticrénelage. La correction trace les chemins entiers sur un canevas auxiliaire partagé, puis recopie un rectangle de pixels aligné sur la grille. Le canevas auxiliaire peut représenter jusqu’à 6 Mio de composantes RGBA brutes, hors surcoûts du navigateur.

Cette mise à jour locale demande des coordonnées X et Y et des extrema Z inchangés, une caméra au repos, des dimensions stables et un pixel physique par pixel CSS. Elle s’applique à Canvas pour une grille d’au moins 256 sommets, avec 32 changements de hauteur au plus et un canevas d’au plus 1 572 864 pixels. La zone avec marge doit couvrir moins de 40 % de la vue. Si l’un des critères manque, la surface modifiée est retracée entièrement. Les mesures sur une retouche isolée ne permettent donc pas d’estimer le coût d’une déformation de toute la surface.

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

Le [contrôle de fidélité](../extension/test/surface-refresh065.cjs) réutilise le même tampon mutable sur des grilles 2 × 9, 7 × 4, 33 × 41 et 41 × 41. Il vérifie une surface et un maillage avec retouches isolées, voisines ou en bordure, puis après rotation et zoom, notamment avec extrema nouveaux, axes constants, coordonnées déformées et sommets superposés. Pour chaque changement, une seconde réception après épinglage force une reconstruction complète. Les quatre composantes de chaque pixel et les libellés de limites doivent correspondre exactement. Les changements de titre et de dimensions doivent remplacer les canevas. Ce test contrôle l’image en mémoire dans Chromium. Il ne mesure pas le délai d’affichage.

## Choix de conception

Les comportements de [liaison de propriétés](https://www.mathworks.com/help/matlab/ref/linkprop.html), de [lecture des données](https://www.mathworks.com/help/matlab/ref/datacursormode.html) et de [palettes](https://www.mathworks.com/help/matlab/ref/colormap.html) servent de repères ergonomiques. Ces commandes visuelles ne constituent pas une implémentation générale des API MATLAB correspondantes. [Plotly.js](https://github.com/plotly/plotly.js) et [Three.js](https://github.com/mrdoob/three.js) proposent des rendus sous licence MIT. Cette itération conserve les moteurs Canvas et WebGL 2 déjà embarqués et la même trame binaire. Les deux palettes supplémentaires partagent leurs tables interpolées et leurs 256 niveaux entre Canvas et WebGL. La recette automatisée de couleur décrite ici couvre Canvas.

## Rapports de rendu

Le [banc de surfaces](../extension/test/surfaces065.cjs) décode les mêmes scripts avec chacun des deux moteurs puis exige les mêmes empreintes des données entre versions. Il ouvre un contexte Chromium hors ligne par scénario. Le passage 1 exécute le portable puis le natif, chaque fois en commençant par la 0.64. Le passage 2 inverse les deux ordres, le passage 3 reprend le premier. Le script contrôle le moteur et conserve les empreintes des exécutables, workers, visualiseurs, styles et données. L’horloge de rendu démarre après calcul et transfert des valeurs. Le HTML de test utilise le style de chaque révision et un pont local en place de l’hôte VS Code.

Chaque série comprend 36 observations brutes. Les tableaux retiennent les 31 dernières comme en 0.64. Les mesures de la première réception et du premier geste ont une seule observation par passage, d’où les seules médianes et pointes sur trois passages. Le premier geste intervient après les réaffichages. Le banc compare une et deux surfaces et contrôle la rotation de chaque image et l’accord des angles. Les délais « 1 RAF » et « 2 RAF » s’arrêtent au premier et au deuxième rappel de rafraîchissement. Ces rappels ne datent pas la présentation physique de l’image. Pour une rotation, le temps synchrone ne comprend que la remise de la commande, le tracé est différé.

Le premier candidat local réutilisait une surface seulement avant toute interaction. Les trois comparaisons du 28 décembre 2026 à 09 h 40 sur Intel Core Ultra 7 258V ont isolé un défaut. En une vue après simple survol, le P95 synchrone augmentait de 21,7 % en portable et de 20,1 % en Windows natif. Le déplacement du pointeur supprimait le droit de réutiliser la scène sans changer les données. Le survol figure donc toujours dans le banc final, avec un cas distinct de changement de X. Celui-ci forçait la reconstruction dans les premiers paquets. Les premières mesures ont utilisé les moteurs 0.64 dans les deux bras pour isoler le visualiseur. Le taux d’activité moyen sur chaque passage variait de 73 à 89 % et la mémoire libre de départ de 1,9 à 3,7 Gio. Les données intermédiaires sont conservées séparément.

## Qualification R3 du 29 décembre 2026

**Une retouche locale de hauteur coûte moins cher dans les quatre configurations testées. La rotation de deux vues demande moins de temps dans les rappels de dessin, mais le délai jusqu’au deuxième rappel de rafraîchissement reste irrégulier.**

Le banc compare les fichiers extraits des VSIX portable et Windows x64. La série principale oppose `20e59d5` à `f4c1557` et le contrôle indépendant oppose `4be9236` à `f4c1557`. Les fichiers bruts `final/surfaces065.json` et `control/surfaces065.json` de l’archive de preuves contiennent chacun 4 368 observations, échauffements compris. La R3 est désignée par `candidate`. Chaque campagne vérifie les empreintes des données des deux scripts, le moteur demandé, les images après rotation et la synchronisation des angles. La fonction de chronométrage est identique dans les deux séries.

Chromium 160.0.8195.19 s’exécute hors ligne sur un PC Windows équipé d’un Intel Core Ultra 7 258V. Le navigateur emploie le même visualiseur pour les deux moteurs de chaque version. Les résultats décrivent la charge du rendu sur cette machine, le calcul et le transport étant exclus. De 10 h 13 à 10 h 22, l’activité moyenne du processeur est passée de 79 % à 100 % et la mémoire libre en début de lot a varié de 2,9 à 8,7 Gio. Sur les 24 lots, 21 atteignent 100 % d’activité arrondie. Les maxima bruts sur deux rappels, tous scénarios et échauffements inclus, atteignent 159,1 ms dans la première série et 129,3 ms dans le contrôle.

### P95 des réaffichages et des rotations

Pour les réaffichages, le tableau donne la durée synchrone à réception de la trame. Pour les rotations, il mesure le délai depuis la touche jusqu’au deuxième rappel de rafraîchissement. Les durées en millisecondes indiquent les médianes de trois P95 par version. Le pourcentage indique la médiane des trois écarts relatifs appariés. Une inversion entre ces deux résumés est possible. Sur les deux surfaces en portable, le P95 de rotation passe de 38,85 à 35,25 ms mais la médiane des écarts atteint +1,2 %. Le maximum sur ces rotations passe de 41,2 à 68,2 ms. Il faut donc conserver la réserve sur les latences extrêmes.

| Données | Vues | Scénario | 0.65 R2 → R3 | 0.64 → R3 |
|---|---:|---|---:|---:|
| WASM | 1 | Z modifié | 2,30 → 1,95 (-15,2 %) | 6,60 → 1,95 (-72,0 %) |
| WASM | 1 | Rotations | 34,20 → 34,25 (+0,1 %) | 34,65 → 34,25 (-1,0 %) |
| WASM | 1 | Coordonnée X modifiée | 2,30 → 2,25 (-2,2 %) | 6,65 → 2,35 (-64,7 %) |
| WASM | 1 | Même trame | 0,20 → 0,20 (+0,0 %) | 7,50 → 0,20 (-97,3 %) |
| WASM | 1 | Après survol | 0,30 → 0,30 (+0,0 %) | 6,60 → 0,30 (-95,9 %) |
| WASM | 2 | Z modifié | 2,65 → 1,70 (-34,0 %) | 12,60 → 1,70 (-85,8 %) |
| WASM | 2 | Rotations | 38,85 → 35,25 (+1,2 %) | 35,25 → 36,75 (+3,3 %) |
| WASM | 2 | Coordonnée X modifiée | 2,45 → 2,35 (-4,0 %) | 11,50 → 2,30 (-80,0 %) |
| WASM | 2 | Même trame | 0,20 → 0,20 (+0,0 %) | 13,30 → 0,20 (-98,4 %) |
| WASM | 2 | Après survol | 0,30 → 0,30 (-14,3 %) | 12,45 → 0,30 (-97,6 %) |
| Windows | 1 | Z modifié | 2,50 → 2,00 (-21,6 %) | 6,70 → 2,00 (-70,8 %) |
| Windows | 1 | Rotations | 34,30 → 34,50 (+0,1 %) | 34,00 → 34,40 (+0,9 %) |
| Windows | 1 | Coordonnée X modifiée | 2,30 → 2,35 (+2,2 %) | 6,80 → 2,35 (-65,9 %) |
| Windows | 1 | Même trame | 0,20 → 0,20 (+0,0 %) | 7,85 → 0,20 (-97,5 %) |
| Windows | 1 | Après survol | 0,30 → 0,30 (+0,0 %) | 6,85 → 0,30 (-95,6 %) |
| Windows | 2 | Z modifié | 2,50 → 1,85 (-26,0 %) | 12,55 → 1,80 (-85,7 %) |
| Windows | 2 | Rotations | 35,90 → 36,95 (+2,9 %) | 35,75 → 35,90 (+3,0 %) |
| Windows | 2 | Coordonnée X modifiée | 2,55 → 2,50 (-2,0 %) | 13,40 → 2,35 (-82,5 %) |
| Windows | 2 | Même trame | 0,20 → 0,20 (+0,0 %) | 12,05 → 0,25 (-97,9 %) |
| Windows | 2 | Après survol | 0,30 → 0,30 (+0,0 %) | 12,15 → 0,30 (-97,5 %) |

### Temps passé dans les rappels de dessin des deux vues

Le diagnostic complémentaire `final/callbacks.cjs` intercepte les rappels demandés directement par la flèche droite, sur deux vues liées. Il additionne les durées synchrones de ces rappels pour chaque geste. Sur trois passages, les 432 rotations des deux versions et des deux moteurs atteignent les mêmes angles. La R2 demande deux rappels pour un geste, la R3 un seul. Les 31 dernières observations sur 36 par passage entrent dans le tableau. La durée inclut le JavaScript et les appels synchrones de Canvas. Le navigateur peut ensuite différer la rastérisation et la composition des images.

| Données | P50 | P90 | P95 | P99 | Max | Δ P95 |
|---|---:|---:|---:|---:|---:|---:|
| WASM | 5,70 → 5,00 | 6,00 → 5,50 | 6,30 → 5,50 | 7,83 → 5,77 | 8,80 → 6,30 | -19,8 % |
| Windows | 5,30 → 4,50 | 5,90 → 5,30 | 6,00 → 5,35 | 6,80 → 5,65 | 7,50 → 10,70 | -10,8 % |

Le maximum sur Windows progresse de 7,5 à 10,7 ms malgré la baisse du P95. Ces mesures n’établissent pas de gain de débit à l’écran.

### Contre-épreuve R2 et R3 de 11 h 02 à 11 h 07

La [révision R3](https://github.com/MariusYvard/matlab-free-vscode/commit/f4c1557691c5565b500ea0ae25314d216d7064d0) a été rejouée contre la R2 avec les mêmes empreintes de moteurs, de données, de styles et de visualiseurs. Cette campagne supplémentaire est conservée dans `extra`, séparément des résultats précédents. Les trois passages du banc complet donnent 4 368 observations. Le diagnostic complémentaire ajoute 432 rotations des deux vues.

L’activité CPU était de 72,7 % immédiatement avant le lancement. Elle a ensuite varié de 68,5 à 100 % pendant les douze lots du banc complet, dont neuf à 97 % ou plus. La mémoire libre au début de ces lots allait de 4,17 à 6,03 Gio. Pendant le diagnostic des rappels, l’activité s’est établie entre 78,5 et 100 %, avec 6,80 à 7,05 Gio libres. La machine est donc restée très sollicitée. Ces résultats ne caractérisent pas une exécution au repos.

| Données | Deux vues, durées en ms | P50 R2 → R3 | P95 R2 → R3 | P99 R2 → R3 | Maximum R2 → R3 | Δ P95 apparié |
|---|---|---:|---:|---:|---:|---:|
| WASM | Retouche de Z | 2,20 → 1,30 | 2,70 → 1,70 | 3,01 → 1,98 | 4,00 → 2,20 | −34,8 % |
| Windows | Retouche de Z | 2,00 → 1,40 | 2,45 → 1,65 | 2,50 → 2,05 | 3,70 → 2,40 | −28,3 % |
| WASM | Rappels de dessin | 4,90 → 4,70 | 5,95 → 5,40 | 6,14 → 5,92 | 7,10 → 6,10 | −10,2 % |
| Windows | Rappels de dessin | 5,40 → 4,80 | 6,25 → 5,60 | 6,40 → 5,77 | 9,60 → 6,50 | −7,3 % |
| WASM | Rotation, deux RAF | 34,60 → 33,70 | 36,85 → 35,10 | 37,24 → 35,62 | 41,00 → 46,00 | ≈ 0,0 % |
| Windows | Rotation, deux RAF | 34,10 → 33,40 | 35,80 → 34,45 | 37,63 → 34,50 | 43,90 → 37,80 | −3,1 % |

La baisse du coût des retouches et du temps de dessin se retrouve dans les deux séries. Pour les rotations doubles à deux RAF en portable, les trois variations de P95 sont de 0,0 %, +3,4 % et −4,7 %. En natif, elles sont de −3,1 %, −4,6 % et −0,1 %. La première série avait donné +1,2 % et +2,9 % en médiane appariée. Le gain sur le délai de rafraîchissement ne se reproduit donc pas systématiquement. Sur une seule vue, le P95 à deux RAF évolue de +2,5 % en portable et de −0,4 % en natif lors de cette contre-épreuve. Le maximum portable atteint alors 49,3 ms contre 35,0 ms en R2.

Les tableaux complets figurent dans `extra/stats.md` et `extra/callbacks.md`. Les fichiers `extra/surfaces065.json` et `extra/callbacks.json` contiennent les mesures brutes. Le fichier `extra/checks.json` donne leurs empreintes, les charges et la mémoire libre par lot. Les scénarios et les règles de calcul sont ceux du banc principal.

### Fidélité des images et accessibilité

Les deux VSIX R3 contiennent le même fichier `viewer.js`, d’empreinte SHA-256 `b3b339f8b7e3a98ff95fa42bbebce9598cf99b7ef912c949348ad74614c50dad`. Dans le contrôle du portable, les 112 images comparées entre réaffichage et reconstruction donnent 101 321 472 octets RGBA identiques. Le test observe 16 copies locales de pixels. Deux commandes de rotation sur des vues liées avant le prochain rafraîchissement ne demandent qu’un seul rappel.

Les quatre démonstrations HTML utilisent les réponses préenregistrées du moteur portable R3. Le parcours de contrôle retrouve 161 occurrences de commandes nommées dans Chromium, dont 70 sur les vues 3D, 27 sur les mesures, 17 sur l’oscilloscope et 47 sur les coupes. Certaines commandes sont répétées dans plusieurs vues. Les captures des coupes et de l’oscilloscope sont issues de Chromium à 1 440 × 900. Le contrôle de la page étroite à 390 pixels et les tests de navigation clavier ne qualifient pas la restitution vocale par NVDA.

Une comparaison directe des visualiseurs R2 et R3 sur une surface et un maillage de 41 × 41 donne 176 images PNG identiques et les mêmes libellés de limites. Ce parcours comprend 36 retouches de hauteur, 36 rotations successives des deux vues, des coordonnées déformées et les trois palettes. Le contrôle WebGL 2 avec SwiftShader vérifie trois palettes distinctes et le retour à l’image initiale. La vérification emploie un rendu logiciel, sans qualification d’un GPU physique.

### Mesures détaillées de la R3

<details>
<summary>0.65 R2 → R3</summary>

| Moteur des données | Vues | Scénario | P50 | P90 | P95 | P99 | Max | Δ P95 |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| WASM | 1 | Première réception · traitement | 63,70 → 60,60 | — | — | — | 64,80 → 61,30 | — |
| WASM | 1 | Première réception · 1 RAF | 75,10 → 70,60 | — | — | — | 76,80 → 71,30 | — |
| WASM | 1 | Première réception · 2 RAF | 82,70 → 81,80 | — | — | — | 86,40 → 83,30 | — |
| WASM | 1 | Après survol · traitement | 0,20 → 0,20 | 0,20 → 0,30 | 0,30 → 0,30 | 0,30 → 0,37 | 0,40 → 0,40 | +0,0 % |
| WASM | 1 | Après survol · 1 RAF | 16,50 → 16,70 | 17,40 → 17,50 | 17,65 → 17,80 | 17,91 → 17,97 | 18,00 → 18,50 | +0,8 % |
| WASM | 1 | Après survol · 2 RAF | 33,20 → 33,40 | 34,00 → 34,10 | 34,10 → 34,25 | 34,24 → 34,44 | 34,40 → 34,70 | +0,3 % |
| WASM | 1 | Coordonnée X modifiée · traitement | 2,00 → 1,90 | 2,20 → 2,20 | 2,30 → 2,25 | 2,37 → 2,30 | 4,10 → 2,90 | -2,2 % |
| WASM | 1 | Coordonnée X modifiée · 1 RAF | 16,80 → 16,60 | 17,50 → 17,70 | 17,60 → 17,80 | 17,77 → 18,00 | 19,30 → 18,10 | +1,7 % |
| WASM | 1 | Coordonnée X modifiée · 2 RAF | 33,50 → 33,20 | 34,30 → 34,00 | 34,65 → 34,45 | 34,90 → 35,03 | 35,20 → 35,30 | -0,7 % |
| WASM | 1 | Même trame · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,20 | 0,30 → 0,30 | +0,0 % |
| WASM | 1 | Même trame · 1 RAF | 16,70 → 16,50 | 17,50 → 17,40 | 17,85 → 17,70 | 17,90 → 17,77 | 18,00 → 18,20 | -1,1 % |
| WASM | 1 | Même trame · 2 RAF | 33,30 → 33,50 | 34,10 → 34,20 | 34,25 → 34,45 | 34,40 → 34,64 | 34,60 → 35,00 | +0,9 % |
| WASM | 1 | Z modifié · traitement | 2,00 → 1,60 | 2,30 → 1,90 | 2,30 → 1,95 | 2,30 → 2,07 | 2,60 → 2,20 | -15,2 % |
| WASM | 1 | Z modifié · 1 RAF | 16,90 → 16,80 | 17,80 → 17,50 | 17,95 → 17,65 | 18,07 → 17,80 | 18,10 → 18,30 | -1,7 % |
| WASM | 1 | Z modifié · 2 RAF | 33,40 → 33,10 | 34,10 → 34,00 | 34,40 → 34,40 | 34,41 → 34,84 | 35,30 → 35,20 | -0,4 % |
| WASM | 1 | Premier geste · traitement | 0,50 → 0,40 | — | — | — | 0,60 → 0,60 | — |
| WASM | 1 | Premier geste · 1 RAF | 19,40 → 20,00 | — | — | — | 21,30 → 20,90 | — |
| WASM | 1 | Premier geste · 2 RAF | 33,50 → 33,90 | — | — | — | 34,20 → 34,10 | — |
| WASM | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,27 → 0,20 | 0,30 → 0,30 | +0,0 % |
| WASM | 1 | Rotations · 1 RAF | 19,30 → 19,20 | 20,00 → 20,00 | 20,45 → 20,35 | 20,91 → 20,47 | 21,60 → 20,60 | -2,1 % |
| WASM | 1 | Rotations · 2 RAF | 33,40 → 33,30 | 34,00 → 34,00 | 34,20 → 34,25 | 34,42 → 34,48 | 34,90 → 34,60 | +0,1 % |
| WASM | 2 | Première réception · traitement | 76,90 → 78,10 | — | — | — | 82,00 → 79,50 | — |
| WASM | 2 | Première réception · 1 RAF | 92,60 → 94,00 | — | — | — | 97,80 → 94,60 | — |
| WASM | 2 | Première réception · 2 RAF | 99,50 → 98,80 | — | — | — | 109,60 → 108,40 | — |
| WASM | 2 | Après survol · traitement | 0,20 → 0,20 | 0,30 → 0,30 | 0,30 → 0,30 | 0,37 → 0,30 | 0,40 → 0,40 | -14,3 % |
| WASM | 2 | Après survol · 1 RAF | 16,70 → 16,60 | 17,50 → 17,70 | 17,95 → 17,90 | 18,07 → 18,12 | 20,40 → 18,30 | +0,0 % |
| WASM | 2 | Après survol · 2 RAF | 33,40 → 33,30 | 34,10 → 34,20 | 34,50 → 34,40 | 34,75 → 34,50 | 34,90 → 34,70 | -0,3 % |
| WASM | 2 | Coordonnée X modifiée · traitement | 2,00 → 2,10 | 2,30 → 2,30 | 2,45 → 2,35 | 2,65 → 2,82 | 3,30 → 4,10 | -4,0 % |
| WASM | 2 | Coordonnée X modifiée · 1 RAF | 16,60 → 16,60 | 17,60 → 17,30 | 17,80 → 17,75 | 18,00 → 17,97 | 18,10 → 18,20 | -0,3 % |
| WASM | 2 | Coordonnée X modifiée · 2 RAF | 33,40 → 33,20 | 34,20 → 34,00 | 34,35 → 34,10 | 34,40 → 34,38 | 34,90 → 34,70 | +0,0 % |
| WASM | 2 | Même trame · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,20 | 0,30 → 0,20 | +0,0 % |
| WASM | 2 | Même trame · 1 RAF | 16,80 → 16,60 | 17,80 → 17,50 | 17,85 → 17,60 | 18,10 → 17,88 | 19,30 → 18,40 | -2,0 % |
| WASM | 2 | Même trame · 2 RAF | 33,40 → 33,20 | 34,10 → 34,10 | 34,25 → 34,25 | 34,37 → 34,44 | 35,30 → 34,90 | +0,0 % |
| WASM | 2 | Z modifié · traitement | 2,20 → 1,40 | 2,40 → 1,60 | 2,65 → 1,70 | 2,84 → 1,87 | 2,90 → 2,10 | -34,0 % |
| WASM | 2 | Z modifié · 1 RAF | 16,60 → 16,50 | 17,60 → 17,70 | 18,00 → 17,80 | 19,05 → 17,97 | 33,40 → 18,10 | -1,4 % |
| WASM | 2 | Z modifié · 2 RAF | 33,50 → 33,30 | 34,50 → 34,20 | 34,50 → 34,25 | 34,78 → 34,65 | 50,50 → 34,90 | -0,7 % |
| WASM | 2 | Premier geste · traitement | 0,50 → 0,60 | — | — | — | 0,60 → 0,60 | — |
| WASM | 2 | Premier geste · 1 RAF | 22,00 → 21,50 | — | — | — | 22,40 → 21,90 | — |
| WASM | 2 | Premier geste · 2 RAF | 33,50 → 34,00 | — | — | — | 34,00 → 49,70 | — |
| WASM | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,27 → 0,20 | 0,30 → 0,30 | +0,0 % |
| WASM | 2 | Rotations · 1 RAF | 22,20 → 21,60 | 23,50 → 22,40 | 24,45 → 22,80 | 25,82 → 23,08 | 27,00 → 29,20 | -0,7 % |
| WASM | 2 | Rotations · 2 RAF | 34,60 → 34,00 | 36,30 → 35,00 | 38,85 → 35,25 | 40,63 → 35,37 | 41,20 → 68,20 | +1,2 % |
| Windows | 1 | Première réception · traitement | 65,40 → 61,00 | — | — | — | 142,40 → 62,70 | — |
| Windows | 1 | Première réception · 1 RAF | 76,10 → 72,00 | — | — | — | 152,90 → 74,30 | — |
| Windows | 1 | Première réception · 2 RAF | 83,70 → 82,50 | — | — | — | 159,10 → 83,70 | — |
| Windows | 1 | Après survol · traitement | 0,20 → 0,20 | 0,30 → 0,30 | 0,30 → 0,30 | 0,30 → 0,37 | 0,40 → 0,50 | +0,0 % |
| Windows | 1 | Après survol · 1 RAF | 16,50 → 16,60 | 17,60 → 17,60 | 17,75 → 17,80 | 18,04 → 17,90 | 18,10 → 18,00 | +0,8 % |
| Windows | 1 | Après survol · 2 RAF | 33,30 → 33,30 | 34,30 → 34,10 | 34,40 → 34,25 | 34,85 → 34,50 | 37,80 → 34,70 | -0,1 % |
| Windows | 1 | Coordonnée X modifiée · traitement | 2,00 → 2,00 | 2,30 → 2,20 | 2,30 → 2,35 | 2,37 → 3,00 | 2,50 → 3,40 | +2,2 % |
| Windows | 1 | Coordonnée X modifiée · 1 RAF | 16,50 → 16,60 | 17,50 → 17,40 | 17,60 → 17,65 | 17,80 → 17,98 | 18,10 → 18,10 | -1,4 % |
| Windows | 1 | Coordonnée X modifiée · 2 RAF | 33,40 → 33,10 | 34,00 → 34,10 | 34,20 → 34,45 | 34,84 → 34,64 | 35,40 → 34,70 | +0,1 % |
| Windows | 1 | Même trame · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,27 | 0,20 → 0,30 | +0,0 % |
| Windows | 1 | Même trame · 1 RAF | 16,50 → 16,40 | 17,50 → 17,40 | 17,75 → 17,70 | 18,00 → 17,97 | 18,20 → 18,10 | -0,8 % |
| Windows | 1 | Même trame · 2 RAF | 33,50 → 33,20 | 34,20 → 34,00 | 34,30 → 34,35 | 34,64 → 34,57 | 34,90 → 34,70 | +0,1 % |
| Windows | 1 | Z modifié · traitement | 2,10 → 1,70 | 2,40 → 1,90 | 2,50 → 2,00 | 2,57 → 2,07 | 2,80 → 2,30 | -21,6 % |
| Windows | 1 | Z modifié · 1 RAF | 16,90 → 16,70 | 17,80 → 17,40 | 18,00 → 17,75 | 18,38 → 17,97 | 18,80 → 18,10 | -0,8 % |
| Windows | 1 | Z modifié · 2 RAF | 33,20 → 33,20 | 34,20 → 34,10 | 34,45 → 34,30 | 35,03 → 34,30 | 35,30 → 34,80 | -0,1 % |
| Windows | 1 | Premier geste · traitement | 0,50 → 0,60 | — | — | — | 0,70 → 0,60 | — |
| Windows | 1 | Premier geste · 1 RAF | 19,60 → 20,00 | — | — | — | 19,90 → 21,40 | — |
| Windows | 1 | Premier geste · 2 RAF | 33,30 → 33,50 | — | — | — | 33,90 → 34,00 | — |
| Windows | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,27 → 0,27 | 0,30 → 0,30 | +0,0 % |
| Windows | 1 | Rotations · 1 RAF | 19,20 → 19,30 | 19,90 → 20,20 | 20,15 → 20,70 | 20,58 → 21,24 | 20,90 → 22,00 | +4,0 % |
| Windows | 1 | Rotations · 2 RAF | 33,30 → 33,30 | 34,10 → 34,30 | 34,30 → 34,50 | 34,73 → 34,93 | 35,00 → 35,20 | +0,1 % |
| Windows | 2 | Première réception · traitement | 76,80 → 80,80 | — | — | — | 80,30 → 96,70 | — |
| Windows | 2 | Première réception · 1 RAF | 94,60 → 96,50 | — | — | — | 95,50 → 112,80 | — |
| Windows | 2 | Première réception · 2 RAF | 108,00 → 102,50 | — | — | — | 110,80 → 124,70 | — |
| Windows | 2 | Après survol · traitement | 0,20 → 0,20 | 0,30 → 0,30 | 0,30 → 0,30 | 0,37 → 0,37 | 0,50 → 0,40 | +0,0 % |
| Windows | 2 | Après survol · 1 RAF | 16,60 → 16,60 | 17,50 → 17,70 | 17,80 → 17,80 | 18,00 → 18,00 | 18,10 → 19,30 | -0,0 % |
| Windows | 2 | Après survol · 2 RAF | 33,20 → 33,30 | 33,90 → 34,10 | 34,10 → 34,30 | 34,41 → 34,68 | 34,60 → 34,80 | +0,6 % |
| Windows | 2 | Coordonnée X modifiée · traitement | 2,10 → 2,00 | 2,20 → 2,40 | 2,55 → 2,50 | 2,60 → 2,78 | 6,60 → 3,60 | -2,0 % |
| Windows | 2 | Coordonnée X modifiée · 1 RAF | 16,50 → 16,50 | 17,30 → 17,70 | 17,60 → 18,00 | 17,97 → 18,07 | 18,10 → 18,10 | +2,3 % |
| Windows | 2 | Coordonnée X modifiée · 2 RAF | 33,20 → 33,50 | 33,70 → 34,40 | 33,90 → 34,50 | 34,10 → 34,57 | 34,70 → 35,10 | +1,2 % |
| Windows | 2 | Même trame · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,20 | 0,30 → 1,90 | +0,0 % |
| Windows | 2 | Même trame · 1 RAF | 16,60 → 16,60 | 17,40 → 17,60 | 17,55 → 17,80 | 17,81 → 18,99 | 17,90 → 21,20 | +1,4 % |
| Windows | 2 | Même trame · 2 RAF | 33,40 → 33,20 | 34,30 → 34,30 | 34,45 → 34,45 | 34,85 → 34,77 | 35,70 → 35,30 | -0,0 % |
| Windows | 2 | Z modifié · traitement | 2,10 → 1,60 | 2,30 → 1,80 | 2,50 → 1,85 | 3,16 → 2,12 | 3,80 → 3,00 | -26,0 % |
| Windows | 2 | Z modifié · 1 RAF | 16,60 → 16,50 | 17,40 → 17,70 | 17,80 → 17,80 | 17,94 → 18,01 | 18,00 → 18,10 | +0,3 % |
| Windows | 2 | Z modifié · 2 RAF | 33,40 → 33,40 | 34,10 → 34,20 | 34,20 → 34,40 | 34,57 → 34,41 | 34,70 → 34,80 | +0,9 % |
| Windows | 2 | Premier geste · traitement | 0,60 → 0,40 | — | — | — | 0,80 → 0,50 | — |
| Windows | 2 | Premier geste · 1 RAF | 23,30 → 21,30 | — | — | — | 23,40 → 22,60 | — |
| Windows | 2 | Premier geste · 2 RAF | 35,50 → 33,50 | — | — | — | 35,50 → 34,90 | — |
| Windows | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,27 → 0,34 | 0,30 → 0,60 | +0,0 % |
| Windows | 2 | Rotations · 1 RAF | 21,80 → 21,90 | 23,20 → 23,00 | 23,35 → 23,40 | 23,76 → 24,74 | 24,30 → 26,00 | -0,9 % |
| Windows | 2 | Rotations · 2 RAF | 33,90 → 34,50 | 35,40 → 35,80 | 35,90 → 36,95 | 37,96 → 40,44 | 39,90 → 46,20 | +2,9 % |

</details>

<details>
<summary>0.64 → R3</summary>

| Moteur des données | Vues | Scénario | P50 | P90 | P95 | P99 | Max | Δ P95 |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| WASM | 1 | Première réception · traitement | 63,70 → 66,20 | — | — | — | 64,90 → 102,50 | — |
| WASM | 1 | Première réception · 1 RAF | 75,80 → 76,90 | — | — | — | 76,60 → 113,60 | — |
| WASM | 1 | Première réception · 2 RAF | 86,50 → 83,30 | — | — | — | 86,90 → 129,30 | — |
| WASM | 1 | Après survol · traitement | 5,90 → 0,20 | 6,40 → 0,20 | 6,60 → 0,30 | 6,87 → 0,30 | 8,50 → 0,30 | -95,9 % |
| WASM | 1 | Après survol · 1 RAF | 16,60 → 16,60 | 25,30 → 17,60 | 25,95 → 17,90 | 27,15 → 18,00 | 27,70 → 18,10 | -30,4 % |
| WASM | 1 | Après survol · 2 RAF | 33,30 → 33,60 | 33,90 → 34,10 | 34,15 → 34,30 | 34,50 → 34,65 | 35,10 → 35,20 | +0,6 % |
| WASM | 1 | Coordonnée X modifiée · traitement | 5,70 → 1,90 | 6,40 → 2,20 | 6,65 → 2,35 | 6,80 → 2,84 | 8,50 → 3,10 | -64,7 % |
| WASM | 1 | Coordonnée X modifiée · 1 RAF | 16,80 → 16,60 | 18,30 → 17,40 | 24,35 → 17,65 | 26,21 → 17,77 | 29,10 → 17,80 | -29,2 % |
| WASM | 1 | Coordonnée X modifiée · 2 RAF | 33,40 → 33,20 | 34,20 → 34,00 | 34,55 → 34,15 | 34,81 → 34,45 | 37,00 → 35,20 | -0,6 % |
| WASM | 1 | Même trame · traitement | 6,20 → 0,10 | 7,30 → 0,20 | 7,50 → 0,20 | 7,64 → 0,27 | 11,00 → 0,30 | -97,3 % |
| WASM | 1 | Même trame · 1 RAF | 16,80 → 16,70 | 17,90 → 17,50 | 22,60 → 17,90 | 26,80 → 18,21 | 41,60 → 18,30 | -20,8 % |
| WASM | 1 | Même trame · 2 RAF | 33,30 → 33,50 | 34,30 → 34,20 | 34,50 → 34,30 | 41,88 → 34,58 | 55,70 → 35,00 | -0,6 % |
| WASM | 1 | Z modifié · traitement | 5,70 → 1,60 | 6,30 → 1,90 | 6,60 → 1,95 | 6,77 → 2,07 | 9,20 → 2,10 | -72,0 % |
| WASM | 1 | Z modifié · 1 RAF | 17,00 → 16,90 | 18,80 → 17,40 | 21,75 → 17,60 | 25,43 → 17,82 | 25,80 → 18,00 | -17,9 % |
| WASM | 1 | Z modifié · 2 RAF | 33,40 → 33,50 | 34,00 → 34,00 | 34,30 → 34,10 | 34,57 → 34,37 | 35,00 → 35,30 | -0,6 % |
| WASM | 1 | Premier geste · traitement | 0,40 → 0,50 | — | — | — | 0,50 → 0,70 | — |
| WASM | 1 | Premier geste · 1 RAF | 21,10 → 19,60 | — | — | — | 22,40 → 20,40 | — |
| WASM | 1 | Premier geste · 2 RAF | 33,50 → 33,10 | — | — | — | 33,60 → 33,10 | — |
| WASM | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,30 → 0,20 | 0,70 → 0,30 | -0,0 % |
| WASM | 1 | Rotations · 1 RAF | 19,30 → 19,30 | 20,50 → 20,20 | 20,70 → 20,25 | 21,04 → 20,58 | 21,30 → 21,00 | -1,9 % |
| WASM | 1 | Rotations · 2 RAF | 33,50 → 33,50 | 34,40 → 34,10 | 34,65 → 34,25 | 35,07 → 34,51 | 35,40 → 35,20 | -1,0 % |
| WASM | 2 | Première réception · traitement | 70,20 → 71,50 | — | — | — | 82,80 → 89,80 | — |
| WASM | 2 | Première réception · 1 RAF | 85,10 → 86,10 | — | — | — | 98,50 → 108,10 | — |
| WASM | 2 | Première réception · 2 RAF | 96,30 → 92,00 | — | — | — | 104,00 → 123,10 | — |
| WASM | 2 | Après survol · traitement | 11,50 → 0,20 | 12,40 → 0,30 | 12,45 → 0,30 | 12,57 → 0,30 | 25,50 → 0,40 | -97,6 % |
| WASM | 2 | Après survol · 1 RAF | 26,40 → 16,50 | 29,10 → 17,50 | 33,15 → 17,65 | 34,60 → 17,91 | 47,20 → 18,30 | -46,6 % |
| WASM | 2 | Après survol · 2 RAF | 34,10 → 33,30 | 43,80 → 34,10 | 49,20 → 34,30 | 50,34 → 34,62 | 58,10 → 34,90 | -30,6 % |
| WASM | 2 | Coordonnée X modifiée · traitement | 10,50 → 2,10 | 11,40 → 2,30 | 11,50 → 2,30 | 12,04 → 2,44 | 12,60 → 2,60 | -80,0 % |
| WASM | 2 | Coordonnée X modifiée · 1 RAF | 24,80 → 16,60 | 26,10 → 17,60 | 26,35 → 17,80 | 28,43 → 18,10 | 33,10 → 18,50 | -32,4 % |
| WASM | 2 | Coordonnée X modifiée · 2 RAF | 33,50 → 33,30 | 38,90 → 34,20 | 39,30 → 34,45 | 40,49 → 34,64 | 49,90 → 35,10 | -12,3 % |
| WASM | 2 | Même trame · traitement | 11,30 → 0,10 | 12,50 → 0,20 | 13,30 → 0,20 | 14,23 → 0,27 | 16,50 → 0,30 | -98,4 % |
| WASM | 2 | Même trame · 1 RAF | 25,50 → 16,60 | 29,20 → 17,30 | 29,55 → 17,55 | 32,18 → 17,88 | 34,90 → 18,00 | -40,6 % |
| WASM | 2 | Même trame · 2 RAF | 33,90 → 33,40 | 41,00 → 34,10 | 47,55 → 34,50 | 51,44 → 34,57 | 53,10 → 35,20 | -27,2 % |
| WASM | 2 | Z modifié · traitement | 10,40 → 1,40 | 11,80 → 1,70 | 12,60 → 1,70 | 14,96 → 1,95 | 18,50 → 3,50 | -85,8 % |
| WASM | 2 | Z modifié · 1 RAF | 25,30 → 16,50 | 26,70 → 17,50 | 27,05 → 17,70 | 29,83 → 17,87 | 44,90 → 18,20 | -34,5 % |
| WASM | 2 | Z modifié · 2 RAF | 33,90 → 33,30 | 38,60 → 34,10 | 40,10 → 34,35 | 46,74 → 34,60 | 51,30 → 35,40 | -14,3 % |
| WASM | 2 | Premier geste · traitement | 0,70 → 0,40 | — | — | — | 0,70 → 0,50 | — |
| WASM | 2 | Premier geste · 1 RAF | 21,40 → 21,50 | — | — | — | 21,50 → 21,60 | — |
| WASM | 2 | Premier geste · 2 RAF | 32,10 → 33,30 | — | — | — | 33,30 → 33,40 | — |
| WASM | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,20 | +0,0 % |
| WASM | 2 | Rotations · 1 RAF | 21,50 → 21,50 | 22,50 → 22,80 | 22,65 → 23,70 | 23,19 → 24,30 | 24,00 → 26,50 | +1,3 % |
| WASM | 2 | Rotations · 2 RAF | 33,60 → 34,10 | 35,10 → 35,90 | 35,25 → 36,75 | 35,86 → 38,80 | 38,60 → 41,90 | +3,3 % |
| Windows | 1 | Première réception · traitement | 59,40 → 60,60 | — | — | — | 61,40 → 62,50 | — |
| Windows | 1 | Première réception · 1 RAF | 69,80 → 71,10 | — | — | — | 72,30 → 74,70 | — |
| Windows | 1 | Première réception · 2 RAF | 80,00 → 83,10 | — | — | — | 83,50 → 88,20 | — |
| Windows | 1 | Après survol · traitement | 6,00 → 0,20 | 6,80 → 0,30 | 6,85 → 0,30 | 7,11 → 0,37 | 7,70 → 0,40 | -95,6 % |
| Windows | 1 | Après survol · 1 RAF | 16,60 → 16,50 | 23,60 → 17,60 | 25,10 → 17,70 | 25,73 → 17,77 | 28,40 → 18,00 | -28,3 % |
| Windows | 1 | Après survol · 2 RAF | 33,30 → 33,50 | 34,00 → 34,00 | 34,25 → 34,30 | 34,60 → 34,64 | 35,00 → 34,70 | -0,4 % |
| Windows | 1 | Coordonnée X modifiée · traitement | 5,60 → 1,90 | 6,40 → 2,20 | 6,80 → 2,35 | 6,90 → 2,40 | 7,50 → 2,40 | -65,9 % |
| Windows | 1 | Coordonnée X modifiée · 1 RAF | 16,60 → 16,80 | 23,90 → 17,80 | 25,15 → 17,95 | 26,09 → 18,10 | 26,30 → 18,30 | -28,4 % |
| Windows | 1 | Coordonnée X modifiée · 2 RAF | 33,40 → 33,20 | 34,20 → 34,00 | 34,50 → 34,35 | 34,71 → 34,67 | 35,20 → 35,00 | -0,4 % |
| Windows | 1 | Même trame · traitement | 6,10 → 0,10 | 7,50 → 0,20 | 7,85 → 0,20 | 8,49 → 0,20 | 9,00 → 0,30 | -97,5 % |
| Windows | 1 | Même trame · 1 RAF | 16,80 → 16,60 | 19,30 → 17,50 | 22,65 → 17,85 | 28,80 → 18,22 | 40,70 → 18,90 | -21,2 % |
| Windows | 1 | Même trame · 2 RAF | 33,30 → 33,20 | 34,40 → 34,00 | 34,70 → 34,50 | 41,05 → 34,71 | 45,60 → 34,80 | -0,6 % |
| Windows | 1 | Z modifié · traitement | 5,60 → 1,50 | 6,30 → 1,90 | 6,70 → 2,00 | 7,05 → 2,04 | 8,50 → 2,30 | -70,8 % |
| Windows | 1 | Z modifié · 1 RAF | 16,90 → 16,60 | 22,10 → 17,40 | 24,65 → 17,70 | 26,16 → 17,90 | 27,10 → 18,00 | -27,4 % |
| Windows | 1 | Z modifié · 2 RAF | 33,10 → 33,00 | 34,10 → 34,00 | 34,25 → 34,25 | 34,37 → 34,65 | 34,50 → 34,90 | +0,0 % |
| Windows | 1 | Premier geste · traitement | 0,50 → 0,70 | — | — | — | 0,50 → 0,90 | — |
| Windows | 1 | Premier geste · 1 RAF | 20,00 → 20,80 | — | — | — | 20,50 → 21,30 | — |
| Windows | 1 | Premier geste · 2 RAF | 33,50 → 34,00 | — | — | — | 34,50 → 34,80 | — |
| Windows | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,27 → 0,27 | 0,30 → 0,30 | +0,0 % |
| Windows | 1 | Rotations · 1 RAF | 19,20 → 19,20 | 19,80 → 20,50 | 20,10 → 20,65 | 20,48 → 20,70 | 22,10 → 20,80 | +2,7 % |
| Windows | 1 | Rotations · 2 RAF | 33,40 → 33,30 | 34,00 → 34,10 | 34,00 → 34,40 | 34,48 → 34,50 | 35,10 → 34,60 | +0,9 % |
| Windows | 2 | Première réception · traitement | 67,40 → 77,30 | — | — | — | 73,10 → 84,70 | — |
| Windows | 2 | Première réception · 1 RAF | 82,30 → 92,50 | — | — | — | 87,90 → 100,50 | — |
| Windows | 2 | Première réception · 2 RAF | 87,00 → 104,30 | — | — | — | 100,20 → 117,20 | — |
| Windows | 2 | Après survol · traitement | 10,10 → 0,20 | 11,90 → 0,30 | 12,15 → 0,30 | 12,20 → 0,44 | 12,60 → 0,70 | -97,5 % |
| Windows | 2 | Après survol · 1 RAF | 24,10 → 16,70 | 25,90 → 17,60 | 26,30 → 18,05 | 27,07 → 18,27 | 28,70 → 18,50 | -31,2 % |
| Windows | 2 | Après survol · 2 RAF | 33,80 → 33,50 | 38,60 → 34,20 | 38,75 → 34,35 | 41,56 → 34,50 | 43,10 → 35,10 | -11,4 % |
| Windows | 2 | Coordonnée X modifiée · traitement | 10,80 → 2,00 | 12,80 → 2,30 | 13,40 → 2,35 | 15,72 → 2,47 | 16,60 → 4,90 | -82,5 % |
| Windows | 2 | Coordonnée X modifiée · 1 RAF | 25,90 → 16,50 | 28,40 → 17,50 | 30,10 → 17,65 | 31,45 → 17,98 | 39,20 → 19,50 | -40,0 % |
| Windows | 2 | Coordonnée X modifiée · 2 RAF | 33,90 → 33,40 | 43,70 → 34,30 | 49,10 → 34,45 | 51,05 → 34,82 | 61,30 → 35,10 | -30,0 % |
| Windows | 2 | Même trame · traitement | 10,20 → 0,10 | 11,80 → 0,20 | 12,05 → 0,25 | 12,10 → 0,30 | 14,60 → 0,30 | -97,9 % |
| Windows | 2 | Même trame · 1 RAF | 24,40 → 16,50 | 25,80 → 17,30 | 26,50 → 17,45 | 27,13 → 17,88 | 30,20 → 18,30 | -35,1 % |
| Windows | 2 | Même trame · 2 RAF | 33,40 → 33,40 | 39,60 → 34,00 | 41,05 → 34,20 | 47,81 → 34,37 | 56,70 → 34,50 | -16,4 % |
| Windows | 2 | Z modifié · traitement | 10,30 → 1,40 | 11,70 → 1,70 | 12,55 → 1,80 | 12,74 → 1,87 | 13,00 → 2,00 | -85,7 % |
| Windows | 2 | Z modifié · 1 RAF | 24,80 → 16,70 | 27,30 → 17,60 | 27,60 → 18,00 | 29,37 → 18,17 | 30,00 → 18,30 | -35,0 % |
| Windows | 2 | Z modifié · 2 RAF | 33,70 → 33,50 | 40,40 → 34,30 | 42,05 → 34,50 | 43,70 → 34,74 | 49,40 → 36,00 | -17,7 % |
| Windows | 2 | Premier geste · traitement | 0,50 → 0,40 | — | — | — | 0,50 → 0,60 | — |
| Windows | 2 | Premier geste · 1 RAF | 22,90 → 21,10 | — | — | — | 23,50 → 21,60 | — |
| Windows | 2 | Premier geste · 2 RAF | 35,00 → 33,20 | — | — | — | 36,30 → 33,60 | — |
| Windows | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,27 | 0,30 → 0,30 | +0,0 % |
| Windows | 2 | Rotations · 1 RAF | 21,80 → 21,40 | 22,80 → 22,70 | 23,15 → 23,05 | 25,30 → 23,32 | 28,00 → 24,50 | +1,5 % |
| Windows | 2 | Rotations · 2 RAF | 33,90 → 33,90 | 34,90 → 35,40 | 35,75 → 35,90 | 37,73 → 36,14 | 47,90 → 42,30 | +3,0 % |

</details>

## Historique des paquets R2 du 28 décembre 2026

**Le surcoût des changements XY de forme stable a disparu sur les deux éditions Windows testées.** La [révision 20e59d5](https://github.com/MariusYvard/matlab-free-vscode/commit/20e59d5fe348d8187284cf8b7295ac58b69d1384) conserve la topologie de la surface. Le changement de X qui entraînait la reconstruction de toute la galerie dans la première 0.65 ne retrace désormais que la surface modifiée. Changer les dimensions ou passer à une galerie de types différents continue de nécessiter une nouvelle construction. Les essais de rapidité portent sur un changement de X à forme constante. Y, les changements d’extrema et les déformations simultanées sont vérifiés séparément pour la fidélité.

Les deux VSIX de la [construction 52328662644](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52328662644) sont comparés à la 0.64 puis à la première 0.65 (`e9d2894`), puis de nouveau à la 0.64. Chaque groupe comprend trois passages appariés par moteur, dans l’ordre décrit plus haut. Le banc 0.64 reste inchangé. Pour le groupe central, seul le choix de l’ancienne feuille de styles, le chemin de chargement de l’outil de compilation et le libellé de version ont changé. Les relevés incluent 13 104 observations, échauffements compris, chacune avec trois temps. Le script contrôle les empreintes des fichiers du visualiseur, des workers et des moteurs de calcul des 36 lots. Pour chaque mode, les trames de données concordent entre les trois versions.

Le poste Windows exécute Chromium headless 160.0.8195.19 sur Intel Core Ultra 7 258V. Les trois groupes, de 18 h 01 à 18 h 13, présentent une activité CPU moyenne par lot de 28 à 71 %, avec 9,2 à 10,4 Gio de mémoire libre au début de chaque lot. Les maxima de deux rappels, échauffements compris, sont respectivement de 101,4 ms, 88,6 ms et 80,8 ms. Le rendu utilise le même environnement Chromium pour les données natives et portables. Ces différences entre modes ne mesurent pas la vitesse de calcul des moteurs.

### P95 du traitement synchrone

Durées en millisecondes. Les paires sont les médianes des P95 par version. Les pourcentages sont les médianes des variations relatives calculées par paire. Les deux valeurs peuvent donc différer du simple rapport entre colonnes. Les deux vues affichent des surfaces de 41 × 41. Seule la première reçoit le changement de coordonnée ou de hauteur.

| Données | Vues | Scénario | 0.64 → corrigée | 0.65 initiale → corrigée | 0.64 → corrigée, contrôle |
|---|---:|---|---:|---:|---:|
| WASM | 1 | Coordonnée X modifiée | 6,70 → 2,15 (-68,7 %) | 7,75 → 2,85 (-60,1 %) | 7,15 → 2,60 (-63,6 %) |
| WASM | 1 | Z modifié | 6,70 → 2,20 (-63,5 %) | 2,35 → 2,80 (+21,7 %) | 6,65 → 2,85 (-54,4 %) |
| WASM | 1 | Même trame | 8,35 → 0,20 (-97,6 %) | 0,30 → 0,20 (-33,3 %) | 8,35 → 0,20 (-97,6 %) |
| WASM | 1 | Après survol | 6,45 → 0,30 (-95,3 %) | 0,50 → 0,30 (-40,0 %) | 7,05 → 0,30 (-95,7 %) |
| WASM | 2 | Coordonnée X modifiée | 10,65 → 2,55 (-76,7 %) | 12,60 → 2,70 (-77,0 %) | 9,35 → 3,05 (-74,5 %) |
| WASM | 2 | Z modifié | 11,45 → 2,50 (-78,5 %) | 4,45 → 2,80 (-37,1 %) | 11,05 → 2,60 (-76,5 %) |
| WASM | 2 | Même trame | 10,55 → 0,20 (-98,1 %) | 0,45 → 0,20 (-33,3 %) | 13,15 → 0,25 (-98,2 %) |
| WASM | 2 | Après survol | 10,65 → 0,30 (-97,0 %) | 0,60 → 0,30 (-42,9 %) | 11,60 → 0,30 (-98,0 %) |
| Windows | 1 | Coordonnée X modifiée | 6,40 → 2,55 (-59,2 %) | 8,00 → 2,85 (-64,4 %) | 7,00 → 2,65 (-64,9 %) |
| Windows | 1 | Z modifié | 6,95 → 2,50 (-64,0 %) | 3,60 → 3,05 (-36,5 %) | 6,55 → 2,90 (-55,7 %) |
| Windows | 1 | Même trame | 6,80 → 0,20 (-97,1 %) | 0,30 → 0,20 (-33,3 %) | 7,45 → 0,20 (-97,4 %) |
| Windows | 1 | Après survol | 6,05 → 0,20 (-96,2 %) | 0,40 → 0,40 (+0,0 %) | 7,00 → 0,40 (-95,6 %) |
| Windows | 2 | Coordonnée X modifiée | 10,85 → 2,25 (-79,2 %) | 13,60 → 3,05 (-76,8 %) | 12,15 → 3,40 (-73,0 %) |
| Windows | 2 | Z modifié | 11,35 → 2,55 (-77,5 %) | 4,10 → 3,40 (-28,4 %) | 12,55 → 3,05 (-74,4 %) |
| Windows | 2 | Même trame | 11,65 → 0,20 (-98,2 %) | 0,45 → 0,30 (-33,3 %) | 11,50 → 0,20 (-98,1 %) |
| Windows | 2 | Après survol | 11,15 → 0,30 (-97,3 %) | 0,50 → 0,35 (-22,2 %) | 11,85 → 0,40 (-96,9 %) |

### Ce qui reste sensible à la charge

- **Changement de X.** Face à la première 0.65, le P95 synchrone baisse de 60,1 % en portable et de 64,4 % en natif sur une vue. En double vue, les baisses atteignent 77,0 % et 76,8 %. Le P95 au second rappel ne varie que de −1,1 % et d’environ 0 % sur une vue. Sur deux vues, il diminue de 11,5 % et 13,9 %. Le temps évité dans JavaScript ne se traduit pas intégralement en temps de présentation.
- **Changement de Z.** Le P95 synchrone en simple vue portable augmente face à la première 0.65. Les paires successives donnent 2,30 → 2,80 ms, 5,10 → 2,05 ms et 2,35 → 3,40 ms. Les trois temps au second rappel diminuent légèrement. Les deux groupes face à la 0.64 confirment une baisse du coût synchrone. La hausse de 21,7 % face à la première 0.65 reste dans le bilan.
- **Première réception.** La première mesure portable en double vue donne 42,4 → 61,4 ms de temps synchrone médian face à la 0.64, puis 41,7 → 42,7 ms lors du contrôle. Trois démarrages par groupe ne permettent pas de conclure à un gain à froid.
- **Caméras liées.** Le premier geste en double vue atteint le second rappel en 34,4 → 33,8 ms en portable et 33,5 → 33,4 ms en natif face à la première 0.65. Pour les gestes suivants, le P95 apparié au second rappel varie de −6,9 % en portable et +2,1 % en natif. Face à la 0.64, les deux groupes donnent +0,1 % puis +1,6 % en portable, −2,0 % puis +10,3 % en natif. L’amélioration des temps de rotation n’est pas établie.

### Fidélité et accessibilité des paquets corrigés

Les quatre pages hors ligne ont été régénérées depuis le VSIX portable corrigé, puis parcourues à 1 440 × 900. Le contrôle de fidélité donne **60 images identiques**, soit 54 279 360 octets RGBA comparés par canal avec les reconstructions forcées, ainsi que l’égalité des légendes. Un contrôle distinct compare le visualiseur de la première 0.65 et le visualiseur corrigé sur deux surfaces. Les **32 images PNG** obtenues et les limites affichées sont identiques, y compris après déformation, changement d’échelle, rotations synchronisées, zoom et changement de palette.

Les deux exports CSV, la différence de hauteur de 0,4 au centre, le rejet des liaisons de grilles incompatibles, les extrema au clavier et l’absence de débordement horizontal du panneau à 390 pixels ont été revérifiés. L’arbre Chromium contient 161 occurrences de commandes nommées (70 pour les figures 3D, 27 pour les mesures, 17 pour le Scope et 47 pour les coupes). Le contrôle WebGL 2 logiciel SwiftShader confirme trois images distinctes et un retour exact à la palette initiale. La restitution vocale NVDA et le rendu sur GPU matériel restent à qualifier. Les démos utilisent un pont de présentation local. Les mesures d’affichage de l’éditeur VS Code installé relèvent d’un protocole distinct.

### Mesures détaillées de la correction

<details>
<summary>0.64 → 0.65 corrigée</summary>

| Moteur des données | Vues | Scénario | P50 | P90 | P95 | P99 | Max | Δ P95 |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| WASM | 1 | Première réception · traitement | 42,20 → 46,40 | — | — | — | 43,50 → 58,00 | — |
| WASM | 1 | Première réception · 1 RAF | 49,50 → 56,80 | — | — | — | 50,20 → 70,30 | — |
| WASM | 1 | Première réception · 2 RAF | 52,70 → 64,80 | — | — | — | 63,70 → 85,00 | — |
| WASM | 1 | Après survol · traitement | 4,60 → 0,20 | 5,70 → 0,20 | 6,45 → 0,30 | 7,47 → 0,30 | 8,00 → 0,30 | -95,3 % |
| WASM | 1 | Après survol · 1 RAF | 16,70 → 16,60 | 20,90 → 17,60 | 23,75 → 17,95 | 24,72 → 18,02 | 26,50 → 18,20 | -24,4 % |
| WASM | 1 | Après survol · 2 RAF | 33,40 → 33,20 | 34,40 → 34,00 | 34,55 → 34,15 | 34,81 → 34,80 | 35,00 → 35,30 | -1,0 % |
| WASM | 1 | Coordonnée X modifiée · traitement | 4,30 → 1,60 | 5,70 → 2,10 | 6,70 → 2,15 | 7,08 → 2,27 | 9,80 → 3,20 | -68,7 % |
| WASM | 1 | Coordonnée X modifiée · 1 RAF | 17,00 → 16,80 | 18,50 → 17,40 | 21,70 → 17,80 | 25,42 → 18,08 | 26,90 → 18,40 | -16,1 % |
| WASM | 1 | Coordonnée X modifiée · 2 RAF | 33,20 → 33,30 | 34,30 → 34,20 | 34,80 → 34,30 | 35,00 → 34,65 | 35,10 → 35,00 | -1,0 % |
| WASM | 1 | Même trame · traitement | 5,20 → 0,10 | 6,60 → 0,20 | 8,35 → 0,20 | 8,50 → 0,27 | 11,10 → 0,30 | -97,6 % |
| WASM | 1 | Même trame · 1 RAF | 17,00 → 16,70 | 21,90 → 17,20 | 23,20 → 17,40 | 31,06 → 17,79 | 36,10 → 18,00 | -23,7 % |
| WASM | 1 | Même trame · 2 RAF | 33,50 → 33,20 | 34,50 → 34,20 | 35,00 → 34,45 | 37,64 → 34,50 | 48,70 → 35,20 | -1,6 % |
| WASM | 1 | Z modifié · traitement | 4,30 → 1,60 | 6,60 → 2,10 | 6,70 → 2,20 | 7,24 → 2,85 | 7,70 → 3,20 | -63,5 % |
| WASM | 1 | Z modifié · 1 RAF | 17,00 → 16,70 | 21,40 → 17,70 | 22,70 → 17,90 | 25,48 → 18,07 | 27,10 → 18,20 | -24,2 % |
| WASM | 1 | Z modifié · 2 RAF | 33,40 → 33,30 | 34,40 → 34,10 | 34,75 → 34,25 | 34,87 → 34,37 | 35,30 → 34,60 | -1,6 % |
| WASM | 1 | Premier geste · traitement | 0,30 → 0,40 | — | — | — | 0,40 → 0,50 | — |
| WASM | 1 | Premier geste · 1 RAF | 18,60 → 18,70 | — | — | — | 18,90 → 19,80 | — |
| WASM | 1 | Premier geste · 2 RAF | 33,10 → 32,90 | — | — | — | 34,10 → 33,90 | — |
| WASM | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,27 → 0,20 | 0,30 → 0,30 | +0,0 % |
| WASM | 1 | Rotations · 1 RAF | 19,00 → 19,10 | 19,90 → 20,20 | 20,40 → 20,55 | 20,86 → 21,01 | 23,20 → 21,50 | +0,7 % |
| WASM | 1 | Rotations · 2 RAF | 33,40 → 33,30 | 34,20 → 34,00 | 34,35 → 34,05 | 34,72 → 34,35 | 35,00 → 35,00 | -1,0 % |
| WASM | 2 | Première réception · traitement | 42,40 → 61,40 | — | — | — | 56,20 → 75,80 | — |
| WASM | 2 | Première réception · 1 RAF | 51,50 → 79,50 | — | — | — | 66,00 → 90,40 | — |
| WASM | 2 | Première réception · 2 RAF | 66,20 → 83,10 | — | — | — | 75,10 → 101,40 | — |
| WASM | 2 | Après survol · traitement | 7,40 → 0,20 | 9,80 → 0,30 | 10,65 → 0,30 | 11,29 → 0,37 | 12,50 → 0,40 | -97,0 % |
| WASM | 2 | Après survol · 1 RAF | 18,40 → 16,60 | 24,40 → 17,60 | 24,95 → 17,75 | 26,60 → 18,04 | 28,50 → 18,20 | -28,9 % |
| WASM | 2 | Après survol · 2 RAF | 33,60 → 33,10 | 34,40 → 34,30 | 35,05 → 34,55 | 35,83 → 34,74 | 43,20 → 35,10 | -1,4 % |
| WASM | 2 | Coordonnée X modifiée · traitement | 7,90 → 1,60 | 10,10 → 2,20 | 10,65 → 2,55 | 11,81 → 2,60 | 13,20 → 4,30 | -76,7 % |
| WASM | 2 | Coordonnée X modifiée · 1 RAF | 19,30 → 16,50 | 25,40 → 17,50 | 26,55 → 17,70 | 27,60 → 18,12 | 29,10 → 18,40 | -33,3 % |
| WASM | 2 | Coordonnée X modifiée · 2 RAF | 33,60 → 33,40 | 34,70 → 34,10 | 35,95 → 34,15 | 39,03 → 34,48 | 40,50 → 35,00 | -5,8 % |
| WASM | 2 | Même trame · traitement | 7,00 → 0,10 | 9,30 → 0,20 | 10,55 → 0,20 | 11,74 → 0,27 | 16,90 → 0,30 | -98,1 % |
| WASM | 2 | Même trame · 1 RAF | 17,50 → 16,50 | 22,00 → 17,40 | 23,65 → 17,60 | 27,31 → 18,00 | 33,10 → 18,20 | -24,5 % |
| WASM | 2 | Même trame · 2 RAF | 33,50 → 33,30 | 34,40 → 34,30 | 34,75 → 34,50 | 43,83 → 34,78 | 49,00 → 34,90 | -2,2 % |
| WASM | 2 | Z modifié · traitement | 6,60 → 1,70 | 10,50 → 2,30 | 11,45 → 2,50 | 12,59 → 2,67 | 13,60 → 3,30 | -78,5 % |
| WASM | 2 | Z modifié · 1 RAF | 17,60 → 16,90 | 23,90 → 17,50 | 24,80 → 17,60 | 26,86 → 17,84 | 28,40 → 18,20 | -30,2 % |
| WASM | 2 | Z modifié · 2 RAF | 33,30 → 33,20 | 34,10 → 34,10 | 36,15 → 34,50 | 40,99 → 34,88 | 43,40 → 35,00 | -5,3 % |
| WASM | 2 | Premier geste · traitement | 0,40 → 0,60 | — | — | — | 0,60 → 0,80 | — |
| WASM | 2 | Premier geste · 1 RAF | 21,30 → 22,00 | — | — | — | 22,00 → 24,90 | — |
| WASM | 2 | Premier geste · 2 RAF | 33,20 → 33,30 | — | — | — | 33,60 → 44,10 | — |
| WASM | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,27 → 0,27 | 0,40 → 0,50 | +0,0 % |
| WASM | 2 | Rotations · 1 RAF | 21,00 → 20,90 | 22,60 → 22,60 | 23,15 → 23,00 | 23,88 → 24,57 | 26,40 → 25,20 | -0,6 % |
| WASM | 2 | Rotations · 2 RAF | 33,40 → 33,80 | 34,10 → 35,10 | 35,50 → 36,60 | 36,05 → 40,08 | 42,90 → 42,00 | +0,1 % |
| Windows | 1 | Première réception · traitement | 43,80 → 42,70 | — | — | — | 46,40 → 48,30 | — |
| Windows | 1 | Première réception · 1 RAF | 51,40 → 48,80 | — | — | — | 53,90 → 56,70 | — |
| Windows | 1 | Première réception · 2 RAF | 66,80 → 61,80 | — | — | — | 66,80 → 67,30 | — |
| Windows | 1 | Après survol · traitement | 4,50 → 0,20 | 5,90 → 0,20 | 6,05 → 0,20 | 6,71 → 0,27 | 8,70 → 0,40 | -96,2 % |
| Windows | 1 | Après survol · 1 RAF | 16,80 → 16,70 | 19,60 → 17,80 | 21,15 → 17,90 | 22,58 → 17,97 | 26,90 → 18,10 | -18,9 % |
| Windows | 1 | Après survol · 2 RAF | 33,30 → 33,30 | 34,10 → 34,10 | 34,10 → 34,20 | 34,24 → 34,89 | 34,90 → 35,30 | +0,1 % |
| Windows | 1 | Coordonnée X modifiée · traitement | 4,50 → 1,90 | 6,00 → 2,20 | 6,40 → 2,55 | 6,84 → 3,07 | 9,10 → 3,40 | -59,2 % |
| Windows | 1 | Coordonnée X modifiée · 1 RAF | 16,90 → 16,70 | 20,40 → 17,60 | 22,35 → 17,85 | 24,62 → 18,04 | 25,60 → 18,20 | -20,1 % |
| Windows | 1 | Coordonnée X modifiée · 2 RAF | 33,40 → 33,40 | 34,10 → 34,00 | 34,35 → 34,40 | 34,94 → 34,98 | 35,20 → 35,30 | -0,6 % |
| Windows | 1 | Même trame · traitement | 4,60 → 0,10 | 6,70 → 0,20 | 6,80 → 0,20 | 7,08 → 0,20 | 7,40 → 0,20 | -97,1 % |
| Windows | 1 | Même trame · 1 RAF | 16,60 → 16,50 | 18,30 → 17,60 | 22,50 → 17,90 | 27,86 → 18,00 | 36,30 → 18,30 | -20,2 % |
| Windows | 1 | Même trame · 2 RAF | 33,20 → 33,10 | 34,00 → 34,10 | 34,35 → 34,15 | 36,01 → 34,41 | 40,70 → 34,80 | +0,3 % |
| Windows | 1 | Z modifié · traitement | 4,30 → 1,60 | 5,80 → 2,40 | 6,95 → 2,50 | 8,64 → 3,00 | 9,60 → 8,80 | -64,0 % |
| Windows | 1 | Z modifié · 1 RAF | 17,00 → 16,80 | 20,10 → 17,70 | 22,05 → 17,85 | 23,51 → 17,97 | 24,00 → 18,10 | -19,4 % |
| Windows | 1 | Z modifié · 2 RAF | 33,40 → 33,60 | 34,20 → 34,30 | 34,30 → 34,65 | 34,73 → 34,98 | 35,00 → 35,10 | +0,4 % |
| Windows | 1 | Premier geste · traitement | 0,30 → 0,40 | — | — | — | 0,50 → 0,60 | — |
| Windows | 1 | Premier geste · 1 RAF | 19,60 → 19,30 | — | — | — | 20,10 → 19,50 | — |
| Windows | 1 | Premier geste · 2 RAF | 33,00 → 33,60 | — | — | — | 34,20 → 34,50 | — |
| Windows | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,20 | 0,30 → 0,30 | +0,0 % |
| Windows | 1 | Rotations · 1 RAF | 18,70 → 19,00 | 20,00 → 20,10 | 20,25 → 20,60 | 20,70 → 20,91 | 21,70 → 22,10 | +4,0 % |
| Windows | 1 | Rotations · 2 RAF | 33,40 → 33,20 | 34,10 → 34,10 | 34,20 → 34,35 | 34,30 → 34,54 | 34,50 → 35,00 | +0,4 % |
| Windows | 2 | Première réception · traitement | 44,30 → 46,50 | — | — | — | 70,70 → 47,40 | — |
| Windows | 2 | Première réception · 1 RAF | 53,90 → 56,10 | — | — | — | 83,30 → 56,40 | — |
| Windows | 2 | Première réception · 2 RAF | 66,30 → 65,50 | — | — | — | 87,50 → 67,60 | — |
| Windows | 2 | Après survol · traitement | 7,80 → 0,20 | 10,00 → 0,30 | 11,15 → 0,30 | 14,10 → 0,30 | 16,10 → 0,70 | -97,3 % |
| Windows | 2 | Après survol · 1 RAF | 19,60 → 16,60 | 22,70 → 17,30 | 28,30 → 17,95 | 33,11 → 18,00 | 34,30 → 18,10 | -37,7 % |
| Windows | 2 | Après survol · 2 RAF | 33,70 → 33,40 | 34,60 → 34,00 | 41,95 → 34,15 | 47,42 → 34,37 | 50,60 → 34,60 | -18,0 % |
| Windows | 2 | Coordonnée X modifiée · traitement | 6,90 → 1,60 | 9,50 → 2,10 | 10,85 → 2,25 | 11,73 → 2,79 | 12,80 → 3,70 | -79,2 % |
| Windows | 2 | Coordonnée X modifiée · 1 RAF | 17,60 → 16,60 | 22,70 → 17,20 | 25,85 → 17,65 | 27,44 → 17,84 | 28,80 → 18,30 | -31,7 % |
| Windows | 2 | Coordonnée X modifiée · 2 RAF | 33,40 → 33,20 | 34,60 → 34,40 | 36,35 → 34,50 | 37,45 → 34,64 | 41,50 → 34,80 | -5,1 % |
| Windows | 2 | Même trame · traitement | 9,10 → 0,10 | 11,30 → 0,20 | 11,65 → 0,20 | 12,99 → 0,20 | 14,20 → 0,30 | -98,2 % |
| Windows | 2 | Même trame · 1 RAF | 22,30 → 16,90 | 27,30 → 17,50 | 27,90 → 17,95 | 28,07 → 18,17 | 30,20 → 18,30 | -35,3 % |
| Windows | 2 | Même trame · 2 RAF | 33,30 → 33,20 | 34,60 → 34,00 | 38,50 → 34,25 | 40,57 → 34,30 | 47,80 → 34,80 | -11,0 % |
| Windows | 2 | Z modifié · traitement | 6,70 → 1,70 | 10,30 → 2,50 | 11,35 → 2,55 | 13,22 → 2,74 | 17,50 → 4,80 | -77,5 % |
| Windows | 2 | Z modifié · 1 RAF | 17,50 → 16,50 | 22,20 → 17,30 | 24,75 → 17,70 | 28,23 → 17,90 | 44,70 → 18,80 | -28,5 % |
| Windows | 2 | Z modifié · 2 RAF | 33,30 → 33,30 | 34,60 → 34,00 | 35,35 → 34,20 | 37,65 → 34,48 | 66,60 → 35,10 | -3,3 % |
| Windows | 2 | Premier geste · traitement | 0,40 → 0,30 | — | — | — | 0,50 → 0,70 | — |
| Windows | 2 | Premier geste · 1 RAF | 22,00 → 20,70 | — | — | — | 23,30 → 20,70 | — |
| Windows | 2 | Premier geste · 2 RAF | 34,20 → 33,40 | — | — | — | 35,00 → 33,80 | — |
| Windows | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,27 | 0,40 → 0,30 | +0,0 % |
| Windows | 2 | Rotations · 1 RAF | 20,80 → 20,70 | 22,80 → 22,60 | 23,15 → 23,05 | 23,40 → 23,66 | 24,30 → 26,30 | -1,7 % |
| Windows | 2 | Rotations · 2 RAF | 33,50 → 33,40 | 34,80 → 35,20 | 36,20 → 35,75 | 37,07 → 37,89 | 40,50 → 48,40 | -2,0 % |

</details>

<details>
<summary>0.65 initiale → 0.65 corrigée</summary>

| Moteur des données | Vues | Scénario | P50 | P90 | P95 | P99 | Max | Δ P95 |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| WASM | 1 | Première réception · traitement | 40,90 → 37,30 | — | — | — | 66,40 → 46,60 | — |
| WASM | 1 | Première réception · 1 RAF | 49,80 → 44,80 | — | — | — | 76,00 → 54,20 | — |
| WASM | 1 | Première réception · 2 RAF | 52,90 → 50,10 | — | — | — | 84,00 → 67,80 | — |
| WASM | 1 | Après survol · traitement | 0,30 → 0,20 | 0,40 → 0,30 | 0,50 → 0,30 | 0,57 → 0,37 | 0,60 → 0,60 | -40,0 % |
| WASM | 1 | Après survol · 1 RAF | 16,60 → 16,70 | 17,50 → 17,40 | 17,70 → 17,85 | 17,80 → 18,14 | 18,30 → 18,30 | +0,8 % |
| WASM | 1 | Après survol · 2 RAF | 33,30 → 33,10 | 34,30 → 33,90 | 34,70 → 34,10 | 34,77 → 34,37 | 35,10 → 35,00 | +0,0 % |
| WASM | 1 | Coordonnée X modifiée · traitement | 5,60 → 1,60 | 6,90 → 2,30 | 7,75 → 2,85 | 8,22 → 3,14 | 9,30 → 3,60 | -60,1 % |
| WASM | 1 | Coordonnée X modifiée · 1 RAF | 16,90 → 16,50 | 18,10 → 17,90 | 19,70 → 18,00 | 24,87 → 18,10 | 30,00 → 18,30 | -8,6 % |
| WASM | 1 | Coordonnée X modifiée · 2 RAF | 33,30 → 33,20 | 34,40 → 34,00 | 34,60 → 34,30 | 34,84 → 34,70 | 37,30 → 34,90 | -1,1 % |
| WASM | 1 | Même trame · traitement | 0,20 → 0,10 | 0,30 → 0,20 | 0,30 → 0,20 | 0,44 → 0,27 | 0,60 → 0,40 | -33,3 % |
| WASM | 1 | Même trame · 1 RAF | 16,80 → 16,60 | 17,80 → 17,90 | 17,85 → 17,95 | 17,97 → 18,00 | 18,20 → 18,30 | +0,8 % |
| WASM | 1 | Même trame · 2 RAF | 33,30 → 33,30 | 34,10 → 34,00 | 34,35 → 34,25 | 34,51 → 34,82 | 34,90 → 35,00 | -0,3 % |
| WASM | 1 | Z modifié · traitement | 1,90 → 1,70 | 2,20 → 2,70 | 2,35 → 2,80 | 3,07 → 3,50 | 6,10 → 4,10 | +21,7 % |
| WASM | 1 | Z modifié · 1 RAF | 16,70 → 16,70 | 17,60 → 17,70 | 17,65 → 18,10 | 17,81 → 18,34 | 22,60 → 18,90 | +1,4 % |
| WASM | 1 | Z modifié · 2 RAF | 33,50 → 33,10 | 34,30 → 34,00 | 34,70 → 34,15 | 34,77 → 34,55 | 34,80 → 35,00 | -1,5 % |
| WASM | 1 | Premier geste · traitement | 0,60 → 0,50 | — | — | — | 0,70 → 0,60 | — |
| WASM | 1 | Premier geste · 1 RAF | 21,00 → 19,20 | — | — | — | 21,60 → 19,70 | — |
| WASM | 1 | Premier geste · 2 RAF | 33,20 → 33,80 | — | — | — | 34,30 → 34,50 | — |
| WASM | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,27 → 0,27 | 0,70 → 0,30 | +0,0 % |
| WASM | 1 | Rotations · 1 RAF | 18,80 → 19,10 | 20,60 → 20,50 | 21,30 → 20,70 | 21,99 → 21,40 | 22,30 → 22,30 | -2,8 % |
| WASM | 1 | Rotations · 2 RAF | 33,30 → 33,40 | 34,20 → 33,90 | 34,45 → 34,05 | 35,02 → 34,38 | 36,70 → 35,00 | -0,1 % |
| WASM | 2 | Première réception · traitement | 42,70 → 58,70 | — | — | — | 56,60 → 66,80 | — |
| WASM | 2 | Première réception · 1 RAF | 54,10 → 70,10 | — | — | — | 66,30 → 82,70 | — |
| WASM | 2 | Première réception · 2 RAF | 66,90 → 81,30 | — | — | — | 74,70 → 88,60 | — |
| WASM | 2 | Après survol · traitement | 0,30 → 0,20 | 0,50 → 0,30 | 0,60 → 0,30 | 0,60 → 0,37 | 0,80 → 0,40 | -42,9 % |
| WASM | 2 | Après survol · 1 RAF | 16,80 → 16,70 | 17,70 → 17,90 | 18,10 → 18,00 | 18,20 → 18,07 | 18,40 → 18,40 | -0,6 % |
| WASM | 2 | Après survol · 2 RAF | 33,30 → 33,30 | 34,20 → 34,10 | 34,25 → 34,15 | 34,34 → 34,20 | 34,50 → 35,00 | -0,0 % |
| WASM | 2 | Coordonnée X modifiée · traitement | 6,60 → 1,50 | 12,30 → 2,10 | 12,60 → 2,70 | 14,10 → 3,01 | 15,90 → 3,10 | -77,0 % |
| WASM | 2 | Coordonnée X modifiée · 1 RAF | 17,20 → 16,70 | 27,20 → 17,40 | 29,50 → 17,85 | 31,56 → 18,10 | 34,00 → 18,30 | -39,2 % |
| WASM | 2 | Coordonnée X modifiée · 2 RAF | 33,40 → 33,50 | 35,20 → 34,30 | 38,80 → 34,35 | 47,72 → 34,68 | 51,20 → 35,00 | -11,5 % |
| WASM | 2 | Même trame · traitement | 0,20 → 0,10 | 0,40 → 0,20 | 0,45 → 0,20 | 0,50 → 0,27 | 0,50 → 0,40 | -33,3 % |
| WASM | 2 | Même trame · 1 RAF | 16,90 → 16,40 | 17,70 → 17,70 | 17,85 → 18,00 | 17,97 → 18,17 | 18,30 → 18,20 | +0,8 % |
| WASM | 2 | Même trame · 2 RAF | 33,30 → 33,10 | 34,10 → 34,10 | 34,30 → 34,40 | 34,71 → 34,85 | 34,90 → 35,20 | +0,3 % |
| WASM | 2 | Z modifié · traitement | 2,20 → 1,90 | 4,20 → 2,50 | 4,45 → 2,80 | 4,81 → 3,07 | 6,20 → 4,20 | -37,1 % |
| WASM | 2 | Z modifié · 1 RAF | 16,60 → 16,90 | 17,40 → 17,80 | 17,60 → 17,95 | 18,09 → 18,00 | 18,70 → 18,20 | +2,0 % |
| WASM | 2 | Z modifié · 2 RAF | 33,40 → 33,40 | 34,30 → 34,20 | 34,70 → 34,60 | 34,97 → 34,90 | 35,40 → 35,10 | -0,3 % |
| WASM | 2 | Premier geste · traitement | 0,30 → 0,30 | — | — | — | 0,70 → 0,30 | — |
| WASM | 2 | Premier geste · 1 RAF | 22,80 → 20,10 | — | — | — | 23,50 → 22,10 | — |
| WASM | 2 | Premier geste · 2 RAF | 34,40 → 33,80 | — | — | — | 37,30 → 33,90 | — |
| WASM | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,25 | 0,27 → 0,30 | 0,30 → 0,40 | +0,0 % |
| WASM | 2 | Rotations · 1 RAF | 20,50 → 20,80 | 24,30 → 22,90 | 25,05 → 23,30 | 27,62 → 23,88 | 29,60 → 25,50 | -7,5 % |
| WASM | 2 | Rotations · 2 RAF | 33,30 → 33,40 | 35,00 → 34,40 | 36,90 → 35,90 | 45,49 → 36,67 | 50,40 → 50,00 | -6,9 % |
| Windows | 1 | Première réception · traitement | 38,00 → 38,00 | — | — | — | 38,80 → 41,40 | — |
| Windows | 1 | Première réception · 1 RAF | 44,90 → 44,60 | — | — | — | 45,70 → 47,90 | — |
| Windows | 1 | Première réception · 2 RAF | 49,00 → 51,70 | — | — | — | 49,30 → 51,70 | — |
| Windows | 1 | Après survol · traitement | 0,20 → 0,20 | 0,30 → 0,30 | 0,40 → 0,40 | 0,40 → 0,54 | 0,70 → 0,60 | +0,0 % |
| Windows | 1 | Après survol · 1 RAF | 16,50 → 16,90 | 17,90 → 17,80 | 17,95 → 17,80 | 18,00 → 17,87 | 18,20 → 18,10 | -0,8 % |
| Windows | 1 | Après survol · 2 RAF | 33,70 → 33,50 | 34,30 → 34,10 | 34,75 → 34,60 | 35,07 → 34,90 | 35,30 → 35,20 | -1,1 % |
| Windows | 1 | Coordonnée X modifiée · traitement | 5,50 → 1,80 | 6,70 → 2,70 | 8,00 → 2,85 | 8,07 → 2,97 | 10,50 → 3,50 | -64,4 % |
| Windows | 1 | Coordonnée X modifiée · 1 RAF | 16,80 → 16,50 | 19,10 → 17,60 | 21,10 → 17,80 | 26,96 → 18,04 | 39,30 → 18,10 | -16,4 % |
| Windows | 1 | Coordonnée X modifiée · 2 RAF | 33,20 → 33,10 | 34,00 → 34,00 | 34,15 → 34,15 | 34,34 → 34,41 | 41,80 → 34,80 | -0,0 % |
| Windows | 1 | Même trame · traitement | 0,20 → 0,10 | 0,30 → 0,20 | 0,30 → 0,20 | 0,40 → 0,20 | 0,50 → 0,30 | -33,3 % |
| Windows | 1 | Même trame · 1 RAF | 16,60 → 16,60 | 17,40 → 17,90 | 17,75 → 18,05 | 17,84 → 18,17 | 18,30 → 18,20 | +0,6 % |
| Windows | 1 | Même trame · 2 RAF | 33,30 → 33,30 | 34,20 → 34,40 | 34,60 → 34,70 | 34,80 → 34,87 | 35,00 → 35,10 | -0,1 % |
| Windows | 1 | Z modifié · traitement | 2,10 → 2,00 | 3,10 → 3,00 | 3,60 → 3,05 | 4,14 → 3,17 | 5,80 → 3,40 | -36,5 % |
| Windows | 1 | Z modifié · 1 RAF | 16,80 → 16,60 | 17,50 → 17,40 | 17,85 → 17,60 | 18,00 → 17,84 | 32,90 → 18,30 | +0,3 % |
| Windows | 1 | Z modifié · 2 RAF | 33,40 → 33,30 | 34,10 → 34,00 | 34,95 → 34,30 | 35,00 → 34,57 | 50,00 → 34,80 | -1,4 % |
| Windows | 1 | Premier geste · traitement | 0,40 → 0,70 | — | — | — | 0,50 → 1,20 | — |
| Windows | 1 | Premier geste · 1 RAF | 18,00 → 20,20 | — | — | — | 19,10 → 21,10 | — |
| Windows | 1 | Premier geste · 2 RAF | 32,80 → 32,50 | — | — | — | 33,00 → 33,30 | — |
| Windows | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,27 | 0,30 → 0,30 | -20,0 % |
| Windows | 1 | Rotations · 1 RAF | 18,90 → 19,10 | 20,80 → 20,10 | 21,05 → 20,45 | 21,52 → 21,83 | 21,80 → 22,20 | -2,9 % |
| Windows | 1 | Rotations · 2 RAF | 33,10 → 33,70 | 33,90 → 34,20 | 34,05 → 34,30 | 34,14 → 35,00 | 34,60 → 37,50 | +0,7 % |
| Windows | 2 | Première réception · traitement | 40,90 → 41,10 | — | — | — | 42,60 → 42,20 | — |
| Windows | 2 | Première réception · 1 RAF | 51,20 → 50,10 | — | — | — | 52,10 → 52,10 | — |
| Windows | 2 | Première réception · 2 RAF | 64,00 → 60,90 | — | — | — | 66,20 → 64,40 | — |
| Windows | 2 | Après survol · traitement | 0,30 → 0,20 | 0,50 → 0,30 | 0,50 → 0,35 | 0,60 → 0,47 | 1,00 → 0,60 | -22,2 % |
| Windows | 2 | Après survol · 1 RAF | 16,50 → 16,60 | 17,60 → 17,60 | 17,85 → 17,90 | 18,17 → 18,04 | 22,20 → 18,10 | +0,6 % |
| Windows | 2 | Après survol · 2 RAF | 33,60 → 33,40 | 34,50 → 34,10 | 34,70 → 34,25 | 34,98 → 34,61 | 35,10 → 35,10 | -1,3 % |
| Windows | 2 | Coordonnée X modifiée · traitement | 7,80 → 1,90 | 12,70 → 2,80 | 13,60 → 3,05 | 14,97 → 3,34 | 16,80 → 4,00 | -76,8 % |
| Windows | 2 | Coordonnée X modifiée · 1 RAF | 18,90 → 16,60 | 28,10 → 17,60 | 30,10 → 17,90 | 33,55 → 18,00 | 36,40 → 18,00 | -41,2 % |
| Windows | 2 | Coordonnée X modifiée · 2 RAF | 33,60 → 33,20 | 35,30 → 34,00 | 39,70 → 34,20 | 47,95 → 34,54 | 50,50 → 34,80 | -13,9 % |
| Windows | 2 | Même trame · traitement | 0,20 → 0,20 | 0,30 → 0,20 | 0,45 → 0,30 | 0,50 → 0,37 | 0,60 → 0,40 | -33,3 % |
| Windows | 2 | Même trame · 1 RAF | 16,60 → 16,80 | 17,60 → 17,50 | 17,85 → 17,90 | 18,11 → 18,15 | 18,30 → 18,40 | -0,8 % |
| Windows | 2 | Même trame · 2 RAF | 33,20 → 33,50 | 33,90 → 34,10 | 34,25 → 34,55 | 34,75 → 34,70 | 34,90 → 35,60 | +0,1 % |
| Windows | 2 | Z modifié · traitement | 2,60 → 2,10 | 3,60 → 3,30 | 4,10 → 3,40 | 5,22 → 3,50 | 6,30 → 3,80 | -28,4 % |
| Windows | 2 | Z modifié · 1 RAF | 16,40 → 16,60 | 17,50 → 17,50 | 17,85 → 17,50 | 18,04 → 17,88 | 18,20 → 18,10 | -2,5 % |
| Windows | 2 | Z modifié · 2 RAF | 33,30 → 33,10 | 34,00 → 33,90 | 34,45 → 34,20 | 35,10 → 34,31 | 35,70 → 34,50 | -0,7 % |
| Windows | 2 | Premier geste · traitement | 0,30 → 0,30 | — | — | — | 0,50 → 0,30 | — |
| Windows | 2 | Premier geste · 1 RAF | 22,60 → 21,50 | — | — | — | 22,70 → 23,20 | — |
| Windows | 2 | Premier geste · 2 RAF | 33,50 → 33,40 | — | — | — | 33,70 → 33,60 | — |
| Windows | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,20 | 0,40 → 0,20 | +0,0 % |
| Windows | 2 | Rotations · 1 RAF | 20,50 → 20,40 | 21,40 → 23,60 | 21,60 → 24,15 | 23,38 → 24,86 | 26,70 → 25,90 | +13,2 % |
| Windows | 2 | Rotations · 2 RAF | 33,50 → 33,30 | 34,20 → 34,50 | 34,90 → 35,65 | 37,98 → 37,38 | 45,00 → 50,80 | +2,1 % |

</details>

<details>
<summary>0.64 → 0.65 corrigée, contre-épreuve</summary>

| Moteur des données | Vues | Scénario | P50 | P90 | P95 | P99 | Max | Δ P95 |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| WASM | 1 | Première réception · traitement | 45,70 → 37,20 | — | — | — | 53,20 → 40,30 | — |
| WASM | 1 | Première réception · 1 RAF | 53,10 → 43,90 | — | — | — | 64,50 → 47,20 | — |
| WASM | 1 | Première réception · 2 RAF | 61,60 → 51,20 | — | — | — | 68,00 → 60,30 | — |
| WASM | 1 | Après survol · traitement | 4,00 → 0,20 | 5,60 → 0,30 | 7,05 → 0,30 | 8,00 → 0,37 | 10,70 → 0,40 | -95,7 % |
| WASM | 1 | Après survol · 1 RAF | 16,90 → 16,50 | 19,70 → 17,20 | 21,45 → 17,85 | 22,18 → 17,97 | 23,20 → 18,00 | -16,8 % |
| WASM | 1 | Après survol · 2 RAF | 33,10 → 33,30 | 34,00 → 34,20 | 34,45 → 34,45 | 34,95 → 34,73 | 35,40 → 35,00 | +0,0 % |
| WASM | 1 | Coordonnée X modifiée · traitement | 5,30 → 1,80 | 6,70 → 2,50 | 7,15 → 2,60 | 8,11 → 3,19 | 8,60 → 3,70 | -63,6 % |
| WASM | 1 | Coordonnée X modifiée · 1 RAF | 16,80 → 16,70 | 18,00 → 17,70 | 20,55 → 17,95 | 24,74 → 18,12 | 28,00 → 18,30 | -12,7 % |
| WASM | 1 | Coordonnée X modifiée · 2 RAF | 33,20 → 33,50 | 34,10 → 34,40 | 34,45 → 34,55 | 34,74 → 34,67 | 34,90 → 35,10 | +0,3 % |
| WASM | 1 | Même trame · traitement | 4,60 → 0,10 | 7,70 → 0,20 | 8,35 → 0,20 | 8,59 → 0,27 | 10,10 → 0,30 | -97,6 % |
| WASM | 1 | Même trame · 1 RAF | 16,80 → 16,60 | 19,90 → 17,60 | 21,75 → 17,80 | 32,73 → 17,98 | 37,90 → 18,30 | -18,2 % |
| WASM | 1 | Même trame · 2 RAF | 33,30 → 33,30 | 34,20 → 34,10 | 34,60 → 34,50 | 38,68 → 34,77 | 49,00 → 35,10 | -1,2 % |
| WASM | 1 | Z modifié · traitement | 3,90 → 1,70 | 6,00 → 2,60 | 6,65 → 2,85 | 7,39 → 2,97 | 8,10 → 5,00 | -54,4 % |
| WASM | 1 | Z modifié · 1 RAF | 16,80 → 16,50 | 18,10 → 17,40 | 19,35 → 17,85 | 21,46 → 18,00 | 23,40 → 22,60 | -7,8 % |
| WASM | 1 | Z modifié · 2 RAF | 33,60 → 33,40 | 34,10 → 34,40 | 34,75 → 34,45 | 34,97 → 35,04 | 35,30 → 35,40 | -1,1 % |
| WASM | 1 | Premier geste · traitement | 0,50 → 0,40 | — | — | — | 0,60 → 0,40 | — |
| WASM | 1 | Premier geste · 1 RAF | 18,30 → 19,50 | — | — | — | 19,80 → 19,90 | — |
| WASM | 1 | Premier geste · 2 RAF | 33,00 → 33,10 | — | — | — | 34,50 → 33,60 | — |
| WASM | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,25 → 0,20 | 0,30 → 0,27 | 0,30 → 0,40 | +0,0 % |
| WASM | 1 | Rotations · 1 RAF | 18,80 → 19,10 | 20,20 → 19,90 | 20,30 → 20,30 | 20,58 → 20,71 | 21,50 → 21,00 | +0,2 % |
| WASM | 1 | Rotations · 2 RAF | 33,30 → 33,40 | 34,20 → 34,40 | 34,45 → 34,65 | 34,75 → 34,96 | 35,00 → 35,80 | +0,6 % |
| WASM | 2 | Première réception · traitement | 41,70 → 42,70 | — | — | — | 50,00 → 55,50 | — |
| WASM | 2 | Première réception · 1 RAF | 52,20 → 52,20 | — | — | — | 62,10 → 66,10 | — |
| WASM | 2 | Première réception · 2 RAF | 60,70 → 64,10 | — | — | — | 66,40 → 70,60 | — |
| WASM | 2 | Après survol · traitement | 7,10 → 0,20 | 11,30 → 0,30 | 11,60 → 0,30 | 15,94 → 0,30 | 17,80 → 0,40 | -98,0 % |
| WASM | 2 | Après survol · 1 RAF | 17,70 → 16,90 | 28,70 → 17,60 | 33,15 → 17,75 | 35,10 → 17,97 | 41,70 → 18,10 | -46,5 % |
| WASM | 2 | Après survol · 2 RAF | 33,60 → 33,50 | 34,80 → 34,30 | 45,30 → 34,40 | 50,28 → 34,92 | 50,50 → 36,00 | -24,1 % |
| WASM | 2 | Coordonnée X modifiée · traitement | 7,10 → 1,30 | 8,90 → 2,20 | 9,35 → 3,05 | 10,45 → 3,31 | 12,60 → 10,20 | -74,5 % |
| WASM | 2 | Coordonnée X modifiée · 1 RAF | 17,50 → 16,60 | 21,00 → 17,40 | 22,30 → 17,65 | 24,83 → 17,87 | 26,20 → 18,10 | -22,6 % |
| WASM | 2 | Coordonnée X modifiée · 2 RAF | 33,30 → 33,10 | 34,20 → 34,20 | 34,70 → 34,70 | 34,85 → 35,21 | 46,90 → 35,30 | -0,7 % |
| WASM | 2 | Même trame · traitement | 9,10 → 0,10 | 12,70 → 0,20 | 13,15 → 0,25 | 13,57 → 0,37 | 16,40 → 0,40 | -98,2 % |
| WASM | 2 | Même trame · 1 RAF | 22,10 → 16,80 | 27,70 → 17,40 | 27,70 → 17,85 | 29,87 → 18,18 | 33,40 → 18,30 | -37,2 % |
| WASM | 2 | Même trame · 2 RAF | 33,90 → 33,30 | 37,70 → 34,30 | 39,70 → 34,35 | 48,37 → 34,89 | 58,30 → 35,10 | -14,1 % |
| WASM | 2 | Z modifié · traitement | 7,20 → 1,60 | 9,90 → 2,20 | 11,05 → 2,60 | 11,61 → 2,67 | 11,80 → 3,80 | -76,5 % |
| WASM | 2 | Z modifié · 1 RAF | 17,80 → 16,70 | 26,40 → 17,70 | 26,85 → 17,95 | 27,60 → 18,10 | 30,00 → 20,60 | -34,3 % |
| WASM | 2 | Z modifié · 2 RAF | 33,40 → 33,40 | 34,70 → 34,10 | 35,15 → 34,25 | 38,77 → 34,72 | 42,70 → 35,00 | -2,6 % |
| WASM | 2 | Premier geste · traitement | 0,30 → 0,40 | — | — | — | 0,60 → 0,50 | — |
| WASM | 2 | Premier geste · 1 RAF | 20,00 → 20,60 | — | — | — | 20,50 → 23,00 | — |
| WASM | 2 | Premier geste · 2 RAF | 32,80 → 32,80 | — | — | — | 33,00 → 33,40 | — |
| WASM | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,27 | 0,50 → 0,40 | +0,0 % |
| WASM | 2 | Rotations · 1 RAF | 20,30 → 20,30 | 22,20 → 21,60 | 22,55 → 22,05 | 23,05 → 23,10 | 23,70 → 31,30 | -0,7 % |
| WASM | 2 | Rotations · 2 RAF | 33,40 → 33,40 | 34,40 → 34,20 | 35,15 → 36,80 | 36,61 → 46,01 | 50,30 → 57,30 | +1,6 % |
| Windows | 1 | Première réception · traitement | 37,50 → 38,60 | — | — | — | 42,00 → 51,00 | — |
| Windows | 1 | Première réception · 1 RAF | 45,00 → 45,60 | — | — | — | 49,10 → 57,90 | — |
| Windows | 1 | Première réception · 2 RAF | 49,20 → 52,50 | — | — | — | 53,00 → 66,10 | — |
| Windows | 1 | Après survol · traitement | 4,60 → 0,20 | 6,50 → 0,30 | 7,00 → 0,40 | 8,06 → 0,40 | 14,70 → 0,50 | -95,6 % |
| Windows | 1 | Après survol · 1 RAF | 16,80 → 16,60 | 18,10 → 17,60 | 22,00 → 17,75 | 24,20 → 17,87 | 26,20 → 18,20 | -17,7 % |
| Windows | 1 | Après survol · 2 RAF | 33,10 → 33,20 | 34,10 → 34,10 | 34,55 → 34,45 | 34,87 → 34,68 | 35,50 → 35,20 | +0,3 % |
| Windows | 1 | Coordonnée X modifiée · traitement | 4,50 → 1,50 | 6,20 → 2,40 | 7,00 → 2,65 | 7,73 → 3,37 | 8,50 → 4,70 | -64,9 % |
| Windows | 1 | Coordonnée X modifiée · 1 RAF | 16,90 → 16,60 | 19,70 → 17,50 | 21,70 → 18,15 | 23,81 → 18,30 | 26,70 → 19,70 | -17,5 % |
| Windows | 1 | Coordonnée X modifiée · 2 RAF | 33,20 → 33,20 | 33,90 → 34,10 | 34,05 → 34,50 | 34,27 → 34,82 | 35,20 → 35,40 | +1,0 % |
| Windows | 1 | Même trame · traitement | 4,80 → 0,10 | 6,60 → 0,20 | 7,45 → 0,20 | 8,36 → 0,30 | 9,90 → 0,80 | -97,4 % |
| Windows | 1 | Même trame · 1 RAF | 16,70 → 16,90 | 21,30 → 17,90 | 25,40 → 18,00 | 29,26 → 18,21 | 33,20 → 18,40 | -30,5 % |
| Windows | 1 | Même trame · 2 RAF | 33,40 → 33,40 | 34,30 → 34,00 | 34,75 → 34,20 | 39,10 → 34,51 | 50,10 → 35,10 | -1,6 % |
| Windows | 1 | Z modifié · traitement | 4,70 → 1,80 | 6,20 → 2,50 | 6,55 → 2,90 | 7,31 → 3,04 | 10,50 → 4,00 | -55,7 % |
| Windows | 1 | Z modifié · 1 RAF | 16,90 → 16,50 | 19,20 → 17,30 | 20,35 → 17,75 | 23,33 → 18,53 | 26,20 → 18,80 | -11,1 % |
| Windows | 1 | Z modifié · 2 RAF | 33,40 → 33,30 | 34,20 → 34,00 | 34,40 → 34,30 | 34,50 → 34,86 | 37,40 → 35,10 | +0,1 % |
| Windows | 1 | Premier geste · traitement | 0,40 → 0,40 | — | — | — | 0,40 → 0,50 | — |
| Windows | 1 | Premier geste · 1 RAF | 18,70 → 18,50 | — | — | — | 19,20 → 19,50 | — |
| Windows | 1 | Premier geste · 2 RAF | 33,60 → 33,70 | — | — | — | 33,90 → 34,00 | — |
| Windows | 1 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,20 | 0,20 → 0,40 | -0,0 % |
| Windows | 1 | Rotations · 1 RAF | 18,50 → 19,20 | 19,60 → 20,50 | 19,75 → 21,00 | 20,92 → 21,07 | 21,80 → 22,60 | +2,3 % |
| Windows | 1 | Rotations · 2 RAF | 33,10 → 33,40 | 34,00 → 34,10 | 34,20 → 34,35 | 34,47 → 35,06 | 46,40 → 35,30 | -0,1 % |
| Windows | 2 | Première réception · traitement | 48,10 → 48,80 | — | — | — | 54,30 → 54,60 | — |
| Windows | 2 | Première réception · 1 RAF | 58,00 → 60,00 | — | — | — | 65,10 → 67,10 | — |
| Windows | 2 | Première réception · 2 RAF | 66,70 → 70,00 | — | — | — | 68,70 → 80,80 | — |
| Windows | 2 | Après survol · traitement | 7,20 → 0,20 | 10,60 → 0,40 | 11,85 → 0,40 | 12,32 → 0,47 | 13,90 → 0,50 | -96,9 % |
| Windows | 2 | Après survol · 1 RAF | 17,90 → 16,80 | 25,10 → 17,80 | 26,35 → 18,00 | 29,08 → 18,17 | 34,40 → 18,30 | -31,3 % |
| Windows | 2 | Après survol · 2 RAF | 33,60 → 33,50 | 34,90 → 34,50 | 35,95 → 34,75 | 38,76 → 34,80 | 58,80 → 35,10 | -3,3 % |
| Windows | 2 | Coordonnée X modifiée · traitement | 7,40 → 1,80 | 10,30 → 3,30 | 12,15 → 3,40 | 14,93 → 3,75 | 18,50 → 4,50 | -73,0 % |
| Windows | 2 | Coordonnée X modifiée · 1 RAF | 17,60 → 16,70 | 26,60 → 17,60 | 28,10 → 17,75 | 36,96 → 18,01 | 41,00 → 18,50 | -35,9 % |
| Windows | 2 | Coordonnée X modifiée · 2 RAF | 33,50 → 33,40 | 34,90 → 34,20 | 35,65 → 34,35 | 45,65 → 34,57 | 50,60 → 34,80 | -3,6 % |
| Windows | 2 | Même trame · traitement | 8,00 → 0,10 | 11,40 → 0,20 | 11,50 → 0,20 | 12,96 → 0,27 | 14,70 → 0,50 | -98,1 % |
| Windows | 2 | Même trame · 1 RAF | 19,30 → 16,40 | 24,40 → 17,00 | 25,65 → 17,40 | 27,80 → 18,05 | 30,30 → 18,20 | -32,2 % |
| Windows | 2 | Même trame · 2 RAF | 33,50 → 33,10 | 34,50 → 33,90 | 34,80 → 34,15 | 41,73 → 34,48 | 47,90 → 34,80 | -1,7 % |
| Windows | 2 | Z modifié · traitement | 8,10 → 1,90 | 11,60 → 2,80 | 12,55 → 3,05 | 14,19 → 3,24 | 14,70 → 3,90 | -74,4 % |
| Windows | 2 | Z modifié · 1 RAF | 19,10 → 16,70 | 26,30 → 17,90 | 28,40 → 17,90 | 30,95 → 18,08 | 41,40 → 18,20 | -36,4 % |
| Windows | 2 | Z modifié · 2 RAF | 33,50 → 33,20 | 35,00 → 34,30 | 39,00 → 34,35 | 47,92 → 34,47 | 74,60 → 34,90 | -11,9 % |
| Windows | 2 | Premier geste · traitement | 0,30 → 0,30 | — | — | — | 0,40 → 0,60 | — |
| Windows | 2 | Premier geste · 1 RAF | 21,40 → 20,10 | — | — | — | 22,40 → 22,70 | — |
| Windows | 2 | Premier geste · 2 RAF | 33,40 → 33,00 | — | — | — | 33,70 → 33,10 | — |
| Windows | 2 | Rotations · traitement | 0,10 → 0,10 | 0,20 → 0,20 | 0,20 → 0,25 | 0,27 → 0,30 | 0,30 → 0,30 | +25,0 % |
| Windows | 2 | Rotations · 1 RAF | 21,20 → 21,40 | 22,80 → 23,90 | 23,70 → 25,00 | 24,41 → 25,80 | 24,90 → 29,90 | +4,4 % |
| Windows | 2 | Rotations · 2 RAF | 33,70 → 33,80 | 34,80 → 37,70 | 35,80 → 42,30 | 36,82 → 45,22 | 41,10 → 47,00 | +10,3 % |

</details>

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
