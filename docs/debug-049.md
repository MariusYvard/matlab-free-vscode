# Déboguer un appel à plusieurs sorties en 0.49.0

Ouvrir [debug049.m](../examples/debug049.m) dans un dossier de confiance. Ajouter un point d’arrêt conditionnel sur la ligne 3 avec `k == 2`. Lancer **MATLAB: Déboguer le script avec MATLAB Free**.

| Action | Résultat attendu |
|---|---|
| F5 depuis l’entrée | La première itération affiche 11 puis 9. Arrêt avant le deuxième appel, ligne 3. |
| F11 | Entrée ligne 9 dans pair049 avec x égal à 10 et y égal à 2. |
| Maj + F11 | Retour ligne 4. Le script contient total égal à 12 et gap égal à 8. |
| F5 | La console affiche 12, 8, 13 et 7. |

## Conditions en lecture seule

La condition lit les variables du cadre actif avant l’instruction. Elle accepte les scalaires double réels finis, les nombres décimaux avec exposant facultatif, les parenthèses et les opérateurs `+`, `-`, `*`, `/`, `<`, `<=`, `>`, `>=`, `==`, `~=`, `~`, `&&`, `||`. Une valeur non nulle déclenche l’arrêt. Les deux derniers opérateurs court-circuitent leur second argument lorsque le premier suffit. Essayer `k >= 2 && base + k < 13`.

La [grammaire dédiée](../extension/src/DebugCondition.ts) limite chaque condition à 256 caractères et 64 jetons. Elle écarte les affectations, appels de fonctions, indexations, chaînes et instructions. Le débogueur refuse les conditions invalides, les compteurs de passages et les points de journalisation. Une variable absente, une matrice ou un résultat non fini désactive l’arrêt pour ce passage. La console signale le problème une fois et la condition est réévaluée au passage suivant.

## Sorties de fonction

Le [périmètre du pas à pas](debug-048.md) s’étend aux signatures à une ou plusieurs sorties nommées, jusqu’à 16. L’appel peut demander les premières sorties ou en ignorer avec `~`. Les cibles doivent être des noms distincts. Chaque sortie demandée doit être affectée. Les valeurs transférées doivent être des matrices double 2D denses non vides, réelles ou complexes.

Pour plusieurs valeurs à conserver, le débogueur prépare les transferts binaires puis applique toutes les affectations dans une seule transaction Rust. Les variables de transit consomment temporairement de la place dans l’espace de travail. Un échec de transfert termine le pas à pas sans rejouer la fonction. Les sorties de taille variable avec varargout, les champs ou cibles indexées et les signatures complexes restent hors de ce périmètre.

Les [tests du protocole](../extension/test/debugger.cjs) se lancent avec `node --test test/debugger.cjs` depuis extension après compilation. Ils vérifient entre autres un appel à un fichier voisin, une sortie ignorée, une matrice complexe et la préservation des variables appelantes si la seconde sortie manque.
