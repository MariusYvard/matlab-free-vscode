# Simulation · 0.70.0

## Boucles avec plusieurs saturations

Dans le [modèle de commande](../examples/loop070.mdl), deux [saturations](https://www.mathworks.com/help/simulink/slref/saturation.html) portent sur la sortie du même amplificateur. Leurs retours se soustraient à la consigne au même instant. La boucle ne contient aucun retard. Pour une consigne de −1,75 puis 4, la sortie vaut −5/6 puis 11/6. La deuxième saturation change de borne, la première travaille dans sa plage linéaire.

La [réduction des boucles](../core/src/simulation/affine.rs) ouvre chaque limiteur d’une composante fortement connexe et élimine les inconnues affines par pivotage. Les sorties restantes vérifient `z = clamp(b + G z, lo, hi)`. La compilation calcule les inverses des systèmes où certaines sorties sont fixées à leurs bornes. Elle exige des pivots strictement positifs sur tous les sous-ensembles libres. Ainsi les mineurs principaux de `I − G` sont positifs, ce qui garantit l’unicité pour le problème de complémentarité sur la boîte. Les systèmes mal conditionnés sont refusés.

À chaque évaluation, le moteur vérifie d’abord la solution intérieure, puis les combinaisons de bornes, jusqu’à trouver un candidat dont le résidu respecte la tolérance. Pour quatre limiteurs, il y a seize matrices précalculées et au plus 81 régimes par sortie. Le chemin direct de la 0.69 reste utilisé pour un seul limiteur.

La limite reste de 32 inconnues par composante. Ce traitement ne s’applique pas aux produits de deux inconnues, aux fonctions non linéaires générales ou aux systèmes à solutions multiples. Voir le [périmètre du solveur Simulink](https://www.mathworks.com/help/simulink/ug/algebraic-loops.html).

## Contraintes électriques et thermique

Le [second exemple](../examples/joule070.mdl) comporte deux sources de tension commandées, trois chauffages et cinq masses thermiques. La seconde source impose sa tension par rapport à la borne positive de la première. Les courants dans les deux générateurs ne se confondent donc plus avec ceux des deux premières résistances. Les commutations à 12,525 et 31,025 ms surviennent entre deux instants enregistrés.

Le [solveur de circuit](../core/src/electrical/joule/circuit.rs) construit les équations nodales modifiées à partir des connexions physiques. La matrice des conductances G dépend des températures. B est la matrice d’incidence des sources de tension, sans la ligne du nœud de référence. Les courants des sources idéales sont des inconnues supplémentaires.

```text
G(T) v + B j = I(t)
         Bᵀ v = E(t)
   C dT/dt = P(v,T) − flux sortants + apports
```

Le calcul résout les contraintes algébriques par LU avec pivotage complet et contrôle le résidu de chaque équation à chaque évaluation du modèle thermique. Le solveur TR-BDF2 reprend donc les conductances aux températures de ses étapes intermédiaires. Les réseaux historiques à sources distinctes et retour commun conservent leur chemin spécialisé. Les îlots sans référence, les sources court-circuitées et les cycles de tensions idéales sont refusés.

Les [sources de tension commandées](https://www.mathworks.com/help/simscape/ref/controlledvoltagesource.html) et les sources de courant peuvent avoir un retour déporté dans ce sous-ensemble. Les limites sont de huit sources électriques, huit résistances, dix-sept nœuds électriques et huit états thermiques. Cette élimination de contraintes électriques linéaires à températures données ne couvre pas les DAE générales, les réseaux arbitraires de composants réactifs ou les machines électromécaniques couplées.

## Contrôles reproductibles

| Contrôle | Méthode et taille |
|---|---|
| [Boucle](../test/parity/sim070.py) | 65 instants et deux sorties avec le temps, 195 valeurs. Vérification analytique de la saturation et comparaison au [modèle Simulink](../test/parity/sim070.m) lorsque la référence est fournie. |
| [Circuit](../test/parity/joule070.py) | 1 001 instants et 16 sorties avec le temps, 17 017 valeurs. 6 000 valeurs énergétiques dérivées. Les [sources Simscape](../test/parity/joule070.m) reprennent le [générateur commun](../test/parity/joule063.m) avec le deuxième retour déplacé. |

Les tests Rust vérifient les [régimes et résidus des saturations](../core/tests/sim070.rs) et les [tensions, courants et puissances](../core/tests/joule070.rs). En local, définir `MFV_CLI` sur l’exécutable compilé puis lancer `python test/parity/sim070.py --local` et `python test/parity/joule070.py --scipy`. Ce dernier contrôle élimine le potentiel commun analytiquement et intègre indépendamment les cinq températures par DOP853. Les écarts maximaux locaux relevés sont de 6,67 × 10⁻¹⁶ sur la boucle, 1,83 × 10⁻⁵ K sur les températures et 8,95 × 10⁻⁸ J sur les énergies.

Pour les références réelles, exécuter `sim070` et `joule070` dans le dossier `test/parity` avec les produits MathWorks, puis les deux comparateurs avec `--refs` et le dossier des MAT et SLX. Ces comparaisons sont distinctes des chiffres locaux ci-dessus.
