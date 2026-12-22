# Deux horloges décalées et bilan électrique en 0.57.0

## Échantillonner le procédé et son retour à des instants distincts

[Exemple MATLAB Free](../examples/multirate057.m) · [Moteur](../core/src/control/mimo/multirate.rs)

```matlab
[Y,T,X,V] = mfv_multirate(G,H,R,t,x0,[offsetG offsetH],sign);
```

La commande propre à MATLAB Free conserve les [appels de la 0.56](simulation-056.md). Les décalages facultatifs du procédé G et du contrôleur H valent zéro par défaut. Chacun doit être un nombre entier de pas de la grille, exprimé en secondes, entre zéro inclus et la période correspondante exclue. Le dernier argument vaut −1 pour le retour négatif par défaut, +1 pour un retour positif. Le signal appliqué au procédé est `R + sign*V`. Pour spécifier les décalages, fournir aussi le vecteur d’état initial x0, avec les états du procédé suivis de ceux du contrôleur.

Chaque sortie est maintenue à zéro avant son premier échantillon puis conserve sa dernière valeur. Les états X sont enregistrés avant traitement de l’instant courant. Lors d’un déclenchement simultané, le solveur factorise une fois `I − sign Dg Dh` et réutilise la factorisation. Deux horloges décalées peuvent ne jamais coïncider. La vérification de singularité intervient lors de la première coïncidence effective. Ni la stabilité du système ni le conditionnement de la boucle ne sont garantis.

La démonstration utilise deux entrées et trois sorties, une grille de 10 ms, des périodes de 30 et 40 ms et un état initial non nul. Le premier essai utilise des décalages de 10 et 20 ms, le second inverse les décalages et le signe. Le retour positif amplifie fortement la réponse. Cette trajectoire sert à vérifier les équations sur un horizon limité à 2,4 s.

## Observer les échanges d’énergie dans un réseau RLC

[Diagramme](../examples/rlc057.mdl) · [Calcul des puissances](../core/src/electrical/energy.rs) · [Tests](../core/tests/simulation057.rs)

Dans un diagramme électrique linéaire, ajouter le paramètre `EnergyBalance "on"` sur le bloc `Electrical Reference`. Réserver cinq des seize traces pour l’énergie des condensateurs, l’énergie des inductances, la dissipation cumulée, le travail reçu des sources et le résidu. Le bilan reste désactivé si le paramètre est absent ou vaut `"off"`. Les semi-conducteurs non linéaires et les réseaux couplés à d’autres domaines ne sont pas couverts par ce bilan.

- L’énergie stockée est la somme des termes `C·Vc²/2` et `L·I²/2`. La tension Vc est celle de la capacité interne.
- Les pertes incluent les résistances, les résistances série des condensateurs et bobines et les fuites parallèles des condensateurs. Une source qui absorbe de la puissance réduit le travail reçu.
- Le résidu vaut la variation d’énergie stockée augmentée des pertes et diminuée du travail reçu. La quadrature utilise les trapèzes entre sorties et les deux limites des événements signalés, sans intégrer les étapes adaptatives rejetées. Un pas grossier ou une excitation rapide peuvent produire un résidu important.

Le diagramme applique 4 V après 35 ms à une résistance de 1,5 Ω en série avec une bobine de 1 H et 0,5 Ω, puis deux condensateurs opposés en parallèle de 0,125 F et 0,375 F. Ils partagent la même contrainte de tension. Pour le temps τ écoulé depuis l’échelon, la tension attendue est `4[1 − exp(−τ)(cos τ + sin τ)]`, le courant `4 exp(−τ) sin τ` et le travail reçu vaut deux fois la valeur numérique de la tension en unités SI. Le test TR-BDF2 compare les sept traces à ces équations sur 2 001 points avec une erreur absolue inférieure à 3 × 10⁻⁵ dans chaque unité. Il vérifie aussi que désactiver le bilan conserve les deux signaux.

## Reproduire les contrôles

Depuis `core`, exécuter `cargo test --test simulation057 --test simulation056 --test rotation_energy`. Depuis la racine, avec NumPy et SciPy disponibles, définir `MFV_CLI` sur l’exécutable local ou `MFV_VSIX` sur un paquet de confiance avec `MFV_EXPECT` égal à `wasm`, `native` ou `auto`.

- Pour le contrôle hors ligne, utiliser `python test/parity/multirate057.py --numpy`.
- Pour la référence externe, lancer [multirate057](../test/parity/multirate057.m) depuis `test/parity` dans MATLAB avec Control System Toolbox, puis `python test/parity/multirate057.py` depuis la racine. Le fichier MAT est obligatoire dans ce mode.

Le [comparateur](../test/parity/multirate057.py) contrôle neuf tableaux et 6 428 valeurs. Les sorties MIMO sont calculées indépendamment en résolvant simultanément les cinq équations des deux systèmes. Le réseau utilise une récurrence en charge et courant avec le même pas d’Euler implicite que le moteur par défaut. Cette comparaison porte sur la discrétisation. Le contrôle analytique TR-BDF2 porte sur l’écart à la solution continue. Le générateur MATLAB n’utilise ni Simulink ni Simscape.
