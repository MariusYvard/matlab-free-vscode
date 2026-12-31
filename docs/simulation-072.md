# Simulation 0.72 · Horloges, rétroaction et températures communes

## Observer un événement sur l’horloge de la source

Ouvrir [sim072.mdl](../examples/sim072.mdl) avec une durée de 4 s et un pas de 0,125 s. La première voie reçoit un échelon à 1 s, échantillonné toutes les 0,5 s. Après multiplication par deux et retard d’un échantillon, la sortie passe de 0 à 6 à 1,5 s. Le détecteur vaut 1 sur les quatre points de 1,5 à 1,875 s, puis 0 à 2 s.

Le [calcul des périodes](../core/src/simulation/clocks.rs) propage les cadences explicites vers l’aval, y compris à travers les gains, sommes, formules scalaires, saturations, zones mortes et retards. Les paramètres temporels des opérateurs discrets concernés sont recalculés à la période héritée avant de fixer le graphe d’évaluation. Les cadences sont des multiples entiers du pas de base à décalage nul. Pour plusieurs sources, le moteur choisit le PGCD des périodes sur cette grille. Une constante sans période explicite ne contraint pas le calcul. Un chemin continu ou une cadence indéterminée utilise le pas de base. Le PGCD est une règle de ce moteur, sans garantie de reproduire chaque stratégie d’inférence de Simulink.

Un `Delay` entier de 0 à 1 024 échantillons peut également fonctionner sur une période supérieure au pas de sortie. L’état et la sortie mémorisée changent uniquement aux instants validés. Les règles propres aux sous-systèmes conditionnels de la [0.71](simulation-071.md) restent en vigueur. L’inférence arrière depuis les sorties, les décalages de phase et l’ordonnancement multitâche restent hors périmètre.

## Résoudre une zone morte en rétroaction

Dans le même exemple, les deux autres signaux vérifient les relations suivantes à chaque instant de calcul.

```text
u = 2 t − 4
e = u − 2 y
y = e − clamp(e, −1, 1)
```

L’élimination donne directement `y = (u − clamp(u, −1, 1)) / 3`. L’exemple traverse les deux limites. Le [solveur des boucles](../core/src/simulation/affine.rs) introduit une saturation auxiliaire par zone morte. Il réduit les équations affines puis vérifie les régions admissibles de la solution bornée. Lorsque la zone morte est inactive, sa sortie est exactement nulle pour éviter un faux événement dû aux arrondis.

Chaque composante accepte au plus 32 inconnues et quatre limiteurs, saturations et zones mortes confondues. Le moteur rejette les réductions singulières ou mal conditionnées et les boucles dont il ne peut pas certifier l’unicité avec son critère de monotonie. Les non-linéarités arbitraires et les boucles algébriques dans un graphe conditionnel ne sont pas couvertes.

## Relier plusieurs chauffages à une même plaque

Ouvrir [joule072.mdl](../examples/joule072.mdl) avec une durée de 0,05 s et un pas de 0,00005 s. Deux résistances thermosensibles de 1 et 2 Ω en série dissipent leur puissance sur la même plaque. Leurs capacités de 0,01 J/K chacune et celle de la plaque, 0,02 J/K, conduisent à un seul état de 0,04 J/K. Le réseau évacue sa chaleur vers un milieu à 293,15 K par une résistance thermique de 1 K/W. À 8 V, la plaque chauffe. À 2 V, elle refroidit.

Le [réseau électrothermique](../core/src/electrical/joule.rs) impose l’égalité des températures sur chaque liaison thermique idéale. L’addition des bilans de stockage élimine les flux de contrainte internes. Chaque branche [électrique](../core/src/electrical/joule/circuit.rs) conserve son courant, sa loi de résistance et sa puissance. Les contributions de puissance alimentent le bilan du nœud thermique commun. Les tensions et les courants sont recalculés aux étapes implicites du solveur. Des températures initiales imposées différentes de plus de 10⁻¹⁰ K sur une même borne provoquent un refus.

Cette réduction des équations différentielles et algébriques vise les réseaux résistifs électrothermiques pris en charge. La limite est de huit chauffages et huit températures dynamiques, avec les restrictions de topologie et de composants décrites pour les versions [0.70](simulation-070.md) et [0.71](simulation-071.md). Le solveur ne détermine pas individuellement les flux internes aux liaisons idéales et ne traite pas les DAE générales ou les priorités d’initialisation incompatibles.

## Reproduire les contrôles

Depuis la racine du dépôt, définir `MFV_CLI` sur le binaire du moteur. Python nécessite NumPy et SciPy.

