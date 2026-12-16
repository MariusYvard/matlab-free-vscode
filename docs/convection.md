# Refroidissement par convection dans MATLAB Free 0.36

Ouvrir [convection.mdl](../examples/convection.mdl) dans VS Code, puis lancer une simulation de 10 s avec un pas de 0,01 s et le solveur TR-BDF2. Un corps à 176 °F, soit 80 °C, échange de la chaleur avec de l’air à 20 °C. Les trois mesures de l’oscilloscope utilisent des unités distinctes.

| Instant | Température du corps | Écart corps–air | Flux vers l’air |
|---|---:|---:|---:|
| 0 s | 80,00 °C | 108,00 Δ°F | 120,00 W |
| 5 s | 42,07 °C | 39,73 Δ°F | 44,15 W |
| 10 s | 28,12 °C | 14,62 Δ°F | 16,24 W |

Ces valeurs arrondies proviennent de la solution analytique. La capacité thermique vaut 0,1 kg × 100 J/(kg·K), soit 10 J/K. La surface de 1 000 cm² vaut 0,1 m². Le coefficient de convection de 20 W/(m²·K) donne une conductance de 2 W/K et une constante de temps de 5 s. L’écart en kelvins vaut donc 60 exp(−t/5). Le flux est positif du corps vers l’air.

## Paramètres du profil local

- [Convective Heat Transfer](https://www.mathworks.com/help/simscape/ref/convectiveheattransfer.html) utilise deux bornes physiques, A sur `lconn:1` et B sur `rconn:1`. Le moteur calcule la puissance de A vers B par le produit `heat_tr_coeff × area × (T_A − T_B)`. Les deux facteurs sont strictement positifs. Les unités de surface acceptées sont `m^2`, `cm^2` et `mm^2`. Le coefficient accepte `W/(K*m^2)` ou `W/(m^2*K)`. Il peut être lié à une variable scalaire avant simulation. `thermal_type` accepte `Constant` ou `foundation.enum.constant_variable.constant`, avec le mode constant par défaut.
- [Thermal Mass](https://www.mathworks.com/help/simscape/ref/thermalmass.html) utilise `T` et [Temperature Source](https://www.mathworks.com/help/simscape/ref/temperaturesource.html) utilise `temperature`. Les valeurs absolues acceptent les unités `K`, `degC` et `degF`. En l’absence d’unité, elles sont en kelvins. La source à une borne utilise la référence thermique du réseau. L’ancienne convention à deux bornes reliée à la référence reste utilisable.
- Le [capteur de température](https://www.mathworks.com/help/simscape/ref/temperaturesensor.html) mesure A moins B. Pour lire une température absolue en °C ou °F, relier B à la référence thermique et choisir `Unit "degC"` ou `Unit "degF"` avec `AffineConversion "on"` sur le [convertisseur de sortie](https://www.mathworks.com/help/simscape/ref/pssimulinkconverter.html). Pour un écart, garder `AffineConversion "off"`, valeur par défaut. Un écart de 10 K correspond à 10 Δ°C ou 18 Δ°F. Il ne faut alors appliquer aucun décalage d’origine.

## Vérification et limites

Les [tests Rust](../core/tests/convection.rs) comparent les trois mesures au refroidissement analytique sur 1 001 instants. Ils comparent aussi la chaleur transférée, calculée par intégration trapézoïdale du flux, à la perte d’énergie du corps. Un second cas vérifie le changement de signe pendant le réchauffement. Lancer `cargo test --locked --manifest-path core/Cargo.toml --test convection`.

Le [calcul thermique](../core/src/electrical/thermal.rs) conserve des températures nodales en kelvins. Les entrées sous le zéro absolu sont refusées. Sur la grille de sortie, une température nodale inférieure à −10⁻¹⁰ K interrompt la simulation avec l’instant concerné. Le seuil tolère les arrondis numériques. Les écarts de température et les flux peuvent être négatifs.

Ce profil exige une référence thermique et des paramètres explicites. Le coefficient variable piloté par un troisième port, les propriétés dépendant de la température, le rayonnement et les changements de phase restent hors périmètre. Ces ajouts concernent les réseaux purement thermiques. Le modèle électrothermique à effet Joule conserve son propre jeu de paramètres. Les liens MathWorks documentent les conventions utilisées. La vérification s’appuie sur des solutions analytiques locales et ne couvre pas l’ensemble des fichiers Simscape.
