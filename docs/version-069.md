# MATLAB Free 0.69.0 · Simulation, traitement du signal et figures

[Mesures et protocole](performances-069.md) · [Rapport interactif](performances-069.html) · [Moteurs et séries](benchmark-069.json) · [Guide du moteur](moteur-069.md) · [Version précédente](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-068.md)

La 0.69.0 est distribuée en VSIX hors Marketplace. La dernière publication réalisée est la [0.66.0 R3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52712409542). Le témoin des mesures est la 0.68.0 qualifiée. Installer un seul paquet adapté à la plateforme dans VS Code. Le paquet sans suffixe contient le moteur portable. Les cinq autres offrent le moteur natif avec repli WebAssembly.

## Bilan comparatif

Sur les 108 couples édition et scénario, 75 P95 baissent, 5 sont inchangés et 28 augmentent. Au P99, 76 baissent et 32 augmentent. Au P99,9, 61 baissent. Parmi les 49 hausses de P95 de la 0.68, 29 changent de sens, 3 se stabilisent et 17 se poursuivent. Changer de sens ne garantit pas de retrouver le niveau de la 0.67.

- **FFT 4 096.** Sur 20 000 appels, le P95 baisse de 54,5 % en portable et de 3,6 à 9,4 % en natif. Le P99 baisse sur les six éditions. Le maximum absolu passe toutefois de 0,411 à 1,392 ms en portable. Sur Linux x64, les séries de 5 000 appels donnent +12,3 % au P95 et +132,7 % au P99. Le P99 monte dans les trois campagnes en ordre normal et baisse dans les deux en ordre inverse. À 20 000 appels, il baisse de 9,6 % en médiane appariée. Le contrôle Linux indépendant en ordre alterné donne −0,6 %. La taille de série, la place du scénario et les collectes de mémoire doivent rester visibles dans la comparaison. L’origine de chaque pause reste indéterminée.
- **Autres longueurs.** En série de 5 000 appels, les cinq passages du 997 complexe Apple Silicon et du 1 025 réel Linux x64 augmentent au P95, respectivement de 3,0 et 2,5 % en médiane. Sur 20 000 appels, le pire temps du 1 025 sur Mac Intel passe de 73,42 à 134,86 ms malgré la baisse du P99.
- **Workers.** La FFT à entrée variable gagne de 1,5 à 5,6 % au P95 sur les six éditions. Son P99,9 augmente de 28 % sur Apple Silicon. Le P99 du message structuré sur matrice répétée monte de 10,1 % en portable, de 4,6 % sous Windows et de 4,0 et 4,7 % sous Linux x64 et ARM64. Sur le PC Windows avec le message texte court de RustSession, le P99,9 natif passe de 149,10 à 122,90 µs. Celui du portable monte de 149,90 à 160,71 µs. Les mesures instrumentées situent l’essentiel des appels lents dans le transfert et l’attente.
- **Interface.** Dans VS Code Windows, le P95 des rotations liées augmente de 3,7 % en natif et de 7,6 % en portable. Les trois hôtes Chromium Linux et macOS présentent une légère baisse du P95 au premier rappel après rotation, avec une ouverture plus lente. Deux lots de texte portables dépassent 330 ms sous VS Code. Dans les deux cas, la commande dure moins de 2 ms et le délai se concentre entre son achèvement et l’observation du texte.

Les cinq campagnes retenues utilisent macOS 26 sur Apple Silicon. La quatrième a démarré à la huitième tentative sur cette cible, après sept annulations faute de capacité. Le [passage de secours](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52785106903) a connu la même pénurie sur macOS 15. Ses cinq autres éditions restent disponibles séparément dans `Verification/pair-extra-15.zip` et ne sont pas incluses dans les cinq paires.

## Modifications et limites

- [MATLAB](objets-069.md) accepte plusieurs structures d’options et des validateurs locaux unaires dans les contrats d’arguments.
- [Calcul](calcul-069.md) étend les intégrations discrètes et les voies FFT incrémentales. [Signatures](signatures-069.md) et [couverture](couverture-069.md) séparent les essais généraux du nouveau corpus.
- [Simulation](simulation-069.md) traite des boucles à saturation, des bus projetés et des sources thermiques commandées. Le laboratoire de la livraison affiche les courbes et leurs écarts.
- Les surfaces synchronisées partagent la projection XY et la grille. Le Scope mesure des cycles complets. Voir l’[audit](architecture-069.md).

## Sources et paquets

