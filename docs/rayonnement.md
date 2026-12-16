# Rayonnement thermique dans MATLAB Free 0.37

Ouvrir [rayonnement.mdl](../examples/rayonnement.mdl) dans VS Code, choisir TR-BDF2 et simuler 10 secondes au pas de 0,01 s. L’oscilloscope affiche la température du corps et la puissance rayonnée. La température initiale est de 400 K. Le réservoir à 0 K est un cas limite mathématique choisi pour disposer d’une solution analytique.

| Temps | Température du corps | Flux vers le réservoir |
|---|---:|---:|
| 0 s | 400,000 K | 102,400 W |
| 5 s | 358,934 K | 66,392 W |
| 10 s | 330,800 K | 47,899 W |

## Loi et paramètres

Le bloc [Radiative Heat Transfer](https://www.mathworks.com/help/simscape/ref/radiativeheattransfer.html) relie deux nœuds thermiques. A correspond à `lconn:1` et B à `rconn:1` dans le modèle local. Le flux de chaleur positif va de A vers B. Le moteur applique la loi de Stefan-Boltzmann aux températures absolues en kelvins.

$$
Q_{A\to B}=k S (T_A^4-T_B^4)
$$

- `area` donne la surface S en `m^2`, `cm^2` ou `mm^2`. L’exemple utilise 1 000 cm², soit 0,1 m².
- `rad_tr_coeff` donne le coefficient effectif k en `W/m^2/K^4` ou `W/(m^2*K^4)`. Il vaut 4 × 10⁻⁸ W/(m²·K⁴) dans l’exemple. Une variable scalaire peut le fournir avant le lancement.
- Les deux paramètres doivent être explicites, positifs et finis. Le coefficient effectif inclut déjà les effets de géométrie et d’émissivité. Le moteur ne les calcule pas à partir d’une scène 3D.

Le [solveur Rust](../core/src/electrical/radiation.rs) initialise chaque résolution par une approximation linéaire à 300 K. Il corrige ensuite les flux des branches radiatives par la méthode de Newton amortie en conservant les contraintes linéaires du réseau. La loi est évaluée sous la forme factorisée `(A−B)(A+B)(A²+B²)` pour limiter les pertes de précision près de l’équilibre.

## Vérification

La capacité thermique C du corps de l’exemple vaut 10 J/K. Pour un réservoir à 0 K, l’équation `C dT/dt = −k S T⁴` donne

$$
T(t)=\frac{400}{(1+0{,}0768\,t)^{1/3}}.
$$

Le tableau ci-dessus présente les valeurs analytiques arrondies. Les [tests Rust](../core/tests/radiation.rs) contrôlent la température sur 1 001 instants avec trois intégrateurs. Le seuil d’erreur absolue est de 0,00001 K pour TR-BDF2 et 0,05 K pour les deux variantes d’Euler implicite. D’autres cas contrôlent la conservation de l’énergie de deux masses isolées, l’inversion des flux, deux branches en parallèle, un équilibre à puissance imposée et le rejet de paramètres invalides.

Pour les rejouer, exécuter `cargo test --locked --manifest-path core/Cargo.toml --test radiation --test convection --test networks`.

## Limites

Le profil exige un réseau purement thermique avec référence, au plus huit branches radiatives et 64 inconnues nodales et de branche au total. Il conserve les [conversions de température](convection.md). Le solveur limite Newton à 32 itérations et chaque recherche d’amortissement à 16 essais. Une matrice singulière, un résidu qui ne décroît plus, une valeur non finie ou une température convergée sous le zéro absolu au-delà de la tolérance d’arrondi provoque une erreur. Vérifier les unités, les liaisons et le pas dans ce cas. Le profil ne traite ni échanges spectraux, ni facteurs de vue automatiques, ni coefficients variables en cours de simulation. Les contrôles utilisent des solutions analytiques locales. La compatibilité avec un export Simscape complet reste à vérifier.
