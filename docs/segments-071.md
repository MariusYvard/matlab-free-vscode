# Les étapes d’une commande en 0.71

## Ce qui est mesuré

Une sonde Windows x64 locale reprend les fichiers Rust de [40516744](https://github.com/MariusYvard/matlab-free-vscode/commit/405167443007f682e1f75a0e4e4009d585743a19). Le script segments.py extrait les sources de Git dans un répertoire indépendant et y insère des compteurs. Les paquets distribués ne comportent pas ces compteurs. Les durées de ce tableau ne sont donc pas des mesures de performance des VSIX.

Le test affecte à une variable le sinus d’une matrice 2 × 2. La matrice vient d’un littéral, d’une variable ou de la conversion de cette variable en single. Le suffixe parse ajoute un commentaire vide après le point-virgule pour forcer le chemin normal. Le suffixe repeat reprend une source identique, admissible au plan dans les deux premiers cas. La conversion d’une variable imbriquée reste interprétée. Une assertion contrôle le résultat complet à la fin de chaque bloc.

Chaque ligne utilise 11 sessions. Après 500 appels de chauffe, chaque session alterne l’ordre de deux blocs de 5 000 appels, compteurs actifs et inactifs dans le même exécutable. Le contrôle inactif conserve les branchements des sondes. La statistique présentée est la médiane des **moyennes par bloc**, en ns par commande. Elle diffère du P50 des appels individuels.

| Scénario | Sondes inactives | Actives | Écart relatif | Octets de réponse |
| --- | ---: | ---: | ---: | ---: |
| cast-parse | 3283 | 5407 | +64,7 % | 145 |
| cast-repeat | 4159 | 5783 | +39,1 % | 145 |
| dynamic-parse | 2657 | 4831 | +81,8 % | 145 |
| dynamic-repeat | 2201 | 3666 | +66,6 % | 145 |
| literal-parse | 2816 | 4716 | +67,5 % | 145 |
| literal-repeat | 2199 | 3431 | +56,0 % | 145 |

## Ventilation avec compteurs actifs

Les changements de portée imputent le temps à la portée la plus interne. Le temps de lecture de l’horloge et celui du changement de portée se répartissent entre étapes voisines. Un zéro peut signaler une étape absente ou trop brève. Chaque colonne a ses propres médianes. Ne pas les soustraire pour annoncer un gain.

| Étape | cast-parse | cast-repeat | dynamic-parse | dynamic-repeat | literal-parse | literal-repeat |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| frame | 463 | 516 | 493 | 526 | 469 | 514 |
| transaction | 230 | 219 | 214 | 222 | 206 | 229 |
| plan | 74 | 84 | 75 | 221 | 74 | 220 |
| lex | 235 | 248 | 203 | 0 | 275 | 0 |
| interpret | 721 | 832 | 723 | 363 | 729 | 393 |
| args | 635 | 636 | 239 | 0 | 396 | 0 |
| symbol | 89 | 92 | 94 | 105 | 0 | 0 |
| resolve | 483 | 508 | 257 | 245 | 253 | 246 |
| numeric | 633 | 635 | 675 | 823 | 588 | 712 |
| convert | 291 | 282 | 0 | 0 | 0 | 0 |
| assignment | 136 | 146 | 141 | 117 | 133 | 116 |
| commit | 195 | 203 | 194 | 204 | 189 | 198 |
| variables | 71 | 73 | 74 | 77 | 70 | 76 |
| serialize | 506 | 508 | 484 | 464 | 473 | 489 |

Le travail lexical disparaît quand les plans sont actifs sur les littéraux ou sur la variable directe. Avec la conversion imbriquée, il reste présent. Le temps de cette dernière commande croît dans le contrôle sans commentaire. La source et la charge changent entre blocs, et cet essai ne permet pas de déduire une pénalité générale de la préparation. Les sondes actives augmentent la durée observée de 39,1 à 81,8 %. Leurs temps servent à localiser les étapes exécutées.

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
| 9 · Allocations | [Compteur de requêtes et volumes](runtime-071.md) | Microbanc distinct en développement |
| 10 · Copies | Les données de la transaction et les arguments utilisent des clones | Le nombre d’octets réellement copiés reste inconnu |
| 11 · Noyau | numeric, appel trigonométrique et sa sortie | Comprend l’aiguillage du cache. Les quatre valeurs sont sous son seuil |
| 12 · Variables | assignment, insertion ou mise à jour | Sur le chemin préparé le contrôle du budget est inclus |
| 13 · Session | transaction et commit, clonage puis validation | Pas de panne simulée dans cette sonde |
| 14 · Résultats | variables, préparation des métadonnées | Une partie est produite à la demande lors de la sérialisation |
| 15 · Sérialisation | serialize, écriture JSON dans le tampon | Pas de figure ni de transfert MAT |
| 16 · Transport | [Canaux et mesures](performances-071.md), encodage et décodage | Mesures séparées sur les workers distribués |
| 17 · IPC | [Séries instrumentées](bandes-071.md), reste du trajet natif | Inclut attentes et copies |
| 18 · File | queue native | Pas de file native en WebAssembly |
| 19 · Threads | outbound et inbound | Incluent l’ordonnancement |
| 20 · TypeScript | Préparation et lecture de messages dans le worker | Pas de chronomètre isolant tous les traitements de l’extension |
| 21 · Intégration | [Profils Windows](interface-071.md), commande, section, reprises | Autres systèmes sans profil VS Code chronométré |
| 22 · Affichage | Dernier rappel de rendu et vues liées | Pas de capteur sur écran ni de mesure des photons |

## Reproduction

Depuis le dépôt contenant la révision indiquée, extraire segments-071.zip dans un répertoire séparé. Appeler Python sur segments.py, compiler le manifeste segments/core/Cargo.toml avec cargo build --locked --release --example segments puis rediriger la sortie UTF-8 du binaire segments vers segments/details.csv. Le ZIP contient les séries observées, les fichiers de sonde, les empreintes et le script de synthèse. Le fichier fetch.py lit revision.txt et ci.txt à côté du script.
