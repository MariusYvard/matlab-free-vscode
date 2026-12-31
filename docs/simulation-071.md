# Simulation · Horloges conditionnelles et commandes électrothermiques

## Deux compteurs dans un sous-système activé

Ouvrir [rates071.mdl](../examples/rates071.mdl) avec une durée de 8 s et un pas de 0,125 s. Le Scope permet de comparer deux compteurs au signal d’activation. Le compteur rapide, initialisé à 2, avance de 1 à chaque pas actif. L’autre part de −3 et avance de 3 aux multiples de 0,5 s où le sous-système est actif. Les deux sorties restent constantes pendant les pauses.

La première pause commence à 1,25 s et se termine à 2,75 s. Le compteur rapide reprend à 2,75 s. Le lent attend le prochain multiple absolu de 0,5 s, soit 3 s. Les deux voies utilisent les états avant mise à jour. Le [contrôle d’activation](../core/src/simulation/conditional.rs) conserve l’origine de leurs horloges. Les étapes internes des solveurs ne valident aucun changement d’état discret.

Les [temps d’échantillonnage des sous-systèmes](https://www.mathworks.com/help/simulink/ug/managing-sample-times-in-subsystems.html) et les [instants d’exécution discrets](https://www.mathworks.com/help/simulink/ug/types-of-sample-time.html) motivent cette séparation. La prise en charge nouvelle vise un sous-système activé sans commande parente, avec conservation des états, des périodes multiples entières du pas et un décalage nul. Pour les opérateurs discrets concernés, une période lente est refusée sous déclenchement ou réinitialisation des états. Les blocs à cadence héritée ne bénéficient pas d’une propagation universelle des périodes. L’ordonnancement multitâche reste hors périmètre.

## Sources lisses et commutations dans le même réseau

Ouvrir [joule071.mdl](../examples/joule071.mdl) sur 0,05 s avec un pas de 0,00005 s. La première tension vaut `2 + sin(80 t)` volts. Une deuxième source, référencée à la première, passe de 6 à 3 V à 31,025 ms entre deux points de sortie. Les trois résistances partagent un réseau de cinq masses thermiques.

Le [circuit](../core/src/electrical/joule/circuit.rs) accepte les rampes et sinusoïdes en temps continu sur les commandes de tension, courant ou flux thermique prévues. Le [solveur](../core/src/electrical/joule.rs) distingue deux temps. Il évalue les entrées lisses à l’instant de chaque étape implicite TR-BDF2 et utilise l’intérieur du segment pour sélectionner le côté des discontinuités. Il scinde les intervalles au démarrage des rampes et aux commutations. Au bord du segment, il intègre la puissance jusqu’à la limite gauche avant de publier la limite droite. Le chemin avec réutilisation des facteurs du système thermique linéaire conserve ce traitement pour les excitations variables.

Les limites électriques de la [0.70](simulation-070.md) restent applicables. Les sinusoïdes échantillonnées ou pilotées par une horloge externe sont refusées. La précision dépend du pas choisi. L’élimination des contraintes électriques dans un circuit résistif ne couvre pas les DAE générales.

## Reproduction et niveau de preuve

Depuis la racine du dépôt, définir `MFV_CLI` sur l’exécutable Rust puis utiliser Python avec NumPy et SciPy.

```sh
python test/parity/sim071.py --local
python test/parity/joule071.py --scipy
cargo test --manifest-path core/Cargo.toml --test sim071
```

Le [comparateur logique](../test/parity/sim071.py) calcule indépendamment le nombre de fronts actifs à chaque cadence. Sur le CLI Windows local, les 65 instants et trois sorties correspondent exactement, soit 260 valeurs. Le [comparateur thermique](../test/parity/joule071.py) utilise le [modèle analytique du nœud commun](../test/parity/joule063.py) et DOP853. Sur 17 017 valeurs, l’écart maximal de température est de 1,271 × 10⁻⁵ K. Les 6 000 mesures énergétiques dérivées donnent un écart maximal de 1,353 × 10⁻⁷ J et un résidu maximal de 1,434 × 10⁻⁷ J. Ces chiffres proviennent du contrôle local indépendant.

Pour les références MathWorks, exécuter [sim071](../test/parity/sim071.m) et [joule071](../test/parity/joule071.m) depuis `test/parity` avec Simulink et Simscape. Les générateurs produisent deux modèles SLX et les matrices MAT associées. Les instants bruts de chaque compteur sont conservés avant maintien sur la grille commune. Relancer les deux comparateurs avec `--refs chemin/vers/les/fichiers` à la place de `--local` ou `--scipy`. Pour le contrôle d’un paquet, remplacer `MFV_CLI` par `MFV_VSIX` et définir `MFV_EXPECT` sur `native` ou `auto` pour les modes correspondants. Voir aussi les [tests de cadence, de conservation et de refus](../core/tests/sim071.rs).

## Confrontation aux modèles MathWorks

Le [contrôle R2025b du 31 décembre](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387729) construit les modèles, exporte les références et confronte les sorties du moteur sur quatre chemins. Les nombres ci-dessous ne sont pas multipliés par quatre.

| Modèle | Observable | Résultat par parcours |
|---|---|---|
| rates071 | 65 instants et trois sorties, MDL puis SLX | 260 valeurs par format, écart maximal nul |
| joule071 | Temps et 16 grandeurs sur la grille commune du SLX | 17 017 valeurs, écart maximal de température de 1,27092 × 10⁻⁵ K sur Temp2 |
| joule071 | Bilans sur six canaux | 6 000 valeurs dérivées, différence maximale de 1,352367 × 10⁻⁷ J et résidu maximal de 1,433669 × 10⁻⁷ J |

Le laboratoire de la livraison affiche les courbes issues du worker WebAssembly distribué et les références sur la même grille. Les bilans énergétiques sont calculés à partir des séries. Ce sont deux modèles de test générés avec les produits réels. La réussite sur ces topologies ne valide pas les modèles industriels arbitraires, les réseaux physiques multi-domaines ou les bibliothèques liées.
