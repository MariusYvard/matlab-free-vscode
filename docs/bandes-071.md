# Multiplication par bandes · 0.70 et 0.71

Le [scénario](../test/perf/bands.m) modifie trois valeurs d’une matrice 128 × 128 avant multiplication. Le portable et le natif Windows utilisent le même code source, y compris en profilage. Le contrôle `getMatrix` compare les octets de la réponse des deux versions après chaque paire, échauffements compris, en dehors du chronomètre. L’ordre des requêtes alterne, ainsi que l’ordre des essais avec et sans profilage. Les 20 premières paires de chacun des vingt lots de 1 020 sont exclues des temps. Une égalité entre versions ne démontre pas à elle seule la conformité MATLAB.

## Temps de réponse en microsecondes

Chaque cellule indique la 0.70 puis la 0.71. Les centiles sont pris au rang supérieur sur 20 000 appels par version et par ligne. Le temps va de l’envoi à la réception de la réponse. Les essais ne font pas partie des cinq campagnes sur GitHub Actions.

| Worker | Série | Instrumentation | P50 | P95 | P99 | P99,9 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | 1 | non | 133 → 131 | 359 → 354 | 553 → 518 | 1771 → 1506 | 4287 → 6118 |
| wasm | 1 | oui | 144 → 142 | 393 → 389 | 790 → 773 | 3114 → 2774 | 62796 → 41539 |
| wasm | 2 | oui | 174 → 171 | 529 → 538 | 1208 → 1208 | 2975 → 2584 | 48240 → 5061 |
| wasm | 2 | non | 223 → 221 | 923 → 881 | 5270 → 4971 | 28234 → 31126 | 63082 → 98885 |
| wasm | 3 | non | 170 → 166 | 495 → 496 | 2014 → 2105 | 20793 → 20261 | 116323 → 200765 |
| wasm | 3 | oui | 180 → 178 | 532 → 530 | 2128 → 2175 | 49353 → 55121 | 388854 → 554940 |
| native | 1 | non | 218 → 210 | 515 → 503 | 1504 → 1668 | 7702 → 9197 | 57447 → 47405 |
| native | 1 | oui | 255 → 244 | 1105 → 1052 | 4426 → 4583 | 64070 → 41575 | 889694 → 644141 |
| native | 2 | oui | 271 → 261 | 1301 → 1328 | 4438 → 4585 | 21417 → 28348 | 235962 → 383999 |
| native | 2 | non | 269 → 258 | 763 → 733 | 2117 → 2080 | 7619 → 6821 | 23256 → 44560 |
| native | 3 | non | 204 → 196 | 561 → 544 | 3020 → 2785 | 18047 → 17550 | 322864 → 775480 |
| native | 3 | oui | 255 → 246 | 517 → 510 | 1371 → 1337 | 7445 → 8893 | 36044 → 47082 |

- wasm · hors profilage, les variations médianes par paire sont de -1,5 % au P50 et de -5,7 % au P99. Avec profilage, elles atteignent -1,4 % et +0,0 %.
- native · hors profilage, les variations médianes par paire sont de -3,9 % au P50 et de -1,7 % au P99. Avec profilage, elles atteignent -3,7 % et +3,3 %.

Environnement · Intel(R) Core(TM) Ultra 7 258V, win32 10.0.26300 x64, Node v26.15.1, V8 14.6.202.34-node.59. Les six fichiers de mesures, le lanceur et le scénario sont conservés dans bandes-071.zip. Chaque lot crée une paire de workers et réutilise la même séquence de données. Le moteur est contrôlé au début et à la fin du lot. Les 20 000 observations regroupées ne forment pas une session continue. La fréquence CPU et la charge concurrente ne sont pas fixées.

## Pourquoi des lots séparés

La tentative initiale de 20 020 appels consécutifs a déclenché le contrôle de moteur en fin de série native. La série portable initiale et le lanceur sont conservés à part. La sonde rollover.cjs vérifie que les **deux versions** refusent l’instantané de cet espace et passent de natif à WebAssembly à la 1 025ᵉ écriture. Ce cas reste ouvert. Il est distinct de la correction des tableaux 3D seuls. Les lots courts permettent d’étudier le moteur choisi en préservant les contrôles du banc historique. Le temps d’une session native continue de 20 000 appels n’est pas établi.

