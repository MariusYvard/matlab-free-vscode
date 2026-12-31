# Multiplication par bandes · 0.71 et 0.72

Le [scénario](../test/perf/bands.m) modifie trois valeurs d’une matrice 128 × 128 avant multiplication. Le portable et le natif Windows utilisent le même code source, y compris en profilage. Le contrôle `getMatrix` compare les octets de la réponse des deux versions après chaque paire, échauffements compris, en dehors du chronomètre. L’ordre des requêtes alterne, ainsi que l’ordre des essais avec et sans profilage. Les 20 premières paires de chacun des vingt lots de 1 020 sont exclues des temps. Une égalité entre versions ne démontre pas à elle seule la conformité MATLAB.

## Temps de réponse en microsecondes

Chaque cellule indique la 0.71 puis la 0.72. Les centiles sont pris au rang supérieur sur 20 000 appels par version et par ligne. Le temps va de l’envoi à la réception de la réponse. Les essais ne font pas partie des cinq campagnes sur GitHub Actions.

| Worker | Série | Instrumentation | P50 | P95 | P99 | P99,9 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | 1 | non | 220 → 211 | 1622 → 1554 | 5222 → 4803 | 26583 → 25469 | 83941 → 84934 |
| wasm | 1 | oui | 187 → 175 | 1026 → 962 | 3067 → 2906 | 10650 → 10427 | 72880 → 38932 |
| wasm | 2 | oui | 214 → 203 | 1148 → 1107 | 3780 → 4103 | 15579 → 15715 | 62407 → 57401 |
| wasm | 2 | non | 179 → 170 | 751 → 772 | 2279 → 2343 | 8047 → 6906 | 30450 → 34824 |
| wasm | 3 | non | 140 → 134 | 459 → 453 | 1497 → 1377 | 3510 → 3278 | 13437 → 13460 |
| wasm | 3 | oui | 151 → 144 | 578 → 559 | 1901 → 2002 | 5965 → 6736 | 92402 → 61292 |
| native | 1 | non | 173 → 164 | 516 → 501 | 1303 → 1255 | 4102 → 4456 | 22954 → 20469 |
| native | 1 | oui | 212 → 197 | 643 → 636 | 1564 → 1510 | 2696 → 2409 | 8178 → 5261 |
| native | 2 | oui | 222 → 207 | 716 → 704 | 1966 → 1940 | 6462 → 6452 | 55161 → 44627 |
| native | 2 | non | 217 → 203 | 657 → 623 | 1860 → 1683 | 4076 → 4596 | 11488 → 15246 |
| native | 3 | non | 181 → 169 | 507 → 501 | 1111 → 1133 | 3416 → 3301 | 31089 → 14174 |
| native | 3 | oui | 216 → 201 | 660 → 657 | 1740 → 1636 | 4073 → 4036 | 24501 → 13956 |

- wasm · hors profilage, les variations médianes par paire sont de -4,3 % au P50 et de -8,0 % au P99. Avec profilage, elles atteignent -5,1 % et +5,3 %.
- native · hors profilage, les variations médianes par paire sont de -6,5 % au P50 et de -3,7 % au P99. Avec profilage, elles atteignent -6,9 % et -3,5 %.

Environnement · Intel(R) Core(TM) Ultra 7 258V, win32 10.0.26300 x64, Node v26.15.1, V8 14.6.202.34-node.59. Les six fichiers de mesures, le lanceur et le scénario sont conservés dans bandes-072.zip. Chaque lot crée une paire de workers et réutilise la même séquence de données. Le moteur est contrôlé au début et à la fin du lot. Les 20 000 observations regroupées ne forment pas une session continue. La fréquence CPU et la charge concurrente ne sont pas fixées.

## Pourquoi des lots séparés

La [campagne précédente](bandes-071.md) constatait un basculement du moteur Windows natif vers WebAssembly à la 1 025ᵉ écriture. Une négation unaire produit aussi un zéro de signe négatif dans le plan imaginaire. Sa disparition dans la représentation MAT réelle empêchait de vérifier le retour bit à bit. Le moteur choisit désormais une représentation interne préservant les deux composantes. Les lots courts ci-dessus restent comparables entre moteurs.

Un témoin distinct reprend la commande sans aucun redémarrage entre les 20 020 appels. Le script rollover.cjs contrôle le moteur et la disponibilité de l’instantané au premier appel et de part et d’autre des frontières de 1 024 écritures. Il conserve les réponses de diagnostic dans rollover.json. La lecture de la matrice à chaque tour fait partie du contrôle de continuité. Le témoin 0.71.0 passe en WebAssembly à la 1 025ᵉ commande. La 0.72.0 reste native aux 20 020 commandes contrôlées et fournit un instantané de 786 552 octets aux points de vérification.

## Détail avec instrumentation

Les étapes mesurent en microsecondes le trajet aller, la file native éventuelle, l’encodage, le temps Rust, le résidu IPC natif, le décodage et le trajet retour. La croissance de la mémoire WebAssembly est en octets. Les quantiles de ces segments ne s’additionnent pas. Les échantillons ne comportent pas les horodatages du GC, qui reste une hypothèse non testée ici.

