# Débogage de projets dans VS Code · 0.50.0

Ouvrir le dossier [debug050](../examples/debug050) dans un espace de travail de confiance, puis [run050.m](../examples/debug050/run050.m). Utiliser **MATLAB: Déboguer le script avec MATLAB Free**.

| Action dans VS Code | Effet attendu |
|---|---|
| Ajouter ligne 4 un point de journalisation `k={k}, A={A(k)}` | La console indique les couples (1,1), (2,3), (3,2) et (4,4) sans interrompre le calcul. |
| Ajouter ligne 5 un compteur `3`, puis continuer avec F5 | Arrêt avant le troisième appel privé. `score` vaut 4. |
| Déplier A dans Variables et surveiller `A(k) + A(2,1)` | La valeur surveillée est 5. Les quatre éléments sont accessibles dans l’ordre des colonnes. |
| Appuyer sur F11 puis Maj+F11 | Entrée ligne 2 de private/offset050.m, retour ligne 6 de run050.m avec `result` égal à 5. |
| Placer un point conditionnel `A(k) == 4` ligne 2 de +scale050/apply.m et continuer | La pile affiche scale050.apply puis le script appelant. La sortie complète après reprise est 3, 7, 5, 9. |

## Contrats et limites

- Les [règles de transfert 0.49](debug-049.md) restent applicables aux appels directs. Le moteur demande le nom et le résolveur fournit le fichier. Un homonyme public masqué par un fichier privé ne reçoit pas les arrêts du fichier privé. Le débogueur refuse les chemins sans source résolue depuis le script au moment de la pose. Les imports implicites, les fonctions imbriquées à fermeture lexicale, les méthodes de classes et les appels dans des expressions ne bénéficient pas du nouveau pas à pas. Les fichiers externes doivent définir une seule fonction avec `end`. La pile reste limitée à huit cadres.
- Le compteur accepte `3` ou `==3` pour le troisième passage, `>=3` à partir du troisième et `%3` pour chaque multiple de trois. Il est évalué avant la condition et repart à zéro lors du remplacement des points du fichier. Le message accepte jusqu’à huit expressions entre accolades, sur une ligne de 512 caractères au maximum.
- Les surveillances, les conditions et les messages utilisent la même grammaire bornée. L’indexation linéaire et à deux indices entiers positifs est en base 1. Seules les variables du cadre choisi sont lues. Aucun appel de fonction, affectation, plage ou mot-clé `end` ne s’exécute. Le calcul porte sur les doubles réels finis. La limite cumulée de lecture des matrices est de 4 Mio par évaluation.
- Les matrices denses 2D double réelles et complexes jusqu’à 4 Mio sont dépliables. Chaque demande relit la matrice en binaire et fournit au plus 1 024 éléments au client. Les structures, cellules et tableaux multidimensionnels restent présentés par métadonnées. L’inspection ne modifie aucune variable.
- Une exception arrêtée fournit au client DAP son message et la pile avec le fichier et la ligne de chaque instruction. Pour un bloc exécuté en une fois, la ligne reste celle du début du bloc.

Les [tests DAP](../extension/test/debugger.cjs) se lancent avec `node --test test/debugger.cjs` depuis extension après compilation. Ils emploient un hôte VS Code simulé et le moteur livré. Le parcours ci-dessus a aussi été exécuté le 21 décembre 2026 dans VS Code 1.151.1 sur le VSIX Windows de c4d6531, dans un profil vierge. Une extension de recette a placé les trois points au démarrage puis envoyé les commandes de débogage via l’API de VS Code. Elle a vérifié le compteur, la surveillance à 5, les quatre éléments de A, la profondeur de pile, l’entrée et la sortie de la fonction privée, la condition du package et les quatre messages. La console a donné 3, 7, 5, 9. Ce contrôle valide le protocole de débogage dans l’hôte, sans simuler les touches physiques.
