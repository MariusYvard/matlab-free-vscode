# MATLAB Free 0.54.0

[Mesures et données brutes](performances-054.md) · [Audit du dépôt](audit-architecture-054.md) · [Matrice de compatibilité](compatibilite.md)

## Six axes de travail

| Axe | Changement livré | Limite |
|---|---|---|
| Produit variable | Regroupement des lignes modifiées dans un panneau commun pour les petites mises à jour dispersées. | Jusqu’à huit lignes et quatre bandes sur ce chemin. Recalcul de secours. |
| FFT | Réutilisation du travail des transformées à pas non unitaire, lots contigus de longueurs impaires, retour au traitement en place de vecteurs impairs sur ARM64. | Le chemin optimisé par lots vise des longueurs de 257 à 32 768 sous le plafond de taille. Le gain varie selon l’architecture et la disposition. |
| Simulation et arrêt | Cas RK4 à un état, réemploi du résultat binaire autonome et interruption de l’attente des dépendances du projet. | Une lecture système déjà lancée peut se finir. Pas de préemption générale des boucles Rust synchrones. |
| Classes, tests et données | [Constructeurs et méthodes statiques](projet-054.md), [chaînes et mesures manquantes](types-054.md), [deux tests](../examples/tests/testMissing054.m). | L’exécution de classes arbitraires et la persistance des chaînes manquantes restent ouvertes. La sauvegarde manuelle numérique garde ses limites. |
| MAT v7.3 | [Aperçu et import sélectif des matrices complexes](mat-054.md) sous budgets séparés. | Ni objets HDF5 génériques ni édition complexe dans Variables. |
| Systèmes | [Retour dynamique multivariable](../test/parity/feedback054.m) sur modèles d’état compatibles, avec contrôle du système de fermeture. | Au plus 16 états cumulés. Aucun solveur général de réseaux physiques acausaux. |

Pour la simulation autonome, l’opération binaire 27 conserve au plus une réponse réussie. La clé compare la requête intégrale, limitée à 64 Kio pour ce cache. La réponse est limitée à 256 Kio et recopiée à la lecture. Une simulation à horizon changeant mesure donc un chemin différent de la répétition strictement identique. Ce mécanisme ne mémorise pas le résultat des scripts avec état.

## Comparaison avec shinyypig

