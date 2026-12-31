# Interface et vérification des paquets 0.71.0 sous Windows

La version [testée](https://github.com/MariusYvard/matlab-free-vscode/commit/405167443007f682e1f75a0e4e4009d585743a19) a été installée avec les VSIX Windows x64 et portable. VS Code 1.151.1 a utilisé des dossiers de données et d’extensions isolés, en alternance avec les paquets 0.70.0. Les contrôles relisent les empreintes des fichiers installés et le moteur annoncé. Les profils de recette ne partagent pas les données de l’éditeur quotidien.

## Contrôles effectués

- Node v26.15.1 sur les fichiers extraits. 246 tests natifs et 243 portables réussis, avec 3 tests spécifiques ignorés en portable. Aucun échec dans les deux suites finales.
- Les 25 profils comprennent 12 parcours chronométrés, 12 parcours scientifiques avec rotation et un contrôle Scope portable. Les deux versions sont représentées, avec 13 profils pour la 0.71.0 et 12 pour la 0.70.0.
- Sept profils de la nouvelle version exercent les scripts scientifiques, le décodage de télémétrie, les projets et les modèles. Le modèle multirate produit trois signaux de 65 échantillons et le circuit à alimentation sinusoïdale seize voies de 1 001 échantillons. Le Scope contrôle les noms, les liens du diagramme et un intervalle de deux points. Les références scientifiques sont évaluées séparément.
- Ces sept profils contrôlent aussi une sélection isolée par une assertion volontairement fausse sur une autre ligne, la sauvegarde et restauration après redémarrage du moteur, une interruption en cours de calcul et la reprise de la valeur précédente. Une session de l’API publique enregistre puis recharge une matrice MAT en mémoire. La commande de dialogue de sauvegarde sur disque n’est pas exercée par cette sonde.
- Deux profils supplémentaires vérifient la reprise avec un moteur explicite, natif ou portable. Une première ouverture en 0.70.0 enregistre une matrice et un scalaire avec la commande de sauvegarde de session. Après fermeture, une seconde ouverture en 0.71.0 du même espace restaure ces deux variables. Le raccourci de section, modifié dans les préférences utilisateur du profil, est conservé. Chaque version a son propre dossier d’extensions. Le test vérifie la reprise de session, sans reproduire une mise à niveau par le Marketplace.
- Deux sessions indépendantes par ouverture contrôlent aussi le mode automatique. Les deux éditions utilisent WASM pour une petite addition. Pour mtimes, le paquet Windows x64 choisit le natif et le portable utilise WASM. Le réglage initial est rétabli après ces sondes.
- Deux tentatives initiales de réouverture ont échoué sur le témoin 0.70.0. Le premier lancement a ouvert une fenêtre sans dossier. Le lanceur précise désormais le dossier par son URI. Le second contrôle supposait que toute opération du paquet natif en mode automatique utilisait le natif. Le traitement local de la petite expression est conforme à la règle de sélection. Les parcours corrigés séparent donc la reprise avec moteur explicite et les deux sondes automatiques.
- Dans ces deux profils, le script écrit sur disque les données MAT de l’API, puis la nouvelle version recharge la matrice 2 × 3. Le contrôle observe dans VS Code les six cellules de la matrice restaurée, filtre les variables, modifie la cellule (2, 3) de 8 à 45 puis annule. Le script relit la valeur 8. Les captures de détail de la matrice montrent les six valeurs, avec un bord gauche partiellement coupé dans la vue intégrée. La console interactive autonome ne fait pas partie du parcours.
- La première campagne, sur un moteur remplacé après un écart numérique, est conservée séparément. Lors de cette campagne le lanceur avait échoué à écrire Δ en CP1252 après les assertions du premier profil scientifique natif. Le passage à UTF-8 et la reprise ont été vérifiés. Tous les contrôles ci-dessous portent sur les paquets reconstruits.

Les 25 processus hôtes d’extensions ont signalé une sortie avec le code 0. Pour les deux essais portables rotbothW2 (0.70.0) et scopeW (0.71.0), le processus principal de VS Code est resté ouvert au-delà des 30 secondes prévues après cette sortie. Le lanceur a vérifié les preuves puis arrêté le processus isolé encore actif. Les quatre ouvertures des deux profils de reprise ont toutes donné un code de sortie 0 du processus principal.

## Temps observés dans VS Code

Médianes des trois percentiles par version, en millisecondes. Les colonnes vont de la 0.70.0 à la 0.71.0. Les commandes de section utilisent une matrice 128 × 128 avec deux séries de 1 000 observations par profil après 20 échauffements. Les 24 000 durées de commandes sont distinctes des 1 980 lots de mises à jour de la sortie.

| Moteur | Étape | P50 | P95 | Variation P95 | P99 |
|---|---|---:|---:|---:|---:|
| Natif | Section fixe | 0,405 → 0,430 | 0,808 → 0,936 | +15,8 % | 1,238 → 1,414 |
| Natif | Section répétée avec affichage | 0,423 → 0,519 | 0,797 → 1,219 | +52,9 % | 1,281 → 3,687 |
| Natif | Texte visible dans le DOM | 23,668 → 21,298 | 50,049 → 49,708 | -0,7 % | 57,634 → 65,026 |
| Natif | Deux rappels de rendu | 37,846 → 34,816 | 66,501 → 63,138 | -5,1 % | 74,805 → 74,614 |
| Natif | Rotation liée au premier rappel | 11,350 → 11,500 | 15,805 → 16,805 | +6,3 % | 16,505 → 18,353 |
| Portable | Section fixe | 0,423 → 0,489 | 0,888 → 1,082 | +21,8 % | 1,354 → 2,872 |
| Portable | Section répétée avec affichage | 0,350 → 0,333 | 0,727 → 0,866 | +19,2 % | 1,159 → 1,275 |
| Portable | Texte visible dans le DOM | 22,083 → 22,060 | 47,506 → 47,983 | +1,0 % | 54,552 → 57,631 |
| Portable | Deux rappels de rendu | 35,642 → 35,969 | 62,036 → 62,518 | +0,8 % | 68,908 → 72,983 |
| Portable | Rotation liée au premier rappel | 11,750 → 11,150 | 16,225 → 16,205 | -0,1 % | 17,743 → 17,524 |

Au moment de la mesure de l’appel activate, l’extension était déjà active dans 12 des 12 profils de commande. Les durées enregistrées pour ces appels ne mesurent donc pas le démarrage à froid.

### Dispersion des mesures

Chaque colonne rapproche les deux versions au même passage. Les valeurs sont les variations du percentile de la 0.71.0 par rapport à la 0.70.0. La médiane des percentiles indiquée plus haut est calculée séparément pour chaque version avant d’en prendre le rapport.

| Moteur | Étape | Percentile | Passage 1 | Passage 2 | Passage 3 |
|---|---|---:|---:|---:|
| Natif | Section avec affichage | P95 | -13,7 % | +69,3 % | +43,5 % |
| Natif | Section avec affichage | P99 | -32,1 % | +518,2 % | +187,9 % |
| Natif | Deux rappels de rendu | P95 | -5,1 % | +2,5 % | -16,4 % |
| Natif | Deux rappels de rendu | P99 | +5,2 % | +21,1 % | -24,2 % |
| Portable | Section avec affichage | P95 | +22,4 % | +28,4 % | -27,1 % |
| Portable | Section avec affichage | P99 | +55,7 % | +27,9 % | -46,5 % |
| Portable | Deux rappels de rendu | P95 | -12,1 % | +6,6 % | +0,8 % |
| Portable | Deux rappels de rendu | P99 | -14,3 % | +16,0 % | +7,4 % |

La charge médiane du système par profil allait de 71,0 % à 81,2 %. Le minimum de mémoire disponible échantillonné toutes les deux secondes pendant ces parcours était de 9064 Mio. Les écarts changent de signe selon le passage. Les deux dernières séries natives présentent davantage de pointes sur la commande avec affichage. Les 3 passages et les compteurs globaux ne permettent pas d’en attribuer la cause au moteur, au ramasse-miettes ou à une attente du système.

Le fichier host/commandes.json conserve la dispersion, les dépassements de seuil et les percentiles de chaque série. Le P99,9 d’une série de 1 000 observations est voisin de l’avant-dernière durée triée. Il ne permet pas de déduire une fréquence fiable de survenue des pointes. Les maxima suivants couvrent les trois profils par moteur et par version.

| Moteur | Version | Étape | Maximum (ms) | > 5 ms sur 3 000 | > 16 ms sur 3 000 |
|---|---|---|---:|---:|---:|
| Natif | 0.70.0 | Section fixe | 4,982 | 0 | 0 |
| Natif | 0.71.0 | Section fixe | 14,362 | 8 | 0 |
| Natif | 0.70.0 | Avec affichage | 36,930 | 6 | 4 |
| Natif | 0.71.0 | Avec affichage | 114,081 | 25 | 15 |
| Portable | 0.70.0 | Section fixe | 24,405 | 21 | 2 |
| Portable | 0.71.0 | Section fixe | 28,105 | 16 | 4 |
| Portable | 0.70.0 | Avec affichage | 31,389 | 7 | 2 |
| Portable | 0.71.0 | Avec affichage | 19,633 | 4 | 1 |

Les deux sections fixes, y compris celle notée recalc dans les données historiques, peuvent réutiliser une réponse validée. La valeur affichée est contrôlée, sans exiger une nouvelle multiplication à chaque commande. Les mesures du DOM partent de la dernière commande du lot. Cinq lots de chauffe sont suivis de 120 observations puis de 40 observations tardives conservées à part. La rotation porte sur 120 gestes par profil et deux surfaces liées. Les P99 sur 120 observations sont descriptifs. Les rappels d’animation donnent un repère de rendu, sans mesurer la lumière émise par la dalle. Le lancement VS Code désactive l’accélération GPU. Les performances GPU physiques, la lecture humaine sous NVDA et les autres systèmes ne sont pas établies ici.

## Galerie hors ligne

Chromium 160.0.8195.19 en mode hors ligne a contrôlé cinq démonstrations et leurs 25 liens. La matrice synthétique vérifie le maximum, la sélection en sens inverse, les statistiques et les 35 triplets du CSV en ordre colonne. La largeur utile à 390 pixels est de 390 pixels.
Les interactions comprennent les coupes, les cartes d’écarts, les cycles, les seuils et le déplacement au clavier. Le banc de rafraîchissement compare 56 états et 101 321 472 octets. Les 20 essais Chromium complémentaires comparent deux versions, deux moteurs et cinq passages sur des surfaces seules ou liées. Les données envoyées aux visualisations sont vérifiées par empreinte.

Les profils VS Code et leurs installations ont été comprimés sur disque après leurs mesures respectives. Une autre compression NTFS de dossiers d’artefacts terminés a démarré le 31 décembre 2026 à 11 h 16 min 30 s, heure locale (10 h 16 min 30 s UTC), pendant le quatrième passage Chromium. Cette charge de fond a pu affecter les dernières observations. Les cinq passages ont été conservés.

Le dossier local Verification/Interface contient la galerie, les captures, le CSV de zone et les mesures brutes dans interface-071.zip. Les dossiers de profil et les journaux de diagnostic personnels en sont exclus. Les sources de reproduction sont dans le sous-dossier scripts de cette archive. Voir les prérequis dans REPRODUCTION.md.
