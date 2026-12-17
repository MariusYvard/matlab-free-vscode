# Trigonométrie et conduction thermique dans MATLAB Free 0.40.0

## Comparer deux courbes dans l’éditeur

Ouvrir [trigonometrie.mdl](../examples/trigonometrie.mdl), régler la durée sur 2 s et le pas sur 0,01 s. Le bloc Horloge fournit le temps t. La première courbe représente `tanh(t)`. La seconde représente l’angle du vecteur (1, t), en radians. À 1 s, les valeurs attendues sont environ 0,761594 et π/4. À 2 s, seule la seconde dépasse 1.

Pour construire le diagramme, rechercher **Trigonométrie** dans la famille **Calcul**. Le bloc possède une entrée pour `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh` et `atanh`. Avec `atan2`, connecter y en haut et x en bas. Revenir à une fonction unaire retire la seconde entrée. Le modèle prend des scalaires réels. Les sorties non finies interrompent la simulation.

Le moteur reconnaît le type `Trigonometry` et la référence `simulink/Math Operations/Trigonometric Function`. Le profil suit le [bloc documenté par MathWorks](https://www.mathworks.com/help/simulink/slref/trigonometricfunction.html) pour les opérateurs indiqués, en radians et avec `ApproximationMethod` à `None`. Les variantes complexes, `sincos`, CORDIC, les approximations tabulées et les calculs en virgule fixe restent hors couverture. Le [test MDL et SLX](../core/tests/trigonometry.rs) relit un export produit par MATLAB Free et contrôle les deux courbes sur 201 instants.

## Vérifier le refroidissement à travers un tube

Ouvrir [conduction_tube.mdl](../examples/conduction_tube.mdl), choisir TR-BDF2, une durée de 10 s et un pas de 0,01 s. Une masse de capacité thermique 10 J/K, initialement à 80 °C, échange de la chaleur avec un milieu à 20 °C par une paroi cylindrique. Le tube mesure 50 cm de long. Les diamètres intérieur et extérieur valent respectivement 10 mm et 2 cm. La conductivité k vaut 0,5 W/(m·K).

La [loi de conduction](https://www.mathworks.com/help/simscape/ref/conductiveheattransfer.html) donne une conductance G = 2πkL / ln(dₒᵤₜ / dᵢₙ), soit 2,26618 W/K. La constante de temps vaut 10/G ≈ 4,41271 s. Poser ΔT = 60 exp(−Gt/10). Les trois courbes sont 20 + ΔT en °C, 1,8 ΔT en degrés Fahrenheit d’écart et G ΔT en watts.

| Temps (s) | Température (°C) | Écart (Δ°F) | Flux sortant (W) |
|---:|---:|---:|---:|
| 0 | 80,0000 | 108,0000 | 135,9708 |
| 1 | 67,8335 | 86,1003 | 108,3994 |
| 5 | 39,3222 | 34,7800 | 43,7876 |
| 10 | 26,2225 | 11,2004 | 14,1012 |

Ce tableau donne les valeurs analytiques arrondies. Les [tests de conduction](../core/tests/conduction.rs) comparent les trois courbes sur 1 001 instants avec et sans paramètre externe. Ils contrôlent aussi un montage dérivé de [Joule avec boîtier](joule-boitier.md), avec un contact plan de 100 W/K entre deux masses et deux parois cylindriques vers l’air. L’échange interne s’annule dans le bilan global. La courbe de flux par résistance thermique cumule la conduction et les résistances explicites vers l’air.

## Limites du modèle physique

Le [calcul de résistance thermique](../core/src/electrical/thermal.rs) est commun aux réseaux thermiques et aux montages électrothermiques à une ou deux masses. Le bloc `Conductive Heat Transfer` emploie deux bornes physiques et une conductivité positive constante `th_cond` en `W/(m*K)` ou `W/(K*m)`.

- Avec `wall_geometry` à `Planar` ou absent, G = k × `area` / `thickness`. La surface accepte `m^2`, `cm^2` et `mm^2`.
- Avec `Cylindrical`, les paramètres sont `L`, `d_in` et `d_out`. Toutes les longueurs acceptent `m`, `cm` ou `mm`. Les dimensions doivent être strictement positives et le diamètre extérieur supérieur au diamètre intérieur.
- La géométrie accepte également les noms qualifiés `foundation.enum.ConductionWallGeometry.Planar` et `foundation.enum.ConductionWallGeometry.Cylindrical`. Le coefficient variable par signal ou par table est refusé. La paroi ne stocke aucune chaleur.

Exécuter `cargo test --locked --manifest-path core/Cargo.toml --test trigonometry --test conduction --test convection --test joule_two` à la racine du dépôt. Les références analytiques de ces tests ne suffisent pas à établir une parité externe complète avec Simulink ou Simscape.