La sonde detail.cjs réduit le refus à `A=-1;` sur chaque version. La variante `A=0-1;` donne un instantané de 200 octets. Dans le scénario complet, substituer `0-pass` à `-pass` ou appliquer real à A rétablit un instantané de 393 608 octets. Appliquer real seulement à B ou à answer ne suffit pas. La [négation unaire](../core/src/script.rs#L759) inverse aussi le signe du zéro imaginaire. La voie MAT réelle ne stocke pas cette composante et le [contrôle de restauration](../core/src/checkpoint.rs#L51) compare ses bits. Il faudrait préserver les zéros signés dans une représentation de secours et en vérifier les effets sur les fonctions complexes avant de changer ce contrat. Les séries chiffrées conservent le programme initial.

La machine a aussi agrégé les résultats des campagnes distantes pendant une partie des essais. Cette charge de fond et les redémarrages des paires imposent de conserver les trois distributions sans assimiler les pics à un coût du seul moteur.

## Détail avec instrumentation

Les étapes mesurent en microsecondes le trajet aller, la file native éventuelle, l’encodage, le temps Rust, le résidu IPC natif, le décodage et le trajet retour. La croissance de la mémoire WebAssembly est en octets. Les quantiles de ces segments ne s’additionnent pas. Les échantillons ne comportent pas les horodatages du GC, qui reste une hypothèse non testée ici.

| Worker | Série | Étape | P50 | P95 | P99 | P99,9 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm | 1 | outbound | 18 → 17 | 66 → 65 | 191 → 195 | 1643 → 1493 | 19294 → 18040 |
| wasm | 1 | inbound | 28 → 28 | 100 → 100 | 211 → 220 | 1002 → 1106 | 62536 → 23352 |
| wasm | 1 | encode | 6 → 4 | 24 → 24 | 37 → 36 | 126 → 128 | 1233 → 800 |
| wasm | 1 | rust | 79 → 79 | 179 → 180 | 270 → 262 | 715 → 675 | 13017 → 10050 |
| wasm | 1 | decode | 6 → 6 | 24 → 23 | 40 → 38 | 124 → 159 | 867 → 11066 |
| wasm | 1 | growthBytes | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |
| wasm | 2 | outbound | 22 → 20 | 91 → 90 | 376 → 367 | 1767 → 1328 | 4319 → 2419 |
| wasm | 2 | inbound | 34 → 34 | 128 → 130 | 439 → 439 | 1573 → 1502 | 6109 → 2894 |
| wasm | 2 | encode | 7 → 6 | 29 → 27 | 58 → 52 | 283 → 209 | 4625 → 1173 |
| wasm | 2 | rust | 95 → 94 | 215 → 221 | 424 → 447 | 1448 → 1250 | 40333 → 4701 |
| wasm | 2 | decode | 8 → 8 | 28 → 28 | 58 → 63 | 243 → 308 | 1491 → 1864 |
| wasm | 2 | growthBytes | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |
| wasm | 3 | outbound | 22 → 20 | 94 → 94 | 790 → 808 | 23425 → 29618 | 194835 → 322368 |
| wasm | 3 | inbound | 35 → 35 | 133 → 128 | 838 → 758 | 23431 → 23324 | 232697 → 232341 |
| wasm | 3 | encode | 8 → 6 | 29 → 28 | 56 → 47 | 256 → 306 | 104963 → 45987 |
| wasm | 3 | rust | 97 → 98 | 207 → 209 | 375 → 380 | 1943 → 2016 | 59647 → 134066 |
| wasm | 3 | decode | 8 → 8 | 28 → 27 | 50 → 51 | 200 → 272 | 2297 → 13787 |
| wasm | 3 | growthBytes | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |
| native | 1 | outbound | 26 → 24 | 81 → 77 | 185 → 177 | 3094 → 4206 | 441045 → 134397 |
| native | 1 | inbound | 39 → 38 | 688 → 652 | 3687 → 3565 | 50619 → 34264 | 889341 → 643701 |
| native | 1 | queue | 0 → 0 | 2 → 2 | 4 → 3 | 26 → 13 | 542 → 73 |
| native | 1 | encode | 9 → 7 | 25 → 23 | 38 → 37 | 133 → 98 | 12378 → 281 |
| native | 1 | rust | 98 → 98 | 145 → 145 | 211 → 208 | 333 → 352 | 1000 → 1158 |
| native | 1 | ipc | 57 → 53 | 152 → 148 | 286 → 266 | 1397 → 1135 | 18734 → 10616 |
| native | 1 | decode | 8 → 8 | 22 → 21 | 33 → 32 | 113 → 80 | 142781 → 300 |
| native | 2 | outbound | 30 → 27 | 77 → 77 | 164 → 160 | 1944 → 785 | 38895 → 25477 |
| native | 2 | inbound | 43 → 42 | 934 → 953 | 3888 → 4091 | 17321 → 24894 | 235588 → 383650 |
| native | 2 | queue | 1 → 0 | 2 → 2 | 4 → 3 | 16 → 18 | 76 → 185 |
| native | 2 | encode | 10 → 8 | 25 → 22 | 38 → 34 | 116 → 118 | 262 → 2699 |
| native | 2 | rust | 103 → 103 | 146 → 146 | 213 → 213 | 335 → 327 | 3849 → 2125 |
| native | 2 | ipc | 59 → 55 | 142 → 139 | 237 → 228 | 1017 → 1122 | 23156 → 77211 |
| native | 2 | decode | 9 → 9 | 22 → 21 | 35 → 33 | 105 → 107 | 254 → 41234 |
| native | 3 | outbound | 26 → 23 | 70 → 69 | 120 → 122 | 352 → 292 | 4160 → 15202 |
| native | 3 | inbound | 39 → 38 | 142 → 151 | 997 → 988 | 6901 → 8367 | 35509 → 32625 |
| native | 3 | queue | 1 → 0 | 2 → 2 | 3 → 3 | 20 → 14 | 54 → 82 |
| native | 3 | encode | 9 → 8 | 23 → 20 | 37 → 33 | 103 → 89 | 737 → 346 |
| native | 3 | rust | 99 → 100 | 144 → 146 | 195 → 198 | 319 → 322 | 477 → 694 |
| native | 3 | ipc | 58 → 54 | 138 → 134 | 195 → 194 | 336 → 360 | 2373 → 2924 |
| native | 3 | decode | 9 → 8 | 21 → 21 | 34 → 33 | 98 → 88 | 264 → 307 |
