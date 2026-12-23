# Exécuter un SLX Simscape instrumenté et piloter un filtre discret en 0.61

## Résultats de l’import Simscape

Le [contrôle 0.60](simulation-060.md) comparait le réseau Simscape à une représentation MDL distincte. La nouvelle commande lit directement `mfv_joule060.slx`, l’archive enregistrée par [joule060.m](../test/parity/joule060.m) à 8 V. Les sondes du modèle fournissent la température, le courant et le flux de chaleur. La série 2 V du MAT correspond à une modification en mémoire après la sauvegarde du SLX. Le comparateur utilise donc `HOT060`.

La CLI Windows GNU en mode debug a exécuté le SLX issu de la [révision 0.60](performances-060.md) et vérifié les 4 004 valeurs face aux mesures Simscape conservées dans `joule060.mat`. Sur les 1 001 instants, les erreurs absolues maximales arrondies par excès sont les suivantes.

| Signal | Écart maximal | Tolérance absolue |
|---|---:|---:|
| Temps | 6,94 × 10⁻¹⁸ s | 10⁻¹² s |
| Température | 2,14 × 10⁻⁵ K | 10⁻⁴ K |
| Courant | 8,51 × 10⁻⁹ A | 10⁻⁶ A |
| Flux thermique | 2,14 × 10⁻⁵ W | 10⁻⁴ W |

Le [lecteur des sondes](../core/src/electrical/joule/probes.rs) identifie les ports physiques par les métadonnées Simscape lorsqu’elles sont présentes. Le chauffage peut ainsi porter la borne thermique à gauche et le capteur de température peut avoir sa sortie en deuxième position à droite. Les identifiants de blocs servent à reconstituer les connexions. Les libellés restent libres. Les voies de sortie suivent la numérotation des blocs Outport.

Les capteurs idéaux de courant et de flux se placent en série, respectivement avec la résistance électrique et avec une résistance thermique. Une borne de la résistance doit pouvoir être isolée sans ambiguïté. Inverser les bornes du capteur inverse le signe mesuré. Les convertisseurs PS-Simulink fournissent les unités, par exemple mA, kW et K. Les sondes de température peuvent mesurer une température absolue ou une différence entre deux nœuds. Les conversions affines en °C et °F demandent une référence thermique. Les voies vont à des blocs Outport ou Scope, avec une sortie par convertisseur et seize voies au maximum.

Le périmètre reste celui du solveur électrothermique de MATLAB Free, avec une seule source, un corps chauffé et un boîtier facultatif. Le moteur vérifie la connexion du bloc Solver Configuration et intègre avec TR-BDF2. Il ne reproduit pas les réglages internes du solveur Simscape. Les branchements de mesure ambigus, les convertisseurs de commande filtrés et les unités incompatibles sont refusés.

## Essayer deux masses et un échelon de tension

Ouvrir [joule061.mdl](../examples/joule061.mdl) et lancer la simulation sur 0,05 s avec un pas de 0,00005 s. La commande passe de 2 V à 8 V à 12,525 ms, à mi-chemin entre deux sorties. Le corps chauffé a une capacité de 0,01 J/K et le boîtier de 0,02 J/K. Ils commencent à 300 K. Le contact et la paroi extérieure valent chacun 1 K/W. L’air reste à 293,15 K. Le capteur de flux mesure la chaleur évacuée du boîtier vers l’air.