Changements [ca7ab026](https://github.com/MariusYvard/matlab-free-vscode/commit/ca7ab0262aa77e44cc9d9cdbb6000e626a687891) et [d09c01f1](https://github.com/MariusYvard/matlab-free-vscode/commit/d09c01f1e40e42985b480ba065c812c40b6471b1) · compilation [52762436557](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52762436557) · MathWorks [52762358189](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52762358189).

Cinq campagnes appariées · [52766921398](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766921398) · [52766927174](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766927174) · [52766933318](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766933318) · [52766941188](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766941188) · [52766949088](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52766949088). Voir les tentatives et les journaux Actions pour le détail de chaque hôte.

| Cible | Nom | SHA-256 |
| --- | ---: | ---: |
| wasm | matlab-free-vscode-0.69.0.vsix | c26324a050ab6fd6e4022a19fcb4fafe55265209a22b4e584a9c9e95e9b562e9 |
| win32-x64 | matlab-free-vscode-win32-x64-0.69.0.vsix | bdfae1b309df6b106d1832064e3e5805aebbb9849ce1d9d96f8409aa87f6f88a |
| linux-x64 | matlab-free-vscode-linux-x64-0.69.0.vsix | c6b1b496daac21b6c49ac6eef73b7647cb84b62284b5df492771c2e92b29d7b9 |
| linux-arm64 | matlab-free-vscode-linux-arm64-0.69.0.vsix | 07f410776857afb7550dbf1a6a44d8f5c3675b749e8a8b510ee7b78f799efd27 |
| darwin-x64 | matlab-free-vscode-darwin-x64-0.69.0.vsix | c46151a7cde80d3954f3102d3ba6c26532c660918e6071d303d7b65f4f8898ac |
| darwin-arm64 | matlab-free-vscode-darwin-arm64-0.69.0.vsix | 55c68ec8fe9a8b1204dda60b30fd7b58dea08cdd82fbb5f5e68ac1fd9a3f0d4d |

Les premières tentatives [Rust](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52760807378) et [MathWorks](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52760807407) ont signalé un validateur inconnu accepté trop tard et le sens inversé de la source fixe dans le SLX. Ces deux cas ont été corrigés et rejoués.

## Preuves

- **Nouveaux cas.** Options sur 112 valeurs et signal sur 2 920. Deux modèles Simulink sur 390 valeurs incluant le temps et un modèle Simscape sur 40 040 dont la grille. Les 3 003 bilans de jonction et les 14 000 valeurs énergétiques sont dérivés.

- **Tests.** 651 tests Rust réussis, deux ignorés. Node sur les VSIX avec 240 succès en portable et 243 par cible native. Sous Windows, les suites portable et native ont également été exécutées sous Node 26.15.1.
- **Non-régression du projet 0.67.** MATLAB R2025b et les workers Linux natif, portable et automatique ont été comparés sur 2 176 valeurs, les dimensions, les types ciblés et 21 refus. Même contrôle sur les paquets Windows et portable extraits. Les 30 essais de projet sur les six éditions ont produit les mêmes empreintes de tableaux que les essais comparés à MATLAB. Chaque essai vérifie le retour arrière, le redémarrage du worker et la restauration explicite. Les messages exacts des exceptions ne sont pas comparés. En mode automatique Linux, le moteur initial est natif et la restauration explicite après effacement utilise WASM.
- **Avant et après.** Les scripts de comparaison des options, intégrations et distributions sont rejoués dans les paquets Windows et portable extraits. Voir les [preuves de couverture](couverture-069.md).
- **Interface.** VS Code 1.151.1 sous Windows, 25 installations isolées, douze parcours de commandes, douze de rotations et un Scope. Exécution du projet avec contrôles de dimensions et valeurs repères dans les sept profils scientifiques et Scope 0.69.0. Contrôle du moteur et des fichiers chargés. Les comparaisons de pixels utilisent Chromium isolé. Le rendu GPU des autres plateformes et la restitution NVDA restent à vérifier.
- **Références MathWorks.** Sur les quatre modes de la CI, les 412 sorties historiques correspondent, avec 95 978 éléments par mode. Les VSIX portable, natif Windows et automatique sont comparés séparément sur 97 sorties scientifiques de la 0.66, 72 sorties toolbox et 60 sorties library de la 0.65. Les 24 affectations de classes suivent les neuf acceptations et les quinze refus de MATLAB R2025b en natif Linux, Windows et WebAssembly.
- **Couverture.** 392 réponses positives aux sondes simples. Sur 13 827 expressions du catalogue, 8190 s’exécutent, dont 7897 correspondent à MATLAB sur 242 noms et 7825 variantes. Gains et pertes face à la 0.68.0 sur ce catalogue fixe, respectivement 498 et 0. Les projets de fonctions et classes sont évalués séparément.
- **Modèles historiques.** Rejeu du modèle vectoriel avec 363 valeurs exactes et du réseau thermique avec 35 035 valeurs et 11 000 mesures énergétiques dérivées.
- **Reproduction.** Le dossier Verification de la livraison contient les 210 fichiers de campagnes dans measurements.zip, les profils VS Code, les références MATLAB, les contrôles d’ordre de la FFT sous Windows, les relevés des workers, les démonstrations et le code des sondes. Les résultats des mêmes machines sont appariés par campagne. Les maxima bruts sont conservés.
