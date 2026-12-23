# Comparatif fonctionnel · 23 décembre 2026

Les fiches publiques décrivent des usages. Aucune mesure chronométrée des trois extensions concurrentes ni installation comparative n’a été réalisée.

| Extension | Usage documenté | Évolution de MATLAB Free depuis la 0.60 |
|---|---|---|
| [Matlab in VSCode](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) | Pilotage de MATLAB par terminal ou moteur Python, exécution de sections et consultation des variables | L’exécution locale d’objets valeur couvre davantage de projets à plusieurs fichiers. Les classes handle et les bibliothèques propriétaires restent un motif de conserver MATLAB |
| [Matlab in VSCode Fixed](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode-fixed) | Exécution de lignes, cellules et fichiers avec MATLAB, inspection des variables et interruption | Les transformées cosinus et les fenêtres élargissent les calculs hors ligne. Une correspondance sur les cas vérifiés ne couvre pas une toolbox complète |
| [Matlab Code Run](https://marketplace.visualstudio.com/items?itemName=bramvanbilsen.matlab-code-run) | Exécution depuis VS Code avec sortie terminal et graphiques en fenêtre séparée | Les figures intégrées gagnent les ordonnées liées par groupe, les mesures exportées avec unités et une référence par voie dans le Scope |

Le choix dépend du modèle. Pour les deux réseaux instrumentés décrits dans le [guide de simulation](simulation-061.md), le lecteur local ouvre la structure physique et les sondes du SLX. Tester tout autre montage avec une référence avant d’utiliser ses résultats. Les bibliothèques externes, les composants arbitraires et la sémantique complète des objets nécessitent encore un environnement adapté.
