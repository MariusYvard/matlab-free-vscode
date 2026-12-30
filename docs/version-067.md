# MATLAB Free 0.67.0 · Fonctions et objets MATLAB

[Mesures et protocole](performances-067.md) · [Rapport interactif](performances-067.html) · [Moteurs et séries](benchmark-067.json) · [Guide du moteur](moteur-067.md) · [Version précédente](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-0661.md)

La 0.67.0 est distribuée en VSIX hors Marketplace. La dernière publication réalisée est la [0.66.0 R3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52712409542). Le témoin des mesures est la 0.66.1 qualifiée. Installer un seul paquet adapté à la plateforme dans VS Code. Le paquet sans suffixe contient le moteur portable. Les cinq autres offrent le moteur natif avec repli WebAssembly.

## Bilan comparatif

Le P95 diminue sur 59 des 108 séries suivies, reste à égalité sur deux et augmente sur 47. Le P50 baisse sur 49 séries et le P99 sur 62. Le maximum absolu baisse sur 50. La hausse de P95 la plus forte du périmètre suivi concerne la FFT complexe de 997 points en WASM sur 20 000 appels (+4,9 % dans la médiane des cinq écarts, hausse dans les cinq paires). Les noyaux FFT et matrice restent ceux de la 0.66.1.

Sur Apple Silicon, le 256³ après modification d’une ligne prend +0,3 % au P95. La FFT complexe de 4 096 points sur 20 000 appels prend +0,3 % au P95 et −2,6 % au P99. Le P95 du worker FFT diminue sur les six éditions, de 0,4 à 3,1 %. Les écarts proches de zéro ne démontrent pas une accélération générale.

Sous Linux x64, les cinq comparaisons longues montrent une hausse du P99 de la FFT complexe de 4 096 points. L’écart médian apparié atteint +56,4 %, contre +2,7 % au P95. Sur 5 000 appels, le P99 diminue de 6,2 %. Sur les deux séries longues où la FFT passe en premier, les P99 évoluent de 94,07 à 96,16 µs et de 54,45 à 63,55 µs. Lorsqu’elle passe en dernier, les trois évolutions sont de 91,62 à 143,27 µs, de 93,94 à 239,49 µs et de 109,15 à 276,82 µs. Les machines diffèrent entre campagnes. Ces observations seules ne permettent pas d’attribuer l’écart à l’ordre.

Le [contrôle supplémentaire Linux x64](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52739677157) a rejoué 21 séries de 20 000 appels avec les mêmes empreintes et 500 appels de chauffe. Trois machines ont chacune exécuté deux séquences commençant par la FFT, deux la terminant et trois essais isolés. Le P99 varie de +0,03 % en début et de −30,8 % en fin dans ce second échantillon. Le +56,4 % initial reste une alerte sur la latence de bout en bout. Il ne se reproduit pas de façon stable sur ce contrôle.

Dans VS Code sur Windows, le délai jusqu’à l’affichage du texte sur les 120 premiers lots après échauffement évolue au P95 de 45,63 à 46,96 ms en natif (+2,9 %) et de 52,36 à 46,55 ms en portable (−11,1 %). Sur l’ensemble des 160 lots par profil, les pires délais passent de 64,74 à 87,77 ms en natif et de 351,20 à 350,29 ms en portable. Pour le pic portable de 350,29 ms, la commande occupe 1,21 ms et le délai jusqu’à l’observation du texte 341,38 ms.

Le P95 apparié des rotations liées augmente de 7,1 % en natif et de 6,9 % en portable dans VS Code, contre 0,2 % et 0,4 % dans Chromium isolé à deux surfaces. Le code du visualiseur est identique. Les 102 comparaisons de pixels réussissent. La charge CPU médiane des profils varie de 61 à 93 %. Le rendu sur GPU matériel et la restitution vocale NVDA ne sont pas établis par ces essais.

## Modifications et limites

