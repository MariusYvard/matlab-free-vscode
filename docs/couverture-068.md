# Couverture scientifique · 0.68.0

[Résultats MATLAB et Simulink](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52748711862) · [Données du catalogue compressées](benchmark-signatures-068.json.gz) · [Nouvelles signatures](signatures-068.md)

## Corpus constant

Le catalogue exécutable de 13 827 expressions conserve le même dénominateur. Les 37 214 entrées et les 18 427 noms du recensement documentaire historique décrivent des pages et des produits. Aucun pourcentage de parité de l’écosystème ne peut être déduit de ces nombres.

| Résultat sur le corpus fixe | 0.67 | 0.68 |
|---|---:|---:|
| Noms répondant à au moins une sonde simple | 389 | 390 |
| Expressions exécutées | 7 683 | 7 683 |
| Accords avec MATLAB | 7 399 | 7 399 |
| Noms présentant au moins un accord | 240 | 240 |
| Formes distinguées par la clé du banc en accord | 7 329 | 7 329 |
| Dimensions divergentes | 82 | 82 |
| Types divergents | 27 | 27 |
| Acceptations supplémentaires | 175 | 175 |
| Non prises en charge pour une entrée acceptée par MATLAB | 3 608 | 3 608 |
| Refus des deux côtés | 2 536 | 2 536 |

Les accords sont évalués sur les valeurs, dimensions et types contrôlés par ce banc. Un double refus ne valide ni le message ni la classe d’erreur. Le projet de calibration et les exemples de filtre, de simulation et d’options relèvent de corpus distincts.

## Prochaines lacunes à traiter

1. Étendre l’inférence de largeur aux retours vectoriels sans état initial explicite et aux bus typés.
2. Ajouter un contrôle du conditionnement des boucles et une résolution résiduelle des réseaux comportant des sources commandées.
3. Étendre les options MATLAB aux entrées positionnelles facultatives et aux validateurs personnalisés.
4. Promouvoir les formes de filtres réellement testées en cas permanents du catalogue avec entrées vides et non finies.
5. Conserver des séries appariées à froid, à chaud et sous pression mémoire avec attribution séparée des appels lents.
6. Mesurer les gestes de caméra dans VS Code sur Linux et macOS et compléter la recette par une restitution avec lecteur d’écran.
