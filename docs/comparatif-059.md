# Quel outil choisir pour analyser une réponse dans VS Code ?

Cette [comparaison du 22 décembre 2026](comparatif-058.md) donne les versions, les sources et les limites du relevé Marketplace. Les constats ci-dessous reprennent les parcours annoncés par les éditeurs et les essais de MATLAB Free 0.59.0. Les extensions tierces n’ont pas été installées pour cette mesure.

| Besoin | Parcours concurrent documenté | Évolution de MATLAB Free depuis la 0.58 |
|---|---|---|
| Réexécuter une cellule et observer les variables | [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) propose l’exécution dans MATLAB et l’inspection via un CSV temporaire. | Pour certaines sections autonomes, la session locale réutilise la réponse et renvoie le texte à chaque appel. Le panneau regroupe les rafraîchissements proches. |
| Inspecter un projet Windows | [Fixed](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) annonce des corrections Windows sur les fichiers auxiliaires et la lecture du CSV. | Les statistiques de matrices creuses se calculent dans le lecteur MAT. Les essais de navigation couvrent neuf sources de deux projets tiers, sans exécuter ces bibliothèques. |
| Lancer un fichier et observer ses figures | [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) affiche les graphes dans une fenêtre séparée. | Dans VS Code, on peut désormais suivre deux courbes au même X, rappeler un cadrage 3D et confronter deux réponses temporelles dans le Scope. |
| Utiliser les fonctions et produits installés | [MATLAB par MathWorks](https://marketplace.visualstudio.com/items?itemName=MathWorks.language-matlab) s’appuie sur MATLAB pour l’exécution. | Les [références numériques](performances-059.md) étendent la couverture à des horloges et à des réseaux précis. Un projet faisant appel à une toolbox ou à des blocs non pris en charge nécessite toujours son environnement d’origine. |

## Un essai reproductible

1. Relever le moteur, ses licences, le système, les versions et les fichiers temporaires créés dans un profil vierge par extension.
2. Exécuter [compare059.m](../examples/compare059.m) puis noter comment retrouver la vitesse au maximum de déplacement. Vérifier les coordonnées lues quand les grilles ne coïncident pas.
3. Répéter une section avec affichage, modifier une entrée puis interrompre et reprendre. Relever séparément la durée de commande, l’apparition du dernier résultat et la conservation des données.
4. Dans MATLAB Free, comparer les [deux simulations](version-059.md#superposer-les-réponses-de-deux-solveurs). Avec MATLAB, vérifier au préalable la disponibilité de Simulink et le format du modèle.

Les durées publiées comparent deux versions de MATLAB Free et quelques scripts de référence MATLAB. Elles ne classent pas les extensions concurrentes. L’intérêt de la 0.59 pour ce parcours est de pouvoir comparer les résultats dans l’éditeur hors ligne. La fidélité de l’exécution aux produits MathWorks reste à établir projet par projet.
