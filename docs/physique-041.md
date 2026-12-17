# Fonctions mathématiques et paroi à conductivité variable

## Comparer modulo, reste et racine signée

Ouvrir [modulo.mdl](../examples/modulo.mdl) dans l’éditeur de diagrammes, régler la durée sur 2 s et le pas sur 0,125 s. La rampe fournit u = 2t − 2 et le diviseur vaut 1. À t = 0,625 s, u vaut −0,75. La première courbe affiche 0,25 et la deuxième −0,75. À t = 1,375 s, les deux affichent 0,75. La troisième courbe représente la racine carrée de la valeur absolue de u, affectée du signe de u.

La bibliothèque **Calcul** propose deux nouvelles tuiles. Le sélecteur d’opérateur adapte le nombre d’entrées. Brancher le dividende en haut et le diviseur en bas. Revenir à une fonction unaire retire la seconde entrée.

| Bloc | Opérateurs proposés dans l’éditeur |
|---|---|
| [Fonction mathématique](https://www.mathworks.com/help/simulink/slref/mathfunction.html), une entrée | `exp`, `log`, `2^u`, `10^u`, `log10`, `magnitude^2`, `square`, `conj`, `reciprocal`, `transpose`, `hermitian` |
| Fonction mathématique, deux entrées | `hypot`, `rem`, `mod` |
| [Racine carrée](https://www.mathworks.com/help/simulink/slref/sqrt.html) | `sqrt`, `signedSqrt`, `rSqrt` |

Le calcul porte sur des scalaires réels. Conjuguer ou transposer un scalaire réel le laisse inchangé. Pour les restes non nuls, [mod](https://www.mathworks.com/help/matlab/ref/double.mod.html) prend le signe du diviseur et `rem` celui du dividende. Avec un diviseur nul, `mod` conserve le dividende et `rem` produit une valeur non finie qui interrompt la simulation. Les corrections d’arrondi de MATLAB près des multiples flottants ne sont pas garanties.

Pour les anciens modèles à deux entrées utilisant `pow`, le moteur garde le calcul direct de la puissance si `SignedPower` est absent ou à `off`. Le réglage explicite `on` conserve le signe du premier opérande. Ce bloc de puissance reste hors des choix de l’éditeur. Les variantes complexes, les méthodes itératives et les types à virgule fixe restent hors couverture.

## Refroidissement à conductivité tabulée

Ouvrir [conduction_table.mdl](../examples/conduction_table.mdl), choisir TR-BDF2, une durée de 10 s et un pas de 0,005 s. Le corps est à 80 °C, le milieu à 20 °C. La capacité vaut 10 J/K, la surface 100 cm² et l’épaisseur 1 cm. La [paroi conductrice](https://www.mathworks.com/help/simscape/ref/conductiveheattransfer.html) utilise la moyenne des températures des deux faces. Interpoler linéairement entre les couples (20 °C, 1), (30 °C, 1,5), (50 °C, 2,5). Les conductivités sont en W/(m·K). Hors de cet intervalle, la valeur de l’extrémité la plus proche est maintenue.

Pour cet exemple, en notant Δ la différence de température en kelvins, la puissance sortante vaut Δ × (1 + 0,025 Δ) en watts. L’équation 10 dΔ/dt = −Δ × (1 + 0,025 Δ) donne Δ = 60 E / (1 + 1,5 × (1 − E)) avec E = exp(−t/10). Le tableau ci-dessous donne des valeurs analytiques arrondies.

| Temps (s) | Corps (°C) | Écart (Δ°F) | Flux (W) |
|---:|---:|---:|---:|
| 0 | 80,0000 | 108,0000 | 150,0000 |
| 1 | 67,5087 | 85,5156 | 103,9355 |
| 5 | 42,8850 | 41,1930 | 35,9781 |
| 10 | 31,3299 | 20,3939 | 14,5391 |

Le profil thermique et le profil Joule acceptent `thermal_type` à `Tabulated data` ou `foundation.enum.ConstantVariableTabulated.Tabulated` sur une paroi plane à deux bornes. Renseigner deux vecteurs lignes numériques de même longueur, de 2 à 256 valeurs et au plus 1 024 caractères par contenu de vecteur. Les températures `temp_TLU` sont strictement croissantes en K, degC ou degF. Les conductivités `th_cond_TLU` sont positives en `W/(m*K)` ou `W/(K*m)`. Le réseau thermique accepte au total huit branches non linéaires de conduction ou rayonnement. Le profil Joule conserve [ses propres limites](joule-boitier.md). Les cylindres exigent encore une conductivité constante. Le port K à signal variable reste hors couverture.

Les [tests de refroidissement](../core/tests/wall_table.rs) vérifient les trois courbes sur 2 001 instants, les valeurs aux bornes, le flux inverse et le bilan de 60 J d’un montage Joule en régime permanent. Les [tests de diagrammes](../core/tests/math_blocks.rs) couvrent entre autres le parcours MDL → SLX → simulation dans MATLAB Free. Exécuter `cargo test --locked --manifest-path core/Cargo.toml --test wall_table --test math_blocks --test conduction --test radiation --test trigonometry --test joule_two` à la racine du dépôt. Les calculs analytiques ne constituent pas une comparaison externe avec Simulink et Simscape.
