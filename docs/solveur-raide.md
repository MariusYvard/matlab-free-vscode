# Deux constantes de temps avec TR-BDF2

Ouvrir [raide.mdl](../examples/raide.mdl) dans VS Code, choisir le solveur raide TR-BDF2, une durée de 2 s et un pas de 0,001 s. L’oscilloscope affiche deux signaux initialement égaux à 1. Le premier décroît avec une constante de temps de 1 s. Le second suit le premier avec une constante de temps de 1 ms.

~~~text
x′ = −x                  x(t) = exp(−t)
y′ = 1000 (x − y)        y(t) = (1000 exp(−t) − exp(−1000 t)) / 999
~~~

Les courbes sont presque confondues à l’échelle de 2 s. Zoomer sur les dix premières millisecondes pour voir le retard de la seconde courbe. Pour mieux résoudre ce transitoire, essayer 0,01 s de simulation avec un pas de 0,0001 s. La stabilité d’un solveur implicite ne garantit pas la précision à grand pas.

## Quand le moteur réutilise la factorisation

Pour les graphes continus composés de systèmes linéaires, constantes, échelons, gains, sommes à deux ou trois entrées et sorties de mesure ou d’arrêt, le moteur reconnaît la forme `x′ = A x + b`. Les échelons peuvent modifier b entre les intervalles. La matrice A reste constante, y compris dans une boucle avec retour d’état.

Le moteur calcule chaque colonne de A en annulant les entrées externes puis en appliquant le graphe au vecteur de base correspondant. Cette méthode évite de soustraire deux évaluations proches. Les deux étapes implicites utilisent la même matrice `I − α A`, où `α = (2 − √2) h / 2` pour un intervalle de durée h. Le moteur conserve jusqu’à 16 factorisations LU par simulation, associées à la valeur exacte de α en double précision. Le découpage d’un pas à la date d’un échelon reste donc effectif.

Les deux étapes vérifient leur résidu sur le graphe complet avec le seuil existant de `1e−11 × (1 + |état|)` par composante. Le moteur réutilise les tableaux de travail, puis valide l’état après les deux étapes. La limite de 32 états et le plafond de calcul implicite restent en vigueur. Les modèles non linéaires, échantillonnés, conditionnels ou contenant des blocs hors de cette liste gardent le solveur de Newton à jacobienne numérique. Ce changement ne concerne pas les réseaux physiques.

## Comparaison reproductible

Depuis la racine du dépôt, utiliser les deux modules extraits des VSIX portables.

~~~sh
node docs/bench-stiff.cjs ancien/mfv_core.wasm nouveau/mfv_core.wasm
cargo test --manifest-path core/Cargo.toml --locked --test stiff_linear
~~~

Le [banc direct WebAssembly](bench-stiff.cjs) compare les signaux aux solutions analytiques sur toute la grille, puis aux courbes de la version précédente. L’écart absolu entre versions doit rester inférieur à `1e−9`. Les seuils analytiques tiennent compte de l’erreur de discrétisation propre à chaque exemple.

| Modèle | Points | Signaux contrôlés | Seuil analytique absolu |
|---|---:|---|---:|
| [feedback](../examples/feedback.mdl) | 1 001 | Boucle, transfert équivalent et échelon à 0,5 s | 3 × 10⁻⁷ |
| [asservissement](../examples/asservissement.mdl) | 2 001 | Position et vitesse | 10⁻⁷ |
| [raide](../examples/raide.mdl) | 2 001 | Modes lent et rapide | 2 × 10⁻⁵ |

Chaque version exécute 11 appels de chauffe puis 51 essais en ordre alterné. Les durées comprennent la compilation du graphe décodé et la production des colonnes MFT1. Elles excluent le chargement du module, la lecture MDL et l’affichage dans VS Code. Chaque essai doit reproduire la trame validée pour sa version. La sortie JSON par ligne donne les durées brutes, la médiane et le 95e percentile en millisecondes, ainsi que l’erreur analytique et l’écart entre versions. [Les tests Rust](../core/tests/stiff_linear.rs) comparent aussi le calcul optimisé à la voie numérique en présence d’événements hors grille et vérifient une décroissance non linéaire.

## Filtre discret décrit par ses racines

Le bloc **Zéros et pôles discrets** se trouve dans **Temps discret**. Ouvrir [zero_pole_discret.mdl](../examples/zero_pole_discret.mdl), régler la durée sur 1 s et le pas sur 0,01 s. Les deux traces doivent se superposer. Elles représentent le filtre `0.2 / (z − 0.8)` en réponse à une entrée constante de 1.

Le bloc utilise `Zeros = []`, `Poles = [0.8]`, `Gain = [0.2]` et `SampleTime = 0.05`. La réponse vaut `1 − 0.8ᵏ` au k-ième instant d’échantillonnage, à partir de k = 0. La sortie reste constante pendant cinq pas de simulation. Elle vaut donc 0 au départ, 0,2 à 0,05 s et 0,36 à 0,10 s.

Les noms et valeurs par défaut des paramètres suivent la [documentation Discrete Zero-Pole de MathWorks](https://www.mathworks.com/help/simulink/slref/discretezeropole.html). Le moteur local accepte une entrée, une sortie, un gain scalaire, des racines réelles finies en vecteurs lignes et au plus 16 pôles. Il faut au moins autant de pôles que de zéros. La période doit être un multiple entier positif du pas de simulation. Ici, `−1` choisit le pas de base. Les sorties multiples, les racines complexes et la propagation générale des cadences Simulink restent hors périmètre. La relecture des fichiers MDL et SLX est vérifiée dans MATLAB Free. La parité externe du bloc avec Simulink reste à établir.
