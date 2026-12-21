# MATLAB Free 0.51.0 · guide et limites

## Arrêter et reprendre

Dans un éditeur MATLAB, exécuter `saved=[40 2];` puis lancer un calcul long qui modifie cette variable. Pendant son exécution, cliquer sur le bouton d’arrêt. La commande suivante `disp(sum(saved))` doit afficher 42 si la demande a été interrompue avant sa validation. Un calcul déjà terminé est conservé.

L’arrêt détache le worker actif et rejette sa réponse. Le prochain appel recrée la session à partir des entrées déjà validées. Une commande de projet conserve les sources résolues, sans relire les dépendances pour les rejouer. Les imports binaires sont copiés. Cette reprise s’ajoute à la restauration existante du worker natif. Elle peut coûter le temps de plusieurs calculs. Le processus Rust séparé peut finir l’opération déjà reçue avant de quitter. Une boucle locale de scalaires synchrone ne peut pas recevoir d’interruption.

- Les limites sont de 512 entrées et 16 Mio par session interactive, avec deux octets par unité UTF-16 pour le texte. Les autres allocations et le journal natif ne sont pas inclus dans ces chiffres. En cas de dépassement, l’arrêt manuel est refusé pour éviter de perdre l’espace de travail.
- Un chargement complet ou un `clear` isolé peut repartir sur un journal court. Aucun fichier de reprise n’est écrit. Fermer VS Code, redémarrer explicitement le moteur ou atteindre le délai de sécurité peut perdre l’état.
- Le mécanisme rejoue des commandes. Il ne garantit pas une copie identique des résultats non déterministes ni la reprise après une erreur du moteur pendant le rejeu. Les demandes suivantes déjà en file ne sont pas annulées. Le débogueur, les lots, les tests et les éditeurs de modèles conservent leurs contrôles distincts.

## Projets, types et tests

Dans une copie de [project049](../examples/project049), appliquer F2 à l’appel `gain049(6)` de main049.m. Le fichier privé du dossier parent et sa déclaration doivent changer ensemble. L’homonyme privé du package reste intact. Ouvrir puis enregistrer explicitement le fichier déplacé et le script, y compris après annulation. Les dossiers private ne sont plus proposés comme racines publiques de recherche. Les masquages ambigus, les méthodes de classes et les appels dynamiques restent des limites. Une fonction publique déjà chargée peut encore masquer une fonction privée à l’exécution.

- [Débogage et espions](debug-051.md). L’inspection ne permet aucune affectation.
- [Capteurs](../examples/sensors051.m). Les champs de getfield et setfield sont directs et la structure est scalaire. rmfield accepte un nom ou une cellule de noms. Les délimiteurs de extractBefore et extractAfter sont littéraux. Les vecteurs de caractères restent la représentation texte principale. Les tableaux string, les valeurs manquantes et l’ensemble des objets MATLAB restent incomplets.
- [Assertions de classe](../examples/tests/testTypes051.m). verifyClass et assertClass reconnaissent les noms littéraux double, logical, char, struct et cell. NotEqual cible les matrices 2D réelles finies non vides de même forme et de même type numérique ou logique, sans tolérance.
- [Fenêtres MAT](hdf-051.md). Le lecteur ne modifie pas le fichier et ne réalise pas d’import sélectif. Les réseaux physiques généraux, les nouveaux solveurs DAE et la compatibilité MIMO étendue restent à développer.

## Comparaison orientée usage

La [fiche de shinyypig](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) décrit une commande d’interruption du processus MATLAB et l’inspection via un CSV temporaire. MATLAB Free propose désormais l’arrêt avec reprise bornée, en complément des sections et de Maj+Entrée. Le moteur intégré permet de travailler hors ligne dans le périmètre de la [matrice de compatibilité](compatibilite.md). Le débogueur inspecte des tranches par protocole binaire et le lecteur MAT peut demander une fenêtre en fin de fichier sans créer de CSV. Le [comparatif précédent](comparatif-050.md) reste une référence historique. Il n’y a pas de mesure chronométrée contre shinyypig, ni d’équivalence avec le moteur MATLAB installé.

