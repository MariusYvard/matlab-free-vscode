# MATLAB Free 0.63.0

## Essayer la version

Dans un espace de confiance, ouvrir [main063.m](../examples/project063/main063.m) avec son dossier de classes. Exécuter le fichier. Les trois lignes affichent les lectures initiales, les arguments transmis puis les valeurs après mutation. La dernière contient 22, 21, 18 et 25. [Règles et limites des objets](objets-063.md).

Ouvrir [joule063.mdl](../examples/joule063.mdl) ou [filter063.mdl](../examples/filter063.mdl) et lancer la simulation. Dans le Scope, H et B visent le maximum et le minimum visibles de la première voie affichée. N et P rejoignent le prochain pic local ou le précédent, en s'arrêtant au début d'un plateau. M active les deux curseurs. Maintenir Maj pour déplacer A. Un pic exige un échantillon plus bas de chaque côté. Les extrémités sont exclues. [Modèles, unités et hypothèses](simulation-063.md).

```matlab
P = polyshape([0 1 0],[0 0 1]);
[x,y] = centroid(P);
disp([area(P) perimeter(P) x y])
[in,on] = isinterior(P,[0;0.1;1],[0.2;0.3;1]);
disp([in on])
[K,E] = ellipke([0 0.5 0.999]);
disp([K; E])
```

## Étendue des fonctions

Les sept expressions qui échouaient en 0.62 figurent dans [le script de référence](../test/parity/library063_cases.m). Les deux moteurs partagent une implémentation Rust avec libm. Le comparateur contrôle les dimensions, le type et les valeurs des 35 sorties (138 éléments) avec une tolérance de 2 × 10⁻¹² absolue et relative. Exécuter `python test/parity/library063.py --scipy` avec MFV_CLI défini pour les contrôles locaux. En CI, MATLAB exécute le même script et enregistre ses résultats MAT pour le CLI et les modes portable, natif et automatique.

- [ellipke](https://www.mathworks.com/help/matlab/ref/ellipke.html) utilise le paramètre réel M entre 0 et 1. La moyenne arithmético-géométrique fournit les deux intégrales. Le moteur limite la tolérance au plus à la précision machine.
- [erfcx](https://www.mathworks.com/help/matlab/ref/erfcx.html) utilise une série asymptotique dans la queue positive. Les fonctions erf, erfc, gamma, gammaln, beta et betaln visent les arguments réels. Les deux paramètres de beta doivent être positifs. Les [fonctions de Bessel](https://www.mathworks.com/help/matlab/ref/besselj.html) J et Y couvrent des ordres entiers bornés. Les ordres fractionnaires et les arguments complexes restent exclus.
- Les matrices de Hilbert et de Pascal incluent `pascal(n,1)`. La variante tournée de Pascal reste exclue.
- [polyshape](https://www.mathworks.com/help/matlab/ref/polyshape.html) accepte un anneau simple de 3 à 1 024 sommets. Le moteur calcule aire, périmètre, centroïde, [boîte englobante](https://www.mathworks.com/help/matlab/ref/polyshape.boundingbox.html), frontière et inclusion. Translation et rotation rendent un nouveau polygone. Les contours croisés, trous et régions multiples restent hors périmètre. Les tests comparent les bornes et la fermeture du contour sans imposer l'ordre des sommets. Les objets doivent être retirés avant l'export MAT numérique.

## Architecture et reprise

Le journal natif tente un point de reprise à la limite des 1 024 entrées. Le moteur écrit en mémoire un état canonique numérique ou mixte, borné à 2 Mio. La restauration vérifie le contenu et exige une session vide. Si l'état n'est pas représentable et que le journal est plein, le worker rejoue les opérations validées en WASM. Le journal de l'hôte conserve ses propres limites de 512 entrées et 16 Mio. Les deux journaux compressent les répétitions courtes à partir de la 129e entrée, par groupes de 64. Chaque commande reste exécutée, comptabilisée et rejouée. La limite de reprise est de 8 192 écritures par journal entre deux remplacements. Un handle est reconstruit en rejouant ses sources et ses mutations. Les séquences arbitraires de plus de 512 mutations distinctes sur des objets ne sont pas garanties après perte de l'hôte.

Le Scope conserve les chemins de la fenêtre courante jusqu'à 500 000 points. Une nouvelle simulation, un changement de référence, de dimensions, de voie ou d'intervalle les invalide. Les surfaces Canvas conservent le tri des faces tant que la caméra ne tourne pas. WebGL garde sa projection indépendante.

Le [lot calcul](calcul-063.md) isole la sélection des lignes matricielles et l'instrumentation FFT. Le banc court et le banc long conservent les mesures brutes et les pauses Node. Les deux compilations Apple Silicon sont comparées séparément sur ARM. La comparaison entre versions reste stricte, octet par octet. La comparaison entre compilateurs conserve les différences et échoue au-delà de 10⁻¹⁰ par composante, rapporté au maximum de 1 et des deux amplitudes.
