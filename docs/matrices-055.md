# Matrices et valeurs singulières en 0.55.0

## Produits de matrices

Le [cache de session](../core/src/cache.rs) mémorise le dernier calcul dense admissible. Sur une répétition de `A*B`, il peut rendre la copie partagée du résultat si les deux opérandes correspondent. La comparaison des clés tient compte des dimensions, du type logique et des bits des parties réelle et imaginaire. Une identité de tampon vivant permet de court-circuiter la lecture des valeurs. Une mutation détache la copie de l'appelant.

Les [noyaux de mise à jour](../core/src/matrix/product.rs) utilisent deux indépendances de l'algèbre matricielle.

- **B inchangée**. Seules les lignes de A modifiées doivent être recalculées. Après une première validation du produit réel fini et la préparation de B, le contrôle du contenu de A et la détection des lignes modifiées partagent le même passage. Jusqu’à huit lignes réparties sur huit bandes peuvent entrer dans un panneau de huit lignes. La limite était de quatre bandes en 0.54. Les panneaux plus denses restent limités à quatre bandes et à la moitié des lignes.
- **A inchangée avec le même tampon vivant**. Jusqu’à huit colonnes modifiées de B peuvent être recalculées ensemble. Le chemin exige au moins 64 lignes de A, ainsi que des dimensions de B multiples de huit et supérieures ou égales à 32. Il contrôle les valeurs finies et réelles des anciens et nouveaux opérandes. La copie préparée de B est invalidée après écriture.

Les deux chemins recalculent les produits scalaires entiers des zones touchées. Si les préconditions échouent, le moteur revient au produit complet. Les anciens résultats restent accessibles aux variables qui les partagent. Les tests comparent les mises à jour successives sur les deux opérandes au résultat complet, y compris les transitions vers les données complexes.

## SVD

La [décomposition à une sortie](../core/src/linalg.rs) détermine en une lecture les amplitudes maximales réelle et imaginaire, et rejette les valeurs non finies. Pour un nombre IEEE 754 en valeur absolue, les bits vus comme entier non signé conservent l’ordre des amplitudes. Les deux signes de zéro se classent comme réels. Les infinis et NaN dépassent tout encodage fini. Le noyau [Householder et QR](../core/src/linalg/real.rs) réutilise le maximum réel pour sa mise à l’échelle. Le contrôle de l’énergie et le repli général sur les cas mal conditionnés restent actifs.

Le cache des spectres conserve son budget et ses clés exactes. Il détecte les écarts par blocs de huit coefficients puis retrouve la position exacte du premier écart. Le test analytique utilise une matrice rectangulaire de 13 lignes et 17 colonnes, avec diagonale de −1 à −13. En affectant 84 à son coefficient (13,17), les lignes restent orthogonales et la première valeur singulière passe de 13 à 85, car 13² + 84² = 85².

## Vérification

Depuis le répertoire core, exécuter les contrôles ciblés suivants.

```sh
cargo test --lib sparse_edits_on_either_side
cargo test --lib spectrum_bounds_cover_odd_tails
cargo test --lib tests_spectrum
cargo test --lib pivoted_complex_solve
```

Le [solveur par élimination pivotée](../core/src/matrix/solve.rs) est désormais isolé du dispatch des opérateurs. L’ordre des pivots et des substitutions reste inchangé.

Les scénarios de [trois bandes](../test/perf/bands.m) et de [ligne modifiée en fin de tampon](../test/perf/drift.m) mesurent les changements de A. Ils ne mesurent pas le gain éventuel des changements de B. Les tests de cohérence ne suffisent pas à établir un gain de vitesse.
