# MATLAB Free 0.68.0 · Simulation, traitement du signal et figures

[Mesures et protocole](performances-068.md) · [Rapport interactif](performances-068.html) · [Moteurs et séries](benchmark-068.json) · [Guide du moteur](moteur-068.md) · [Version précédente](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-067.md)

La 0.68.0 est distribuée en VSIX hors Marketplace. La dernière publication réalisée est la [0.66.0 R3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52712409542). Le témoin des mesures est la 0.67.0 qualifiée. Installer un seul paquet adapté à la plateforme dans VS Code. Le paquet sans suffixe contient le moteur portable. Les cinq autres offrent le moteur natif avec repli WebAssembly.

## Bilan comparatif

- **FFT après modification ponctuelle.** Sur cinq campagnes de 20 000 appels par série, la médiane des variations appariées du P95 en WASM atteint −23,2 % à 997 points complexes et −71,4 % à 1 025 points réels. Le P99 baisse respectivement de 16,3 % et 60,7 %. En WASM à 4 096 points, le P95 augmente encore de 1,3 % et le P99 de 2,2 %. La décomposition des longueurs impaires ne s’applique pas à ce scénario.
- **Linux x64 à 4 096 points complexes.** Le P50 baisse de 10,5 %, le P95 de 6,9 % et le P99 de 14,7 %. Le P99,9 augmente de 2,0 %. Le maximum sur les cinq essais passe de 1,31 à 1,96 ms. Sur les 21 séries complémentaires, 19 P95 et 12 P99 baissent. Au P99, les six séries en ordre normal donnent +54,6 % en médiane contre −6,2 % en ordre inversé. Le réemploi du premier étage aide le calcul courant. La régression des pointes reste partiellement résolue.
- **Surfaces synchronisées.** Sous VS Code Windows, le délai jusqu’au prochain rappel d’animation pour les rotations liées baisse au P95 de 2,7 % en natif et de 4,8 % en portable. Au P99 les variations sont de −3,5 % et −0,9 %. Dans Chromium à deux surfaces, les P95 baissent de 1,0 % et 1,4 %. Le premier geste natif en Chromium augmente de 5,1 %. Les 102 comparaisons automatiques de pixels sont identiques.
- **Latences extrêmes.** Sur 108 cas suivis, 57 P95 diminuent, 2 sont égaux et 49 augmentent. Au P99, 62 diminuent et 46 augmentent. Le scénario worker repeat-large reste préoccupant, avec +7,1 % au P95 sur Apple Silicon, +22,4 % au P99 sous Linux ARM64 et +12,3 % au P99 sous Windows. Sur la sortie texte VS Code, deux lots chauds dépassent 300 ms contre trois précédemment. Pour les deux lots de la 0.68, la commande se termine en moins de 1 ms et le texte est détecté 330,6 et 338,7 ms après cette fin. Ces observations localisent le délai sans identifier son mécanisme exact.
- **Lecture des chiffres.** Les pourcentages sont les médianes de variations calculées sur la même machine. Les valeurs absolues résument les distributions par version. Leur rapport peut donc différer du pourcentage apparié. Les maxima bruts conservent les incidents de chaque plateforme. Les petites variations ne démontrent pas un gain reproductible.

## Modifications et limites

- [MATLAB](objets-068.md) accepte une structure finale d’options, des appels nom=valeur et des ensembles littéraux. Les options multiples de structure et les validateurs utilisateur restent à traiter.
- [Calcul](calcul-068.md) couvre les conversions de filtres et les voies FFT incrémentales. [Signatures](signatures-068.md) et [couverture](couverture-068.md) séparent les essais généraux du nouveau corpus.
- [Simulation](simulation-068.md) traite des boucles affines, des bus vectoriels et de trois jonctions thermiques sans masse. Le laboratoire de la livraison affiche les courbes et leurs écarts.
- Les surfaces synchronisées partagent la projection XY. Le Scope mesure les fronts interpolés et la durée au-dessus du seuil. Les limites de reprise, du rendu et des solveurs sont décrites dans l’[audit](architecture-068.md).

## Sources et paquets