```sh
cargo test --manifest-path core/Cargo.toml --test sim072
python test/parity/sim072.py --local
python test/parity/joule072.py --scipy
```

Les contrôles locaux comparent le modèle logique à la solution analytique et les deux tensions à une réduction scalaire intégrée par DOP853. Le bilan énergétique utilise une quadrature trapézoïdale de la puissance nette. Les résultats ci-dessous concernent le CLI Windows local.

| Cas | Valeurs, temps inclus | Borne observée sur l’écart absolu | Borne sur le résidu énergétique |
|---|---:|---:|---:|
| Horloges et zone morte | 165 | 3,34 × 10⁻¹⁶ | Sans objet |
| Plaque à 8 V | 4 004 | 3,38 × 10⁻⁷ K | 2,78 × 10⁻⁸ J |
| Plaque à 2 V | 4 004 | 1,29 × 10⁻⁷ K | 1,06 × 10⁻⁸ J |

Pour une référence MathWorks, exécuter [sim072](../test/parity/sim072.m) et [joule072](../test/parity/joule072.m) dans MATLAB avec Simulink et Simscape depuis `test/parity`. Les deux générateurs enregistrent trois SLX et deux MAT. Les comparateurs [logique](../test/parity/sim072.py) et [physique](../test/parity/joule072.py) acceptent `--refs chemin/vers/les/fichiers` à la place du mode local. Le premier vérifie les événements, les instants bruts des voies discrètes et la rétroaction. Le second contrôle la grille commune, les lois de branche et l’énergie sur chaque modèle. Pour un VSIX, définir `MFV_VSIX` à la place de `MFV_CLI`, avec `MFV_EXPECT` à `native` ou `auto` pour les chemins correspondants.

## Référence R2025b et preuves de la livraison

Le [contrôle R2025b du 31 décembre 2026](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273028) a produit trois SLX et les matrices de référence sur la [révision e171eed](https://github.com/MariusYvard/matlab-free-vscode/commit/e171eed7f35ae8adb402ba71689fa1a278fc2f36). Les quatre parcours du [workflow numérique](../.github/workflows/numerical.yml) et le worker WebAssembly du [paquet portable](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273087) reproduisent les résultats ci-dessous.

| Modèle de référence | Grille comparée | Écart maximal observé |
|---|---|---|
| mfv_sim072.slx | 33 instants et 4 signaux | 0 sur le retard et le détecteur, 3,331 × 10⁻¹⁶ sur la boucle |
| mfv_joule072.slx | 1 001 instants et 3 signaux à 8 V | 3,371 × 10⁻⁷ K sur la plaque, 4,490 × 10⁻¹¹ A sur le courant |
| mfv_joule072_cold.slx | 1 001 instants et 3 signaux à 2 V | 1,283 × 10⁻⁷ K sur la plaque, 4,278 × 10⁻¹² A sur le courant |

Les 8 173 valeurs comptent le temps une fois par modèle. Les quatre parcours et la variante MDL ne multiplient pas ce total. Pour la plaque, la comparaison retient un point sur dix de la grille Simscape de 5 µs. La quadrature du moteur donne un résidu maximal de 2,775 × 10⁻⁸ J à 8 V et 1,056 × 10⁻⁸ J à 2 V.

Dans le dossier **Verification** de la livraison hors ligne, ouvrir **modeles-072.html** pour parcourir les dix courbes et exporter les séries. Les fichiers de contrôle sont regroupés ainsi.

- **exemples-072.zip** contient les trois SLX, les MAT, les exemples, les générateurs et les comparateurs. Les données affichées figurent dans **modeles-072.json**. Le fichier **modeles-072-verification.json** consigne les empreintes, les identifiants CI et les écarts. Le sous-dossier **laboratoire/** contient le script de contrôle, le reçu **checks.json** et les captures à 390 et 1 440 pixels. Chromium hors connexion a relu 20 exports, soit 6 138 lignes par largeur.
- **projects-072.zip** documente séparément les projets MATLAB publics. **README.md** décrit l’isolation et les limites, **engines.json** identifie les deux versions, **evidence-071.json** et **evidence-072.json** détaillent les observations et **checks.json** recense les huit contrôles de l’interface. Les sources tierces ne sont pas redistribuées. Le rapport **projets-072.html** distingue les 63 scripts avec sortie sur 419 des 44 appels numériquement conformes sur 52. Ces essais couvrent 139 dépôts distincts et ne qualifient aucun projet entier. Les statuts sont identiques dans les deux versions.
- **scientific-references.zip** conserve les fichiers de référence de la campagne numérique. Le périmètre des simulations vérifiées se limite aux paramètres, composants et grilles indiqués ci-dessus.
