# Effet Joule avec boîtier dans MATLAB Free 0.39

Ouvrir [joule_boitier.mdl](../examples/joule_boitier.mdl) dans VS Code. Choisir « Pas fixe » dans « Intégration », une durée de `2` s et un pas de `0.0005` s, puis cliquer sur « Simuler ». Ce profil électrothermique utilise TR-BDF2. Dans l’oscilloscope, garder les températures du cœur et du boîtier pour suivre leur montée commune. Pour observer le contact thermique, isoler la courbe « Flux vers le boîtier » sur les 50 premières millisecondes.

La résistance de 5 Ω sous 10 V fournit 20 W. Le cœur et le boîtier possèdent chacun une capacité thermique de 1 J/K. Ils échangent avec un milieu à 300 K par deux résistances thermiques de 1 K/W. Le contact entre les deux masses ne vaut que 0,01 K/W. Le flux interne se stabilise donc bien avant les températures.

| Temps | Cœur (K) | Boîtier (K) | Flux vers le boîtier (W) | Énergie stockée depuis le départ (J) | Énergie évacuée (J) |
|---|---:|---:|---:|---:|---:|
| 0 s | 300 | 300 | 0 | 0 | 0 |
| 5 ms | 300,08142 | 300,01834 | 6,30801 | 0,09975 | 0,00025 |
| 50 ms | 300,53745 | 300,43796 | 9,94982 | 0,97541 | 0,02459 |
| 1 s | 306,37096 | 306,27145 | 9,95025 | 12,64241 | 7,35759 |
| 2 s | 308,69640 | 308,59690 | 9,95025 | 17,29329 | 22,70671 |

Ce tableau donne les valeurs analytiques arrondies. À 2 s, le stockage et les pertes représentent ensemble les 40 J fournis. Le flux entre les deux masses sort du cœur et entre dans le boîtier. Le compter dans les pertes vers l’air fausserait le bilan.

## Équations et contrôle indépendant

Le [calcul Rust](../core/src/electrical/joule.rs) associe au cœur la masse raccordée au port thermique de la résistance électrique. Chaque [masse thermique](https://www.mathworks.com/help/simscape/ref/thermalmass.html) possède une capacité constante `C = mass × sp_heat`. Pour chaque [résistance thermique](https://www.mathworks.com/help/simscape/ref/thermalresistance.html), le profil MDL local utilise `R` en K/W et calcule le flux par différence de température divisée par R. Les transferts par [convection](convection.md) et [rayonnement](rayonnement.md) peuvent s’ajouter sur chacune des trois liaisons.

Avec les indices c pour le cœur, b pour le boîtier et a pour l’air, les deux bilans sont

$$
C_c \dot T_c = P - Q_{ca} - Q_{cb}, \qquad C_b \dot T_b = Q_{cb} - Q_{ba}.
$$

Dans le modèle fourni, la demi-somme des élévations de température `y = (Tc + Tb)/2 − 300` et leur demi-différence `z = (Tc − Tb)/2` s’annulent au départ. En additionnant puis en soustrayant les deux équations, on obtient `dy/dt = 10 − y` et `dz/dt = 10 − 201 z`. Les constantes de temps valent 1 s et environ 4,975 ms. Avec t en secondes, la solution exacte est

$$
y = 10(1-e^{-t}), \qquad z = \frac{10}{201}(1-e^{-201t}).
$$

Les [tests Rust](../core/tests/joule_two.rs) comparent les onze courbes à cette solution sur 4 001 instants par mode, fixe et adaptatif.

| Courbes dans l’ordre de sortie | Valeurs attendues | Tolérance absolue du test |
|---|---|---|
| Cœur, boîtier | 300 + y + z, 300 + y − z | 0,00002 K |
| Puissance Joule, pertes résistives, convectives et radiatives vers l’air | 20, 2y, 0, 0 | 0,00001 W |
| Énergie Joule, énergie évacuée, variation interne totale, résidu | 20t, 20t − 2y, 2y, 0 | 0,00001 J |
| Flux interne vers le boîtier | 200z | 0,004 W |

Un autre test vérifie l’amortissement du mode rapide après 5 s à pas de 0,1 s. Ce pas grossier ne permet pas de résoudre les premières millisecondes. Les autres contrôles couvrent un boîtier initialement plus chaud de capacité différente, le rayonnement entre masses, la convection externe, la conversion en degrés Celsius et les erreurs de branchement.

Exécuter `cargo test --locked --manifest-path core/Cargo.toml --test joule_two --test joule_coupling --test addons --test convection --test radiation`.

## Portée de la simulation

- Le montage [à une masse](joule-mixte.md) reste utilisable. Avec deux masses, un chemin passif entre elles et au moins un chemin vers l’air sont requis. Huit branches passives au total sont admises, y compris les branches parallèles. Le flux interne devient négatif lorsque le boîtier réchauffe le cœur.
- Le capteur reste raccordé au cœur. La température du boîtier est un état calculé supplémentaire, affiché dans l’unité du convertisseur. Le paramètre local `EnergyBalance "on"` sur `Thermal Reference` ajoute les huit courbes du bilan et le flux interne. Les énergies fournies et évacuées sont intégrées par trapèzes aux instants de sortie. Réduire le pas pour limiter l’erreur de quadrature, y compris en mode adaptatif.
- Une seule alimentation continue, une charge résistive, une température ambiante imposée et une chaîne de mesure sont prises en charge. Les réseaux arbitraires de plus de deux masses, les capacités variables et les nœuds intermédiaires sans masse restent hors périmètre. La validation analytique du modèle local ne démontre pas la parité avec Simscape.
