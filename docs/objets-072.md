# Un capteur réparti sur cinq fichiers · 0.72

Ouvrir le dossier Projet-Objet fourni avec les six VSIX, ou récupérer [les sources](../examples/project072). Exécuter uniquement [main072.m](../examples/project072/main072.m). La fonction acquire072 n’est ni imbriquée dans le script ni copiée dans une classe.

~~~mermaid
classDiagram
  Recorder072 <|-- Sensor072
  Sensor072 *-- Calibration072
  acquire072 ..> Sensor072
  Recorder072 : Total
  Recorder072 : Count
  Recorder072 : record(x)
  Calibration072 : apply(x)
  Sensor072 : record(x)
~~~

## Ce que vérifie chaque valeur

| Résultat | Signification |
|---|---|
| 3, 8, 15 | La fonction externe appelle la méthode redéfinie. La classe dérivée étalonne 1, 2 et 3 puis appelle explicitement la méthode du parent. |
| 3, 15 | Le script lit le nombre d’acquisitions et la somme sur l’objet d’origine après écriture par son alias. Les deux variables partagent le même handle. |
| 31 | Le gain de la variable d’étalonnage vaut désormais 10. La copie privée du capteur a conservé le gain 2. |
| 24, 4 | Après écriture refusée et redémarrage, la mesure suivante augmente le total de 9 et le compteur de 1. L’opération avortée n’a pas modifié l’objet. |

## Niveaux de preuve

- Le [test Rust](../core/tests/classes072.rs) vérifie aussi qu’une classe parente manquante est signalée sans publication partielle des variables. Le test utilise une table de sources en mémoire.
- Le [test de résolution de projet](../extension/test/objects061.cjs) lit les cinq fichiers sur disque avec RustSession et le résolveur de l’extension. Il remplace l’API de fichiers de VS Code par un adaptateur local. Le worker est celui du paquet. Le contrôle vérifie les accès privé et protégé, une erreur après mutation, la reprise et la conservation des références.
- Le [contrôle R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273028) compare les six valeurs exportées par MATLAB aux modes WebAssembly, natif Linux et Auto. La vérification de reprise est propre à l’extension.
- Sur les six éditions livrées, cinq passages par édition vérifient les mêmes six valeurs, les restrictions d’accès et deux arrêts de worker. La seconde session contient A=-1 et 1 100 écritures successives avant redémarrage. Les 30 reçus sont dans objets-072.json et les journaux unitaires dans measurements.zip.
- Les [parcours de VS Code](interface-072.md) et les [essais sur projets externes](projets-072.md) ont des périmètres distincts.

## Conservation des zéros signés

La négation unaire transforme aussi le zéro imaginaire positif en zéro négatif. La sauvegarde MAT réelle n’enregistre pas ce signe. La comparaison de restauration refusait donc le compactage. Le [choix du format de secours](../core/src/checkpoint.rs) conserve désormais les mots IEEE du tableau. La validation après décodage reste obligatoire. La [sonde de longue durée](bandes-072.md) exerce aussi ce parcours.

La qualification ne couvre pas toutes les métaclasses, les dépendances circulaires entre fichiers, les classes de bibliothèques externes ni le rechargement à chaud d’objets dont le schéma évolue. Un instantané interne de reprise n’est pas un export universel des objets au format MAT.
