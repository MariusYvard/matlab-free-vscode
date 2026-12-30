# Contrats exécutés et références · 0.69.0

[Révision testée](https://github.com/MariusYvard/matlab-free-vscode/commit/d09c01f1e40e42985b480ba065c812c40b6471b1) · [MATLAB, Simulink et Simscape](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52762358189) · [Catalogue](couverture-069.md)

| Essai | Contrat | Résultat observé |
|---|---|---|
| [Options](../examples/options069.m) | Deux structures, trois champs, validateur local et appels mixtes | 3 tableaux, 112 valeurs exactes |
| [Signal et probabilités](../test/parity/signal069_cases.m) | 43 appels incluant les axes d’intégration, la classe single, les complexes, des pages logiques et des paramètres implicites | 2 920 valeurs, formes et types contrôlés |
| [Bus projeté](../test/parity/sim069.m) | Sélection imbriquée, retard initialisé par un scalaire | 195 valeurs, écart nul |
| [Rétroaction](../test/parity/sim069.m) | Saturation active puis retour en régime linéaire | 195 valeurs, écart maximal 4,45 × 10⁻¹⁶ |
| [Flux thermique](../test/parity/thermal069.m) | Deux sources commandées et une source fixe, sorties en W et mW | 40 040 valeurs avec la grille, 3 003 bilans de jonction et 14 000 valeurs d’énergie dérivées |

Les quatre parcours de la référence exécutent le CLI Rust, le worker portable, le worker Linux x64 et le mode automatique. Les scripts sont vérifiés séparément dans chaque parcours. Les 412 sorties historiques représentent 95 978 valeurs par mode. Il ne faut pas multiplier le nombre de contrats validés par le nombre de moteurs.

Les essais du [worker sur les six éditions](../test/parity/targets069.cjs) contrôlent le moteur actif, des valeurs repères et les deux solutions analytiques de simulation. Pour le thermique, ces essais de plateforme vérifient le nombre de sorties et leur finitude. Les écarts aux MAT complets proviennent des comparateurs Python et des références MathWorks dédiées.

Les validations ne couvrent pas tous les arguments optionnels, les avertissements ou toutes les variantes vides et non finies. L’évaluation de familles portant les mêmes noms que des fonctions de toolboxes ne donne pas accès à leurs classes et bibliothèques propriétaires.
