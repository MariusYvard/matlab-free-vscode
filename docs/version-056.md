# MATLAB Free 0.56.0 · qualification locale du 22 décembre 2026

[Résultats et protocole](performances-056.md) · [Rapport à ouvrir localement](performances-056.html) · [Séries brutes](benchmark-056.json) · [Matrice de compatibilité](compatibilite.md) · [Audit](architecture-056.md) · [Comparatif](comparatif-056.md)

Deux éditions installables ont été construites et vérifiées sur Windows. La version publique vérifiée reste la [0.55.0](https://marketplace.visualstudio.com/items?itemName=MariusYvard.matlab-free-vscode). Ce bilan concerne les sources locales 9ee6ed6, a99675c et f22fb04. Le workflow de publication est inchangé. Aucune publication 0.56 ni validation multiplateforme sur GitHub n’est établie.

## Essayer la version

Choisir **Extensions → Installer à partir d’un VSIX** dans un profil de test. L’édition Windows x64 inclut le moteur natif et la voie portable. Le VSIX universel embarque WebAssembly SIMD. Le réglage `matlabFree.engine` permet de choisir le mode automatique, natif ou portable. Les dépendances de compilation ne sont pas nécessaires pour exécuter ces exemples.

| Parcours | 0.55 | Apport vérifié en 0.56 | Limite |
|---|---|---|---|
| [Produits denses](matrices-056.md) | Une entrée variable à la fois | Lignes et colonnes simultanées, intersections recalculées, jusqu’à 16 lignes dispersées, conservation de la préparation du côté fixe | Matrices réelles finies admissibles. Seuil de 16 borné, optimum universel inconnu |
| [Spectres](fft-056.md) | Réemploi conditionnel des sorties | FFT réelle paire sur tampon libre, groupes de quatre séries sur axe non contigu | Un alias vivant empêche la réutilisation |
| [Latence](workers-056.md) | La session peut reconnaître un script fermé | Le worker reconnaît aussi la répétition exacte. Des trames de profilage mesurent la part Rust | Le gain de répétition ne se transpose pas à toute exécution |
| [Reprise](architecture-056.md) | Une restauration mixte pouvait quitter le natif | Opération 35 acceptée, compactage mixte, reprise après arrêt et refus du journal incomplet | Session vide pour restaurer, disque non chiffré, opération non acquittée incertaine |
| [Variables, classes et tests](donnees-056.md) | Pages de matrices, méthodes directes et cellules simples | Aller à une cellule au clavier, suivre les méthodes publiques héritées, lire des cellules imbriquées et des caractères, vérifier la longueur | Héritage simple pour la navigation. Pas d’instanciation générale de classdef |
| [Simulation](simulation-056.md) | Boucles discrètes à période commune | Deux cadences, résolution à chaque coïncidence, condensateurs parallèles compatibles et navigation par ports | Pas de solveur acausal universel ni de correspondance générale avec Simscape |

1. Exécuter `A=reshape(1:16384,128,128);` puis ouvrir A dans Variables. Aller à la ligne 128, colonne 128. La valeur attendue est 16 384. Modifier la valeur, puis annuler.
2. Ouvrir [project056](../examples/project056) à part. Dans [main056.m](../examples/project056/main056.m), utiliser F12 sur `convert`. La déclaration publique est dans la classe mère. Le constructeur de cette démonstration relève de la navigation.
3. Lancer les deux tests de [testLength056.m](../examples/tests/testLength056.m) dans le panneau Tests. Une matrice 2 × 3 a une longueur de 3 et six éléments.
4. Exécuter [multirate056.m](../examples/multirate056.m). Les deux périodes coïncident à 0, 0,6 et 1,2 s. Ouvrir aussi [parallel056.mdl](../examples/parallel056.mdl), examiner les connexions et comparer la trace à la [solution analytique](simulation-056.md).

## Paquets et empreintes SHA-256

| Édition | État observé | SHA-256 |
|---|---|---|
| Portable SIMD | VSIX local testé sur Windows | `cae9a888c97736cf8a7d3db0ebaf808cca117843cacb5d9f911a73ef49d4b779` |
| Windows x64 | VSIX local Rust GNU | `1bc94d78181d230ab0d8a139d02be05daa595f82759bb8934b8bb549b19b6ade` |
| Linux x64 | Compilation et mesures 0.56 en attente | — |
| Linux ARM64 | Compilation et mesures 0.56 en attente | — |
| macOS Intel x64 | Compilation et mesures 0.56 en attente | — |
| macOS Apple Silicon ARM64 | Compilation et mesures 0.56 en attente | — |

Aucune comparaison binaire avec une CI 0.56. Sur l’historique 0.55, les six empreintes des éditions de référence correspondent au reçu de publication. Les exécutions précédentes sont [la compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50848157625), [MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50848157355), [la première paire](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50850463647), [la deuxième](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50850682968), [la troisième](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50851389005) et [la publication](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50857822352). Ces six liens concernent exclusivement la 0.55.

## Qualification

| Vérification locale | Résultat et périmètre |
|---|---|
| Rust | 351 tests réussis, format vérifié et Clippy sans avertissement avec les dépendances verrouillées |
| Extension | TypeScript vérifié. 183 tests Node réussis sur le moteur Windows et 180 sur le portable, avec trois cas réservés au natif |
| Contrats | 36 identifiants Rust, tube et TypeScript concordent. 45 modules TypeScript, 90 liens et aucun cycle statique détecté |
| Paquets | Contrôle du manifeste et du contenu, démarrage du worker extrait, choix automatique et portable forcé. 45 scénarios de relais sur chaque moteur, erreur maximale 3,86 × 10⁻¹¹ |
| Références MATLAB | Rejeu des données R2025b Update 7 du lot 0.55 sur les trois modes des deux VSIX. 412 sorties sur 412, 95 978 valeurs par mode. Le [contrôle des seize scripts](../test/perf/verify056.py) porte sur 149 800 autres valeurs par mode et passage |
| Références indépendantes | 13 scripts NumPy et SciPy sur le CLI de développement, 19 302 valeurs. [Oracle spectral et matriciel](../test/perf/oracle056.cjs) sur les paquets finaux, 395 480 comparaisons par moteur. Erreur maximale 3,68 × 10⁻¹², écart relatif d’énergie inférieur à 7 × 10⁻¹⁶ |
| Données | Fichiers MATLAB historiques et cas HDF5 synthétiques, dont une fenêtre de trois doubles lue en 692 octets dans un fichier de 256 Mio. La génération du nouveau fichier MATLAB reste à exécuter |
| Hôte et interface | 20 installations des VSIX finaux et 6 de la 0.55 dans des profils VS Code distincts. Panneau Tests 24/24 en portable et 24/24 en natif. Variables en français et anglais, trois tests complémentaires par moteur, diagrammes avec adaptateur Playwright. Un échec du débogueur natif suivi de deux réussites sur profils neufs |
| Rapport autonome | 2 997 séries contrôlées dans Edge headless à 390, 768 et 1 440 px. Filtres, tris, courbes, valeurs JSON et colonnes CSV vérifiés. Régénération HTML identique sur ce poste |

Les corrections ont suivi deux alertes distinctes. La première suite de reprise a détecté une opération incorrecte après compactage numérique. La restauration numérique conserve désormais son opération historique. Les contrôles de colonnes ont ensuite motivé une deuxième construction des deux éditions. La comparaison du contenu décompressé avant et après le correctif des colonnes ne trouve de changement que dans les deux moteurs.

Le test de délai initial avec tube simulé valide un retard de 2,7 s et observe environ 5 s d’attente en cas de silence. La première recette a signalé deux avertissements intermittents après la fin du processus d’extension. Trois profils témoins sans l’extension ne suffisent pas à les attribuer à VS Code ou à MATLAB Free. [Détails et limites](architecture-056.md).

Le [workflow de comparaison](../.github/workflows/native-pairs.yml) est prêt à mesurer les cinq cibles natives, leur worker et le portable. Le [workflow numérique](../.github/workflows/numerical.yml) prévoit aussi les assertions de longueur et le nouveau fichier v7.3. Les références analytiques de la boucle et du circuit sont locales. Aucune nouvelle session MATLAB, Simulink ou Simscape n’a été exécutée pour ce bilan.

## Décisions de performance

Sur les trois passages isolés, les modifications de seize lignes réduisent le temps médian de 36,9 % en natif et 48,1 % en portable. Quand A et B changent ensemble, les baisses sont de 21,6 % et 35,1 %. Les trois bandes restent instables. Le [rapport de mesures](performances-056.md) donne les quatre premières campagnes, les contrôles isolés, les gains, les régressions et les maxima.

Le worker réutilise les réponses éligibles. Pour le produit 256 × 256 inchangé, la médiane des variations de P95 est de −72,7 % en natif et −65,0 % en portable. Avec une source renouvelée et instrumentée, elle est de −12,5 % et −4,2 %. Les sous-expressions peuvent encore utiliser leurs propres caches.

Dans VS Code, la section avec affichage présente un P95 portable de 25,15 ms contre 5,42 ms au premier passage. Les deux autres paires donnent 16,28 contre 13,83 puis 6,95 contre 13,60 ms. Le premier écart ne se reproduit pas avec la même amplitude. La médiane des écarts de P95 reste à +17,8 % en portable et −38,8 % en natif. Le natif atteint pourtant 137,0 ms sur une commande. Sur la section silencieuse, les P95 varient de +113,7 % en natif et +8,9 % en portable. La session pouvait déjà réutiliser sa réponse en 0.55. L’amélioration des temps du worker seul ne suffit pas à garantir la fluidité de l’éditeur.

Sur les trois contrôles isolés, 11 des 16 FFT vectorielles portables progressent en médiane et 15 au P95. En natif, les chiffres sont 6 et 7 sur 13 cas strictement comparables au binaire publié, puis 10 et 10 sur 16 à compilation GNU identique. Pour l’axe non contigu, la médiane baisse de 15,1 % en natif et 13,5 % en portable face aux binaires publiés. Le contrôle avec deux compilations GNU donne +0,8 % en médiane et −11,0 % au P95. La FFT complexe 4 096 prend 9,1 % de plus en natif et 4,2 % de plus en portable face aux éditions publiées. Pour le cas complexe 2 048 natif, les +20,1 % des quatre premières campagnes deviennent −3,0 % sur les trois autres. La charge et les conditions de compilation limitent l’interprétation.

Le test bit à bit a refusé quatre cas FFT face au binaire natif publié. Les deux compilations GNU concordent sur les cas comparés. Ces rejets restent inscrits dans les données brutes. Le gain de 16/16 face à MATLAB de la version précédente n’est pas requalifié ici.

## Couverture restante

Les [limites détaillées](compatibilite.md) s’appliquent toujours. En particulier, les objets handle et la surcharge générale, les tables et dates complètes, l’édition native de MLX et App Designer, le chargement de MEX et l’exécution de code protégé ne sont pas fournis. Les fonctions de contrôle et de traitement du signal restent des sous-ensembles. Le support MDL, SLX ou SSC n’implique ni conversion sans perte ni exécution des bibliothèques propriétaires. Aucun engagement temps réel. Aucun nouveau calcul GPU ou chemin AVX-512 imposé.

Le [comparatif documenté](comparatif-056.md) distingue les fonctions essayées et celles annoncées par les éditeurs. shinyypig reste mieux placé pour ouvrir directement dans MATLAB un projet utilisant des classes ou produits déjà installés. MATLAB Free réduit les manipulations pour parcourir les variables, les classes simples et les diagrammes hors ligne. Aucune mesure de vitesse concurrentielle ni étude indépendante des avis Marketplace.

## Six priorités proposées pour la 0.57

1. **Rendre les mesures comparables sur chaque machine.** Qualifier les cinq cibles natives, le portable et les trois paires GitHub. Archiver compilateur, options SIMD et empreintes. Garder les alertes sur les divergences FFT et documenter leur origine exacte.
2. **Réduire les latences des calculs changeants.** Relier chaque appel de l’hôte à ses trames, mesurer mémoire privée, GC et ordonnancement, comparer le mode automatique et les moteurs forcés sur les mêmes sessions. Contrôler aussi les arrêts AgentHost.
3. **Stabiliser les produits et les solveurs.** Déterminer le seuil de bascule par forme sur les matrices réellement changeantes, mesurer les appels sans cache, les coûts des copies et les cas à trois bandes, puis traiter les résolutions et la SVD variable.
4. **Fiabiliser les transformées.** Isoler les cas premiers, impairs, les sorties partagées et les axes multiples sur x64 et ARM64. Comparer les plans, les allocations et la précision avant de changer de bibliothèque.
5. **Ouvrir davantage de projets existants.** Couvrir les structures et matrices creuses v7.3 sur fichiers MATLAB, les références de méthodes, l’exécution des classes valeur simples et la reprise de leurs données. Valider sur des projets publics.
6. **Élargir la simulation vérifiée.** Ajouter une référence externe à deux cadences, des déphasages et réseaux RLC contraints. Contrôler la conservation d’énergie, les événements hors grille et le coût des simulations à horizon variable.
