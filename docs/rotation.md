# Réseaux mécaniques en rotation dans MATLAB Free 0.34

Ouvrir [torsion.mdl](../examples/torsion.mdl) dans VS Code et lancer une simulation sur 2 secondes avec un pas de 0,005 s. Choisir le solveur TR-BDF2 pour reproduire les contrôles du [test Rust](../core/tests/rotation.rs). La vitesse part de 60 tours/minute, soit environ 6,283 rad/s. Le ressort inverse le mouvement après environ 0,605 s, puis l’amortisseur dissipe l’énergie.

## Profil physique local

Le moteur calcule la vitesse angulaire de chaque nœud et équilibre les couples à chaque jonction. Le [solveur nodal Rust](../core/src/electrical/foundation.rs) utilise la correspondance entre vitesse et tension, couple et courant. Une inertie stocke l’énergie cinétique, un ressort stocke l’énergie de torsion et un amortisseur dissipe de la puissance. Les blocs partagent leurs bornes mécaniques sans imposer de sens de propagation du signal.

| Bloc | Paramètres et convention |
|---|---|
| [Inertia](https://www.mathworks.com/help/simscape/ref/inertia.html) | Un port. `inertia` en kg·m², strictement positive. `InitialSpeed` en rad/s ou rpm, nulle par défaut. |
| [Rotational Spring](https://www.mathworks.com/help/simscape/ref/rotationalspring.html) | `spr_rate` en N·m/rad, strictement positive. `InitialAngle` en rad ou deg, nul par défaut. Le couple vaut la raideur multipliée par la déformation angulaire. |
| [Rotational Damper](https://www.mathworks.com/help/simscape/ref/rotationaldamper.html) | `D` en `N*m/(rad/s)`, strictement positif. Le couple vaut D fois la vitesse relative. [Viscous.ssc](../examples/Viscous.ssc) illustre la loi reconnue par le compilateur de composants locaux. |
| Mechanical Rotational Reference | Vitesse nulle. Relier la référence au réseau. |
| [Ideal Torque Source](https://www.mathworks.com/help/simscape/ref/idealtorquesource.html) | Couple positif du carter C vers le rotor R. Commande en N·m par Simulink-PS Converter depuis Constant, Step ou Inport. |
| [Ideal Rotational Motion Sensor](https://www.mathworks.com/help/simscape/ref/idealrotationalmotionsensor.html) | Vitesse relative du rotor par rapport au carter en rad/s. Seule la sortie de vitesse est traitée. |
| [Ideal Torque Sensor](https://www.mathworks.com/help/simscape/ref/idealtorquesensor.html) | À placer en série. Couple positif du rotor vers le carter en N·m. |

Le modèle local fixe les numéros de bornes. Le ressort et l’amortisseur vont de `lconn:1` à `rconn:1`. Les capteurs ont R sur `lconn:1`, C sur `rconn:2` et la mesure sur `rconn:1`. La source pilotée a C sur `lconn:1`, R sur `rconn:2` et la consigne sur `rconn:1`. Relier chaque mesure via un PS-Simulink Converter à un Scope ou Outport. Les chaînes d’unité explicites sont `kg*m^2`, `N*m/rad`, `N*m/(rad/s)`, `N*m`, `rad/s` et `rad`. Les cibles initiales locales admettent aussi `rpm` et `deg`.

## Vérification et limites

Dans l’exemple, avec un moment d’inertie de 2 kg·m², une raideur de 8 N·m/rad et un amortissement de 4 N·m·s/rad, la vitesse analytique est

$$
\omega(t)=2\pi e^{-t}\left[\cos(\sqrt{3}t)-\frac{\sin(\sqrt{3}t)}{\sqrt{3}}\right].
$$

Le test compare aussi une précharge de 30 degrés et un autre montage avec un échelon de 8 N·m à 35 ms, entre deux points de la grille de 10 ms. Pour ce dernier, il vérifie le couple mesuré et l’égalité entre l’impulsion du couple et la variation de moment cinétique. Pour le rejouer, lancer `cargo test --manifest-path core/Cargo.toml --locked --test rotation`.

Les contrôles signalent notamment les vitesses initiales incompatibles sur un arbre rigide, les unités incohérentes et les composants d’un autre domaine. Additionner les inerties rigidement reliées avant simulation. Les limites du solveur nodal s’appliquent, dont 64 inconnues. Ce profil couvre les modèles respectant les conventions ci-dessus. Il ne valide pas les paramètres implicites ni toutes les dispositions de ports des fichiers Simscape externes. Le couplage direct de cette mécanique à une machine électrique, les jeux, les frottements secs et la dynamique multicorps restent hors périmètre. Les liens MathWorks documentent les lois et conventions de référence. Les tests comparent des solutions analytiques locales.
