# Simulation 0.66 · voies vectorielles et jonctions thermiques

## Deux essais reproductibles dans le Scope

Ouvrir [sim066.mdl](../examples/sim066.mdl), régler la durée à 4 s et le pas à 0,125 s. Quatre sources échantillonnées changent à 0,5 s, 1 s, 1,5 s et 2 s. Les voies passent dans un gain de 2 et un biais de −1. Y1 est le produit scalaire du vecteur retardé d’un pas avec [2 −1 3 −2]. Y2, Y3 et Y4 en donnent la somme, le produit et le maximum avant le retard. Y5 et Y6 décomposent Y2 en deux sommes. Les impulsions Y7 à Y10 identifient les changements de chaque voie, y compris au premier échantillon lorsque la valeur diffère de zéro.

Ouvrir [thermal_sim066.mdl](../examples/thermal_sim066.mdl), régler la durée à 0,05 s et le pas à 0,00005 s. Le [modèle à deux réseaux](simulation-065.md) conserve ses dix masses, ses sept chauffages et ses trois alimentations. Cinq résistances thermiques supplémentaires introduisent deux jonctions sans stockage dans le deuxième réseau. Trois capteurs rendent observables les températures des jonctions en degrés Celsius et Fahrenheit et leur écart en millikelvins. Les 31 sorties précédentes et les trois nouvelles partagent la même horloge.

Le premier réseau reste indépendant. Dans le second, superposer UpperK, LowerK et PlateK dans le Scope. La chaleur circule désormais aussi par les deux nœuds intermédiaires. Pour comparer JunctionC et JunctionF sur une même échelle, calculer `(JunctionF - 32) / 1.8`. SpreadMK doit coïncider avec mille fois la différence des deux températures ramenées en degrés Celsius.

## Compilation du signal

La [décomposition en voies](../core/src/simulation/vectors.rs) suit les ports du graphe indépendamment de l’ordre des blocs. Une voie peut être réutilisée par plusieurs destinataires. Le compilateur réemploie le moteur scalaire pour les calculs, les états, l’ordonnancement et les événements. Un retard et un détecteur maintiennent un état distinct sur chaque voie. La décomposition se fait avant la boucle de calcul.

| Famille | Sous-ensemble pris en charge |
|---|---|
| Sources | Constantes et valeurs avant/après un Step sous forme de lignes réelles. Entrées dimensionnées alimentées par des valeurs liées. |
| Routage | Mux, concaténation vectorielle, Demux à nombre de groupes ou largeurs fixes, largeur déduite si la répartition des indices −1 est univoque, Selector à liste fixe en base zéro ou un. |
| Calcul | Dot Product réel à largeurs identiques, Width, somme, produit, minimum et maximum à une entrée, opérations élément par élément dont Gain, Bias, Abs, saturation, comparaisons et opérateurs logiques. Diffusion de paramètres ou signaux scalaires. |
| État | Décomposition de retards, intégrateurs compatibles et détecteurs de [la série précédente](blocs-065.md) par voie. La simulation conserve les limites de période du bloc scalaire. |