Le [modèle de référence](../test/parity/joule061.m) utilise les blocs de la bibliothèque Foundation, dont la [source commandée](https://www.mathworks.com/help/simscape/ref/controlledvoltagesource.html) et la [masse thermique](https://www.mathworks.com/help/simscape/ref/thermalmass.html). Il enregistre un nouveau SLX à quatre sorties. Le [comparateur](../test/parity/joule061.py) importe les deux SLX sans les réécrire et retient un point sur dix de la référence Simscape à 5 µs. Les 5 005 valeurs du deuxième modèle couvrent le temps et les quatre mesures, y compris les points qui encadrent la commutation.

Le seuil de 0,031 K sur le corps couvre un décalage d’un pas de référence au front, soit environ 60 W × 5 µs / 0,01 J/K. Les autres seuils absolus sont de 0,012 K pour le boîtier, 0,012 W pour le flux, 13 µA pour le courant et 10⁻¹² s pour le temps. En local, l’intégration SciPy DOP853 de chaque côté de la commutation a donné sur le MDL un écart maximal inférieur à 0,000022 K pour le corps et 0,000014 K pour le boîtier. Ce test local est distinct du contrôle Simscape en CI.

## Coefficients et remise à zéro du filtre

Dans [filter061.mdl](../examples/filter061.mdl), les ports du [Discrete Filter](https://www.mathworks.com/help/simulink/slref/discretefilter.html) reçoivent successivement le signal, le numérateur, le dénominateur et la commande de remise à zéro. Simuler 2 s avec un pas de 0,01 s. Au front montant à 0,42 s, le filtre rétablit les retards [1 −2] **avant** de calculer la sortie, qui vaut 1,5.

Le [moteur](../core/src/simulation/filter.rs) accepte les vecteurs de coefficients issus de blocs Constant et un numérateur scalaire variable échantillonné à la cadence du filtre. Le dénominateur sur port exige `a0EqualsOne` activé et remplace son premier coefficient par 1. Les vecteurs de longueur variable, le dénominateur variant pendant le calcul et les retards initiaux imposés par port ne sont pas pris en charge. La structure reste la forme directe II réelle en double, d’ordre 0 à 16.

Pour une commande logique 0 ou 1, `Rising`, `Falling` et `Either` détectent respectivement la montée, la descente ou les deux. `Level hold` réinitialise à chaque échantillon actif. `Level` inclut aussi le premier échantillon qui revient à zéro. Les événements entre deux acquisitions ne sont pas mémorisés.

Le [témoin Simulink](../test/parity/filter061.m) sauvegarde et rouvre `mfv_filter061.slx`. Le [comparateur](../test/parity/filter061.py) lit le même fichier et confronte les 402 valeurs de temps et de sortie à `filter061.mat` avec une tolérance absolue de 2 × 10⁻¹². Le scénario de référence couvre les deux vecteurs constants et le front montant. Les autres modes de remise à zéro et le gain scalaire variable sont contrôlés par les tests Rust. Le contrôle local du MDL face à `scipy.signal.lfilter` a mesuré un écart absolu maximal de 4,45 × 10⁻¹⁶, arrondi par excès.

## Mesures sur les fichiers MathWorks

Le [workflow de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51320476079) a créé les deux SLX instrumentés et leurs références avec MATLAB R2025b et Simscape. Les workers Windows 0.61, natif, automatique et portable, ont également exécuté les fichiers sauvegardés. Les maxima absolus ci-dessous sont arrondis par excès.

| Réseau | Température du corps | Courant | Flux thermique | Température du boîtier |
|---|---:|---:|---:|---:|
| 8 V, une masse | 2,134 × 10⁻⁵ K | 8,501 × 10⁻⁹ A | 2,134 × 10⁻⁵ W | Sans boîtier |
| 2 à 8 V, deux masses | 2,135 × 10⁻⁵ K | 8,513 × 10⁻⁹ A | 1,335 × 10⁻⁵ W | 1,335 × 10⁻⁵ K |

Le filtre importé depuis le SLX Simulink a produit un écart maximal de 4,441 × 10⁻¹⁶ sur 402 valeurs, temps compris. Les scénarios et les [résultats de bout en bout](performances-061.md) délimitent la portée de cette comparaison.

## Reproduire les contrôles

1. Dans MATLAB R2025b avec Simulink et Simscape, depuis `test/parity`, lancer `joule060; joule061; filter061`.
2. Depuis la racine du dépôt, définir `MFV_CLI` ou `MFV_VSIX` et `MFV_EXPECT` comme en [0.57](simulation-057.md). Exécuter `python test/parity/joule061.py` puis `python test/parity/filter061.py`. Les deux comparateurs acceptent `--refs DOSSIER` pour lire les paires SLX et MAT ailleurs. L’option `--previous` du premier programme ne rejoue que le SLX de la 0.60.
3. Sans MATLAB, l’option explicite `--scipy` de chaque script compare l’exemple MDL local à une référence SciPy. Elle ne s’active jamais automatiquement en cas de référence manquante.
4. Dans `core`, exécuter `cargo test --test simulation061 --test filter060 --test simulation060 --test simulation059 --test joule_coupling`. Les [tests 0.61](../core/tests/simulation061.rs) incluent les inversions de polarité, le changement d’ordre des blocs, les unités refusées et l’aller-retour du filtre au format SLX.
