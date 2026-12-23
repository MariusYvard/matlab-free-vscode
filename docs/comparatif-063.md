# MATLAB Free et les extensions d’exécution · 23 décembre 2026

Les trois fiches ont été consultées sur le Marketplace. La comparaison porte sur les parcours annoncés par leurs auteurs. Les chronométrages de MATLAB sur GitHub Actions ne mesurent pas la latence des extensions tierces.

| Extension | Parcours indiqué sur la fiche | Ce que change la 0.63 pour un utilisateur de MATLAB Free |
|---|---|---|
| [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) | Ouverture du terminal MATLAB, backend Python proposé sur Windows | L’utilisateur peut exécuter hors ligne les appels testés à gamma, beta, erfcx, besselj, ellipke et les mesures de polygones. La prise en charge reste bornée aux types et variantes documentés. |
| [Matlab in VSCode (Fixed)](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) | Exécution de fichier et de cellule, avec terminal MATLAB et accès possible par Python | Le moteur intégré peut exécuter le [projet de classes](../examples/project063) et restaurer ses références après interruption dans les limites du journal. Les projets qui exigent des fonctions ou des boîtes à outils absentes restent tributaires d'un moteur compatible. |
| [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) | MATLAB accessible sur le PATH, texte dans le terminal, graphiques en fenêtre distincte | La vue intégrée compare seize mesures du circuit électrothermique. Le Scope navigue entre les pics au clavier et réutilise le tracé pendant les mesures. |

Pour choisir, tester le script d’entrée avec ses dépendances et ses modèles réels. L'extension MATLAB Free embarque son moteur. Les extensions pilotant une installation MATLAB accèdent aux fonctions de cette installation selon sa version et ses licences. Une application avec App Designer, Stateflow ou des composants Simscape personnalisés nécessite une qualification distincte.

[Limites par domaine](version-063.md) · [Liste des contrôles](signatures-063.md) · [Mesures](performances-063.md)