Les [règles de Demux](https://www.mathworks.com/help/simulink/slref/demux.html), du [produit scalaire](https://www.mathworks.com/help/simulink/slref/dotproduct.html), de la [largeur](https://www.mathworks.com/help/simulink/slref/width.html) et de la [somme](https://www.mathworks.com/help/simulink/slref/sum.html) décrivent des contrats plus larges. Le moteur cible ici les vecteurs réels fixes, jusqu’à 32 voies internes, 256 blocs et 1 024 connexions après expansion. Les sorties du graphe de signaux restent limitées à 16 voies. Les bus nommés, les Goto et les filtres à coefficients vectoriels conservent leur chemin antérieur. Leur combinaison arbitraire avec les nouvelles opérations, les matrices, le point fixe, les signaux complexes, les largeurs variables et la résolution de cycles vectoriels restent à développer.

## Matrice des blocs et des preuves

L’[inventaire documentaire 0.65](blocs-065.md) recensait 4 952 entrées, dont 524 dans la rubrique Simulink et 303 dans Simscape. Les nombres ci-dessous ont une autre unité. Ils portent sur les identifiants du moteur et les occurrences des deux modèles de la 0.66. Une page de catalogue, un identifiant reconnu, une instance simulée et une sortie vérifiée sont quatre observations différentes.

### Signaux Simulink

Le relevé statique croise [le compilateur vectoriel](../core/src/simulation/vectors.rs), [les opérations scalaires](../core/src/simulation/blocks.rs) et [les sept détecteurs](../core/src/simulation/events.rs). Il compte 10 identifiants de traitement explicite, 10 à paramètres décomposables, 27 admis par la liste des opérations par voie et 7 détecteurs. Les chemins de bibliothèque et les variantes de casse ne sont pas comptés une seconde fois. Sum et Add désignent deux identifiants internes partageant une opération. Les 54 identifiants ne correspondent donc ni à 54 nouveaux blocs ni à 54 garanties de compatibilité.

| Famille | Identifiants prévus par le code | Types dans sim066.mdl | Instances simulées | Contrôle du scénario |
|---|---:|---:|---:|---|
| Step, Constant, Inport | 3 | 2 | 5 | Quatre fronts et un vecteur constant de pondération |
| Mux, Concatenate, Demux, Selector, Width | 5 | 2 | 3 | Mux et deux Demux, avec groupes de deux voies puis sorties individuelles |
| Scope, Outport, ToWorkspace, Terminator | 4 | 1 | 10 | Dix Outport, un par signal comparé |
| Retards, maintien, intégrateurs, dérivée discrète | 6 | 1 | 1 | UnitDelay avant la projection, décalage d’un échantillon |
| Détection de changement, croissance, décroissance ou franchissement de zéro | 7 | 1 | 1 | [Detect Change](https://www.mathworks.com/help/simulink/slref/detectchange.html) sur les quatre voies |
| Arithmétique, réductions et fonctions mathématiques | 15 | 6 | 8 | Gain, [Bias](https://www.mathworks.com/help/simulink/slref/bias.html), DotProduct, trois Sum, Product et [MinMax](https://www.mathworks.com/help/simulink/slref/minmax.html) |
| Logique, comparaison, commutation et intervalles | 7 | 0 | 0 | Aucun cas vectoriel du modèle |
| Saturation, zones mortes, quantification, relais et remise à zéro | 7 | 0 | 0 | Aucun cas vectoriel du modèle |
| **Total** | **54** | **13** | **28** | **27 liaisons, 10 sorties sur 33 instants** |

Les [tests Rust dédiés](../core/tests/simulation066.rs) exercent aussi Width, Selector et Scope dans un graphe construit en mémoire. Ce sont trois identifiants supplémentaires dans les cas positifs locaux. Les mêmes tests refusent les indices hors limites, les largeurs incohérentes et un gain en mode matriciel. La comparaison NumPy porte sur les dix sorties du graphe complet et le temps, soit 330 valeurs de sortie et 33 horodatages. Elle ne mesure pas isolément chaque bloc.

### Composants Simscape

Le [second MDL](../examples/thermal_sim066.mdl) contient 148 blocs et 186 liaisons, dont 149 physiques. Les noms ci-dessous proviennent des champs SourceType, avec BlockType pour les sources et sorties Simulink. Le calcul a parcouru les deux composantes connexes puis recomposé les sorties. Les comptes décrivent uniquement cette topologie.

| Famille dans thermal_sim066.mdl | Types distincts | Instances simulées | Vérification locale |
|---|---:|---:|---|
| [Thermal Resistor](https://www.mathworks.com/help/simscape/ref/thermalresistor.html) et [Thermal Mass](https://www.mathworks.com/help/simscape/ref/thermalmass.html) | 2 | 10 | Sept chauffages avec stockage et trois masses séparées, dix états |
| [Thermal Resistance](https://www.mathworks.com/help/simscape/ref/thermalresistance.html) | 1 | 23 | Dix-huit contacts historiques et cinq nouveaux, deux températures algébriques |
| [Controlled Voltage Source](https://www.mathworks.com/help/simscape/ref/controlledvoltagesource.html), Temperature Source | 2 | 5 | Trois sources commandées et deux températures ambiantes imposées |
| Electrical Reference, Thermal Reference, [Solver Configuration](https://www.mathworks.com/help/simscape/ref/solverconfiguration.html) | 3 | 6 | Deux configurations, deux références par domaine. Paramètres de solveur MathWorks non reproduits intégralement |
| [Temperature Sensor](https://www.mathworks.com/help/simscape/ref/temperaturesensor.html), Voltage Sensor, Current Sensor, [Heat Flow Rate Sensor](https://www.mathworks.com/help/simscape/ref/heatflowratesensor.html) | 4 | 32 | Respectivement 14, 7, 6 et 5 mesures instrumentées |
| [Simulink-PS](https://www.mathworks.com/help/simscape/ref/simulinkpsconverter.html) et [PS-Simulink](https://www.mathworks.com/help/simscape/ref/pssimulinkconverter.html) | 2 | 36 | Trois entrées et 33 conversions de sortie, dont deux absolues et une différence aux jonctions |
| **Sous-total physique** | **14** | **112** | **Deux réseaux, 34 sorties dont des dérivations partagées** |
| Step et Outport Simulink | 2 | 36 | Deux sources et 34 points de sortie |
| **Total du modèle** | **16** | **148** | **34 034 valeurs de sortie et 1 001 horodatages** |

Les deux modèles réunissent **176 instances et 27 types distincts**, avec Step et Outport communs. Par rapport à joule065.mdl, le modèle thermique ajoute 14 instances et trois sorties, sans introduire de nouveau type physique. L’extension porte sur les connexions admissibles et les lois de conversion. Les deux jonctions proviennent des liaisons et ne sont pas comptées comme des blocs.

### Portée des références

| Modèle | Exécution locale | Référence indépendante locale | Référence MathWorks à distinguer |
|---|---|---|---|
| sim066.mdl | 13 types présents dans le modèle exécuté | NumPy, 363 valeurs exactes | SLX généré et VECTORS066 dans sim066.mat. 363 valeurs exactes, dont les 33 instants, face à Simulink R2025b |
| thermal_sim066.mdl | 14 types physiques et deux types Simulink | SciPy, 35 035 valeurs et 11 000 grandeurs dérivées | SLX généré et THERMAL066 dans thermal_sim066.mat. 35 035 valeurs et 11 000 grandeurs dérivées comparées à Simscape R2025b |

Les comptes MathWorks de la 0.65 ne sont pas reportés sur les nouvelles topologies. Le [workflow 52516826499](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826499) a contrôlé la révision 00662fe en CLI, en WASM et via les chemins natif et automatique. Les VSIX extraits sous Windows ont rejoué les deux SLX en WASM, natif et automatique. Sur le réseau thermique, le résidu énergétique maximal vaut 3,998155 × 10⁻⁸ J et l’écart maximal d’énergie vaut 4,073406 × 10⁻⁸ J. L’[inventaire croisé](blocs-066.md) donne les occurrences de chaque type dans les 25 modèles. Une correspondance des sorties n’établit pas la compatibilité des autres paramétrages, bibliothèques ou solveurs.

## Températures algébriques

Le [graphe thermique](../core/src/electrical/joule/graph.rs) distingue masses à capacité finie, milieu à température imposée et jonctions sans capacité. Sur chaque jonction, la somme des puissances entrantes s’annule. Pour les branches linéaires, le moteur assemble la matrice des conductances et calcule une fois les coefficients de température par factorisation de Cholesky. Il conserve les branches mesurables, leur signe et leur contribution au bilan énergétique. L’intégrateur reconstruit les températures des jonctions à chaque évaluation, y compris aux sous-pas. La matrice implicite des chemins linéaires tient compte de cette élimination.

Dans la démonstration, avec A, B et P en kelvins pour les deux chauffages et la plaque, les températures des jonctions sont `(7*A + 2*B + 4*P)/13` et `(2*A + 8*B + 3*P)/13`. Ces formules servent à la [référence indépendante SciPy](../test/parity/sim066.py). Le moteur traite la topologie sans connaître ces coefficients particuliers.

Jusqu’à 16 jonctions sans masse par réseau sont admises dans les limites des 24 chemins thermiques de la 0.65. Les chemins touchant une jonction doivent avoir une conductance constante strictement positive. Les extrémités ouvertes, les domaines confondus, les îlots non reliés au chauffage et les systèmes algébriques singuliers sont rejetés. Les échanges radiatifs ou tabulés restent possibles entre masses ou avec le milieu, à distance des jonctions. Une résolution générale des équations différentielles et algébriques non linéaires reste hors périmètre.

Les conversions suivent les distinctions MathWorks entre [température absolue et différence](https://www.mathworks.com/help/simscape/ug/thermal-unit-conversions.html) et les paramètres du [convertisseur PS-Simulink](https://www.mathworks.com/help/simscape/ref/pssimulinkconverter.html). Les sondes électrothermiques acceptent désormais aussi mK pour les températures et nW, uW, µW ou MW pour les puissances. Le MDL local teste la différence en mK sans décalage affine. Cette unité est une extension locale. Le premier essai sous Simscape R2025b a rejeté le nom mK dans le masque du convertisseur. Le SLX de comparaison utilise donc SpreadK en kelvins. Le comparateur vérifie le même écart physique avec une tolérance de 0,0002 K, soit 0,2 mK pour le MDL. Les conversions nW, uW, µW et MW ne sont pas couvertes par cet essai externe.

## Contrôles et niveau de preuve

Depuis la racine du dépôt, après avoir défini MFV_CLI vers le moteur compilé, exécuter les commandes suivantes.

~~~sh
cargo test --locked --manifest-path core/Cargo.toml --test simulation066 --test simulation065 --test simulation064 --test decisions
python test/parity/sim066.py --local
~~~

Le contrôle Windows avec les MDL et le CLI de développement a vérifié 363 valeurs exactes, temps compris, contre NumPy. Le réseau thermique a fourni 35 035 valeurs, temps compris, comparées au calcul SciPy avec DOP853 par intervalle de commutation. Sur 11 000 grandeurs énergétiques dérivées, le résidu maximal vaut 4,00 × 10⁻⁸ J et l’écart maximal à la référence vaut 4,08 × 10⁻⁸ J. Les mesures de la première partie du réseau recouvrent le pont historique. Ces quantités ne constituent pas toutes des sorties inédites.

Pour la référence MathWorks, [sim066.m](../test/parity/sim066.m) construit et exécute deux modèles avec les bibliothèques Simulink et Simscape. Le premier utilise un pas discret de 0,125 s. Le second reprend le modèle de la 0.65 et utilise ode14x au pas de 5 µs. Le comparateur réimporte chaque SLX enregistré et compare les données aux MAT. Le second contrôle retient une ligne sur dix de la référence et toutes les sorties. Les contrôles de forme, de finitude, d’équilibre nodal et d’énergie restent actifs.

~~~sh
matlab -batch "cd test/parity; sim066"
python test/parity/sim066.py
~~~

L’option --local utilise exclusivement les MDL, NumPy et SciPy. Seules les exécutions du comparateur sans cette option, avec les fichiers produits par MATLAB, établissent une comparaison externe pour les deux cas.
