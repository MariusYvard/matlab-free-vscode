# Un pont électrothermique et un filtre à déclenchement irrégulier en 0.64

## Observer une inversion du courant

Ouvrir [joule064.mdl](../examples/joule064.mdl), régler la durée à 0,05 s et le pas à 0,00005 s. Afficher `Current5`, `BridgeCopy` et `BridgeMilliAmps`. Les deux premières traces se superposent. La dernière indique le même courant en mA. Le courant de la branche transversale change de signe quand la première source passe de 2 à 8 V à 12,525 ms. À 31,025 ms, la seconde commande passe de 6 000 à 3 000 mV.

Deux diviseurs de tension partagent la masse électrique. Les résistances R1 et R3 se rejoignent au point A, R2 et R4 au point B. R5 relie A à B. Chaque résistance varie avec sa propre température et dissipe UᵢIᵢ. Après conversion en unités SI, les cinq [capteurs de courant](https://www.mathworks.com/help/simscape/ref/currentsensor.html) et les cinq voltmètres permettent de vérifier I₁ = I₃ + I₅, I₂ + I₅ = I₄ et U₃ − U₄ = U₅. `Current2` est en mA et `Voltage3` en mV.

Les cinq corps de 0,01 J/K, le boîtier de 0,02 J/K et le dissipateur de 0,03 J/K démarrent à 300 K. Quinze résistances thermiques les relient entre eux et à l’air. Seules `Loss` et `SinkLoss` évacuent de l’énergie vers l’extérieur. Les autres flux sont internes. L’option `EnergyBalance "on"` sur `Thermal Reference` ajoute aux 24 mesures huit voies de bilan et sept puissances individuelles, soit 39 traces en tout.

Un signal physique peut alimenter plusieurs [convertisseurs PS-Simulink](https://www.mathworks.com/help/simscape/ref/pssimulinkconverter.html) et chaque convertisseur plusieurs sorties. Le moteur vérifie l’unité de chaque chemin. Côté commande, un échelon, une constante ou une impulsion peut alimenter plusieurs convertisseurs. Un convertisseur peut piloter plusieurs sources de même nature. Une destination à deux pilotes ou une unité incompatible interrompt la simulation. La limite du réseau électrothermique passe à 128 blocs et 32 voies de mesure. La limite de huit masses demeure.

## Reprendre un filtre sur un front

Ouvrir [filter064.mdl](../examples/filter064.mdl), simuler 2 s au pas de 0,01 s et comparer `Strobe` et `Filtered`. Le [déclencheur](https://www.mathworks.com/help/simulink/slref/trigger.html) exécute le sous-système sur les deux sens de franchissement. Entre les 14 exécutions, la sortie conserve sa dernière valeur. Elle vaut zéro avant le premier front à 40 ms.

Le [filtre discret](https://www.mathworks.com/help/simulink/slref/discretefilter.html) en forme directe II calcule w = u + 0,5 w₋₁ puis y = 0,5 w + 0,25 w₋₁. Un front montant de remise à zéro charge le retard depuis le port externe d’état initial. La commande change à 0,65 s puis à 1,45 s et le filtre ne la lit qu’aux déclenchements suivants.

| Exécution | Retard chargé | Sortie |
|---|---:|---:|
| 0,04 s | 1 | 0,25 |
| 0,73 s | −2 | −0,125 |
| 1,52 s | 0,75 | 1,25 |

Le port d’état initial accepte une valeur scalaire ou un Mux correspondant au nombre de retards. Un sous-système activé avec réinitialisation relit cet état à la réactivation. Sous commande conditionnelle, utiliser une période héritée ou le pas de base. La reprise concerne les retards du filtre dans la simulation en cours.

## Reproduire les contrôles

Depuis la racine, avec `MFV_CLI` pointant vers le moteur compilé, les deux commandes suivantes utilisent les MDL du dépôt et SciPy.

```sh
python test/parity/joule064.py --scipy
python test/parity/filter064.py --scipy
```

Le calcul indépendant résout les deux tensions de jonction par déterminant puis intègre les sept températures avec DOP853 par intervalles entre commutations. Le filtre utilise `scipy.signal.lfilter` sur les seuls instants de déclenchement, avec conversion des retards vers la forme transposée. Sous Windows GNU, le contrôle local a donné un résidu maximal de 4,00 × 10⁻⁸ J, un écart maximal d’énergie de 4,08 × 10⁻⁸ J et un écart maximal de 2,23 × 10⁻¹⁶ pour le filtre.

Pour le contrôle externe, lancer [joule064](../test/parity/joule064.m) et [filter064](../test/parity/filter064.m) sous MATLAB R2025b avec Simulink et Simscape. Les comparateurs réimportent les SLX générés et utilisent les MAT produits par les simulations MathWorks.

```sh
matlab -batch "cd test/parity; joule064; filter064"
python test/parity/joule064.py --refs test/parity
python test/parity/filter064.py --refs test/parity
```

- [joule064.py](../test/parity/joule064.py) compare le temps et 24 mesures de `mfv_joule064.slx` à une ligne sur dix de `MESH064` dans `joule064.mat` (10 001 × 25). Les 25 025 valeurs sont contrôlées à 10⁻¹² s, 10⁻⁴ K ou W, 10⁻⁶ A ou V, 10⁻³ mA ou mV près. Le comparateur reconstruit les travaux des deux sources, l’énergie Joule, la variation d’énergie stockée, les pertes et le résidu sur 1 000 intervalles. Il vérifie ces 6 000 valeurs à 3,2 × 10⁻⁶ J près.
- [filter064.py](../test/parity/filter064.py) compare les 603 valeurs de temps, sortie et déclenchement de `mfv_filter064.slx` à `FILTER064` dans `filter064.mat` (201 × 3). La tolérance absolue est de 2 × 10⁻¹². Les quatorze indices de transition doivent correspondre exactement.

Les tests [simulation064.rs](../core/tests/simulation064.rs) couvrent aussi les branchements partagés, les erreurs de raccordement et d’unité, les deux modes du solveur physique, la réactivation, les largeurs de Mux et un aller-retour du filtre au format SLX.
