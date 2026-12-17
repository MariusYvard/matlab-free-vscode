# Relais et réseaux thermiques dans MATLAB Free 0.45.0

Dans VS Code, ouvrir le modèle MDL, choisir le solveur raide TR-BDF2, une durée de 2 s et un pas de sortie de 0,001 s. Les deux exemples utilisent des paramètres constants et ne demandent aucun script d’initialisation.

## Oscillateur à relais

Le [modèle à hystérésis](../examples/relais_hysteresis.mdl) intègre une pente de +1 jusqu’au seuil haut de 0,3735, puis de −1 jusqu’au seuil bas de 0. Le cycle se répète toutes les 0,747 s. Les changements de pente ont lieu à 0,3735, 0,747, 1,1205, 1,494 et 1,8675 s. Avec r = t modulo 0,747, on attend x(t) = min(r, 0,747 − r), donc x(2) = 0,241.

Les trois solveurs de diagrammes (RK4, RK4 adaptatif et TR-BDF2) [localisent les commutations](../core/src/simulation/relay.rs) du bloc [Relay](https://www.mathworks.com/help/simulink/slref/relay.html) scalaire. Le paramètre `ZeroCross` vaut `on` par défaut. La branche reste fixe pendant les essais, y compris les perturbations de Newton. Lorsque l’entrée atteint le seuil de changement entre les deux extrémités d’un intervalle, une bissection repart du dernier état accepté. Le solveur reprend sur la nouvelle branche jusqu’à la prochaine rupture. La grille de sortie et les instants des mises à jour discrètes restent inchangés.

Le bloc accepte aussi la référence `simulink/Discontinuities/Relay` et les seuils écrits `eps`. Un signal sinusoïdal directement relié au relais est découpé à ses extrema et les ruptures programmées des sources restent prises en compte. Les seuils de montée et de descente utilisent les conventions de MATLAB Free, respectivement ≥ et ≤, avec priorité à la montée en cas d’égalité des seuils. `ZeroCross=off` et les graphes avec sous-systèmes conditionnels conservent le fonctionnement antérieur où la mémoire du relais est mise à jour aux instants d’échantillonnage.

Une tangence ou plusieurs franchissements non encadrés par les extrémités d’un pas peuvent échapper à la détection sur une entrée composite. Réduire le pas dans ce cas. Le moteur arrête la simulation au-delà de 256 commutations par intervalle entre ruptures, de 200 000 sondages de bissection sur le modèle ou du budget propre au solveur adaptatif. Cette fonction ne couvre pas les événements généraux de tous les blocs Simulink.

## Quatre masses, trois températures

La [chaîne thermique isolée](../examples/chaine_thermique.mdl) comprend deux résistances de 1 K/W et trois nœuds de 2 J/K chacun. Au centre, deux masses de 0,5 et 1,5 kg partagent la même température et la même chaleur massique de 1 J/(kg·K). Le moteur [additionne leurs capacités thermiques](../core/src/electrical.rs) avant la résolution nodale. Cela élimine la contrainte de température redondante qui rendait le système singulier. Les masses à un ou deux ports graphiques sont prises en compte sur une copie du modèle. Deux températures initiales imposées au même nœud qui diffèrent de plus de 10⁻¹⁰ K produisent un diagnostic.

| Trace | Loi en K | À 0 s | À 2 s |
|---|---|---:|---:|
| Corps chaud | 300 + 20 exp(−t/2) | 320 | 307,357589 |
| Centre | 300 | 300 | 300 |
| Corps froid | 300 − 20 exp(−t/2) | 280 | 292,642411 |

Le bilan thermique 2(T₁ + T₂ + T₃) reste égal à 1 800 J. Les [tests Rust](../core/tests/relay_thermal.rs) contrôlent les trois températures et l’énergie sur chaque échantillon. Ils couvrent aussi la commande d’une [source de flux thermique](https://www.mathworks.com/help/simscape/ref/controlledheatflowratesource.html) par rampe, sinusoïde temporelle ou impulsions, via un convertisseur Simulink-PS en watts. Une impulsion de 8 W pendant 0,25 s extrait 2 J d’une capacité de 2 J/K orientée en sortie, soit une baisse de 1 K.

Le regroupement concerne les [masses thermiques](https://www.mathworks.com/help/simscape/ref/thermalmass.html) constantes des réseaux thermiques purs. Il ne couvre ni les masses variables avec transport de matière, ni tous les modèles électrothermiques. La limite du réseau reste de 64 inconnues après regroupement. Ces références analytiques sont indépendantes de la comparaison avec MATLAB et ne prouvent pas de parité générale avec Simulink ou Simscape.

## Anneau thermique à huit nœuds

L’archive de la version inclut un troisième modèle dans `mesures/anneau_thermique.mdl`. Il comporte seize masses, douze résistances et huit sondes. Choisir TR-BDF2, une durée de 1 s et un pas de sortie de 0,001 s. Les huit températures convergent vers la même limite. Sans flux externe, la somme des produits de chaque capacité par sa température doit rester constante.

Pour reconstruire ce cas, numéroter les nœuds de 0 à 7. Le nœud i possède une capacité totale de 1,5 + i/4 J/K répartie entre deux masses de 25 % et 75 %. Les températures initiales en kelvins sont 353, 293, 290, 287, 312, 295, 280 et 293. Les huit premières résistances relient chaque nœud à son suivant, avec retour de 7 à 0. Les quatre suivantes relient les nœuds opposés (0 à 4, 1 à 5, 2 à 6, 3 à 7). La résistance k vaut 0,75 + 0,125 k K/W, k de 0 à 11.

Le script `mesures/network.py` du ZIP construit le modèle et une référence indépendante. Pour une branche entre i et j de résistance R, ajouter 1/R aux coefficients diagonaux ii et jj de L, et −1/R aux coefficients ij et ji. Avec C la matrice diagonale des capacités, la solution est T(t) = exp(−t C⁻¹L) T(0). SciPy évalue son action avec `expm_multiply`. Le script compare les huit composantes aux sorties des deux moteurs, à chaque instant.

| Pas | Températures vérifiées par moteur | Écart maximal en K |
|---|---:|---:|
| 4 ms | 2 008 | 4,51 × 10⁻⁵ |
| 2 ms | 4 008 | 1,13 × 10⁻⁵ |
| 1 ms | 8 008 | 2,82 × 10⁻⁶ |

La dérive énergétique maximale reste inférieure à 1,1 × 10⁻¹¹ J dans ces trois essais. La division de l’erreur par quatre à chaque réduction du pas de moitié est cohérente avec l’ordre deux de TR-BDF2 sur ce système linéaire.

## Flux sinusoïdal et vérification des commutations

Dans le second anneau du ZIP, `mesures/anneau_commande.mdl`, une source retire 8 sin(3t) W au premier nœud. Le bilan attendu est E(t) = E(0) + 8(cos(3t) − 1)/3 J. Pour calculer une référence indépendante, le script `mesures/forced.py` ajoute deux états sin(3t) et cos(3t) au système linéaire et utilise l’exponentielle de la matrice de dimension 10. Les deux moteurs ont été testés sur les mêmes grilles de temps que l’anneau isolé, avec le VSIX Windows du [build de la 0.45](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50073278505).

| Pas | Écart maximal de température | Écart maximal au bilan énergétique |
|---|---:|---:|
| 4 ms | 3,81 × 10⁻⁵ K | 3,09 × 10⁻⁵ J |
| 2 ms | 9,53 × 10⁻⁶ K | 7,73 × 10⁻⁶ J |
| 1 ms | 2,38 × 10⁻⁶ K | 1,93 × 10⁻⁶ J |

Le contrôle indépendant `mesures/relay.cjs` fait varier le seuil haut h et les pentes +a et −b du relais. La période vaut P = h/a + h/b. Pour r = t modulo P, la valeur attendue est min(ar, b(P − r)). Chaque moteur passe 45 scénarios, soit cinq jeux de paramètres, trois grilles de sortie sur une seconde et trois solveurs. Sur les 2 055 valeurs par moteur, l’écart maximal est inférieur à 3,86 × 10⁻¹¹. Le cas le plus rapide prévoit 114 commutations dans la seconde avec un seul pas demandé. La comparaison porte sur les valeurs aux instants de sortie. Elle ne mesure pas directement chaque date de commutation.

Pour reproduire ces contrôles, placer le dossier `mesures` de l’archive à la racine du dépôt et extraire le VSIX natif de la machine dans `nouveau`. Lancer depuis cette racine avec Node et, pour le réseau thermique, Python avec NumPy et SciPy.

```sh
python mesures/forced.py nouveau/extension/out/worker.js
node mesures/relay.cjs nouveau/extension/out/worker.js
```

GitHub Actions exécute aussi [le test de relais](../test/relay.cjs) sur chaque VSIX natif extrait et [le test thermique](../test/thermal-ring.py) sur le paquet Linux x64. Chaque contrôle vérifie que le moteur demandé a réellement exécuté la simulation.
