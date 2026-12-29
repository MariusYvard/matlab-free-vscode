# Deux réseaux physiques et une commande commune en 0.65

Consulter aussi les [13 opérations Simulink, les 4 opérateurs de signaux physiques et leurs limites](blocs-065.md) ainsi que l’[inventaire par bloc](blocs-065.csv). Les opérateurs PS Gain, PS Abs, PS Bias et PS Saturation disposent de tests Rust ciblés. Le modèle comparé à Simscape R2025b pour les deux réseaux ne teste pas ces quatre opérateurs. Les principes de [propagation des unités](https://www.mathworks.com/help/simscape/ug/physical-signal-unit-propagation.html) et la [résolution de réseaux physiques](https://www.mathworks.com/help/simscape/ug/how-simscape-simulation-works.html) délimitent les extensions nécessaires pour les signaux dimensionnés et les systèmes différentiels et algébriques génériques.

## Essai dans le Scope

Ouvrir [joule065.mdl](../examples/joule065.mdl), régler la durée à 0,05 s et le pas à 0,00005 s. Le [pont de la version 0.64](simulation-064.md) conserve ses 24 sorties. Un second réseau ajoute sept mesures. Ses deux résistances sont en série et chauffent une plaque par deux contacts distincts. Chaque circuit a son propre retour, son propre air ambiant et sa propre configuration de solveur.

Comparer « AppliedVoltage » plus « Voltage3 » convertie de mV en V à « UpperV » plus « LowerMV » convertie de mV en V. Les deux sommes passent de 2 V à 8 V au front commun de 12,525 ms. Le changement de la seconde source du pont à 31,025 ms ne modifie pas la commande du montage série. Le courant de ce dernier atteint environ 3,993 A à 50 ms.

Pour suivre la dissipation, superposer « UpperK », « LowerK » et « PlateK ». À 50 ms, les températures atteignent environ 329,44 K, 337,10 K et 319,66 K. Le contact thermique de 2 K/W évacue moins bien la chaleur du corps inférieur que celui de 1 K/W du corps supérieur. « EscapeMW » affiche la fuite thermique de la plaque en milliwatts. Ces valeurs proviennent de la référence locale SciPy.

## Architecture et contraintes

La [décomposition en composantes connexes](../core/src/electrical/networks.rs) travaille sur les identifiants de blocs et les connexions physiques du modèle aplati. Une liaison de conservation ou un signal physique associe les blocs au même réseau. Un signal Simulink issu d'un générateur pris en charge peut commander des convertisseurs dans plusieurs réseaux sans fusionner leurs équations. Les entrées d'un Scope commun sont distribuées localement puis remises dans leur ordre d'origine. Le moteur trie les Outport par numéro global, indépendamment de l'ordre des blocs et du nom des mesures.

Les systèmes utilisent une grille de sortie commune. Chaque réseau résout ses propres équations, événements et sous-pas. Les états se cumulent. Le champ « networks » du résultat décrit chaque intégration, et « network » identifie le réseau de chaque trace. Ces numéros dépendent de l'ordre de découverte. Un échec de compilation ou de calcul interrompt toute la réponse. On peut associer les familles de solveurs physiques déjà disponibles, sous réserve de leurs limites propres.

| Contrôle | Limite |
|---|---|
| Modèle physique multiple | 8 réseaux, 512 blocs et 1 024 connexions au total |
| Configuration | Un bloc Solver Configuration par réseau dans le cas multiple |
| Réseau électrothermique | 128 blocs, 256 liaisons, 8 masses, 8 sources, 24 chemins thermiques, 32 mesures par réseau |
| Résultat combiné | 64 voies, bilans inclus, au plus 20 001 instants |
| Protocole MFT1 | 1 colonne de temps puis 1 à 64 colonnes de mesures. En-tête et représentation double inchangés. Les anciens lecteurs restent limités à 16 voies. |

La [simulation Simscape](https://www.mathworks.com/help/simscape/ug/how-simscape-simulation-works.html) associe une configuration à chaque réseau physique distinct. Les [convertisseurs d'unités](https://www.mathworks.com/help/simscape/ug/working-with-simulink-units.html) définissent la frontière avec les signaux Simulink. Le sous-ensemble local refuse un retour de mesure d'un réseau vers la commande d'un autre, les chaînes de traitement arbitraires entre convertisseurs, les pilotes multiples, les voies absentes et les composants non reconnus. Le chargement de code Simscape propriétaire, les réseaux arbitraires de contraintes algébriques, la résolution couplée de plusieurs réseaux et l'export général en SLX restent hors périmètre.

## Reproduction et statut des preuves

Depuis la racine, avec MFV_CLI pointant vers le moteur compilé, lancer les vérifications locales suivantes.

~~~sh
cargo test --locked --manifest-path core/Cargo.toml --test simulation064 --test simulation065
python test/parity/joule065.py --scipy
~~~

Le [test Rust](../core/tests/simulation065.rs) vérifie les intégrations fixe et adaptative du modèle à dix masses, sept résistances chauffantes et trois alimentations. Les deux bilans activés portent le résultat à 57 traces. Le test inverse aussi les blocs et les liaisons, renomme les blocs, vérifie le partage d'un Scope et ajoute un troisième réseau RLC sans modifier les mesures thermiques. Un [test du worker](../extension/test/networks065.cjs) lit les 31 sorties du modèle en MFT1. Le formatage des trames et leur décodage sont contrôlés séparément.

Sous Windows GNU x64, les dix tests Rust simulation064 et simulation065 sont passés. La première assertion du nouveau test MFT1 prévoyait à tort 58 signaux. Le compte corrigé de 57 signaux et une colonne de temps correspond aux 31 mesures et aux 26 grandeurs de bilan. Le [comparateur SciPy](../test/parity/joule065.py) utilise DOP853 par intervalle entre commutations. Les 32 032 valeurs du MDL ont passé la comparaison locale. Sur 11 000 grandeurs dérivées, le résidu maximal vaut 4,00 × 10⁻⁸ J et l'écart maximal à la référence vaut 4,08 × 10⁻⁸ J. Ces contrôles recouvrent ceux du pont 0.64.

Pour la référence externe, [joule065.m](../test/parity/joule065.m) complète le SLX issu de joule064 avec des composants Foundation. Simscape exécute l'ensemble sous ode14x au pas de 5 µs. Le comparateur réimporte le SLX et vérifie une ligne sur dix de DUAL065. Les tolérances absolues valent 10⁻¹² s, 10⁻⁴ K ou W, 10⁻⁶ A ou V, avec conversion des unités préfixées, et 3,2 × 10⁻⁶ J. Le [bilan de qualification](performances-065.md) consigne les exécutions MathWorks séparément du contrôle local.

~~~sh
matlab -batch "cd test/parity; joule064; joule065"
python test/parity/joule065.py --refs test/parity
~~~
