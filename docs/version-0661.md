# MATLAB Free 0.66.1 · correctif hors Marketplace

[Mesures et protocole](performances-0661.md) · [Rapport interactif](performances-0661.html) · [Moteurs et séries](benchmark-0661.json) · [Historique R3](https://github.com/MariusYvard/matlab-free-vscode/blob/main/docs/version-066-r3.md)

La [publication 0.66.0 R3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52712409542) a été contrôlée en téléchargeant les six paquets publics. La 0.66.1 reste une livraison VSIX séparée. Installer un seul paquet adapté à la plateforme dans VS Code, de préférence dans un profil de recette isolé. Le paquet sans suffixe contient le moteur portable. Les cinq autres offrent le moteur natif avec repli WebAssembly.

## Bilan comparatif

Le P95 de la FFT complexe de 4 096 points baisse dans les cinq paires Apple Silicon sur chacune des deux longueurs de série. Sur 5 000 appels, les écarts appariés médians sont de −11,8 % au P50, −20,3 % au P95, −26,0 % au P99 et −28,0 % au P99,9. Sur 20 000 appels, ils atteignent −11,6 %, −20,1 %, −14,9 % et −17,7 %. Linux ARM64 gagne 14,1 % au P95 sur la série longue. Cette accélération concerne un signal complexe dont une seule entrée change à chaque commande.

Les pics Apple Silicon restent irréguliers. Sur les cinq séries courtes, les appels d’au moins 1 ms passent de 9 à 21 sur 25 000 et le maximum de 18,124 à 110,312 ms. Ce dernier survient au 49ᵉ appel mesuré de la campagne 3. Sur les cinq séries longues, les appels d’au moins 1 ms passent de 68 à 57 sur 100 000, ceux d’au moins 10 ms de cinq à deux. Le pic passe de 27,498 à 25,876 ms. Les conditions de virtualisation et d’ordonnancement ne sont pas isolées.

Les six scénarios du worker Windows améliorent leur P95. Les produits avec entrées reconstruites gagnent 47,5 % pour trois lignes modifiées et 36,9 % pour trois colonnes. Les P99 baissent respectivement de 41,6 % et 29,5 %. Leurs maxima absolus augmentent à 6,490 et 6,787 ms, contre 3,106 et 4,152 ms. Dans le profil instrumenté distinct de bands, le plus grand pic de la 0.66.1 dure 7 303 µs, dont 84 µs dans Rust, 4 457 µs dans l’intervalle IPC et 2 608 µs au décodage. En portable, le P99,9 des deux scénarios augmente de 165,3 % et 232,3 % sur des séries de 1 000 mesures. Il dépend des deux plus grands temps par série. Les plus grands pics portables instrumentés surviennent pendant l’aller vers le worker.

Sur les 108 séries suivies, 62 P95 baissent, 4 sont inchangés et 42 montent. La plus forte hausse médiane au P95 atteint 2,3 % pour trois lignes modifiées dans le moteur WebAssembly. Le P99 baisse sur 74 séries. Le maximum absolu baisse sur 55. Les gains médians et les pointes isolées restent deux critères distincts.

Dans VS Code sur Windows, le P95 du rendu du texte baisse de 8,4 % en natif et de 11,3 % en portable sur les 120 premiers lots après échauffement. Le P99 natif augmente de 22,5 %. Le plus grand pic natif de la 0.66.1 atteint 357,5 ms pour une commande de 1,2 ms. Les 40 lots suivants restent comptés séparément. La charge CPU médiane des profils de commandes varie d’environ 74 à 89 %. Sur les rotations liées, le P95 baisse de 2,3 % en natif et 2,4 % en portable dans VS Code. Le rendu Chromium à deux surfaces évolue de −1,4 % en natif et +0,3 % en portable. Le code de rendu reste celui de la R3.

## Modifications et limites

- **FFT ARM64.** Pour une transformée directe d’un vecteur complexe de 1 024, 2 048, 4 096 ou 8 192 points, le moteur réutilise les branches inchangées si la trace d’édition l’autorise. L’admission impose la comparaison bit à bit avec la FFT complète. La première admission coûte du calcul supplémentaire et peut retenir 224 Kio de données par session. Les entrées non finies et les changements sans preuve d’ascendance reviennent au calcul général.
- **Produits de matrices.** Les reconstructions issues du même état peuvent réutiliser un ancien tampon privé. Le moteur vérifie les indices des deux traces, y compris les cellules rétablies. Le panneau SIMD prend en charge les modifications d’un petit nombre de colonnes en plus des lignes, avec un seul panneau de 512 Kio maximum. Sur le poste Windows en profil de développement, la médiane des octets demandés pour la commande passe de 427 064 à 9 032 pour bands et de 261 336 à 9 032 pour columns055. Les 448 trames comparées sont identiques.
- **Intégration.** La première requête native part directement, les suivantes attendent dans l’ordre d’arrivée. La trame d’une source courte de même taille est réutilisable après acquittement. Les lectures fragmentées et les erreurs conservent leurs traitements. Le canal texte peut afficher plus tôt une sortie isolée après une période inactive. Le rafraîchissement du canal reste sous le contrôle de VS Code.
- **Objets MATLAB.** Cinq validateurs de bornes numériques dans les déclarations de propriétés. Le [projet d’exemple](https://github.com/MariusYvard/matlab-free-vscode/tree/c274debcaa33aa538dfaad1c0e9c7007b15725e0/examples/project066) montre le comportement des intervalles ouverts et fermés. Une borne doit être un littéral. Les fonctions de validation définies par l’utilisateur, les expressions générales et l’identité des messages d’erreur restent hors périmètre.

## Sources et paquets

Développement [93d8265](https://github.com/MariusYvard/matlab-free-vscode/commit/93d8265) · contrôle du signe du zéro imaginaire [c274debc](https://github.com/MariusYvard/matlab-free-vscode/commit/c274debcaa33aa538dfaad1c0e9c7007b15725e0) · compilation [52714586798](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52714586798) · MathWorks [52714586789](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52714586789).

Cinq campagnes appariées · [52717158651](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52717158651) · [52717164739](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52717164739) · [52717171275](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52717171275) · [52717177430](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52717177430) · [52717184548](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52717184548).

| Cible | Nom | SHA-256 |
| --- | ---: | ---: |
| wasm | matlab-free-vscode-0.66.1.vsix | adac9eecc08f3dd4ad8acf1922f21d1d98953dd0f978afdd67e77a8d62700f05 |
| win32-x64 | matlab-free-vscode-win32-x64-0.66.1.vsix | 607508060808a8d04917fe167d5076cd1b846783d9d530a20a368f0962c3ff2f |
| linux-x64 | matlab-free-vscode-linux-x64-0.66.1.vsix | 120c09d8bf714c776f940af55e9ab2f3b88c72a860e6446e8fce36ed0685a5e8 |
| linux-arm64 | matlab-free-vscode-linux-arm64-0.66.1.vsix | adab95e6135ce9a24de0c7b076f5d30451062ac1a814b3ef5ce164e6ed9c9b3e |
| darwin-x64 | matlab-free-vscode-darwin-x64-0.66.1.vsix | c4e09666ad66cd63ed0dd736e6687ea74c49d12f4a3e00150fb5973b45483c61 |
| darwin-arm64 | matlab-free-vscode-darwin-arm64-0.66.1.vsix | 44c5b41605d6085a4cb3d7a33085b9ea4ebfbc2eb2dc696836d24fc6709b8d60 |

## Preuves

- **Tests.** 579 tests Rust réussis, deux ignorés. La première tentative avait construit un zéro imaginaire positif pour un nombre négatif du script. Le test corrigé applique le signe moins aux deux composantes et garde la comparaison bit à bit. Les trois tests FFT sont aussi rejoués sur chacun des deux runners ARM64. Cinq suites natives de 228 tests Node et 225 tests portables avec trois exclusions. Les paquets extraits sous Node 26.15.1 passent 228 contrôles natifs Windows et 225 portables.
- **Interface.** VS Code 1.151.1 sous Windows, 25 installations isolées, douze parcours de commandes, douze de rotations et un Scope. Contrôle du moteur et des fichiers chargés. Les comparaisons de pixels utilisent Chromium isolé. Le rendu GPU des autres plateformes et la restitution NVDA restent à vérifier.
- **Références MathWorks.** Sur les quatre modes de la CI, les 412 sorties historiques correspondent, avec 95 978 éléments par mode. Les VSIX portable, natif Windows et automatique sont comparés séparément sur 97 sorties scientifiques de la 0.66, 72 sorties toolbox et 60 sorties library de la 0.65. Les 24 affectations de classes suivent les neuf acceptations et les quinze refus de MATLAB R2025b en natif Linux, Windows et WebAssembly.
- **Couverture.** 389 réponses positives aux sondes simples. Sur 13 827 expressions, 7 683 s’exécutent, dont 7 399 correspondent à MATLAB sur 240 noms et 7 329 couples nom-variante. Les 3 608 cas non exécutés, 2 536 doubles refus, 175 acceptations supplémentaires, 82 écarts de dimensions et 27 écarts de type restent visibles. Aucun changement de classement sur cette grille. Les contraintes de propriétés font l’objet d’un relevé distinct.
- **Modèles.** Rejeu du modèle vectoriel avec 363 valeurs exactes, et du réseau thermique avec 35 035 valeurs et 11 000 mesures énergétiques dérivées. Résidu maximal de 3,998155 × 10⁻⁸ J. Ces contrôles maintiennent le périmètre précédent. Les inventaires de composants et de projets joints sont des archives de la R2.
- **Reproduction.** Le dossier Verification de la livraison contient les 180 fichiers de campagnes dans measurements.zip, les profils VS Code, les références MATLAB, les contrôles d’ordre de la FFT sous Windows, les relevés des workers, les démonstrations et le code des sondes. Les résultats des mêmes machines sont appariés par campagne. Les maxima bruts sont conservés.
