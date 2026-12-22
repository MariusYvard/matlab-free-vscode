# Workers, mesures et reprise en 0.56

## Calcul et copie

[Repeat.ts](../extension/src/Repeat.ts) décrit les affectations fermées déjà admissibles côté hôte. Le [worker](../extension/src/worker.ts) peut maintenant répondre au deuxième appel `run` consécutif identique sans recalcul et sans répéter une écriture dans son journal. Il ne garde qu’une réponse courte et vérifie l’éligibilité à la première répétition. Il faut une chaîne de 512 caractères au plus, uniquement des affectations silencieuses, des opérandes écrits plus tôt dans la même source ou des fonctions numériques autorisées dont le nom n’est pas masqué. Le client reçoit une copie. Toute autre requête invalide cette entrée. Une restauration, une mutation externe par une autre commande ou un arrêt natif détecté obligent à revenir au chemin normal.

La distinction importe pour le [banc historique](../test/perf/compare046.cjs). Le worker brut de la 0.55 ne faisait pas cette vérification. La session interactive de l’extension pouvait déjà réutiliser sa dernière réponse. Un gain mesuré sur `run` fixe ne mesure donc ni une multiplication fraîche ni le gain de l’éditeur. Les requêtes de projet résolues, les projets avec graphiques, les simulations et les calculs avec `pass` variable ne relèvent pas de cette nouvelle voie.

## Décomposer les extrêmes

Depuis la racine, exécuter `node test/perf/tails056.cjs native ancien nouveau` sur deux répertoires extraits contenant `extension/out` et le manifeste. Pour le portable, employer `wasm` et les deux VSIX universels. [Le script](../test/perf/tails056.cjs) alterne AB et BA après 20 préchauffages. Chaque cas repart avec deux workers neufs. Les totaux utilisent 1 000 observations à chaud par version, en microsecondes arrondies. Les lectures de contrôle des matrices sont hors chronomètre. Le moteur est contrôlé au début et à la fin.

Les séries distinctes « profil » comportent 300 observations après préchauffage. Une affectation supplémentaire change la source à chaque requête pour forcer le passage dans Rust. Les caches des sous-expressions restent actifs. Les durées s’appuient sur les horloges monotones de Node et sur une durée locale Rust. Aucune soustraction de deux origines de temps de processus différents.

| Mesure | Frontières | Limite |
|---|---|---|
| Envoi | Début de l’appel Node jusqu’au gestionnaire de message | Inclut clonage et réveil |
| File | Entrée du gestionnaire jusqu’à la promesse native | Hors file de commandes de l’Extension Host |
| Préparation | Du début du traitement à la soumission par tubes ou à process | Inclut l’encodage et les copies d’entrée |
| Calcul | Rust handle côté natif, process côté WASM | Comprend la construction de la réponse Rust |
| IPC | Temps entre écriture et réception complète moins durée Rust | Inclut les attentes d’ordonnancement et la lecture, sans séparation noyau/utilisateur |
| Décodage | Fin du calcul portable ou réception des octets jusqu’au renvoi | Peut comprendre la conversion JSON |
| Retour | Renvoi du worker jusqu’au premier rappel du client | Inclut la livraison de message |
| Mémoire | RSS Node avant et après cinq produits, croissance WASM par requête | Hors mémoire privée du processus natif et GPU |

Les P95 des étapes ne s’additionnent pas. Corréler les valeurs au même indice pour examiner une pointe. Les données ne permettent pas d’attribuer causalement une pointe au GC, au planificateur du système ou à une contention CPU. Aucun filtrage d’extrêmes. Pas de nouveau SharedArrayBuffer, de seconde copie de session persistante ni de parallélisme spéculatif.

## Contrat et panne

Le protocole normal de [mfv-worker](../core/src/bin/mfv-worker.rs) commence par MFV1. Une requête comprend un numéro u32 et une longueur u32 little-endian, suivis du corps. La réponse commence par une longueur i32 signée, négative pour une erreur. Limites de 32 Mio en entrée, 1 Mio pour une séquence, 128 Mio pour la boîte à outils et 256 Mio en réception côté Node. Seul le profil détaillé demande `--profile-v2`. Le binaire répond MFV2 et préfixe chaque réponse de la durée du répartiteur en nanosecondes u64 little-endian. [Native.ts](../extension/src/Native.ts) accepte la fragmentation des en-têtes et du corps. Les consommateurs historiques conservent MFV1.

En 0.55, le répartiteur connaissait restoreCheckpoint mais la garde du tube refusait l’opération 35. Une restauration pouvait donc provoquer un repli. La 0.56 contrôle aussi la borne du lecteur dans [protocol.py](../test/protocol.py). Les trames tronquées, les numéros invalides, une restauration sur session non vide et la conservation du moteur sont éprouvés séparément.

L’attente initiale reste de cinq secondes. Un test utilise un tube simulé absent, retardé de 2,7 s puis silencieux. Le retard de 2,7 s passe alors que la limite historique de 2,5 s l’aurait refusé. Sur les deux suites finales, le tube simulé absent a été détecté en 0,99 et 1,64 ms. Le démarrage retardé a pris 2 707,01 et 2 708,24 ms. Le silence a coûté 5 005,46 et 5 012,14 ms. Il s’agit du test de la minuterie, pas du taux réel de panne. Le délai par requête native reste à 8,5 s.

Le journal natif rejoue seulement des opérations validées vers une nouvelle instance WASM. Le journal de [RustSession](../extension/src/RustSession.ts) protège la session interactive contre la perte du worker. À chaque seuil de 128 écritures éligibles, un point numérique conserve l’opération load et un point mixte MFVS0002 utilise restoreCheckpoint. La restauration repart dans un moteur vide et ignore la requête interrompue. Si le rejeu échoue, l’instance partielle est abandonnée. Si le journal est incomplet, la session refuse de continuer jusqu’au redémarrage explicite. Les fichiers de reprise explicite restent locaux et non chiffrés.

Limites restantes · une panne pendant une écriture non acquittée peut laisser son résultat indéterminé. Un rejeu de code dépendant d’un état non conservé ne garantit pas une reproduction exacte. Les API sans journal interactif n’ont pas cette protection. La récupération ne constitue pas un stockage durable de tout l’état de l’interpréteur.

## Relire les distributions

Ouvrir [le rapport](performances-056.html) dans un navigateur moderne avec `DecompressionStream`. Cliquer sur un scénario ou l’activer au clavier pour voir les deux séries ordonnées et les valeurs P50, P90, P95, P99 et maximale. La vue Archives est limitée aux versions 0.54 et 0.55. Les campagnes isolées ont été relancées après les tests sur ce poste. Les mesures historiques utilisent d’autres tailles de série et restent dans une vue distincte.

Depuis la racine du dépôt, `python test/perf/render056.py` régénère le fichier HTML à partir du JSON vérifié et du [modèle](../test/perf/report056.template.html). La [recette Playwright](../test/perf/report056.cjs) se lance avec `node test/perf/report056.cjs` lorsque Playwright est disponible. La variable facultative `MFV_CHROMIUM` choisit l’exécutable. Les données intégrées sont comparées aux séries du JSON, les filtres et tris sont contrôlés, et un exemple d’export vérifie les valeurs brutes JSON et chaque colonne CSV.