La [fiche Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) décrit une session MATLAB et recommande le moteur Python sous Windows. Les signalements [#55](https://github.com/shinyypig/matlab-in-vscode/issues/55), [#54](https://github.com/shinyypig/matlab-in-vscode/issues/54) et [#52](https://github.com/shinyypig/matlab-in-vscode/issues/52) concernent l’inspection, l’encodage et la fonction variable_info. Ce sont des retours publics, sans reproduction locale chez le concurrent.

| Besoin | MATLAB Free 0.54 | shinyypig selon sa fiche | Suite, priorité et coût |
|---|---|---|---|
| Inspecter des données en local | Présent, session Rust et échanges binaires sans CSV intermédiaire dans le projet. Import complexe partiel. | Présent, vue détaillée et fichier temporaire matlabInVSCodeVariableInfo.csv. | Édition complexe, haute, moyen |
| Comprendre les classes | Partiel, navigation et complétion documentées ci-dessus. | Couverture de ces cas non établie sur la fiche. | Héritage et instances, haute, élevé |
| Exécuter un projet dépendant de toolboxes | Partiel, moteur autonome sans installation MATLAB. | Accès au MATLAB installé selon sa licence et ses composants. | Élargir la parité, haute, élevé |
| Tester une série avec absences | Cas TestCase intégrés au panneau Tests, sous-ensemble des types. | Intégration de ces cas au panneau non établie. | Persistance fidèle, haute, moyen |

L’avantage vérifiable concerne l’autonomie et l’absence de fichier d’inspection dans le dossier utilisateur. Aucune mesure comparative de vitesse avec l’extension concurrente n’a été effectuée. [Autres outils et critères de comparaison](comparatif-050.md).

## Preuves de livraison

- [Build 98689c5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50827318322). 335 tests Rust, 171 tests Node par cible native et 168 réussites plus 3 réservés au natif en portable. Les six empreintes des VSIX téléchargés correspondent aux sommes calculées par GitHub.
- [MATLAB R2025b Update 7 sur Linux](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50826687320). Les quatre parcours couvrent chacun 406 sorties et 91 569 éléments. Le commit de référence 965a83c précède une correction de tests et de collecte d’erreurs, sans changement du moteur distribué.
- [Contrôle de publication](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50829106485) sur 98689c5 avec publish=false. Vérification réussie, tâche publish ignorée. Aucune diffusion Marketplace.

Les premiers builds ont échoué sur deux hypothèses devenues fausses. [Le premier](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50825519842) attendait un refus du retour dynamique, [les deux](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50826468146) [suivants](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50826687497) utilisaient missing comme nom inconnu. Les contrôles vérifient désormais la réponse statique du bouclage, des entrées incompatibles et le numéro de ligne d’un identifiant effectivement inconnu, avec des tests positifs séparés. Les tests Rust de la CI poursuivent les suites après une erreur pour donner un bilan complet.

## Vérification sous Windows

Les VSIX portable et Windows x64 ont été installés dans des profils VS Code distincts, avec des copies vierges des projets. Playwright a constaté **22 tests réussis sur 22** dans chacun des deux panneaux Tests. La sauvegarde et la reprise de session ont aussi été contrôlées dans ces deux éditions. Ces parcours ne constituent pas une recette graphique macOS ou Linux.

La première campagne locale de comparaison des workers s’est interrompue après un repli vers WebAssembly dans une série native. L’assertion sur le moteur effectif a rejeté le passage. Le rejeu de parité avec sélection automatique a également signalé un démarrage natif impossible lors de la simulation de mfv_divider.slx. Les relectures explicites Windows x64 et portable des références MATLAB ont chacune réussi sur 406 sorties. Le délai de démarrage de [Native.open](../extension/src/Native.ts) est de 2,5 s. Un dépassement sous charge est plausible, sans preuve suffisante pour lui attribuer ces deux incidents.

Le second essai automatique sur une nouvelle copie hors du bac à sable a abouti, 406 sorties sur 406 et 91 569 éléments. Le changement de contexte interdit d’en déduire une correction du démarrage. Le contrôle complémentaire de navigation, de données et de tests a réussi dans chacune des deux éditions extraites, 55 cas sur 55. La recette VS Code a confirmé l’arrêt suivi de reprise, [la navigation de classes](projet-054.md) et la résolution de packages sur les deux éditions, le débogage avancé sur Windows natif et la modification des fichiers suivie de l’annulation du renommage F2 en portable.

Sous Edge headless, les vérifications en français et anglais sur les deux éditions ont atteint les assertions finales de Variables (tri, filtrage, pagination, édition, annulation et refus de données obsolètes) et de la fenêtre MAT (sélection, contrôle du doublon et SHA-256). Ces scripts ont tardé à se fermer et les processus de recette concernés ont dû être arrêtés après leurs journaux de succès. La fermeture propre n’est donc pas validée.

## Prochaines priorités proposées

1. Mesurer séparément la copie du cache et RK4 à horizon variable, limiter les copies lors des échecs de cache et vérifier les recalculs sur les six éditions.
2. Comparer les FFT 315, 997, 1025 et 2048 à données variables sur ARM et x64, puis adapter le choix du plan aux dimensions et aux strides.
3. Stabiliser les produits fixes et le P95 de SVD, tracer le démarrage natif et valider la continuité d’une session lors d’un repli sous charge.
4. Appliquer le [découpage proposé](audit-architecture-054.md), centraliser les règles de rejeu et versionner les charges binaires au-delà du registre des opérations.
5. Étendre l’inspection des classes et la persistance des données manquantes, puis qualifier les MAT avec références, cellules et structures imbriquées.
6. Valider des boucles dynamiques MIMO avec davantage de systèmes à temps discret et développer des contrôles de conservation sur des réseaux physiques couplés.
