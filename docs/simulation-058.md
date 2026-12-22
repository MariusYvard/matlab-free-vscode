# Événements multicadences et pertes électriques en 0.58.0

## Ajouter ou ignorer un déclenchement

[Exemple exécutable](../examples/events058.m) · [Calcul Rust](../core/src/control/mimo/multirate.rs)

```matlab
events = [0.005 1 0; 0.007 0 1; 0.010 -1 0; 0.035 1 1];
[Y,T,X,V] = mfv_multirate(G,H,R,t,x0,[0.01 0.02],-1,events);
```

Le dernier argument facultatif de cette fonction MATLAB Free ajoute des événements aux [horloges périodiques de la 0.57](simulation-057.md). Il contient de 1 à 20 000 lignes à trois colonnes. La première indique le temps en secondes, la deuxième agit sur le procédé G et la troisième sur le contrôleur H.

| Action | Sur la grille de sortie | Entre deux sorties |
|---|---|---|
| 1 | Déclencher une fois, même si l’horloge le prévoyait déjà | Ajouter un déclenchement |
| 0 | Conserver le programme périodique | Conserver la sortie précédente |
| −1 | Supprimer le déclenchement à cet instant | Refusé |

Les temps doivent être strictement croissants entre zéro et la dernière sortie incluse. Regrouper les actions simultanées sur une seule ligne et préciser au moins une action non nulle. Un écart de représentation d’au plus huit fois la précision relative du double multipliée par le temps de grille est toléré pour une coïncidence.

Dans l’exemple, le procédé reçoit la première consigne à 5 ms, puis le contrôleur lit sa sortie à 7 ms. À 10 ms, l’échantillon périodique du procédé est ignoré. À 35 ms, les deux systèmes sont résolus ensemble, y compris les transmissions directes. Les événements ne décalent pas les horloges. Ils utilisent la dernière consigne disponible, puis les valeurs maintenues et les états mis à jour deviennent disponibles pour l’événement suivant. Les quatre sorties gardent la grille demandée. X montre l’état après les événements antérieurs et avant les déclenchements du point courant.

Les événements sont programmés à l’avance. La commande ne détecte pas automatiquement des passages par zéro et ne fournit aucune garantie temps réel.

## Deux réseaux avec inversion de la tension

Les deux diagrammes appliquent 4 V puis −2 V après 35 ms, entre deux points de la grille de 10 ms. La résistance externe vaut 1,5 Ω et la résistance interne 0,5 Ω. Les deux réseaux émettent la tension aux bornes du composant, le courant et les cinq traces du [bilan électrique](simulation-057.md).

| Réseau | État x et condition initiale | Courant i | Pertes instantanées | Énergie stockée |
|---|---|---|---|---|
| [RC avec fuite](../examples/rc058.mdl) | Tension interne de la capacité de 0,5 F, initialement 1 V | (U − x) / 2 | 2i² + 0,5x², fuite de 0,5 S incluse | x² / 4 |
| [RL avec résistance interne](../examples/rl058.mdl) | Courant de la bobine de 1 H, initialement −1 A | x | 2i² | x² / 2 |

Dans chaque intervalle de tension constante U, l’état vérifie `x′ = U − 2x` en unités SI. La solution exacte est `x(τ) = U/2 + (x(0) − U/2) exp(−2τ)`. Le test Rust intègre analytiquement la puissance reçue Ui en séparant les deux intervalles. Il compare le travail, les pertes cumulées et le résidu du solveur TR-BDF2 à des pas de 10 et 2 ms. La dissipation théorique est égale au travail reçu diminué de la variation de l’énergie stockée. Une énergie initiale non nulle doit donc être prise en compte.

Erreurs absolues maximales mesurées en microjoules par rapport à la solution continue, sur une seconde, avec la CLI locale Windows GNU en mode debug et TR-BDF2. Le résidu théorique vaut zéro.

| Réseau | Pas | Pertes cumulées | Travail reçu | Résidu |
|---|---:|---:|---:|---:|
| RC | 10 ms | 126,92 | 22,07 | 108,08 |
| RC | 2 ms | 5,16 | 0,90 | 4,39 |
| RL | 10 ms | 45,99 | 18,17 | 55,87 |
| RL | 2 ms | 2,00 | 0,78 | 2,43 |

Le [test analytique](../core/tests/simulation058.rs) exige que l’erreur maximale sur ces trois séries, au pas de 2 ms, soit inférieure à 100 µJ et au dixième de celle observée à 10 ms. Ces erreurs de discrétisation sont distinctes des écarts entre deux implémentations utilisant le même pas.

## Horizon variable et état stationnaire

Le [pilote de simulation](../core/src/simulation/driver.rs) teste les dérivées à l’initialisation et après le franchissement d’une discontinuité. Pour un plan continu couplé linéaire en RK4 fixe, lorsque toutes les dérivées valent exactement zéro et que les entrées restent constantes, les sorties intermédiaires sont conservées jusqu’au prochain événement. Le point final est toujours évalué, même si la durée demandée coïncide avec un échelon. Ce chemin exclut notamment les rampes et sinusoïdes, les plans non linéaires, les états contenant un zéro négatif, les modèles de plus de seize états et les solveurs adaptatifs ou raides.

Chaque nouvelle durée repart des conditions initiales. Le [banc direct](../test/perf/direct054.cjs) distingue la répétition exacte et le scénario `varysim` sur [feedback.mdl](../examples/feedback.mdl). Il alterne les moteurs et compare les trames octet par octet. Ce modèle est au repos avant 0,5 s. Un gain mesuré sur ce cas ne s’étend pas automatiquement aux systèmes actifs dès le démarrage.

## Reproduire les vérifications

- Depuis `core`, exécuter `cargo test --test simulation058 --test simulation057 --test simulation056 --test coupled`.
- Depuis la racine, définir `MFV_CLI` ou `MFV_VSIX` et `MFV_EXPECT` comme en 0.57. Exécuter `python test/parity/multirate057.py --numpy` pour la référence locale.
- Pour le contrôle MATLAB, régénérer le fichier MAT dans `test/parity` avec [multirate057.m](../test/parity/multirate057.m), puis exécuter `python test/parity/multirate057.py` depuis la racine. Le calcul de référence résout les cinq équations de transmission simultanément et applique Euler implicite aux équations d’état des réseaux. Il s’agit d’une comparaison des calculs et de leur discrétisation, sans exécution des diagrammes dans Simscape.

Le [comparateur](../test/parity/multirate057.py) vérifie désormais 15 tableaux sur 12 054 valeurs, dont 2 410 supplémentaires pour les déclenchements et 3 216 pour les nouveaux réseaux. Il contrôle les formes, les valeurs finies et des tolérances absolue de 2 × 10⁻¹¹ et relative de 2 × 10⁻¹⁰.
