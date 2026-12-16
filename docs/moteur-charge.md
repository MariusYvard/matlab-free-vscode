# Moteur à courant continu en charge

Ouvrir [moteur_charge.mdl](../examples/moteur_charge.mdl) dans l’éditeur de diagrammes. Lancer la simulation sur 2 s avec un pas de 0,01 s. Le moteur part du repos sous 12 V. À 0,5 s, le couple résistant passe de 0 à 2 N·m. La vitesse reste continue, mais sa pente diminue à cet instant. Pour contrôler le régime permanent, prolonger la simulation jusqu’à 12 s.

La bibliothèque propose deux blocs distincts. **Moteur CC** conserve son entrée unique pour le fonctionnement à vide. **Moteur CC en charge** (`LoadedDCMotor`) attend deux entrées scalaires connectées, dans cet ordre.

1. La tension d’induit U en volts.
2. Le couple de charge T en N·m. Un couple positif s’oppose au sens positif de rotation. Un couple négatif entraîne l’arbre dans ce sens.

Dans les propriétés, choisir une seule sortie `MotorOutput` par bloc.

| Choix | Grandeur | Limite pour cet exemple |
|---|---|---:|
| `speed` | Vitesse ω | 5 rad/s |
| `current` | Courant i | 7 A |
| `torque` | Couple électromagnétique K i | 7 N·m |
| `backEmf` | Force contre-électromotrice K ω | 5 V |

Le couple électromagnétique équilibre la charge et le frottement à vitesse constante. Les paramètres R, L, K, J et f valent chacun 1 en unités SI dans cet exemple. Le modèle continu suit les équations

~~~text
L di/dt = U − R i − K ω
J dω/dt = K i − f ω − T
~~~

K est commun aux équations électrique et mécanique. Le frottement est visqueux. Aucun effet de saturation, d’échauffement ou de frottement sec n’est modélisé. Ce bloc local échange des signaux orientés et ne propose pas de ports physiques acausaux. L’édition et la relecture MDL et SLX sont vérifiées dans MATLAB Free. L’exécution de ce type de bloc dans Simulink et la parité avec un bloc Simscape ne sont pas établies.

## Vérification analytique

En notant d = max(0, t − 0,5), la solution pour les paramètres de l’exemple est

~~~text
A(t) = 1 − exp(−t) (cos(t) + sin(t))
B(t) = 1 − exp(−t) (cos(t) − sin(t))
ω(t) = 6 A(t) − B(d)
i(t) = 6 B(t) + A(d)
~~~

Le test [loaded_drive.rs](../core/tests/loaded_drive.rs) vérifie les quatre sorties avec un pas de 0,007 s, qui place la commutation entre deux points. Il compare aussi une charge constante à un échelon déjà actif pour les trois solveurs, vérifie le rejet d’une entrée débranchée et simule dix moteurs simultanés. Exécuter `cargo test --locked --test loaded_drive` depuis `core`.

## Performances des simulations continues

La compilation repère les systèmes linéaires indépendants alimentés par des expressions constantes. RK4 conserve ces entrées pendant les évaluations intermédiaires, en pas fixe et adaptatif. Les sorties restent calculées sur la grille demandée. Une charge variable comme celle de cet exemple, une rétroaction, une commande conditionnelle ou un échantillonnage conservent le calcul général. Le solveur raide garde également son calcul général. Les trois tableaux de travail RK4 partagent un espace sur la pile jusqu’à 16 états et une seule allocation au-delà.

Pour comparer deux moteurs WebAssembly extraits des VSIX, depuis la racine du dépôt, exécuter

~~~sh
node docs/bench-rk4.cjs chemin/ancien/mfv_core.wasm chemin/nouveau/mfv_core.wasm
~~~

Le script mesure l’appel direct au moteur, avec compilation du diagramme déjà décodé et production de la trame binaire MFT1. Il exclut le démarrage du module, la lecture MDL et l’affichage dans VS Code. Il alterne les deux versions, écarte 11 appels de chauffe par version et conserve les 51 durées suivantes en millisecondes avec médiane et 95e percentile. Les quatre scénarios couvrent le moteur à vide à pas fixe sur 201 et 20 001 points, le même moteur à pas adaptatif sur 2 001 points et une boucle de rétroaction à pas fixe sur 2 001 points. Chaque trame doit reproduire celle de référence octet par octet. La vitesse du moteur à vide est aussi comparée à 6 A(t). Pour la rétroaction, la comparaison porte uniquement sur la version de référence.
