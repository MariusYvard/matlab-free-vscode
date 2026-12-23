# Deux sources, trois chauffages et deux cadences de filtrage en 0.63

## Observer le retour de courant

Ouvrir [joule063.mdl](../examples/joule063.mdl) et simuler 0,05 s avec un pas de 0,00005 s. Deux sources de tension partagent la masse électrique. Chaque source alimente une résistance chauffante. Les deux branches se rejoignent puis une troisième résistance chauffante ferme le circuit vers la masse. La température des trois résistances modifie leur valeur et donc la tension au point commun.

La première [source commandée](https://www.mathworks.com/help/simscape/ref/controlledvoltagesource.html) passe de 2 à 8 V à 12,525 ms. La seconde reçoit une commande de 6 000 puis 3 000 mV à partir de 31,025 ms. Au départ, le premier courant est négatif. Après le deuxième front, le second courant devient négatif à son tour. Quand le courant est négatif, la source absorbe de l’énergie et la résistance continue à chauffer.

Les trois corps possèdent chacun une capacité thermique de 0,01 J/K. Ils échangent avec un boîtier de 0,02 J/K et un dissipateur de 0,03 J/K. Les cinq masses partent de 300 K. Le réseau reprend les six chemins du [montage 0.62](simulation-062.md) et y ajoute quatre résistances thermiques. La deuxième charge rejoint le boîtier par 2 K/W et le dissipateur par 1 K/W. La charge commune rejoint le dissipateur par 1 K/W et la deuxième charge par 4 K/W.

Les [voltmètres](https://www.mathworks.com/help/simscape/ref/voltagesensor.html) mesurent les tensions aux bornes des résistances. Les [ampèremètres](https://www.mathworks.com/help/simscape/ref/currentsensor.html) sont orientés des sources vers la jonction puis de la jonction vers la masse. Les seize sorties du modèle se lisent ainsi.

| Voies | Mesures |
|---|---|
| Temperature, Temp2, Temp3 | Températures des trois chauffages en K |
| Case, Sink, Difference | Températures du boîtier et du dissipateur, puis écart entre le premier corps et le dissipateur en K |
| Current, Current2, Current3 | Courants en A, mA et A |
| AppliedVoltage, Voltage2, Voltage3 | Tensions des trois charges en V, V et mV |
| Loss, SinkLoss | Échanges du boîtier et du dissipateur avec l’air en W |
| Branch, Between | Flux dans un seul contact parallèle et dans le pont entre les masses passives en W |

Pour vérifier les lois du circuit, convertir d’abord en unités SI. Le courant de retour vaut I₁ + I₂. Les tensions des deux sources valent U₁ + U₃ et U₂ + U₃. Le [calcul électrique](../core/src/electrical/joule/circuit.rs) reconstruit les conductances à chaque étape implicite et résout les tensions inconnues par factorisation de Cholesky. Le [graphe thermique](../core/src/electrical/joule/graph.rs) reçoit une puissance Uᵢ Iᵢ par chauffage. Les deux calendriers de commande sont fusionnés pour éviter de franchir un front pendant une étape du solveur.

### Lire les bilans

Ajouter `EnergyBalance "on"` au bloc `Thermal Reference` du MDL pour obtenir huit voies de bilan thermique et, dans ce montage, cinq voies de puissance électrique. Chaque source fournit une puissance signée. Chaque résistance dissipe sa propre puissance. La somme algébrique des puissances des sources doit retrouver la somme des puissances dissipées.

[joule063.m](../test/parity/joule063.m) génère et simule `mfv_joule063.slx` sous Simscape. [joule063.py](../test/parity/joule063.py) importe directement cet enregistrement et compare les 1 001 instants et seize sorties aux lignes correspondantes de `MESH063` dans `joule063.mat`. Le pas de référence est de 5 µs. Les 17 017 valeurs brutes ont des tolérances absolues de 10⁻¹² s, 10⁻⁴ K, 10⁻⁴ W, 10⁻⁶ A et 10⁻⁶ V, avec conversion des seuils en mA et mV.

Le comparateur déduit des sondes les travaux des deux sources, l’énergie Joule, la variation d’énergie stockée, les pertes vers l’air et le résidu global. Chaque intervalle contenant une commutation est scindé au milieu. Les conductances sont interpolées au front, puis les puissances sont évaluées à gauche et à droite. Les 6 000 grandeurs dérivées et le résidu sont contrôlés à 3,2 × 10⁻⁶ J près. Les échanges internes ne contribuent pas aux pertes vers l’air.

### Limites du modèle physique

Le solveur admet une à huit sources indépendantes continues ou commandées par échelon ou impulsion. Elles ont chacune un nœud distinct et une masse de retour commune. Une commande et un convertisseur distincts sont requis par source pilotée. Les bornes des résistances chauffantes peuvent partager des jonctions électriques. Chaque chauffage possède son propre nœud thermique. Les masses des chauffages et les masses passives sont limitées ensemble à huit. Les limites de 24 chemins, 16 sondes et 80 blocs restent en vigueur. Les masses doivent être reliées entre elles hors de l’air, avec au moins un échange vers l’ambiance imposée. Les branches ouvertes, les îlots flottants et les sources de tension imposées sur un même nœud sont refusés.

## Deux formes de filtre à des fréquences différentes

Ouvrir [filter063.mdl](../examples/filter063.mdl), puis simuler 2 s au pas de 0,01 s. Le [Discrete Filter](https://www.mathworks.com/help/simulink/slref/discretefilter.html) de chaque branche rétablit ses états avant le calcul au front montant. Les filtres maintiennent leur sortie entre deux acquisitions.

| Sortie | Structure | Cadence | État initial | Sortie au redémarrage |
|---|---|---:|---|---|
| Transposed | Forme directe II transposée | 50 Hz | Deux retards [1 −2] | 1,875 à 0,42 s |
| Separate | Forme directe I | 20 Hz | Entrées passées [0,125 −0,25] et sortie passée 0,5 | −0,09375 à 1,20 s |

En forme directe I, `InitialStates` décrit les retards du numérateur et `InitialDenominatorStates` ceux du dénominateur. En forme directe II transposée, le premier coefficient du dénominateur doit être 1. Les deux réalisations acceptent les vecteurs de coefficients à largeur fixe sur ports. Les formes directes II standard et transposée acceptent également une condition initiale fournie par un bloc Constant sur le port x0. Les essais Rust couvrent ces variantes. Le traitement reste scalaire en double, avec seize retards au maximum, cumulés pour la forme directe I.

[filter063.m](../test/parity/filter063.m) sauvegarde et rouvre `mfv_filter063.slx`. Simulink enregistre les deux séries à leurs cadences propres. Le script maintient chaque valeur sur la grille d’observation de 10 ms pour constituer `FILTER063` dans `filter063.mat`. [filter063.py](../test/parity/filter063.py) compare les 603 valeurs, temps inclus, à 2 × 10⁻¹² près.

## Vérifications locales

Sur Windows GNU, la CLI de développement a exécuté le MDL à cinq masses face à SciPy. Les écarts absolus maximaux, arrondis par excès après conversion en unités SI, atteignent 8,78 × 10⁻⁶ K, 1,57 × 10⁻⁹ A, 4,95 × 10⁻¹⁰ V et 2,04 × 10⁻⁶ W. Le résidu maximal vaut 3,28 × 10⁻⁸ J. Le premier courant démarre à −0,667 A et le second termine à −0,666 A, à un milliampère près.

Les 603 valeurs du filtre reproduisent la référence SciPy avec un écart maximal inférieur à 2,23 × 10⁻¹⁶. Cet essai a révélé un décalage d’un échantillon à 1,20 s. Le calcul du front utilisait 24 × 0,05, légèrement supérieur à 120 × 0,01 en double précision. Le moteur calcule désormais les instants des échelons discrets à partir du compteur de pas de base commun.

La CLI a également relu les SLX et MAT enregistrés en [0.62](simulation-062.md) pour le montage à trois masses et le filtre à coefficients variables. Leurs contrôles portent sur 11 011 valeurs physiques, 4 000 grandeurs dérivées et 402 valeurs du filtre. Les contrôles MATLAB des nouveaux SLX en CI restent distincts des vérifications locales.

## Reproduire les essais

1. Dans MATLAB R2025b avec Simulink, Simscape et DSP System Toolbox, depuis `test/parity`, lancer `joule063; filter063`.
2. Depuis la racine du dépôt, définir `MFV_CLI` ou `MFV_VSIX` comme en [0.61](simulation-061.md), puis lancer `python test/parity/joule063.py` et `python test/parity/filter063.py`. Utiliser `--refs DOSSIER` pour des paires SLX et MAT déjà enregistrées.
3. En local sans MATLAB, ajouter `--scipy` aux deux commandes pour utiliser les MDL. Le premier contrôle élimine la jonction électrique par une formule explicite et intègre avec DOP853 séparément sur les trois intervalles. Le second utilise `scipy.signal.lfilter` et `lfiltic`. Une référence MATLAB absente n’active jamais automatiquement ce mode.
4. Dans `core`, exécuter `cargo test --test simulation063 --test simulation062 --test simulation061 --test simulation060 --test filter060 --test joule_two --test joule_coupling`. Les [tests Rust](../core/tests/simulation063.rs) couvrent les commutations simultanées, le changement d’ordre des blocs, le pilotage mixte en courant et en tension, les références de signe, les états sur port et l’aller-retour du filtre en SLX.
