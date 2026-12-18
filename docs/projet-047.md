# Travailler avec plusieurs fichiers .m

Ouvrir une copie de [project047](../examples/project047) comme racine d’un espace de travail VS Code approuvé. Analyser le dossier avec **MATLAB: Analyser la compatibilité du dossier**. Le diagnostic de main047.m propose lib/calibrate047.m. Le fichier découvert reste hors du chemin de calcul.

Dans les paramètres de l’espace, chercher **matlabFree.sourceFolders** et ajouter **lib**. Si la racine ouverte est le dépôt complet, ajouter **examples/project047/lib** à la place. Relancer l’analyse puis exécuter main047.m. Le résultat attendu est 42.

| Dans l’éditeur | Résultat |
|---|---|
| F12 sur calibrate047 | Déclaration de la fonction dans lib |
| Maj + F12 | Appels et poignées de fonction dans les documents ouverts qui résolvent la même définition |
| Ctrl + Espace | Fonctions locales et noms des fichiers .m voisins ou configurés |
| Ctrl + Maj + Espace dans l’appel | Signature et paramètre actif, y compris avec appels imbriqués |

Les dossiers sont relatifs à la racine du dossier de travail qui contient le script. Le dossier du script est prioritaire, suivi de 16 dossiers explicites au maximum, dans l’ordre indiqué, puis de la bibliothèque activée. Le point désigne la racine. Les chemins absolus, les remontées, les liens symboliques détectés et les chemins de plus de 12 niveaux sont ignorés. Le moteur utilise ce même chemin pendant tout le calcul, y compris pour les dépendances des fonctions appelées. Redémarrer une session déjà chargée après modification des chemins pour écarter les définitions précédentes.

Seuls les projets locaux approuvés utilisent les dossiers supplémentaires. Aucun ajout automatique au chemin lors d’une analyse. Le diagnostic rapproche des noms de fichiers, sans prouver que le contenu est exécutable. Les répertoires ne sont pas ajoutés récursivement. Les règles complètes de MATLAB pour les packages, fonctions privées et classes restent hors périmètre.

La navigation reconnaît les déclarations usuelles, appels entre parenthèses et poignées simples. Elle ignore les commentaires et chaînes. La distinction entre indexation et appel reste heuristique. Une signature intégrée peut masquer celle d’un fichier homonyme. La recherche de références se limite à 1 000 résultats et à 8 millions de caractères de documents ouverts. Les suggestions de fichiers sont limitées à 256 entrées et examinent les 4 096 premiers éléments par répertoire. Les fichiers proposés peuvent être des scripts. L’analyse conserve les [limites de taille et de couverture](analyse-046.md).

[Tests unitaires](../extension/test/navigation.cjs) · [Scénario VS Code](../extension/test/host047.cjs) · [Débogage](debug-047.md) · [Tests de scripts](tests-047.md)

## Relecture des trois scripts publics

Les [trois sources et leurs empreintes Git](analyse-046.md) ont été contrôlées à nouveau le 18 décembre 2026, sans exécution ni chargement de leurs dépendances. Les 58 occurrences restantes sont des informations. Une baisse du nombre de diagnostics ne suffit pas à démontrer que le script tourne.

| Script | 0.46.0 | 0.47.0 | Exemples restant à vérifier |
|---|---:|---:|---|
| ex_matlab_basics.m | 17 | 13 | strcat, strsplit, legend, exportgraphics |
| Coax_CylinderCoords.m | 39 | 39 | CleanupSimPath, InitCylindricalFDTD |
| d19_DBTexample.m | 6 | 6 | staticDetectorGeo, headPhantom, Ax |

Le contrôle réutilise analyzeCompatibility avec le catalogue functions, sans autres noms de fonctions ou fichiers binaires. Les déclarations sont recherchées dans chaque script pris séparément.
