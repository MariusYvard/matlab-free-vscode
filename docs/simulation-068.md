# Simulation · 0.68.0

## Trois expériences reproductibles

| Modèle | Entrée | Calcul | Vérification |
|---|---|---|---|
| [Bus vectoriel](../examples/bus068.mdl) | Deux échelons et une constante | Création et sélection de bus, somme avec décalage scalaire, retour par retard unitaire et gain, démultiplexage | 65 instants × 3 colonnes |
| [Retour direct](../examples/loop068.mdl) | Échelon de −2 à 4 | Somme, gain 2, biais et retour négatif sans délai | 65 instants × 3 colonnes |
| [Écran radiatif](../examples/thermal068.mdl) | Deux réseaux, dix états et trois jonctions sans masse | Conduction, résistance, deux échanges radiatifs, flux et températures | 1 001 instants × 37 colonnes dont le temps |

Dans la première expérience, le vecteur précédent fournit la largeur initiale et l’état initial vaut [1, −1]. À chaque top, la somme ajoute 0,5 aux deux entrées et réinjecte la moitié du vecteur précédent. Le retard ne doit pas introduire de boucle instantanée. Le compilateur traite d’abord les noms des canaux puis les voies de calcul. Il sait également décomposer une transition de cadence vectorielle dans le modèle à tâche unique. La prise en charge complète des bus typés, des offsets de cadence et des concurrences de tâches reste ouverte.

Dans la seconde, la sortie vaut 2(u − 1)/3. L’itération naïve multiplierait l’erreur par −2 à chaque tour. Le compilateur résout directement (I − G)y = Bu + c avec pivot partiel. Il refuse les boucles singulières, les pivots trop faibles, les participants non pris en charge et les cycles directs des modèles conditionnels. L’ordre de déclaration des blocs est testé dans les deux sens. Aucun solveur général de boucle non linéaire Simulink n’est annoncé.

[Le générateur Simulink](../test/parity/sim068.m) recrée les deux topologies à partir des bibliothèques standard. [Le comparateur](../test/parity/sim068.py) vérifie les sorties SLX et MDL contre les MAT ainsi que contre les relations analytiques. Une colonne de temps est comptée une seule fois par modèle.

## Jonctions thermiques

[Le modèle Simscape](../test/parity/thermal068.m) complète la topologie historique en introduisant un écran sans masse. La première branche transmet une puissance de 4 × 10⁻⁹ (T₁⁴ − Tₑ⁴) watts pour une surface de 1 m². Les températures sont en kelvins. La deuxième branche relie l’écran à la plaque et une résistance le relie au retour. Newton amorti ajuste simultanément les trois températures aux bilans instantanés. Un échec de convergence est signalé après 32 itérations au maximum.

Le premier export MathWorks a révélé une variante SI de l’unité du coefficient de rayonnement. Le parseur accepte W/(K^4*m^2), W/(m^2*K^4) et W/m^2/K^4. Il rejette W/(K*m^2). [Le test de non-régression](../core/tests/thermal068.rs) vérifie l’égalité des simulations dans les trois conventions.

[Le contrôle numérique](../test/parity/thermal068.py) utilise un pas de 50 µs sur 50 ms et retient un point sur dix de la référence Simscape. Les 3 003 bilans de jonction et les 11 000 mesures énergétiques sont dérivés des traces. Les essais locaux sans MATLAB emploient une intégration DOP853 avec résolution indépendante des températures. La topologie physique reste limitée aux composants passifs gérés par ce solveur. Les réseaux arbitraires Simscape, les composants utilisateur et les DAE générales ne sont pas couverts.

## Scope

Dans le bilan temporel, choisir Franchissements et indiquer un seuil fini. Le Scope calcule montées, descentes, instant du premier front et temps strictement au-dessus. Le calcul interpole linéairement entre points consécutifs sur la grille de la trace. Les événements entre deux échantillons qui reviennent du même côté du seuil peuvent rester invisibles.

## Documentation de comportement

[Bus Selector](https://www.mathworks.com/help/simulink/slref/busselector.html), [Unit Delay](https://www.mathworks.com/help/simulink/slref/unitdelay.html), [boucles algébriques](https://www.mathworks.com/help/simulink/ug/algebraic-loops.html), [transferts radiatifs](https://www.mathworks.com/help/simscape/ref/radiativeheattransfer.html) et [conduction](https://www.mathworks.com/help/simscape/ref/conductiveheattransfer.html). Les implémentations sont indépendantes.
