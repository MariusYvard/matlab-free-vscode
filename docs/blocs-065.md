# Blocs Simulink et Simscape en 0.65

[Inventaire CSV des 4 952 entrées](blocs-065.csv) · [Modèle de détection](../examples/events065.mdl) · [Réseaux physiques](simulation-065.md) · [Qualification](performances-065.md)

## Lire l’inventaire

Le CSV contient les entrées de bloc du [relevé documentaire du 23 décembre 2026](couverture-065.md), y compris les modules matériels et les produits spécialisés. Il reprend les intitulés, les URL de documentation et les marqueurs des index [Simulink](https://www.mathworks.com/help/releases/R2026b/simulink/referencelist_block_alpha.xml) et [Simscape](https://www.mathworks.com/help/releases/R2026b/simscape/referencelist_block_alpha.xml). Le 28 décembre, la revue a rapproché une sélection de pages des branches du moteur Rust. Les pages des nouveaux opérateurs ont fait l’objet d’une lecture ciblée. Le relevé n’implique aucune installation des bibliothèques MathWorks.

| Rubriques | Entrées | Cas locaux de cette extension de périmètre | Autres chemins de code repérés | Non évaluées |
|---|---:|---:|---:|---:|
| Simulink | 524 | 13 | 77 | 434 |
| Simscape | 303 | 4 | 42 | 257 |
| 75 autres rubriques | 4 125 | 0 | 0 | 4 125 |
| Ensemble | 4 952 | 17 | 119 | 4 816 |

On compte 4 095 intitulés distincts. Simulink en a 482 et Simscape 303, dont deux communs. Une même dénomination peut désigner des blocs sans rapport. Par exemple, « Display » renvoie à plusieurs fiches de la seule rubrique Simulink. Le rapprochement utilise la rubrique et la page de référence. Plusieurs pages peuvent partager une même branche Rust, notamment les tables de correspondance.

- Filtrer sur **cas-local** pour les 17 opérateurs couverts par [les nouveaux tests](../core/tests/events065.rs). Les résultats de comparaison externe éventuels sont à lire dans le [bilan des campagnes](performances-065.md). Ce statut seul ne certifie aucune exécution MathWorks.
- Filtrer sur **code-partiel** pour retrouver un module, une ligne et un identifiant du moteur avec les limites constatées. Cette catégorie ne classe pas la qualité des tests historiques. « Uniform Random Number » illustre le risque de faux positif. Le moteur accepte uniquement le cas dégénéré où les deux bornes coïncident et refuse le bruit aléatoire.
- **non-evalue** indique que la revue n’a pas attribué de chemin de code à cette page. Des fonctionnalités partielles peuvent exister. Aucune conclusion de prise en charge ou d’absence ne découle de ce statut.

Les colonnes « source » et « test_local » sont relatives à la racine du dépôt. Les lignes ont été relevées à la [révision 20e59d5](https://github.com/MariusYvard/matlab-free-vscode/commit/20e59d5). Les URL pointent vers l’aide en ligne, dont le contenu peut évoluer. La somme des chemins repérés ne mesure ni les blocs utilisables sur un projet donné, ni le nombre de variantes d’un bloc vérifiées contre Simulink.

## Observer les franchissements de zéro

Le [workflow Simulink R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52328662630) a exécuté un modèle créé par [events065.m](../test/parity/events065.m). Le [comparateur](../test/parity/events065.py) simule directement le SLX exporté. Il retrouve sans écart les 13 sorties à 65 instants et les 65 temps, soit 910 valeurs, en CLI Rust, WASM, natif Linux et sélection automatique. Les trois modes des paquets extraits sous Windows reproduisent ces valeurs. Le CSV conserve les catégories de revue locale. La preuve croisée porte sur les entrées du modèle suivant et ces paramètres seulement.

Ouvrir [events065.mdl](../examples/events065.mdl), régler la durée à 8 s et le pas à 0,125 s. Le signal est une somme de 16 échelons. Au temps 1 s, il atteint zéro depuis une valeur négative. Y5 indique le passage à une valeur non négative. Y4 attend que l’entrée devienne strictement positive à 1,5 s. Y3 peut être actif au temps zéro, car la valeur initiale de comparaison de ce canal est 0 alors que la première entrée vaut −2.

| Sorties | Fonction et périmètre |
|---|---|
| Y1, Y2 et Y3 | [Detect Change](https://www.mathworks.com/help/simulink/slref/detectchange.html), [Detect Increase](https://www.mathworks.com/help/simulink/slref/detectincrease.html) et [Detect Decrease](https://www.mathworks.com/help/simulink/slref/detectdecrease.html) comparent la valeur au dernier échantillon accepté. |
| Y4 et Y5 | [Detect Rise Positive](https://www.mathworks.com/help/simulink/slref/detectrisepositive.html) et [Detect Rise Nonnegative](https://www.mathworks.com/help/simulink/slref/detectrisenonnegative.html) distinguent les deux conventions pour zéro. |
| Y6 et Y7 | [Detect Fall Negative](https://www.mathworks.com/help/simulink/slref/detectfallnegative.html) et [Detect Fall Nonpositive](https://www.mathworks.com/help/simulink/slref/detectfallnonpositive.html) mémorisent la condition logique précédente. |
| Y8, Y9 et Y10 | [Compare To Zero](https://www.mathworks.com/help/simulink/slref/comparetozero.html) emploie la comparaison choisie. [Interval Test](https://www.mathworks.com/help/simulink/slref/intervaltest.html) et [Interval Test Dynamic](https://www.mathworks.com/help/simulink/slref/intervaltestdynamic.html) gèrent séparément chaque extrémité. Dans Y10, la borne haute passe de 2 à 1 à 4 s. |
| Y11 | [Wrap To Zero](https://www.mathworks.com/help/simulink/slref/wraptozero.html) conserve l’entrée égale au seuil et annule une valeur supérieure. L’aide décrit différemment l’égalité dans son paragraphe sur le port. Le scénario contient les deux cas. |
| Y12 | [Coulomb and Viscous Friction](https://www.mathworks.com/help/simulink/slref/coulombandviscousfriction.html) accepte un gain et un décalage scalaires explicites. Le résultat vaut zéro à vitesse nulle. |
| Y13 | [Polynomial](https://www.mathworks.com/help/simulink/slref/polynomial.html) utilise la méthode de Horner, avec coefficients explicites du degré le plus élevé au terme constant, jusqu’au degré 64. |

Les [détecteurs](../core/src/simulation/events.rs) mettent leur mémoire à jour lors de la validation de l’échantillon. Ils conservent leur sortie entre deux instants de leur propre cadence. Un filtre, une dynamique échantillonnée, une horloge numérique, un échelon et un autre détecteur directement en amont peuvent fournir cette cadence. Les expressions combinatoires sans période explicite utilisent le pas de base. La propagation complète des cadences dans un sous-graphe arbitraire reste à développer. Sous commande conditionnelle, utiliser la cadence héritée ou le pas de base. Les sorties logiques valent 0 ou 1 dans les traces en double. Les données par trames, la génération de code et le calcul en virgule fixe restent hors périmètre.

## Conditionner une mesure physique

Le [moteur des chaînes de mesure](../core/src/electrical/joule/probes/signals.rs) suit les ports physiques en aval des capteurs électrothermiques. Il accepte jusqu’à seize opérations successives, avec des dérivations vers plusieurs convertisseurs. Le traitement ne modifie pas les équations du réseau. Les valeurs sont calculées en unités SI avant conversion finale. Un gain dimensionné, une unité incohérente, un résultat non fini, un cycle, un deuxième pilote ou une branche sans sortie provoquent un refus.

Le [cas de test sur le courant du pont](../core/tests/events065.rs) applique successivement [PS Gain](https://www.mathworks.com/help/simscape/ref/psgain.html) de −2, [PS Abs](https://www.mathworks.com/help/simscape/ref/psabs.html), [PS Bias](https://www.mathworks.com/help/simscape/ref/psbias.html) de −50 mA et [PS Saturation](https://www.mathworks.com/help/simscape/ref/pssaturation.html) de 0 à 1,4 A. Un convertisseur rend le résultat en mA, tandis qu’une autre sortie garde le courant signé brut. Les 1 001 instants sont vérifiés. Un premier essai à 0,6 A écrêtait toute la série. L’essai à 1,4 A vérifie à la fois la zone linéaire et l’écrêtage. Ce contrôle Rust ne prouve pas l’import des quatre masques depuis Simscape réel. Les chaînes de commande, les grandeurs vectorielles et les gains qui changent de dimension physique restent à traiter.

## Reproduire les contrôles

Depuis la racine, avec MFV_CLI pointant vers le moteur compilé, les commandes suivantes exécutent les contrôles locaux.

~~~sh
cargo test --locked --manifest-path core/Cargo.toml --test events065 --test simulation064 --test simulation065
python test/parity/events065.py --local
~~~

Les 15 tests Rust ciblés passent sous Windows GNU x64. Le [comparateur NumPy](../test/parity/events065.py) vérifie exactement 910 valeurs sur 65 instants, soit le temps et treize sorties. Pour produire une référence Simulink indépendante et réimporter le SLX correspondant, exécuter les deux commandes suivantes dans un environnement de recette disposant de MATLAB et de Simulink.

~~~sh
matlab -batch "cd test/parity; events065"
python test/parity/events065.py --refs test/parity
~~~

Le [script MATLAB](../test/parity/events065.m) construit ses propres blocs à partir des bibliothèques Simulink et conserve les sorties typées jusqu’à la journalisation. La réussite du MDL local ne préjuge pas du chargement des masques du SLX. Le [bilan](performances-065.md) distingue les exécutions réelles selon la révision.