| Worker | Série | Étape | P50 | P95 | P99 | P99,9 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | 1 | outbound | 23 → 21 | 161 → 162 | 1413 → 1414 | 5889 → 5609 | 52166 → 23567 |
| wasm | 1 | inbound | 36 → 35 | 217 → 213 | 1603 → 1524 | 6165 → 5086 | 19920 → 22845 |
| wasm | 1 | encode | 8 → 6 | 30 → 28 | 60 → 56 | 548 → 742 | 1713 → 1950 |
| wasm | 1 | rust | 101 → 95 | 233 → 220 | 889 → 779 | 2092 → 2170 | 5125 → 8987 |
| wasm | 1 | decode | 8 → 8 | 29 → 28 | 70 → 58 | 624 → 376 | 2119 → 2105 |
| wasm | 1 | growthBytes | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |
| wasm | 2 | outbound | 27 → 25 | 258 → 268 | 1998 → 2214 | 7546 → 6946 | 23630 → 31332 |
| wasm | 2 | inbound | 43 → 41 | 255 → 260 | 1771 → 1761 | 7607 → 7459 | 36022 → 34443 |
| wasm | 2 | encode | 9 → 7 | 32 → 30 | 65 → 63 | 700 → 750 | 2216 → 2286 |
| wasm | 2 | rust | 113 → 108 | 244 → 236 | 774 → 745 | 2362 → 2595 | 12835 → 21437 |
| wasm | 2 | decode | 10 → 10 | 30 → 30 | 74 → 69 | 527 → 572 | 12797 → 1827 |
| wasm | 2 | growthBytes | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |
| wasm | 3 | outbound | 19 → 17 | 96 → 95 | 737 → 775 | 3344 → 4171 | 30443 → 34984 |
| wasm | 3 | inbound | 28 → 28 | 130 → 129 | 654 → 747 | 3159 → 3992 | 23080 → 22520 |
| wasm | 3 | encode | 6 → 4 | 29 → 27 | 57 → 50 | 310 → 290 | 1783 → 3671 |
| wasm | 3 | rust | 83 → 80 | 208 → 203 | 443 → 441 | 1872 → 1980 | 38666 → 32517 |
| wasm | 3 | decode | 6 → 6 | 27 → 27 | 58 → 54 | 381 → 319 | 1925 → 2321 |
| wasm | 3 | growthBytes | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |
| native | 1 | outbound | 21 → 19 | 75 → 74 | 154 → 160 | 571 → 442 | 2359 → 1615 |
| native | 1 | inbound | 29 → 28 | 161 → 167 | 1094 → 1039 | 2219 → 1896 | 7738 → 4991 |
| native | 1 | queue | 0 → 0 | 2 → 1 | 3 → 3 | 18 → 14 | 168 → 920 |
| native | 1 | encode | 7 → 6 | 24 → 22 | 37 → 37 | 155 → 142 | 338 → 562 |
| native | 1 | rust | 84 → 81 | 147 → 141 | 284 → 271 | 569 → 522 | 2886 → 1194 |
| native | 1 | ipc | 49 → 43 | 160 → 156 | 354 → 355 | 770 → 759 | 1380 → 3217 |
| native | 1 | decode | 7 → 6 | 21 → 18 | 39 → 34 | 180 → 198 | 444 → 530 |
| native | 2 | outbound | 22 → 20 | 78 → 74 | 161 → 148 | 707 → 726 | 12716 → 11093 |
| native | 2 | inbound | 31 → 30 | 260 → 255 | 1484 → 1414 | 5944 → 6175 | 54866 → 44415 |
| native | 2 | queue | 0 → 0 | 2 → 2 | 4 → 3 | 16 → 18 | 142 → 122 |
| native | 2 | encode | 7 → 6 | 25 → 23 | 41 → 38 | 170 → 146 | 404 → 393 |
| native | 2 | rust | 88 → 84 | 147 → 142 | 252 → 254 | 454 → 493 | 3043 → 1834 |
| native | 2 | ipc | 50 → 46 | 157 → 154 | 297 → 299 | 684 → 781 | 1639 → 1491 |
| native | 2 | decode | 7 → 6 | 21 → 18 | 36 → 36 | 190 → 155 | 548 → 510 |
| native | 3 | outbound | 22 → 19 | 73 → 72 | 147 → 155 | 448 → 464 | 1252 → 1785 |
| native | 3 | inbound | 30 → 29 | 213 → 219 | 1242 → 1191 | 3719 → 3497 | 24006 → 13626 |
| native | 3 | queue | 0 → 0 | 2 → 2 | 3 → 3 | 21 → 16 | 150 → 191 |
| native | 3 | encode | 7 → 6 | 24 → 22 | 39 → 36 | 155 → 136 | 414 → 628 |
| native | 3 | rust | 86 → 83 | 145 → 140 | 248 → 238 | 466 → 449 | 1081 → 700 |
| native | 3 | ipc | 50 → 45 | 152 → 149 | 303 → 306 | 619 → 643 | 1525 → 2258 |
| native | 3 | decode | 7 → 6 | 21 → 18 | 33 → 32 | 139 → 143 | 717 → 281 |
