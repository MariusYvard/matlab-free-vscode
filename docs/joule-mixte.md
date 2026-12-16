# Effet Joule et refroidissement combiné dans MATLAB Free 0.38

Ouvrir [joule_mixte.mdl](../examples/joule_mixte.mdl) dans VS Code, choisir TR-BDF2 et simuler 600 s au pas de 0,5 s. Dans l’oscilloscope, masquer les courbes d’énergie pour comparer les puissances sur une échelle en watts. Une résistance alimentée sous 3 A chauffe un corps de capacité thermique 100 J/K. Le milieu ambiant reste à 26,85 °C. La convection et le rayonnement évacuent la chaleur en parallèle.

| Grandeur | Départ | Équilibre analytique |
|---|---:|---:|
| Température du corps | 26,85 °C | 126,85 °C |
| Résistance électrique | 25,5 Ω | 30 Ω |
| Puissance Joule | 229,5 W | 270 W |
| Flux convectif | 0 W | 200 W |
| Flux radiatif | 0 W | 70 W |
| Variation d’énergie interne | 0 J | 10 000 J |

La puissance électrique continue d’augmenter pendant la montée en température car la résistance croît et le courant est imposé. À l’équilibre, les deux flux sortants compensent la puissance reçue. Les énergies cumulées d’entrée et de sortie continuent donc à augmenter, même lorsque la température se stabilise.

## Modèle utilisé

Le [calcul Rust](../core/src/electrical/joule.rs) résout la température absolue T d’une seule masse thermique. La résistance suit la loi locale `R(T) = R₀ [1 + α (T − Tref)]`. La puissance vaut `I² R(T)` sous courant imposé ou `V² / R(T)` sous tension imposée. L’exemple prend R₀ = 30 Ω à 400 K et α = 0,0015 K⁻¹.

Pour une température ambiante constante Ta et une capacité thermique C, le bilan s’écrit

$$
C\,\frac{dT}{dt} = P_{\text{Joule}} - (G + H)(T - T_a) - B(T^4 - T_a^4).
$$

Les coefficients s’additionnent sur les branches reliant directement le corps au milieu.

| Chemin thermique | Contribution |
|---|---|
| [Résistance thermique](https://www.mathworks.com/help/simscape/ref/thermalresistance.html) | G additionne les inverses des résistances. Le profil local utilise la clé `R` en K/W. |
| [Convection à coefficient constant](convection.md) | H additionne les produits `heat_tr_coeff × area`, en W/K. |
| [Rayonnement](rayonnement.md) | B additionne les produits `rad_tr_coeff × area`, en W/K⁴. |

Dans l’exemple, G = 0, H = 2 W/K et B = 4 × 10⁻⁹ W/K⁴. Le flux radiatif à 400 K vaut donc `4e-9 × (400⁴ − 300⁴) = 70 W`. Les lois de référence pour la [convection](https://www.mathworks.com/help/simscape/ref/convectiveheattransfer.html) et le [rayonnement](https://www.mathworks.com/help/simscape/ref/radiativeheattransfer.html) sont appliquées avec des coefficients fournis par le modèle.

## Mesures et limites

- Ajouter `EnergyBalance "on"` sur `Thermal Reference` pour activer le bilan local. Huit courbes supplémentaires affichent les quatre puissances, les énergies cumulées fournie et transférée, la variation d’énergie interne et le résidu. Avec `"off"` ou sans paramètre, la température reste la seule trace, comme dans [joule.mdl](../examples/joule.mdl).
- Les flux vers le milieu sont positifs lorsque le corps est plus chaud. L’énergie transférée peut être négative si le milieu réchauffe le corps. Le résidu vaut la variation d’énergie interne plus l’énergie transférée, moins l’énergie Joule. Les puissances sont intégrées par trapèzes sur la grille de sortie. Réduire le pas pour évaluer l’erreur de quadrature.
- Les températures `T`, `temperature` et `T_ref` acceptent K, degC et degF. La sortie du convertisseur en degC ou degF nécessite `AffineConversion "on"`. Le solveur utilise les kelvins. Une température absolue négative ou une résistance électrique nulle ou négative interrompt le calcul.
- Le profil exige une source continue, une résistance chauffante, une masse, une température ambiante, les références des deux domaines et une chaîne de mesure vers un seul Scope. Il accepte de un à huit chemins passifs en parallèle. Il utilise TR-BDF2 à pas fixe ou adaptatif. Les chemins en série, les réseaux à plusieurs masses ou charges, les alimentations commutées et les coefficients variables du milieu restent hors périmètre.

## Vérification indépendante

Dans la variante sans rayonnement, l’écart `x = T − 300` en kelvins vérifie `100 dx/dt = 229,5 − 1,595 x`. La solution analytique `x(t) = (229,5 / 1,595) × (1 − exp(−0,01595 t))` et son intégrale donnent les neuf courbes de référence. Les [tests Rust](../core/tests/joule_coupling.rs) les comparent à 1 001 instants par mode, avec une tolérance de 0,00005 pour la température et les puissances, et de 0,01 J pour les énergies. Ils contrôlent aussi les équilibres à deux puis trois chemins, la conversion Fahrenheit et les erreurs de branchement.

Exécuter `cargo test --locked --manifest-path core/Cargo.toml --test joule_coupling --test addons --test convection --test radiation`. Ces contrôles s’appuient sur les équations locales. La prise en charge d’un modèle Simscape électrothermique arbitraire reste à vérifier.
