# Les étapes d’une commande en 0.72

## Ce qui est mesuré

Une sonde Windows x64 locale reprend les fichiers Rust de [e171eed7](https://github.com/MariusYvard/matlab-free-vscode/commit/e171eed7f35ae8adb402ba71689fa1a278fc2f36). Le script segments.py extrait les sources de Git dans un répertoire indépendant et y insère des compteurs. Les paquets distribués ne comportent pas ces compteurs. Les durées de ce tableau ne sont donc pas des mesures de performance des VSIX.

Le test affecte à une variable le sinus d’une matrice 2 × 2. La matrice vient d’un littéral, d’une variable ou de la conversion de cette variable en single. Le suffixe parse ajoute un commentaire vide après le point-virgule pour forcer le chemin normal. Le suffixe repeat reprend une source identique, admissible au plan dans les deux premiers cas. La conversion d’une variable imbriquée reste interprétée. Une assertion contrôle le résultat complet à la fin de chaque bloc.

Chaque ligne utilise 11 sessions. Après 500 appels de chauffe, chaque session alterne l’ordre de deux blocs de 5 000 appels, compteurs actifs et inactifs dans le même exécutable. Le contrôle inactif conserve les branchements des sondes. La statistique présentée est la médiane des **moyennes par bloc**, en ns par commande. Elle diffère du P50 des appels individuels.

| Scénario | Sondes inactives | Actives | Écart relatif | Octets de réponse |
| --- | ---: | ---: | ---: | ---: |
| cast-parse | 2131 | 3314 | +55,5 % | 145 |
| cast-repeat | 2195 | 3355 | +52,8 % | 145 |
| dynamic-parse | 1678 | 2677 | +59,6 % | 145 |
| dynamic-repeat | 1404 | 2261 | +61,0 % | 145 |
| literal-parse | 1766 | 2680 | +51,8 % | 145 |
| literal-repeat | 1371 | 2188 | +59,6 % | 145 |

## Ventilation avec compteurs actifs

Les changements de portée imputent le temps à la portée la plus interne. Le temps de lecture de l’horloge et celui du changement de portée se répartissent entre étapes voisines. Un zéro peut signaler une étape absente ou trop brève. Chaque colonne a ses propres médianes. Ne pas les soustraire pour annoncer un gain.

| Étape | cast-parse | cast-repeat | dynamic-parse | dynamic-repeat | literal-parse | literal-repeat |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| frame | 438 | 440 | 438 | 440 | 433 | 437 |
| transaction | 161 | 162 | 161 | 160 | 164 | 165 |
| plan | 60 | 63 | 60 | 159 | 60 | 148 |
| lex | 174 | 182 | 139 | 0 | 201 | 0 |
| interpret | 493 | 544 | 498 | 280 | 497 | 282 |
| args | 438 | 438 | 173 | 0 | 251 | 0 |
| symbol | 70 | 71 | 70 | 75 | 0 | 0 |
| resolve | 343 | 344 | 168 | 164 | 172 | 164 |
| numeric | 401 | 398 | 429 | 482 | 379 | 463 |
| convert | 188 | 187 | 0 | 0 | 0 | 0 |
| assignment | 103 | 104 | 103 | 82 | 107 | 81 |
| commit | 145 | 145 | 145 | 145 | 146 | 146 |
| variables | 58 | 58 | 57 | 58 | 58 | 57 |
| serialize | 163 | 163 | 165 | 163 | 164 | 161 |

## Couverture des 22 postes demandés

| Poste | Observation | Limite |
| --- | --- | --- |
| 1 · Réception | frame, entrée et retour de Responses | Hors arrivée dans Node |
| 2 · Lexique | lex, création des jetons | Les plans chauds le sautent |
| 3 · Syntaxe | interpret, parcours et exécution hors sous-étapes | Le parseur évalue directement certaines expressions |
| 4 · AST | Ces commandes n’ont pas d’arbre complet matérialisé | Le plan contient la cible, la fonction et les arguments |
| 5 · Symboles | symbol, copie de la variable lue | Certaines vérifications de présence restent dans plan ou interpret |
| 6 · Fonctions | resolve, routage et préparation du retour | Comprend les vérifications de signature |
| 7 · Arguments | args pour le parseur, plan pour la clé et la préparation | La copie de littéraux y est comprise |
| 8 · Types | convert sur l’appel à single | Les conversions implicites restent dans leur opération |
| 9 · Allocations | [Compteur de requêtes et volumes](runtime-072.md) | Microbanc distinct en développement |
| 10 · Copies | Les données de la transaction et les arguments utilisent des clones | Le nombre d’octets réellement copiés reste inconnu |
| 11 · Noyau | numeric, appel trigonométrique et sa sortie | Comprend l’aiguillage du cache. Les quatre valeurs sont sous son seuil |
| 12 · Variables | assignment, insertion ou mise à jour | Sur le chemin préparé le contrôle du budget est inclus |
| 13 · Session | transaction et commit, clonage puis validation | Pas de panne simulée dans cette sonde |
| 14 · Résultats | variables, préparation des métadonnées | Une partie est produite à la demande lors de la sérialisation |
| 15 · Sérialisation | serialize, comparaison des variables et copie ou encodage JSON | Pas de figure ni de transfert MAT |
| 16 · Transport | [Canaux et mesures](performances-072.md), encodage et décodage | Mesures séparées sur les workers distribués |
| 17 · IPC | [Séries instrumentées](bandes-072.md), reste du trajet natif | Inclut attentes et copies |
| 18 · File | queue native | Pas de file native en WebAssembly |
| 19 · Threads | outbound et inbound | Incluent l’ordonnancement |
| 20 · TypeScript | Préparation et lecture de messages dans le worker | Pas de chronomètre isolant tous les traitements de l’extension |
| 21 · Intégration | [Profils Windows](interface-072.md), commande, section, reprises | Autres systèmes sans profil VS Code chronométré |
| 22 · Affichage | Dernier rappel de rendu et vues liées | Pas de capteur sur écran ni de mesure des photons |

## Reproduction

Depuis le dépôt contenant la révision indiquée, extraire segments-072.zip dans un répertoire séparé. Appeler Python sur segments.py, compiler le manifeste segments/core/Cargo.toml avec cargo build --locked --release --example segments puis rediriger la sortie UTF-8 du binaire segments vers segments/details.csv. Le ZIP contient les séries observées, les fichiers de sonde, les empreintes et le script de synthèse. Le fichier fetch.py lit revision.txt et ci.txt à côté du script.