- Les fonctions et les méthodes valident les entrées positionnelles, les groupes répétés et les sorties demandées. Les valeurs par défaut utilisent les paramètres précédents après conversion.
- Les propriétés et les paramètres partagent la validation. Le [projet de calibration](https://github.com/MariusYvard/matlab-free-vscode/tree/a1418e63b67e13f131aa251dcdefa32e39c6f7b7/examples/project067) combine deux références vers une sonde, un gain single, un cumul double et des mesures pondérées.
- Les branches switch retiennent le premier cas compatible. Les fonctions peuvent transférer des sorties avec varargout et agrandir des cellules à gauche d’une affectation.
- Le diagnostic de compatibilité de VS Code distingue les déclarations, les fonctions non résolues dans les valeurs par défaut et les options nom-valeur non prises en charge. Ces changements ne couvrent pas les blocs de sorties répétées, les validateurs utilisateur ni la totalité de classdef.




## Sources et paquets

Développement [4629285](https://github.com/MariusYvard/matlab-free-vscode/commit/4629285) · correction du script de référence [a1418e63](https://github.com/MariusYvard/matlab-free-vscode/commit/a1418e63b67e13f131aa251dcdefa32e39c6f7b7) · compilation [52730779146](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52730779146) · MathWorks [52730779221](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52730779221). Le premier essai MATLAB [52729977039](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52729977039) a résolu series comme une fonction existante. Le banc déclare maintenant les variables avant d’appeler les scripts. Les fichiers Rust sont inchangés entre les deux révisions.

Cinq campagnes appariées · [52733917228](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52733917228) · [52733925886](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52733925886) · [52733932797](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52733932797) · [52733939393](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52733939393) · [52733947550](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52733947550). Les campagnes 2 et 3 ont nécessité une relance des jobs Apple Silicon non attribués. Les deux relances conservent macOS 26 et les mêmes artefacts. La livraison reste attachée au build 52730779146 de [a1418e63](https://github.com/MariusYvard/matlab-free-vscode/commit/a1418e63b67e13f131aa251dcdefa32e39c6f7b7). Le commit [739e5ed](https://github.com/MariusYvard/matlab-free-vscode/commit/739e5ed) ajoute uniquement un diagnostic séparé.

| Cible | Nom | SHA-256 |
| --- | ---: | ---: |
| wasm | matlab-free-vscode-0.67.0.vsix | 0a59eca3b5e3b1f907ff615c647fe69f0d539f38de413a9dd9cb6d85c97aa881 |
| win32-x64 | matlab-free-vscode-win32-x64-0.67.0.vsix | ba854e5ee8954cd325f3c3ca18a43a817cc27779727ae1ce7877e0496cbd75c2 |
| linux-x64 | matlab-free-vscode-linux-x64-0.67.0.vsix | f6c24ab600fc78a66f7dcd7d0be75d6116a85a2b4096ebc953c8cf70f3c745d4 |
| linux-arm64 | matlab-free-vscode-linux-arm64-0.67.0.vsix | a38ceebb869ced4ec49083701e6916ec043891f7106078d6793785d36fabefb5 |
| darwin-x64 | matlab-free-vscode-darwin-x64-0.67.0.vsix | 56b19ea32a012b3f5c6c09c28988293e33ea773d56071cc332918d5a87b5fe03 |
| darwin-arm64 | matlab-free-vscode-darwin-arm64-0.67.0.vsix | c61d35e472cf260cc66950d62b729a8773a43380c507c26b27155aa9afff0726 |

## Preuves

- **Tests.** 606 tests Rust réussis, deux ignorés. Node sur les VSIX avec 227 succès en portable et 230 par cible native. Sous Windows, les suites portable et native ont également été exécutées sous Node 26.15.1.
- **Nouveau projet.** MATLAB R2025b et les workers Linux natif, portable et automatique ont été comparés sur 2 176 valeurs, les dimensions, les types ciblés et 21 refus. Même contrôle sur les paquets Windows et portable extraits. Les 30 essais de projet sur les six éditions ont produit les mêmes empreintes de tableaux que les essais comparés à MATLAB. Chaque essai vérifie le retour arrière, le redémarrage du worker et la restauration explicite. Les messages exacts des exceptions ne sont pas comparés. En mode automatique Linux, le moteur initial est natif et la restauration explicite après effacement utilise WASM.
- **Avant et après.** Huit microprogrammes échouaient en 0.66.1 et aboutissent en 0.67.0 dans les deux paquets Windows et portable extraits. Ils portent sur les défauts, les sorties typées, les entrées répétées, switch, varargout, la croissance des cellules, les plages vides et les cellules vides. Un neuvième programme témoin réussit sur les deux versions. Ce contrôle ciblé est distinct du catalogue scientifique.
- **Interface.** VS Code 1.151.1 sous Windows, 25 installations isolées, douze parcours de commandes, douze de rotations et un Scope. Exécution du projet avec contrôles de dimensions et valeurs repères dans les sept profils scientifiques et Scope 0.67.0. Contrôle du moteur et des fichiers chargés. Les comparaisons de pixels utilisent Chromium isolé. Le rendu GPU des autres plateformes et la restitution NVDA restent à vérifier.
- **Références MathWorks.** Sur les quatre modes de la CI, les 412 sorties historiques correspondent, avec 95 978 éléments par mode. Les VSIX portable, natif Windows et automatique sont comparés séparément sur 97 sorties scientifiques de la 0.66, 72 sorties toolbox et 60 sorties library de la 0.65. Les 24 affectations de classes suivent les neuf acceptations et les quinze refus de MATLAB R2025b en natif Linux, Windows et WebAssembly.
- **Couverture.** 389 réponses positives aux sondes simples. Sur 13 827 expressions du catalogue, 7683 s’exécutent, dont 7399 correspondent à MATLAB sur 240 noms et 7329 variantes. Gains et pertes face à la 0.66.1 sur ce catalogue fixe, respectivement 0 et 0. Les projets de fonctions et classes sont évalués séparément.
- **Modèles.** Rejeu du modèle vectoriel avec 363 valeurs exactes et du réseau thermique avec 35 035 valeurs et 11 000 mesures énergétiques dérivées. La couverture des topologies reste celle de la 0.66.
- **Reproduction.** Le dossier Verification de la livraison contient les 180 fichiers de campagnes dans measurements.zip, les profils VS Code, les références MATLAB, les contrôles d’ordre de la FFT sous Windows, les relevés des workers, les démonstrations et le code des sondes. Les résultats des mêmes machines sont appariés par campagne. Les maxima bruts sont conservés.