Développement [d3a503ab](https://github.com/MariusYvard/matlab-free-vscode/commit/d3a503abc9f391d60c401407c0e43b2ecfb79dcb) · compilation [52748711925](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52748711925) · MathWorks [52748711862](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52748711862). Le [premier essai MathWorks](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52747260929) a révélé une unité de rayonnement SLX écrite dans un ordre de facteurs équivalent. La correction comprend le contrôle du type déclaré des variables MAT compactées.

Cinq campagnes appariées · [52752513714](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752513714) · [52752519886](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752519886) · [52752526246](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752526246) · [52752534816](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752534816) · [52752543639](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52752543639). Voir les tentatives et les journaux Actions pour le détail de chaque hôte.

| Cible | Nom | SHA-256 |
| --- | ---: | ---: |
| wasm | matlab-free-vscode-0.68.0.vsix | 4e9dc4d117a5b385b6e897e596fdd8708bfa88fe532ef7fe29fe535438ea9dc6 |
| win32-x64 | matlab-free-vscode-win32-x64-0.68.0.vsix | c41e27d8f4410b2408b0026b46d9ae9659d59d95379f52c23d0311ef5f64de79 |
| linux-x64 | matlab-free-vscode-linux-x64-0.68.0.vsix | 5633900eafb1ea4e681b1bcb48148f183685066bf60261acde2d6d4cd0973aa2 |
| linux-arm64 | matlab-free-vscode-linux-arm64-0.68.0.vsix | 2c95c4e001c162385541a95720ad646ecf1ebe6bfdab5aa62e3c9812ef113184 |
| darwin-x64 | matlab-free-vscode-darwin-x64-0.68.0.vsix | c4590bfcf85ed1ff16865198f48cbefafc3641b1751d6bbc6835c5b3e7076fab |
| darwin-arm64 | matlab-free-vscode-darwin-arm64-0.68.0.vsix | bb595bd0a7c3a012175eb026db908f1c3a0f2a095014345a0694f59d8772528a |

## Preuves

- **Nouveaux cas.** Options sur 112 valeurs et signal sur 221. Deux modèles Simulink sur 390 valeurs incluant le temps et un modèle Simscape sur 37 037 dont la grille. Les 3 003 bilans de jonction et les 11 000 valeurs énergétiques sont dérivés.

- **Tests.** 628 tests Rust réussis, deux ignorés. Node sur les VSIX avec 232 succès en portable et 235 par cible native. Sous Windows, les suites portable et native ont également été exécutées sous Node 26.15.1.
- **Non-régression du projet 0.67.** MATLAB R2025b et les workers Linux natif, portable et automatique ont été comparés sur 2 176 valeurs, les dimensions, les types ciblés et 21 refus. Même contrôle sur les paquets Windows et portable extraits. Les 30 essais de projet sur les six éditions ont produit les mêmes empreintes de tableaux que les essais comparés à MATLAB. Chaque essai vérifie le retour arrière, le redémarrage du worker et la restauration explicite. Les messages exacts des exceptions ne sont pas comparés. En mode automatique Linux, le moteur initial est natif et la restauration explicite après effacement utilise WASM.
- **Avant et après.** Huit microprogrammes échouaient en 0.67.0 et aboutissent en 0.68.0 dans les deux paquets Windows et portable extraits. Ils portent sur les options nommées, les paires répétées, les listes de nombres et de textes, sos2tf, zp2tf, sos2zp et isstable. Un neuvième programme témoin réussit sur les deux versions. Ce contrôle ciblé est distinct du catalogue scientifique.
- **Interface.** VS Code 1.151.1 sous Windows, 25 installations isolées, douze parcours de commandes, douze de rotations et un Scope. Exécution du projet avec contrôles de dimensions et valeurs repères dans les sept profils scientifiques et Scope 0.68.0. Contrôle du moteur et des fichiers chargés. Les comparaisons de pixels utilisent Chromium isolé. Le rendu GPU des autres plateformes et la restitution NVDA restent à vérifier.
- **Références MathWorks.** Sur les quatre modes de la CI, les 412 sorties historiques correspondent, avec 95 978 éléments par mode. Les VSIX portable, natif Windows et automatique sont comparés séparément sur 97 sorties scientifiques de la 0.66, 72 sorties toolbox et 60 sorties library de la 0.65. Les 24 affectations de classes suivent les neuf acceptations et les quinze refus de MATLAB R2025b en natif Linux, Windows et WebAssembly.
- **Couverture.** 390 réponses positives aux sondes simples. Sur 13 827 expressions du catalogue, 7683 s’exécutent, dont 7399 correspondent à MATLAB sur 240 noms et 7329 variantes. Gains et pertes face à la 0.67.0 sur ce catalogue fixe, respectivement 0 et 0. Les projets de fonctions et classes sont évalués séparément.
- **Modèles historiques.** Rejeu du modèle vectoriel avec 363 valeurs exactes et du réseau thermique avec 35 035 valeurs et 11 000 mesures énergétiques dérivées.
- **Reproduction.** Le dossier Verification de la livraison contient les 210 fichiers de campagnes dans measurements.zip, les profils VS Code, les références MATLAB, les contrôles d’ordre de la FFT sous Windows, les relevés des workers, les démonstrations et le code des sondes. Les résultats des mêmes machines sont appariés par campagne. Les maxima bruts sont conservés.
