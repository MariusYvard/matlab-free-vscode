# Comparer une boucle de position à sa fonction de transfert

Ouvrir [asservissement.mdl](../examples/asservissement.mdl) dans VS Code, choisir 2 s et un pas de 0,01 s, puis lancer la simulation. Une consigne constante de 1 agit sur deux intégrateurs en série. La boucle soustrait la position et deux fois la vitesse à la consigne. Les deux états démarrent à zéro.

~~~text
accélération = 1 − position − 2 × vitesse
position(t)  = 1 − (1 + t) exp(−t)
vitesse(t)   = t exp(−t)
~~~

À 1 s, la vitesse atteint son maximum, environ 0,367879. La position vaut environ 0,264241. À 2 s, elle atteint environ 0,593994. La réponse tend vers 1 sans dépassement.

Ouvrir ensuite [zero_pole.mdl](../examples/zero_pole.mdl) avec les mêmes réglages. Les deux courbes de l’oscilloscope doivent se superposer et reproduire la position du premier modèle. Elles représentent toutes les deux le transfert continu `1/(s+1)²`.

| Bloc | Paramètres |
|---|---|
| Zéros et pôles | Zéros `[]`, pôles `[-1 -1]`, gain `1` |
| Transfert | Numérateur `[1]`, dénominateur `[1 2 1]` |

## Compatibilité du bloc ZeroPole

Dans **Temps continu**, glisser **Zéros et pôles** dans le schéma. Les propriétés correspondent aux champs `Zeros`, `Poles` et `Gain` du [bloc Zero-Pole de Simulink](https://www.mathworks.com/help/simulink/slref/zeropole.html). Les valeurs par défaut sont `[1]`, `[0 -1]` et `1`. Le moteur développe les produits de facteurs `(s − racine)` puis emploie la même réalisation d’état que le bloc Transfert.

Le périmètre testé couvre une entrée, une sortie, un gain scalaire réel et des racines réelles finies en vecteurs lignes. Les pôles peuvent être répétés, avec au plus 16 pôles et autant de zéros au maximum. Le même nombre de pôles et de zéros crée une transmission directe si le gain est non nul. Une boucle algébrique sans état reste refusée.

Les vecteurs colonnes, les racines complexes conjuguées, les sorties multiples, la variante discrète et les tolérances propres à chaque bloc restent hors périmètre. Pour un ordre élevé ou des racines très proches, le développement polynomial peut perdre en précision. Les tests couvrent la lecture, l’édition et la relecture MDL et SLX dans MATLAB Free. Aucun essai externe dans Simulink ne certifie ici ces échanges.

## Calcul des boucles couplées

Le moteur prépare une seule fois l’ordre d’évaluation des constantes, échelons, gains, sommes à deux ou trois entrées et systèmes continus linéaires. À chaque phase RK4, il recalcule les signaux puis les dérivées. Les systèmes du premier ordre utilisent directement leurs coefficients scalaires. Les ordres supérieurs conservent le calcul matriciel. Les blocs sans transmission directe lisent leur état avant le calcul des entrées en retour.

La détection des instants d’échelon et les calculs à pas adaptatif sont conservés. Une commande conditionnelle, un échantillonnage, un bloc non reconnu par cette optimisation ou le solveur raide entraînent le recours au calcul général. Les systèmes indépendants à entrées constantes conservent l’optimisation introduite en 0.37.

## Vérification reproductible

Depuis la racine du dépôt, après compilation du moteur et de l’extension, exécuter

~~~sh
cargo test --manifest-path core/Cargo.toml --locked --test coupled
node docs/bench-rk4.cjs ancien/mfv_core.wasm nouveau/mfv_core.wasm
cd extension
node --test --test-name-pattern="0.38 ZeroPole" test/core.test.cjs
~~~

Le [test Rust](../core/tests/coupled.rs) compare le calcul optimisé au calcul général avec une horloge non connectée qui force ce dernier. Il couvre un échelon hors grille, une rétroaction avec transmission directe, un moteur en charge et les deux exemples ci-dessus.

Le [banc WASM](bench-rk4.cjs) étend les quatre scénarios de la 0.37 avec la boucle position-vitesse sur 20 001 points à pas fixe et 2 001 points à pas adaptatif. Les six cas vérifient chaque signal contre une solution analytique et chaque trame binaire contre la version précédente. La mesure inclut la compilation du graphe décodé et la production des colonnes MFT1. Elle exclut le démarrage du module et l’interface de VS Code. Chaque version effectue 11 appels de chauffe puis 51 mesures en alternance. Les résultats incluent la médiane, le 95e percentile et les durées brutes en millisecondes.