| Usage | [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) selon sa fiche | MATLAB Free 0.51.0 vérifié | Écart à traiter | Priorité et difficulté |
|---|---|---|---|---|
| Exécuter sans installation scientifique | Dépend de MATLAB | Oui, moteur embarqué sur le sous-ensemble décrit | Classes, toolboxes et compatibilité des projets réels | Haute, forte |
| Interrompre un calcul | Bouton d’arrêt du processus MATLAB | Partiel, rejet de la commande et rejeu des entrées en mémoire | Arrêt coopératif dans le noyau et reprise sans rejeu | Haute, forte |
| Voir une matrice | Vue du workspace et fichier CSV temporaire | Exploration binaire, tranches en lecture seule et pages MAT | Modifier des cellules avec annulation et contrôle du type | Haute, forte |
| Déboguer un script | Ouverture dans l’éditeur MATLAB proposée | Pile, espions et pas à pas dans VS Code sur les appels reconnus | Fonctions imbriquées et classes | Haute, forte |
| Exécuter une ligne ou section | Maj+Entrée et Ctrl ou Cmd+Entrée | Oui, raccourci de section optionnel depuis la 0.50 | Continuer sur les blocs et lignes de continuation | Moyenne, moyenne |
| Changer le répertoire MATLAB | Action annoncée | Pas de commande équivalente générale | Résolution complète des chemins et imports | Haute, forte |

Ce comparatif du 21 décembre 2026 porte sur les usages documentés. Une fonction absente de la fiche concurrente reste indéterminée. Aucune donnée de vitesse ou de satisfaction relative n’a été déduite des installations.

## Vérifications du 21 décembre 2026

- [Build du code livré 5a4af56](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50787219677). Les six VSIX ont été contrôlés par SHA-256. Les 320 tests Rust passent. La suite intégrée compte 145 réussites par plateforme native, 142 réussites et trois cas natifs ignorés en WebAssembly. Le premier build avait révélé une incompatibilité du résolveur privé avec les URI de fichier du banc de tests. La correction est incluse. [Contrôle Marketplace](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50788853874) avec publish=false, publication ignorée.
- [MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50787219664). Les quatre modes Linux puis les trois rejeux locaux Windows, portable, natif et automatique, donnent chacun 383 sorties conformes sur 89 393 valeurs. La [nouvelle classe](../examples/tests/testTypes051.m) passe aussi dans MATLAB. Les scénarios Simulink et Simscape existants restent limités. [Mesures et régressions](performances-051.md).
- VS Code 1.151.1 sur Windows, profils isolés et copies neuves. Après installation des éditions Windows et portable, Playwright a constaté 15 tests réussis sur 15 dans chaque panneau Tests. Les installations graphiques Linux et macOS n’ont pas été essayées ici.
- Sur les deux éditions, la commande d’arrêt pendant une boucle de FFT de longueur 16 384 a rétabli la somme 42 à la demande suivante. Une première tentative sur une courte boucle scalaire n’avait rien interrompu. Le chemin local synchrone ne cède pas la main. Le refus au-delà du budget et le retour après clear ont été vérifiés séparément sur les workers extraits.
- Le débogueur du VSIX Windows a retourné `[2; 4]` pour `A(:,2)`, accepté les conditions indexées et permis le pas à pas privé. Sur le portable, le renommage privé via le fournisseur F2, la sauvegarde, l’absence de changement de l’homonyme et l’annulation sur disque ont été contrôlés dans une copie temporaire.
- Les [pages MAT](hdf-051.md) et les deux exports JSON du rapport ont été vérifiés par Playwright, avec contrôle du rapport à 390 pixels de large.
