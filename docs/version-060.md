# MATLAB Free 0.60.0

## Comparer deux interpolations

Ouvrir [compare060.m](../examples/compare060.m) et lancer la section. Trois panneaux montrent la température reconstruite à partir de huit mesures, puis la différence entre les deux interpolations. Activer **Axes X** et **Curseur X**. Dans la courbe du bas, appuyer sur + pour examiner l’écart, puis sur les flèches. Entrée fixe un échantillon de référence. La touche 0 restaure le domaine horizontal de chaque panneau lié. Le curseur prend l’échantillon le plus proche.

Le zoom transmet les limites X aux courbes de même échelle (linéaire ou logarithmique) et de même unité de lecture saisie. Le nouveau domaine doit tenir entièrement dans la courbe destinataire et respecter le zoom maximal de 64×. Les ordonnées restent indépendantes. Les histogrammes, cartes et courbes paramétriques exclues de la synchronisation gardent leurs propres limites. Une unité saisie annote la valeur brute sans la convertir. Les légendes de script ne définissent pas automatiquement l’unité de lecture.

Pour partager le calcul, saisir les unités de lecture puis exporter depuis la courbe. Le CSV contient les points visibles et, si A est fixé, les différences à ce point. Il utilise un point décimal, des virgules et l’encodage UTF-8. Dans VS Code, choisir un **nouveau fichier local**. Annuler laisse le disque intact et l’extension refuse de remplacer un fichier. Réduire la sélection si elle dépasse 32 millions de caractères environ.

## Reproduire une vue 3D

Dans [figures.m](../examples/figures.m), ouvrir **Angles** sur la surface. Les flèches règlent l’azimut puis l’élévation en degrés, Tab passe d’un réglage à l’autre. Activer **Synchroniser** pour comparer les orientations. Mémoriser le cadrage, passer en XY, puis rappeler la vue. Dans le canevas, les crochets parcourent les sommets et Entrée fixe A. Exporter donne les coordonnées des points A et courant (courant seul sans A), leur indice à partir de 1 et les angles. Les points sont ceux du modèle affiché. Une surface projective ne garantit pas la visibilité d’un point caché.

## Séparer les voies et isoler les écarts

1. Ouvrir [filter060.mdl](../examples/filter060.mdl), régler la durée à 2 s et le pas à 0,01 s. Simuler puis choisir **Voies séparées**. Une seule base de temps et deux curseurs traversent toutes les voies. Chaque voie conserve sa propre échelle verticale. Les compteurs de pas concernent le pilote de simulation ordinaire. Les solveurs spécialisés peuvent les omettre.
2. Pour comparer des intégrations, ouvrir [feedback.mdl](../examples/feedback.mdl), durée 5 s et pas 0,01 s. Simuler à pas fixe, choisir **Garder la référence**, puis relancer avec un autre solveur sur la même grille.
3. Choisir **Écart seul**. Les courbes et statistiques donnent la différence signée entre le nouveau résultat et la référence. Chaque axe est centré sur zéro. Un glissement réduit la fenêtre. **Pic |Δ|** sélectionne le maximum absolu des voies visibles dans cette fenêtre. Masquer les voies d’unités différentes avant de comparer des amplitudes. L’étiquette du pic indique sa voie.
4. Choisir ms ou µs pour convertir les instants, y compris dans le CSV. Chaque voie exportée comporte le signal courant et, en comparaison, la référence et la différence. Les libellés de sources sont conservés. Une voie masquée est exclue.

Les deux simulations doivent partager le système, les instants exacts et les voies dans le même ordre. Un changement de système ou une modification du schéma dans le studio libère la référence. Aucune interpolation automatique des simulations.

## Étendre les calculs

- [Données creuses, projets de classes et interpolation](donnees-060.md)
- [Écritures matricielles et transformées inverses](calcul-060.md)
- [Filtres discrets et réseau électrothermique](simulation-060.md)
- [Compatibilité et limites](compatibilite.md)
