# Appels qualifiés et fonctions privées en 0.49.0

## Vérifier la résolution

Ouvrir [project049](../examples/project049) comme dossier local de confiance. Exécuter [main049.m](../examples/project049/main049.m) avec le moteur intégré depuis l’éditeur VS Code. Ce scénario ne demande aucun réglage supplémentaire.

| Appel | Fichier attendu | Résultat |
|---|---|---|
| `gain049(6)` dans le script | [private/gain049.m](../examples/project049/private/gain049.m) | 12 |
| `lab049.signal049.apply049(6)` | [+lab049/+signal049/apply049.m](../examples/project049/+lab049/+signal049/apply049.m) | 30 et 6 |
| `gain049(x)` dans la fonction du package | [+lab049/+signal049/private/gain049.m](../examples/project049/+lab049/+signal049/private/gain049.m) | 30 |

Le script additionne les deux valeurs calculées et affiche 42. Tester **F12** sur le dernier nom de l’appel qualifié, puis sur `gain049` dans les deux fichiers. Les destinations des deux appels privés sont distinctes. La complétion après le point et l’aide à la signature utilisent les dossiers de package.

## Périmètre

Le moteur reconnaît les appels directs avec parenthèses et une ou plusieurs sorties. Chaque segment comporte au plus 63 caractères ASCII et commence par une lettre. Une variable déjà présente dans le moteur reste prioritaire sur un nom de package. Les fichiers de fonctions qualifiées et privées doivent déclarer une seule fonction portant le nom du fichier. Les dossiers de package sont cherchés depuis le script et les [dossiers supplémentaires configurés](projet-047.md). Un appel privé cherche le dossier `private` voisin du fichier appelant. Les recherches ajoutées s’effectuent dans les projets locaux approuvés et ignorent les liens symboliques rencontrés lors de la descente. Limites de quatre niveaux de package, seize sources externes par exécution et un Mio par fichier.

La résolution est effectuée à la demande du moteur. Une fonction interne, une définition locale ou une fonction publique homonyme déjà chargée peut empêcher la recherche d’un fichier privé. Éviter ces collisions. La navigation analyse le texte et peut confondre un objet et un package. L’import par `import`, les classes dans les packages, les poignées de fonction qualifiées, les appels dynamiques, les appels sans sortie et la résolution récursive de tous les chemins MATLAB ne sont pas couverts. Le débogage dans les packages et la commande autonome en ligne de commande ne bénéficient pas de ce parcours complet. F2 reste exclu sur les fonctions de package et les fonctions privées. La recherche de références ne suit pas les appels qualifiés.

## Contrôles

Depuis le dossier `core`, exécuter `cargo test --test project049`. Les [tests Rust](../core/tests/project049.rs) isolent les noms de packages, les variables et les fonctions privées. Après compilation de l’extension, lancer `node --test test/navigation.cjs` dans `extension`. Les [tests de navigation](../extension/test/navigation.cjs) emploient une doublure de l’API VS Code et un vrai worker pour le scénario d’exécution, y compris le maintien de la dernière session valide après une dépendance manquante.
