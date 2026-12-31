# Interface et vérification des paquets 0.72.0 sous Windows

La version [testée](https://github.com/MariusYvard/matlab-free-vscode/commit/e171eed7f35ae8adb402ba71689fa1a278fc2f36) a été installée avec les VSIX Windows x64 et portable. VS Code 1.151.1 a utilisé des dossiers de données et d’extensions isolés, en alternance avec les paquets 0.71.0. Les contrôles relisent les empreintes des fichiers installés et le moteur annoncé. Les profils de recette ne partagent pas les données de l’éditeur quotidien.

## Contrôles effectués

- Node v26.15.1 sur les fichiers extraits. 254 tests natifs et 251 portables réussis, avec 3 tests spécifiques ignorés en portable. Aucun échec dans les deux suites finales.
- Les 25 profils comprennent 12 parcours chronométrés, 12 parcours scientifiques avec rotation et un contrôle Scope portable. Les deux versions sont représentées, avec 13 profils pour la 0.72.0 et 12 pour la 0.71.0.
- Sept profils de la nouvelle version exercent les scripts scientifiques, le décodage de télémétrie, les projets et les modèles. Le modèle multirate produit trois signaux de 65 échantillons et le circuit à alimentation sinusoïdale seize voies de 1 001 échantillons. Le Scope contrôle les noms, les liens du diagramme et un intervalle de deux points. Les références scientifiques sont évaluées séparément.
- Les sept profils candidats ouvrent aussi le script main072.m avec ses trois classes et sa fonction auxiliaire sur disque. Le contrôle vérifie les valeurs 3, 8, 15, 3, 15, 31 dans la sortie puis dans result072. Les modèles sim072 et joule072 exposent respectivement quatre voies de 33 échantillons et trois voies de 1 001 échantillons.
- Pour le [projet sur disque](../examples/project072/main072.m), les sept profils utilisent les commandes openFile et runFile de l’extension installée dans VS Code. Le contrôle vérifie le chemin de l’éditeur actif, la réponse retournée par la commande et la persistance du résultat dans un second fichier. Les [30 contrôles du résolveur](objets-072.md) utilisent un adaptateur local pour les fichiers et les workers des six paquets. Seules les éditions Windows x64 et portable sont ouvertes ici dans VS Code. Les commandes sont automatisées. La lecture visuelle du texte par un opérateur reste hors de ce contrôle.
- Le déplacement au clavier du curseur B confirme que le retard passe de 0 à 6 entre le départ et 1,5 s. L’événement vaut 1 aux points de 1,5 et 1,875 s, puis 0 à 2 s. Sur le circuit thermique, le contrôle lit 300 K, environ 2,66642 A et 6,85 W au départ. Les relevés du Scope sont enregistrés pour chaque profil dans sim072-readings.json et joule072-readings.json.
- Ces sept profils contrôlent aussi une sélection isolée par une assertion volontairement fausse sur une autre ligne, la sauvegarde et restauration après redémarrage du moteur, une interruption en cours de calcul et la reprise de la valeur précédente. Une session de l’API publique enregistre puis recharge une matrice MAT en mémoire. La commande de dialogue de sauvegarde sur disque n’est pas exercée par cette sonde.
- Deux profils supplémentaires vérifient la reprise avec un moteur explicite, natif ou portable. Une première ouverture en 0.71.0 enregistre une matrice et un scalaire avec la commande de sauvegarde de session. Après fermeture, une seconde ouverture en 0.72.0 du même espace restaure ces deux variables. Le raccourci de section, modifié dans les préférences utilisateur du profil, est conservé. Chaque version a son propre dossier d’extensions. Le test vérifie la reprise de session, sans reproduire une mise à niveau par le Marketplace.
- Deux sessions indépendantes par ouverture contrôlent aussi le mode automatique. Les deux éditions utilisent WASM pour une petite addition. Pour mtimes, le paquet Windows x64 choisit le natif et le portable utilise WASM. Le réglage initial est rétabli après ces sondes.
- Dans ces deux profils, le script écrit sur disque les données MAT de l’API, puis la nouvelle version recharge la matrice 2 × 3. Le contrôle observe dans VS Code les six cellules de la matrice restaurée, filtre les variables, modifie la cellule (2, 3) de 8 à 45 puis annule. Le script relit la valeur 8. La console interactive autonome ne fait pas partie du parcours.

## Temps observés dans VS Code

Médianes des trois percentiles par version, en millisecondes. Les colonnes vont de la 0.71.0 à la 0.72.0. Les commandes de section utilisent une matrice 128 × 128 avec deux séries de 1 000 observations par profil après 20 échauffements. Les 24 000 durées de commandes sont distinctes des 1 980 lots de mises à jour de la sortie.

| Moteur | Étape | P50 | P95 | Variation P95 | P99 |
|---|---|---:|---:|---:|---:|
| Natif | Section fixe | 0,339 → 0,397 | 0,836 → 1,876 | +124,4 % | 4,354 → 9,582 |
| Natif | Section répétée avec affichage | 0,345 → 0,359 | 1,008 → 0,871 | -13,6 % | 2,569 → 3,547 |
| Natif | Texte visible dans le DOM | 21,826 → 20,700 | 40,320 → 32,962 | -18,2 % | 44,896 → 43,644 |
| Natif | Deux rappels de rendu | 32,655 → 32,287 | 51,921 → 45,161 | -13,0 % | 57,796 → 55,345 |
| Natif | Rotation liée au premier rappel | 10,300 → 10,050 | 16,510 → 16,110 | -2,4 % | 19,082 → 17,372 |
| Portable | Section fixe | 0,360 → 0,339 | 1,759 → 0,764 | -56,6 % | 15,441 → 16,968 |
| Portable | Section répétée avec affichage | 0,353 → 0,330 | 0,886 → 0,815 | -8,1 % | 4,835 → 1,475 |
| Portable | Texte visible dans le DOM | 26,126 → 19,943 | 48,536 → 33,285 | -31,4 % | 59,024 → 42,967 |
| Portable | Deux rappels de rendu | 37,479 → 31,133 | 60,715 → 45,229 | -25,5 % | 68,512 → 57,441 |
| Portable | Rotation liée au premier rappel | 10,100 → 10,100 | 16,705 → 15,010 | -10,1 % | 18,343 → 17,930 |

Les 25 processus hôtes d’extensions ont signalé un code de sortie 0.

Au moment de la mesure de l’appel activate, l’extension était déjà active dans 12 des 12 profils de commande. Les durées enregistrées pour ces appels ne mesurent donc pas le démarrage à froid.

### Décomposition instrumentée des commandes

Chaque profil de commande a terminé les deux séries historiques et les lots avant de redémarrer le moteur et d’activer le canal de diagnostic. Quatre séries supplémentaires de 500 observations suivent chacune 100 commandes de chauffe, soit 24 000 durées instrumentées et 4 800 échauffements. Elles sont conservées séparément des mesures historiques. Les deux versions peuvent reprendre une réponse déjà validée pour le produit 128 × 128. La version 0.72 reconnaît également la matrice littérale du dernier cas.

Médianes des trois P50 par étape, en microsecondes. L’entrée va du lancement de la commande à RustTools.run. Le traitement du projet inclut l’attente dans la file et le worker quand il est sollicité. La présentation prépare la sortie ou la place en mémoire tampon. Le retour se termine à la résolution de executeCommand. Les médianes de ces étapes ne sont pas additives. Les mesures de visibilité dans le DOM restent celles des lots historiques.

| Moteur | Version | Cas | Total | Entrée | Ouverture | Projet | Présentation | Retour | P95 total |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| Natif | 0.71.0 | Section fixe | 366,0 | 176,8 | 0,8 | 9,2 | 2,7 | 168,6 | 792,1 |
| Natif | 0.72.0 | Section fixe | 312,4 | 150,8 | 0,9 | 7,4 | 3,5 | 145,9 | 776,6 |
| Natif | 0.71.0 | Section affichée | 354,8 | 174,6 | 1,3 | 8,3 | 2,6 | 166,2 | 888,6 |
| Natif | 0.72.0 | Section affichée | 325,0 | 157,2 | 1,2 | 7,4 | 2,5 | 148,8 | 748,3 |
| Natif | 0.71.0 | Sélection affichée | 312,8 | 150,8 | 1,0 | 6,9 | 2,0 | 147,3 | 802,4 |
| Natif | 0.72.0 | Sélection affichée | 316,8 | 157,8 | 1,0 | 8,1 | 2,2 | 146,2 | 832,6 |
| Natif | 0.71.0 | Sinus de matrice | 850,0 | 251,9 | 1,3 | 300,4 | 2,8 | 263,7 | 2242,1 |
| Natif | 0.72.0 | Sinus de matrice | 320,0 | 152,9 | 1,0 | 8,4 | 3,5 | 150,5 | 1817,3 |
| Portable | 0.71.0 | Section fixe | 355,6 | 168,7 | 0,9 | 8,7 | 2,7 | 160,0 | 819,9 |
| Portable | 0.72.0 | Section fixe | 497,6 | 233,6 | 1,2 | 11,6 | 5,3 | 215,8 | 1162,2 |
| Portable | 0.71.0 | Section affichée | 320,2 | 157,0 | 1,1 | 7,9 | 2,0 | 148,3 | 829,9 |
| Portable | 0.72.0 | Section affichée | 469,3 | 224,7 | 1,7 | 11,1 | 3,6 | 205,6 | 1741,6 |
| Portable | 0.71.0 | Sélection affichée | 340,8 | 162,8 | 1,1 | 8,8 | 2,0 | 155,0 | 1410,9 |
| Portable | 0.72.0 | Sélection affichée | 395,5 | 187,3 | 1,2 | 9,4 | 2,4 | 173,2 | 1167,4 |
| Portable | 0.71.0 | Sinus de matrice | 788,5 | 244,1 | 1,4 | 266,0 | 3,4 | 252,5 | 2092,5 |
| Portable | 0.72.0 | Sinus de matrice | 490,9 | 230,2 | 1,2 | 11,9 | 4,7 | 216,1 | 1793,8 |

Le fichier host/stages072.json conserve les percentiles et l’étape dominante pour les cinq commandes les plus lentes de chaque série. Cette étape désigne le plus long intervalle observé et ne donne pas une preuve de cause.

Pour les sections fixes, les comptes suivants répartissent les 15 commandes instrumentées les plus lentes de chaque groupe, cinq par profil. Les séries historiques de 1 000 commandes restent séparées. La dernière colonne donne la médiane des trois P99 instrumentés, en microsecondes.

| Moteur | Version | Cas | Entrée | Ouverture | Projet | Présentation | Retour | P99 total |
|---|---|---|---:|---:|---:|---:|---:|---:|
| Natif | 0.71.0 | Section fixe | 9 | 0 | 0 | 0 | 6 | 2170,8 |
| Natif | 0.72.0 | Section fixe | 4 | 0 | 0 | 0 | 11 | 4789,4 |
| Natif | 0.71.0 | Section affichée | 6 | 0 | 0 | 0 | 9 | 2254,9 |
| Natif | 0.72.0 | Section affichée | 7 | 0 | 0 | 0 | 8 | 2005,2 |
| Portable | 0.71.0 | Section fixe | 8 | 1 | 0 | 0 | 6 | 7007,8 |
| Portable | 0.72.0 | Section fixe | 9 | 0 | 0 | 0 | 6 | 2296,1 |
| Portable | 0.71.0 | Section affichée | 6 | 0 | 1 | 0 | 8 | 3401,6 |
| Portable | 0.72.0 | Section affichée | 7 | 0 | 0 | 0 | 8 | 2961,6 |

### Dispersion des mesures

Chaque colonne rapproche les deux versions au même passage. Les valeurs sont les variations du percentile de la 0.72.0 par rapport à la 0.71.0. La médiane des percentiles indiquée plus haut est calculée séparément pour chaque version avant d’en prendre le rapport.

| Moteur | Étape | Percentile | Passage 1 | Passage 2 | Passage 3 |
|---|---|---:|---:|---:|
| Natif | Section fixe | P95 | +75,6 % | +15,9 % | +124,4 % |
| Natif | Section fixe | P99 | +25,1 % | +412,0 % | +55,1 % |
| Natif | Section avec affichage | P95 | -63,2 % | +23,1 % | +13,9 % |
| Natif | Section avec affichage | P99 | -82,2 % | +175,0 % | +223,4 % |
| Natif | Deux rappels de rendu | P95 | +5,2 % | -10,6 % | -20,9 % |
| Natif | Deux rappels de rendu | P99 | +22,0 % | -2,6 % | -25,7 % |
| Portable | Section fixe | P95 | +180,5 % | -57,9 % | -7,4 % |
| Portable | Section fixe | P99 | +7,0 % | -56,2 % | +10,8 % |
| Portable | Section avec affichage | P95 | -8,1 % | +2,6 % | -81,8 % |
| Portable | Section avec affichage | P99 | -69,5 % | -13,4 % | -83,4 % |
| Portable | Deux rappels de rendu | P95 | -18,2 % | -31,1 % | -28,0 % |
| Portable | Deux rappels de rendu | P99 | -5,6 % | -16,2 % | -32,2 % |

La charge médiane du système par profil allait de 85,5 % à 100,0 %. Le minimum de mémoire disponible échantillonné toutes les deux secondes pendant ces parcours était de 6859 Mio. Les 3 passages et les compteurs globaux ne permettent pas d’en attribuer la cause au moteur, au ramasse-miettes ou à une attente du système.

Le fichier host/commandes.json conserve la dispersion, les dépassements de seuil et les percentiles de chaque série. Le P99,9 d’une série de 1 000 observations est voisin de l’avant-dernière durée triée. Il ne permet pas de déduire une fréquence fiable de survenue des pointes. Les maxima suivants couvrent les trois profils par moteur et par version.

| Moteur | Version | Étape | Maximum (ms) | > 5 ms sur 3 000 | > 16 ms sur 3 000 |
|---|---|---|---:|---:|---:|
| Natif | 0.71.0 | Section fixe | 29,243 | 34 | 5 |
| Natif | 0.72.0 | Section fixe | 73,061 | 70 | 15 |
| Natif | 0.71.0 | Avec affichage | 71,924 | 37 | 9 |
| Natif | 0.72.0 | Avec affichage | 40,246 | 25 | 4 |
| Portable | 0.71.0 | Section fixe | 77,895 | 85 | 22 |
| Portable | 0.72.0 | Section fixe | 56,455 | 94 | 24 |
| Portable | 0.71.0 | Avec affichage | 141,772 | 58 | 23 |
| Portable | 0.72.0 | Avec affichage | 35,478 | 19 | 4 |

Les deux sections fixes, y compris celle notée recalc dans les données historiques, peuvent réutiliser une réponse validée. La valeur affichée est contrôlée, sans exiger une nouvelle multiplication à chaque commande. Les mesures du DOM partent de la dernière commande du lot. Cinq lots de chauffe sont suivis de 120 observations puis de 40 observations tardives conservées à part. La rotation porte sur 120 gestes par profil et deux surfaces liées. Les P99 sur 120 observations sont descriptifs. Les rappels d’animation donnent un repère de rendu, sans mesurer la lumière émise par la dalle. Le lancement VS Code désactive l’accélération GPU. Les performances GPU physiques, la lecture humaine sous NVDA et les autres systèmes ne sont pas établies ici.

## Galerie hors ligne

Chromium 160.0.8195.19 en mode hors ligne a contrôlé cinq démonstrations et leurs 25 liens. La matrice synthétique vérifie le maximum, la sélection en sens inverse, les statistiques et les 35 triplets du CSV en ordre colonne. La largeur utile à 390 pixels est de 390 pixels.
Les interactions comprennent les coupes, les cartes d’écarts, les cycles, les seuils et le déplacement au clavier. Le banc de rafraîchissement compare 56 états et 101,321,472 octets. Les 20 essais Chromium complémentaires comparent deux versions, deux moteurs et cinq passages sur des surfaces seules ou liées. Les données envoyées aux visualisations sont vérifiées par empreinte.

Le dossier local Verification/Interface contient la galerie, les captures, le CSV de zone et les mesures brutes dans interface-072.zip. Les dossiers de profil et les journaux de diagnostic personnels en sont exclus. Les sources de reproduction sont dans le sous-dossier scripts de cette archive. Voir les prérequis dans REPRODUCTION.md.
