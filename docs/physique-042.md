# Systèmes couplés à entrée variable et parois cylindriques

## Suivre une rampe de consigne

Ouvrir [asservissement_rampe.mdl](../examples/asservissement_rampe.mdl). Régler la durée sur 2 s et le pas sur 0,002 s. Comparer les modes fixe, adaptatif et raide. Le système est au repos jusqu’à 0,125 s, entre deux instants de sortie. La [rampe](https://www.mathworks.com/help/simulink/slref/ramp.html) monte ensuite d’une unité par seconde.

La boucle vérifie x′ = v et v′ = u − 2v − x, avec u = max(t − 0,125, 0). À partir du repos, x = u − 2 + (u + 2) exp(−u) et v = 1 − (1 + u) exp(−u). À 2 s, la position atteint environ 0,4692505 et la vitesse 0,5591045.

Le [plan de calcul des boucles](../core/src/simulation/coupled.rs) admet désormais les blocs Ramp, Sin et Bias. En régime linéaire x′ = Ax + b(t), la matrice A reste constante. Le moteur annule les sources et les décalages pendant sa construction. Il réévalue ensuite b aux instants de chaque étape RK4 ou TR-BDF2. L’instant de début de rampe découpe le pas. Pour les échelons, la position du milieu de l’intervalle détermine toujours le côté de la discontinuité. Les boucles non linéaires restent sur le chemin général.

## Réutiliser la factorisation thermique

Dans le [modèle à deux masses](joule-boitier.md), lorsque la puissance électrique est constante et que tous les chemins sont linéaires, le [solveur TR-BDF2](../core/src/stiff.rs) réutilise la même décomposition LU aux deux étapes et aux pas de même durée. La mémoire de travail et les seize factorisations au maximum restent propres à la simulation. La température et le résidu sont contrôlés aux étapes implicites.

Cette voie couvre une ou deux masses, avec résistances thermiques, conduction constante et convection constante. Les rayonnements, parois tabulées et résistances électriques à coefficient thermique non nul gardent la jacobienne numérique. Les limitations de topologie et l’intégration des énergies par trapèzes aux instants de sortie restent celles du profil [Joule](joule-boitier.md).

## Refroidir un tube à conductivité variable

Ouvrir [tube_table.mdl](../examples/tube_table.mdl), choisir TR-BDF2, une durée de 2 s et un pas de 0,001 s. L’extérieur du tube est relié au corps chaud (80 °C), l’intérieur au milieu à 20 °C. La capacité du corps est de 10 J/K, le tube mesure 50 cm et les diamètres intérieur et extérieur sont de 10 et 20 mm. La conductivité croît de 0,5 à 0,9 W/(m·K) entre 20 et 60 °C.

Sur une [paroi cylindrique](https://www.mathworks.com/help/simscape/ref/conductiveheattransfer.html), la borne A (`lconn:1`) est extérieure et B (`rconn:1`) intérieure. Poser s = ln(d_ext / d_int). La température d’interpolation est w T_A + (1 − w) T_B avec w = d_ext / (d_ext − d_int) − 1/s. Pour s inférieur à 0,01, le calcul utilise w ≈ 1/2 + s/12 − s³/720 pour éviter la perte de précision lorsque les diamètres sont presque égaux.

Dans cet exemple, w ≈ 0,557305 et G = π/(2 ln 2). Avec E = exp(−Gt/10), l’élévation du corps au-dessus du milieu vaut Δ = 60 E / (1 + 1,2 w (1 − E)). La puissance évacuée vaut G Δ (1 + 0,02 w Δ).

| Temps (s) | Température analytique (°C) | Flux analytique (W) |
|---|---:|---:|
| 0 | 80,0000 | 226,9034 |
| 0,5 | 69,9910 | 176,4137 |
| 1 | 62,1215 | 140,2699 |
| 2 | 50,6613 | 93,2305 |

Ce profil accepte les [tables de conductivité](physique-041.md) sur les parois planes et cylindriques. Il tient compte du sens de branchement, y compris dans le profil Joule. La commande de conductivité par port K reste absente. La validation repose sur des références analytiques locales. La comparaison de ces nouveaux cas avec Simulink et Simscape reste à effectuer.

## Reproduire les contrôles

Les [tests Rust](../core/tests/forced_thermal.rs) couvrent le départ de rampe entre deux sorties, la sinusoïde décalée, les diamètres incohérents, les bornes inversées et la limite des parois minces. Lancer à la racine du dépôt les commandes suivantes en remplaçant les chemins WASM par les fichiers extraits des deux VSIX.

~~~sh
cargo test --locked --manifest-path core/Cargo.toml --test forced_thermal --test coupled --test stiff_linear --test wall_table --test joule_two
node docs/bench-stiff.cjs ancien/mfv_core.wasm nouveau/mfv_core.wasm
node docs/bench-forced-042.cjs ancien/mfv_core.wasm nouveau/mfv_core.wasm
~~~

Le [banc supplémentaire](bench-forced-042.cjs) vérifie avant chronométrage les deux traces de la rampe et les onze traces du boîtier à chaque instant. Les tolérances absolues propres à chaque trace et les écarts maximaux figurent dans les résultats. Après onze passages de chauffe par version, 51 essais alternent l’ordre des moteurs. Les temps comprennent la simulation et la production des colonnes MFT1, hors chargement du module, lecture du MDL et affichage.
