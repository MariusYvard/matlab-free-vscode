# MATLAB Free 0.70.0 · Calcul multidimensionnel, FFT et réseaux couplés

[Mesures et protocole](performances-070.md) · [Rapport interactif](performances-070.html) · [Moteurs et séries](benchmark-070.json) · [Guide du moteur](moteur-070.md) · [Version précédente](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-069.md)

La 0.70.0 est distribuée en VSIX hors Marketplace. La dernière publication réalisée est la [0.66.0 R3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52712409542). Le témoin des mesures est la 0.69.0 qualifiée. Installer un seul paquet adapté à la plateforme dans VS Code. Le paquet sans suffixe contient le moteur portable. Les cinq autres offrent le moteur natif avec repli WebAssembly.

## Bilan des mesures

Sur les 108 couples édition et scénario, 59 médianes baissent, 23 sont inchangées et 26 augmentent. Le P95 baisse dans 64 cas, reste identique dans 4 et augmente dans 40. Le P99 baisse dans 71 cas, reste identique dans un et augmente dans 36. Des 28 hausses du P95 de la version précédente, 17 s’inversent, une se stabilise et 10 continuent. L’amélioration est donc partielle.

- **FFT en session.** Sur 20 000 appels, la FFT réelle de 1 025 points profite surtout des changements ARM. Le P95 recule de 20,4 % sous Linux ARM64 et de 21,3 % sur Apple Silicon. La FFT complexe de 997 points gagne sur les cinq éditions natives, mais perd 3,8 % au P95 en portable sur Windows. Sous Linux x64, le P99 de la FFT 4 096 avait augmenté de 132,7 % sur 5 000 appels. Il baisse de 45,2 % cette fois et de 14,0 % sur 20 000 appels. Les hôtes ont changé entre versions de la campagne. Ces chiffres ne démontrent pas un retour au niveau absolu de la 0.68.
- **Extrêmes.** Sur la FFT 4 096 Linux ARM64, le P99 augmente de 155,9 % sur 5 000 appels et de 2,4 % sur 20 000. Sur la série longue en WASM, le maximum passe de 604 à 2 417 µs malgré un P99 en baisse de 0,3 %. Sur Mac Intel, le maximum absolu de cette série passe de 773 à 144 ms. L’instrumentation Linux x64 relève souvent un ramasse-miettes pendant les appels lents. Le recouvrement ne prouve pas une causalité et ne justifie aucune exclusion.
- **Workers.** La réponse compacte réduit le P50 de 2,0 à 3,6 % avec le vecteur variable sur les six éditions, avec des hausses ponctuelles au P99,9. Les valeurs sont contrôlées à chaque calcul, même lorsque les métadonnées sont identiques. Pour le protocole historique, le worker FFT Windows gagne 28,1 % au P99,9, mais perd 3,1 % au P95 et 4,7 % au P99.
- **VS Code Windows.** La rotation liée gagne 6,1 % au P95 en natif et 0,7 % en portable. Le P99 portable augmente de 12,3 %. Le recalcul de commande portable augmente de 44,5 % au P95 et de 137,5 % au P99. Le rendu du dernier texte du lot augmente de 3,8 % au P95. Ces étapes ont des horloges distinctes.
- **Expressions face à MATLAB.** Deux machines Linux x64 exécutent chacune MATLAB R2025b et les deux workers. Sur les 11 102 cas conformes, le P50 est inférieur à celui de MATLAB lors des deux passages pour 93 expressions natives et 517 portables. Le coût des messages fait partie du temps des workers. Les petites entrées dominent et les scripts numériques plus lourds donnent un autre classement. Voir les [mesures par expression](performances-070.md#temps-des-expressions-face-à-matlab-r2025b).

## Modifications et limites

- [MATLAB](objets-070.md) interroge les propriétés héritées et la visibilité des méthodes avec isprop et ismethod.
- [Calcul](calcul-070.md) étend les fonctions complexes et les opérateurs sur plusieurs dimensions. Voir aussi les [FFT incrémentales](fft-070.md). [Signatures](signatures-070.md) et [couverture](couverture-070.md) séparent les essais généraux du nouveau corpus.
- [Simulation](simulation-070.md) traite des boucles couplant plusieurs saturations et des sources de tension en série. Le laboratoire de la livraison affiche les courbes et leurs écarts.
- Les surfaces calculent les bornes de profondeur pendant la mise à jour des faces. Le canal texte peut référencer une réponse identique. Voir l’[audit](architecture-070.md).

## Sources et paquets

Changements [76626526](https://github.com/MariusYvard/matlab-free-vscode/commit/7662652683ab7bb88962640cd9b3d4da35113832) et [5900de82](https://github.com/MariusYvard/matlab-free-vscode/commit/5900de82709be968a095b0781fa481e0cae72bf4) · compilation [52809439043](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52809439043) · MathWorks [52809439042](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52809439042).

Cinq campagnes appariées · [52812074752](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812074752) · [52812083701](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812083701) · [52812091240](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812091240) · [52812098901](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812098901) · [52812106212](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52812106212). Voir les tentatives et les journaux Actions pour le détail de chaque hôte.

| Cible | Nom | SHA-256 |
| --- | ---: | ---: |
| wasm | matlab-free-vscode-0.70.0.vsix | 4330ba81840e160565fd3cdac3ecdef4107b8508d0a54515c38d9588239db3fb |
| win32-x64 | matlab-free-vscode-win32-x64-0.70.0.vsix | e51329e9e3a66c75c64a0ce35365148be83e451efeae5f6db90cf750ddca0ceb |
| linux-x64 | matlab-free-vscode-linux-x64-0.70.0.vsix | 9f26d5d4dbd76af8287720998838efe8bbc3e192fc0682546213594294669b2c |
| linux-arm64 | matlab-free-vscode-linux-arm64-0.70.0.vsix | 4ec2d78ed57e2626e0a573daf29ad3c1a72fbc8057c9b94f1f8af047c13a8ba1 |
| darwin-x64 | matlab-free-vscode-darwin-x64-0.70.0.vsix | 9c22defde04d68b4f836fd698b1f5e33c07f20bf21eb05b5d0657cb7b9c6182b |
| darwin-arm64 | matlab-free-vscode-darwin-arm64-0.70.0.vsix | 6ea1a7fb7a032c858791fac03596860213c1ee462bc61adce3f5f6f763499d1e |

La [première compilation ARM64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52793240067) a révélé une hypothèse incorrecte du test sur la présence d’une trace dès le premier détachement. Le nouveau test valide aussi le cas sans trace et exige les bons indices dès le deuxième passage. Les [références obtenues après ce correctif](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52797905499) ont réussi. Une incompatibilité de libm a ensuite imposé de refaire les six paquets et les cinq campagnes. Le [diagnostic Linux x64](architecture-070.md) détaille les essais interrompus et la vérification ajoutée à la compilation.

La première série complète sur [b1564795](https://github.com/MariusYvard/matlab-free-vscode/commit/b15647952984a76bb687bb7c98be30aff556c260) a précédé l’extension de la couverture demandée. Ses campagnes [52802954345](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52802954345), [52802966453](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52802966453), [52802977963](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52802977963), [52802987560](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52802987560), [52802996141](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52802996141) sont conservées séparément. Sur la révision intermédiaire [85b779f1](https://github.com/MariusYvard/matlab-free-vscode/commit/85b779f18e7b645d4fd516278d174d9e8697616d), la [suite Node](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52806796240) attendait un refus de movmin sur un nombre complexe désormais accepté. Le test vérifie maintenant le résultat sur le scalaire et une série complexe, ainsi que le rejet d’une fenêtre de largeur nulle. Les résultats publiés dans ce rapport concernent les cinq nouvelles campagnes uniquement.

## Preuves

- **Nouveaux cas.** Les contrôles portent sur 26 sorties scientifiques (205 valeurs), dix vérifications de classes, une boucle Simulink (195 valeurs) et un réseau Simscape (17 017 valeurs avec la grille, 6 000 mesures énergétiques dérivées).

- **Tests.** 699 tests Rust réussis, deux ignorés. Node sur les VSIX avec 243 succès en portable et 246 par cible native. Sous Windows, les suites portable et native ont également été exécutées sous Node 26.15.1.
- **Non-régression du projet 0.67.** MATLAB R2025b et les workers Linux natif, portable et automatique ont été comparés sur 2 176 valeurs, les dimensions, les types ciblés et 21 refus. Même contrôle sur les paquets Windows et portable extraits. Les 30 essais de projet sur les six éditions ont produit les mêmes empreintes de tableaux que les essais comparés à MATLAB. Chaque essai vérifie le retour arrière, le redémarrage du worker et la restauration explicite. Les messages exacts des exceptions ne sont pas comparés. En mode automatique Linux, le moteur initial est natif et la restauration explicite après effacement utilise WASM.
- **Avant et après.** Les scripts de comparaison des tableaux, tris et fonctions complexes sont rejoués dans les paquets Windows et portable extraits. Voir les [preuves de couverture](couverture-070.md).
- **Interface.** VS Code 1.151.1 sous Windows, 25 installations isolées, douze parcours de commandes, douze de rotations et un Scope. Exécution du projet avec contrôles de dimensions et valeurs repères dans les sept profils scientifiques et Scope 0.70.0. Contrôle du moteur et des fichiers chargés. Les comparaisons de pixels utilisent Chromium isolé. Le rendu GPU des autres plateformes et la restitution NVDA restent à vérifier.
- **Références MathWorks.** Sur les quatre modes de la CI, les 412 sorties historiques correspondent, avec 95 978 éléments par mode. Les VSIX portable, natif Windows et automatique sont comparés séparément sur 97 sorties scientifiques de la 0.66, 72 sorties toolbox et 60 sorties library de la 0.65. Les 24 affectations de classes suivent les neuf acceptations et les quinze refus de MATLAB R2025b en natif Linux, Windows et WebAssembly.
- **Couverture.** 413 réponses positives aux sondes simples. Sur 13 827 expressions du catalogue, 11114 s’exécutent, dont 11102 correspondent à MATLAB sur 261 noms et 11029 variantes. Gains et pertes face à la 0.69.0 sur ce catalogue fixe, respectivement 3205 et 0. Les projets de fonctions et classes sont évalués séparément.
- **Modèles historiques.** Rejeu du modèle vectoriel avec 363 valeurs exactes et du réseau thermique avec 35 035 valeurs et 11 000 mesures énergétiques dérivées.
- **Reproduction.** Le dossier Verification de la livraison contient les 210 fichiers historiques dans measurements.zip et les 30 relevés du protocole compact dans channel-070.zip, les profils VS Code, les références MATLAB, les contrôles d’ordre de la FFT sous Windows, les relevés des workers, les démonstrations et le code des sondes. Les résultats des mêmes machines sont appariés par campagne. Les maxima bruts sont conservés.

## Six priorités proposées pour la 0.71

1. Mesurer séparément l’interprétation et le transport des petites expressions, puis grouper les commandes en conservant les erreurs et l’état intermédiaire. Comparer à MATLAB sur entrées variables et jeux plus volumineux.
2. Traiter les divisions singulières avec les avertissements attendus, étudier les 12 autres écarts et étendre les essais aux calculs entiers, aux tableaux creux et aux projets de classes.
3. Isoler les pics de FFT 4 096 sous Linux ARM64 et de FFT 997 sous WebAssembly. Rejouer les deux ordres, à longueur fixe, avec les compteurs d’allocation et d’ordonnancement.
4. Réduire les latences extrêmes des commandes VS Code et du worker FFT Windows. Contrôler le temps jusqu’à l’affichage et les reprises après interruption sur les six éditions.
5. Mesurer les gestes 3D liés et le premier rendu sur GPU physiques. Vérifier au clavier et avec NVDA les parcours de données, l’explorateur de variables et le Scope.
6. Élargir les références SLX aux sous-systèmes conditionnels multirates, puis aux réseaux Simscape mixtes comportant plusieurs îlots et des contraintes algébriques. Contrôler séparément signaux, unités et bilans.
