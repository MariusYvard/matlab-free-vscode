# Filtres Simulink et résistance chauffante Simscape en 0.60.0

## Importer et exécuter deux filtres discrets en cascade

L’[exemple filter060.mdl](../examples/filter060.mdl) reçoit un échelon de −0,5 à 1,75 au temps 0,25 s. Lancer une simulation de deux secondes avec un pas de 0,01 s. Les sorties `First` et `Second` commencent à 0,5 et 0,15625, puis convergent toutes les deux vers 1,05. Le second filtre introduit un retard car le premier coefficient de son numérateur est nul.

| Étage | Numérateur | Dénominateur | Retards initiaux |
|---|---|---|---|
| Recursive | [0,5 0,25] | [2 −1 0,25] | [1 −2] |
| Delayed | [0 0,5 0,25 0,125] | [1 −0,125] | [0,25 −0,125 0,5] |

Le bloc [Discrete Filter](https://www.mathworks.com/help/simulink/slref/discretefilter.html) emploie les puissances croissantes du retard z⁻¹. Le [moteur](../core/src/simulation/blocks.rs) complète les coefficients manquants par des zéros à droite. En forme directe II, à chaque instant d’échantillonnage, il calcule la nouvelle valeur interne `w[k] = (u[k] − Σ aᵢ w[k−i]) / a₀` pour i ≥ 1. La sortie vaut `Σ bᵢ w[k−i]` pour i ≥ 0. L’ordre des états initiaux est celui des retards, du plus récent au plus ancien. Un scalaire initialise tous les retards à la même valeur.

La prise en charge couvre les signaux scalaires réels en double, les coefficients fixes en ligne et les ordres 0 à 16. Le dénominateur doit commencer par une valeur non nulle. L’option `a0EqualsOne` exige exactement 1. Une période explicite doit être un multiple entier positif du pas de base. Avec `SampleTime = -1`, le moteur utilise le pas de base. Il conserve la sortie entre deux déclenchements. Les données par trames, les autres structures de filtre, les coefficients et états initiaux sur ports, la remise à zéro externe et le calcul en virgule fixe restent hors périmètre.

### Comparer le SLX issu de Simulink

1. Dans MATLAB R2025b avec Simulink, ouvrir `test/parity` et lancer [filter060](../test/parity/filter060.m). Ce script construit les deux filtres, sauvegarde `mfv_filter060.slx`, le ferme, le rouvre et l’exécute avec le solveur discret à pas fixe. Il enregistre le temps et les deux sorties dans `filter060.mat`.
2. À la racine du dépôt, définir `MFV_CLI` ou `MFV_VSIX` et `MFV_EXPECT` comme en [0.57](simulation-057.md). Exécuter `python test/parity/filter060.py`. Le [comparateur](../test/parity/filter060.py) importe le même SLX et vérifie 201 lignes de trois colonnes, soit 603 valeurs, avec une tolérance absolue de 2 × 10⁻¹² sans terme relatif.
3. Sans MATLAB, l’option `--scipy` compare le MDL local à `scipy.signal.lfilter`. Elle reconstitue un historique d’entrée pour initialiser le filtre de SciPy. Dans `core`, exécuter `cargo test --test filter060` pour vérifier la récurrence explicite, l’export et la relecture locale du SLX, un filtre non récursif à période double et les paramètres refusés. Ce contrôle local reste distinct de l’import du modèle généré par Simulink.

La CLI locale Windows GNU en mode debug a validé les 603 valeurs du MDL face à SciPy avec un écart absolu maximal de 2,23 × 10⁻¹⁶, arrondi par excès.

## Reproduire le chauffage et le refroidissement

Ouvrir [joule060.mdl](../examples/joule060.mdl) et simuler 0,05 s avec un pas de 0,00005 s. La source continue de 8 V chauffe le composant. Remplacer la valeur `v0` par 2 V et relancer depuis l’état initial. La résistance continue à dissiper de l’énergie électrique, mais sa température baisse car le flux qui part vers l’air dépasse la puissance reçue.

| Grandeur | Valeur |
|---|---:|
| Température initiale T | 300 K |
| Température de l’air | 293,15 K |
| Résistance électrique R0 à T0 = 298,15 K | 1 Ω |
| Coefficient de température α | 0,00005 K⁻¹ |
| Constante de temps tc | 10 s |
| Facteur de dissipation K_d | 0,001 W/K |
| Résistance thermique vers l’air | 1 K/W |

Le bloc [Thermal Resistor](https://www.mathworks.com/help/simscape/ref/thermalresistor.html) réunit une résistance électrique et une capacité thermique. Dans le [solveur Rust](../core/src/electrical/joule.rs), le produit `tc × K_d` vaut ici 0,01 J/K. Le seul chemin de perte de cet exemple passe par la résistance thermique externe. Ajouter une autre perte proportionnelle à K_d compterait deux fois le refroidissement.

La résistance électrique vaut `R(T) = R0 × (1 + α × (T − T0))`. La puissance vaut `U²/R(T)` en tension imposée et `I² × R(T)` en courant imposé. Le bilan affiche la puissance Joule, les flux vers l’air, le travail reçu, la chaleur transférée, la variation d’énergie stockée et le résidu. Celui-ci est la somme de la variation d’énergie stockée et de la chaleur transférée, diminuée du travail reçu. Une variation d’énergie stockée négative est normale pendant le refroidissement.

## Périmètre du moteur

Le modèle doit expliciter `R0`, `T0`, `alpha`, `T`, `tc` et `K_d`. Les valeurs de R0, T0, alpha, tc et K_d sont strictement positives pour cette variante. Les temps peuvent être donnés en secondes ou millisecondes et le facteur en W/K ou mW/K. Une masse supplémentaire peut représenter un boîtier sur un nœud distinct. Le mode par masse et chaleur spécifique internes au composant reste hors périmètre. Les précédents modèles associant `Resistor` et `Thermal Mass` restent utilisables. Le bloc `Thermal Resistance` accepte désormais la propriété `resistance` ou l’ancienne propriété `R`, une seule à la fois.

L’exemple MATLAB Free utilise une mesure de température et l’option `EnergyBalance` de la référence thermique. Le modèle Simscape de contrôle instrumente séparément le courant et le flux de chaleur. La comparaison porte sur les mêmes grandeurs physiques dans deux modèles câblés séparément. Elle ne qualifie pas l’import direct du fichier SLX de contrôle, avec ses trois sondes et la configuration du solveur Simscape.

## Contrôle indépendant dans Simscape

1. Dans MATLAB R2025b avec Simulink et Simscape, ouvrir le dossier `test/parity` et lancer [joule060](../test/parity/joule060.m). Les composants proviennent de la bibliothèque Foundation. Les [connexions physiques](https://www.mathworks.com/help/simscape/ref/simscape.addconnection.html) utilisent les noms de ports. Le script sauvegarde le modèle 8 V dans `mfv_joule060.slx`, appelle `sim` à 8 V puis à 2 V, et enregistre les deux séries de mesures dans `joule060.mat`.
2. Depuis la racine du dépôt, définir `MFV_CLI` ou `MFV_VSIX` et `MFV_EXPECT` comme en [0.57](simulation-057.md). Exécuter `python test/parity/joule060.py`. Ce mode exige le fichier MAT issu de Simscape. Les deux tableaux de 10 001 lignes contiennent le temps et les mesures de température, de courant et de flux de chaleur.
3. Le [comparateur](../test/parity/joule060.py) intègre par trapèzes le produit de la tension par le courant mesuré et le flux thermique mesuré. Il utilise les pas de 5 µs de la référence `ode14x` avant de sélectionner un point sur dix pour le moteur TR-BDF2. Il vérifie la forme, la finitude, l’évolution de l’énergie stockée et un résidu de référence inférieur ou égal à 1 µJ. Il confronte ensuite 2 × 1 001 × 8 = 16 016 valeurs. Les canaux de convection et de rayonnement du moteur doivent aussi rester nuls.

| Grandeur comparée | Tolérance absolue, sans terme relatif |
|---|---:|
| Temps | 10⁻¹² s |
| Température | 0,0001 K |
| Puissance Joule | 5 µW |
| Flux thermique sortant | 0,0001 W |
| Travail, chaleur transférée, variation d’énergie et résidu | 3 µJ chacun |

## Vérifications locales sans MATLAB

- Dans `core`, exécuter `cargo test --test simulation060 --test simulation059 --test joule_coupling`. Le [test analytique](../core/tests/simulation060.rs) impose un courant constant et compare les deux modes TR-BDF2 à une solution exponentielle. Avec les coefficients de ce test, l’écart de température à 300 K vérifie `2 x′ = 20 − 0,8 x` et `x(0) = 0`.
- Depuis la racine, `python test/parity/joule060.py --scipy` utilise une intégration DOP853 indépendante pour contrôler les mêmes cas en tension. Cette option explicite fonctionne sans MATLAB. Les températures finales de référence à 50 ms sont d’environ 356,585 K à 8 V et 297,169 K à 2 V. Seule l’exécution du script MATLAB puis du comparateur sur le fichier MAT atteste une confrontation à Simscape.

Sur la CLI locale Windows GNU en mode debug, les 16 016 valeurs ont respecté les seuils face à SciPy. Les écarts absolus maximaux sur les deux scénarios atteignent 2,14 × 10⁻⁵ K pour la température et 5,99 × 10⁻⁷ J pour le résidu, arrondis par excès.
