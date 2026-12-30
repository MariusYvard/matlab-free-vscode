# Simulation · 0.69.0

## Boucle directe avec saturation

La [boucle de commande](../examples/loop069.mdl) contient un sommateur, un gain 2 et une saturation [−1, 3]. Pour une entrée de −2, la rétroaction vaut −1 et la sortie amplifiée vaut −2. Pour une entrée de 4, la rétroaction et la sortie valent 8/3. Le calcul se fait au même instant sans introduire de retard.

Le compilateur identifie les composantes fortement connexes. Il ouvre la boucle à la sortie du limiteur, puis élimine les inconnues affines par pivotage. Si l’entrée du limiteur est b + g z, la sortie vérifie z = min(hi, max(lo, b + g z)). Pour g < 1, soustraire la sortie du limiteur à z donne une fonction strictement croissante. La racine vaut min(hi, max(lo, b / (1 − g))). Cette formule couvre aussi g ≤ −1. Une itération naïve peut alors diverger. La compilation refuse les systèmes singuliers, mal conditionnés, les retours g ≥ 1, les composantes au-delà de 32 inconnues et les autres non-linéarités non prévues. Ce sous-ensemble a une solution analytique. Le [solveur Simulink](https://www.mathworks.com/help/simulink/ug/algebraic-loops.html) utilise des méthodes plus générales.

## Bus, projection et état

Le [second exemple](../examples/bus069.mdl) nomme un scalaire et un vecteur, projette le bus avec un [Bus Selector](https://www.mathworks.com/help/simulink/slref/busselector.html), puis extrait ses voies. Le compilateur vérifie les feuilles, y compris les branches non sélectionnées. Une feuille explicitement double peut être conservée. Un bus non virtuel, une classe Bus sans schéma ou une conversion de type non gérée provoque un refus.

Quand un [Unit Delay](https://www.mathworks.com/help/simulink/slref/unitdelay.html) est initialisé par un scalaire, une largeur connue sur une entrée de somme multivoie peut lever l’ambiguïté du retour. Les fils du retard sont raccordés dans une deuxième passe. La vérification finale exige les mêmes nombres de voies des deux côtés. Une réduction à une seule entrée ne transmet pas cette information. Une initialisation non résolue est refusée.

## Chaleur injectée et transferts internes

Dans [le réseau électrothermique](../examples/thermal069.mdl), une commande partagée déplace de la chaleur et alimente une jonction sans masse. Le bilan extérieur compte l’apport commandé et le biais fixe, sans compter deux fois le transfert interne. La conservation est testée à chaque pas. Les commandes directes Constant, Step et Pulse sont intégrées sur leurs intervalles actifs, y compris en présence d’un front entre deux échantillons.

Les sources [fixes](https://www.mathworks.com/help/simscape/ref/heatflowratesource.html) et [commandées](https://www.mathworks.com/help/simscape/ref/controlledheatflowratesource.html) exigent une orientation physique. Sur le [premier SLX exporté](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52760807407), la borne B de la source fixe était dessinée à gauche. La lecture par position appliquait −0,25 W au lieu de +0,25 W. L’import lit désormais les identifiants de ports. La comparaison locale au MAT inchangé ramène l’écart maximal UpperK de 0,4958 K à 6,76 × 10⁻⁶ K. Le [test de permutation des ports](../core/tests/thermal069.rs) vérifie que l’inversion dessinée et le recâblage équivalent conservent les traces.

## Reproduction et bornes

| Comparateur | Grille et critères |
|---|---|
| [Simulink](../test/parity/sim069.py) | 2 modèles, 65 instants et 2 sorties chacun. Référence analytique et export SLX avec MAT. Tolérance absolue 10⁻⁸. |
| [Simscape](../test/parity/thermal069.py) | 1 001 instants, 39 sorties, soit 40 040 valeurs avec le temps. 14 000 mesures énergétiques et 3 003 équilibres de jonction sont calculés séparément. |

La vérification locale accepte `--local` avec SciPy. L’option `--refs` attend les sorties du [générateur Simulink](../test/parity/sim069.m) et du [générateur thermique](../test/parity/thermal069.m). Les limites du réseau visé sont de huit sources thermiques, seize jonctions et huit masses par réseau. La projection de bus n’étend pas l’ordonnanceur des sous-systèmes conditionnels ou multirates. Restent notamment les bus typés complets, la résolution DAE générale, les entrées filtrées et les couplages électromécaniques arbitraires.
