# Réseaux thermiques à plusieurs masses et filtres à coefficients variables en 0.62

## Mesurer un chauffage sur dix voies

Ouvrir [joule062.mdl](../examples/joule062.mdl) et simuler 0,05 s au pas de 0,00005 s. À 12,525 ms, la tension passe de 2 à 8 V entre deux sorties. Les trois [masses thermiques](https://www.mathworks.com/help/simscape/ref/thermalmass.html) partent de 300 K. Le corps chauffé stocke 0,01 J/K, le boîtier 0,02 J/K et le dissipateur 0,03 J/K. L’air reste à 293,15 K.

Le réseau contient six [résistances thermiques](https://www.mathworks.com/help/simscape/ref/thermalresistance.html). Les deux contacts en parallèle entre le corps et le boîtier valent 1 et 4 K/W. Le corps rejoint également le dissipateur par 2 K/W. Un pont de 3 K/W relie les deux masses passives. Le boîtier et le dissipateur perdent de la chaleur vers l’air par 4 et 2 K/W respectivement.

| Sortie | Lecture attendue |
|---|---|
| Temperature, Case, Sink | Températures du corps, du boîtier et du dissipateur en K |
| Current, AppliedVoltage | Courant série en A et tension en parallèle en V |
| Loss, SinkLoss | Flux du boîtier et du dissipateur vers l’air en W |
| Between | Flux orienté du dissipateur vers le boîtier en W, négatif lorsque le boîtier est plus chaud |
| Difference | Température du corps moins celle du dissipateur en K |
| Branch | Flux du seul contact de 4 K/W entre corps et boîtier en W |

Le [solveur](../core/src/electrical/joule/graph.rs) associe chaque masse à une variable d’état et chaque chemin à ses deux bornes. À chaque calcul, il retire à une extrémité la puissance qu’il ajoute à l’autre. Les chemins parallèles restent séparés. Le [capteur de flux](https://www.mathworks.com/help/simscape/ref/heatflowratesensor.html) voit ainsi un cinquième du flux total des deux contacts lorsque sa branche vaut 4 K/W. Une borne de la branche doit être isolée par le capteur série. La mesure porte aussi sur les chemins de conduction, de convection et de rayonnement pris en charge.

Le [voltmètre](https://www.mathworks.com/help/simscape/ref/voltagesensor.html) se branche en parallèle, y compris côté charge de l’ampèremètre. Les [sondes de température](https://www.mathworks.com/help/simscape/ref/temperaturesensor.html) lisent A − B ou A avec la référence absolue interne. Les métadonnées des ports déterminent la polarité. Les tests Rust couvrent la sonde absolue à deux ports et le voltmètre inversé en mV. Le témoin Simscape utilise les sondes différentielles et un voltmètre en V.

Le modèle accepte une seule source électrique, une seule résistance chauffante, jusqu’à huit masses en comptant le corps chauffé, 24 chemins, 16 voies instrumentées et 80 blocs physiques et de mesure au total. Il conserve une référence thermique et une température ambiante imposée. Chaque masse doit rejoindre le chauffage par un chemin indépendant de l’air. Une masse isolée, deux masses sur le même nœud ou une jonction intermédiaire sans capacité sont refusées. Ces limites s’appliquent au réseau électrothermique décrit ici.

## Vérifier l’énergie

Dans un MDL, l’option propre à MATLAB Free `EnergyBalance "on"` sur `Thermal Reference` ajoute huit voies. L’énergie interne varie de Σ Cᵢ (Tᵢ − Tᵢ₀). Seuls les échanges avec l’air entrent dans le cumul des pertes. Le résidu vaut la variation d’énergie interne plus les pertes cumulées moins l’énergie Joule fournie. L’intégration par trapèzes tient compte des deux côtés du front électrique. La voie de transfert vers le boîtier des modèles à deux masses reste disponible.

Le [comparateur](../test/parity/joule062.py) relit directement `mfv_joule062.slx`, créé par [joule062.m](../test/parity/joule062.m). Il retient un point sur dix de la référence Simscape `ode14x` à 5 µs. Les 1 001 instants et dix mesures représentent 11 011 valeurs brutes. Les tolérances absolues sont de 10⁻¹² s, 10⁻⁴ K, 10⁻⁴ W, 10⁻⁶ A et 10⁻⁹ V.

Le comparateur recalcule les quatre grandeurs énergétiques à partir des capteurs des deux exécutions. Il intègre V × I de part et d’autre du front en interpolant I/V au milieu de l’intervalle. Les 4 000 valeurs dérivées et le résidu du modèle sont contrôlés à 3,2 × 10⁻⁶ J près. Décaler la commutation de 5 µs modifierait l’apport d’environ 3 × 10⁻⁴ J.

## Modifier deux polynômes pendant le calcul

Ouvrir [filter062.mdl](../examples/filter062.mdl) et simuler 2 s au pas de 0,01 s. Deux [Mux](https://www.mathworks.com/help/simulink/slref/mux.html) alimentent les ports du [Discrete Filter](https://www.mathworks.com/help/simulink/slref/discretefilter.html) en forme directe II. Le numérateur passe de [0,5  0,25] à [0,75  0,25] à 0,32 s. Le coefficient de premier retard du dénominateur passe de −0,5 à 0,25 à 0,75 s. Les retards sont conservés à chaque modification. Le front de remise à zéro à 0,42 s rétablit les états [1 −2] avant de calculer la sortie, qui vaut **2,125**.

Le [routage](../core/src/simulation/routes.rs) développe les coefficients en signaux scalaires de largeur fixe. Le [filtre](../core/src/simulation/filter.rs) les échantillonne à sa propre cadence et maintient sa sortie entre deux acquisitions. Les vecteurs constants restent utilisables. Le dénominateur sur port exige `a0EqualsOne` et son premier élément est remplacé par 1. Le périmètre couvre une entrée réelle en double et un ordre de 0 à 16. Les bus de coefficients, les largeurs variables et les conditions initiales sur port restent hors périmètre.

[filter062.m](../test/parity/filter062.m) sauvegarde et rouvre le SLX dans Simulink. [filter062.py](../test/parity/filter062.py) vérifie les 201 instants et sorties correspondantes, soit 402 valeurs, à 2 × 10⁻¹² près.

## Vérifications locales

La CLI Windows GNU de développement a exécuté les deux exemples MDL avec les comparateurs SciPy. Les maxima absolus sont arrondis par excès.

| Mesure locale | Écart maximal |
|---|---:|
| Températures et différence | 4,24 × 10⁻⁵ K |
| Flux thermiques | 1,35 × 10⁻⁵ W |
| Courant et tension | 1,55 × 10⁻⁸ A et 0 V |
| Grandeurs énergétiques recalculées | 7,52 × 10⁻⁸ J |
| Valeur absolue du résidu du modèle | 7,08 × 10⁻⁸ J |
| Filtre | 2,23 × 10⁻¹⁶ |

Cette même CLI a rejoué les fichiers SLX et MAT enregistrés par le [contrôle MATLAB R2025b précédent](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51320476079). Les 9 009 valeurs des réseaux à une et deux masses et les 402 valeurs du filtre à coefficients constants passent les contrôles de la 0.61. Les nouveaux SLX à dix sorties et à coefficients variables disposent de leurs propres contrôles MATLAB en CI.

## Reproduire les essais

1. Dans MATLAB avec Simulink et Simscape, depuis `test/parity`, lancer `joule062; filter062`.
2. Depuis la racine du dépôt, définir `MFV_CLI` ou `MFV_VSIX` comme en [0.61](simulation-061.md), puis exécuter `python test/parity/joule062.py` et `python test/parity/filter062.py`. L’option `--refs DOSSIER` indique où trouver les paires SLX et MAT enregistrées.
3. En local sans MATLAB, ajouter explicitement `--scipy` à chaque commande Python. Les exemples MDL sont alors confrontés à DOP853 par intervalle de tension et à `scipy.signal.lfilter` par intervalle de coefficients. Les contrôles par défaut échouent lorsqu’une référence MATLAB manque.
4. Dans `core`, exécuter `cargo test --test simulation062 --test simulation061 --test simulation060 --test filter060 --test joule_two --test joule_coupling`. Les [essais Rust](../core/tests/simulation062.rs) incluent une étoile de huit masses dont la solution se réduit à deux modes analytiques, les échanges non linéaires, les refus de câblage et un aller-retour du filtre au format SLX.
