# Débogage 0.51.0 · surveiller une zone de matrice

Ouvrir [run050.m](../examples/debug050/run050.m) et démarrer le débogueur dans un espace de travail de confiance. Ajouter ligne 4 une condition `mod(k,2)==0 && A(end,end)==4`. Le premier arrêt intervient lorsque `k` vaut 2 et le second lorsqu’il vaut 4. La pile, les conditions avec compteur et les points de journalisation décrits dans [le parcours précédent](debug-050.md) restent disponibles.

| Expression dans Espion | Résultat au premier arrêt |
|---|---|
| `A(:,2)` | `[2; 4]` |
| `A(1:2,1:2)` | `[1 2; 3 4]` |
| `A(end-1)` | `2`, en parcourant les colonnes |
| `abs(A(end,1)-A(1,end))` | `1` |
| `numel(A) == size(A,1)*size(A,2)` | `1` |
| `length(A)` | `2` |

## Limites d’inspection

Les sélections rectangulaires utilisent deux axes et des bornes entières littérales positives. Chaque axe accepte `:`, un entier ou une plage croissante `a:b`. Cette prévisualisation se limite à 128 éléments sur une matrice dense double réelle ou complexe de 4 Mio maximum. Le transfert binaire porte sur la matrice entière. Les conditions et les champs des messages acceptent uniquement des résultats scalaires.

La grammaire des expressions scalaires reconnaît `end` par axe ou en indexation linéaire, `abs` sur un scalaire réel fini et `mod` sur deux entiers représentables exactement. Elle lit les dimensions des matrices double 2D via `size(A,1)`, `size(A,2)`, `length(A)` et `numel(A)` sans télécharger leurs éléments. Ces opérations sont locales au débogueur. Une variable homonyme conserve la priorité pour l’indexation. Aucun fichier de fonction utilisateur n’est exécuté dans un espion.

## Placement des arrêts

La requête DAP `breakpointLocations` donne les lignes exécutables connues sur la plage demandée, y compris les fonctions locales éligibles et les fichiers que le résolveur identifie. Cette consultation laisse les points existants et leurs compteurs intacts. Les commentaires, fins de blocs et sauts synthétiques ne sont pas des cibles. Les blocs atomiques conservent un arrêt en tête de bloc.

Pour aller à une ligne, utiliser **Exécuter jusqu’au curseur** si le client VS Code le propose ou placer un point temporaire sur la ligne et appuyer sur F5. Les instructions intermédiaires restent exécutées. Le débogueur ne permet pas de déplacer arbitrairement le pointeur d’instruction. Les [tests du protocole](../extension/test/debugger.cjs) couvrent les emplacements et les pauses dans un hôte simulé. Ils ne valident pas le menu graphique du client.
