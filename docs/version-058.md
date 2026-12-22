# MATLAB Free 0.58.0 · Lire et mesurer une figure

## Comparer deux points

Exécuter une section, puis survoler une courbe pour lire les coordonnées de l’échantillon le plus proche. Cliquer pour conserver un repère. En déplaçant le pointeur, les deux écarts indiquent le point courant moins le point fixé. Sur un axe logarithmique, les écarts portent sur les valeurs des données.

```matlab
t=0:0.01:6;
y=exp(-0.4*t).*sin(5*t);
plot(t,y)
```

La molette agrandit la zone sous le pointeur. Faire glisser la courbe agrandie pour la déplacer. Au clavier, utiliser les flèches pour parcourir les données, Entrée pour le repère, Échap pour le retirer et 0 pour revenir au cadrage initial. Ces interactions s’inspirent des [outils des axes MATLAB](https://www.mathworks.com/help/matlab/creating_plots/control-axes-interactions.html). Elles n’implémentent pas l’API graphique de MATLAB.

## Examiner une surface

Choisir XY pour voir le relief de dessus, XZ ou YZ pour juger son amplitude de profil. Le bouton 3D rétablit la perspective de travail. Comparer les facettes en masquant la grille ou en basculant entre maillage et surface. Les projections restent orthographiques. Le repère 2D et les réglages de caméra sont propres à la vue.

## Lire le signal d’un modèle

Ouvrir [atelier.mdl](../examples/atelier.mdl), lancer la simulation et afficher les statistiques. Isoler une plage dans le Scope et comparer les extrema, l’amplitude crête à crête, la moyenne et la valeur efficace des voies visibles. Chaque échantillon a le même poids, même si les instants sont irréguliers. Le fond sombre est indépendant du thème de l’éditeur. Le [panneau de statistiques de Simulink](https://www.mathworks.com/help/simulink/ug/signal-statistics-panel.html) sert de référence pour cette interaction.

## Six chantiers issus du bilan 0.57

| Chantier | Évolution | Contrôle |
|---|---|---|
| Sorties répétées | Premier texte immédiat, regroupement des suivants pendant 24 ms et limitation des demandes d’affichage du panneau | [Ordre des écritures et vidage du tampon](../extension/test/core.test.cjs) |
| Transformées | Préparation en une passe des longues entrées réelles, lecture directe des complexes | [Deux chemins alternés dans le même processus](calcul-058.md) |
| Produits | Mises à jour de 32 lignes ou 16 colonnes sous conditions | [Bornes et refus](calcul-058.md) |
| Débogage | Protection contre les réponses tardives et attente de la fermeture effective | [Trois sessions dans la même fenêtre](../extension/test/host057.cjs) |
| Données et projets | Copie creuse en MAT v7.3 et navigation dans les propriétés héritées | [Formats et limites](donnees-058.md) |
| Simulation | Déclenchements supplémentaires ou ignorés, circuits RC et RL | [Calendrier, énergie et horizon](simulation-058.md) |

L’exécution est autonome sur le [sous-ensemble pris en charge](compatibilite.md). Les classes complètes, l’écriture MAT générale et les réseaux physiques arbitraires restent hors périmètre.
