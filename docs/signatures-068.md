# Signatures et références · 0.68.0

Les scripts ont été comparés sur la [révision d3a503a](https://github.com/MariusYvard/matlab-free-vscode/commit/d3a503abc9f391d60c401407c0e43b2ecfb79dcb) par le [workflow MathWorks](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52748711862). Les quatre modes sont la CLI Rust, le worker WebAssembly, le worker Linux x64 et la sélection automatique du VSIX Linux x64. La génération des références utilise les produits MathWorks sur le runner. Aucun moteur MathWorks n’est redistribué.

| Script | Formes exécutées | Contrôle |
|---|---|---|
| [options068.m](../examples/options068.m) | Défauts, nom=valeur, paires avec redéfinition | 3 tableaux double, 112 valeurs exactes, dimensions 1 × 64, 1 × 32 et 1 × 16 |
| [signal068_cases.m](../test/parity/signal068_cases.m) | sos2tf avec ou sans gain, sos2zp, zp2tf à zéros complexes et multicolonnes | Coefficients des sections, pôles, zéros, reconstruction |
| Même script | isstable sur coefficients et SOS, sosfilt sur les dimensions 1, 2 et 3, données complexes et single | Ensemble du script signal, 31 sorties, 221 valeurs, erreur absolue maximale 2,38419 × 10⁻⁷ |
| [Projet de calibration](../examples/project067/main067.m) | Fonctions, classes, tableaux et erreurs | Non-régression de la 0.67, 2 176 valeurs et 21 refus ciblés dans le banc de projet |

Les 31 sorties ne représentent pas 31 nouvelles fonctions. Plusieurs sorties proviennent d’un même appel. Deux comparaisons de composantes triées ne vérifient pas un ordre de restitution des pôles. Les appels invalides du banc Rust sont distingués des erreurs effectivement soumises à MATLAB. Le banc de filtres ne vérifie pas l’ensemble des avertissements MATLAB.

Les nouveaux essais n’entrent pas dans le dénominateur du [catalogue fixe](couverture-068.md). La stabilité d’un filtre numérique à coefficients et la capacité à exécuter des objets de toolbox propriétaires sont deux propriétés indépendantes.
