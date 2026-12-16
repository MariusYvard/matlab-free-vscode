# Quantifier et arrondir un signal scalaire

Ouvrir [quantification.mdl](../examples/quantification.mdl) dans l’éditeur de blocs.
Régler la durée sur 3 s et le pas sur 0,125 s, puis lancer **Simuler**.
L’oscilloscope superpose la rampe de −1,5 à 1,5, sa quantification par pas de 0,25 et sa partie entière par troncature.
À 0,875 s, les trois valeurs sont respectivement −0,625, −0,75 et 0.
À 2,125 s, elles valent 0,625, 0,75 et 0.
Avec les deux curseurs, la seconde trace donne donc une variation de 1,5 en 1,25 s.

## Deux opérations dans le moteur Rust

| Bloc de la palette Calcul | Paramètres et comportement |
|---|---|
| Quantificateur | `Quantizer` calcule `q × round(u / q)`. Le pas `QuantizationInterval` est strictement positif et vaut 0,5 par défaut. |
| Arrondi | `Rounding` applique `Operator`. Choisir `floor` pour l’entier inférieur ou égal (par défaut), `ceil` pour l’entier supérieur ou égal, `fix` pour tronquer vers zéro ou `round` pour l’entier le plus proche. |

Les égalités exactes à mi-distance sont arrondies en s’éloignant de zéro.
Les calculs emploient des réels double précision et les seuils décimaux sont soumis à la représentation binaire.
Un bloc traite une valeur réelle à la fois, au pas hérité ou continu. Le pas de quantification porte sur l’amplitude.
Pour échantillonner dans le temps, ajouter un bloc **Maintien**.

Les paramètres ont été vérifiés dans la documentation publique de [Quantizer](https://www.mathworks.com/help/simulink/slref/quantizer.html) et [Rounding Function](https://www.mathworks.com/help/simulink/slref/roundingfunction.html).
Les références aux chemins de bibliothèque documentés sont reconnues pour ces deux opérations.
Les valeurs complexes, les pas vectoriels et les réglages de linéarisation restent hors couverture.

## Quatre opérations déjà simulées deviennent éditables

| Bloc | Réglage |
|---|---|
| Relais à hystérésis | Deux seuils et deux valeurs de sortie. Le seuil de descente doit être inférieur ou égal au seuil de montée. |
| Jeu mécanique | Largeur du jeu non négative et sortie initiale. |
| Limiteur de pente | Pente maximale positive ou nulle et pente minimale négative ou nulle. La première sortie reprend l’entrée. |
| Retard de transport | Retard nul ou au moins égal au pas, avec interpolation linéaire de l’historique disponible et sortie initiale avant le premier échantillon. |

Ces opérations conservent les restrictions du simulateur local. Les transitions du relais et les effets du jeu dépendent du pas de simulation.
Les modèles étrangers restent en lecture seule. La copie éditable accepte les paramètres pris en charge sous forme numérique.
L’aller-retour SLX est expérimental et contrôlé dans MATLAB Free. L’ouverture du fichier exporté dans Simulink et la parité de ces six blocs avec un solveur externe restent à vérifier.

## Contrôles reproductibles

- Dans `core/`, `cargo test --locked --test quantization` vérifie les quatre modes d’arrondi, les demi-entiers négatifs et positifs, les intervalles fournis par variable et le modèle d’exemple avant et après conversion SLX.
- Dans `extension/`, après compilation, `node --test --test-name-pattern=quantization test/core.test.cjs` vérifie la copie modifiable et la simulation des six blocs. Le test Playwright `test/studio.cjs` couvre leur recherche et leur insertion.
