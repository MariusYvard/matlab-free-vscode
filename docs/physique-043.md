# Boucles non linéaires et capacité thermique dans MATLAB Free 0.43.0

## Simuler une croissance limitée

Ouvrir [croissance.mdl](../examples/croissance.mdl). Simuler 2 s avec un pas de 0,001 s et le solveur raide TR-BDF2. L’état part de 0,125 et tend vers 1. Le produit de la population par la ressource disponible donne la loi x′ = 2x(1 − x). La solution exacte est x(t) = 1 / (1 + 7 exp(−2t)). Au dernier échantillon, on attend environ 0,88636022.

La boucle combine Integrator, Bias, Gain et Product. Le [plan de calcul](../core/src/simulation/coupled.rs) accepte les formules scalaires, les saturations et les zones mortes. Il réévalue les signaux aux instants intermédiaires. Dès qu’une de ces opérations potentiellement non linéaires apparaît, la factorisation à matrice constante est désactivée. Les modèles conditionnels, discrets ou avec des blocs non couverts conservent le moteur général.

Le [bloc Product](https://www.mathworks.com/help/simulink/slref/product.html) accepte aussi le paramètre Inputs égal à 1 pour un signal scalaire. Le produit d’un seul élément reproduit cet élément. La réduction vectorielle et le calcul matriciel de ce bloc restent absents.

## Chauffer une résistance à tension constante

Ouvrir [joule_variable.mdl](../examples/joule_variable.mdl) avec les mêmes réglages. La source fournit 10 V. À 290 K, la résistance vaut 5 Ω et la puissance initiale vaut 20 W. Lorsque la température augmente, la résistance croît et la puissance diminue. À 2 s, le corps atteint environ 303,18062 K.

Avec u = T − 290 en kelvins, R = 5(1 + 0,025u) en ohms et une résistance thermique de 2 K/W, la capacité thermique de 2 J/K donne u′ = 10 / (1 + 0,025u) − u/4. Le test Rust vérifie le temps écoulé par intégration analytique de dt/du. Le banc WebAssembly utilise un calcul RK4 indépendant à 16 sous-pas par intervalle de sortie.

Les modèles thermiques et électrothermiques partagent maintenant [les conversions de capacité](../core/src/electrical/thermal.rs). Pour essayer une autre représentation de la même masse, modifier une copie du modèle avec les paramètres ci-dessous.

| Paramètre | Valeur initiale | Autre valeur équivalente |
|---|---|---|
| mass | 2 kg | 2 000 g |
| sp_heat | 1 J/(kg*K) | 0,001 kJ/(kg*K) |

Le moteur accepte aussi les milligrammes et les J/(g*K). La masse, la capacité massique et leur produit doivent être positifs et finis. Les conversions se font à la lecture des paramètres. Les contrôles portent sur les [profils thermiques locaux](physique-042.md). La parité de ces deux nouveaux modèles avec les produits MathWorks reste à établir.

## Résolution implicite

Les deux étapes de [TR-BDF2](../core/src/stiff.rs) réutilisent les mêmes zones de travail dans un pas. La jacobienne est estimée par différences finies. Pour un ou deux états, la résolution utilise directement les coefficients, avec pivotement partiel pour deux états. De 3 à 32 états, le moteur conserve la factorisation LU de nalgebra.

Lorsque le pas complet de Newton ne réduit pas la norme maximale du résidu, le moteur essaie jusqu’à huit divisions par deux du déplacement. Le résidu reste contrôlé composante par composante au seuil de 10⁻¹¹(1 + |xᵢ|). Un pas qui échoue ne remplace jamais l’état courant. Un modèle hors domaine, une jacobienne singulière ou un échec de convergence peuvent encore interrompre la simulation. Les discontinuités arbitraires et les réseaux algébriques généraux ne sont pas couverts.

## Reproduire les mesures

Depuis la racine du dépôt, remplacer les chemins par ceux des modules extraits des deux VSIX portables.

~~~sh
cargo test --locked --manifest-path core/Cargo.toml --test nonlinear_thermal
cargo test --locked --manifest-path core/Cargo.toml --lib stiff::tests
node docs/bench-nonlinear-043.cjs ancien/mfv_core.wasm nouveau/mfv_core.wasm
~~~

Les [tests d’intégration](../core/tests/nonlinear_thermal.rs) couvrent le modèle logistique converti en SLX, trois modes de résolution, les unités thermiques et les entrées invalides. Les tests unitaires comparent un système à dérivée saturante à une bissection indépendante des deux équations implicites.

Le [banc direct](bench-nonlinear-043.cjs) vérifie 2 001 échantillons par modèle avant le chronométrage. Il alterne les versions sur 11 passages de chauffe et 51 mesures. Chaque passage contrôle aussi la stabilité de la trame binaire renvoyée. Les durées incluent la simulation et la production des colonnes MFT1, hors chargement du module, lecture du fichier MDL, transfert vers la webview et dessin.
