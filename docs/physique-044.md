# Réponse transitoire et unités thermiques dans MATLAB Free 0.44.0

## Comparer deux décroissances

Ouvrir les fichiers MDL dans VS Code, choisir une durée de 2 s et un pas de 0,001 s, puis sélectionner le solveur raide TR-BDF2. Comparer les échantillons de l’oscilloscope aux prévisions suivantes.

| Modèle | Grandeur | Départ | À 1 s | À 2 s |
|---|---|---:|---:|---:|
| [Boucle de retour](../examples/retour_inverse.mdl) | État x | 1 | 0,367879 | 0,135335 |
| [Refroidissement compact](../examples/refroidissement_compact.mdl) | Température en K | 310 | 302,130613 | 297,357589 |

Dans la boucle, le bloc [Unary Minus](https://www.mathworks.com/help/simulink/slref/unaryminus.html) fournit −x à l’intégrateur. Sa réponse est x(t) = exp(−t). Les blocs [Sum](https://www.mathworks.com/help/simulink/slref/sum.html) et [MinMax](https://www.mathworks.com/help/simulink/slref/minmax.html) à une entrée scalaire transmettent la même valeur à l’oscilloscope avec `Inputs = 1`. Les références de bibliothèque de ces trois blocs sous `simulink/Math Operations` sont aussi reconnues. Le moteur travaille ici sur des signaux réels scalaires. La réduction vectorielle, les types à virgule fixe et l’édition graphique de toutes les variantes ne sont pas couverts.

Dans le montage thermique, la capacité vaut 2 g × 1 kJ/(kg·K) = 2 J/K. Une résistance de 1 000 K/kW vaut 1 K/W. La constante de temps vaut donc 2 s et la température suit T(t) = 290 + 20 exp(−t/2). Le [montage équivalent](../examples/thermique.mdl) emploie d’autres unités et donne la même courbe.

## Unités supplémentaires

| Composant | Paramètre | Unités acceptées | Conversion interne |
|---|---|---|---|
| [Thermal Resistance](https://www.mathworks.com/help/simscape/ref/thermalresistance.html) | `R_unit` | `K/W`, `K/kW`, `mK/W`, `K/mW` | K/W, facteurs 1, 0,001, 0,001 et 1 000 |
| Heat Flow Rate Source | `heat_flow_unit` | `W`, `kW`, `mW` | W, facteurs 1, 1 000 et 0,001 |

La [conversion](../core/src/electrical/thermal.rs) de la résistance s’applique aux profils thermiques et électrothermiques. La source à flux imposé concerne le profil thermique. Son signe est conservé. Une unité inconnue, une résistance non positive ou une conductance non finie provoque une erreur. La prise en charge reste limitée aux topologies reconnues et les deux nouveaux exemples sont contrôlés par les équations ci-dessus, sans validation externe de ces fichiers dans Simscape.

## Coût du pas implicite

Pour x′ = Ax + b(t) avec A constante, les deux étapes de [TR-BDF2](../core/src/stiff.rs) utilisent la même matrice I − αA. Le cache local à la simulation garde jusqu’à 16 factorisations indexées par le coefficient exact α. Un système à un état utilise une division. Pour deux états, le moteur conserve les coefficients triangulaires et la permutation de pivot. De 3 à 32 états, il utilise la factorisation LU de nalgebra.

Lorsque b est constant sur tout l’intervalle, la première estimation de chaque étape est l’état de la dernière évaluation. Sa dérivée peut être réutilisée. Pour un pas avec une correction par étape, on passe de cinq à trois évaluations. La dérivée est recalculée après chaque correction et au début du pas suivant. Les rampes et sinusoïdes sont réévaluées aux temps intermédiaires. Le [solveur non linéaire](physique-043.md) reste distinct.

## Reproduire les vérifications

Les [tests d’intégration](../core/tests/held_linear.rs) contrôlent la boucle en MDL et après conversion SLX, les profils thermiques et les unités invalides. Les tests unitaires contrôlent aussi les pivots, la singularité et le changement de consigne. Pour mesurer les deux éditions portables, remplacer les chemins par les modules des VSIX extraits.

~~~sh
cargo test --locked --manifest-path core/Cargo.toml --test held_linear --test stiff_linear --test nonlinear_thermal
cargo test --locked --manifest-path core/Cargo.toml --lib stiff::tests
node docs/bench-stiff.cjs ancien/mfv_core.wasm nouveau/mfv_core.wasm
node docs/bench-forced-042.cjs ancien/mfv_core.wasm nouveau/mfv_core.wasm
node docs/bench-nonlinear-043.cjs ancien/mfv_core.wasm nouveau/mfv_core.wasm
~~~

Les durées des bancs directs comprennent la simulation et l’encodage des sorties, hors transfert au panneau et dessin. Voir les [campagnes de mesure](performances.md) pour les résultats comparés.
